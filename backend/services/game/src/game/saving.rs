use super::*;
use tokio::sync::oneshot;

#[derive(Clone, PartialEq)]
struct Checkpoint {
    lease: String,
    realm: String,
    progress: Progress,
    position: Position,
}

impl Checkpoint {
    fn capture(
        session: &PlayerSession,
        vitals: &PlayerVitals,
        private: &PlayerProgress,
        position: Position,
    ) -> Self {
        Self {
            realm: session.realm.clone(),
            lease: session.lease.clone(),
            progress: progress_from(vitals, private),
            position,
        }
    }
}

struct Batch {
    sent_at: std::time::Instant,
    submitted: HashMap<String, Checkpoint>,
    result: oneshot::Receiver<Vec<String>>,
}

/// Keep at most one pending and one in-flight checkpoint per character.
/// A disconnect overwrites the pending copy, never a write already in flight.
#[derive(Resource, Default)]
pub(super) struct Saves {
    renewed: HashMap<String, (String, std::time::Instant)>,
    pending: HashMap<String, Checkpoint>,
    writing: Vec<Batch>,
    in_flight: std::collections::HashSet<String>,
    leaving: std::collections::HashSet<String>,
    retry: HashMap<String, (u64, u64)>, // next attempt and backoff in ticks
}

impl Saves {
    pub(super) fn backlog(&self) -> usize {
        self.pending.len() + self.in_flight.len()
    }
    pub(super) fn busy(&self, id: &str) -> bool {
        self.pending.contains_key(id) || self.in_flight.contains(id)
    }
    pub fn closing(&self, id: &str) -> bool {
        self.leaving.contains(id)
    }

    fn poll(&mut self, tick: u64) {
        self.writing.retain_mut(|batch| {
            let failures = match batch.result.try_recv() {
                Ok(ids) => ids.into_iter().collect::<std::collections::HashSet<_>>(),
                Err(oneshot::error::TryRecvError::Empty) => return true,
                Err(oneshot::error::TryRecvError::Closed) => {
                    batch.submitted.keys().cloned().collect()
                }
            };
            for (id, saved) in batch.submitted.drain() {
                self.in_flight.remove(&id);
                if failures.contains(&id) {
                    // A failed logout remains pending, but must not hammer the DB at 60 Hz.
                    let (_, previous) = self.retry.get(&id).copied().unwrap_or_default();
                    let delay = (previous * 2).clamp(u64::from(TICK_HZ), 30 * u64::from(TICK_HZ));
                    self.retry.insert(id.clone(), (tick + delay, delay));
                    self.pending.entry(id).or_insert(saved);
                } else {
                    if !self.leaving.contains(&id) {
                        self.renewed
                            .insert(id.clone(), (saved.lease, batch.sent_at));
                    }
                    if !self.pending.contains_key(&id) {
                        self.leaving.remove(&id);
                    }
                    self.retry.remove(&id);
                }
            }
            false
        });
    }

    fn flush(&mut self, sender: &tokio_mpsc::Sender<PersistSnapshot>, world: &str, tick: u64) {
        let mut groups: HashMap<String, Vec<String>> = HashMap::new();
        for (id, state) in &self.pending {
            if !self.in_flight.contains(id) && self.retry.get(id).is_none_or(|(at, _)| tick >= *at)
            {
                groups
                    .entry(state.realm.clone())
                    .or_default()
                    .push(id.clone());
            }
        }
        for (realm, ids) in groups {
            let Ok(slot) = sender.try_reserve() else {
                break;
            };
            let mut submitted = HashMap::new();
            let mut changes = HashMap::new();
            let mut players = Vec::with_capacity(ids.len());
            for id in ids {
                let state = self.pending.remove(&id).unwrap();
                changes.insert(id.clone(), state.progress.clone());
                players.push(PersistPlayer {
                    lease: state.lease.clone(),
                    logout: self.leaving.contains(&id),
                    character_id: id.clone(),
                    x: state.position.x,
                    z: state.position.z,
                    altitude: state.position.altitude,
                });
                self.in_flight.insert(id.clone());
                submitted.insert(id, state);
            }
            let (confirmed, result) = oneshot::channel();
            slot.send(PersistSnapshot {
                changes,
                confirmed,
                realm,
                world_id: world.into(),
                tick,
                players,
            });
            self.writing.push(Batch {
                submitted,
                result,
                sent_at: std::time::Instant::now(),
            });
        }
    }
}

// Stop a partitioned session before its 15-second database reservation expires.
pub(super) fn enforce_leases(
    mut commands: Commands,
    mut saves: ResMut<Saves>,
    mut players: Query<&mut PlayerSession>,
    links: Query<(), (With<ClientOf>, With<Connected>)>,
) {
    for mut session in &mut players {
        if let Some((lease, at)) = saves.renewed.remove(&session.character_id)
            && lease == session.lease
        {
            session.leased_at = at;
        }
        if session.leased_at.elapsed() >= Duration::from_secs(10) && links.contains(session.client)
        {
            commands.trigger(Disconnect {
                entity: session.client,
            });
        }
    }
    saves.renewed.clear();
}

pub(super) fn cleanup_disconnected_players(
    mut commands: Commands,
    mut saves: ResMut<Saves>,
    orders: Res<town::Orders>,
    players: Query<(
        Entity,
        &PlayerSession,
        &PlayerVitals,
        &PlayerProgress,
        &Position,
    )>,
    links: Query<(), (With<ClientOf>, With<Connected>)>,
    mut mobs: Query<&mut MobRuntime, With<MobHealth>>,
    drops: Query<(Entity, &LootRuntime)>,
) {
    for (entity, session, vitals, private, position) in &players {
        if links.contains(session.client) || orders.busy(&session.character_id) {
            continue;
        }
        saves.leaving.insert(session.character_id.clone());
        saves.pending.insert(
            session.character_id.clone(),
            Checkpoint::capture(session, vitals, private, *position),
        );
        for mut mob in &mut mobs {
            if mob.target == Some(entity) {
                mob.target = None;
            }
        }
        for (id, loot) in &drops {
            if loot.owner == session.character_id {
                commands.entity(id).try_despawn();
            }
        }
        commands.entity(entity).try_despawn();
    }
}

pub(super) fn persist_players(
    resources: Res<ServerResources>,
    timeline: Res<LocalTimeline>,
    mut saves: ResMut<Saves>,
    orders: Res<town::Orders>,
    players: Query<(&PlayerVitals, &PlayerProgress, &Position, &PlayerSession)>,
) {
    let tick = now_tick(&timeline);
    saves.poll(tick);
    let periodic = tick.is_multiple_of(resources.config.persist_every_ticks.max(1));
    if periodic {
        for (vitals, private, position, session) in &players {
            if !orders.busy(&session.character_id) {
                saves.pending.insert(
                    session.character_id.clone(),
                    Checkpoint::capture(session, vitals, private, *position),
                );
            }
        }
    }
    if periodic || !saves.leaving.is_empty() {
        saves.flush(&resources.persistence, &resources.world.id, tick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn checkpoint(xp: i64) -> Checkpoint {
        Checkpoint {
            realm: "alpha".into(),
            lease: "test".into(),
            position: Position::default(),
            progress: Progress {
                xp,
                level: 1,
                crystals: 0,
                potions: 0,
                hp_percent: 100,
                mana_percent: 100,
            },
        }
    }
    #[test]
    fn failed_save_keeps_newer_logout_and_waits_for_ack() {
        let (sender, mut rx) = tokio_mpsc::channel(1);
        let mut saves = Saves::default();
        saves.pending.insert("a".into(), checkpoint(1));
        saves.flush(&sender, "solmar", 1);
        saves.pending.insert("a".into(), checkpoint(2));
        saves.leaving.insert("a".into());
        saves.flush(&sender, "solmar", 2);
        let first = rx.try_recv().unwrap();
        assert!(rx.try_recv().is_err());
        first.confirmed.send(vec!["a".into()]).unwrap();
        saves.poll(3);
        assert!(saves.closing("a"));
        saves.flush(&sender, "solmar", 3);
        assert!(rx.try_recv().is_err());
        saves.flush(&sender, "solmar", 3 + u64::from(TICK_HZ));
        let last = rx.try_recv().unwrap();
        assert_eq!(last.changes["a"].xp, 2);
        last.confirmed.send(vec![]).unwrap();
        saves.poll(4 + u64::from(TICK_HZ));
        assert!(saves.retry.is_empty());
        assert!(!saves.busy("a"));
        assert!(!saves.closing("a"));
    }
}
