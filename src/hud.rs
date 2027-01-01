//! Panneaux du jeu : vies et pieces a gauche, avancement au milieu,
//! chronometre a droite.

use bevy::prelude::*;

use crate::{
    chatter::Snail,
    difficulty::Difficulty,
    game::{Game, Status},
    gamepad::{PadIcon, ShownWithPad, icon_index, pad_icon},
    item::Item,
    keycap::{KeyCap, key_cap},
    lang::tr,
    level::Level,
    medal,
    menu::AppState,
    physics::step,
    pipe,
    player::{MAX_DASHES, Player},
    rope::Swing,
    settings::{GameKey, Settings},
    shop::{OutfitArt, spawn_head},
    tanuki::{Tanuki, waits_near},
    times::{LevelTime, format_time},
    ui::{BAR_PADDING, MEDIUM, UiArt, framed, label, pad_bar},
};

/// Taille d'un chiffre dans digits.png.
const DIGIT: Vec2 = Vec2::new(18.0, 21.0);
/// Nombre maximum de chiffres du compteur de pieces.
const DIGITS: u32 = 4;

/// ":" et "." sont plus etroits.
const NARROW: f32 = 9.0;
/// Longueur du plus long temps, "99:59.9".
const TIME_LENGTH: usize = 7;

/// Racine d'un panneau, cachee sur l'ecran titre.
#[derive(Component)]
pub struct Hud;

/// Un chiffre du compteur : 0 = unites, 1 = dizaines...
#[derive(Component)]
pub struct CoinDigit(u32);

/// Un coeur, plein s'il reste plus de vies que son numero.
#[derive(Component)]
pub struct Heart(u32);

/// Une charge de dash, allumee s'il en reste plus que son numero.
#[derive(Component)]
pub struct Flame(u32);

/// Un caractere du chronometre, numerote de gauche a droite.
#[derive(Component)]
pub struct TimeGlyph(usize);

/// Le chronometre, sans les grosses pieces a cote.
#[derive(Component)]
pub struct TimerLine;

/// Cache ce que le joueur ne veut pas voir.
#[allow(clippy::type_complexity)]
pub fn choose_hud(
    settings: Res<Settings>,
    mut timer: Single<&mut Node, (With<TimerLine>, Without<ProgressLine>)>,
    mut progress: Single<&mut Node, (With<ProgressLine>, Without<TimerLine>)>,
) {
    if !settings.is_changed() {
        return;
    }
    let display = |shown| if shown { Display::Flex } else { Display::None };
    timer.display = display(settings.show_timer);
    progress.display = display(settings.show_progress);
}

pub fn spawn_hud(mut commands: Commands, art: Res<UiArt>) {
    // Le cadre et le padding sont sur deux noeuds (voir spawn_screen).
    commands
        .spawn((
            Hud,
            framed(art.panel.clone()),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                left: Val::Px(12.0),
                ..default()
            },
        ))
        .with_children(|frame| {
            frame
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    padding: UiRect::axes(Val::Px(24.0), Val::Px(20.0)),
                    ..default()
                })
                .with_children(|panel| {
                    for i in 0..Difficulty::MOST_LIVES {
                        panel.spawn((Heart(i), ImageNode::new(art.heart_full.clone())));
                    }
                    for i in 0..MAX_DASHES {
                        let left = if i == 0 { 18.0 } else { 0.0 };
                        panel.spawn((
                            Flame(i),
                            ImageNode::new(art.flame_empty.clone()),
                            Node {
                                margin: UiRect::left(Val::Px(left)),
                                ..default()
                            },
                        ));
                    }
                    panel.spawn((
                        ImageNode::new(art.coin.clone()),
                        Node {
                            margin: UiRect::left(Val::Px(18.0)),
                            ..default()
                        },
                    ));
                    panel.spawn(Node::default()).with_children(|number| {
                        for i in (0..DIGITS).rev() {
                            number.spawn((
                                CoinDigit(i),
                                ImageNode::new(art.digits.clone()).with_rect(digit_rect(0)),
                                Node {
                                    width: Val::Px(DIGIT.x),
                                    height: Val::Px(DIGIT.y),
                                    ..default()
                                },
                            ));
                        }
                    });
                });
        });
}

pub fn spawn_timer(mut commands: Commands, art: Res<UiArt>) {
    commands
        .spawn((
            Hud,
            framed(art.panel.clone()),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                right: Val::Px(12.0),
                ..default()
            },
        ))
        .with_children(|frame| {
            frame
                .spawn(Node {
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(Val::Px(24.0), Val::Px(20.0)),
                    ..default()
                })
                .with_children(|panel| {
                    panel
                        .spawn((
                            medal::InGame,
                            Node {
                                column_gap: Val::Px(4.0),
                                margin: UiRect::right(Val::Px(18.0)),
                                ..default()
                            },
                        ))
                        .with_children(|row| medal::spawn_slots(row, &art));
                    let clock = (
                        ImageNode::new(art.clock.clone()),
                        Node {
                            margin: UiRect::right(Val::Px(9.0)),
                            ..default()
                        },
                    );
                    let line = Node {
                        align_items: AlignItems::Center,
                        ..default()
                    };
                    panel.spawn((TimerLine, line)).with_children(|line| {
                        line.spawn(clock);
                        for i in 0..TIME_LENGTH {
                            line.spawn((TimeGlyph(i), glyph(&art, '0')));
                        }
                    });
                });
        });
}

/// Longueur de la barre d'avancement, et place gardee a sa droite pour le
/// drapeau.
const TRACK: f32 = 310.0;
const TRACK_HEIGHT: f32 = 12.0;
const GOAL: f32 = 38.0;
/// Le niveau 13 a 9 points de controle.
const MARKS: usize = 10;

/// Ce qui bouge ou change sur la barre d'avancement.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Progress {
    Fill,
    /// Un point de controle, dans l'ordre du niveau.
    Mark(usize),
    Boss,
    Hero,
}

/// La ligne de la barre d'avancement.
#[derive(Component)]
pub struct ProgressLine;
/// Elle se decale pour laisser la place aux coeurs en plus du mode facile.
const ROOM: f32 = 66.0;

pub fn spawn_progress(mut commands: Commands, art: Res<UiArt>, outfits: Res<OutfitArt>) {
    // Une image de cette taille, centree sur le point `left` de la barre.
    let centered = |size: Vec2| Node {
        position_type: PositionType::Absolute,
        width: Val::Px(size.x),
        height: Val::Px(size.y),
        top: Val::Px((TRACK_HEIGHT - size.y) / 2.0),
        margin: UiRect::left(Val::Px(-size.x / 2.0)),
        ..default()
    };
    commands
        .spawn((
            Hud,
            ProgressLine,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            line.spawn((framed(art.panel.clone()), Node::default()))
                .with_children(|frame| {
                    frame
                        .spawn(Node {
                            // Aussi haut que les autres panneaux.
                            padding: UiRect::new(
                                Val::Px(36.0),
                                Val::Px(20.0),
                                Val::Px(30.0),
                                Val::Px(30.0),
                            ),
                            ..default()
                        })
                        .with_children(|panel| {
                            panel
                                .spawn((
                                    Node {
                                        width: Val::Px(TRACK),
                                        height: Val::Px(TRACK_HEIGHT),
                                        margin: UiRect::right(Val::Px(GOAL)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.14, 0.1, 0.2)),
                                ))
                                .with_children(|track| {
                                    track.spawn((
                                        Progress::Fill,
                                        Node {
                                            height: Val::Percent(100.0),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb(1.0, 0.8, 0.16)),
                                    ));
                                    for i in 0..MARKS {
                                        track.spawn((
                                            Progress::Mark(i),
                                            centered(Vec2::new(6.0, 24.0)),
                                            BackgroundColor::default(),
                                        ));
                                    }
                                    track.spawn((
                                        Progress::Boss,
                                        ImageNode::new(art.progress_boss.clone()),
                                        centered(Vec2::new(27.0, 24.0)),
                                    ));
                                    let mut goal = centered(Vec2::new(30.0, 27.0));
                                    goal.left = Val::Px(TRACK + 23.0);
                                    track.spawn((ImageNode::new(art.progress_flag.clone()), goal));
                                    track
                                        .spawn((Progress::Hero, centered(Vec2::ZERO)))
                                        .with_children(|hero| {
                                            spawn_head(hero, art.progress_hero.clone(), &outfits);
                                        });
                                });
                        });
                });
        });
}

/// Ou se trouve `x` dans le niveau : 0 au depart, 1 au drapeau.
pub fn progress(level: &Level, x: f32) -> f32 {
    let x = level.outside(x);
    // Dans l'editeur, ils peuvent etre l'un sur l'autre.
    let length = (level.flag.x - level.start.x).max(1.0);
    ((x - level.start.x) / length).clamp(0.0, 1.0)
}

/// Ses points de passage, dans l'ordre.
pub fn marks(level: &Level) -> Vec<f32> {
    let mut marks: Vec<f32> = level
        .items
        .iter()
        .filter(|(item, _)| *item == Item::Checkpoint)
        .map(|(_, place)| place.x)
        .filter(|&x| !level.is_apart(x))
        .collect();
    marks.sort_by(f32::total_cmp);
    marks
}

pub fn update_progress(
    time: Res<Time>,
    level: Res<Level>,
    hero: Single<&Transform, With<Player>>,
    mut shown: Local<f32>,
    mut parts: Query<(&Progress, &mut Node, Option<&mut BackgroundColor>)>,
) {
    // Il glisse vers sa place : un portail ou une chute se suivent des yeux.
    let gap = progress(&level, hero.translation.x) - *shown;
    *shown += gap * (1.0 - (-10.0 * time.delta_secs()).exp());
    let marks = marks(&level);
    for (part, mut node, color) in &mut parts {
        let mut wanted = node.clone();
        let place = match *part {
            Progress::Fill => {
                wanted.width = Val::Px(*shown * TRACK);
                Some(0.0)
            }
            Progress::Hero => Some(*shown),
            Progress::Boss => level
                .boss
                .as_ref()
                .map(|boss| progress(&level, boss.center())),
            Progress::Mark(i) => {
                let mark = marks.get(i).copied();
                // Vert des qu'on peut repartir de la, ou de plus loin.
                let reached = mark.is_some_and(|x| x <= level.spawn.x);
                let paint = if reached {
                    Color::srgb(0.35, 0.8, 0.3)
                } else {
                    Color::srgb(0.6, 0.55, 0.7)
                };
                if let Some(mut color) = color {
                    color.set_if_neq(BackgroundColor(paint));
                }
                mark.map(|x| progress(&level, x))
            }
        };
        wanted.left = Val::Px(place.unwrap_or(0.0) * TRACK);
        wanted.display = if place.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        node.set_if_neq(wanted);
    }
}

fn glyph(art: &UiArt, c: char) -> impl Bundle + use<> {
    let rect = glyph_rect(c);
    (
        ImageNode::new(art.digits.clone()).with_rect(rect),
        Node {
            width: Val::Px(rect.width()),
            height: Val::Px(DIGIT.y),
            ..default()
        },
    )
}

/// La case d'un caractere dans digits.png : les chiffres, puis ":" et ".".
fn glyph_rect(c: char) -> Rect {
    let (index, width) = match c {
        ':' => (10, NARROW),
        '.' => (11, NARROW),
        _ => (c.to_digit(10).unwrap_or(0), DIGIT.x),
    };
    Rect {
        max: Vec2::new(index as f32 * DIGIT.x + width, DIGIT.y),
        ..digit_rect(index)
    }
}

/// En rouge si le menu de debug ou le ralenti a servi : ce temps ne comptera
/// pas.
pub fn update_timer(
    time: Res<LevelTime>,
    game: Res<Game>,
    mut shown: Local<Option<(u32, bool)>>,
    mut glyphs: Query<(&TimeGlyph, &mut ImageNode, &mut Node)>,
) {
    // Dix fois par seconde suffisent.
    let void = game.debugged || time.slowed;
    let wanted = Some((time.tenths(), void));
    if *shown == wanted {
        return;
    }
    *shown = wanted;
    let color = if void {
        Color::srgb(1.0, 0.25, 0.3)
    } else {
        Color::WHITE
    };
    // Cale a droite : les cases vides de gauche sont cachees.
    let text = format!("{:>TIME_LENGTH$}", format_time(time.tenths()));
    let text: Vec<char> = text.chars().collect();
    for (glyph, mut image, mut node) in &mut glyphs {
        let c = text[glyph.0];
        let rect = glyph_rect(c);
        image.rect = Some(rect);
        image.color = color;
        node.width = Val::Px(rect.width());
        node.display = if c == ' ' {
            Display::None
        } else {
            Display::Flex
        };
    }
}

/// La case d'un chiffre dans digits.png.
fn digit_rect(digit: u32) -> Rect {
    let min = Vec2::new(digit as f32 * DIGIT.x, 0.0);
    Rect::from_corners(min, min + DIGIT)
}

pub fn update_dashes(
    player: Single<&Player>,
    art: Res<UiArt>,
    mut flames: Query<(&Flame, &mut ImageNode)>,
) {
    for (flame, mut image) in &mut flames {
        let wanted = if flame.0 < player.dashes {
            &art.flame_full
        } else {
            &art.flame_empty
        };
        if image.image != *wanted {
            image.image = wanted.clone();
        }
    }
}

pub fn update_hud(
    game: Res<Game>,
    art: Res<UiArt>,
    mut hearts: Query<(&Heart, &mut ImageNode, &mut Node), Without<CoinDigit>>,
    mut digits: Query<(&CoinDigit, &mut ImageNode, &mut Node)>,
    mut line: Single<&mut Node, (With<ProgressLine>, Without<Heart>, Without<CoinDigit>)>,
) {
    if !game.is_changed() {
        return;
    }
    for (heart, mut image, mut node) in &mut hearts {
        node.display = if heart.0 < game.difficulty.lives() {
            Display::Flex
        } else {
            Display::None
        };
        image.image = if heart.0 < game.lives {
            art.heart_full.clone()
        } else {
            art.heart_empty.clone()
        };
    }
    let crowded = game.difficulty.lives() > Difficulty::default().lives();
    line.left = Val::Px(if crowded { ROOM } else { 0.0 });
    for (digit, mut image, mut node) in &mut digits {
        let power = 10_u32.pow(digit.0);
        image.rect = Some(digit_rect(game.coins / power % 10));
        // Pas de zeros devant le nombre.
        node.display = if digit.0 == 0 || game.coins >= power {
            Display::Flex
        } else {
            Display::None
        };
    }
}

/// Le dernier coeur bat, deux coups puis une pause.
const PULSE: f32 = 0.95;

/// Sa taille a cet instant : 1 au repos.
fn heartbeat(time: f32) -> f32 {
    let time = time % PULSE;
    let beat = |start: f32, force: f32| {
        let part = (time - start) / 0.2;
        if (0.0..1.0).contains(&part) {
            force * (part * std::f32::consts::PI).sin()
        } else {
            0.0
        }
    };
    1.0 + beat(0.0, 0.34) + beat(0.22, 0.2)
}

/// Plus qu'une vie : le coeur s'affole. Il s'arrete avec le jeu.
pub fn beat_last_heart(
    time: Res<Time>,
    game: Res<Game>,
    state: Res<State<AppState>>,
    mut since: Local<f32>,
    mut hearts: Query<(&Heart, &mut UiTransform)>,
) {
    let danger = game.lives == 1 && game.status == Status::Playing;
    *since = match state.get() {
        _ if !danger => 0.0,
        AppState::Playing => *since + step(&time),
        _ => *since,
    };
    let size = if danger { heartbeat(*since) } else { 1.0 };
    for (heart, mut transform) in &mut hearts {
        let size = if heart.0 == 0 { size } else { 1.0 };
        transform.set_if_neq(UiTransform::from_scale(Vec2::splat(size)));
    }
}

/// L'aide affichee sur une pente, jusqu'a la premiere glissade, et devant une
/// porte.
#[derive(Component)]
pub struct HelpTag;

/// La touche a appuyer.
#[derive(Component)]
pub struct HelpKey;

/// Ce qu'elle fait.
#[derive(Component)]
pub struct HelpText;

pub fn spawn_help_tag(mut commands: Commands, ui: Res<UiArt>) {
    commands
        .spawn((
            Hud,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                bottom: Val::Px(24.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            line.spawn((
                HelpTag,
                Node {
                    display: Display::None,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    padding: BAR_PADDING,
                    ..default()
                },
                pad_bar(&ui),
                Pickable::IGNORE,
            ))
            .with_children(|tag| {
                tag.spawn((ShownWithPad(false), Node::default()))
                    .with_children(|keys| {
                        keys.spawn((HelpKey, key_cap(&ui, None)));
                    });
                tag.spawn((ShownWithPad(true), Node::default()))
                    .with_children(|pad| {
                        pad.spawn((HelpKey, pad_icon(&ui, None)));
                    });
                tag.spawn((HelpText, label("", MEDIUM, Color::WHITE)));
            });
        });
}

pub fn update_help_tag(
    time: Res<Time>,
    settings: Res<Settings>,
    state: Res<State<AppState>>,
    level: Res<Level>,
    player: Single<(&Player, &Transform)>,
    mut left: Local<f32>,
    mut learned: Local<bool>,
    mut fed: Local<bool>,
    // Il porte une carapace ; il en a deja lance une.
    mut throws: Local<(bool, bool)>,
    (tanukis, snails): (Query<&Tanuki>, Query<&Snail>),
    // Depuis quand il est sur le tanuki ; il a deja plane, il en est descendu.
    mut rode: Local<(f32, bool, bool)>,
    mut tag: Single<&mut Node, With<HelpTag>>,
    mut key: Single<&mut KeyCap, With<HelpKey>>,
    mut text: Single<&mut Text, With<HelpText>>,
    mut icon: Single<&mut PadIcon, With<HelpKey>>,
) {
    let (player, place) = player.into_inner();
    let door = player.trip.is_none() && level.door_at(place.translation.truncate()).is_some();
    let pipe = player.grounded
        && player.trip.is_none()
        && !player.carries
        && player.lifts.is_none()
        && pipe::under(&level, place.translation.truncate()).is_some();
    *learned |= player.gliding;
    *fed |= player.bite.is_some();
    throws.1 |= throws.0 && !player.carries;
    throws.0 = player.carries && !player.bomb;
    // Une bombe n'attend pas : on le rappelle chaque fois.
    let shell = (player.near_shell || player.carries) && (player.bomb || !throws.1);
    // Une caisse, elle, se pose ou se lance : on le rappelle chaque fois.
    let hero = place.translation.truncate();
    let near = level.box_near(&level.touched, player, hero).is_some();
    let lifts = player.lifts.is_some();
    let full = lifts || player.carries;
    let plant = player.grounded && !player.mount && !full && Swing::reach(&level, hero).is_some();
    let crates = !shell && player.death.is_none() && (near || lifts);
    rode.2 |= rode.0 > 0.0 && !player.mount && player.death.is_none();
    rode.1 |= player.floating;
    rode.0 = if player.mount {
        rode.0 + step(&time)
    } else {
        0.0
    };
    let climb = !player.mount && !rode.1 && waits_near(&tanukis, place.translation.truncate());
    // D'abord planer, puis descendre.
    let float = player.mount && !rode.1;
    let leave = player.mount && !float && !rode.2 && rode.0 < 12.0;
    let hungry = player.wolf && player.morph.is_none() && !*fed;
    // Elle reste un instant, pour avoir le temps de la lire.
    *left = if player.downhill != 0.0 {
        2.0
    } else {
        *left - step(&time)
    };
    let talks = !door && snails.iter().any(Snail::listens);
    let useful = door
        || talks
        || pipe
        || climb
        || float
        || leave
        || hungry
        || shell
        || crates
        || plant
        || (*left > 0.0 && !*learned);
    // Les menus ont leur propre rappel, au meme endroit.
    let display = if useful && *state.get() == AppState::Playing {
        Display::Flex
    } else {
        Display::None
    };
    if tag.display != display {
        tag.display = display;
    }
    let (name, button, help) = if door {
        let help = tr("Prendre la porte", "Use the door");
        (GameKey::Enter, settings.pad.enter, help)
    } else if talks {
        (GameKey::Enter, settings.pad.enter, tr("Parler", "Talk"))
    } else if pipe {
        let help = tr("Entrer dans le tuyau", "Go down the pipe");
        (GameKey::Pound, settings.pad.pound, help)
    } else if climb {
        let help = tr("Sauter sur son dos", "Jump on its back");
        (GameKey::Jump, settings.pad.jump, help)
    } else if float {
        let help = tr("Rester appuyé en l'air : planer", "Hold in the air: glide");
        (GameKey::Jump, settings.pad.jump, help)
    } else if leave {
        let help = tr("Descendre du tanuki", "Get off the tanuki");
        (GameKey::Enter, settings.pad.enter, help)
    } else if hungry {
        let help = tr("Gober un monstre !", "Gobble up a monster!");
        (GameKey::Eat, settings.pad.eat, help)
    } else if shell {
        let help = match (player.carries, player.bomb) {
            (true, false) => tr("Lancer la carapace", "Throw the shell"),
            (false, false) => tr("Ramasser la carapace", "Pick up the shell"),
            (true, true) => tr("Renvoyer la bombe !", "Throw the bomb back!"),
            (false, true) => tr("Ramasser la bombe", "Pick up the bomb"),
        };
        (GameKey::Pound, settings.pad.pound, help)
    } else if plant {
        let help = tr("Grimper à la plante", "Climb the plant");
        (GameKey::Enter, settings.pad.enter, help)
    } else if crates {
        let help = if lifts {
            tr(
                "Poser la caisse (en courant : lancer)",
                "Put it down (running: throw)",
            )
        } else {
            tr("Ramasser la caisse", "Pick up the crate")
        };
        (GameKey::Pound, settings.pad.pound, help)
    } else {
        let help = tr(
            "Glisser dans la pente, et renverser les ennemis !",
            "Slide down the slope and bowl enemies over!",
        );
        (GameKey::Pound, settings.pad.pound, help)
    };
    key.set_if_neq(KeyCap(Some(settings.key_cap(name))));
    text.set_if_neq(Text(help.into()));
    let button = icon_index(button);
    if icon.0 != button {
        icon.0 = button;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    /// Deux battements, le premier plus fort, puis le calme.
    #[test]
    fn the_last_heart_beats_twice() {
        assert_eq!(heartbeat(0.0), 1.0);
        assert!(heartbeat(0.1) > heartbeat(0.32) && heartbeat(0.32) > 1.1);
        assert_eq!(heartbeat(0.6), 1.0);
        assert!((heartbeat(PULSE + 0.1) - heartbeat(0.1)).abs() < 0.001);
    }

    /// Du depart au drapeau, avec tous les points de controle entre les deux.
    #[test]
    fn progress_goes_from_the_start_to_the_flag() {
        let levels = Levels::load();
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            assert_eq!(progress(&level, level.start.x), 0.0);
            assert_eq!(progress(&level, level.flag.x + 99.0), 1.0);
            let marks = level.items.iter().filter(|i| i.0 == Item::Checkpoint);
            let places: Vec<f32> = marks.map(|(_, at)| progress(&level, at.x)).collect();
            assert!(places.len() <= MARKS, "niveau {number}");
            assert!(places.iter().all(|at| (0.01..0.99).contains(at)));
        }
    }
}
