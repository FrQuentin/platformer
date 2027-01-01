//! L'editeur de niveaux : on dessine sur le vrai niveau, avec les symboles de
//! level.rs, puis on l'essaie aussitot.

mod hand;
pub mod map;
mod panels;
mod trace;
mod wheel;

use std::collections::HashSet;

use bevy::{
    camera::ScalingMode,
    input::{
        keyboard::{Key, KeyboardInput},
        mouse::{AccumulatedMouseMotion, MouseMotion, MouseScrollUnit, MouseWheel},
    },
    picking::hover::Hovered,
    prelude::*,
    ui::VisualBox,
    window::PrimaryWindow,
};

use crate::{
    areas::{self, CAPTAIN, JELLY, KRAKEN, KURO, QUEEN, RAZE, SCARAB, TOWER, is_area},
    art::Art,
    background::scroll_background,
    beaver::BEAVER,
    bomb::BOMBER,
    boss::BossArt,
    boxes::{self, BOX},
    camera::{GameCamera, camera_follow},
    chameleon::CHAMELEON,
    climber::CLIMBER,
    clip::{self, Area, Clip},
    current, draft,
    finish::POLE,
    game::Game,
    gamepad::{Icon, Pad, PadIcon, STICK, ShownWithPad, icon_index, pad_icon, spawn_entry},
    ghost,
    hazard::{self, cloud_movement, gun_movement, whale_movement},
    item::{content, is_lucky, wrapped},
    keycap::{Cap, Device},
    lang::tr,
    level::{
        CUSTOM, DEPTH, HEIGHT, Hidden, Level, LevelEntity, LevelFile, Levels, Theme, center,
        flag_preview, spawn_level, symbol_sprite,
    },
    menu::AppState,
    mine,
    mole::MOLE,
    note::{EGG, EGG_BLOCK, NOTE},
    physics::TILE,
    pipe::{self, WAYS, is_way},
    plant,
    pulley::{self, PULLEY},
    rope,
    scrap::{CHUTE, GRINDER},
    settings::Settings,
    snowball::SNOWBALL,
    solver::{Search, Skill, Verdict},
    sound::Sfx,
    switch::{PLATE, SUMMONED},
    tanuki,
    tide::TIDE,
    treant::TREANT,
    ui::{BAR_PADDING, BIG, MEDIUM, SMALL, UiArt, framed, label, pad_bar},
    veil::{self, VEIL},
    workshop::{Workshop, save_error},
};

use hand::Hand;
use panels::{Panel, Zone};
use trace::Trace;

/// Un outil : son symbole, et ses noms en francais et en anglais.
type Tool = (char, &'static str, &'static str);
type Tab = (&'static str, &'static str, &'static [Tool]);

const ERASER: char = '.';

const TABS: [Tab; 13] = [
    (
        "Terrain",
        "Ground",
        &[
            ('#', "Sol", "Ground"),
            ('B', "Brique", "Brick"),
            ('_', "Acier : rien ne le casse", "Steel: nothing breaks it"),
            (
                '\'',
                "TNT : l'attaque vers le bas la fait sauter",
                "TNT: a ground pound blows it up",
            ),
            ('I', "Glace", "Ice"),
            ('/', "Pente qui monte", "Slope going up"),
            ('|', "Pente qui descend", "Slope going down"),
            ('S', "Ressort", "Spring"),
            (
                NOTE,
                "Bloc de note : à la suite, ils jouent une chanson",
                "Note block: in a row, they play a song",
            ),
            (
                TIDE,
                "Lave qui monte : une en bas de la salle, une là où elle s'arrête",
                "Rising lava: one at the bottom of the room, one where it stops",
            ),
            (
                GRINDER,
                "Broyeur : à la suite, au bout d'un tapis, à la place du sol",
                "Grinder: in a row, at the end of a belt, in place of the ground",
            ),
            (
                CHUTE,
                "Goulotte : sa ferraille tombe et suit le tapis du dessous",
                "Chute: its scrap falls and rides the belt below",
            ),
        ],
    ),
    (
        "Tuyaux",
        "Pipes",
        &[
            (
                'T',
                "Tuyau : il descend tout seul jusqu'au sol",
                "Pipe: it goes down to the ground by itself",
            ),
            (
                '"',
                "Entrée secrète : clique sur un tuyau",
                "Secret entrance: click on a pipe",
            ),
            (
                '\\',
                "Sortie secrète : clique sur un autre tuyau",
                "Secret exit: click on another pipe",
            ),
            (
                'x',
                "Plante qui croque : clique sur un tuyau",
                "Biting plant: click on a pipe",
            ),
            (
                'y',
                "Plante qui crache : clique sur un tuyau",
                "Spitting plant: click on a pipe",
            ),
            (
                'z',
                "Plante sournoise : elle se cache dans un tuyau",
                "Sneaky plant: it hides in a pipe",
            ),
            (
                WAYS.0,
                "Aller caché : le tuyau qui mène au niveau caché",
                "Way in: the pipe to the hidden level",
            ),
            (
                WAYS.1,
                "Retour caché : le tuyau qui en revient",
                "Way back: the pipe back from the hidden level",
            ),
        ],
    ),
    (
        "Plateformes",
        "Platforms",
        &[
            (
                'm',
                "Va-et-vient : une plateforme qui glisse sur les côtés",
                "Slider: a platform moving sideways",
            ),
            (
                'w',
                "Ascenseur : une plateforme qui monte et descend",
                "Lift: a platform moving up and down",
            ),
            (
                '1',
                "Clignotante 1 : elle apparaît et disparaît",
                "Blinker 1: it comes and goes",
            ),
            (
                '2',
                "Clignotante 2 : elle vient quand la 1 s'en va",
                "Blinker 2: it comes when 1 goes",
            ),
            (
                PULLEY,
                "Poulie : clique pour la poser, glisse pour l'écarter",
                "Pulley: click to place it, drag to spread it",
            ),
            (
                BOX,
                "Caisse : on la porte, et elle pèse sur les poulies",
                "Crate: carry it, it weighs on pulleys",
            ),
            ('~', "Sable fragile", "Crumbling sand"),
            (
                '%',
                "Nuage mou : on s'y enfonce",
                "Soft cloud: you sink into it",
            ),
            (
                '<',
                "Tapis gauche : il roule vers la gauche",
                "Left belt: it rolls to the left",
            ),
            (
                '>',
                "Tapis droit : il roule vers la droite",
                "Right belt: it rolls to the right",
            ),
            (
                ';',
                "Corde : on s'y balance, pendue à son mât",
                "Rope: swing on it, from its mast",
            ),
            (
                CLIMBER,
                "Plante à grimper : dessine-la de bas en haut",
                "Climbing plant: draw it from the ground up",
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
        ],
    ),
    (
        "Filous",
        "Tricksters",
        &[
            (
                '-',
                "Tortue : sa carapace se pousse, se ramasse et se lance",
                "Turtle: kick its shell, or pick it up and throw it",
            ),
            ('j', "Rover", "Rover"),
            (
                '`',
                "Golem : ses pierres roulent",
                "Golem: its boulders roll",
            ),
            (
                BOMBER,
                "Artificier : ramasse sa bombe, et renvoie-la-lui",
                "Bomber: pick up its bomb and throw it back",
            ),
            (
                MOLE,
                "Taupinouille : cachée sous terre, elle te saute dessus",
                "Diggadoodle: it hides underground, then pops out",
            ),
            (
                CHAMELEON,
                "Caméléon : contre un mur, il vole ; rattrape-le",
                "Chameleon: on a wall, it steals; catch it",
            ),
            (
                BEAVER,
                "Castor : il pousse un tronc géant, à poser en haut d'une pente",
                "Beaver: it pushes a giant log; place it at the top of a slope",
            ),
            (
                SNOWBALL,
                "Boule de neige : dépasse-la, elle te poursuit dans la pente",
                "Snowball: walk past it and it chases you down the slope",
            ),
            (
                TREANT,
                "Arbre géant : il te poursuit ; laisse-lui 8 cases de haut",
                "Giant tree: it chases you; leave it 8 tiles of height",
            ),
            (
                'G',
                "Fantôme : il fonce dès qu'on lui tourne le dos",
                "Ghost: it rushes at you once you look away",
            ),
        ],
    ),
    (
        "Mer",
        "Sea",
        &[
            (
                ',',
                "Piranha : il bondit hors de la mer",
                "Piranha: it leaps out of the sea",
            ),
            (
                'u',
                "Requin, seulement dans l'eau",
                "Shark, only in the water",
            ),
            ('J', "Méduse", "Jellyfish"),
            ('@', "Oursin", "Sea urchin"),
            (
                'e',
                "Mine : elle est accrochée au fond",
                "Mine: chained to the bottom",
            ),
            ('O', "Baleine et son jet", "Whale and its spout"),
            (
                current::LEFT,
                "Courant vers la gauche : on ne peut pas le remonter",
                "Left current: nobody can swim against it",
            ),
            (
                current::RIGHT,
                "Courant vers la droite : on ne peut pas le remonter",
                "Right current: nobody can swim against it",
            ),
            (
                current::UP,
                "Courant qui monte : il emporte vers la surface",
                "Rising current: it carries you up",
            ),
            (
                current::DOWN,
                "Courant qui descend : il entraîne vers le fond",
                "Sinking current: it drags you down",
            ),
        ],
    ),
    (
        "Pièges",
        "Traps",
        &[
            ('^', "Piques", "Spikes"),
            ('v', "Piques au plafond", "Ceiling spikes"),
            ('L', "Lave", "Lava"),
            (
                'f',
                "Boule de feu : elle saute de la lave",
                "Fireball: it jumps out of the lava",
            ),
            ('X', "Scie", "Saw"),
            ('C', "Presse", "Crusher"),
            (
                'i',
                "Stalactite : elle tombe quand on passe",
                "Stalactite: it falls when you pass",
            ),
            ('M', "Météorites", "Meteors"),
            ('l', "Laser", "Laser"),
            (
                'Y',
                "Geyser : il lance le héros",
                "Geyser: launches the hero",
            ),
            ('Q', "Canon vers la gauche", "Left cannon"),
            ('q', "Canon vers la droite", "Right cannon"),
        ],
    ),
    (
        "Trésors",
        "Treasure",
        &[
            ('o', "Pièce", "Coin"),
            ('$', "Gemme", "Gem"),
            (
                'U',
                "Grosse pièce, trois au maximum",
                "Big coin, three at most",
            ),
            ('?', "Bloc ? : une pièce dedans", "? block: a coin inside"),
            (
                '=',
                "Bloc mystère : un bonus au hasard",
                "Mystery block: a random item",
            ),
            (
                '&',
                "Bloc à gemme : elle est dedans",
                "Gem block: it is inside",
            ),
        ],
    ),
    (
        "Pouvoirs",
        "Powers",
        &[
            ('h', "Cœur", "Heart"),
            ('*', "Flamme : une charge de dash", "Flame: one dash charge"),
            ('s', "Étoile", "Star"),
            ('W', "Ailes", "Wings"),
            ('b', "Bulle", "Bubble"),
            ('r', "Feu de renard", "Fox fire"),
            ('n', "Ronde de flammes", "Ring of flames"),
            ('t', "Éclair", "Lightning"),
            ('+', "Pleine lune : le loup", "Full moon: the wolf"),
            (
                EGG,
                "Œuf du tanuki, la monture",
                "Egg of the tanuki, the mount",
            ),
        ],
    ),
    (
        "Surprises",
        "Surprises",
        &[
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
            (
                EGG_BLOCK,
                "Bloc surprise : l'œuf du tanuki",
                "Lucky block: the tanuki egg",
            ),
        ],
    ),
    (
        "Passages",
        "Passages",
        &[
            (
                'A',
                "Portail 1, entrée (ou porte vers le noir)",
                "Portal 1, entrance (or door to the dark)",
            ),
            ('a', "Portail 1, sortie", "Portal 1, exit"),
            (
                'D',
                "Portail 2, entrée (ou porte du fond)",
                "Portal 2, entrance (or door out of the dark)",
            ),
            ('d', "Portail 2, sortie", "Portal 2, exit"),
            (
                '[',
                "Porte 1 : elle s'ouvre avec une touche",
                "Door 1: opens with a key press",
            ),
            (']', "Porte 1, l'autre bout", "Door 1, other end"),
            (
                '{',
                "Porte 2 : elle s'ouvre avec une touche",
                "Door 2: opens with a key press",
            ),
            ('}', "Porte 2, l'autre bout", "Door 2, other end"),
            (
                PLATE,
                "Dalle : elle fait apparaître les plateformes magiques",
                "Plate: it makes the magic platforms appear",
            ),
            (
                SUMMONED,
                "Plateforme magique : elle obéit à la dalle la plus proche",
                "Magic platform: it obeys the nearest plate",
            ),
            (
                VEIL,
                "Faux mur : on dirait du sol, mais on passe à travers",
                "Fake wall: it looks like ground, but you walk through",
            ),
        ],
    ),
    (
        "Boss",
        "Bosses",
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
        ],
    ),
    (
        "Parcours",
        "Course",
        &[
            ('P', "Départ", "Start"),
            ('c', "Point de passage", "Checkpoint"),
            (
                'F',
                "Arrivée : le drapeau de la fin",
                "Finish: the final flag",
            ),
            ('!', "Décor", "Scenery"),
            (
                TOWER,
                "Tour à grimper : clique encore pour l'agrandir",
                "Climbing tower: click again to make it taller",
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
        _ if is_way(symbol) => level.hidden.is_some(),
        ',' => theme.has_sea(),
        'u' | current::LEFT | current::RIGHT | current::UP | current::DOWN => {
            level.water || theme == Theme::Island
        }
        '!' => matches!(theme, Theme::Island | Theme::Pirate | Theme::Haunted),
        _ => true,
    }
}

/// Un boss qui ne vit pas dans ce monde : on le montre, mais eteint. En le
/// posant, on lit pourquoi.
fn is_stranger(symbol: char, level: &LevelFile) -> bool {
    areas::boss(symbol).is_some_and(|kind| level.wrong_boss(kind).is_some())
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

pub fn world_name(theme: Theme) -> &'static str {
    let world = WORLDS.iter().find(|world| world.0 == theme);
    world.map_or("", |&(_, french, english)| tr(french, english))
}

/// Ce qui vit dans le niveau, plantes et poissons compris.
pub fn is_foe(symbol: char) -> bool {
    [BOMBER, MOLE, CHAMELEON, BEAVER, SNOWBALL, TREANT].contains(&symbol)
        || "EHRNKV-j`u,xyz".contains(symbol)
}

/// Ce qui se pose sur un tuyau : les passages secrets et les plantes.
fn sits_on_pipe(symbol: char) -> bool {
    pipe::sits_on(symbol)
}

/// Cette marque ne peut pas prendre la place de celle-la : c'est l'autre bout.
fn clashes(symbol: char, old: char) -> bool {
    other_end(symbol) == Some(old) || (symbol != old && is_way(symbol) && is_way(old))
}

/// L'autre bout de ce qui marche par deux.
fn other_end(symbol: char) -> Option<char> {
    let pairs = ["\"\\", "Aa", "Dd", "[]", "{}"];
    pairs.iter().find_map(|pair| {
        let mut ends = pair.chars();
        let ends = (ends.next()?, ends.next()?);
        match symbol {
            _ if symbol == ends.0 => Some(ends.1),
            _ if symbol == ends.1 => Some(ends.0),
            _ => None,
        }
    })
}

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
#[derive(Message, Clone, Copy, PartialEq, Debug)]
enum Order {
    Tab(usize),
    Pick(char),
    /// La pipette : prend l'outil de la case visee.
    Sample,
    /// Reprend un des derniers outils, par son bouton ou par sa place.
    Recall(char),
    Slot(usize),
    Mode(Mode),
    Undo,
    Redo,
    Copy,
    Cut,
    Paste,
    /// Montre ou range les blocs, a gauche.
    Box,
    /// Enregistre tout de suite, et le dit.
    Save,
    /// Ouvre ou ferme le menu "Plus", la liste des touches.
    More,
    Keys,
    /// Ferme le panneau ouvert.
    Shut,
    /// Vide la selection.
    Clear,
    /// La gauche a droite : la selection, ou ce qu'on va coller.
    Flip,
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
    /// Son bouton est reste appuye : encore un pas, en cases, et vers le haut ?
    Again(i32, bool),
    /// Montre ou range les reglages qui servent peu.
    Extra,
    /// L'ecran avance a cette vitesse.
    Scroll(Option<f32>),
    /// La zone sombre, et sa longueur.
    Dark(Option<usize>),
    /// Montre le niveau, ou son niveau cache ; le cree s'il n'y en a pas.
    Part(bool),
    /// Supprime le niveau cache.
    Unhide,
    /// Le clavier a l'ecran, pour ecrire le nom a la manette.
    Keyboard,
    Letter(char),
    /// Efface la derniere lettre.
    Rub,
    /// Le nom est ecrit : retour aux reglages.
    Written,
    /// Ferme les reglages.
    Close,
    /// Echap : referme ce qui est ouvert, ou s'en va.
    Escape,
    /// Pareil, sans jamais s'en aller.
    Cancel,
    Leave,
}

impl Order {
    /// Un bouton de la fenetre des reglages.
    fn is_in_sheet(self) -> bool {
        matches!(
            self,
            Self::World(_)
                | Self::Resize(_)
                | Self::Rise(_)
                | Self::Again(..)
                | Self::Extra
                | Self::Scroll(_)
                | Self::Dark(_)
                | Self::Unhide
                | Self::Keyboard
                | Self::Letter(_)
                | Self::Rub
                | Self::Written
                | Self::Close
        )
    }

    /// Ce qu'on lit en passant dessus.
    fn name(self) -> Option<String> {
        let command = if cfg!(target_os = "macos") {
            "Cmd"
        } else {
            "Ctrl"
        };
        let with = |name: &str, key: &str| format!("{name} ({command} + {key})");
        Some(match self {
            Self::Pick(ERASER) => {
                tr("Efface, comme le clic droit", "Erases, like a right click").into()
            }
            Self::Pick(symbol) | Self::Recall(symbol) => tool_name(symbol).into(),
            Self::Mode(Mode::Brush) => tr("Dessine case par case", "Draws cell by cell").into(),
            Self::Mode(Mode::Rectangle) => tr("Remplit un cadre", "Fills a frame").into(),
            Self::Mode(Mode::Fill) => {
                tr("Remplit toute une zone fermée", "Fills a whole closed area").into()
            }
            Self::Mode(Mode::Select) => tr(
                "Déplacer, copier ou retourner un morceau",
                "Move, copy or flip a piece",
            )
            .into(),
            Self::Box => tr(
                "Montrer ou ranger les blocs, à gauche",
                "Show or hide the blocks, on the left",
            )
            .into(),
            Self::Save => with(tr("Enregistrer", "Save"), "S"),
            Self::More => tr("Plus d'options", "More options").into(),
            Self::Undo => with(tr("Annuler", "Undo"), "Z"),
            Self::Redo => with(tr("Rétablir", "Redo"), "Y"),
            Self::Copy => with(tr("Copier", "Copy"), "C"),
            Self::Cut => with(tr("Couper", "Cut"), "X"),
            Self::Paste => with(tr("Coller", "Paste"), "V"),
            Self::Clear => tr("Vider (Suppr)", "Clear (Delete)").into(),
            Self::Flip => tr("Retourner (R)", "Flip (R)").into(),
            Self::Test => tr("Tester (Tab)", "Test (Tab)").into(),
            Self::Sheet => tr("Réglages du niveau", "Level settings").into(),
            Self::Part(true) => tr(
                "Un petit niveau au bout d'un tuyau secret",
                "A small level at the end of a secret pipe",
            )
            .into(),
            Self::Leave => tr("Retour à mes niveaux", "Back to my levels").into(),
            _ => return None,
        })
    }
}

/// Le bouton sous la souris, ou choisi a la manette : on montre son nom.
#[derive(Resource, Default)]
struct Hinted(Option<Order>);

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
    /// On a attrape la selection : elle suit.
    moves: bool,
}

/// Combien de traits on peut annuler.
const MEMORY: usize = 100;
/// Il s'enregistre tout seul apres ce temps sans rien changer.
const SAVE_DELAY: f32 = 1.0;
const MESSAGE_TIME: f32 = 4.0;
/// Entre deux bruits d'un meme trait, en secondes.
const NOISE_GAP: f32 = 0.07;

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
    /// La boite des blocs, le menu ou les touches, quand ils sont ouverts.
    panel: Option<Panel>,
    /// Le clavier a l'ecran est ouvert.
    typing: bool,
    /// Les reglages qui servent peu sont montres.
    extra: bool,
    /// Combien de pas a deja fait un bouton - ou + maintenu.
    repeats: u32,
    /// A la manette, cet appui a deja fait un pas.
    stepped: bool,
    view: Option<View>,
    /// On dessine dans le niveau cache.
    inside: bool,
    /// Ce qu'on voyait de l'autre cote.
    other_view: Option<View>,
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
    /// Le dernier essai du joueur.
    trace: Trace,
    /// Le bruit de ce qui vient de changer.
    noise: Option<Sfx>,
    /// Les derniers outils utilises.
    recent: Recent,
    /// Les blocs de gauche sont ranges.
    folded: bool,
}

/// Combien d'outils il retient.
const RECENT: usize = 8;
/// Ceux d'un debutant, du plus utile au moins utile.
const STARTERS: [char; RECENT] = ['#', 'B', '?', 'o', 'E', 'T', '^', 'c'];

/// Les derniers outils utilises. Chacun garde sa place : un nouveau prend celle
/// du plus ancien, sans pousser les autres.
struct Recent {
    /// L'outil, et quand il a servi.
    tools: Vec<(char, u32)>,
    uses: u32,
}

impl Default for Recent {
    fn default() -> Self {
        // Le dernier est le premier a laisser sa place.
        let uses = RECENT as u32;
        let tools = STARTERS.into_iter().zip((1..=uses).rev()).collect();
        Self { tools, uses }
    }
}

impl Recent {
    fn add(&mut self, symbol: char) {
        // La gomme a deja son bouton.
        if symbol == ERASER {
            return;
        }
        self.uses += 1;
        let new = (symbol, self.uses);
        if let Some(tool) = self.tools.iter_mut().find(|tool| tool.0 == symbol) {
            *tool = new;
        } else if self.tools.len() < RECENT {
            self.tools.push(new);
        } else if let Some(oldest) = self.tools.iter_mut().min_by_key(|tool| tool.1) {
            *oldest = new;
        }
    }

    /// Ceux qui servent dans ce niveau.
    fn shown(&self, level: &LevelFile) -> Vec<char> {
        let tools = self.tools.iter().map(|tool| tool.0);
        tools
            .filter(|&symbol| exists(symbol, level) && !is_stranger(symbol, level))
            .collect()
    }
}

impl Desk {
    /// Un autre niveau. On garde ce qu'on a copie, pour le coller dedans, et les
    /// derniers outils.
    pub fn open(&mut self, file: String) {
        *self = Self {
            file,
            clip: self.clip.take(),
            recent: std::mem::take(&mut self.recent),
            folded: self.folded,
            ..default()
        };
    }

    /// Ce que les barres et les blocs laissent au dessin.
    fn frame(&self, size: Vec2, scale: f32) -> Frame {
        let left = if self.folded { 0.0 } else { SIDE * scale };
        Frame {
            left,
            ..Frame::new(size, scale)
        }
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
        // Ce qu'elle disait est deja vieux.
        self.message = None;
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
            // On va voir la ou ca change.
            let inside = old.changes_inside(level);
            to.push(std::mem::replace(level, old));
            self.show_part(inside);
            self.changed();
            self.noise = Some(if redo { Sfx::Redo } else { Sfx::Undo });
        }
    }

    /// Passe du niveau a son niveau cache, ou l'inverse. Chacun garde sa vue.
    fn show_part(&mut self, inside: bool) {
        if self.inside == inside {
            return;
        }
        self.finish_stroke();
        self.inside = inside;
        std::mem::swap(&mut self.view, &mut self.other_view);
        self.aim = None;
        self.selection = None;
        self.search = None;
        self.verdict = None;
        // La mini-carte aussi change.
        self.stale = true;
    }

    /// Un changement d'un seul coup. Vrai si le niveau a change.
    fn edit(
        &mut self,
        level: &mut LevelFile,
        change: impl FnOnce(&mut LevelFile) -> Result<bool, &'static str>,
    ) -> bool {
        self.finish_stroke();
        let before = level.clone();
        match change(level) {
            Ok(true) => {
                self.before = Some(before);
                self.commit();
                self.changed();
                true
            }
            Ok(false) => false,
            Err(reason) => {
                *level = before;
                self.say(reason);
                false
            }
        }
    }

    /// Pose ces symboles, sans finir le changement.
    fn paint(&mut self, level: &mut LevelFile, cells: impl IntoIterator<Item = (IVec2, char)>) {
        let before = self.before.is_none().then(|| level.clone());
        let mut refused = None;
        let mut changed = false;
        let mut noise = Sfx::Erase;
        let part = level.part(self.inside);
        for (cell, symbol) in cells {
            // Rien ne deborde dans le niveau cache, ni dehors.
            if !part.contains(&cell.x) {
                continue;
            }
            // Un tuyau n'est jamais coupe en deux : le reste s'en va avec.
            let rest = if symbol == 'T' {
                Vec::new()
            } else {
                level.pipe_rest(cell)
            };
            match level.paint(cell, symbol) {
                Ok(true) => {
                    changed = true;
                    for cell in rest {
                        level.write(cell, ERASER);
                    }
                    if symbol != ERASER {
                        noise = Sfx::Place;
                    }
                }
                Ok(false) => {}
                Err(reason) => refused = Some(reason),
            }
        }
        if changed {
            self.before = self.before.take().or(before);
            self.changed();
            self.noise = Some(noise);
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
        // Une poulie se pose en entier, quand on relache.
        if stroke.mode != Mode::Brush || symbol == PULLEY {
            return;
        }
        let steps: Vec<_> = if sits_on_pipe(symbol) {
            // Une seule par clic.
            if self.before.is_some() {
                return;
            }
            // Elles se collent au tuyau vise.
            match line(from, cell)
                .filter_map(|cell| level.on_pipe(cell))
                .last()
            {
                Some(place) if clashes(symbol, level.at(place)) => {
                    self.say(tr(
                        "L'autre bout va sur un autre tuyau",
                        "The other end goes on another pipe",
                    ));
                    return;
                }
                Some(place) => vec![place],
                None => {
                    self.say(tr("Ça se pose sur un tuyau", "That goes on a pipe"));
                    return;
                }
            }
        } else {
            let steps = line(from, cell);
            steps
                .map(|cell| match symbol {
                    // Pas ce qui etait derriere ce qu'on vient d'effacer.
                    ERASER if self.before.is_none() => press_over(level, cell).unwrap_or(cell),
                    _ => cell,
                })
                .collect()
        };
        let cells = steps.into_iter().flat_map(|cell| match symbol {
            'T' => dropped(level, start, cell),
            _ => stamp(symbol, start, cell).collect(),
        });
        // Un bonus pose sur un bloc surprise va dedans.
        let cells: Vec<_> = cells
            .map(|cell| {
                let old = level.at(cell);
                let inside = wrapped(symbol).filter(|_| is_lucky(old));
                (cell, inside.unwrap_or(symbol))
            })
            .collect();
        // Une poulie s'efface en entier.
        let pulleys: Vec<_> = cells
            .iter()
            .filter(|(cell, symbol)| *symbol == ERASER && level.at(*cell) == PULLEY)
            .flat_map(|(cell, _)| pulley::whole(level, *cell))
            .flat_map(|(first, last)| Area::new(first, last).cells().collect::<Vec<_>>())
            .map(|cell| (cell, ERASER))
            .collect();
        self.paint(level, cells.into_iter().chain(pulleys));
    }

    /// Le bouton est relache.
    fn release(&mut self, level: &mut LevelFile) {
        let Some(stroke) = self.stroke.take() else {
            return;
        };
        let symbol = stroke.symbol;
        let area = Area::new(stroke.start, stroke.last);
        match stroke.mode {
            Mode::Brush if symbol == PULLEY => {
                let ends = pulley::ahead(level, stroke.start, stroke.last);
                match pulley::check(level, &Level::new(level), ends) {
                    Ok(()) => {
                        let areas = ends.map(|(first, last)| Area::new(first, last));
                        let cells = areas.iter().flat_map(|area| area.cells());
                        self.paint(level, cells.map(|cell| (cell, symbol)));
                    }
                    Err(reason) => self.say(reason),
                }
            }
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
            Mode::Select if stroke.moves => self.shift(level, stroke.last - stroke.start),
            Mode::Select => self.selection = Some(area),
        }
        // Il a vraiment change quelque chose.
        let changed = self.before.is_some();
        if changed {
            self.recent.add(symbol);
        }
        self.commit();
        if changed && stroke.mode == Mode::Brush {
            self.offer_other_end(level, symbol);
        }
    }

    /// Un seul bout ne sert a rien : on donne l'autre tout de suite.
    fn offer_other_end(&mut self, level: &LevelFile, symbol: char) {
        let Some(other) = other_end(symbol) else {
            return;
        };
        // La zone sombre place ses portes elle-meme.
        if level.dark.is_some() && !sits_on_pipe(symbol) {
            return;
        }
        let missing = level.count(&[symbol]) > level.count(&[other]);
        if let Some(tab) = tab_of(other).filter(|_| missing) {
            self.take(tab, other);
            self.say(tr(
                "Et maintenant, pose l'autre bout",
                "Now place the other end",
            ));
        } else if level.count(&[symbol]) == level.count(&[other]) {
            self.say(tr("Les deux bouts sont reliés !", "Both ends are linked!"));
        }
    }

    /// Emmene la selection plus loin.
    fn shift(&mut self, level: &mut LevelFile, by: IVec2) {
        let Some(area) = self.selection.filter(|_| by != IVec2::ZERO) else {
            return;
        };
        let moves = clip::shifted(level, area, by);
        if moves.is_empty() {
            self.say(tr("Rien à déplacer ici", "Nothing to move here"));
            return;
        }
        if self.edit(level, |level| level.carry(&moves)) {
            self.noise = Some(Sfx::Place);
            self.selection = Some(Area {
                min: area.min + by,
                max: area.max + by,
            });
        }
    }

    /// Dans un miroir : ce qu'on va coller, sinon la selection.
    fn flip(&mut self, level: &mut LevelFile) {
        if self.aim == Some(Aim::Paste) {
            if let Some(clip) = &mut self.clip {
                clip.flip();
            }
            return;
        }
        let Some(area) = self.selection else {
            self.say(tr(
                "Trace d'abord un cadre avec Sélection",
                "First draw a frame with Select",
            ));
            return;
        };
        let moves = clip::flipped(level, area);
        if self.edit(level, |level| level.carry(&moves)) {
            self.noise = Some(Sfx::Place);
        }
    }

    /// Choisit l'outil qui a dessine cette case, et ouvre son onglet.
    fn sample(&mut self, level: &LevelFile, cell: IVec2) {
        let Some((tab, symbol)) = tool_at(level, cell) else {
            self.say(tr("Rien à prendre ici", "Nothing to pick here"));
            return;
        };
        self.take(tab, symbol);
    }

    fn take(&mut self, tab: usize, symbol: char) {
        self.finish_stroke();
        self.tab = tab;
        self.symbol = Some(symbol);
        self.recent.add(symbol);
        self.aim = None;
        if self.mode == Mode::Select {
            self.mode = Mode::Brush;
            self.selection = None;
        }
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
        self.typing = false;
        let Some(name) = self.name.take() else {
            return;
        };
        let name = name.trim();
        if self.inside {
            let x = level.part(true).start as usize;
            let old = level.hidden.as_ref().map(|hidden| hidden.name());
            if !name.is_empty() && old != Some(name) {
                self.edit(level, |level| {
                    level.hidden = Some(Hidden::new(x, name.into()));
                    Ok(true)
                });
            }
            return;
        }
        if !name.is_empty() && name != level.name() {
            self.edit(level, |level| {
                *level = level.renamed(name.into());
                Ok(true)
            });
        }
    }

    /// Echap : ce qu'il y avait a refermer. Faux s'il n'y avait rien.
    fn step_out(&mut self, level: &mut LevelFile) -> bool {
        if self.panel.take().is_some() {
            return true;
        }
        if std::mem::take(&mut self.typing) {
            return true;
        }
        if self.name.is_some() {
            self.close_sheet(level);
            return true;
        }
        self.search.take().is_some()
            || self.aim.take().is_some()
            || self.selection.take().is_some()
            || self.verdict.take().is_some()
            || !std::mem::take(&mut self.trace).is_empty()
    }

    /// Ce que fera le prochain clic, quand ce n'est pas dessiner.
    fn hint(&self, pad: bool) -> Option<&'static str> {
        if self.search.is_some() && self.aim.is_none() {
            return Some(tr("Je cherche un chemin...", "Looking for a way..."));
        }
        Some(match (self.aim, self.mode) {
            (Some(Aim::Begin), _) => tr(
                "Clique là où commencer le test",
                "Click where the test should start",
            ),
            (Some(Aim::Paste), _) if pad => tr("Choisis où coller", "Choose where to paste"),
            (Some(Aim::Paste), _) => tr(
                "Clic : coller   R : retourner   Clic droit : arrêter",
                "Click: paste   R: flip   Right click: stop",
            ),
            (None, Mode::Select) if self.selection.is_none() => tr(
                "Trace un cadre autour d'un morceau",
                "Draw a frame around something",
            ),
            (None, Mode::Select) if pad => tr(
                "Attrape le morceau pour le déplacer, ou ouvre les outils",
                "Grab the piece to move it, or open the tools",
            ),
            (None, Mode::Select) => tr(
                "Attrape le morceau pour le déplacer   R : retourner",
                "Grab the piece to move it   R: flip",
            ),
            _ => return None,
        })
    }
}

/// La presse qu'on voit dans cette case vide : elle pend plus bas que la sienne.
fn press_over(level: &LevelFile, cell: IVec2) -> Option<IVec2> {
    let above = (1..=2).map(|up| cell + IVec2::Y * up);
    let mut above = above.take_while(|_| level.at(cell) == ERASER);
    above.find(|&place| level.at(place) == 'C')
}

/// L'outil de cette case, et son onglet.
fn tool_at(level: &LevelFile, cell: IVec2) -> Option<(usize, char)> {
    let mut symbol = level.at(cell);
    if symbol == ERASER {
        // Le haut d'une grande image : elle est posee une case plus bas.
        let place = press_over(level, cell).unwrap_or(cell - IVec2::Y);
        symbol = level.at(place);
        if !"S!cF[]{}xyzC".contains(symbol) {
            return None;
        }
    }
    // Le boss et ses grilles.
    if "()Z".contains(symbol) {
        let mut bosses = [SCARAB, QUEEN, JELLY, KURO, CAPTAIN, KRAKEN].into_iter();
        symbol = bosses.find(|&tool| areas::boss(tool) == level.boss())?;
    }
    Some((tab_of(symbol)?, symbol))
}

fn tab_of(symbol: char) -> Option<usize> {
    let has = |tools: &[Tool]| tools.iter().any(|tool| tool.0 == symbol);
    TABS.iter().position(|(_, _, tools)| has(tools))
}

/// Le niveau refuserait-il cet outil ici ?
fn is_refused(level: &LevelFile, symbol: char, cell: IVec2) -> bool {
    level.clone().paint(cell, symbol).is_err()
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

/// Un tuyau tombe jusqu'au sol, ou jusqu'a un autre tuyau. Au-dessus du vide, il
/// reste court.
fn dropped(level: &LevelFile, start: IVec2, cell: IVec2) -> Vec<IVec2> {
    let top: Vec<_> = stamp('T', start, cell).collect();
    let row = |down: i32| top.iter().map(move |&cell| cell - IVec2::Y * down);
    let free = |down: i32| row(down).all(|cell| level.contains(cell) && level.at(cell) == ERASER);
    let long = (1..).take_while(|&down| free(down)).count() as i32;
    let lands = row(long + 1).any(|cell| level.contains(cell));
    let long = if lands { long } else { long.min(1) };
    (0..=long).flat_map(row).collect()
}

/// Un tuyau commence sur celui qu'on vise, ou qui est dessous : jamais a cheval.
fn pipe_start(level: &LevelFile, cell: IVec2) -> IVec2 {
    let mut below = cell;
    while level.contains(below) && level.at(below) == ERASER {
        below.y -= 1;
    }
    let near = |shift: IVec2| level.pipe_left(below + shift);
    let left = near(IVec2::ZERO)
        // Celui d'a droite commence une case plus loin : on se met a cote.
        .or_else(|| near(IVec2::ONE).map(|left| left - 2))
        .filter(|&left| left >= 0);
    // En entier de ce cote, et pas dans le mur du niveau cache.
    let part = level.part(level.is_inside(cell.x));
    let first = part.start + i32::from(part.start > 0);
    let left = left.unwrap_or(cell.x).min(part.end - 2).max(first);
    IVec2::new(left, cell.y)
}

/// Hauteur des barres, dans la taille de reference de l'interface.
const TOP_BAR: f32 = 58.0;
/// Les onglets du niveau et de son niveau cache, juste dessous.
const STRIP: f32 = 40.0;
const BOTTOM_BAR: f32 = 88.0;
/// Largeur des blocs, a gauche.
const SIDE: f32 = 312.0;

/// La fenetre, et la partie ou l'on dessine.
#[derive(Clone, Copy)]
struct Frame {
    size: Vec2,
    top: f32,
    bottom: f32,
    left: f32,
}

impl Frame {
    fn new(size: Vec2, scale: f32) -> Self {
        Self {
            size,
            top: (TOP_BAR + STRIP) * scale,
            bottom: BOTTOM_BAR * scale,
            left: 0.0,
        }
    }

    fn is_canvas(self, cursor: Vec2) -> bool {
        cursor.x >= self.left && (self.top..self.size.y - self.bottom).contains(&cursor.y)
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

    /// Le bas a gauche et le haut a droite de ce qu'on voit entre les barres.
    fn canvas(self, frame: Frame) -> (Vec2, Vec2) {
        let low = Vec2::new(frame.left, frame.size.y - frame.bottom);
        let high = Vec2::new(frame.size.x, frame.top);
        (self.world(frame, low), self.world(frame, high))
    }

    /// Agrandit ou reduit, sans bouger ce qui est sous la souris.
    fn zoom(&mut self, frame: Frame, cursor: Vec2, factor: f32) {
        let before = self.world(frame, cursor);
        self.height = (self.height * factor).clamp(8.0 * TILE, 120.0 * TILE);
        self.center += before - self.world(frame, cursor);
    }

    /// On ne perd pas le niveau de vue.
    fn keep(&mut self, frame: Frame, level: &LevelFile, inside: bool) {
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
        let part = level.part(inside);
        let (left, right) = (part.start as f32 * TILE, part.end as f32 * TILE + margin);
        // Un petit niveau reste cale a gauche.
        let min = left + half.x - margin - frame.left * unit;
        self.center.x = self.center.x.clamp(min, (right - half.x).max(min));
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
            .init_resource::<Hand>()
            .add_message::<Order>()
            .add_systems(OnEnter(AppState::Editor), enter)
            .add_systems(
                Update,
                (
                    (hand::drive, shortcuts, hold_size).chain(),
                    apply_orders,
                    hear_verdict,
                    map::touch,
                    move_view,
                    draw,
                    make_noise,
                    map::show,
                    refresh,
                    (
                        hazard::settle_hazards,
                        hazard::settle_platforms,
                        pulley::pulley_movement,
                        boxes::show_boxes,
                        veil::thin_veils,
                        plant::settle_plants,
                        ghost::settle_ghosts,
                        mine::settle_mines,
                        gun_movement,
                        cloud_movement,
                        whale_movement,
                    ),
                    (show_grid, show_whole, draw_curtain),
                    (
                        (
                            show_sheet,
                            panels::show_panel,
                            panels::show_side,
                            panels::fill_parts,
                        ),
                        panels::fill_palette,
                        (fill_shortlist, wheel::show),
                        find_hint,
                        show_tip,
                        light_buttons,
                        write_toast,
                        write_fields,
                        show_help,
                    ),
                    autosave,
                )
                    .chain()
                    .after(camera_follow)
                    .before(scroll_background)
                    .run_if(in_state(AppState::Editor)),
            )
            .add_systems(OnEnter(AppState::Playing), tell_the_way_back)
            .add_systems(
                Update,
                (stop_test, trace::record).run_if(in_state(AppState::Playing)),
            )
            // Fermer la fenetre ne perd rien.
            .add_systems(Last, save_on_exit.run_if(on_message::<AppExit>));
    }
}

/// Le bouton de cet ordre, eclaire quand il est choisi.
#[derive(Component)]
struct Trigger(Order);

/// Ou il est, quand ce n'est pas a la place habituelle de son ordre.
#[derive(Component, Clone, Copy)]
struct Spot(Zone);

impl Trigger {
    fn zone(&self, spot: Option<&Spot>) -> Zone {
        spot.map_or(self.0.zone(), |spot| spot.0)
    }
}

/// Les outils rapides : ceux qu'il montre, ou les gestes de la selection, et le
/// monde.
#[derive(Component)]
struct Shortlist(Option<(Option<Vec<char>>, Theme)>);

/// Le petit mot pres du bouton montre, et son texte.
#[derive(Component)]
struct Tip;
#[derive(Component)]
struct TipText;

/// La bulle au-dessus du niveau, et son texte.
#[derive(Component)]
struct Toast;
#[derive(Component)]
struct ToastText;

/// Une ligne d'aide, et quand la montrer.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Help {
    /// A la souris : les boutons du bas.
    Mouse,
    /// A la manette : L1 et R1, autour des outils rapides.
    Badge,
    /// La manette dessine sur le niveau.
    Pad,
    /// Elle va tracer un cadre, ou elle en a trace un.
    Frame,
    Piece,
    /// Elle choisit ou coller.
    Aim,
    /// Elle est dans les blocs, ou dans la roue des outils.
    Side,
    Wheel,
    /// Dans un panneau.
    Panel,
    /// Dans les reglages.
    Sheet,
    /// Au clavier a l'ecran.
    Keys,
}

/// Un texte tenu a jour.
#[derive(Component, Clone, Copy)]
enum Field {
    Title,
    /// Est-il enregistre ?
    Saved,
    /// Comment on dessine, a la manette.
    Tool,
    /// Le nom en train d'etre ecrit.
    Name,
    Length,
    Height,
}

/// Les reglages du niveau : avec le clavier a l'ecran, avec ceux qui servent peu.
#[derive(Component)]
struct Sheet(bool, bool);

/// L'outil au bout de la souris.
#[derive(Component)]
struct Ghost;
/// Ce qui cache l'autre cote : le niveau cache, ou le niveau.
#[derive(Component)]
struct Curtain;
/// Un morceau de ce qu'on va poser, quand il est grand.
#[derive(Component)]
struct WholePart;

const BAR: Color = Color::srgb(0.14, 0.10, 0.20);
/// Le creux ou sont poses les outils.
const WELL: Color = Color::srgb(0.09, 0.06, 0.13);
const EDGE: Color = Color::srgb(0.92, 0.49, 0.14);
const PLAIN: Color = Color::srgb(0.27, 0.21, 0.38);
const CHOSEN: Color = Color::srgb(0.92, 0.49, 0.14);
const GO: Color = Color::srgb(0.16, 0.56, 0.28);
const FOCUS: Color = Color::srgb(0.45, 0.95, 1.0);
const YELLOW: Color = Color::srgb(1.0, 0.80, 0.16);
const ICON: f32 = 48.0;
/// Un bouton du bas : son icone, et son nom dessous.
const DOCK: Vec2 = Vec2::new(80.0, 68.0);
const SLOT: f32 = 56.0;

/// Une couleur par onglet, dans l'ordre de `TABS`.
const TAB_COLORS: [Color; TABS.len()] = [
    Color::srgb(0.30, 0.60, 0.24),
    Color::srgb(0.12, 0.56, 0.42),
    Color::srgb(0.20, 0.50, 0.74),
    Color::srgb(0.78, 0.26, 0.26),
    Color::srgb(0.36, 0.62, 0.36),
    Color::srgb(0.16, 0.42, 0.80),
    Color::srgb(0.44, 0.47, 0.60),
    Color::srgb(0.80, 0.58, 0.10),
    Color::srgb(0.82, 0.36, 0.56),
    Color::srgb(0.70, 0.44, 0.10),
    Color::srgb(0.52, 0.32, 0.80),
    Color::srgb(0.60, 0.20, 0.44),
    Color::srgb(0.86, 0.44, 0.14),
];
/// Leurs icones, dans editor_icons.png.
const TAB_ICONS: [usize; TABS.len()] = [
    16, PIPE, 17, 18, MASK, 81, 19, COIN, 21, 20, 23, SKULL, FLAG,
];

/// Un bouton en relief : clair en haut, sombre en bas.
fn relief(color: Color) -> BorderColor {
    let (light, dark) = (
        color.mix(&Color::WHITE, 0.28),
        color.mix(&Color::BLACK, 0.42),
    );
    let alpha = color.alpha();
    BorderColor {
        top: light.with_alpha(alpha),
        left: light.with_alpha(alpha),
        bottom: dark.with_alpha(alpha),
        right: dark.with_alpha(alpha),
    }
}

fn enter(
    mut commands: Commands,
    mut levels: ResMut<Levels>,
    mut game: ResMut<Game>,
    mut desk: ResMut<Desk>,
    (mut hinted, mut hand): (ResMut<Hinted>, ResMut<Hand>),
    mut workshop: ResMut<Workshop>,
    art: Res<UiArt>,
) {
    *game = Game::at_level(CUSTOM, 0);
    desk.stale = true;
    desk.finish_stroke();
    desk.panel = None;
    levels.custom_start = None;
    hinted.0 = None;
    hand.rest();
    if let Some(news) = workshop.news.take() {
        desk.say(news);
    } else if !desk.trace.is_empty() {
        desk.say(tr(
            "Voici ton trajet, jusqu'au prochain essai",
            "Here is your path, until the next test",
        ));
    } else if levels.custom.as_ref().is_some_and(LevelFile::is_blank) {
        desk.say(if hand.active {
            tr(
                "Choisis un bloc à gauche, et dessine ton niveau !",
                "Choose a block on the left, and draw your level!",
            )
        } else {
            tr(
                "Choisis un bloc à gauche. Clic gauche : poser. Clic droit : effacer.",
                "Choose a block on the left. Left click: place. Right click: erase.",
            )
        });
        if let Some((_, left)) = &mut desk.message {
            *left = 2.0 * MESSAGE_TIME;
        }
    }
    let bar = |top: bool| {
        let line = UiRect {
            top: Val::Px(if top { 0.0 } else { 3.0 }),
            bottom: Val::Px(if top { 3.0 } else { 0.0 }),
            ..default()
        };
        (
            DespawnOnExit(AppState::Editor),
            GlobalZIndex(1),
            BackgroundColor(BAR),
            BorderColor::all(EDGE),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Px(if top { TOP_BAR } else { BOTTOM_BAR }),
                top: if top { Val::Px(0.0) } else { Val::Auto },
                bottom: if top { Val::Auto } else { Val::Px(0.0) },
                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                border: line,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(if top { 6.0 } else { 4.0 }),
                ..default()
            },
        )
    };
    let gap = || Node {
        width: Val::Px(12.0),
        flex_shrink: 0.0,
        ..default()
    };
    commands.spawn(bar(true)).with_children(|bar| {
        icon_button(bar, &art, "", Order::Leave);
        bar.spawn(Node {
            flex_grow: 1.0,
            flex_direction: FlexDirection::Column,
            margin: UiRect::horizontal(Val::Px(8.0)),
            overflow: Overflow::clip_x(),
            ..default()
        })
        .with_children(|both| {
            let line = bevy::text::LineHeight::Px;
            both.spawn((
                Field::Title,
                label("", MEDIUM, YELLOW),
                line(23.0),
                TextLayout::no_wrap(),
            ));
            both.spawn((Field::Saved, label("", SMALL, FAINT), line(15.0)));
        });
        icon_button(bar, &art, "", Order::Undo);
        icon_button(bar, &art, "", Order::Redo);
        bar.spawn(gap());
        icon_button(bar, &art, tr("Réglages", "Settings"), Order::Sheet);
        icon_button(bar, &art, "", Order::More);
        bar.spawn(gap());
        icon_button(bar, &art, tr("Tester", "Test"), Order::Test);
    });
    map::spawn(&mut commands);
    panels::spawn_side(&mut commands, &art);
    panels::spawn_parts(&mut commands);
    commands.spawn(bar(false)).with_children(|bar| {
        let badge = |bar: &mut ChildSpawnerCommands, button: GamepadButton| {
            bar.spawn((Help::Badge, help_line(), Visibility::Hidden))
                .with_child(pad_icon(&art, icon_index(button)));
        };
        // Des boutons pour la souris ; pour la manette, le rappel des siens.
        let row = || Node {
            column_gap: Val::Px(4.0),
            ..help_line()
        };
        bar.spawn((Help::Mouse, row())).with_children(|bar| {
            dock_button(bar, &art, tr("Blocs", "Blocks"), Order::Box);
            bar.spawn(gap());
        });
        badge(bar, GamepadButton::LeftTrigger);
        bar.spawn((
            Shortlist(None),
            Node {
                column_gap: Val::Px(4.0),
                ..default()
            },
        ));
        badge(bar, GamepadButton::RightTrigger);
        bar.spawn((Help::Mouse, row())).with_children(|bar| {
            bar.spawn(gap());
            for (mode, french, english) in MODES {
                dock_button(bar, &art, tr(french, english), Order::Mode(mode));
            }
            dock_button(bar, &art, tr("Gomme", "Eraser"), Order::Pick(ERASER));
        });
        fill_legends(bar, &art);
    });
    commands
        .spawn((
            DespawnOnExit(AppState::Editor),
            Tip,
            GlobalZIndex(3),
            Pickable::IGNORE,
            pad_bar(&art),
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                ..default()
            },
            Visibility::Hidden,
        ))
        .with_child((
            TipText,
            label("", SMALL, Color::WHITE),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ));
    // La bulle des messages, au-dessus du niveau.
    commands
        .spawn((
            DespawnOnExit(AppState::Editor),
            GlobalZIndex(3),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(TOP_BAR + STRIP + 14.0),
                bottom: Val::Px(8.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|line| {
            line.spawn((
                Toast,
                framed(art.panel.clone()).with_visual_box(VisualBox::PaddingBox),
                Pickable::IGNORE,
                Node {
                    display: Display::None,
                    align_self: AlignSelf::Start,
                    padding: UiRect::axes(Val::Px(24.0), Val::Px(12.0)),
                    ..default()
                },
            ))
            .with_child((
                ToastText,
                label("", MEDIUM, Color::WHITE),
                Pickable::IGNORE,
            ));
        });
    // Il vit avec l'ecran, pas avec le niveau qu'on redessine sans cesse.
    commands.spawn((
        DespawnOnExit(AppState::Editor),
        Ghost,
        Sprite::default(),
        Transform::from_xyz(0.0, 0.0, 6.0),
        Visibility::Hidden,
    ));
    commands.spawn((
        DespawnOnExit(AppState::Editor),
        Curtain,
        Sprite::from_color(WELL, Vec2::new(WIDE, WIDE)),
        Transform::from_xyz(0.0, 0.0, 5.5),
        Visibility::Hidden,
    ));
}

/// De quoi cacher tout l'ecran, meme de tres loin.
const WIDE: f32 = 800.0 * TILE;

/// Cache l'autre cote : le jeu non plus ne le montre pas.
fn draw_curtain(
    desk: Res<Desk>,
    levels: Res<Levels>,
    curtain: Single<(&mut Transform, &mut Visibility), With<Curtain>>,
) {
    let (mut transform, mut visibility) = curtain.into_inner();
    let hidden = levels
        .custom
        .as_ref()
        .filter(|level| level.hidden.is_some());
    visibility.set_if_neq(if hidden.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if let Some(level) = hidden {
        let seam = level.part(true).start as f32 * TILE;
        let side = if desk.inside { -0.5 } else { 0.5 };
        transform.translation.x = seam + side * WIDE;
    }
}

const FAINT: Color = Color::srgb(0.78, 0.73, 0.88);

fn help_line() -> Node {
    Node {
        display: Display::None,
        align_items: AlignItems::Center,
        column_gap: Val::Px(12.0),
        ..default()
    }
}

/// La place d'un bouton et de son role, dans le rappel du bas : quatre par ligne.
const LEGEND: Vec2 = Vec2::new(156.0, 32.0);

/// En bas, a la manette : ce que fait chaque bouton, la ou l'on est.
fn fill_legends(bar: &mut ChildSpawnerCommands, art: &UiArt) {
    use GamepadButton::{
        East, LeftThumb, LeftTrigger, LeftTrigger2, North, RightTrigger, RightTrigger2, Select,
        South, Start, West,
    };
    // Sans texte : celui de `Field::Tool`.
    let tools = (RightTrigger2, "");
    let blocks = (North, tr("Blocs", "Blocks"));
    let undo = (LeftTrigger2, tr("Annuler", "Undo"));
    let test = (Select, tr("Tester", "Test"));
    let menu = (Start, tr("Menu", "Menu"));
    let choose = tr("Choisir", "Select");
    let one = |entries: &[(GamepadButton, &'static str)]| -> Vec<(Vec<Icon>, &'static str)> {
        let entries = entries.iter();
        entries
            .map(|&(b, text)| (vec![Icon::pad(b)], text))
            .collect()
    };
    let stick = |text| (vec![Icon::Pad(Some(STICK))], text);
    let mut side = vec![
        stick(choose),
        (
            [LeftTrigger, RightTrigger].map(Icon::pad).into(),
            tr("Famille", "Family"),
        ),
    ];
    side.extend(one(&[
        (South, tr("Prendre", "Take")),
        (North, tr("Ranger", "Hide")),
        (East, tr("Retour", "Back")),
    ]));
    let mut wheel = vec![stick(tr("Viser", "Aim"))];
    wheel.extend(one(&[
        (RightTrigger2, tr("Relâcher", "Release")),
        (East, tr("Fermer", "Close")),
    ]));
    let legends = [
        (
            Help::Pad,
            one(&[
                (South, tr("Poser", "Place")),
                (West, tr("Effacer", "Erase")),
                blocks,
                tools,
                undo,
                (LeftThumb, tr("Pipette", "Pick block")),
                test,
                menu,
            ]),
        ),
        (
            Help::Frame,
            one(&[
                (South, tr("Tracer", "Draw")),
                blocks,
                tools,
                undo,
                test,
                menu,
            ]),
        ),
        (
            Help::Piece,
            one(&[
                (South, tr("Déplacer", "Move")),
                (West, tr("Oublier", "Forget")),
                blocks,
                (RightTrigger2, tr("Copier, vider", "Copy, clear")),
                undo,
                test,
                menu,
            ]),
        ),
        (
            Help::Aim,
            one(&[
                (South, tr("Coller ici", "Paste here")),
                (East, tr("Arrêter", "Stop")),
                (RightTrigger2, tr("Retourner", "Flip")),
                undo,
            ]),
        ),
        (Help::Side, side),
        (Help::Wheel, wheel),
        (
            Help::Panel,
            one(&[(South, choose), (East, tr("Fermer", "Close"))]),
        ),
    ];
    for (help, entries) in legends {
        let grid = Node {
            width: Val::Px(4.0 * LEGEND.x),
            flex_shrink: 0.0,
            flex_wrap: FlexWrap::Wrap,
            row_gap: Val::Px(4.0),
            column_gap: Val::Px(0.0),
            ..help_line()
        };
        bar.spawn((help, grid)).with_children(|grid| {
            for (icons, text) in entries {
                grid.spawn(Node {
                    width: Val::Px(LEGEND.x),
                    height: Val::Px(LEGEND.y),
                    ..default()
                })
                .with_children(|place| {
                    let words = (label(text, SMALL, Color::WHITE), TextLayout::no_wrap());
                    if text.is_empty() {
                        spawn_entry(place, art, icons, (words, Field::Tool));
                    } else {
                        spawn_entry(place, art, icons, words);
                    }
                });
            }
        });
    }
}

/// Des boutons de manette, et ce qu'ils font.
fn pad_help(
    row: &mut ChildSpawnerCommands,
    art: &UiArt,
    help: Help,
    entries: &[(&[GamepadButton], &str)],
) {
    row.spawn((help, help_line())).with_children(|line| {
        for (icons, text) in entries {
            line.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(3.0),
                ..default()
            })
            .with_children(|entry| {
                for &button in *icons {
                    entry.spawn(pad_icon(art, icon_index(button)));
                }
                entry.spawn(label(text, SMALL, FAINT));
            });
        }
    });
}

/// L'aide a montrer, la ou l'on est.
fn help(hand: &Hand, desk: &Desk) -> Help {
    match desk.mode {
        _ if !hand.active => Help::Mouse,
        _ if desk.typing => Help::Keys,
        _ if desk.name.is_some() => Help::Sheet,
        _ if desk.panel.is_some() => Help::Panel,
        _ if hand.wheel.is_some() => Help::Wheel,
        _ if hand.focus.is_some() => Help::Side,
        _ if desk.aim.is_some() => Help::Aim,
        Mode::Select if desk.selection.is_some() => Help::Piece,
        Mode::Select => Help::Frame,
        _ => Help::Pad,
    }
}

fn show_help(
    hand: Res<Hand>,
    desk: Res<Desk>,
    mut lines: Query<(&Help, &mut Node, Option<&mut Visibility>), Without<PadIcon>>,
    mut list: Single<&mut Node, (With<Shortlist>, Without<Help>)>,
) {
    let wanted = help(&hand, &desk);
    // Avec la selection, la roue remplace ses boutons.
    let quick = !hand.active || desk.mode != Mode::Select;
    let display = if quick { Display::Flex } else { Display::None };
    if list.display != display {
        list.display = display;
    }
    for (help, mut node, visibility) in &mut lines {
        let badge = *help == Help::Badge;
        // Ils gardent leur place, pour que rien ne saute.
        if let Some(mut visibility) = visibility.filter(|_| badge) {
            visibility.set_if_neq(if wanted == Help::Pad {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
        let display = if *help == wanted || badge && hand.active && quick {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
}

/// Le bouton dont on montre le nom. En changer fait un petit bruit, si c'est la
/// souris ou la croix qui a bouge.
fn find_hint(
    hand: Res<Hand>,
    pad: Res<Pad>,
    motion: Res<AccumulatedMouseMotion>,
    buttons: Query<(&Trigger, &Hovered)>,
    mut hinted: ResMut<Hinted>,
    mut sfx: MessageWriter<Sfx>,
) {
    let hovered = buttons.iter().find(|(_, hovered)| hovered.0);
    let hovered = hovered.map(|(trigger, _)| trigger.0);
    let wanted = if hand.active { hand.focus } else { hovered };
    if hinted.0 != wanted {
        let moved = if hand.active {
            pad.step != IVec2::ZERO || hand.wheel.is_some()
        } else {
            motion.delta != Vec2::ZERO
        };
        if moved && wanted.is_some() {
            sfx.write(Sfx::Select);
        }
        hinted.0 = wanted;
    }
}

/// Le mot du bouton montre, au-dessus de lui, ou dessous en haut de l'ecran.
#[allow(clippy::type_complexity)]
fn show_tip(
    (desk, hand): (Res<Desk>, Res<Hand>),
    hinted: Res<Hinted>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    buttons: Query<(&Trigger, &ComputedNode, &UiGlobalTransform)>,
    tip: Single<(&mut Node, &ComputedNode, &mut Visibility), With<Tip>>,
    mut text: Single<&mut Text, With<TipText>>,
) {
    let (mut node, size, mut visibility) = tip.into_inner();
    // Dans un panneau, tout est deja ecrit.
    let order = hinted.0;
    let order = order.filter(|_| desk.zone() == Zone::Bars && hand.wheel.is_none());
    // On y est : plus rien a expliquer.
    let order = order.filter(|&order| order != Order::Part(true) || !desk.inside);
    let shown = order.and_then(|order| {
        let button = buttons.iter().find(|button| button.0.0 == order)?;
        Some((order.name()?, button))
    });
    let Some((name, (_, button, place))) = shown else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let unit = button.inverse_scale_factor();
    let screen = window.size() / scale.0;
    let (half, wide) = (button.size() * unit / 2.0, size.size().x * unit);
    let middle = place.translation * unit;
    let beside = matches!(order, Some(Order::Pick(symbol)) if symbol != ERASER);
    let left = (middle.x - wide / 2.0).min(screen.x - wide - 8.0).max(8.0);
    let mut wanted = Node::clone(&node);
    wanted.left = Val::Px(left.round());
    if beside {
        // A cote des blocs, sans en cacher.
        wanted.left = Val::Px(SIDE + 8.0);
        let tall = size.size().y * unit;
        (wanted.top, wanted.bottom) = (Val::Px((middle.y - tall / 2.0).round()), Val::Auto);
    } else if middle.y < screen.y / 2.0 {
        let below = (middle.y + half.y + 6.0).max(TOP_BAR + 6.0);
        (wanted.top, wanted.bottom) = (Val::Px(below.round()), Val::Auto);
    } else {
        let under = screen.y - middle.y + half.y + 12.0;
        (wanted.top, wanted.bottom) = (Val::Auto, Val::Px(under));
    }
    node.set_if_neq(wanted);
    // Sa largeur n'est connue qu'a l'image d'apres.
    let ready = text.0 == name;
    if !ready {
        text.0 = name;
    }
    visibility.set_if_neq(if ready {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

pub const PENCIL: usize = 24;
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
pub const RESTART: usize = 44;
pub const HOUSE: usize = 45;
// La suite est dans settings.rs, difficulty.rs et shop.rs, puis celle-ci.
pub const TALL: usize = 75;
pub const LOCK: usize = 82;
pub const UNLOCK: usize = 83;
/// Les dernieres, apres celle de options.rs.
const FLIP: usize = 77;
const BLOCKS: usize = 78;
const COIN: usize = 73;
const SKULL: usize = 50;
const DOTS: usize = 79;
const FLAG: usize = 22;
const PIPE: usize = 80;
const SAVE: usize = 84;
const PIPETTE: usize = 85;
const MASK: usize = 86;

/// La place de son icone dans editor_icons.png (generate_editor_icons.py).
fn icon(order: Order) -> Option<usize> {
    Some(match order {
        Order::Leave => 0,
        Order::Save => SAVE,
        Order::Sample => PIPETTE,
        Order::Part(true) => PIPE,
        Order::Part(false) => FLAG,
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
        Order::Clear | Order::Unhide => BIN,
        Order::Flip => FLIP,
        Order::Box => BLOCKS,
        Order::More | Order::Extra => DOTS,
        Order::Keys => crate::options::KEYBOARD,
        Order::Pick(ERASER) => 15,
        Order::Tab(tab) => TAB_ICONS[tab],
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
        height: Val::Px(38.0),
        padding: UiRect::horizontal(Val::Px(6.0)),
        column_gap: Val::Px(6.0),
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

/// Un bouton du bas : l'icone, et son nom dessous.
fn dock_button<'a>(
    bar: &'a mut ChildSpawnerCommands,
    art: &UiArt,
    text: &str,
    order: Order,
) -> EntityCommands<'a> {
    let node = Node {
        width: Val::Px(DOCK.x),
        height: Val::Px(DOCK.y),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(2.0),
        ..default()
    };
    let mut button = bar.spawn(small_button(order, node));
    button
        .with_children(|button| {
            if let Some(index) = icon(order) {
                button.spawn(icon_image(art, index, 36.0));
            }
            button.spawn(label(text, SMALL, Color::WHITE));
        })
        .observe(send(order));
    button
}

/// La place d'un outil : son image s'y met au milieu.
fn icon_box() -> Node {
    Node {
        width: Val::Px(ICON),
        height: Val::Px(ICON),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn small_button(order: Order, node: Node) -> impl Bundle {
    (
        Trigger(order),
        Hovered::default(),
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect {
                bottom: Val::Px(4.0),
                ..UiRect::all(Val::Px(2.0))
            },
            flex_shrink: 0.0,
            ..node
        },
        BackgroundColor(PLAIN),
        relief(PLAIN),
        Outline::new(Val::Px(3.0), Val::Px(0.0), Color::NONE),
    )
}

fn send(order: Order) -> impl Fn(On<PointerClick>, MessageWriter<Order>) {
    move |_, mut orders| {
        orders.write(order);
    }
}

fn pair_number(symbol: char) -> Option<&'static str> {
    match symbol {
        'A' | 'a' | '[' | ']' | '1' => Some("1"),
        'D' | 'd' | '{' | '}' | '2' => Some("2"),
        _ => None,
    }
}

/// Les images de tool_icons.png, dans l'ordre (generate_tool_icons.py).
const TOOL_ICONS: [char; crate::ui::TOOL_ICONS as usize] = [
    'm',
    'w',
    '1',
    '2',
    '~',
    '%',
    ';',
    PULLEY,
    '<',
    '>',
    'Q',
    'q',
    'l',
    'Y',
    'f',
    'F',
    '"',
    '\\',
    'A',
    'a',
    TOWER,
    RAZE,
    WAYS.0,
    WAYS.1,
    current::LEFT,
    current::RIGHT,
    current::UP,
    current::DOWN,
];

/// L'image d'un outil dans son bouton.
fn add_icon(
    button: &mut ChildSpawnerCommands,
    (art, boss_art, ui): (&Art, &BossArt, &UiArt),
    theme: Theme,
    symbol: char,
) {
    if let Some(index) = icon(Order::Pick(symbol)) {
        button.spawn(icon_image(ui, index, 36.0));
        return;
    }
    // Une image faite expres.
    let drawn = match symbol {
        'D' => 'A',
        'd' => 'a',
        symbol => symbol,
    };
    if let Some(index) = TOOL_ICONS.iter().position(|&tool| tool == drawn) {
        let atlas = TextureAtlas {
            layout: ui.tool_layout.clone(),
            index,
        };
        button.spawn((
            ImageNode::from_atlas_image(ui.tool_icons.clone(), atlas),
            Node {
                width: Val::Px(ICON),
                height: Val::Px(ICON),
                ..default()
            },
        ));
        add_number(button, symbol);
        return;
    }
    // Un morceau d'image, a cette place dans la case.
    let piece = |sprite: Sprite, corner: Vec2, size: f32| {
        (
            ImageNode {
                image: sprite.image,
                texture_atlas: sprite.texture_atlas,
                ..default()
            },
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(corner.x),
                top: Val::Px(corner.y),
                width: Val::Px(size),
                height: Val::Px(size),
                ..default()
            },
        )
    };
    // Le tuyau entier, avec ses quatre morceaux.
    if symbol == 'T' {
        let half = ICON / 2.0;
        for part in 0..4 {
            let corner = Vec2::new((part % 2) as f32, (part / 2) as f32) * half;
            button.spawn(piece(
                art.pipes.sprite(4 * theme.row() + part),
                corner,
                half,
            ));
        }
        return;
    }
    // Un bloc surprise : ce qu'il cache en sort.
    let inside = content(symbol);
    if inside.is_some() {
        let block = symbol_sprite(art, theme, symbol);
        button.spawn(piece(block, Vec2::new(9.0, ICON - 26.0), 30.0));
    }
    let mut sprite = symbol_sprite(art, theme, inside.unwrap_or(symbol));
    let mut rect = None;
    if let Some(kind) = areas::boss(symbol) {
        sprite = boss_art.portrait(kind);
    }
    match inside.unwrap_or(symbol) {
        // L'oeuf seul : son image a de la place autour.
        EGG => {
            sprite.custom_size = Some(Vec2::splat(TILE));
            rect = Some(Rect::new(12.0, 10.0, 36.0, 34.0));
        }
        // Le bas de l'image : le haut est vide.
        'S' => {
            sprite.custom_size = None;
            rect = Some(Rect::new(0.0, 16.0, 16.0, 32.0));
        }
        _ => {}
    }
    let size = sprite.custom_size.unwrap_or(Vec2::splat(TILE));
    let mut size = size * ((ICON - 4.0) / size.max_element()).min(1.35);
    // Leur image a de la place autour.
    if matches!(symbol, '`' | 'P' | BOMBER | BEAVER) {
        size *= 1.5;
    }
    let mut margin = UiRect::ZERO;
    if inside.is_some() {
        size *= 30.0 / size.max_element();
        margin.bottom = Val::Px(ICON - 28.0);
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
            flex_shrink: 0.0,
            margin,
            ..default()
        },
    ));
    add_number(button, symbol);
}

/// Le numero d'un portail, d'une porte ou d'une plateforme clignotante.
fn add_number(button: &mut ChildSpawnerCommands, symbol: char) {
    let Some(number) = pair_number(symbol) else {
        return;
    };
    button
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(-6.0),
                top: Val::Px(-4.0),
                width: Val::Px(18.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(BAR),
        ))
        .with_child(label(number, SMALL, YELLOW));
}

/// Refait la rangee des derniers outils quand elle change.
fn fill_shortlist(
    mut commands: Commands,
    art: Res<Art>,
    boss_art: Res<BossArt>,
    ui: Res<UiArt>,
    levels: Res<Levels>,
    desk: Res<Desk>,
    list: Single<(Entity, &mut Shortlist)>,
) {
    let (entity, mut list) = list.into_inner();
    let Some(level) = &levels.custom else {
        return;
    };
    // Avec la selection : ce qu'on peut en faire.
    let selecting = desk.mode == Mode::Select;
    let symbols = (!selecting).then(|| desk.recent.shown(level));
    if list.0 == Some((symbols.clone(), level.theme)) {
        return;
    }
    list.0 = Some((symbols.clone(), level.theme));
    let mut row = commands.entity(entity);
    row.despawn_children().with_children(|row| {
        let Some(symbols) = symbols else {
            for (name, order) in [
                (tr("Copier", "Copy"), Order::Copy),
                (tr("Couper", "Cut"), Order::Cut),
                (tr("Coller", "Paste"), Order::Paste),
                (tr("Retourner", "Flip"), Order::Flip),
                (tr("Vider", "Clear"), Order::Clear),
            ] {
                dock_button(row, &ui, name, order);
            }
            return;
        };
        for symbol in symbols {
            let order = Order::Recall(symbol);
            let node = Node {
                width: Val::Px(SLOT),
                height: Val::Px(DOCK.y),
                ..default()
            };
            row.spawn(small_button(order, node))
                .with_children(|button| {
                    button
                        .spawn((icon_box(), Pickable::IGNORE))
                        .with_children(|place| {
                            add_icon(place, (&art, &boss_art, &ui), level.theme, symbol);
                        });
                })
                .observe(send(order));
        }
    });
}

#[allow(clippy::type_complexity)]
fn light_buttons(
    desk: Res<Desk>,
    levels: Res<Levels>,
    hand: Res<Hand>,
    mut buttons: Query<(
        (&Trigger, Option<&Spot>),
        &Hovered,
        &mut BackgroundColor,
        &mut BorderColor,
        &mut Outline,
        Option<&Children>,
    )>,
    mut icons: Query<&mut ImageNode>,
) {
    let level = levels.custom.as_ref();
    let theme = level.map(|level| level.theme);
    let scroll = level.and_then(|level| level.scroll);
    let dark = level.and_then(LevelFile::dark_length);
    for ((trigger, spot), hovered, mut color, mut border, mut outline, children) in &mut buttons {
        let order = &trigger.0;
        let chosen = match order {
            Order::Tab(tab) => *tab == desk.tab,
            Order::Box => !desk.folded,
            Order::More => matches!(desk.panel, Some(Panel::More | Panel::Keys)),
            Order::Pick(symbol) => *symbol == desk.symbol(),
            Order::Recall(symbol) => *symbol == desk.symbol() && desk.mode != Mode::Select,
            Order::Mode(mode) => *mode == desk.mode,
            Order::Paste => desk.aim == Some(Aim::Paste),
            Order::Begin => desk.aim == Some(Aim::Begin),
            Order::Sheet => desk.name.is_some(),
            Order::Part(inside) => *inside == desk.inside,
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
            Order::Flip => desk.selection.is_none() && desk.aim != Some(Aim::Paste),
            Order::Pick(symbol) => level.is_some_and(|level| is_stranger(*symbol, level)),
            _ => false,
        };
        let mut wanted = match (order, chosen, empty) {
            (Order::Tab(tab), true, _) => TAB_COLORS[*tab],
            (_, true, _) => CHOSEN,
            (_, _, true) => PLAIN.with_alpha(0.35),
            (Order::Test | Order::Close | Order::Written, ..) => GO,
            _ => PLAIN,
        };
        // Le meme bouton peut etre aussi dans une barre.
        let focused = hand.focus == Some(*order) && hand.place == trigger.zone(spot);
        if focused || hovered.0 && !hand.active && !empty {
            wanted = wanted.mix(&Color::WHITE, 0.16);
        }
        color.set_if_neq(BackgroundColor(wanted));
        border.set_if_neq(relief(wanted));
        let ring = if focused { FOCUS } else { Color::NONE };
        if outline.color != ring {
            outline.color = ring;
        }
        // Les boss aussi s'eteignent.
        let is_boss = matches!(order, Order::Pick(symbol) if areas::boss(*symbol).is_some());
        if icon(*order).is_none() && !is_boss {
            continue;
        }
        let shade = Color::WHITE.with_alpha(if empty { 0.35 } else { 1.0 });
        for &child in children.into_iter().flatten() {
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
    let boss = !desk.inside && levels.custom.as_ref().is_some_and(LevelFile::has_boss);
    if boss && matches!(verdict, Some(Verdict::Done(..))) {
        text += tr(" (sans le boss)", " (boss not included)");
    }
    desk.message = Some((text, VERDICT_TIME));
    desk.verdict = verdict;
}

fn write_toast(
    time: Res<Time<Real>>,
    mut desk: ResMut<Desk>,
    hand: Res<Hand>,
    mut toast: Single<&mut Node, With<Toast>>,
    text: Single<(&mut Text, &mut TextColor), With<ToastText>>,
) {
    let desk = desk.bypass_change_detection();
    if let Some((_, left)) = &mut desk.message {
        *left -= time.delta_secs();
        if *left <= 0.0 {
            desk.message = None;
        }
    }
    let (mut text, mut color) = text.into_inner();
    let (wanted, shade) = match &desk.message {
        // Elle cacherait le haut de la roue.
        _ if hand.wheel.is_some() => (None, Color::WHITE),
        Some((message, _)) => (Some(message.as_str()), YELLOW),
        // Elle parle du dessin : pas quand un panneau le cache.
        None if desk.zone() != Zone::Bars => (None, Color::WHITE),
        None => (desk.hint(hand.active), Color::WHITE),
    };
    let display = if wanted.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    // Sous les reglages, pour ne pas les cacher.
    let side = if desk.name.is_some() {
        AlignSelf::End
    } else {
        AlignSelf::Start
    };
    let left = if desk.folded || desk.name.is_some() {
        Val::Px(0.0)
    } else {
        Val::Px(SIDE)
    };
    if toast.margin.left != left {
        toast.margin.left = left;
    }
    if toast.display != display || toast.align_self != side {
        toast.display = display;
        toast.align_self = side;
    }
    if let Some(wanted) = wanted
        && text.0 != wanted
    {
        text.0 = wanted.into();
    }
    color.set_if_neq(TextColor(shade));
}

/// Les touches des derniers outils.
const DIGITS: [KeyCode; RECENT] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
];

pub const COMMAND: [KeyCode; 4] = [
    KeyCode::ControlLeft,
    KeyCode::ControlRight,
    KeyCode::SuperLeft,
    KeyCode::SuperRight,
];

/// Les noms tiennent dans la barre du haut.
const NAME_LENGTH: usize = 30;

/// Ecrit cette lettre a la fin du nom, s'il a moins de `most` lettres.
fn add_letter(name: &mut String, letter: char, most: usize) {
    // Les lettres que la police sait dessiner.
    let known = !letter.is_control() && letter < '\u{180}';
    if known && name.chars().count() < most {
        name.push(letter);
    }
}

/// Les touches du clavier a l'ecran sont en majuscules : seules celles qui
/// commencent un mot le restent.
pub fn add_key(name: &mut String, letter: char, most: usize) {
    if name.is_empty() || name.ends_with(' ') {
        add_letter(name, letter, most);
    } else {
        letter
            .to_lowercase()
            .for_each(|c| add_letter(name, c, most));
    }
}

/// Ecrit cette touche a la fin du nom.
pub fn type_name(name: &mut String, event: &KeyboardInput, most: usize) {
    if event.logical_key == Key::Backspace {
        name.pop();
        return;
    }
    for letter in event.text.as_deref().unwrap_or("").chars() {
        add_letter(name, letter, most);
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
                    orders.write(Order::Close);
                    // Une seule fois, meme si deux touches arrivent ensemble.
                    return;
                }
                _ if !command => type_name(name, event, NAME_LENGTH),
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
                    "s" if !event.repeat => orders.write(Order::Save),
                    _ => continue,
                };
                // Sinon elle deplacerait la vue. Et macOS ne dit pas quand on
                // la relache.
                keys.reset(event.key_code);
            }
            Key::Character(letter) if !event.repeat && letter.eq_ignore_ascii_case("r") => {
                orders.write(Order::Flip);
            }
            Key::Delete | Key::Backspace if !event.repeat => {
                orders.write(Order::Clear);
            }
            // Les chiffres, d'apres leur place : en AZERTY, ils demandent Maj.
            _ if !command && DIGITS.contains(&event.key_code) => {
                let slot = DIGITS.iter().position(|key| *key == event.key_code);
                orders.write(Order::Slot(slot.unwrap_or(0)));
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
        // Tout ce qu'on choisit referme le panneau ouvert, sauf une autre famille.
        let open = match order {
            Order::Tab(_) | Order::Escape | Order::Cancel => desk.panel,
            Order::More if desk.panel != Some(Panel::More) => Some(Panel::More),
            Order::Keys => Some(Panel::Keys),
            _ => None,
        };
        desk.panel = open;
        if open.is_some() {
            desk.message = None;
            desk.finish_stroke();
        }
        // La case ou commencer l'essai, ou None pour le depart.
        let start = match order {
            Order::Box => {
                desk.folded = !desk.folded;
                continue;
            }
            Order::More | Order::Keys | Order::Shut => continue,
            Order::Tab(tab) => {
                desk.tab = tab;
                continue;
            }
            Order::Pick(symbol) => {
                if let Some(tab) = tab_of(symbol) {
                    desk.take(tab, symbol);
                    continue;
                }
                desk.symbol = Some(symbol);
                desk.aim = None;
                // Avec la selection, on ne dessine pas.
                if desk.mode == Mode::Select {
                    desk.mode = Mode::Brush;
                    desk.selection = None;
                }
                continue;
            }
            Order::Recall(_) | Order::Slot(_) => {
                let symbol = match order {
                    Order::Recall(symbol) => Some(symbol),
                    Order::Slot(slot) => desk.recent.shown(level).get(slot).copied(),
                    _ => None,
                };
                if let Some((tab, symbol)) = symbol.and_then(|c| Some((tab_of(c)?, c))) {
                    desk.take(tab, symbol);
                }
                continue;
            }
            Order::Sample => {
                if let Some(cell) = desk.hover {
                    desk.sample(level, cell);
                }
                continue;
            }
            Order::Keyboard => {
                desk.typing = desk.name.is_some();
                continue;
            }
            Order::Written => {
                desk.typing = false;
                continue;
            }
            Order::Letter(letter) => {
                if let Some(name) = &mut desk.name {
                    add_key(name, letter, NAME_LENGTH);
                }
                continue;
            }
            Order::Rub => {
                if let Some(name) = &mut desk.name {
                    name.pop();
                }
                continue;
            }
            Order::Close => {
                desk.close_sheet(level);
                continue;
            }
            Order::Cancel => {
                desk.message = None;
                desk.step_out(level);
                continue;
            }
            Order::Mode(mode) => {
                desk.finish_stroke();
                desk.mode = mode;
                desk.aim = None;
                desk.selection = None;
                continue;
            }
            Order::Save => {
                desk.finish_stroke();
                // Meme sans rien de neuf : la derniere fois a pu rater.
                desk.unsaved = Some(0.0);
                desk.save(&levels);
                if desk.failed.is_none() {
                    desk.say(tr("Niveau enregistré !", "Level saved!"));
                }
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
            Order::Flip => {
                desk.flip(level);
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
                        None => desk.search = Some(Search::new(level.clone(), desk.inside)),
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
                    let hidden = level.hidden.as_ref().filter(|_| desk.inside);
                    let name = hidden.map_or(level.name(), |hidden| hidden.name());
                    desk.name = Some(name.into());
                    // Ce qui sert deja doit se voir.
                    desk.extra = level.scroll.is_some() || level.dark.is_some();
                }
                continue;
            }
            Order::Extra => {
                desk.extra = !desk.extra;
                continue;
            }
            // On relache un bouton qui a deja avance tout seul.
            Order::Resize(_) | Order::Rise(_) if desk.repeats > 0 => {
                desk.repeats = 0;
                continue;
            }
            Order::Again(change, up) => {
                let changed = if up {
                    desk.edit(level, |level| level.rise(change))
                } else {
                    let inside = desk.inside;
                    desk.edit(level, |level| level.resize_part(change, inside))
                };
                desk.selection = None;
                desk.repeats += 1;
                // Tout s'annule en une fois.
                if changed && (desk.repeats > 1 || desk.stepped) {
                    desk.undo.pop();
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
                desk.stepped = desk.edit(level, |level| level.rise(change));
                desk.selection = None;
                if let Some(problem) = level.area_problem().filter(|_| level.scroll.is_some()) {
                    desk.say(problem);
                } else if !tall && level.is_tall() {
                    desk.say(tr(
                        "Le ciel est ouvert ! Monte la vue pour y dessiner",
                        "The sky is open! Move the view up to draw there",
                    ));
                }
                continue;
            }
            Order::Resize(change) => {
                let inside = desk.inside;
                desk.stepped = desk.edit(level, |level| level.resize_part(change, inside));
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
            Order::Part(inside) => {
                desk.finish_stroke();
                let new = inside && level.hidden.is_none();
                if new && !desk.edit(level, LevelFile::add_hidden) {
                    continue;
                }
                desk.show_part(inside);
                if new {
                    desk.noise = Some(Sfx::Place);
                    desk.say(match level.hidden_problem() {
                        None => tr(
                            "Créé ! Ses deux tuyaux sont aussi posés dans l'onglet Niveau",
                            "Created! Its two pipes are also placed in the Level tab",
                        ),
                        Some(problem) => problem,
                    });
                }
                continue;
            }
            Order::Unhide => {
                // Le nom ecrit s'en va avec.
                desk.name = None;
                desk.typing = false;
                if desk.edit(level, LevelFile::remove_hidden) {
                    desk.show_part(false);
                    desk.noise = Some(Sfx::Erase);
                    desk.say(tr(
                        "Niveau caché supprimé. Annuler le ramène",
                        "Hidden level deleted. Undo brings it back",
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
            // Dans le niveau cache, on l'essaie depuis son tuyau.
            Order::Test if desk.inside => level.way(WAYS.0, true),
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
        desk.trace = Trace::default();
        let from = AppState::Editor;
        workshop.play(from, &mut commands, &mut game, &settings, &mut next);
        return;
    }
}

/// Tab ou Select : du jeu, on revient a l'editeur.
fn stop_test(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    settings: Res<Settings>,
    game: Res<Game>,
    workshop: Res<Workshop>,
    mut next: ResMut<NextState<AppState>>,
) {
    let asked = keys.just_pressed(KeyCode::Tab) || hand::leaves_test(&pads, &settings);
    if asked && game.level == CUSTOM && workshop.is_testing() {
        next.set(AppState::Editor);
    }
}

/// Pendant un essai : comment revenir.
fn tell_the_way_back(
    mut commands: Commands,
    art: Res<UiArt>,
    game: Res<Game>,
    workshop: Res<Workshop>,
) {
    if game.level != CUSTOM || !workshop.is_testing() {
        return;
    }
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            Pickable::IGNORE,
            pad_bar(&art),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(14.0),
                bottom: Val::Px(14.0),
                padding: BAR_PADDING,
                column_gap: Val::Px(8.0),
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|line| {
            let text = tr("Retour à l'éditeur", "Back to the editor");
            for (with_pad, icon) in [
                (true, Icon::pad(GamepadButton::Select)),
                (false, Icon::key(KeyCode::Tab)),
            ] {
                let hidden = Node {
                    display: Display::None,
                    ..default()
                };
                line.spawn((ShownWithPad(with_pad), hidden, Pickable::IGNORE))
                    .with_children(|line| {
                        spawn_entry(line, &art, vec![icon], label(text, SMALL, Color::WHITE));
                    });
            }
        });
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
    (mut desk, mut hand): (ResMut<Desk>, ResMut<Hand>),
    camera: Single<(&mut Transform, &mut Projection), With<GameCamera>>,
) {
    let size = window.size();
    let Some(level) = levels.custom.as_ref().filter(|_| size.min_element() > 0.0) else {
        return;
    };
    let frame = desk.frame(size, scale.0);
    let mut view = desk.view.unwrap_or_else(|| View::whole(frame));
    let command = keys.any_pressed(COMMAND);
    let unit = view.height / size.y;

    let busy = desk.name.is_some() || desk.panel.is_some();
    if !command && !busy {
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
    for turn in wheel.read().filter(|_| !busy) {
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
    if hand.active {
        let dt = time.delta_secs().min(0.1);
        // Le stick droit : defiler vers les cotes, zoomer en hauteur. Le
        // curseur accompagne la vue.
        let slide = hand.pan.x * view.height * 1.4 * dt;
        view.center.x += slide;
        if let Some(place) = &mut hand.cursor {
            let part = level.part(desk.inside);
            let (left, right) = (part.start as f32 + 0.5, part.end as f32 - 0.5);
            if (left..=right).contains(&(place.x / TILE)) {
                place.x = (place.x + slide).clamp(left * TILE, right * TILE);
            }
            if hand.pan.y != 0.0 {
                let middle =
                    Vec2::new(size.x + frame.left, frame.top + size.y - frame.bottom) / 2.0;
                view.zoom(frame, middle, (-hand.pan.y * 1.6 * dt).exp());
            }
        }
        let part = level.part(desk.inside);
        let here = |place: &Vec2| part.contains(&((place.x / TILE).floor() as i32));
        if let Some(place) = hand.cursor.filter(here) {
            hand::follow(&mut view, frame, place);
        }
    }
    view.keep(frame, level, desk.inside);
    // On vient de changer d'onglet : le curseur aussi passe de l'autre cote.
    let part = level.part(desk.inside);
    let seen = part.start as f32 * TILE..part.end as f32 * TILE;
    if hand.cursor.is_some_and(|place| !seen.contains(&place.x)) {
        hand.cursor = Some(view.center);
    }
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
    let frame = desk.frame(window.size(), scale);
    let cursor = window.cursor_position()?;
    let place = desk.view?.world(frame, cursor);
    let cell = (place / TILE).floor().as_ivec2();
    frame.is_canvas(cursor).then_some(cell)
}

fn draw(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    hand: Res<Hand>,
    mut desk: ResMut<Desk>,
    mut levels: ResMut<Levels>,
    mut orders: MessageWriter<Order>,
) {
    // La main qui dessine : ou elle est, ce qu'elle vient d'appuyer.
    let (cell, pressed, held) = if hand.active {
        (hand.cell(), hand.pressed, hand.held)
    } else {
        let buttons = [MouseButton::Left, MouseButton::Right];
        (
            pointed(&window, scale.0, &desk),
            buttons.map(|button| mouse.just_pressed(button)),
            mouse.any_pressed(buttons),
        )
    };
    // Les reglages cachent le dessin.
    let cell = cell.filter(|_| desk.name.is_none() && (hand.active || desk.panel.is_none()));
    let Some(level) = &mut levels.custom else {
        return;
    };
    // L'autre cote est cache : on n'y commence rien, et un trait s'arrete au bord.
    let part = level.part(desk.inside);
    let beyond = |cell: &IVec2| cell.x != cell.x.clamp(part.start, part.end - 1);
    let split = level.hidden.is_some();
    let cell = match cell {
        Some(cell) if split && beyond(&cell) => desk
            .stroke
            .is_some()
            .then(|| IVec2::new(cell.x.clamp(part.start, part.end - 1), cell.y)),
        cell => cell,
    };
    desk.bypass_change_detection().hover = cell.filter(|&cell| level.contains(cell));
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    if alt && !hand.active && pressed[0] && cell.is_some() {
        orders.write(Order::Sample);
        return;
    }
    for (pressed, erases) in pressed.into_iter().zip([false, true]) {
        if !pressed {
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
                if desk.edit(level, |level| level.paint(cell, tool)) {
                    desk.recent.add(tool);
                    let razes = tool == RAZE;
                    desk.noise = Some(if razes { Sfx::Erase } else { Sfx::Place });
                }
            }
            None => {
                let symbol = if erases { ERASER } else { desk.symbol() };
                let grabbed = desk.selection.is_some_and(|area| area.contains(cell));
                let brush = desk.mode == Mode::Brush;
                let start = if symbol == 'T' && brush {
                    pipe_start(level, cell)
                } else {
                    cell
                };
                desk.stroke = Some(Stroke {
                    moves: grabbed && desk.mode == Mode::Select,
                    mode: match desk.mode {
                        Mode::Select => Mode::Select,
                        _ if sits_on_pipe(symbol) || symbol == PULLEY => Mode::Brush,
                        mode => mode,
                    },
                    symbol,
                    start,
                    last: cell,
                });
            }
        }
    }
    if desk.stroke.is_none() {
        return;
    }
    if !held {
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
            'x' | 'y' | 'z' | '(' | ')' | 'A' | 'a' | 'D' | 'd' | '[' | ']' | '{' | '}' | TIDE => {
                if is_shown(level, symbol) {
                    continue;
                }
                let sprite = symbol_sprite(&art, level.theme, symbol);
                let place = place(symbol, cell, &sprite);
                (sprite, place)
            }
            _ if symbol == '"' || symbol == '\\' || is_way(symbol) => {
                // Dans le niveau cache, on arrive par l'aller.
                let shown = match symbol {
                    way if is_way(way) && level.is_inside(cell.x) == (way == WAYS.0) => '\\',
                    way if is_way(way) => '"',
                    symbol => symbol,
                };
                let mut sprite = symbol_sprite(&art, level.theme, shown);
                sprite.custom_size = Some(Vec2::splat(1.5 * TILE));
                let place = place(symbol, cell, &sprite);
                (sprite, place)
            }
            _ => {
                let Some(item) = content(symbol) else {
                    continue;
                };
                // Le bonus, en petit sur son bloc.
                let mut sprite = symbol_sprite(&art, level.theme, item);
                // L'oeuf a la couleur de son tanuki.
                if let Some(atlas) = sprite.texture_atlas.as_mut().filter(|_| item == EGG) {
                    atlas.index = tanuki::egg(center(cell));
                }
                sprite.custom_size = sprite.custom_size.map(|size| 0.75 * size);
                (sprite, center(cell))
            }
        };
        let place = Transform::from_translation(place.extend(1.2));
        commands.spawn((LevelEntity, sprite, place));
    }
    // Le nom des deux bouts, ecrit au-dessus.
    for (cell, symbol) in level.cells() {
        let Some((name, alone)) = end_name(level, cell, symbol) else {
            continue;
        };
        let up = match symbol {
            '"' | '\\' => 1.75,
            _ if is_way(symbol) => 1.75,
            '[' | ']' | '{' | '}' => 2.1,
            _ => 1.35,
        };
        let sprite = symbol_sprite(&art, level.theme, symbol);
        let across = place(symbol, cell, &sprite).x;
        let place = Vec2::new(across, center(cell).y + up * TILE);
        let color = if alone {
            Color::srgb(1.0, 0.45, 0.4)
        } else {
            YELLOW
        };
        let text = |color| {
            (
                Text2d::new(name.clone()),
                TextFont {
                    font_size: FontSize::Px(32.0),
                    ..default()
                },
                TextColor(color),
            )
        };
        let shade = Color::srgb_u8(40, 24, 48);
        commands.spawn((
            LevelEntity,
            text(color),
            Transform::from_translation(place.extend(5.0)).with_scale(Vec3::splat(0.7)),
            children![
                (text(shade), Transform::from_xyz(3.0, -3.0, -0.1)),
                (text(shade), Transform::from_xyz(-3.0, 3.0, -0.1)),
                (text(shade), Transform::from_xyz(3.0, 3.0, -0.1)),
                (text(shade), Transform::from_xyz(-3.0, -3.0, -0.1)),
            ],
        ));
    }
}

/// Le nom d'un bout de passage, et s'il lui manque l'autre.
fn end_name(level: &LevelFile, cell: IVec2, symbol: char) -> Option<(String, bool)> {
    let inside = level.is_inside(cell.x);
    if is_way(symbol) {
        let name = match (symbol == WAYS.0, inside) {
            (true, false) => tr("Vers le niveau caché", "To the hidden level"),
            (false, false) => tr("Retour du niveau caché", "Back from the hidden level"),
            (true, true) => tr("Arrivée", "Way in"),
            (false, true) => tr("Sortie", "Way out"),
        };
        return Some((name.into(), level.way(symbol, !inside).is_none()));
    }
    let other = other_end(symbol)?;
    let here = |symbol| {
        let cells = level.cells().filter(move |(_, c)| *c == symbol);
        cells.filter(|(cell, _)| level.is_inside(cell.x) == inside)
    };
    if sits_on_pipe(symbol) {
        let count = here(symbol).count();
        // Le jeu les relie de gauche a droite.
        let key = |cell: IVec2| (cell.x, cell.y);
        let before = here(symbol).filter(|&(c, _)| key(c) < key(cell));
        let rank = before.count();
        let others = here(other).count();
        let name = if symbol == '"' {
            tr("Entrée", "Entrance")
        } else {
            tr("Sortie", "Exit")
        };
        let name = if count.max(others) > 1 {
            format!("{name} {}", rank + 1)
        } else {
            name.into()
        };
        return Some((name, rank >= others));
    }
    let number = pair_number(symbol)?;
    let alone = level.count(&[other]) == 0;
    let name = match symbol {
        // La zone sombre a ses propres portes.
        'A' | 'a' | 'D' | 'd' if level.dark.is_some() => return None,
        'A' | 'D' => tr("Entrée", "Entrance"),
        'a' | 'd' => tr("Sortie", "Exit"),
        _ => tr("Porte", "Door"),
    };
    Some((format!("{name} {number}"), alone))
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
pub fn place(symbol: char, cell: IVec2, sprite: &Sprite) -> Vec2 {
    let size = sprite.custom_size.unwrap_or(Vec2::splat(TILE));
    let shift = match symbol {
        'x' | 'y' | 'z' => Vec2::new(TILE, size.y - TILE),
        '"' | '\\' | '\u{2}' | '\u{3}' => Vec2::new(TILE, 0.0),
        'S' | '!' | '[' | ']' | '{' | '}' | 'E' | 'H' | 'R' | 'N' | 'K' | 'V' | 'P' => {
            Vec2::new(0.0, size.y - TILE)
        }
        'i' | 'C' => Vec2::new(0.0, TILE - size.y),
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
    hand: Res<Hand>,
    ghost: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<Ghost>>,
    mut carried: Local<Option<(IVec2, bool)>>,
) {
    let (Some(level), Some(view)) = (&levels.custom, desk.view) else {
        return;
    };
    let size = window.size();
    let half = Vec2::new(size.x / size.y, 1.0) * view.height / 2.0;
    let part = level.part(desk.inside);
    let low = Vec2::new(part.start as f32, -DEPTH as f32) * TILE;
    // Le ciel d'un niveau haut a aussi sa grille.
    let top = if level.is_tall() {
        level.height()
    } else {
        HEIGHT as i32
    };
    let high = Vec2::new(part.end as f32, top as f32) * TILE;
    // Ce qui est de l'autre cote est cache, et ses traits aussi.
    let shown = |place: Vec2| (low.x..high.x).contains(&place.x);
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
        if !shown(middle) {
            continue;
        }
        let color = Color::srgba(1.0, 1.0, 1.0, 0.75);
        gizmos.line_2d(middle - reach, middle + reach, color);
        for end in [middle - reach, middle + reach] {
            gizmos.circle_2d(end, 4.0, color);
        }
    }

    // Il lui manque l'autre plateforme.
    for platform in &built.platforms {
        if platform.kind == hazard::Kind::Pulley(None) && shown(platform.home) {
            let size = Vec2::new(platform.width, TILE);
            let middle = platform.home - Vec2::Y * TILE / 2.0;
            // Assez epais pour se voir dans tous les mondes.
            for wider in 4..8 {
                gizmos.rect_2d(middle, size + wider as f32, Color::srgb(0.9, 0.1, 0.15));
            }
        }
    }

    // Ou mene chaque portail.
    let both = |ends: &&(Vec2, Vec2)| shown(ends.0) && shown(ends.1);
    for &(entrance, exit) in built.portals.iter().filter(both) {
        gizmos
            .arrow_2d(entrance, exit, Color::srgb(0.6, 1.0, 1.0))
            .with_tip_length(12.0);
    }

    // Une porte ou un tuyau secret marche dans les deux sens.
    for &(one, other) in built.doors.iter().chain(&built.pipes).filter(both) {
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

    let seen = (from.x - TILE).max(low.x)..(to.x + TILE).min(high.x);
    desk.trace.draw(&mut gizmos, seen);

    // Sans souris, il faut bien voir ou l'on est.
    if let Some(cell) = hand.cell() {
        for grow in [10.0, 11.0, 12.0, 13.0] {
            gizmos.rect_2d(center(cell), Vec2::splat(TILE + grow), FOCUS);
        }
    }
    let yellow = Color::srgb(1.0, 0.85, 0.25);
    let red = Color::srgb(1.0, 0.2, 0.2);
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
    let towers = level.towers.iter().filter(|_| !level.is_tall());
    for tower in towers.filter(|tower| part.contains(&(tower.x as i32))) {
        frame(tower.area(), Color::srgba(1.0, 1.0, 1.0, 0.7));
    }
    let (mut sprite, mut transform, mut visibility) = ghost.into_inner();
    visibility.set_if_neq(Visibility::Hidden);
    let Some(cell) = desk.hover else {
        return;
    };
    let stroke = desk.stroke.as_ref();
    // La selection qu'on emmene : la ou elle tomberait.
    let grabbed = stroke.filter(|stroke| stroke.moves).zip(desk.selection);
    if let Some((stroke, area)) = grabbed {
        let by = stroke.last - stroke.start;
        let moves = clip::shifted(level, area, by);
        // On n'essaie qu'une fois par place : le niveau peut etre grand.
        let (_, refused) = carried
            .filter(|tried| tried.0 == by)
            .unwrap_or_else(|| (by, level.clone().carry(&moves).is_err()));
        *carried = Some((by, refused));
        let color = if refused { red } else { yellow };
        for (_, to, _) in moves {
            frame(Area::new(to, to), color.with_alpha(0.45));
        }
        let (min, max) = (area.min + by, area.max + by);
        frame(Area { min, max }, color);
        return;
    }
    *carried = None;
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
        // Rouge : ca ne tient pas ici, ou c'est interdit.
        let color = if is_refused(level, symbol, cell) {
            red
        } else {
            yellow
        };
        let area = level.footprint(symbol, cell);
        frame(area.unwrap_or(Area::new(cell, cell)), color);
        return;
    }
    // Le tuyau entier : c'est `show_whole` qui le montre.
    let drawing = desk.aim.is_none() && desk.mode != Mode::Select;
    if symbol == 'T' && drawing && desk.mode == Mode::Brush {
        let cells = pipe_ahead(level, &desk, cell);
        let ends = cells.first().zip(cells.last());
        if let Some((&first, &last)) = ends {
            frame(Area::new(first, last), yellow);
        }
        return;
    }
    // La poulie entiere, et jusqu'ou elle va.
    if symbol == PULLEY && drawing {
        if stroke.is_none() && level.at(cell) == PULLEY {
            for (first, last) in pulley::whole(level, cell) {
                frame(Area::new(first, last), yellow);
            }
            return;
        }
        let ends = pulley::ahead(level, stroke.map_or(cell, |stroke| stroke.start), cell);
        let fits = pulley::check(level, &built, ends).is_ok();
        if fits {
            for (low, high) in built.rig(ends).reach() {
                frame(Area::new(low, high), yellow.with_alpha(0.6));
            }
        }
        for (first, last) in ends {
            frame(Area::new(first, last), if fits { yellow } else { red });
        }
        return;
    }
    // Une marque ou une plante se colle au tuyau vise.
    let mut cell = cell;
    if sits_on_pipe(symbol) && drawing {
        let Some(place) = level.on_pipe(cell) else {
            frame(Area::new(cell, cell), red);
            return;
        };
        cell = place;
        // Deja prise : on ne dessine pas par-dessus.
        let old = level.at(cell);
        let taken = clashes(symbol, old);
        let color = if taken { red } else { yellow };
        frame(Area::new(cell, cell + IVec2::X), color);
        if taken || old == symbol {
            return;
        }
    }
    // La taille d'un mat : du sol a sa pointe, et la longueur de la corde.
    let tall = drawing && matches!(symbol, ';' | 'F' | 'C');
    if tall && level.at(cell) != symbol {
        let faint = yellow.with_alpha(0.6);
        if symbol == ';' {
            for (low, high) in rope::extent(&built, cell) {
                frame(Area::new(low, high), faint);
            }
        } else if symbol == 'C' {
            // Jusqu'ou elle tape.
            let low = cell - IVec2::Y * (built.press_room(cell) as i32 + 1);
            frame(Area::new(low, cell), faint);
        } else {
            let high = (POLE / TILE) as i32 - 1;
            frame(Area::new(cell, cell + IVec2::Y * high), faint);
        }
    }
    let start = stroke.map_or(cell, |stroke| stroke.start);
    let refused = match desk.aim {
        Some(_) => built.is_solid(cell),
        None => desk.mode == Mode::Brush && is_refused(level, symbol, cell),
    };
    if let Some(stroke) = stroke.filter(|s| matches!(s.mode, Mode::Rectangle | Mode::Select)) {
        frame(Area::new(start, stroke.last), yellow);
    }
    if desk.mode == Mode::Select && desk.aim.is_none() {
        frame(Area::new(cell, cell), yellow);
        return;
    }
    for cell in stamp(symbol, start, cell).filter(|_| !(drawing && sits_on_pipe(symbol))) {
        frame(Area::new(cell, cell), if refused { red } else { yellow });
    }
    // `show_whole` les montre en entier.
    if tall {
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    *sprite = symbol_sprite(&art, level.theme, symbol);
    let alpha = sprite.color.alpha();
    sprite.color.set_alpha(alpha * 0.6);
    transform.translation = place(symbol, cell, &sprite).extend(6.0);
}

/// Le tuyau que poserait le prochain clic, du haut vers le bas.
fn pipe_ahead(level: &LevelFile, desk: &Desk, cell: IVec2) -> Vec<IVec2> {
    let stroke = desk.stroke.as_ref();
    let start = stroke.map_or_else(|| pipe_start(level, cell), |stroke| stroke.start);
    let cell = if stroke.is_some() { cell } else { start };
    dropped(level, start, cell)
}

/// Ce que poserait le prochain clic, quand c'est plus grand que sa case : le
/// tuyau, la corde et son mat, la poulie, le drapeau et son mat.
fn show_whole(
    mut commands: Commands,
    desk: Res<Desk>,
    levels: Res<Levels>,
    built: Res<Level>,
    art: Res<Art>,
    mut parts: Query<(&mut Sprite, &mut Transform, &mut Visibility), With<WholePart>>,
) {
    let Some(level) = &levels.custom else {
        return;
    };
    let erasing = desk.stroke.as_ref().is_some_and(|s| s.symbol == ERASER);
    let drawing = desk.aim.is_none() && desk.mode != Mode::Select && !erasing;
    let symbol = desk.symbol();
    // Ce qui est deja pose ici se voit deja.
    let cell = desk.hover.filter(|_| drawing);
    let pulling = symbol == PULLEY && desk.stroke.is_some();
    let cell = cell.filter(|&cell| symbol == 'T' || pulling || level.at(cell) != symbol);
    let pieces: Vec<(Sprite, Vec3)> = match (symbol, cell) {
        ('T', Some(cell)) if desk.mode == Mode::Brush => {
            let cells = pipe_ahead(level, &desk, cell);
            let top = cells.first().map_or(0, |cell| cell.y);
            let parts = cells.iter().enumerate().map(|(index, &cell)| {
                let part = 2 * usize::from(cell.y != top) + index % 2;
                let sprite = art.pipes.sprite(4 * level.theme.row() + part);
                (sprite, center(cell).extend(0.0))
            });
            parts.collect()
        }
        (';', Some(cell)) => rope::preview(&art, &built, cell),
        ('C', Some(cell)) => {
            let drop = built.press_room(cell) as f32 * TILE;
            hazard::press_preview(&art, level.theme, center(cell), drop).into()
        }
        ('F', Some(cell)) => flag_preview(&art, level.theme, center(cell)).into(),
        _ => Vec::new(),
    };
    let pieces = pieces.into_iter();
    let mut pieces: Vec<_> = pieces
        .map(|(sprite, place)| (sprite, Transform::from_translation(place)))
        .collect();
    if let Some(cell) = cell.filter(|_| symbol == PULLEY) {
        let start = desk.stroke.as_ref().map_or(cell, |stroke| stroke.start);
        let ends = pulley::ahead(level, start, cell);
        pieces = pulley::preview(&art, &built, &built.rig(ends));
        // Rouge : elle ne tient pas ici.
        if pulley::check(level, &built, ends).is_err() {
            for (sprite, _) in &mut pieces {
                sprite.color = Color::srgb(1.0, 0.45, 0.45);
            }
        }
    }
    let mut images = pieces.into_iter().map(|(mut sprite, mut place)| {
        sprite.color.set_alpha(0.7);
        // Devant le niveau, sans changer leur ordre.
        place.translation.z += 6.0;
        (sprite, place)
    });
    for (mut sprite, mut transform, mut visibility) in &mut parts {
        let wanted = match images.next() {
            Some((image, place)) => {
                *sprite = image;
                *transform = place;
                Visibility::Inherited
            }
            None => Visibility::Hidden,
        };
        visibility.set_if_neq(wanted);
    }
    for (sprite, place) in images {
        commands.spawn((DespawnOnExit(AppState::Editor), WholePart, sprite, place));
    }
}

/// Le clavier a l'ecran.
pub const KEYS: [&str; 4] = [
    "ABCDEFGHIJKLM",
    "NOPQRSTUVWXYZ",
    "ÉÈÊÀÂÇÎÔÙ'-!?",
    "0123456789ËÏÜ",
];

/// Un bouton - ou + maintenu : l'attente, puis la repetition.
const HOLD: f32 = 0.4;
const HOLD_EVERY: f32 = 0.09;

/// Garder - ou + appuye continue tout seul.
fn hold_size(
    time: Res<Time<Real>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    hand: Res<Hand>,
    buttons: Query<(&Trigger, &Hovered)>,
    mut desk: ResMut<Desk>,
    mut held: Local<(Option<Order>, f32)>,
    mut orders: MessageWriter<Order>,
) {
    let south = GamepadButton::South;
    let pressed =
        mouse.just_pressed(MouseButton::Left) || pads.iter().any(|pad| pad.just_pressed(south));
    let down = if hand.active {
        pads.iter().any(|pad| pad.pressed(south))
    } else {
        mouse.pressed(MouseButton::Left)
    };
    let aimed = if hand.active {
        hand.focus
    } else {
        let mut hovered = buttons.iter().filter(|(_, hovered)| hovered.0);
        hovered.next().map(|(trigger, _)| trigger.0)
    };
    let aimed = aimed.filter(|order| matches!(order, Order::Resize(_) | Order::Rise(_)));
    let (order, wait) = &mut *held;
    if pressed {
        let desk = desk.bypass_change_detection();
        (desk.repeats, desk.stepped) = (0, false);
        (*order, *wait) = (aimed.filter(|_| desk.name.is_some()), HOLD);
    }
    if !down || *order != aimed {
        *order = None;
    }
    let again = match *order {
        Some(Order::Resize(change)) => Order::Again(change, false),
        Some(Order::Rise(change)) => Order::Again(change, true),
        _ => return,
    };
    *wait -= time.delta_secs();
    if *wait <= 0.0 {
        *wait = HOLD_EVERY;
        orders.write(again);
    }
}

/// L'image d'un monde : celle du premier niveau du jeu qui s'y passe.
fn world_picture(index: usize) -> String {
    let number = if index == 0 { 1 } else { index + 2 };
    format!("previews/{number}.png")
}

/// Ouvre ou ferme les reglages du niveau.
#[allow(clippy::too_many_arguments)]
fn show_sheet(
    mut commands: Commands,
    assets: Res<AssetServer>,
    ui: Res<UiArt>,
    desk: Res<Desk>,
    sheets: Query<(Entity, &Sheet)>,
) {
    let wanted = desk.name.is_some().then_some((desk.typing, desk.extra));
    let mut found = false;
    for (entity, sheet) in &sheets {
        if Some((sheet.0, sheet.1)) == wanted {
            found = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    let Some((typing, extra)) = wanted.filter(|_| !found) else {
        return;
    };
    commands
        .spawn((
            DespawnOnExit(AppState::Editor),
            Sheet(typing, extra),
            GlobalZIndex(2),
            // Le niveau s'assombrit derriere.
            BackgroundColor(Color::srgba(0.05, 0.03, 0.09, 0.6)),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    framed(ui.panel.clone()).with_visual_box(VisualBox::PaddingBox),
                    Node {
                        width: Val::Px(980.0),
                        padding: UiRect::all(Val::Px(26.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                ))
                .with_children(|sheet| {
                    if typing {
                        fill_keyboard(sheet, &ui);
                    } else {
                        fill_sheet(sheet, &assets, &ui, extra, desk.inside);
                    }
                    let (help, back) = if typing {
                        (Help::Keys, tr("Fini", "Done"))
                    } else {
                        (Help::Sheet, tr("Fermer", "Close"))
                    };
                    let mut entries: Vec<(&[GamepadButton], &str)> = vec![
                        (&[GamepadButton::South], tr("Choisir", "Select")),
                        (&[GamepadButton::East], back),
                    ];
                    if typing {
                        let erase = tr("Effacer une lettre", "Erase a letter");
                        entries.push((&[GamepadButton::West], erase));
                    }
                    let center = Node {
                        justify_content: JustifyContent::Center,
                        ..default()
                    };
                    sheet
                        .spawn(center)
                        .with_children(|row| pad_help(row, &ui, help, &entries));
                });
        });
}

fn sheet_row() -> Node {
    Node {
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        column_gap: Val::Px(6.0),
        row_gap: Val::Px(6.0),
        ..default()
    }
}

/// Le nom d'un reglage, dans la colonne de gauche.
fn sheet_name(row: &mut ChildSpawnerCommands, ui: &UiArt, image: usize, text: &str, width: f32) {
    row.spawn(icon_image(ui, image, 24.0));
    row.spawn((
        label(text, MEDIUM, YELLOW),
        Node {
            width: Val::Px(width),
            ..default()
        },
    ));
}

/// Le nom du niveau, en train d'etre ecrit.
fn name_box(row: &mut ChildSpawnerCommands) {
    row.spawn((
        Node {
            height: Val::Px(40.0),
            flex_grow: 1.0,
            padding: UiRect::horizontal(Val::Px(12.0)),
            border: UiRect::all(Val::Px(2.0)),
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(WELL),
        BorderColor::all(PLAIN),
        children![(Field::Name, label("", MEDIUM, Color::WHITE))],
    ));
}

fn fill_keyboard(sheet: &mut ChildSpawnerCommands, ui: &UiArt) {
    sheet.spawn(sheet_row()).with_children(|row| {
        sheet_name(row, ui, PENCIL, tr("Nom", "Name"), 90.0);
        name_box(row);
    });
    let key = |width: f32| Node {
        width: Val::Px(width),
        height: Val::Px(48.0),
        ..default()
    };
    let centered = || Node {
        justify_content: JustifyContent::Center,
        ..sheet_row()
    };
    for keys in KEYS {
        sheet.spawn(centered()).with_children(|row| {
            for letter in keys.chars() {
                let order = Order::Letter(letter);
                row.spawn(small_button(order, key(58.0)))
                    .with_child(label(&letter.to_string(), MEDIUM, Color::WHITE))
                    .observe(send(order));
            }
        });
    }
    sheet.spawn(centered()).with_children(|row| {
        for (text, order) in [
            (tr("Espace", "Space"), Order::Letter(' ')),
            (tr("Effacer", "Erase"), Order::Rub),
            (tr("Fini", "Done"), Order::Written),
        ] {
            row.spawn(small_button(order, key(200.0)))
                .with_child(label(text, MEDIUM, Color::WHITE))
                .observe(send(order));
        }
    });
}

/// Un monde : son paysage, et son nom dessous. Sept par ligne.
const WORLD: Vec2 = Vec2::new(127.0, 92.0);
const PICTURE: Vec2 = Vec2::new(114.0, 60.0);

fn fill_sheet(
    sheet: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    ui: &UiArt,
    extra: bool,
    inside: bool,
) {
    sheet.spawn(sheet_row()).with_children(|row| {
        sheet_name(row, ui, PENCIL, tr("Nom", "Name"), 90.0);
        name_box(row);
        // Au clavier, on ecrit directement.
        let node = Node {
            height: Val::Px(40.0),
            padding: UiRect::horizontal(Val::Px(12.0)),
            ..default()
        };
        row.spawn((small_button(Order::Keyboard, node), Help::Sheet))
            .with_child(label(tr("Écrire", "Write"), MEDIUM, Color::WHITE))
            .observe(send(Order::Keyboard));
    });
    // Le niveau cache est dans le monde de son niveau, et n'a pas de tour.
    if inside {
        sheet.spawn(sheet_row()).with_children(|row| {
            sheet_name(row, ui, RULER, tr("Longueur", "Length"), 118.0);
            size_buttons(row, Field::Length, Order::Resize, 10);
        });
        let foot = Node {
            justify_content: JustifyContent::SpaceBetween,
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        };
        sheet.spawn(foot).with_children(|row| {
            let text = tr("Supprimer le niveau caché", "Delete the hidden level");
            icon_button(row, ui, text, Order::Unhide);
            let image = icon_image(ui, CHECK, 24.0);
            image_button(row, Some(image), tr("Terminé", "Done"), Order::Close);
        });
        return;
    }
    sheet.spawn(sheet_row()).with_children(|row| {
        for (index, (theme, french, english)) in WORLDS.into_iter().enumerate() {
            let node = Node {
                width: Val::Px(WORLD.x),
                height: Val::Px(WORLD.y),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                ..default()
            };
            let order = Order::World(theme);
            row.spawn(small_button(order, node))
                .with_children(|button| {
                    button.spawn((
                        ImageNode::new(assets.load(world_picture(index))),
                        Node {
                            width: Val::Px(PICTURE.x),
                            height: Val::Px(PICTURE.y),
                            ..default()
                        },
                    ));
                    button.spawn(label(tr(french, english), SMALL, Color::WHITE));
                })
                .observe(send(order));
        }
    });
    // La taille, sur une seule ligne.
    let sizes = Node {
        justify_content: JustifyContent::SpaceBetween,
        ..default()
    };
    sheet.spawn(sizes).with_children(|both| {
        both.spawn(sheet_row()).with_children(|row| {
            sheet_name(row, ui, RULER, tr("Longueur", "Length"), 118.0);
            size_buttons(row, Field::Length, Order::Resize, 10);
        });
        both.spawn(sheet_row()).with_children(|row| {
            sheet_name(row, ui, TALL, tr("Hauteur", "Height"), 105.0);
            size_buttons(row, Field::Height, Order::Rise, 5);
        });
    });
    if extra {
        sheet.spawn(sheet_row()).with_children(|row| {
            let name = tr("L'écran avance", "Moving screen");
            sheet_name(row, ui, SCREEN, name, 190.0);
            for (speed, french, english) in SPEEDS {
                icon_button(row, ui, tr(french, english), Order::Scroll(speed));
            }
        });
        sheet.spawn(sheet_row()).with_children(|row| {
            sheet_name(row, ui, MOON, tr("Zone sombre", "Dark area"), 190.0);
            for (length, french, english) in DARKS {
                icon_button(row, ui, tr(french, english), Order::Dark(length));
            }
        });
    }
    let foot = Node {
        justify_content: JustifyContent::SpaceBetween,
        margin: UiRect::top(Val::Px(4.0)),
        ..default()
    };
    sheet.spawn(foot).with_children(|row| {
        let text = if extra {
            tr("Moins de réglages", "Fewer settings")
        } else {
            tr("Plus de réglages", "More settings")
        };
        icon_button(row, ui, text, Order::Extra);
        let image = icon_image(ui, CHECK, 24.0);
        image_button(row, Some(image), tr("Terminé", "Done"), Order::Close);
    });
}

/// La taille du niveau, entre ses boutons - et +.
fn size_buttons(row: &mut ChildSpawnerCommands, field: Field, order: fn(i32) -> Order, step: i32) {
    let node = || Node {
        width: Val::Px(48.0),
        height: Val::Px(42.0),
        ..default()
    };
    let button = |row: &mut ChildSpawnerCommands, text: &str, order: Order| {
        row.spawn(small_button(order, node()))
            .with_child(label(text, BIG, Color::WHITE))
            .observe(send(order));
    };
    button(row, "-", order(-step));
    row.spawn((
        Node {
            width: Val::Px(130.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(field, label("", MEDIUM, Color::WHITE))],
    ));
    button(row, "+", order(step));
}

fn write_fields(desk: Res<Desk>, levels: Res<Levels>, mut fields: Query<(&Field, &mut Text)>) {
    let Some(level) = &levels.custom else {
        return;
    };
    for (field, mut text) in &mut fields {
        let wanted = match field {
            Field::Title => level.name().into(),
            Field::Saved => match (&desk.failed, desk.unsaved) {
                (Some(_), _) => tr("Pas enregistré !", "Not saved!").into(),
                (None, Some(_)) => tr("Enregistrement...", "Saving...").into(),
                (None, None) => tr("Enregistré", "Saved").into(),
            },
            Field::Tool => {
                let mode = MODES.iter().find(|mode| mode.0 == desk.mode);
                mode.map_or(String::new(), |&(_, french, english)| {
                    tr(format!("Outil : {french}"), format!("Tool: {english}"))
                })
            }
            Field::Name => format!("{}_", desk.name.as_deref().unwrap_or("")),
            Field::Length => {
                let part = level.part(desk.inside);
                format!("{} {}", part.end - part.start, tr("cases", "tiles"))
            }
            Field::Height => format!("{} {}", level.height(), tr("cases", "tiles")),
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
}

/// Un long trait ne crepite pas : au plus un bruit tous les `NOISE_GAP`.
fn make_noise(
    time: Res<Time<Real>>,
    mut quiet: Local<f32>,
    mut desk: ResMut<Desk>,
    mut sounds: MessageWriter<Sfx>,
) {
    *quiet -= time.delta_secs();
    let Some(noise) = desk.bypass_change_detection().noise.take() else {
        return;
    };
    if *quiet <= 0.0 || matches!(noise, Sfx::Undo | Sfx::Redo) {
        *quiet = NOISE_GAP;
        sounds.write(noise);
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
            moves: false,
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
        world.init_resource::<Hand>();
        world.init_resource::<ButtonInput<KeyCode>>();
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
        // Ni sur la barre du haut, avec sa mini-carte.
        assert_eq!(press(MouseButton::Left, 2.0 * TOP_BAR - 10.0).len(), 1);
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

    /// On attrape la selection : tout la suit, le depart compris.
    #[test]
    fn a_piece_can_be_moved() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        let at = IVec2::new;
        stroke(&mut desk, &mut level, 'B', at(10, 5), at(12, 5));
        level.paint(at(11, 6), 'P').unwrap();
        let area = Area::new(at(10, 5), at(12, 6));
        desk.mode = Mode::Select;
        desk.selection = Some(area);
        // D'une seule case : elle se recouvre elle-meme.
        desk.shift(&mut level, at(1, 0));
        let row =
            |level: &LevelFile, y| -> String { (9..=15).map(|x| level.at(at(x, y))).collect() };
        assert_eq!(row(&level, 5), "..BBB..");
        assert_eq!(row(&level, 6), "...P...");
        assert_eq!(level.count(&['P', 'B']), 4);
        assert_eq!(desk.selection, Some(Area::new(at(11, 5), at(13, 6))));
        assert_eq!(desk.noise.take(), Some(Sfx::Place));
        // Hors du niveau, ou sur le drapeau : rien ne bouge, rien ne se perd.
        let before: Vec<_> = level.cells().collect();
        desk.shift(&mut level, at(-12, 0));
        assert!(desk.message.take().is_some());
        let (flag, _) = level.cells().find(|(_, c)| *c == 'F').unwrap();
        desk.shift(&mut level, flag - at(12, 5));
        assert!(desk.message.take().is_some());
        assert!(level.cells().eq(before));
        // En une seule fois.
        desk.step_back(&mut level, false);
        assert_eq!(row(&level, 5), ".BBB...");
    }

    #[test]
    fn the_ground_and_portals_can_be_moved() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        let at = IVec2::new;
        level.paint(at(30, 4), 'A').unwrap();
        level.paint(at(31, 4), 'a').unwrap();
        desk.selection = Some(Area::new(at(30, 0), at(31, 4)));
        desk.shift(&mut level, at(1, 1));
        assert_eq!((level.at(at(31, 5)), level.at(at(32, 5))), ('A', 'a'));
        assert_eq!(level.at(at(31, 2)), '#');
        // Le trou laisse derriere va jusqu'au fond.
        assert_eq!(level.at(at(30, 0)), '.');
        assert_eq!(level.at(at(30, -DEPTH)), '.');
        // Le boss, lui, reste ou il est.
        level.paint(at(60, 5), KURO).unwrap();
        desk.selection = Some(Area::new(at(40, 2), at(75, 6)));
        desk.message = None;
        desk.shift(&mut level, at(0, 1));
        assert!(desk.message.is_some() && level.has_boss());
    }

    #[test]
    fn a_piece_can_be_flipped() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        let at = IVec2::new;
        for (x, symbol) in (10..).zip("<Bo.q".chars()) {
            level.paint(at(x, 5), symbol).unwrap();
        }
        let row = |level: &LevelFile| -> String { (10..15).map(|x| level.at(at(x, 5))).collect() };
        desk.selection = Some(Area::new(at(10, 5), at(14, 5)));
        desk.flip(&mut level);
        assert_eq!(row(&level), "Q.oB>");
        desk.flip(&mut level);
        assert_eq!(row(&level), "<Bo.q");
        desk.step_back(&mut level, false);
        assert_eq!(row(&level), "Q.oB>");
        // Avant de coller, c'est la copie qui tourne.
        desk.copy(&level);
        desk.aim = Some(Aim::Paste);
        desk.flip(&mut level);
        assert_eq!(row(&level), "Q.oB>");
        assert_eq!(desk.clip.as_ref().unwrap().cells[0], (at(4, 0), 'q'));
        // Sans selection, on dit quoi faire.
        desk.aim = None;
        desk.selection = None;
        desk.flip(&mut level);
        assert!(desk.message.is_some());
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
            type_name(
                name,
                &press(Key::Character(text.into()), Some(text)),
                NAME_LENGTH,
            );
        }
        assert_eq!(name, "Été ");
        type_name(name, &press(Key::Backspace, Some("\u{8}")), NAME_LENGTH);
        assert_eq!(name, "Été");
        for _ in 0..90 {
            type_name(
                name,
                &press(Key::Character("x".into()), Some("x")),
                NAME_LENGTH,
            );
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

    /// Le clavier a l'ecran n'a que des majuscules.
    #[test]
    fn screen_keys_write_words() {
        let mut name = String::new();
        for letter in "MA ÉTOILE".chars() {
            add_key(&mut name, letter, NAME_LENGTH);
        }
        assert_eq!(name, "Ma Étoile");
        let keys: Vec<char> = KEYS.iter().flat_map(|row| row.chars()).collect();
        for (i, letter) in keys.iter().enumerate() {
            assert!(!keys[..i].contains(letter), "{letter}");
            let mut name = String::new();
            add_key(&mut name, *letter, NAME_LENGTH);
            assert_eq!(name, letter.to_string());
        }
    }

    /// Poser puis effacer avec la manette, sans la souris.
    #[test]
    fn the_pad_draws_at_its_cursor() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut levels = Levels::load();
        levels.custom = Some(LevelFile::blank("Essai".into()));
        world.insert_resource(levels);
        world.insert_resource(UiScale(1.0));
        world.init_resource::<Messages<Order>>();
        world.init_resource::<ButtonInput<MouseButton>>();
        world.init_resource::<ButtonInput<KeyCode>>();
        world.insert_resource(Desk {
            symbol: Some('B'),
            ..default()
        });
        world.spawn((Window::default(), PrimaryWindow));
        let mut hold = |x: i32, pressed: [bool; 2], held: bool| {
            world.insert_resource(Hand {
                active: true,
                cursor: Some(center(IVec2::new(x, 6))),
                pressed,
                held,
                ..default()
            });
            world.run_system_once(draw).unwrap();
            let level = world.resource::<Levels>().custom.as_ref().unwrap();
            level.count(&['B'])
        };
        assert_eq!(hold(10, [true, false], true), 1);
        assert_eq!(hold(14, [false; 2], true), 5);
        assert_eq!(hold(14, [false; 2], false), 5);
        assert_eq!(hold(20, [false; 2], false), 5);
        assert_eq!(hold(12, [false, true], true), 4);
    }

    /// Un outil garde sa place tant qu'il sert ; le plus ancien laisse la
    /// sienne.
    #[test]
    fn the_last_tools_are_kept() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        let at = IVec2::new;
        let shown = |desk: &Desk, level: &LevelFile| -> String {
            desk.recent.shown(level).into_iter().collect()
        };
        // Un debutant a deja de quoi dessiner.
        assert_eq!(shown(&desk, &level), "#B?oET^c");
        for (x, symbol) in (20..).zip("#BoET?c".chars()) {
            stroke(&mut desk, &mut level, symbol, at(x, 6), at(x, 6));
        }
        // Rien ne change, ou la gomme : on n'ajoute rien.
        stroke(&mut desk, &mut level, 'P', at(20, 40), at(20, 40));
        stroke(&mut desk, &mut level, ERASER, at(20, 6), at(20, 6));
        assert_eq!(shown(&desk, &level), "#B?oET^c");
        // Le plus ancien laisse sa place, meme a un bloc seulement choisi.
        desk.take(3, 'X');
        assert_eq!(shown(&desk, &level), "#B?oETXc");
        // Un boss d'un autre monde se cache, et revient.
        desk.recent.add(KRAKEN);
        assert_eq!(shown(&desk, &level), "B?oETXc");
        level.set_theme(Theme::Ocean);
        assert!(shown(&desk, &level).contains(KRAKEN));
        // Ils suivent dans un autre niveau.
        desk.open("autre.json".into());
        assert_eq!(desk.recent.tools.len(), RECENT);
    }

    /// Ce qu'on prend redessine la meme chose.
    #[test]
    fn the_pipette_takes_the_tool() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk {
            mode: Mode::Select,
            ..default()
        };
        let at = IVec2::new;
        for (tab, (_, _, tools)) in TABS.iter().enumerate() {
            for &(symbol, ..) in tools.iter().filter(|tool| !is_area(tool.0)) {
                level.paint(at(50, 5), ERASER).ok();
                if level.paint(at(50, 5), symbol) != Ok(true) {
                    continue;
                }
                desk.sample(&level, at(50, 5));
                assert_eq!((desk.tab, desk.symbol()), (tab, symbol));
                level = LevelFile::blank("Essai".into());
            }
        }
        assert_eq!(desk.mode, Mode::Brush);
        // Le vide ne change rien.
        desk.symbol = Some('B');
        desk.sample(&level, at(50, 9));
        assert!(desk.symbol() == 'B' && desk.message.is_some());
        // Le haut d'un ressort, puis un boss.
        level.paint(at(20, 2), 'S').unwrap();
        desk.sample(&level, at(20, 3));
        assert_eq!(desk.symbol(), 'S');
        level.paint(at(60, 5), KURO).unwrap();
        let (gate, _) = level.cells().find(|(_, c)| *c == '(').unwrap();
        desk.sample(&level, gate);
        assert_eq!(desk.symbol(), KURO);
    }

    /// Le cadre est rouge la ou le clic serait refuse.
    #[test]
    fn refusals_are_known_before_the_click() {
        let mut level = LevelFile::blank("Essai".into());
        let (start, _) = level.cells().find(|(_, c)| *c == 'P').unwrap();
        assert!(is_refused(&level, ERASER, start) && !is_refused(&level, 'P', start));
        assert!(is_refused(&level, KURO, start));
        assert!(!is_refused(&level, KURO, IVec2::new(60, 5)));
        assert!(is_refused(&level, KRAKEN, IVec2::new(60, 5)));
        level.set_theme(Theme::Ocean);
        assert!(!is_refused(&level, KRAKEN, IVec2::new(60, 5)));
        // Rien n'a ete pose.
        assert!(!level.has_boss());
    }

    /// Un clic la pose en entier, la gomme l'enleve en entier, et on annule le
    /// tout d'un coup.
    #[test]
    fn a_pulley_is_placed_and_erased_whole() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        let at = IVec2::new;
        stroke(&mut desk, &mut level, PULLEY, at(30, 6), at(30, 6));
        assert_eq!(level.count(&[PULLEY]), 6);
        assert_eq!((desk.undo.len(), desk.noise.take()), (1, Some(Sfx::Place)));
        assert_eq!(Level::new(&level).pulleys.len(), 1);
        // En glissant, l'autre est plus loin.
        stroke(&mut desk, &mut level, PULLEY, at(50, 6), at(60, 8));
        assert!(level.at(at(61, 8)) == PULLEY && level.at(at(56, 6)) == ERASER);
        assert_eq!(Level::new(&level).pulleys.len(), 2);
        // Pas la place : on dit pourquoi, et rien ne change.
        stroke(&mut desk, &mut level, PULLEY, at(30, 2), at(30, 2));
        assert!(desk.message.is_some() && level.count(&[PULLEY]) == 12);
        stroke(&mut desk, &mut level, ERASER, at(35, 6), at(35, 6));
        assert!(level.count(&[PULLEY]) == 6 && level.at(at(30, 6)) == ERASER);
        desk.step_back(&mut level, false);
        assert_eq!(level.count(&[PULLEY]), 12);
    }

    /// Un bruit pour chaque changement, et aucun quand rien ne change.
    #[test]
    fn every_change_has_its_noise() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        let at = IVec2::new;
        desk.paint(&mut level, [(at(20, 5), 'B')]);
        assert_eq!(desk.noise.take(), Some(Sfx::Place));
        desk.paint(&mut level, [(at(20, 5), 'B')]);
        assert_eq!(desk.noise.take(), None);
        desk.finish_stroke();
        desk.paint(&mut level, [(at(20, 5), ERASER)]);
        assert_eq!(desk.noise.take(), Some(Sfx::Erase));
        // Un collage pose et creuse a la fois.
        desk.paint(&mut level, [(at(20, 5), 'B'), (at(21, 0), ERASER)]);
        assert_eq!(desk.noise.take(), Some(Sfx::Place));
        desk.step_back(&mut level, false);
        assert_eq!(desk.noise.take(), Some(Sfx::Undo));
        desk.step_back(&mut level, true);
        assert_eq!(desk.noise.take(), Some(Sfx::Redo));
        desk.step_back(&mut level, true);
        assert_eq!(desk.noise.take(), None);
        // Refuse : le depart ne s'efface pas.
        let (start, _) = level.cells().find(|(_, c)| *c == 'P').unwrap();
        desk.paint(&mut level, [(start, ERASER)]);
        assert_eq!(desk.noise.take(), None);
    }

    /// Un long trait ne fait pas un bruit par image.
    #[test]
    fn a_long_stroke_does_not_crackle() {
        let mut world = World::new();
        world.init_resource::<Time<Real>>();
        world.init_resource::<Desk>();
        world.init_resource::<Messages<Sfx>>();
        let system = world.register_system(make_noise);
        let mut play = |noise| {
            world.resource_mut::<Desk>().noise = Some(noise);
            world.run_system(system).unwrap();
            world.resource_mut::<Messages<Sfx>>().drain().count()
        };
        assert_eq!(play(Sfx::Place), 1);
        assert_eq!(play(Sfx::Place), 0);
        // Annuler s'entend toujours.
        assert_eq!(play(Sfx::Undo), 1);
    }

    /// Tous les boss sont dans l'onglet, meme ceux d'un autre monde.
    #[test]
    fn every_boss_is_shown_in_every_world() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        for (theme, at_home) in [(Theme::Meadow, false), (Theme::Ocean, true)] {
            level.set_theme(theme);
            for boss in [SCARAB, QUEEN, JELLY, KURO, CAPTAIN] {
                assert!(exists(boss, &level) && is_stranger(boss, &level) == at_home);
            }
            assert!(exists(KRAKEN, &level));
            assert_eq!(is_stranger(KRAKEN, &level), !at_home);
            desk.message = None;
            desk.edit(&mut level, |level| level.paint(IVec2::new(60, 5), KRAKEN));
            assert_eq!(desk.message.is_none(), at_home);
            assert_eq!(level.has_boss(), at_home);
        }
    }

    /// Deux moities, toujours alignees, meme en revenant vers la gauche.
    /// Un clic pose un tuyau entier, jusqu'au sol ; on ne le coupe jamais en deux.
    #[test]
    fn pipes_are_placed_and_erased_whole() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        let at = IVec2::new;
        let click = |desk: &mut Desk, level: &mut LevelFile, symbol, cell| {
            let from = if symbol == 'T' {
                pipe_start(level, cell)
            } else {
                cell
            };
            stroke(desk, level, symbol, from, from);
        };
        click(&mut desk, &mut level, 'T', at(20, 5));
        assert_eq!(level.count(&['T']), 8);
        assert!((2..=5).all(|y| level.at(at(20, y)) == 'T' && level.at(at(21, y)) == 'T'));
        // Au-dessus de sa moitie droite : il s'allonge, sans deborder.
        click(&mut desk, &mut level, 'T', at(21, 7));
        assert_eq!(level.count(&['T']), 12);
        assert_eq!(level.at(at(22, 7)), ERASER);
        // Juste a sa gauche : un autre tuyau, colle a lui.
        click(&mut desk, &mut level, 'T', at(19, 4));
        assert_eq!(level.count(&['T']), 18);
        assert_eq!(level.pipe_left(at(19, 3)), Some(18));
        assert_eq!(level.pipe_left(at(21, 3)), Some(20));
        // Au-dessus du vide, il reste court.
        for x in 40..42 {
            for y in -DEPTH..2 {
                level.write(at(x, y), ERASER);
            }
        }
        assert_eq!(dropped(&level, at(40, 8), at(40, 8)).len(), 4);
        // Une marque se colle en haut, meme en visant le corps du tuyau.
        click(&mut desk, &mut level, '"', at(21, 3));
        assert_eq!(level.at(at(20, 8)), '"');
        // L'autre bout est deja en main ; dans le vide, il est refuse.
        assert_eq!(desk.symbol(), '\\');
        click(&mut desk, &mut level, '\\', at(60, 8));
        assert_eq!(level.count(&['\\']), 0);
        assert_eq!(end_name(&level, at(20, 8), '"').unwrap().1, true);
        click(&mut desk, &mut level, '\\', at(18, 5));
        assert_eq!(level.at(at(18, 5)), '\\');
        assert_eq!(end_name(&level, at(20, 8), '"').unwrap().1, false);
        assert_eq!(Level::new(&level).pipes.len(), 1);
        // Pas les deux bouts sur le meme tuyau.
        click(&mut desk, &mut level, '\\', at(20, 5));
        assert_eq!(level.at(at(20, 8)), '"');
        // Effacer le haut enleve les deux moities et la marque.
        click(&mut desk, &mut level, ERASER, at(21, 7));
        assert_eq!(level.count(&['T']), 16);
        assert_eq!(level.count(&['"']), 0);
        desk.step_back(&mut level, false);
        assert_eq!(level.count(&['T', '"']), 19);
        // Une brique posee dessus aussi.
        click(&mut desk, &mut level, 'B', at(20, 3));
        assert_eq!((level.at(at(20, 3)), level.at(at(21, 3))), ('B', ERASER));
    }

    /// On prend et on efface une presse en visant son corps, sous sa case.
    #[test]
    fn a_press_is_touched_by_its_body() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        let at = IVec2::new;
        level.paint(at(20, 9), 'C').unwrap();
        assert_eq!(Level::new(&level).press_room(at(20, 9)), 6);
        assert_eq!(tool_at(&level, at(20, 7)).unwrap().1, 'C');
        assert!(tool_at(&level, at(20, 6)).is_none());
        // Un bloc devant elle garde sa place.
        level.paint(at(20, 8), 'o').unwrap();
        stroke(&mut desk, &mut level, ERASER, at(20, 8), at(20, 8));
        assert_eq!(level.count(&['C', 'o']), 1);
        stroke(&mut desk, &mut level, ERASER, at(20, 7), at(20, 7));
        assert_eq!(level.count(&['C']), 0);
    }

    /// Un appui court fait un pas ; maintenu, il en fait plusieurs, et relacher
    /// n'en ajoute pas.
    #[test]
    fn a_held_button_repeats() {
        let mut world = World::new();
        world.init_resource::<Time<Real>>();
        world.init_resource::<Hand>();
        world.init_resource::<Messages<Order>>();
        world.init_resource::<ButtonInput<MouseButton>>();
        world.insert_resource(Desk {
            name: Some("Essai".into()),
            ..default()
        });
        world.spawn((Trigger(Order::Resize(10)), Hovered(true)));
        let mut schedule = Schedule::default();
        schedule.add_systems(hold_size);
        let mut run = |down: bool, frames: usize| {
            for _ in 0..frames {
                let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
                mouse.clear();
                if down {
                    mouse.press(MouseButton::Left);
                } else {
                    mouse.release(MouseButton::Left);
                }
                let step = std::time::Duration::from_millis(20);
                world
                    .resource_mut::<Time<Real>>()
                    .update_with_duration(step);
                schedule.run(&mut world);
            }
            let sent: Vec<_> = world.resource_mut::<Messages<Order>>().drain().collect();
            assert!(sent.iter().all(|order| *order == Order::Again(10, false)));
            sent.len()
        };
        assert_eq!(run(true, 10), 0);
        assert_eq!(run(false, 5), 0);
        assert!((8..=14).contains(&run(true, 65)));
        assert_eq!(run(false, 20), 0);
    }

    /// Chaque monde montre un niveau qui s'y passe vraiment.
    #[test]
    fn worlds_have_the_right_picture() {
        let levels = Levels::load();
        for (index, (theme, name, _)) in WORLDS.into_iter().enumerate() {
            let picture = world_picture(index);
            let number = picture.trim_start_matches("previews/");
            let number = number.trim_end_matches(".png").parse().unwrap();
            assert!(levels.get(number).unwrap().theme == theme, "{name}");
            assert!(std::path::Path::new("assets").join(picture).exists());
        }
    }

    /// Dans le niveau cache, tout reste de son cote ; annuler ramene ou il faut.
    #[test]
    fn the_hidden_level_has_its_own_tab() {
        let mut level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        let at = IVec2::new;
        assert!(!exists(WAYS.0, &level));
        assert!(desk.edit(&mut level, LevelFile::add_hidden));
        assert!(exists(WAYS.0, &level));
        // Un cadre qui deborde ne touche pas l'autre cote.
        desk.mode = Mode::Rectangle;
        stroke(&mut desk, &mut level, 'B', at(115, 8), at(125, 8));
        assert_eq!(level.count(&['B']), 5);
        desk.show_part(true);
        stroke(&mut desk, &mut level, 'B', at(115, 9), at(125, 9));
        assert_eq!(level.count(&['B']), 10);
        desk.mode = Mode::Brush;
        assert_eq!(pipe_start(&level, at(120, 9)).x, 121);
        assert_eq!(pipe_start(&level, at(119, 11)).x, 118);
        // Ses deux tuyaux ont leur nom, et l'un ne remplace pas l'autre.
        let arrival = level.way(WAYS.0, true).unwrap();
        assert!(!end_name(&level, arrival, WAYS.0).unwrap().1);
        stroke(&mut desk, &mut level, WAYS.1, arrival, arrival);
        assert_eq!(level.way(WAYS.0, true), Some(arrival));
        // Son nom est a lui.
        desk.name = Some("Ma cachette".into());
        desk.close_sheet(&mut level);
        assert_eq!(level.hidden.as_ref().unwrap().name(), "Ma cachette");
        assert_eq!(level.name(), "Essai");
        // Le nom, puis les briques de chaque cote, puis le niveau cache.
        for inside in [true, true, false, false] {
            desk.step_back(&mut level, false);
            assert_eq!(desk.inside, inside);
        }
        assert!(level.hidden.is_none() && desk.undo.is_empty());
        desk.step_back(&mut level, true);
        assert!(desk.inside && level.hidden.is_some());
    }

    #[test]
    fn the_view_stays_on_its_side() {
        let mut level = LevelFile::blank("Essai".into());
        level.add_hidden().unwrap();
        let frame = Frame::new(Vec2::new(1280.0, 720.0), 1.0);
        let seam = 120.0 * TILE;
        let mut view = View::whole(frame);
        view.keep(frame, &level, true);
        let left = view.canvas(frame).0.x;
        assert!((seam - 3.0 * TILE..=seam).contains(&left));
        view.center.x = 1e9;
        view.keep(frame, &level, false);
        let right = view.canvas(frame).1.x;
        assert!((seam..=seam + 3.0 * TILE).contains(&right));
    }

    /// Les autres passages aussi donnent leur autre bout.
    #[test]
    fn the_other_end_comes_next() {
        for pair in ["Aa", "[]", "}{", "dD"] {
            let ends: Vec<char> = pair.chars().collect();
            let mut level = LevelFile::blank("Essai".into());
            let mut desk = Desk {
                symbol: Some(ends[0]),
                ..default()
            };
            let cell = IVec2::new(30, 4);
            stroke(&mut desk, &mut level, ends[0], cell, cell);
            assert_eq!(desk.symbol(), ends[1], "{pair}");
            assert!(end_name(&level, cell, ends[0]).unwrap().1);
        }
    }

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
        view.keep(frame, &level, false);
        // Le bas du niveau est juste au-dessus de la palette, a gauche.
        let corner = view.world(frame, Vec2::new(0.0, 720.0 - BOTTOM_BAR));
        assert!(corner.y.abs() < 0.01 && (-3.0 * TILE..=0.0).contains(&corner.x));
        // Le point sous la souris ne bouge pas en zoomant.
        let cursor = Vec2::new(900.0, 300.0);
        let before = view.world(frame, cursor);
        view.zoom(frame, cursor, 0.7);
        assert!(view.world(frame, cursor).distance(before) < 0.01);
        view.center = Vec2::splat(1e9);
        view.keep(frame, &level, false);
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
        // Le globe (25) ne sert plus : les mondes ont leur paysage.
        icons.extend([PENCIL, 25, RULER, SCREEN, MOON, CHECK]);
        icons.extend([NEW, IMPORT, SHARE, BACK, BAG, RESTART, HOUSE]);
        // La coupe, les barres et la sortie : l'accueil a maintenant ses propres images.
        icons.extend([41, 42, 43]);
        // Celles des familles, plus loin dans la planche.
        icons.retain(|&icon| icon < crate::options::KEYBOARD);
        assert!(
            TAB_ICONS
                .iter()
                .all(|&icon| icon < crate::ui::EDITOR_ICONS as usize)
        );
        icons.sort();
        icons.dedup(); // "Non" et la lune servent deux fois
        let count = crate::ui::EDITOR_ICONS;
        assert_eq!(TALL + 1, crate::options::JAWS);
        assert_eq!(crate::options::JAWS + 1, FLIP);
        assert_eq!(
            [
                FLIP + 1,
                BLOCKS + 1,
                DOTS + 3,
                LOCK + 1,
                UNLOCK + 1,
                SAVE + 1,
                PIPETTE + 1,
                MASK + 1
            ],
            [
                BLOCKS,
                DOTS,
                LOCK,
                UNLOCK,
                SAVE,
                PIPETTE,
                MASK,
                count as usize
            ]
        );
        // Les suivantes sont celles des reglages : voir le test de options.rs.
        let last = crate::options::KEYBOARD;
        assert_eq!(icons, (0..last).collect::<Vec<_>>());
        // La largeur est ecrite dans l'entete du PNG.
        let png = std::fs::read("assets/ui/editor_icons.png").unwrap();
        assert_eq!(png[16..20], (14 * count).to_be_bytes());
        let png = std::fs::read("assets/ui/tool_icons.png").unwrap();
        let count = crate::ui::TOOL_ICONS;
        assert_eq!(png[16..20], (26 * count).to_be_bytes());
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
