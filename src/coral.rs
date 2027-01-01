//! Les coraux, au fond de l'eau : dans les abysses, et dans la mer autour de
//! l'ile. Rien que du decor : on passe devant. Leurs images viennent de
//! generate_corals.py.

use bevy::prelude::*;

use crate::{
    art::{Art, Swaying, WIND_FRAMES},
    level::{LevelEntity, LevelFile, Theme, center},
    physics::TILE,
    veil,
};

/// corals.png : une ligne par forme, les grandes d'abord.
pub const KINDS: usize = 7;
const BIG: usize = 4;
const COLORS: usize = 4;
/// Une petite boule de cette couleur ressemblerait a un oursin, qui pique.
const VIOLET: usize = 2;
pub const COLUMNS: usize = COLORS * WIND_FRAMES;
/// Une image, en pixels.
pub const SIZE: u32 = 32;

/// Sur 100 : les cases qui voudraient un corail.
const MANY: usize = 42;
/// Derriere les touffes, et tout ce qui bouge.
const BEHIND: f32 = -0.25;
/// Un peu dans l'ombre de l'eau : ce qui compte reste devant.
const SHADE: Color = Color::srgb(0.92, 0.9, 0.92);

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Coral {
    kind: usize,
    color: usize,
    flip: bool,
}

impl Coral {
    fn is_big(self) -> bool {
        self.kind < BIG
    }
}

/// Cette case est-elle sous l'eau, toute entiere ?
pub fn is_wet(file: &LevelFile, cell: IVec2) -> bool {
    let sea = || matches!(file.at(IVec2::new(cell.x, 0)), '.' | ',');
    // La surface est dans la case 1. Autour du bateau, la mer cache tout.
    file.water || (file.theme == Theme::Island && cell.y < 1 && sea())
}

fn dice(cell: IVec2) -> usize {
    let dice = (cell.x as u32 ^ 0x2f35)
        .wrapping_mul(0x9e37_79b1)
        .wrapping_add((cell.y as u32).wrapping_mul(0x85eb_ca6b));
    let dice = (dice ^ (dice >> 15)).wrapping_mul(0xc2b2_ae35);
    (dice ^ (dice >> 13)) as usize
}

/// Le corail qui pousse sur cette case de sol, s'il y en a un : toujours le meme.
pub fn coral_at(file: &LevelFile, cell: IVec2) -> Option<Coral> {
    let free = |cell: IVec2| {
        cell.y < file.ceiling(cell.x)
            && file.at(cell) == '.'
            && is_wet(file, cell)
            && !veil::covers(file, cell)
    };
    let grows = |cell: IVec2| file.at(cell) == '#' && free(cell + IVec2::Y);
    let wants = |cell: IVec2| dice(cell) % 100 < MANY && grows(cell);
    // Jamais deux cote a cote : le premier a sa place.
    let (mut first, mut row) = (cell, 0);
    while wants(first) {
        first -= IVec2::X;
        row += 1;
    }
    if row % 2 == 0 {
        return None;
    }
    // Devant un boss, il faut voir d'ou viennent les coups.
    if file.arena().is_some_and(|arena| arena.contains(&cell.x)) {
        return None;
    }
    let roll = dice(cell) / 100;
    // Un grand deborde sur les cases d'a cote.
    let sides = [IVec2::NEG_X, IVec2::ZERO, IVec2::X];
    let roomy = sides
        .iter()
        .all(|side| grows(cell + *side) && free(cell + *side + 2 * IVec2::Y));
    let kind = if roomy && roll % 5 < 3 {
        roll / 5 % BIG
    } else {
        BIG + roll / 5 % (KINDS - BIG)
    };
    let mut color = roll / 60 % COLORS;
    if kind >= BIG && color == VIOLET {
        color = roll / 7 % VIOLET;
    }
    Some(Coral {
        kind,
        color,
        flip: roll / 240 % 2 == 1,
    })
}

pub fn spawn_corals(commands: &mut Commands, art: &Art, file: &LevelFile) {
    if !file.water && file.theme != Theme::Island {
        return;
    }
    let size = Vec2::splat(2.0 * SIZE as f32);
    for (cell, _) in file.cells().filter(|(_, symbol)| *symbol == '#') {
        let Some(coral) = coral_at(file, cell) else {
            continue;
        };
        let first = coral.kind * COLUMNS + coral.color * WIND_FRAMES;
        let foot = center(cell) + Vec2::Y * TILE / 2.0;
        // Les petits devant les grands.
        let depth = BEHIND + if coral.is_big() { 0.0 } else { 0.01 };
        commands.spawn((
            LevelEntity,
            Swaying { first, fps: 5.0 },
            Sprite {
                custom_size: Some(size),
                color: SHADE,
                flip_x: coral.flip,
                ..art.corals.sprite(first)
            },
            Transform::from_translation((foot + Vec2::Y * size.y / 2.0).extend(depth)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{Level, Levels};

    fn corals(file: &LevelFile) -> Vec<(IVec2, Coral)> {
        let cells = file.cells();
        cells
            .filter_map(|(cell, _)| Some((cell, coral_at(file, cell)?)))
            .collect()
    }

    /// Dans les abysses et autour de l'ile, et nulle part ailleurs.
    #[test]
    fn they_grow_only_under_water() {
        for (number, _) in Levels::load().all() {
            let levels = Levels::load();
            let file = levels.get(number).unwrap();
            let (level, corals) = (Level::new(file), corals(file));
            let wet = matches!(file.theme, Theme::Ocean | Theme::Island);
            assert_eq!(!corals.is_empty(), wet, "{number}");
            for &(cell, coral) in &corals {
                let high = if coral.is_big() { 2 } else { 1 };
                for up in 1..=high {
                    let place = center(cell + IVec2::Y * up);
                    assert!(level.swims(place), "{number} {cell}");
                    assert!(!level.is_ground(place), "{number} {cell}");
                }
            }
        }
    }

    /// Ils ne se touchent pas, et on voit toutes les formes et les couleurs.
    #[test]
    fn they_are_spread_out_and_varied() {
        let levels = Levels::load();
        let corals = corals(levels.get(11).unwrap());
        for (cell, _) in &corals {
            let next = *cell + IVec2::X;
            assert!(corals.iter().all(|(other, _)| *other != next), "{cell}");
        }
        for kind in 0..KINDS {
            assert!(corals.iter().any(|(_, coral)| coral.kind == kind), "{kind}");
        }
        let urchin = |coral: &Coral| !coral.is_big() && coral.color == VIOLET;
        assert!(!corals.iter().any(|(_, coral)| urchin(coral)));
        for color in 0..COLORS {
            assert!(corals.iter().any(|(_, coral)| coral.color == color));
        }
    }
}
