//! D'ou vient un bruit : de sa gauche ou de sa droite. Au casque, on entend le
//! danger arriver. Ses propres bruits restent au milieu, comme la musique.

use bevy::{audio::Volume, prelude::*};

use crate::{physics::TILE, sound::Sfx};

/// Ce bruit vient d'ici, dans le niveau. Sinon, un simple `Sfx` : il vient du
/// heros.
#[derive(Message, Clone, Copy, PartialEq, Debug)]
pub struct Heard(pub Sfx, pub Vec2);

/// A cette distance, il vient tout a fait d'un cote.
const WIDE: f32 = 10.0 * TILE;
/// Chaque oreille est a cette distance du milieu, et les bruits passent devant,
/// aussi loin. Plus pres, Bevy (rodio) confondrait la gauche et la droite.
const EAR: f32 = 1.0;
/// Ce qui reste d'un bruit juste en face, dans chaque oreille : la force que
/// Bevy lui retire est a lui rendre.
const FRONT: f32 = 0.375;

/// Le cote d'ou vient un bruit, a `gap` du heros : de -1 a 1.
fn side(gap: f32) -> f32 {
    (gap / WIDE).clamp(-1.0, 1.0)
}

/// Sa place devant les oreilles, qui ne bougent jamais.
pub fn spot(gap: f32) -> Transform {
    Transform::from_xyz(side(gap) * EAR, 0.0, -EAR)
}

pub fn placed_volume(volume: Volume) -> Volume {
    volume * Volume::Linear(1.0 / FRONT)
}

/// Le volume d'un bruit, sans son cote : son echo vient de tous les murs.
pub fn plain_volume(settings: &PlaybackSettings) -> Volume {
    if settings.spatial {
        settings.volume * Volume::Linear(FRONT)
    } else {
        settings.volume
    }
}

/// Joue ce bruit une fois. `gap` : de combien il est a droite du heros.
pub fn placed(sound: &Handle<AudioSource>, volume: Volume, speed: f32, gap: f32) -> impl Bundle {
    (
        AudioPlayer::new(sound.clone()),
        PlaybackSettings::DESPAWN
            .with_volume(placed_volume(volume))
            .with_speed(speed)
            .with_spatial(true),
        spot(gap),
    )
}

/// De plusieurs bruits pareils, on n'entend que le plus fort.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Loudest {
    pub loud: f32,
    /// De combien il est a droite du heros.
    pub gap: f32,
}

impl Loudest {
    pub fn hear(&mut self, loud: f32, gap: f32) {
        if loud > self.loud {
            *self = Self { loud, gap };
        }
    }
}

impl FromIterator<(f32, f32)> for Loudest {
    fn from_iter<T: IntoIterator<Item = (f32, f32)>>(sounds: T) -> Self {
        let mut loudest = Self::default();
        for (loud, gap) in sounds {
            loudest.hear(loud, gap);
        }
        loudest
    }
}

pub struct PanPlugin;

impl Plugin for PanPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Heard>().add_systems(Startup, spawn_ears);
    }
}

fn spawn_ears(mut commands: Commands) {
    commands.spawn(SpatialListener::new(2.0 * EAR));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La force dans chaque oreille : le calcul de rodio (source/spatial.rs).
    fn ears(gap: f32) -> [f32; 2] {
        let place = spot(gap).translation;
        let listener = SpatialListener::new(2.0 * EAR);
        let left = place.distance(listener.left_ear_offset);
        let right = place.distance(listener.right_ear_offset);
        let turned = |near: f32, far: f32| ((near - far) / (2.0 * EAR) + 1.0) / 4.0 + 0.5;
        let faded = |distance: f32| (1.0 / (distance * distance)).min(1.0);
        [
            turned(left, right) * faded(left) / FRONT,
            turned(right, left) * faded(right) / FRONT,
        ]
    }

    #[test]
    fn sounds_come_from_their_side() {
        let [left, right] = ears(0.0);
        assert!((left - 1.0).abs() < 0.01 && (right - 1.0).abs() < 0.01);
        let [left, right] = ears(WIDE);
        assert!(right > 2.0 * left, "{left} {right}");
        // On l'entend quand meme de l'autre oreille.
        assert!(left > 0.3, "{left}");
        assert_eq!(ears(-WIDE), [right, left]);
        // De plus en plus a droite, puis il n'y a plus rien a gagner.
        let lean = |tiles: f32| {
            let [left, right] = ears(tiles * TILE);
            right / left
        };
        assert!((1..10).all(|i| lean(i as f32) < lean(i as f32 + 1.0)));
        assert_eq!(lean(15.0), lean(10.0));
    }

    /// Un cote ne rend pas un bruit plus fort ni plus faible dans l'ensemble.
    #[test]
    fn the_side_does_not_change_the_loudness() {
        for tiles in 0..=10 {
            let [left, right] = ears(tiles as f32 * TILE);
            let whole = ((left * left + right * right) / 2.0).sqrt();
            assert!((0.8..1.25).contains(&whole), "{tiles} : {whole}");
        }
    }

    #[test]
    fn only_the_loudest_counts() {
        let heard: Loudest = [(0.2, 50.0), (0.7, -90.0), (0.4, 10.0)]
            .into_iter()
            .collect();
        assert_eq!((heard.loud, heard.gap), (0.7, -90.0));
        assert_eq!(Loudest::from_iter([]), Loudest::default());
    }

    #[test]
    fn an_echo_gets_the_plain_volume() {
        let volume = Volume::Linear(0.5);
        let settings = PlaybackSettings::DESPAWN.with_volume(placed_volume(volume));
        let back = plain_volume(&settings.with_spatial(true)).to_linear();
        assert!((back - 0.5).abs() < 0.001);
        assert_eq!(
            plain_volume(&PlaybackSettings::ONCE.with_volume(volume)),
            volume
        );
    }
}
