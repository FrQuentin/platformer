//! Gravite et collisions avec les tuiles.

use bevy::prelude::*;

use crate::level::Level;

pub const TILE: f32 = 32.0;
pub const GRAVITY: f32 = 1600.0;
pub const MAX_FALL: f32 = 700.0;

#[derive(Component, Default)]
pub struct Velocity(pub Vec2);

#[derive(Default)]
pub struct Hits {
    pub ground: bool,
    pub wall: bool,
    pub ceiling: Option<IVec2>,
}

/// Cellules de la grille recouvertes par un rectangle.
fn overlapping_cells(center: Vec2, size: Vec2) -> impl Iterator<Item = IVec2> {
    // La petite marge evite de compter les tuiles qu'on touche seulement.
    let half = size / 2.0 - 0.01;
    let min = ((center - half) / TILE).floor().as_ivec2();
    let max = ((center + half) / TILE).floor().as_ivec2();
    (min.y..=max.y).flat_map(move |y| (min.x..=max.x).map(move |x| IVec2::new(x, y)))
}

/// Ce rectangle touche-t-il une case solide ?
pub fn is_stuck(position: Vec2, size: Vec2, level: &Level) -> bool {
    overlapping_cells(position, size).any(|cell| level.is_solid(cell))
}

/// Deplace un rectangle axe par axe et le bloque contre les tuiles solides.
/// Sur une pente, c'est le milieu de ses pieds qui suit la surface.
pub fn move_and_collide(
    position: &mut Vec2,
    velocity: &mut Vec2,
    size: Vec2,
    level: &Level,
    dt: f32,
) -> Hits {
    let mut hits = Hits::default();
    let half = size / 2.0;
    let feet = |position: Vec2| position - Vec2::Y * half.y;
    // Pose sur le sol, il y reste colle dans une descente.
    let resting = velocity.y <= 0.0 && level.is_ground(feet(*position) - Vec2::Y * 1.5);
    let dx = velocity.x * dt;
    let stick = dx.abs() + 3.0;
    let start = feet(*position);
    let from_slope = level
        .slope(start)
        .is_some_and(|slope| start.y - slope.top <= stick);

    // Axe X
    position.x += dx;
    let place = feet(*position);
    let slope = level.slope(place).map(|slope| slope.top);
    // Au bout d'une pente, le sol plat la prolonge.
    let flat = || {
        let line = ((place.y + stick) / TILE).floor();
        let cell = IVec2::new((place.x / TILE).floor() as i32, line as i32);
        let edge = level.is_solid(cell - IVec2::Y) && !level.is_solid(cell);
        (from_slope && edge).then_some(line * TILE)
    };
    let surface = slope
        .or_else(flat)
        .filter(|top| place.y >= top - stick && (slope.is_some() || place.y <= top + stick));
    // Le sol d'a cote, a cette hauteur, ne l'arrete pas : ses pieds y arrivent.
    let blocks = |cell: IVec2| {
        let top = (cell.y + 1) as f32 * TILE;
        level.is_solid(cell) && surface.is_none_or(|surface| top > surface + half.x + 1.0)
    };
    for cell in overlapping_cells(*position, size) {
        if dx != 0.0 && blocks(cell) {
            position.x = if dx > 0.0 {
                cell.x as f32 * TILE - half.x
            } else {
                (cell.x + 1) as f32 * TILE + half.x
            };
            velocity.x = 0.0;
            hits.wall = true;
            break;
        }
    }

    // Axe Y
    let dy = velocity.y * dt;
    position.y += dy;
    // Sous un plafond, on retient le bloc le plus proche du centre du joueur.
    let hit = overlapping_cells(*position, size)
        .filter(|&cell| blocks(cell))
        .min_by(|a, b| {
            let distance = |c: &IVec2| ((c.x as f32 + 0.5) * TILE - position.x).abs();
            distance(a).total_cmp(&distance(b))
        });
    if let Some(cell) = hit {
        if dy > 0.0 {
            position.y = cell.y as f32 * TILE - half.y;
            hits.ceiling = Some(cell);
        } else {
            position.y = (cell.y + 1) as f32 * TILE + half.y;
            hits.ground = true;
        }
        velocity.y = 0.0;
    }

    let near = if resting { stick } else { 0.0 };
    if let Some(top) = surface {
        let gap = feet(*position).y - top;
        if dy <= 0.0 && gap <= near {
            position.y = top + half.y;
            velocity.y = 0.0;
            hits.ground = true;
        } else if gap < 0.0 {
            position.y = top + half.y;
        }
    }

    hits
}

pub fn overlaps(a: Vec2, a_size: Vec2, b: Vec2, b_size: Vec2) -> bool {
    let distance = (a - b).abs();
    let limit = (a_size + b_size) / 2.0;
    distance.x < limit.x && distance.y < limit.y
}

/// Pas de temps plafonne : evite de traverser le sol apres un gros ralentissement.
pub fn step(time: &Time) -> f32 {
    time.delta_secs().min(1.0 / 30.0)
}
