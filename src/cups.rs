//! Les coupes des niveaux caches : une par niveau, de bronze, d'argent ou d'or
//! selon la facon dont on le traverse. Leur ecran est dans achievements/podium.rs.

use std::{collections::BTreeMap, fs};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    game::Game,
    item::Item,
    lang::tr,
    level::{CUSTOM, Level, Levels},
    menu::AppState,
    physics::TILE,
    player::{Player, player_movement},
    players::player_path,
    save::write_json,
    sound::Sfx,
};

const FILE: &str = "cups.json";

/// De la moins belle a la plus belle, comme dans cups.png.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Cup {
    /// Arriver au tuyau du bout.
    Bronze,
    /// Avec toutes les pieces et les gemmes.
    Silver,
    /// Et sans etre touche une seule fois.
    Gold,
}

impl Cup {
    pub const ALL: [Self; 3] = [Self::Bronze, Self::Silver, Self::Gold];

    fn earned(complete: bool, hit: bool) -> Self {
        match (complete, hit) {
            (true, false) => Self::Gold,
            (true, true) => Self::Silver,
            _ => Self::Bronze,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Bronze => tr("Bronze", "Bronze"),
            Self::Silver => tr("Argent", "Silver"),
            Self::Gold => tr("Or", "Gold"),
        }
    }

    pub fn rule(self) -> &'static str {
        match self {
            Self::Bronze => tr("aller jusqu'au bout", "reach the end"),
            Self::Silver => tr(
                "avec toutes les pièces et gemmes",
                "with every coin and gem",
            ),
            Self::Gold => tr("tout, sans être touché", "everything, without being hit"),
        }
    }
}

/// La meilleure de chaque niveau. Le format du fichier : {"2": "gold"}
#[derive(Resource, Default, Serialize, Deserialize)]
pub struct Cups(BTreeMap<usize, Cup>);

impl Cups {
    pub fn load() -> Self {
        let Ok(text) = fs::read_to_string(player_path(FILE)) else {
            return Self::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            warn!("Coupes illisibles : {error}");
            // Mises de cote, pour ne pas les ecraser.
            let _ = fs::rename(player_path(FILE), player_path("cups.bad.json"));
            Self::default()
        })
    }

    pub fn store(&self) {
        if let Err(error) = write_json(FILE, self) {
            warn!("Impossible d'enregistrer les coupes : {error}");
        }
    }

    pub fn get(&self, level: usize) -> Option<Cup> {
        self.0.get(&level).copied()
    }

    /// Garde la meilleure. Vrai si c'est celle-ci.
    pub fn keep(&mut self, level: usize, cup: Cup) -> bool {
        let better = self.get(level) < Some(cup);
        if better {
            self.0.insert(level, cup);
        }
        better
    }

    /// Combien de ces niveaux ont au moins cette coupe.
    pub fn count(&self, cup: Cup, hiding: &[usize]) -> usize {
        let has = |level: &&usize| self.get(**level) >= Some(cup);
        hiding.iter().filter(has).count()
    }
}

/// Les niveaux qui en cachent un autre.
pub fn hiding(levels: &Levels) -> Vec<usize> {
    let hides = |number: &usize| {
        levels
            .get(*number)
            .is_some_and(|file| file.hidden.is_some())
    };
    let numbers = levels.names().map(|(number, _)| number);
    numbers.filter(hides).collect()
}

/// Une coupe vient d'etre gagnee (voir `pipe::draw_welcome`).
#[derive(Message, Clone, Copy)]
pub struct CupWon {
    pub cup: Cup,
    /// Avec elle, tous les niveaux caches ont au moins cette coupe.
    pub step: bool,
}

/// Une traversee en cours, depuis le tuyau d'arrivee.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Run {
    hit: bool,
    /// Combien de temps il est encore invincible : ca remonte quand on le touche.
    invincible: f32,
}

/// Suit la traversee. Vrai quand il entre dans le tuyau du bout : il faut etre
/// venu par l'autre, pas par celui-la.
fn follow(run: &mut Option<Run>, level: &Level, x: f32, player: &Player) -> bool {
    if let Some((from, to)) = player.trip.map(|trip| trip.ends()) {
        let came = level.hidden_at(from.x).is_some();
        let goes = level.hidden_at(to.x).is_some();
        let mut inside = level.pipes.iter().map(|(_, inside)| *inside);
        // Le tuyau d'arrivee est le premier des deux.
        let first = inside.find(|inside| level.hidden_at(inside.x).is_some());
        if goes {
            *run = (first == Some(to)).then(Run::default);
            if let Some(run) = run {
                run.invincible = player.invincible;
            }
        }
        return came
            && run.take().is_some_and(|ended| {
                let won = first != Some(from);
                if won {
                    *run = Some(ended);
                }
                won
            });
    }
    if level.hidden_at(x).is_none() || player.death.is_some() {
        *run = None;
    }
    if let Some(run) = run {
        run.hit |= player.invincible > run.invincible;
        run.invincible = player.invincible;
    }
    false
}

/// Les pieces et les gemmes posees dans le niveau cache ont toutes ete prises.
/// Celles qui sortent des blocs ne comptent pas.
fn is_complete<'a>(level: &Level, left: impl Iterator<Item = (&'a Item, Vec2)>) -> bool {
    let counts = |item: &Item| matches!(item, Item::Coin | Item::Gem);
    let mut left = left.filter(|(item, place)| counts(item) && level.hidden_at(place.x).is_some());
    !left.any(|(item, place)| {
        let near = |at: Vec2| (at - place).abs().max_element() < TILE / 2.0;
        level.items.iter().any(|(one, at)| one == item && near(*at))
    })
}

#[allow(clippy::too_many_arguments)]
fn win_cups(
    level: Res<Level>,
    levels: Res<Levels>,
    game: Res<Game>,
    hero: Single<(&Transform, &Player)>,
    items: Query<(&Item, &Transform), Without<Player>>,
    mut run: Local<Option<Run>>,
    mut cups: ResMut<Cups>,
    mut won: MessageWriter<CupWon>,
    mut sfx: MessageWriter<Sfx>,
) {
    let (place, player) = hero.into_inner();
    if !follow(&mut run, &level, place.translation.x, player) {
        return;
    }
    let Some(ended) = run.take().filter(|_| game.counts() || game.level == CUSTOM) else {
        return;
    };
    let left = items.iter();
    let left = left.map(|(item, place)| (item, place.translation.truncate()));
    let cup = Cup::earned(is_complete(&level, left), ended.hit);
    // Dans un niveau du joueur, elle se montre mais ne se garde pas.
    if !game.counts() {
        sfx.write(Sfx::Achievement);
        won.write(CupWon { cup, step: false });
        return;
    }
    let hiding = hiding(&levels);
    let full = |cups: &Cups| cups.count(cup, &hiding) == hiding.len();
    let before = full(&cups);
    if cups.get(game.level) < Some(cup) {
        cups.keep(game.level, cup);
        cups.store();
        sfx.write(Sfx::Achievement);
    }
    let step = full(&cups) && !before;
    won.write(CupWon { cup, step });
}

pub struct CupsPlugin;

impl Plugin for CupsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Cups::load())
            .add_message::<CupWon>()
            .add_systems(
                Update,
                win_cups
                    .after(player_movement)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipe::Trip;

    #[test]
    fn the_best_cup_is_kept() {
        let mut cups = Cups::default();
        assert!(cups.keep(2, Cup::Silver));
        assert!(!cups.keep(2, Cup::Bronze) && !cups.keep(2, Cup::Silver));
        assert!(cups.keep(4, Cup::Gold));
        let text = serde_json::to_string(&cups).unwrap();
        assert_eq!(text, r#"{"2":"silver","4":"gold"}"#);
        let read: Cups = serde_json::from_str(&text).unwrap();
        // La meilleure compte aussi pour les autres marches.
        let counts = Cup::ALL.map(|cup| read.count(cup, &[2, 4, 5]));
        assert_eq!(counts, [2, 2, 1]);
    }

    #[test]
    fn the_cup_depends_on_the_run() {
        let cups = [(false, false), (false, true), (true, true), (true, false)];
        assert_eq!(
            cups.map(|(complete, hit)| Cup::earned(complete, hit)),
            [Cup::Bronze, Cup::Bronze, Cup::Silver, Cup::Gold]
        );
    }

    /// Dans chaque niveau cache : du premier tuyau au dernier, et pas autrement.
    #[test]
    fn only_a_whole_run_counts() {
        let levels = Levels::load();
        for number in hiding(&levels) {
            let level = Level::new(levels.get(number).unwrap());
            let pipes = level.pipes.iter().copied();
            let ends: Vec<_> = pipes
                .filter(|(_, inside)| level.hidden_at(inside.x).is_some())
                .collect();
            let [(entrance, arrival), (back, exit)] = ends[..] else {
                panic!("{number}");
            };
            let taking = |from, to| {
                let mut hero = Player::default();
                hero.trip = Some(Trip::new(from, to));
                hero
            };
            let walking = |invincible| {
                let mut hero = Player::default();
                hero.invincible = invincible;
                hero
            };
            let middle = (arrival.x + exit.x) / 2.0;
            let play = |steps: &[(f32, Player)]| {
                let mut run = None;
                let won = steps
                    .iter()
                    .fold(false, |_, (x, hero)| follow(&mut run, &level, *x, hero));
                (won, run.is_some_and(|run| run.hit))
            };
            let enter = || (arrival.x, taking(entrance, arrival));
            let leave = || (exit.x, taking(exit, back));
            assert_eq!(
                play(&[enter(), (middle, walking(0.0)), leave()]),
                (true, false)
            );
            // Touche en chemin.
            let hit = [(middle, walking(1.0)), (middle, walking(0.0))];
            let [a, b] = hit;
            assert_eq!(play(&[enter(), a, b, leave()]), (true, true));
            // Encore invincible en arrivant : ca ne compte pas.
            let mut late = taking(entrance, arrival);
            late.invincible = 0.8;
            let steps = [(arrival.x, late), (middle, walking(0.5)), leave()];
            assert_eq!(play(&steps), (true, false));
            // Entre par la fin, ressorti par le debut, ou mort en route.
            assert!(!play(&[(exit.x, taking(back, exit)), leave()]).0);
            assert!(!play(&[enter(), (arrival.x, taking(arrival, entrance))]).0);
            assert!(!play(&[enter(), (level.spawn.x, walking(0.0)), leave()]).0);

            // Il y a des pieces a prendre, et il les faut toutes.
            let all = || level.items.iter().map(|(item, place)| (item, *place));
            assert!(!is_complete(&level, all()));
            let outside = all().filter(|(_, place)| level.hidden_at(place.x).is_none());
            assert!(is_complete(&level, outside));
        }
    }
}
