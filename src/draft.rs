//! Les niveaux du joueur : les modifier, dire ce qui leur manque, et leurs
//! fichiers, dans le dossier `levels` a cote de la sauvegarde.

use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
    time::SystemTime,
};

use bevy::prelude::*;

use crate::{
    areas::is_area,
    clip::Moves,
    disk,
    lang::tr,
    level::{DEPTH, HEIGHT, LevelFile},
    medal::PER_LEVEL,
    pipe,
    settings::data_path,
};

const FOLDER: &str = "levels";
/// La longueur d'un niveau tout neuf.
const LENGTH: usize = 120;

/// Les portails, les portes et les boss : un seul de chaque.
const LOCKED: &str = "AaDd[]{}Z()";

/// Les longueurs possibles.
const SHORTEST: i32 = 50;
const LONGEST: i32 = 800;
/// Un drapeau a moins de cases que ca du bord droit le suit.
const NEAR_END: i32 = 15;
/// On ne remplit pas tout le ciel d'un clic.
const BIGGEST_HOLE: usize = 600;

impl LevelFile {
    /// Rien n'y a encore ete pose.
    pub fn is_blank(&self) -> bool {
        self.cells().all(|(_, symbol)| ".#PF!".contains(symbol))
    }

    /// Du sol, un depart et un drapeau.
    pub fn blank(name: String) -> Self {
        let mut tiles = vec![".".repeat(LENGTH); HEIGHT - 2];
        let last = tiles.len() - 1;
        tiles[last].replace_range(4..5, "P");
        tiles[last].replace_range(LENGTH - 8..LENGTH - 7, "F");
        tiles.extend(vec!["#".repeat(LENGTH); 2]);
        let text = serde_json::json!({ "name": name, "tiles": tiles }).to_string();
        Self::read(&text).expect("un niveau vide est valide")
    }

    /// Le meme, sous un autre nom.
    pub fn renamed(&self, name: String) -> Self {
        let mut copy = self.clone();
        copy.name = name;
        copy.name_en.clear();
        copy
    }

    /// La colonne de gauche du tuyau de cette case. Plusieurs tuyaux colles se
    /// comptent deux par deux.
    pub fn pipe_left(&self, cell: IVec2) -> Option<i32> {
        if self.at(cell) != 'T' {
            return None;
        }
        let before = (1..).take_while(|&x| self.at(cell - IVec2::X * x) == 'T');
        Some(cell.x - before.count() as i32 % 2)
    }

    /// La case ou poser quelque chose sur ce tuyau : on peut viser le tuyau, ou
    /// juste au-dessus.
    pub fn on_pipe(&self, cell: IVec2) -> Option<IVec2> {
        let mut pipe = if self.at(cell) == 'T' {
            cell
        } else {
            cell - IVec2::Y
        };
        let left = self.pipe_left(pipe)?;
        while self.at(pipe + IVec2::Y) == 'T' {
            pipe.y += 1;
        }
        Some(IVec2::new(left, pipe.y + 1))
    }

    /// Ce qui ne peut pas rester quand cette case d'un tuyau s'en va : son autre
    /// moitie, et ce qui etait pose dessus.
    pub fn pipe_rest(&self, cell: IVec2) -> Vec<IVec2> {
        let Some(left) = self.pipe_left(cell) else {
            return Vec::new();
        };
        let half = |x: i32| IVec2::new(x, cell.y);
        let mut rest = Vec::new();
        for x in [left, left + 1] {
            if x != cell.x && self.at(half(x)) == 'T' {
                rest.push(half(x));
            }
        }
        let top = half(left) + IVec2::Y;
        if pipe::sits_on(self.at(top)) {
            rest.push(top);
        }
        rest
    }

    /// Ceux-la ne se copient pas, et ne s'effacent pas.
    pub fn is_unique(symbol: char) -> bool {
        matches!(symbol, 'P' | 'F') || LOCKED.contains(symbol) || pipe::is_way(symbol)
    }

    pub fn width(&self) -> i32 {
        self.tiles[0].len() as i32
    }

    /// Est-ce une case du niveau, sous-sol et tours compris ?
    pub fn contains(&self, cell: IVec2) -> bool {
        let tower = |tower: &crate::level::Tower| {
            let columns = tower.x as i32..(tower.x + tower.tiles[0].len()) as i32;
            columns.contains(&cell.x) && cell.y < (HEIGHT + tower.tiles.len()) as i32
        };
        (0..self.width()).contains(&cell.x)
            && cell.y >= -DEPTH
            && (cell.y < HEIGHT as i32 || self.towers.iter().any(tower))
    }

    /// Ecrit un symbole, sans rien verifier.
    pub fn write(&mut self, cell: IVec2, symbol: char) {
        if !self.contains(cell) {
            return;
        }
        let row = HEIGHT as i32 - 1 - cell.y;
        let mut column = cell.x as usize;
        let line = if row < 0 {
            let inside = |tower: &&mut crate::level::Tower| {
                (tower.x..tower.x + tower.tiles[0].len()).contains(&column)
            };
            let Some(tower) = self.towers.iter_mut().find(inside) else {
                return;
            };
            column -= tower.x;
            let row = tower.tiles.len() as i32 + row;
            &mut tower.tiles[row as usize]
        } else if (row as usize) < HEIGHT {
            &mut self.tiles[row as usize]
        } else {
            // Le sous-sol a maintenant sa propre forme.
            self.plain_under = false;
            &mut self.under[row as usize - HEIGHT]
        };
        line.replace_range(column..column + 1, symbol.encode_utf8(&mut [0; 4]));
    }

    /// Pose un symbole, ou efface avec '.'. Vrai si le niveau a change ;
    /// sinon, peut-etre la raison.
    pub fn paint(&mut self, cell: IVec2, symbol: char) -> Result<bool, &'static str> {
        if is_area(symbol) {
            return self.place_area(symbol, cell);
        }
        let old = self.at(cell);
        if !self.contains(cell) || old == symbol {
            return Ok(false);
        }
        if "()Z".contains(old) {
            if symbol == '.' {
                self.remove_boss();
                return Ok(true);
            }
            return Err(tr("Efface d'abord le boss", "Erase the boss first"));
        }
        let above = cell.y >= HEIGHT as i32 && self.boss.is_some();
        if above && self.arena().is_some_and(|arena| arena.contains(&cell.x)) {
            return Err(tr(
                "Ici, le plafond ferme l'arène du boss",
                "Here, the ceiling closes the boss arena",
            ));
        }
        if let Some(dark) = self.dark {
            let side = cell.x.cmp(&(dark as i32));
            if side.is_eq() && (0..HEIGHT as i32).contains(&cell.y) {
                return Err(tr(
                    "Ce mur ferme la zone sombre",
                    "This wall closes the dark area",
                ));
            }
            if (side.is_lt() && "aD".contains(symbol)) || (side.is_ge() && "AdPF".contains(symbol))
            {
                return Err(tr(
                    "Celui-là va de l'autre côté du mur",
                    "That one goes on the other side of the wall",
                ));
            }
        }
        if pipe::is_way(symbol) && self.hidden.is_none() {
            return Err(tr(
                "Crée d'abord le niveau caché, avec son onglet en haut",
                "Create the hidden level first, with its tab at the top",
            ));
        }
        if self.is_inside(cell.x) {
            if self.wall() == Some(cell.x) && (0..HEIGHT as i32).contains(&cell.y) {
                return Err(tr(
                    "Ce mur ferme le niveau caché",
                    "This wall closes the hidden level",
                ));
            }
            if "PF".contains(symbol) {
                return Err(tr(
                    "Le départ et le drapeau restent dans le niveau",
                    "The start and the flag stay in the main level",
                ));
            }
        }
        match old {
            'P' => {
                return Err(tr(
                    "Le départ ne s'efface pas : pose-le ailleurs",
                    "The start can't be erased: place it elsewhere",
                ));
            }
            'F' => {
                return Err(tr(
                    "Le drapeau ne s'efface pas : pose-le ailleurs",
                    "The flag can't be erased: place it elsewhere",
                ));
            }
            _ => {}
        }
        if symbol == 'U' && self.count(&['U']) >= PER_LEVEL {
            return Err(tr(
                "Trois grosses pièces au maximum",
                "Three big coins at most",
            ));
        }
        // Un portail efface emmene ceux qui vont avec.
        let linked = self.linked(old);
        if !linked.is_empty() {
            let gone: Vec<_> = self.cells().filter(|(_, c)| linked.contains(*c)).collect();
            for (cell, _) in gone {
                self.write(cell, '.');
            }
        }
        // Un seul depart, un seul drapeau, une seule porte de chaque sorte : ils
        // se deplacent.
        if Self::is_unique(symbol) {
            // Celles du niveau cache sont une de chaque cote.
            let side = self.is_inside(cell.x);
            let same = |x: i32| !pipe::is_way(symbol) || self.is_inside(x) == side;
            let old = self.cells().filter(|(_, c)| *c == symbol);
            let old: Vec<_> = old.filter(|(cell, _)| same(cell.x)).collect();
            for (cell, _) in old {
                self.write(cell, '.');
            }
        }
        self.write(cell, symbol);
        if !self.linked(symbol).is_empty() {
            self.place_doors();
        }
        if cell.y == 0 {
            self.fill_under();
        }
        Ok(true)
    }

    /// Emmene ces cases ailleurs, toutes ensemble. Contrairement a un collage,
    /// le depart, le drapeau et les portails suivent. Rien ne doit se perdre :
    /// en cas de refus, le niveau est a jeter.
    pub fn carry(&mut self, moves: &Moves) -> Result<bool, &'static str> {
        if moves.iter().any(|(_, _, symbol)| "()Z".contains(*symbol)) {
            return Err(tr(
                "Le boss ne se déplace pas comme ça : repose-le ailleurs",
                "The boss can't be moved this way: place it again elsewhere",
            ));
        }
        let walls =
            |cell: &IVec2| self.wall() == Some(cell.x) && (0..HEIGHT as i32).contains(&cell.y);
        if moves.iter().any(|(from, _, _)| walls(from)) {
            return Err(tr("Ce mur ne se déplace pas", "This wall can't be moved"));
        }
        let fits = |from: &IVec2, to: &IVec2| {
            self.contains(*to) && self.is_inside(from.x) == self.is_inside(to.x)
        };
        if !moves.iter().all(|(from, to, _)| fits(from, to)) {
            return Err(tr("Ça dépasse du niveau", "It goes out of the level"));
        }
        let changes = moves.iter().any(|&(_, to, symbol)| self.at(to) != symbol);
        for (from, _, _) in moves {
            self.write(*from, '.');
        }
        self.fill_under();
        for &(_, to, symbol) in moves {
            self.paint(to, symbol)?;
        }
        Ok(changes)
    }

    /// Les cases voisines pareilles a celle-ci, de proche en proche.
    pub fn region(&self, cell: IVec2) -> Result<Vec<IVec2>, &'static str> {
        let symbol = self.at(cell);
        let mut region = Vec::new();
        let mut seen = HashSet::from([cell]);
        let mut next = vec![cell];
        while let Some(cell) = next.pop() {
            if !self.contains(cell) || self.at(cell) != symbol {
                continue;
            }
            region.push(cell);
            if symbol == '.' && region.len() > BIGGEST_HOLE {
                return Err(tr(
                    "Trop grand à remplir : ferme d'abord la zone",
                    "Too big to fill: close the area first",
                ));
            }
            let sides = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];
            next.extend(
                sides
                    .map(|side| cell + side)
                    .iter()
                    .filter(|&&side| seen.insert(side)),
            );
        }
        // Du haut vers le bas : le sous-sol suit la ligne du bas, puis on y
        // ecrit.
        region.sort_by_key(|cell| (-cell.y, cell.x));
        Ok(region)
    }

    /// Allonge ou raccourcit le niveau, par la droite. Vrai si ca change. La zone
    /// sombre ou le niveau cache reste tel quel, au bout.
    pub fn resize(&mut self, change: i32) -> Result<bool, &'static str> {
        let mut level = self.clone();
        let tail = level.split_dark();
        let changed = level.stretch(change)?;
        if let Some(tail) = tail {
            level.join_dark(tail);
        }
        if changed {
            *self = level;
        }
        Ok(changed)
    }

    fn stretch(&mut self, change: i32) -> Result<bool, &'static str> {
        let old = self.width();
        let width = (old + change).clamp(SHORTEST.min(old), LONGEST.max(old));
        if width == old {
            return Ok(false);
        }
        let find = |symbol| {
            self.cells()
                .find(|(_, c)| *c == symbol)
                .map(|(cell, _)| cell)
        };
        let (start, flag) = (find('P'), find('F'));
        // Le drapeau reste pres de la fin.
        let flag = flag.filter(|flag| flag.x >= old.min(width) - NEAR_END);
        let flag = flag.map(|flag| (flag, (flag.x + width - old).max(1)));
        // Le depart ne bouge que s'il serait coupe.
        let start = start.filter(|start| start.x >= width);
        let start = start.map(|start| (start, 0));
        let edge = flag.map_or(width, |(_, x)| x.min(width));
        if width < old
            && self
                .cells()
                .any(|(cell, c)| "()Z".contains(c) && cell.x >= edge)
        {
            return Err(tr(
                "Impossible : le boss est dans la partie coupée",
                "Can't cut there: the boss is in the way",
            ));
        }
        // Les portails de la partie coupee reculent avec le drapeau.
        let mut moved: Vec<(char, IVec2, i32)> = Vec::new();
        moved.extend(flag.map(|(cell, x)| ('F', cell, x)));
        moved.extend(start.map(|(cell, x)| ('P', cell, x)));
        if width < old {
            let portals = self.cells().filter(|(_, c)| "AaDd[]{}".contains(*c));
            let portals = portals.filter(|(cell, _)| cell.x >= edge);
            moved.extend(portals.map(|(cell, c)| (c, cell, (cell.x + width - old).max(1))));
        }
        for (_, cell, _) in &moved {
            self.write(*cell, '.');
        }
        let width = width as usize;
        let tall = self.is_tall();
        for line in self.tiles.iter_mut().chain(&mut self.under) {
            // Le sol continue, le reste non.
            let more = if line.ends_with('#') { "#" } else { "." };
            line.truncate(width);
            line.push_str(&more.repeat(width - line.len()));
        }
        self.towers.retain(|tower| tower.x < width);
        for tower in &mut self.towers {
            for line in &mut tower.tiles {
                line.truncate(width - tower.x);
                if tall {
                    line.push_str(&".".repeat(width - line.len()));
                }
            }
        }
        self.fill_under();
        for (symbol, cell, x) in moved {
            let place = self.landing(IVec2::new(x, cell.y));
            self.write(place, symbol);
        }
        self.fill_under();
        Ok(true)
    }

    /// Une case libre de cette colonne, posee sur quelque chose si possible, au
    /// plus pres de celle-ci. Si elle est pleine, dans la plus proche.
    pub fn landing(&self, wanted: IVec2) -> IVec2 {
        let mut columns: Vec<_> = (0..self.width()).collect();
        columns.sort_by_key(|x| (x - wanted.x).abs());
        // Ce qui etait en bas y reste.
        let high = wanted.y >= HEIGHT as i32;
        let top = if high { self.height() } else { HEIGHT as i32 };
        let best = |x: i32| {
            let column = (0..top).map(|y| IVec2::new(x, y));
            let free = column.filter(|&cell| self.contains(cell) && self.at(cell) == '.');
            free.min_by_key(|&cell| {
                let floating = cell.y == 0 || self.at(cell - IVec2::Y) != '#';
                (floating, (cell.y - wanted.y).abs())
            })
        };
        columns.into_iter().find_map(best).unwrap_or(wanted)
    }

    /// Ce qui empeche de jouer ce niveau.
    pub fn problem(&self) -> Option<String> {
        let find = |symbol| {
            self.cells()
                .find(|(_, c)| *c == symbol)
                .map(|(cell, _)| cell)
        };
        let (Some(start), Some(flag)) = (find('P'), find('F')) else {
            return Some(
                tr(
                    "Il manque le départ ou le drapeau",
                    "The start or the flag is missing",
                )
                .into(),
            );
        };
        if flag.x <= start.x {
            return Some(
                tr(
                    "Le drapeau doit être à droite du départ",
                    "The flag must be to the right of the start",
                )
                .into(),
            );
        }
        let slopes = self.cells().filter(|(_, c)| matches!(c, '/' | '|'));
        for (cell, _) in slopes {
            if self.at(cell - IVec2::Y) != '#' {
                let column = cell.x + 1;
                return Some(tr(
                    format!("Colonne {column} : il faut du sol sous la pente"),
                    format!("Column {column}: a slope needs ground below it"),
                ));
            }
        }
        if let Some(problem) = self.area_problem() {
            return Some(problem.into());
        }
        // Le reste ne peut venir que d'un fichier ecrit a la main.
        self.check().err()
    }
}

/// Un niveau du joueur, et son fichier.
#[derive(Clone)]
pub struct Entry {
    pub file: String,
    pub level: LevelFile,
    /// La derniere fois qu'il a ete enregistre.
    pub saved: Option<SystemTime>,
}

fn path(folder: &Path, file: &str) -> PathBuf {
    folder.join(file)
}

/// Les numeros se rangent comme des nombres : 2 avant 10.
pub fn rank(file: &str) -> (u32, String) {
    let digits: String = file.chars().filter(char::is_ascii_digit).collect();
    (digits.parse().unwrap_or(u32::MAX), file.into())
}

/// Tous ceux du dossier, et combien sont illisibles.
fn load_from(folder: &Path) -> (Vec<Entry>, usize) {
    let mut entries = Vec::new();
    let mut broken = 0;
    for file in fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = file.file_name().to_string_lossy().into_owned();
        // Les `.bad.json` sont ceux mis de cote, voir disk.rs.
        if !name.ends_with(".json") || name.ends_with(".bad.json") {
            continue;
        }
        let open = |path: &Path| {
            let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
            LevelFile::read(&text)
        };
        // Abime, il redevient comme l'avant-dernier enregistrement (voir disk.rs).
        // Sinon il reste la : une autre version du jeu saura peut-etre le lire.
        let level = open(&file.path()).or_else(|error| {
            warn!("Niveau illisible, {name} : {error}");
            open(&file.path().with_extension("bak"))
        });
        match level {
            Ok(level) => {
                let saved = file.metadata().and_then(|data| data.modified()).ok();
                entries.push(Entry {
                    file: name,
                    level,
                    saved,
                });
            }
            Err(_) => broken += 1,
        }
    }
    entries.sort_by_cached_key(|entry| rank(&entry.file));
    (entries, broken)
}

pub fn load_all() -> (Vec<Entry>, usize) {
    load_from(&data_path(FOLDER))
}

/// Le premier numero libre : jamais celui d'un fichier qui existe, meme
/// illisible.
fn free_number(folder: &Path) -> usize {
    (1..)
        .find(|number| !path(folder, &file_name(*number)).exists())
        .unwrap_or(1)
}

fn file_name(number: usize) -> String {
    format!("level_{number}.json")
}

/// Un nouveau fichier : son numero, et son nom.
pub fn new_file() -> (usize, String) {
    let number = free_number(&data_path(FOLDER));
    (number, file_name(number))
}

/// Ce qui est ecrit dans le fichier.
pub fn stored(level: &LevelFile) -> LevelFile {
    let mut level = level.clone();
    if level.plain_under {
        level.under.clear();
    }
    level
}

pub fn store(file: &str, level: &LevelFile) -> io::Result<()> {
    disk::write(&data_path(FOLDER).join(file), &stored(level))
}

pub fn delete(file: &str) -> io::Result<()> {
    disk::remove(&path(&data_path(FOLDER), file))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{Level, Levels};

    fn again(level: &LevelFile) -> LevelFile {
        let text = serde_json::to_string(&stored(level)).unwrap();
        LevelFile::read(&text).unwrap()
    }

    #[test]
    fn a_new_level_can_be_played() {
        let level = LevelFile::blank("Essai".into());
        assert_eq!(level.problem(), None);
        assert!(level.under.iter().all(|line| !line.contains('.')));
        // Le sous-sol n'est pas ecrit tant qu'on n'y touche pas.
        assert!(stored(&level).under.is_empty());
        assert_eq!(again(&level).under, level.under);
    }

    /// Un niveau du jeu copie, enregistre puis relu ne perd rien.
    #[test]
    fn copies_keep_everything() {
        let levels = Levels::load();
        for (number, name) in levels.all() {
            let level = levels.get(number).unwrap();
            let copy = again(&level.renamed("Copie".into()));
            assert_eq!(copy.problem(), None, "{name}");
            assert_eq!(copy.name(), "Copie");
            assert!(copy.cells().eq(level.cells()), "{name}");
            let extras = |level: &LevelFile| {
                let mut value = serde_json::to_value(stored(level)).unwrap();
                let fields = value.as_object_mut().unwrap();
                fields.remove("name");
                fields.remove("name_en");
                value
            };
            assert_eq!(extras(&copy), extras(level), "{name}");
        }
    }

    #[test]
    fn painting_follows_the_rules() {
        let mut level = LevelFile::blank("Essai".into());
        let at = IVec2::new;
        assert_eq!(level.paint(at(20, 5), 'o'), Ok(true));
        assert_eq!(level.paint(at(20, 5), 'o'), Ok(false));
        assert_eq!(level.paint(at(-1, 5), 'o'), Ok(false));
        assert_eq!(level.paint(at(20, HEIGHT as i32), 'o'), Ok(false));
        // Le trou continue jusqu'au fond.
        level.paint(at(20, 0), '.').unwrap();
        assert_eq!(level.at(at(20, -DEPTH)), '.');
        // Un seul depart, qui ne s'efface pas.
        assert_eq!(level.paint(at(30, 2), 'P'), Ok(true));
        assert_eq!(level.count(&['P']), 1);
        assert!(level.paint(at(30, 2), '.').is_err());
        level.paint(at(119, 2), 'P').unwrap();
        assert!(level.problem().is_some());
        level.paint(at(4, 2), 'P').unwrap();
        for x in 40..43 {
            level.paint(at(x, 5), 'U').unwrap();
        }
        assert!(level.paint(at(43, 5), 'U').is_err());
        // Une pente en l'air.
        level.paint(at(50, 6), '/').unwrap();
        assert!(level.problem().is_some());
        level.paint(at(50, 6), '.').unwrap();
        assert_eq!(level.problem(), None);
        // Creuser le sous-sol lui donne sa forme.
        level.paint(at(60, -3), '.').unwrap();
        assert!(!level.plain_under && level.at(at(60, -2)) == '#');
        assert_eq!(again(&level).under, level.under);
    }

    #[test]
    fn resizing_keeps_the_start_and_the_flag() {
        let mut level = LevelFile::blank("Essai".into());
        let flag = |level: &LevelFile| level.cells().find(|(_, c)| *c == 'F').unwrap().0;
        for change in [50, -100, 10, -1000, 5000, -7] {
            level.resize(change).unwrap();
            assert_eq!(level.problem(), None, "{change}");
            // Toujours pose sur le sol, a la meme distance de la fin.
            assert_eq!(flag(&level), IVec2::new(level.width() - 8, 2), "{change}");
            assert!((SHORTEST..=LONGEST).contains(&level.width()));
        }
        // Un depart au bout n'est pas perdu.
        level.paint(IVec2::new(700, 2), 'P').unwrap();
        level.resize(-500).unwrap();
        assert_eq!(level.count(&['P', 'F']), 2);
    }

    /// Couper ou allonger un niveau du jeu le laisse toujours lisible.
    #[test]
    fn any_level_can_be_resized() {
        let levels = Levels::load();
        for (number, name) in levels.all() {
            for change in [-300, -60, -10, 10, 90] {
                let mut level = levels.get(number).unwrap().clone();
                let before = level.count(&['P', 'F']);
                if level.resize(change).is_ok() {
                    assert_eq!(level.count(&['P', 'F']), before, "{name} {change}");
                    level
                        .check()
                        .unwrap_or_else(|error| panic!("{name} {change} : {error}"));
                } else {
                    let same = level.cells().eq(levels.get(number).unwrap().cells());
                    assert!(same, "{name} {change}");
                }
                Level::new(&again(&level));
            }
        }
    }

    #[test]
    fn regions_stop_at_other_symbols() {
        let mut level = LevelFile::blank("Essai".into());
        let at = IVec2::new;
        assert!(level.region(at(50, 8)).is_err());
        for (x, y) in (20..=24).flat_map(|x| (5..=8).map(move |y| (x, y))) {
            if matches!(x, 20 | 24) || matches!(y, 5 | 8) {
                level.paint(at(x, y), 'B').unwrap();
            }
        }
        let inside = level.region(at(22, 6)).unwrap();
        assert_eq!(inside.len(), 6);
        // Le sol entier, sous-sol compris.
        let ground = level.region(at(50, 0)).unwrap();
        assert_eq!(ground.len(), level.width() as usize * (2 + DEPTH as usize));
        for cell in ground {
            level.paint(cell, 'I').unwrap();
        }
        assert_eq!(level.count(&['#']), 0);
        assert_eq!(again(&level).under, level.under);
    }

    /// Le haut des tours se modifie aussi.
    #[test]
    fn towers_can_be_painted() {
        let levels = Levels::load();
        let mut level = levels.get(3).unwrap().clone();
        let cell = level
            .cells()
            .find(|&(cell, c)| cell.y > HEIGHT as i32 && c == '.')
            .unwrap()
            .0;
        assert_eq!(level.paint(cell, 'o'), Ok(true));
        assert_eq!(level.at(cell), 'o');
    }

    #[test]
    fn files_are_sorted_and_bad_ones_are_skipped() {
        let folder = std::env::temp_dir().join(format!("kitsu_levels_{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        for number in [10, 2, 1] {
            let text = serde_json::to_string(&LevelFile::blank(number.to_string())).unwrap();
            fs::write(folder.join(file_name(number)), text).unwrap();
        }
        fs::write(folder.join(file_name(3)), "{").unwrap();
        let (entries, broken) = load_from(&folder);
        let free = free_number(&folder);
        // Avec une copie de la fois d'avant, le niveau abime revient.
        let text = serde_json::to_string(&LevelFile::blank("3".into())).unwrap();
        fs::write(folder.join("level_3.bak"), text).unwrap();
        fs::write(folder.join("level_3.bad.json"), "{").unwrap();
        let (saved, lost) = load_from(&folder);
        assert_eq!((saved.len(), lost, saved[2].level.name()), (4, 0, "3"));
        fs::remove_dir_all(&folder).unwrap();
        let names: Vec<_> = entries.iter().map(|entry| entry.level.name()).collect();
        assert_eq!((names, broken, free), (vec!["1", "2", "10"], 1, 4));
    }

    /// On peut gribouiller n'importe quoi sans planter l'affichage.
    #[test]
    fn scribbles_never_crash() {
        let symbols = crate::editor::symbols();
        let mut seed = 7u32;
        let mut random = |below: usize| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as usize % below
        };
        for original in [1, 5, 14, 15] {
            let mut level = Levels::load().get(original).unwrap().clone();
            for round in 0..40 {
                for _ in 0..150 {
                    let x = random(level.width() as usize) as i32;
                    let y = random(HEIGHT + DEPTH as usize + 12) as i32 - DEPTH;
                    let symbol = symbols[random(symbols.len())];
                    let _ = level.paint(IVec2::new(x, y), symbol);
                }
                assert_eq!(level.count(&['P', 'F']), 2);
                let built = Level::new(&level);
                assert_eq!(built.width, level.width(), "{round}");
                level.problem();
            }
            again(&level);
        }
    }
}
