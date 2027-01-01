//! Le carrefour : une porte par difficulte, et le monde qu'on apercoit
//! derriere. Kitsu court devant celle qu'on choisit. Ses images viennent de
//! generate_gates.py.

use bevy::prelude::*;

use super::{Difficulty, FACES};
use crate::{
    editor::{self, icon_image},
    gamepad::spawn_menu_bar,
    hero::pose,
    lang::tr,
    menu::{Action, AppState, Hovered, Selection, add_bare_button, add_image},
    physics::step,
    results::{CREAM, Clock, GOLD, How, SCREEN, add_ribbon, at, enter, play, sized},
    scene::{open_decor, strip},
    settings::Settings,
    shop::{Doll, OutfitArt, spawn_doll},
    ui::{BIG, MEDIUM, SMALL, UiArt, framed, label},
};

/// La place de Kitsu dans editor_icons.png.
const FOX: usize = 70;
const INK: Color = Color::srgb(0.14, 0.10, 0.16);
/// Le ciel, plus haut que l'image.
const SKY: Color = Color::srgb_u8(42, 34, 82);
/// Une porte qu'on ne choisit pas est dans l'ombre.
const SHADE: Color = Color::srgb(0.50, 0.44, 0.62);

const PIXEL: f32 = 4.0;
/// Les lignes de plus en haut du decor, pour les ecrans hauts.
const ABOVE: f32 = 60.0;
const GATE: Vec2 = Vec2::splat(72.0 * PIXEL);
const GATE_TOP: f32 = 168.0;
/// Le milieu de chaque porte.
const PLACES: [f32; Difficulty::ALL.len()] = [240.0, 640.0, 1040.0];
/// La plaque du visage et l'ouverture, dans l'image d'une porte.
const FACE: Vec2 = Vec2::new(120.0, 32.0);
const HOLE: Rect = Rect {
    min: Vec2::new(72.0, 92.0),
    max: Vec2::new(216.0, 284.0),
};

const NAME: Vec2 = Vec2::new(264.0, 46.0);
const NAMES: f32 = 470.0;
const SHEET: Rect = Rect {
    min: Vec2::new(240.0, 522.0),
    max: Vec2::new(1040.0, 606.0),
};
const FOOTER: f32 = 612.0;
const BACK: Vec2 = Vec2::new(200.0, 44.0);
const LEARN: Vec2 = Vec2::new(290.0, 44.0);

/// Les boutons du bas, apres les portes.
const BACK_INDEX: usize = Difficulty::ALL.len();
const LEARN_INDEX: usize = BACK_INDEX + 1;
/// Les boutons de chaque ligne, pour s'y deplacer.
pub const ROWS: [usize; 2] = [Difficulty::ALL.len(), 2];

/// Kitsu : ou sont ses pieds, et combien il court vite, par seconde.
const FEET: f32 = 464.0;
const SPEED: f32 = 760.0;

const PETALS: usize = 22;
const PETAL_FRAMES: usize = 4;

#[derive(Component)]
struct Crossroads;

/// Une porte.
#[derive(Component)]
struct Gate(usize);

/// Kitsu, la porte qu'il a choisie, et sa place.
#[derive(Component)]
struct Walker {
    gate: usize,
    x: f32,
}

/// Explique le choix selectionne.
#[derive(Component)]
struct Details;

/// Un petale de cerisier, et le hasard qui le guide.
#[derive(Component)]
struct Petal(f32);

pub struct GatesPlugin;

impl Plugin for GatesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Difficulty), spawn_choice)
            .add_systems(
                Update,
                (
                    advance.before(play),
                    run_to_gate,
                    light_gates,
                    describe_choice,
                    drift,
                )
                    .chain()
                    .run_if(in_state(AppState::Difficulty)),
            );
    }
}

/// Au debut d'une nouvelle partie.
fn spawn_choice(
    mut commands: Commands,
    (ui, outfits): (Res<UiArt>, Res<OutfitArt>),
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    settings: Res<Settings>,
) {
    let chosen = settings.difficulty.index();
    commands.insert_resource(Selection::at(chosen));
    let image = |name: &str| ImageNode::new(assets.load(format!("ui/{name}.png")));
    let size = (GATE / PIXEL).as_uvec2();
    let gates = strip(&assets, &mut layouts, "gates", size, PLACES.len());
    let size = UVec2::splat(6);
    let petal = strip(&assets, &mut layouts, "petal", size, PETAL_FRAMES);
    open_decor(
        &mut commands,
        AppState::Difficulty,
        Crossroads,
        SKY,
        |screen| {
            // Le decor depasse des deux cotes.
            let size = Vec2::new(640.0, 180.0 + ABOVE) * PIXEL;
            let wall = sized((SCREEN.x - size.x) / 2.0, -ABOVE * PIXEL, size);
            screen.spawn((image("gates_wall"), wall));
            let title = tr("Difficulté", "Difficulty");
            add_ribbon(screen, image("gates_sign"), title, 0.05);
            for (index, difficulty) in Difficulty::ALL.into_iter().enumerate() {
                add_gate(screen, &ui, &gates, index, difficulty);
            }
            for i in 0..PETALS {
                let node = sized(0.0, 0.0, Vec2::splat(18.0));
                screen.spawn((Petal(i as f32), petal.clone(), node, Pickable::IGNORE));
            }
            let x = -80.0;
            screen
                .spawn((Walker { gate: chosen, x }, Doll::default(), at(x, FEET)))
                .with_children(|hero| spawn_doll(hero, &outfits, PIXEL));
            for (index, difficulty) in Difficulty::ALL.into_iter().enumerate() {
                add_name(screen, &ui, index, difficulty);
            }
            add_details(screen, &ui);
            add_footer(screen, &ui);
            spawn_menu_bar(screen, &ui, true);
        },
    );
}

fn add_gate(
    screen: &mut ChildSpawnerCommands,
    ui: &UiArt,
    gates: &ImageNode,
    index: usize,
    difficulty: Difficulty,
) {
    let mut image = gates.clone();
    if let Some(atlas) = &mut image.texture_atlas {
        atlas.index = index;
    }
    let start = 0.15 + 0.1 * index as f32;
    screen
        .spawn((
            Gate(index),
            image,
            sized(PLACES[index] - GATE.x / 2.0, GATE_TOP, GATE),
            enter(start, How::Pop),
        ))
        .with_children(|gate| {
            gate.spawn((sized(FACE.x, FACE.y, Vec2::splat(48.0)), Pickable::IGNORE))
                .with_child((icon_image(ui, FACES + index, 48.0), Pickable::IGNORE));
            // Ses vies, en haut de l'ouverture.
            let row = Node {
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(3.0),
                ..sized(HOLE.min.x, HOLE.min.y + 8.0, Vec2::new(HOLE.width(), 32.0))
            };
            let shade = BackgroundColor(INK.with_alpha(0.55));
            gate.spawn((row, shade, Pickable::IGNORE))
                .with_children(|row| {
                    for _ in 0..difficulty.lives() {
                        let node = Node {
                            width: Val::Px(24.0),
                            height: Val::Px(24.0),
                            ..default()
                        };
                        let heart = ImageNode::new(ui.heart_full.clone());
                        row.spawn((heart, node, Pickable::IGNORE));
                    }
                });
        })
        // On peut aussi toucher la porte.
        .observe(
            move |_: On<PointerOver>, mut hovered: MessageWriter<Hovered>| {
                hovered.write(Hovered(index));
            },
        )
        .observe(
            move |_: On<PointerClick>, mut actions: MessageWriter<Action>| {
                actions.write(Action::Begin(difficulty));
            },
        );
}

fn add_name(screen: &mut ChildSpawnerCommands, ui: &UiArt, index: usize, difficulty: Difficulty) {
    let start = 0.3 + 0.1 * index as f32;
    screen
        .spawn((
            sized(PLACES[index] - NAME.x / 2.0, NAMES, NAME),
            enter(start, How::Slide(Vec2::Y * 300.0)),
        ))
        .with_children(|place| {
            let action = Action::Begin(difficulty);
            add_bare_button(place, ui, index, action, NAME).with_child(label(
                difficulty.name(),
                BIG,
                INK,
            ));
        });
}

fn add_details(screen: &mut ChildSpawnerCommands, ui: &UiArt) {
    let node = Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..sized(SHEET.min.x, SHEET.min.y, SHEET.size())
    };
    screen
        .spawn((
            framed(ui.panel.clone()),
            node,
            enter(0.5, How::Slide(Vec2::Y * 260.0)),
        ))
        .with_child((
            Details,
            label("", MEDIUM, GOLD),
            TextLayout::justify(Justify::Center),
        ));
}

fn add_footer(screen: &mut ChildSpawnerCommands, ui: &UiArt) {
    let line = Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        ..sized(SHEET.min.x, FOOTER, Vec2::new(SHEET.width(), BACK.y))
    };
    screen
        .spawn((line, enter(0.6, How::Slide(Vec2::Y * 160.0))))
        .with_children(|line| {
            let mut button = add_bare_button(line, ui, BACK_INDEX, Action::Home, BACK);
            button.with_child(label(tr("Retour", "Back"), MEDIUM, INK));
            add_image(&mut button, icon_image(ui, editor::BACK, 24.0));
            let note = tr(
                "Tu peux en changer à tout moment\ndans les réglages.",
                "You can change it at any time\nin the settings.",
            );
            line.spawn((
                label(note, SMALL, CREAM),
                TextLayout::justify(Justify::Center),
                TextShadow {
                    offset: Vec2::splat(2.0),
                    color: INK,
                },
            ));
            let mut button = add_bare_button(line, ui, LEARN_INDEX, Action::Learn, LEARN);
            button.with_child(label(tr("Apprendre à jouer", "Learn to play"), MEDIUM, INK));
            add_image(&mut button, icon_image(ui, FOX, 24.0));
        });
}

fn advance(time: Res<Time>, mut clock: Single<&mut Clock, With<Crossroads>>) {
    clock.now += step(&time);
}

/// Un pas vers cette place, sans la depasser.
fn walk(x: f32, goal: f32, dt: f32) -> f32 {
    x + (goal - x).clamp(-SPEED * dt, SPEED * dt)
}

/// Il court devant la porte choisie. Sur les boutons du bas, il ne bouge pas ;
/// la lecon lui fait plaisir.
fn run_to_gate(
    time: Res<Time>,
    selection: Res<Selection>,
    clock: Single<&Clock, With<Crossroads>>,
    hero: Single<(&mut Walker, &mut Doll, &mut Node)>,
) {
    let (mut walker, mut doll, mut node) = hero.into_inner();
    if selection.index < PLACES.len() {
        walker.gate = selection.index;
    }
    let frame = |first: usize, count: usize, fps: f32| first + (clock.now * fps) as usize % count;
    let goal = PLACES[walker.gate];
    if walker.x != goal {
        doll.left = goal < walker.x;
        doll.image = frame(pose::RUN, pose::RUN_FRAMES, 16.0);
        walker.x = walk(walker.x, goal, step(&time));
        node.left = Val::Px(walker.x);
    } else if selection.index == LEARN_INDEX {
        doll.image = frame(pose::WIN, 4, 7.0);
    } else {
        doll.left = false;
        doll.image = frame(pose::IDLE, pose::IDLE_FRAMES, 6.0);
    }
}

/// La porte choisie s'eclaire, et ce qu'elle porte avec elle.
fn light_gates(
    time: Res<Time>,
    walker: Single<&Walker>,
    gates: Query<(Entity, &Gate)>,
    children: Query<&Children>,
    mut images: Query<&mut ImageNode>,
) {
    let quick = 1.0 - (-12.0 * step(&time)).exp();
    for (entity, gate) in &gates {
        let wanted = if gate.0 == walker.gate {
            Color::WHITE
        } else {
            SHADE
        };
        for part in std::iter::once(entity).chain(children.iter_descendants(entity)) {
            if let Ok(mut image) = images.get_mut(part)
                && image.color != wanted
            {
                image.color = image.color.mix(&wanted, quick);
            }
        }
    }
}

fn describe_choice(selection: Res<Selection>, mut text: Single<&mut Text, With<Details>>) {
    let details = match Difficulty::ALL.get(selection.index) {
        Some(difficulty) => difficulty.details(),
        None if selection.index == LEARN_INDEX => tr(
            "Une petite leçon avec Barnabé. Ta partie n'est pas effacée.",
            "A short lesson with Barnaby. Your game is not erased.",
        ),
        None => tr("Revenir au menu principal.", "Go back to the main menu."),
    };
    if text.0 != details {
        text.0 = details.into();
    }
}

/// Les petales tombent en zigzag, et reviennent par le haut.
fn drift(
    clock: Single<&Clock, With<Crossroads>>,
    mut petals: Query<(&Petal, &mut UiTransform, &mut ImageNode)>,
) {
    for (&Petal(seed), mut transform, mut image) in &mut petals {
        let time = clock.now + seed * 7.3;
        let fall = 34.0 + (seed * 13.7) % 26.0;
        let x = seed * 211.0 + time * 24.0 + 26.0 * (time * 1.3).sin();
        transform.translation = Val2::px(
            x.rem_euclid(SCREEN.x + 60.0) - 30.0,
            (time * fall).rem_euclid(SCREEN.y + 40.0) - 30.0,
        );
        if let Some(atlas) = &mut image.texture_atlas {
            atlas.index = (time * 5.0) as usize % PETAL_FRAMES;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Il s'arrete pile devant, a toutes les vitesses d'ecran.
    #[test]
    fn he_stops_at_the_gate() {
        for rate in [30.0, 60.0, 144.0] {
            let mut x = -80.0;
            for _ in 0..(2.0 * rate) as usize {
                x = walk(x, PLACES[2], 1.0 / rate);
                assert!(x <= PLACES[2]);
            }
            assert_eq!(x, PLACES[2]);
            assert!(walk(x, PLACES[0], 1.0 / rate) < x);
        }
    }

    /// Les morceaux tiennent dans l'ecran sans se couvrir.
    #[test]
    fn everything_has_its_place() {
        assert!(GATE_TOP + GATE.y <= FEET && FEET <= NAMES);
        assert!(NAMES + NAME.y <= SHEET.min.y && SHEET.max.y <= FOOTER);
        let hearts = Difficulty::MOST_LIVES as f32;
        assert!(hearts * 24.0 + (hearts - 1.0) * 3.0 <= HOLE.width());
        assert_eq!(ROWS.iter().sum::<usize>(), LEARN_INDEX + 1);
    }
}
