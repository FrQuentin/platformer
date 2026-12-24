//! Verifie que chaque niveau peut etre fini : un petit joueur automatique
//! cherche un chemin, avec les memes regles que le jeu et sans aucun bonus.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
};

use bevy::prelude::*;

use crate::{
    enemy::{ENEMY_SIZE, ENEMY_SLEEP, is_stomp, walk},
    game::STOMP_BOUNCE,
    item::Item,
    level::{Level, Levels},
    physics::{TILE, overlaps},
    player::{Input, PLAYER_SIZE, Player, advance},
};

const DT: f32 = 1.0 / 60.0;
/// Une decision est gardee pendant autant d'images.
const HOLD: usize = 6;
/// Au-dela, on considere que le niveau est infaisable.
const MAX_STATES: usize = 600_000;

#[derive(Clone)]
struct State {
    player: Player,
    position: Vec2,
    velocity: Vec2,
    jump_held: bool,
    touched: Vec<f32>,
    /// (position, vitesse, direction)
    enemies: Vec<(Vec2, Vec2, f32)>,
    frame: usize,
    /// L'etat precedent et la decision prise, pour retrouver le chemin.
    parent: usize,
    action: (i8, bool),
}

#[derive(PartialEq)]
enum End {
    Alive,
    Dead,
    Won,
}

impl State {
    fn step(&mut self, level: &Level, (direction, jump): (i8, bool)) -> End {
        self.frame += 1;
        let time = self.frame as f32 * DT;
        let input = Input {
            direction: direction.into(),
            jump_held: jump,
            jump_pressed: jump && !self.jump_held,
        };
        self.jump_held = jump;
        advance(
            &mut self.player,
            &mut self.position,
            &mut self.velocity,
            input,
            level,
            &mut self.touched,
            time,
            DT,
        );
        let hero = self.position;
        for (position, velocity, direction) in &mut self.enemies {
            if (position.x - hero.x).abs() <= ENEMY_SLEEP {
                walk(position, velocity, direction, level, DT);
            }
        }

        // L'etoile et les ailes changeraient la suite : on les evite.
        let avoided = |item: &Item| matches!(item, Item::Star | Item::Wings);
        let mut dead = hero.y < -TILE
            || level.items.iter().any(|(item, place)| {
                avoided(item) && overlaps(hero, PLAYER_SIZE, *place, item.size())
            });
        let mut bounce = false;
        self.enemies.retain(|(enemy, ..)| {
            if !overlaps(hero, PLAYER_SIZE, *enemy, ENEMY_SIZE) {
                return true;
            }
            let stomp = is_stomp(hero, self.velocity, *enemy);
            bounce |= stomp;
            dead |= !stomp;
            !stomp
        });
        if bounce {
            self.velocity.y = STOMP_BOUNCE;
        }
        // Une marge : un humain n'est pas precis au pixel.
        let hero_size = PLAYER_SIZE + 4.0;
        dead |= level.hazards.iter().any(|hazard| {
            (hazard.home.x - hero.x).abs() < 5.0 * TILE
                && hazard
                    .area(time)
                    .is_some_and(|(center, size)| overlaps(hero, hero_size, center, size))
        });

        if dead {
            End::Dead
        } else if hero.x >= level.flag.x {
            End::Won
        } else {
            End::Alive
        }
    }

    /// Deux etats aussi proches sont consideres comme identiques.
    fn key(&self) -> [i32; 7] {
        let round = |value: f32, step: f32| (value / step).round() as i32;
        [
            round(self.position.x, 10.0),
            round(self.position.y, 10.0),
            round(self.velocity.x, 130.0),
            round(self.velocity.y, 120.0),
            i32::from(self.player.grounded) * 2 + i32::from(self.jump_held),
            self.frame as i32 / 20,
            self.enemies.len() as i32,
        ]
    }
}

/// Nombre de cases a parcourir jusqu'au drapeau, en volant et par les portails.
fn distances(level: &Level) -> Vec<u32> {
    let cell = |position: Vec2| (position / TILE).floor().as_ivec2();
    let index = |cell: IVec2| (cell.y * level.width + cell.x) as usize;
    let mut distances = vec![u32::MAX; (level.width * level.height) as usize];
    let mut queue = VecDeque::from([cell(level.flag)]);
    distances[index(cell(level.flag))] = 0;
    while let Some(current) = queue.pop_front() {
        let next = distances[index(current)] + 1;
        let around = [IVec2::X, -IVec2::X, IVec2::Y, -IVec2::Y].map(|side| current + side);
        // A l'envers : de la sortie vers l'entree.
        let portals = level
            .portals
            .iter()
            .filter(|(_, exit)| cell(*exit) == current);
        for neighbor in around.into_iter().chain(portals.map(|(a, _)| cell(*a))) {
            if neighbor.y >= 0
                && !level.is_solid(neighbor)
                && distances[index(neighbor)] == u32::MAX
            {
                distances[index(neighbor)] = next;
                queue.push_back(neighbor);
            }
        }
    }
    distances
}

/// Les decisions qui menent au drapeau, ou la case la plus proche atteinte.
fn solve(level: &Level) -> Result<Vec<(i8, bool)>, IVec2> {
    let distances = distances(level);
    let cost = |state: &State| {
        let cell = (state.position / TILE).floor().as_ivec2();
        let cell = cell.clamp(IVec2::ZERO, IVec2::new(level.width, level.height) - 1);
        let distance = distances[(cell.y * level.width + cell.x) as usize];
        (distance.min(9999) * 10 + state.frame as u32 / 8, distance)
    };
    let mut states = vec![State {
        player: Player::default(),
        position: level.spawn,
        velocity: Vec2::ZERO,
        jump_held: false,
        touched: level.touched.clone(),
        enemies: level
            .enemies
            .iter()
            .map(|e| (*e, Vec2::ZERO, -1.0))
            .collect(),
        frame: 0,
        parent: 0,
        action: (0, false),
    }];
    let mut queue = BinaryHeap::from([(Reverse(0), 0)]);
    let mut seen = HashSet::new();
    let mut best = (u32::MAX, IVec2::ZERO);

    while let Some((_, current)) = queue.pop() {
        for direction in [1, 0, -1] {
            for jump in [false, true] {
                let mut state = states[current].clone();
                state.parent = current;
                state.action = (direction, jump);
                let end = (0..HOLD)
                    .map(|_| state.step(level, state.action))
                    .find(|end| *end != End::Alive);
                match end {
                    Some(End::Dead) => continue,
                    Some(_) => {
                        let mut path = vec![state.action];
                        let mut index = current;
                        while index != 0 {
                            path.push(states[index].action);
                            index = states[index].parent;
                        }
                        path.reverse();
                        return Ok(path);
                    }
                    None => {}
                }
                if seen.insert(state.key()) {
                    let (cost, distance) = cost(&state);
                    if distance < best.0 {
                        best = (distance, (state.position / TILE).floor().as_ivec2());
                    }
                    queue.push((Reverse(cost), states.len()));
                    states.push(state);
                }
            }
        }
        if states.len() > MAX_STATES {
            break;
        }
    }
    Err(best.1)
}

#[test]
fn impossible_levels_are_detected() {
    // Sans son premier portail, le mur de la dimension neon est infranchissable.
    let levels = Levels::load();
    let mut level = Level::new(levels.get(12).unwrap());
    assert!(solve(&level).is_ok());
    level.portals.remove(0);
    assert!(solve(&level).is_err());
}

#[test]
fn every_level_can_be_finished() {
    let levels = Levels::load();
    // Un niveau par fil d'execution, pour aller plus vite.
    let failures: Vec<String> = std::thread::scope(|scope| {
        let solvers: Vec<_> = levels
            .names()
            .map(|(number, name)| {
                let level = Level::new(levels.get(number).unwrap());
                scope.spawn(move || match solve(&level) {
                    Ok(path) => {
                        let seconds = (path.len() * HOLD) as f32 * DT;
                        println!("{number}. {name} : fini en {seconds:.0} s");
                        None
                    }
                    Err(cell) => {
                        let line = level.height - cell.y;
                        Some(format!(
                            "{number}. {name} : bloque colonne {}, ligne {line}",
                            cell.x + 1
                        ))
                    }
                })
            })
            .collect();
        solvers
            .into_iter()
            .filter_map(|solver| solver.join().unwrap())
            .collect()
    });
    assert!(failures.is_empty(), "{failures:#?}");
}
