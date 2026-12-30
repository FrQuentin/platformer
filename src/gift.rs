//! Ce qui sort d'un bloc "?" : la piece ou le bonus monte, saute de cote, tombe
//! par terre, rebondit un peu et s'arrete.
//!
//! Sa chute est calculee d'un coup a l'ouverture du bloc, puis rejouee : il ne
//! finit jamais dans un trou ni sur un piege, meme si le jeu ralentit.

use bevy::prelude::*;

use crate::{
    art::Art,
    item::{Item, spawn_item},
    level::{Level, center},
    physics::{GRAVITY, MAX_FALL, TILE, is_stuck, move_and_collide, overlaps, step},
    player::PLAYER_SIZE,
};

/// Haut d'une case : pose au sol, il est a la meme hauteur que les autres.
const BODY: Vec2 = Vec2::new(24.0, TILE);
/// Le petit saut en quittant le bloc.
const HOP: Vec2 = Vec2::new(95.0, 230.0);
/// De combien il ralentit, une fois tombe du bloc.
const DRAG: f32 = 190.0;
/// Ce qu'il garde de sa vitesse en touchant le sol, s'il tombe assez vite.
const REBOUND: f32 = 0.35;
const HARD: f32 = 220.0;
/// Dans l'eau, il coule doucement.
const SINK: f32 = 110.0;
/// Une image de sa chute.
const DT: f32 = 1.0 / 60.0;
/// Au bout de ce temps, il s'arrete meme s'il n'a pas quitte les blocs.
const ROAM: usize = 4 * 60;
/// Une chute plus longue n'est pas gardee.
const LONGEST: usize = 10 * 60;

/// Sa chute de ce cote, depuis le dessus du bloc. Rien si elle finit mal.
fn tumble(level: &Level, block: Vec2, side: f32) -> Option<Vec<Vec2>> {
    let start = block + Vec2::Y * TILE;
    if is_stuck(start, BODY, level) {
        return None;
    }
    let mut place = start;
    let mut velocity = HOP * Vec2::new(side, 1.0);
    let mut path = vec![start];
    let mut grounded = false;
    while !(grounded && velocity.x == 0.0) {
        if path.len() > LONGEST {
            return None;
        }
        let (gravity, most) = if level.swims(place) {
            (0.25 * GRAVITY, SINK)
        } else {
            (GRAVITY * level.gravity, MAX_FALL)
        };
        velocity.y = (velocity.y - gravity * DT).max(-most);
        let before = velocity;
        let hits = move_and_collide(&mut place, &mut velocity, BODY, level, DT);
        grounded = hits.ground;
        if hits.wall {
            velocity.x = -before.x;
        }
        if grounded && before.y < -HARD {
            velocity.y = -before.y * REBOUND;
            grounded = false;
        }
        let fallen = place.y < start.y - TILE / 2.0;
        if grounded && (fallen || path.len() > ROAM) {
            velocity.x -= velocity.x.clamp(-DRAG * DT, DRAG * DT);
        }
        path.push(place);
    }
    is_safe(level, start, place).then_some(path)
}

/// Peut-on le prendre ici sans danger ?
fn is_safe(level: &Level, start: Vec2, place: Vec2) -> bool {
    // Ni au fond d'un trou, ni passe de l'air a l'eau.
    let same = level.swims(place) == level.swims(start) && (place.y < 0.0) == (start.y < 0.0);
    // Les pieges qui bougent : on regarde pendant quelques secondes.
    let mut zones = level
        .hazards
        .iter()
        .filter(|hazard| (hazard.home.x - place.x).abs() < hazard.reach() + TILE)
        .flat_map(|hazard| (0..60).filter_map(|i| hazard.area(i as f32 * 0.1)));
    same && !zones.any(|(at, size)| overlaps(place, PLAYER_SIZE.max(BODY), at, size))
}

/// Le chemin de ce qui sort du bloc, vers ce cote d'abord. Vide, il reste pose
/// sur le bloc.
pub fn fall(level: &Level, item: Item, cell: IVec2, left: bool) -> Vec<Vec2> {
    // L'oeuf reste sur son bloc : c'est la que le tanuki revient.
    if item == Item::Egg {
        return Vec::new();
    }
    let side = if left { -1.0 } else { 1.0 };
    tumble(level, center(cell), side)
        .or_else(|| tumble(level, center(cell), -side))
        .unwrap_or_default()
}

/// Il sort de son bloc : on ne peut pas encore le prendre.
#[derive(Component)]
pub struct Emerging {
    age: f32,
    block: Vec2,
}

const EMERGE: f32 = 0.35;

/// Il est sorti, et suit son chemin.
#[derive(Component)]
pub struct Falling {
    age: f32,
    path: Vec<Vec2>,
}

/// Ce qui sort d'un bloc "?", dont voici le centre.
pub fn spawn_gift(commands: &mut Commands, art: &Art, item: Item, block: Vec2, path: Vec<Vec2>) {
    let gift = spawn_item(commands, art, item, block);
    commands.entity(gift).insert((
        Emerging { age: 0.0, block },
        Falling { age: 0.0, path },
        // Derriere le bloc.
        Transform::from_translation(block.extend(-0.2)),
    ));
}

pub fn raise_gifts(
    mut commands: Commands,
    time: Res<Time>,
    mut gifts: Query<(Entity, &mut Emerging, &mut Transform)>,
) {
    for (entity, mut gift, mut transform) in &mut gifts {
        gift.age += step(&time);
        let part = (gift.age / EMERGE).min(1.0);
        transform.translation.y = gift.block.y + TILE * part;
        // Plus large que le bloc : il grandit en sortant.
        transform.scale = Vec3::splat(0.5 + 0.5 * part);
        if part == 1.0 {
            transform.translation.z = 1.0;
            commands.entity(entity).remove::<Emerging>();
        }
    }
}

pub fn drop_gifts(
    mut commands: Commands,
    time: Res<Time>,
    mut gifts: Query<(Entity, &mut Falling, &mut Transform), Without<Emerging>>,
) {
    for (entity, mut gift, mut transform) in &mut gifts {
        gift.age += step(&time);
        let index = (gift.age / DT) as usize;
        let place = match (gift.path.get(index), gift.path.get(index + 1)) {
            (Some(from), Some(to)) => from.lerp(*to, gift.age / DT - index as f32),
            _ => {
                commands.entity(entity).remove::<Falling>();
                let Some(&last) = gift.path.last() else {
                    continue;
                };
                last
            }
        };
        transform.translation = place.extend(transform.translation.z);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{LevelFile, Levels};

    const BLOCK: IVec2 = IVec2::new(40, 5);

    fn stage(more: &[(i32, i32, char)]) -> Level {
        let mut file = LevelFile::blank("Essai".into());
        file.paint(BLOCK, '?').unwrap();
        for &(x, y, symbol) in more {
            file.paint(IVec2::new(x, y), symbol).unwrap();
        }
        Level::new(&file)
    }

    fn end(level: &Level, left: bool) -> Option<Vec2> {
        fall(level, Item::Coin, BLOCK, left).last().copied()
    }

    /// Il tombe a cote du bloc, du cote voulu, pose sur le sol.
    #[test]
    fn it_falls_beside_its_block() {
        let level = stage(&[]);
        for (left, side) in [(false, 1.0), (true, -1.0)] {
            let gap = end(&level, left).unwrap() - center(BLOCK);
            assert!((TILE..5.0 * TILE).contains(&(gap.x * side)), "{gap}");
            assert!((gap.y + 3.0 * TILE).abs() < 0.1, "{gap}");
        }
        assert!(fall(&level, Item::Egg, BLOCK, false).is_empty());
    }

    /// Un mur le renvoie ; des piques, il va de l'autre cote ; des deux cotes,
    /// il reste sur le bloc, comme sous un plafond.
    #[test]
    fn it_avoids_walls_and_traps() {
        let wall: Vec<_> = (2..9).map(|y| (42, y, '#')).collect();
        let place = end(&stage(&wall), false).unwrap();
        assert!(place.x < 42.0 * TILE && place.y < 3.0 * TILE, "{place}");
        let spikes = |from: i32, to: i32| (from..to).map(|x| (x, 2, '^')).collect::<Vec<_>>();
        let right = stage(&spikes(41, 50));
        assert!(end(&right, false).unwrap().x < 40.0 * TILE);
        assert_eq!(end(&stage(&spikes(30, 50)), false), None);
        assert_eq!(end(&stage(&[(40, 6, '#')]), false), None);
    }

    /// Le mouvement va jusqu'au bout du chemin, et s'arrete.
    #[test]
    fn it_follows_its_path() {
        use bevy::ecs::system::RunSystemOnce;
        let path = fall(&stage(&[]), Item::Coin, BLOCK, false);
        let last = *path.last().unwrap();
        let mut world = World::new();
        world.init_resource::<Time>();
        let falling = Falling { age: 0.0, path };
        let gift = world
            .spawn((falling, Transform::from_xyz(0.0, 0.0, 1.0)))
            .id();
        for _ in 0..LONGEST {
            let dt = std::time::Duration::from_secs_f32(DT);
            world.resource_mut::<Time>().advance_by(dt);
            world.run_system_once(drop_gifts).unwrap();
        }
        assert!(world.get::<Falling>(gift).is_none());
        let place = world.get::<Transform>(gift).unwrap().translation;
        assert_eq!(place, last.extend(1.0));
    }

    /// Dans tous les niveaux, combien tombent, et combien restent.
    #[test]
    fn most_blocks_let_go() {
        let levels = Levels::load();
        let (mut falls, mut stays, mut longest) = (0, 0, 0);
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            for cell in level.lucky_blocks() {
                for left in [false, true] {
                    let path = fall(&level, Item::Coin, cell, left);
                    longest = longest.max(path.len());
                    if path.is_empty() {
                        stays += 1;
                        println!("niveau {number}, {cell} : reste");
                    } else {
                        falls += 1;
                    }
                }
            }
        }
        println!("{falls} tombent, {stays} restent, {longest} images");
        assert!(falls > 5 * stays, "{falls} {stays}");
    }
}
