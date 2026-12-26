use super::*;

pub(super) fn spawn_player(
    commands: &mut Commands,
    resources: &ServerResources,
    loaded: &LoadedCharacter,
    grid: &Grid,
    client: Entity,
    peer_id: PeerId,
    tick: u64,
) -> AuthSuccess {
    let hz = u64::from(resources.config.tick_rate_hz.max(1));
    let stats = loaded.stats.at_level(loaded.progress.level);
    let max_hp = stats.max_hp.clamp(1, i64::from(i32::MAX)) as i32;
    let max_mana = stats.max_mana.clamp(1, i64::from(i32::MAX)) as i32;
    let hp = ((loaded.progress.hp_percent * i64::from(max_hp)) / 100)
        .clamp(i64::from(loaded.progress.hp_percent > 0), i64::from(max_hp)) as i32;
    let mana = ((loaded.progress.mana_percent * i64::from(max_mana)) / 100)
        .clamp(0, i64::from(max_mana)) as i32;
    let alive = hp > 0;
    let level = loaded.progress.level.clamp(1, i64::from(MAX_LEVEL)) as i32;
    let xp = loaded.progress.xp;
    let xp_next = xp_threshold(level);
    let vitals = PlayerVitals {
        level,
        hp,
        max_hp,
        mana,
        max_mana,
        alive,
    };
    let private = PlayerProgress {
        xp,
        xp_next,
        crystals: loaded.progress.crystals,
        potions: loaded.progress.potions,
    };
    let action = PlayerAction::default();
    let session = PlayerSession {
        lease: loaded.lease.clone(),
        leased_at: loaded.leased_at,
        peer_id,
        client,
        realm: loaded.realm.clone(),
        character_id: loaded.character_id.clone(),
        base_stats: loaded.stats,
        clan: loaded.clan.clone(),
        charm: loaded.charm,
        next_request: 0,
        next_attack_tick: 0,
        skill: toph_game_data::skills::starter(&loaded.archetype).expect("validated class"),
        next_skill: 0,
        guard: (0, 0),
        inspired: (0, 0),
        recover_tick: if alive {
            0
        } else {
            tick + PLAYER_RESPAWN_SECS * hz
        },
        next_regen_tick: tick + hz,
        action_until_tick: 0,
        action_seq: 0,
    };
    commands.spawn((
        grid.location(loaded.position),
        pvp::Combatant::default(),
        loaded.position,
        PlayerIdentity {
            character_id: loaded.character_id.clone(),
            name: loaded.name.clone(),
            archetype: loaded.archetype.clone(),
        },
        vitals,
        private,
        action,
        session,
        Replicate::to_clients(NetworkTarget::All),
        PredictionTarget::to_clients(NetworkTarget::Single(peer_id)),
        InterpolationTarget::to_clients(NetworkTarget::AllExceptSingle(peer_id)),
        ControlledBy {
            owner: client,
            lifetime: Lifetime::Persistent,
        },
    ));
    AuthSuccess {
        character_id: loaded.character_id.clone(),
        name: loaded.name.clone(),
        archetype: loaded.archetype.clone(),
        world_id: resources.world.id.clone(),
        world_name: resources.world.name.clone(),
        server_time_tick: tick,
        tick_rate_hz: resources.config.tick_rate_hz,
        position: loaded.position,
        level,
        hp,
        max_hp,
        mana,
        max_mana,
    }
}

pub(super) fn move_players(
    resources: Res<ServerResources>,
    mut players: Query<(&mut Position, &ActionState<PlayerInput>, &PlayerVitals)>,
) {
    for (mut position, input, vitals) in &mut players {
        if !vitals.alive {
            continue;
        }
        apply_player_input(&resources.world, &mut position, &input.0, vitals.level);
    }
}

impl PlayerSession {
    pub(super) fn combat_stats(&self, level: i32, tick: u64) -> Stats {
        let mut stats = self.base_stats.at_level(i64::from(level));
        if tick < self.guard.0 {
            stats.damage_reduction = (stats.damage_reduction + self.guard.1).min(95);
        }
        if tick < self.inspired.0 {
            stats.damage_boost += self.inspired.1;
        }
        if self.charm {
            stats.physical_defense += items::CHARM_DEFENSE;
            stats.magic_defense += items::CHARM_DEFENSE;
        }
        stats
    }
}
