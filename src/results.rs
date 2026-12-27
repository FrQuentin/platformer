//! L'ecran de fin de niveau : le ruban, les grosses pieces, les compteurs et
//! les badges arrivent l'un apres l'autre. Ses images viennent de
//! generate_results.py. Le fondu autour est dans transition.rs.

use bevy::prelude::*;

use crate::{
    art::{Art, FLAG_FRAMES, FLAG_SIZE, MEDAL_FRAMES},
    difficulty::Difficulty,
    finish::{FLAG_TOP, POLE, POLE_SIZE},
    game::Game,
    gamepad::{ShownWithPad, icon_index, spawn_pad_entries},
    hero::pose,
    lang::tr,
    level::{Levels, SECRET},
    medal::{Medals, PER_LEVEL, Taken},
    select::preview,
    settings::Settings,
    shop::{Doll, OutfitArt, spawn_doll},
    sound::Sfx,
    times::{BestTimes, LevelTime, format_time},
    ui::{BIG, LARGE, MEDIUM, SMALL, UiArt, framed, label},
};

/// L'interface est dessinee pour cette taille (voir display.rs).
pub const SCREEN: Vec2 = Vec2::new(1280.0, 720.0);

pub const CREAM: Color = Color::srgb(1.0, 0.96, 0.8);
pub const GOLD: Color = Color::srgb(1.0, 0.80, 0.25);
pub const FAINT: Color = Color::srgb(0.72, 0.66, 0.82);
const INK: Color = Color::srgb(0.14, 0.10, 0.16);

/// Quand chaque morceau arrive, en secondes.
const RIBBON: f32 = 0.25;
const PANEL: f32 = 0.4;
const SIDES: f32 = 0.6;
const MEDALS: f32 = 1.0;
const MEDAL_GAP: f32 = 0.28;
const NUMBERS: f32 = 1.9;
/// Le temps que les pieces mettent a se compter.
const COUNTING: f32 = 0.8;
const BADGES: f32 = 2.8;
const BADGE_GAP: f32 = 0.17;
const STAMP: f32 = 3.6;
const NEXT: f32 = 3.7;
/// Tout est en place : on peut partir.
pub const READY: f32 = 4.2;

/// La sortie : tout file hors de l'ecran.
pub const LEAVE: f32 = 0.45;

/// Sur l'ecran d'un niveau fini.
#[derive(Component)]
pub struct Celebration;

/// L'avancement de l'ecran, fini ou perdu (voir defeat.rs).
#[derive(Component, Default)]
pub struct Clock {
    pub now: f32,
    /// Depuis combien de temps il s'en va.
    pub leaving: Option<f32>,
    /// Le joueur est presse : les bruits en retard ne se jouent pas.
    pub hurried: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How {
    /// Une lettre tombe et rebondit, puis ondule.
    Drop,
    /// Il grandit d'un coup, un peu trop.
    Pop,
    /// Il s'ecrase de tout pres, de travers : le tampon.
    Slam,
    /// Il glisse depuis cette direction.
    Slide(Vec2),
}

/// Un morceau qui entre a son heure.
#[derive(Component, Clone, Copy)]
pub struct Enter {
    at: f32,
    how: How,
    sound: Option<Sfx>,
}

/// La ou il part a la fin.
#[derive(Component)]
pub struct Exit(Vec2);

/// De combien le tampon penche.
const LEAN: f32 = -0.12;

/// 0 puis 1, en depassant un peu avant de se poser.
pub fn overshoot(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.9 * t * t * t + 1.9 * t * t
}

impl How {
    fn time(self) -> f32 {
        match self {
            Self::Drop => 0.45,
            Self::Pop => 0.32,
            Self::Slam => 0.2,
            Self::Slide(_) => 0.5,
        }
    }

    /// Son decalage, sa taille et son angle, `age` secondes apres son entree.
    fn pose(self, age: f32) -> (Vec2, f32, f32) {
        let t = (age / self.time()).clamp(0.0, 1.0);
        match self {
            Self::Drop => {
                let wave = if t < 1.0 {
                    0.0
                } else {
                    let since = age - self.time();
                    -3.0 * (since * 3.0).sin() * (since * 2.0).min(1.0)
                };
                (
                    Vec2::Y * (-90.0 * (1.0 - overshoot(t)) + wave),
                    0.4 + 0.6 * t,
                    0.0,
                )
            }
            Self::Pop => (Vec2::ZERO, overshoot(t).max(0.0), 0.0),
            Self::Slam => (Vec2::ZERO, 4.0 - 3.0 * t * t, LEAN - 0.5 * (1.0 - t)),
            Self::Slide(from) => (from * (1.0 - overshoot(t)), 1.0, 0.0),
        }
    }
}

/// Un nombre qui se compte : "52 / 60".
#[derive(Component)]
pub struct Counter {
    to: u32,
    among: u32,
}

impl Counter {
    fn part(now: f32) -> f32 {
        ((now - NUMBERS) / COUNTING).clamp(0.0, 1.0)
    }

    fn text(&self, now: f32) -> String {
        let shown = (self.to as f32 * Self::part(now)).round() as u32;
        format!("{shown} / {}", self.among)
    }
}

/// Une grosse piece : elle tourne vite, puis s'arrete de face.
#[derive(Component)]
pub struct Spinning(f32);

#[derive(Component)]
pub struct Rays;
#[derive(Component)]
pub struct Dancer;
#[derive(Component)]
pub struct Waving(usize);

/// Un confetti, et le hasard qui le guide.
#[derive(Component)]
pub struct Confetto(f32);

const CONFETTI: usize = 60;
const CONFETTI_FRAMES: usize = 6;
const COLORS: [Color; 5] = [
    Color::srgb(1.0, 0.80, 0.16),
    Color::srgb(0.95, 0.36, 0.42),
    Color::srgb(0.36, 0.78, 0.95),
    Color::srgb(0.48, 0.86, 0.45),
    Color::srgb(0.76, 0.52, 1.0),
];

/// Les badges, dans l'ordre de badges.png : gagnes, puis a gagner.
const BADGE: u32 = 26;
const BADGE_COUNT: usize = 4;

/// Ce que l'ecran raconte.
struct Outcome {
    coins: u32,
    total: u32,
    medals: Taken,
    badges: [bool; BADGE_COUNT],
}

impl Outcome {
    /// Toutes les pieces, toutes les grosses, et aucune vie perdue.
    fn is_perfect(&self) -> bool {
        self.badges[0] && self.badges[1] && self.medals == [true; PER_LEVEL]
    }
}

pub fn at(left: f32, top: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(left),
        top: Val::Px(top),
        ..default()
    }
}

pub fn sized(left: f32, top: f32, size: Vec2) -> Node {
    Node {
        width: Val::Px(size.x),
        height: Val::Px(size.y),
        ..at(left, top)
    }
}

pub fn enter(at: f32, how: How) -> impl Bundle {
    (
        Enter {
            at,
            how,
            sound: None,
        },
        Visibility::Hidden,
    )
}

pub fn loud(at: f32, how: How, sound: Sfx) -> impl Bundle {
    (
        Enter {
            at,
            how,
            sound: Some(sound),
        },
        Visibility::Hidden,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn fill(
    mut commands: Commands,
    clock: Single<Entity, Added<Celebration>>,
    game: Res<Game>,
    levels: Res<Levels>,
    time: Res<LevelTime>,
    best: Res<BestTimes>,
    medals: Res<Medals>,
    settings: Res<Settings>,
    assets: Res<AssetServer>,
    (art, ui, outfits): (Res<Art>, Res<UiArt>, Res<OutfitArt>),
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let Some(level) = levels.get(game.level) else {
        return;
    };
    let mut strip = |side: u32, count: usize| {
        layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(side),
            count as u32,
            1,
            Some(UVec2::splat(2)),
            Some(UVec2::ONE),
        ))
    };
    let (badge_layout, confetti_layout) =
        (strip(BADGE, 2 * BADGE_COUNT), strip(6, CONFETTI_FRAMES));
    let owned = medals.get(game.level);
    let total = level.total_coins();
    let outcome = Outcome {
        coins: game.found_coins().min(total),
        total,
        medals: std::array::from_fn(|i| owned[i] || game.medals[i]),
        badges: [
            game.found_coins() >= total,
            game.unhurt,
            time.record,
            game.difficulty == Difficulty::Hard,
        ],
    };
    let image = |name: &str| ImageNode::new(assets.load(format!("ui/{name}.png")));

    let mut root = commands.entity(*clock);
    root.with_children(|root| {
        // Tout est place dans ce cadre, au milieu de l'ecran.
        root.spawn(Node {
            width: Val::Px(SCREEN.x),
            height: Val::Px(SCREEN.y),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|screen| {
            screen
                .spawn((
                    sized(SCREEN.x / 2.0 - 450.0, -360.0, Vec2::splat(900.0)),
                    enter(RIBBON, How::Pop),
                    Exit(Vec2::NEG_Y),
                ))
                .with_children(|sun| {
                    sun.spawn((
                        Rays,
                        image("rays").with_color(GOLD.with_alpha(0.28)),
                        sized(0.0, 0.0, Vec2::splat(900.0)),
                    ));
                });
            // Un sans-faute en merite deux fois plus.
            let amount = settings.particles.ratio().min(1.5);
            let count = CONFETTI as f32 * amount * if outcome.is_perfect() { 2.0 } else { 1.0 };
            for i in 0..count as usize {
                screen.spawn((
                    Confetto(i as f32 + 0.5),
                    ImageNode::from_atlas_image(
                        assets.load("ui/confetti.png"),
                        confetti_layout.clone().into(),
                    )
                    .with_color(COLORS[i % COLORS.len()]),
                    sized(0.0, 0.0, Vec2::splat(18.0)),
                    Visibility::Hidden,
                ));
            }
            add_sides(screen, &art, &outfits, image("podium"), level.theme.row());
            let number = game.level;
            let title = match number.checked_sub(SECRET) {
                Some(rank) => tr(
                    format!("Secret {rank} terminé !"),
                    format!("Secret {rank} complete!"),
                ),
                None => tr(
                    format!("Niveau {number} terminé !"),
                    format!("Level {number} complete!"),
                ),
            };
            add_ribbon(screen, image("ribbon"), &title, RIBBON);

            screen
                .spawn((
                    at(280.0, 164.0),
                    enter(PANEL, How::Slide(Vec2::Y * 620.0)),
                    Exit(Vec2::Y),
                ))
                .with_children(|place| {
                    place.spawn((
                        framed(ui.panel.clone()),
                        sized(0.0, 0.0, Vec2::new(720.0, 384.0)),
                    ));
                    place
                        .spawn(Node {
                            width: Val::Px(720.0),
                            height: Val::Px(384.0),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            padding: UiRect::top(Val::Px(18.0)),
                            row_gap: Val::Px(12.0),
                            ..default()
                        })
                        .with_children(|panel| {
                            panel.spawn(label(level.name(), MEDIUM, GOLD));
                            add_medals(panel, &art, &image("socket"), outcome.medals);
                            add_numbers(panel, &ui, &outcome, &game, &time, &best);
                            let badges = assets.load("ui/badges.png");
                            add_badges(panel, badges, badge_layout, outcome.badges);
                        });
                    if outcome.is_perfect() {
                        let stamp = tr("stamp", "stamp_en");
                        place.spawn((
                            image(stamp),
                            sized(520.0, -34.0, Vec2::new(tr(67.0, 61.0), 21.0) * 4.0),
                            loud(STAMP, How::Slam, Sfx::Smash),
                        ));
                    }
                });
            if let Some(next) = levels.get(game.level + 1) {
                let picture = preview(game.level + 1).map(|path| assets.load(path));
                add_next(screen, &ui, picture, next.name(), next.hint());
            }
            add_help(screen, &ui);
        });
    });
}

/// Kitsu fait la fete a gauche ; a droite, le drapeau de ce monde.
fn add_sides(
    screen: &mut ChildSpawnerCommands,
    art: &Art,
    outfits: &OutfitArt,
    podium: ImageNode,
    world: usize,
) {
    let floor = 548.0;
    let side = 700.0;
    screen
        .spawn((
            at(140.0, floor),
            enter(SIDES, How::Slide(Vec2::NEG_X * side)),
            Exit(Vec2::NEG_X),
        ))
        .with_children(|place| {
            let size = Vec2::new(52.0, 30.0) * 4.0;
            place.spawn((podium, sized(-size.x / 2.0, -size.y, size)));
            // Ses pieds, sur le haut du podium.
            place
                .spawn((Dancer, Doll::default(), at(0.0, 8.0 - size.y)))
                .with_children(|hero| spawn_doll(hero, outfits, 8.0));
        });
    screen
        .spawn((
            at(1090.0, floor),
            enter(SIDES, How::Slide(Vec2::X * side)),
            Exit(Vec2::X),
        ))
        .with_children(|place| {
            // Comme au bout du niveau, en plus grand.
            let zoom = 1.75;
            let pole = POLE_SIZE * zoom;
            place.spawn((
                ImageNode::new(art.flag_pole.clone()),
                sized(-pole.x / 2.0, -pole.y, pole),
            ));
            let size = FLAG_SIZE.as_vec2() * 2.0 * zoom;
            let top = -(POLE / 2.0 + FLAG_TOP) * zoom - size.y / 2.0;
            place.spawn((
                Waving(world * FLAG_FRAMES),
                ImageNode::from_atlas_image(
                    art.finish_flag.image.clone(),
                    art.finish_flag.layout.clone().into(),
                ),
                sized(4.0 * zoom, top, size),
            ));
        });
}

/// Il s'ouvre a `start`, puis les lettres du titre tombent dessus.
pub fn add_ribbon(screen: &mut ChildSpawnerCommands, image: ImageNode, title: &str, start: f32) {
    let size = Vec2::new(176.0, 34.0) * 3.5;
    screen
        .spawn((
            image,
            Node {
                justify_content: JustifyContent::Center,
                ..sized((SCREEN.x - size.x) / 2.0, 34.0, size)
            },
            enter(start, How::Pop),
            Exit(Vec2::NEG_Y),
        ))
        .with_children(|ribbon| {
            for (i, letter) in title.chars().enumerate() {
                if letter == ' ' {
                    ribbon.spawn(Node {
                        width: Val::Px(16.0),
                        ..default()
                    });
                    continue;
                }
                ribbon.spawn((
                    label(&letter.to_string(), LARGE, CREAM),
                    TextShadow {
                        offset: Vec2::new(0.0, 4.0),
                        color: INK,
                    },
                    Node {
                        height: Val::Px(60.0),
                        // Au milieu du ruban. Sur le ruban, une marge reduirait
                        // aussi son image.
                        margin: UiRect::top(Val::Px(17.0)),
                        ..default()
                    },
                    enter(start + 0.2 + 0.03 * i as f32, How::Drop),
                ));
            }
        });
}

fn add_medals(panel: &mut ChildSpawnerCommands, art: &Art, socket: &ImageNode, medals: Taken) {
    let size = Vec2::splat(24.0 * 4.0);
    panel
        .spawn(Node {
            column_gap: Val::Px(40.0),
            ..default()
        })
        .with_children(|row| {
            for (i, &taken) in medals.iter().enumerate() {
                row.spawn((
                    socket.clone(),
                    Node {
                        width: Val::Px(size.x),
                        height: Val::Px(size.y),
                        ..default()
                    },
                ))
                .with_children(|slot| {
                    if taken {
                        let start = MEDALS + MEDAL_GAP * i as f32;
                        slot.spawn((
                            Spinning(start),
                            ImageNode::from_atlas_image(
                                art.medal.image.clone(),
                                art.medal.layout.clone().into(),
                            ),
                            sized(0.0, 0.0, size),
                            loud(start, How::Pop, Sfx::Medal),
                        ));
                    }
                });
            }
        });
}

fn add_numbers(
    panel: &mut ChildSpawnerCommands,
    ui: &UiArt,
    outcome: &Outcome,
    game: &Game,
    time: &LevelTime,
    best: &BestTimes,
) {
    let gain = if game.debugged {
        tr("Debug : rien n'est gardé", "Debug: nothing is saved").into()
    } else {
        let shop = tr("pour la boutique", "for the shop");
        format!("+{} {shop}", game.level_coins())
    };
    let record = if time.record {
        tr("Nouveau record !", "New record!").into()
    } else {
        best.get(game.level).map_or_else(String::new, |tenths| {
            format!("{} {}", tr("Record :", "Best:"), format_time(tenths))
        })
    };
    let counter = Counter {
        to: outcome.coins,
        among: outcome.total,
    };
    let lives = format!("{} / {}", game.lives, game.difficulty.lives());
    let level = game.difficulty.name().to_string();
    let cells = [
        (&ui.coin, counter.text(0.0), gain, FAINT),
        (
            &ui.clock,
            format_time(time.tenths()),
            record,
            if time.record { GOLD } else { FAINT },
        ),
        (&ui.heart_full, lives, level, FAINT),
    ];
    let mut counter = Some(counter);
    panel
        .spawn(Node {
            height: Val::Px(66.0),
            ..default()
        })
        .with_children(|row| {
            for (i, (icon, value, detail, color)) in cells.into_iter().enumerate() {
                row.spawn((
                    Node {
                        width: Val::Px(220.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    enter(NUMBERS - 0.1 + 0.12 * i as f32, How::Pop),
                ))
                .with_children(|cell| {
                    cell.spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|line| {
                        line.spawn(ImageNode::new(icon.clone()));
                        let mut value = line.spawn(label(&value, BIG, Color::WHITE));
                        if let Some(counter) = counter.take() {
                            value.insert(counter);
                        }
                    });
                    cell.spawn(label(&detail, SMALL, color));
                });
            }
        });
}

fn add_badges(
    panel: &mut ChildSpawnerCommands,
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
    badges: [bool; BADGE_COUNT],
) {
    let names = [
        tr("Toutes les pièces", "All the coins"),
        tr("Aucune vie perdue", "No life lost"),
        tr("Record battu", "Record broken"),
        tr("En difficile", "On hard"),
    ];
    panel
        .spawn(Node {
            margin: UiRect::top(Val::Px(6.0)),
            ..default()
        })
        .with_children(|row| {
            let mut rank = 0;
            for (i, (name, won)) in names.into_iter().zip(badges).enumerate() {
                let atlas = TextureAtlas {
                    layout: layout.clone(),
                    index: i + if won { 0 } else { BADGE_COUNT },
                };
                let start = BADGES + BADGE_GAP * i as f32;
                row.spawn(Node {
                    width: Val::Px(164.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(2.0),
                    ..default()
                })
                .with_children(|cell| {
                    let mut icon = cell.spawn((
                        ImageNode::from_atlas_image(image.clone(), atlas),
                        Node {
                            width: Val::Px(3.0 * BADGE as f32),
                            height: Val::Px(3.0 * BADGE as f32),
                            ..default()
                        },
                    ));
                    // De plus en plus aigu a chaque badge gagne.
                    if won {
                        rank += 2;
                        icon.insert(loud(start, How::Pop, Sfx::Combo(rank)));
                    } else {
                        icon.insert(enter(start, How::Pop));
                    }
                    cell.spawn((
                        label(name, SMALL, if won { CREAM } else { FAINT }),
                        enter(start, How::Pop),
                    ));
                });
            }
        });
}

fn add_next(
    screen: &mut ChildSpawnerCommands,
    ui: &UiArt,
    picture: Option<Handle<Image>>,
    name: &str,
    hint: &str,
) {
    let size = Vec2::new(960.0, 108.0);
    screen
        .spawn((
            sized((SCREEN.x - size.x) / 2.0, 562.0, size),
            enter(NEXT, How::Slide(Vec2::Y * 220.0)),
            Exit(Vec2::Y),
        ))
        .with_children(|place| {
            place.spawn((framed(ui.panel.clone()), sized(0.0, 0.0, size)));
            place
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(20.0),
                    padding: UiRect::horizontal(Val::Px(16.0)),
                    width: Val::Px(size.x),
                    height: Val::Px(size.y),
                    ..default()
                })
                .with_children(|card| {
                    if let Some(picture) = picture {
                        card.spawn((
                            ImageNode::new(picture),
                            Node {
                                width: Val::Px(152.0),
                                height: Val::Px(80.0),
                                flex_shrink: 0.0,
                                ..default()
                            },
                        ));
                    }
                    let title = format!("{} {name}", tr("À suivre :", "Up next:"));
                    card.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.0),
                            ..default()
                        },
                        children![label(&title, MEDIUM, GOLD), label(hint, SMALL, CREAM)],
                    ));
                });
        });
}

fn add_help(screen: &mut ChildSpawnerCommands, ui: &UiArt) {
    let next = tr("Continuer", "Continue");
    screen
        .spawn((
            sized(0.0, 0.0, SCREEN),
            enter(READY - 0.1, How::Slide(Vec2::Y * 40.0)),
            Exit(Vec2::Y),
        ))
        .with_children(|place| {
            place.spawn((
                ShownWithPad(false),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    bottom: Val::Px(12.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![label(
                    tr("Entrée : Continuer", "Enter: Continue"),
                    MEDIUM,
                    CREAM
                )],
            ));
            let entries = [(icon_index(GamepadButton::South), next)];
            spawn_pad_entries(place, ui, &entries, Color::NONE);
        });
}

/// Fait entrer, puis sortir chaque morceau.
pub fn play(
    clock: Single<&Clock>,
    mut before: Local<f32>,
    counters: Query<(), With<Counter>>,
    mut pieces: Query<(
        &mut UiTransform,
        Option<&Enter>,
        Option<&Exit>,
        &mut Visibility,
    )>,
    mut sfx: MessageWriter<Sfx>,
) {
    let now = clock.now;
    // Un nouvel ecran.
    if now < *before {
        *before = 0.0;
    }
    let gone = clock.leaving.map_or(0.0, |age| (age / LEAVE).min(1.0));
    for (mut transform, enter, exit, mut visibility) in &mut pieces {
        let Some(enter) = enter else {
            continue;
        };
        if now < enter.at {
            continue;
        }
        if *before < enter.at && !clock.hurried {
            sfx.write_batch(enter.sound);
        }
        visibility.set_if_neq(Visibility::Inherited);
        let (mut shift, scale, turn) = enter.how.pose(now - enter.at);
        if let Some(exit) = exit {
            shift += exit.0 * 1000.0 * gone * gone;
        }
        *transform = UiTransform {
            translation: Val2::px(shift.x, shift.y),
            scale: Vec2::splat(scale),
            rotation: Rot2::radians(turn),
        };
    }
    // Les pieces tintent pendant qu'elles se comptent.
    let ticks = |now: f32| (Counter::part(now) * 6.0) as u32;
    if !counters.is_empty() && ticks(now) > ticks(*before) && !clock.hurried {
        sfx.write(Sfx::Combo(ticks(now)));
    }
    *before = now;
}

/// Ce qui bouge sans arret.
#[allow(clippy::type_complexity)]
pub fn dance(
    clock: Single<&Clock>,
    mut counters: Query<(&Counter, &mut Text)>,
    mut images: Query<(&mut ImageNode, Option<&Spinning>, Option<&Waving>), Without<Confetto>>,
    mut rays: Query<&mut UiTransform, (With<Rays>, Without<Confetto>, Without<Dancer>)>,
    mut dancer: Query<(&mut UiTransform, &mut Doll), (With<Dancer>, Without<Confetto>)>,
    mut confetti: Query<(&Confetto, &mut UiTransform, &mut ImageNode, &mut Visibility)>,
) {
    let now = clock.now;
    for (counter, mut text) in &mut counters {
        text.set_if_neq(Text(counter.text(now)));
    }
    for (mut image, spinning, waving) in &mut images {
        let index = match (spinning, waving) {
            (Some(start), _) => turned(now - start.0),
            (_, Some(first)) => first.0 + (now * 9.0) as usize % FLAG_FRAMES,
            _ => continue,
        };
        if let Some(atlas) = &mut image.texture_atlas {
            atlas.index = index;
        }
    }
    for mut rays in &mut rays {
        rays.rotation = Rot2::radians(0.25 * now);
    }
    for (mut transform, mut doll) in &mut dancer {
        doll.image = pose::WIN + (now * 8.0) as usize % 4;
        // Un petit saut, puis il reprend son souffle.
        let hop = (now % 1.1 / 0.45).min(1.0);
        let height = 4.0 * 36.0 * hop * (1.0 - hop);
        transform.translation = Val2::px(0.0, -height);
    }
    for (confetto, mut transform, mut image, mut visibility) in &mut confetti {
        let (place, frame) = confetto.at(now);
        // Partis avec le reste.
        let shown = place.y > -30.0 && clock.leaving.is_none();
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        transform.translation = Val2::px(place.x, place.y);
        if let Some(atlas) = &mut image.texture_atlas {
            atlas.index = frame;
        }
    }
}

/// L'image de la grosse piece : trois tours de plus en plus lents, puis un
/// autre de temps en temps.
fn turned(age: f32) -> usize {
    let spin = |t: f32, turns: f32| turns * (1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(2));
    let turns = spin(age / 0.9, 3.0) + spin((age - 0.9) % 4.0 - 3.2, 1.0);
    (turns.fract() * MEDAL_FRAMES as f32) as usize % MEDAL_FRAMES
}

impl Confetto {
    /// Sa place, et son image. Tombe en boucle, en se balancant.
    fn at(&self, now: f32) -> (Vec2, usize) {
        let random = |factor: f32| (self.0 * factor).fract();
        let (x, late, pace) = (random(0.754_877_7), random(0.569_840_3), random(0.618_034));
        let speed = 130.0 + 150.0 * pace;
        let height = SCREEN.y + 80.0;
        let fallen = (now - RIBBON - 2.5 * late) * speed;
        let y = if fallen < 0.0 {
            -80.0
        } else {
            fallen % height - 40.0
        };
        let sway = 26.0 * (now * (1.5 + pace) + self.0).sin();
        let place = Vec2::new(-200.0 + x * (SCREEN.x + 400.0) + sway, y);
        let frame = (now * (7.0 + 5.0 * late) + self.0) as usize % CONFETTI_FRAMES;
        (place, frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tout se pose exactement a sa place, et avant qu'on puisse partir.
    #[test]
    fn every_piece_settles() {
        for how in [How::Pop, How::Slide(Vec2::X * 700.0), How::Slam, How::Drop] {
            let (shift, scale, turn) = how.pose(how.time());
            assert!(shift.length() < 0.01, "{how:?} : {shift}");
            assert!((scale - 1.0).abs() < 0.001, "{how:?} : {scale}");
            let lean = if how == How::Slam { LEAN } else { 0.0 };
            assert!((turn - lean).abs() < 0.001, "{how:?} : {turn}");
        }
        assert!(MEDALS + MEDAL_GAP * PER_LEVEL as f32 <= NUMBERS + 0.1);
        assert!(NUMBERS + COUNTING <= BADGES);
        assert!(STAMP + How::Slam.time() < READY);
        assert!(NEXT + How::Slide(Vec2::Y).time() <= READY);
    }

    #[test]
    fn coins_are_all_counted() {
        let counter = Counter { to: 52, among: 60 };
        assert_eq!(counter.text(0.0), "0 / 60");
        assert_eq!(counter.text(READY), "52 / 60");
    }

    #[test]
    fn the_images_match() {
        let size = |name: &str| {
            let png = std::fs::read(format!("assets/ui/{name}.png")).unwrap();
            [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()))
        };
        let badges = (BADGE + 2) * 2 * BADGE_COUNT as u32;
        assert_eq!(size("badges"), [badges, BADGE + 2]);
        assert_eq!(size("confetti"), [8 * CONFETTI_FRAMES as u32, 8]);
        assert_eq!([size("stamp"), size("stamp_en")], [[67, 21], [61, 21]]);
    }
}
