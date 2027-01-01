//! La musique reagit : des instruments s'y ajoutent quand il y a du danger,
//! contre un boss, et pendant une serie d'ennemis battus. Leurs couches se
//! melangent dans muffle.rs, et sont composees par generate_music.py.

use bevy::prelude::*;

use crate::{
    enemy::Enemy,
    fear::Streak,
    game::{Game, Status},
    ghost::{Ghost, Mood},
    level::Level,
    menu::AppState,
    muffle::{Layer, set_layer},
    physics::{TILE, step},
    player::Player,
};

/// Un ennemi plus loin ne menace pas encore.
const REACH: Vec2 = Vec2::new(9.0 * TILE, 5.0 * TILE);
/// A partir de quelle menace la musique se tend : deux ennemis ordinaires, ou
/// un seul qui charge ou qui est coriace.
const TENSE: u32 = 2;
/// Le danger passe, elle reste tendue ce temps-la : elle n'hesite pas.
const HOLD: f32 = 2.5;

pub struct TensionPlugin;

impl Plugin for TensionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, feel);
    }
}

/// A quel point cet ennemi menace le heros.
fn threat(enemy: &Enemy, hero: Vec2, level: &Level) -> u32 {
    let gap = (hero - enemy.position).abs();
    let far = gap.x > REACH.x || gap.y > REACH.y;
    if far || enemy.is_dozing() || enemy.is_afraid() || !enemy.notices(hero, level) {
        return 0;
    }
    let fierce =
        enemy.hunts() || enemy.is_tough() || enemy.is_charging() || enemy.is_about_to_charge();
    if fierce { TENSE } else { 1 }
}

/// Un fantome le poursuit.
fn is_haunted(ghosts: &[Ghost]) -> bool {
    ghosts
        .iter()
        .any(|ghost| ghost.body().is_some() && ghost.mood() == Mood::Chase)
}

/// Les couches a entendre, dans l'ordre de `Layer::ALL`.
fn layers(
    game: &Game,
    level: &Level,
    (hero, player, streak): (Vec2, &Player, &Streak),
    enemies: impl Iterator<Item = u32>,
) -> [bool; 2] {
    let boss = level.boss.as_ref();
    let fights = boss.is_some_and(|boss| boss.is_fighting());
    let furious = boss.is_some_and(|boss| boss.is_furious());
    // Une etoile, ou un coup qu'il vient de prendre : rien ne le touche.
    let exposed = player.death.is_none() && !player.is_safe();
    let drowns = level.tides.iter().any(|tide| tide.chases(hero));
    let hunted = exposed && (drowns || is_haunted(&level.ghosts) || enemies.sum::<u32>() >= TENSE);
    [
        game.lives == 1 || fights || hunted,
        furious || streak.is_on(),
    ]
}

fn feel(
    time: Res<Time>,
    state: Res<State<AppState>>,
    game: Res<Game>,
    level: Option<Res<Level>>,
    hero: Option<Single<(&Transform, &Player, &Streak)>>,
    enemies: Query<&Enemy>,
    mut tense: Local<f32>,
) {
    // En pause, la musique attend telle quelle.
    if *state.get() == AppState::Paused {
        return;
    }
    let playing = *state.get() == AppState::Playing && game.status == Status::Playing;
    let (Some(level), Some(hero), true) = (level, hero, playing) else {
        *tense = 0.0;
        for layer in Layer::ALL {
            set_layer(layer, false);
        }
        return;
    };
    let (place, player, streak) = *hero;
    let place = place.translation.truncate();
    let threats = enemies.iter().map(|enemy| threat(enemy, place, &level));
    let [danger, rush] = layers(&game, &level, (place, player, streak), threats);
    *tense = if danger { HOLD } else { *tense - step(&time) };
    set_layer(Layer::Danger, *tense > 0.0);
    set_layer(Layer::Rush, rush);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        boss::{self, Boss},
        level::LevelFile,
    };

    /// Un sol plat, et ces ennemis a partir de la colonne 20.
    fn meadow(symbols: &str) -> Level {
        let mut file = LevelFile::blank("Essai".into());
        for (x, symbol) in (20..).step_by(2).zip(symbols.chars()) {
            file.paint(IVec2::new(x, 2), symbol).unwrap();
        }
        Level::new(&file)
    }

    fn heard(level: &Level, column: f32, game: &Game, player: &Player) -> [bool; 2] {
        let hero = Vec2::new(column, 2.5) * TILE;
        let threats = level.enemies.iter().map(|enemy| threat(enemy, hero, level));
        layers(game, level, (hero, player, &Streak::default()), threats)
    }

    #[test]
    fn only_real_threats_tense_the_music() {
        let (game, player) = (Game::default(), Player::default());
        for (symbols, column, danger) in [
            ("", 16.0, false),
            ("E", 16.0, false),
            ("EE", 16.0, true),
            // Trop loin.
            ("EE", 5.0, false),
        ] {
            let level = meadow(symbols);
            let found = heard(&level, column, &game, &player);
            assert_eq!(found, [danger, false], "{symbols} depuis {column}");
        }
        // L'etoile le protege.
        let mut star = Player::default();
        star.star = 5.0;
        assert_eq!(heard(&meadow("EE"), 16.0, &game, &star), [false; 2]);
    }

    #[test]
    fn the_last_life_is_a_danger() {
        let mut game = Game::default();
        game.lives = 1;
        let found = heard(&meadow(""), 16.0, &game, &Player::default());
        assert_eq!(found, [true, false]);
    }

    #[test]
    fn a_boss_brings_the_drums_once_awake() {
        let mut level = meadow("");
        let (left, right) = (30.0 * TILE, 50.0 * TILE);
        level.boss = Some(Boss::new(
            boss::Kind::Captain,
            left,
            right,
            2.0 * TILE,
            40.0 * TILE,
        ));
        let (game, player) = (Game::default(), Player::default());
        assert_eq!(heard(&level, 16.0, &game, &player), [false; 2]);
        let boss = level.boss.as_mut().unwrap();
        (0..60).for_each(|_| _ = boss.act(Vec2::new(38.0, 2.5) * TILE, 1.0 / 60.0));
        assert!(boss.is_fighting());
        assert_eq!(heard(&level, 38.0, &game, &player), [true, false]);
    }
}
