//! Un petit joueur automatique cherche un chemin jusqu'au drapeau, avec les
//! memes regles que le jeu et sans aucun bonus. Les tests s'en servent pour
//! verifier les niveaux du jeu, et l'editeur pour ceux des joueurs.

#[cfg(test)]
use std::sync::{Mutex, atomic::AtomicUsize};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    thread::{self, JoinHandle},
};

use bevy::prelude::*;

#[cfg(test)]
use crate::{
    difficulty::Difficulty,
    level::{Levels, SECRET},
};
use crate::{
    enemy::{Contact, Enemy},
    icicle::Icicle,
    item::Item,
    level::{BOTTOM, DEPTH, Level, LevelFile},
    mine::{self, Mine},
    physics::{TILE, overlaps},
    pipe,
    plant::Plant,
    player::{Input, MAX_DASHES, PLAYER_SIZE, Player, advance},
};

const DT: f32 = 1.0 / 60.0;
/// Une decision est gardee pendant autant d'images.
const HOLD: usize = 6;
/// Au-dela, on considere que le niveau est infaisable.
const MAX_STATES: usize = 600_000;
/// Plus loin que toutes les cases d'ou l'on peut atteindre le but.
const FAR: u32 = 5000;

/// Vers ou il va, s'il saute, et ce qu'il fait d'autre.
type Move = (i8, bool, Extra);

#[derive(Clone, Copy, PartialEq)]
enum Extra {
    Nothing,
    Dash,
    /// Prendre une porte, ou un tuyau secret.
    Enter,
    /// Ramasser une caisse, la poser ou la lancer.
    Grab,
    /// Monter ou descendre, sur une plante.
    Up,
    Down,
}

/// Ce qu'il cherche a faire.
#[derive(Clone, Copy)]
enum Task {
    /// Toucher un objet, ou le drapeau.
    Reach(Option<(Item, Vec2)>),
    /// Ramasser cette caisse.
    Take(usize),
    /// Poser celle qu'il porte sur cette plateforme ; en restant sur l'autre, s'il
    /// y en a une, qui monte alors avec lui.
    Put(usize, usize, Option<usize>),
}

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
    /// Les flammes deja prises.
    flames: Vec<usize>,
    frame: usize,
}

impl State {
    /// Une image de plus. Faux s'il en meurt.
    fn step(&mut self, level: &Level, (direction, jump, extra): Move) -> bool {
        self.frame += 1;
        let time = self.frame as f32 * DT;
        let input = Input {
            direction: direction.into(),
            jump_held: jump,
            jump_pressed: jump && !self.jump_held,
            pound_pressed: false,
            grab_pressed: extra == Extra::Grab,
            dash_pressed: extra == Extra::Dash,
            enter_pressed: extra == Extra::Enter,
            down: extra == Extra::Enter,
            climb: match extra {
                Extra::Up => 1.0,
                Extra::Down => -1.0,
                _ => 0.0,
            },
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
        self.enemies.retain(|enemy| !enemy.is_lost(hero));

        // L'etoile, les ailes et la lune changeraient la suite : on les evite. Les
        // pouvoirs, eux, ne font qu'enlever des ennemis.
        let avoided = |item: &Item| matches!(item, Item::Star | Item::Wings | Item::Moon);
        let mut dead = self.player.crushed
            || hero.y < BOTTOM
            || level.items.iter().any(|(item, place)| {
                avoided(item) && overlaps(hero, PLAYER_SIZE, *place, item.size())
            });
        let mut bounce = false;
        self.enemies.retain_mut(|enemy| {
            let contact = enemy.contact(hero, self.velocity);
            let stomp = contact == Some(Contact::Stomp);
            if self.player.is_charging() && contact == Some(Contact::Body) {
                return false; // le dash le bat
            }
            if self.player.is_charging() && contact == Some(Contact::Boulder) {
                enemy.boulder = None;
                return true;
            }
            if contact == Some(Contact::Kick) {
                enemy.kick(hero);
                return true;
            }
            bounce |= stomp;
            dead |= contact.is_some() && !stomp;
            !(stomp && enemy.take_stomp(hero))
        });
        if bounce {
            self.velocity.y = self.player.bounce();
        }
        // Sans dash, elles ne servent a rien.
        if self.player.wall_jumps && self.player.dashes < MAX_DASHES {
            let flames = level.items.iter().enumerate();
            let touched = flames.filter(|(_, (item, place))| {
                *item == Item::Flame && overlaps(hero, PLAYER_SIZE, *place, item.size())
            });
            for (index, _) in touched {
                if self.player.dashes < MAX_DASHES && !self.flames.contains(&index) {
                    self.flames.push(index);
                    self.player.dashes += 1;
                }
            }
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
    fn key(&self, level: &Level) -> [i32; 10] {
        let round = |value: f32, step: f32| (value / step).round() as i32;
        [
            round(self.position.x, 10.0),
            round(self.position.y, 10.0),
            round(self.velocity.x, 130.0),
            round(self.velocity.y, 120.0),
            i32::from(self.player.is_hanging()) * 4
                + i32::from(self.player.grounded) * 2
                + i32::from(self.jump_held),
            self.frame as i32 / 20,
            self.enemies.len() as i32,
            self.player.dashes as i32 * 2 + i32::from(self.player.is_dashing()),
            level.pulley_key(&self.touched),
            level.box_key(&self.touched, self.player.lifts),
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
        let doors = level.doors.iter().chain(&level.pipes);
        let doors = doors.flat_map(|&(a, b)| [(a, b), (b, a)]);
        let doors = doors.filter(|(_, exit)| cell(*exit) == current);
        let entrances = portals.copied().chain(doors).map(|(a, _)| cell(a));
        for neighbor in around.into_iter().chain(entrances) {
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

/// Le joueur automatique au debut du niveau. `strong` : il a droit au dash et
/// aux sauts contre les murs.
fn start(level: &Level, position: Vec2, strong: bool) -> State {
    // Chaque niveau doit etre faisable sans sauter contre les murs, sauf dans
    // le monde secret.
    let mut player = Player::default();
    player.wall_jumps = strong;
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
        flames: Vec::new(),
        frame: 0,
    }
}

#[cfg(test)]
/// Va de point de passage en point de passage, puis au drapeau. Donne l'etat
/// au debut de chaque etape et a la fin, ou la case la plus proche atteinte.
fn solve(level: &Level, strong: bool) -> Result<Vec<State>, IVec2> {
    let mut stops: Vec<_> = level
        .items
        .iter()
        .filter(|(item, _)| *item == Item::Checkpoint)
        .copied()
        .collect();
    stops.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
    let mut states = vec![start(level, level.spawn, strong)];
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
            (0..40).all(|_| state.step(level, (direction, jump, Extra::Nothing)))
        })
    })
}

/// Cherche un chemin jusqu'a un objet, ou jusqu'au drapeau.
#[cfg(test)]
fn reach(level: &Level, from: &State, target: Option<(Item, Vec2)>) -> Result<State, IVec2> {
    let search = travel(
        level,
        from,
        target,
        from.player.wall_jumps,
        &AtomicBool::new(false),
    );
    let place = |path: Vec<Vec2>| path.last().map_or(IVec2::ZERO, |place| cell(*place));
    search.map(|(state, _)| state).map_err(place)
}

fn cell(position: Vec2) -> IVec2 {
    (position / TILE).floor().as_ivec2()
}

/// L'etat final, et les endroits par ou il est passe ; ou le chemin qui s'est le
/// plus approche.
type Found = Result<(State, Vec<Vec2>), Vec<Vec2>>;

/// Les caisses et les poulies plus loin que cela ne vont pas ensemble.
const HAUL: f32 = 24.0 * TILE;
/// Combien de caisses il deplace, au plus, pour une meme enigme.
const HAULS: usize = 2;

/// Cherche un chemin ; s'il n'y en a pas, il essaie de poser des caisses sur des
/// poulies. `dash` : peut-il s'en servir ?
fn travel(
    level: &Level,
    from: &State,
    target: Option<(Item, Vec2)>,
    dash: bool,
    stop: &AtomicBool,
) -> Found {
    let look = |most: usize| search(level, from, Task::Reach(target), dash, stop, most);
    let goal = target.map_or(level.flag, |(_, place)| place);
    let (left, right) = (from.position.x.min(goal.x), from.position.x.max(goal.x));
    let near = left - HAUL..right + HAUL;
    if !level.crates.iter().any(|one| near.contains(&one.home.x)) {
        return look(MAX_STATES);
    }
    let direct = look(MAX_STATES / 6);
    if direct.is_ok() {
        return direct;
    }
    haul(level, from, target, dash, stop, HAULS).map_or_else(|| look(MAX_STATES), Ok)
}

/// Une caisse sur une plateforme, puis le but ; ou encore une autre caisse.
fn haul(
    level: &Level,
    from: &State,
    target: Option<(Item, Vec2)>,
    dash: bool,
    stop: &AtomicBool,
    left: usize,
) -> Option<(State, Vec<Vec2>)> {
    let goal = target.map_or(level.flag, |(_, place)| place);
    let few = MAX_STATES / 12;
    let find = |from: &State, task| search(level, from, task, dash, stop, few).ok();
    let mut placed = Vec::new();
    for index in 0..level.crates.len() {
        let (place, rest) = level.box_place(&from.touched, index);
        let ends = level.pulleys.iter().flat_map(|pulley| {
            let [a, b] = pulley.ends();
            // D'abord en ascenseur : c'est presque toujours la solution.
            [(b, Some(a)), (a, Some(b)), (a, None), (b, None)]
        });
        let mut ends: Vec<_> = ends
            .filter(|&(end, _)| {
                let home = level.platforms[end].home;
                let near = (home.x - goal.x).abs() < HAUL || goal == level.flag;
                near && home.distance(place) < HAUL && rest != Some(end)
            })
            .collect();
        ends.sort_by_key(|(_, lift)| lift.is_none());
        if ends.is_empty() || stop.load(Relaxed) {
            continue;
        }
        let Some((held, way)) = find(from, Task::Take(index)) else {
            continue;
        };
        for (end, lift) in ends {
            let Some((state, more)) = find(&held, Task::Put(index, end, lift)) else {
                continue;
            };
            let way = [way.clone(), more].concat();
            if let Some((state, last)) = find(&state, Task::Reach(target)) {
                return Some((state, [way, last].concat()));
            }
            placed.push((state, way));
        }
    }
    if left <= 1 || level.crates.len() < 2 {
        return None;
    }
    placed.into_iter().find_map(|(state, way)| {
        let (state, more) = haul(level, &state, target, dash, stop, left - 1)?;
        Some((state, [way, more].concat()))
    })
}

/// Il est assez pres pour prendre ou poser la caisse : l'etat juste apres.
fn handle(level: &Level, state: &State, task: Task) -> Option<State> {
    match task {
        Task::Reach(_) => None,
        Task::Take(index) => {
            let (place, _) = level.box_place(&state.touched, index);
            let gap = (place - state.position).abs();
            if !state.player.grounded || gap.x > 2.0 * TILE || gap.y > 2.0 * TILE {
                return None;
            }
            let mut next = state.clone();
            let alive = next.step(level, (0, false, Extra::Grab));
            (alive && next.player.lifts == Some(index)).then_some(next)
        }
        Task::Put(index, end, lift) => {
            if lift.is_some() && state.player.riding != lift {
                return None;
            }
            let top = level.platform_top(&state.touched, end, 0.0);
            let gap = (top - state.position).abs();
            if gap.x > 6.0 * TILE || gap.y > 4.0 * TILE {
                return None;
            }
            [0, 1, -1].into_iter().find_map(|direction| {
                let mut next = state.clone();
                let alive = next.step(level, (direction, false, Extra::Grab))
                    && (0..45).all(|_| next.step(level, (0, false, Extra::Nothing)));
                let rest = level.box_place(&next.touched, index).1;
                let there = rest == Some(end) && (lift.is_none() || next.player.riding == lift);
                (alive && there && has_a_way_out(level, &next)).then_some(next)
            })
        }
    }
}

/// Une seule etape, avec au plus autant d'essais.
fn search(
    level: &Level,
    from: &State,
    task: Task,
    dash: bool,
    stop: &AtomicBool,
    most: usize,
) -> Found {
    let goal = match task {
        Task::Reach(target) => target.map_or(level.flag, |(_, place)| place),
        Task::Take(index) => level.box_place(&from.touched, index).0,
        Task::Put(_, end, lift) => {
            level.platform_top(&from.touched, lift.unwrap_or(end), 0.0)
                + Vec2::Y * PLAYER_SIZE.y / 2.0
        }
    };
    let distances = distances(level, goal);
    let cost = |state: &State| {
        let cell = (state.position / TILE).floor().as_ivec2();
        let distance = match distances[index(level, cell)] {
            // Aucun passage : au moins, s'approcher.
            u32::MAX => {
                let gap = ((goal - state.position) / TILE).abs();
                FAR + (gap.x + gap.y) as u32
            }
            distance => distance,
        };
        (distance.min(9999) * 10 + state.frame as u32 / 8, distance)
    };
    let mut first = from.clone();
    // Les ennemis trop loin de cette etape dorment : inutile de les copier.
    let (left, right) = (from.position.x.min(goal.x), from.position.x.max(goal.x));
    let near = left - 30.0 * TILE..right + 30.0 * TILE;
    let dark = level.is_apart(goal.x) || level.is_apart(from.position.x);
    let start = from.position.x;
    let awake = |enemy: &Enemy| {
        let x = enemy.position.x;
        if dark {
            // Du monde normal, seulement ceux autour de la porte.
            level.is_apart(x) || (x - level.outside(start)).abs() < 30.0 * TILE
        } else {
            near.contains(&x)
        }
    };
    // L'etape suivante les retrouvera.
    let asleep: Vec<_> = from.enemies.iter().filter(|e| !awake(e)).cloned().collect();
    first.enemies.retain(awake);
    // Chaque etat est rendu des qu'on a essaye la suite : il pese lourd. Reste
    // d'ou il venait, pour retrouver le chemin.
    let mut trail = vec![(0, first.position)];
    let mut states = vec![Some(first)];
    let mut queue = BinaryHeap::from([(Reverse(0), 0)]);
    let mut seen = HashSet::new();
    let closed = distances[index(level, cell(from.position))] == u32::MAX;
    let most = if closed {
        most.min(MAX_STATES / 6)
    } else {
        most
    };
    let mut best = (u32::MAX, 0);
    let back = |trail: &[(usize, Vec2)], mut at: usize| {
        let mut path = vec![trail[at].1];
        while at > 0 {
            at = trail[at].0;
            path.push(trail[at].1);
        }
        path.reverse();
        path
    };

    while let Some((_, current)) = queue.pop() {
        let Some(parent) = states[current].take() else {
            continue;
        };
        let dash = (dash && parent.player.dashes > 0).then_some(Extra::Dash);
        let pipe = pipe::under(level, parent.position).filter(|_| parent.player.grounded);
        let door = level.door_at(parent.position).is_some() || pipe.is_some();
        let door = door.then_some(Extra::Enter);
        let extras = [Some(Extra::Nothing), dash, door].into_iter().flatten();
        let moves = extras.flat_map(|extra| {
            let sides = [1, 0, -1].into_iter();
            sides.flat_map(move |side| [false, true].map(|jump| (side, jump, extra)))
        });
        let swing = parent.player.swing.filter(|swing| swing.held);
        let climbs = swing.is_some_and(|swing| swing.is_plant(level));
        let climbs = climbs.then_some([(0, false, Extra::Up), (0, false, Extra::Down)]);
        let moves = moves.chain(climbs.into_iter().flatten());
        for (direction, jump, extra) in moves {
            let mut state = parent.clone();
            let mut alive = true;
            // Un passage dans un tuyau se fait d'une traite.
            for frame in 0.. {
                if frame >= HOLD && state.player.trip.is_none() {
                    break;
                }
                let climbs = matches!(extra, Extra::Up | Extra::Down);
                let extra = if frame == 0 || climbs {
                    extra
                } else {
                    Extra::Nothing
                };
                alive = state.step(level, (direction, jump, extra));
                // Meme si l'objet est de ceux que le solveur evite.
                let won = match task {
                    // Une etape repart d'ici : il ne doit pas y etre coince
                    // contre un ennemi.
                    Task::Reach(Some((Item::Checkpoint, place))) => {
                        alive
                            && overlaps(state.position, PLAYER_SIZE, place, Item::Checkpoint.size())
                            && has_a_way_out(level, &state)
                    }
                    Task::Reach(Some((item, place))) => {
                        overlaps(state.position, PLAYER_SIZE, place, item.size())
                    }
                    Task::Reach(None) => alive && level.is_won(state.position),
                    // Seulement a la fin : c'est long a essayer.
                    _ if alive && frame == HOLD - 1 => match handle(level, &state, task) {
                        Some(next) => {
                            state = next;
                            true
                        }
                        None => false,
                    },
                    _ => false,
                };
                if won {
                    let mut path = back(&trail, current);
                    path.push(state.position);
                    state.enemies.extend(asleep);
                    return Ok((state, path));
                }
                if !alive {
                    break;
                }
            }
            if alive && seen.insert(state.key(level)) {
                let (cost, distance) = cost(&state);
                if distance < best.0 {
                    best = (distance, states.len());
                }
                queue.push((Reverse(cost), states.len()));
                trail.push((current, state.position));
                states.push(Some(state));
            }
        }
        if states.len() > most || stop.load(Relaxed) {
            break;
        }
    }
    Err(back(&trail, best.1))
}

/// Ce qu'il faut savoir faire pour finir un niveau.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Skill {
    /// Courir et sauter.
    Basic,
    /// Le dash, ou les sauts contre les murs.
    Moves,
    /// Casser des briques, en plus.
    Bricks,
}

/// Ce qu'a trouve le joueur automatique.
#[derive(Clone, PartialEq, Debug)]
pub enum Verdict {
    /// Le temps en secondes, et le chemin.
    Done(Skill, f32, Vec<Vec2>),
    /// Il n'y arrive pas : jusqu'ou il est alle.
    Stuck(Vec<Vec2>),
}

/// Essaie de finir ce niveau, de plus en plus fort. `inside` : seulement son
/// niveau cache, d'un tuyau a l'autre. Rien si on l'arrete.
fn judge(file: &LevelFile, inside: bool, stop: &AtomicBool) -> Option<Verdict> {
    let mut furthest = None;
    for skill in [Skill::Basic, Skill::Moves, Skill::Bricks] {
        let mut level = Level::new(file);
        if skill == Skill::Bricks {
            if file.count(&['B', '\'']) == 0 {
                break;
            }
            break_all(&mut level);
        }
        let mut target = None;
        if inside {
            let mut ends = level.pipes.iter().map(|(_, end)| *end);
            let mut end = || ends.find(|end| level.hidden_at(end.x).is_some());
            let (from, to) = end().zip(end())?;
            (level.spawn, level.flag) = (from, to);
            target = Some((Item::Coin, to));
            // Fermes : sinon il prend le raccourci par dehors.
            level.pipes.clear();
        }
        // Un mur ferme tout : inutile de chercher longtemps.
        let closed = distances(&level, level.flag)[index(&level, cell(level.spawn))] == u32::MAX;
        if closed && furthest.is_some() {
            continue;
        }
        let strong = skill != Skill::Basic;
        let first = start(&level, level.spawn, strong);
        let found = travel(&level, &first, target, strong, stop);
        if stop.load(Relaxed) {
            return None;
        }
        match found {
            Ok((state, path)) => {
                return Some(Verdict::Done(skill, state.frame as f32 * DT, path));
            }
            Err(path) => {
                // Le plus loin des essais, vers le drapeau.
                let left = |path: &Vec<Vec2>| {
                    path.last()
                        .map_or(f32::MAX, |place| place.distance(level.flag))
                };
                if furthest.as_ref().is_none_or(|old| left(&path) < left(old)) {
                    furthest = Some(path);
                }
            }
        }
    }
    furthest.map(Verdict::Stuck)
}

/// Une recherche en cours, a cote du jeu. Elle s'arrete si on l'oublie.
pub struct Search {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<Option<Verdict>>>,
}

impl Search {
    pub fn new(level: LevelFile, inside: bool) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let seen = stop.clone();
        let thread = Some(thread::spawn(move || judge(&level, inside, &seen)));
        Self { stop, thread }
    }

    pub fn is_finished(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// Le resultat, une fois finie.
    pub fn verdict(mut self) -> Option<Verdict> {
        self.thread.take()?.join().ok().flatten()
    }
}

impl Drop for Search {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
    }
}

/// Une tour dessinee dans un niveau haut : il monte jusqu'au drapeau. Passer
/// au pied ne suffit pas.
#[test]
fn a_flag_on_top_of_a_tower() {
    let mut file = LevelFile::blank("Essai".into());
    file.resize(-60).unwrap();
    file.rise(30).unwrap();
    for step in 0..10 {
        let (x, y) = (20 + 5 * (step % 2), 4 + 3 * step);
        for x in x..x + 4 {
            file.paint(IVec2::new(x, y), '#').unwrap();
        }
    }
    file.paint(IVec2::new(27, 32), 'F').unwrap();
    assert_eq!(file.problem(), None);
    let level = Level::new(&file);
    assert!(!level.is_won(Vec2::new(40.0, 2.5) * TILE));
    assert!(level.is_won(Vec2::new(28.0, 33.0) * TILE));
    let verdict = judge(&file, false, &AtomicBool::new(false));
    let Some(Verdict::Done(Skill::Basic, _, path)) = verdict else {
        panic!("{verdict:?}");
    };
    assert!(path.last().unwrap().y > 30.0 * TILE);
}

#[test]
fn player_levels_are_judged() {
    let judge = |edit: &dyn Fn(&mut LevelFile)| {
        let mut file = LevelFile::blank("Essai".into());
        edit(&mut file);
        assert_eq!(file.problem(), None);
        judge(&file, false, &AtomicBool::new(false)).unwrap()
    };
    let column = |file: &mut LevelFile, x: i32, rows: std::ops::Range<i32>, symbol: char| {
        for y in rows {
            file.paint(IVec2::new(x, y), symbol).unwrap();
        }
    };
    let skill = |verdict: &Verdict| match verdict {
        Verdict::Done(skill, _, path) => {
            // Du depart au drapeau.
            assert!(path[0].x < 5.0 * TILE && path.last().unwrap().x > 111.0 * TILE);
            Some(*skill)
        }
        Verdict::Stuck(_) => None,
    };
    assert_eq!(skill(&judge(&|_| {})), Some(Skill::Basic));
    // Deux murs face a face, trop hauts pour un seul saut.
    let chimney = judge(&|file| {
        column(file, 40, 5..13, '#');
        column(file, 44, 2..11, '#');
    });
    assert_eq!(skill(&chimney), Some(Skill::Moves));
    assert_eq!(
        skill(&judge(&|file| column(file, 40, 2..15, 'B'))),
        Some(Skill::Bricks)
    );
    // Une porte de chaque cote du mur, dans un sens ou dans l'autre.
    for ends in ["[]", "][", "{}"] {
        let doors = judge(&|file| {
            column(file, 40, 2..15, '#');
            for (x, end) in [30, 50].into_iter().zip(ends.chars()) {
                file.paint(IVec2::new(x, 2), end).unwrap();
            }
        });
        assert_eq!(skill(&doors), Some(Skill::Basic), "{ends}");
    }
    // Un mur jusqu'en haut : il s'arrete devant.
    let wall = judge(&|file| column(file, 40, 2..15, '#'));
    let Verdict::Stuck(path) = wall else {
        panic!("mur traverse");
    };
    assert!(
        (37.0..40.0).contains(&(path.last().unwrap().x / TILE)),
        "{path:?}"
    );
}

#[test]
fn a_forgotten_search_stops() {
    let mut file = LevelFile::blank("Essai".into());
    for y in 2..15 {
        file.paint(IVec2::new(60, y), '#').unwrap();
    }
    let search = Search::new(file, false);
    let stop = search.stop.clone();
    drop(search);
    assert!(stop.load(Relaxed));
    assert_eq!(judge(&LevelFile::blank("Essai".into()), false, &stop), None);
}

#[test]
fn impossible_levels_are_detected() {
    // Sans son premier portail, le mur de la dimension neon est infranchissable.
    let levels = Levels::load();
    let mut level = Level::new(levels.get(12).unwrap());
    assert!(solve(&level, false).is_ok());
    level.portals.remove(0);
    assert!(solve(&level, false).is_err());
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

/// La lecon du premier lancement, une fois ses briques cassees : sans dash, ni
/// saut contre les murs.
#[test]
fn the_lesson_can_be_finished() {
    let levels = Levels::load();
    let mut level = Level::new(levels.get(crate::level::LESSON).unwrap());
    // Le mur oblige a passer dessous, en cassant le sol.
    assert!(solve(&level, false).is_err());
    break_all(&mut level);
    assert!(solve(&level, false).is_ok());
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
            level.remove_tnt(IVec2::new(x, y));
        }
    }
}

#[cfg(test)]
fn finish_all(prepare: impl Fn(&mut Level)) {
    let levels = Levels::load();
    // Un niveau par fil d'execution, pour aller plus vite.
    let failures: Vec<String> = std::thread::scope(|scope| {
        let solvers: Vec<_> = levels
            .all()
            .map(|(number, name)| {
                let mut level = Level::new(levels.get(number).unwrap());
                prepare(&mut level);
                scope.spawn(move || match solve(&level, number > SECRET) {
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
            .all()
            .map(|(number, _)| {
                let file = levels.get(number).unwrap();
                scope.spawn(move || {
                    let level = Level::new(file);
                    let mut open = Level::new(file);
                    break_all(&mut open);
                    let states = solve(&level, number > SECRET)
                        .unwrap_or_else(|_| vec![start(&level, level.spawn, false)]);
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
                    // Le niveau cache se traverse a part (voir pipe.rs).
                    let mut pipes = level.pipes.iter();
                    let arrival = pipes.find(|(_, inside)| level.hidden_at(inside.x).is_some());
                    let arrival = arrival.filter(|_| level.hidden_at(place.x).is_some());
                    let arrival = arrival.map(|(_, inside)| start(level, *inside, false));
                    let from = arrival.as_ref().unwrap_or(from);
                    let map = if secret { open } else { level };
                    let target = Some((*item, *place));
                    // Une cache de briques : le loup la defonce, ou le renard
                    // passe par le toit avec l'attaque vers le bas.
                    let hidden = || reach(open, from, target);
                    if reach(map, from, target).or_else(|_| hidden()).is_err() {
                        report("hors d'atteinte");
                    }
                    // Du noir, on peut toujours revenir.
                    if level.is_dark(place.x) {
                        let back = (Item::Coin, level.portals[1].1);
                        if reach(level, &start(level, *place, false), Some(back)).is_err() {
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
                        if reach(level, &start(level, *place, false), Some(beach)).is_err() {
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
                        if reach(open, &start(open, *place, false), Some(exit)).is_err() {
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
    for (column, direction, out) in [(115, -1, true), (125, 1, false)] {
        let mut state = start(&level, Vec2::new(column as f32 + 0.5, 0.5) * TILE, true);
        state.enemies.clear();
        let mut left = false;
        for frame in 0..1200 {
            // Il appuie sur sauter sans arret, dix images sur vingt.
            state.step(&level, (direction, frame % 20 < 10, Extra::Nothing));
            left |= state.player.grounded && state.position.y > 2.0 * TILE;
        }
        assert_eq!(left, out, "colonne {column} : {}", state.position / TILE);
    }
}

/// "Faisable ?" dans un niveau cache du joueur, puis avec un mur au milieu.
#[test]
fn hidden_levels_of_the_player_are_judged() {
    let mut file = LevelFile::blank("Essai".into());
    file.add_hidden().unwrap();
    let judge = |file: &LevelFile| judge(file, true, &AtomicBool::new(false));
    let Some(Verdict::Done(Skill::Basic, _, path)) = judge(&file) else {
        panic!("infaisable");
    };
    let start = file.part(true).start as f32 * TILE;
    assert!(path.iter().all(|place| place.x > start));
    for y in 2..15 {
        file.paint(IVec2::new(150, y), '#').unwrap();
    }
    assert!(matches!(judge(&file), Some(Verdict::Stuck(_))));
}

/// On atteint chaque tuyau secret, d'un cote comme de l'autre, et on traverse
/// chaque niveau cache sans dash ni saut mural.
#[test]
fn hidden_levels_can_be_crossed() {
    let levels = Levels::load();
    let count = std::thread::scope(|scope| {
        let jobs: Vec<_> = levels
            .all()
            .filter_map(|(number, _)| levels.get(number).map(|file| (number, file)))
            .filter(|(_, file)| file.hidden.is_some())
            .map(|(number, file)| {
                scope.spawn(move || {
                    let mut level = Level::new(file);
                    let pipes = level.pipes.iter().copied();
                    let ends: Vec<_> = pipes
                        .filter(|(_, inside)| level.hidden_at(inside.x).is_some())
                        .collect();
                    let [(entrance, arrival), (back, exit)] = ends[..] else {
                        panic!("niveau {number} : il faut deux tuyaux");
                    };
                    // Fermes : sinon il prend le raccourci par dehors.
                    level.pipes.clear();
                    let goal = |place| Some((Item::Coin, place));
                    let from = start(&level, arrival, false);
                    if let Err(cell) = reach(&level, &from, goal(exit)) {
                        panic!("niveau {number}, cache : bloque en {cell}");
                    }
                    // Le tuyau d'entree, depuis le point de passage d'avant.
                    let stops = level
                        .items
                        .iter()
                        .filter(|(item, place)| *item == Item::Checkpoint && place.x < entrance.x);
                    let stop = stops.max_by(|a, b| a.1.x.total_cmp(&b.1.x));
                    let stop = stop.map_or(level.spawn, |(_, place)| *place);
                    let from = start(&level, stop, false);
                    if let Err(cell) = reach(&level, &from, goal(entrance)) {
                        panic!("niveau {number}, entree : bloque en {cell}");
                    }
                    assert!(entrance.x < back.x && back.x < level.flag.x, "{number}");
                })
            })
            .collect();
        jobs.into_iter().map(|job| job.join().unwrap()).count()
    });
    assert!(count > 0);
}

/// Chaque cachette au-dessus d'une poulie demande une caisse : sans elle, on ne
/// peut pas y monter ; avec elle, si. Le reste du niveau s'en passe.
#[test]
fn crate_puzzles_need_their_crate() {
    let levels = Levels::load();
    let numbers: Vec<_> = levels.all().map(|(number, _)| number).collect();
    let count = std::thread::scope(|scope| {
        let jobs: Vec<_> = numbers
            .iter()
            .filter_map(|&number| levels.get(number).map(|file| (number, file)))
            .filter(|(_, file)| file.count(&[crate::boxes::BOX]) > 0)
            .map(|(number, file)| {
                scope.spawn(move || {
                    let level = Level::new(file);
                    let mut without = Level::new(file);
                    without.crates.clear();
                    let home = level.crates[0].home;
                    // Le tresor le plus haut, pres de la caisse.
                    let gems = level.items.iter().filter(|(item, place)| {
                        *item == Item::Gem && place.y > 9.0 * TILE && place.distance(home) < HAUL
                    });
                    let gem = gems.max_by(|a, b| a.1.y.total_cmp(&b.1.y)).copied();
                    let gem = gem.unwrap_or_else(|| panic!("niveau {number} : pas de tresor"));
                    // Du sol, a cote de la caisse.
                    let place = home + Vec2::Y * 2.0;
                    let from = start(&level, place, false);
                    if let Err(cell) = reach(&level, &from, Some(gem)) {
                        panic!("niveau {number} : bloque en {cell}");
                    }
                    let cheat = reach(&without, &start(&without, place, false), Some(gem));
                    assert!(cheat.is_err(), "niveau {number} : sans caisse");
                })
            })
            .collect();
        jobs.into_iter().map(|job| job.join().unwrap()).count()
    });
    assert!(count >= 5);
}

/// "Faisable ?" dans un niveau de joueur ou il faut une caisse pour finir.
#[test]
fn a_player_puzzle_with_a_crate_is_judged() {
    let verdict = |with: bool| {
        let mut file = LevelFile::blank("Essai".into());
        let mut paint = |x: i32, y: i32, symbol| file.paint(IVec2::new(x, y), symbol).unwrap();
        for x in 40..51 {
            (paint(x, 0, '.'), paint(x, 1, '.'));
        }
        for x in [41, 42, 43, 47, 48, 49] {
            paint(x, 2, crate::pulley::PULLEY);
        }
        // Un mur que seule la plateforme en haut permet de passer.
        for y in 2..10 {
            paint(52, y, '#');
        }
        if with {
            paint(36, 2, crate::boxes::BOX);
        }
        assert_eq!(file.problem(), None);
        judge(&file, false, &AtomicBool::new(false)).unwrap()
    };
    assert!(matches!(verdict(true), Verdict::Done(Skill::Basic, ..)));
    assert!(!matches!(verdict(false), Verdict::Done(Skill::Basic, ..)));
}

/// La cachette en haut de chaque plante est trop haute pour un simple saut.
#[test]
fn climbing_plants_lead_to_a_treasure() {
    let levels = Levels::load();
    let count = std::thread::scope(|scope| {
        let jobs: Vec<_> = levels
            .all()
            .filter_map(|(number, _)| levels.get(number).map(|file| (number, file)))
            .filter(|(_, file)| file.count(&[crate::climber::CLIMBER]) > 0)
            .map(|(number, file)| {
                scope.spawn(move || {
                    let level = Level::new(file);
                    let mut bare = Level::new(file);
                    bare.ropes.retain(|rope| rope.plant.is_none());
                    let plants = level.ropes.iter();
                    for (top, long) in plants.filter_map(|rope| Some((rope.top, rope.plant?))) {
                        let gems = level.items.iter().filter(|(item, place)| {
                            *item == Item::Gem && place.distance(top) < 6.0 * TILE
                        });
                        let gem =
                            gems.min_by(|a, b| a.1.distance(top).total_cmp(&b.1.distance(top)));
                        let gem = gem.unwrap_or_else(|| panic!("niveau {number} : rien en haut"));
                        let foot = top - Vec2::Y * (long - PLAYER_SIZE.y / 2.0);
                        let from = start(&level, foot, false);
                        if let Err(cell) = reach(&level, &from, Some(*gem)) {
                            panic!("niveau {number} : bloque en {cell}");
                        }
                        let without = reach(&bare, &start(&bare, foot, false), Some(*gem));
                        assert!(without.is_err(), "niveau {number} : sans la plante");
                    }
                })
            })
            .collect();
        jobs.into_iter().map(|job| job.join().unwrap()).count()
    });
    assert!(count >= 8);
}
