//! La lecon : au premier lancement, Barnabe l'escargot (voir chatter/snail.rs)
//! accueille Kitsu et lui propose un petit niveau (assets/lesson.json) ou l'on apprend chaque geste en le faisant.
//! Il ne compte dans aucun total, et on ne peut pas y perdre.

use bevy::prelude::*;

use crate::{
    achievements::Feat,
    chatter::{MEADOW, SNAIL, portrait},
    editor::{self, icon_image},
    game::{Game, Status},
    gamepad::{Icon, STICK, ShownWithPad, spawn_entry},
    hud::Hud,
    keycap::Cap,
    lang::tr,
    level::LESSON,
    menu::AppState,
    physics::TILE,
    player::Player,
    results::{CREAM, GOLD},
    settings::{GameKey, PadKey, Settings},
    smash::Knocked,
    sound::Sfx,
    ui::{MEDIUM, SMALL, UiArt, framed, label},
};

mod welcome;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Step {
    Run,
    Jump,
    Block,
    Stomp,
    Dash,
    Wall,
    Pound,
    Pipe,
    Flag,
}

/// Chaque geste, et la colonne du niveau ou l'on commence a l'apprendre.
const STEPS: [(Step, i32); 9] = [
    (Step::Run, 0),
    (Step::Jump, 13),
    (Step::Block, 32),
    (Step::Stomp, 43),
    (Step::Dash, 59),
    (Step::Wall, 77),
    (Step::Pound, 91),
    (Step::Pipe, 110),
    (Step::Flag, 128),
];

impl Step {
    fn text(self) -> &'static str {
        match self {
            Self::Run => tr("Cours par ici, petit !", "Run this way, little one!"),
            Self::Jump => tr(
                "Saute ! Reste appuyé pour monter plus haut",
                "Jump! Hold it to go higher",
            ),
            Self::Block => tr(
                "Saute sous un bloc ? pour le frapper",
                "Jump under a ? block to hit it",
            ),
            Self::Stomp => tr(
                "Saute sur les gelées pour les écraser",
                "Jump on the jellies to squash them",
            ),
            Self::Dash => tr(
                "Fonce ! Chaque flamme bleue donne un dash",
                "Dash! Each blue flame gives you one",
            ),
            Self::Wall => tr(
                "Dans la cheminée, saute d'un mur à l'autre",
                "In the chimney, jump from wall to wall",
            ),
            Self::Pound => tr(
                "En l'air, attaque vers le bas pour casser les briques",
                "In the air, slam down to break the bricks",
            ),
            Self::Pipe => tr(
                "Debout sur le tuyau, entre dedans",
                "Stand on the pipe and go in",
            ),
            Self::Flag => tr(
                "Attrape le drapeau, le plus haut possible !",
                "Grab the flag, as high as you can!",
            ),
        }
    }

    fn keys(self) -> &'static [(GameKey, PadKey)] {
        match self {
            Self::Run => &[
                (GameKey::Left, PadKey::Left),
                (GameKey::Right, PadKey::Right),
            ],
            Self::Dash => &[(GameKey::Dash, PadKey::Dash)],
            Self::Pound | Self::Pipe => &[(GameKey::Pound, PadKey::Pound)],
            _ => &[(GameKey::Jump, PadKey::Jump)],
        }
    }

    /// Le geste est-il fait ?
    fn is_done(
        self,
        player: &Player,
        game: &Game,
        column: f32,
        feats: &[Feat],
        knocked: bool,
    ) -> bool {
        let did = |wanted: fn(&Feat) -> bool| feats.iter().any(wanted);
        match self {
            Self::Run => column > 6.0,
            // En haut du mur qui demande de rester appuye.
            Self::Jump => column > 27.0,
            Self::Block => knocked,
            Self::Stomp => did(|feat| matches!(feat, Feat::Enemy)),
            Self::Dash => did(|feat| matches!(feat, Feat::Dash)),
            Self::Wall => did(|feat| matches!(feat, Feat::WallJump)),
            Self::Pound => did(|feat| matches!(feat, Feat::Brick)),
            Self::Pipe => player.trip.is_some(),
            Self::Flag => game.status != Status::Playing,
        }
    }
}

/// Le geste de cet endroit du niveau.
fn step_at(column: f32) -> usize {
    let first = |&(_, first): &(Step, i32)| first as f32 <= column;
    STEPS.iter().rposition(first).unwrap_or(0)
}

/// Ou il en est.
#[derive(Resource, Default)]
pub struct Lesson {
    step: usize,
    done: [bool; STEPS.len()],
    /// Le drapeau est attrape : Barnabe felicite Kitsu.
    finished: bool,
}

/// La consigne, en haut de l'ecran. `shown` : le geste montre, s'il est fait.
#[derive(Component)]
struct Card {
    shown: Option<(usize, bool)>,
}

pub struct LessonPlugin;

impl Plugin for LessonPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(welcome::WelcomePlugin)
            .init_resource::<Lesson>()
            .add_systems(Startup, spawn_card)
            .add_systems(
                Update,
                ((
                    (teach, graduate)
                        .chain()
                        .run_if(in_state(AppState::Playing)),
                    update_card,
                )
                    .chain(),),
            );
    }
}

fn teach(
    mut game: ResMut<Game>,
    mut lesson: ResMut<Lesson>,
    player: Single<(&Transform, &mut Player)>,
    mut feats: MessageReader<Feat>,
    mut knocks: MessageReader<Knocked>,
    mut sfx: MessageWriter<Sfx>,
) {
    let feats: Vec<Feat> = feats.read().copied().collect();
    let knocked = knocks.read().count() > 0;
    if game.level != LESSON {
        return;
    }
    // On n'y perd jamais.
    let lives = game.difficulty.lives();
    if game.lives < lives {
        game.lives = lives;
    }
    let (transform, mut player) = player.into_inner();
    let column = transform.translation.x / TILE;
    let index = step_at(column);
    if index != lesson.step {
        lesson.step = index;
    }
    let step = STEPS[index].0;
    // On peut essayer autant qu'on veut.
    if step == Step::Dash && player.grounded && player.dashes == 0 {
        player.dashes = 1;
    }
    if !lesson.done[index] && step.is_done(&player, &game, column, &feats, knocked) {
        lesson.done[index] = true;
        sfx.write(Sfx::Combo(3));
    }
}

fn graduate(game: Res<Game>, mut lesson: ResMut<Lesson>, mut next: ResMut<NextState<AppState>>) {
    if game.level == LESSON && game.status == Status::Won {
        lesson.finished = true;
        next.set(AppState::Welcome);
    }
}

fn spawn_card(mut commands: Commands) {
    commands
        .spawn((
            Hud,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                top: Val::Px(104.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            Card { shown: None },
            Node {
                display: Display::None,
                ..default()
            },
            Pickable::IGNORE,
        ));
}

fn update_card(
    mut commands: Commands,
    state: Res<State<AppState>>,
    game: Res<Game>,
    lesson: Res<Lesson>,
    settings: Res<Settings>,
    (ui, assets): (Res<UiArt>, Res<AssetServer>),
    card: Single<(Entity, &mut Card, &mut Node)>,
) {
    let (entity, mut card, mut node) = card.into_inner();
    let shown = game.level == LESSON && *state.get() == AppState::Playing;
    let display = if shown { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
    // Les touches ont pu changer pendant la pause.
    let wanted = Some((lesson.step, lesson.done[lesson.step]));
    if !shown || (card.shown == wanted && !settings.is_changed()) {
        return;
    }
    card.shown = wanted;
    commands
        .entity(entity)
        .despawn_children()
        .with_children(|card| fill_card(card, &ui, &assets, &settings, &lesson));
}

fn fill_card(
    card: &mut ChildSpawnerCommands,
    ui: &UiArt,
    assets: &AssetServer,
    settings: &Settings,
    lesson: &Lesson,
) {
    let step = STEPS[lesson.step].0;
    // Le cadre et le padding sont sur deux noeuds (voir spawn_screen).
    card.spawn((framed(ui.panel.clone()), Pickable::IGNORE))
        .with_children(|frame| {
            let inside = Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(16.0),
                padding: UiRect::axes(Val::Px(26.0), Val::Px(8.0)),
                ..default()
            };
            frame
                .spawn((inside, Pickable::IGNORE))
                .with_children(|line| {
                    // C'est lui qui parle.
                    let size = SNAIL * 2.0;
                    let face = Node {
                        width: Val::Px(size.x),
                        height: Val::Px(size.y),
                        ..default()
                    };
                    line.spawn((portrait(assets, MEADOW, 1.6), face, Pickable::IGNORE));
                    let count = format!("{} / {}", lesson.step + 1, STEPS.len());
                    line.spawn((label(&count, SMALL, GOLD), Pickable::IGNORE));
                    if lesson.done[lesson.step] {
                        let check = icon_image(ui, editor::CHECK, 32.0);
                        line.spawn((check, Pickable::IGNORE));
                        let text = tr("Bien joué, petit !", "Well done, little one!");
                        line.spawn((label(text, MEDIUM, GOLD), Pickable::IGNORE));
                        return;
                    }
                    let keys = step.keys().iter();
                    let keys = keys
                        .map(|key| Icon::Key(cap(settings, key.0, step)))
                        .collect();
                    let pad = if step == Step::Run {
                        vec![Icon::Pad(Some(STICK))]
                    } else {
                        let pad = step.keys().iter();
                        pad.map(|key| Icon::pad(settings.pad.get(key.1))).collect()
                    };
                    for (with_pad, icons) in [(false, keys), (true, pad)] {
                        let hidden = Node {
                            display: Display::None,
                            ..default()
                        };
                        line.spawn((ShownWithPad(with_pad), hidden, Pickable::IGNORE))
                            .with_children(|line| {
                                spawn_entry(line, ui, icons, label(step.text(), MEDIUM, CREAM));
                            });
                    }
                });
        });
}

/// La touche a montrer. Pour courir, la fleche si elle marche : la lettre n'est
/// pas la meme sur tous les claviers.
fn cap(settings: &Settings, key: GameKey, step: Step) -> Cap {
    let [chosen, arrow] = settings.keys(key);
    if step == Step::Run && arrow != chosen {
        Cap::key(arrow)
    } else {
        settings.key_cap(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{Level, Levels};

    /// Ce qu'il faut pour chaque geste est bien a sa place dans le niveau.
    #[test]
    fn the_level_teaches_every_step() {
        let levels = Levels::load();
        let file = levels.get(LESSON).unwrap();
        let width = file.tiles[0].len() as i32;
        assert!(STEPS.is_sorted_by_key(|step| step.1));
        for (i, (step, first)) in STEPS.into_iter().enumerate() {
            let last = STEPS.get(i + 1).map_or(width, |next| next.1);
            let has = |wanted: char| {
                let mut cells = file.cells();
                cells.any(|(cell, symbol)| symbol == wanted && (first..last).contains(&cell.x))
            };
            let needed = match step {
                Step::Run => 'P',
                Step::Block => '?',
                Step::Stomp => 'E',
                Step::Dash => '*',
                Step::Pound => 'B',
                Step::Pipe => '"',
                Step::Flag => 'F',
                Step::Jump | Step::Wall => '#',
            };
            assert!(has(needed), "{step:?}");
            assert_eq!(step_at(first as f32 + 0.5), i);
        }
        // Aucun trou : on ne peut pas y tomber.
        assert!(file.under.iter().all(|line| !line.contains('.')));
        assert_eq!(Level::new(file).pipes.len(), 1);
    }

    /// Il ne compte nulle part.
    #[test]
    fn it_is_not_part_of_the_adventure() {
        let levels = Levels::load();
        assert!(levels.all().all(|(number, _)| number != LESSON));
        assert!(!Game::at_level(LESSON, 0).counts());
    }
}
