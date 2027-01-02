//! La fanfare quand un boss est battu. Au dernier coup, la musique du combat
//! s'efface ; la fanfare eclate quand il disparait ; puis la musique du niveau
//! revient doucement. Les airs viennent de generate_music.py.
//!
//! Elle baisse aussi un instant quand il prend un coup, ou trouve une grosse
//! piece : on n'entend plus que ca.
//!
//! Quelques pas avant l'arene d'un boss, elle se tait, et les bruits du monde
//! avec elle (voir backdrop.rs) : on n'entend plus que ses propres pas.
//!
//! Et au dernier coup d'un boss, plus aucun son jusqu'a son explosion (voir
//! `HitStop`, times.rs).

use bevy::{audio::PlaybackMode, prelude::*};

use crate::{
    achievements::Feat,
    boss::Kind,
    game::{Game, Status},
    level::Level,
    menu::AppState,
    player::Player,
    settings::Settings,
    sound::{Sfx, volume},
    times::HitStop,
};

/// Celle qui joue. Elle disparait avec la derniere note.
#[derive(Component)]
pub struct Fanfare;

/// La musique laisse la place.
#[derive(Resource)]
pub struct Hush {
    /// Sa force a cote d'une fanfare, de 0 a 1.
    fanfare: f32,
    /// Sa force dans un creux, de `LOW` a 1.
    dip: f32,
    /// Ce creux dure encore ce temps-la.
    held: f32,
    /// Ce qu'on entend encore du monde devant un boss, de 0 a 1.
    eve: f32,
}

impl Default for Hush {
    fn default() -> Self {
        Self {
            fanfare: 1.0,
            dip: 1.0,
            held: 0.0,
            eve: 1.0,
        }
    }
}

/// Ce qu'il en reste au fond d'un creux : on la devine encore.
const LOW: f32 = 0.25;
/// Elle y tombe d'un coup, et en remonte doucement, en secondes.
const DROP: f32 = 0.06;
const CLIMB: f32 = 0.9;

/// Le temps que dure le creux de ce bruit, s'il en merite un : un coup, qui lui
/// coute une vie ou sa protection, ou la petite fete d'une grosse piece.
fn dip_of(sfx: Sfx) -> Option<f32> {
    match sfx {
        Sfx::Hurt | Sfx::Unshield | Sfx::Yelp => Some(0.45),
        Sfx::Medal => Some(0.9),
        _ => None,
    }
}

/// Le temps que met la musique a s'effacer, puis a revenir, en secondes.
const FALL: f32 = 0.4;
const RISE: f32 = 2.0;
/// Apparu tout pres d'un boss, ou reparti d'un coup : jamais plus vite que ca.
const HUSH: f32 = 0.8;

impl Hush {
    /// La force de la musique, de 0 a 1.
    pub fn level(&self) -> f32 {
        self.fanfare * self.dip * self.eve
    }

    /// Celle des bruits du monde.
    pub fn world(&self) -> f32 {
        self.eve
    }

    /// Glisse vers ce qu'on doit entendre du monde.
    fn approach(&mut self, wanted: f32, dt: f32) {
        let change = dt / HUSH;
        self.eve += (wanted - self.eve).clamp(-change, change);
    }

    fn advance(&mut self, quiet: bool, dt: f32) {
        let change = if quiet { -dt / FALL } else { dt / RISE };
        self.fanfare = (self.fanfare + change).clamp(0.0, 1.0);
    }

    /// Un creux commence. Deux a la fois n'en font qu'un, le plus long.
    fn dip(&mut self, seconds: f32) {
        self.held = self.held.max(seconds);
    }

    fn rise(&mut self, dt: f32) {
        let depth = 1.0 - LOW;
        let change = if self.held > 0.0 {
            -depth * dt / DROP
        } else {
            depth * dt / CLIMB
        };
        self.dip = (self.dip + change).clamp(LOW, 1.0);
        self.held = (self.held - dt).max(0.0);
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
            .add_systems(Update, (celebrate, conduct, duck).chain())
            // Apres Bevy, qui lance les sons dans PostUpdate.
            .add_systems(Last, hold_breath);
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
        hush.fanfare = 1.0;
    } else if !paused {
        hush.advance(falls || sounds, time.delta_secs());
    }
}

/// Le calme avant un boss. Lance par sound.rs, avant le choix de la musique.
pub fn hold_still(
    time: Res<Time<Real>>,
    state: Res<State<AppState>>,
    level: Option<Res<Level>>,
    hero: Option<Single<(&Transform, &Player)>>,
    mut hush: ResMut<Hush>,
) {
    if *state.get() == AppState::Paused {
        return;
    }
    let (Some(level), Some(hero), AppState::Playing) = (level, hero, state.get()) else {
        hush.eve = 1.0;
        return;
    };
    let (place, player) = *hero;
    // Touche, il traverse le decor en tombant.
    if player.death.is_some() {
        return;
    }
    let place = place.translation.truncate();
    match &level.boss {
        // Le combat eclate d'un coup.
        Some(boss) if boss.is_fighting() => hush.eve = 1.0,
        // Un souterrain qui passe sous ses pieds garde ses bruits.
        Some(boss) if !level.in_cellar(place, false) => {
            hush.approach(boss.calm_before(place.x), time.delta_secs());
        }
        _ => hush.approach(1.0, time.delta_secs()),
    }
}

/// Le dernier coup : tout se tait, meme ce qui commence pendant ce temps. Les
/// boucles et la musique reprennent ensuite, pas la fin d'un vieux bruit.
fn hold_breath(
    state: Res<State<AppState>>,
    stop: Res<HitStop>,
    mut plain: Query<(&mut AudioSink, &PlaybackSettings)>,
    mut placed: Query<(&mut SpatialAudioSink, &PlaybackSettings)>,
    mut held: Local<bool>,
) {
    // En pause, les menus gardent leurs bruits.
    let silent = *state.get() == AppState::Playing && stop.is_silent();
    if !silent && !*held {
        return;
    }
    *held = silent;
    let back = |settings: &PlaybackSettings| !matches!(settings.mode, PlaybackMode::Despawn);
    for (mut sink, settings) in &mut plain {
        if silent {
            sink.mute();
        } else if back(settings) {
            sink.unmute();
        }
    }
    for (mut sink, settings) in &mut placed {
        if silent {
            sink.mute();
        } else if back(settings) {
            sink.unmute();
        }
    }
}

/// La musique baisse sous les grands moments. Pas dans les menus, ou la meme
/// petite fete accompagne les comptes.
fn duck(
    time: Res<Time<Real>>,
    state: Res<State<AppState>>,
    mut sounds: MessageReader<Sfx>,
    mut hush: ResMut<Hush>,
) {
    if *state.get() == AppState::Paused {
        return;
    }
    let playing = *state.get() == AppState::Playing;
    for seconds in sounds.read().filter_map(|&sfx| dip_of(sfx)) {
        if playing {
            hush.dip(seconds);
        }
    }
    hush.rise(time.delta_secs());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{level::Levels, physics::TILE, player::RUN_SPEED};
    use bevy::{audio::Decodable, ecs::system::RunSystemOnce};

    #[test]
    fn the_music_makes_room_then_comes_back() {
        let mut hush = Hush::default();
        let dt = 1.0 / 60.0;
        (0..30).for_each(|_| hush.advance(true, dt));
        assert_eq!(hush.level(), 0.0);
        (0..60).for_each(|_| hush.advance(false, dt));
        assert!((hush.level() - 0.5).abs() < 0.01);
        (0..70).for_each(|_| hush.advance(false, dt));
        assert_eq!(hush.level(), 1.0);
    }

    #[test]
    fn a_hit_or_a_big_coin_dips_the_music() {
        let dt = 1.0 / 60.0;
        let wait = |hush: &mut Hush, seconds: f32| {
            (0..(seconds / dt) as usize).for_each(|_| hush.rise(dt));
        };
        let mut hush = Hush::default();
        hush.dip(dip_of(Sfx::Hurt).unwrap());
        wait(&mut hush, 0.1);
        assert_eq!(hush.level(), LOW);
        wait(&mut hush, 0.3);
        assert_eq!(hush.level(), LOW);
        wait(&mut hush, 0.5);
        assert!(hush.level() > LOW && hush.level() < 1.0);
        wait(&mut hush, 1.0);
        assert_eq!(hush.level(), 1.0);
        // Un coup pendant la fete ne la raccourcit pas.
        hush.dip(dip_of(Sfx::Medal).unwrap());
        hush.dip(dip_of(Sfx::Hurt).unwrap());
        wait(&mut hush, 0.8);
        assert_eq!(hush.level(), LOW);
        // Pas pour ce qui arrive sans arret.
        for sfx in [Sfx::Coin, Sfx::Jump, Sfx::Stomp, Sfx::Gem] {
            assert_eq!(dip_of(sfx), None, "{sfx:?}");
        }
    }

    /// Dans chaque niveau a boss : il court jusqu'a la grille. On entend tout,
    /// puis de moins en moins, puis rien, et le combat rend le son.
    #[test]
    fn the_world_holds_its_breath_before_a_boss() {
        let levels = Levels::load();
        let mut bosses = 0;
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            let Some(boss) = &level.boss else { continue };
            bosses += 1;
            let (gate, floor) = (boss.entrance(), boss.doorstep().y);
            let mut world = World::new();
            let mut time = Time::<Real>::default();
            time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            world.insert_resource(time);
            world.init_resource::<Hush>();
            world.insert_resource(level);
            world.insert_resource(State::new(AppState::Playing));
            let hero = world.spawn((Player::default(), Transform::default())).id();
            let mut heard = Vec::new();
            for step in 0.. {
                let x = gate - 30.0 * TILE + step as f32 * RUN_SPEED / 60.0;
                if x > gate {
                    break;
                }
                let place = Vec3::new(x, floor, 0.0);
                world.get_mut::<Transform>(hero).unwrap().translation = place;
                world.run_system_once(hold_still).unwrap();
                heard.push(world.resource::<Hush>().level());
            }
            assert_eq!(heard[0], 1.0, "niveau {number}");
            assert!(heard.windows(2).all(|pair| pair[1] <= pair[0]));
            let silent = heard.iter().filter(|&&heard| heard == 0.0).count();
            assert!((45..75).contains(&silent), "niveau {number} : {silent}");
            // Il entre : le boss se reveille.
            let inside = Vec2::new(gate + 3.0 * TILE, floor);
            let mut level = world.resource_mut::<Level>();
            _ = level.boss.as_mut().unwrap().act(inside, 1.0 / 60.0);
            world.run_system_once(hold_still).unwrap();
            assert_eq!(world.resource::<Hush>().level(), 1.0);
        }
        assert!(bosses >= 6, "{bosses}");
    }

    /// Dans le niveau, pas dans les menus.
    #[test]
    fn menus_do_not_dip() {
        for (state, dips) in [(AppState::Playing, true), (AppState::Transition, false)] {
            let mut world = World::new();
            world.init_resource::<Messages<Sfx>>();
            world.init_resource::<Time<Real>>();
            world.init_resource::<Hush>();
            world.insert_resource(State::new(state));
            world.write_message(Sfx::Medal);
            world.run_system_once(duck).unwrap();
            assert_eq!(world.resource::<Hush>().held > 0.0, dips);
        }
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
