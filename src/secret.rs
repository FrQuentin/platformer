//! Le niveau cache d'un niveau : ou il commence, ses deux tuyaux, et de quoi en
//! creer un dans l'editeur. Il est range apres la fin du niveau, comme la zone
//! sombre.

use std::ops::Range;

use bevy::prelude::*;

use crate::{
    lang::tr,
    level::{DOORS, HEIGHT, Hidden, LevelFile},
    pipe::{MOUTHS, WAYS, is_way},
};

/// La longueur d'un niveau cache tout neuf, et celles qu'il peut avoir.
const LENGTH: usize = 60;
const SHORTEST: i32 = 30;
const LONGEST: i32 = 300;
/// Son bout, avec le tuyau de sortie : il reste tel quel quand la longueur
/// change.
const END: i32 = 8;
/// La hauteur des tuyaux poses tout seuls.
const PIPE: i32 = 2;

type Outcome = Result<bool, &'static str>;

impl LevelFile {
    /// Cette colonne est-elle dans le niveau cache ?
    pub fn is_inside(&self, x: i32) -> bool {
        let hidden = self.hidden.as_ref();
        hidden.is_some_and(|hidden| x >= hidden.x as i32)
    }

    /// Les colonnes du niveau, ou de son niveau cache.
    pub fn part(&self, inside: bool) -> Range<i32> {
        match &self.hidden {
            Some(hidden) if inside => hidden.x as i32..self.width(),
            Some(hidden) => 0..hidden.x as i32,
            None => 0..self.width(),
        }
    }

    /// Le mur qui ferme la zone sombre ou le niveau cache.
    pub fn wall(&self) -> Option<i32> {
        let hidden = self.hidden.as_ref().map(|hidden| hidden.x);
        self.dark.or(hidden).map(|x| x as i32)
    }

    /// Cette marque, de ce cote.
    pub fn way(&self, symbol: char, inside: bool) -> Option<IVec2> {
        let mut cells = self.cells();
        cells
            .find(|&(cell, c)| c == symbol && self.is_inside(cell.x) == inside)
            .map(|(cell, _)| cell)
    }

    /// Les premiers niveaux du jeu n'avaient qu'une sorte de fleche : celles du
    /// niveau cache ont maintenant la leur.
    pub fn sort_ways(&mut self) {
        if self.hidden.is_none() {
            return;
        }
        let marks = |symbol| {
            let cells = self.cells().filter(|&(_, c)| c == symbol);
            let mut cells: Vec<_> = cells.map(|(cell, _)| cell).collect();
            cells.sort_by_key(|cell| (cell.x, cell.y));
            cells
        };
        let pairs: Vec<_> = marks(MOUTHS.0)
            .into_iter()
            .zip(marks(MOUTHS.1))
            .filter(|(one, other)| !self.is_inside(one.x) && self.is_inside(other.x))
            .collect();
        for ((one, other), way) in pairs.into_iter().zip([WAYS.0, WAYS.1]) {
            self.write(one, way);
            self.write(other, way);
        }
    }

    /// Creuse un petit niveau cache apres la fin, et pose ses tuyaux.
    pub fn add_hidden(&mut self) -> Outcome {
        if self.hidden.is_some() {
            return Ok(false);
        }
        if self.dark.is_some() {
            return Err(tr(
                "Enlève d'abord la zone sombre, dans Réglages : un seul des deux",
                "Remove the dark area first, in Settings: only one of the two",
            ));
        }
        if self.scroll.is_some() {
            return Err(scrolls());
        }
        let last = LENGTH as i32 - 1;
        let pipes = [(3, WAYS.0), (last - 4, WAYS.1)];
        let room = |y: i32| -> String {
            let symbol = |x: i32| {
                let pipe = pipes
                    .iter()
                    .find(|(left, _)| (*left..left + 2).contains(&x));
                match (pipe, y) {
                    _ if x == 0 || x == last || y < 2 => '#',
                    (Some(_), y) if y < 2 + PIPE => 'T',
                    (Some(&(left, way)), y) if x == left && y == 2 + PIPE => way,
                    // De quoi donner envie d'y mettre autre chose.
                    (_, 5) if (26..34).contains(&x) => 'o',
                    _ => '.',
                }
            };
            (0..=last).map(symbol).collect()
        };
        let start = self.width() as usize;
        for (row, line) in self.tiles.iter_mut().enumerate() {
            line.push_str(&room((HEIGHT - 1 - row) as i32));
        }
        for line in &mut self.under {
            line.push_str(&"#".repeat(LENGTH));
        }
        self.hidden = Some(Hidden::new(
            start,
            tr("La cachette", "The Hideout").to_string(),
        ));
        self.fill_under();
        self.place_ways();
        Ok(true)
    }

    /// Dehors, un tuyau pour y aller et un autre, plus loin, pour en revenir.
    fn place_ways(&mut self) {
        let find = |symbol| self.cells().find(|(_, c)| *c == symbol);
        let (Some((start, _)), Some((flag, _))) = (find('P'), find('F')) else {
            return;
        };
        let mut from = start.x + 4;
        for (part, way) in [(1, WAYS.0), (2, WAYS.1)] {
            let wanted = start.x + (flag.x - start.x) * part / 3;
            let mut columns: Vec<_> = (from..flag.x - 4).collect();
            columns.sort_by_key(|x| (x - wanted).abs());
            let Some(place) = columns.into_iter().find_map(|x| self.pipe_room(x)) else {
                return;
            };
            for up in 0..PIPE {
                self.write(place + IVec2::new(0, up), 'T');
                self.write(place + IVec2::new(1, up), 'T');
            }
            self.write(place + IVec2::Y * PIPE, way);
            from = place.x + 5;
        }
    }

    /// Du sol plat dans cette colonne et la suivante, et rien autour.
    fn pipe_room(&self, x: i32) -> Option<IVec2> {
        if self.arena().is_some_and(|arena| arena.contains(&x)) {
            return None;
        }
        let free = |y: i32| {
            let rows = y..y + PIPE + 4;
            rows.into_iter()
                .all(|y| (x - 1..x + 3).all(|x| self.at(IVec2::new(x, y)) == '.'))
        };
        let ground = |y: i32| [x, x + 1].iter().all(|&x| self.at(IVec2::new(x, y)) == '#');
        let y = (1..HEIGHT as i32 - PIPE - 4).find(|&y| ground(y - 1) && free(y))?;
        Some(IVec2::new(x, y))
    }

    /// Bouche le niveau cache, avec tout ce qui y menait.
    pub fn remove_hidden(&mut self) -> Outcome {
        if self.hidden.is_none() {
            return Ok(false);
        }
        self.split_dark();
        let mut gone = String::from_iter([WAYS.0, WAYS.1]);
        for (one, other) in DOORS.into_iter().chain([('A', 'a'), ('D', 'd')]) {
            if self.count(&[one, other]) == 1 {
                gone.extend([one, other]);
            }
        }
        let marks: Vec<_> = self.cells().filter(|(_, c)| gone.contains(*c)).collect();
        for (cell, _) in marks {
            self.write(cell, '.');
        }
        self.fill_under();
        Ok(true)
    }

    pub fn resize_part(&mut self, change: i32, inside: bool) -> Outcome {
        if inside {
            self.resize_hidden(change)
        } else {
            self.resize(change)
        }
    }

    /// Allonge ou raccourcit le niveau cache, juste avant son bout.
    pub fn resize_hidden(&mut self, change: i32) -> Outcome {
        let Range { start, end } = self.part(true);
        let old = end - start;
        let new = (old + change).clamp(SHORTEST.min(old), LONGEST.max(old));
        if self.hidden.is_none() || new == old {
            return Ok(false);
        }
        let mut cut = end - END;
        // Jamais entre les deux moities d'un tuyau.
        let splits = |x: i32| {
            (0..HEIGHT as i32).any(|y| self.pipe_left(IVec2::new(x - 1, y)) == Some(x - 1))
        };
        while splits(cut) && cut > start + 1 {
            cut -= 1;
        }
        let removed = cut - (old - new).max(0)..cut;
        let crossed = |tower: &crate::level::Tower| {
            let left = tower.x as i32;
            let right = left + tower.tiles[0].len() as i32;
            left < removed.end.max(removed.start + 1) && removed.start < right
        };
        if self.towers.iter().any(crossed) {
            return Err(tr(
                "Impossible : une tour est à cet endroit",
                "Can't do that: a tower is in the way",
            ));
        }
        let mut rest = Vec::new();
        for (cell, symbol) in self.cells().filter(|(cell, _)| removed.contains(&cell.x)) {
            let more = self.pipe_rest(cell);
            let mut lost = more.iter().map(|&cell| self.at(cell)).chain([symbol]);
            if removed.start <= start || lost.any(Self::is_unique) {
                return Err(tr(
                    "Impossible : un passage est dans la partie coupée",
                    "Can't cut there: a passage is in the way",
                ));
            }
            rest.extend(more);
        }
        for cell in rest {
            self.write(cell, '.');
        }
        let column = cut as usize;
        for line in self.tiles.iter_mut().chain(&mut self.under) {
            if new < old {
                line.replace_range(removed.start as usize..column, "");
            } else {
                // Le sol continue, le reste non.
                let ground = line[column - 1..=column].chars().all(|c| c == '#');
                let more = if ground { "#" } else { "." };
                line.insert_str(column, &more.repeat((new - old) as usize));
            }
        }
        for tower in self.towers.iter_mut().filter(|tower| tower.x >= column) {
            tower.x = (tower.x as i32 + new - old) as usize;
        }
        self.fill_under();
        Ok(true)
    }

    /// Ce qui manque au niveau cache.
    pub fn hidden_problem(&self) -> Option<&'static str> {
        self.hidden.as_ref()?;
        let both = |inside| {
            [WAYS.0, WAYS.1]
                .iter()
                .all(|&way| self.way(way, inside).is_some())
        };
        if !both(false) {
            return Some(tr(
                "Niveau caché : pose « Aller caché » et « Retour caché » sur deux tuyaux du niveau",
                "Hidden level: place \"Way in\" and \"Way back\" on two pipes of the level",
            ));
        }
        if !both(true) {
            return Some(tr(
                "Dans le niveau caché, il faut un tuyau d'aller et un tuyau de retour",
                "The hidden level needs a way in pipe and a way back pipe",
            ));
        }
        self.scroll.is_some().then(scrolls)
    }

    /// Entre ces deux versions, est-ce le niveau cache qui change ?
    pub fn changes_inside(&self, other: &Self) -> bool {
        let (Some(one), Some(two)) = (&self.hidden, &other.hidden) else {
            // Il vient d'apparaitre.
            return self.hidden.is_some();
        };
        let main = |level: &Self| -> Vec<(IVec2, char)> {
            level
                .cells()
                .filter(|(cell, c)| !level.is_inside(cell.x) && !is_way(*c))
                .collect()
        };
        one.x == two.x
            && self.theme == other.theme
            && self.name == other.name
            && main(self) == main(other)
            && [WAYS.0, WAYS.1].map(|way| self.way(way, false))
                == [WAYS.0, WAYS.1].map(|way| other.way(way, false))
    }
}

fn scrolls() -> &'static str {
    tr(
        "Un niveau caché ne va pas avec l'écran qui avance tout seul",
        "A hidden level doesn't work with a moving screen",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{Level, Levels};

    fn again(level: &LevelFile) -> LevelFile {
        let text = serde_json::to_string(&crate::draft::stored(level)).unwrap();
        LevelFile::read(&text).unwrap()
    }

    fn with_hidden() -> LevelFile {
        let mut level = LevelFile::blank("Essai".into());
        assert_eq!(level.add_hidden(), Ok(true));
        level
    }

    #[test]
    fn a_new_hidden_level_can_be_played() {
        let mut level = with_hidden();
        assert_eq!(level.problem(), None);
        assert_eq!(level.add_hidden(), Ok(false));
        assert_eq!(level.part(false), 0..120);
        assert_eq!(level.part(true), 120..180);
        let back = again(&level);
        assert!(back.cells().eq(level.cells()) && back.problem().is_none());
        let built = Level::new(&back);
        let [(entrance, arrival), (exit, end)] = built.pipes[..] else {
            panic!("{:?}", built.pipes);
        };
        assert!(entrance.x < exit.x && arrival.x < end.x);
        assert!(built.hidden_at(arrival.x).is_some() && built.hidden_at(exit.x).is_none());
        // Et il s'en va sans laisser de trace, a part ses tuyaux.
        assert_eq!(level.remove_hidden(), Ok(true));
        assert_eq!((level.width(), level.problem()), (120, None));
        assert_eq!(level.count(&[WAYS.0, WAYS.1]), 0);
        assert_eq!(level.count(&['T']), 8);
    }

    #[test]
    fn it_lives_alone_after_the_end() {
        let mut level = with_hidden();
        assert!(level.add_dark(40).is_err());
        let at = IVec2::new;
        // Son mur, le depart et le drapeau.
        assert!(level.paint(at(120, 5), '.').is_err());
        assert!(level.paint(at(140, 5), 'P').is_err());
        assert!(level.paint(at(140, 5), 'F').is_err());
        assert!(level.paint(at(140, 5), crate::areas::TOWER).is_err());
        // Une marque deplacee ne prend pas celle de l'autre cote.
        let inside = level.way(WAYS.0, true);
        level.paint(at(50, 9), WAYS.0).unwrap();
        assert_eq!(level.way(WAYS.0, false), Some(at(50, 9)));
        assert_eq!(level.way(WAYS.0, true), inside);
        assert!(level.problem().is_some());
        // Rien ne passe d'un cote a l'autre.
        level.paint(at(110, 9), 'B').unwrap();
        assert!(level.carry(&vec![(at(110, 9), at(130, 9), 'B')]).is_err());

        let mut level = LevelFile::blank("Essai".into());
        level.add_dark(40).unwrap();
        assert!(level.add_hidden().is_err());
        let mut level = LevelFile::blank("Essai".into());
        level.scroll = Some(60.0);
        assert!(level.add_hidden().is_err());
        assert!(
            LevelFile::blank("Essai".into())
                .paint(at(50, 9), WAYS.0)
                .is_err()
        );
    }

    #[test]
    fn both_parts_change_length_alone() {
        let mut level = with_hidden();
        let marks = |level: &LevelFile| {
            let start = level.part(true).start;
            [WAYS.0, WAYS.1].map(|way| level.way(way, true).unwrap().x - start)
        };
        assert_eq!(marks(&level), [3, 55]);
        assert_eq!(level.resize_hidden(50), Ok(true));
        assert_eq!((level.part(true), marks(&level)), (120..230, [3, 105]));
        level.resize(30).unwrap();
        assert_eq!((level.part(true), marks(&level)), (150..260, [3, 105]));
        assert_eq!(level.resize_hidden(-1000), Ok(true));
        assert_eq!((level.part(true), marks(&level)), (150..180, [3, 25]));
        assert_eq!(level.resize_hidden(-10), Ok(false));
        assert_eq!((level.problem(), again(&level).problem()), (None, None));
        // Un tuyau coupe en deux s'en va en entier.
        level.resize_hidden(1000).unwrap();
        let cut = level.part(true).end - END;
        for x in [cut - 11, cut - 10] {
            level.paint(IVec2::new(x, 2), 'T').unwrap();
        }
        level.resize_hidden(-10).unwrap();
        assert_eq!((level.count(&['T']), level.problem()), (16, None));
        level.check().unwrap();
        // La sortie ne se coupe pas.
        let place = IVec2::new(level.part(true).end - 20, 9);
        level.paint(place, WAYS.1).unwrap();
        assert!(level.resize_hidden(-50).is_err());
    }

    /// Dans un niveau du jeu aussi : ses fleches sont reconnues.
    #[test]
    fn the_hidden_levels_of_the_game_can_be_edited() {
        let levels = Levels::load();
        let mut count = 0;
        for (number, _) in levels.all() {
            let level = levels.get(number).unwrap();
            if level.hidden.is_none() {
                continue;
            }
            count += 1;
            assert_eq!(level.hidden_problem(), None, "{number}");
            // L'editeur n'ouvre que des copies.
            let mut copy = level.clone();
            copy.seal_den();
            let level = &copy;
            let mut longer = level.clone();
            assert_eq!(longer.resize_hidden(20), Ok(true), "{number}");
            assert_eq!(longer.problem(), None, "{number}");
            assert!(longer.changes_inside(level), "{number}");
            longer.resize(20).unwrap();
            assert!(!longer.changes_inside(level), "{number}");
            longer.remove_hidden().unwrap();
            assert_eq!(longer.problem(), None, "{number}");
        }
        assert_eq!(count, 5);
    }

    /// Dans tous les niveaux du jeu, il trouve ou poser ses tuyaux.
    #[test]
    fn pipes_find_a_place_in_any_level() {
        let levels = Levels::load();
        for (number, name) in levels.all() {
            let mut level = levels.get(number).unwrap().clone();
            if level.dark.is_some() || level.scroll.is_some() || level.hidden.is_some() {
                continue;
            }
            level.add_hidden().unwrap();
            assert_eq!(level.problem(), None, "{name}");
        }
    }
}
