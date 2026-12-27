//! Sous l'eau, la musique s'etouffe : un filtre lui retire ses aigus.

use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    audio::{AddAudioSource, ChannelCount, Decodable, Sample, SampleRate, Source},
    prelude::*,
};

/// Le heros a la tete sous l'eau. Le son se calcule hors de Bevy.
static UNDER: AtomicBool = AtomicBool::new(false);

pub fn set_muffled(under: bool) {
    UNDER.store(under, Ordering::Relaxed);
}

/// Au-dessus de cette frequence, les sons s'effacent.
const CUTOFF: f32 = 480.0;
/// Les graves gagnent un peu de force : sans les aigus, on entend moins.
const GAIN: f32 = 1.25;
/// Le temps de passer d'un son a l'autre, en secondes.
const PLUNGE: f32 = 0.12;

/// Une musique : un fichier .ogg qui tourne en boucle, a travers le filtre.
#[derive(Asset, TypePath)]
pub struct Song(AudioSource);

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
        _context: &mut LoadContext<'_>,
    ) -> Result<Song, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Ok(Song(AudioSource {
            bytes: bytes.into(),
        }))
    }
}

impl Decodable for Song {
    type Decoder = Muffled;

    /// La boucle est avant le filtre : elle garde en memoire ce qu'elle a deja
    /// joue, et le rejouerait etouffe.
    fn decoder(&self) -> Muffled {
        Muffled::new(Box::new(self.0.decoder().repeat_infinite()))
    }
}

pub struct Muffled {
    song: Box<dyn Source + Send>,
    /// Deux filtres de suite, pour chaque canal.
    lows: Vec<[f32; 2]>,
    channel: usize,
    /// De 0, le son normal, a 1, sous l'eau.
    depth: f32,
    filter: f32,
    glide: f32,
}

impl Muffled {
    fn new(song: Box<dyn Source + Send>) -> Self {
        let channels = song.channels().get() as usize;
        let rate = song.sample_rate().get() as f32;
        Self {
            song,
            lows: vec![[0.0; 2]; channels],
            channel: 0,
            depth: 0.0,
            filter: 1.0 - (-std::f32::consts::TAU * CUTOFF / rate).exp(),
            glide: 1.0 - (-1.0 / (PLUNGE * rate * channels as f32)).exp(),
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
        let sample = self.song.next()?;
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
        let bytes = std::fs::read("assets/sounds/levels/14.ogg").unwrap();
        let source = AudioSource {
            bytes: bytes.into(),
        };
        Song(source).decoder()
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
        let bytes = std::fs::read("assets/sounds/levels/14.ogg").unwrap();
        let plain = AudioSource {
            bytes: bytes.into(),
        };
        let plain: Vec<f32> = plain.decoder().collect();
        let mut hear = || {
            let sample = filter.song.next().unwrap();
            filter.pass(sample, false)
        };
        for sample in plain.iter().chain(&plain[..1000]) {
            assert_eq!(hear(), *sample);
        }
    }
}
