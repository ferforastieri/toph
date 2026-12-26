use super::*;

#[derive(Resource, Default)]
pub(super) struct Parties {
    membership: HashMap<Entity, Entity>,
    invitations: HashMap<Entity, Invitation>,
    changed: bool,
    delivered: HashMap<Entity, (Vec<String>, String)>,
}

struct Invitation {
    source: Entity,
    clan: Option<String>,
    expires: u64,
}

pub(super) struct Member {
    pub client: Entity,
    pub name: String,
    pub id: String,
    pub clan: String,
    pub realm: String,
    pub position: Position,
}

impl Parties {
    pub fn invite(
        &mut self,
        source: Entity,
        target: Entity,
        clan: Option<String>,
        tick: u64,
    ) -> bool {
        if source == target || self.invitations.contains_key(&target) {
            return false;
        }
        self.invitations.insert(
            target,
            Invitation {
                source,
                clan,
                expires: tick + 30 * u64::from(TICK_HZ),
            },
        );
        self.changed = true;
        true
    }
    pub fn accept(
        &mut self,
        target: Entity,
        members: &HashMap<Entity, Member>,
    ) -> Option<(String, String)> {
        let invite = self.invitations.remove(&target)?;
        self.changed = true;
        let from = members.get(&invite.source)?;
        let to = members.get(&target)?;
        if from.realm != to.realm {
            return None;
        }
        if let Some(clan) = invite.clan {
            if !clan.is_empty() && from.clan == clan && to.clan.is_empty() {
                return Some((from.id.clone(), from.clan.clone()));
            }
        } else if !self.membership.contains_key(&target) {
            let leader = *self
                .membership
                .get(&invite.source)
                .unwrap_or(&invite.source);
            if self.membership.values().filter(|v| **v == leader).count() < 5 {
                self.membership.insert(invite.source, leader);
                self.membership.insert(target, leader);
            }
        }
        None
    }
    pub fn leave(&mut self, id: Entity) {
        self.membership
            .retain(|who, leader| *who != id && *leader != id);
        self.invitations
            .retain(|who, i| *who != id && i.source != id);
        self.changed = true;
    }
    pub fn sync(
        &mut self,
        tick: u64,
        members: &HashMap<Entity, Member>,
        senders: &mut Query<&mut MessageSender<GameEvent>, With<ClientOf>>,
    ) {
        let before = self.membership.len() + self.invitations.len();
        self.membership
            .retain(|id, leader| members.contains_key(id) && members.contains_key(leader));
        self.invitations.retain(|id, i| {
            members.contains_key(id)
                && members
                    .get(&i.source)
                    .is_some_and(|m| i.clan.as_ref().is_none_or(|clan| clan == &m.clan))
                && tick < i.expires
        });
        if !self.changed && before == self.membership.len() + self.invitations.len() {
            return;
        }
        self.changed = false;
        self.delivered.retain(|id, _| members.contains_key(id));
        let mut groups: HashMap<Entity, Vec<String>> = HashMap::new();
        for (id, leader) in &self.membership {
            groups
                .entry(*leader)
                .or_default()
                .push(members[id].name.clone());
        }
        for names in groups.values_mut() {
            names.sort();
        }
        for (id, player) in members {
            let invitation = self
                .invitations
                .get(id)
                .map(|i| {
                    format!(
                        "{} • {}",
                        members[&i.source].name,
                        if i.clan.is_some() { "clã" } else { "grupo" }
                    )
                })
                .unwrap_or_default();
            let names = self
                .membership
                .get(id)
                .and_then(|leader| groups.get(leader))
                .cloned()
                .unwrap_or_default();
            // Idle clients never need an empty party update for another group's change.
            let idle = names.is_empty() && invitation.is_empty();
            if self
                .delivered
                .get(id)
                .map_or(idle, |(old, prior)| old == &names && prior == &invitation)
            {
                continue;
            }
            if let Ok(mut sender) = senders.get_mut(player.client) {
                if idle {
                    self.delivered.remove(id);
                } else {
                    self.delivered
                        .insert(*id, (names.clone(), invitation.clone()));
                }
                sender.send::<GameChannel>(GameEvent::Party {
                    members: names,
                    invitation,
                });
            }
        }
    }
}

impl Parties {
    pub fn allies(&self, a: Entity, b: Entity) -> bool {
        a == b
            || self
                .membership
                .get(&a)
                .is_some_and(|party| Some(party) == self.membership.get(&b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clan_invite_cannot_follow_the_inviter_to_a_different_clan() {
        let mut parties = Parties::default();
        let mut world = World::new();
        let source = world.spawn_empty().id();
        let target = world.spawn_empty().id();
        let member = |client, clan: &str| Member {
            client,
            name: String::new(),
            id: format!("{client:?}"),
            realm: "solmar".into(),
            clan: clan.into(),
            position: Position::default(),
        };
        let members = HashMap::from([
            (source, member(source, "new")),
            (target, member(target, "")),
        ]);
        assert!(parties.invite(source, target, Some("old".into()), 1));
        assert!(parties.accept(target, &members).is_none());
        assert!(!parties.allies(source, target));
        assert!(parties.invite(source, target, Some("new".into()), 2));
        assert_eq!(
            parties.accept(target, &members),
            Some((members[&source].id.clone(), "new".into()))
        );
    }
}
