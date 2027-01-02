//! Les niveaux : lecture des fichiers JSON et construction.

use std::{fs, path::PathBuf, time::Instant};

use bevy::{
    asset::io::file::FileAssetReader,
    platform::collections::{HashMap, HashSet},
    prelude::*,
    sprite::Anchor,
};
use serde::{Deserialize, Serialize};

use crate::{
    art::{
        Animated, Art, FLAG_FRAMES, FLAG_SIZE, LOOP, SAW_FRAMES, SAW_SIZE, Sheet, Swaying, block,
        drifter, gadget, ground, light, liquid, platform, rigging, spike, trap, tuft,
    },
    boss::{self, BOSS_GEMS, Boss, BossArt, spawn_boss},
    boxes::{self, BOX, Crate, spawn_boxes},
    butterfly::spawn_butterflies,
    chain::spawn_chains,
    chatter::spawn_snail,
    checkpoint,
    climber::{self, CLIMBER, spawn_climbers},
    coral::{coral_at, is_wet, spawn_corals},
    critter::spawn_critters,
    current::{self, Currents, spawn_currents},
    dark::{door_sprite, glint, spawn_door, spawn_light},
    den::spawn_den,
    diagnostic::Loading,
    difficulty::Difficulty,
    enemy::{self, Enemy, spawn_enemy},
    finish::{FLAG_TOP, Flag, POLE, POLE_SIZE},
    flower::{Flowers, spawn_flowers},
    game::Game,
    geyser::{self, Geyser, spawn_geysers},
    ghost::{Ghost, spawn_ghosts},
    gleam::{self, Gleam},
    grass::Supple,
    hazard::{
        CLOUD, CLOUD_FACE, CloudPuff, FISH_REACH, GUN, Gun, Hazard, INTACT, Kind, LaserPart,
        PRESS_FRAMES, Platform, PlatformTile, Rod, SHOT_REACH, Trap, WHALE, Whale, blink_part,
        cloud_image, platform_part, press_first, press_sprite,
    },
    hero,
    icicle::{self, Icicle, spawn_icicles},
    item::{GEM_VALUE, Item, is_lucky, medal_shift, spawn_item},
    lang::tr,
    medal::{Medals, PER_LEVEL},
    mine::{self, Mine, spawn_mines},
    note::{self, NOTE, score},
    physics::{TILE, overlaps},
    pipe,
    plant::{self, Plant, Species, spawn_plants},
    player::{BELT_SPEED, PLAYER_SIZE, spawn_player},
    poster::spawn_poster,
    puddle::spawn_puddles,
    pulley::{self, PULLEY, Pulley, spawn_pulleys},
    rope::{Rope, spawn_ropes},
    scrap::{self, CHUTE, GRINDER},
    scroll::Scroll,
    switch::{self, PLATE, SUMMONED, spawn_plates},
    tide::{self, TIDE, Tide},
    times::LevelTime,
    tnt::Fuse,
    tops::{crown, platform_top, top_of},
    veil::{self, VEIL, spawn_veils},
    water::{spawn_lava, spawn_water},
    weather::spawn_weather,
    wreck::{self, spawn_wreck},
};

/// Hauteur d'un ecran et de tous les niveaux, sans leurs tours, en tuiles : la
/// camera et le decor en dependent.
pub const HEIGHT: usize = 15;
/// Le ciel libre au-dessus d'un niveau : de quoi sauter sur ce qui est tout en
/// haut sans se cogner, et la camera y monte.
pub const SKY: i32 = 5;
/// Le sous-sol, en lignes : des trous profonds, et des salles secretes.
pub const DEPTH: i32 = 8;
/// Plus bas, le heros est perdu.
pub const BOTTOM: f32 = -(DEPTH as f32 + 1.0) * TILE;

/// La surface de la mer.
pub const SEA_LEVEL: f32 = 1.75 * TILE;

/// L'ambiance d'un niveau : son decor et ses tuiles.
#[derive(Component, Serialize, Deserialize, Default, Clone, Copy, PartialEq, Debug, Eq, Hash)]
#[serde(rename_all = "lowercase")]
// L'ordre est aussi celui des lignes de foes.png.
pub enum Theme {
    #[default]
    Meadow,
    Cave,
    Desert,
    Ice,
    Haunted,
    Clouds,
    Factory,
    Space,
    Candy,
    Ocean,
    Neon,
    Castle,
    Island,
    Pirate,
}

impl Theme {
    /// Les dimensions de generate_worlds.py : meme ordre que generate_grounds.py,
    /// et le nom de leurs images de decor.
    pub const DIMENSIONS: [(Self, &str); 12] = [
        (Self::Desert, "desert"),
        (Self::Ice, "ice"),
        (Self::Haunted, "haunted"),
        (Self::Clouds, "clouds"),
        (Self::Factory, "factory"),
        (Self::Space, "space"),
        (Self::Candy, "candy"),
        (Self::Ocean, "ocean"),
        (Self::Neon, "neon"),
        (Self::Castle, "castle"),
        (Self::Island, "island"),
        (Self::Pirate, "pirate"),
    ];

    /// Ses portes sont en metal, et coulissent.
    pub fn has_airlocks(self) -> bool {
        matches!(self, Self::Factory | Self::Space | Self::Neon)
    }

    /// La mer remplit les trous.
    pub fn has_sea(self) -> bool {
        matches!(self, Self::Island | Self::Pirate)
    }

    /// Sa ligne dans pipes.png, plant.png et tufts.png ; quatre dans grounds.png.
    pub fn row(self) -> usize {
        let mut themes = Self::DIMENSIONS.iter();
        match self {
            Self::Meadow => 0,
            Self::Cave => 1,
            _ => 2 + themes.position(|(theme, _)| *theme == self).unwrap_or(0),
        }
    }
}

/// Les symboles des cases solides.
pub const SOLID: &str = "#B?TIS<>()Qq34567890&:=_' \u{1}";
/// Les deux bouts de chaque porte.
pub const DOORS: [(char, char); 2] = [('[', ']'), ('{', '}')];
/// On ouvre une porte d'assez loin pour ne pas devoir s'arreter pile devant.
const DOOR_REACH: Vec2 = Vec2::new(30.0, 40.0);
/// Les limites d'un niveau : au-dela, le fichier est louche.
const WIDEST: usize = 1200;
const HIGHEST: usize = 100;
/// Les pentes a 45 degres : montent vers la droite, vers la gauche.
pub const SLOPES: &str = "/|";
/// Tous les autres, sauf le vide.
const OTHERS: &str = "gkpuPFEHRNKVoLf^vXCMGJlmw~12AaDd$hsWb*cZYO!%ixyzerntUj/|[]{}+@;,-`\"\\\t\u{2}\u{3}\u{4}\u{5}\u{6}\u{7}\u{8}\u{e}\u{f}\u{10}\u{11}\u{12}\u{13}\u{14}\u{15}\u{16}\u{17}\u{18}\u{19}\u{1a}\u{1b}";

/// Un fichier assets/levels/N.json. Symboles de `tiles` :
///
/// Blocs : # sol, B brique, ? bloc a piece, T tuyau, I glace, S ressort,
/// < > tapis roulants, Q et q canons qui tirent vers la gauche et la droite
/// (des blocs de glace dans le theme ice),
/// × rouleaux d'un broyeur, et ø goulotte : sa ferraille suit le tapis du dessous
/// (voir scrap.rs), _ acier que rien ne casse,
/// ' TNT : une attaque vers le bas la fait sauter (voir tnt.rs),
/// ♪ bloc de note : il s'enfonce un peu et joue une note (voir note.rs)
///
/// Pentes, posees sur du sol : / monte vers la droite, | descend vers la droite
///
/// Plateformes : m horizontale, w verticale, ~ sable fragile,
/// % nuage ou l'on s'enfonce,
/// 1 et 2 clignotent en alternance,
/// ± plateforme a poulie : elles vont par deux (voir pulley.rs)
/// ¤ caisse a porter : elle pese sur les poulies (voir boxes.rs)
///
/// ; corde ou se balancer, longue de cinq cases : le bout de la vergue d'ou
/// elle pend. Son mat se pose tout seul sur le sol le plus proche (voir rope.rs)
///
/// ¥ plante ou grimper : une colonne de cases en fait une seule (voir climber.rs)
///
/// µ dalle : elle fait apparaitre les plateformes ¬ les plus proches (voir switch.rs)
///
/// ← → ↑ ↓ courant : il emporte le heros, dans l'eau (voir current.rs)
///
/// ¦ faux mur : on dirait du sol, mais on passe a travers (voir veil.rs)
///
/// Ennemis : E gelee, H herisson, R grenouille, N plante cracheuse,
/// K scarabee, V volant (abeille, chauve-souris... selon le theme), j rover,
/// - tortue, ` golem qui lance des pierres, ¢ blaireau qui lance des bombes,
/// £ taupe cachee sous terre, a poser sur le sol,
/// ¶ cameleon voleur, a poser contre un mur, ¡ castor qui pousse un tronc, a
/// poser en haut d'une pente, ® boule de neige geante, pareil ;
/// ¿ arbre geant qui poursuit le heros, sous un ciel degage ;
/// dans le noir : g chauve-souris pendue au plafond, k serpent, p cerf ;
/// dans l'eau : u requin, et , piranha qui bondit hors de la mer (a poser juste
/// sous la surface)
///
/// Pieges : L lave, f lave et boule de feu, ^ piques, v piques au
/// plafond, i stalactite qui tombe, X scie, C presse, M meteorites, G fantome, J meduse, l laser
///
/// ÷ lave qui monte : un en bas d'une salle fermee, et un autre au-dessus, la ou
/// elle s'arrete (voir tide.rs)
///
/// Plantes carnivores, au-dessus de la moitie gauche d'un tuyau : x croque,
/// y crache du feu, z jaillit d'un coup
///
/// e mine sous-marine, accrochee au fond ; @ oursin, pose sur le sol
///
/// Y geyser de sable, pose sur le sol : il lance le heros sans le blesser
///
/// O dos de baleine, large de trois cases : son jet lance aussi le heros
///
/// Bonus : o piece, $ gemme, U grosse piece (trois par niveau), h coeur, s etoile, W ailes, b bulle,
/// * flamme (une charge de dash), c point de passage,
/// œ oeuf du tanuki, la monture (voir tanuki.rs)
///
/// Pouvoirs : r feu de renard, n ronde de flammes, t eclair, + pleine lune (le loup)
///
/// Blocs surprise, pareils a "?" mais avec un bonus dedans : 3 etoile, 4 ailes,
/// 5 bulle, 6 feu de renard, 7 ronde de flammes, 8 eclair, 9 coeur, 0 flamme,
/// & gemme, : pleine lune, Œ oeuf du tanuki, = un bonus au hasard, different a chaque partie
///
/// Tuyaux secrets, au-dessus de la moitie gauche d'un tuyau : " une entree, et
/// \ sa sortie dans la salle ; la premiere va avec la premiere (voir pipe.rs)
///
/// Divers : P depart, F drapeau, A et D portails (sorties a et d), . vide,
/// [ et ] une porte et son autre bout, { et } une deuxieme : a ouvrir avec une
/// touche, dans les deux sens,
/// ! decor du theme (palmier, mat, champignon qui brille, ou lanterne dans la cale)
///
/// Boss : Z sa place, ( et ) les grilles a gauche et a droite de son arene.
/// Son nom est dans `boss`.
///
/// `under` : les 8 lignes du sous-sol, avec les memes symboles. On entre dans
/// ses salles en cassant des briques du sol. Sans lui, le sol est plein.
///
/// `towers` : des morceaux de niveau a poser au-dessus de `tiles`, a partir de
/// la colonne `x`, pour grimper. Ailleurs, le haut de l'ecran est ferme. Une
/// tour aussi large que le niveau (avant `dark`) en fait un niveau haut.
///
/// `dark` : a partir de cette colonne, apres le drapeau, un endroit sans
/// lumiere (voir dark.rs) : une foret, ou la cale du bateau. A et D sont alors
/// des portes, qui y menent et en ramenent.
///
/// `hidden` : a partir de cette colonne, apres le drapeau, un petit niveau cache
/// dans le meme monde. Seuls des tuyaux secrets y menent (voir pipe.rs).
///
/// `den` : a partir de cette colonne, tout au bout du niveau cache, une salle
/// derriere un mur qui a l'air plein (voir den.rs).
#[derive(Serialize, Deserialize, Clone)]
pub struct LevelFile {
    pub name: String,
    /// Une phrase affichee avant le niveau.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    hint: String,
    /// Les memes en anglais. Sans eux, le francais est affiche.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name_en: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    hint_en: String,
    /// Le nom d'un `Theme` en minuscules, "meadow" par defaut.
    #[serde(default)]
    pub theme: Theme,
    /// 1 = normale, 0.5 = on saute deux fois plus haut.
    #[serde(default = "normal_gravity")]
    gravity: f32,
    /// On nage au lieu de sauter.
    #[serde(default)]
    pub water: bool,
    /// L'ecran avance tout seul, a cette vitesse (voir scroll.rs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scroll: Option<f32>,
    /// Le boss qui garde la sortie.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boss: Option<boss::Kind>,
    #[serde(with = "score")]
    pub tiles: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty", with = "score")]
    pub under: Vec<String>,
    /// Le sous-sol n'est pas dans le fichier : il suit la derniere ligne.
    #[serde(skip)]
    pub plain_under: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub towers: Vec<Tower>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dark: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<Hidden>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub den: Option<usize>,
    /// Le fichier du niveau qui l'ouvre (voir workshop/unlock.rs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opened_by: Option<String>,
}

/// Un niveau cache dans un autre.
#[derive(Serialize, Deserialize, Clone)]
pub struct Hidden {
    /// Sa premiere colonne.
    pub x: usize,
    name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    name_en: String,
}

impl Hidden {
    pub fn new(x: usize, name: String) -> Self {
        Self {
            x,
            name,
            name_en: String::new(),
        }
    }

    pub fn name(&self) -> &str {
        translated(&self.name, &self.name_en)
    }

    fn holds(&self, x: f32) -> bool {
        x >= self.x as f32 * TILE
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Tower {
    pub x: usize,
    #[serde(with = "score")]
    pub tiles: Vec<String>,
}

impl Tower {
    fn columns(&self) -> std::ops::Range<usize> {
        self.x..self.x + self.tiles.first().map_or(0, String::len)
    }
}

fn translated<'a>(french: &'a str, english: &'a str) -> &'a str {
    if english.is_empty() {
        french
    } else {
        tr(french, english)
    }
}

fn normal_gravity() -> f32 {
    1.0
}

impl LevelFile {
    pub fn name(&self) -> &str {
        translated(&self.name, &self.name_en)
    }

    pub fn boss(&self) -> Option<boss::Kind> {
        self.boss
    }

    pub fn has_boss(&self) -> bool {
        self.boss.is_some()
    }

    pub fn hint(&self) -> &str {
        translated(&self.hint, &self.hint_en)
    }

    fn parse(text: &str) -> Result<Self, String> {
        let level = Self::read(text)?;
        level.check()?;
        Ok(level)
    }

    /// Un niveau peut-etre pas fini, mais que l'editeur sait afficher.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut level: Self = serde_json::from_str(text).map_err(|error| error.to_string())?;
        level.plain_under = level.under.is_empty();
        level.fill_under();
        level.check_shape()?;
        level.sort_ways();
        Ok(level)
    }

    /// Sous un trou, un trou ; sous le reste, du sol.
    pub fn fill_under(&mut self) {
        if self.plain_under {
            let fill = |c| if c == '.' { '.' } else { '#' };
            let last = self.tiles.last().map_or("", |line| line);
            self.under = vec![last.chars().map(fill).collect(); DEPTH as usize];
        }
    }

    /// Sans cela, on ne peut meme pas l'afficher.
    fn check_shape(&self) -> Result<(), String> {
        if self.tiles.len() != HEIGHT {
            return Err(format!("{} lignes au lieu de {HEIGHT}", self.tiles.len()));
        }
        if self.under.len() != DEPTH as usize {
            return Err(format!(
                "sous-sol : {} lignes au lieu de {DEPTH}",
                self.under.len()
            ));
        }
        let width = self.tiles[0].len();
        if width > WIDEST {
            return Err(format!("{width} colonnes, plus de {WIDEST}"));
        }
        let hidden = self.hidden.as_ref().map(|hidden| hidden.x);
        let den = self.den;
        if den.is_some_and(|den| den >= width || hidden.is_none_or(|x| den <= x)) {
            return Err("taniere mal placee".into());
        }
        if hidden.is_some_and(|x| x == 0 || x >= width || self.dark.is_some()) {
            return Err("niveau cache mal place".into());
        }
        for (i, line) in self.lines().enumerate() {
            let number = i + 1;
            if let Some(symbol) = line
                .chars()
                .find(|&c| c != '.' && !SOLID.contains(c) && !OTHERS.contains(c))
            {
                return Err(format!("ligne {number} : symbole inconnu '{symbol}'"));
            }
            if line.is_empty() || line.len() != width {
                return Err(format!(
                    "ligne {number} : {} cases au lieu de {width}",
                    line.len()
                ));
            }
        }
        let mut end = 0;
        for tower in &self.towers {
            if tower.x >= width || tower.tiles.len() > HIGHEST {
                return Err(format!("tour en colonne {} mal placee", tower.x));
            }
            let columns = tower.columns();
            let uneven = tower.tiles.iter().any(|line| line.len() != columns.len());
            // De gauche a droite, sans se toucher.
            if columns.is_empty() || uneven || columns.start < end || columns.end > width {
                return Err(format!("tour en colonne {} mal placee", tower.x));
            }
            end = columns.end;
        }
        if let Some((_, symbol)) = self
            .cells()
            .find(|&(_, c)| c != '.' && !SOLID.contains(c) && !OTHERS.contains(c))
        {
            return Err(format!("tour : symbole inconnu '{symbol}'"));
        }
        if self.count(&['U']) > PER_LEVEL {
            return Err(format!("plus de {PER_LEVEL} grosses pieces U"));
        }
        if self.dark.is_some_and(|dark| dark == 0 || dark >= width) {
            return Err("endroit sombre hors du niveau".into());
        }
        if !(0.1..=3.0).contains(&self.gravity) {
            return Err(format!("gravite {} hors de 0.1 a 3", self.gravity));
        }
        Ok(())
    }

    /// Le reste du jeu suppose que ces regles sont respectees.
    pub fn check(&self) -> Result<(), String> {
        self.check_shape()?;
        let floating =
            |&(cell, c): &(IVec2, char)| SLOPES.contains(c) && self.at(cell - IVec2::Y) != '#';
        if let Some((cell, _)) = self.cells().find(floating) {
            return Err(format!("pente {cell} : il faut du sol dessous"));
        }
        for (symbol, name) in [('P', "depart P"), ('F', "drapeau F")] {
            let count = self.count(&[symbol]);
            if count != 1 {
                return Err(format!("il faut un seul {name} (trouve : {count})"));
            }
        }
        for (entrance, exit) in [('A', 'a'), ('D', 'd')] {
            let counts = (self.count(&[entrance]), self.count(&[exit]));
            let closable = self.dark.is_some() && counts.0 <= 1 && counts.1 <= 1;
            if !closable && counts != (0, 0) && counts != (1, 1) {
                return Err(format!(
                    "il faut un seul portail {entrance} et sa sortie {exit}"
                ));
            }
        }
        for (one, other) in DOORS {
            let counts = (self.count(&[one]), self.count(&[other]));
            if counts != (0, 0) && counts != (1, 1) {
                return Err(format!(
                    "il faut une seule porte {one} et une seule {other}"
                ));
            }
        }
        if let Some(dark) = self.dark {
            // Celles qui sont la : sans les quatre, il est ferme.
            let inside = |symbol| matches!(symbol, 'a' | 'D');
            let misplaced = |(cell, c): (IVec2, char)| {
                "AaDdF".contains(c) && inside(c) != (cell.x as usize >= dark)
            };
            let walled = (0..HEIGHT as i32).all(|y| self.at(IVec2::new(dark as i32, y)) == '#');
            if self.cells().any(misplaced) || !walled {
                return Err("l'endroit sombre a besoin d'un mur a gauche, et de ses portes".into());
            }
        }
        if let Some(hidden) = &self.hidden {
            let walled = (0..HEIGHT as i32).all(|y| self.at(IVec2::new(hidden.x as i32, y)) == '#');
            let misplaced = |(cell, c): (IVec2, char)| "PF".contains(c) && self.is_inside(cell.x);
            if !walled || self.cells().any(misplaced) {
                return Err("le niveau cache a besoin d'un mur a gauche, sans P ni F".into());
            }
        }
        let arena = ['Z', '(', ')'].map(|symbol| self.count(&[symbol]) > 0);
        if arena != [self.boss.is_some(); 3] || self.count(&['Z']) > 1 {
            return Err("un boss a besoin de son nom, d'un seul Z, et de ( et )".into());
        }
        if self.boss.is_some() && !self.is_arena_closed() {
            return Err("l'arene du boss doit etre fermee au-dessus".into());
        }
        if self
            .scroll
            .is_some_and(|speed| !(20.0..=200.0).contains(&speed))
        {
            return Err("defilement hors de 20 a 200".into());
        }
        Ok(())
    }

    /// Les lignes du niveau, puis celles du sous-sol.
    fn lines(&self) -> impl Iterator<Item = &String> {
        self.tiles.iter().chain(&self.under)
    }

    /// Toutes les cases, tours comprises. La ligne 0 est en haut, alors que
    /// l'axe Y de Bevy monte.
    pub fn cells(&self) -> impl Iterator<Item = (IVec2, char)> {
        let ground = self
            .lines()
            .zip(0..)
            .map(|(line, row)| (line, 0, HEIGHT as i32 - 1 - row));
        let towers = self.towers.iter().flat_map(|tower| {
            let top = (HEIGHT + tower.tiles.len()) as i32 - 1;
            let rows = tower.tiles.iter().zip(0..);
            rows.map(move |(line, row)| (line, tower.x as i32, top - row))
        });
        ground.chain(towers).flat_map(|(line, first, y)| {
            line.chars()
                .zip(first..)
                .map(move |(c, x)| (IVec2::new(x, y), c))
        })
    }

    /// Le symbole d'une case, '.' hors du niveau.
    pub fn at(&self, cell: IVec2) -> char {
        let row = HEIGHT as i32 - 1 - cell.y;
        let mut column = usize::try_from(cell.x).ok();
        let line = match usize::try_from(row) {
            Ok(row) => self.lines().nth(row),
            Err(_) => self.tower(cell.x).and_then(|tower| {
                column = column.map(|x| x - tower.x);
                let row = tower.tiles.len() as i32 + row;
                usize::try_from(row)
                    .ok()
                    .and_then(|row| tower.tiles.get(row))
            }),
        };
        line.zip(column)
            .and_then(|(line, x)| line.as_bytes().get(x))
            .map_or('.', |&c| c as char)
    }

    /// La tour au-dessus de cette colonne.
    fn tower(&self, x: i32) -> Option<&Tower> {
        let x = usize::try_from(x).ok()?;
        self.towers
            .iter()
            .find(|tower| tower.columns().contains(&x))
    }

    /// La premiere ligne fermee, en haut de cette colonne.
    pub fn ceiling(&self, x: i32) -> i32 {
        (HEIGHT + self.tower(x).map_or(0, |tower| tower.tiles.len())) as i32
    }

    /// Cette colonne donne-t-elle sur le ciel ? Pas dans une tour ni juste a
    /// cote (on en sortirait par le haut), dans l'eau, dans le noir, dans une
    /// arene, ni sous un plafond de roche.
    fn has_sky(&self, x: i32) -> bool {
        let dark = self.dark.is_some_and(|dark| x >= dark as i32);
        !self.water
            && !dark
            && (x - 1..=x + 1).all(|x| self.tower(x).is_none())
            && !self.arena().is_some_and(|arena| arena.contains(&x))
            && self.at(IVec2::new(x, HEIGHT as i32 - 1)) != '#'
    }

    /// Jusqu'ou l'on peut sauter dans cette colonne, ciel compris.
    fn roof(&self, x: i32) -> i32 {
        self.ceiling(x) + if self.has_sky(x) { SKY } else { 0 }
    }

    /// Les pieces du niveau, blocs "?" et gemmes compris.
    pub fn total_coins(&self) -> u32 {
        let gems = self.count(&['$', '&']) as u32 + self.count(&['Z']) as u32 * BOSS_GEMS;
        self.count(&['o', '?']) as u32 + gems * GEM_VALUE
    }

    /// Raccourcit les textes d'un niveau recu, pour qu'ils tiennent a l'ecran.
    pub fn tidy(&mut self) {
        let texts = [
            (&mut self.name, 30),
            (&mut self.name_en, 30),
            (&mut self.hint, 120),
            (&mut self.hint_en, 120),
        ];
        let hidden = self.hidden.iter_mut();
        let hidden = hidden.flat_map(|one| [(&mut one.name, 30), (&mut one.name_en, 30)]);
        for (text, longest) in texts.into_iter().chain(hidden) {
            // Les lettres que la police sait dessiner.
            let shown = text.chars().filter(|c| !c.is_control() && *c < '\u{180}');
            *text = shown.take(longest).collect();
        }
        if self.name.trim().is_empty() {
            self.name = "Kitsu".into();
        }
    }

    /// Change de monde, avec sa pesanteur et son eau.
    pub fn set_theme(&mut self, theme: Theme) {
        if self.theme != theme {
            self.theme = theme;
            self.gravity = if theme == Theme::Space { 0.45 } else { 1.0 };
            self.water = theme == Theme::Ocean;
        }
    }

    pub fn count(&self, symbols: &[char]) -> usize {
        self.cells().filter(|(_, c)| symbols.contains(c)).count()
    }
}

/// Tous les niveaux, dans l'ordre. Le premier porte le numero 1.
#[derive(Resource)]
pub struct Levels {
    files: Vec<LevelFile>,
    /// Ceux du monde secret : ils ne comptent dans aucun total.
    secret: Vec<LevelFile>,
    /// Celui du joueur, dans l'editeur ou en jeu : il porte le numero `CUSTOM`.
    pub custom: Option<LevelFile>,
    /// La case ou commencer un essai, a la place de son depart.
    pub custom_start: Option<IVec2>,
    /// La lecon du premier lancement (voir lesson.rs).
    lesson: LevelFile,
}

/// Le numero du niveau d'un joueur, loin apres ceux du jeu.
pub const CUSTOM: usize = 1_000_000;
/// La lecon. A partir de `CUSTOM`, rien ne compte pour l'aventure.
pub const LESSON: usize = CUSTOM + 1;
/// Les niveaux secrets portent les numeros d'apres : 101.json, 102.json...
pub const SECRET: usize = 100;
/// Combien il y en a.
pub const SECRETS: usize = 4;

/// "3", ou "S1" pour le premier niveau secret.
pub fn tag(number: usize) -> String {
    match number.checked_sub(SECRET) {
        Some(rank) => format!("S{rank}"),
        None => number.to_string(),
    }
}

impl Levels {
    /// Lit 1.json, 2.json... jusqu'au premier numero absent, puis les secrets.
    /// S'arrete avec un message clair si un fichier est invalide.
    pub fn load() -> Self {
        // Le meme dossier que celui des images.
        let assets = FileAssetReader::get_base_path().join("assets");
        let folder = assets.join("levels");
        let open = |path: PathBuf| {
            fs::read_to_string(&path)
                .map_err(|error| error.to_string())
                .and_then(|text| LevelFile::parse(&text))
                .unwrap_or_else(|error| panic!("Niveau invalide {} : {error}", path.display()))
        };
        let read = |first: usize| -> Vec<LevelFile> {
            let paths = (first..).map(|number| folder.join(format!("{number}.json")));
            paths.take_while(|path| path.exists()).map(open).collect()
        };
        let levels = read(1);
        assert!(!levels.is_empty(), "Aucun niveau dans {}", folder.display());
        Self {
            files: levels,
            secret: read(SECRET + 1),
            custom: None,
            custom_start: None,
            lesson: open(assets.join("lesson.json")),
        }
    }

    pub fn get(&self, number: usize) -> Option<&LevelFile> {
        if number == CUSTOM {
            return self.custom.as_ref();
        }
        if number == LESSON {
            return Some(&self.lesson);
        }
        if number > SECRET {
            return self.secret.get(number - SECRET - 1);
        }
        self.files.get(number.checked_sub(1)?)
    }

    /// Le dernier de l'aventure, sans les secrets.
    pub fn is_last(&self, number: usize) -> bool {
        number == self.files.len()
    }

    /// Les numeros des niveaux secrets.
    pub fn secrets(&self) -> impl Iterator<Item = usize> + use<> {
        SECRET + 1..=SECRET + self.secret.len()
    }

    /// Tous les niveaux, secrets compris.
    #[cfg(test)]
    pub fn all(&self) -> impl Iterator<Item = (usize, &str)> {
        let secret = (SECRET + 1..).zip(self.secret.iter().map(|level| level.name()));
        self.names().chain(secret)
    }

    /// Les noms des niveaux, avec leur numero.
    pub fn names(&self) -> impl Iterator<Item = (usize, &str)> {
        (1..).zip(self.files.iter().map(|level| level.name()))
    }

    /// Toutes les pieces du jeu.
    pub fn total_coins(&self) -> u32 {
        self.files.iter().map(LevelFile::total_coins).sum()
    }

    /// Le niveau du jeu dont on prend la musique : le premier du meme monde.
    pub fn song(&self, number: usize) -> usize {
        match self.get(number) {
            Some(other) if number > SECRET => {
                let same = |level: &LevelFile| level.theme == other.theme;
                1 + self.files.iter().position(same).unwrap_or(0)
            }
            _ => number,
        }
    }
}

/// Un niveau pret a jouer, sans rien d'affiche : le solveur s'en sert aussi.
#[derive(Resource)]
pub struct Level {
    pub width: i32,
    /// Tours comprises.
    pub height: i32,
    /// Pour chaque colonne, la premiere ligne fermee en haut.
    pub ceilings: Vec<i32>,
    /// Les colonnes qui donnent sur le ciel.
    pub skies: Vec<bool>,
    /// Symbole de chaque case solide (sinon '.'), ligne du bas d'abord.
    grid: Vec<char>,
    /// Pour chaque colonne : la derniere ligne n'est pas un trou. Un piranha y
    /// nage.
    deep: Vec<bool>,
    /// Pour chaque colonne : une salle fermee du sous-sol y passe.
    cellars: Vec<bool>,
    pub gravity: f32,
    pub water: bool,
    pub scroll: Option<Scroll>,
    pub theme: Theme,
    /// Le bord gauche de l'endroit sans lumiere.
    dark: Option<f32>,
    pub hidden: Option<Hidden>,
    /// Le faux mur de la taniere (voir den.rs).
    pub den: Option<f32>,
    /// Le debut du niveau ; `spawn` avance avec les points de controle.
    pub start: Vec2,
    pub spawn: Vec2,
    pub flag: Vec2,
    pub enemies: Vec<Enemy>,
    /// Le heros vient de repartir : certains ennemis reviennent.
    pub revive: bool,
    /// Leur vitesse, selon la difficulte.
    pub pace: f32,
    pub hazards: Vec<Hazard>,
    pub platforms: Vec<Platform>,
    /// Les pentes, et si elles montent vers la droite.
    slopes: HashMap<IVec2, bool>,
    pub geysers: Vec<Geyser>,
    pub ropes: Vec<Rope>,
    pub currents: Currents,
    pub pulleys: Vec<Pulley>,
    pub crates: Vec<Crate>,
    /// Le milieu de la case de chaque dalle.
    pub plates: Vec<Vec2>,
    /// Les cases de chaque faux mur.
    pub veils: Vec<HashSet<IVec2>>,
    pub icicles: Vec<Icicle>,
    pub plants: Vec<Plant>,
    pub ghosts: Vec<Ghost>,
    pub mines: Vec<Mine>,
    /// La lave qui monte (voir tide.rs).
    pub tides: Vec<Tide>,
    /// Pour chaque plateforme, l'instant du dernier pas dessus ; ou l'etat de sa
    /// poulie (voir pulley.rs) ou d'une caisse (voir boxes.rs).
    pub touched: Vec<f32>,
    /// Les blocs de glace casses : la case du canon, et quand.
    pub shattered: Vec<(Vec2, f32)>,
    /// (entree, sortie)
    pub portals: Vec<(Vec2, Vec2)>,
    /// Les deux bouts des portes a double sens.
    pub doors: Vec<(Vec2, Vec2)>,
    /// Les tuyaux secrets : la place du heros sur l'un, puis sur l'autre.
    pub pipes: Vec<(Vec2, Vec2)>,
    pub items: Vec<(Item, Vec2)>,
    /// Les bonus caches dans des blocs "?", par la case du bloc.
    pub gifts: HashMap<IVec2, Item>,
    /// Les blocs mysteres, dont le bonus n'est pas encore tire.
    mysteries: Vec<IVec2>,
    pub boss: Option<Boss>,
    /// Ferme les grilles tant que le boss n'est pas battu. Faux pour le
    /// solveur, qui verifie seulement le reste du niveau.
    pub guarded: bool,
    /// Les entites des blocs "?", des briques, de la TNT et des ressorts.
    pub blocks: HashMap<IVec2, Entity>,
    /// La TNT allumee.
    pub fuses: Vec<Fuse>,
}

impl LevelFile {
    /// Les deux bouts de chaque tuyau secret : l'aller et le retour du niveau
    /// cache, puis les autres, de gauche a droite, chacun de son cote.
    fn pipes(&self) -> Vec<(Vec2, Vec2)> {
        let ways = [pipe::WAYS.0, pipe::WAYS.1].into_iter();
        let ways = ways.filter_map(|way| self.way(way, false).zip(self.way(way, true)));
        let marks = |symbol, inside| {
            let marks = self.cells().filter(|(_, c)| *c == symbol);
            let marks = marks.map(|(cell, _)| cell);
            let mut marks: Vec<_> = marks
                .filter(|cell| self.is_inside(cell.x) == inside)
                .collect();
            marks.sort_by_key(|cell| (cell.x, cell.y));
            marks
        };
        let others = [false, true].into_iter().flat_map(|inside| {
            let ends = marks(pipe::MOUTHS.0, inside).into_iter();
            ends.zip(marks(pipe::MOUTHS.1, inside))
        });
        ways.chain(others)
            .map(|(a, b)| (pipe::mouth(a), pipe::mouth(b)))
            .collect()
    }
}

impl Level {
    /// Regle ce niveau tout neuf sur une difficulte.
    pub fn adapt(&mut self, difficulty: Difficulty) {
        self.pace = difficulty.pace();
        if let Some(boss) = &mut self.boss {
            boss.adapt(difficulty);
        }
        if difficulty.skips_checkpoints() {
            // Un sur deux, en gardant le dernier : le plus loin du depart.
            let checkpoint = |item: &(Item, Vec2)| item.0 == Item::Checkpoint;
            let mut places: Vec<_> = self.items.iter().filter(|item| checkpoint(item)).collect();
            places.sort_by(|a, b| b.1.x.total_cmp(&a.1.x));
            let removed: Vec<Vec2> = places
                .iter()
                .skip(1)
                .step_by(2)
                .map(|item| item.1)
                .collect();
            self.items
                .retain(|item| !checkpoint(item) || !removed.contains(&item.1));
        }
    }

    pub fn new(file: &LevelFile) -> Self {
        let tiles = &file.tiles;
        let width = tiles[0].len() as i32;
        let ceilings: Vec<_> = (0..width).map(|x| file.roof(x)).collect();
        let height = ceilings.iter().copied().max().unwrap_or(HEIGHT as i32);
        let mut level = Self {
            width,
            height,
            ceilings,
            skies: (0..width).map(|x| file.has_sky(x)).collect(),
            grid: vec!['.'; (width * (height + DEPTH)) as usize],
            deep: (0..width)
                .map(|x| !matches!(file.at(IVec2::new(x, 0)), '.' | ','))
                .collect(),
            cellars: Vec::new(),
            gravity: file.gravity,
            water: file.water,
            scroll: None,
            theme: file.theme,
            hidden: file.hidden.clone(),
            den: file.den.map(|column| column as f32 * TILE),
            dark: file.dark.map(|column| column as f32 * TILE),
            start: Vec2::ZERO,
            spawn: Vec2::ZERO,
            flag: Vec2::ZERO,
            enemies: Vec::new(),
            revive: false,
            hazards: Vec::new(),
            platforms: Vec::new(),
            slopes: HashMap::default(),
            geysers: Vec::new(),
            ropes: Vec::new(),
            currents: Currents::default(),
            pulleys: Vec::new(),
            crates: Vec::new(),
            plates: Vec::new(),
            veils: veil::find(file),
            icicles: Vec::new(),
            plants: Vec::new(),
            ghosts: Vec::new(),
            mines: Vec::new(),
            tides: Vec::new(),
            touched: Vec::new(),
            shattered: Vec::new(),
            portals: Vec::new(),
            doors: Vec::new(),
            pipes: file.pipes(),
            items: Vec::new(),
            pace: 1.0,
            gifts: HashMap::default(),
            mysteries: Vec::new(),
            boss: None,
            guarded: false,
            blocks: HashMap::default(),
            fuses: Vec::new(),
        };
        // D'abord les blocs : certains pieges cherchent le sol sous eux.
        for (cell, symbol) in file.cells() {
            if SOLID.contains(symbol) {
                let index = level.index(cell);
                level.grid[index] = symbol;
                if is_lucky(symbol) {
                    level.grid[index] = '?';
                }
                if symbol == '=' {
                    level.mysteries.push(cell);
                }
                if let Some(item) = Item::inside(symbol) {
                    level.gifts.insert(cell, item);
                }
            }
        }
        level.cellars = level.find_cellars();
        for (cell, symbol) in file.cells() {
            level.place(file, cell, symbol);
        }
        level.currents.extend(current::through_items(file));
        let mut medals: Vec<_> = level
            .items
            .iter_mut()
            .filter(|(item, _)| matches!(item, Item::Medal(_)))
            .collect();
        medals.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
        for (index, (item, _)) in medals.into_iter().enumerate() {
            *item = Item::Medal(index);
        }
        level.touched = vec![INTACT; level.platforms.len()];
        level.tides = tide::find(file, &level);
        level.link_plates();
        level.tie_pulleys();
        level.ready_boxes();
        let scroll = |speed| Scroll::new(speed, level.spawn, level.flag, level.boss.as_ref());
        level.scroll = file.scroll.map(scroll);
        level
    }

    /// Tire au sort le bonus des blocs mysteres.
    pub fn draw_mysteries(&mut self) {
        for cell in std::mem::take(&mut self.mysteries) {
            // Le tanuki a besoin de place, et ne sert a rien dans l'eau.
            let above = |up| self.is_solid(cell + IVec2::Y * up);
            let roomy = !self.swims(center(cell)) && !(1..=5).any(above);
            let mut item = Item::random();
            while item == Item::Egg && !roomy {
                item = Item::random();
            }
            self.gifts.insert(cell, item);
        }
    }

    /// Commence ailleurs qu'au depart.
    fn begin_at(&mut self, cell: IVec2) {
        self.spawn = center(cell);
        if let Some(scroll) = &mut self.scroll {
            scroll.restart(self.spawn, 0.0);
        }
    }

    fn place(&mut self, file: &LevelFile, cell: IVec2, symbol: char) {
        let home = center(cell);
        let mut trap = |trap| self.hazards.push(Hazard { trap, home });
        match symbol {
            'P' => (self.start, self.spawn) = (home, home),
            'Z' => {
                // Son arene va d'une grille a l'autre.
                let gate = |symbol| file.cells().find(|(_, c)| *c == symbol);
                if let (Some(kind), Some((left, _)), Some((right, _))) =
                    (file.boss, gate('('), gate(')'))
                {
                    let left = (left.x + 1) as f32 * TILE;
                    let right = right.x as f32 * TILE;
                    let floor = home.y - TILE / 2.0;
                    let mut above = cell.y..HEIGHT as i32;
                    let roof = above.find(|&y| file.at(IVec2::new(cell.x, y)) == '#');
                    let roof = roof.unwrap_or(HEIGHT as i32) as f32 * TILE;
                    self.boss = Some(Boss::new(kind, left, right, floor, home.x).under(roof));
                }
            }
            'F' => self.flag = home,
            '/' | '|' => {
                self.slopes.insert(cell, symbol == '/');
            }
            'L' => trap(Trap::Lava),
            'f' => {
                trap(Trap::Lava);
                trap(Trap::Fireball);
            }
            // Sous terre, les plateformes sont trop basses pour un grand cactus.
            '^' if file.theme == Theme::Desert && cell.y >= 0 => trap(Trap::Cactus),
            '^' => trap(Trap::FloorSpikes),
            'v' => trap(Trap::CeilingSpikes),
            'X' => trap(Trap::Saw),
            GRINDER => trap(Trap::Grinder),
            CHUTE => {
                let rides = scrap::rides(file, self, cell);
                let scraps = rides.into_iter().map(Trap::Scrap);
                self.hazards
                    .extend(scraps.map(|trap| Hazard { trap, home }));
            }
            'Y' => self.geysers.push(Geyser(home)),
            ';' => self.ropes.push(Rope::new(home)),
            CLIMBER => self.ropes.extend(climber::grow(file, cell)),
            'O' => {
                self.add_platform(Kind::Whale, home - Vec2::Y * 0.7 * TILE, 3.0);
                // add_platform compte a partir de la premiere case.
                if let Some(whale) = self.platforms.last_mut() {
                    whale.home.x = home.x;
                }
                self.geysers.push(Geyser(home + Vec2::Y * 2.0));
            }
            'Q' | 'q' => {
                let side = if symbol == 'Q' { -1 } else { 1 };
                let ice = file.theme == Theme::Ice;
                let free = (1..=SHOT_REACH)
                    .map(|i| cell + IVec2::X * side * i)
                    .take_while(|&place| !self.is_solid(place))
                    // Un bloc de glace glisse sur le sol, et epargne ceux qui
                    // reviennent a un point de controle.
                    .take_while(|&place| {
                        !ice || file.at(place - IVec2::Y) != '.' && !"^c".contains(file.at(place))
                    })
                    .count();
                let trap = Trap::Cannon {
                    side: side as f32,
                    range: (free as f32 + 0.3) * TILE,
                    ice,
                };
                self.hazards.push(Hazard { trap, home });
            }
            'x' | 'y' | 'z' => {
                let top = home + Vec2::new(TILE, -TILE) / 2.0;
                let species = Species::from_symbol(symbol);
                self.plants
                    .extend(species.map(|species| Plant::new(species, top)));
            }
            'G' => self.ghosts.push(Ghost::new(home)),
            'J' => trap(Trap::Jelly),
            '@' => trap(Trap::Urchin),
            ',' => {
                // Il ne bondit pas dans les bords de sa mare.
                let free = |side: i32| {
                    let cells = (1..=3).map(|i| cell + IVec2::X * side * i);
                    cells.take_while(|&place| !self.is_solid(place)).count()
                };
                let reach = (free(-1).min(free(1)) as f32).min(FISH_REACH) * TILE;
                self.hazards.push(Hazard {
                    trap: Trap::Piranha { reach },
                    home,
                });
            }
            'C' | 'M' | 'l' | 'i' | 'e' => {
                let free = if symbol == 'C' {
                    self.press_room(cell)
                } else {
                    self.room_below(cell.x, cell.y)
                };
                if symbol == 'i' {
                    self.icicles.push(Icicle::new(home, free));
                    return;
                }
                if symbol == 'e' {
                    self.mines.push(Mine::new(home, free));
                    return;
                }
                let length = free as f32 * TILE;
                let trap = match symbol {
                    'C' => Trap::Crusher { drop: length },
                    'M' => Trap::Meteor { drop: length },
                    _ => Trap::Laser { length },
                };
                self.hazards.push(Hazard { trap, home });
            }
            '~' => self.add_platform(Kind::Crumble, home, 1.0),
            PLATE => self.plates.push(home),
            'm' | 'w' | '%' | PULLEY | SUMMONED => {
                // Des cases voisines forment une seule plateforme.
                if file.at(cell - IVec2::X) != symbol {
                    let count = (0..)
                        .take_while(|&i| file.at(cell + IVec2::X * i) == symbol)
                        .count();
                    let kind = match symbol {
                        'm' => Kind::Slide,
                        'w' => Kind::Lift,
                        PULLEY => Kind::Pulley(None),
                        SUMMONED => Kind::Summoned(None),
                        _ => Kind::Cloud,
                    };
                    self.add_platform(kind, home, count as f32);
                }
            }
            BOX => self.add_box(home),
            '1' | '2' => self.add_platform(Kind::Blink(symbol == '1'), home, 1.0),
            '[' | '{' => {
                let ends = DOORS.iter().find(|(one, _)| *one == symbol);
                let other = ends.and_then(|(_, other)| file.cells().find(|(_, c)| c == other));
                self.doors
                    .extend(other.map(|(other, _)| (home, center(other))));
            }
            'A' | 'D' if file.dark.is_some() && !file.doors_work() => {}
            'A' | 'D' => {
                let exit = file
                    .cells()
                    .find(|(_, c)| *c == symbol.to_ascii_lowercase());
                // Il peut manquer dans l'editeur.
                self.portals
                    .extend(exit.map(|(exit, _)| (home, center(exit))));
            }
            current::LEFT | current::RIGHT | current::UP | current::DOWN => {
                self.currents
                    .extend(current::flow(symbol).map(|flow| (cell, flow)));
            }
            _ => {
                let enemy = enemy::Kind::from_symbol(symbol);
                self.enemies
                    .extend(enemy.map(|kind| Enemy::new(kind, home)));
                let item = Item::from_symbol(symbol);
                let shift = match item {
                    Some(Item::Coin | Item::Checkpoint | Item::Egg) | None => Vec2::ZERO,
                    // Les autres bonus ne genent que derriere un faux mur : un
                    // bout de leur image se verrait sur la pierre d'a cote.
                    Some(item) if matches!(item, Item::Medal(_)) || veil::covers(file, cell) => {
                        medal_shift(|step| self.is_solid(cell + step))
                    }
                    Some(_) => Vec2::ZERO,
                };
                self.items.extend(item.map(|item| (item, home + shift)));
            }
        }
    }

    /// Les cases libres sous celle-ci, jusqu'au sol ou au vide.
    fn room_below(&self, x: i32, y: i32) -> usize {
        let rows = (y.min(0)..y).rev();
        rows.take_while(|&y| !self.is_solid(IVec2::new(x, y)))
            .count()
    }

    /// De combien de cases descend une presse posee ici.
    pub fn press_room(&self, cell: IVec2) -> usize {
        // Elle deborde de chaque cote : elle s'arrete au plus haut.
        let sides = [cell.x - 1, cell.x + 1].into_iter();
        let sides = sides.filter(|&x| !self.is_solid(IVec2::new(x, cell.y)));
        let free = sides.chain([cell.x]).map(|x| self.room_below(x, cell.y));
        // Elle occupe deja la case du dessous.
        free.min().unwrap_or(0).saturating_sub(1)
    }

    fn add_platform(&mut self, kind: Kind, first: Vec2, count: f32) {
        self.platforms.push(Platform {
            kind,
            home: first + Vec2::new((count - 1.0) / 2.0, 0.5) * TILE,
            width: count * TILE,
        });
    }

    /// La place d'une case dans `grid`, sous-sol compris.
    fn index(&self, cell: IVec2) -> usize {
        ((cell.y + DEPTH) * self.width + cell.x) as usize
    }

    /// Le symbole d'une case solide, '.' si elle est libre.
    pub fn solid(&self, cell: IVec2) -> char {
        if cell.x < 0 || cell.x >= self.width || cell.y < -DEPTH || cell.y >= self.height {
            return '.';
        }
        match self.grid[self.index(cell)] {
            '(' | ')' if !self.gate_closed(self.grid[self.index(cell)] == ')') => '.',
            symbol => symbol,
        }
    }

    /// `exit` : la grille de sortie. L'autre se ferme pendant le combat.
    pub fn gate_closed(&self, exit: bool) -> bool {
        self.guarded
            && self.boss.as_ref().is_some_and(|boss| {
                if exit {
                    !boss.is_beaten()
                } else {
                    boss.is_fighting()
                }
            })
    }

    /// Y a-t-il de la mer dans cette colonne ?
    pub fn is_sea(&self, x: f32) -> bool {
        let column = usize::try_from((x / TILE).floor() as i32).ok();
        let ground = column.and_then(|x| self.deep.get(x));
        self.theme.has_sea() && ground == Some(&false)
    }

    /// Les salles sous le sol, avant qu'une brique ne casse : des colonnes
    /// creuses qui se suivent, avec un fond, et un plafond sur plus de la
    /// moitie. Ni un trou, ni la mer.
    fn find_cellars(&self) -> Vec<bool> {
        let solid = |x: usize, y: i32| self.solid(IVec2::new(x as i32, y)) != '.';
        let hollow = |&x: &usize| {
            let mut rows = -DEPTH..0;
            rows.any(|y| solid(x, y) && (y + 1..0).any(|above| !solid(x, above)))
        };
        let mut cellars = vec![false; self.width as usize];
        let mut x = 0;
        while x < cellars.len() {
            let end = (x..cellars.len()).take_while(hollow).count() + x;
            let roofed = (x..end).filter(|&x| self.deep[x]).count();
            cellars[x..end].fill(2 * roofed > end - x);
            x = end + 1;
        }
        cellars
    }

    /// Le heros est-il dans un souterrain ? `was` : il y etait deja. Il n'en
    /// sort qu'une fois au-dessus du sol, pas en sautant sous le trou.
    pub fn in_cellar(&self, place: Vec2, was: bool) -> bool {
        let column = usize::try_from((place.x / TILE).floor() as i32).ok();
        let below = column.is_some_and(|x| self.cellars.get(x) == Some(&true));
        below && place.y < if was { 2.0 * TILE } else { 0.0 }
    }

    /// Autour de l'ile, on nage dans la mer. Celle des pirates est mortelle.
    pub fn is_bathing(&self, x: f32) -> bool {
        self.theme == Theme::Island && self.is_sea(x)
    }

    /// Le heros est-il dans l'eau, a cette place ?
    pub fn swims(&self, position: Vec2) -> bool {
        self.water || (position.y < SEA_LEVEL && self.is_bathing(position.x))
    }

    /// Est-ce dans l'endroit sans lumiere ?
    pub fn is_dark(&self, x: f32) -> bool {
        self.dark.is_some_and(|dark| x >= dark)
    }

    /// Le niveau cache, si c'est la.
    pub fn hidden_at(&self, x: f32) -> Option<&Hidden> {
        self.hidden.as_ref().filter(|hidden| hidden.holds(x))
    }

    /// Hors du chemin du drapeau : dans le noir, ou dans le niveau cache.
    pub fn is_apart(&self, x: f32) -> bool {
        self.is_dark(x) || self.hidden_at(x).is_some()
    }

    /// Ses portails sont des portes.
    pub fn has_doors(&self) -> bool {
        self.dark.is_some()
    }

    /// S'il est devant une porte : l'endroit ou elle mene.
    pub fn door_at(&self, hero: Vec2) -> Option<Vec2> {
        self.door_ends(hero).map(|(_, exit)| exit)
    }

    /// S'il est devant une porte : sa place, et l'endroit ou elle mene.
    pub fn door_ends(&self, hero: Vec2) -> Option<(Vec2, Vec2)> {
        let doors = || self.portals.iter().filter(|_| self.has_doors()).copied();
        // Celle par ou il est entre dans le noir s'ouvre aussi dans l'autre sens.
        let back = doors()
            .filter(|(_, exit)| self.is_dark(exit.x))
            .map(|(entrance, exit)| (exit, entrance));
        let both = self.doors.iter().flat_map(|&(a, b)| [(a, b), (b, a)]);
        doors()
            .chain(back)
            .chain(both)
            .find(|(door, _)| overlaps(hero, PLAYER_SIZE, *door, DOOR_REACH))
    }

    /// Les bords de ce que la camera peut montrer d'ici.
    pub fn bounds(&self, x: f32) -> (f32, f32) {
        let end = self.width as f32 * TILE;
        let hidden = self.hidden.as_ref();
        match self.dark.or(hidden.map(|hidden| hidden.x as f32 * TILE)) {
            // De dehors, rien ne montre qu'il y a quelque chose apres le mur.
            Some(dark) if x >= dark => match self.den {
                Some(den) if !self.in_den(x) => (dark, den + TILE),
                _ => (dark, end),
            },
            Some(dark) => (0.0, dark),
            None => (0.0, end),
        }
    }

    /// Sa place dans le reste du niveau : dans le noir, celle de la porte ; dans
    /// le niveau cache, celle du tuyau.
    pub fn outside(&self, x: f32) -> f32 {
        if self.hidden_at(x).is_some() {
            let mut pipes = self.pipes.iter();
            let pipe = pipes.find(|(_, inside)| self.hidden_at(inside.x).is_some());
            return pipe.map_or(x, |(entrance, _)| entrance.x);
        }
        match self.portals.first() {
            Some((door, _)) if self.is_dark(x) => door.x,
            _ => x,
        }
    }

    /// Est-il au drapeau ?
    pub fn is_won(&self, position: Vec2) -> bool {
        let column = ((self.flag.x / TILE) as i32).clamp(0, self.width - 1);
        // Dans un niveau haut, passer loin dessous ou dessus ne compte pas.
        let column = column as usize;
        let high = self.ceilings[column] > HEIGHT as i32 && !self.skies[column];
        let near = -1.5 * TILE..HEIGHT as f32 * TILE;
        position.x >= self.flag.x
            && !self.is_apart(position.x)
            && (!high || near.contains(&(position.y - self.flag.y)))
    }

    /// Casse le bloc de glace que ce canon vient de tirer.
    pub fn shatter(&mut self, home: Vec2, time: f32) {
        self.shattered.retain(|(cannon, _)| *cannon != home);
        self.shattered.push((home, time));
    }

    pub fn is_shattered(&self, hazard: &Hazard, time: f32) -> bool {
        let mut shattered = self.shattered.iter();
        shattered.any(|&(home, when)| home == hazard.home && hazard.same_shot(when, time))
    }

    pub fn is_solid(&self, cell: IVec2) -> bool {
        // Les cotes et le haut sont fermes ; le bas est ouvert (trous).
        cell.x < 0
            || cell.x >= self.width
            || cell.y >= self.ceilings[cell.x as usize]
            || self.solid(cell) != '.'
    }

    /// La pente a la hauteur de ces pieds, ou tout pres.
    pub fn slope(&self, feet: Vec2) -> Option<Slope> {
        if self.slopes.is_empty() {
            return None;
        }
        let cell = (feet / TILE).floor().as_ivec2();
        [1, 0, -1, -2].into_iter().find_map(|shift| {
            let cell = cell + IVec2::Y * shift;
            let rises_right = *self.slopes.get(&cell)?;
            let along = feet.x - cell.x as f32 * TILE;
            let height = if rises_right { along } else { TILE - along };
            Some(Slope {
                top: cell.y as f32 * TILE + height,
                downhill: if rises_right { -1.0 } else { 1.0 },
            })
        })
    }

    /// Les colonnes des pentes qui descendent vers la droite.
    #[cfg(test)]
    pub fn slopes_to_the_right(&self) -> impl Iterator<Item = i32> {
        let slopes = self.slopes.iter();
        slopes.filter(|(_, rises)| !**rises).map(|(cell, _)| cell.x)
    }

    /// Ce point est-il dans le sol, pentes comprises ?
    pub fn is_ground(&self, point: Vec2) -> bool {
        self.is_solid((point / TILE).floor().as_ivec2())
            || self.slope(point).is_some_and(|slope| point.y < slope.top)
    }

    pub fn has_slope(&self, cell: IVec2) -> bool {
        self.slopes.contains_key(&cell)
    }

    /// Le dessus de cette case, si c'est du sol a decouvert : sa hauteur a gauche
    /// et a droite. Un faux mur passe pour du sol.
    pub fn bare_top(&self, cell: IVec2) -> Option<(f32, f32)> {
        let veiled = |cell: IVec2| self.veils.iter().any(|veil| veil.contains(&cell));
        let above = cell + IVec2::Y;
        // Au bord, la camera voit un peu plus loin que le niveau.
        let ceiling = *self.ceilings.get(usize::try_from(cell.x).ok()?)?;
        let open = above.y < ceiling
            // Les grilles d'un boss s'ouvrent.
            && matches!(self.solid(above), '.' | '(' | ')')
            && !self.slopes.contains_key(&above)
            && !veiled(above);
        if !open {
            return None;
        }
        let bottom = cell.y as f32 * TILE;
        match self.slopes.get(&cell) {
            Some(true) => Some((bottom, bottom + TILE)),
            Some(false) => Some((bottom + TILE, bottom)),
            None if self.solid(cell) == '#' || veiled(cell) => Some((bottom + TILE, bottom + TILE)),
            None => None,
        }
    }

    /// Rien de solide entre ces deux endroits ?
    pub fn is_clear(&self, from: Vec2, to: Vec2) -> bool {
        let steps = (from.distance(to) / (TILE / 4.0)).ceil().max(1.0) as usize;
        (0..=steps).all(|i| !self.is_ground(from.lerp(to, i as f32 / steps as f32)))
    }

    /// De combien la camera peut monter au-dessus de cette place : la hauteur
    /// de la tour, ou un peu de ciel.
    pub fn headroom(&self, x: f32) -> f32 {
        let x = ((x / TILE).floor() as i32).clamp(0, self.width - 1);
        let tower = HEIGHT as i32..self.ceilings[x as usize];
        // La roche autour d'une tour n'en fait pas partie.
        let open = tower.clone().any(|y| self.solid(IVec2::new(x, y)) == '.');
        if open { tower.len() as f32 * TILE } else { 0.0 }
    }

    /// Les blocs "?" encore pleins.
    #[cfg(test)]
    pub fn lucky_blocks(&self) -> Vec<IVec2> {
        (-DEPTH..self.height)
            .flat_map(|y| (0..self.width).map(move |x| IVec2::new(x, y)))
            .filter(|&cell| self.solid(cell) == '?')
            .collect()
    }

    /// Vide un bloc "?". Faux si ce n'en est pas un.
    pub fn open_block(&mut self, cell: IVec2) -> bool {
        let found = self.solid(cell) == '?';
        if found {
            // Ni "?" ni brique : il ne se casse pas.
            let index = self.index(cell);
            self.grid[index] = 'u';
        }
        found
    }

    /// Retire une brique, et rend son entite a detruire.
    pub fn break_brick(&mut self, cell: IVec2) -> Option<Entity> {
        self.remove_block(cell, 'B')
    }

    /// La meme chose pour de la TNT.
    pub fn remove_tnt(&mut self, cell: IVec2) -> Option<Entity> {
        self.remove_block(cell, '\'')
    }

    fn remove_block(&mut self, cell: IVec2, symbol: char) -> Option<Entity> {
        if self.solid(cell) != symbol {
            return None;
        }
        let index = self.index(cell);
        self.grid[index] = '.';
        self.blocks.remove(&cell)
    }
}

/// Une pente, sous un point.
#[derive(Clone, Copy)]
pub struct Slope {
    /// La hauteur de sa surface.
    pub top: f32,
    /// Le cote ou elle descend : -1 = gauche, 1 = droite.
    pub downhill: f32,
}

pub fn center(cell: IVec2) -> Vec2 {
    (cell.as_vec2() + 0.5) * TILE
}

/// Tout ce qui est detruit quand on recommence le niveau.
#[derive(Component)]
pub struct LevelEntity;

/// Construit le niveau en cours, a la place du precedent.
pub fn spawn_level(
    mut commands: Commands,
    art: Res<Art>,
    boss_art: Res<BossArt>,
    levels: Res<Levels>,
    game: Res<Game>,
    medals: Res<Medals>,
    assets: Res<AssetServer>,
    flowers: Res<Flowers>,
    old: Query<Entity, With<LevelEntity>>,
) {
    commands.insert_resource(Loading(game.level, Instant::now()));
    let taken = medals.get(game.level);
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let file = levels.get(game.level).expect("niveau inconnu");
    let mut level = Level::new(file);
    level.guarded = true;
    level.adapt(game.difficulty);
    level.draw_mysteries();
    if let Some(cell) = levels.custom_start.filter(|_| game.level == CUSTOM) {
        level.begin_at(cell);
    }
    if let Some(boss) = &level.boss {
        let gates: Vec<_> = file
            .cells()
            .filter(|(_, c)| matches!(c, '(' | ')'))
            .map(|(cell, c)| (center(cell), c == ')'))
            .collect();
        spawn_boss(&mut commands, &boss_art, boss.kind, &gates);
    }

    spawn_snail(&mut commands, &assets, &level, game.level);
    spawn_poster(&mut commands, &level, game.level);
    spawn_flowers(&mut commands, &assets, &flowers, &level, game.level);

    let notes = file.cells().filter(|(_, symbol)| *symbol == NOTE);
    let mut notes = note::keys(notes.map(|(cell, _)| cell));
    for (cell, symbol) in file.cells().filter(|(_, c)| {
        // Les grilles : voir boss.rs.
        SLOPES.contains(*c) || (SOLID.contains(*c) && !matches!(c, '(' | ')'))
    }) {
        let sprite = block_sprite(&art, file, cell, symbol);
        let mut entity = commands.spawn((
            LevelEntity,
            sprite,
            Transform::from_translation(center(cell).extend(0.0)),
        ));
        // Le sol et les tuyaux ne changent jamais d'image.
        let still = "#T".contains(symbol) || SLOPES.contains(symbol);
        crown(&mut entity, tile_top(&art, file, cell, symbol), still);
        match symbol {
            _ if level.solid(cell) == '?' => {
                entity.insert(Animated {
                    first: lucky_image(symbol),
                    frames: LOOP,
                    fps: 8.0,
                });
                level.blocks.insert(cell, entity.id());
            }
            'B' | '\'' => {
                level.blocks.insert(cell, entity.id());
            }
            NOTE => {
                let place = notes.iter().position(|key| key.cell() == cell);
                if let Some(key) = place.map(|index| notes.swap_remove(index)) {
                    entity.insert(key);
                }
            }
            'S' => {
                // Son image fait deux cases de haut, pour s'etirer.
                let place = center(cell) + Vec2::Y * TILE / 2.0;
                entity.insert(Transform::from_translation(place.extend(0.0)));
                level.blocks.insert(cell, entity.id());
            }
            'Q' | 'q' => {
                let home = center(cell);
                let mut hazards = level.hazards.iter();
                if let Some(hazard) = hazards.find(|hazard| hazard.home == home) {
                    // gun_movement le place.
                    entity.insert((Gun(*hazard), Transform::from_translation(home.extend(0.3))));
                }
            }
            'I' => {
                entity.insert(Animated {
                    first: block::ICE,
                    frames: LOOP,
                    fps: 5.0,
                });
            }
            '<' | '>' => {
                entity.insert(Animated {
                    first: block::BELT,
                    frames: LOOP,
                    // Un pixel par image, a la vitesse ou il porte le heros.
                    fps: BELT_SPEED / 2.0,
                });
            }
            _ => {}
        }
    }
    spawn_peaks(&mut commands, &art, file, &level);
    spawn_depths(&mut commands, &art, file, &level);
    spawn_tufts(&mut commands, &art, file);
    spawn_puddles(&mut commands, &level);
    spawn_critters(&mut commands, &art, &level, file);
    spawn_chains(&mut commands, &art, &level, file);
    spawn_corals(&mut commands, &art, file);
    spawn_wreck(&mut commands, &art, file);
    spawn_butterflies(&mut commands, &art, file);
    spawn_den(&mut commands, &art, &assets, file);
    for hazard in &level.hazards {
        spawn_hazard(&mut commands, &art, file, hazard);
    }
    spawn_geysers(&mut commands, &art, &level);
    spawn_ropes(&mut commands, &art, &level);
    spawn_climbers(&mut commands, &art, &level);
    spawn_currents(&mut commands, &level);
    spawn_pulleys(&mut commands, &art, &level);
    spawn_boxes(&mut commands, &art, &level);
    spawn_plates(&mut commands, &art, &level);
    spawn_veils(&mut commands, &art, file, &level);
    spawn_icicles(&mut commands, &art, &level);
    spawn_plants(&mut commands, &art, &level);
    spawn_ghosts(&mut commands, &art, &level);
    spawn_mines(&mut commands, &art, &level);
    for (cell, _) in file.cells().filter(|(_, c)| *c == '!') {
        spawn_scenery(&mut commands, &art, &level, cell);
    }
    for (index, platform) in level.platforms.iter().enumerate() {
        if platform.kind == Kind::Whale {
            commands.spawn((
                LevelEntity,
                Whale(index),
                Sprite {
                    custom_size: Some(WHALE),
                    ..art.whale.sprite(1)
                },
                // whale_movement la place. Sous la surface de la mer.
                Transform::from_xyz(-WHALE.x, 0.0, 2.2),
            ));
            continue;
        }
        if matches!(platform.kind, Kind::Pulley(_) | Kind::Summoned(_)) {
            continue; // voir spawn_pulleys
        }
        let count = (platform.width / TILE) as usize;
        if platform.kind == Kind::Cloud {
            spawn_cloud(&mut commands, &art, level.theme, index, count);
            continue;
        }
        for i in 0..count {
            commands.spawn((
                LevelEntity,
                PlatformTile {
                    index,
                    offset: (i as f32 - (count as f32 - 1.0) / 2.0) * TILE,
                    part: match platform.kind {
                        Kind::Blink(_) => blink_part(&level.platforms, platform),
                        _ => platform_part(i, count),
                    },
                },
                art.platforms.sprite(0),
                // platform_movement la place des la premiere image.
                Transform::from_xyz(-TILE, 0.0, 0.5),
                children![platform_top(&art)],
            ));
        }
    }
    for (one, other) in &level.doors {
        for place in [one, other] {
            spawn_door(&mut commands, &art, level.theme, *place);
        }
    }
    for (entrance, exit) in &level.portals {
        if level.has_doors() {
            spawn_door(&mut commands, &art, file.theme, *entrance);
            // Dehors, il ressort a cote de la premiere porte.
            if level.is_dark(exit.x) {
                spawn_door(&mut commands, &art, file.theme, *exit);
            }
            continue;
        }
        for (position, row, light) in [
            (entrance, trap::PORTAL_IN, gleam::FIRE),
            (exit, trap::PORTAL_OUT, gleam::CRYSTAL),
        ] {
            commands.spawn((
                LevelEntity,
                art.traps.looped(row),
                Gleam::calm(light, 4.0 * TILE, 0.45),
                Animated::looped(row, 10.0),
                Transform::from_translation(position.extend(0.5)),
            ));
        }
    }
    for (item, position) in &level.items {
        let entity = spawn_item(&mut commands, &art, *item, *position);
        if *item == Item::Checkpoint {
            commands
                .entity(entity)
                .insert(checkpoint::dress(&art, file.theme, game.level));
        }
        if level.is_dark(position.x) {
            commands
                .entity(entity)
                .with_child(glint(&art, position.x, 1.0));
        }
        // Deja prise une autre fois : on voit a travers.
        if let Item::Medal(index) = item
            && taken[*index]
        {
            commands
                .entity(entity)
                .entry::<Sprite>()
                .and_modify(|mut sprite| sprite.color = Color::srgba(0.7, 0.85, 1.0, 0.45));
        }
    }
    for enemy in &level.enemies {
        // Sous la mer, ce sont les animaux des abysses.
        let theme = if level.swims(enemy.position) {
            Theme::Ocean
        } else {
            level.theme
        };
        spawn_enemy(&mut commands, &art, enemy, theme);
    }
    spawn_flag(&mut commands, &art, file.theme, level.flag);
    let bubble = game.difficulty.gives_bubble();
    spawn_player(&mut commands, &art, level.spawn, bubble);
    spawn_weather(&mut commands, &art, &level);

    commands.insert_resource(LevelTime::default());
    commands.insert_resource(level);
}

/// La roche qui touche le haut du niveau continue dans le ciel : sinon la camera,
/// en montant, la montrerait coupee net.
fn spawn_peaks(commands: &mut Commands, art: &Art, file: &LevelFile, level: &Level) {
    /// Au moins une demi-largeur d'ecran.
    const NEAR: usize = 30;
    let high = HEIGHT as i32;
    for x in 0..level.skies.len() {
        let near = x.saturating_sub(NEAR)..(x + NEAR).min(level.skies.len());
        let rock = file.at(IVec2::new(x as i32, high - 1)) == '#';
        if !rock || file.tower(x as i32).is_some() || !level.skies[near].contains(&true) {
            continue;
        }
        for y in high..high + SKY {
            let cell = IVec2::new(x as i32, y);
            commands.spawn((
                LevelEntity,
                ground_sprite(art, file.theme, cell, ground_edges(file, cell)),
                Transform::from_translation(center(cell).extend(0.0)),
            ));
        }
    }
}

/// Les trous de plus en plus sombres, et le mur du fond des salles secretes.
fn spawn_depths(commands: &mut Commands, art: &Art, file: &LevelFile, level: &Level) {
    // Un bateau flotte : la mer passe aussi devant sa coque. Dans la cale, on ne la
    // voit que par les breches.
    let wet = level.deep.iter().enumerate().map(|(x, ground)| {
        let hold = level.is_dark((x as f32 + 0.5) * TILE);
        !ground || (file.theme == Theme::Pirate && !hold)
    });
    spawn_water(commands, level, wet);
    spawn_lava(commands, level);
    for (x, ground) in level.deep.iter().enumerate() {
        let theme = file.theme;
        // La cale est fermee par les planches de la coque.
        let hold = theme == Theme::Pirate && level.is_dark((x as f32 + 0.5) * TILE);
        for y in (2..HEIGHT as i32).filter(|_| hold) {
            let cell = IVec2::new(x as i32, y);
            let planks = Sprite {
                color: Color::srgb(0.42, 0.36, 0.42),
                ..ground_sprite(art, theme, cell, 0)
            };
            // Derriere la bouche des tuyaux.
            let place = Transform::from_translation(center(cell).extend(-0.9));
            commands.spawn((LevelEntity, planks, place));
        }
        for y in -DEPTH..2 {
            let cell = IVec2::new(x as i32, y);
            let sprite = if !ground {
                let dark = (2 - y) as f32 / (DEPTH + 2) as f32;
                let color = Color::srgba(0.03, 0.02, 0.07, 0.85 * dark);
                Sprite::from_color(color, Vec2::splat(TILE))
            } else if matches!(level.solid(cell), 'B' | '\'') || (y < 0 && level.solid(cell) != '#')
            {
                // Aussi derriere les tuyaux et les blocs : ils ne remplissent pas
                // toute leur case.
                // Le bord des trous continue jusqu'en bas.
                let hole = |x: usize| level.deep.get(x) == Some(&false);
                let left = usize::from(x > 0 && hole(x - 1)) * ground::LEFT;
                let right = usize::from(hole(x + 1)) * ground::RIGHT;
                Sprite {
                    color: Color::srgb(0.34, 0.3, 0.42),
                    ..ground_sprite(art, theme, cell, left | right)
                }
            } else {
                continue;
            };
            let place = Transform::from_translation(center(cell).extend(-2.0));
            commands.spawn((LevelEntity, sprite, place));
        }
    }
}

/// Images par seconde de la lueur de la lave.
const LAVA_FPS: f32 = 5.0;

/// Un palmier ou un mat, pose au bas de sa case, derriere tout le reste.
fn spawn_scenery(commands: &mut Commands, art: &Art, level: &Level, cell: IVec2) {
    let theme = level.theme;
    if theme == Theme::Haunted {
        spawn_light(commands, art, 0, center(cell));
        return;
    }
    if level.is_dark(center(cell).x) {
        spawn_light(commands, art, light::LANTERN, center(cell));
        return;
    }
    let fps = if theme == Theme::Pirate { 8.0 } else { 5.0 };
    let sprite = symbol_sprite(art, theme, '!');
    let size = sprite.custom_size.unwrap_or_default();
    let base = center(cell) - Vec2::Y * TILE / 2.0;
    commands.spawn((
        LevelEntity,
        Swaying { first: 0, fps },
        Sprite {
            // Un palmier sur deux penche de l'autre cote.
            flip_x: theme == Theme::Island && cell.x % 2 == 0,
            ..sprite
        },
        Transform::from_translation((base + Vec2::Y * size.y / 2.0).extend(-1.5)),
    ));
}

/// Une case de sol. `kind` : ses bords a l'air libre, ou une pente (voir
/// `ground` dans art.rs).
pub fn ground_sprite(art: &Art, theme: Theme, cell: IVec2, kind: usize) -> Sprite {
    Sprite {
        color: wreck::tint(theme),
        ..art.grounds.sprite(ground::image(theme, cell, kind))
    }
}

/// Les cotes a l'air libre de cette case de sol.
fn ground_edges(file: &LevelFile, cell: IVec2) -> usize {
    let closed = |step: IVec2| {
        let next = cell + step;
        let symbol = file.at(next);
        // Autour du niveau et des tours, tout est plein.
        !(0..file.width() as i32).contains(&next.x)
            || next.y < 0
            || next.y >= file.roof(next.x)
            || SOLID.contains(symbol)
            || SLOPES.contains(symbol)
            || veil::covers(file, next)
    };
    // L'herbe pousse aussi sous une brique, mais pas sous la lave ni au plafond.
    let above = cell + IVec2::Y;
    let buried = matches!(file.at(above), '#' | 'L' | 'f' | NOTE) || veil::covers(file, above);
    let mut edges = 0;
    if !buried && cell.y + 1 < file.ceiling(cell.x) {
        edges |= ground::TOP;
    }
    for (step, edge) in [
        (IVec2::NEG_X, ground::LEFT),
        (IVec2::X, ground::RIGHT),
        (IVec2::NEG_Y, ground::BOTTOM),
    ] {
        if !closed(step) {
            edges |= edge;
        }
    }
    edges
}

/// La touffe posee sur cette case de sol, s'il y en a une : toujours la meme.
pub fn tuft_at(file: &LevelFile, cell: IVec2) -> Option<usize> {
    let free = file.at(cell) == '#' && file.at(cell + IVec2::Y) == '.';
    let dice = (cell.x as u32)
        .wrapping_mul(2_654_435_761)
        .wrapping_add((cell.y as u32).wrapping_mul(40_503));
    let dice = (dice ^ (dice >> 15)) as usize % 100;
    let inside = cell.y + 1 < file.ceiling(cell.x);
    // De hautes herbes, la ou le sol est vert.
    let lush = matches!(file.theme, Theme::Meadow | Theme::Haunted);
    match dice {
        _ if !free || !inside => None,
        ..24 => Some(dice % tuft::KINDS),
        24..56 if lush => Some(tuft::TALL),
        _ => None,
    }
}

fn spawn_tufts(commands: &mut Commands, art: &Art, file: &LevelFile) {
    for (cell, _) in file.cells() {
        let Some(kind) = tuft_at(file, cell) else {
            continue;
        };
        // Un corail a pris sa place.
        if coral_at(file, cell).is_some() {
            continue;
        }
        // Au fond de la mer, des algues plutot que les fleurs de l'ile.
        let theme = if is_wet(file, cell + IVec2::Y) {
            Theme::Ocean
        } else {
            file.theme
        };
        let first = theme.row() * tuft::COLUMNS + kind * tuft::FRAMES;
        let mut entity = commands.spawn((
            LevelEntity,
            Swaying { first, fps: 7.0 },
            Supple::default(),
            art.tufts.sprite(first),
            // Derriere tout ce qui bouge.
            Transform::from_translation(center(cell + IVec2::Y).extend(-0.2)),
        ));
        // Les cristaux de la grotte.
        if (file.theme, kind) == (Theme::Cave, tuft::CRYSTALS) {
            entity.insert(Gleam {
                shift: Vec2::new(0.0, -0.3 * TILE),
                ..Gleam::calm(gleam::CRYSTAL, 2.6 * TILE, 0.45)
            });
        }
    }
}

fn saw_sprite(art: &Art) -> Sprite {
    Sprite {
        custom_size: Some(SAW_SIZE),
        ..art.saw.sprite(0)
    }
}

/// Deux images en alternance.
fn slope_kind(symbol: char) -> usize {
    if symbol == '|' {
        ground::FALLS
    } else {
        ground::RISES
    }
}

/// Une case de sol : ses bords, ou sa pente (voir `ground` dans art.rs).
fn ground_kind(file: &LevelFile, cell: IVec2, symbol: char) -> Option<usize> {
    let above = file.at(cell + IVec2::Y);
    match symbol {
        '/' | '|' => Some(slope_kind(symbol)),
        // La case juste en dessous d'une pente.
        '#' if SLOPES.contains(above) => Some(slope_kind(above) + ground::BELOW),
        '#' => Some(ground_edges(file, cell)),
        _ => None,
    }
}

/// Un faux mur : exactement le sol qu'il y aurait la, et son dessus.
pub fn veil_sprite(
    art: &Art,
    file: &LevelFile,
    cell: IVec2,
) -> (Sprite, Option<(Sprite, Transform)>) {
    let kind = ground_edges(file, cell);
    let top = top_of(art, file, cell, '#', 0, Some(kind));
    (ground_sprite(art, file.theme, cell, kind), top)
}

/// L'image d'un symbole tout seul, pour la palette de l'editeur.
pub fn symbol_sprite(art: &Art, theme: Theme, symbol: char) -> Sprite {
    if let Some(kind) = enemy::Kind::from_symbol(symbol) {
        return kind.sprite(art, theme);
    }
    if let Some(item) = Item::from_symbol(symbol) {
        return item.sprite(art, theme);
    }
    match symbol {
        _ if is_lucky(symbol) => lucky_sprite(art, symbol),
        '#' => ground_sprite(art, theme, IVec2::ZERO, ground::TOP),
        'B' => brick_sprite(art, theme),
        '_' => art.blocks.sprite(block::STEEL + theme.row()),
        '\'' => art.blocks.sprite(block::TNT),
        NOTE => art.blocks.sprite(block::NOTE),
        'T' => art.pipes.sprite(4 * theme.row()),
        'I' => art.blocks.sprite(block::ICE),
        'S' => Sprite {
            custom_size: Some(Vec2::new(TILE, 2.0 * TILE)),
            ..art.springs.sprite(0)
        },
        '<' | '>' => Sprite {
            flip_x: symbol == '<',
            ..art.blocks.sprite(block::BELT)
        },
        'Q' | 'q' => {
            let sheet = match theme {
                Theme::Ice => &art.ice_cannon,
                _ => &art.cannon,
            };
            Sprite {
                custom_size: Some(GUN),
                flip_x: symbol == 'q',
                ..sheet.sprite(0)
            }
        }
        '/' | '|' => ground_sprite(art, theme, IVec2::ZERO, slope_kind(symbol)),
        '~' => platform_sprite(art, platform::CRUMBLE),
        '1' => platform_sprite(art, platform::BLINK),
        '2' => platform_sprite(art, platform::BLINK + platform::PARTS),
        '%' => Sprite {
            custom_size: Some(CLOUD),
            ..art.cloud.sprite(1)
        },
        'm' => platform_sprite(art, platform::SLIDE),
        'w' => platform_sprite(art, platform::LIFT),
        PULLEY => pulley::sprite(art, theme),
        BOX => boxes::sprite(art),
        PLATE | SUMMONED => switch::sprite(art, symbol),
        TIDE => art.fireball.sprite(0),
        GRINDER => scrap::roller_sprite(art),
        CHUTE => scrap::chute_sprite(art),
        VEIL => Sprite {
            color: Color::srgba(1.0, 1.0, 1.0, 0.55),
            ..ground_sprite(art, theme, IVec2::ZERO, ground::TOP)
        },
        CLIMBER => climber::sprite(art, theme),
        current::LEFT | current::RIGHT | current::UP | current::DOWN => {
            current::sprite(art, symbol)
        }
        ';' => art.ropes.sprite(rigging::first(theme) + rigging::TIP),
        'O' => Sprite {
            custom_size: Some(WHALE),
            ..art.whale.sprite(1)
        },
        'L' => art
            .liquids
            .sprite(LOOP * liquid::row(liquid::LAVA, IVec2::ZERO, true)),
        'f' => art.fireball.sprite(0),
        '^' | 'v' => art
            .spikes
            .sprite(LOOP * spike::row(theme, 0, symbol == 'v')),
        'X' => saw_sprite(art),
        'C' => press_sprite(art, theme),
        'M' if theme == Theme::Pirate => art.traps.looped(trap::SHELL),
        'M' => art.traps.looped(trap::METEOR),
        'G' => art.drifters.looped(drifter::GHOST),
        'J' => art.drifters.looped(drifter::JELLY),
        '@' => art.drifters.looped(drifter::URCHIN),
        ',' => art.drifters.looped(drifter::PIRANHA),
        'l' => art.gadgets.sprite(gadget::EMITTER * LOOP),
        'i' => icicle::sprite(art, theme, 0),
        'e' => mine::sprite(art),
        'x' | 'y' | 'z' => plant::sprite(art, theme, symbol),
        'Y' => geyser::sprite(art, theme),
        'P' => hero::sprite(art, 0),
        'F' => art.flag.sprite(0),
        '[' | ']' | '{' | '}' => door_sprite(art, theme),
        '"' | '\u{2}' => art.blocks.sprite(block::PIPE_IN),
        '\\' | '\u{3}' => art.blocks.sprite(block::PIPE_OUT),
        'A' | 'D' => art.traps.looped(trap::PORTAL_IN),
        'a' | 'd' => art.traps.looped(trap::PORTAL_OUT),
        '!' if theme == Theme::Pirate => scenery(theme, art.mast.sprite(0)),
        '!' if theme == Theme::Haunted => art.night_lights.sprite(0),
        '!' => scenery(theme, art.palm.sprite(0)),
        // Effacer, et ce qui n'a pas d'image.
        _ => Sprite::from_color(Color::srgba(1.0, 0.35, 0.3, 0.45), Vec2::splat(TILE)),
    }
}

/// Un grand decor, a sa taille en jeu.
fn scenery(theme: Theme, sprite: Sprite) -> Sprite {
    let size = match theme {
        Theme::Pirate => Vec2::new(96.0, 144.0) * 2.0,
        _ => Vec2::new(60.0, 80.0) * 2.0,
    };
    Sprite {
        custom_size: Some(size),
        ..sprite
    }
}

/// La brique de ce monde, ou une caisse.
pub fn brick_sprite(art: &Art, theme: Theme) -> Sprite {
    art.blocks.sprite(block::BRICKS + theme.row())
}

/// Une plateforme d'une seule case. `kind` : sa premiere ligne.
fn platform_sprite(art: &Art, kind: usize) -> Sprite {
    art.platforms.sprite((kind + platform::ALONE) * LOOP)
}

/// Un bloc surprise, violet s'il contient n'importe quoi.
fn lucky_image(symbol: char) -> usize {
    if symbol == '=' {
        block::MYSTERY
    } else {
        block::LUCKY
    }
}

fn lucky_sprite(art: &Art, symbol: char) -> Sprite {
    art.blocks.sprite(lucky_image(symbol))
}

/// Une case telle qu'on la voit en jeu : le sol a ses bords, le tuyau ses
/// morceaux.
pub fn tile_sprite(art: &Art, file: &LevelFile, cell: IVec2, symbol: char) -> Sprite {
    match symbol {
        '#' | '/' | '|' | 'T' => block_sprite(art, file, cell, symbol),
        'L' | 'f' => {
            let surface = !matches!(file.at(cell + IVec2::Y), 'L' | 'f');
            let row = liquid::row(liquid::LAVA, cell, surface);
            art.liquids.sprite(LOOP * row)
        }
        _ => symbol_sprite(art, file.theme, symbol),
    }
}

/// Le dessus de cette case, si son monde est en relief (voir tops.rs).
pub fn tile_top(
    art: &Art,
    file: &LevelFile,
    cell: IVec2,
    symbol: char,
) -> Option<(Sprite, Transform)> {
    if !SOLID.contains(symbol) && !SLOPES.contains(symbol) {
        return None;
    }
    let atlas = block_sprite(art, file, cell, symbol).texture_atlas;
    let image = atlas.map_or(0, |atlas| atlas.index);
    let kind = ground_kind(file, cell, symbol);
    top_of(art, file, cell, symbol, image, kind)
}

fn block_sprite(art: &Art, file: &LevelFile, cell: IVec2, symbol: char) -> Sprite {
    let theme = file.theme;
    let above = file.at(cell + IVec2::Y);
    match symbol {
        _ if is_lucky(symbol) => lucky_sprite(art, symbol),
        '#' | '/' | '|' => {
            let kind = ground_kind(file, cell, symbol).unwrap_or_default();
            ground_sprite(art, theme, cell, kind)
        }
        'B' => brick_sprite(art, theme),
        '_' | '\'' | NOTE => symbol_sprite(art, theme, symbol),
        'Q' | 'q' => {
            let sheet = match theme {
                Theme::Ice => &art.ice_cannon,
                _ => &art.cannon,
            };
            let mut sprite = sheet.sprite(0);
            sprite.custom_size = Some(GUN);
            sprite.flip_x = symbol == 'q';
            sprite
        }
        'I' => art.blocks.sprite(block::ICE),
        'S' => {
            let mut sprite = art.springs.sprite(0);
            sprite.custom_size = Some(Vec2::new(TILE, 2.0 * TILE));
            sprite
        }
        '<' | '>' => {
            let mut sprite = art.blocks.sprite(block::BELT);
            sprite.flip_x = symbol == '<';
            sprite
        }
        // Un des quatre morceaux de tuyau.
        _ => {
            let top = above != 'T';
            // Deux tuyaux colles restent deux tuyaux.
            let left = file.pipe_left(cell) == Some(cell.x);
            let part = 2 * usize::from(!top) + usize::from(!left);
            art.pipes.sprite(4 * theme.row() + part)
        }
    }
}

fn spawn_hazard(commands: &mut Commands, art: &Art, file: &LevelFile, hazard: &Hazard) {
    let home = hazard.home;
    let cell = (home / TILE).floor().as_ivec2();
    let theme = file.theme;
    if hazard.trap == Trap::Lava {
        // La lave elle-meme bouge comme l'eau : voir water.rs.
        if file.at(cell + IVec2::Y) == '.' {
            commands.spawn((
                LevelEntity,
                art.liquids.sprite(liquid::GLOW * LOOP),
                Animated::looped(liquid::GLOW, LAVA_FPS),
                // Derriere tout ce qui bouge, et posee sur les vagues.
                Transform::from_translation((home + Vec2::Y * 0.75 * TILE).extend(-0.3)),
            ));
        }
        return;
    }
    if hazard.trap == Trap::Grinder {
        scrap::spawn_grinder(commands, art, file, home);
        return;
    }
    if let Trap::Scrap(ride) = hazard.trap
        && ride.turn == 0
    {
        scrap::spawn_chute(commands, art, hazard);
    }
    let looped =
        |sheet: &Sheet, row, fps| (sheet.sprite(row * LOOP), Some(Animated::looped(row, fps)));
    let trap = |row, fps| (art.traps.looped(row), Some(Animated::looped(row, fps)));
    let (mut sprite, animation) = match hazard.trap {
        Trap::Lava | Trap::Grinder => return,
        Trap::Scrap(ride) => (art.scrap.sprite(ride.turn % scrap::LOOKS), None),
        Trap::Cactus => looped(&art.cactus, 0, 5.0),
        Trap::FloorSpikes | Trap::CeilingSpikes => {
            let ceiling = hazard.trap == Trap::CeilingSpikes;
            looped(&art.spikes, spike::row(theme, cell.x, ceiling), 8.0)
        }
        Trap::Fireball => looped(&art.fireball, 0, 14.0),
        Trap::Saw => (
            saw_sprite(art),
            Some(Animated {
                first: 0,
                frames: SAW_FRAMES,
                fps: 24.0,
            }),
        ),
        Trap::Crusher { .. } => (press_sprite(art, theme), None),
        Trap::Meteor { .. } if theme == Theme::Pirate => trap(trap::SHELL, 14.0),
        Trap::Meteor { .. } => trap(trap::METEOR, 14.0),
        Trap::Cannon { ice: true, .. } => trap(trap::ICE_SHOT, 10.0),
        Trap::Cannon { .. } => trap(trap::CANNONBALL, 12.0),
        Trap::Jelly => (
            art.drifters.looped(drifter::JELLY),
            Some(Animated::looped(drifter::JELLY, 8.0)),
        ),
        Trap::Urchin => (
            art.drifters.looped(drifter::URCHIN),
            Some(Animated::looped(drifter::URCHIN, 6.0)),
        ),
        Trap::Piranha { .. } => (
            art.drifters.looped(drifter::PIRANHA),
            Some(Animated::looped(drifter::PIRANHA, 14.0)),
        ),
        Trap::Laser { .. } => looped(&art.gadgets, gadget::BEAM, 14.0),
    };
    let mut anchor = Anchor::CENTER;
    if hazard.trap == Trap::Cactus {
        // L'image depasse d'une case vers le haut, et un sur deux est retourne.
        sprite.custom_size = Some(Vec2::new(1.5, 2.0) * TILE);
        sprite.flip_x = (home.x / TILE) as i32 % 2 == 0;
        anchor = Anchor(Vec2::new(0.0, -0.25));
    }
    if let Trap::Scrap(_) = hazard.trap {
        sprite.custom_size = Some(scrap::SCRAP);
    }
    if let Trap::Cannon { side, .. } = hazard.trap {
        // Sa fumee, ou son givre, reste derriere lui.
        sprite.flip_x = side > 0.0;
    }
    let depth = match hazard.trap {
        // Il sort du tube.
        Trap::Cannon { ice: true, .. } => 0.2,
        // Entre les rouleaux, et derriere sa goulotte.
        Trap::Scrap(_) => 0.35,
        // Derriere la lave, pour en sortir.
        Trap::Fireball => -1.0,
        Trap::FloorSpikes | Trap::Cactus | Trap::CeilingSpikes | Trap::Urchin => 0.0,
        _ => 2.5,
    };
    if let Trap::Laser { length } = hazard.trap {
        sprite.custom_size = Some(Vec2::new(TILE, length));
        sprite.image_mode = SpriteImageMode::Tiled {
            tile_x: false,
            tile_y: true,
            stretch_value: 2.0,
        };
        for (impact, y) in [(false, 0.0), (true, -length)] {
            let row = if impact {
                gadget::IMPACT
            } else {
                gadget::EMITTER
            };
            commands.spawn((
                LevelEntity,
                LaserPart {
                    hazard: *hazard,
                    impact,
                },
                Sprite {
                    color: Color::WHITE.with_alpha(if impact { 0.0 } else { 1.0 }),
                    ..art.gadgets.sprite(row * LOOP)
                },
                Transform::from_translation((home + Vec2::Y * y).extend(2.6)),
            ));
        }
    }
    if let Trap::Crusher { .. } = hazard.trap {
        commands.spawn((
            LevelEntity,
            Rod(*hazard),
            art.crusher.sprite(press_first(theme) + PRESS_FRAMES),
            // Derriere la presse.
            Transform::from_translation(home.extend(2.4)),
        ));
    }
    let position = hazard.pose(0.0).center.extend(depth);
    let mut entity = commands.spawn((
        LevelEntity,
        *hazard,
        sprite,
        anchor,
        Transform::from_translation(position),
    ));
    if matches!(hazard.trap, Trap::Fireball | Trap::Meteor { .. }) {
        entity.insert(Gleam::flame(gleam::FIRE, 3.6 * TILE));
    }
    if let Some(animation) = animation {
        entity.insert(animation);
    }
}

/// Un nuage, devant le heros : ses pieds disparaissent dedans.
fn spawn_cloud(commands: &mut Commands, art: &Art, theme: Theme, index: usize, count: usize) {
    // Il prend un peu la couleur du monde.
    let tint = match theme {
        Theme::Cave => Color::srgb(0.68, 0.62, 0.74),
        Theme::Haunted => Color::srgb(0.72, 0.68, 0.86),
        Theme::Space => Color::srgb(0.80, 0.84, 0.98),
        Theme::Castle => Color::srgb(0.74, 0.60, 0.66),
        Theme::Pirate => Color::srgb(1.0, 0.86, 0.84),
        _ => Color::WHITE,
    };
    let middle = (count as f32 - 1.0) / 2.0;
    let puffs = (0..count).map(|i| (cloud_image(i, count), (i as f32 - middle) * TILE, false));
    for (image, offset, face) in puffs.chain([(CLOUD_FACE, 0.0, true)]) {
        commands.spawn((
            LevelEntity,
            CloudPuff {
                index,
                offset,
                face,
            },
            Sprite {
                custom_size: Some(CLOUD),
                color: tint,
                ..art.cloud.sprite(image)
            },
            // cloud_movement le place.
            Transform::from_xyz(-TILE, -1000.0, if face { 3.6 } else { 3.5 }),
        ));
    }
}

/// Le mat pose dans cette case, et le drapeau de ce monde : leurs images, et
/// leur place autour du milieu du mat.
fn flag_pieces(art: &Art, theme: Theme) -> [(Sprite, Vec3); 2] {
    let size = FLAG_SIZE.as_vec2() * 2.0;
    let pole = Sprite {
        custom_size: Some(POLE_SIZE),
        ..Sprite::from_image(art.flag_pole.clone())
    };
    let flag = Sprite {
        custom_size: Some(size),
        ..art.finish_flag.sprite(theme.row() * FLAG_FRAMES)
    };
    [
        // La boule doree depasse en haut.
        (pole, Vec3::new(0.0, (POLE_SIZE.y - POLE) / 2.0, 0.0)),
        (flag, Vec3::new(4.0 + size.x / 2.0, FLAG_TOP, 0.1)),
    ]
}

/// Du milieu de sa case au milieu du mat.
const POLE_SHIFT: f32 = (POLE - TILE) / 2.0;

/// Le drapeau d'arrivee, pour l'editeur, s'il etait ici.
pub fn flag_preview(art: &Art, theme: Theme, base: Vec2) -> [(Sprite, Vec3); 2] {
    let middle = (base + Vec2::Y * POLE_SHIFT).extend(0.0);
    flag_pieces(art, theme).map(|(sprite, place)| (sprite, middle + place))
}

fn spawn_flag(commands: &mut Commands, art: &Art, theme: Theme, base: Vec2) {
    let middle = base + Vec2::Y * POLE_SHIFT;
    let [(pole, pole_place), (flag, flag_place)] = flag_pieces(art, theme);
    commands.spawn((
        LevelEntity,
        Visibility::default(),
        Transform::from_translation(middle.extend(1.0)),
        children![
            (pole, Transform::from_translation(pole_place)),
            (
                Flag,
                flag,
                Animated {
                    first: theme.row() * FLAG_FRAMES,
                    frames: FLAG_FRAMES,
                    fps: 9.0,
                },
                Transform::from_translation(flag_place),
            ),
        ],
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un petit niveau valide, avec sa derniere ligne au choix.
    fn level(last: &str) -> String {
        let mut tiles = vec!["....".to_string(); HEIGHT - 2];
        tiles.push("P..F".into());
        tiles.push(last.into());
        serde_json::json!({ "name": "test", "tiles": tiles }).to_string()
    }

    #[test]
    fn game_levels_are_valid() {
        let levels = Levels::load(); // panique si un fichier est invalide
        let files = fs::read_dir("assets/levels").unwrap().count();
        assert_eq!(levels.all().count(), files, "numero manquant ?");
        assert_eq!(levels.secrets().count(), SECRETS);
    }

    /// En pause et apres une defaite, l'astuce a deux lignes (voir scene.rs).
    #[test]
    fn hints_are_short() {
        let levels = Levels::load();
        for (number, _) in levels.all() {
            let file = levels.get(number).unwrap();
            for hint in [&file.hint, &file.hint_en] {
                assert!(hint.chars().count() <= 118, "niveau {number} : {hint}");
            }
        }
    }

    /// Les salles dont le sol est en briques sont des souterrains ; les trous,
    /// la mer et les fosses n'en sont pas.
    #[test]
    fn cellars_are_not_holes() {
        let levels = Levels::load();
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            let starts = |x: &usize| level.cellars[*x] && (*x == 0 || !level.cellars[x - 1]);
            let rooms = (0..level.cellars.len()).filter(starts).count();
            let wanted = match number {
                15.. => 0,
                6 | 7 => 1,
                2 => 3,
                _ => 2,
            };
            // Et celle ou mene un tuyau secret.
            let wanted = wanted + usize::from(!level.pipes.is_empty());
            assert_eq!(rooms, wanted, "niveau {number}");
        }
        let level = Level::new(levels.get(1).unwrap());
        let at = |x: f32, y: f32| Vec2::new(x, y) * TILE;
        // Dans la salle ; au-dessus ; dans un trou ; au bord de la sortie.
        assert!(level.in_cellar(at(158.0, -3.0), false));
        assert!(!level.in_cellar(at(158.0, 2.5), true));
        assert!(!level.in_cellar(at(39.0, -3.0), false));
        assert!(!level.in_cellar(at(158.0, 1.0), false) && level.in_cellar(at(158.0, 1.0), true));
    }

    /// Du haut de chaque plateforme, on saute sans se cogner au bord du monde.
    #[test]
    fn the_sky_leaves_room_to_jump() {
        let levels = Levels::load();
        let level = Level::new(levels.get(1).unwrap());
        // Les feuillages, en haut de la plante.
        let top = IVec2::new(158, HEIGHT as i32 - 3);
        assert!((0..6).all(|up| !level.is_solid(top + IVec2::Y * up)));
        assert_eq!(level.headroom(158.5 * TILE), SKY as f32 * TILE);
        // Une arene et l'eau gardent leur plafond.
        for number in [4, 11] {
            let level = Level::new(levels.get(number).unwrap());
            let boss = level.boss.as_ref().unwrap().center();
            assert!(!level.skies[(boss / TILE) as usize], "niveau {number}");
        }
    }

    /// Une grosse piece est plus grande qu'une case : posee au sol, elle ne s'y
    /// enfonce pas.
    #[test]
    fn medals_do_not_sink_into_the_ground() {
        let levels = Levels::load();
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            for (item, place) in &level.items {
                let below = *place - Vec2::Y * (item.size().y / 2.0);
                let sinks = matches!(item, Item::Medal(_)) && level.is_ground(below);
                assert!(!sinks, "niveau {number} : {}", *place / TILE);
            }
        }
    }

    /// Cache dans un faux mur, un tresor ne se voit pas de dehors, meme une
    /// grosse piece, plus grande que sa case. Une petite piece peut servir
    /// d'indice, a l'entree.
    #[test]
    fn hidden_treasures_cannot_be_seen() {
        let levels = Levels::load();
        let mut seen = Vec::new();
        let mut count = 0;
        for (number, _) in levels.all() {
            let file = levels.get(number).unwrap();
            let level = Level::new(file);
            for (item, place) in &level.items {
                let cell = (*place / TILE).floor().as_ivec2();
                let sides = [IVec2::X, -IVec2::X, IVec2::Y, -IVec2::Y];
                let touches = sides.iter().any(|side| file.at(cell + *side) == VEIL);
                if matches!(item, Item::Coin | Item::Checkpoint) || !touches {
                    continue;
                }
                count += 1;
                let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
                let out = corners.iter().any(|&(x, y)| {
                    let corner = *place + Vec2::new(x, y) * 22.0;
                    let at = (corner / TILE).floor().as_ivec2();
                    !veil::covers(file, at)
                });
                if out {
                    seen.push(format!("niveau {number} : {cell}"));
                }
            }
        }
        assert!(seen.is_empty(), "{seen:#?}");
        assert!(count > 5, "{count}");
    }

    /// Sur une petite plateforme, la grosse piece est bien au milieu.
    #[test]
    fn medals_are_centered_on_their_platform() {
        let levels = Levels::load();
        let mut count = 0;
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            for (_, place) in level
                .items
                .iter()
                .filter(|(item, _)| matches!(item, Item::Medal(_)))
            {
                let cell = (*place / TILE).floor().as_ivec2();
                let floor = |x: i32| level.is_solid(cell + IVec2::new(x, -1));
                let wall = |x: i32| level.is_solid(cell + IVec2::X * x);
                let [left, right] = [-1, 1].map(|side| {
                    let size = (1..10).take_while(|x| floor(x * side)).count() as i32;
                    (size, wall((size + 1) * side))
                });
                let ledge = left.0 + right.0 < 9 && !left.1 && !right.1;
                if floor(0) && ledge {
                    assert_eq!(left.0, right.0, "niveau {number} : {cell}");
                    count += 1;
                }
            }
        }
        assert!(count > 10, "{count}");
    }

    /// Une salle secrete est fermee : un trou creuse juste a cote mangerait son
    /// mur, et l'on tomberait dans le vide.
    #[test]
    fn secret_rooms_have_walls() {
        let levels = Levels::load();
        let mut count = 0;
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            let gems = level.items.iter().filter(|(item, _)| *item == Item::Gem);
            let mut inside: Vec<_> = gems.map(|(_, place)| *place).collect();
            inside.extend(level.pipes.iter().map(|(_, place)| *place));
            inside.retain(|place| place.y < 0.0 && !level.is_bathing(place.x));
            for place in inside {
                let mut next = vec![(place / TILE).floor().as_ivec2()];
                let mut room = HashSet::new();
                while let Some(cell) = next.pop() {
                    if cell.y >= 0 || level.is_solid(cell) || !room.insert(cell) {
                        continue;
                    }
                    assert!(cell.y > -DEPTH, "niveau {number} : ouverte en {cell}");
                    next.extend([IVec2::X, -IVec2::X, IVec2::Y, -IVec2::Y].map(|to| cell + to));
                }
                count += 1;
            }
        }
        assert!(count > 20, "{count}");
    }

    /// Un nouveau monde : lui dessiner un embleme dans generate_sprites.py.
    #[test]
    fn every_world_has_its_flag() {
        let png = fs::read("assets/finish_flag.png").unwrap();
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        let cell = FLAG_SIZE + 2;
        let rows = Theme::DIMENSIONS.len() as u32 + 2;
        assert_eq!(side(16), cell.x * FLAG_FRAMES as u32);
        assert_eq!(side(20), cell.y * rows);
    }

    #[test]
    fn game_levels_are_translated() {
        let levels = Levels::load();
        for level in levels.files.iter().chain(&levels.secret) {
            assert!(!level.name_en.is_empty(), "{}", level.name);
            assert_eq!(
                level.hint.is_empty(),
                level.hint_en.is_empty(),
                "{}",
                level.name
            );
        }
    }

    #[test]
    fn bad_levels_are_rejected() {
        let error = |text: &str| LevelFile::parse(text).err().unwrap();
        assert!(LevelFile::parse(&level("####")).is_ok());
        assert!(error(&level("###")).contains("ligne 15 : 3 cases"));
        assert!(error(&level("##§#")).contains("symbole inconnu '§'"));
        assert!(LevelFile::parse(&level("^Lfv")).is_ok());
        assert!(error(&level("#A##")).contains("portail A"));
        assert!(error(&level("##P#")).contains("depart"));
        assert!(error(r#"{"name": "a", "tiles": []}"#).contains("0 lignes"));
    }

    #[test]
    fn towers_are_above_the_level() {
        let tower = |x: usize, tiles: &[&str]| {
            let mut file: serde_json::Value = serde_json::from_str(&level("####")).unwrap();
            file["towers"] = serde_json::json!([{ "x": x, "tiles": tiles }]);
            LevelFile::parse(&file.to_string())
        };
        assert!(tower(3, &["##"]).is_err());
        assert!(tower(1, &["##", "#"]).is_err());
        assert!(tower(1, &["§"]).is_err());
        let file = tower(1, &["#o", ".#"]).unwrap();
        let (low, high) = (HEIGHT as i32, HEIGHT as i32 + 1);
        assert_eq!(file.at(IVec2::new(1, high)), '#');
        assert_eq!(file.at(IVec2::new(2, high)), 'o');
        assert_eq!(file.at(IVec2::new(2, low)), '#');
        assert_eq!(file.at(IVec2::new(0, low)), '.');
        assert_eq!(file.at(IVec2::new(1, high + 1)), '.');
        assert_eq!(file.total_coins(), 1);
        let level = Level::new(&file);
        assert_eq!(level.height, high + 1);
        // Ferme a cote de la tour et au-dessus, ouvert dedans.
        assert!(level.is_solid(IVec2::new(0, low)) && !level.is_solid(IVec2::new(0, low - 1)));
        assert!(!level.is_solid(IVec2::new(1, low)) && level.is_solid(IVec2::new(2, low)));
        assert!(!level.is_solid(IVec2::new(2, high)) && level.is_solid(IVec2::new(2, high + 1)));
        assert_eq!(
            [0.5, 1.5].map(|x| level.headroom(x * TILE)),
            [0.0, 2.0 * TILE]
        );
    }

    #[test]
    fn the_ground_shows_its_free_sides() {
        let mut tiles = vec![".....".to_string(); HEIGHT - 4];
        tiles.extend([".#...", ".....", "P..F.", "##.##"].map(String::from));
        let json = serde_json::json!({ "name": "test", "tiles": tiles }).to_string();
        let file: LevelFile = serde_json::from_str(&json).unwrap();
        let edges = |x, y| ground_edges(&file, IVec2::new(x, y));
        let (top, left, right) = (ground::TOP, ground::LEFT, ground::RIGHT);
        assert_eq!(edges(1, 3), top | left | right | ground::BOTTOM);
        // Le bord du niveau et son fond restent pleins.
        assert_eq!((edges(0, 0), edges(1, 0)), (top, top | right));
        assert_eq!((edges(3, 0), edges(4, 0)), (top | left, top));
    }

    #[test]
    fn tufts_grow_only_on_free_ground() {
        for file in &Levels::load().files {
            let tufts = file
                .cells()
                .filter(|(cell, _)| tuft_at(file, *cell).is_some());
            for (cell, symbol) in tufts {
                assert_eq!((symbol, file.at(cell + IVec2::Y)), ('#', '.'));
            }
        }
    }
}
