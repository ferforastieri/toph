use super::*;
use social::{Member, Parties};
use tokio::sync::oneshot;
use toph_game_data::market::{Sale, WINDOW_SECONDS, trade_band};
use toph_game_protocol::{Offer, TownRequest, TownView};
use toph_persistence::store::exchange::{Order, Wallet};

type Reply = (Wallet, TownView);
#[derive(Resource, Default)]
pub(super) struct Orders {
    next_sync: u64,
    waiting: HashMap<Entity, TownRequest>,
    pending: HashMap<String, oneshot::Receiver<Reply>>,
    market: Arc<tokio::sync::Mutex<()>>,
}
impl Orders {
    pub fn busy(&self, id: &str) -> bool {
        self.pending.contains_key(id)
    }
    fn submit(
        &mut self,
        resources: &ServerResources,
        id: String,
        state: Progress,
        mut op: Order,
        offset: u32,
    ) {
        let store = resources.store.clone();
        let market = self.market.clone();
        let (tx, rx) = oneshot::channel();
        self.pending.insert(id.clone(), rx);
        resources.runtime.spawn(async move {
            let mut delay = 1;
            loop {
                let result = async {
                    // Serialize settlement and quote calculation in the world process.
                    let _guard = market.lock().await;
                    op.now = chrono::Utc::now().timestamp();
                    let prices = store.prices(op.now - WINDOW_SECONDS, op.now).await?;
                    let sales: Vec<_> = prices
                        .into_iter()
                        .map(|unit_price| Sale {
                            item: "potion",
                            unit_price,
                            sold_at: op.now,
                        })
                        .collect();
                    let band = trade_band("potion", op.now, &sales);
                    let wallet = if op.kind == "browse" {
                        let mut wallet = store.wallet(&id).await?;
                        wallet.crystals = state.crystals;
                        wallet.potions = state.potions;
                        wallet
                    } else {
                        store.exchange(&id, state.clone(), op.clone(), band).await?
                    };
                    let offers = store
                        .offers(&id, &wallet.clan, offset)
                        .await?
                        .into_iter()
                        .map(|v| Offer {
                            key: v.offer_id,
                            price: v.price,
                            mine: v.seller == id,
                            clan_only: !v.clan.is_empty(),
                        })
                        .collect();
                    let view = TownView {
                        sheet: default(),
                        message: wallet.outcome.clone(),
                        offers,
                        band,
                        clan: wallet.clan.clone(),
                        charm: wallet.charm,
                        earned: wallet.earned,
                    };
                    Ok::<_, toph_persistence::StoreError>((wallet, view))
                }
                .await;
                match result {
                    Ok(reply) => {
                        let _ = tx.send(reply);
                        break;
                    }
                    Err(toph_persistence::StoreError::NotFound) => break,
                    Err(error) => {
                        tracing::warn!(%error,"exchange pending confirmation");
                        if tx.is_closed() {
                            break;
                        }
                        tokio::time::sleep(Duration::from_secs(delay)).await;
                        delay = (delay * 2).min(30);
                    }
                }
            }
        });
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn process(
    resources: Res<ServerResources>,
    timeline: Res<LocalTimeline>,
    saves: Res<Saves>,
    mut orders: ResMut<Orders>,
    mut parties: ResMut<Parties>,
    mut requests: Query<
        (Entity, &mut MessageReceiver<TownRequest>),
        (With<ClientOf>, With<Connected>),
    >,
    mut players: Query<(
        Entity,
        &mut PlayerSession,
        &PlayerIdentity,
        &Position,
        &PlayerVitals,
        &mut PlayerProgress,
    )>,
    mut senders: Query<&mut MessageSender<GameEvent>, With<ClientOf>>,
) {
    let tick = now_tick(&timeline);
    if !orders.pending.is_empty() {
        for (_, mut session, _, _, hp, mut bag) in &mut players {
            let id = &session.character_id;
            if orders.pending.get(id).is_some_and(|rx| rx.is_terminated()) {
                orders.pending.remove(id);
                continue;
            }
            if let Some(rx) = orders.pending.get_mut(id)
                && let Ok((wallet, mut view)) = rx.try_recv()
            {
                orders.pending.remove(id);
                bag.crystals = wallet.crystals;
                bag.potions = wallet.potions;
                session.clan = wallet.clan;
                session.charm = wallet.charm;
                let stats = session.combat_stats(hp.level, tick);
                view.sheet = toph_game_protocol::CharacterSheet {
                    level: hp.level,
                    skill: session.skill.name.into(),
                    cost: stats.mana_cost,
                    cooldown_secs: session.skill.cooldown,
                    physical_attack: stats.physical_attack,
                    magic_attack: stats.magic_attack,
                    physical_defense: stats.physical_defense,
                    magic_defense: stats.magic_defense,
                };
                if let Ok(mut sender) = senders.get_mut(session.client) {
                    sender.send::<GameChannel>(GameEvent::Town(view));
                }
            }
        }
    }
    let mut incoming = Vec::new();
    orders
        .waiting
        .retain(|client, _| requests.contains(*client));
    for (client, mut receiver) in &mut requests {
        if let Some(queued) = orders.waiting.remove(&client) {
            incoming.push((client, queued));
            receiver.receive().for_each(drop);
            continue;
        }
        let mut events = receiver.receive();
        if let Some(req) = events.next() {
            incoming.push((client, req));
        }
        events.for_each(drop);
    }
    if incoming.is_empty() && tick < orders.next_sync {
        return;
    }
    orders.next_sync = tick + u64::from(TICK_HZ);
    let members: HashMap<_, _> = players
        .iter()
        .map(|(entity, s, identity, pos, ..)| {
            (
                entity,
                Member {
                    client: s.client,
                    id: s.character_id.clone(),
                    name: identity.name.clone(),
                    realm: s.realm.clone(),
                    clan: s.clan.clone(),
                    position: *pos,
                },
            )
        })
        .collect();
    parties.sync(tick, &members, &mut senders);
    for (client, req) in incoming {
        let Some((&entity, me)) = members.iter().find(|(_, m)| m.client == client) else {
            continue;
        };
        let Ok((_, mut session, _, _, hp, bag)) = players.get_mut(entity) else {
            continue;
        };
        if hp.alive && saves.busy(&me.id) {
            orders.waiting.insert(client, req);
            continue;
        }
        if !hp.alive || tick < session.next_request || orders.busy(&me.id) {
            notify(
                &mut senders,
                client,
                "Aguarde e tente novamente",
                NoticeTone::Info,
            );
            continue;
        }
        session.next_request = tick + 12;
        let mut op = Order {
            lease: session.lease.clone(),
            sequence: (tick * 2 + 1) as i64,
            nonce: uuid::Uuid::new_v4().to_string(),
            ..default()
        };
        let mut offset = 0;
        op.kind = match req {
            TownRequest::Browse(page) => {
                offset = page.saturating_mul(10);
                "browse"
            }
            TownRequest::ToggleCharm => "charm",
            TownRequest::Collect => "collect",
            TownRequest::Buy(id) if id.len() == 36 => {
                op.offer = id;
                "buy"
            }
            TownRequest::Cancel(id) if id.len() == 36 => {
                op.offer = id;
                "cancel"
            }
            TownRequest::List { price, recipient } if (1..=1_000_000).contains(&price) => {
                op.price = price;
                if let Some(id) = recipient {
                    if !members.values().any(|m| {
                        m.id == id
                            && m.id != me.id
                            && !me.clan.is_empty()
                            && me.clan == m.clan
                            && me.realm == m.realm
                            && me.position.distance(m.position) <= 15.
                    }) {
                        notify(
                            &mut senders,
                            client,
                            "Escolha alguém do clã a até 15 m",
                            NoticeTone::Info,
                        );
                        continue;
                    }
                    op.recipient = id;
                    "trade"
                } else {
                    "list"
                }
            }
            TownRequest::LeaveClan => "leave",
            TownRequest::FoundClan => "found",
            TownRequest::LeaveParty => {
                parties.leave(entity);
                continue;
            }
            TownRequest::Accept => {
                let Some((inviter, clan)) = parties.accept(entity, &members) else {
                    continue;
                };
                op.inviter = inviter;
                op.clan = clan;
                "join"
            }
            TownRequest::Invite { character, clan } => {
                let sent = members.iter().any(|(id, m)| {
                    m.id == character
                        && me.realm == m.realm
                        && (!clan || (!me.clan.is_empty() && m.clan.is_empty()))
                        && me.position.distance(m.position) <= 15.
                        && parties.invite(entity, *id, clan.then(|| me.clan.clone()), tick)
                });
                notify(
                    &mut senders,
                    client,
                    if sent {
                        "Convite enviado"
                    } else {
                        "Convite indisponível"
                    },
                    NoticeTone::Info,
                );
                continue;
            }
            _ => continue,
        }
        .into();
        orders.submit(
            &resources,
            me.id.clone(),
            progress_from(hp, &bag),
            op,
            offset,
        );
    }
    parties.sync(tick, &members, &mut senders);
}
