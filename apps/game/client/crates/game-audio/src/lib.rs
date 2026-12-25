#[cfg(target_arch = "wasm32")]
mod wasm {
    use std::time::Duration;

    use bevy::prelude::*;
    use bevy_kira_audio::prelude::*;
    use toph_game_assets::{
        AMBIENT_MUSIC, SFX_CLICK, SFX_ERROR, SFX_HEAL, SFX_HIT, SFX_LEVELUP, SFX_PICKUP, SFX_SWING,
    };
    use toph_game_core::{
        ActionKind, Controlled, GameSettings, PlayerAction, SessionPhase, SessionState, Sfx,
        SfxQueue,
    };

    #[derive(Resource)]
    struct MusicChannel;

    #[derive(Resource)]
    struct SfxChannel;

    #[derive(Resource)]
    struct AudioHandles {
        music: Handle<AudioSource>,
        swing: Handle<AudioSource>,
        hit: Handle<AudioSource>,
        pickup: Handle<AudioSource>,
        heal: Handle<AudioSource>,
        levelup: Handle<AudioSource>,
        click: Handle<AudioSource>,
        error: Handle<AudioSource>,
    }

    #[derive(Resource, Default)]
    struct AudioState {
        music_started: bool,
        last_action_seq: Option<u32>,
    }

    pub struct GameAudioPlugin;

    impl Plugin for GameAudioPlugin {
        fn build(&self, app: &mut App) {
            app.add_plugins(AudioPlugin)
                .add_audio_channel::<MusicChannel>()
                .add_audio_channel::<SfxChannel>()
                .init_resource::<AudioState>()
                .add_systems(PreStartup, load_audio_handles)
                .add_systems(
                    Update,
                    (start_music, update_music_volume, detect_actions, play_sfx).chain(),
                );
        }
    }

    fn load_audio_handles(mut commands: Commands, asset_server: Res<AssetServer>) {
        commands.insert_resource(AudioHandles {
            music: asset_server.load(AMBIENT_MUSIC),
            swing: asset_server.load(SFX_SWING),
            hit: asset_server.load(SFX_HIT),
            pickup: asset_server.load(SFX_PICKUP),
            heal: asset_server.load(SFX_HEAL),
            levelup: asset_server.load(SFX_LEVELUP),
            click: asset_server.load(SFX_CLICK),
            error: asset_server.load(SFX_ERROR),
        });
    }

    fn to_db(gain: f32) -> f32 {
        if gain <= 0.001 {
            -80.0
        } else {
            20.0 * gain.log10()
        }
    }

    fn start_music(
        session: Res<SessionState>,
        handles: Res<AudioHandles>,
        channel: Res<AudioChannel<MusicChannel>>,
        settings: Res<GameSettings>,
        mut state: ResMut<AudioState>,
    ) {
        if state.music_started || session.phase != SessionPhase::Playing {
            return;
        }
        channel
            .play(handles.music.clone())
            .looped()
            .with_volume(to_db(settings.music_gain()))
            .fade_in(AudioTween::new(
                Duration::from_secs(2),
                AudioEasing::OutPowi(2),
            ));
        state.music_started = true;
    }

    fn update_music_volume(
        settings: Res<GameSettings>,
        channel: Res<AudioChannel<MusicChannel>>,
        state: Res<AudioState>,
    ) {
        if state.music_started && settings.is_changed() {
            channel.set_volume(to_db(settings.music_gain()));
        }
    }

    fn detect_actions(
        local: Query<&PlayerAction, With<Controlled>>,
        mut state: ResMut<AudioState>,
        mut queue: ResMut<SfxQueue>,
    ) {
        let Ok(action) = local.single() else {
            return;
        };
        if state.last_action_seq == Some(action.seq) {
            return;
        }
        state.last_action_seq = Some(action.seq);
        let sfx = match action.kind {
            ActionKind::Attack | ActionKind::Skill => Sfx::Swing,
            ActionKind::Hit => Sfx::Hit,
            ActionKind::Collect => Sfx::Pickup,
            ActionKind::Drink => Sfx::Heal,
            ActionKind::LevelUp => Sfx::LevelUp,
            ActionKind::Die => Sfx::Error,
            ActionKind::None => return,
        };
        queue.push(sfx);
    }

    fn play_sfx(
        handles: Res<AudioHandles>,
        channel: Res<AudioChannel<SfxChannel>>,
        settings: Res<GameSettings>,
        mut queue: ResMut<SfxQueue>,
    ) {
        let gain = to_db(settings.sfx_gain());
        for sfx in queue.0.drain(..) {
            let handle = match sfx {
                Sfx::Click => &handles.click,
                Sfx::Swing => &handles.swing,
                Sfx::Hit => &handles.hit,
                Sfx::Pickup => &handles.pickup,
                Sfx::Heal => &handles.heal,
                Sfx::LevelUp => &handles.levelup,
                Sfx::Error => &handles.error,
            };
            channel.play(handle.clone()).with_volume(gain);
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use wasm::GameAudioPlugin;

#[cfg(not(target_arch = "wasm32"))]
pub struct GameAudioPlugin;

#[cfg(not(target_arch = "wasm32"))]
impl bevy::prelude::Plugin for GameAudioPlugin {
    fn build(&self, app: &mut bevy::prelude::App) {
        app.add_systems(bevy::prelude::Update, clear_cues);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn clear_cues(mut queue: bevy::prelude::ResMut<toph_game_core::SfxQueue>) {
    queue.0.clear();
}
