//! La salle des trophees : tous les succes sur le mur, et celui qu'on choisit
//! en grand sur son piedestal. Ses images viennent de generate_trophies.py.

use super::*;
use crate::{
    editor::{self, icon_image},
    gamepad::spawn_tab_bar,
    menu::{Action, BUTTON, Hovered, Selection, add_back},
    physics::step as tick,
    results::{CREAM, Clock, FAINT, How, SCREEN, add_ribbon, at, enter, overshoot, play, sized},
    ui::MenuButton,
};

const COLUMNS: usize = 10;
/// Le dernier succes : il faut tous les autres.
const LEGEND: usize = COUNT - 1;
/// La derniere ligne, au milieu du mur, et combien elle en a.
const LAST: usize = LEGEND / COLUMNS;
const ENDING: usize = COUNT - LAST * COLUMNS;
/// Le bouton "Retour", apres les succes.
const BACK: usize = COUNT;

const PIXEL: f32 = 4.0;
const FRAME: UVec2 = UVec2::splat(22);
/// L'interieur du cadre est juste a la taille de l'image d'un succes.
const CELL: f32 = 22.0 * 3.0;
const STEP: Vec2 = Vec2::new(78.0, 78.0);
/// Le coin du premier succes, et la largeur du mur.
const GRID: Vec2 = Vec2::new(480.0, 206.0);
const WIDTH: f32 = STEP.x * (COLUMNS - 1) as f32 + CELL;

const NICHE: Vec2 = Vec2::new(100.0, 78.0);
const NICHE_PLACE: Vec2 = Vec2::new(40.0, 164.0);
/// Le dessus du piedestal.
const STAND: f32 = 58.0;
/// La taille du succes expose.
const SHOWN: f32 = ICON * 3.0;
const BANNER: Vec2 = Vec2::new(26.0, 42.0);
const BAR: f32 = 280.0;
const TAB: Vec2 = Vec2::new(156.0, 40.0);
/// La barre du haut commence apres les onglets.
const TOTAL: f32 = 2.0 * (TAB.x + 8.0) + 12.0;
const INK: Color = Color::srgb(0.14, 0.10, 0.16);
const PLAQUE_BAR: f32 = 344.0;

/// Le mur sous les ecrans hauts : le tapis continue.
const CARPET: Color = Color::srgb_u8(214, 52, 62);
/// Un succes a gagner n'est qu'une ombre.
pub const SHADOW: Color = Color::srgb(0.28, 0.25, 0.36);
const TROUGH: Color = Color::srgb(0.14, 0.10, 0.20);

/// Quand les cadres arrivent : ils se posent en diagonale.
const CELLS: f32 = 0.2;
const CELL_DELAY: f32 = 0.035;
const FILLING: f32 = 0.5;
const FILL_TIME: f32 = 0.9;
const SPARKS: usize = 14;
const SPARK_TIME: f32 = 0.7;
const SHAKE: f32 = 0.4;

/// Un succes : gagne ou non, et ou il en est.
#[derive(Clone, Copy)]
struct Status {
    done: bool,
    value: u32,
}

/// Ce que montre la salle en ce moment.
#[derive(Component)]
struct Hall {
    states: [Status; COUNT],
    /// Celui du piedestal, et depuis quand il y est.
    shown: usize,
    since: f32,
    /// Quand on l'a regarde de pres.
    touched: Option<f32>,
}

impl Hall {
    fn part(&self, index: usize) -> f32 {
        let goal = ACHIEVEMENTS[index].goal as f32;
        self.states[index].value as f32 / goal
    }
}

/// Un cadre, et combien il est grossi.
#[derive(Component)]
struct Cell(usize, f32);
/// Les coins brillants du cadre choisi.
#[derive(Component)]
struct Chosen(usize);
/// L'eclat qui passe sur ceux qui sont gagnes.
#[derive(Component)]
struct Twinkle(usize);
/// La barre du haut : la part de succes gagnes.
#[derive(Component)]
struct Total(f32);

/// Ce qui change avec le succes expose.
#[derive(Component)]
struct Shown;
#[derive(Component)]
struct Halo;
#[derive(Component)]
struct Padlock;
#[derive(Component)]
struct PlaqueBar;
#[derive(Component)]
struct Spark(usize);
#[derive(Component, Clone, Copy)]
enum Line {
    Name,
    Text,
    Count,
}

/// Un oeuf en couleur, sur la grande image de la famille des tanukis.
#[derive(Component, Clone)]
struct Egg;

#[derive(Component)]
struct Banner(f32);

pub struct HallPlugin;

impl Plugin for HallPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Achievements), spawn_hall)
            .add_systems(
                Update,
                (
                    (look, move_cells, show, write_plaque)
                        .chain()
                        .run_if(in_state(AppState::Achievements)),
                    sway.run_if(
                        in_state(AppState::Achievements).or_else(in_state(AppState::Podium)),
                    ),
                )
                    .chain()
                    .before(play),
            );
    }
}

/// Le cadre d'a cote, ou "Retour" sous la derniere ligne.
pub fn step(index: usize, right: i32, down: i32) -> usize {
    // La colonne au-dessus du premier de la derniere ligne.
    const SHIFT: usize = (COLUMNS - ENDING).div_ceil(2);
    if index >= BACK {
        // "Retour" est sous le milieu du mur.
        return match down {
            0 => BACK,
            1 => COLUMNS / 2,
            _ => LEGEND,
        };
    }
    let (row, column) = (index / COLUMNS, index % COLUMNS);
    let width = if row == LAST { ENDING } else { COLUMNS };
    let column = column.saturating_add_signed(right as isize).min(width - 1);
    match down {
        1 if row == LAST => BACK,
        1 if row + 1 == LAST => LAST * COLUMNS + column.saturating_sub(SHIFT).min(ENDING - 1),
        -1 if row == 0 => BACK,
        -1 if row == LAST => (LAST - 1) * COLUMNS + SHIFT + column,
        _ => row.saturating_add_signed(down as isize) * COLUMNS + column,
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_hall(
    mut commands: Commands,
    (ui, icons): (Res<UiArt>, Res<Icons>),
    progress: Res<Progress>,
    best: Res<BestTimes>,
    wardrobe: Res<Wardrobe>,
    medals: Res<Medals>,
    levels: Res<Levels>,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    commands.insert_resource(Selection::at(0));
    let facts = Facts {
        progress: &progress,
        best: &best,
        levels: levels.names().count(),
        outfit: wardrobe.outfit(),
        pets: wardrobe.pets(),
        medals: medals.total(),
        secret_medals: medals.secret_total(),
    };
    let states = std::array::from_fn(|index| {
        let achievement = &ACHIEVEMENTS[index];
        let done = progress.has(achievement);
        // Une tenue enlevee ne fait pas perdre le succes.
        let value = if done {
            achievement.goal
        } else {
            (achievement.value)(&facts).min(achievement.goal)
        };
        Status { done, value }
    });
    let hall = Hall {
        states,
        shown: 0,
        since: CELLS,
        touched: None,
    };
    let (done, _) = progress.unlocked();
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
    let frame = strip("trophy_frame", FRAME, 3);
    let glint = strip("glint", UVec2::splat(5), 4);
    let image = |name: &str| ImageNode::new(assets.load(format!("ui/{name}.png")));

    let room = add_room(&mut commands, &assets, &ui, Tab::Trophies, |screen| {
        add_niche(screen, &icons, &image, &glint, &progress.coats);
        add_plaque(screen, &ui);
        add_total(screen, &ui, done);
        for (index, &state) in hall.states.iter().enumerate() {
            add_cell(
                screen,
                &icons,
                (&frame, &glint),
                index,
                state,
                &progress.coats,
            );
        }
        screen
            .spawn((
                at(GRID.x + (WIDTH - BUTTON.x) / 2.0, 600.0),
                enter(0.2, How::Slide(Vec2::Y * 160.0)),
            ))
            .with_children(|place| add_back(place, &ui, BACK, BUTTON));
    });
    commands.entity(room).insert(hall);
}

/// Les deux onglets de la salle.
#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Trophies,
    Podium,
}

impl Tab {
    fn state(self) -> AppState {
        match self {
            Self::Trophies => AppState::Achievements,
            Self::Podium => AppState::Podium,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Trophies => tr("Succès", "Achievements"),
            Self::Podium => tr("Podium", "Podium"),
        }
    }

    fn open(self) -> Action {
        match self {
            Self::Trophies => Action::OpenAchievements,
            Self::Podium => Action::OpenPodium,
        }
    }
}

/// Le mur, le titre, les onglets et le rappel des touches, autour de `content`.
pub fn add_room(
    commands: &mut Commands,
    assets: &AssetServer,
    ui: &UiArt,
    tab: Tab,
    content: impl FnOnce(&mut ChildSpawnerCommands),
) -> Entity {
    let image = |name: &str| ImageNode::new(assets.load(format!("ui/{name}.png")));
    commands
        .spawn((
            DespawnOnExit(tab.state()),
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
            BackgroundColor(CARPET),
        ))
        .with_children(|root| {
            // Le mur depasse des deux cotes, et monte jusqu'en haut.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(50.0),
                    ..default()
                },
                BackgroundColor(Color::srgb_u8(46, 38, 76)),
            ));
            let size = Vec2::new(640.0, 180.0) * PIXEL;
            root.spawn((
                image("hall_wall"),
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(size.x),
                    height: Val::Px(size.y),
                    ..default()
                },
            ));
            root.spawn(Node {
                width: Val::Px(SCREEN.x),
                height: Val::Px(SCREEN.y),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|screen| {
                for x in [252.0, 1028.0] {
                    let size = BANNER * PIXEL;
                    let place = sized(x - size.x / 2.0, -8.0, size);
                    screen.spawn((Banner(x), image("banner"), place));
                }
                add_ribbon(screen, image("hall_ribbon"), tab.name(), 0.05);
                add_tabs(screen, ui, tab);
                content(screen);
                spawn_tab_bar(screen, ui);
            });
        })
        .id()
}

fn add_tabs(screen: &mut ChildSpawnerCommands, ui: &UiArt, open: Tab) {
    for (i, tab) in [Tab::Trophies, Tab::Podium].into_iter().enumerate() {
        let image = if tab == open {
            &ui.button_selected
        } else {
            &ui.button
        };
        let mut button = screen.spawn((
            framed(image.clone()),
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..sized(GRID.x + i as f32 * (TAB.x + 8.0), 156.0, TAB)
            },
            enter(0.1, How::Pop),
            children![label(tab.name(), MEDIUM, INK)],
        ));
        if tab != open {
            button.observe(
                move |_: On<PointerClick>, mut actions: MessageWriter<Action>| {
                    actions.write(tab.open());
                },
            );
        }
    }
}

fn filled(size: Vec2, color: Color) -> impl Bundle {
    (
        Node {
            width: Val::Px(size.x),
            height: Val::Px(size.y),
            ..default()
        },
        BackgroundColor(color),
    )
}

/// En haut du mur : combien de succes sont gagnes.
fn add_total(screen: &mut ChildSpawnerCommands, ui: &UiArt, done: usize) {
    screen
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..sized(GRID.x + TOTAL, 160.0, Vec2::new(WIDTH - TOTAL, 34.0))
            },
            enter(0.15, How::Slide(Vec2::X * 840.0)),
        ))
        .with_children(|row| {
            row.spawn((
                ImageNode::new(ui.trophy.clone()),
                Node {
                    width: Val::Px(34.0),
                    height: Val::Px(34.0),
                    ..default()
                },
            ));
            row.spawn((
                Node {
                    width: Val::Px(BAR + 8.0),
                    height: Val::Px(22.0),
                    border: UiRect::all(Val::Px(4.0)),
                    ..default()
                },
                BorderColor::all(Color::srgb_u8(35, 25, 40)),
                BackgroundColor(TROUGH),
            ))
            .with_child((
                Total(done as f32 / COUNT as f32),
                filled(Vec2::new(0.0, 14.0), GOLD),
            ));
            row.spawn(label(&format!("{done} / {COUNT}"), MEDIUM, GOLD));
        });
}

/// Le coin d'un succes sur le mur.
fn corner(index: usize) -> Vec2 {
    let (row, column) = (index / COLUMNS, index % COLUMNS);
    let missing = if row == LAST { COLUMNS - ENDING } else { 0 };
    let column = column as f32 + missing as f32 / 2.0;
    GRID + STEP * Vec2::new(column, row as f32)
}

/// Le succes des couleurs de tanuki : son image a un oeuf par pelage.
fn is_family(index: usize) -> bool {
    ACHIEVEMENTS[index].id == "coats"
}

/// L'oeuf de ce pelage dans l'image du succes (voir generate_achievements.py).
fn egg_place(coat: usize) -> Rect {
    const EDGES: [f32; 4] = [0.0, 15.0, 30.0, ICON];
    let (column, row) = (coat % 3, (coat / 3) as f32);
    let half = ICON / 2.0;
    Rect::new(
        EDGES[column],
        half * row,
        EDGES[column + 1],
        half * (row + 1.0),
    )
}

/// Les couleurs deja montees, par-dessus l'image dans l'ombre : on voit celles
/// qui manquent.
fn add_eggs(
    image: &mut ChildSpawnerCommands,
    icons: &Icons,
    coats: &BTreeSet<usize>,
    scale: f32,
    extra: impl Bundle + Clone,
) {
    let Some(index) = (0..COUNT).find(|&index| is_family(index)) else {
        return;
    };
    for place in coats.iter().map(|&coat| egg_place(coat)) {
        let shift = Vec2::X * ICON * index as f32;
        let rect = Rect::from_corners(place.min + shift, place.max + shift);
        let corner = place.min * scale;
        image.spawn((
            ImageNode::new(icons.0.clone()).with_rect(rect),
            sized(corner.x, corner.y, place.size() * scale),
            Pickable::IGNORE,
            extra.clone(),
        ));
    }
}

fn add_cell(
    screen: &mut ChildSpawnerCommands,
    icons: &Icons,
    (frame, glint): (&ImageNode, &ImageNode),
    index: usize,
    state: Status,
    coats: &BTreeSet<usize>,
) {
    let action = Action::Trophy;
    let framed = |image: usize| {
        let mut frame = frame.clone();
        if let Some(atlas) = &mut frame.texture_atlas {
            atlas.index = image;
        }
        (frame, sized(0.0, 0.0, Vec2::splat(CELL)), Pickable::IGNORE)
    };
    let place = corner(index);
    screen
        .spawn((
            Cell(index, 0.0),
            MenuButton { index, action },
            sized(place.x, place.y, Vec2::splat(CELL)),
            UiTransform::from_scale(Vec2::ZERO),
        ))
        .with_children(|cell| {
            cell.spawn(framed(usize::from(state.done)));
            let mut image = icon(icons, index);
            if !state.done {
                image.color = SHADOW;
            }
            let margin = (CELL - ICON) / 2.0;
            cell.spawn((
                image,
                sized(margin, margin, Vec2::splat(ICON)),
                Pickable::IGNORE,
            ))
            .with_children(|image| {
                if is_family(index) && !state.done {
                    add_eggs(image, icons, coats, 1.0, ());
                }
            });
            let part = state.value as f32 / ACHIEVEMENTS[index].goal as f32;
            if state.done {
                cell.spawn((
                    Twinkle(index),
                    glint.clone(),
                    sized(CELL - 26.0, 8.0, Vec2::splat(20.0)),
                    Visibility::Hidden,
                    Pickable::IGNORE,
                ));
            } else if part > 0.0 {
                // Deja commence : une petite barre en bas du cadre.
                let size = Vec2::new(CELL - 24.0, 6.0);
                cell.spawn((
                    sized(12.0, CELL - 17.0, size),
                    BackgroundColor(Color::srgb_u8(35, 25, 40)),
                    Pickable::IGNORE,
                ))
                .with_child((
                    filled(Vec2::new(size.x * part, size.y), GOLD),
                    Pickable::IGNORE,
                ));
            }
            cell.spawn((Chosen(index), framed(2), Visibility::Hidden));
        })
        .observe(
            move |_: On<PointerOver>, mut hovered: MessageWriter<Hovered>| {
                hovered.write(Hovered(index));
            },
        )
        .observe(
            move |_: On<PointerClick>, mut actions: MessageWriter<Action>| {
                actions.write(action);
            },
        );
}

/// L'alcove : les rayons, le succes, et son cadenas.
fn add_niche(
    screen: &mut ChildSpawnerCommands,
    icons: &Icons,
    image: &dyn Fn(&str) -> ImageNode,
    glint: &ImageNode,
    coats: &BTreeSet<usize>,
) {
    let size = NICHE * PIXEL;
    screen
        .spawn((
            image("niche"),
            sized(NICHE_PLACE.x, NICHE_PLACE.y, size),
            enter(0.1, How::Slide(Vec2::NEG_X * 480.0)),
        ))
        .with_children(|niche| {
            let floor = STAND * PIXEL;
            let middle = Vec2::new(size.x / 2.0, floor - SHOWN / 2.0);
            // Les rayons ne sortent pas de l'alcove.
            let inside = Vec2::new(size.x - 72.0, floor - 36.0);
            niche
                .spawn(Node {
                    overflow: Overflow::clip(),
                    border_radius: BorderRadius::top(Val::Px(68.0)),
                    ..sized(36.0, 36.0, inside)
                })
                .with_children(|inside| {
                    let rays = 450.0;
                    let corner = middle - 36.0 - rays / 2.0;
                    inside.spawn((
                        Halo,
                        image("rays").with_color(GOLD.with_alpha(0.35)),
                        sized(corner.x, corner.y, Vec2::splat(rays)),
                        Visibility::Hidden,
                    ));
                });
            let corner = middle - SHOWN / 2.0;
            niche
                .spawn((
                    Shown,
                    icon(icons, 0),
                    sized(corner.x, corner.y, Vec2::splat(SHOWN)),
                ))
                .with_children(|image| {
                    add_eggs(image, icons, coats, SHOWN / ICON, (Egg, Visibility::Hidden));
                });
            let lock = Vec2::new(13.0, 15.0) * PIXEL;
            let corner = middle + Vec2::new(22.0, 72.0 - lock.y);
            niche.spawn((
                Padlock,
                image("padlock"),
                sized(corner.x, corner.y, lock),
                Visibility::Hidden,
            ));
            for i in 0..SPARKS {
                niche.spawn((
                    Spark(i),
                    glint.clone(),
                    sized(middle.x - 12.0, middle.y - 12.0, Vec2::splat(25.0)),
                    Visibility::Hidden,
                ));
            }
        });
}

/// La plaque sous l'alcove : son nom, ce qu'il faut faire, et ou on en est.
fn add_plaque(screen: &mut ChildSpawnerCommands, ui: &UiArt) {
    let size = Vec2::new(NICHE.x * PIXEL, 172.0);
    screen
        .spawn((
            framed(ui.panel.clone()),
            sized(NICHE_PLACE.x, 482.0, size),
            enter(0.15, How::Slide(Vec2::NEG_X * 480.0)),
        ))
        .with_children(|plaque| {
            plaque
                .spawn(Node {
                    width: Val::Px(PLAQUE_BAR),
                    flex_direction: FlexDirection::Column,
                    ..at((size.x - PLAQUE_BAR) / 2.0, 10.0)
                })
                .with_children(|texts| {
                    texts.spawn((Line::Name, label(" ", MEDIUM, GOLD)));
                    texts.spawn((
                        Line::Text,
                        label(" ", MEDIUM, CREAM),
                        bevy::text::LineHeight::Px(26.0),
                    ));
                });
            plaque
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..at((size.x - PLAQUE_BAR) / 2.0, 102.0)
                })
                .with_children(|row| {
                    row.spawn((
                        PlaqueCheck,
                        icon_image(ui, editor::CHECK, 24.0),
                        Visibility::Hidden,
                    ));
                    row.spawn((Line::Count, label(" ", MEDIUM, GOLD)));
                });
            plaque
                .spawn((
                    sized(
                        (size.x - PLAQUE_BAR) / 2.0,
                        141.0,
                        Vec2::new(PLAQUE_BAR, 12.0),
                    ),
                    BackgroundColor(TROUGH),
                ))
                .with_child((PlaqueBar, filled(Vec2::new(0.0, 12.0), GOLD)));
        });
}

#[derive(Component)]
struct PlaqueCheck;

/// Le succes choisi monte sur le piedestal. Sur "Retour", le dernier y reste.
fn look(
    time: Res<Time>,
    selection: Res<Selection>,
    mut actions: MessageReader<Action>,
    hall: Single<(&mut Clock, &mut Hall)>,
) {
    let (mut clock, mut hall) = hall.into_inner();
    clock.now += tick(&time);
    if selection.index < COUNT && selection.index != hall.shown {
        hall.shown = selection.index;
        hall.since = clock.now;
        hall.touched = None;
    }
    if actions
        .read()
        .any(|action| matches!(action, Action::Trophy))
    {
        hall.touched = Some(clock.now);
    }
}

/// Avance de 0 a 1, de plus en plus doucement.
pub fn eased(age: f32, time: f32) -> f32 {
    1.0 - (1.0 - (age / time).clamp(0.0, 1.0)).powi(3)
}

#[allow(clippy::type_complexity)]
fn move_cells(
    time: Res<Time>,
    clock: Single<&Clock>,
    selection: Res<Selection>,
    mut cells: Query<(&mut Cell, &mut UiTransform, &mut ZIndex)>,
    mut chosen: Query<(&Chosen, &mut Visibility)>,
    mut twinkles: Query<(&Twinkle, &mut ImageNode, &mut Visibility), Without<Chosen>>,
    mut total: Single<(&Total, &mut Node)>,
) {
    let now = clock.now;
    let quick = 1.0 - (-18.0 * time.delta_secs()).exp();
    for (mut cell, mut transform, mut depth) in &mut cells {
        let is_chosen = cell.0 == selection.index;
        cell.1 += (f32::from(is_chosen) - cell.1) * quick;
        let rank = cell.0 % COLUMNS + cell.0 / COLUMNS;
        let age = now - CELLS - CELL_DELAY * rank as f32;
        let scale = overshoot(age / 0.3).max(0.0) * (1.0 + 0.12 * cell.1);
        transform.scale = Vec2::splat(scale);
        // Il passe devant ses voisins.
        depth.set_if_neq(ZIndex(i32::from(is_chosen)));
    }
    for (&Chosen(index), mut visibility) in &mut chosen {
        visibility.set_if_neq(if index == selection.index {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (&Twinkle(index), mut image, mut visibility) in &mut twinkles {
        // Chacun brille un court instant, a son tour.
        let age = (now + index as f32 * 1.37) % 4.3;
        if age < 0.5 && now > 1.0 {
            visibility.set_if_neq(Visibility::Inherited);
            if let Some(atlas) = &mut image.texture_atlas {
                atlas.index = [0, 1, 2, 3][(age * 8.0) as usize % 4];
            }
        } else {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
    let (part, node) = &mut *total;
    node.width = Val::Px(BAR * part.0 * eased(now - FILLING, FILL_TIME));
}

#[allow(clippy::type_complexity)]
fn show(
    hall: Single<(&Clock, &Hall)>,
    shown: Single<(&mut ImageNode, &mut UiTransform), With<Shown>>,
    halo: Single<(&mut UiTransform, &mut Visibility), (With<Halo>, Without<Shown>)>,
    lock: Single<
        (&mut UiTransform, &mut Visibility),
        (With<Padlock>, Without<Shown>, Without<Halo>),
    >,
    mut sparks: Query<
        (&Spark, &mut UiTransform, &mut ImageNode, &mut Visibility),
        (Without<Shown>, Without<Halo>, Without<Padlock>),
    >,
    mut eggs: Query<&mut Visibility, (With<Egg>, Without<Spark>, Without<Halo>, Without<Padlock>)>,
) {
    let (clock, hall) = *hall;
    let now = clock.now;
    let done = hall.states[hall.shown].done;
    let seen = |yes: bool| {
        if yes {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    let touched = hall.touched.map_or(f32::MAX, |at| now - at);
    let pop = overshoot((now - hall.since) / 0.32).max(0.0);

    let (mut image, mut transform) = shown.into_inner();
    let corner = Vec2::new(hall.shown as f32 * ICON, 0.0);
    let rect = Some(Rect::from_corners(corner, corner + ICON));
    let color = if done { Color::WHITE } else { SHADOW };
    if image.rect != rect || image.color != color {
        image.rect = rect;
        image.color = color;
    }
    // Gagne, il flotte dans la lumiere, et saute quand on le touche.
    let lift = if done {
        let hop = (touched / 0.4).clamp(0.0, 1.0) * std::f32::consts::PI;
        10.0 + 5.0 * (now * 2.2).sin() + 24.0 * hop.sin()
    } else {
        0.0
    };
    transform.translation = Val2::px(0.0, -lift);
    transform.scale = Vec2::splat(pop);

    let (mut transform, mut visibility) = halo.into_inner();
    visibility.set_if_neq(seen(done));
    transform.rotation = Rot2::radians(now * 0.35);
    transform.scale = Vec2::splat(pop.min(1.0));

    let (mut transform, mut visibility) = lock.into_inner();
    // La famille des tanukis montre deja ce qui manque : il le cacherait.
    let family = is_family(hall.shown);
    visibility.set_if_neq(seen(!done && !family));
    for mut visibility in &mut eggs {
        visibility.set_if_neq(seen(family && !done));
    }
    let shake = if touched < SHAKE {
        0.35 * (touched * 45.0).sin() * (1.0 - touched / SHAKE)
    } else {
        0.0
    };
    transform.rotation = Rot2::radians(shake);
    transform.scale = Vec2::splat(pop);

    // Des etincelles a chaque succes gagne qu'on regarde.
    let burst = (now - hall.since).min(touched);
    for (&Spark(i), mut transform, mut image, mut visibility) in &mut sparks {
        let age = burst - 0.012 * i as f32;
        let t = age / SPARK_TIME;
        if !done || !(0.0..1.0).contains(&t) {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        let angle = std::f32::consts::TAU * i as f32 / SPARKS as f32;
        let far = (50.0 + 80.0 * eased(age, SPARK_TIME)) * if i % 2 == 0 { 1.0 } else { 0.7 };
        let place = Vec2::from_angle(angle) * far;
        transform.translation = Val2::px(place.x, place.y);
        transform.scale = Vec2::splat(1.2 * (1.0 - t * t));
        if let Some(atlas) = &mut image.texture_atlas {
            atlas.index = 1 + (age * 14.0) as usize % 3;
        }
    }
}

#[allow(clippy::type_complexity)]
fn write_plaque(
    hall: Single<(&Clock, &Hall)>,
    mut lines: Query<(&Line, &mut Text, &mut TextColor)>,
    mut bar: Single<&mut Node, With<PlaqueBar>>,
    mut check: Single<(&mut Visibility, &mut Node), (With<PlaqueCheck>, Without<PlaqueBar>)>,
) {
    let (clock, hall) = *hall;
    let achievement = &ACHIEVEMENTS[hall.shown];
    let Status { done, value } = hall.states[hall.shown];
    for (line, mut text, mut color) in &mut lines {
        let (wanted, tint) = match line {
            Line::Name => (
                tr(achievement.names.0, achievement.names.1).to_string(),
                if done { GOLD } else { CREAM },
            ),
            Line::Text => (
                tr(achievement.texts.0, achievement.texts.1).to_string(),
                CREAM,
            ),
            Line::Count if done => (
                tr("Débloqué !", "Unlocked!").to_string(),
                Color::srgb(0.55, 0.9, 0.45),
            ),
            Line::Count if achievement.goal > 1 => {
                (format!("{value} / {}", achievement.goal), CREAM)
            }
            Line::Count => (tr("À débloquer", "Locked").to_string(), FAINT),
        };
        text.set_if_neq(Text(wanted));
        color.set_if_neq(TextColor(tint));
    }
    let part = hall.part(hall.shown) * eased(clock.now - hall.since, 0.5);
    bar.width = Val::Px(PLAQUE_BAR * part);
    let (visibility, node) = &mut *check;
    let (wanted, display) = if done {
        (Visibility::Inherited, Display::Flex)
    } else {
        (Visibility::Hidden, Display::None)
    };
    visibility.set_if_neq(wanted);
    if node.display != display {
        node.display = display;
    }
}

/// Les bannieres se balancent sous leur barre.
fn sway(clock: Single<&Clock>, mut banners: Query<(&Banner, &mut UiTransform)>) {
    for (&Banner(late), mut transform) in &mut banners {
        let angle = 0.05 * (clock.now * 1.3 + late).sin();
        let arm = BANNER.y * PIXEL / 2.0;
        transform.rotation = Rot2::radians(angle);
        transform.translation = Val2::px(-arm * angle.sin(), arm * (angle.cos() - 1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_walk_along_the_wall() {
        assert_eq!([step(0, 1, 0), step(0, -1, 0), step(9, 1, 0)], [1, 0, 9]);
        assert_eq!([step(3, 0, 1), step(13, 0, -1)], [13, 3]);
        assert_eq!([step(3, 0, -1), step(30, 0, 1)], [BACK, 40]);
        assert_eq!([step(BACK, 0, 1), step(BACK, 0, -1)], [5, LEGEND]);
        // La derniere ligne n'en a que trois, sous les colonnes du milieu.
        assert_eq!([step(34, 0, 1), step(35, 0, 1)], [40, 41]);
        assert_eq!([step(36, 0, 1), step(39, 0, 1)], [LEGEND; 2]);
        assert_eq!([step(40, 0, -1), step(LEGEND, 0, -1)], [34, 36]);
        assert_eq!([step(40, 0, 1), step(LEGEND, 0, 1)], [BACK; 2]);
        assert_eq!([step(LEGEND, 1, 0), step(LEGEND, -1, 0)], [LEGEND, 41]);
        assert_eq!(step(BACK, 1, 0), BACK);
        assert_eq!((LAST, ENDING), (4, 3));
    }

    /// Un oeuf par pelage, cote a cote, sans depasser de l'image.
    #[test]
    fn eggs_fill_the_family_picture() {
        let area: f32 = (0..COATS)
            .map(|coat| egg_place(coat).size().element_product())
            .sum();
        assert_eq!(area, ICON * ICON);
        assert_eq!(egg_place(COATS - 1).max, Vec2::splat(ICON));
        assert_eq!((0..COUNT).filter(|&index| is_family(index)).count(), 1);
    }

    #[test]
    fn the_wall_fits_the_screen() {
        assert!(GRID.x + WIDTH <= SCREEN.x - 32.0);
        let bottom = corner(LEGEND).y + CELL;
        assert!(bottom < 600.0, "{bottom}");
    }

    #[test]
    fn the_images_match() {
        let size = |name: &str| {
            let png = std::fs::read(format!("assets/ui/{name}.png")).unwrap();
            [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()))
        };
        assert_eq!(size("trophy_frame"), [(FRAME.x + 2) * 3, FRAME.y + 2]);
        assert_eq!(size("niche"), [NICHE.x as u32, NICHE.y as u32]);
        assert_eq!(size("banner"), [BANNER.x as u32, BANNER.y as u32]);
        assert_eq!(size("hall_ribbon"), size("ribbon"));
        assert_eq!(size("achievements"), [48 * COUNT as u32, 48]);
    }
}
