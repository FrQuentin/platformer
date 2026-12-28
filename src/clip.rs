//! Un morceau de niveau : le copier, le vider, le coller ailleurs.

use bevy::prelude::*;

use crate::level::LevelFile;

/// Un rectangle de cases, coins compris.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Area {
    pub min: IVec2,
    pub max: IVec2,
}

impl Area {
    /// Entre deux coins, dans n'importe quel ordre.
    pub fn new(a: IVec2, b: IVec2) -> Self {
        Self {
            min: a.min(b),
            max: a.max(b),
        }
    }

    pub fn size(self) -> IVec2 {
        self.max - self.min + 1
    }

    pub fn contains(self, cell: IVec2) -> bool {
        cell.clamp(self.min, self.max) == cell
    }

    pub fn cells(self) -> impl Iterator<Item = IVec2> {
        let columns = move |y| (self.min.x..=self.max.x).map(move |x| IVec2::new(x, y));
        (self.min.y..=self.max.y).flat_map(columns)
    }
}

/// Ce qu'on a copie : les cases pleines, comptees depuis le coin en bas a
/// gauche.
#[derive(Clone, PartialEq, Debug)]
pub struct Clip {
    pub size: IVec2,
    pub cells: Vec<(IVec2, char)>,
}

/// Le symbole vu dans un miroir.
fn mirrored(symbol: char) -> char {
    match symbol {
        '/' => '|',
        '|' => '/',
        '<' => '>',
        '>' => '<',
        'Q' => 'q',
        'q' => 'Q',
        same => same,
    }
}

/// Sa colonne, de l'autre cote d'un morceau de cette largeur.
fn opposite(x: i32, width: i32, symbol: char) -> i32 {
    // Une plante est posee sur la moitie gauche de son tuyau.
    let wide = i32::from(crate::pipe::sits_on(symbol));
    (width - 1 - x - wide).max(0)
}

/// Ce que devient chaque case pleine : d'ou elle part, ou elle va, et son
/// symbole.
pub type Moves = Vec<(IVec2, IVec2, char)>;

fn full_cells(level: &LevelFile, area: Area) -> impl Iterator<Item = (IVec2, char)> {
    let cells = area.cells().map(|cell| (cell, level.at(cell)));
    cells.filter(|&(_, symbol)| symbol != '.')
}

/// Tout ce morceau, un peu plus loin.
pub fn shifted(level: &LevelFile, area: Area, by: IVec2) -> Moves {
    let cells = full_cells(level, area);
    cells.map(|(cell, c)| (cell, cell + by, c)).collect()
}

/// Ce morceau, la gauche a droite.
pub fn flipped(level: &LevelFile, area: Area) -> Moves {
    let cells = full_cells(level, area);
    cells
        .map(|(cell, symbol)| {
            let x = opposite(cell.x - area.min.x, area.size().x, symbol);
            let to = IVec2::new(area.min.x + x, cell.y);
            (cell, to, mirrored(symbol))
        })
        .collect()
}

impl Clip {
    /// La gauche a droite, avant de le coller.
    pub fn flip(&mut self) {
        for (cell, symbol) in &mut self.cells {
            cell.x = opposite(cell.x, self.size.x, *symbol);
            *symbol = mirrored(*symbol);
        }
    }

    /// Rien s'il n'y a rien a copier. Ce qui est unique ne se copie pas.
    pub fn copy(level: &LevelFile, area: Area) -> Option<Self> {
        let cells = area.cells().map(|cell| (cell - area.min, level.at(cell)));
        let cells: Vec<_> = cells
            .filter(|&(_, symbol)| symbol != '.' && !LevelFile::is_unique(symbol))
            .collect();
        (!cells.is_empty()).then(|| Self {
            size: area.size(),
            cells,
        })
    }

    /// Les cases qu'il occupera, tenu par le milieu. Ses cases vides laissent
    /// ce qu'il y a dessous.
    pub fn placed(&self, middle: IVec2) -> impl Iterator<Item = (IVec2, char)> {
        let corner = self.area(middle).min;
        let cells = self.cells.iter();
        cells.map(move |&(cell, symbol)| (corner + cell, symbol))
    }

    pub fn area(&self, middle: IVec2) -> Area {
        let min = middle - self.size / 2;
        Area {
            min,
            max: min + self.size - 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mirror_turns_slopes_belts_and_plants() {
        let clip = |row: &str| Clip {
            size: IVec2::new(row.len() as i32, 1),
            cells: (0..)
                .zip(row.chars())
                .filter(|(_, c)| *c != '.')
                .map(|(x, c)| (IVec2::new(x, 0), c))
                .collect(),
        };
        let flip = |row: &str| {
            let mut clip = clip(row);
            clip.flip();
            let mut line = vec!['.'; row.len()];
            for (cell, symbol) in clip.cells {
                line[cell.x as usize] = symbol;
            }
            line.into_iter().collect::<String>()
        };
        assert_eq!(flip("/#.<Qo"), "oq>.#|");
        // La plante reste sur la moitie gauche de son tuyau.
        assert_eq!(flip("x..B"), "B.x.");
        for row in ["/#.<Qo", "x..B", ".y.oo"] {
            assert_eq!(flip(&flip(row)), row);
        }
    }

    #[test]
    fn a_copy_keeps_its_shape() {
        let mut level = LevelFile::blank("Essai".into());
        let at = IVec2::new;
        level.paint(at(3, 5), 'B').unwrap();
        level.paint(at(5, 4), 'o').unwrap();
        // Le depart, en (4, 2), reste seul.
        let area = Area::new(at(5, 2), at(3, 5));
        assert_eq!(area.size(), at(3, 4));
        let clip = Clip::copy(&level, area).unwrap();
        assert_eq!(clip.cells, [(at(2, 2), 'o'), (at(0, 3), 'B')]);
        // Colle au meme endroit, tout retombe en place.
        let middle = area.min + clip.size / 2;
        assert_eq!(clip.area(middle), area);
        assert!(clip.placed(middle).all(|(cell, c)| level.at(cell) == c));
        assert_eq!(Clip::copy(&level, Area::new(at(20, 6), at(30, 9))), None);
    }
}
