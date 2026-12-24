//! Le dessin du niveau et sa construction.

use bevy::{platform::collections::HashMap, prelude::*};

use crate::{
    art::{Animated, Art},
    enemy::spawn_enemy,
    physics::TILE,
    player::spawn_player,
};

// # sol   B brique   ? bloc a piece   T tuyau   o piece
// E ennemi   P depart   F drapeau
pub const LEVEL: [&str; 15] = [
    "....................................................................................................",
    "....................................................................................................",
    "....................................................................................................",
    "....................................................................................................",
    "....................................................................................................",
    "....................................................................................................",
    "............................................................oooo....................................",
    "............................................................####....................................",
    "...........o.o...............oooo...................................................#...............",
    "..........B?B?B..............####........................................oo........##...............",
    "............................................TT........BB?BB.......................###...............",
    "................................TT..........TT...........................##......####...............",
    "..P...............E.............TT.E....E...TT...................E..E...........#####..E......F.....",
    "########################...#####################...#####################....########################",
    "########################...#####################...#####################....########################",
];

#[derive(Resource)]
pub struct Level {
    pub width: i32,
    pub height: i32,
    /// Tuiles solides. La valeur est l'entite, pour pouvoir modifier les blocs "?".
    pub solids: HashMap<IVec2, (Entity, char)>,
    pub spawn: Vec2,
}

impl Level {
    pub fn is_solid(&self, cell: IVec2) -> bool {
        // Les bords gauche et droit sont des murs ; le bas est ouvert (trous).
        cell.x < 0 || cell.x >= self.width || self.solids.contains_key(&cell)
    }
}

/// Tout ce qui est detruit quand on recommence le niveau.
#[derive(Component)]
pub struct LevelEntity;

#[derive(Component)]
pub struct Coin;

#[derive(Component)]
pub struct Flag;

pub fn spawn_level(mut commands: Commands, art: Res<Art>) {
    let height = LEVEL.len() as i32;
    let width = LEVEL[0].len() as i32;
    let mut solids = HashMap::default();
    let mut spawn = Vec2::ZERO;

    for (row, line) in LEVEL.iter().enumerate() {
        for (col, symbol) in line.chars().enumerate() {
            // La ligne 0 est en haut, alors que l'axe Y de Bevy monte.
            let cell = IVec2::new(col as i32, height - 1 - row as i32);
            let center = (cell.as_vec2() + 0.5) * TILE;

            // Le caractere d'une case voisine (pour choisir le morceau de tuyau).
            let at = |r: usize, c: usize| LEVEL[r].as_bytes()[c] as char;

            match symbol {
                '#' | 'B' | '?' | 'T' => {
                    let index = match symbol {
                        // Herbe seulement s'il n'y a pas de terre au-dessus.
                        '#' if row > 0 && at(row - 1, col) == '#' => 1,
                        '#' => 0,
                        'B' => 2,
                        '?' => 3,
                        _ => {
                            let top = row == 0 || at(row - 1, col) != 'T';
                            let left = col == 0 || at(row, col - 1) != 'T';
                            match (top, left) {
                                (true, true) => 6,
                                (true, false) => 7,
                                (false, true) => 8,
                                (false, false) => 9,
                            }
                        }
                    };
                    let mut entity = commands.spawn((
                        LevelEntity,
                        art.tiles.sprite(index),
                        Transform::from_translation(center.extend(0.0)),
                    ));
                    if symbol == '?' {
                        entity.insert(Animated {
                            first: 3,
                            frames: 2,
                            fps: 3.0,
                        });
                    }
                    solids.insert(cell, (entity.id(), symbol));
                }
                'o' => {
                    commands.spawn((
                        LevelEntity,
                        Coin,
                        art.coin.sprite(0),
                        Animated {
                            first: 0,
                            frames: 4,
                            fps: 8.0,
                        },
                        Transform::from_translation(center.extend(1.0)),
                    ));
                }
                'E' => spawn_enemy(&mut commands, &art, center),
                'P' => spawn = center,
                'F' => {
                    // Le mat : 6 tuiles de haut, pose sur le sol.
                    let pole = center + Vec2::Y * TILE * 2.5;
                    commands.spawn((
                        LevelEntity,
                        Flag,
                        Sprite::from_color(Color::WHITE, Vec2::new(6.0, TILE * 6.0)),
                        Transform::from_translation(pole.extend(1.0)),
                        children![(
                            art.flag.sprite(0),
                            Animated {
                                first: 0,
                                frames: 2,
                                fps: 4.0,
                            },
                            Transform::from_xyz(19.0, TILE * 3.0 - 16.0, 0.0),
                        )],
                    ));
                }
                _ => {}
            }
        }
    }

    spawn_player(&mut commands, &art, spawn);

    commands.insert_resource(Level {
        width,
        height,
        solids,
        spawn,
    });
}
