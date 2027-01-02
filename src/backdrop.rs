//! Le fond sonore de chaque monde : les oiseaux de la prairie, les gouttes de
//! la grotte, les machines de l'usine... Il passe de l'un a l'autre en douceur.
//! Les sons viennent de generate_sounds.py.

use bevy::{
    audio::{PlaybackMode, Volume},
    prelude::*,
};

use crate::{
    fanfare::Hush,
    game::{Game, Status},
    level::{Level, Theme},
    menu::AppState,
    player::Player,
    settings::Settings,
    sound::volume,
};

#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Backdrop {
    World(Theme),
    /// Un souterrain, dans n'importe quel monde.
    Cellar,
}

impl Backdrop {
    /// Chacun et son fichier dans assets/sounds/ambience/.
    const ALL: [(Self, &str); 15] = [
        (Self::World(Theme::Meadow), "meadow"),
        (Self::World(Theme::Cave), "cave"),
        (Self::World(Theme::Desert), "desert"),
        (Self::World(Theme::Ice), "ice"),
        (Self::World(Theme::Haunted), "haunted"),
        (Self::World(Theme::Clouds), "clouds"),
        (Self::World(Theme::Factory), "factory"),
        (Self::World(Theme::Space), "space"),
        (Self::World(Theme::Candy), "candy"),
        (Self::World(Theme::Ocean), "ocean"),
        (Self::World(Theme::Neon), "neon"),
        (Self::World(Theme::Castle), "castle"),
        (Self::World(Theme::Island), "island"),
        (Self::World(Theme::Pirate), "pirate"),
        (Self::Cellar, "cellar"),
    ];

    /// Celui qu'on entend a cette place. `below` : dans un souterrain.
    fn at(level: &Level, place: Vec2, below: bool) -> Self {
        if level.swims(place) {
            // Il plonge au large de l'ile : le meme silence que les abysses.
            Self::World(Theme::Ocean)
        } else if below {
            Self::Cellar
        } else {
            Self::World(level.theme)
        }
    }
}

/// Son volume actuel, de 0 a 1.
#[derive(Component, Default)]
struct Presence(f32);

/// Changement de volume par seconde.
const FADE: f32 = 0.8;

pub struct BackdropPlugin;

impl Plugin for BackdropPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_backdrops)
            .add_systems(Update, update_backdrops);
    }
}

fn spawn_backdrops(mut commands: Commands, assets: Res<AssetServer>) {
    for (backdrop, name) in Backdrop::ALL {
        let path = format!("sounds/ambience/{name}.ogg");
        commands.spawn((
            backdrop,
            Presence::default(),
            AudioPlayer::new(assets.load::<AudioSource>(path)),
            PlaybackSettings {
                mode: PlaybackMode::Loop,
                // update_backdrops le lance quand il faut.
                paused: true,
                ..default()
            },
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn update_backdrops(
    time: Res<Time<Real>>,
    state: Res<State<AppState>>,
    game: Res<Game>,
    settings: Res<Settings>,
    hush: Res<Hush>,
    level: Option<Res<Level>>,
    hero: Option<Single<&Transform, With<Player>>>,
    mut sounds: Query<(&Backdrop, &mut Presence, &mut AudioSink)>,
    mut below: Local<bool>,
) {
    // Pendant la scene de fin, le monde reste la : la musique, elle, se tait.
    let playing = *state.get() == AppState::Playing
        && matches!(game.status, Status::Playing | Status::Finale);
    let heard = level.zip(hero).filter(|_| playing).map(|(level, hero)| {
        let place = hero.translation.truncate();
        *below = level.in_cellar(place, *below);
        Backdrop::at(&level, place, *below)
    });
    let change = FADE * time.delta_secs();
    for (backdrop, mut presence, mut sink) in &mut sounds {
        let target = f32::from(u8::from(heard == Some(*backdrop)));
        presence.0 += (target - presence.0).clamp(-change, change);
        // Les oiseaux se taisent aussi devant un boss.
        let loud = presence.0 * hush.world();
        if loud > 0.0 {
            sink.set_volume(volume(&settings, settings.sfx) * Volume::Linear(loud));
            sink.play();
        } else {
            sink.pause();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{level::Levels, physics::TILE};

    #[test]
    fn every_world_has_its_backdrop() {
        let themes = Theme::DIMENSIONS.map(|(theme, _)| theme);
        for theme in [Theme::Meadow, Theme::Cave].into_iter().chain(themes) {
            let wanted = Backdrop::World(theme);
            assert!(Backdrop::ALL.iter().any(|(b, _)| *b == wanted), "{theme:?}");
        }
        for (_, name) in Backdrop::ALL {
            let file = format!("assets/sounds/ambience/{name}.ogg");
            assert!(std::path::Path::new(&file).exists(), "{file}");
        }
    }

    #[test]
    fn it_follows_the_hero() {
        let levels = Levels::load();
        let level = |number| Level::new(levels.get(number).unwrap());
        let at = |x: f32, y: f32| Vec2::new(x, y) * TILE;
        let meadow = level(1);
        let world = Backdrop::World(Theme::Meadow);
        assert_eq!(Backdrop::at(&meadow, meadow.spawn, false), world);
        assert_eq!(Backdrop::at(&meadow, meadow.spawn, true), Backdrop::Cellar);
        let (island, sea) = (level(14), Backdrop::World(Theme::Ocean));
        assert_eq!(Backdrop::at(&island, at(120.0, -1.0), false), sea);
        let shore = Backdrop::World(Theme::Island);
        assert_eq!(Backdrop::at(&island, island.spawn, false), shore);
    }

    /// La boucle ne doit pas s'entendre : le raccord n'est pas plus brusque que
    /// le reste du son.
    #[test]
    fn the_loops_have_no_seam() {
        use bevy::audio::Decodable;
        for (_, name) in Backdrop::ALL {
            let file = format!("assets/sounds/ambience/{name}.ogg");
            let bytes = std::fs::read(file).unwrap().into();
            let sound: Vec<f32> = AudioSource { bytes }.decoder().collect();
            let steps = sound.windows(2).map(|pair| (pair[1] - pair[0]).abs());
            let most = steps.fold(0.0, f32::max);
            let seam = (sound[0] - sound[sound.len() - 1]).abs();
            assert!(seam <= most, "{name} : {seam}, contre {most}");
            assert!(sound.len() > 44100 * 19, "{name}");
        }
    }
}
