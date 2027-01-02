//! Kitsu fredonne la musique du niveau quand il attend, en dodelinant de la tete,
//! et de petites notes s'envolent. Sa voix est calculee avec la musique (voir
//! muffle.rs) : toujours en mesure, meme avec l'etoile. Les melodies viennent de
//! generate_music.py.

use std::{
    f32::consts::TAU,
    fs,
    sync::{
        Arc, LazyLock,
        atomic::{AtomicU8, AtomicU32, Ordering},
    },
};

use bevy::{asset::io::file::FileAssetReader, platform::collections::HashMap, prelude::*};
use serde::Deserialize;

use crate::{
    bits::{Bit, Toss, throw},
    chatter::Bubble,
    cuddle::{Cuddle, is_free},
    fanfare::Hush,
    flurry::Flurry,
    gaze::Watch,
    hero::{Acting, pose},
    level::Level,
    muffle::is_tense,
    physics::{Velocity, step},
    player::Player,
    winded::Winded,
};

/// tunes.json, en croches et en hauteurs MIDI.
#[derive(Deserialize)]
struct Score {
    /// La duree d'une croche, en secondes, et de toute la musique.
    eighth: f64,
    length: u32,
    notes: Vec<(u32, u32, u8)>,
}

/// Une note, en echantillons.
struct Sung {
    start: usize,
    end: usize,
    pitch: u8,
}

/// La melodie d'une musique.
pub struct Tune {
    rate: u32,
    length: usize,
    eighth: f64,
    notes: Vec<Sung>,
}

/// Il reprend un peu son souffle entre deux notes.
const LEGATO: f64 = 0.88;

impl Tune {
    fn new(score: &Score, rate: u32) -> Self {
        let eighth = score.eighth * f64::from(rate);
        let notes = score.notes.iter().map(|&(start, length, pitch)| Sung {
            start: (f64::from(start) * eighth) as usize,
            end: ((f64::from(start) + f64::from(length) * LEGATO) * eighth) as usize,
            pitch,
        });
        Self {
            rate,
            length: (eighth * f64::from(score.length)) as usize,
            eighth,
            notes: notes.collect(),
        }
    }

    #[cfg(test)]
    pub fn length(&self) -> usize {
        self.length
    }

    /// Celle de ce fichier. Rien pour l'accueil ou la carte.
    pub fn of(song: &str, rate: u32) -> Option<Self> {
        static SCORES: LazyLock<HashMap<String, Score>> = LazyLock::new(|| {
            let path = FileAssetReader::get_base_path().join("assets/sounds/tunes.json");
            fs::read_to_string(&path)
                .map_err(|error| error.to_string())
                .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
                .unwrap_or_else(|error| panic!("Melodies invalides {} : {error}", path.display()))
        });
        let name = song.rsplit('/').next()?.strip_suffix(".ogg")?;
        Some(Self::new(SCORES.get(name)?, rate))
    }
}

/// Ce que le jeu demande a sa voix, et ce qu'elle lui repond : le son se calcule
/// hors de Bevy.
static WANTED: AtomicU8 = AtomicU8::new(SILENT);
const SILENT: u8 = 0;
const FOX: u8 = 1;
/// Une octave plus bas.
const WOLF: u8 = 2;
/// Le compte des notes commencees, puis la hauteur de la derniere, sur huit bits.
static SUNG: AtomicU32 = AtomicU32::new(0);
/// A quelle croche en est la musique.
static BEAT: AtomicU32 = AtomicU32::new(0);

/// Il fredonne tout bas ; la musique lui laisse un peu de place.
const LOUD: f32 = 0.12;
pub const ROOM: f32 = 0.4;
/// Il s'y met et s'arrete en douceur, glisse d'une note a l'autre, et chaque note
/// commence et finit sans a-coup. En secondes.
const FADE: f32 = 0.15;
const GLIDE: f32 = 0.02;
const ATTACK: f32 = 0.02;
const VIBRATO: f32 = 0.005;

/// Sa voix, qui suit la musique meme quand il se tait.
pub struct Voice {
    tune: Arc<Tune>,
    at: usize,
    /// La note en cours, ou la prochaine.
    next: usize,
    /// De 0, muet, a 1.
    level: f32,
    breath: f32,
    /// En hertz.
    pitch: f32,
    phase: f32,
    quiver: f32,
}

impl Voice {
    pub fn new(tune: Arc<Tune>) -> Self {
        Self {
            tune,
            at: 0,
            next: 0,
            level: 0.0,
            breath: 0.0,
            pitch: 0.0,
            phase: 0.0,
            quiver: 0.0,
        }
    }

    /// L'echantillon suivant, et a quel point il fredonne.
    pub fn sing(&mut self) -> (f32, f32) {
        self.follow(WANTED.load(Ordering::Relaxed))
    }

    fn follow(&mut self, wanted: u8) -> (f32, f32) {
        let at = self.at;
        self.at = (at + 1) % self.tune.length;
        if at == 0 {
            self.next = 0;
        }
        let notes = &self.tune.notes;
        if notes.get(self.next).is_some_and(|note| at >= note.end) {
            self.next += 1;
        }
        let note = notes.get(self.next).filter(|note| at >= note.start);
        let on = wanted != SILENT;
        if on && let Some(note) = note.filter(|note| at == note.start) {
            let count = (SUNG.load(Ordering::Relaxed) >> 8).wrapping_add(1);
            SUNG.store(count << 8 | u32::from(note.pitch), Ordering::Relaxed);
        }
        if on && at.is_multiple_of(256) {
            BEAT.store((at as f64 / self.tune.eighth) as u32, Ordering::Relaxed);
        }
        if !on && self.level < 1e-4 {
            (self.level, self.breath) = (0.0, 0.0);
            return (0.0, 0.0);
        }
        let rate = self.tune.rate as f32;
        let glide = |seconds: f32| 1.0 / (seconds * rate);
        self.level += (f32::from(u8::from(on)) - self.level) * glide(FADE);
        if let Some(note) = note {
            let low = if wanted == WOLF { 12.0 } else { 0.0 };
            let goal = 440.0 * ((f32::from(note.pitch) - low - 69.0) / 12.0).exp2();
            // Apres un silence, il attaque juste.
            self.pitch = if self.breath < 0.02 {
                goal
            } else {
                self.pitch + (goal - self.pitch) * glide(GLIDE)
            };
        }
        self.breath += (f32::from(u8::from(note.is_some())) - self.breath) * glide(ATTACK);
        self.quiver = (self.quiver + 5.2 / rate).fract();
        let pitch = self.pitch * (1.0 + VIBRATO * (self.quiver * TAU).sin());
        self.phase = (self.phase + pitch / rate).fract();
        // La bouche fermee : un son rond, avec peu d'harmoniques.
        let turn = self.phase * TAU;
        let wave = turn.sin() + 0.4 * (2.0 * turn).sin() + 0.15 * (3.0 * turn).sin();
        (wave * LOUD * self.breath * self.level, self.level)
    }
}

/// Il s'assoit, puis s'y met ; trop tard, il pense deja a sa sieste.
const STARTS: f32 = 4.5;
const LATE: f32 = 5.3;
const LASTS: f32 = 8.0;
/// Le temps entre deux notes qui s'envolent : les airs rapides en ont trop.
const GAP: f32 = 0.4;

/// Du milieu de son corps a son museau, assis : le renard, puis le loup.
const MOUTH: Vec2 = Vec2::new(20.0, 16.0);
const WOLF_MOUTH: Vec2 = Vec2::new(54.0, 54.0);
const COLORS: [Color; 4] = [
    Color::srgb_u8(255, 236, 150),
    Color::srgb_u8(170, 230, 255),
    Color::srgb_u8(255, 190, 214),
    Color::srgb_u8(196, 246, 176),
];

#[derive(Component, Default)]
pub struct Hum {
    /// Depuis quand il fredonne.
    clock: Option<f32>,
    /// Il l'a deja fait depuis qu'il est arrete.
    done: bool,
    /// La derniere note vue, et depuis quand une note s'est envolee.
    heard: u32,
    since: f32,
    count: usize,
}

impl Hum {
    pub fn is_on(&self) -> bool {
        self.clock.is_some()
    }

    /// Sa tete suit la musique, un mouvement par temps.
    pub fn image(&self) -> Option<usize> {
        self.clock?;
        Some(pose::HUM + BEAT.load(Ordering::Relaxed) as usize / 2 % 4)
    }

    /// `idle` : depuis quand il ne fait rien ; `free` : rien d'autre ne l'occupe.
    fn advance(&mut self, idle: f32, free: bool, dt: f32) {
        if idle < STARTS {
            self.done = false;
        }
        self.clock = match self.clock {
            _ if !free => None,
            Some(clock) => Some(clock + dt).filter(|&clock| clock < LASTS),
            None if !self.done && (STARTS..LATE).contains(&idle) => {
                self.done = true;
                Some(0.0)
            }
            None => None,
        };
    }

    /// La hauteur de la note qui s'envole, s'il en chante une nouvelle.
    fn puff(&mut self, sung: u32, dt: f32) -> Option<u8> {
        self.since += dt;
        let fresh = sung != self.heard;
        self.heard = sung;
        if !fresh || !self.is_on() || self.since < GAP {
            return None;
        }
        self.since = 0.0;
        self.count += 1;
        Some(sung as u8)
    }
}

/// Avant animate_hero.
#[allow(clippy::type_complexity)]
pub fn hum(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    hush: Res<Hush>,
    bubbles: Query<(), With<Bubble>>,
    hero: Option<
        Single<(
            &Transform,
            &Velocity,
            &Player,
            &Sprite,
            &Acting,
            (&Watch, &Cuddle, &Winded, &Flurry),
            &mut Hum,
        )>,
    >,
) {
    let Some(hero) = hero else {
        return;
    };
    let (transform, velocity, player, sprite, acting, (watch, cuddle, winded, flurry), mut hum) =
        hero.into_inner();
    let place = transform.translation.truncate();
    let busy = cuddle.is_on() || winded.is_on() || flurry.image().is_some() || watch.is_busy();
    let free = is_free(player, velocity.0.x, &level)
        && !busy
        && bubbles.is_empty()
        && !level.swims(place)
        // Il y a du danger, ou la musique se tait.
        && !is_tense()
        && hush.level() >= 1.0;
    let dt = step(&time);
    hum.advance(acting.idle(), free, dt);
    let is_wolf = player.looks_wolf();
    let voice = match (hum.is_on(), is_wolf) {
        (false, _) => SILENT,
        (true, false) => FOX,
        (true, true) => WOLF,
    };
    WANTED.store(voice, Ordering::Relaxed);
    let Some(pitch) = hum.puff(SUNG.load(Ordering::Relaxed), dt) else {
        return;
    };
    let side = if sprite.flip_x { -1.0 } else { 1.0 };
    let mouth = if is_wolf { WOLF_MOUTH } else { MOUTH };
    // Une note plus aigue monte plus haut.
    let drift = if hum.count.is_multiple_of(2) {
        8.0
    } else {
        22.0
    };
    let toss = Toss {
        velocity: Vec2::new(side * drift, 30.0 + 1.5 * (f32::from(pitch) - 67.0)),
        gravity: 0.0,
        life: 1.3,
    };
    let bit = if hum.count.is_multiple_of(3) {
        Bit::Notes
    } else {
        Bit::Note
    };
    let color = COLORS[hum.count % COLORS.len()];
    let place = place + mouth * Vec2::new(side, 1.0);
    throw(&mut commands, place, bit, color, toss);
}

/// Il a quitte le niveau : sa voix ne le suit pas.
fn fall_silent(heroes: Query<(), With<Hum>>) {
    if heroes.is_empty() {
        WANTED.store(SILENT, Ordering::Relaxed);
    }
}

pub struct HumPlugin;

impl Plugin for HumPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, fall_silent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    const RATE: u32 = 44100;
    const DT: f32 = 1.0 / 60.0;

    fn tune(name: &str) -> Arc<Tune> {
        Arc::new(Tune::of(&format!("sounds/levels/{name}.ogg"), RATE).unwrap())
    }

    /// Un niveau sans melodie : relancer generate_music.py tunes.
    #[test]
    fn every_level_has_a_tune_he_can_sing() {
        let levels = Levels::load();
        let numbers = levels.all().map(|(number, _)| number);
        for number in numbers.chain(levels.secrets()) {
            let tune = tune(&number.to_string());
            assert!(tune.notes.len() > 50, "{number}");
            let after = tune.notes.windows(2).all(|two| two[0].end <= two[1].start);
            assert!(after && tune.notes.last().unwrap().end <= tune.length);
            let voice = 48..=84;
            assert!(tune.notes.iter().all(|note| voice.contains(&note.pitch)));
        }
        assert!(Tune::of("sounds/music.ogg", RATE).is_none());
        assert!(Tune::of("sounds/levels/map.ogg", RATE).is_none());
    }

    /// La hauteur de sa voix au milieu d'une note, en comptant ses tours.
    fn heard(voice: &mut Voice, note: usize, wanted: u8) -> f32 {
        let (start, end) = (voice.tune.notes[note].start, voice.tune.notes[note].end);
        let (mut turns, mut last) = (0.0, 0.0);
        let from = (start + end) / 2;
        while voice.at < end {
            voice.follow(wanted);
            if voice.at > from {
                turns += (voice.phase - last).rem_euclid(1.0);
            }
            last = voice.phase;
        }
        turns * RATE as f32 / (end - from) as f32
    }

    #[test]
    fn he_sings_in_tune() {
        for (wanted, octave) in [(FOX, 1.0), (WOLF, 0.5)] {
            let mut voice = Voice::new(tune("5"));
            for note in 0..12 {
                let pitch = voice.tune.notes[note].pitch;
                let wish = 440.0 * ((f32::from(pitch) - 69.0) / 12.0).exp2() * octave;
                let sung = heard(&mut voice, note, wanted);
                assert!((sung / wish - 1.0).abs() < 0.02, "{note} : {sung} {wish}");
            }
        }
    }

    /// Sans a-coup, jamais trop fort, et muet quand il se tait, meme apres la boucle.
    #[test]
    fn his_voice_is_soft() {
        let mut voice = Voice::new(tune("15"));
        let mut last = 0.0;
        for i in 0..voice.tune.length * 2 {
            let second = i / RATE as usize;
            let (sound, _) = voice.follow(if second % 4 < 2 { FOX } else { SILENT });
            assert!(sound.abs() < 0.3 && (sound - last).abs() < 0.05, "{i}");
            last = sound;
            if second % 4 == 3 && i % RATE as usize > RATE as usize * 9 / 10 {
                assert_eq!(sound, 0.0);
            }
        }
    }

    #[test]
    fn he_hums_once_each_time_he_waits() {
        let mut hum = Hum::default();
        let mut idle = 0.0;
        let mut total = 0.0;
        for _ in 0..(30.0 / DT) as usize {
            hum.advance(idle, true, DT);
            // Comme dans hero.rs : sa sieste attend la fin.
            if hum.is_on() {
                total += DT;
            } else {
                idle += DT;
            }
        }
        assert!((total - LASTS).abs() < 0.1, "{total}");
        // Il repart, puis attend encore ; un ennemi arrive.
        hum.advance(0.0, true, DT);
        hum.advance(STARTS, true, DT);
        assert!(hum.is_on());
        hum.advance(STARTS, false, DT);
        assert!(!hum.is_on());
        hum.advance(STARTS, true, DT);
        assert!(!hum.is_on());
    }

    #[test]
    fn not_every_fast_note_flies_away() {
        let mut hum = Hum {
            clock: Some(0.0),
            ..default()
        };
        let flown = (0..600)
            .filter(|i| hum.puff((i / 6) << 8 | 67, DT).is_some())
            .count();
        assert!((20..=34).contains(&flown), "{flown}");
    }
}
