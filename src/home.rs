//! L'accueil : le logo tombe lettre par lettre, une grande carte reprend la
//! partie, et des tuiles menent aux autres ecrans. Il est pose sur la scene de
//! title.rs ; ses images viennent de generate_home.py.

use bevy::{prelude::*, ui_widgets::ScrollArea};

use crate::{
    achievements::Progress,
    editor::{self, icon_image},
    gamepad::{ShownWithPad, spawn_pad_bar},
    lang::tr,
    level::Levels,
    medal::{Medals, PER_LEVEL},
    menu::{
        Action, AppState, Selection, add_bare_button, add_image, add_scrollbar, add_sized_button,
    },
    physics::step as tick,
    results::{CREAM, Clock, GOLD, How, SCREEN, at, enter, play, sized},
    save::Save,
    select::preview,
    splash::Splash,
    times::{BestTimes, format_time},
    title::Floating,
    ui::{BIG, MEDIUM, SMALL, UiArt, framed, label},
};

const INK: Color = Color::srgb(0.14, 0.10, 0.16);
const BROWN: Color = Color::srgb(0.42, 0.30, 0.30);
const FAINT: Color = Color::srgb(0.6, 0.55, 0.7);
/// Le contour du logo : lisible meme devant un nuage.
const NIGHT: Color = Color::srgba_u8(35, 25, 40, 215);

pub const LETTER: UVec2 = UVec2::new(30, 46);
pub const LETTERS: usize = 5;
pub const TAIL: UVec2 = UVec2::new(36, 40);
pub const TAIL_FRAMES: usize = 6;
const ICON: UVec2 = UVec2::splat(24);
const GLINT_FRAMES: usize = 4;

/// La colonne du milieu, et ce qu'elle contient.
const WIDTH: f32 = 456.0;
const GAP: f32 = 8.0;
const CARD: Vec2 = Vec2::new(WIDTH, 104.0);
const LINE: Vec2 = Vec2::new(WIDTH, 44.0);
const COLUMNS: usize = 3;
const TILE: Vec2 = Vec2::new((WIDTH - 2.0 * GAP) / COLUMNS as f32, 82.0);

/// Francais, anglais, et ou elle mene. Dans l'ordre de home_icons.png.
const TILES: [(&str, &str, Action); 6] = [
    ("Niveaux", "Levels", Action::OpenLevels),
    ("Éditeur", "Editor", Action::OpenEditor),
    ("Boutique", "Shop", Action::OpenShop),
    ("Succès", "Achievements", Action::OpenAchievements),
    ("Statistiques", "Statistics", Action::OpenStats),
    ("Réglages", "Settings", Action::OpenSettings),
];

/// Hauteur visible de la liste des temps : 9 niveaux.
const TIMES_HEIGHT: f32 = 9.0 * 25.0 - 4.0;

/// L'image d'un bouton : elle sautille quand il est choisi.
#[derive(Component)]
struct Hopping {
    index: usize,
    /// De haut en bas, ou de gauche a droite.
    way: Vec2,
}

/// Un bouton qui grossit un peu quand il est choisi.
#[derive(Component)]
struct Swelling;

#[derive(Component)]
struct Looping {
    frames: usize,
    fps: f32,
    late: f32,
}

/// Une barre du carnet, et la part qu'elle atteint.
#[derive(Component)]
struct Filling(f32);

pub struct HomePlugin;

impl Plugin for HomePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::MainMenu), spawn_home)
            .add_systems(
                Update,
                (advance, liven)
                    .chain()
                    .before(play)
                    .run_if(in_state(AppState::MainMenu)),
            );
    }
}

/// Le bouton d'a cote : des lignes seules, les tuiles, puis Quitter.
pub fn step(index: usize, count: usize, right: i32, down: i32) -> usize {
    let Some(lines) = count.checked_sub(TILES.len() + 1) else {
        return index;
    };
    let mut rows: Vec<(usize, usize)> = (0..lines).map(|line| (line, 1)).collect();
    rows.extend((lines..count - 1).step_by(COLUMNS).map(|at| (at, COLUMNS)));
    rows.push((count - 1, 1));
    let row = rows
        .iter()
        .rposition(|&(first, _)| first <= index)
        .unwrap_or(0);
    let (first, long) = rows[row];
    let column = index - first;
    if down != 0 {
        let (next, wide) =
            rows[(row + rows.len()).saturating_add_signed(down as isize) % rows.len()];
        // Une ligne seule mene a la tuile du milieu.
        return next + if wide == long { column } else { wide / 2 };
    }
    first + (column + long).saturating_add_signed(right as isize) % long
}

#[allow(clippy::too_many_arguments)]
fn spawn_home(
    mut commands: Commands,
    ui: Res<UiArt>,
    levels: Res<Levels>,
    best: Res<BestTimes>,
    medals: Res<Medals>,
    progress: Res<Progress>,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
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
    let icons = strip("home_icons", ICON, TILES.len());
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
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Px(SCREEN.x),
                height: Val::Px(SCREEN.y),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|screen| {
                add_logo(screen, (logo, tail, glint), ribbon, levels.names().count());
                screen
                    .spawn((
                        Node {
                            width: Val::Px(WIDTH),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(GAP),
                            ..at((SCREEN.x - WIDTH) / 2.0, 226.0)
                        },
                        enter(0.1, How::Slide(Vec2::Y * 160.0)),
                    ))
                    .with_children(|column| {
                        let level = save.as_ref().map(|save| save.level);
                        let picture = preview(level.unwrap_or(1)).map(|path| assets.load(path));
                        add_card(column, &ui, &levels, level, picture);
                        let mut index = 1;
                        if level.is_some() {
                            let text = tr("Nouvelle partie", "New game");
                            add_line(column, &ui, index, text, Action::NewGame, editor::NEW);
                            index += 1;
                        }
                        add_tiles(column, &ui, icons, index);
                        let text = tr("Quitter", "Quit");
                        let last = index + TILES.len();
                        add_line(column, &ui, last, text, Action::Quit, editor::EXIT);
                    });
                add_notebook(screen, &ui, &levels, &best, &medals, &progress);
                add_best_times(screen, &ui, &levels, &best);
                spawn_pad_bar(screen, &ui, false, NIGHT);
                let hint = tr(
                    "Flèches puis Entrée, ou souris",
                    "Arrows then Enter, or mouse",
                );
                screen.spawn((
                    label(hint, MEDIUM, Color::WHITE),
                    ShownWithPad(false),
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(24.0),
                        ..default()
                    },
                ));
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
        .spawn((Floating, at((SCREEN.x - width) / 2.0, -6.0)))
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

/// La grande carte : l'image du niveau, et ou l'on en est.
fn add_card(
    column: &mut ChildSpawnerCommands,
    ui: &UiArt,
    levels: &Levels,
    level: Option<usize>,
    picture: Option<Handle<Image>>,
) {
    let (text, action) = match level {
        Some(_) => (tr("Continuer", "Continue"), Action::Continue),
        None => (tr("Jouer", "Play"), Action::NewGame),
    };
    let number = level.unwrap_or(1);
    let name = levels.get(number).map_or("", |file| file.name());
    let mut card = add_bare_button(column, ui, 0, action, CARD);
    card.insert(Swelling).with_children(|card| {
        if let Some(picture) = picture {
            card.spawn((
                sized(12.0, 11.0, Vec2::new(158.0, 82.0)),
                BackgroundColor(INK),
                Pickable::IGNORE,
            ))
            .with_child((
                ImageNode::new(picture),
                sized(3.0, 1.0, Vec2::new(152.0, 80.0)),
            ));
        }
        card.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(2.0),
                ..at(186.0, 18.0)
            },
            Pickable::IGNORE,
        ))
        .with_children(|words| {
            words.spawn(label(text, BIG, INK));
            let level = tr("Niveau", "Level");
            words.spawn(label(&format!("{level} {number}  -  {name}"), SMALL, BROWN));
        });
        card.spawn((
            Hopping {
                index: 0,
                way: Vec2::X,
            },
            at(WIDTH - 54.0, 20.0),
            Pickable::IGNORE,
        ))
        .with_child(icon_image(ui, editor::PLAY, 36.0));
    });
}

fn add_line(
    column: &mut ChildSpawnerCommands,
    ui: &UiArt,
    index: usize,
    text: &str,
    action: Action,
    icon: usize,
) {
    let mut line = add_sized_button(column, ui, index, text, action, LINE);
    line.insert(Swelling);
    add_image(&mut line, icon_image(ui, icon, 24.0));
}

fn add_tiles(column: &mut ChildSpawnerCommands, ui: &UiArt, icons: ImageNode, first: usize) {
    column
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(GAP),
            row_gap: Val::Px(GAP),
            ..default()
        })
        .with_children(|grid| {
            for (i, (french, english, action)) in TILES.into_iter().enumerate() {
                let mut icon = icons.clone();
                if let Some(atlas) = &mut icon.texture_atlas {
                    atlas.index = i;
                }
                let index = first + i;
                let mut tile = add_bare_button(grid, ui, index, action, TILE);
                tile.insert(Swelling).with_children(|tile| {
                    tile.spawn((
                        Hopping {
                            index,
                            way: Vec2::NEG_Y,
                        },
                        icon,
                        sized((TILE.x - 48.0) / 2.0, 6.0, ICON.as_vec2() * 2.0),
                        Pickable::IGNORE,
                    ));
                    tile.spawn((
                        label(tr(french, english), SMALL, INK),
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: Val::Px(7.0),
                            ..default()
                        },
                    ));
                });
            }
        });
}

/// Un panneau sur un cote, avec son titre.
fn add_panel(
    screen: &mut ChildSpawnerCommands,
    ui: &UiArt,
    place: Node,
    from: Vec2,
    title: &str,
    content: impl FnOnce(&mut ChildSpawnerCommands),
) {
    screen
        .spawn((
            framed(ui.panel.clone()),
            place,
            enter(0.2, How::Slide(from)),
        ))
        .with_children(|frame| {
            frame
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    padding: UiRect::axes(Val::Px(24.0), Val::Px(20.0)),
                    ..default()
                })
                .with_children(|panel| {
                    panel.spawn(label(title, MEDIUM, GOLD));
                    content(panel);
                });
        });
}

/// Le carnet : ce qui est fini, et ce qui reste a trouver.
fn add_notebook(
    screen: &mut ChildSpawnerCommands,
    ui: &UiArt,
    levels: &Levels,
    best: &BestTimes,
    medals: &Medals,
    progress: &Progress,
) {
    let total = levels.names().count();
    let finished = levels
        .names()
        .filter(|&(number, _)| best.is_finished(number))
        .count();
    let (unlocked, achievements) = progress.unlocked();
    let icon = |image: &Handle<Image>| ImageNode::new(image.clone());
    let rows = [
        (
            icon(&ui.progress_flag),
            tr("Niveaux finis", "Levels finished"),
            (finished, total),
        ),
        (
            icon(&ui.medal_full),
            tr("Grosses pièces", "Big coins"),
            (medals.total(), total * PER_LEVEL),
        ),
        (
            icon(&ui.trophy),
            tr("Succès", "Achievements"),
            (unlocked, achievements),
        ),
    ];
    let title = tr("Mon aventure", "My adventure");
    let place = at(32.0, 238.0);
    add_panel(screen, ui, place, Vec2::NEG_X * 420.0, title, |panel| {
        for (image, name, (done, among)) in rows {
            panel
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(14.0),
                    height: Val::Px(54.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        image,
                        Node {
                            width: Val::Px(33.0),
                            height: Val::Px(33.0),
                            ..default()
                        },
                    ));
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        width: Val::Px(224.0),
                        ..default()
                    })
                    .with_children(|column| {
                        column
                            .spawn(Node {
                                justify_content: JustifyContent::SpaceBetween,
                                ..default()
                            })
                            .with_children(|line| {
                                let done_all = done >= among;
                                line.spawn(label(name, SMALL, Color::WHITE));
                                let color = if done_all { GOLD } else { CREAM };
                                line.spawn(label(&format!("{done} / {among}"), SMALL, color));
                            });
                        column.spawn((
                            Node {
                                height: Val::Px(9.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.14, 0.10, 0.20)),
                            children![(
                                Filling((done as f32 / among.max(1) as f32).min(1.0)),
                                Node {
                                    width: Val::Percent(0.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(1.0, 0.8, 0.16)),
                            )],
                        ));
                    });
                });
        }
    });
}

/// Le tableau des meilleurs temps, a droite des boutons.
fn add_best_times(
    screen: &mut ChildSpawnerCommands,
    ui: &UiArt,
    levels: &Levels,
    best: &BestTimes,
) {
    let place = Node {
        position_type: PositionType::Absolute,
        right: Val::Px(32.0),
        top: Val::Px(238.0),
        ..default()
    };
    let title = tr("Meilleurs temps", "Best times");
    add_panel(screen, ui, place, Vec2::X * 420.0, title, |panel| {
        panel
            .spawn(Node {
                column_gap: Val::Px(14.0),
                ..default()
            })
            .with_children(|row| {
                // Molette et barre deplacent cette liste.
                let list = row
                    .spawn((
                        ScrollArea,
                        ScrollPosition::default(),
                        Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            max_height: Val::Px(TIMES_HEIGHT),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                    ))
                    .with_children(|list| {
                        for (number, name) in levels.names() {
                            add_time(list, &format!("{number}. {name}"), best.get(number));
                        }
                    })
                    .id();
                add_scrollbar(row, list);
            });
    });
}

fn add_time(list: &mut ChildSpawnerCommands, name: &str, tenths: Option<u32>) {
    list.spawn(Node {
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        column_gap: Val::Px(24.0),
        height: Val::Px(21.0),
        // Sinon les lignes s'ecrasent au lieu de defiler.
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|row| match tenths {
        Some(tenths) => {
            row.spawn(label(name, SMALL, Color::WHITE));
            row.spawn(label(&format_time(tenths), SMALL, GOLD));
        }
        None => {
            row.spawn(label(name, SMALL, FAINT));
            row.spawn(label("-:--.-", SMALL, FAINT));
        }
    });
}

/// Au lancement, le logo attend que l'ecran de chargement soit parti.
fn advance(time: Res<Time>, splash: Query<(), With<Splash>>, mut clock: Single<&mut Clock>) {
    if splash.is_empty() {
        clock.now += tick(&time);
    }
}

/// Combien une barre est remplie : elles montent apres l'entree du carnet.
fn filled(now: f32) -> f32 {
    let t = ((now - 0.6) / 0.8).clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

#[allow(clippy::type_complexity)]
fn liven(
    time: Res<Time>,
    clock: Single<&Clock>,
    selection: Res<Selection>,
    mut buttons: Query<(&crate::ui::MenuButton, &mut UiTransform), With<Swelling>>,
    mut icons: Query<(&Hopping, &mut UiTransform), Without<Swelling>>,
    mut loops: Query<(&Looping, &mut ImageNode)>,
    mut bars: Query<(&Filling, &mut Node)>,
) {
    let now = clock.now;
    let quick = 1.0 - (-18.0 * time.delta_secs()).exp();
    for (button, mut transform) in &mut buttons {
        let wanted = if button.index == selection.index {
            1.03
        } else {
            1.0
        };
        let scale = transform.scale.x + (wanted - transform.scale.x) * quick;
        transform.scale = Vec2::splat(scale);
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
    for (bar, mut node) in &mut bars {
        node.width = Val::Percent(100.0 * bar.0 * filled(now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Avec une sauvegarde : 0 et 1 seuls, les tuiles 2 a 7, puis Quitter.
    #[test]
    fn arrows_follow_the_tiles() {
        let down = |index| step(index, 9, 0, 1);
        let up = |index| step(index, 9, 0, -1);
        assert_eq!(
            [down(0), down(1), down(3), down(6), down(8)],
            [1, 3, 6, 8, 0]
        );
        assert_eq!([up(0), up(8), up(6), up(2), up(1)], [8, 6, 3, 1, 0]);
        let right = |index| step(index, 9, 1, 0);
        assert_eq!([right(0), right(2), right(4), right(7)], [0, 3, 2, 5]);
        assert_eq!(step(2, 9, -1, 0), 4);
    }

    /// Meme sans sauvegarde, tous les boutons s'atteignent.
    #[test]
    fn every_button_is_reachable() {
        for count in [8, 9] {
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
        assert_eq!(size("home_icons"), strip(ICON, TILES.len()));
    }
}
