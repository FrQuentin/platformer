//! Le carnet des statistiques : un livre ouvert sur un bureau, dont on tourne
//! les pages. Ses images viennent de generate_journal.py.

use std::f32::consts::{PI, TAU};

use super::*;
use crate::{
    difficulty::{Difficulty, FACES},
    editor::icon_image,
    gamepad::{ShownWithPad, icon_index, pad_icon, spawn_menu_bar},
    hero::pose,
    medal::PER_LEVEL,
    menu::{Action, Hovered, Selection, add_back},
    results::{Clock, How, SCREEN, add_ribbon, at, enter, play, sized},
    shop::{Doll, OutfitArt, spawn_doll},
    sound::Sfx,
    ui::{BIG, MEDIUM, MenuButton, SMALL, UiArt, button, label},
};

/// Les doubles pages, puis le bouton "Retour".
const LEAVES: usize = 4;
const BACK: usize = LEAVES;

const INK: Color = Color::srgb_u8(74, 46, 44);
const FADED: Color = Color::srgb_u8(134, 98, 80);
const RED: Color = Color::srgb_u8(176, 48, 56);
const LEADER: Color = Color::srgba_u8(134, 98, 80, 70);
/// Le bureau, au-dela de son image sur les ecrans hauts.
const DESK: Color = Color::srgb_u8(70, 42, 46);

const PIXEL: f32 = 4.0;
const BOOK: Vec2 = Vec2::new(280.0, 119.0);
const BOOK_PLACE: Vec2 = Vec2::new(80.0, 192.0);
/// Une page, et la place de celle de droite dans le livre.
const PAGE: Vec2 = Vec2::new(132.0, 107.0);
const RIGHT_PAGE: Vec2 = Vec2::new(140.0, 4.0);
/// Ce qu'on ecrit sur une page.
const WIDTH: f32 = 440.0;
const ROW: f32 = 40.0;
const LONG: usize = 18;
const TAB: Vec2 = Vec2::new(220.0, 52.0);
const PHOTO: Vec2 = Vec2::new(104.0, 66.0);

/// Les graphiques : la place d'un monde, et la barre la plus haute.
const SLOT: f32 = 29.0;
const TALLEST: f32 = 214.0;

/// Quand le carnet est pose, on peut lire.
const READING: f32 = 0.45;
const TURN: f32 = 0.42;
/// Les lignes s'ecrivent l'une apres l'autre, et les nombres se comptent.
const ROW_DELAY: f32 = 0.05;
const COUNTING: f32 = 0.6;

/// La double page ouverte.
#[derive(Resource, Default)]
pub struct Leaf(pub usize);

/// Une petite image devant une ligne.
#[derive(Clone, Copy)]
enum Picture {
    /// Celle d'un succes.
    Trophy(usize),
    /// Une image de assets/ui.
    Ui(&'static str),
    /// Une icone de l'editeur.
    Icon(usize),
}
use Picture::{Icon, Trophy, Ui};

/// Les images des lignes, dans l'ordre de `sections`.
const PICTURES: [&[Picture]; 5] = [
    &[
        Trophy(11),
        Icon(FACES + Difficulty::ALL.len() + 2),
        Trophy(7),
        Trophy(0),
        Trophy(9),
        Trophy(39),
    ],
    &[
        Ui("progress_hero"),
        Trophy(14),
        Ui("flame_full"),
        Trophy(27),
        Trophy(26),
        Trophy(15),
        Trophy(22),
        Ui("swim"),
    ],
    &[
        Trophy(12),
        Trophy(27),
        Trophy(24),
        Ui("star_full"),
        Trophy(4),
        Trophy(13),
    ],
    &[Trophy(18), Trophy(30)],
    &[Ui("heart_empty"), Ui("cross"), Trophy(17), Trophy(8)],
];

/// Le nom des doubles pages, dans l'ordre de journal_icons.png.
const NAMES: [(&str, &str); LEAVES] = [
    ("Aventure", "Adventure"),
    ("Mouvements", "Moves"),
    ("Combats", "Fights"),
    ("Mésaventures", "Mishaps"),
];

/// Ce que Kitsu montre sur la photo.
const MOVES: [(&str, &str); 5] = [
    ("Course", "Running"),
    ("Saut", "Jump"),
    ("Dash", "Dash"),
    ("Attaque vers le bas", "Ground pound"),
    ("Nage", "Swimming"),
];
const MOVE_TIME: f32 = 1.8;

/// La page qu'on tourne.
#[derive(Component)]
struct Journal {
    leaf: usize,
    from: usize,
    turned: f32,
}

/// Un cote d'une double page.
#[derive(Component)]
struct Side {
    leaf: usize,
    right: bool,
}

impl Journal {
    /// Va-t-on vers la fin du carnet ? De la derniere page a la premiere aussi.
    fn forward(&self) -> bool {
        (self.leaf + LEAVES - self.from) % LEAVES <= LEAVES / 2
    }

    /// Depuis quand ce cote est decouvert. `None` : il ne se voit pas.
    fn age(&self, side: &Side, now: f32) -> Option<f32> {
        let turning = now - self.turned;
        if self.from == self.leaf || turning >= TURN {
            // Le cote ou la page se pose n'apparait qu'a la fin.
            let landed = side.right != self.forward() && self.from != self.leaf;
            let since = if landed { turning - TURN } else { turning };
            return (side.leaf == self.leaf).then_some(since);
        }
        // Dessous, la page suivante se decouvre ; en face, l'ancienne attend.
        if side.right == self.forward() {
            (side.leaf == self.leaf).then_some(turning)
        } else {
            (side.leaf == self.from).then_some(f32::MAX)
        }
    }
}

/// Un morceau qui apparait sur sa page, avec ce retard.
#[derive(Component)]
struct Written(f32);
/// Un nombre qui se compte.
#[derive(Component)]
struct Counted {
    text: String,
    delay: f32,
}
/// La barre d'un graphique : sa hauteur finale et son retard.
#[derive(Component)]
struct Growing(f32, f32);

#[derive(Component)]
struct TurningLeaf;
#[derive(Component)]
struct Bookmark(usize);
#[derive(Component)]
struct Model;
#[derive(Component)]
struct Caption;
#[derive(Component)]
struct Flame;
#[derive(Component)]
struct Needle;

pub struct JournalPlugin;

impl Plugin for JournalPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Leaf>()
            .add_systems(OnEnter(AppState::Stats), spawn_journal)
            .add_systems(
                Update,
                (open_leaf, turn_leaf, write, grow, pose_model, decorate)
                    .chain()
                    .before(play)
                    .run_if(in_state(AppState::Stats)),
            );
    }
}

/// Gauche, droite, L1 et R1 tournent les pages, d'ou qu'on soit. Rend le
/// bouton choisi : le marque-page ouvert, ou "Retour".
pub fn turn_pages(index: usize, leaf: &mut Leaf, right: i32, down: i32, turn: i32) -> usize {
    // Un clic vient peut-etre de choisir un autre marque-page.
    if index < BACK {
        leaf.0 = index;
    }
    let shift = (right + turn).signum();
    if shift != 0 {
        leaf.0 = (leaf.0 as i32 + shift).rem_euclid(LEAVES as i32) as usize;
    }
    match (index >= BACK, down != 0) {
        (true, false) | (false, true) => BACK,
        _ => leaf.0,
    }
}

/// Ce qu'il faut pour remplir les pages.
struct Pen<'a> {
    ui: &'a UiArt,
    outfits: &'a OutfitArt,
    assets: &'a AssetServer,
    levels: &'a Levels,
}

impl Pen<'_> {
    fn image(&self, name: &str) -> ImageNode {
        ImageNode::new(self.assets.load(format!("ui/{name}.png")))
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_journal(
    mut commands: Commands,
    (ui, outfits, assets): (Res<UiArt>, Res<OutfitArt>, Res<AssetServer>),
    stats: Res<Stats>,
    progress: Res<Progress>,
    best: Res<BestTimes>,
    medals: Res<Medals>,
    levels: Res<Levels>,
    mut leaf: ResMut<Leaf>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    leaf.0 = 0;
    commands.insert_resource(Selection::at(0));
    let sections = sections(&stats, &progress, &best, &medals, &levels);
    let pen = Pen {
        ui: &ui,
        outfits: &outfits,
        assets: &assets,
        levels: &levels,
    };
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
    let candle = strip("candle", UVec2::new(18, 40), 4);
    let icons = strip("journal_icons", UVec2::splat(16), LEAVES);

    commands
        .spawn((
            DespawnOnExit(AppState::Stats),
            Clock::default(),
            Journal {
                leaf: 0,
                from: 0,
                turned: READING,
            },
            GlobalZIndex(1),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(DESK),
        ))
        .with_children(|root| {
            let size = Vec2::new(640.0, 180.0) * PIXEL;
            root.spawn((
                pen.image("desk"),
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
                let size = Vec2::new(18.0, 40.0) * PIXEL;
                screen.spawn((Flame, candle, sized(4.0, 330.0, size)));
                let size = Vec2::new(19.0, 46.0) * PIXEL;
                screen.spawn((pen.image("inkwell"), sized(1202.0, 420.0, size)));
                let size = Vec2::new(33.0, 37.0) * PIXEL;
                screen
                    .spawn((pen.image("compass"), sized(1100.0, 20.0, size)))
                    .with_child((
                        Needle,
                        pen.image("compass_needle"),
                        sized(24.0, 36.0, Vec2::splat(21.0 * PIXEL)),
                    ));
                let title = tr("Statistiques", "Statistics");
                add_ribbon(screen, pen.image("ribbon"), title, 0.05);
                add_bookmarks(screen, &ui, &icons);
                let size = BOOK * PIXEL;
                screen
                    .spawn((
                        pen.image("journal"),
                        sized(BOOK_PLACE.x, BOOK_PLACE.y, size),
                        enter(0.05, How::Slide(Vec2::Y * 560.0)),
                    ))
                    .with_children(|book| {
                        let side = |leaf: usize, right: bool| Side { leaf, right };
                        add_side(book, side(0, false), |page| {
                            add_section(page, &pen, &sections, 0);
                        });
                        let (play_time, deaths) = (&stats.seconds, &stats.deaths);
                        add_side(book, side(0, true), |page| {
                            let title = tr("Temps par monde", "Time per world");
                            let value = |level| play_time.get(&level).copied().unwrap_or(0.0);
                            add_chart(page, &pen, title, value, duration);
                        });
                        add_side(book, side(1, false), |page| {
                            add_section(page, &pen, &sections, 1);
                        });
                        add_side(book, side(1, true), |page| add_photo(page, &pen));
                        add_side(book, side(2, false), |page| {
                            add_section(page, &pen, &sections, 2);
                        });
                        add_side(book, side(2, true), |page| {
                            add_section(page, &pen, &sections, 3);
                            add_medals(page, &pen, &medals);
                        });
                        add_side(book, side(3, false), |page| {
                            add_section(page, &pen, &sections, 4);
                        });
                        add_side(book, side(3, true), |page| {
                            let title = tr("Morts par monde", "Deaths per world");
                            let value = |level| f64::from(deaths.get(&level).copied().unwrap_or(0));
                            add_chart(page, &pen, title, value, |deaths| number(deaths as u32));
                        });
                        let (place, size) = (RIGHT_PAGE * PIXEL, PAGE * PIXEL);
                        book.spawn((
                            TurningLeaf,
                            pen.image("leaf"),
                            sized(place.x, place.y, size),
                            Visibility::Hidden,
                        ));
                    });
                screen
                    .spawn((at(24.0, 24.0), enter(0.15, How::Slide(Vec2::NEG_X * 260.0))))
                    .with_children(|place| add_back(place, &ui, BACK, Vec2::new(210.0, 52.0)));
                spawn_menu_bar(screen, &ui, true);
            });
        });
}

/// Les marque-pages depassent en haut du carnet.
fn add_bookmarks(screen: &mut ChildSpawnerCommands, ui: &UiArt, icons: &ImageNode) {
    let shoulder = |button: GamepadButton| {
        (
            ShownWithPad(true),
            Node::default(),
            children![pad_icon(ui, icon_index(button))],
        )
    };
    screen
        .spawn((
            Node {
                width: Val::Px(SCREEN.x),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..at(0.0, 156.0)
            },
            enter(0.05, How::Slide(Vec2::Y * 560.0)),
        ))
        .with_children(|line| {
            line.spawn(shoulder(GamepadButton::LeftTrigger));
            for (index, (french, english)) in NAMES.into_iter().enumerate() {
                let mut icon = icons.clone();
                if let Some(atlas) = &mut icon.texture_atlas {
                    atlas.index = index;
                }
                line.spawn((
                    Bookmark(index),
                    button(ui, index, Action::NextLeaf, TAB),
                    children![
                        (icon, sized(14.0, 5.0, Vec2::splat(32.0)), Pickable::IGNORE,),
                        (
                            label(tr(french, english), MEDIUM, INK),
                            Node {
                                margin: UiRect::new(
                                    Val::Px(34.0),
                                    Val::ZERO,
                                    Val::ZERO,
                                    Val::Px(8.0),
                                ),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ),
                    ],
                ))
                .observe(
                    move |_: On<PointerClick>, mut hovered: MessageWriter<Hovered>| {
                        hovered.write(Hovered(index));
                    },
                );
            }
            line.spawn(shoulder(GamepadButton::RightTrigger));
        });
}

fn add_side(
    book: &mut ChildSpawnerCommands,
    side: Side,
    content: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let page = PAGE * PIXEL;
    let left = if side.right {
        RIGHT_PAGE.x * PIXEL + 36.0
    } else {
        8.0 * PIXEL + page.x - 36.0 - WIDTH
    };
    book.spawn((
        side,
        Node {
            flex_direction: FlexDirection::Column,
            display: Display::None,
            ..sized(
                left,
                RIGHT_PAGE.y * PIXEL + 16.0,
                Vec2::new(WIDTH, page.y - 32.0),
            )
        },
    ))
    .with_children(content);
}

/// Un titre souligne, a l'encre rouge.
fn add_title(page: &mut ChildSpawnerCommands, title: &str) {
    page.spawn((
        Written(0.0),
        Node {
            height: Val::Px(48.0),
            flex_shrink: 0.0,
            border: UiRect::bottom(Val::Px(4.0)),
            margin: UiRect::bottom(Val::Px(8.0)),
            ..default()
        },
        BorderColor::all(RED.with_alpha(0.5)),
        children![label(title, BIG, RED)],
    ));
}

fn add_section(page: &mut ChildSpawnerCommands, pen: &Pen, sections: &[Section], index: usize) {
    let section = &sections[index];
    add_title(page, section.title);
    for (i, ((name, value), picture)) in section.rows.iter().zip(PICTURES[index]).enumerate() {
        let delay = ROW_DELAY * (i + 1) as f32;
        page.spawn((
            Written(delay),
            Node {
                height: Val::Px(ROW),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                ..default()
            },
        ))
        .with_children(|row| {
            row.spawn(Node {
                width: Val::Px(30.0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|place| add_picture(place, pen, *picture));
            row.spawn(label(name, MEDIUM, INK));
            // Un long nom de monde s'ecrit plus petit, pour tenir sur la ligne.
            let size = if value.chars().count() > LONG {
                SMALL
            } else {
                MEDIUM
            };
            // Le trait qui mene au nombre.
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    height: Val::Px(2.0),
                    margin: UiRect::top(Val::Px(14.0)),
                    ..default()
                },
                BackgroundColor(LEADER),
            ));
            row.spawn((
                Counted {
                    text: value.clone(),
                    delay,
                },
                label(value, size, RED),
            ));
        });
    }
}

fn add_picture(place: &mut ChildSpawnerCommands, pen: &Pen, picture: Picture) {
    const SIDE: f32 = 24.0;
    match picture {
        Icon(index) => {
            place.spawn(icon_image(pen.ui, index, SIDE));
        }
        Trophy(index) => {
            let corner = Vec2::new(index as f32 * 48.0, 0.0);
            let rect = Rect::from_corners(corner, corner + 48.0);
            place.spawn((
                pen.image("achievements").with_rect(rect),
                Node {
                    width: Val::Px(SIDE),
                    height: Val::Px(SIDE),
                    ..default()
                },
            ));
        }
        Ui(name) => {
            place.spawn((
                pen.image(name),
                Node {
                    height: Val::Px(SIDE),
                    ..default()
                },
            ));
        }
    }
}

/// La couleur d'un monde sur les graphiques.
fn tint(level: usize) -> Color {
    Color::hsl((level as f32 * 47.0) % 360.0, 0.52, 0.52)
}

/// Une barre par monde. La plus haute porte sa valeur.
fn add_chart(
    page: &mut ChildSpawnerCommands,
    pen: &Pen,
    title: &str,
    value: impl Fn(usize) -> f64,
    write: impl Fn(f64) -> String,
) {
    add_title(page, title);
    let bars: Vec<_> = pen
        .levels
        .names()
        .map(|(level, name)| (level, name, value(level)))
        .collect();
    let top = bars.iter().max_by(|a, b| a.2.total_cmp(&b.2));
    let Some(&(best, name, most)) = top.filter(|top| top.2 > 0.0) else {
        page.spawn((
            Written(0.2),
            label(tr("Rien pour l'instant !", "Nothing yet!"), MEDIUM, FADED),
        ));
        return;
    };
    page.spawn((
        Node {
            height: Val::Px(TALLEST + 24.0),
            flex_shrink: 0.0,
            align_items: AlignItems::End,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(6.0),
            border: UiRect::bottom(Val::Px(4.0)),
            ..default()
        },
        BorderColor::all(FADED),
    ))
    .with_children(|chart| {
        for &(level, _, value) in &bars {
            // Meme une petite valeur se voit.
            let height = if value > 0.0 {
                ((value / most) as f32 * TALLEST).max(6.0)
            } else {
                0.0
            };
            let border = UiRect::new(Val::Px(2.0), Val::Px(2.0), Val::Px(2.0), Val::ZERO);
            let mut bar = chart.spawn((
                Growing(height, 0.03 * level as f32),
                Node {
                    width: Val::Px(SLOT - 6.0),
                    border: if value > 0.0 { border } else { UiRect::ZERO },
                    ..default()
                },
                BackgroundColor(tint(level)),
                BorderColor::all(INK),
            ));
            if level == best {
                bar.with_child((
                    pen.image("star_full"),
                    sized(-4.0, -32.0, Vec2::splat(28.0)),
                ));
            }
        }
    });
    page.spawn(Node {
        justify_content: JustifyContent::Center,
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|line| {
        for (level, ..) in &bars {
            line.spawn(Node {
                width: Val::Px(SLOT),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_child(label(&level.to_string(), SMALL, FADED));
        }
    });
    let record = format!("{name} : {}", write(most));
    let record = tr(record.clone(), record.replace(" : ", ": "));
    page.spawn((
        Written(0.5),
        Node {
            justify_content: JustifyContent::Center,
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        },
        children![label(&record, MEDIUM, INK)],
    ));
}

/// La photo : Kitsu y montre ses mouvements, l'un apres l'autre.
fn add_photo(page: &mut ChildSpawnerCommands, pen: &Pen) {
    let size = PHOTO * PIXEL;
    page.spawn((
        Written(0.1),
        pen.image("photo"),
        Node {
            margin: UiRect::new(Val::Px(12.0), Val::ZERO, Val::Px(52.0), Val::ZERO),
            width: Val::Px(size.x),
            height: Val::Px(size.y),
            flex_shrink: 0.0,
            ..default()
        },
    ))
    .with_children(|photo| {
        // Il ne sort pas de l'image.
        let inside = Vec2::new(96.0, 52.0) * PIXEL;
        photo
            .spawn(Node {
                overflow: Overflow::clip(),
                ..sized(4.0 * PIXEL, 4.0 * PIXEL, inside)
            })
            .with_children(|inside| {
                inside
                    .spawn((Model, Doll::default(), at(192.0, 43.0 * PIXEL)))
                    .with_children(|doll| spawn_doll(doll, pen.outfits, 4.0));
            });
        photo
            .spawn(Node {
                justify_content: JustifyContent::Center,
                ..sized(0.0, 222.0, Vec2::new(size.x, 34.0))
            })
            .with_child((Caption, label(" ", MEDIUM, INK)));
    });
}

/// Les grosses pieces de chaque monde.
fn add_medals(page: &mut ChildSpawnerCommands, pen: &Pen, medals: &Medals) {
    page.spawn(Node {
        justify_content: JustifyContent::Center,
        margin: UiRect::top(Val::Px(28.0)),
        ..default()
    })
    .with_children(|line| {
        for (level, _) in pen.levels.names() {
            let taken = medals.get(level);
            line.spawn((
                Written(0.15 + 0.03 * level as f32),
                Node {
                    width: Val::Px(SLOT),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(6.0),
                    ..default()
                },
            ))
            .with_children(|column| {
                for taken in taken.into_iter().take(PER_LEVEL) {
                    let image = if taken {
                        ImageNode::new(pen.ui.medal_full.clone())
                    } else {
                        // Une simple trace sur le papier.
                        ImageNode::new(pen.ui.medal_empty.clone())
                            .with_color(Color::WHITE.with_alpha(0.3))
                    };
                    column.spawn((
                        image,
                        Node {
                            width: Val::Px(26.0),
                            height: Val::Px(26.0),
                            ..default()
                        },
                    ));
                }
                column.spawn(label(&level.to_string(), SMALL, FADED));
            });
        }
    });
}

/// Le marque-page choisi ouvre sa page.
fn open_leaf(
    time: Res<Time>,
    mut actions: MessageReader<Action>,
    mut selection: ResMut<Selection>,
    mut leaf: ResMut<Leaf>,
    journal: Single<(&mut Clock, &mut Journal)>,
    mut sfx: MessageWriter<Sfx>,
) {
    let (mut clock, mut journal) = journal.into_inner();
    clock.now += step(&time);
    if selection.index < LEAVES {
        // Un clic a pu choisir un autre marque-page.
        if actions
            .read()
            .any(|action| matches!(action, Action::NextLeaf))
        {
            selection.index = (selection.index + 1) % LEAVES;
        }
        leaf.0 = selection.index;
    }
    if leaf.0 != journal.leaf {
        journal.from = journal.leaf;
        journal.leaf = leaf.0;
        journal.turned = clock.now;
        sfx.write(Sfx::Pop);
    }
}

/// La largeur de la page qui tourne, et si elle est encore a droite.
fn folded(turning: f32, forward: bool) -> (f32, bool) {
    let t = (turning / TURN).clamp(0.0, 1.0);
    ((t * PI).cos().abs(), (t < 0.5) == forward)
}

#[allow(clippy::type_complexity)]
fn turn_leaf(
    time: Res<Time>,
    journal: Single<(&Clock, &Journal)>,
    mut sides: Query<(&Side, &mut Node)>,
    page: Single<(&mut UiTransform, &mut ImageNode, &mut Visibility), With<TurningLeaf>>,
    mut bookmarks: Query<
        (&Bookmark, &mut UiTransform, &mut ImageNode),
        (With<MenuButton>, Without<TurningLeaf>),
    >,
) {
    let (clock, journal) = *journal;
    for (side, mut node) in &mut sides {
        let display = if journal.age(side, clock.now).is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    let (mut transform, mut image, mut visibility) = page.into_inner();
    let turning = clock.now - journal.turned;
    if journal.from == journal.leaf || turning >= TURN {
        visibility.set_if_neq(Visibility::Hidden);
    } else {
        visibility.set_if_neq(Visibility::Inherited);
        let (width, on_right) = folded(turning, journal.forward());
        // Elle reste accrochee a la reliure.
        let half = PAGE.x * PIXEL / 2.0;
        let shift = if on_right {
            -half * (1.0 - width)
        } else {
            -half * (1.0 + width)
        };
        transform.translation = Val2::px(shift, 0.0);
        transform.scale = Vec2::new(width, 1.0);
        // Debout, elle est a l'ombre.
        let light = 0.72 + 0.28 * width;
        image.color = Color::srgb(light, light, light);
    }
    let quick = 1.0 - (-18.0 * time.delta_secs()).exp();
    for (&Bookmark(index), mut transform, mut image) in &mut bookmarks {
        let is_open = index == journal.leaf;
        let wanted = if is_open { 1.05 } else { 0.95 };
        let scale = transform.scale.x + (wanted - transform.scale.x) * quick;
        transform.scale = Vec2::splat(scale);
        let color = if is_open {
            Color::WHITE
        } else {
            Color::srgb(0.78, 0.72, 0.72)
        };
        if image.color != color {
            image.color = color;
        }
    }
}

/// Le nombre pendant qu'il se compte : seuls ses premiers chiffres bougent.
fn counted(text: &str, part: f32) -> String {
    let (first, rest) = text.split_once(" / ").unwrap_or((text, ""));
    let digits: String = first.chars().filter(|&c| c != ' ' && c != ',').collect();
    let Ok(value) = digits.parse::<u32>() else {
        return text.into();
    };
    if part >= 1.0 {
        return text.into();
    }
    let shown = number((value as f32 * part) as u32);
    if rest.is_empty() {
        shown
    } else {
        format!("{shown} / {rest}")
    }
}

/// Les lignes apparaissent l'une apres l'autre sur la page decouverte.
fn write(
    journal: Single<(&Clock, &Journal)>,
    sides: Query<&Side>,
    parents: Query<&ChildOf>,
    mut written: Query<(Entity, &Written, &mut UiTransform, &mut Visibility)>,
    mut numbers: Query<(Entity, &Counted, &mut Text)>,
) {
    let (clock, journal) = *journal;
    let age = |entity: Entity| {
        let side = parents
            .iter_ancestors(entity)
            .find_map(|parent| sides.get(parent).ok())?;
        journal.age(side, clock.now)
    };
    for (entity, &Written(delay), mut transform, mut visibility) in &mut written {
        let since = age(entity).unwrap_or(-1.0) - delay;
        visibility.set_if_neq(if since >= 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let late = 1.0 - (since / 0.2).clamp(0.0, 1.0);
        transform.translation = Val2::px(-18.0 * late * late, 0.0);
    }
    for (entity, number, mut text) in &mut numbers {
        let since = age(entity).unwrap_or(0.0) - number.delay;
        let part = 1.0 - (1.0 - (since / COUNTING).clamp(0.0, 1.0)).powi(3);
        text.set_if_neq(Text(counted(&number.text, part)));
    }
}

/// Les barres poussent du bas de la page.
fn grow(
    journal: Single<(&Clock, &Journal)>,
    sides: Query<&Side>,
    parents: Query<&ChildOf>,
    mut bars: Query<(Entity, &Growing, &mut Node)>,
) {
    let (clock, journal) = *journal;
    for (entity, &Growing(height, delay), mut node) in &mut bars {
        let side = parents
            .iter_ancestors(entity)
            .find_map(|parent| sides.get(parent).ok());
        let age = side.and_then(|side| journal.age(side, clock.now));
        let part = crate::results::overshoot((age.unwrap_or(0.0) - delay) / 0.45);
        let wanted = Val::Px((height * part).max(0.0));
        if node.height != wanted {
            node.height = wanted;
        }
    }
}

/// Son image et sa hauteur, a cet instant du mouvement.
fn posed(movement: usize, age: f32) -> (usize, f32) {
    let run = pose::RUN + (age * 16.0) as usize % pose::RUN_FRAMES;
    // Un arc, puis il court jusqu'au mouvement suivant.
    let arc = |t: f32| 110.0 * (t * PI).sin();
    let t = age / 1.0;
    match movement {
        1 if t < 1.0 => {
            let image = match t {
                ..0.35 => pose::JUMP,
                0.35..0.6 => pose::APEX,
                _ => pose::FALL,
            };
            (image + (age * 10.0) as usize % 2, arc(t))
        }
        2 if t < 1.0 => (pose::DASH + (age * 14.0) as usize % 2, 26.0),
        3 if t < 1.0 => match t {
            ..0.3 => (pose::JUMP, arc(t / 0.6)),
            0.3..0.6 => (pose::CURL, 110.0),
            _ => (
                pose::DIVE + (age * 14.0) as usize % 2,
                (110.0 * (1.0 - (t - 0.6) / 0.2)).max(0.0),
            ),
        },
        4 => (
            pose::PADDLE + (age * 11.0) as usize % pose::PADDLE_FRAMES,
            50.0 + 12.0 * (age * 3.5).sin(),
        ),
        _ => (run, 0.0),
    }
}

fn pose_model(
    clock: Single<&Clock>,
    model: Single<(&mut Doll, &mut UiTransform), With<Model>>,
    mut caption: Single<&mut Text, With<Caption>>,
) {
    let movement = (clock.now / MOVE_TIME) as usize % MOVES.len();
    let (image, height) = posed(movement, clock.now % MOVE_TIME);
    let (mut doll, mut transform) = model.into_inner();
    doll.image = image;
    transform.translation = Val2::px(0.0, -height);
    let (french, english) = MOVES[movement];
    caption.set_if_neq(Text(tr(french, english).into()));
}

/// La flamme danse, et l'aiguille cherche le nord.
fn decorate(
    clock: Single<&Clock>,
    mut flame: Single<&mut ImageNode, With<Flame>>,
    mut needle: Single<&mut UiTransform, With<Needle>>,
) {
    let now = clock.now;
    let index = (now * 7.0) as usize % 4;
    if let Some(atlas) = &mut flame.texture_atlas
        && atlas.index != index
    {
        atlas.index = index;
    }
    // Elle s'affole en arrivant, puis tremble a peine.
    let wild = 1.6 * (-now * 1.1).exp();
    needle.rotation = Rot2::radians(0.6 + (wild + 0.06) * (now * TAU * 0.7).sin());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_has_a_picture() {
        let sections = super::super::sections(
            &Stats::default(),
            &Progress::default(),
            &BestTimes::default(),
            &Medals::default(),
            &Levels::load(),
        );
        assert_eq!(sections.len(), PICTURES.len());
        for (section, pictures) in sections.iter().zip(PICTURES) {
            assert_eq!(section.rows.len(), pictures.len(), "{}", section.title);
        }
        // Tous les mondes tiennent sur la largeur d'une page.
        assert!(SLOT * Levels::load().names().count() as f32 <= WIDTH);
    }

    #[test]
    fn pages_turn_from_anywhere() {
        let mut leaf = Leaf(0);
        // Un clic sur le troisieme marque-page, sans toucher au clavier.
        assert_eq!((turn_pages(2, &mut leaf, 0, 0, 0), leaf.0), (2, 2));
        leaf.0 = 0;
        assert_eq!(turn_pages(0, &mut leaf, 1, 0, 0), 1);
        assert_eq!(turn_pages(1, &mut leaf, 0, 1, 0), BACK);
        assert_eq!((turn_pages(BACK, &mut leaf, 0, 0, -1), leaf.0), (BACK, 0));
        assert_eq!((turn_pages(BACK, &mut leaf, -1, 0, 0), leaf.0), (BACK, 3));
        assert_eq!(turn_pages(BACK, &mut leaf, 0, -1, 0), 3);
    }

    /// Pendant que la page tourne, chaque cote montre une seule page.
    #[test]
    fn one_page_on_each_side() {
        for (from, leaf) in [(0, 1), (1, 0), (3, 0), (0, 3), (2, 2)] {
            let journal = Journal {
                leaf,
                from,
                turned: 1.0,
            };
            for now in [1.0, 1.1, 1.3, 1.5, 3.0] {
                for right in [false, true] {
                    let shown = (0..LEAVES)
                        .filter(|&leaf| journal.age(&Side { leaf, right }, now).is_some());
                    assert_eq!(shown.count(), 1, "{from} -> {leaf} a {now}");
                }
            }
        }
        assert_eq!(folded(0.0, true), (1.0, true));
        assert!(!folded(TURN, true).1 && folded(TURN, false).1);
    }

    #[test]
    fn numbers_count_up_to_the_real_value() {
        assert_eq!(counted("1 234", 0.5), "617");
        assert_eq!(counted("6 / 32", 0.5), "3 / 32");
        for text in ["1 234", "6 / 32", "La prairie", "12 min 05 s", "-"] {
            assert_eq!(counted(text, 1.0), text);
        }
        assert_eq!(counted("La prairie", 0.1), "La prairie");
    }

    #[test]
    fn the_images_match() {
        let size = |name: &str| {
            let png = std::fs::read(format!("assets/ui/{name}.png")).unwrap();
            [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()))
        };
        let whole = |size: Vec2| [size.x as u32, size.y as u32];
        assert_eq!(size("journal"), whole(BOOK));
        assert_eq!(size("leaf"), whole(PAGE));
        assert_eq!(size("photo"), whole(PHOTO));
        assert_eq!(size("candle"), [20 * 4, 42]);
        assert_eq!(size("journal_icons"), [18 * LEAVES as u32, 18]);
    }
}
