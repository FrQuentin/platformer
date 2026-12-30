//! L'accueil : le logo tombe lettre par lettre, et des planches de bois menent
//! aux autres ecrans, devant la maison de Kitsu (voir scenery.rs). Le logo et les
//! icones viennent de generate_home.py, le reste de generate_menu.py.

use bevy::prelude::*;

use crate::{
    achievements::Progress,
    art::Art,
    editor::{self, icon_image},
    gamepad::spawn_menu_bar,
    lang::tr,
    level::Levels,
    medal::{Medals, PER_LEVEL},
    memoir::{Memoir, Past},
    menu::{Action, AppState, Hovered, Selection},
    pause::add_news,
    physics::step as tick,
    players::{self, Choice},
    results::{CREAM, Clock, GOLD, How, SCREEN, at, enter, play, sized},
    save::Save,
    select::{current_level, preview},
    settings::Settings,
    shop::OutfitArt,
    splash::Splash,
    times::BestTimes,
    title::Floating,
    ui::{BAR_PADDING, BIG, MEDIUM, MenuButton, SMALL, UiArt, label, pad_bar},
};

mod scenery;

use scenery::{Mood, add_scenery};

const INK: Color = Color::srgb(0.14, 0.10, 0.16);
const BROWN: Color = Color::srgb(0.42, 0.30, 0.30);

pub const LETTER: UVec2 = UVec2::new(30, 46);
pub const LETTERS: usize = 5;
pub const TAIL: UVec2 = UVec2::new(36, 40);
pub const TAIL_FRAMES: usize = 6;
const ICON: UVec2 = UVec2::splat(24);
const GLINT_FRAMES: usize = 4;

/// Les planches, et ou elles sont.
const LEFT: f32 = 60.0;
const TOP: f32 = 232.0;
const WIDTH: f32 = 456.0;
const GAP: f32 = 8.0;
const CARD: Vec2 = Vec2::new(WIDTH, 112.0);
const TILE: Vec2 = Vec2::new((WIDTH - GAP) / COLUMNS as f32, 60.0);
const COLUMNS: usize = 2;
/// La place d'un mot sur une tuile, apres l'icone.
const ROOM: f32 = 150.0;
const POST: Vec2 = Vec2::new(28.0, 680.0);

/// Francais, anglais, et ou elle mene. Dans l'ordre de home_icons.png.
const TILES: [(&str, &str, Action); 8] = [
    ("Niveaux", "Levels", Action::OpenLevels),
    ("Éditeur", "Editor", Action::OpenEditor),
    ("Boutique", "Shop", Action::OpenShop),
    ("Succès", "Achievements", Action::OpenAchievements),
    ("Statistiques", "Statistics", Action::OpenStats),
    ("Réglages", "Settings", Action::OpenSettings),
    // Le nom de celui qui joue remplace celui-ci.
    ("Joueurs", "Players", Action::Players(Choice::Open)),
    ("Quitter", "Quit", Action::Quit),
];

/// Au-dessus des autres, une fois l'aventure commencee.
const STARTED: [(&str, &str, Action); 2] = [
    ("Nouvelle partie", "New game", Action::NewGame),
    ("Souvenirs", "Memories", Action::OpenMemoir),
];
/// Ou est l'image de "Nouvelle partie" dans home_icons.png, apres les tuiles.
const NEW: usize = TILES.len();
/// Et celle de "Joueurs".
#[cfg(feature = "steam")]
const PAIR: usize = 6;

/// L'image d'un bouton : elle sautille quand il est choisi.
#[derive(Component)]
struct Hopping {
    index: usize,
    /// De haut en bas, ou de gauche a droite.
    way: Vec2,
}

/// Le bois d'un bouton : il est dore, et avance un peu, quand il est choisi.
#[derive(Component)]
struct Plank {
    index: usize,
    /// De quel cote il avance.
    way: f32,
    plain: Handle<Image>,
    chosen: Handle<Image>,
}

#[derive(Component)]
struct Looping {
    frames: usize,
    fps: f32,
    late: f32,
}

pub struct HomePlugin;

impl Plugin for HomePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(scenery::SceneryPlugin)
            .add_systems(OnEnter(AppState::MainMenu), spawn_home)
            .add_systems(
                Update,
                (advance, liven)
                    .chain()
                    .before(play)
                    .run_if(in_state(AppState::MainMenu)),
            );
    }
}

/// Le bouton d'a cote. Avec Steam, le dernier est "A deux", a droite de la
/// grande carte.
pub fn step(index: usize, count: usize, right: i32, down: i32) -> usize {
    if cfg!(feature = "steam") && count > 0 {
        beside(index, count - 1, right, down)
    } else {
        among(index, count, right, down)
    }
}

/// `sign` : la planche a cote de la grande carte.
fn beside(index: usize, sign: usize, right: i32, down: i32) -> usize {
    match index {
        _ if index == sign && down != 0 => among(0, sign, 0, down),
        _ if index == sign => 0,
        0 if right != 0 => sign,
        _ => among(index, sign, right, down),
    }
}

/// La grande carte, puis les tuiles.
fn among(index: usize, count: usize, right: i32, down: i32) -> usize {
    if count == 0 {
        return index;
    }
    // La grande carte, puis les tuiles deux par deux.
    let mut rows = vec![(0, 1)];
    rows.extend((1..count).step_by(COLUMNS).map(|at| (at, COLUMNS)));
    let row = rows
        .iter()
        .rposition(|&(first, _)| first <= index)
        .unwrap_or(0);
    let (first, long) = rows[row];
    let column = index - first;
    if down != 0 {
        let (next, wide) =
            rows[(row + rows.len()).saturating_add_signed(down as isize) % rows.len()];
        // Une ligne seule mene a la tuile de gauche.
        return next + if wide == long { column } else { 0 };
    }
    first + (column + long).saturating_add_signed(right as isize) % long
}

#[allow(clippy::too_many_arguments)]
fn spawn_home(
    mut commands: Commands,
    ui: Res<UiArt>,
    art: Res<Art>,
    outfits: Res<OutfitArt>,
    (levels, settings): (Res<Levels>, Res<Settings>),
    best: Res<BestTimes>,
    medals: Res<Medals>,
    progress: Res<Progress>,
    (memoir, past): (Res<Memoir>, Past),
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let finished: Vec<bool> = levels
        .names()
        .map(|(number, _)| best.is_finished(number))
        .collect();
    let done = finished.iter().filter(|&&done| done).count();
    let mood = Mood::after(done, finished.len());
    let save = Save::load(&levels);
    commands.insert_resource(Selection::at(0));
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
    let logo = strip("logo", LETTER, LETTERS);
    let tail = strip("logo_tail", TAIL, TAIL_FRAMES);
    let glint = strip("glint", UVec2::splat(5), GLINT_FRAMES);
    let icons = strip("home_icons", ICON, NEW + 1);
    let ribbon = ImageNode::new(assets.load("ui/ribbon.png"));

    commands
        .spawn((
            DespawnOnExit(AppState::MainMenu),
            Clock::default(),
            GlobalZIndex(1),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .with_children(|root| {
            add_scenery(root, &assets, &art, &outfits, mood, &finished);
            root.spawn(Node {
                width: Val::Px(SCREEN.x),
                height: Val::Px(SCREEN.y),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|screen| {
                add_posts(screen, &assets);
                add_logo(screen, (logo, tail, glint), ribbon, finished.len());
                screen
                    .spawn(Node {
                        width: Val::Px(WIDTH),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(GAP),
                        ..at(LEFT, TOP)
                    })
                    .with_children(|column| {
                        let level = current_level(&levels, &best, save.as_ref());
                        add_card(column, &ui, &assets, &levels, level);
                        let news = past.news(&memoir);
                        let started = level.is_some();
                        #[cfg(feature = "steam")]
                        let duo = 1 + TILES.len() + if started { STARTED.len() } else { 0 };
                        #[cfg(feature = "steam")]
                        add_sign(column, &assets, &icons, duo);
                        add_tiles(column, &assets, icons, started, news, &settings);
                    });
                add_score(screen, &ui, (done, finished.len()), &medals, &progress);
                spawn_menu_bar(screen, &ui, false);
            });
        });
}

/// Les lettres, la queue qui remue derriere la derniere, et le ruban.
fn add_logo(
    screen: &mut ChildSpawnerCommands,
    (logo, tail, glint): (ImageNode, ImageNode, ImageNode),
    ribbon: ImageNode,
    worlds: usize,
) {
    const ZOOM: f32 = 4.0;
    // Les lettres se touchent presque.
    const STEP: f32 = 27.0 * ZOOM;
    let letter = LETTER.as_vec2() * ZOOM;
    let width = STEP * (LETTERS - 1) as f32 + letter.x;
    screen
        .spawn((Floating, at(LEFT + (WIDTH - width) / 2.0, -6.0)))
        .with_children(|place| {
            let size = TAIL.as_vec2() * ZOOM;
            place.spawn((
                Looping {
                    frames: TAIL_FRAMES,
                    fps: 8.0,
                    late: 0.0,
                },
                tail,
                sized(width - 34.0, 22.0, size),
                enter(0.75, How::Pop),
            ));
            for i in 0..LETTERS {
                let mut image = logo.clone();
                if let Some(atlas) = &mut image.texture_atlas {
                    atlas.index = i;
                }
                place.spawn((
                    image,
                    sized(STEP * i as f32, 0.0, letter),
                    enter(0.1 + 0.09 * i as f32, How::Drop),
                ));
            }
            for (i, (x, y)) in [(34.0, 52.0), (196.0, 60.0), (290.0, 48.0), (418.0, 72.0)]
                .into_iter()
                .enumerate()
            {
                place.spawn((
                    Looping {
                        frames: GLINT_FRAMES,
                        fps: 3.0,
                        late: 0.7 * i as f32,
                    },
                    glint.clone(),
                    sized(x, y, Vec2::splat(20.0)),
                    enter(0.9, How::Pop),
                ));
            }
            let size = Vec2::new(176.0, 34.0) * 2.0;
            let text = tr(
                format!("et les {worlds} mondes"),
                format!("and the {worlds} Worlds"),
            );
            place
                .spawn((
                    ribbon,
                    Node {
                        justify_content: JustifyContent::Center,
                        ..sized((width - size.x) / 2.0, 155.0, size)
                    },
                    enter(0.6, How::Pop),
                ))
                .with_child((
                    label(&text, MEDIUM, CREAM),
                    Node {
                        margin: UiRect::top(Val::Px(13.0)),
                        ..default()
                    },
                ));
        });
}

/// Les poteaux qui portent les planches, plantes dans l'herbe.
fn add_posts(screen: &mut ChildSpawnerCommands, assets: &AssetServer) {
    for x in [36.0, WIDTH - 36.0 - POST.x] {
        screen.spawn((
            ImageNode::new(assets.load("home/post.png")),
            sized(LEFT + x, 206.0, POST),
            enter(0.05, How::Slide(Vec2::Y * 560.0)),
            Pickable::IGNORE,
        ));
    }
}

/// Une planche cliquable, a remplir ; `wood` est son image dans assets/home/.
fn add_plank(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    wood: &str,
    size: Vec2,
    (index, action): (usize, Action),
    content: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let plain = assets.load(format!("home/{wood}.png"));
    let chosen = assets.load(format!("home/{wood}_on.png"));
    let way = if wood == "left" { -1.0 } else { 1.0 };
    parent
        .spawn((
            MenuButton { index, action },
            Node {
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                ..default()
            },
            enter(
                0.12 + 0.05 * index as f32,
                How::Slide(Vec2::NEG_X * (LEFT + WIDTH + 40.0)),
            ),
        ))
        .observe(
            move |_: On<PointerOver>, mut hovered: MessageWriter<Hovered>| {
                hovered.write(Hovered(index));
            },
        )
        .observe(
            move |_: On<PointerClick>, mut actions: MessageWriter<Action>| {
                actions.write(action);
            },
        )
        .with_children(|button| {
            button
                .spawn((
                    ImageNode::new(plain.clone()),
                    Plank {
                        index,
                        way,
                        plain,
                        chosen,
                    },
                    sized(0.0, 0.0, size),
                ))
                .with_children(content);
        });
}

/// La grande carte : l'image du niveau, et ou l'on en est.
fn add_card(
    column: &mut ChildSpawnerCommands,
    ui: &UiArt,
    assets: &AssetServer,
    levels: &Levels,
    level: Option<usize>,
) {
    let (text, action) = match level {
        Some(_) => (tr("Continuer", "Continue"), Action::Continue),
        None => (tr("Jouer", "Play"), Action::NewGame),
    };
    let number = level.unwrap_or(1);
    let name = levels.get(number).map_or("", |file| file.name());
    add_plank(column, assets, "card", CARD, (0, action), |card| {
        if let Some(picture) = preview(number) {
            card.spawn((
                ImageNode::new(assets.load(picture)),
                sized(20.0, 15.0, Vec2::new(152.0, 80.0)),
            ));
        }
        card.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(1.0),
            ..at(192.0, 12.0)
        })
        .with_children(|words| {
            words.spawn(label(text, BIG, INK));
            let level = tr("Niveau", "Level");
            words.spawn(label(&format!("{level} {number}"), SMALL, BROWN));
            words.spawn(label(name, SMALL, BROWN));
        });
        card.spawn((
            Hopping {
                index: 0,
                way: Vec2::X,
            },
            at(WIDTH - 62.0, 18.0),
        ))
        .with_child(icon_image(ui, editor::PLAY, 36.0));
    });
}

/// Des fleches, une a gauche, une a droite, comme sur un panneau de bois.
fn add_tiles(
    column: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    icons: ImageNode,
    started: bool,
    news: usize,
    settings: &Settings,
) {
    column
        .spawn(Node {
            width: Val::Px(WIDTH),
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(GAP),
            row_gap: Val::Px(GAP),
            ..default()
        })
        .with_children(|grid| {
            let picture = |index: usize| {
                let mut icon = icons.clone();
                if let Some(atlas) = &mut icon.texture_atlas {
                    atlas.index = index;
                }
                icon
            };
            let book = ImageNode::new(assets.load("ui/memoir_icon.png"));
            let above = STARTED.into_iter().zip([picture(NEW), book]);
            let tiles = above.filter(|_| started);
            let tiles = tiles.chain(TILES.into_iter().zip((0..).map(picture)));
            for (i, ((french, english, action), icon)) in tiles.enumerate() {
                // Apres la grande carte.
                let index = 1 + i;
                let (wood, x) = if i % COLUMNS == 0 {
                    ("left", 24.0)
                } else {
                    ("right", 8.0)
                };
                add_plank(grid, assets, wood, TILE, (index, action), |tile| {
                    tile.spawn((
                        Hopping {
                            index,
                            way: Vec2::NEG_Y,
                        },
                        icon,
                        sized(x, 6.0, ICON.as_vec2() * 2.0),
                    ));
                    let text = match action {
                        Action::Players(_) => players::name(settings, players::current()),
                        _ => tr(french, english).into(),
                    };
                    // Un texte tres large, comme certains prenoms, est ecrit plus petit.
                    let (size, top) = if players::width(&text) > ROOM {
                        (SMALL, 20.0)
                    } else {
                        (MEDIUM, 15.0)
                    };
                    tile.spawn((label(&text, size, INK), at(x + 56.0, top)));
                    if matches!(action, Action::OpenMemoir) && news > 0 {
                        // Avant la pointe de la fleche.
                        add_news(tile, news, 22.0);
                    }
                });
            }
        });
}

/// "A deux", a droite de la grande carte.
#[cfg(feature = "steam")]
fn add_sign(
    column: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    icons: &ImageNode,
    index: usize,
) {
    let mut icon = icons.clone();
    if let Some(atlas) = &mut icon.texture_atlas {
        // Les deux renards de "Joueurs".
        atlas.index = PAIR;
    }
    let place = at(WIDTH + GAP, (CARD.y - TILE.y) / 2.0);
    column.spawn(place).with_children(|place| {
        let action = Action::Duo(crate::duo::Choice::Open);
        add_plank(place, assets, "right", TILE, (index, action), |tile| {
            tile.spawn((
                Hopping {
                    index,
                    way: Vec2::NEG_Y,
                },
                icon,
                sized(8.0, 6.0, ICON.as_vec2() * 2.0),
            ));
            let text = tr("À deux", "Together");
            tile.spawn((label(text, MEDIUM, INK), at(64.0, 15.0)));
        });
    });
}

/// En bas a droite : ce qui est fini, et ce qui reste a trouver.
fn add_score(
    screen: &mut ChildSpawnerCommands,
    ui: &UiArt,
    levels: (usize, usize),
    medals: &Medals,
    progress: &Progress,
) {
    let scores = [
        (&ui.progress_flag, levels),
        (&ui.medal_full, (medals.total(), levels.1 * PER_LEVEL)),
        (&ui.trophy, progress.unlocked()),
    ];
    screen
        .spawn((
            pad_bar(ui),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(20.0),
                bottom: Val::Px(10.0),
                column_gap: Val::Px(22.0),
                padding: BAR_PADDING,
                ..default()
            },
            enter(0.9, How::Slide(Vec2::Y * 120.0)),
        ))
        .with_children(|bar| {
            for (image, (done, among)) in scores {
                bar.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|score| {
                    score.spawn((
                        ImageNode::new(image.clone()),
                        Node {
                            width: Val::Px(27.0),
                            height: Val::Px(27.0),
                            ..default()
                        },
                    ));
                    let color = if done >= among { GOLD } else { CREAM };
                    score.spawn(label(&format!("{done} / {among}"), MEDIUM, color));
                });
            }
        });
}

/// Au lancement, le logo attend que l'ecran de chargement soit parti.
fn advance(time: Res<Time>, splash: Query<(), With<Splash>>, mut clock: Single<&mut Clock>) {
    if splash.is_empty() {
        clock.now += tick(&time);
    }
}

#[allow(clippy::type_complexity)]
fn liven(
    time: Res<Time>,
    clock: Single<&Clock>,
    selection: Res<Selection>,
    mut planks: Query<(&Plank, &mut ImageNode, &mut UiTransform)>,
    mut icons: Query<(&Hopping, &mut UiTransform), Without<Plank>>,
    mut loops: Query<(&Looping, &mut ImageNode), Without<Plank>>,
) {
    let now = clock.now;
    let quick = 1.0 - (-18.0 * time.delta_secs()).exp();
    for (plank, mut image, mut transform) in &mut planks {
        let chosen = plank.index == selection.index;
        let wood = if chosen { &plank.chosen } else { &plank.plain };
        if image.image != *wood {
            image.image = wood.clone();
        }
        let wanted = if chosen { 10.0 * plank.way } else { 0.0 };
        let Val::Px(x) = transform.translation.x else {
            continue;
        };
        transform.translation.x = Val::Px(x + (wanted - x) * quick);
    }
    for (icon, mut transform) in &mut icons {
        let hop = if icon.index == selection.index {
            5.0 * (now * 5.0).sin().abs()
        } else {
            0.0
        };
        let shift = icon.way * hop;
        transform.translation = Val2::px(shift.x, shift.y);
    }
    for (looping, mut image) in &mut loops {
        let index = ((now + looping.late) * looping.fps) as usize % looping.frames;
        if let Some(atlas) = &mut image.texture_atlas
            && atlas.index != index
        {
            atlas.index = index;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La carte seule, puis les fleches deux par deux, de 1 a 10.
    #[test]
    fn arrows_follow_the_planks() {
        let count = 1 + STARTED.len() + TILES.len();
        let down = |index| among(index, count, 0, 1);
        let up = |index| among(index, count, 0, -1);
        assert_eq!(
            [down(0), down(1), down(2), down(8), down(9), down(10)],
            [1, 3, 4, 10, 0, 0]
        );
        assert_eq!([up(0), up(9), up(4), up(2), up(1)], [9, 7, 2, 0, 0]);
        let right = |index| among(index, count, 1, 0);
        assert_eq!([right(0), right(1), right(2)], [0, 2, 1]);
        assert_eq!(among(1, count, -1, 0), 2);
    }

    /// La planche "A deux" est a droite de la carte, et seulement la.
    #[test]
    fn the_sign_is_beside_the_card() {
        let sign = 1 + STARTED.len() + TILES.len();
        assert_eq!([1, -1].map(|right| beside(0, sign, right, 0)), [sign; 2]);
        assert_eq!([1, -1].map(|right| beside(sign, sign, right, 0)), [0; 2]);
        assert_eq!(beside(sign, sign, 0, 1), 1);
        assert_eq!(beside(sign, sign, 0, -1), 9);
        assert_eq!(beside(9, sign, 0, 1), 0);
    }

    /// Meme avec les tuiles du dessus, tout tient dans l'ecran.
    #[test]
    fn every_plank_fits() {
        let rows = ((STARTED.len() + TILES.len()) / COLUMNS) as f32;
        assert!(TOP + CARD.y + rows * (GAP + TILE.y) < SCREEN.y - 16.0);
    }

    /// Meme sans sauvegarde, tous les boutons s'atteignent.
    #[test]
    fn every_button_is_reachable() {
        let sign = usize::from(cfg!(feature = "steam"));
        for count in [9 + sign, 11 + sign] {
            let mut seen = vec![false; count];
            let mut todo = vec![0];
            while let Some(index) = todo.pop() {
                if std::mem::replace(&mut seen[index], true) {
                    continue;
                }
                for (right, down) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    todo.push(step(index, count, right, down));
                }
            }
            assert!(seen.iter().all(|&seen| seen), "{count} : {seen:?}");
        }
    }

    #[test]
    fn the_images_match() {
        let size = |name: &str| {
            let png = std::fs::read(format!("assets/ui/{name}.png")).unwrap();
            [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()))
        };
        let strip = |cell: UVec2, count: usize| [(cell.x + 2) * count as u32, cell.y + 2];
        assert_eq!(size("logo"), strip(LETTER, LETTERS));
        assert_eq!(size("logo_tail"), strip(TAIL, TAIL_FRAMES));
        let post = size("../home/post");
        assert_eq!(UVec2::from(post).as_vec2() * 2.0, POST);
        assert_eq!(size("home_icons"), strip(ICON, NEW + 1));
        // Les planches sont dessinees a moitie de leur taille.
        for (wood, place) in [("card", CARD), ("left", TILE), ("right", TILE)] {
            for end in ["", "_on"] {
                let drawn = size(&format!("../home/{wood}{end}"));
                assert_eq!(UVec2::from(drawn).as_vec2() * 2.0, place, "{wood}{end}");
            }
        }
    }
}
