//! L'editeur de niveaux : on dessine sur le vrai niveau, avec les symboles de
//! level.rs, puis on l'essaie aussitot.

use std::collections::HashSet;

use bevy::{
    camera::ScalingMode,
    input::{
        keyboard::{Key, KeyboardInput},
        mouse::{MouseMotion, MouseScrollUnit, MouseWheel},
    },
    prelude::*,
    window::PrimaryWindow,
};

use crate::{
    areas::{self, CAPTAIN, JELLY, KRAKEN, KURO, QUEEN, RAZE, SCARAB, TOWER, is_area},
    art::{Art, LOOP, gadget},
    background::scroll_background,
    boss::BossArt,
    camera::{GameCamera, camera_follow},
    clip::{Area, Clip},
    draft,
    game::Game,
    hazard::{self, cloud_movement, gun_movement, whale_movement},
    item::{content, is_lucky, wrapped},
    lang::tr,
    level::{
        CUSTOM, DEPTH, HEIGHT, Level, LevelEntity, LevelFile, Levels, Theme, center, spawn_level,
        symbol_sprite,
    },
    menu::AppState,
    mine,
    physics::TILE,
    plant,
    settings::Settings,
    solver::{Search, Skill, Verdict},
    ui::{BIG, MEDIUM, SMALL, UiArt, label},
    workshop::{Workshop, save_error},
};

/// Un outil : son symbole, et ses noms en francais et en anglais.
type Tool = (char, &'static str, &'static str);
type Tab = (&'static str, &'static str, &'static [Tool]);

const ERASER: char = '.';

const TABS: [Tab; 8] = [
    (
        "Sol",
        "Ground",
        &[
            ('#', "Sol", "Ground"),
            ('B', "Brique", "Brick"),
            ('T', "Tuyau", "Pipe"),
            ('I', "Glace", "Ice"),
            ('S', "Ressort", "Spring"),
            ('<', "Tapis roulant vers la gauche", "Conveyor belt, left"),
            ('>', "Tapis roulant vers la droite", "Conveyor belt, right"),
            ('/', "Pente qui monte", "Slope going up"),
            ('|', "Pente qui descend", "Slope going down"),
        ],
    ),
    (
        "Plateformes",
        "Platforms",
        &[
            (
                'm',
                "Plateforme qui va et vient",
                "Platform moving sideways",
            ),
            (
                'w',
                "Plateforme qui monte et descend",
                "Platform moving up and down",
            ),
            ('~', "Sable fragile", "Crumbling sand"),
            ('%', "Nuage où l'on s'enfonce", "Cloud you sink into"),
            ('1', "Plateforme qui clignote", "Blinking platform"),
            (
                '2',
                "Plateforme qui clignote, en alternance",
                "Blinking platform, the other half",
            ),
            (
                ';',
                "Corde où se balancer, et son mât",
                "Rope to swing on, and its mast",
            ),
        ],
    ),
    (
        "Ennemis",
        "Enemies",
        &[
            ('E', "Marcheur", "Walker"),
            (
                'H',
                "Piquant : ne pas sauter dessus",
                "Spiky: don't jump on it",
            ),
            ('R', "Sauteur", "Hopper"),
            ('N', "Cracheur", "Spitter"),
            ('K', "Fonceur", "Charger"),
            ('V', "Volant", "Flyer"),
            (
                '-',
                "Tortue : sa carapace se lance",
                "Turtle: kick its shell",
            ),
            ('j', "Rover", "Rover"),
            (
                'u',
                "Requin, seulement dans l'eau",
                "Shark, only in the water",
            ),
            (
                ',',
                "Piranha qui bondit hors de la mer",
                "Piranha leaping out of the sea",
            ),
            (
                'x',
                "Plante qui croque, sur un tuyau",
                "Biting plant, on a pipe",
            ),
            (
                'y',
                "Plante qui crache, sur un tuyau",
                "Spitting plant, on a pipe",
            ),
            (
                'z',
                "Plante sournoise, dans un tuyau",
                "Sneaky plant, inside a pipe",
            ),
        ],
    ),
    (
        "Pièges",
        "Traps",
        &[
            ('L', "Lave", "Lava"),
            ('f', "Lave et boule de feu", "Lava and fireball"),
            ('^', "Piques", "Spikes"),
            ('v', "Piques au plafond", "Ceiling spikes"),
            ('i', "Stalactite qui tombe", "Falling stalactite"),
            ('X', "Scie", "Saw"),
            ('C', "Presse", "Crusher"),
            ('M', "Météorites", "Meteors"),
            ('G', "Fantôme", "Ghost"),
            ('J', "Méduse", "Jellyfish"),
            ('@', "Oursin", "Sea urchin"),
            ('l', "Laser", "Laser"),
            ('Q', "Canon vers la gauche", "Cannon, left"),
            ('q', "Canon vers la droite", "Cannon, right"),
            ('e', "Mine accrochée au fond", "Mine chained to the bottom"),
            (
                'Y',
                "Geyser : il lance le héros",
                "Geyser: launches the hero",
            ),
            ('O', "Baleine et son jet", "Whale and its spout"),
        ],
    ),
    (
        "Surprises",
        "Lucky blocks",
        &[
            ('?', "Bloc surprise : une pièce", "Lucky block: a coin"),
            (
                '=',
                "Bloc mystère : un bonus au hasard",
                "Mystery block: a random item",
            ),
            ('&', "Bloc surprise : une gemme", "Lucky block: a gem"),
            ('9', "Bloc surprise : un cœur", "Lucky block: a heart"),
            (
                '0',
                "Bloc surprise : une flamme de dash",
                "Lucky block: a dash flame",
            ),
            ('3', "Bloc surprise : l'étoile", "Lucky block: the star"),
            ('4', "Bloc surprise : les ailes", "Lucky block: the wings"),
            ('5', "Bloc surprise : la bulle", "Lucky block: the bubble"),
            (
                '6',
                "Bloc surprise : le feu de renard",
                "Lucky block: the fox fire",
            ),
            (
                '7',
                "Bloc surprise : la ronde de flammes",
                "Lucky block: the ring of flames",
            ),
            (
                '8',
                "Bloc surprise : l'éclair",
                "Lucky block: the lightning",
            ),
            (
                ':',
                "Bloc surprise : la pleine lune",
                "Lucky block: the full moon",
            ),
        ],
    ),
    (
        "Bonus",
        "Items",
        &[
            ('o', "Pièce", "Coin"),
            ('$', "Gemme", "Gem"),
            (
                'U',
                "Grosse pièce, trois au maximum",
                "Big coin, three at most",
            ),
            ('h', "Cœur", "Heart"),
            ('*', "Flamme : une charge de dash", "Flame: one dash charge"),
            ('s', "Étoile", "Star"),
            ('W', "Ailes", "Wings"),
            ('b', "Bulle", "Bubble"),
            ('r', "Feu de renard", "Fox fire"),
            ('n', "Ronde de flammes", "Ring of flames"),
            ('t', "Éclair", "Lightning"),
            ('+', "Pleine lune : le loup", "Full moon: the wolf"),
        ],
    ),
    (
        "Parcours",
        "Course",
        &[
            ('P', "Départ", "Start"),
            ('c', "Point de passage", "Checkpoint"),
            ('F', "Drapeau d'arrivée", "Finish flag"),
            ('!', "Décor", "Scenery"),
        ],
    ),
    (
        "Zones",
        "Areas",
        &[
            (
                SCARAB,
                "Boss : le scarabée et son arène",
                "Boss: the scarab and its arena",
            ),
            (
                QUEEN,
                "Boss : la reine et son arène",
                "Boss: the queen and her arena",
            ),
            (
                JELLY,
                "Boss : la gelée et son arène",
                "Boss: the jelly and its arena",
            ),
            (KURO, "Boss : Kuro et son arène", "Boss: Kuro and the arena"),
            (
                CAPTAIN,
                "Boss : le capitaine et son arène",
                "Boss: the captain and the arena",
            ),
            (
                KRAKEN,
                "Boss : le calmar géant et son arène",
                "Boss: the giant squid and its arena",
            ),
            (
                'A',
                "Portail 1 : entrée (ou porte vers le noir)",
                "Portal 1: entrance (or door to the dark)",
            ),
            ('a', "Portail 1 : sortie", "Portal 1: exit"),
            (
                'D',
                "Portail 2 : entrée (ou porte du fond)",
                "Portal 2: entrance (or door out of the dark)",
            ),
            ('d', "Portail 2 : sortie", "Portal 2: exit"),
            (
                '[',
                "Porte 1 : elle s'ouvre avec une touche",
                "Door 1: opens with a key press",
            ),
            (']', "Porte 1 : l'autre bout", "Door 1: the other end"),
            (
                '{',
                "Porte 2 : elle s'ouvre avec une touche",
                "Door 2: opens with a key press",
            ),
            ('}', "Porte 2 : l'autre bout", "Door 2: the other end"),
            (
                TOWER,
                "Tour à grimper : clique encore pour l'agrandir",
                "Tower to climb: click again to make it taller",
            ),
            (RAZE, "Enlever une tour", "Remove a tower"),
        ],
    ),
];

/// Tout ce qu'on peut poser, la gomme comprise.
#[cfg(test)]
pub fn symbols() -> Vec<char> {
    let tools = TABS.iter().flat_map(|(_, _, tools)| tools.iter());
    tools.map(|tool| tool.0).chain([ERASER]).collect()
}

/// Certains outils n'existent que dans certains mondes.
fn exists(symbol: char, level: &LevelFile) -> bool {
    let theme = level.theme;
    match symbol {
        // Dans le noir, ce sont des lumieres.
        '!' if level.dark.is_some() => true,
        KRAKEN => level.water,
        SCARAB..=CAPTAIN => !level.water,
        ',' => theme.has_sea(),
        'u' => level.water || theme == Theme::Island,
        '!' => matches!(theme, Theme::Island | Theme::Pirate | Theme::Haunted),
        _ => true,
    }
}

fn tool_name(symbol: char) -> &'static str {
    let mut tools = TABS.iter().flat_map(|(_, _, tools)| tools.iter());
    let found = tools.find(|tool| tool.0 == symbol);
    found.map_or(tr("Gomme", "Eraser"), |&(_, french, english)| {
        tr(french, english)
    })
}

/// Les mondes, dans l'ordre du jeu.
const WORLDS: [(Theme, &str, &str); 14] = [
    (Theme::Meadow, "Prairie", "Meadow"),
    (Theme::Cave, "Grotte", "Cave"),
    (Theme::Desert, "Désert", "Desert"),
    (Theme::Ice, "Glace", "Ice"),
    (Theme::Haunted, "Bois hanté", "Haunted"),
    (Theme::Clouds, "Nuages", "Clouds"),
    (Theme::Factory, "Usine", "Factory"),
    (Theme::Space, "Espace", "Space"),
    (Theme::Candy, "Bonbons", "Candy"),
    (Theme::Ocean, "Océan", "Ocean"),
    (Theme::Neon, "Néon", "Neon"),
    (Theme::Castle, "Château", "Castle"),
    (Theme::Island, "Île", "Island"),
    (Theme::Pirate, "Pirates", "Pirates"),
];

/// Les vitesses de l'ecran qui avance tout seul. La normale est celle du bateau.
const SPEEDS: [(Option<f32>, &str, &str); 4] = [
    (None, "Non", "No"),
    (Some(60.0), "Lentement", "Slowly"),
    (Some(85.0), "Normalement", "Normally"),
    (Some(115.0), "Vite", "Fast"),
];

const DARKS: [(Option<usize>, &str, &str); 4] = [
    (None, "Non", "No"),
    (Some(40), "Courte", "Short"),
    (Some(70), "Moyenne", "Medium"),
    (Some(100), "Longue", "Long"),
];

/// Ce que fait la souris avec l'outil choisi.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Mode {
    #[default]
    Brush,
    Rectangle,
    Fill,
    /// Choisir un morceau, pour le copier.
    Select,
}

const MODES: [(Mode, &str, &str); 4] = [
    (Mode::Brush, "Pinceau", "Brush"),
    (Mode::Rectangle, "Rectangle", "Rectangle"),
    (Mode::Fill, "Remplir", "Fill"),
    (Mode::Select, "Sélection", "Select"),
];

/// Le prochain clic ne dessine pas : il choisit un endroit.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Aim {
    Paste,
    /// Commencer l'essai ici.
    Begin,
}

/// Ce que demande un bouton ou une touche.
#[derive(Message, Clone, Copy, PartialEq)]
enum Order {
    Tab(usize),
    Pick(char),
    Mode(Mode),
    Undo,
    Redo,
    Copy,
    Cut,
    Paste,
    /// Vide la selection.
    Clear,
    Test,
    /// Essayer a partir de la souris, ou du prochain clic.
    Begin,
    BeginAt(IVec2),
    /// Cherche si on peut finir le niveau, ou arrete de chercher.
    Judge,
    /// Ouvre ou ferme les reglages du niveau.
    Sheet,
    World(Theme),
    Resize(i32),
    /// Monte ou descend le plafond.
    Rise(i32),
    /// L'ecran avance a cette vitesse.
    Scroll(Option<f32>),
    /// La zone sombre, et sa longueur.
    Dark(Option<usize>),
    /// Echap : referme ce qui est ouvert, ou s'en va.
    Escape,
    Leave,
}

/// L'outil sous la souris, dont on montre le nom.
#[derive(Resource, Default)]
struct Hinted(Option<&'static str>);

/// Ce qu'on voit du niveau.
#[derive(Clone, Copy, PartialEq, Debug)]
struct View {
    center: Vec2,
    height: f32,
}

/// Un trait en cours, bouton enfonce.
struct Stroke {
    mode: Mode,
    symbol: char,
    start: IVec2,
    last: IVec2,
}

/// Combien de traits on peut annuler.
const MEMORY: usize = 100;
/// Il s'enregistre tout seul apres ce temps sans rien changer.
const SAVE_DELAY: f32 = 1.0;
const MESSAGE_TIME: f32 = 4.0;

/// La table de travail. Le niveau lui-meme est dans `Levels::custom`. Elle
/// reste en place pendant un essai.
#[derive(Resource, Default)]
pub struct Desk {
    file: String,
    undo: Vec<LevelFile>,
    redo: Vec<LevelFile>,
    tab: usize,
    symbol: Option<char>,
    mode: Mode,
    aim: Option<Aim>,
    stroke: Option<Stroke>,
    /// Le niveau avant le changement en cours.
    before: Option<LevelFile>,
    selection: Option<Area>,
    clip: Option<Clip>,
    /// La case sous la souris.
    hover: Option<IVec2>,
    /// Le nom en train d'etre ecrit, quand les reglages sont ouverts.
    name: Option<String>,
    view: Option<View>,
    message: Option<(String, f32)>,
    /// L'image ne correspond plus au niveau.
    stale: bool,
    /// Temps avant d'enregistrer.
    unsaved: Option<f32>,
    /// Le dernier enregistrement a rate.
    failed: Option<String>,
    /// Le joueur automatique cherche un chemin.
    search: Option<Search>,
    /// Ce qu'il a trouve, tant que le niveau ne change pas.
    verdict: Option<Verdict>,
}

impl Desk {
    /// Un autre niveau. On garde ce qu'on a copie, pour le coller dedans.
    pub fn open(&mut self, file: String) {
        *self = Self {
            file,
            clip: self.clip.take(),
            ..default()
        };
    }

    fn symbol(&self) -> char {
        self.symbol.unwrap_or('#')
    }

    fn say(&mut self, text: impl Into<String>) {
        self.message = Some((text.into(), MESSAGE_TIME));
    }

    fn changed(&mut self) {
        self.stale = true;
        self.unsaved = Some(SAVE_DELAY);
        self.search = None;
        self.verdict = None;
    }

    fn save(&mut self, levels: &Levels) {
        let Some(level) = levels.custom.as_ref().filter(|_| self.unsaved.is_some()) else {
            return;
        };
        self.unsaved = None;
        self.failed = None;
        if let Err(error) = draft::store(&self.file, level) {
            let text = save_error(&error);
            self.say(text.clone());
            self.failed = Some(text);
        }
    }

    /// Fin d'un changement : il s'annule en une fois.
    fn commit(&mut self) {
        if let Some(before) = self.before.take() {
            self.undo.push(before);
            if self.undo.len() > MEMORY {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
    }

    fn finish_stroke(&mut self) {
        self.stroke = None;
        self.commit();
    }

    fn step_back(&mut self, level: &mut LevelFile, redo: bool) {
        self.finish_stroke();
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(old) = from.pop() {
            to.push(std::mem::replace(level, old));
            self.changed();
        }
    }

    /// Un changement d'un seul coup.
    fn edit(
        &mut self,
        level: &mut LevelFile,
        change: impl FnOnce(&mut LevelFile) -> Result<bool, &'static str>,
    ) {
        self.finish_stroke();
        let before = level.clone();
        match change(level) {
            Ok(true) => {
                self.before = Some(before);
                self.commit();
                self.changed();
            }
            Ok(false) => {}
            Err(reason) => {
                *level = before;
                self.say(reason);
            }
        }
    }

    /// Pose ces symboles, sans finir le changement.
    fn paint(&mut self, level: &mut LevelFile, cells: impl IntoIterator<Item = (IVec2, char)>) {
        let before = self.before.is_none().then(|| level.clone());
        let mut refused = None;
        let mut changed = false;
        for (cell, symbol) in cells {
            match level.paint(cell, symbol) {
                Ok(change) => changed |= change,
                Err(reason) => refused = Some(reason),
            }
        }
        if changed {
            self.before = self.before.take().or(before);
            self.changed();
        }
        if let Some(reason) = refused {
            self.say(reason);
        }
    }

    /// Prolonge le trait jusqu'a cette case.
    fn draw(&mut self, level: &mut LevelFile, cell: IVec2) {
        let Some(stroke) = &mut self.stroke else {
            return;
        };
        let (symbol, start) = (stroke.symbol, stroke.start);
        let from = std::mem::replace(&mut stroke.last, cell);
        if stroke.mode != Mode::Brush {
            return;
        }
        let cells = line(from, cell).flat_map(|cell| stamp(symbol, start, cell));
        // Un bonus pose sur un bloc surprise va dedans.
        let cells: Vec<_> = cells
            .map(|cell| {
                let old = level.at(cell);
                let inside = wrapped(symbol).filter(|_| is_lucky(old));
                (cell, inside.unwrap_or(symbol))
            })
            .collect();
        self.paint(level, cells);
    }

    /// Le bouton est relache.
    fn release(&mut self, level: &mut LevelFile) {
        let Some(stroke) = self.stroke.take() else {
            return;
        };
        let symbol = stroke.symbol;
        let area = Area::new(stroke.start, stroke.last);
        match stroke.mode {
            Mode::Brush => {}
            Mode::Rectangle => {
                let stamps = area.cells().flat_map(|cell| stamp(symbol, area.min, cell));
                self.paint(level, stamps.map(|cell| (cell, symbol)));
            }
            Mode::Fill => match level.region(stroke.start) {
                Ok(region) => {
                    let cells: HashSet<_> = region.iter().copied().collect();
                    let stamps = region.into_iter();
                    let stamps = stamps.flat_map(|cell| stamp(symbol, stroke.start, cell));
                    // Un tuyau ne deborde pas.
                    let stamps = stamps.filter(|cell| cells.contains(cell));
                    self.paint(level, stamps.map(|cell| (cell, symbol)));
                }
                Err(reason) => self.say(reason),
            },
            Mode::Select => self.selection = Some(area),
        }
        self.commit();
    }

    fn copy(&mut self, level: &LevelFile) -> bool {
        let Some(area) = self.selection else {
            self.say(tr(
                "Trace d'abord un cadre avec Sélection",
                "First draw a frame with Select",
            ));
            return false;
        };
        let Some(clip) = Clip::copy(level, area) else {
            self.say(tr("Rien à copier ici", "Nothing to copy here"));
            return false;
        };
        self.clip = Some(clip);
        true
    }

    fn clear(&mut self, level: &mut LevelFile) {
        if let Some(area) = self.selection {
            let cells = area.cells().map(|cell| (cell, level.at(cell)));
            let cells: Vec<_> = cells
                .filter(|&(_, old)| !LevelFile::is_unique(old))
                .map(|(cell, _)| (cell, ERASER))
                .collect();
            self.finish_stroke();
            self.paint(level, cells);
            self.commit();
        }
    }

    fn paste(&mut self, level: &mut LevelFile, middle: IVec2) {
        if let Some(clip) = &self.clip {
            let cells: Vec<_> = clip.placed(middle).collect();
            self.finish_stroke();
            self.paint(level, cells);
            self.commit();
        }
    }

    /// Ferme les reglages, et garde le nom ecrit.
    fn close_sheet(&mut self, level: &mut LevelFile) {
        let Some(name) = self.name.take() else {
            return;
        };
        let name = name.trim();
        if !name.is_empty() && name != level.name() {
            self.edit(level, |level| {
                *level = level.renamed(name.into());
                Ok(true)
            });
        }
    }

    /// Echap : ce qu'il y avait a refermer. Faux s'il n'y avait rien.
    fn step_out(&mut self, level: &mut LevelFile) -> bool {
        if self.name.is_some() {
            self.close_sheet(level);
            return true;
        }
        self.search.take().is_some()
            || self.aim.take().is_some()
            || self.selection.take().is_some()
            || self.verdict.take().is_some()
    }

    /// Ce que fera le prochain clic.
    fn hint(&self) -> &'static str {
        if self.search.is_some() && self.aim.is_none() {
            return tr("Je cherche un chemin...", "Looking for a way...");
        }
        match (self.aim, self.mode) {
            (Some(Aim::Begin), _) => tr(
                "Clique là où commencer le test",
                "Click where the test should start",
            ),
            (Some(Aim::Paste), _) => tr(
                "Clic : coller   Clic droit : arrêter",
                "Click: paste   Right click: stop",
            ),
            (None, Mode::Select) if self.selection.is_none() => tr(
                "Trace un cadre autour d'un morceau",
                "Draw a frame around something",
            ),
            (None, Mode::Select) => tr("Morceau choisi", "Piece selected"),
            _ => tool_name(self.symbol()),
        }
    }
}

/// Toutes les cases entre deux cases : la souris peut aller vite.
fn line(from: IVec2, to: IVec2) -> impl Iterator<Item = IVec2> {
    let steps = (to - from).abs().max_element();
    (0..=steps).map(move |i| {
        let part = if steps == 0 {
            1.0
        } else {
            i as f32 / steps as f32
        };
        from.as_vec2().lerp(to.as_vec2(), part).round().as_ivec2()
    })
}

/// Les cases que remplit un outil. Un tuyau est large de deux : ses moities
/// restent alignees sur le debut du trait.
fn stamp(symbol: char, start: IVec2, cell: IVec2) -> impl Iterator<Item = IVec2> {
    let wide = symbol == 'T';
    let first = if wide {
        cell - IVec2::X * (cell.x - start.x).rem_euclid(2)
    } else {
        cell
    };
    (0..if wide { 2 } else { 1 }).map(move |i| first + IVec2::X * i)
}

/// Hauteur des barres, dans la taille de reference de l'interface.
const TOP_BAR: f32 = 52.0;
const BOTTOM_BAR: f32 = 158.0;

/// La fenetre, et la partie ou l'on dessine.
#[derive(Clone, Copy)]
struct Frame {
    size: Vec2,
    top: f32,
    bottom: f32,
}

impl Frame {
    fn new(size: Vec2, scale: f32) -> Self {
        Self {
            size,
            top: TOP_BAR * scale,
            bottom: BOTTOM_BAR * scale,
        }
    }

    fn is_canvas(self, cursor: Vec2) -> bool {
        (self.top..self.size.y - self.bottom).contains(&cursor.y)
    }
}

impl View {
    /// Tout le haut du niveau, entre les deux barres.
    fn whole(frame: Frame) -> Self {
        let part = (1.0 - (frame.top + frame.bottom) / frame.size.y).max(0.1);
        let height = HEIGHT as f32 * TILE / part;
        let y = height * (0.5 - frame.bottom / frame.size.y);
        Self {
            center: Vec2::new(0.0, y),
            height,
        }
    }

    fn world(self, frame: Frame, cursor: Vec2) -> Vec2 {
        let shift = (cursor - frame.size / 2.0) * Vec2::new(1.0, -1.0);
        self.center + shift * self.height / frame.size.y
    }

    /// Agrandit ou reduit, sans bouger ce qui est sous la souris.
    fn zoom(&mut self, frame: Frame, cursor: Vec2, factor: f32) {
        let before = self.world(frame, cursor);
        self.height = (self.height * factor).clamp(8.0 * TILE, 120.0 * TILE);
        self.center += before - self.world(frame, cursor);
    }

    /// On ne perd pas le niveau de vue.
    fn keep(&mut self, frame: Frame, level: &LevelFile) {
        let unit = self.height / frame.size.y;
        let margin = 2.0 * TILE;
        let clamp = |value: f32, min: f32, max: f32| {
            if min <= max {
                value.clamp(min, max)
            } else {
                (min + max) / 2.0
            }
        };
        let half = frame.size / 2.0 * unit;
        let right = level.width() as f32 * TILE + margin;
        // Un petit niveau reste cale a gauche.
        let max = (right - half.x).max(half.x - margin);
        self.center.x = self.center.x.clamp(half.x - margin, max);
        let top = level.height() as f32 * TILE + margin;
        let floor = -DEPTH as f32 * TILE - margin;
        self.center.y = clamp(
            self.center.y,
            floor + half.y - frame.bottom * unit,
            top - half.y + frame.top * unit,
        );
    }
}

pub struct EditorPlugin;

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Desk>()
            .init_resource::<Hinted>()
            .add_message::<Order>()
            .add_systems(OnEnter(AppState::Editor), enter)
            .add_systems(
                Update,
                (
                    shortcuts,
                    apply_orders,
                    hear_verdict,
                    move_view,
                    draw,
                    refresh,
                    (
                        hazard::settle_hazards,
                        hazard::settle_platforms,
                        plant::settle_plants,
                        mine::settle_mines,
                        gun_movement,
                        cloud_movement,
                        whale_movement,
                    ),
                    show_grid,
                    (
                        show_sheet,
                        fill_palette,
                        light_buttons,
                        write_status,
                        write_fields,
                    ),
                    autosave,
                )
                    .chain()
                    .after(camera_follow)
                    .before(scroll_background)
                    .run_if(in_state(AppState::Editor)),
            )
            .add_systems(Update, stop_test.run_if(in_state(AppState::Playing)))
            // Fermer la fenetre ne perd rien.
            .add_systems(Last, save_on_exit.run_if(on_message::<AppExit>));
    }
}

/// Le bouton de cet ordre, eclaire quand il est choisi.
#[derive(Component)]
struct Trigger(Order);

/// Les outils de l'onglet ouvert.
#[derive(Component)]
struct Palette(Option<(Option<usize>, Theme, bool)>);

#[derive(Component)]
struct Status;

/// Un texte tenu a jour.
#[derive(Component, Clone, Copy)]
enum Field {
    Title,
    /// Le nom en train d'etre ecrit.
    Name,
    Length,
    Height,
}

/// Les reglages du niveau.
#[derive(Component)]
struct Sheet;

/// L'outil au bout de la souris.
#[derive(Component)]
struct Ghost;

const BAR: Color = Color::srgb(0.14, 0.10, 0.20);
const PLAIN: Color = Color::srgb(0.27, 0.21, 0.38);
const CHOSEN: Color = Color::srgb(0.92, 0.49, 0.14);
const ICON: f32 = 44.0;
/// Le bord des boutons des deux barres, ou la place manque.
const TIGHT: f32 = 6.0;

fn enter(
    mut commands: Commands,
    mut levels: ResMut<Levels>,
    mut game: ResMut<Game>,
    mut desk: ResMut<Desk>,
    mut hinted: ResMut<Hinted>,
    mut workshop: ResMut<Workshop>,
    art: Res<UiArt>,
) {
    *game = Game::at_level(CUSTOM, 0);
    desk.stale = true;
    desk.finish_stroke();
    levels.custom_start = None;
    hinted.0 = None;
    if let Some(news) = workshop.news.take() {
        desk.say(news);
    }
    let bar = |top: bool| Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Px(if top { TOP_BAR } else { BOTTOM_BAR }),
        top: if top { Val::Px(0.0) } else { Val::Auto },
        bottom: if top { Val::Auto } else { Val::Px(0.0) },
        padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
        ..default()
    };
    let here = || {
        (
            DespawnOnExit(AppState::Editor),
            GlobalZIndex(1),
            BackgroundColor(BAR),
        )
    };
    commands
        .spawn((
            here(),
            Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..bar(true)
            },
        ))
        .with_children(|bar| {
            icon_button(bar, &art, tr("Mes niveaux", "My levels"), Order::Leave);
            bar.spawn((
                Field::Title,
                label("", MEDIUM, Color::WHITE),
                Node {
                    flex_grow: 1.0,
                    margin: UiRect::horizontal(Val::Px(12.0)),
                    max_height: Val::Px(30.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ));
            icon_button(bar, &art, tr("Réglages", "Settings"), Order::Sheet);
            for (name, order) in [
                (tr("Annuler", "Undo"), Order::Undo),
                (tr("Rétablir", "Redo"), Order::Redo),
            ] {
                icon_button(bar, &art, "", order)
                    .observe(show_name(name))
                    .observe(hide_name(name));
            }
            icon_button(bar, &art, tr("Faisable ?", "Beatable?"), Order::Judge);
            icon_button(
                bar,
                &art,
                tr("Tester d'ici", "Test from here"),
                Order::Begin,
            );
            icon_button(bar, &art, tr("Tester (Tab)", "Test (Tab)"), Order::Test);
        });
    commands
        .spawn((
            here(),
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..bar(false)
            },
        ))
        .with_children(|bar| {
            bar.spawn(Node {
                column_gap: Val::Px(4.0),
                ..default()
            })
            .with_children(|row| {
                for (index, (french, english, _)) in TABS.iter().enumerate() {
                    icon_button(row, &art, tr(french, english), Order::Tab(index));
                }
                // A droite : comment dessiner.
                row.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                });
                for (mode, french, english) in MODES {
                    let name = tr(french, english);
                    icon_button(row, &art, name, Order::Mode(mode))
                        .observe(show_name(name))
                        .observe(hide_name(name));
                }
            });
            bar.spawn((
                Palette(None),
                Node {
                    column_gap: Val::Px(6.0),
                    height: Val::Px(ICON),
                    ..default()
                },
            ));
            bar.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((Status, label("", MEDIUM, Color::WHITE)));
                let command = if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" };
                let help = tr(
                    format!("Clic : poser   Clic droit : effacer   Molette : défiler   {command} + molette : zoom"),
                    format!("Click: place   Right click: erase   Wheel: scroll   {command} + wheel: zoom"),
                );
                row.spawn(label(&help, SMALL, Color::srgb(0.75, 0.70, 0.85)));
            });
        });
    // Il vit avec l'ecran, pas avec le niveau qu'on redessine sans cesse.
    commands.spawn((
        DespawnOnExit(AppState::Editor),
        Ghost,
        Sprite::default(),
        Transform::from_xyz(0.0, 0.0, 6.0),
        Visibility::Hidden,
    ));
}

/// Le nom d'un bouton, en bas, quand la souris passe dessus.
fn show_name(name: &'static str) -> impl Fn(On<PointerOver>, ResMut<Hinted>) {
    move |_, mut hinted| hinted.0 = Some(name)
}

fn hide_name(name: &'static str) -> impl Fn(On<PointerOut>, ResMut<Hinted>) {
    move |_, mut hinted| {
        if hinted.0 == Some(name) {
            hinted.0 = None;
        }
    }
}

/// Les icones des reglages.
pub const PENCIL: usize = 24;
pub const PLANET: usize = 25;
pub const RULER: usize = 26;
pub const SCREEN: usize = 27;
const MOON: usize = 28;
pub const CHECK: usize = 29;

/// Celles qui servent aussi a "Mes niveaux", a l'accueil et en pause.
pub const GEAR: usize = 1;
pub const BRUSH: usize = 7;
pub const PLAY: usize = 6;
pub const COPY: usize = 11;
pub const BIN: usize = 14;
pub const NEXT: usize = 32;
pub const FAST: usize = 33;
pub const NEW: usize = 36;
pub const IMPORT: usize = 37;
pub const SHARE: usize = 38;
pub const BACK: usize = 39;
pub const BAG: usize = 40;
pub const EXIT: usize = 43;
pub const RESTART: usize = 44;
pub const HOUSE: usize = 45;
// La suite est dans settings.rs, difficulty.rs et shop.rs, puis celle-ci.
pub const TALL: usize = 75;

/// La place de son icone dans editor_icons.png (generate_editor_icons.py).
fn icon(order: Order) -> Option<usize> {
    Some(match order {
        Order::Leave => 0,
        Order::Sheet => GEAR,
        Order::Undo => 2,
        Order::Redo => 3,
        Order::Judge => 4,
        Order::Begin => 5,
        Order::Test => PLAY,
        Order::Mode(Mode::Brush) => BRUSH,
        Order::Mode(Mode::Rectangle) => 8,
        Order::Mode(Mode::Fill) => 9,
        Order::Mode(Mode::Select) => 10,
        Order::Copy => COPY,
        Order::Cut => 12,
        Order::Paste => 13,
        Order::Clear => BIN,
        Order::Pick(ERASER) => 15,
        Order::Tab(tab) => 16 + tab,
        Order::Scroll(speed) => 30 + SPEEDS.iter().position(|choice| choice.0 == speed)?,
        Order::Dark(length) => {
            let choice = DARKS.iter().position(|choice| choice.0 == length)?;
            [30, MOON, 34, 35][choice]
        }
        _ => return None,
    })
}

pub fn icon_image(art: &UiArt, index: usize, size: f32) -> impl Bundle + use<> {
    let atlas = TextureAtlas {
        layout: art.editor_layout.clone(),
        index,
    };
    (
        ImageNode::from_atlas_image(art.editor_icons.clone(), atlas),
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

/// Un monde : un morceau de son sol.
pub fn ground_image(art: &Art, theme: Theme, size: f32) -> impl Bundle + use<> {
    let ground = symbol_sprite(art, theme, '#');
    (
        ImageNode {
            image: ground.image,
            texture_atlas: ground.texture_atlas,
            ..default()
        },
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

/// Un bouton avec son icone ; sans texte, elle suffit.
fn icon_button<'a>(
    parent: &'a mut ChildSpawnerCommands,
    art: &UiArt,
    text: &str,
    order: Order,
) -> EntityCommands<'a> {
    let image = icon(order).map(|index| icon_image(art, index, 24.0));
    image_button(parent, image, text, order)
}

fn image_button<'a>(
    parent: &'a mut ChildSpawnerCommands,
    image: Option<impl Bundle>,
    text: &str,
    order: Order,
) -> EntityCommands<'a> {
    let node = Node {
        height: Val::Px(36.0),
        padding: UiRect::horizontal(Val::Px(TIGHT)),
        column_gap: Val::Px(5.0),
        ..default()
    };
    let mut button = parent.spawn(small_button(order, node));
    button.with_children(|button| {
        if let Some(image) = image {
            button.spawn(image);
        }
        if !text.is_empty() {
            button.spawn(label(text, MEDIUM, Color::WHITE));
        }
    });
    button.observe(send(order));
    button
}

fn small_button(order: Order, node: Node) -> impl Bundle {
    (
        Trigger(order),
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(Val::Px(4.0)),
            ..node
        },
        BackgroundColor(PLAIN),
    )
}

fn text_button(parent: &mut ChildSpawnerCommands, text: &str, order: Order) {
    let node = Node {
        height: Val::Px(36.0),
        padding: UiRect::horizontal(Val::Px(10.0)),
        ..default()
    };
    parent
        .spawn((
            small_button(order, node),
            children![label(text, MEDIUM, Color::WHITE)],
        ))
        .observe(send(order));
}

fn send(order: Order) -> impl Fn(On<PointerClick>, MessageWriter<Order>) {
    move |_, mut orders| {
        orders.write(order);
    }
}

fn portal_number(symbol: char) -> Option<&'static str> {
    match symbol {
        'A' | 'a' | '[' | ']' => Some("1"),
        'D' | 'd' | '{' | '}' => Some("2"),
        _ => None,
    }
}

/// L'image d'un outil dans son bouton.
fn add_icon(
    button: &mut ChildSpawnerCommands,
    (art, boss_art, ui): (&Art, &BossArt, &UiArt),
    theme: Theme,
    symbol: char,
) {
    if matches!(symbol, TOWER | RAZE) {
        // Deux murs.
        for left in [5.0, ICON - 12.0] {
            button.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(left),
                    width: Val::Px(7.0),
                    height: Val::Px(ICON - 8.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.72, 0.66, 0.82)),
            ));
        }
        let (sign, color) = match symbol {
            TOWER => ("+", Color::srgb(0.6, 1.0, 0.5)),
            _ => ("-", Color::srgb(1.0, 0.45, 0.4)),
        };
        button.spawn(label(sign, BIG, color));
        return;
    }
    if let Some(index) = icon(Order::Pick(symbol)) {
        button.spawn(icon_image(ui, index, 36.0));
        return;
    }
    // Un bloc surprise montre ce qu'il cache.
    let block = content(symbol).map(|_| symbol_sprite(art, theme, symbol));
    let mut sprite = symbol_sprite(art, theme, content(symbol).unwrap_or(symbol));
    let mut rect = None;
    if let Some(kind) = areas::boss(symbol) {
        sprite = boss_art.portrait(kind);
    }
    match symbol {
        // Le canon des mini images : il tient dans une case.
        'Q' | 'q' => {
            sprite = Sprite {
                flip_x: symbol == 'q',
                ..art.gadgets.sprite(gadget::GUN * LOOP)
            }
        }
        // Le bas de l'image : le haut est vide.
        'S' => {
            sprite.custom_size = None;
            rect = Some(Rect::new(0.0, 16.0, 16.0, 32.0));
        }
        _ => {}
    }
    let size = sprite.custom_size.unwrap_or(Vec2::splat(TILE));
    let mut size = size * ((ICON - 8.0) / size.max_element()).min(1.25);
    if let Some(block) = block {
        size *= 0.62;
        button.spawn((
            ImageNode {
                image: block.image,
                texture_atlas: block.texture_atlas,
                color: Color::srgb(0.62, 0.56, 0.5),
                ..default()
            },
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(ICON - 6.0),
                height: Val::Px(ICON - 6.0),
                ..default()
            },
        ));
    }
    button.spawn((
        ImageNode {
            image: sprite.image,
            texture_atlas: sprite.texture_atlas,
            color: sprite.color,
            flip_x: sprite.flip_x,
            flip_y: sprite.flip_y,
            rect,
            ..default()
        },
        Node {
            width: Val::Px(size.x),
            height: Val::Px(size.y),
            ..default()
        },
    ));
    // Le numero du portail.
    if let Some(number) = portal_number(symbol) {
        button.spawn((
            label(number, SMALL, Color::WHITE),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(3.0),
                bottom: Val::Px(0.0),
                ..default()
            },
        ));
    }
    // Ces deux plateformes ont la meme image : un trait montre leur trajet.
    let path = match symbol {
        'm' => Vec2::new(ICON - 8.0, 3.0),
        'w' => Vec2::new(3.0, ICON - 8.0),
        _ => return,
    };
    button.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(path.x),
            height: Val::Px(path.y),
            ..default()
        },
        BackgroundColor(Color::WHITE),
    ));
}

fn fill_palette(
    mut commands: Commands,
    art: Res<Art>,
    boss_art: Res<BossArt>,
    ui: Res<UiArt>,
    levels: Res<Levels>,
    desk: Res<Desk>,
    palette: Single<(Entity, &mut Palette)>,
) {
    let (entity, mut palette) = palette.into_inner();
    let Some(level) = &levels.custom else {
        return;
    };
    let (theme, dark) = (level.theme, level.dark.is_some());
    // Avec la selection, des boutons a la place des outils.
    let tab = (desk.mode != Mode::Select).then_some(desk.tab);
    if palette.0 == Some((tab, theme, dark)) {
        return;
    }
    palette.0 = Some((tab, theme, dark));
    if tab.is_none() {
        let command = if cfg!(target_os = "macos") {
            "Cmd"
        } else {
            "Ctrl"
        };
        let mut row = commands.entity(entity);
        row.despawn_children().with_children(|row| {
            let copy = format!("{} ({command} + C)", tr("Copier", "Copy"));
            let cut = format!("{} ({command} + X)", tr("Couper", "Cut"));
            let paste = format!("{} ({command} + V)", tr("Coller", "Paste"));
            icon_button(row, &ui, &copy, Order::Copy);
            icon_button(row, &ui, &cut, Order::Cut);
            icon_button(row, &ui, &paste, Order::Paste);
            icon_button(
                row,
                &ui,
                tr("Vider (Suppr)", "Clear (Delete)"),
                Order::Clear,
            );
        });
        return;
    }
    let (_, _, tools) = TABS[desk.tab];
    let symbols = tools.iter().map(|tool| tool.0);
    let symbols = symbols.filter(|&symbol| exists(symbol, level));
    commands
        .entity(entity)
        .despawn_children()
        .with_children(|row| {
            for symbol in [ERASER].into_iter().chain(symbols) {
                let node = Node {
                    width: Val::Px(ICON),
                    height: Val::Px(ICON),
                    ..default()
                };
                row.spawn(small_button(Order::Pick(symbol), node))
                    .with_children(|button| add_icon(button, (&art, &boss_art, &ui), theme, symbol))
                    .observe(send(Order::Pick(symbol)))
                    .observe(show_name(tool_name(symbol)))
                    .observe(hide_name(tool_name(symbol)));
            }
        });
}

fn light_buttons(
    desk: Res<Desk>,
    levels: Res<Levels>,
    mut buttons: Query<(&Trigger, &mut BackgroundColor, Option<&Children>)>,
    mut icons: Query<&mut ImageNode>,
    mut names: Query<&mut Node, With<Text>>,
) {
    let level = levels.custom.as_ref();
    let theme = level.map(|level| level.theme);
    let scroll = level.and_then(|level| level.scroll);
    let dark = level.and_then(LevelFile::dark_length);
    for (Trigger(order), mut color, children) in &mut buttons {
        let chosen = match order {
            Order::Tab(tab) => *tab == desk.tab && desk.mode != Mode::Select,
            Order::Pick(symbol) => *symbol == desk.symbol(),
            Order::Mode(mode) => *mode == desk.mode,
            Order::Paste => desk.aim == Some(Aim::Paste),
            Order::Begin => desk.aim == Some(Aim::Begin),
            Order::Sheet => desk.name.is_some(),
            Order::Judge => desk.search.is_some(),
            Order::World(world) => Some(*world) == theme,
            Order::Scroll(speed) => *speed == scroll,
            Order::Dark(length) => *length == dark,
            _ => false,
        };
        // Rien a faire avec : le bouton s'eteint.
        let empty = match order {
            Order::Undo => desk.undo.is_empty(),
            Order::Redo => desk.redo.is_empty(),
            Order::Copy | Order::Cut | Order::Clear => desk.selection.is_none(),
            Order::Paste => desk.clip.is_none(),
            _ => false,
        };
        let wanted = match (chosen, empty) {
            (true, _) => CHOSEN,
            (_, true) => PLAIN.with_alpha(0.35),
            _ => PLAIN,
        };
        color.set_if_neq(BackgroundColor(wanted));
        if icon(*order).is_none() {
            continue;
        }
        let shade = Color::WHITE.with_alpha(if empty { 0.35 } else { 1.0 });
        for &child in children.into_iter().flatten() {
            // Seul l'outil choisi ecrit son nom : la ligne est pleine.
            if let (Order::Mode(_), Ok(mut name)) = (order, names.get_mut(child)) {
                let display = if chosen { Display::Flex } else { Display::None };
                if name.display != display {
                    name.display = display;
                }
            }
            if let Ok(mut image) = icons.get_mut(child)
                && image.color != shade
            {
                image.color = shade;
            }
        }
    }
}

/// Le temps de lire le resultat d'une recherche.
const VERDICT_TIME: f32 = 12.0;

/// Le joueur automatique a fini de chercher.
fn hear_verdict(mut desk: ResMut<Desk>, levels: Res<Levels>) {
    if !desk.search.as_ref().is_some_and(Search::is_finished) {
        return;
    }
    let verdict = desk.search.take().and_then(Search::verdict);
    let mut text = match &verdict {
        Some(Verdict::Done(skill, seconds, _)) => {
            let how = match skill {
                Skill::Basic => tr("juste en sautant", "just by jumping"),
                Skill::Moves => tr("avec le dash ou les murs", "with dashes or walls"),
                Skill::Bricks => tr("en cassant des briques", "by breaking bricks"),
            };
            tr(
                format!("Faisable {how}, en {seconds:.0} s !"),
                format!("Beatable {how}, in {seconds:.0} s!"),
            )
        }
        Some(Verdict::Stuck(path)) => {
            // On va voir ou il s'arrete.
            if let (Some(place), Some(view)) = (path.last(), &mut desk.view) {
                view.center.x = place.x;
                view.center.y += (place.y - view.center.y) * f32::from(place.y > view.height);
            }
            tr(
                "Pas trouvé de chemin : je bloque au rond rouge".to_string(),
                "No way found: I get stuck at the red circle".to_string(),
            )
        }
        None => tr("La recherche a échoué".into(), "The search failed".into()),
    };
    let boss = levels.custom.as_ref().is_some_and(LevelFile::has_boss);
    if boss && matches!(verdict, Some(Verdict::Done(..))) {
        text += tr(" (sans le boss)", " (boss not included)");
    }
    desk.message = Some((text, VERDICT_TIME));
    desk.verdict = verdict;
}

fn write_status(
    time: Res<Time<Real>>,
    mut desk: ResMut<Desk>,
    hinted: Res<Hinted>,
    status: Single<(&mut Text, &mut TextColor), With<Status>>,
) {
    let desk = desk.bypass_change_detection();
    if let Some((_, left)) = &mut desk.message {
        *left -= time.delta_secs();
        if *left <= 0.0 {
            desk.message = None;
        }
    }
    let (mut text, mut color) = status.into_inner();
    let (wanted, shade) = match (&desk.message, hinted.0) {
        (_, Some(name)) => (name, Color::WHITE),
        (Some((message, _)), None) => (message.as_str(), Color::srgb(1.0, 0.80, 0.16)),
        (None, None) => (desk.hint(), Color::WHITE),
    };
    if text.0 != wanted {
        text.0 = wanted.into();
    }
    color.set_if_neq(TextColor(shade));
}

const COMMAND: [KeyCode; 4] = [
    KeyCode::ControlLeft,
    KeyCode::ControlRight,
    KeyCode::SuperLeft,
    KeyCode::SuperRight,
];

/// Les noms tiennent dans la barre du haut.
const NAME_LENGTH: usize = 30;

/// Ecrit cette touche a la fin du nom.
fn type_name(name: &mut String, event: &KeyboardInput) {
    if event.logical_key == Key::Backspace {
        name.pop();
        return;
    }
    // Les lettres que la police sait dessiner.
    let text = event.text.as_deref().unwrap_or("").chars();
    for c in text.filter(|c| !c.is_control() && *c < '\u{180}') {
        if name.chars().count() < NAME_LENGTH {
            name.push(c);
        }
    }
}

fn shortcuts(
    mut events: MessageReader<KeyboardInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut desk: ResMut<Desk>,
    mut orders: MessageWriter<Order>,
) {
    let command = keys.any_pressed(COMMAND);
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    for event in events.read() {
        if !event.state.is_pressed() {
            continue;
        }
        if let Some(name) = &mut desk.name {
            match event.logical_key {
                Key::Enter | Key::Escape if !event.repeat => {
                    orders.write(Order::Sheet);
                    // Une seule fois, meme si deux touches arrivent ensemble.
                    return;
                }
                _ if !command => type_name(name, event),
                _ => {}
            }
            continue;
        }
        match &event.logical_key {
            // D'apres la lettre ecrite : Z n'est pas a la meme place partout.
            Key::Character(letter) if command => {
                match letter.to_lowercase().as_str() {
                    "z" if shift => orders.write(Order::Redo),
                    "z" => orders.write(Order::Undo),
                    "y" => orders.write(Order::Redo),
                    "c" => orders.write(Order::Copy),
                    "x" => orders.write(Order::Cut),
                    "v" => orders.write(Order::Paste),
                    _ => continue,
                };
                // Sinon elle deplacerait la vue. Et macOS ne dit pas quand on
                // la relache.
                keys.reset(event.key_code);
            }
            Key::Delete | Key::Backspace if !event.repeat => {
                orders.write(Order::Clear);
            }
            _ if event.key_code == KeyCode::Tab && !event.repeat && !command => {
                orders.write(if shift { Order::Begin } else { Order::Test });
            }
            Key::Escape if !event.repeat => {
                orders.write(Order::Escape);
            }
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_orders(
    mut commands: Commands,
    mut orders: MessageReader<Order>,
    mut desk: ResMut<Desk>,
    mut levels: ResMut<Levels>,
    mut workshop: ResMut<Workshop>,
    mut game: ResMut<Game>,
    settings: Res<Settings>,
    mut next: ResMut<NextState<AppState>>,
) {
    for &order in orders.read() {
        let Some(level) = &mut levels.custom else {
            return;
        };
        // La case ou commencer l'essai, ou None pour le depart.
        let start = match order {
            Order::Tab(tab) => {
                desk.tab = tab;
                desk.aim = None;
                if desk.mode == Mode::Select {
                    desk.mode = Mode::Brush;
                }
                continue;
            }
            Order::Pick(symbol) => {
                desk.symbol = Some(symbol);
                desk.aim = None;
                continue;
            }
            Order::Mode(mode) => {
                desk.finish_stroke();
                desk.mode = mode;
                desk.aim = None;
                desk.selection = None;
                continue;
            }
            Order::Undo | Order::Redo => {
                desk.step_back(level, order == Order::Redo);
                continue;
            }
            Order::Copy | Order::Cut => {
                if desk.copy(level) {
                    if order == Order::Cut {
                        desk.clear(level);
                    }
                    desk.say(tr(
                        "Copié ! Utilise Coller pour le poser",
                        "Copied! Use Paste to place it",
                    ));
                }
                continue;
            }
            Order::Clear => {
                desk.clear(level);
                continue;
            }
            Order::Paste => {
                desk.finish_stroke();
                if desk.clip.is_some() {
                    desk.mode = Mode::Select;
                    desk.selection = None;
                    desk.aim = Some(Aim::Paste);
                    desk.message = None;
                } else {
                    desk.say(tr("Rien n'est copié", "Nothing is copied"));
                }
                continue;
            }
            Order::Judge => {
                desk.finish_stroke();
                desk.close_sheet(level);
                desk.verdict = None;
                desk.message = None;
                if desk.search.take().is_none() {
                    match level.problem() {
                        Some(problem) => desk.say(problem),
                        None => desk.search = Some(Search::new(level.clone())),
                    }
                }
                continue;
            }
            Order::Sheet => {
                desk.finish_stroke();
                if desk.name.is_some() {
                    desk.close_sheet(level);
                } else {
                    desk.aim = None;
                    desk.name = Some(level.name().into());
                }
                continue;
            }
            Order::World(theme) => {
                desk.edit(level, |level| {
                    let changed = level.theme != theme;
                    level.set_theme(theme);
                    Ok(changed)
                });
                continue;
            }
            Order::Rise(change) => {
                let tall = level.is_tall();
                desk.edit(level, |level| level.rise(change));
                desk.selection = None;
                if let Some(problem) = level.area_problem().filter(|_| level.scroll.is_some()) {
                    desk.say(problem);
                } else if !tall && level.is_tall() {
                    desk.say(tr(
                        "Le ciel est ouvert ! Flèches haut et bas pour s'y déplacer",
                        "The sky is open! Up and down arrows to move there",
                    ));
                }
                continue;
            }
            Order::Resize(change) => {
                desk.edit(level, |level| level.resize(change));
                desk.selection = None;
                continue;
            }
            Order::Scroll(speed) => {
                desk.edit(level, |level| {
                    let old = std::mem::replace(&mut level.scroll, speed);
                    Ok(old != speed)
                });
                // Une tour l'interdit : autant le dire tout de suite.
                if let Some(problem) = level.area_problem().filter(|_| speed.is_some()) {
                    desk.say(problem);
                }
                continue;
            }
            Order::Dark(length) if length == level.dark_length() => continue,
            Order::Dark(None) => {
                desk.edit(level, LevelFile::remove_dark);
                continue;
            }
            Order::Dark(Some(length)) => {
                let had = level.dark.is_some();
                desk.edit(level, |level| level.add_dark(length));
                if !had && level.dark.is_some() {
                    desk.say(tr(
                        "Ajoutée après la fin ! Ses portes sont avant le drapeau",
                        "Added after the end! Its doors are before the flag",
                    ));
                }
                continue;
            }
            Order::Escape if desk.step_out(level) => continue,
            Order::Escape | Order::Leave => {
                desk.finish_stroke();
                desk.search = None;
                desk.close_sheet(level);
                desk.save(&levels);
                // Un echec se lit sur l'ecran suivant.
                workshop.news = desk.failed.take();
                next.set(AppState::MyLevels);
                return;
            }
            Order::Begin => match desk.hover {
                Some(cell) => Some(cell),
                None => {
                    // Un second clic sur le bouton y renonce.
                    let aiming = desk.aim == Some(Aim::Begin);
                    desk.aim = (!aiming).then_some(Aim::Begin);
                    desk.message = None;
                    continue;
                }
            },
            Order::BeginAt(cell) => Some(cell),
            Order::Test => None,
        };
        desk.finish_stroke();
        desk.close_sheet(level);
        if start.is_some_and(|cell| !level.contains(cell) || Level::new(level).is_solid(cell)) {
            desk.say(tr(
                "Choisis une case vide pour commencer",
                "Pick an empty cell to start from",
            ));
            continue;
        }
        let problem = level.problem();
        desk.save(&levels);
        if let Some(problem) = problem {
            desk.say(problem);
            continue;
        }
        desk.aim = None;
        desk.search = None;
        levels.custom_start = start;
        let from = AppState::Editor;
        workshop.play(from, &mut commands, &mut game, &settings, &mut next);
        return;
    }
}

/// Tab : du jeu, on revient a l'editeur.
fn stop_test(
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<Game>,
    workshop: Res<Workshop>,
    mut next: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Tab) && game.level == CUSTOM && workshop.is_testing() {
        next.set(AppState::Editor);
    }
}

#[allow(clippy::too_many_arguments)]
fn move_view(
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<MouseWheel>,
    mut motion: MessageReader<MouseMotion>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    levels: Res<Levels>,
    mut desk: ResMut<Desk>,
    camera: Single<(&mut Transform, &mut Projection), With<GameCamera>>,
) {
    let size = window.size();
    let Some(level) = levels.custom.as_ref().filter(|_| size.min_element() > 0.0) else {
        return;
    };
    let frame = Frame::new(size, scale.0);
    let mut view = desk.view.unwrap_or_else(|| View::whole(frame));
    let command = keys.any_pressed(COMMAND);
    let unit = view.height / size.y;

    if !command && desk.name.is_none() {
        let held = |codes: [KeyCode; 2]| f32::from(u8::from(keys.any_pressed(codes)));
        let push = Vec2::new(
            held([KeyCode::ArrowRight, KeyCode::KeyD]) - held([KeyCode::ArrowLeft, KeyCode::KeyA]),
            held([KeyCode::ArrowUp, KeyCode::KeyW]) - held([KeyCode::ArrowDown, KeyCode::KeyS]),
        );
        view.center += push * view.height * 1.2 * time.delta_secs().min(0.1);
    }
    let dragged: Vec2 = motion.read().map(|motion| motion.delta).sum();
    if mouse.pressed(MouseButton::Middle) {
        view.center += dragged * Vec2::new(-1.0, 1.0) * unit;
    }
    let cursor = window.cursor_position().unwrap_or(size / 2.0);
    for turn in wheel.read() {
        let (x, y) = match turn.unit {
            MouseScrollUnit::Line => (turn.x * 40.0, turn.y * 40.0),
            MouseScrollUnit::Pixel => (turn.x, turn.y),
        };
        if command {
            view.zoom(frame, cursor, (-y * 0.004).exp());
        } else if turn.unit == MouseScrollUnit::Line {
            // Une molette n'a qu'un sens, et les niveaux sont tout en longueur.
            view.center.x -= (x + y) * 2.0 * unit;
        } else {
            view.center += Vec2::new(-x, y) * unit;
        }
    }
    view.keep(frame, level);
    desk.bypass_change_detection().view = Some(view);

    let (mut transform, mut projection) = camera.into_inner();
    transform.translation.x = view.center.x;
    transform.translation.y = view.center.y;
    if let Projection::Orthographic(ortho) = &mut *projection {
        ortho.scaling_mode = ScalingMode::FixedVertical {
            viewport_height: view.height,
        };
    }
}

/// La case sous la souris, si elle est sur le dessin.
fn pointed(window: &Window, scale: f32, desk: &Desk) -> Option<IVec2> {
    let frame = Frame::new(window.size(), scale);
    let cursor = window.cursor_position()?;
    let place = desk.view?.world(frame, cursor);
    let cell = (place / TILE).floor().as_ivec2();
    frame.is_canvas(cursor).then_some(cell)
}

fn draw(
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut desk: ResMut<Desk>,
    mut levels: ResMut<Levels>,
    mut orders: MessageWriter<Order>,
) {
    // Les reglages cachent le dessin.
    let cell = pointed(&window, scale.0, &desk).filter(|_| desk.name.is_none());
    let Some(level) = &mut levels.custom else {
        return;
    };
    desk.bypass_change_detection().hover = cell.filter(|&cell| level.contains(cell));
    for (button, erases) in [(MouseButton::Left, false), (MouseButton::Right, true)] {
        if !mouse.just_pressed(button) {
            continue;
        }
        let Some(cell) = cell else {
            continue;
        };
        desk.finish_stroke();
        match desk.aim {
            Some(_) if erases => desk.aim = None,
            Some(Aim::Paste) => desk.paste(level, cell),
            Some(Aim::Begin) => {
                orders.write(Order::BeginAt(cell));
            }
            // Le clic droit oublie la selection.
            None if erases && desk.mode == Mode::Select => desk.selection = None,
            None if !erases && desk.mode != Mode::Select && is_area(desk.symbol()) => {
                let tool = desk.symbol();
                desk.edit(level, |level| level.paint(cell, tool));
            }
            None => {
                let symbol = if erases { ERASER } else { desk.symbol() };
                desk.stroke = Some(Stroke {
                    mode: desk.mode,
                    symbol,
                    start: cell,
                    last: cell,
                });
            }
        }
    }
    if desk.stroke.is_none() {
        return;
    }
    if !mouse.any_pressed([MouseButton::Left, MouseButton::Right]) {
        desk.release(level);
        return;
    }
    if let Some(cell) = cell {
        desk.draw(level, cell);
    }
}

/// Reconstruit le niveau affiche : le meme code que pour jouer.
fn refresh(mut commands: Commands, mut desk: ResMut<Desk>, levels: Res<Levels>, art: Res<Art>) {
    let Some(level) = levels.custom.as_ref().filter(|_| desk.stale) else {
        return;
    };
    desk.stale = false;
    commands.run_system_cached(spawn_level);
    // Ce que le jeu cache, mais qu'il faut voir ici.
    for (cell, symbol) in level.cells() {
        let (sprite, place) = match symbol {
            'x' | 'y' | 'z' | '(' | ')' | 'A' | 'a' | 'D' | 'd' | '[' | ']' | '{' | '}' => {
                if is_shown(level, symbol) {
                    continue;
                }
                let sprite = symbol_sprite(&art, level.theme, symbol);
                let place = place(symbol, cell, &sprite);
                (sprite, place)
            }
            _ => {
                let Some(item) = content(symbol) else {
                    continue;
                };
                // Le bonus, en petit sur son bloc.
                let mut sprite = symbol_sprite(&art, level.theme, item);
                sprite.custom_size = sprite.custom_size.map(|size| 0.75 * size);
                (sprite, center(cell))
            }
        };
        let place = Transform::from_translation(place.extend(1.2));
        commands.spawn((LevelEntity, sprite, place));
    }
}

/// Le jeu montre-t-il deja ce portail ? Pas sans son autre bout, ni la sortie
/// d'une porte vers l'exterieur.
fn is_shown(level: &LevelFile, symbol: char) -> bool {
    let pair = match symbol {
        'A' | 'a' => ['A', 'a'],
        'D' | 'd' => ['D', 'd'],
        '[' | ']' => return level.count(&['[', ']']) == 2,
        '{' | '}' => return level.count(&['{', '}']) == 2,
        _ => return false,
    };
    match level.dark {
        Some(_) => level.doors_work() && symbol != 'd',
        None => level.count(&pair) == 2,
    }
}

/// Le milieu d'une image posee dans cette case : les grandes depassent vers le
/// haut.
fn place(symbol: char, cell: IVec2, sprite: &Sprite) -> Vec2 {
    let size = sprite.custom_size.unwrap_or(Vec2::splat(TILE));
    let shift = match symbol {
        'x' | 'y' | 'z' => Vec2::new(TILE, size.y - TILE),
        'S' | '!' | '[' | ']' | '{' | '}' => Vec2::new(0.0, size.y - TILE),
        'i' => Vec2::new(0.0, TILE - size.y),
        // Son mat est a gauche de l'image.
        'c' => Vec2::new(24.0, size.y - TILE),
        'Q' => Vec2::new(-TILE, 0.0),
        'q' => Vec2::new(TILE, 0.0),
        _ => Vec2::ZERO,
    };
    center(cell) + shift / 2.0
}

fn draw_path(gizmos: &mut Gizmos, path: &[Vec2], color: Color) {
    for steps in path.windows(2) {
        // D'un portail a l'autre, il n'y a pas de trait.
        if steps[0].distance(steps[1]) < 4.0 * TILE {
            for shift in [0.0, 1.0, 2.0] {
                let shift = Vec2::splat(shift);
                gizmos.line_2d(steps[0] + shift, steps[1] + shift, color);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn show_grid(
    mut gizmos: Gizmos,
    window: Single<&Window, With<PrimaryWindow>>,
    desk: Res<Desk>,
    levels: Res<Levels>,
    built: Res<Level>,
    art: Res<Art>,
    ghost: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<Ghost>>,
) {
    let (Some(level), Some(view)) = (&levels.custom, desk.view) else {
        return;
    };
    let size = window.size();
    let half = Vec2::new(size.x / size.y, 1.0) * view.height / 2.0;
    let low = Vec2::new(0.0, -DEPTH as f32 * TILE);
    // Le ciel d'un niveau haut a aussi sa grille.
    let top = if level.is_tall() {
        level.height()
    } else {
        HEIGHT as i32
    };
    let high = Vec2::new(level.width() as f32, top as f32) * TILE;
    let from = (view.center - half).max(low);
    let to = (view.center + half).min(high);
    // Une grille blanche ne se voit pas dans les mondes clairs.
    let pale = matches!(level.theme, Theme::Candy | Theme::Clouds | Theme::Ice);
    let faint = if pale {
        Color::srgba(0.2, 0.1, 0.4, 0.14)
    } else {
        Color::srgba(1.0, 1.0, 1.0, 0.10)
    };
    for x in (from.x / TILE).ceil() as i32..=(to.x / TILE).floor() as i32 {
        // Une ligne plus marquee toutes les dix cases.
        let color = if x % 10 == 0 {
            faint.with_alpha(0.28)
        } else {
            faint
        };
        let x = x as f32 * TILE;
        gizmos.line_2d(Vec2::new(x, from.y), Vec2::new(x, to.y), color);
    }
    for y in (from.y / TILE).ceil() as i32..=(to.y / TILE).floor() as i32 {
        // La limite du sous-sol.
        let color = if y == 0 {
            Color::srgba(1.0, 0.8, 0.2, 0.6)
        } else {
            faint
        };
        let y = y as f32 * TILE;
        gizmos.line_2d(Vec2::new(from.x, y), Vec2::new(to.x, y), color);
    }
    gizmos.rect_2d(
        (low + high) / 2.0,
        high - low,
        Color::srgba(1.0, 1.0, 1.0, 0.7),
    );
    // Le trajet de ce qui bouge.
    for (middle, reach) in hazard::paths(&built) {
        let color = Color::srgba(1.0, 1.0, 1.0, 0.75);
        gizmos.line_2d(middle - reach, middle + reach, color);
        for end in [middle - reach, middle + reach] {
            gizmos.circle_2d(end, 4.0, color);
        }
    }

    // Ou mene chaque portail.
    for &(entrance, exit) in &built.portals {
        gizmos
            .arrow_2d(entrance, exit, Color::srgb(0.6, 1.0, 1.0))
            .with_tip_length(12.0);
    }

    // Une porte marche dans les deux sens.
    for &(one, other) in &built.doors {
        gizmos
            .arrow_2d(one, other, Color::srgb(1.0, 0.75, 0.35))
            .with_double_end()
            .with_tip_length(12.0);
    }

    // Le chemin du joueur automatique, et l'endroit ou il bloque.
    match &desk.verdict {
        Some(Verdict::Done(_, _, path)) => {
            draw_path(&mut gizmos, path, Color::srgb(0.2, 1.0, 0.3));
        }
        Some(Verdict::Stuck(path)) => {
            let red = Color::srgb(1.0, 0.15, 0.15);
            draw_path(&mut gizmos, path, Color::srgb(1.0, 0.6, 0.1));
            for radius in [28.0, 29.0, 30.0, 31.0] {
                gizmos.circle_2d(*path.last().unwrap_or(&built.start), radius, red);
            }
        }
        None => {}
    }

    let yellow = Color::srgb(1.0, 0.85, 0.25);
    let mut frame = |area: Area, color: Color| {
        let (min, max) = (area.min.as_vec2() * TILE, (area.max + 1).as_vec2() * TILE);
        // Plusieurs fois, pour un trait bien visible.
        for grow in [0.0, 1.0, 2.0, 3.0] {
            gizmos.rect_2d((min + max) / 2.0, max - min + grow, color);
        }
    };
    if let Some(area) = desk.selection {
        frame(area, yellow);
    }
    for tower in level.towers.iter().filter(|_| !level.is_tall()) {
        frame(tower.area(), Color::srgba(1.0, 1.0, 1.0, 0.7));
    }
    let (mut sprite, mut transform, mut visibility) = ghost.into_inner();
    visibility.set_if_neq(Visibility::Hidden);
    let Some(cell) = desk.hover else {
        return;
    };
    let stroke = desk.stroke.as_ref();
    let erasing = stroke.is_some_and(|stroke| stroke.symbol == ERASER);
    let symbol = match desk.aim {
        Some(Aim::Paste) => {
            if let Some(clip) = &desk.clip {
                frame(clip.area(cell), yellow);
                for (cell, _) in clip.placed(cell) {
                    frame(Area::new(cell, cell), yellow.with_alpha(0.45));
                }
            }
            return;
        }
        Some(Aim::Begin) => 'P',
        None if erasing => ERASER,
        None => desk.symbol(),
    };
    if is_area(symbol) && desk.mode != Mode::Select {
        // Rouge : la case ou ca ne tient pas.
        match level.footprint(symbol, cell) {
            Some(area) => frame(area, yellow),
            None => frame(Area::new(cell, cell), Color::srgb(1.0, 0.3, 0.3)),
        }
        return;
    }
    let start = stroke.map_or(cell, |stroke| stroke.start);
    if let Some(stroke) = stroke.filter(|s| matches!(s.mode, Mode::Rectangle | Mode::Select)) {
        frame(Area::new(start, stroke.last), yellow);
    }
    if desk.mode == Mode::Select && desk.aim.is_none() {
        frame(Area::new(cell, cell), yellow);
        return;
    }
    for cell in stamp(symbol, start, cell) {
        frame(Area::new(cell, cell), yellow);
    }
    visibility.set_if_neq(Visibility::Inherited);
    *sprite = symbol_sprite(&art, level.theme, symbol);
    let alpha = sprite.color.alpha();
    sprite.color.set_alpha(alpha * 0.6);
    transform.translation = place(symbol, cell, &sprite).extend(6.0);
}

/// Ouvre ou ferme les reglages du niveau.
fn show_sheet(
    mut commands: Commands,
    art: Res<Art>,
    ui: Res<UiArt>,
    desk: Res<Desk>,
    sheets: Query<Entity, With<Sheet>>,
) {
    if desk.name.is_none() {
        for sheet in &sheets {
            commands.entity(sheet).despawn();
        }
        return;
    }
    if !sheets.is_empty() {
        return;
    }
    let row = || Node {
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        column_gap: Val::Px(6.0),
        row_gap: Val::Px(6.0),
        ..default()
    };
    let title = |text| label(text, MEDIUM, Color::srgb(1.0, 0.80, 0.16));
    commands
        .spawn((
            DespawnOnExit(AppState::Editor),
            Sheet,
            GlobalZIndex(1),
            BackgroundColor(BAR),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(TOP_BAR + 12.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-450.0)),
                width: Val::Px(900.0),
                padding: UiRect::all(Val::Px(20.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
        ))
        .with_children(|sheet| {
            // Un titre seul sur sa ligne.
            let heading = |row: &mut ChildSpawnerCommands, image, text| {
                row.spawn(icon_image(&ui, image, 24.0));
                row.spawn(title(text));
            };
            // Le nom du reglage, puis ses boutons.
            let named = |row: &mut ChildSpawnerCommands, image, text| {
                row.spawn(icon_image(&ui, image, 24.0));
                row.spawn((
                    title(text),
                    Node {
                        width: Val::Px(160.0),
                        ..default()
                    },
                ));
            };
            sheet.spawn(row()).with_children(|row| {
                let text = tr("Nom (écris-le au clavier)", "Name (just type it)");
                heading(row, PENCIL, text);
            });
            sheet.spawn((
                Node {
                    height: Val::Px(40.0),
                    padding: UiRect::horizontal(Val::Px(12.0)),
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.07, 0.05, 0.11)),
                children![(Field::Name, label("", MEDIUM, Color::WHITE))],
            ));
            sheet
                .spawn(row())
                .with_children(|row| heading(row, PLANET, tr("Monde", "World")));
            sheet.spawn(row()).with_children(|row| {
                for (theme, french, english) in WORLDS {
                    let image = ground_image(&art, theme, 24.0);
                    image_button(row, Some(image), tr(french, english), Order::World(theme));
                }
            });
            sheet.spawn(row()).with_children(|row| {
                named(row, RULER, tr("Longueur", "Length"));
                size_buttons(row, Field::Length, Order::Resize, [10, 50]);
            });
            sheet.spawn(row()).with_children(|row| {
                named(row, TALL, tr("Hauteur", "Height"));
                size_buttons(row, Field::Height, Order::Rise, [5, 15]);
            });
            sheet.spawn(row()).with_children(|row| {
                named(row, SCREEN, tr("L'écran avance", "Moving screen"));
                for (speed, french, english) in SPEEDS {
                    icon_button(row, &ui, tr(french, english), Order::Scroll(speed));
                }
            });
            sheet.spawn(row()).with_children(|row| {
                named(row, MOON, tr("Zone sombre", "Dark area"));
                for (length, french, english) in DARKS {
                    icon_button(row, &ui, tr(french, english), Order::Dark(length));
                }
            });
            sheet
                .spawn(Node {
                    justify_content: JustifyContent::End,
                    ..default()
                })
                .with_children(|row| {
                    let image = icon_image(&ui, CHECK, 24.0);
                    image_button(row, Some(image), "OK", Order::Sheet);
                });
        });
}

/// La taille du niveau, entre ses boutons - et +.
fn size_buttons(
    row: &mut ChildSpawnerCommands,
    field: Field,
    order: fn(i32) -> Order,
    [little, much]: [i32; 2],
) {
    for step in [much, little] {
        text_button(row, &format!("- {step}"), order(-step));
    }
    row.spawn((
        Node {
            width: Val::Px(130.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(field, label("", MEDIUM, Color::WHITE))],
    ));
    for step in [little, much] {
        text_button(row, &format!("+ {step}"), order(step));
    }
}

fn write_fields(desk: Res<Desk>, levels: Res<Levels>, mut fields: Query<(&Field, &mut Text)>) {
    let Some(level) = &levels.custom else {
        return;
    };
    for (field, mut text) in &mut fields {
        let wanted = match field {
            Field::Title => level.name().into(),
            Field::Name => format!("{}_", desk.name.as_deref().unwrap_or("")),
            Field::Length => format!("{} {}", level.width(), tr("cases", "tiles")),
            Field::Height => format!("{} {}", level.height(), tr("cases", "tiles")),
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
}

fn autosave(time: Res<Time<Real>>, levels: Res<Levels>, mut desk: ResMut<Desk>) {
    let desk = desk.bypass_change_detection();
    if let Some(left) = &mut desk.unsaved {
        *left -= time.delta_secs();
        if *left <= 0.0 && desk.stroke.is_none() {
            desk.save(&levels);
        }
    }
}

fn save_on_exit(mut levels: ResMut<Levels>, mut desk: ResMut<Desk>) {
    if let Some(level) = &mut levels.custom {
        desk.close_sheet(level);
    }
    desk.save(&levels);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stroke(desk: &mut Desk, level: &mut LevelFile, symbol: char, from: IVec2, to: IVec2) {
        desk.stroke = Some(Stroke {
            mode: desk.mode,
            symbol,
            start: from,
            last: from,
        });
        desk.draw(level, from);
        desk.draw(level, to);
        desk.release(level);
    }

    #[test]
    fn strokes_have_no_holes_and_are_undone_at_once() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        let at = IVec2::new;
        stroke(&mut desk, &mut level, 'B', at(10, 5), at(30, 9));
        assert!((10..=30).all(|x| (5..=9).any(|y| level.at(at(x, y)) == 'B')));
        // Rien n'a change : rien a annuler.
        stroke(&mut desk, &mut level, 'B', at(10, 5), at(10, 5));
        assert_eq!(desk.undo.len(), 1);
        desk.step_back(&mut level, false);
        assert_eq!(level.count(&['B']), 0);
        desk.step_back(&mut level, false);
        desk.step_back(&mut level, true);
        assert!(level.count(&['B']) >= 21);
        // Un nouveau trait oublie ce qui etait annule.
        desk.step_back(&mut level, false);
        stroke(&mut desk, &mut level, 'o', at(3, 8), at(3, 8));
        assert!(desk.redo.is_empty());
    }

    /// De la vraie souris jusqu'au niveau : clic gauche, clic droit, et la
    /// palette qui ne dessine pas.
    #[test]
    fn the_mouse_draws_where_it_points() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut levels = Levels::load();
        levels.custom = Some(LevelFile::blank("Essai".into()));
        world.insert_resource(levels);
        // Un ecran deux fois plus grand que la reference.
        world.insert_resource(UiScale(2.0));
        let size = Vec2::new(2560.0, 1440.0);
        world.init_resource::<Messages<Order>>();
        let mut desk = Desk::default();
        desk.open("essai.json".into());
        desk.symbol = Some('B');
        desk.view = Some(View::whole(Frame::new(size, 2.0)));
        world.insert_resource(desk);
        let window = Window {
            resolution: (2560, 1440).into(),
            ..default()
        };
        let window = world.spawn((window, PrimaryWindow)).id();
        let mut press = |button: MouseButton, y: f32| {
            let mut mouse = ButtonInput::<MouseButton>::default();
            mouse.press(button);
            world.insert_resource(mouse);
            let cursor = bevy::math::DVec2::new(1300.0, y.into());
            let mut place = world.get_mut::<Window>(window).unwrap();
            place.set_physical_cursor_position(Some(cursor));
            world.run_system_once(draw).unwrap();
            world.insert_resource(ButtonInput::<MouseButton>::default());
            world.run_system_once(draw).unwrap();
            let level = world.resource::<Levels>().custom.as_ref().unwrap();
            let bricks = level.cells().filter(|(_, c)| *c == 'B');
            bricks.map(|(cell, _)| cell).collect::<Vec<_>>()
        };
        // Juste au-dessus de la palette : la ligne du bas.
        let edge = 1440.0 - 2.0 * BOTTOM_BAR;
        assert_eq!(press(MouseButton::Left, edge + 10.0), []);
        assert_eq!(press(MouseButton::Left, edge - 10.0), [IVec2::new(0, 0)]);
        assert_eq!(press(MouseButton::Left, 20.0).len(), 1);
        assert_eq!(press(MouseButton::Right, edge - 10.0), []);
    }

    #[test]
    fn rectangles_and_fills_are_one_change() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk {
            mode: Mode::Rectangle,
            ..default()
        };
        let at = IVec2::new;
        stroke(&mut desk, &mut level, 'B', at(24, 9), at(20, 5));
        assert_eq!(level.count(&['B']), 25);
        stroke(&mut desk, &mut level, ERASER, at(21, 6), at(23, 8));
        assert_eq!(level.count(&['B']), 16);
        desk.mode = Mode::Fill;
        stroke(&mut desk, &mut level, 'o', at(22, 7), at(22, 7));
        assert_eq!(level.count(&['o']), 9);
        // Un tuyau reste dans la piece, large de trois.
        stroke(&mut desk, &mut level, 'T', at(21, 7), at(21, 7));
        assert_eq!((level.count(&['B']), level.count(&['T'])), (16, 9));
        // Tout le ciel : refuse, et rien a annuler.
        stroke(&mut desk, &mut level, 'o', at(50, 9), at(50, 9));
        assert!(desk.message.is_some());
        assert_eq!(desk.undo.len(), 4);
        for _ in 0..4 {
            desk.step_back(&mut level, false);
        }
        assert_eq!(level.count(&['B', 'o', 'T']), 0);
    }

    #[test]
    fn pieces_are_copied_cut_and_pasted() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        let at = IVec2::new;
        assert!(!desk.copy(&level));
        stroke(&mut desk, &mut level, 'B', at(3, 4), at(5, 4));
        desk.mode = Mode::Select;
        // Le cadre prend aussi le depart, qui reste a sa place.
        stroke(&mut desk, &mut level, 'B', at(3, 2), at(5, 4));
        assert_eq!(desk.selection.unwrap().size(), at(3, 3));
        assert!(desk.copy(&level));
        desk.clear(&mut level);
        assert_eq!(level.count(&['B', 'P']), 1);
        desk.paste(&mut level, at(40, 8));
        desk.paste(&mut level, at(-1, 8));
        assert_eq!(level.count(&['P']), 1);
        assert!((39..=41).all(|x| level.at(at(x, 9)) == 'B'));
        // Ce qui depasse est perdu, sans planter.
        assert_eq!(level.count(&['B']), 4);
        // On peut coller dans un autre niveau.
        desk.open("autre.json".into());
        assert!(desk.clip.is_some() && desk.undo.is_empty());
    }

    #[test]
    fn a_bonus_goes_inside_a_block() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        let at = IVec2::new;
        stroke(&mut desk, &mut level, '?', at(10, 5), at(12, 5));
        stroke(&mut desk, &mut level, 's', at(11, 5), at(13, 5));
        let row: String = (10..=13).map(|x| level.at(at(x, 5))).collect();
        assert_eq!(row, "?33s");
        let built = Level::new(&level);
        assert_eq!(built.solid(at(11, 5)), '?');
        assert!(built.gifts[&at(11, 5)] == crate::item::Item::Star);
        // Une piece n'est pas un bonus : elle prend la place du bloc.
        stroke(&mut desk, &mut level, 'o', at(10, 5), at(10, 5));
        assert_eq!(level.at(at(10, 5)), 'o');
    }

    #[test]
    fn typing_a_name() {
        let press = |key: Key, text: Option<&str>| KeyboardInput {
            key_code: KeyCode::KeyA,
            logical_key: key,
            state: bevy::input::ButtonState::Pressed,
            text: text.map(Into::into),
            repeat: false,
            window: Entity::PLACEHOLDER,
        };
        let mut level = LevelFile::blank("Mon niveau".into());
        let mut desk = Desk {
            name: Some("Ét".into()),
            ..default()
        };
        let name = desk.name.as_mut().unwrap();
        for text in ["é", "\u{8}", "🦊", " "] {
            type_name(name, &press(Key::Character(text.into()), Some(text)));
        }
        assert_eq!(name, "Été ");
        type_name(name, &press(Key::Backspace, Some("\u{8}")));
        assert_eq!(name, "Été");
        for _ in 0..90 {
            type_name(name, &press(Key::Character("x".into()), Some("x")));
        }
        assert_eq!(name.chars().count(), NAME_LENGTH);
        desk.close_sheet(&mut level);
        assert!(level.name().starts_with("Été"));
        desk.step_back(&mut level, false);
        assert_eq!(level.name(), "Mon niveau");
        // Un nom vide ne compte pas.
        desk.name = Some("  ".into());
        desk.close_sheet(&mut level);
        assert_eq!(level.name(), "Mon niveau");
    }

    /// Deux moities, toujours alignees, meme en revenant vers la gauche.
    #[test]
    fn pipes_are_two_cells_wide() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        stroke(
            &mut desk,
            &mut level,
            'T',
            IVec2::new(20, 2),
            IVec2::new(17, 2),
        );
        let row: String = (15..24).map(|x| level.at(IVec2::new(x, 2))).collect();
        assert_eq!(row, ".TTTTTT..");
    }

    #[test]
    fn the_view_stays_on_the_level() {
        let level = LevelFile::blank("Essai".into());
        let frame = Frame::new(Vec2::new(1280.0, 720.0), 1.0);
        let mut view = View::whole(frame);
        view.keep(frame, &level);
        // Le bas du niveau est juste au-dessus de la palette, a gauche.
        let corner = view.world(frame, Vec2::new(0.0, 720.0 - BOTTOM_BAR));
        assert!(corner.y.abs() < 0.01 && (-3.0 * TILE..=0.0).contains(&corner.x));
        // Le point sous la souris ne bouge pas en zoomant.
        let cursor = Vec2::new(900.0, 300.0);
        let before = view.world(frame, cursor);
        view.zoom(frame, cursor, 0.7);
        assert!(view.world(frame, cursor).distance(before) < 0.01);
        view.center = Vec2::splat(1e9);
        view.keep(frame, &level);
        assert!(view.center.x < level.width() as f32 * TILE);
    }

    #[test]
    fn every_icon_is_in_the_image() {
        use Order::*;
        let modes = MODES.map(|(mode, _, _)| Mode(mode));
        let others = [
            Leave,
            Sheet,
            Undo,
            Redo,
            Judge,
            Begin,
            Test,
            Copy,
            Cut,
            Paste,
            Clear,
            Pick(ERASER),
        ];
        let tabs = (0..TABS.len()).map(Tab);
        let all = others.into_iter().chain(modes).chain(tabs);
        let speeds = SPEEDS.map(|choice| Scroll(choice.0));
        let darks = DARKS.map(|choice| Dark(choice.0));
        let mut icons: Vec<_> = all.chain(speeds).chain(darks).filter_map(icon).collect();
        icons.extend([PENCIL, PLANET, RULER, SCREEN, MOON, CHECK]);
        icons.extend([NEW, IMPORT, SHARE, BACK, BAG, EXIT, RESTART, HOUSE]);
        // La coupe et les barres : l'accueil a maintenant ses propres images.
        icons.extend([41, 42]);
        icons.sort();
        icons.dedup(); // "Non" et la lune servent deux fois
        let count = crate::ui::EDITOR_ICONS;
        assert_eq!(TALL + 1, crate::options::JAWS);
        assert_eq!(crate::options::JAWS + 1, count as usize);
        // Les suivantes sont celles des reglages : voir le test de options.rs.
        let last = crate::options::KEYBOARD;
        assert_eq!(icons, (0..last).collect::<Vec<_>>());
        // La largeur est ecrite dans l'entete du PNG.
        let png = std::fs::read("assets/ui/editor_icons.png").unwrap();
        assert_eq!(png[16..20], (14 * count).to_be_bytes());
    }

    #[test]
    fn every_tool_is_unique_and_known() {
        let symbols = symbols();
        for (i, symbol) in symbols.iter().enumerate() {
            assert!(!symbols[..i].contains(symbol), "{symbol}");
        }
        let mut level = LevelFile::blank("Essai".into());
        for &symbol in &symbols {
            level.paint(IVec2::new(50, 5), '.').ok();
            level.paint(IVec2::new(50, 5), symbol).ok();
            let text = serde_json::to_string(&level).unwrap();
            assert!(LevelFile::read(&text).is_ok(), "{symbol}");
        }
    }
}
