//! Le carnet lui-meme, pose sur une couverture pres du feu : il s'ouvre, on
//! tourne ses pages, et les nouvelles s'ecrivent sous nos yeux.

use std::f32::consts::PI;

use super::*;
use crate::{
    achievements,
    editor::{self, icon_image},
    gamepad::{Icon, spawn_bars},
    menu::{Action, Selection, add_bare_button, add_image, add_sized_button},
    physics::step,
    results::{CREAM, Clock, How, SCREEN, add_ribbon, at, enter, overshoot, play, sized},
    scene::{open_decor, strip},
    sound::Sfx,
    ui::{BIG, MEDIUM, UiArt, label},
};

/// Les boutons.
const BEFORE: usize = 0;
const AFTER: usize = 1;
const BACK: usize = 2;

const PIXEL: f32 = 4.0;
const BOOK: Vec2 = Vec2::new(280.0, 119.0);
const BOOK_PLACE: Vec2 = Vec2::new(80.0, 187.0);
/// La moitie droite, sous la couverture.
const HALF: f32 = BOOK.x * PIXEL / 2.0;
/// Une page, et la place de celle de droite dans le livre.
const PAGE: Vec2 = Vec2::new(132.0, 107.0);
const RIGHT_PAGE: Vec2 = Vec2::new(140.0, 4.0);
/// Ce qu'on ecrit sur une page.
const WIDTH: f32 = 456.0;
const LINE: f32 = 25.0;
/// Les ajouts laissent la place de l'image collee.
const STICKER: f32 = 36.0;
const NOTE_GAP: f32 = 9.0;
/// La photo, dessinee plus finement que le livre.
const PHOTO: Vec2 = Vec2::new(232.0, 140.0);
const PHOTO_FRAMES: usize = 6;
const PHOTO_FPS: f32 = 6.0;
/// memoir_leaf.png depasse un peu au-dessus du livre.
const TURNS: usize = 8;
const RISE: f32 = 14.0;

const INK: Color = Color::srgb_u8(74, 46, 44);
const FADED: Color = Color::srgb_u8(134, 98, 80);
const ORANGE: Color = Color::srgb_u8(188, 78, 24);
const BLUE: Color = Color::srgb_u8(34, 84, 140);
const SCRAP: Color = Color::srgb_u8(252, 244, 224);
/// La ligne qui change avec ses choix, et l'image collee a cote.
const GREEN: Color = Color::srgb_u8(44, 104, 50);
const ECHO: &str = "first_level";
const VIOLET: Color = Color::srgb_u8(104, 52, 160);
/// L'herbe, au-dela de l'image sur les ecrans hauts.
const GRASS: Color = Color::srgb_u8(24, 32, 56);

/// Le carnet ferme arrive, puis il s'ouvre.
const OPENING: f32 = 0.5;
const OPEN_TIME: f32 = 0.6;
const READING: f32 = OPENING + OPEN_TIME;
const TURN: f32 = 0.45;
/// Lettres ecrites par seconde, sur une nouvelle page.
const WRITING: f32 = 75.0;

/// Les marques, dans l'ordre de memoir_marks.png.
const MARK: Vec2 = Vec2::new(11.0, 13.0);
const MARKS: usize = 6;
const MARK_STEP: f32 = 48.0;

/// Ses dessins : deux images chacun, le trait tremble.
const DOODLE: Vec2 = Vec2::new(44.0, 36.0);
const TAKES: usize = 2;
const DOODLE_FPS: f32 = 3.0;
const DOODLE_POP: f32 = 0.3;
/// Le temps entre deux gribouillages d'une nouvelle page.
const DOODLE_STEP: f32 = 0.45;
const CORNER_GAP: f32 = 10.0;
/// La largeur moyenne d'une lettre, un peu grande.
const LETTER: f32 = 9.9;

/// La page ouverte.
#[derive(Resource, Default, Clone, Copy, PartialEq)]
pub struct Open(usize);

impl Open {
    fn turn(&mut self, by: i32) {
        self.0 = self
            .0
            .saturating_add_signed(by as isize)
            .min(PAGES.len() - 1);
    }
}

/// Gauche, droite, L1 et R1 tournent les pages, d'ou qu'on soit. Haut et bas
/// vont sur "Fermer", et en reviennent. Rend le bouton choisi.
pub fn navigate(index: usize, open: &mut Open, right: i32, down: i32, turn: i32) -> usize {
    let by = (right + turn).signum();
    if by != 0 {
        open.turn(by);
        return if by > 0 { AFTER } else { BEFORE };
    }
    match (down != 0, index) {
        (false, _) => index,
        (true, BACK) => AFTER,
        (true, _) => BACK,
    }
}

/// La page qu'on tourne.
#[derive(Component)]
struct Book {
    page: usize,
    from: usize,
    turned: f32,
}

/// Un cote de cette page du carnet.
#[derive(Component)]
struct Side {
    page: usize,
    right: bool,
}

impl Book {
    fn is_turning(&self, now: f32) -> bool {
        self.from != self.page && now - self.turned < TURN
    }

    /// Depuis quand ce cote est decouvert. `None` : il ne se voit pas.
    fn age(&self, side: &Side, now: f32) -> Option<f32> {
        let turning = now - self.turned;
        if !self.is_turning(now) {
            // Le cote ou la page se pose n'apparait qu'a la fin.
            let landed = self.from != self.page && side.right != (self.page > self.from);
            let since = if landed { turning - TURN } else { turning };
            return (side.page == self.page && since >= 0.0).then_some(since);
        }
        // Dessous, la page suivante se decouvre ; en face, l'ancienne attend.
        if side.right == (self.page > self.from) {
            (side.page == self.page).then_some(turning)
        } else {
            (side.page == self.from).then_some(f32::MAX)
        }
    }
}

/// Le carnet entier, qui glisse au milieu en s'ouvrant.
#[derive(Component)]
struct Whole;
#[derive(Component)]
struct Cover;
/// La moitie gauche du livre : elle arrive avec la couverture.
#[derive(Component)]
struct LeftHalf;
#[derive(Component)]
struct TurningLeaf;
#[derive(Component)]
struct Photo;
#[derive(Component)]
struct Mark(usize);

/// Un texte qui commence a s'ecrire a `start`, a `pace` lettres par seconde.
#[derive(Component)]
struct Handwriting {
    text: String,
    start: f32,
    pace: f32,
}
/// La suite, invisible : les lignes ne bougent pas pendant qu'il s'ecrit.
#[derive(Component)]
struct Unwritten;
/// Un morceau qui apparait sur sa page a cet instant.
#[derive(Component)]
struct Stuck(f32);

/// Un gribouillage, qui surgit a cet instant.
#[derive(Component)]
struct Doodle {
    start: f32,
    flip: bool,
}
/// Un dessin, et sa premiere image.
#[derive(Component)]
struct Shaky(usize);

/// Les photos restent chargees tant que le carnet est ouvert.
#[derive(Resource)]
struct Album {
    /// Une par version de chaque page.
    photos: Vec<Vec<Handle<Image>>>,
    blank: Handle<Image>,
    sealed: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
    doodles: ImageNode,
}

pub struct BookPlugin;

impl Plugin for BookPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Open>()
            .add_systems(OnEnter(AppState::Memoir), spawn_book)
            .add_systems(
                Update,
                (
                    turn_page, fill_pages, open_cover, show_pages, write, scribble, decorate,
                )
                    .chain()
                    .before(play)
                    .run_if(in_state(AppState::Memoir)),
            )
            .add_systems(OnExit(AppState::Memoir), |mut commands: Commands| {
                commands.remove_resource::<Album>();
            });
    }
}

/// La premiere page a lire, ou celle qu'on regardait.
fn first_page(memoir: &Memoir, edition: impl Fn(&Page) -> (usize, usize)) -> usize {
    let new = PAGES
        .iter()
        .position(|page| memoir.is_new(page, edition(page)));
    let last = || PAGES.iter().position(|page| page.id == memoir.last);
    new.or_else(last).unwrap_or(0)
}

fn spawn_book(
    mut commands: Commands,
    (ui, assets): (Res<UiArt>, Res<AssetServer>),
    memoir: Res<Memoir>,
    past: Past,
    mut open: ResMut<Open>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    commands.insert_resource(Selection::at(AFTER));
    open.0 = past.look(&memoir, |life| {
        first_page(&memoir, |page| page.edition(life))
    });
    let photo = |name: &str| assets.load(format!("memoir/{name}.png"));
    let size = PHOTO.as_uvec2();
    let layout = TextureAtlasLayout::from_grid(size, 1, PHOTO_FRAMES as u32, None, None);
    commands.insert_resource(Album {
        photos: PAGES
            .iter()
            .map(|page| page.photos().iter().map(|name| photo(name)).collect())
            .collect(),
        blank: photo("blank"),
        sealed: photo("sealed"),
        layout: layouts.add(layout),
        doodles: strip(
            &assets,
            &mut layouts,
            "memoir_doodles",
            DOODLE.as_uvec2(),
            ARTS * TAKES,
        ),
    });
    let image = |name: &str| ImageNode::new(assets.load(format!("ui/{name}.png")));
    let size = UVec2::new(BOOK.x as u32, (BOOK.y + RISE) as u32);
    let leaf = strip(&assets, &mut layouts, "memoir_leaf", size, TURNS);
    let marks = strip(
        &assets,
        &mut layouts,
        "memoir_marks",
        MARK.as_uvec2(),
        MARKS,
    );
    let marker = Book {
        page: open.0,
        from: open.0,
        turned: READING,
    };
    open_decor(&mut commands, AppState::Memoir, marker, GRASS, |screen| {
        let size = Vec2::new(640.0, 180.0) * PIXEL;
        let place = Vec2::new((SCREEN.x - size.x) / 2.0, SCREEN.y - size.y);
        screen.spawn((image("memoir_camp"), sized(place.x, place.y, size)));
        let title = tr("Carnet de souvenirs", "Memory book");
        add_ribbon(screen, image("ribbon"), title, 0.05);
        add_count(screen, &memoir);
        add_marks(screen, &marks);
        screen
            .spawn((
                sized(BOOK_PLACE.x, BOOK_PLACE.y, BOOK * PIXEL),
                enter(0.05, How::Slide(Vec2::Y * 560.0)),
            ))
            .with_children(|place| {
                place
                    .spawn((Whole, sized(0.0, 0.0, BOOK * PIXEL)))
                    .with_children(|book| {
                        let half = Vec2::new(BOOK.x / 2.0, BOOK.y);
                        let part = |left: f32| {
                            let corner = Vec2::X * left;
                            let rect = Rect::from_corners(corner, corner + half);
                            let picture = image("memoir_book").with_rect(rect);
                            (picture, sized(left * PIXEL, 0.0, half * PIXEL))
                        };
                        book.spawn((LeftHalf, part(0.0), Visibility::Hidden));
                        book.spawn(part(half.x));
                        book.spawn((
                            TurningLeaf,
                            leaf,
                            ZIndex(1),
                            sized(0.0, -RISE * PIXEL, Vec2::new(BOOK.x, BOOK.y + RISE) * PIXEL),
                            Visibility::Hidden,
                            Pickable::IGNORE,
                        ));
                        book.spawn((
                            Cover,
                            image("memoir_cover"),
                            ZIndex(2),
                            sized(HALF, 0.0, half * PIXEL),
                        ));
                    });
            });
        add_arrows(screen, &ui);
        screen
            .spawn((at(24.0, 24.0), enter(0.15, How::Slide(Vec2::NEG_X * 260.0))))
            .with_children(|place| {
                let (text, size) = (tr("Fermer", "Close"), Vec2::new(210.0, 52.0));
                let mut button = add_sized_button(place, &ui, BACK, text, Action::Back, size);
                add_image(&mut button, icon_image(&ui, editor::BACK, 24.0));
            });
        add_help(screen, &ui);
    });
}

/// Une fleche de chaque cote du carnet.
fn add_arrows(screen: &mut ChildSpawnerCommands, ui: &UiArt) {
    let size = Vec2::new(56.0, 72.0);
    for (index, by, left) in [(BEFORE, -1, 14.0), (AFTER, 1, SCREEN.x - 14.0 - size.x)] {
        screen
            .spawn((at(left, 389.0), enter(0.6, How::Pop)))
            .with_children(|place| {
                add_bare_button(place, ui, index, Action::Leaf(by), size).with_children(|button| {
                    let turned = Vec2::new(by as f32, 1.0);
                    button
                        .spawn((
                            Node::default(),
                            UiTransform::from_scale(turned),
                            Pickable::IGNORE,
                        ))
                        .with_child(icon_image(ui, editor::NEXT, 32.0));
                });
            });
    }
}

fn add_help(screen: &mut ChildSpawnerCommands, ui: &UiArt) {
    let turn = tr("Tourner la page", "Turn the page");
    let close = tr("Fermer", "Close");
    let shoulders = [GamepadButton::LeftTrigger, GamepadButton::RightTrigger];
    let arrows = [KeyCode::ArrowLeft, KeyCode::ArrowRight];
    let pad = vec![
        (shoulders.map(Icon::pad).into(), turn),
        (vec![Icon::pad(GamepadButton::East)], close),
    ];
    let keys = vec![
        (arrows.map(Icon::key).into(), turn),
        (vec![Icon::key(KeyCode::Escape)], close),
    ];
    spawn_bars(screen, ui, pad, keys);
}

/// Combien de pages sont ecrites, sans dire combien restent secretes.
fn add_count(screen: &mut ChildSpawnerCommands, memoir: &Memoir) {
    let written = |secret: bool| {
        let pages = PAGES.iter().filter(|page| page.is_secret() == secret);
        pages.filter(|page| memoir.has(page)).count()
    };
    let worlds = PAGES.iter().filter(|page| !page.is_secret()).count();
    let mut text = format!("{} / {worlds} pages", written(false));
    if written(true) > 0 {
        text = format!("{text}\n+ {} {}", written(true), tr("en secret", "secret"));
    }
    screen
        .spawn((
            Node {
                right: Val::Px(28.0),
                left: Val::Auto,
                ..at(0.0, 30.0)
            },
            enter(0.15, How::Slide(Vec2::X * 260.0)),
        ))
        .with_child((
            label(&text, MEDIUM, CREAM),
            TextLayout::justify(Justify::Right),
        ));
}

/// Une petite marque par page, au-dessus du carnet : un clic y va.
fn add_marks(screen: &mut ChildSpawnerCommands, marks: &ImageNode) {
    let size = MARK * 3.0;
    screen
        .spawn((
            Node {
                width: Val::Px(SCREEN.x),
                justify_content: JustifyContent::Center,
                ..at(0.0, 145.0)
            },
            enter(0.3, How::Slide(Vec2::NEG_Y * 60.0)),
        ))
        .with_children(|line| {
            for index in 0..PAGES.len() {
                // Les pages secretes sont un peu a l'ecart.
                let first = index > 0 && PAGES[index].is_secret() != PAGES[index - 1].is_secret();
                line.spawn(Node {
                    width: Val::Px(MARK_STEP),
                    height: Val::Px(size.y),
                    justify_content: JustifyContent::Center,
                    margin: UiRect::left(Val::Px(if first { 20.0 } else { 0.0 })),
                    ..default()
                })
                .with_child((
                    Mark(index),
                    marks.clone(),
                    Node {
                        width: Val::Px(size.x),
                        height: Val::Px(size.y),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .observe(move |_: On<PointerClick>, mut open: ResMut<Open>| open.0 = index);
            }
        });
}

/// Les fleches, les marques et le clavier changent la page ouverte.
fn turn_page(
    time: Res<Time>,
    mut actions: MessageReader<Action>,
    mut open: ResMut<Open>,
    book: Single<(&mut Clock, &mut Book)>,
    mut sfx: MessageWriter<Sfx>,
) {
    let (mut clock, mut book) = book.into_inner();
    let before = clock.now;
    clock.now += step(&time);
    if (before..clock.now).contains(&OPENING) {
        sfx.write(Sfx::Memories);
    }
    for action in actions.read() {
        if let Action::Leaf(by) = action {
            open.turn(i32::from(*by));
        }
    }
    // Pas avant qu'il soit ouvert, ni pendant qu'une page tourne.
    if open.0 != book.page && clock.now >= READING && !book.is_turning(clock.now) {
        book.from = book.page;
        book.page = open.0;
        book.turned = clock.now;
        sfx.write(Sfx::Page);
    }
}

/// Ecrit la page qui arrive, et arrache celles qu'on ne voit plus.
#[allow(clippy::too_many_arguments)]
fn fill_pages(
    mut commands: Commands,
    book: Single<(&Clock, &Book)>,
    whole: Single<Entity, With<Whole>>,
    sides: Query<(Entity, &Side)>,
    album: Res<Album>,
    assets: Res<AssetServer>,
    mut memoir: ResMut<Memoir>,
    past: Past,
) {
    let (clock, book) = *book;
    for (entity, side) in &sides {
        if side.page != book.page && (side.page != book.from || !book.is_turning(clock.now)) {
            commands.entity(entity).despawn();
        }
    }
    if sides.iter().any(|(_, side)| side.page == book.page) {
        return;
    }
    let page = &PAGES[book.page];
    let sheet = past.look(&memoir, |life| {
        let edition = page.edition(life);
        Sheet {
            index: book.page,
            title: page.title(&past.levels),
            date: page.date(),
            written: memoir.has(page),
            face: page.face(life),
            new: memoir.is_new(page, edition),
            changed: !memoir.knows(page, edition.1),
            edition,
            read: memoir.read.get(page.id).copied(),
            story: page.story(life),
            notes: page.notes(life),
            echo: page.echo(life),
        }
    });
    commands.entity(*whole).with_children(|whole| {
        add_side(whole, book.page, false, |side| {
            add_photo(side, &sheet, &album);
        });
        add_side(whole, book.page, true, |side| {
            add_story(side, &sheet, &assets, &album);
        });
    });
    memoir.last = page.id.into();
    if sheet.written {
        memoir.keep_read(page, sheet.edition);
    }
}

/// Ce que montre une page.
struct Sheet {
    index: usize,
    title: String,
    date: String,
    written: bool,
    /// Laquelle de ses photos.
    face: usize,
    new: bool,
    /// Sa ligne, ou toute la page, n'est plus la meme.
    changed: bool,
    edition: (usize, usize),
    /// Combien d'ajouts il y avait la derniere fois.
    read: Option<usize>,
    story: String,
    notes: Vec<(&'static str, &'static str)>,
    /// La ligne qui change avec ses choix.
    echo: Option<String>,
}

impl Sheet {
    /// Une page deja lue est ecrite d'avance.
    fn fresh(&self) -> bool {
        let living = matches!(PAGES[self.index].about, About::Living { .. });
        self.read.is_none() || living && self.changed
    }

    /// Tout ce qui vient sous le recit.
    fn below(&self) -> impl Iterator<Item = &str> {
        let notes = self.notes.iter().map(|(_, text)| *text);
        notes.chain(self.echo.as_deref())
    }

    /// Quand il a fini d'ecrire, avant ses dessins.
    fn finished(&self) -> f32 {
        if !self.fresh() {
            return 0.1;
        }
        let texts = [self.date.as_str(), self.story.as_str()];
        FIRST_WORD
            + texts
                .into_iter()
                .chain(self.below())
                .map(writing_time)
                .sum::<f32>()
    }

    /// Ce qu'il reste de blanc en bas de la page de droite, en comptant large.
    fn room(&self) -> f32 {
        PAGE.y * PIXEL - 36.0 - text_height(&self.story, self.below())
    }
}

/// Le debut de l'ecriture, une fois la page posee.
const FIRST_WORD: f32 = 0.35;

fn writing_time(text: &str) -> f32 {
    text.chars().count() as f32 / WRITING + 0.2
}

/// La hauteur de la date, du recit et de ses ajouts, en comptant large.
fn text_height<'a>(story: &str, notes: impl Iterator<Item = &'a str>) -> f32 {
    let height = |text: &str, width: f32| {
        let most = (width / LETTER) as usize;
        let (mut lines, mut long) = (1, 0);
        for word in text.split_whitespace() {
            let letters = word.chars().count();
            if long + letters > most {
                (lines, long) = (lines + 1, 0);
            }
            long += letters + 1;
        }
        lines as f32 * LINE
    };
    let notes = notes.map(|note| NOTE_GAP + height(note, WIDTH - STICKER - 12.0).max(STICKER));
    LINE + 16.0 + height(story, WIDTH) + notes.sum::<f32>()
}

fn add_side(
    book: &mut ChildSpawnerCommands,
    page: usize,
    right: bool,
    content: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let size = PAGE * PIXEL;
    let left = if right {
        RIGHT_PAGE.x * PIXEL + 38.0
    } else {
        8.0 * PIXEL + (size.x - PHOTO.x * 2.0) / 2.0
    };
    let width = if right { WIDTH } else { PHOTO.x * 2.0 };
    book.spawn((
        Side { page, right },
        Node {
            flex_direction: FlexDirection::Column,
            display: Display::None,
            ..sized(
                left,
                RIGHT_PAGE.y * PIXEL + 20.0,
                Vec2::new(width, size.y - 36.0),
            )
        },
    ))
    .with_children(content);
}

/// A gauche : son nom, la photo, et le numero de la page.
fn add_photo(side: &mut ChildSpawnerCommands, sheet: &Sheet, album: &Album) {
    let page = &PAGES[sheet.index];
    let centered = |height: f32| Node {
        height: Val::Px(height),
        flex_shrink: 0.0,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };
    let title = match (sheet.written, page.is_secret()) {
        (true, _) => sheet.title.as_str(),
        (false, false) => tr("Bientôt…", "Soon…"),
        (false, true) => "???",
    };
    let color = match (sheet.written, page.is_secret()) {
        (false, _) => FADED,
        (true, false) => ORANGE,
        (true, true) => VIOLET,
    };
    side.spawn((Stuck(0.0), centered(52.0)))
        .with_child(label(title, BIG, color));
    let size = PHOTO * 2.0;
    let node = Node {
        width: Val::Px(size.x),
        height: Val::Px(size.y),
        flex_shrink: 0.0,
        ..default()
    };
    if sheet.written {
        let atlas = TextureAtlas::from(album.layout.clone());
        let photo = album.photos[sheet.index][sheet.face].clone();
        side.spawn((
            Photo,
            Stuck(0.08),
            ImageNode::from_atlas_image(photo, atlas),
            node,
        ))
        .with_children(|photo| {
            let mut start = sheet.finished();
            for one in page.scribbles {
                add_scribble(photo, one, start, album);
                start += if sheet.fresh() { DOODLE_STEP } else { 0.0 };
            }
        });
    } else {
        let image = if page.is_secret() {
            &album.sealed
        } else {
            &album.blank
        };
        side.spawn((Stuck(0.08), ImageNode::new(image.clone()), node));
    }
    let number = format!("- {} -", sheet.index + 1);
    side.spawn((
        Stuck(0.0),
        Node {
            margin: UiRect::top(Val::Px(14.0)),
            ..centered(28.0)
        },
    ))
    .with_child(label(&number, MEDIUM, FADED));
}

/// A droite : ce qu'il raconte, puis ses ajouts.
fn add_story(side: &mut ChildSpawnerCommands, sheet: &Sheet, assets: &AssetServer, album: &Album) {
    let page = &PAGES[sheet.index];
    if !sheet.written {
        let text = if page.is_secret() {
            tr(
                "Ces deux pages sont collées. On dirait qu'elles gardent quelque chose…",
                "These two pages are stuck together. They seem to be hiding something…",
            )
        } else {
            tr(
                "Cette page est encore blanche. Kitsu l'écrira quand il aura fini ce monde.",
                "This page is still blank. Kitsu will write it once this world is finished.",
            )
        };
        side.spawn((
            Node {
                margin: UiRect::top(Val::Px(130.0)),
                ..default()
            },
            children![handwriting(text, 0.1, f32::MAX, FADED)],
        ));
        return;
    }
    // Sur une page deja lue, seuls les nouveaux ajouts s'ecrivent.
    let fresh = sheet.fresh();
    let (mut start, pace) = if fresh {
        (FIRST_WORD, WRITING)
    } else {
        (0.05, f32::MAX)
    };
    side.spawn((
        Node {
            flex_shrink: 0.0,
            height: Val::Px(LINE),
            justify_content: JustifyContent::End,
            ..default()
        },
        children![handwriting(&sheet.date, start, pace, FADED)],
    ));
    if fresh {
        start += writing_time(&sheet.date);
    }
    side.spawn((
        Node {
            flex_shrink: 0.0,
            margin: UiRect::vertical(Val::Px(8.0)),
            ..default()
        },
        children![handwriting(&sheet.story, start, pace, INK)],
    ));
    if fresh {
        start += writing_time(&sheet.story);
    }
    let known = sheet.read.unwrap_or(0);
    let notes = sheet.notes.iter().enumerate().map(|(rank, &(icon, text))| {
        // Combien d'ajouts sont nouveaux ; les anciens sont peut-etre apres eux.
        let color = if icon == "medals" { ORANGE } else { BLUE };
        (icon, text, color, sheet.new && (fresh || rank >= known))
    });
    let echo = sheet.echo.as_deref();
    let echo = echo.map(|text| (ECHO, text, GREEN, sheet.changed));
    for (icon, text, color, new) in notes.chain(echo) {
        let pace = if new { WRITING } else { f32::MAX };
        side.spawn(Node {
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            column_gap: Val::Px(12.0),
            margin: UiRect::top(Val::Px(NOTE_GAP)),
            ..default()
        })
        .with_children(|row| {
            let index = achievements::rank(icon).unwrap_or(0);
            let corner = Vec2::new(index as f32 * 48.0, 0.0);
            let rect = Rect::from_corners(corner, corner + 48.0);
            row.spawn((
                Stuck(start),
                ImageNode::new(assets.load("ui/achievements.png")).with_rect(rect),
                Node {
                    width: Val::Px(STICKER),
                    height: Val::Px(STICKER),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            row.spawn(handwriting(text, start, pace, color));
        });
        if new {
            start += writing_time(text);
        }
    }
    let size = DOODLE * 2.0;
    if let Some((art, (french, english))) = page.corner
        && sheet.room() >= size.y + CORNER_GAP
    {
        // Apres les gribouillages de la photo.
        if fresh {
            start += DOODLE_STEP * page.scribbles.len() as f32;
        }
        side.spawn(Node {
            position_type: PositionType::Absolute,
            right: Val::Px(0.0),
            bottom: Val::Px(0.0),
            align_items: AlignItems::Center,
            column_gap: Val::Px(12.0),
            ..default()
        })
        .with_children(|row| {
            let pace = if fresh { WRITING } else { f32::MAX };
            row.spawn(handwriting(
                tr(french, english),
                start + DOODLE_POP,
                pace,
                FADED,
            ));
            let node = Node {
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                flex_shrink: 0.0,
                ..default()
            };
            let look = doodle(art as usize, start, false, 0.0, album);
            row.spawn((look, node));
        });
    }
}

fn doodle(art: usize, start: f32, flip: bool, turn: f32, album: &Album) -> impl Bundle + use<> {
    (
        Doodle { start, flip },
        Stuck(start),
        Shaky(art * TAKES),
        album.doodles.clone(),
        UiTransform::from_rotation(Rot2::degrees(turn)),
    )
}

/// Un mot ou un dessin sur la photo, autour de sa place.
fn add_scribble(
    photo: &mut ChildSpawnerCommands,
    &Scribble { ref what, at, turn }: &Scribble,
    start: f32,
    album: &Album,
) {
    let size = DOODLE * 2.0;
    let place = Vec2::from(at) * 2.0;
    let (art, flip) = match *what {
        Scrawl::Art(art) => (art, false),
        Scrawl::Mirror(art) => (art, true),
        Scrawl::Words((french, english)) => {
            let wide = Vec2::new(260.0, 32.0);
            let corner = place - wide / 2.0;
            photo
                .spawn((
                    Doodle { start, flip: false },
                    Stuck(start),
                    UiTransform::from_rotation(Rot2::degrees(turn)),
                    Node {
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..sized(corner.x, corner.y, wide)
                    },
                ))
                .with_children(|place| {
                    // Un bout de papier, pour se lire sur toutes les photos.
                    place.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(SCRAP),
                        BoxShadow::new(
                            INK.with_alpha(0.5),
                            Val::Px(2.0),
                            Val::Px(3.0),
                            Val::ZERO,
                            Val::ZERO,
                        ),
                        children![label(tr(french, english), MEDIUM, INK)],
                    ));
                });
            return;
        }
    };
    let corner = place - size / 2.0;
    let look = doodle(art as usize, start, flip, turn, album);
    photo.spawn((look, sized(corner.x, corner.y, size)));
}

fn handwriting(text: &str, start: f32, pace: f32, color: Color) -> impl Bundle + use<> {
    (
        Handwriting {
            text: text.into(),
            start,
            pace,
        },
        label("", MEDIUM, color),
        bevy::text::LineHeight::Px(LINE),
        children![(
            Unwritten,
            TextSpan::new(text),
            TextFont {
                font_size: FontSize::Px(MEDIUM),
                ..default()
            },
            bevy::text::LineHeight::Px(LINE),
            TextColor(Color::NONE),
        )],
    )
}

/// La couverture au cours de l'ouverture : sa largeur, et si elle est encore a
/// droite.
fn hinge(now: f32) -> (f32, bool) {
    let t = ((now - OPENING) / OPEN_TIME).clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    ((t * PI).cos().abs(), t < 0.5)
}

/// Ferme, il est au milieu de l'ecran ; il glisse a sa place en s'ouvrant.
#[allow(clippy::type_complexity)]
fn open_cover(
    clock: Single<&Clock, With<Book>>,
    mut whole: Single<&mut UiTransform, With<Whole>>,
    cover: Single<
        (&mut UiTransform, &mut ImageNode, &mut Visibility),
        (With<Cover>, Without<Whole>),
    >,
    left: Single<
        (&mut UiTransform, &mut ImageNode, &mut Visibility),
        (With<LeftHalf>, Without<Whole>, Without<Cover>),
    >,
) {
    let (width, on_right) = hinge(clock.now);
    let part = if on_right { 1.0 - width } else { 1.0 + width } / 2.0;
    whole.translation = Val2::px(-HALF / 2.0 * (1.0 - part), 0.0);
    let light = 0.6 + 0.4 * width;
    // Elles restent toutes les deux accrochees a la reliure.
    for ((mut transform, mut image, mut visibility), shown, way) in [
        (cover.into_inner(), on_right, -1.0),
        (left.into_inner(), !on_right, 1.0),
    ] {
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        transform.scale = Vec2::new(width, 1.0);
        transform.translation = Val2::px(way * HALF / 2.0 * (1.0 - width), 0.0);
        image.color = Color::srgb(light, light, light);
    }
}

/// L'image de la page qui tourne, a cet instant.
fn leaf_frame(turning: f32, forward: bool) -> usize {
    let frame = ((turning / TURN * TURNS as f32) as usize).min(TURNS - 1);
    if forward { frame } else { TURNS - 1 - frame }
}

fn show_pages(
    book: Single<(&Clock, &Book)>,
    mut sides: Query<(&Side, &mut Node)>,
    leaf: Single<(&mut ImageNode, &mut Visibility), With<TurningLeaf>>,
) {
    let (clock, book) = *book;
    for (side, mut node) in &mut sides {
        let display = if book.age(side, clock.now).is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    let (mut image, mut visibility) = leaf.into_inner();
    if !book.is_turning(clock.now) {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    let frame = leaf_frame(clock.now - book.turned, book.page > book.from);
    if let Some(atlas) = &mut image.texture_atlas
        && atlas.index != frame
    {
        atlas.index = frame;
    }
}

/// Les premieres lettres, et les autres.
fn cut(text: &str, count: usize) -> (&str, &str) {
    let at = text
        .char_indices()
        .nth(count)
        .map_or(text.len(), |(i, _)| i);
    text.split_at(at)
}

fn write(
    book: Single<(&Clock, &Book)>,
    sides: Query<&Side>,
    parents: Query<&ChildOf>,
    mut texts: Query<(Entity, &Handwriting, &mut Text, &Children)>,
    mut rests: Query<&mut TextSpan, With<Unwritten>>,
    mut stuck: Query<(Entity, &Stuck, &mut Visibility)>,
) {
    let (clock, book) = *book;
    let age = |entity: Entity| {
        let mut above = parents.iter_ancestors(entity);
        let side = above.find_map(|parent| sides.get(parent).ok())?;
        book.age(side, clock.now)
    };
    for (entity, hand, mut text, children) in &mut texts {
        let since = age(entity).unwrap_or(-1.0) - hand.start;
        let count = if since < 0.0 {
            0
        } else {
            (since * hand.pace) as usize
        };
        let (done, rest) = cut(&hand.text, count);
        if text.0 != done {
            text.0 = done.into();
        }
        for &child in children {
            if let Ok(mut span) = rests.get_mut(child)
                && span.0 != rest
            {
                span.0 = rest.into();
            }
        }
    }
    for (entity, &Stuck(start), mut visibility) in &mut stuck {
        let shown = age(entity).is_some_and(|age| age >= start);
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Les gribouillages surgissent, puis leur trait tremble.
fn scribble(
    book: Single<(&Clock, &Book)>,
    sides: Query<&Side>,
    parents: Query<&ChildOf>,
    mut doodles: Query<(Entity, &Doodle, &mut UiTransform)>,
    mut shaky: Query<(&Shaky, &mut ImageNode)>,
) {
    let (clock, book) = *book;
    for (entity, doodle, mut transform) in &mut doodles {
        let mut above = parents.iter_ancestors(entity);
        let side = above.find_map(|parent| sides.get(parent).ok());
        let age = side
            .and_then(|side| book.age(side, clock.now))
            .unwrap_or(0.0);
        let size = overshoot((age - doodle.start) / DOODLE_POP);
        let way = if doodle.flip { -1.0 } else { 1.0 };
        transform.scale = Vec2::new(way * size, size);
    }
    let take = (clock.now * DOODLE_FPS) as usize % TAKES;
    for (&Shaky(first), mut image) in &mut shaky {
        if let Some(atlas) = &mut image.texture_atlas
            && atlas.index != first + take
        {
            atlas.index = first + take;
        }
    }
}

/// L'image de la marque de cette page.
fn mark(page: &Page, written: bool, new: bool) -> usize {
    match (page.is_secret(), written, new) {
        (false, false, _) => 0,
        (false, true, false) => 1,
        (false, true, true) => 2,
        (true, false, _) => 3,
        (true, true, false) => 4,
        (true, true, true) => 5,
    }
}

/// Les photos bougent, et la marque de la page ouverte est plus grande.
fn decorate(
    time: Res<Time>,
    book: Single<(&Clock, &Book)>,
    memoir: Res<Memoir>,
    past: Past,
    mut photos: Query<&mut ImageNode, With<Photo>>,
    mut marks: Query<(&Mark, &mut ImageNode, &mut UiTransform), Without<Photo>>,
) {
    let (clock, book) = *book;
    let frame = (clock.now * PHOTO_FPS) as usize % PHOTO_FRAMES;
    for mut photo in &mut photos {
        if let Some(atlas) = &mut photo.texture_atlas
            && atlas.index != frame
        {
            atlas.index = frame;
        }
    }
    let quick = 1.0 - (-18.0 * time.delta_secs()).exp();
    past.look(&memoir, |life| {
        for (&Mark(index), mut image, mut transform) in &mut marks {
            let page = &PAGES[index];
            let new = memoir.is_new(page, page.edition(life));
            let wanted = mark(page, memoir.has(page), new);
            if let Some(atlas) = &mut image.texture_atlas
                && atlas.index != wanted
            {
                atlas.index = wanted;
            }
            let hop = if new {
                4.0 * (clock.now * 4.0 + index as f32).sin().max(0.0)
            } else {
                0.0
            };
            let size = if index == book.page { 1.34 } else { 0.9 };
            let size = transform.scale.x + (size - transform.scale.x) * quick;
            transform.scale = Vec2::splat(size);
            transform.translation = Val2::px(0.0, -hop);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_turn_from_anywhere() {
        let mut open = Open(0);
        assert_eq!((navigate(AFTER, &mut open, 1, 0, 0), open.0), (AFTER, 1));
        assert_eq!((navigate(BACK, &mut open, 0, 0, 1), open.0), (AFTER, 2));
        assert_eq!((navigate(AFTER, &mut open, -1, 0, 0), open.0), (BEFORE, 1));
        // Haut et bas : "Fermer", puis retour, sans tourner.
        assert_eq!(navigate(BEFORE, &mut open, 0, 1, 0), BACK);
        assert_eq!((navigate(BACK, &mut open, 0, -1, 0), open.0), (AFTER, 1));
        // Le carnet s'arrete a la premiere et a la derniere page.
        for _ in 0..PAGES.len() + 3 {
            navigate(AFTER, &mut open, 1, 0, 0);
        }
        assert_eq!(open.0, PAGES.len() - 1);
        for _ in 0..PAGES.len() + 3 {
            navigate(AFTER, &mut open, 0, 0, -1);
        }
        assert_eq!(open.0, 0);
    }

    #[test]
    fn a_turning_page_hides_what_it_should() {
        let side = |page, right| Side { page, right };
        for (from, to, uncovered) in [(2, 3, true), (3, 2, false)] {
            let book = Book {
                page: to,
                from,
                turned: 1.0,
            };
            let during = 1.0 + TURN / 2.0;
            let seen = |page, right, now| book.age(&side(page, right), now).is_some();
            assert!(seen(to, uncovered, during) && !seen(to, !uncovered, during));
            assert!(seen(from, !uncovered, during) && !seen(from, uncovered, during));
            let after = 1.0 + TURN * 1.01;
            assert!([true, false].iter().all(|&right| seen(to, right, after)));
            assert!([true, false].iter().all(|&right| !seen(from, right, after)));
            assert_eq!(leaf_frame(0.0, to > from) == 0, to > from);
        }
        // Au debut, il est ferme : rien ne se lit avant qu'il soit ouvert.
        let book = Book {
            page: 0,
            from: 0,
            turned: READING,
        };
        assert!(book.age(&side(0, true), READING - 0.1).is_none());
        assert_eq!(hinge(0.0), (1.0, true));
        assert_eq!((hinge(READING).0, hinge(READING).1), (1.0, false));
    }

    #[test]
    fn it_opens_where_there_is_something_to_read() {
        let mut memoir = Memoir::default();
        let same = |_: &Page| (0, 0);
        assert_eq!(first_page(&memoir, same), 0);
        memoir.write(PAGES[..4].iter());
        for page in &PAGES[..3] {
            memoir.read.insert(page.id.into(), 0);
        }
        memoir.last = "hills".into();
        assert_eq!(first_page(&memoir, same), 3);
        memoir.read.insert("desert".into(), 0);
        assert_eq!(first_page(&memoir, same), 1);
        // Un ajout sur une page deja lue.
        let note = |page: &Page| (usize::from(page.id == "cave"), 0);
        assert_eq!(first_page(&memoir, note), 2);
        // Ou une ligne qui a change.
        let echo = |page: &Page| (0, usize::from(page.id == "meadow"));
        assert_eq!(first_page(&memoir, echo), 0);
    }

    /// Meme avec tous les ajouts, en comptant large.
    #[test]
    fn every_text_fits() {
        let room = PAGE.y * PIXEL - 36.0;
        for page in &PAGES {
            for english in [false, true] {
                let words = |words: Words| if english { words.1 } else { words.0 };
                for &mood in page.moods {
                    let mut story = format!("{} {}", words(mood), words(page.body));
                    for (word, number) in [
                        ("{n}", "128"),
                        ("{unhurt}", "15"),
                        ("{hard}", "15"),
                        ("{complete}", "15"),
                    ] {
                        story = story.replace(word, number);
                    }
                    assert!(!story.contains('{'), "{story}");
                    let echoes = match page.about {
                        About::World(level) => echo::every_line(level, english),
                        _ => vec![String::new()],
                    };
                    for echo in &echoes {
                        let notes = page.notes.iter().map(|note| words(note.text));
                        let echo = Some(echo.as_str()).filter(|echo| !echo.is_empty());
                        let high = text_height(&story, notes.chain(echo));
                        let id = page.id;
                        assert!(high <= room, "{id} : {high} sur {room}, {echo:?}");
                    }
                    // Sans ajout, son dessin a toujours sa place.
                    let bare = text_height(&story, std::iter::empty());
                    let corner = DOODLE.y * 2.0 + CORNER_GAP;
                    assert!(
                        page.corner.is_none() || bare + corner <= room,
                        "{}",
                        page.id
                    );
                }
            }
        }
    }

    #[test]
    fn the_images_match() {
        let size = |name: &str| {
            let png = std::fs::read(format!("assets/{name}.png")).unwrap();
            [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()))
        };
        let photo = PHOTO.as_uvec2();
        for page in &PAGES {
            for one in page.scribbles {
                let place = Vec2::from(one.at);
                assert!(place.cmpgt(Vec2::ZERO).all() && place.cmplt(PHOTO).all());
            }
            let sheet = [photo.x, photo.y * PHOTO_FRAMES as u32];
            for name in page.photos() {
                assert_eq!(size(&format!("memoir/{name}")), sheet, "{name}");
            }
        }
        for name in ["memoir/blank", "memoir/sealed"] {
            assert_eq!(size(name), [photo.x, photo.y]);
        }
        assert_eq!(size("ui/memoir_book"), [BOOK.x as u32, BOOK.y as u32]);
        assert_eq!(size("ui/memoir_cover"), [BOOK.x as u32 / 2, BOOK.y as u32]);
        let leaf = [
            (BOOK.x as u32 + 2) * TURNS as u32,
            (BOOK.y + RISE) as u32 + 2,
        ];
        assert_eq!(size("ui/memoir_leaf"), leaf);
        let marks = [(MARK.x as u32 + 2) * MARKS as u32, MARK.y as u32 + 2];
        assert_eq!(size("ui/memoir_marks"), marks);
        let doodles = DOODLE.as_uvec2() + 2;
        let doodles = [doodles.x * (ARTS * TAKES) as u32, doodles.y];
        assert_eq!(size("ui/memoir_doodles"), doodles);
        assert!(MARK_STEP * PAGES.len() as f32 + 20.0 <= SCREEN.x);
    }
}
