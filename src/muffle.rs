//! Sous l'eau, la musique s'etouffe : un filtre lui retire ses aigus. Et des
//! instruments s'y ajoutent : ses couches, qui jouent toujours en meme temps
//! qu'elle, mais muettes tant qu'on ne les demande pas (voir tension.rs). La voix
//! de Kitsu aussi, quand il fredonne (voir hum.rs).

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    audio::{AddAudioSource, ChannelCount, Decodable, Sample, SampleRate, Source},
    prelude::*,
};

use crate::hum::{self, Tune, Voice};

/// Le heros a la tete sous l'eau. Le son se calcule hors de Bevy.
static UNDER: AtomicBool = AtomicBool::new(false);

pub fn set_muffled(under: bool) {
    UNDER.store(under, Ordering::Relaxed);
}

/// Les couches d'une musique, et la fin du nom de leur fichier.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    /// Des tambours et des cordes.
    Danger,
    /// Des clochettes ; contre un boss, des cuivres.
    Rush,
}

const LAYERS: usize = 2;

/// Ce fichier est une couche, et pas une musique.
pub fn is_layer(path: &str) -> bool {
    path.ends_with("_danger.ogg") || path.ends_with("_rush.ogg")
}

impl Layer {
    pub const ALL: [Self; LAYERS] = [Self::Danger, Self::Rush];

    /// Le fichier de cette couche : 1.ogg a 1_danger.ogg et 1_rush.ogg.
    pub fn file(self, song: &str) -> String {
        let name = match self {
            Self::Danger => "danger",
            Self::Rush => "rush",
        };
        format!("{}_{name}.ogg", song.trim_end_matches(".ogg"))
    }
}

/// Celles qu'on doit entendre.
static WANTED: [AtomicBool; LAYERS] = [const { AtomicBool::new(false) }; LAYERS];

pub fn set_layer(layer: Layer, on: bool) {
    WANTED[layer as usize].store(on, Ordering::Relaxed);
}

/// La musique est tendue : il y a du danger.
pub fn is_tense() -> bool {
    WANTED[Layer::Danger as usize].load(Ordering::Relaxed)
}

/// Une couche entre vite, et s'en va doucement, en secondes.
const ENTER: f32 = 0.25;
const LEAVE: f32 = 1.2;
/// Au-dela, les cretes s'arrondissent : tout ensemble, ca saturerait.
const LOUD: f32 = 0.85;

fn soften(sample: f32) -> f32 {
    let over = sample.abs() - LOUD;
    if over <= 0.0 {
        return sample;
    }
    let room = 1.0 - LOUD;
    (LOUD + room * (over / room).tanh()).copysign(sample)
}

/// Au-dessus de cette frequence, les sons s'effacent.
const CUTOFF: f32 = 480.0;
/// Les graves gagnent un peu de force : sans les aigus, on entend moins.
const GAIN: f32 = 1.25;
/// Le temps de passer d'un son a l'autre, en secondes.
const PLUNGE: f32 = 0.12;

/// Une musique : un fichier .ogg qui tourne en boucle, a travers le filtre, et
/// ses couches si elle en a.
#[derive(Asset, TypePath)]
pub struct Song {
    tune: AudioSource,
    layers: [Option<AudioSource>; LAYERS],
    /// Son nom, pour retrouver sa melodie.
    name: String,
}

#[derive(Default, TypePath)]
struct SongLoader;

impl AssetLoader for SongLoader {
    type Asset = Song;
    type Settings = ();
    type Error = std::io::Error;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        context: &mut LoadContext<'_>,
    ) -> Result<Song, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let path = context.path().to_string();
        let mut layers = [const { None }; LAYERS];
        for layer in Layer::ALL {
            // L'accueil ou la carte n'en ont pas.
            let bytes = context.read_asset_bytes(layer.file(&path)).await.ok();
            layers[layer as usize] = bytes.map(|bytes| AudioSource {
                bytes: bytes.into(),
            });
        }
        Ok(Song {
            tune: AudioSource {
                bytes: bytes.into(),
            },
            layers,
            name: path,
        })
    }
}

impl Decodable for Song {
    type Decoder = Muffled;

    /// La boucle est avant le filtre : elle garde en memoire ce qu'elle a deja
    /// joue, et le rejouerait etouffe.
    fn decoder(&self) -> Muffled {
        let tune = self.tune.decoder();
        let form = (tune.channels(), tune.sample_rate());
        let layers = self.layers.each_ref().map(|layer| {
            layer
                .as_ref()
                .map(|layer| Box::new(layer.decoder()) as Track)
        });
        let stems = Stems {
            tune: Box::new(tune),
            layers,
            waiting: [0.0; LAYERS],
            next: 0,
            form,
        };
        let voice = Tune::of(&self.name, form.1.get()).map(|tune| Voice::new(Arc::new(tune)));
        Muffled::new(Box::new(stems.repeat_infinite()), voice)
    }
}

type Track = Box<dyn Source + Send>;

/// La musique et ses couches, tressees : un echantillon de l'une, puis un de
/// chaque autre. Elles bouclent donc ensemble, sans jamais se decaler.
struct Stems {
    tune: Track,
    layers: [Option<Track>; LAYERS],
    /// Ceux des couches, a donner apres celui de la musique.
    waiting: [Sample; LAYERS],
    next: usize,
    form: (ChannelCount, SampleRate),
}

impl Iterator for Stems {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        if self.next > 0 {
            let sample = self.waiting[self.next - 1];
            self.next = (self.next + 1) % (LAYERS + 1);
            return Some(sample);
        }
        // C'est elle qui decide de la fin.
        let sample = self.tune.next()?;
        for (layer, waiting) in self.layers.iter_mut().zip(&mut self.waiting) {
            *waiting = layer.as_mut().and_then(Iterator::next).unwrap_or(0.0);
        }
        self.next = 1;
        Some(sample)
    }
}

impl Source for Stems {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.form.0
    }

    fn sample_rate(&self) -> SampleRate {
        self.form.1
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

pub struct Muffled {
    /// Tressee avec ses couches (voir `Stems`).
    song: Track,
    /// Celle de Kitsu, et ce qu'elle vient de donner.
    voice: Option<Voice>,
    sung: (f32, f32),
    /// La force de chaque couche, de 0 a 1.
    levels: [f32; LAYERS],
    enter: f32,
    leave: f32,
    /// Deux filtres de suite, pour chaque canal.
    lows: Vec<[f32; 2]>,
    channel: usize,
    /// De 0, le son normal, a 1, sous l'eau.
    depth: f32,
    filter: f32,
    glide: f32,
}

impl Muffled {
    fn new(song: Track, voice: Option<Voice>) -> Self {
        let channels = song.channels().get() as usize;
        let rate = song.sample_rate().get() as f32;
        let glide = |seconds: f32| 1.0 - (-1.0 / (seconds * rate * channels as f32)).exp();
        Self {
            song,
            voice,
            sung: (0.0, 0.0),
            levels: [0.0; LAYERS],
            enter: glide(ENTER),
            leave: glide(LEAVE),
            lows: vec![[0.0; 2]; channels],
            channel: 0,
            depth: 0.0,
            filter: 1.0 - (-std::f32::consts::TAU * CUTOFF / rate).exp(),
            glide: glide(PLUNGE),
        }
    }

    /// Ajoute les couches voulues a la musique.
    fn blend(&mut self, tune: f32, layers: [f32; LAYERS], wanted: [bool; LAYERS]) -> f32 {
        let mut added = 0.0;
        for ((level, layer), wanted) in self.levels.iter_mut().zip(layers).zip(wanted) {
            let speed = if wanted { self.enter } else { self.leave };
            *level += (f32::from(u8::from(wanted)) - *level) * speed;
            // Assez faible pour ne plus s'entendre.
            if !wanted && *level < 1e-4 {
                *level = 0.0;
            }
            added += layer * *level;
        }
        if added == 0.0 {
            tune
        } else {
            soften(tune + added)
        }
    }

    fn pass(&mut self, sample: f32, under: bool) -> f32 {
        let goal = f32::from(u8::from(under));
        self.depth += (goal - self.depth) * self.glide;
        let [first, second] = &mut self.lows[self.channel];
        *first += (sample - *first) * self.filter;
        *second += (*first - *second) * self.filter;
        let low = *second * GAIN;
        self.channel = (self.channel + 1) % self.lows.len();
        sample + (low - sample) * self.depth
    }
}

impl Iterator for Muffled {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        let tune = self.song.next()?;
        let mut layers = [0.0; LAYERS];
        for layer in &mut layers {
            *layer = self.song.next()?;
        }
        let wanted = WANTED.each_ref().map(|on| on.load(Ordering::Relaxed));
        let mut sample = self.blend(tune, layers, wanted);
        // La meme voix dans chaque canal.
        if self.channel == 0
            && let Some(voice) = &mut self.voice
        {
            self.sung = voice.sing();
        }
        let (voice, level) = self.sung;
        if level > 0.0 {
            sample = soften(sample * (1.0 - hum::ROOM * level) + voice);
        }
        Some(self.pass(sample, UNDER.load(Ordering::Relaxed)))
    }
}

impl Source for Muffled {
    fn current_span_len(&self) -> Option<usize> {
        self.song.current_span_len()
    }

    fn channels(&self) -> ChannelCount {
        self.song.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.song.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.song.total_duration()
    }
}

pub struct MufflePlugin;

impl Plugin for MufflePlugin {
    fn build(&self, app: &mut App) {
        app.add_audio_source::<Song>()
            .init_asset_loader::<SongLoader>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song() -> Muffled {
        let layers = Layer::ALL.map(|layer| Some(read(&layer.file("14.ogg"))));
        let tune = read("14.ogg");
        let name = "14.ogg".into();
        Song { tune, layers, name }.decoder()
    }

    fn read(name: &str) -> AudioSource {
        let bytes = std::fs::read(format!("assets/sounds/levels/{name}")).unwrap();
        AudioSource {
            bytes: bytes.into(),
        }
    }

    /// La force d'une note qui sort du filtre, une fois qu'il s'est pose.
    fn heard(pitch: f32, under: bool) -> f32 {
        let mut filter = song();
        filter.lows.truncate(1);
        let rate = filter.sample_rate().get() as f32;
        let wave = |i: usize| (std::f32::consts::TAU * pitch * i as f32 / rate).sin();
        let mut most: f32 = 0.0;
        for i in 0..rate as usize * 2 {
            let sample = filter.pass(wave(i), under);
            if i > rate as usize {
                most = most.max(sample.abs());
            }
        }
        most
    }

    #[test]
    fn only_low_notes_go_through_water() {
        for pitch in [80.0, 3000.0] {
            assert!((heard(pitch, false) - 1.0).abs() < 0.01);
        }
        assert!(heard(80.0, true) > 1.0);
        assert!(heard(3000.0, true) < 0.05);
    }

    /// Hors de l'eau, rien ne change ; et la musique ne finit jamais.
    #[test]
    fn songs_loop_untouched_above_water() {
        let mut filter = song();
        let plain: Vec<f32> = read("14.ogg").decoder().collect();
        let mut hear = || {
            let [tune, layers @ ..] = [(); LAYERS + 1].map(|_| filter.song.next().unwrap());
            let sample = filter.blend(tune, layers, [false; LAYERS]);
            filter.pass(sample, false)
        };
        for sample in plain.iter().chain(&plain[..1000]) {
            assert_eq!(hear(), *sample);
        }
    }

    /// Sa voix et la musique bouclent ensemble : leurs durees sont les memes.
    #[test]
    fn songs_last_as_long_as_their_tunes() {
        for name in ["1.ogg", "6.ogg", "11.ogg", "cellar.ogg"] {
            let song = read(name).decoder();
            let tune = Tune::of(name, song.sample_rate().get()).unwrap();
            assert_eq!((song.channels().get(), song.count()), (1, tune.length()));
        }
    }

    /// Chaque couche suit sa musique, et reprend au debut avec elle.
    #[test]
    fn layers_loop_with_their_song() {
        let tune = read("14.ogg").decoder().count();
        let layers =
            Layer::ALL.map(|layer| -> Vec<f32> { read(&layer.file("14.ogg")).decoder().collect() });
        let mut song = song().song;
        for i in 0..tune + 1000 {
            song.next().unwrap();
            for layer in &layers {
                let expected = layer.get(i % tune).copied().unwrap_or(0.0);
                assert_eq!(song.next(), Some(expected), "{i}");
            }
        }
    }

    /// Une couche entre et sort sans a-coup, puis la musique est intacte.
    #[test]
    fn a_layer_fades_in_and_out() {
        let mut filter = song();
        let rate = filter.sample_rate().get() as usize;
        let mut last = 0.0;
        for on in [true, false] {
            for _ in 0..rate * 15 {
                let heard = filter.blend(0.0, [0.5, 0.0], [on, false]);
                assert!((heard - last).abs() < 0.001);
                last = heard;
            }
            assert!((last - if on { 0.5 } else { 0.0 }).abs() < 0.001);
        }
        assert_eq!(filter.blend(0.3, [0.5, 0.5], [false; LAYERS]), 0.3);
        // Tout ensemble, ca ne sature pas.
        filter.levels = [1.0; LAYERS];
        let most = filter.blend(0.9, [0.6, 0.4], [true; LAYERS]);
        assert!(most > LOUD && most <= 1.0);
    }
}
