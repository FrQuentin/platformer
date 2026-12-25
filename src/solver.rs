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
    difficulty::Difficulty,
    enemy::{Contact, Enemy},
    game::STOMP_BOUNCE,
    icicle::Icicle,
    item::Item,
    level::{BOTTOM, DEPTH, Level, Levels},
    mine::{self, Mine},
    physics::{TILE, overlaps},
    plant::Plant,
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
    icicles: Vec<Icicle>,
    plants: Vec<Plant>,
    mines: Vec<Mine>,
    frame: usize,
}

impl State {
    /// Une image de plus. Faux s'il en meurt.
    fn step(&mut self, level: &Level, (direction, jump): (i8, bool)) -> bool {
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

        // L'etoile et les ailes changeraient la suite : on les evite. Les
        // pouvoirs, eux, ne font qu'enlever des ennemis.
        let avoided = |item: &Item| matches!(item, Item::Star | Item::Wings);
        let mut dead = self.player.crushed
            || hero.y < BOTTOM
            || level.items.iter().any(|(item, place)| {
                avoided(item) && overlaps(hero, PLAYER_SIZE, *place, item.size())
            });
        let mut bounce = false;
        self.enemies.retain_mut(|enemy| {
            let contact = enemy.contact(hero, self.velocity);
            let stomp = contact == Some(Contact::Stomp);
            bounce |= stomp;
            dead |= contact.is_some() && !stomp;
            !(stomp && enemy.take_stomp())
        });
        if bounce {
            self.velocity.y = STOMP_BOUNCE;
        }
        // Une marge : un humain n'est pas precis au pixel.
        let hero_size = PLAYER_SIZE + 4.0;
        dead |= level.hazards.iter().any(|hazard| {
            (hazard.home.x - hero.x).abs() < hazard.reach()
                && hazard
                    .area(time)
                    .is_some_and(|(center, size)| overlaps(hero, hero_size, center, size))
        });

        for plant in &mut self.plants {
            plant.act(hero, level, DT);
            let mut areas = plant.area().into_iter().chain(plant.fire_area());
            dead |= areas.any(|(center, size)| overlaps(hero, hero_size, center, size));
        }
        mine::act_all(&mut self.mines, hero, DT);
        dead |= self.mines.iter().any(|mine| mine.hurts(hero, 4.0));
        for icicle in &mut self.icicles {
            icicle.act(hero, DT);
            let area = icicle.area();
            dead |= area.is_some_and(|(center, size)| overlaps(hero, hero_size, center, size));
        }

        !dead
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

/// La place d'une case, sous-sol compris, dans un tableau.
fn index(level: &Level, cell: IVec2) -> usize {
    let cell = cell.clamp(
        IVec2::new(0, -DEPTH),
        IVec2::new(level.width, level.height) - 1,
    );
    ((cell.y + DEPTH) * level.width + cell.x) as usize
}

/// Nombre de cases a parcourir jusqu'au but, en volant et par les portails.
fn distances(level: &Level, goal: Vec2) -> Vec<u32> {
    let cell = |position: Vec2| (position / TILE).floor().as_ivec2();
    let index = |cell: IVec2| index(level, cell);
    let mut distances = vec![u32::MAX; (level.width * (level.height + DEPTH)) as usize];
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
            if neighbor.y >= -DEPTH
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

/// Le joueur automatique au debut du niveau.
fn start(level: &Level, position: Vec2) -> State {
    // Chaque niveau doit etre faisable sans sauter contre les murs.
    let mut player = Player::default();
    player.wall_jumps = false;
    State {
        player,
        position,
        velocity: Vec2::ZERO,
        jump_held: false,
        touched: level.touched.clone(),
        enemies: level.enemies.clone(),
        icicles: level.icicles.clone(),
        plants: level.plants.clone(),
        mines: level.mines.clone(),
        frame: 0,
    }
}

/// Va de point de passage en point de passage, puis au drapeau. Donne l'etat
/// au debut de chaque etape et a la fin, ou la case la plus proche atteinte.
fn solve(level: &Level) -> Result<Vec<State>, IVec2> {
    let mut stops: Vec<_> = level
        .items
        .iter()
        .filter(|(item, _)| *item == Item::Checkpoint)
        .copied()
        .collect();
    stops.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
    let mut states = vec![start(level, level.spawn)];
    for target in stops.into_iter().map(Some).chain([None]) {
        let state = reach(level, states.last().unwrap(), target)?;
        states.push(state);
    }
    Ok(states)
}

/// Il peut survivre un moment, en faisant toujours la meme chose.
fn has_a_way_out(level: &Level, state: &State) -> bool {
    [1, 0, -1].into_iter().any(|direction| {
        [false, true].into_iter().any(|jump| {
            let mut state = state.clone();
            (0..40).all(|_| state.step(level, (direction, jump)))
        })
    })
}

/// Cherche un chemin jusqu'a un objet, ou jusqu'au drapeau.
fn reach(level: &Level, from: &State, target: Option<(Item, Vec2)>) -> Result<State, IVec2> {
    let goal = target.map_or(level.flag, |(_, place)| place);
    let distances = distances(level, goal);
    let cost = |state: &State| {
        let cell = (state.position / TILE).floor().as_ivec2();
        let distance = distances[index(level, cell)];
        (distance.min(9999) * 10 + state.frame as u32 / 8, distance)
    };
    let mut first = from.clone();
    // Les ennemis trop loin de cette etape dorment : inutile de les copier.
    let (left, right) = (from.position.x.min(goal.x), from.position.x.max(goal.x));
    let near = left - 30.0 * TILE..right + 30.0 * TILE;
    let dark = level.is_dark(goal.x) || level.is_dark(from.position.x);
    let start = from.position.x;
    first.enemies.retain(|enemy| {
        let x = enemy.position.x;
        if dark {
            // Du monde normal, seulement ceux autour de la porte.
            level.is_dark(x) || (x - level.outside(start)).abs() < 30.0 * TILE
        } else {
            near.contains(&x)
        }
    });
    let mut states = vec![first];
    let mut queue = BinaryHeap::from([(Reverse(0), 0)]);
    let mut seen = HashSet::new();
    let mut best = (u32::MAX, IVec2::ZERO);

    while let Some((_, current)) = queue.pop() {
        for direction in [1, 0, -1] {
            for jump in [false, true] {
                let mut state = states[current].clone();
                let mut alive = true;
                for _ in 0..HOLD {
                    alive = state.step(level, (direction, jump));
                    // Meme si l'objet est de ceux que le solveur evite.
                    let won = match target {
                        // Une etape repart d'ici : il ne doit pas y etre coince
                        // contre un ennemi.
                        Some((Item::Checkpoint, place)) => {
                            alive
                                && overlaps(
                                    state.position,
                                    PLAYER_SIZE,
                                    place,
                                    Item::Checkpoint.size(),
                                )
                                && has_a_way_out(level, &state)
                        }
                        Some((item, place)) => {
                            overlaps(state.position, PLAYER_SIZE, place, item.size())
                        }
                        None => alive && level.is_won(state.position),
                    };
                    if won {
                        return Ok(state);
                    }
                    if !alive {
                        break;
                    }
                }
                if alive && seen.insert(state.key()) {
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
    finish_all(|_| {});
}

/// Des ennemis plus rapides, ou plus lents, arrivent a d'autres moments.
#[test]
fn every_level_can_be_finished_at_any_difficulty() {
    for difficulty in [Difficulty::Easy, Difficulty::Hard] {
        println!("{difficulty:?}");
        finish_all(|level| level.adapt(difficulty));
    }
}

/// Les briques cassees ne reviennent pas : on ne doit jamais rester bloque.
#[test]
fn bricks_are_never_needed() {
    finish_all(break_all);
}

fn break_all(level: &mut Level) {
    for y in -DEPTH..level.height {
        for x in 0..level.width {
            level.break_brick(IVec2::new(x, y));
        }
    }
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
                    Ok(states) => {
                        let seconds = states.last().unwrap().frame as f32 * DT;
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

/// Chaque piece et chaque bonus peut etre pris, sans dash ni saut mural ; et
/// on peut ressortir de chaque salle secrete.
#[test]
fn every_item_can_be_taken() {
    let levels = Levels::load();
    // Chaque niveau, le meme sans briques, et le debut de chaque etape.
    let all: Vec<_> = std::thread::scope(|scope| {
        let loaders: Vec<_> = levels
            .names()
            .map(|(number, _)| {
                let file = levels.get(number).unwrap();
                scope.spawn(move || {
                    let level = Level::new(file);
                    let mut open = Level::new(file);
                    break_all(&mut open);
                    let states = solve(&level).unwrap_or_else(|_| vec![start(&level, level.spawn)]);
                    (number, level, open, states)
                })
            })
            .collect();
        loaders.into_iter().map(|job| job.join().unwrap()).collect()
    });
    let jobs: Vec<_> = all
        .iter()
        .flat_map(|level| {
            // Un bloc "?" se frappe par en dessous, et son bonus sort au-dessus.
            let gifts = level.1.gifts.iter().map(|(cell, item)| {
                assert!(!level.1.is_solid(*cell - IVec2::Y), "{cell} : bloc bouche");
                (*item, (cell.as_vec2() + Vec2::new(0.5, 1.5)) * TILE)
            });
            let items = level.1.items.iter().copied().chain(gifts);
            items.map(move |item| (level, item)).collect::<Vec<_>>()
        })
        .collect();
    let next = AtomicUsize::new(0);
    let missing = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(4, |count| count.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(((number, level, open, states), (item, place))) =
                    jobs.get(next.fetch_add(1, Relaxed))
                {
                    let report = |what: &str| {
                        let cell = (place / TILE).floor().as_ivec2();
                        missing.lock().unwrap().push(format!(
                            "niveau {number}, colonne {}, ligne {} : {what}",
                            cell.x + 1,
                            level.height - cell.y
                        ));
                    };
                    let sea = level.is_bathing(place.x);
                    let secret = place.y < 0.0 && !sea;
                    let from = states
                        .iter()
                        .rev()
                        .find(|state| state.position.x <= level.outside(place.x));
                    let from = from.unwrap_or(&states[0]);
                    let map = if secret { open } else { level };
                    if reach(map, from, Some((*item, *place))).is_err() {
                        report("hors d'atteinte");
                    }
                    // Du noir, on peut toujours revenir.
                    if level.is_dark(place.x) {
                        let back = (Item::Coin, level.portals[1].1);
                        if reach(level, &start(level, *place), Some(back)).is_err() {
                            report("on ne peut pas ressortir du noir");
                        }
                    }
                    // De la mer aussi, on peut revenir sur une plage.
                    if sea && place.y < 0.0 {
                        let beach = (0..level.width)
                            .filter(|&x| level.is_solid(IVec2::new(x, 1)))
                            .filter(|&x| !level.is_solid(IVec2::new(x, 2)))
                            .map(|x| Vec2::new(x as f32 + 0.5, 2.5) * TILE)
                            .min_by(|a, b| a.distance(*place).total_cmp(&b.distance(*place)));
                        let beach = (Item::Coin, beach.expect("mer sans plage"));
                        if reach(level, &start(level, *place), Some(beach)).is_err() {
                            report("on ne peut pas sortir de l'eau");
                        }
                    }
                    // Il y a une gemme dans chaque salle.
                    if secret && *item == Item::Gem {
                        let exit = (0..level.width)
                            .filter(|&x| level.solid(IVec2::new(x, 1)) == 'B')
                            .map(|x| Vec2::new(x as f32 + 0.5, 2.5) * TILE)
                            .min_by(|a, b| a.distance(*place).total_cmp(&b.distance(*place)));
                        let exit = (Item::Coin, exit.expect("salle sans entree"));
                        if reach(open, &start(open, *place), Some(exit)).is_err() {
                            report("on ne peut pas ressortir");
                        }
                    }
                }
            });
        }
    });
    let mut missing = missing.into_inner().unwrap();
    missing.sort();
    assert!(missing.is_empty(), "{missing:#?}");
}

/// De la mer, on remonte sur la plage, mais pas sur une falaise : il faut la
/// baleine. Meme avec les sauts contre les murs.
#[test]
fn the_sea_leads_to_the_beach_but_not_up_the_cliffs() {
    let level = Level::new(Levels::load().get(14).unwrap());
    // Le premier bras de mer a baleine : la plage a gauche, la falaise a droite.
    for (column, direction, out) in [(65, -1, true), (75, 1, false)] {
        let mut state = start(&level, Vec2::new(column as f32 + 0.5, 0.5) * TILE);
        state.player.wall_jumps = true;
        state.enemies.clear();
        let mut left = false;
        for frame in 0..1200 {
            // Il appuie sur sauter sans arret, dix images sur vingt.
            state.step(&level, (direction, frame % 20 < 10));
            left |= state.player.grounded && state.position.y > 2.0 * TILE;
        }
        assert_eq!(left, out, "colonne {column} : {}", state.position / TILE);
    }
}
