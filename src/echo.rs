//! L'echo des lieux : dans la grotte, le chateau et les souterrains, chaque
//! bruit resonne. Le bruit lui-meme ne change pas : son echo se joue a part, et
//! se calcule pendant qu'on l'entend.

use std::time::Duration;

use bevy::{
    audio::{AddAudioSource, ChannelCount, Decodable, PlaybackMode, Sample, SampleRate, Source},
    platform::collections::HashMap,
    prelude::*,
};

use crate::{
    fanfare::Fanfare,
    level::{Level, Theme},
    menu::AppState,
    pan::plain_volume,
    player::Player,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Room {
    /// De la roche partout : un echo long et sourd, qui se repete.
    Cave,
    /// De grandes salles de pierre : plus court, et plus clair.
    Castle,
}

impl Room {
    /// Le temps que met l'echo a s'eteindre, en secondes.
    fn lasts(self) -> f32 {
        match self {
            Self::Cave => 1.8,
            Self::Castle => 1.2,
        }
    }

    /// Sa force, a cote du bruit.
    fn force(self) -> f32 {
        match self {
            Self::Cave => 0.5,
            Self::Castle => 0.4,
        }
    }

    /// Ce que les murs avalent des aigus a chaque rebond, de 0 a 1.
    fn dullness(self) -> f32 {
        match self {
            Self::Cave => 0.55,
            Self::Castle => 0.25,
        }
    }

    /// Le bruit revient aussi d'un bloc, du mur d'en face : apres combien de
    /// secondes, et avec quelle force.
    fn answer(self) -> (f32, f32) {
        match self {
            Self::Cave => (0.27, 0.5),
            Self::Castle => (0.13, 0.3),
        }
    }
}

/// Ou est le heros ? `below` : il est dans un souterrain. Sous l'eau, rien ne
/// resonne.
fn room(level: &Level, place: Vec2, below: bool) -> Option<Room> {
    if level.swims(place) {
        return None;
    }
    match level.theme {
        Theme::Castle => Some(Room::Castle),
        Theme::Cave => Some(Room::Cave),
        _ => below.then_some(Room::Cave),
    }
}

/// Un son retarde.
struct Delay {
    line: Vec<f32>,
    at: usize,
}

impl Delay {
    fn new(seconds: f32, rate: f32) -> Self {
        let length = (seconds * rate).max(1.0) as usize;
        Self {
            line: vec![0.0; length],
            at: 0,
        }
    }

    /// Ce qui en sort maintenant.
    fn read(&self) -> f32 {
        self.line[self.at]
    }

    fn write(&mut self, sample: f32) {
        self.line[self.at] = sample;
        self.at = (self.at + 1) % self.line.len();
    }
}

/// Un bruit qui va et vient entre deux murs.
struct Bounce {
    delay: Delay,
    /// Ce qu'il en reste a chaque tour.
    keeps: f32,
    low: f32,
}

/// Le temps d'un aller-retour, en secondes : jamais deux fois le meme rythme,
/// sinon l'echo sonne comme un tuyau.
const BOUNCES: [f32; 6] = [0.0297, 0.0371, 0.0411, 0.0437, 0.0533, 0.0617];
/// Ils melangent les rebonds, qu'on n'entend plus un par un.
const BLURS: [f32; 2] = [0.005, 0.0017];
const BLUR: f32 = 0.7;

/// L'echo d'un bruit, sans le bruit.
pub struct Ringing {
    sound: Box<dyn Source + Send>,
    channels: usize,
    rate: SampleRate,
    answer: Delay,
    bounces: Vec<Bounce>,
    blurs: Vec<Delay>,
    room: Room,
    /// Ce qu'il reste a jouer une fois le bruit fini.
    left: usize,
}

impl Ringing {
    fn new(sound: Box<dyn Source + Send>, room: Room) -> Self {
        let rate = sound.sample_rate();
        let hertz = rate.get() as f32;
        let bounces = BOUNCES.map(|seconds| Bounce {
            delay: Delay::new(seconds, hertz),
            // Mille fois moins fort a la fin.
            keeps: 0.001_f32.powf(seconds / room.lasts()),
            low: 0.0,
        });
        Self {
            channels: sound.channels().get().into(),
            sound,
            rate,
            answer: Delay::new(room.answer().0, hertz),
            bounces: bounces.into(),
            blurs: BLURS.map(|seconds| Delay::new(seconds, hertz)).into(),
            room,
            left: ((room.answer().0 + room.lasts()) * hertz) as usize,
        }
    }

    /// Le prochain echantillon du bruit, ses canaux reunis.
    fn hear(&mut self) -> Option<f32> {
        let mut sum = self.sound.next()?;
        for _ in 1..self.channels {
            sum += self.sound.next().unwrap_or(0.0);
        }
        Some(sum / self.channels as f32)
    }

    fn ring(&mut self, sample: f32) -> f32 {
        let answer = self.answer.read() * self.room.answer().1;
        self.answer.write(sample);
        let heard = sample + answer;
        let dullness = self.room.dullness();
        let mut sum = 0.0;
        for bounce in &mut self.bounces {
            let back = bounce.delay.read();
            bounce.low = back + (bounce.low - back) * dullness;
            bounce.delay.write(heard + bounce.low * bounce.keeps);
            sum += back;
        }
        let mut sound = sum / BOUNCES.len() as f32;
        for blur in &mut self.blurs {
            let late = blur.read();
            let kept = sound + late * BLUR;
            blur.write(kept);
            sound = late - kept * BLUR;
        }
        (sound + answer) * self.room.force()
    }
}

impl Iterator for Ringing {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        let sample = match self.hear() {
            Some(sample) => sample,
            None => {
                self.left = self.left.checked_sub(1)?;
                0.0
            }
        };
        Some(self.ring(sample))
    }
}

impl Source for Ringing {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::MIN
    }

    fn sample_rate(&self) -> SampleRate {
        self.rate
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Un bruit, entendu dans ce lieu.
#[derive(Asset, TypePath)]
struct Echo {
    sound: AudioSource,
    room: Room,
}

impl Decodable for Echo {
    type Decoder = Ringing;

    fn decoder(&self) -> Ringing {
        Ringing::new(Box::new(self.sound.decoder()), self.room)
    }
}

pub struct EchoPlugin;

impl Plugin for EchoPlugin {
    fn build(&self, app: &mut App) {
        app.add_audio_source::<Echo>()
            .add_systems(PostUpdate, resonate.run_if(in_state(AppState::Playing)));
    }
}

/// Chaque bruit qui commence reveille son echo, d'ou qu'il vienne. La musique
/// n'en est pas un, et les menus sont ailleurs.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn resonate(
    mut commands: Commands,
    level: Option<Res<Level>>,
    hero: Option<Single<&Transform, With<Player>>>,
    // Une fanfare est une musique.
    started: Query<(&AudioPlayer, &PlaybackSettings), (Added<AudioPlayer>, Without<Fanfare>)>,
    sounds: Res<Assets<AudioSource>>,
    mut echoes: ResMut<Assets<Echo>>,
    mut known: Local<HashMap<(AssetId<AudioSource>, Room), Handle<Echo>>>,
    mut below: Local<bool>,
) {
    let (Some(level), Some(hero)) = (level, hero) else {
        return;
    };
    let place = hero.translation.truncate();
    *below = level.in_cellar(place, *below);
    let Some(room) = room(&level, place, *below) else {
        return;
    };
    for (AudioPlayer(sound), settings) in &started {
        // Un bourdonnement sans fin n'a pas d'echo.
        if matches!(settings.mode, PlaybackMode::Loop) {
            continue;
        }
        // Pas encore charge : tant pis pour cette fois.
        let Some(source) = sounds.get(sound) else {
            continue;
        };
        let echo = known.entry((sound.id(), room)).or_insert_with(|| {
            echoes.add(Echo {
                sound: source.clone(),
                room,
            })
        });
        commands.spawn((
            AudioPlayer(echo.clone()),
            PlaybackSettings::DESPAWN
                .with_volume(plain_volume(settings))
                .with_speed(settings.speed),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{level::Levels, physics::TILE};

    fn sound(name: &str) -> AudioSource {
        let bytes = std::fs::read(format!("assets/sounds/{name}.ogg")).unwrap();
        AudioSource {
            bytes: bytes.into(),
        }
    }

    fn echo(name: &str, room: Room) -> Vec<f32> {
        let sound = sound(name);
        Echo { sound, room }.decoder().collect()
    }

    fn force(samples: &[f32]) -> f32 {
        let sum: f32 = samples.iter().map(|sample| sample * sample).sum();
        (sum / samples.len() as f32).sqrt()
    }

    /// Il dure apres le bruit, faiblit, et finit en silence : pas de clic.
    #[test]
    fn echoes_outlast_their_sound_then_die() {
        for name in ["jump", "coin", "stomp", "smash", "tnt"] {
            let dry: Vec<f32> = sound(name).decoder().collect();
            for room in [Room::Cave, Room::Castle] {
                let wet = echo(name, room);
                assert!(wet.len() > dry.len() + 44100, "{name}");
                let most = wet.iter().fold(0.0, |most: f32, s| most.max(s.abs()));
                assert!((0.02..0.8).contains(&most), "{name}, {room:?} : {most}");
                let tail = &wet[dry.len()..];
                let part = tail.len() / 4;
                let first = force(&tail[..part]);
                let last = force(&tail[3 * part..]);
                assert!(first > 0.0005, "{name}, {room:?} : {first}");
                assert!(last < first / 10.0, "{name}, {room:?} : {last}");
                assert!(tail[tail.len() - 100..].iter().all(|s| s.abs() < 0.003));
            }
        }
    }

    #[test]
    fn the_cave_rings_longer_than_the_castle() {
        let late = |room| force(&echo("stomp", room)[44100..]);
        assert!(late(Room::Cave) > 1.5 * late(Room::Castle));
    }

    #[test]
    fn only_closed_places_echo() {
        let levels = Levels::load();
        let at = |number| {
            let level = Level::new(levels.get(number).unwrap());
            [false, true].map(|below| room(&level, level.spawn, below))
        };
        assert_eq!(at(3), [Some(Room::Cave); 2]);
        assert_eq!(at(13), [Some(Room::Castle); 2]);
        assert_eq!(at(104), [Some(Room::Castle); 2]);
        // La prairie, et son sous-sol.
        assert_eq!(at(1), [None, Some(Room::Cave)]);
        // Les abysses.
        assert_eq!(at(11), [None; 2]);
    }

    /// Avec le vrai systeme : un bruit a un seul echo, qui n'en a pas lui-meme.
    #[test]
    fn each_sound_wakes_one_echo() {
        let levels = Levels::load();
        for (number, expected) in [(1, 0), (3, 1)] {
            let mut app = App::new();
            app.insert_resource(Level::new(levels.get(number).unwrap()))
                .init_resource::<Assets<AudioSource>>()
                .init_resource::<Assets<Echo>>()
                .add_systems(Update, resonate);
            let mut sounds = app.world_mut().resource_mut::<Assets<AudioSource>>();
            let sound = sounds.add(sound("coin"));
            let place = Transform::from_xyz(5.0 * TILE, 5.0 * TILE, 0.0);
            app.world_mut().spawn((Player::default(), place));
            app.world_mut().spawn((
                AudioPlayer::new(sound.clone()),
                PlaybackSettings::DESPAWN.with_speed(1.5),
            ));
            app.world_mut()
                .spawn((AudioPlayer::new(sound), PlaybackSettings::LOOP));
            for _ in 0..3 {
                app.update();
            }
            let mut echoes = app
                .world_mut()
                .query_filtered::<&PlaybackSettings, With<AudioPlayer<Echo>>>();
            let speeds: Vec<_> = echoes.iter(app.world()).map(|echo| echo.speed).collect();
            assert_eq!(speeds, vec![1.5; expected], "niveau {number}");
        }
    }
}
