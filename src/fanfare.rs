//! La fanfare quand un boss est battu. Au dernier coup, la musique du combat
//! s'efface ; la fanfare eclate quand il disparait ; puis la musique du niveau
//! revient doucement. Les airs viennent de generate_music.py.

use bevy::{audio::PlaybackMode, prelude::*};

use crate::{
    achievements::Feat,
    boss::Kind,
    game::{Game, Status},
    level::Level,
    menu::AppState,
    player::Player,
    settings::Settings,
    sound::volume,
};

/// Celle qui joue. Elle disparait avec la derniere note.
#[derive(Component)]
pub struct Fanfare;

/// La force de la musique, de 0 a 1 : elle laisse la place.
#[derive(Resource)]
pub struct Hush(pub f32);

impl Default for Hush {
    fn default() -> Self {
        Self(1.0)
    }
}

/// Le temps que met la musique a s'effacer, puis a revenir, en secondes.
const FALL: f32 = 0.4;
const RISE: f32 = 2.0;

impl Hush {
    fn advance(&mut self, quiet: bool, dt: f32) {
        let change = if quiet { -dt / FALL } else { dt / RISE };
        self.0 = (self.0 + change).clamp(0.0, 1.0);
    }
}

/// Celle de tous les boss, et celle du capitaine.
#[derive(Resource)]
struct Tunes([Handle<AudioSource>; 2]);

const FILES: [&str; 2] = ["fanfare", "fanfare_captain"];

fn tune(kind: Kind) -> usize {
    usize::from(kind == Kind::Captain)
}

pub struct FanfarePlugin;

impl Plugin for FanfarePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Hush>()
            .add_systems(Startup, load_tunes)
            .add_systems(Update, (celebrate, conduct).chain());
    }
}

fn load_tunes(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Tunes(
        FILES.map(|name| assets.load(format!("sounds/{name}.ogg"))),
    ));
}

/// Un boss vient de disparaitre.
fn celebrate(
    mut commands: Commands,
    tunes: Res<Tunes>,
    settings: Res<Settings>,
    mut feats: MessageReader<Feat>,
) {
    for feat in feats.read() {
        if let Feat::Boss(kind) = feat {
            commands.spawn((
                Fanfare,
                AudioPlayer::new(tunes.0[tune(*kind)].clone()),
                PlaybackSettings {
                    mode: PlaybackMode::Despawn,
                    volume: volume(&settings, settings.music),
                    ..default()
                },
            ));
        }
    }
}

/// Fait de la place a la fanfare, et l'arrete s'il quitte le niveau, s'il perd
/// une vie ou s'il attrape le drapeau.
#[allow(clippy::too_many_arguments)]
fn conduct(
    mut commands: Commands,
    time: Res<Time<Real>>,
    state: Res<State<AppState>>,
    game: Res<Game>,
    settings: Res<Settings>,
    level: Option<Res<Level>>,
    hero: Option<Single<&Player>>,
    fanfares: Query<(Entity, Option<&mut AudioSink>), With<Fanfare>>,
    mut hush: ResMut<Hush>,
) {
    let paused = *state.get() == AppState::Paused;
    let alive = hero.is_some_and(|hero| hero.death.is_none());
    let stays = matches!(state.get(), AppState::Playing | AppState::Paused)
        && game.status == Status::Playing
        && alive;
    let mut sounds = false;
    for (entity, sink) in fanfares {
        if !stays {
            commands.entity(entity).despawn();
            continue;
        }
        sounds = true;
        if let Some(mut sink) = sink {
            sink.set_volume(volume(&settings, settings.music));
            if paused {
                sink.pause();
            } else {
                sink.play();
            }
        }
    }
    let boss = level.as_ref().and_then(|level| level.boss.as_ref());
    let falls = stays && boss.is_some_and(|boss| boss.is_dying());
    if !stays {
        // Ailleurs, la musique est deja une autre.
        hush.0 = 1.0;
    } else if !paused {
        hush.advance(falls || sounds, time.delta_secs());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;
    use bevy::{audio::Decodable, ecs::system::RunSystemOnce};

    #[test]
    fn the_music_makes_room_then_comes_back() {
        let mut hush = Hush::default();
        let dt = 1.0 / 60.0;
        (0..30).for_each(|_| hush.advance(true, dt));
        assert_eq!(hush.0, 0.0);
        (0..60).for_each(|_| hush.advance(false, dt));
        assert!((hush.0 - 0.5).abs() < 0.01);
        (0..70).for_each(|_| hush.advance(false, dt));
        assert_eq!(hush.0, 1.0);
    }

    /// Courte : la suite du niveau attend. Et elle finit en silence.
    #[test]
    fn the_tunes_are_short_and_end_softly() {
        for name in FILES {
            let bytes = std::fs::read(format!("assets/sounds/{name}.ogg")).unwrap();
            let bytes = bytes.into();
            let sound: Vec<f32> = AudioSource { bytes }.decoder().collect();
            let seconds = sound.len() as f32 / 44100.0;
            assert!((3.0..7.0).contains(&seconds), "{name} : {seconds}");
            let end = &sound[sound.len() - 200..];
            assert!(end.iter().all(|sample| sample.abs() < 0.01), "{name}");
        }
    }

    /// Avec les vrais systemes : une fanfare par boss, qui s'arrete s'il part.
    #[test]
    fn only_a_boss_gets_one() {
        let mut world = World::new();
        world.init_resource::<Messages<Feat>>();
        world.init_resource::<Settings>();
        world.init_resource::<Time<Real>>();
        world.init_resource::<Game>();
        world.init_resource::<Hush>();
        world.insert_resource(Tunes(Default::default()));
        world.insert_resource(Level::new(Levels::load().get(4).unwrap()));
        world.insert_resource(State::new(AppState::Playing));
        world.spawn(Player::default());
        let count = |world: &mut World| {
            let mut found = world.query::<&Fanfare>();
            found.iter(world).count()
        };
        world.write_message(Feat::Enemy);
        world.run_system_once(celebrate).unwrap();
        assert_eq!(count(&mut world), 0);
        world.resource_mut::<Messages<Feat>>().clear();
        world.write_message(Feat::Boss(Kind::Scarab));
        world.run_system_once(celebrate).unwrap();
        world.run_system_once(conduct).unwrap();
        assert_eq!(count(&mut world), 1);
        world.insert_resource(State::new(AppState::LevelSelect));
        world.run_system_once(conduct).unwrap();
        assert_eq!(count(&mut world), 0);
        assert_eq!((tune(Kind::Kuro), tune(Kind::Captain)), (0, 1));
    }
}
