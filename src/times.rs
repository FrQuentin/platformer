//! Chronometre du niveau et meilleurs temps.

use std::{collections::BTreeMap, fs};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    achievements::Feat,
    debug::Debug,
    game::{Game, Status},
    lang::tr,
    menu::AppState,
    physics::step,
    save::write_json,
    settings::{Settings, data_path},
};

const FILE: &str = "records.json";
/// Les temps d'avant les niveaux rallonges : trop courts pour etre battus.
const OLD_FILE: &str = "times.json";
/// Niveau fini, mais sans temps valable.
const NO_TIME: u32 = u32::MAX;

/// Temps passe dans le niveau en cours, remis a zero par `spawn_level`.
#[derive(Resource, Default)]
pub struct LevelTime {
    seconds: f32,
    /// Le niveau vient d'etre fini en battant le record.
    pub record: bool,
    /// Le jeu a ete ralenti pendant ce niveau : ce temps ne compte pas.
    pub slowed: bool,
}

impl LevelTime {
    pub fn seconds(&self) -> f32 {
        self.seconds
    }

    /// En dixiemes de seconde, comme a l'affichage.
    pub fn tenths(&self) -> u32 {
        (self.seconds * 10.0) as u32
    }

    /// La phrase affichee quand le niveau est fini.
    pub fn summary(&self) -> String {
        let record = if self.record {
            tr("   Nouveau record !", "   New record!")
        } else {
            ""
        };
        format!(
            "{} {}{record}",
            tr("Temps :", "Time:"),
            format_time(self.tenths())
        )
    }
}

/// La micro-pause d'un impact, et le temps avant de pouvoir en refaire une :
/// une serie de briques ou d'ennemis ne doit pas hacher la course.
/// La vitesse ne revient qu'a l'image d'apres : a l'ecran, 0,05 s.
const HIT_TIME: f32 = 0.042;
const HIT_WAIT: f32 = 0.25;
/// Pas tout a fait arrete : un saut demande pendant la pause compte.
const HIT_SPEED: f32 = 0.05;

/// Le jeu se fige un instant quand un coup porte.
#[derive(Resource, Default)]
pub struct HitStop {
    left: f32,
    wait: f32,
}

impl HitStop {
    pub fn hit(&mut self) {
        if self.wait <= 0.0 {
            (self.left, self.wait) = (HIT_TIME, HIT_WAIT);
        }
    }

    /// `dt` : de vraies secondes.
    fn tick(&mut self, dt: f32) {
        self.left -= dt;
        self.wait -= dt;
    }

    /// La vitesse du jeu.
    fn pace(&self) -> f32 {
        if self.left > 0.0 { HIT_SPEED } else { 1.0 }
    }
}

/// Avant la logique du jeu, qui peut donner un nouveau coup.
pub fn tick_hit_stop(time: Res<Time<Real>>, mut stop: ResMut<HitStop>) {
    stop.tick(time.delta_secs());
}

/// Le ralenti choisi dans les reglages ne concerne que le jeu, pas les menus.
pub fn set_speed(
    mut feats: MessageReader<Feat>,
    mut stop: ResMut<HitStop>,
    settings: Res<Settings>,
    debug: Res<Debug>,
    state: Res<State<AppState>>,
    mut time: ResMut<Time<Virtual>>,
) {
    if feats.read().any(|feat| matches!(feat, Feat::Brick)) {
        stop.hit();
    }
    let speed = if *state.get() == AppState::Playing {
        f32::from(settings.game_speed) / 100.0 * debug.speed() * stop.pace()
    } else {
        1.0
    };
    if time.relative_speed() != speed {
        time.set_relative_speed(speed);
    }
}

/// Ne tourne qu'en jeu : la pause arrete aussi le chronometre.
pub fn tick_time(
    time: Res<Time>,
    settings: Res<Settings>,
    game: Res<Game>,
    mut level_time: ResMut<LevelTime>,
) {
    if game.status == Status::Playing {
        level_time.slowed |= settings.game_speed < 100;
        level_time.seconds += step(&time);
    }
}

/// 754 dixiemes donnent "1:15.4". S'arrete a 99:59.9.
pub fn format_time(tenths: u32) -> String {
    let tenths = tenths.min(59_999);
    let seconds = tenths / 10;
    format!("{}:{:02}.{}", seconds / 60, seconds % 60, tenths % 10)
}

/// Meilleur temps de chaque niveau fini, en dixiemes de seconde.
#[derive(Resource, Default, Serialize, Deserialize)]
pub struct BestTimes(BTreeMap<usize, u32>);

impl BestTimes {
    pub fn load() -> Self {
        let Ok(text) = fs::read_to_string(data_path(FILE)) else {
            return Self::from_old(&fs::read_to_string(data_path(OLD_FILE)).unwrap_or_default());
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            warn!("Meilleurs temps illisibles : {error}");
            Self::default()
        })
    }

    /// Les niveaux deja finis le restent, avec un record a refaire.
    fn from_old(text: &str) -> Self {
        let mut old: Self = serde_json::from_str(text).unwrap_or_default();
        old.0.values_mut().for_each(|time| *time = NO_TIME);
        old
    }

    pub fn get(&self, level: usize) -> Option<u32> {
        self.0.get(&level).copied().filter(|&time| time != NO_TIME)
    }

    pub fn is_finished(&self, level: usize) -> bool {
        self.0.contains_key(&level)
    }

    /// Niveau fini, sans temps valable.
    pub fn finish(&mut self, level: usize) {
        self.0.entry(level).or_insert(NO_TIME);
    }

    /// Garde ce temps s'il est meilleur, et dit si c'est le cas.
    pub fn improve(&mut self, level: usize, tenths: u32) -> bool {
        let better = self.get(level).is_none_or(|best| tenths < best);
        if better {
            self.0.insert(level, tenths);
        }
        better
    }

    pub fn store(&self) {
        if let Err(error) = write_json(FILE, self) {
            warn!("Impossible d'enregistrer les meilleurs temps : {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_readable() {
        assert_eq!(format_time(0), "0:00.0");
        assert_eq!(format_time(754), "1:15.4");
        assert_eq!(format_time(u32::MAX), "99:59.9");
    }

    #[test]
    fn old_times_only_unlock_levels() {
        let mut best = BestTimes::from_old(r#"{"1": 180}"#);
        assert!(best.is_finished(1) && best.get(1).is_none());
        assert!(!best.is_finished(2));
        assert!(best.improve(1, 900));
        assert_eq!(best.get(1), Some(900));
        // Un niveau fini au ralenti s'ouvre sans toucher au record.
        best.finish(1);
        best.finish(3);
        assert_eq!(best.get(1), Some(900));
        assert!(best.is_finished(3) && best.get(3).is_none());
        assert!(!BestTimes::from_old("").is_finished(1));
    }

    /// Trois images a 60 par seconde ; une serie de coups n'en fait qu'une.
    #[test]
    fn a_hit_freezes_the_game_for_an_instant() {
        let mut stop = HitStop::default();
        assert_eq!(stop.pace(), 1.0);
        let mut frozen = 0;
        for _ in 0..12 {
            stop.hit();
            frozen += u32::from(stop.pace() < 1.0);
            stop.tick(1.0 / 60.0);
        }
        assert_eq!(frozen, 3);
        (0..4).for_each(|_| stop.tick(1.0 / 60.0));
        stop.hit();
        assert!(stop.pace() < 1.0);
    }

    #[test]
    fn only_better_times_are_kept() {
        let mut best = BestTimes::default();
        assert!(best.improve(1, 200));
        assert!(!best.improve(1, 200));
        assert!(!best.improve(1, 250));
        assert!(best.improve(1, 180));
        assert!(best.improve(2, 900));
        assert_eq!((best.get(1), best.get(2)), (Some(180), Some(900)));
        // Le format du fichier : {"1": 180, "2": 900}
        let text = serde_json::to_string(&best).unwrap();
        let read: BestTimes = serde_json::from_str(&text).unwrap();
        assert_eq!(read.get(1), Some(180));
    }
}
