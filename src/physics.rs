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

/// Il frole un coin avec la tete : de combien on le decale pour qu'il passe. Un
/// peu moins sous une brique ou un bloc "?", qu'on vise souvent.
const CORNER: f32 = 8.0;
const BLOCK_CORNER: f32 = 5.0;
/// Plus vite que ca, on ne le decale pas a l'envers de sa course : il s'y
/// cognerait contre le cote du bloc.
const AGAINST: f32 = 60.0;

/// Le petit pas de cote qui evite a un saut d'etre coupe par un coin de
/// plafond, ou 0.
pub fn corner_shift(position: Vec2, velocity: Vec2, size: Vec2, level: &Level, dt: f32) -> f32 {
    if velocity.y <= 0.0 {
        return 0.0;
    }
    let aside = position + Vec2::X * velocity.x * dt;
    let above = aside + Vec2::Y * velocity.y * dt;
    // Seulement si c'est sa tete qui cogne, et pas un mur a cote.
    if is_stuck(aside, size, level) || !is_stuck(above, size, level) {
        return 0.0;
    }
    let wanted = overlapping_cells(above, size).any(|cell| matches!(level.solid(cell), 'B' | '?'));
    let most = if wanted { BLOCK_CORNER } else { CORNER };
    (1..=most as i32)
        .flat_map(|shift| [shift as f32, -shift as f32])
        .filter(|shift| shift * velocity.x >= 0.0 || velocity.x.abs() < AGAINST)
        .find(|&shift| {
            let free = |place: Vec2| !is_stuck(place + Vec2::X * shift, size, level);
            free(position) && free(aside) && free(above)
        })
        .unwrap_or(0.0)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        level::LevelFile,
        player::{Input, PLAYER_SIZE, Player, advance},
    };

    /// Saute sous un bloc pose en colonne 40, ligne 5, dont il recouvre le bord
    /// gauche de `overlap` pixels. Donne sa hauteur, et de combien il a bouge.
    fn jump(symbol: char, overlap: f32, speed: f32, rate: u32) -> (f32, f32) {
        let mut file = LevelFile::blank("Essai".into());
        file.paint(IVec2::new(40, 5), symbol).unwrap();
        let level = Level::new(&file);
        let edge = 40.0 * TILE + overlap - PLAYER_SIZE.x / 2.0;
        let start = Vec2::new(edge, 2.0 * TILE + PLAYER_SIZE.y / 2.0);
        let (mut position, mut high) = (start, 0.0_f32);
        let mut player = Player::default();
        player.grounded = true;
        let mut velocity = Vec2::new(speed, 0.0);
        for frame in 0..rate / 2 {
            let input = Input {
                direction: speed.signum() * f32::from(speed != 0.0),
                jump_held: true,
                jump_pressed: frame == 0,
                ..default()
            };
            let dt = 1.0 / rate as f32;
            let touched = &mut level.touched.clone();
            let time = frame as f32 * dt;
            advance(
                &mut player,
                &mut position,
                &mut velocity,
                input,
                &level,
                touched,
                time,
                dt,
            );
            high = high.max(position.y - start.y);
        }
        (high / TILE, position.x - start.x)
    }

    #[test]
    fn a_grazed_corner_does_not_stop_a_jump() {
        for rate in [30, 60, 144, 240] {
            // Le bord : il passe, decale de juste ce qu'il faut.
            for (symbol, overlap) in [('#', 7.0), ('#', 2.0), ('?', 4.0), ('B', 4.0)] {
                let (high, shift) = jump(symbol, overlap, 0.0, rate);
                assert!(high > 4.0, "{symbol} {overlap}, {rate} Hz : {high}");
                assert!((shift + overlap).abs() < 1.1, "{symbol} : {shift}");
            }
            // Bien dessous : il se cogne, comme avant.
            for (symbol, overlap) in [('#', 10.0), ('?', 7.0), ('B', 7.0)] {
                let (high, shift) = jump(symbol, overlap, 0.0, rate);
                assert!(high < 2.2 && shift == 0.0, "{symbol} {overlap} : {high}");
            }
        }
    }

    /// En courant sous le bloc, il n'est pas tire en arriere.
    #[test]
    fn a_running_hero_is_not_pulled_back() {
        let mut file = LevelFile::blank("Essai".into());
        file.paint(IVec2::new(40, 5), '#').unwrap();
        let level = Level::new(&file);
        let place = Vec2::new(40.0 * TILE - 6.0, 5.0 * TILE - PLAYER_SIZE.y / 2.0 - 2.0);
        let shift = |speed| {
            let velocity = Vec2::new(speed, 600.0);
            corner_shift(place, velocity, PLAYER_SIZE, &level, 1.0 / 60.0)
        };
        assert_eq!(shift(260.0), 0.0);
        assert!(shift(0.0) < 0.0 && shift(-260.0) < 0.0);
    }
}
