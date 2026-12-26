use super::*;

pub(super) fn build_animations(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let clips = [
        (36, "idle"),    // Idle
        (72, "walk"),    // Walking_A
        (48, "run"),     // Running_A
        (1, "attack"),   // 1H_Melee_Attack_Slice_Diagonal
        (61, "skill"),   // Spellcast_Raise
        (34, "hit"),     // Hit_A
        (23, "die"),     // Death_A
        (37, "collect"), // Interact
        (71, "drink"),   // Use_Item
        (22, "levelup"), // Cheer
    ];
    let handles: Vec<_> = clips
        .iter()
        .map(|(index, _)| asset_server.load(gltf_animation(HERO_MODEL, *index)))
        .collect();
    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let nodes: Vec<AnimationNodeIndex> = graph.add_clips(handles, 1.0, root).collect();
    let animations = KnightAnimations {
        graph: graphs.add(graph),
        idle: nodes[0],
        walk: nodes[1],
        run: nodes[2],
        attack: nodes[3],
        skill: nodes[4],
        hit: nodes[5],
        die: nodes[6],
        collect: nodes[7],
        drink: nodes[8],
        levelup: nodes[9],
    };
    commands.insert_resource(animations);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn bind_animation_player(
    scene_ready: On<WorldInstanceReady>,
    scenes: Query<&HeroScene>,
    mut commands: Commands,
    animations: Res<KnightAnimations>,
    visuals: Res<VisualAssets>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
    mut materials: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    let Ok(scene) = scenes.get(scene_ready.entity) else {
        return;
    };
    for descendant in children.iter_descendants(scene_ready.entity) {
        if scene.kind == VisualKind::Mob
            && let Ok(mut material) = materials.get_mut(descendant)
        {
            material.0 = visuals.ghost_material.clone();
        }
        if let Ok(mut player) = players.get_mut(descendant) {
            let mut transitions = AnimationTransitions::new();
            transitions
                .play(&mut player, animations.idle, Duration::ZERO)
                .set_repeat(RepeatAnimation::Forever);
            commands.entity(descendant).insert((
                AnimationGraphHandle(animations.graph.clone()),
                transitions,
                BoundAnimation {
                    owner: scene.owner,
                    kind: scene.kind,
                    action_seq: u32::MAX,
                    current: AnimId::Idle,
                    one_shot: false,
                    dead: false,
                },
            ));
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn animate_characters(
    animations: Res<KnightAnimations>,
    mut bound: Query<(
        &mut AnimationPlayer,
        &mut AnimationTransitions,
        &mut BoundAnimation,
    )>,
    players: Query<(&PlayerAction, &PlayerVitals)>,
    mobs: Query<&MobHealth>,
    roots: Query<&VisualRoot>,
) {
    for (mut player, mut transitions, mut state) in &mut bound {
        let Ok(root) = roots.get(state.owner) else {
            continue;
        };
        let mut requested: Option<(AnimId, bool)> = None;
        if state.kind == VisualKind::Player {
            let Ok((action, vitals)) = players.get(state.owner) else {
                continue;
            };
            if action.kind != ActionKind::None && action.seq != state.action_seq {
                state.action_seq = action.seq;
                let id = AnimId::from(action.kind);
                requested = Some((id, true));
            } else if !vitals.alive && state.current != AnimId::Die {
                requested = Some((AnimId::Die, true));
            } else if vitals.alive && state.current == AnimId::Die {
                requested = Some((AnimId::Idle, false));
            }
        } else if let Ok(health) = mobs.get(state.owner) {
            if !health.alive && !state.dead {
                state.dead = true;
                requested = Some((AnimId::Die, true));
            } else if health.alive && state.dead {
                state.dead = false;
                requested = Some((AnimId::Idle, false));
            }
        }

        if let Some((id, one_shot)) = requested
            && let Some(index) = id.index(&animations)
        {
            let active = transitions.play(&mut player, index, Duration::from_millis(80));
            if one_shot {
                active.set_repeat(RepeatAnimation::Never);
            } else {
                active.set_repeat(RepeatAnimation::Forever).replay();
            }
            state.current = id;
            state.one_shot = one_shot;
        }

        if state.one_shot {
            let finished = state.current.index(&animations).is_none_or(|index| {
                player
                    .animation(index)
                    .is_none_or(|active| active.is_finished())
            });
            if finished {
                if state.kind == VisualKind::Player {
                    let dead = players
                        .get(state.owner)
                        .is_ok_and(|(_, vitals)| !vitals.alive);
                    if dead {
                        state.current = AnimId::Die;
                    } else {
                        state.one_shot = false;
                    }
                } else if state.dead {
                    state.current = AnimId::Die;
                } else {
                    state.one_shot = false;
                }
            }
        }

        if !state.one_shot && !state.dead && state.current != AnimId::Die {
            let desired = if root.speed > 5.3 {
                AnimId::Run
            } else if root.speed > 0.25 {
                AnimId::Walk
            } else {
                AnimId::Idle
            };
            if desired != state.current
                && let Some(index) = desired.index(&animations)
            {
                transitions
                    .play(&mut player, index, Duration::from_millis(180))
                    .set_repeat(RepeatAnimation::Forever)
                    .replay();
                state.current = desired;
            }
        }
    }
}
