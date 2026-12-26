//! Les grandes pieces d'un niveau, que l'editeur pose d'un clic : l'arene d'un
//! boss, une tour, la zone sombre.

use bevy::prelude::*;

use crate::{
    boss::Kind,
    clip::Area,
    lang::tr,
    level::{DOORS, HEIGHT, LevelFile, Tower},
};

/// Leurs outils. Ces symboles ne sont jamais ecrits dans un niveau.
pub const SCARAB: char = '\u{E000}';
pub const QUEEN: char = '\u{E001}';
pub const JELLY: char = '\u{E002}';
pub const KURO: char = '\u{E003}';
pub const CAPTAIN: char = '\u{E004}';
pub const TOWER: char = '\u{E005}';
/// Enleve une tour.
pub const RAZE: char = '\u{E006}';

/// Se pose-t-il d'un seul clic ?
pub fn is_area(tool: char) -> bool {
    (SCARAB..=RAZE).contains(&tool)
}

pub fn boss(tool: char) -> Option<Kind> {
    Some(match tool {
        SCARAB => Kind::Scarab,
        QUEEN => Kind::Queen,
        JELLY => Kind::Jelly,
        KURO => Kind::Kuro,
        CAPTAIN => Kind::Captain,
        _ => return None,
    })
}

type Outcome = Result<bool, &'static str>;

/// D'une grille a l'autre, comme dans les niveaux du jeu.
const ARENA: i32 = 26;
/// La place du boss, depuis la premiere grille.
const LAIR: i32 = 19;
/// Un peu plus large que l'ecran.
const TOWER_WIDTH: i32 = 29;
/// Ce qu'un clic ajoute a sa hauteur, et la limite.
const FLOOR: usize = 15;
const TALLEST: usize = 60;

/// La partie du niveau qui commence a la zone sombre.
pub struct Tail {
    tiles: Vec<String>,
    under: Vec<String>,
    towers: Vec<Tower>,
}

impl LevelFile {
    /// Ce qu'occuperait cette piece, posee ici.
    pub fn footprint(&self, tool: char, cell: IVec2) -> Option<Area> {
        let end = self.outdoors();
        if !(0..end).contains(&cell.x) {
            return None;
        }
        let centered = |width: i32| (cell.x - width / 2).clamp(0, (end - width).max(0));
        if boss(tool).is_some() {
            // Une colonne libre de chaque cote.
            let left = (cell.x - ARENA / 2).clamp(1, (end - ARENA - 1).max(1));
            let mut floor = cell.y.clamp(1, HEIGHT as i32 - 1);
            while floor > 1 && !"#BTI?<>".contains(self.at(IVec2::new(cell.x, floor - 1))) {
                floor -= 1;
            }
            // Il faut de la hauteur pour se battre.
            let min = IVec2::new(left, floor.min(6));
            let max = IVec2::new(left + ARENA - 1, HEIGHT as i32 - 1);
            return (max.x < end - 1).then_some(Area { min, max });
        }
        let old = self.towers.iter().map(Tower::area);
        let old = old
            .into_iter()
            .find(|area| (area.min.x..=area.max.x).contains(&cell.x));
        match tool {
            RAZE => old,
            TOWER => {
                let mut area = old.unwrap_or_else(|| {
                    let min = IVec2::new(centered(TOWER_WIDTH), HEIGHT as i32);
                    let max = min + IVec2::new(TOWER_WIDTH - 1, -1);
                    Area { min, max }
                });
                area.max.y += FLOOR as i32;
                (area.max.x < end).then_some(area)
            }
            _ => None,
        }
    }

    pub fn dark_length(&self) -> Option<usize> {
        self.dark.map(|dark| self.width() as usize - dark)
    }

    /// La premiere colonne de la zone sombre, ou la fin du niveau.
    fn outdoors(&self) -> i32 {
        self.dark.map_or(self.width(), |dark| dark as i32)
    }

    pub fn place_area(&mut self, tool: char, cell: IVec2) -> Outcome {
        let Some(area) = self.footprint(tool, cell) else {
            return match tool {
                RAZE => Err(tr("Il n'y a pas de tour ici", "There is no tower here")),
                _ => Err(tr("Pas assez de place ici", "Not enough room here")),
            };
        };
        match (tool, boss(tool)) {
            (_, Some(kind)) => self.place_boss(kind, area),
            (RAZE, _) => self.raze(area),
            _ => self.raise(area),
        }
    }

    fn find(&self, symbol: char) -> Option<IVec2> {
        let mut cells = self.cells();
        cells.find(|(_, c)| *c == symbol).map(|(cell, _)| cell)
    }

    fn place_boss(&mut self, kind: Kind, area: Area) -> Outcome {
        if self.water {
            return Err(no_boss_in_water());
        }
        let columns = |other: Area| other.min.x <= area.max.x && area.min.x <= other.max.x;
        if self.towers.iter().any(|tower| columns(tower.area())) {
            return Err(tr(
                "Pas de boss sous une tour",
                "A boss can't be under a tower",
            ));
        }
        let kept = |cell| "PFAaDd".contains(self.at(cell));
        // Son sol, une ligne plus bas, compte aussi.
        let ground = Area {
            min: area.min - IVec2::Y,
            ..area
        };
        if ground.cells().any(kept) {
            return Err(tr(
                "Le départ, le drapeau ou un portail est dans l'arène",
                "The start, the flag or a portal is in the arena",
            ));
        }
        self.remove_boss();
        for cell in area.cells() {
            let gate = match cell.x {
                x if x == area.min.x => '(',
                x if x == area.max.x => ')',
                _ => '.',
            };
            self.write(cell, gate);
        }
        // Un sol plat, sans trou.
        for x in area.min.x..=area.max.x {
            self.write(IVec2::new(x, area.min.y - 1), '#');
        }
        self.write(area.min + IVec2::X * LAIR, 'Z');
        self.boss = Some(kind);
        self.fill_under();
        Ok(true)
    }

    /// Lui et ses grilles. L'arene reste.
    pub fn remove_boss(&mut self) {
        let parts: Vec<_> = self.cells().filter(|(_, c)| "()Z".contains(*c)).collect();
        for (cell, _) in parts {
            self.write(cell, '.');
        }
        self.boss = None;
    }

    /// Batit une tour, ou l'agrandit.
    fn raise(&mut self, area: Area) -> Outcome {
        let x = area.min.x as usize;
        if let Some(tower) = self.towers.iter_mut().find(|tower| tower.x == x) {
            if tower.tiles.len() + FLOOR > TALLEST {
                return Err(tr("Elle est déjà très haute", "It is already very tall"));
            }
            // Ses murs continuent.
            let wall = |c| if c == '#' { '#' } else { '.' };
            let line: String = tower.tiles[0].chars().map(wall).collect();
            // Un toit plein la fermerait.
            let line = if line.contains('.') { line } else { shaft() };
            if line.len() != tower.tiles[0].len() {
                return Err(tr("Son toit est fermé", "Its roof is closed"));
            }
            tower.tiles.splice(0..0, vec![line; FLOOR]);
            return Ok(true);
        }
        let columns = |other: Area| other.min.x <= area.max.x && area.min.x <= other.max.x;
        if self.towers.iter().any(|tower| columns(tower.area())) {
            return Err(tr(
                "Trop près d'une autre tour",
                "Too close to another tower",
            ));
        }
        if self
            .cells()
            .any(|(cell, c)| "()".contains(c) && columns(Area::new(cell, cell)))
        {
            return Err(tr(
                "Pas de tour au-dessus d'un boss",
                "A tower can't be above a boss",
            ));
        }
        self.towers.push(Tower {
            x,
            tiles: vec![shaft(); FLOOR],
        });
        self.towers.sort_by_key(|tower| tower.x);
        Ok(true)
    }

    fn raze(&mut self, area: Area) -> Outcome {
        if area.cells().any(|cell| "PF".contains(self.at(cell))) {
            return Err(tr(
                "Le départ ou le drapeau est dans cette tour",
                "The start or the flag is in this tower",
            ));
        }
        self.towers.retain(|tower| tower.x as i32 != area.min.x);
        Ok(true)
    }

    /// Ajoute une grotte sans lumiere apres la fin, avec ses deux portes.
    pub fn add_dark(&mut self, length: usize) -> Outcome {
        if self.dark.is_some() {
            return Err(tr(
                "Enlève d'abord l'autre zone sombre",
                "Remove the other dark area first",
            ));
        }
        if self.count(&['A', 'a', 'D', 'd']) > 0 {
            return Err(tr(
                "Efface d'abord les portails : cette zone a ses deux portes",
                "Erase the portals first: this area has its own two doors",
            ));
        }
        let room = |y: usize| -> String {
            let symbol = |x: usize| match (x, y) {
                (x, _) if x < 2 || x >= length - 2 => '#',
                (_, y) if !(2..9).contains(&y) => '#',
                (4, 2) => 'a',
                (x, 2) if x == length - 5 => 'D',
                // Quelques lumieres.
                (x, 2) if x % 12 == 9 && x < length - 7 => '!',
                _ => '.',
            };
            (0..length).map(symbol).collect()
        };
        self.dark = Some(self.width() as usize);
        for (row, line) in self.tiles.iter_mut().enumerate() {
            line.push_str(&room(HEIGHT - 1 - row));
        }
        for line in &mut self.under {
            line.push_str(&"#".repeat(length));
        }
        self.fill_under();
        self.place_doors();
        Ok(true)
    }

    /// Les symboles des portails ouverts avec celui-ci : son autre bout, ou les
    /// quatre portes de la zone sombre.
    pub fn linked(&self, portal: char) -> &'static str {
        match portal {
            'A' | 'a' | 'D' | 'd' if self.dark.is_some() => "AaDd",
            'A' | 'a' => "Aa",
            'D' | 'd' => "Dd",
            '[' | ']' => "[]",
            '{' | '}' => "{}",
            _ => "",
        }
    }

    /// Sans ses quatre portes, la zone sombre est fermee : on pourrait y rester
    /// coince.
    pub fn doors_work(&self) -> bool {
        self.count(&['A', 'a', 'D', 'd']) == 4
    }

    /// Pose celles qui manquent a la zone sombre.
    pub fn place_doors(&mut self) {
        let Some(dark) = self.dark.map(|dark| dark as i32) else {
            return;
        };
        for (symbol, x) in [('a', dark + 4), ('D', self.width() - 5)] {
            let place = self.landing(IVec2::new(x, 2));
            if self.find(symbol).is_none() && place.x > dark {
                self.write(place, symbol);
            }
        }
        // Dehors, elles sont un peu avant le drapeau, ou avant le boss.
        let ends = [self.find('F'), self.find('(')];
        let end = ends.into_iter().flatten().map(|cell| cell.x).min();
        let mut x = end.map_or(20, |x| x - 5);
        for symbol in ['d', 'A'] {
            if self.find(symbol).is_some() {
                continue;
            }
            let standing = |x: &i32| {
                let place = self.landing(IVec2::new(*x, 2));
                self.at(place) == '.' && self.at(place - IVec2::Y) == '#'
            };
            x = (1..=x).rev().find(standing).unwrap_or(x.max(1));
            let place = self.landing(IVec2::new(x, 2));
            if place.x < dark {
                self.write(place, symbol);
            }
            x -= 4;
        }
    }

    pub fn remove_dark(&mut self) -> Outcome {
        let Some(dark) = self.dark else {
            return Ok(false);
        };
        let inside = |symbol| self.find(symbol).is_some_and(|cell| cell.x >= dark as i32);
        if inside('P') || inside('F') {
            return Err(tr(
                "Le départ ou le drapeau est dans cette zone",
                "The start or the flag is in this area",
            ));
        }
        self.split_dark();
        // Avec les portes dont l'autre bout etait dans le noir.
        let mut gone = String::from("AaDd");
        for (one, other) in DOORS {
            if self.count(&[one, other]) == 1 {
                gone.extend([one, other]);
            }
        }
        let doors: Vec<_> = self.cells().filter(|(_, c)| gone.contains(*c)).collect();
        for (cell, _) in doors {
            self.write(cell, '.');
        }
        self.fill_under();
        Ok(true)
    }

    /// Detache la zone sombre.
    pub fn split_dark(&mut self) -> Option<Tail> {
        let dark = self.dark.take()?;
        let cut = |lines: &mut Vec<String>| -> Vec<String> {
            lines.iter_mut().map(|line| line.split_off(dark)).collect()
        };
        let tiles = cut(&mut self.tiles);
        let under = cut(&mut self.under);
        let (mut towers, near): (Vec<_>, Vec<_>) =
            self.towers.drain(..).partition(|tower| tower.x >= dark);
        self.towers = near;
        for tower in &mut towers {
            tower.x -= dark;
        }
        Some(Tail {
            tiles,
            under,
            towers,
        })
    }

    pub fn join_dark(&mut self, tail: Tail) {
        let dark = self.width() as usize;
        let lines = self.tiles.iter_mut().chain(&mut self.under);
        for (line, more) in lines.zip(tail.tiles.iter().chain(&tail.under)) {
            line.push_str(more);
        }
        for mut tower in tail.towers {
            tower.x += dark;
            self.towers.push(tower);
        }
        self.dark = Some(dark);
        self.fill_under();
    }

    /// Ce qui ne va pas dans ces pieces.
    pub fn area_problem(&self) -> Option<&'static str> {
        let x = |symbol| self.find(symbol).map(|cell| cell.x);
        for (entrance, exit) in [('A', 'a'), ('D', 'd')] {
            let pair = (x(entrance).is_some(), x(exit).is_some());
            if self.dark.is_some() {
                break; // une porte manque : la zone est juste fermee
            }
            match pair {
                (true, false) => {
                    return Some(tr("Un portail n'a pas de sortie", "A portal has no exit"));
                }
                (false, true) => {
                    return Some(tr(
                        "Un portail n'a pas d'entrée",
                        "A portal has no entrance",
                    ));
                }
                _ => {}
            }
        }
        if DOORS.iter().any(|&(a, b)| x(a).is_some() != x(b).is_some()) {
            return Some(tr(
                "Il manque l'autre bout d'une porte (onglet Zones)",
                "A door is missing its other end (Areas tab)",
            ));
        }
        if let (Some(left), Some(right)) = (x('('), x(')')) {
            if self.water {
                return Some(no_boss_in_water());
            }
            if x('P').is_some_and(|start| start >= left) {
                return Some(tr(
                    "Le départ doit être avant le boss",
                    "The start must be before the boss",
                ));
            }
            if x('F').is_some_and(|flag| flag <= right) {
                return Some(tr(
                    "Le drapeau doit être après le boss",
                    "The flag must be after the boss",
                ));
            }
        }
        (self.scroll.is_some() && !self.towers.is_empty()).then(|| {
            tr(
                "Pas de tour quand l'écran avance tout seul",
                "No towers when the screen moves by itself",
            )
        })
    }
}

fn no_boss_in_water() -> &'static str {
    tr("Pas de boss sous l'eau", "No boss underwater")
}

/// Deux murs, et la place de grimper.
fn shaft() -> String {
    format!("##{}##", ".".repeat(TOWER_WIDTH as usize - 4))
}

impl Tower {
    pub fn area(&self) -> Area {
        let min = IVec2::new(self.x as i32, HEIGHT as i32);
        let size = IVec2::new(self.tiles[0].len() as i32, self.tiles.len() as i32);
        Area {
            min,
            max: min + size - 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{Level, Levels};

    fn blank() -> LevelFile {
        LevelFile::blank("Essai".into())
    }

    /// Sur un sol plein de trous, le boss a quand meme son arene.
    #[test]
    fn a_boss_brings_its_arena() {
        for tool in [SCARAB, QUEEN, JELLY, KURO, CAPTAIN] {
            let mut level = blank();
            level.resize(80).unwrap();
            for x in 45..52 {
                level.paint(IVec2::new(x, 1), '.').unwrap();
                level.paint(IVec2::new(x, 0), '.').unwrap();
            }
            let middle = IVec2::new(55, 7);
            assert_eq!(level.paint(middle, tool), Ok(true));
            assert_eq!(level.problem(), None);
            let boss = Level::new(&level).boss.unwrap();
            assert_eq!(boss.width(), (ARENA - 2) as f32 * crate::physics::TILE);
            // Ailleurs : l'ancien s'en va.
            assert_eq!(level.paint(IVec2::new(120, 7), tool), Ok(true));
            assert_eq!(level.count(&['Z']), 1);
            assert_eq!(level.problem(), None);
            // On l'efface par n'importe quelle partie.
            let gate = level.find('(').unwrap();
            assert!(level.paint(gate, 'o').is_err());
            level.paint(gate, '.').unwrap();
            assert_eq!(level.count(&['Z', '(', ')']), 0);
            assert_eq!(level.problem(), None);
        }
    }

    #[test]
    fn a_boss_keeps_away_from_the_rest() {
        let mut level = blank();
        assert!(level.paint(IVec2::new(4, 5), KURO).is_err());
        assert!(level.paint(IVec2::new(115, 5), KURO).is_err());
        level.paint(IVec2::new(50, 5), KURO).unwrap();
        assert!(level.paint(IVec2::new(50, 5), TOWER).is_err());
        // Le drapeau avant le boss : on passerait a cote.
        level.paint(IVec2::new(20, 2), 'F').unwrap();
        assert!(level.problem().is_some());
        level.paint(IVec2::new(100, 2), 'F').unwrap();
        level.set_theme(crate::level::Theme::Ocean);
        assert!(level.problem().is_some());
        assert!(level.paint(IVec2::new(50, 5), KURO).is_err());
    }

    #[test]
    fn towers_grow_and_go_away() {
        let mut level = blank();
        let at = IVec2::new(60, 5);
        for floors in 1..=4 {
            level.paint(at, TOWER).unwrap();
            assert_eq!(level.towers[0].tiles.len(), floors * FLOOR);
            assert_eq!(level.problem(), None);
        }
        assert!(level.paint(at, TOWER).is_err());
        assert!(level.paint(IVec2::new(35, 5), TOWER).is_err());
        assert!(level.paint(at, SCARAB).is_err());
        // Celle de droite, puis celle de gauche : elles restent triees.
        level.paint(IVec2::new(100, 5), TOWER).unwrap();
        level.paint(IVec2::new(20, 5), TOWER).unwrap();
        assert_eq!(level.problem(), None);
        level.scroll = Some(85.0);
        assert!(level.problem().is_some());
        level.scroll = None;
        // La grille du haut se dessine aussi.
        level.paint(IVec2::new(60, 40), 'o').unwrap();
        assert_eq!(level.at(IVec2::new(60, 40)), 'o');
        level.paint(IVec2::new(60, 30), RAZE).unwrap();
        assert_eq!(level.towers.len(), 2);
        assert!(level.paint(at, RAZE).is_err());
    }

    #[test]
    fn the_dark_area_has_its_doors() {
        let mut level = blank();
        let before: Vec<_> = level.cells().collect();
        level.add_dark(40).unwrap();
        assert_eq!(level.problem(), None);
        let built = Level::new(&level);
        assert!(built.has_doors() && built.portals.len() == 2);
        for (entrance, exit) in &built.portals {
            assert_ne!(built.is_dark(entrance.x), built.is_dark(exit.x));
        }
        // Une autre longueur : la zone suit.
        level.resize(50).unwrap();
        level.resize(-60).unwrap();
        assert_eq!((level.width(), level.dark), (150, Some(110)));
        assert_eq!(level.problem(), None);
        level.resize(10).unwrap();
        // Son mur, et ses portes du bon cote.
        assert!(level.paint(IVec2::new(120, 6), '.').is_err());
        for symbol in ['a', 'D'] {
            assert!(level.paint(IVec2::new(50, 5), symbol).is_err());
        }
        for symbol in ['A', 'd', 'F', 'P'] {
            assert!(level.paint(IVec2::new(140, 5), symbol).is_err());
        }
        // Sans une porte, la zone est fermee, mais on peut jouer.
        level.paint(level.find('A').unwrap(), '.').unwrap();
        assert_eq!(level.count(&['A', 'a', 'D', 'd']), 0);
        assert_eq!(level.problem(), None);
        assert!(Level::new(&level).portals.is_empty());
        // En reposer une ramene les autres.
        level.paint(IVec2::new(50, 2), 'd').unwrap();
        assert!(level.doors_work());
        assert_eq!(level.find('d'), Some(IVec2::new(50, 2)));
        assert_eq!(level.problem(), None);
        level.remove_dark().unwrap();
        assert!(level.cells().eq(before));
    }

    /// Chaque partie tire un vrai bonus pour chaque bloc mystere.
    #[test]
    fn mystery_blocks_are_filled() {
        let mut level = blank();
        for x in 20..30 {
            level.paint(IVec2::new(x, 5), '=').unwrap();
        }
        let mut built = Level::new(&level);
        assert!(built.gifts.is_empty());
        built.draw_mysteries();
        assert_eq!(built.gifts.len(), 10);
        assert_eq!(built.solid(IVec2::new(20, 5)), '?');
    }

    /// Une porte se pose dans n'importe quel niveau, et s'ouvre des deux cotes.
    #[test]
    fn doors_can_be_placed_anywhere() {
        let at = IVec2::new;
        for dark in [false, true] {
            let mut level = LevelFile::blank("Essai".into());
            if dark {
                level.add_dark(40).unwrap();
            }
            for (one, other) in DOORS {
                level.paint(at(20, 2), one).unwrap();
                assert!(level.problem().is_some());
                level.paint(at(60, 2), other).unwrap();
                assert_eq!(level.problem(), None);
                let built = Level::new(&level);
                let (a, b) = built.doors[0];
                assert_eq!(built.door_at(a), Some(b));
                assert_eq!(built.door_at(b), Some(a));
                assert_eq!(built.portals.len(), if dark { 2 } else { 0 });
                // Effacer un bout enleve l'autre, et rien d'autre.
                level.paint(at(60, 2), '.').unwrap();
                assert_eq!(level.count(&[one, other]), 0);
                assert_eq!(level.problem(), None);
                assert_eq!(level.doors_work(), dark);
            }
            if dark {
                // Vers le noir aussi ; elle part avec lui.
                level.paint(at(20, 2), '[').unwrap();
                level.paint(at(130, 2), ']').unwrap();
                assert_eq!(level.problem(), None);
                level.remove_dark().unwrap();
                assert_eq!(level.count(&['[', ']']), 0);
                assert_eq!(level.problem(), None);
            }
        }
    }

    /// Dans une copie du bateau ou du bois hante, on efface la porte qu'on veut.
    #[test]
    fn doors_of_the_game_can_be_erased() {
        let levels = Levels::load();
        for number in [6, 15] {
            for door in ['A', 'a', 'D', 'd'] {
                let mut level = levels.get(number).unwrap().clone();
                let place = level.find(door).unwrap();
                // Un fichier d'avant, ou une seule porte manque.
                level.write(place, '.');
                assert_eq!(level.problem(), None, "{number} {door}");
                assert!(Level::new(&level).portals.is_empty());
                level.write(place, door);
                level.paint(place, 'o').unwrap();
                assert_eq!(level.problem(), None, "{number} {door}");
                level.paint(place, door).unwrap();
                assert!(level.doors_work(), "{number} {door}");
                assert_eq!(level.problem(), None, "{number} {door}");
                assert_eq!(Level::new(&level).portals.len(), 2);
            }
        }
        // Dans la dimension neon, un portail part avec sa sortie.
        let mut level = levels.get(12).unwrap().clone();
        level.paint(level.find('a').unwrap(), '.').unwrap();
        assert_eq!(level.count(&['A', 'a', 'D', 'd']), 2);
        assert_eq!(level.problem(), None);
    }

    /// Tout melanger ne casse jamais un niveau : au pire, il dit pourquoi on ne
    /// peut pas y jouer.
    #[test]
    fn mixing_everything_is_safe() {
        let symbols = crate::editor::symbols();
        let mut seed = 11u32;
        let mut random = |below: usize| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as usize % below
        };
        for original in [1, 5, 6, 7, 12, 15] {
            let mut level = Levels::load().get(original).unwrap().clone();
            for _ in 0..60 {
                let _ = match random(8) {
                    0 => level.resize([-90, -10, 10, 50][random(4)]),
                    1 => level.add_dark(40),
                    2 => level.remove_dark(),
                    _ => {
                        let tool = char::from_u32(SCARAB as u32 + random(7) as u32).unwrap();
                        let x = random(level.width() as usize) as i32;
                        level.paint(IVec2::new(x, 5), tool)
                    }
                };
                for _ in 0..40 {
                    let x = random(level.width() as usize) as i32;
                    let y = random(50) as i32 - 8;
                    let _ = level.paint(IVec2::new(x, y), symbols[random(symbols.len())]);
                }
                let text = serde_json::to_string(&level).unwrap();
                let level = LevelFile::read(&text).unwrap();
                assert_eq!(level.count(&['P', 'F']), 2);
                assert_eq!(level.count(&['Z']), usize::from(level.has_boss()));
                Level::new(&level);
                level.problem();
            }
        }
    }
}
