//! Les plantes ou grimper : le heros s'y accroche comme a une corde (voir
//! rope.rs), avec les memes gestes, mais elles ne se balancent pas. Dans un
//! niveau, une colonne de cases forme une seule plante. Elle pousse du sol, ou
//! pend d'un plafond.

use bevy::prelude::*;

use crate::{
    art::{Art, climber as image},
    level::{Level, LevelEntity, LevelFile, Theme},
    physics::TILE,
    player::Player,
    rope::Rope,
};

/// Son symbole en memoire, ecrit '¥' dans les fichiers (voir note.rs).
pub const CLIMBER: char = '\u{6}';

/// De combien le vent penche le haut, en pixels.
const BREEZE: f32 = 2.5;
/// Le sursaut quand il s'y accroche.
const JOLT: f32 = 3.0;

/// La plante dont cette case est le haut.
pub fn grow(file: &LevelFile, cell: IVec2) -> Option<Rope> {
    if file.at(cell + IVec2::Y) == CLIMBER {
        return None;
    }
    let below = (0..).take_while(|&down| file.at(cell - IVec2::Y * down) == CLIMBER);
    let length = below.count() as f32 * TILE;
    let top = Vec2::new(cell.x as f32 + 0.5, (cell.y + 1) as f32) * TILE;
    Some(Rope {
        top,
        plant: Some(length),
    })
}

/// Un morceau de tige.
#[derive(Component)]
pub struct Stalk {
    rope: usize,
    /// Sa place au repos, et sa hauteur dans la plante : de 0 a 1.
    home: Vec2,
    up: f32,
    /// Ce qui reste du sursaut, et s'il la tenait.
    jolt: f32,
    held: bool,
}

/// L'image d'un morceau, pour l'editeur.
pub fn sprite(art: &Art, theme: Theme) -> Sprite {
    art.climbers.sprite(image::first(theme) + image::STEM)
}

pub fn spawn_climbers(commands: &mut Commands, art: &Art, level: &Level) {
    let first = image::first(level.theme);
    for (rope, one) in level.ropes.iter().enumerate() {
        let Some(length) = one.plant else {
            continue;
        };
        let count = (length / TILE).round() as i32;
        let top = (one.top / TILE - Vec2::Y * 0.5).floor().as_ivec2();
        let hangs = level.is_solid(top + IVec2::Y);
        let rooted = level.is_solid(top - IVec2::Y * count);
        for part in 0..count {
            let last = part == count - 1;
            let cell = top - IVec2::Y * part;
            // La fleur est au bout libre : en bas, si elle pend.
            let (piece, flip_y) = if part == 0 && !hangs {
                (image::TIP, false)
            } else if last && !rooted {
                (image::TIP, true)
            } else if last {
                (image::FOOT, false)
            } else {
                (image::STEM + cell.y.rem_euclid(2) as usize, false)
            };
            let home = (cell.as_vec2() + 0.5) * TILE;
            let far = (part as f32 + 0.5) / count as f32;
            commands.spawn((
                LevelEntity,
                Stalk {
                    rope,
                    home,
                    up: if hangs { far } else { 1.0 - far },
                    jolt: 0.0,
                    held: false,
                },
                Sprite {
                    flip_y,
                    ..art.climbers.sprite(first + piece)
                },
                Transform::from_translation(home.extend(1.7)),
            ));
        }
    }
}

/// Le vent les penche un peu, et elles tremblent quand il s'y accroche.
pub fn climber_movement(
    time: Res<Time>,
    players: Query<&Player>,
    mut stalks: Query<(&mut Stalk, &mut Transform)>,
) {
    let now = time.elapsed_secs();
    let swings = players.iter().filter_map(|player| player.swing);
    let held: Vec<_> = swings.filter(|swing| swing.held).collect();
    for (mut stalk, mut place) in &mut stalks {
        let mine = held.iter().any(|swing| swing.rope == stalk.rope);
        if mine && !stalk.held {
            stalk.jolt = 1.0;
        }
        stalk.held = mine;
        stalk.jolt *= (-5.0 * time.delta_secs()).exp();
        let wind = (now * 1.4 + stalk.home.x * 0.02).sin() * BREEZE;
        let shiver = (now * 38.0).sin() * JOLT * stalk.jolt;
        place.translation.x = stalk.home.x + (wind + shiver) * stalk.up * stalk.up;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::{Input, PLAYER_SIZE, advance};

    struct Run {
        level: Level,
        player: Player,
        place: Vec2,
        velocity: Vec2,
        time: f32,
    }

    impl Run {
        /// Une plante de cette hauteur sur le sol ; le heros dans cette case.
        fn new(cells: std::ops::Range<i32>, hero: (f32, f32)) -> Self {
            let mut file = LevelFile::blank("Essai".into());
            for y in cells {
                file.paint(IVec2::new(40, y), CLIMBER).unwrap();
            }
            Self {
                level: Level::new(&file),
                player: Player::default(),
                place: Vec2::from(hero) * TILE,
                velocity: Vec2::ZERO,
                time: 0.0,
            }
        }

        fn go(&mut self, input: Input, seconds: f32, rate: f32) {
            for frame in 0..(seconds * rate) as i32 {
                self.time += 1.0 / rate;
                advance(
                    &mut self.player,
                    &mut self.place,
                    &mut self.velocity,
                    Input {
                        jump_pressed: input.jump_pressed && frame == 0,
                        ..input
                    },
                    &self.level,
                    &mut self.level.touched.clone(),
                    self.time,
                    1.0 / rate,
                );
            }
        }
    }

    fn climb(climb: f32) -> Input {
        Input { climb, ..default() }
    }

    /// Une colonne fait une seule plante, meme a cote d'une autre.
    #[test]
    fn a_column_is_one_plant() {
        let mut file = LevelFile::blank("Essai".into());
        for (x, y) in [(40, 2), (40, 3), (40, 4), (41, 3), (40, 7)] {
            file.paint(IVec2::new(x, y), CLIMBER).unwrap();
        }
        let level = Level::new(&file);
        let mut long: Vec<_> = level
            .ropes
            .iter()
            .map(|r| r.plant.unwrap() / TILE)
            .collect();
        long.sort_by(f32::total_cmp);
        assert_eq!(long, [1.0, 1.0, 3.0]);
    }

    /// Du sol il monte jusqu'en haut, y reste, redescend, et se retrouve debout.
    #[test]
    fn he_climbs_from_the_ground_and_back() {
        for rate in [30.0, 60.0, 144.0] {
            // Debout devant elle.
            let mut run = Run::new(2..10, (40.3, 2.0));
            run.place.y += PLAYER_SIZE.y / 2.0;
            run.player.grounded = true;
            run.go(Input::default(), 0.3, rate);
            assert!(run.player.grounded && !run.player.is_hanging());
            run.go(climb(1.0), 4.0, rate);
            assert!(run.player.is_hanging());
            assert!((run.place.y / TILE - 9.5).abs() < 0.1, "{}", run.place);
            assert_eq!(run.place.x, 40.5 * TILE);
            run.go(Input::default(), 1.0, rate);
            assert!((run.place.y / TILE - 9.5).abs() < 0.1, "il glisse");
            run.go(climb(-1.0), 4.0, rate);
            assert!(run.player.grounded && !run.player.is_hanging(), "{rate} Hz");
        }
    }

    /// En l'air il s'y accroche tout seul, et saute pour la lacher. En marchant,
    /// il passe devant.
    #[test]
    fn he_catches_it_in_the_air_only() {
        let right = Input {
            direction: 1.0,
            ..default()
        };
        let mut run = Run::new(2..10, (38.0, 2.6));
        run.go(right, 1.0, 60.0);
        assert!(run.place.x > 43.0 * TILE, "il est reste accroche");
        let mut run = Run::new(2..10, (38.6, 2.5));
        run.go(Input::default(), 0.2, 60.0);
        let jump = Input {
            jump_held: true,
            jump_pressed: true,
            ..right
        };
        run.go(jump, 0.6, 60.0);
        assert!(run.player.is_hanging());
        // Pousser ne le balance pas.
        run.go(right, 1.0, 60.0);
        assert!(run.place.x == 40.5 * TILE && run.velocity == Vec2::ZERO);
        run.go(jump, 0.5, 60.0);
        assert!(!run.player.is_hanging() && run.place.x > 42.0 * TILE);
    }

    /// Il ne lache pas sa caisse pour elle.
    #[test]
    fn full_paws_do_not_climb() {
        let mut run = Run::new(2..10, (40.5, 5.0));
        run.player.carries = true;
        run.go(climb(1.0), 1.0, 60.0);
        assert!(run.player.grounded && !run.player.is_hanging());
    }
}
