//! Chronometre du niveau et meilleurs temps.

use std::collections::BTreeMap;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    achievements::Feat,
    debug::Debug,
    disk,
    game::{Game, Status},
    menu::AppState,
    physics::step,
    players::{self, path_of},
    save::write_json,
    settings::Settings,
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
}

/// La micro-pause d'un impact, et le temps avant de pouvoir en refaire une :
/// une serie de briques ou d'ennemis ne doit pas hacher la course.
/// La vitesse ne revient qu'a l'image d'apres : a l'ecran, 0,05 s.
const HIT_TIME: f32 = 0.042;
const HIT_WAIT: f32 = 0.25;
/// Pas tout a fait arrete : un saut demande pendant la pause compte.
const HIT_SPEED: f32 = 0.05;

/// Le dernier coup d'un boss : le choc, puis le ralenti, en vraies secondes. Le
/// choc s'entend encore ; ensuite, plus aucun son (voir fanfare.rs).
const IMPACT: f32 = 0.12;
const LAST_BLOW: f32 = 0.7;
const SLOW_SPEED: f32 = 0.15;

/// Le jeu se fige un instant quand un coup porte.
#[derive(Resource, Default)]
pub struct HitStop {
    left: f32,
    wait: f32,
    /// Depuis quand le dernier coup est parti ; rien une fois le boss explose.
    last_blow: Option<f32>,
}

impl HitStop {
    pub fn hit(&mut self) {
        if self.wait <= 0.0 {
            (self.left, self.wait) = (HIT_TIME, HIT_WAIT);
        }
    }

    /// Le boss n'a plus de vie.
    pub fn last_blow(&mut self) {
        self.last_blow = Some(0.0);
    }

    /// Entre le choc et l'explosion, on n'entend rien.
    pub fn is_silent(&self) -> bool {
        self.last_blow
            .is_some_and(|since| (IMPACT..LAST_BLOW).contains(&since))
    }

    /// Le ralenti est fini : le boss explose. Vrai une seule fois.
    pub fn explodes(&mut self) -> bool {
        self.last_blow
            .take_if(|since| *since >= LAST_BLOW)
            .is_some()
    }

    /// `dt` : de vraies secondes.
    fn tick(&mut self, dt: f32) {
        self.left -= dt;
        self.wait -= dt;
        if let Some(since) = &mut self.last_blow {
            *since += dt;
        }
    }

    /// La vitesse du jeu.
    fn pace(&self) -> f32 {
        match self.last_blow {
            Some(since) if since < IMPACT => HIT_SPEED,
            Some(since) if since < LAST_BLOW => SLOW_SPEED,
            _ if self.left > 0.0 => HIT_SPEED,
            _ => 1.0,
        }
    }
}

/// Avant la logique du jeu, qui peut donner un nouveau coup.
pub fn tick_hit_stop(
    time: Res<Time<Real>>,
    state: Res<State<AppState>>,
    mut stop: ResMut<HitStop>,
) {
    match state.get() {
        // Le dernier coup attend la fin de la pause.
        AppState::Paused => return,
        AppState::Playing => {}
        _ => stop.last_blow = None,
    }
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
        level_time.slowed |= settings.eases();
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
        Self::load_of(players::current())
    }

    pub fn load_of(player: usize) -> Self {
        disk::read(&path_of(player, FILE)).unwrap_or_else(|| {
            let old = disk::read(&path_of(player, OLD_FILE)).unwrap_or_default();
            Self::from_old(old)
        })
    }

    /// Les niveaux deja finis le restent, avec un record a refaire.
    fn from_old(mut old: Self) -> Self {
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
    use crate::{
        boss::{Boss, Kind},
        difficulty::Difficulty,
    };

    #[test]
    fn times_are_readable() {
        assert_eq!(format_time(0), "0:00.0");
        assert_eq!(format_time(754), "1:15.4");
        assert_eq!(format_time(u32::MAX), "99:59.9");
    }

    #[test]
    fn old_times_only_unlock_levels() {
        let mut best = BestTimes::from_old(serde_json::from_str(r#"{"1": 180}"#).unwrap());
        assert!(best.is_finished(1) && best.get(1).is_none());
        assert!(!best.is_finished(2));
        assert!(best.improve(1, 900));
        assert_eq!(best.get(1), Some(900));
        // Un niveau fini au ralenti s'ouvre sans toucher au record.
        best.finish(1);
        best.finish(3);
        assert_eq!(best.get(1), Some(900));
        assert!(best.is_finished(3) && best.get(3).is_none());
        assert!(!BestTimes::from_old(BestTimes::default()).is_finished(1));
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

    /// Le choc, le silence au ralenti, puis une seule explosion.
    #[test]
    fn the_last_blow_slows_then_explodes_once() {
        let mut stop = HitStop::default();
        assert!(!stop.explodes());
        stop.last_blow();
        assert!(stop.pace() == HIT_SPEED && !stop.is_silent());
        let (mut silent, mut frames) = (0, 0);
        while !stop.explodes() {
            assert!(stop.pace() < 1.0);
            silent += u32::from(stop.is_silent());
            frames += 1;
            stop.tick(1.0 / 60.0);
        }
        assert!((40..=44).contains(&frames), "{frames}");
        assert!((32..=36).contains(&silent), "{silent}");
        assert!(stop.pace() == 1.0 && !stop.is_silent() && !stop.explodes());
    }

    /// Un boss ne vit presque rien du ralenti, meme le plus rapide : il reste
    /// net jusqu'a l'explosion.
    #[test]
    fn the_slow_motion_is_short_for_the_boss() {
        let mut boss = Boss::new(Kind::Kuro, 0.0, 800.0, 64.0, 400.0);
        boss.adapt(Difficulty::Hard);
        boss.act(Vec2::new(100.0, 80.0), 1.0 / 60.0);
        boss.give_up();
        let mut stop = HitStop::default();
        stop.last_blow();
        while !stop.explodes() {
            assert!(boss.is_struck_down());
            boss.act(Vec2::new(100.0, 80.0), stop.pace() / 60.0);
            stop.tick(1.0 / 60.0);
        }
        (0..10).for_each(|_| _ = boss.act(Vec2::new(100.0, 80.0), 1.0 / 60.0));
        assert!(boss.is_dying() && !boss.is_struck_down());
    }

    /// La pause le retient, et quitter le niveau l'annule.
    #[test]
    fn a_pause_holds_the_last_blow() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut time = Time::<Real>::default();
        time.advance_by(std::time::Duration::from_secs_f32(0.3));
        world.insert_resource(time);
        world.init_resource::<HitStop>();
        world.resource_mut::<HitStop>().last_blow();
        for (state, since) in [
            (AppState::Playing, Some(0.3)),
            (AppState::Paused, Some(0.3)),
            (AppState::MainMenu, None),
        ] {
            world.insert_resource(State::new(state));
            world.run_system_once(tick_hit_stop).unwrap();
            assert_eq!(world.resource::<HitStop>().last_blow, since);
        }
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
