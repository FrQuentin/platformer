//! Le galion a traine sous la mer : des algues pendent du pont, la coque est
//! moussue, trouee, rafistolee, et verte a la ligne d'eau. Rien que du decor :
//! on passe devant. Les images viennent de generate_wreck.py. Les regles sont
//! recopiees dans generate_previews.py, pour la vignette de la carte.

use bevy::prelude::*;

use crate::{
    art::{Art, Swaying, WIND_FRAMES},
    level::{LevelEntity, LevelFile, SEA_LEVEL, Theme, center},
    physics::TILE,
};

/// wreck.png : une ligne par chose.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Kelp,
    Fringe,
    /// Sous une plateforme.
    Drip,
    /// Un tas, sur le pont.
    Heap,
    Hole,
    Moss,
    Barnacles,
    Patch,
    Slime,
}

pub const ROWS: usize = Kind::Slime as usize + 1;
/// Une image, en pixels.
pub const SIZE: u32 = 32;

/// Devant les planches, derriere tout ce qui vit.
const ON_HULL: f32 = 0.02;
/// Derriere les pattes, comme les touffes.
const ON_DECK: f32 = -0.2;
/// La touffe d'algues depasse du bord, de deux pixels.
const LAP: f32 = 4.0;

/// Le bois a pris l'humidite. Les faux murs aussi : ils ne se trahissent pas.
pub fn tint(theme: Theme) -> Color {
    if theme == Theme::Pirate {
        Color::srgb(0.82, 0.86, 0.8)
    } else {
        Color::WHITE
    }
}

fn dice(cell: IVec2) -> usize {
    let dice = (cell.x as u32 ^ 0x71c3)
        .wrapping_mul(0x9e37_79b1)
        .wrapping_add((cell.y as u32).wrapping_mul(0x85eb_ca6b));
    let dice = (dice ^ (dice >> 15)).wrapping_mul(0xc2b2_ae35);
    (dice ^ (dice >> 13)) as usize
}

/// Ce qui a pousse sur cette case de la coque : toujours pareil. Une image fait
/// deux cases de large, et ne deborde jamais dans le vide.
fn rot_at(file: &LevelFile, cell: IVec2) -> Vec<Kind> {
    let all = |rows: std::ops::RangeInclusive<i32>, symbol: char| {
        let mut rows = rows;
        rows.all(|y| (-1..=1).all(|x| file.at(cell + IVec2::new(x, y)) == symbol))
    };
    let mut found = Vec::new();
    if file.at(cell) != '#' {
        return found;
    }
    let roll = dice(cell);
    // Une place sur deux, pour qu'ils ne se touchent pas.
    let turn = cell.x % 2 == 0;
    if turn && all(1..=1, '.') {
        if all(-1..=0, '#') {
            match roll % 100 {
                ..30 => found.push(Kind::Kelp),
                30..58 => found.push(Kind::Fringe),
                _ => {}
            }
        }
        // Devant un boss, le pont reste net.
        let arena = file.arena().is_some_and(|arena| arena.contains(&cell.x));
        if !arena && all(0..=0, '#') && roll / 100 % 100 < 16 {
            found.push(Kind::Heap);
        }
    }
    // Dans la cale, on croirait une plante ou grimper.
    let hold = file.dark.is_some_and(|dark| cell.x >= dark as i32);
    if turn && !hold && all(0..=0, '#') && all(-1..=-1, '.') && roll / 300 % 100 < 55 {
        found.push(Kind::Drip);
    }
    // Un damier large, decale d'une rangee a l'autre.
    let spot = cell.y.rem_euclid(2) == 1 && (cell.x + cell.y / 2).rem_euclid(3) == 0;
    if spot && all(-1..=1, '#') {
        match roll / 700 % 100 {
            ..16 => found.push(Kind::Hole),
            16..40 => found.push(Kind::Moss),
            40..56 => found.push(Kind::Barnacles),
            56..68 => found.push(Kind::Patch),
            _ => {}
        }
    }
    let surface = (SEA_LEVEL / TILE) as i32;
    if cell.y == surface && !hold && file.at(cell + IVec2::Y) == '#' {
        found.push(Kind::Slime);
    }
    found
}

pub fn spawn_wreck(commands: &mut Commands, art: &Art, file: &LevelFile) {
    if file.theme != Theme::Pirate {
        return;
    }
    let size = Vec2::splat(2.0 * SIZE as f32);
    for (cell, _) in file.cells() {
        for kind in rot_at(file, cell) {
            let (middle, half) = (center(cell), TILE / 2.0);
            let (y, z) = match kind {
                Kind::Kelp | Kind::Fringe => (middle.y + half + LAP - size.y / 2.0, 0.01),
                Kind::Drip => (middle.y - half - size.y / 2.0, 0.0),
                Kind::Heap => (middle.y + half + size.y / 2.0, ON_DECK - ON_HULL),
                Kind::Slime => (SEA_LEVEL + size.y / 2.0, 0.005),
                _ => (middle.y, 0.0),
            };
            let first = kind as usize * WIND_FRAMES;
            let sways = matches!(kind, Kind::Kelp | Kind::Fringe | Kind::Drip | Kind::Heap);
            // Ceux qui ne bougent pas ont huit dessins ; la vase se suit.
            let image = match kind {
                _ if sways => first,
                Kind::Slime => first + cell.x as usize % WIND_FRAMES,
                _ => first + dice(cell) / 5 % WIND_FRAMES,
            };
            let mut entity = commands.spawn((
                LevelEntity,
                Sprite {
                    custom_size: Some(size),
                    flip_x: kind != Kind::Slime && dice(cell) / 3 % 2 == 0,
                    ..art.wreck.sprite(image)
                },
                Transform::from_xyz(middle.x, y, ON_HULL + z),
            ));
            if sways {
                entity.insert(Swaying { first, fps: 5.0 });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    /// On voit de tout sur le galion, et jamais deux algues l'une sur l'autre.
    #[test]
    fn the_galleon_is_rotten_everywhere() {
        let levels = Levels::load();
        let file = levels.get(15).unwrap();
        let rot: Vec<_> = file
            .cells()
            .flat_map(|(cell, _)| rot_at(file, cell).into_iter().map(move |kind| (cell, kind)))
            .collect();
        for kind in [
            Kind::Kelp,
            Kind::Fringe,
            Kind::Drip,
            Kind::Heap,
            Kind::Hole,
            Kind::Moss,
            Kind::Barnacles,
            Kind::Patch,
            Kind::Slime,
        ] {
            assert!(rot.iter().any(|(_, other)| *other == kind), "{kind:?}");
        }
        for (cell, kind) in rot.iter().filter(|(_, kind)| *kind != Kind::Slime) {
            let next = (*cell + IVec2::X, *kind);
            assert!(!rot.contains(&next), "{cell} {kind:?}");
        }
    }

    /// Rien devant une brique, un faux mur ou un tuyau : ils se verraient mal.
    #[test]
    fn it_only_covers_planks() {
        let levels = Levels::load();
        let file = levels.get(15).unwrap();
        for (cell, _) in file.cells() {
            for kind in rot_at(file, cell) {
                let sides = if kind == Kind::Slime { 0 } else { 1 };
                for x in -sides..=sides {
                    assert_eq!(file.at(cell + IVec2::X * x), '#', "{cell} {kind:?}");
                }
            }
        }
    }
}
