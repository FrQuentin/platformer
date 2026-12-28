//! L'atelier : les niveaux du joueur sont punaises sur un tableau de liege, et
//! celui qu'on choisit s'etale sur la planche a dessin. Ses images viennent de
//! generate_workshop.py.

use bevy::prelude::*;

use super::{
    ACROSS, Choice, Page, Shelf, Workshop, content, icon, shorten, summary, thumbnail, unlock,
};
use crate::{
    art::Art,
    editor::{self, icon_image, map},
    gamepad::{spawn_menu_bar, spawn_page_bar},
    lang::tr,
    level::{LevelFile, Levels},
    menu::{Action, AppState, Selection, add_bare_button},
    physics::step,
    results::{CREAM, Clock, GOLD, How, SCREEN, add_ribbon, at, enter, play, sized},
    select,
    shop::{Doll, OutfitArt, spawn_doll},
    ui::{BIG, MEDIUM, SMALL, UiArt, framed, label},
};

const INK: Color = Color::srgb(0.14, 0.10, 0.16);
const FADED: Color = Color::srgb(0.38, 0.28, 0.32);
const RED: Color = Color::srgb(0.70, 0.10, 0.12);
/// Sur le papier bleu : ce qu'on ecrit, et ce qui ne va pas.
const CHALK: Color = Color::srgb(0.84, 0.92, 1.0);
const ALERT: Color = Color::srgb(1.0, 0.72, 0.50);
/// L'etabli, qui continue sous le mur sur les ecrans hauts.
const BENCH: Color = Color::srgb_u8(84, 50, 44);

const PIXEL: f32 = 4.0;
/// La planche a dessin, puis son papier dans l'image.
const BOARD: Rect = Rect {
    min: Vec2::new(28.0, 164.0),
    max: Vec2::new(540.0, 636.0),
};
const PAPER_EDGE: f32 = 20.0;
const PAPER_WIDTH: f32 = 512.0 - 2.0 * PAPER_EDGE;
/// Une case du niveau choisi, et sa vue entiere, dessous.
const BIG_CELL: f32 = 20.0;
const MAP: f32 = 44.0;
const MAP_WIDTH: f32 = 388.0;

/// Le tableau de liege, puis ce qui tient dans son cadre.
const CORK: Rect = Rect {
    min: Vec2::new(560.0, 212.0),
    max: Vec2::new(1256.0, 604.0),
};
const CORK_EDGE: f32 = 20.0;
/// La carte d'un niveau, et une case de son image.
const CARD: Vec2 = Vec2::new(210.0, 112.0);
const CARD_GAP: f32 = 8.0;
const CELL: f32 = 7.5;
/// Les boutons au-dessus et au-dessous, et ceux d'un niveau.
const BUTTON: f32 = 44.0;
const TOP: f32 = 160.0;
const BOTTOM: f32 = 610.0;
const DEED: Vec2 = Vec2::new(616.0, 50.0);

const COUNTER: Vec2 = Vec2::new(176.0, 52.0);
const TOOL: Vec2 = Vec2::new(20.0, 34.0);
/// Le milieu de chaque outil, sur le mur.
const TOOLS: [f32; 4] = [248.0, 306.0, 974.0, 1038.0];
const PINS: usize = 4;
/// Le cadenas d'un niveau encore ferme, sur sa carte.
const PADLOCK: Vec2 = Vec2::new(39.0, 45.0);

/// Tout est deja en place quand on change seulement de page.
const SETTLED: f32 = 10.0;
/// Le temps de lire une nouvelle.
const NEWS: f32 = 8.0;

#[derive(Component)]
pub struct Room;
/// Le papier bleu, et ce qu'il montre.
#[derive(Component)]
pub struct Board(Option<Shelf>);
/// Une carte du tableau, et combien elle est grossie.
#[derive(Component)]
pub struct Card(usize, f32);
#[derive(Component)]
pub struct Tool(f32);
/// Un mot en haut de l'ecran, et quand l'enlever.
#[derive(Component)]
pub struct News(f32);

pub struct RoomPlugin;

impl Plugin for RoomPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (advance, show_level, lift_cards, sway, drop_news)
                .chain()
                .before(play)
                .run_if(in_state(AppState::MyLevels)),
        );
    }
}

/// Ce que la planche montre pour ce bouton. `None` : la meme chose qu'avant.
fn subject(page: Shelf, chosen: Shelf) -> Option<Shelf> {
    match (page, chosen) {
        (Shelf::Open(i) | Shelf::AskDelete(i), _) => Some(Shelf::Open(i)),
        (_, Shelf::Open(_) | Shelf::Copy(_) | Shelf::Import(_) | Shelf::Key(..) | Shelf::New) => {
            Some(chosen)
        }
        (Shelf::List(_), Shelf::Originals(_) | Shelf::Received(_)) => Some(chosen),
        _ => None,
    }
}

/// Ce qu'elle montre en arrivant sur un bouton comme "Retour".
fn first_subject(page: Shelf, cards: &[Shelf]) -> Shelf {
    match (cards.first(), page) {
        (Some(&card), _) => card,
        (None, Shelf::Originals(_) | Shelf::Received(_)) => page,
        _ => Shelf::New,
    }
}

/// Le nom d'une page ou l'on va, et ce qu'on y fait.
fn advice(shelf: Shelf) -> (&'static str, &'static str) {
    match shelf {
        Shelf::Originals(_) => (
            tr("Copier un niveau", "Copy a level"),
            tr(
                "Pars d'un niveau du jeu, et change tout ce que tu veux.",
                "Start from one of the game's levels, and change anything you like.",
            ),
        ),
        Shelf::Copy(_) => (
            tr("Encore secret", "Still a secret"),
            tr(
                "Arrive à ce niveau dans l'aventure pour pouvoir le copier.",
                "Reach this level in the adventure to copy it.",
            ),
        ),
        Shelf::Received(_) => (
            tr("Importer", "Import"),
            tr(
                "Ajoute le niveau d'un ami : un fichier .kitsu, dans Téléchargements ou glissé sur la fenêtre.",
                "Add a friend's level: a .kitsu file, in Downloads or dropped on the window.",
            ),
        ),
        _ => (
            tr("Nouveau", "New"),
            tr(
                "Une feuille blanche : à toi de tout dessiner !",
                "A blank sheet: draw anything you like!",
            ),
        ),
    }
}

/// Ce que fait un bouton de la fiche.
fn deed(shelf: Shelf) -> &'static str {
    match shelf {
        Shelf::Edit(_) => tr("Le rouvrir dans l'éditeur", "Open it in the editor"),
        Shelf::Play(_) => tr("L'essayer en entier", "Try the whole level"),
        Shelf::Share(_) => tr("En faire un fichier à envoyer", "Make a file to send"),
        Shelf::Duplicate(_) => tr("En garder deux versions", "Keep two versions"),
        Shelf::Keys(..) => tr(
            "Comme S1 : un autre niveau l'ouvre",
            "Like S1: another level opens it",
        ),
        Shelf::Free(_) => tr(
            "Plus besoin de le débloquer",
            "No need to unlock it anymore",
        ),
        Shelf::AskDelete(_) => tr("L'effacer pour toujours", "Erase it forever"),
        _ => "",
    }
}

/// Ce qu'on trouve dans un niveau, une ligne par chose.
fn details(level: &LevelFile) -> Vec<String> {
    let mut foes = 0;
    let mut coins = 0;
    let mut medals = 0;
    for (_, symbol) in level.cells() {
        foes += usize::from(editor::is_foe(symbol));
        coins += usize::from(matches!(symbol, 'o' | '?'));
        medals += usize::from(symbol == 'U');
    }
    let boss = if level.has_boss() {
        tr(", et un boss !", ", and a boss!")
    } else {
        ""
    };
    vec![
        summary(level),
        format!("{} {foes}{boss}", tr("Ennemis :", "Enemies:")),
        format!(
            "{} {coins}   {} {medals} / 3",
            tr("Pièces :", "Coins:"),
            tr("Grosses pièces :", "Big coins:")
        ),
    ]
}

/// Le niveau d'une carte, son nom, et son image si elle est toute prete.
pub fn read<'a>(
    shelf: Shelf,
    workshop: &'a Workshop,
    levels: &'a Levels,
) -> (Option<&'a LevelFile>, String, Option<String>) {
    match shelf {
        Shelf::Copy(number) if workshop.hides(shelf) => (None, format!("{number}. ???"), None),
        Shelf::Copy(number) => {
            let level = levels.get(number);
            let name = level.map_or("", LevelFile::name);
            (level, format!("{number}. {name}"), select::preview(number))
        }
        Shelf::Import(i) => {
            let Some((path, level)) = workshop.received.get(i) else {
                return (None, String::new(), None);
            };
            let file = path.file_stem().unwrap_or_default();
            let name = level.as_ref().map(|level| level.name().to_string());
            let name = name.unwrap_or_else(|| file.to_string_lossy().into_owned());
            (level.as_ref(), name, None)
        }
        Shelf::Open(i) | Shelf::Key(_, i) => {
            let level = workshop.entries.get(i).map(|entry| &entry.level);
            let name = level.map_or("", LevelFile::name).to_string();
            let name = match unlock::tag(&workshop.entries, i) {
                Some(tag) => format!("{tag}. {name}"),
                None => name,
            };
            (level, name, None)
        }
        _ => (None, String::new(), None),
    }
}

fn block(size: Vec2) -> Node {
    Node {
        width: Val::Px(size.x),
        height: Val::Px(size.y),
        flex_shrink: 0.0,
        ..default()
    }
}

/// L'image d'un niveau, ou une ombre s'il est illisible.
fn add_picture(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    assets: &AssetServer,
    (level, preview): (Option<&LevelFile>, Option<String>),
    cell: f32,
) {
    let size = Vec2::new(thumbnail::COLUMNS as f32, thumbnail::ROWS as f32) * cell;
    match (preview, level) {
        (Some(preview), _) => {
            let image = ImageNode::new(assets.load(preview));
            parent.spawn((image, block(size), Pickable::IGNORE));
        }
        (None, Some(level)) => thumbnail::add(parent, art, assets, level, cell),
        (None, None) => {
            let shade = BackgroundColor(INK.with_alpha(0.35));
            parent.spawn((block(size), shade, Pickable::IGNORE));
        }
    }
}

struct Painter<'a> {
    ui: &'a UiArt,
    art: &'a Art,
    assets: &'a AssetServer,
    workshop: &'a Workshop,
    levels: &'a Levels,
    pins: ImageNode,
    /// Quand les pieces de la page commencent a arriver.
    start: f32,
}

impl Painter<'_> {
    /// Un bouton : son icone, son nom et peut-etre un mot de plus, a droite.
    fn button(
        &self,
        parent: &mut ChildSpawnerCommands,
        index: usize,
        (text, shelf): Choice,
        size: Vec2,
        more: Option<&str>,
    ) {
        let (icon, flipped) = icon(shelf, self.workshop);
        let turned = if flipped { -1.0 } else { 1.0 };
        let turned = UiTransform::from_scale(Vec2::new(turned, 1.0));
        let mut button = add_bare_button(parent, self.ui, index, Action::Shelf(shelf), size);
        button.with_children(|button| {
            let line = Node {
                // Sur le bouton, un padding decalerait le cadre.
                width: Val::Px(size.x - 36.0),
                align_items: AlignItems::Center,
                justify_content: if more.is_some() {
                    JustifyContent::Start
                } else {
                    JustifyContent::Center
                },
                column_gap: Val::Px(10.0),
                ..default()
            };
            button
                .spawn((line, Pickable::IGNORE))
                .with_children(|line| {
                    line.spawn((icon_image(self.ui, icon, 24.0), turned, Pickable::IGNORE));
                    let font = if more.is_some() { BIG } else { MEDIUM };
                    line.spawn((label(text, font, INK), Pickable::IGNORE));
                    if let Some(more) = more {
                        let push = Node {
                            flex_grow: 1.0,
                            justify_content: JustifyContent::End,
                            ..default()
                        };
                        line.spawn((push, Pickable::IGNORE))
                            .with_child((label(more, SMALL, FADED), Pickable::IGNORE));
                    }
                });
        });
    }

    /// Des boutons cote a cote, au-dessus ou au-dessous du tableau.
    fn row(
        &self,
        screen: &mut ChildSpawnerCommands,
        index: &mut usize,
        choices: &[Choice],
        top: f32,
        from: Vec2,
    ) {
        if choices.is_empty() {
            return;
        }
        let node = Node {
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(12.0),
            ..sized(CORK.min.x, top, Vec2::new(CORK.width(), BUTTON))
        };
        screen
            .spawn((node, enter(0.2, How::Slide(from))))
            .with_children(|row| {
                for &choice in choices {
                    // Le plus long nom a plus de place.
                    let wide = if choice.0.chars().count() > 12 {
                        272.0
                    } else {
                        200.0
                    };
                    self.button(row, *index, choice, Vec2::new(wide, BUTTON), None);
                    *index += 1;
                }
            });
    }

    /// Un niveau punaise : son image et son nom.
    fn card(&self, cork: &mut ChildSpawnerCommands, index: usize, place: usize, shelf: Shelf) {
        let (level, name, preview) = read(shelf, self.workshop, self.levels);
        let hidden = self.workshop.hides(shelf);
        let playable = level.is_some_and(|level| {
            // Les autres ont deja ete verifies.
            !matches!(shelf, Shelf::Open(_) | Shelf::Key(..)) || level.problem().is_none()
        });
        let spot = Vec2::new((place % ACROSS) as f32, (place / ACROSS) as f32);
        let spot = spot * (CARD + CARD_GAP);
        cork.spawn((
            sized(spot.x, spot.y, CARD),
            enter(self.start + 0.035 * place as f32, How::Pop),
        ))
        .with_children(|spot| {
            let mut button = add_bare_button(spot, self.ui, index, Action::Shelf(shelf), CARD);
            button.insert(Card(index, 0.0));
            button.with_children(|button| {
                let column = Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                };
                button
                    .spawn((column, Pickable::IGNORE))
                    .with_children(|card| {
                        add_picture(card, self.art, self.assets, (level, preview), CELL);
                        let color = if playable || hidden { INK } else { RED };
                        let name = shorten(&name, 24);
                        card.spawn((label(&name, SMALL, color), Pickable::IGNORE));
                    });
                let mut pin = self.pins.clone();
                if let Some(atlas) = &mut pin.texture_atlas {
                    // Toujours la meme couleur pour une place.
                    atlas.index = (place + place / ACROSS) % PINS;
                }
                let middle = sized(CARD.x / 2.0 - 13.5, -7.0, Vec2::splat(27.0));
                button.spawn((pin, middle, Pickable::IGNORE));
                let closed =
                    matches!(shelf, Shelf::Open(i) | Shelf::Key(_, i) if !self.workshop.is_open(i));
                if hidden || closed {
                    let corner = CARD - PADLOCK - Vec2::new(12.0, 28.0);
                    let padlock = ImageNode::new(self.assets.load("ui/padlock.png"));
                    let place = sized(corner.x, corner.y, PADLOCK);
                    button.spawn((padlock, place, Pickable::IGNORE));
                }
            });
        });
    }

    /// Un mot dans un petit panneau.
    fn note(&self, parent: &mut ChildSpawnerCommands, text: &str, color: Color, widest: f32) {
        // Le cadre et le padding sont sur deux noeuds (voir spawn_screen).
        parent
            .spawn((framed(self.ui.panel.clone()), Pickable::IGNORE))
            .with_children(|frame| {
                let inside = Node {
                    max_width: Val::Px(widest),
                    padding: UiRect::axes(Val::Px(22.0), Val::Px(8.0)),
                    ..default()
                };
                frame.spawn(inside).with_child((
                    label(text, MEDIUM, color),
                    TextLayout::justify(Justify::Center),
                ));
            });
    }

    /// Ce qui est sur le tableau de liege.
    fn cork(&self, screen: &mut ChildSpawnerCommands, image: ImageNode, index: usize, page: &Page) {
        screen
            .spawn((
                image,
                sized(CORK.min.x, CORK.min.y, CORK.size()),
                enter(0.1, How::Slide(Vec2::X * 760.0)),
            ))
            .with_children(|cork| {
                let inside = CORK.size() - 2.0 * CORK_EDGE;
                let left = (inside.x - ACROSS as f32 * (CARD.x + CARD_GAP) + CARD_GAP) / 2.0;
                cork.spawn(sized(CORK_EDGE + left, CORK_EDGE, inside))
                    .with_children(|cork| {
                        for (place, &card) in page.cards.iter().enumerate() {
                            self.card(cork, index + place, place, card);
                        }
                    });
                let column = Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: Val::Px(9.0),
                    ..sized(CORK_EDGE, CORK_EDGE, inside)
                };
                cork.spawn((column, Pickable::IGNORE))
                    .with_children(|column| {
                        if let Some(text) = &page.message {
                            self.note(column, text, CREAM, 560.0);
                        }
                        for (i, &choice) in page.side.iter().enumerate() {
                            let more = match choice.1 {
                                Shelf::Play(i) if !self.workshop.is_open(i) => {
                                    tr("Encore fermé", "Still locked")
                                }
                                shelf => deed(shelf),
                            };
                            let more = Some(more);
                            self.button(column, index + i, choice, DEED, more);
                        }
                    });
            });
    }
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_page(
    mut commands: Commands,
    (ui, art): (Res<UiArt>, Res<Art>),
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    levels: Res<Levels>,
    mut workshop: ResMut<Workshop>,
) {
    let page = content(&workshop, &levels);
    let news = workshop.news.take();
    let rows = page.rows();
    let buttons: Vec<_> = rows.iter().flatten().copied().collect();
    let focus = workshop.focus.take();
    let focus = focus.and_then(|shelf| buttons.iter().position(|other| *other == shelf));
    // Sinon le premier niveau de la page, ou le premier bouton.
    let first = page.cards.first();
    let first = first.and_then(|card| buttons.iter().position(|other| other == card));
    let focus = focus.or(first).unwrap_or(0);
    workshop.rows = rows.iter().map(Vec::len).collect();
    workshop.leaf = page.leaf;
    // D'une page a l'autre, seul le tableau change.
    let now = if std::mem::take(&mut workshop.inside) {
        SETTLED
    } else {
        0.0
    };
    workshop.first = first_subject(workshop.page, &page.cards);
    workshop.buttons = buttons;

    let mut strip = |name: &str, size: UVec2, count: usize| {
        let layout = layouts.add(TextureAtlasLayout::from_grid(
            size,
            count as u32,
            1,
            Some(UVec2::splat(2)),
            Some(UVec2::ONE),
        ));
        ImageNode::from_atlas_image(assets.load(format!("ui/{name}.png")), layout.into())
    };
    let tools = strip("tools", TOOL.as_uvec2(), TOOLS.len());
    let pins = strip("pins", UVec2::splat(9), PINS);
    let image = |name: &str| ImageNode::new(assets.load(format!("ui/{name}.png")));
    let painter = Painter {
        ui: &ui,
        art: &art,
        assets: &assets,
        workshop: &workshop,
        levels: &levels,
        pins,
        start: if now > 0.0 { now } else { 0.4 },
    };

    commands
        .spawn((
            DespawnOnExit(AppState::MyLevels),
            Room,
            Clock { now, ..default() },
            GlobalZIndex(1),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(BENCH),
        ))
        .with_children(|root| {
            // Au-dessus du mur, sur les ecrans hauts.
            let above = Node {
                width: Val::Percent(100.0),
                height: Val::Percent(50.0),
                ..at(0.0, 0.0)
            };
            root.spawn((above, BackgroundColor(Color::srgb_u8(38, 68, 82))));
            // Le mur depasse des deux cotes.
            let size = Vec2::new(640.0, 180.0) * PIXEL;
            let wall = Node {
                position_type: PositionType::Absolute,
                ..block(size)
            };
            root.spawn((image("workshop_wall"), wall));
            root.spawn(block(SCREEN)).with_children(|screen| {
                for (i, x) in TOOLS.into_iter().enumerate() {
                    let size = TOOL * 3.0;
                    let mut tool = tools.clone();
                    if let Some(atlas) = &mut tool.texture_atlas {
                        atlas.index = i;
                    }
                    let place = sized(x - size.x / 2.0, 36.0, size);
                    screen.spawn((Tool(x), tool, place));
                }
                let title = tr("Mes niveaux", "My levels");
                add_ribbon(screen, image("workshop_sign"), title, 0.05);
                add_counters(screen, &painter, page.leaf);
                screen
                    .spawn((
                        image("drafting"),
                        sized(BOARD.min.x, BOARD.min.y, BOARD.size()),
                        enter(0.1, How::Slide(Vec2::X * -620.0)),
                    ))
                    .with_child((
                        Board(None),
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            ..sized(PAPER_EDGE, PAPER_EDGE, BOARD.size() - 2.0 * PAPER_EDGE)
                        },
                    ));
                let mut index = 0;
                if let Some(hint) = &page.hint {
                    let line = Node {
                        justify_content: JustifyContent::Center,
                        ..sized(CORK.min.x, TOP, Vec2::new(CORK.width(), BUTTON))
                    };
                    screen
                        .spawn((line, enter(0.2, How::Slide(Vec2::NEG_Y * 260.0))))
                        .with_children(|line| painter.note(line, hint, CREAM, CORK.width()));
                }
                let above = Vec2::NEG_Y * 260.0;
                painter.row(screen, &mut index, &page.top, TOP, above);
                painter.cork(screen, image("cork"), index, &page);
                index += page.cards.len() + page.side.len();
                let below = Vec2::Y * 160.0;
                painter.row(screen, &mut index, &page.bottom, BOTTOM, below);
                if page.leaf.1 > 1 {
                    spawn_page_bar(screen, &ui);
                } else {
                    spawn_menu_bar(screen, &ui, true);
                }
                if let Some(news) = news {
                    let line = Node {
                        justify_content: JustifyContent::Center,
                        width: Val::Px(SCREEN.x),
                        ..at(0.0, 24.0)
                    };
                    let start = now + 0.15;
                    screen
                        .spawn((
                            News(start + NEWS),
                            line,
                            Pickable::IGNORE,
                            enter(start, How::Slide(Vec2::NEG_Y * 200.0)),
                        ))
                        .with_children(|line| painter.note(line, &news, GOLD, 960.0));
                }
            });
        });
    commands.insert_resource(Selection::at(focus));
}

/// Le nombre de niveaux, et la page s'il y en a plusieurs.
fn add_counters(
    screen: &mut ChildSpawnerCommands,
    painter: &Painter,
    (leaf, leaves): (usize, usize),
) {
    let count = painter.workshop.entries.len();
    let word = match count {
        0 | 1 => tr("niveau", "level"),
        _ => tr("niveaux", "levels"),
    };
    let word = if count == 0 { tr(word, "levels") } else { word };
    let page = (leaves > 1).then(|| format!("Page {} / {leaves}", leaf + 1));
    let texts = [
        (32.0, Some(format!("{count} {word}"))),
        (SCREEN.x - 32.0 - COUNTER.x, page),
    ];
    for (left, text) in texts {
        let Some(text) = text else {
            continue;
        };
        let frame = Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..sized(left, 98.0, COUNTER)
        };
        screen
            .spawn((
                framed(painter.ui.panel.clone()),
                frame,
                enter(0.15, How::Slide(Vec2::NEG_Y * 180.0)),
            ))
            .with_child(label(&text, MEDIUM, GOLD));
    }
}

fn advance(time: Res<Time>, mut clock: Single<&mut Clock, With<Room>>) {
    clock.now += step(&time);
}

/// La planche a dessin suit le bouton choisi.
#[allow(clippy::too_many_arguments)]
fn show_level(
    mut commands: Commands,
    clock: Single<&Clock, With<Room>>,
    board: Single<(Entity, &mut Board)>,
    selection: Res<Selection>,
    (art, outfits, assets): (Res<Art>, Res<OutfitArt>, Res<AssetServer>),
    mut images: ResMut<Assets<Image>>,
    workshop: Res<Workshop>,
    levels: Res<Levels>,
) {
    let (entity, mut board) = board.into_inner();
    let chosen = workshop.buttons.get(selection.index);
    let wanted = chosen.and_then(|&chosen| subject(workshop.page, chosen));
    let shown = wanted.or(board.0).unwrap_or(workshop.first);
    if board.0 == Some(shown) {
        return;
    }
    board.0 = Some(shown);
    // La planche arrive avec sa premiere image ; les suivantes s'y posent.
    let pop = enter(clock.now.max(0.05), How::Pop);
    let (level, name, preview) = read(shown, &workshop, &levels);
    commands
        .entity(entity)
        .despawn_children()
        .with_children(|paper| {
            let advises = matches!(shown, Shelf::New | Shelf::Originals(_) | Shelf::Received(_));
            if advises || workshop.hides(shown) {
                add_advice(paper, &outfits, shown);
                return;
            }
            let frame = Node {
                margin: UiRect::vertical(Val::Px(7.0)),
                border: UiRect::all(Val::Px(4.0)),
                ..default()
            };
            paper
                .spawn((frame, BorderColor::all(CREAM), pop))
                .with_children(|frame| {
                    add_picture(frame, &art, &assets, (level, preview), BIG_CELL);
                });
            paper.spawn(label(&shorten(&name, 27), BIG, CREAM));
            let Some(level) = level else {
                paper.spawn(label(
                    tr("Fichier illisible", "Unreadable file"),
                    MEDIUM,
                    ALERT,
                ));
                return;
            };
            let problem = match shown {
                Shelf::Open(_) | Shelf::Key(..) => level.problem(),
                _ => None,
            };
            let mut lines = details(level);
            // On peut toujours le modifier, mais pas le jouer.
            if problem.is_some() {
                lines.truncate(1);
            }
            for line in lines {
                paper.spawn(label(&line, MEDIUM, CHALK));
            }
            if let Some(problem) = problem {
                add_paragraph(paper, &problem, ALERT);
            }
            // Tout le niveau, comme en haut de l'editeur.
            let cells = map::cells(level, false).as_vec2();
            let width = (2.0 * MAP * cells.x / cells.y).min(MAP_WIDTH);
            let image = ImageNode::new(images.add(map::picture(level, false)));
            let image = image.with_mode(NodeImageMode::Stretch);
            let left = (PAPER_WIDTH - width) / 2.0;
            let place = Node {
                top: Val::Auto,
                bottom: Val::Px(12.0),
                ..sized(left, 0.0, Vec2::new(width, MAP))
            };
            paper.spawn((image, place));
        });
}

fn add_paragraph(paper: &mut ChildSpawnerCommands, text: &str, color: Color) {
    let room = Node {
        max_width: Val::Px(PAPER_WIDTH - 40.0),
        ..default()
    };
    paper.spawn((
        label(text, MEDIUM, color),
        TextLayout::justify(Justify::Center),
        room,
    ));
}

/// Une page encore vide : Kitsu attend sur un trait de craie.
fn add_advice(paper: &mut ChildSpawnerCommands, outfits: &OutfitArt, shelf: Shelf) {
    let (title, text) = advice(shelf);
    paper
        .spawn(block(Vec2::new(300.0, 250.0)))
        .with_children(|spot| {
            spot.spawn((Doll::default(), at(150.0, 236.0)))
                .with_children(|doll| spawn_doll(doll, outfits, 7.0));
            let line = sized(20.0, 236.0, Vec2::new(260.0, 4.0));
            spot.spawn((line, BackgroundColor(CHALK)));
        });
    paper.spawn((
        label(title, BIG, CREAM),
        Node {
            margin: UiRect::vertical(Val::Px(12.0)),
            ..default()
        },
    ));
    add_paragraph(paper, text, CHALK);
}

/// La carte choisie se souleve.
fn lift_cards(
    time: Res<Time>,
    selection: Res<Selection>,
    mut cards: Query<(&mut Card, &mut UiTransform)>,
) {
    let quick = 1.0 - (-18.0 * time.delta_secs()).exp();
    for (mut card, mut transform) in &mut cards {
        let wanted = f32::from(card.0 == selection.index);
        card.1 += (wanted - card.1) * quick;
        transform.scale = Vec2::splat(1.0 + 0.05 * card.1);
    }
}

/// Les outils se balancent a leur clou.
fn sway(clock: Single<&Clock, With<Room>>, mut tools: Query<(&Tool, &mut UiTransform)>) {
    for (&Tool(late), mut transform) in &mut tools {
        let angle = 0.06 * (clock.now * 1.5 + late).sin();
        let arm = TOOL.y * 3.0 / 2.0;
        transform.rotation = Rot2::radians(angle);
        transform.translation = Val2::px(-arm * angle.sin(), arm * (angle.cos() - 1.0));
    }
}

fn drop_news(
    mut commands: Commands,
    clock: Single<&Clock, With<Room>>,
    news: Query<(Entity, &News)>,
) {
    for (entity, news) in &news {
        if clock.now > news.0 {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_board_follows_the_chosen_button() {
        let list = Shelf::List(0);
        assert_eq!(subject(list, Shelf::Open(3)), Some(Shelf::Open(3)));
        assert_eq!(subject(list, Shelf::New), Some(Shelf::New));
        // "Retour" et les fleches ne changent rien.
        assert_eq!(subject(list, Shelf::Back), None);
        assert_eq!(subject(list, Shelf::List(1)), None);
        let originals = Shelf::Originals(0);
        assert_eq!(subject(originals, Shelf::Originals(1)), None);
        // Sur la fiche d'un niveau, c'est toujours lui.
        for page in [Shelf::Open(2), Shelf::AskDelete(2)] {
            assert_eq!(subject(page, Shelf::Back), Some(Shelf::Open(2)));
        }
        let empty = Shelf::Received(0);
        assert_eq!(first_subject(empty, &[]), empty);
        assert_eq!(first_subject(list, &[]), Shelf::New);
        assert_eq!(first_subject(list, &[Shelf::Open(9)]), Shelf::Open(9));
    }

    /// Les cartes et les boutons restent dans le cadre du tableau.
    #[test]
    fn everything_fits_on_the_cork() {
        let inside = CORK.size() - 2.0 * CORK_EDGE;
        let lines = (super::super::PAGE / ACROSS) as f32;
        let cards = Vec2::new(ACROSS as f32, lines) * (CARD + CARD_GAP) - CARD_GAP;
        assert!(cards.x <= inside.x && cards.y <= inside.y, "{cards}");
        assert!(6.0 * DEED.y + 5.0 * 9.0 <= inside.y);
        // L'image, son cadre et ses marges, puis le texte et ses interlignes.
        let picture = thumbnail::ROWS as f32 * BIG_CELL + 8.0 + 14.0;
        let text = 1.2 * (BIG + 3.0 * MEDIUM);
        let paper = BOARD.height() - 2.0 * PAPER_EDGE;
        assert!(picture + text + MAP + 12.0 <= paper);
        // Et une carte : son image, son nom, et le bord du bouton.
        assert!(thumbnail::ROWS as f32 * CELL + 1.2 * SMALL + 12.0 <= CARD.y);
    }
}
