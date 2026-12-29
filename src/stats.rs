//! La page de statistiques : tout ce que le joueur a fait depuis le debut.
//! Ce que les succes comptent deja (ennemis, briques...) vient de `Progress`.

use std::{collections::BTreeMap, fs};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    achievements::{Feat, Progress},
    game::{Game, Status},
    lang::{Language, tr},
    level::Levels,
    medal::{self, Medals},
    menu::AppState,
    physics::{TILE, step},
    player::Player,
    players::{self, path_of},
    save::write_json,
    times::BestTimes,
};

mod journal;
pub use journal::{Leaf, turn_pages};

const FILE: &str = "stats.json";

/// Ce qui n'est compte que pour cette page : stats.json.
#[derive(Resource, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Stats {
    /// En pixels ; une case fait un metre.
    distance: f64,
    jumps: u32,
    strokes: u32,
    dashes: u32,
    slides: u32,
    pounds: u32,
    falls: u32,
    burns: u32,
    /// Le plus d'ennemis renverses dans une seule glissade.
    combo: u32,
    /// Niveaux finis, ceux rejoues compris.
    finishes: u32,
    /// Secondes jouees et morts, par niveau.
    seconds: BTreeMap<usize, f64>,
    deaths: BTreeMap<usize, u32>,
}

impl Stats {
    pub fn load() -> Self {
        Self::load_of(players::current())
    }

    pub fn load_of(player: usize) -> Self {
        let Ok(text) = fs::read_to_string(path_of(player, FILE)) else {
            return Self::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            warn!("Statistiques illisibles : {error}");
            // Mises de cote, pour ne pas les ecraser.
            let _ = fs::rename(path_of(player, FILE), path_of(player, "stats.bad.json"));
            Self::default()
        })
    }

    pub fn store(&self) {
        if let Err(error) = write_json(FILE, self) {
            warn!("Impossible d'enregistrer les statistiques : {error}");
        }
    }

    fn count(&mut self, feat: Feat, level: usize) {
        match feat {
            Feat::Jump => self.jumps += 1,
            Feat::Stroke => self.strokes += 1,
            Feat::Dash => self.dashes += 1,
            Feat::Slide => self.slides += 1,
            Feat::Pound => self.pounds += 1,
            Feat::Burn => self.burns += 1,
            Feat::Strike(rank) => self.combo = self.combo.max(rank),
            Feat::Finish { .. } => self.finishes += 1,
            Feat::Death { fell } => {
                *self.deaths.entry(level).or_default() += 1;
                self.falls += u32::from(fell);
            }
            _ => {}
        }
    }

    pub fn total_seconds(&self) -> f64 {
        self.seconds.values().sum()
    }

    pub fn deaths_in(&self, level: usize) -> u32 {
        self.deaths.get(&level).copied().unwrap_or(0)
    }

    #[cfg(test)]
    pub fn die_in(&mut self, level: usize, deaths: u32) {
        self.deaths.insert(level, deaths);
    }

    /// Le niveau ou il a passe le plus de temps.
    fn favorite(&self) -> Option<usize> {
        let longest = self.seconds.iter().max_by(|a, b| a.1.total_cmp(b.1));
        longest.map(|(&level, _)| level)
    }

    /// Celui ou il est mort le plus souvent.
    fn hardest(&self) -> Option<usize> {
        let deaths = self.deaths.iter().max_by_key(|(_, deaths)| **deaths);
        deaths.map(|(&level, _)| level)
    }
}

pub struct StatsPlugin;

impl Plugin for StatsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Stats::load())
            .add_plugins(journal::JournalPlugin)
            .add_systems(OnExit(AppState::Playing), store_stats)
            .add_systems(
                Update,
                (count_feats, measure.run_if(in_state(AppState::Playing))),
            )
            // Quitter en pleine partie ne perd rien.
            .add_systems(Last, store_stats.run_if(on_message::<AppExit>));
    }
}

fn store_stats(stats: Res<Stats>) {
    stats.store();
}

fn count_feats(mut feats: MessageReader<Feat>, game: Res<Game>, mut stats: ResMut<Stats>) {
    for &feat in feats.read() {
        if game.counts() {
            stats.count(feat, game.level);
        }
    }
}

/// Le temps de jeu, et le chemin parcouru.
fn measure(
    time: Res<Time>,
    game: Res<Game>,
    player: Single<(&Transform, &Player)>,
    mut stats: ResMut<Stats>,
    mut before: Local<f32>,
) {
    let (transform, player) = player.into_inner();
    let x = transform.translation.x;
    let walked = (x - std::mem::replace(&mut *before, x)).abs();
    if !game.counts() {
        return;
    }
    *stats.seconds.entry(game.level).or_default() += f64::from(step(&time));
    // Plus loin d'un coup, c'est un portail ou une reapparition.
    let playing = game.status == Status::Playing && player.death.is_none();
    if playing && walked < 2.0 * TILE {
        stats.distance += f64::from(walked);
    }
}

/// "1 234 567", ou "1,234,567" en anglais.
fn number(value: u32) -> String {
    let digits = value.to_string();
    let mut text = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            text.push(tr(' ', ','));
        }
        text.push(digit);
    }
    text
}

/// "45 s", "12 min 05 s", puis "3 h 07 min".
pub fn duration(seconds: f64) -> String {
    let seconds = seconds as u64;
    let (hours, minutes) = (seconds / 3600, seconds / 60 % 60);
    if hours > 0 {
        format!("{hours} h {minutes:02} min")
    } else if minutes > 0 {
        format!("{minutes} min {:02} s", seconds % 60)
    } else {
        format!("{seconds} s")
    }
}

/// "850 m", puis "12,3 km".
fn distance(pixels: f64) -> String {
    let meters = pixels / f64::from(TILE);
    if meters < 1000.0 {
        return format!("{} m", meters as u32);
    }
    let text = format!("{:.1} km", meters / 1000.0);
    match Language::current() {
        Language::French => text.replace('.', ","),
        Language::English => text,
    }
}

struct Section {
    title: &'static str,
    rows: Vec<(&'static str, String)>,
}

/// Les parties du carnet, dans l'ordre de `journal::PICTURES`.
fn sections(
    stats: &Stats,
    progress: &Progress,
    best: &BestTimes,
    medals: &Medals,
    levels: &Levels,
) -> Vec<Section> {
    let count = levels.names().count();
    let finished = levels.names().filter(|(level, _)| best.is_finished(*level));
    let world = |level: Option<usize>| {
        let level = level.and_then(|level| levels.get(level));
        level.map_or("-", |level| level.name()).to_string()
    };
    let (unlocked, achievements) = progress.unlocked();
    let bosses = progress.bosses.iter().sum::<u32>() + progress.captain + progress.kraken;
    vec![
        Section {
            title: tr("Aventure", "Adventure"),
            rows: vec![
                (
                    tr("Temps de jeu", "Play time"),
                    duration(stats.seconds.values().sum()),
                ),
                (
                    tr("Distance parcourue", "Distance covered"),
                    distance(stats.distance),
                ),
                (
                    tr("Mondes terminés", "Worlds completed"),
                    format!("{} / {count}", finished.count()),
                ),
                (
                    tr("Drapeaux attrapés", "Flags reached"),
                    number(stats.finishes),
                ),
                (
                    tr("Monde préféré", "Favorite world"),
                    world(stats.favorite()),
                ),
                (
                    tr("Succès", "Achievements"),
                    format!("{unlocked} / {achievements}"),
                ),
            ],
        },
        Section {
            title: tr("Mouvements", "Moves"),
            rows: vec![
                (tr("Sauts", "Jumps"), number(stats.jumps)),
                (
                    tr("Sauts contre un mur", "Wall jumps"),
                    number(progress.wall_jumps),
                ),
                (tr("Dashs", "Dashes"), number(stats.dashes)),
                (tr("Glissades", "Slides"), number(stats.slides)),
                (
                    tr("Attaques vers le bas", "Ground pounds"),
                    number(stats.pounds),
                ),
                (tr("Ressorts", "Springs"), number(progress.springs)),
                (tr("Geysers", "Geysers"), number(progress.geysers)),
                (
                    tr("Brasses dans l'eau", "Swim strokes"),
                    number(stats.strokes),
                ),
            ],
        },
        Section {
            title: tr("Combats", "Fights"),
            rows: vec![
                (
                    tr("Ennemis battus", "Enemies beaten"),
                    number(progress.enemies),
                ),
                (
                    tr("dont en glissant", "while sliding"),
                    number(progress.strikes),
                ),
                (
                    tr("dont avec un pouvoir", "with a power"),
                    number(progress.powers),
                ),
                (
                    tr("Meilleur combo", "Best combo"),
                    match stats.combo {
                        0 => "-".into(),
                        combo => format!("x{combo}"),
                    },
                ),
                (tr("Boss battus", "Bosses beaten"), number(bosses)),
                (
                    tr("Briques cassées", "Bricks broken"),
                    number(progress.bricks),
                ),
            ],
        },
        Section {
            title: tr("Butin", "Loot"),
            rows: vec![
                (tr("Pièces gagnées", "Coins earned"), number(progress.coins)),
                (
                    tr("Grosses pièces", "Big coins"),
                    format!("{} / {}", medals.total(), medal::ALL),
                ),
            ],
        },
        Section {
            title: tr("Mésaventures", "Mishaps"),
            rows: vec![
                (tr("Morts", "Deaths"), number(stats.deaths.values().sum())),
                (
                    tr("dont tombé dans un trou", "by falling into a pit"),
                    number(stats.falls),
                ),
                (tr("dont brûlé", "by burning"), number(stats.burns)),
                (
                    tr("Monde le plus dur", "Hardest world"),
                    world(stats.hardest()),
                ),
            ],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_easy_to_read() {
        assert_eq!(
            [7, 1234, 1_234_567].map(number),
            ["7", "1 234", "1 234 567"]
        );
        assert_eq!(
            [45.9, 725.0, 11_220.0].map(duration),
            ["45 s", "12 min 05 s", "3 h 07 min"]
        );
        let tile = f64::from(TILE);
        assert_eq!(
            [850.0 * tile, 12_340.0 * tile].map(distance),
            ["850 m", "12,3 km"]
        );
    }

    #[test]
    fn feats_are_counted() {
        let mut stats = Stats::default();
        assert_eq!((stats.favorite(), stats.hardest()), (None, None));
        for (feat, level) in [
            (Feat::Jump, 1),
            (Feat::Strike(3), 1),
            (Feat::Strike(1), 1),
            (Feat::Death { fell: true }, 2),
            (Feat::Death { fell: false }, 4),
            (Feat::Death { fell: false }, 4),
        ] {
            stats.count(feat, level);
        }
        stats.seconds = [(1, 30.0), (4, 12.0)].into();
        assert_eq!((stats.jumps, stats.combo, stats.falls), (1, 3, 1));
        assert_eq!((stats.favorite(), stats.hardest()), (Some(1), Some(4)));
        // La sauvegarde garde tout, et une ancienne peut avoir moins de champs.
        let text = serde_json::to_string(&stats).unwrap();
        let read: Stats = serde_json::from_str(&text).unwrap();
        assert_eq!((read.deaths, read.seconds), (stats.deaths, stats.seconds));
        let old: Stats = serde_json::from_str(r#"{"jumps": 5}"#).unwrap();
        assert_eq!((old.jumps, old.dashes), (5, 0));
    }

    /// La page se remplit, meme pour un nouveau joueur.
    #[test]
    fn every_line_has_a_value() {
        let sections = sections(
            &Stats::default(),
            &Progress::default(),
            &BestTimes::default(),
            &Medals::default(),
            &Levels::load(),
        );
        let rows = sections.iter().flat_map(|section| &section.rows);
        assert!(rows.clone().all(|(_, value)| !value.is_empty()));
        assert_eq!(rows.count(), 26);
    }
}
