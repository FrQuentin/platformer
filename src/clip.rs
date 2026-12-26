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

impl Clip {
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
