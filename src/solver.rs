//! Verifie que chaque niveau peut etre fini : un petit joueur automatique
//! cherche un chemin, avec les memes regles que le jeu et sans aucun bonus.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
};

use bevy::prelude::*;

use crate::{
    enemy::{Contact, Enemy},
    game::STOMP_BOUNCE,
    item::Item,
    level::{BOTTOM, Level, Levels},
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
    enemies: Vec<Enemy>,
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
            pound_pressed: false,
            dash_pressed: false, // chaque niveau doit etre faisable sans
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
        for enemy in &mut self.enemies {
            enemy.act(hero, level, DT);
        }

        // L'etoile et les ailes changeraient la suite : on les evite.
        let avoided = |item: &Item| matches!(item, Item::Star | Item::Wings);
        let mut dead = hero.y < BOTTOM
            || level.items.iter().any(|(item, place)| {
                avoided(item) && overlaps(hero, PLAYER_SIZE, *place, item.size())
            });
        let mut bounce = false;
        self.enemies.retain(|enemy| {
            let contact = enemy.contact(hero, self.velocity);
            let stomp = contact == Some(Contact::Stomp);
            bounce |= stomp;
            dead |= contact.is_some() && !stomp;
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

/// Nombre de cases a parcourir jusqu'au but, en volant et par les portails.
fn distances(level: &Level, goal: Vec2) -> Vec<u32> {
    let cell = |position: Vec2| (position / TILE).floor().as_ivec2();
    let index = |cell: IVec2| (cell.y * level.width + cell.x) as usize;
    let mut distances = vec![u32::MAX; (level.width * level.height) as usize];
    let mut queue = VecDeque::from([cell(goal)]);
    distances[index(cell(goal))] = 0;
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
    reach(level, None, MAX_STATES)
}

/// Pareil jusqu'a un objet, ou jusqu'au drapeau.
fn reach(
    level: &Level,
    target: Option<(Item, Vec2)>,
    max_states: usize,
) -> Result<Vec<(i8, bool)>, IVec2> {
    let distances = distances(level, target.map_or(level.flag, |(_, place)| place));
    let cost = |state: &State| {
        let cell = (state.position / TILE).floor().as_ivec2();
        let cell = cell.clamp(IVec2::ZERO, IVec2::new(level.width, level.height) - 1);
        let distance = distances[(cell.y * level.width + cell.x) as usize];
        (distance.min(9999) * 10 + state.frame as u32 / 8, distance)
    };
    // Chaque niveau doit etre faisable sans sauter contre les murs.
    let mut player = Player::default();
    player.wall_jumps = false;
    let mut states = vec![State {
        player,
        position: level.spawn,
        velocity: Vec2::ZERO,
        jump_held: false,
        touched: level.touched.clone(),
        enemies: level.enemies.clone(),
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
                    .map(|_| {
                        let end = state.step(level, state.action);
                        // Meme si l'objet est de ceux que le solveur evite.
                        let taken = target.is_some_and(|(item, place)| {
                            overlaps(state.position, PLAYER_SIZE, place, item.size())
                        });
                        if taken { End::Won } else { end }
                    })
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
        if states.len() > max_states {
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
    finish_all(|_| {});
}

/// Les briques cassees ne reviennent pas : on ne doit jamais rester bloque.
#[test]
fn bricks_are_never_needed() {
    finish_all(|level| {
        for y in 0..level.height {
            for x in 0..level.width {
                level.break_brick(IVec2::new(x, y));
            }
        }
    });
}

fn finish_all(prepare: impl Fn(&mut Level)) {
    let levels = Levels::load();
    // Un niveau par fil d'execution, pour aller plus vite.
    let failures: Vec<String> = std::thread::scope(|scope| {
        let solvers: Vec<_> = levels
            .names()
            .map(|(number, name)| {
                let mut level = Level::new(levels.get(number).unwrap());
                prepare(&mut level);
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

/// Chaque piece et chaque bonus peut etre pris, sans dash ni saut mural.
#[test]
fn every_item_can_be_taken() {
    let levels = Levels::load();
    let all: Vec<_> = levels
        .names()
        .map(|(number, _)| (number, Level::new(levels.get(number).unwrap())))
        .collect();
    let jobs: Vec<_> = all
        .iter()
        .flat_map(|(number, level)| level.items.iter().map(move |item| (*number, level, *item)))
        .collect();
    let next = AtomicUsize::new(0);
    let missing = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(4, |count| count.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some((number, level, item)) = jobs.get(next.fetch_add(1, Relaxed)) {
                    if reach(level, Some(*item), 1_500_000).is_err() {
                        let cell = (item.1 / TILE).floor().as_ivec2();
                        missing.lock().unwrap().push(format!(
                            "niveau {number}, colonne {}, ligne {}",
                            cell.x + 1,
                            level.height - cell.y
                        ));
                    }
                }
            });
        }
    });
    let mut missing = missing.into_inner().unwrap();
    missing.sort();
    assert!(missing.is_empty(), "hors d'atteinte : {missing:#?}");
}
