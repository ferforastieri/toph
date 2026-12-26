use super::*;
use toph_game_core::{ClanAction, ClanRank, TownRequest};

#[derive(Component, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Tab {
    #[default]
    Market,
    Social,
    Roster,
}

fn crystals(amount: i64) -> String {
    let unit = if amount == 1 { "cristal" } else { "cristais" };
    format!("{amount} {unit}")
}

fn title(rank: ClanRank) -> &'static str {
    match rank {
        ClanRank::Leader => "Líder",
        ClanRank::Officer => "Oficial",
        ClanRank::Member => "Membro",
    }
}

#[derive(Resource, Default)]
pub(super) struct Panel {
    pub open: bool,
    price: i64,
    index: usize,
    page: u32,
    neighbour: usize,
    target: String,
    tab: Tab,
    peer: usize,
    confirmation: Option<(ClanAction, String, String)>,
}
#[derive(Component)]
pub(super) struct Town;
#[derive(Component)]
pub(super) struct Summary;
#[derive(Component, Clone, Copy)]
pub(super) enum Choice {
    Price(i64),
    Offer(bool),
    Reload,
    Buy,
    List(bool),
    Collect,
    Charm,
    Clan,
    Invite(bool),
    Accept,
    Leave,
    Next,
    Show(Tab),
    Peer(bool),
    Manage(ClanAction),
    Close,
}

pub(super) fn open(_: On<Activate>, mut panel: ResMut<Panel>, mut session: ResMut<SessionState>) {
    *panel = Panel {
        open: true,
        price: 1,
        ..default()
    };
    session.request = Some(TownRequest::Browse(0));
}
fn activate(
    event: On<Activate>,
    items: Query<&Choice>,
    mut panel: ResMut<Panel>,
    mut session: ResMut<SessionState>,
) {
    let Ok(&choice) = items.get(event.entity) else {
        return;
    };
    let previous = panel.confirmation.take();
    let view = &session.town;
    let request = match choice {
        Choice::Close => {
            panel.open = false;
            return;
        }
        Choice::Show(tab) => {
            panel.tab = tab;
            panel.index = 0;
            panel.page = 0;
            panel.peer = 0;
            if tab == Tab::Roster {
                TownRequest::ClanPage(0)
            } else {
                TownRequest::Browse(0)
            }
        }
        Choice::Peer(next) => {
            if next && panel.peer + 1 < view.peers.len() {
                panel.peer += 1;
                return;
            }
            if !next && panel.peer > 0 {
                panel.peer -= 1;
                return;
            }
            let page = if next && view.peers.len() == 5 {
                view.roster_page.saturating_add(1)
            } else if !next {
                view.roster_page.saturating_sub(1)
            } else {
                0
            };
            panel.peer = 0;
            TownRequest::ClanPage(page)
        }
        Choice::Manage(action) => {
            let Some(peer) = view.peers.get(panel.peer) else {
                return;
            };
            if !view.rank.may_manage(peer.rank, action) {
                return;
            }
            let key = (action, view.clan.clone(), peer.character.clone());
            if matches!(action, ClanAction::Transfer | ClanAction::Remove)
                && previous.as_ref() != Some(&key)
            {
                panel.confirmation = Some(key);
                return;
            }
            panel.peer = 0;
            TownRequest::ManageClan {
                action,
                clan: key.1,
                character: key.2,
            }
        }
        Choice::Next => {
            panel.neighbour = panel.neighbour.wrapping_add(1);
            return;
        }
        Choice::Price(delta) => {
            panel.price = (panel.price + delta).clamp(1, 1_000_000);
            return;
        }
        Choice::Offer(next) => {
            let len = session.town.offers.len();
            if next && panel.index + 1 < len {
                panel.index += 1;
                return;
            }
            if !next && panel.index > 0 {
                panel.index -= 1;
                return;
            }
            if next && len == 10 {
                panel.page += 1;
            } else if !next && panel.page > 0 {
                panel.page -= 1;
            } else {
                panel.page = 0;
            }
            panel.index = 0;
            TownRequest::Browse(panel.page)
        }
        Choice::Reload => {
            panel.index = 0;
            panel.page = 0;
            TownRequest::Browse(0)
        }
        Choice::Buy => {
            let Some(o) = session.town.offers.get(panel.index) else {
                return;
            };
            panel.index = 0;
            panel.page = 0;
            if o.mine {
                TownRequest::Cancel(o.key.clone())
            } else {
                TownRequest::Buy(o.key.clone())
            }
        }
        Choice::Collect => TownRequest::Collect,
        Choice::Charm => TownRequest::ToggleCharm,
        Choice::List(direct) => TownRequest::List {
            price: panel.price,
            recipient: direct.then(|| panel.target.clone()),
        },
        Choice::Clan => {
            if session.town.clan.is_empty() {
                TownRequest::FoundClan
            } else {
                TownRequest::LeaveClan
            }
        }
        Choice::Invite(clan) => TownRequest::Invite {
            character: panel.target.clone(),
            clan,
        },
        Choice::Accept => TownRequest::Accept,
        Choice::Leave => TownRequest::LeaveParty,
    };
    session.request = Some(request);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn refresh(
    stats: Res<toph_game_core::NetStats>,
    mut panel: ResMut<Panel>,
    settings: Res<GameSettings>,
    session: Res<SessionState>,
    mut roots: Query<&mut Visibility, With<Town>>,
    mut tabs: Query<(&Tab, &mut Node), Without<Choice>>,
    mut choices: Query<(&Choice, &Children, &mut Node)>,
    mut labels: Query<&mut Text, Without<Summary>>,
    mut summary: Query<&mut Text, With<Summary>>,
    players: Query<(&PlayerIdentity, &Position)>,
) {
    if !settings.menu_open || session.phase != SessionPhase::Playing {
        panel.open = false;
    }
    for mut root in &mut roots {
        *root = if panel.open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if !panel.open {
        return;
    }
    for (tab, mut node) in &mut tabs {
        node.display = if *tab == panel.tab {
            Display::Flex
        } else {
            Display::None
        };
    }
    let Some(auth) = &session.auth else { return };
    let bag = session.progress;
    let view = &session.town;
    let peer = view.peers.get(panel.peer);
    for (choice, children, mut node) in &mut choices {
        let visible = match choice {
            Choice::Manage(action) => peer.is_some_and(|m| view.rank.may_manage(m.rank, *action)),
            Choice::Invite(true) => !view.clan.is_empty() && view.rank != ClanRank::Member,
            Choice::List(true) => !view.clan.is_empty(),
            Choice::Charm => panel.tab == Tab::Market,
            _ => true,
        };
        node.display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        let title = match choice {
            Choice::Buy => match view.offers.get(panel.index) {
                Some(o) if o.mine => "Retirar anúncio",
                Some(_) => "Comprar poção",
                None => "Sem ofertas",
            },
            Choice::Clan => {
                if view.clan.is_empty() {
                    "Criar clã"
                } else {
                    "Sair do clã"
                }
            }
            Choice::Charm => {
                if view.charm {
                    "Guardar amuleto"
                } else {
                    "Equipar amuleto"
                }
            }
            _ => continue,
        };
        if let Some(child) = children.first()
            && let Ok(mut text) = labels.get_mut(*child)
            && text.0 != title
        {
            text.0 = title.into();
        }
    }
    let detail = if panel.tab == Tab::Roster {
        if view.clan.is_empty() {
            "Crie um clã ou aceite um convite na aba Grupo.".to_owned()
        } else {
            let selected = peer
                .map(|m| format!("{} • {}", m.name, title(m.rank)))
                .unwrap_or_else(|| "Sem outros membros nesta página".into());
            let confirm = match &panel.confirmation {
                Some((ClanAction::Remove, ..)) => "Toque em Remover de novo para confirmar.",
                Some((ClanAction::Transfer, ..)) => {
                    "Toque em Transferir de novo para ceder a liderança."
                }
                _ => "Use as setas para selecionar um integrante.",
            };
            format!(
                "Seu cargo: {} • Página {}\n{selected}\n{confirm}",
                title(view.rank),
                view.roster_page.saturating_add(1)
            )
        }
    } else if panel.tab == Tab::Social {
        let mut nearby = Vec::new();
        if let Some((_, here)) = players
            .iter()
            .find(|(p, _)| p.character_id == auth.character_id)
        {
            for (p, pos) in &players {
                if p.character_id != auth.character_id && here.distance(*pos) <= 15. {
                    nearby.push((p.character_id.clone(), p.name.clone()));
                }
            }
        }
        nearby.sort();
        nearby.dedup();
        let (target, name) = nearby
            .get(panel.neighbour % nearby.len().max(1))
            .cloned()
            .unwrap_or_else(|| (String::new(), "ninguém a 15 m".into()));
        panel.target = target;
        format!(
            "Clã: {}   •   Grupo: {}\nPor perto: {name}\nTroca: 1 poção por {}\nConvite: {}",
            view.clan.get(..8).unwrap_or("sem clã"),
            if session.party.is_empty() {
                "sem grupo".into()
            } else {
                session.party.join(", ")
            },
            crystals(panel.price),
            if session.invitation.is_empty() {
                "nenhum"
            } else {
                &session.invitation
            }
        )
    } else {
        let offer = view
            .offers
            .get(panel.index)
            .map(|o| {
                format!(
                    "{} • {} • {}",
                    if o.clan_only { "Clã" } else { "Mercado" },
                    crystals(o.price),
                    if o.mine { "seu anúncio" } else { "à venda" }
                )
            })
            .unwrap_or_else(|| "Sem oferta selecionada".into());
        let band = view
            .band
            .map(|(l, h)| format!("{l} a {h}"))
            .unwrap_or_else(|| "sem histórico".into());
        format!(
            "{offer}\nPreço por poção: {}   •   Clã: {band}\nA receber: {}",
            panel.price,
            crystals(view.earned)
        )
    };
    let sheet = &view.sheet;
    let attributes = if sheet.level == 0 {
        "Carregando ficha…".into()
    } else {
        format!(
            "Nv. {} • XP {} / {} • {} ({} MP, {} s)\nAtaque: {} / {} • Defesa: {} / {} (fís. / mág.)",
            sheet.level,
            bag.xp,
            bag.xp_next,
            sheet.skill,
            sheet.cost,
            sheet.cooldown_secs,
            sheet.physical_attack,
            sheet.magic_attack,
            sheet.physical_defense,
            sheet.magic_defense
        )
    };
    for mut text in &mut summary {
        text.0 = format!(
            "{} • {} • {} {}\n{}\nAmuleto (+{} DEF): {}\n{detail}\n{}",
            auth.name,
            crystals(bag.crystals),
            bag.potions,
            if bag.potions == 1 {
                "poção"
            } else {
                "poções"
            },
            attributes,
            sheet.charm_defense,
            if view.charm { "equipado" } else { "na bolsa" },
            view.message
        );
        if panel.tab == Tab::Market && sheet.level > 0 {
            text.0.push_str(&format!(
                "\n{} • Poção: +{} PV",
                sheet.effect, sheet.potion_heal
            ));
        }
        if panel.tab == Tab::Social {
            text.0.push_str(&format!("\n{:.0} ms/quadro · variação {:.0} ms · pico {} µs\nTX/RX {} / {} pacotes · perdas {} de {} · {} ticks refeitos",stats.frame_ms,stats.jitter_ms,stats.peak_tick_us,stats.sent,stats.received,stats.lost,stats.acked+stats.lost,stats.corrected_ticks));
        }
    }
}

fn buttons(parent: &mut Spawner<'_>, tab: Option<Tab>, buttons: &[(&str, Choice, f32)]) {
    let mut row = parent.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(5.),
        row_gap: px(5.),
        ..default()
    });
    if let Some(value) = tab {
        row.insert(value);
    }
    row.with_children(|row| {
        for &(title, cmd, w) in buttons {
            ui_button(row, title, w, 34., false)
                .insert(cmd)
                .observe(activate);
        }
    });
}

pub(super) fn window(root: &mut Spawner<'_>) {
    use Choice::*;
    root.spawn((
        Town,
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100.),
            height: percent(100.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.01, 0.04, 0.04, 0.78)),
    ))
    .with_children(|root| {
        let mut node = panel_node(530.);
        node.max_width = percent(98.);
        root.spawn((
            node,
            BackgroundColor(theme::PANEL),
            BorderColor::all(theme::GOLD),
        ))
        .with_children(|card| {
            buttons(
                card,
                None,
                &[
                    ("Mercado", Show(Tab::Market), 86.),
                    ("Grupo", Show(Tab::Social), 70.),
                    ("Clã", Show(Tab::Roster), 56.),
                    ("Voltar", Close, 68.),
                ],
            );
            card.spawn((Summary, label("", 14., theme::PARCHMENT)));
            buttons(
                card,
                Some(Tab::Market),
                &[
                    ("<", Offer(false), 35.),
                    (">", Offer(true), 35.),
                    ("Atualizar", Reload, 85.),
                    ("Comprar / Retirar", Buy, 152.),
                    ("Receber", Collect, 82.),
                ],
            );
            buttons(
                card,
                Some(Tab::Market),
                &[
                    ("-10", Price(-10), 46.),
                    ("-1", Price(-1), 42.),
                    ("+1", Price(1), 42.),
                    ("+10", Price(10), 46.),
                    ("Anunciar", List(false), 88.),
                ],
            );
            buttons(
                card,
                Some(Tab::Social),
                &[
                    ("Próximo", Next, 85.),
                    ("Convidar ao clã", Invite(true), 142.),
                    ("Ao grupo", Invite(false), 90.),
                    ("Aceitar", Accept, 82.),
                ],
            );
            buttons(
                card,
                Some(Tab::Social),
                &[
                    ("Criar / Sair do clã", Clan, 152.),
                    ("Sair do grupo", Leave, 128.),
                    ("Oferecer poção", List(true), 142.),
                ],
            );
            buttons(
                card,
                Some(Tab::Roster),
                &[
                    ("<", Peer(false), 38.),
                    (">", Peer(true), 38.),
                    ("Atualizar", Show(Tab::Roster), 88.),
                ],
            );
            buttons(
                card,
                Some(Tab::Roster),
                &[
                    ("Promover", Manage(ClanAction::Promote), 92.),
                    ("Rebaixar", Manage(ClanAction::Demote), 92.),
                    ("Remover", Manage(ClanAction::Remove), 92.),
                    ("Transferir", Manage(ClanAction::Transfer), 96.),
                ],
            );
            buttons(
                card,
                Some(Tab::Market),
                &[("Equipar / guardar amuleto", Charm, 218.)],
            );
        });
    });
}
