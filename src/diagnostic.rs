//! Le tableau de diagnostic : Cmd + T sur Mac, Ctrl + Maj + T ailleurs. Il dit
//! ou passe le temps, sans figer le jeu ni y toucher : le niveau compte
//! toujours. Ferme, il ne mesure rien, sauf les chargements.

mod machine;
mod meter;

use std::{
    collections::VecDeque,
    sync::atomic::{AtomicBool, Ordering::Relaxed},
    time::{Duration, Instant},
};

use bevy::{
    input::{InputSystems, keyboard::KeyboardInput},
    log::BoxedLayer,
    prelude::*,
};
use bevy_ecs::message::MessageCursor;

use crate::{
    bits::Film,
    crash,
    debug::{read_input, shortcut},
    enemy::Enemy,
    gleam::Halo,
    graphics::limit_fps,
    item::Item,
    lang::tr,
    level::{LESSON, Levels},
    settings::Rebinding,
    smash::Debris,
    ui::{SMALL, label},
    weather::Drifting,
};
use meter::Reading;

/// Entre deux releves, en secondes : plus vite, c'est illisible.
const PERIOD: f32 = 0.5;
const MOST_SYSTEMS: usize = 12;
const MOST_LOADS: usize = 5;
/// Au-dela, un nom est coupe.
const LONGEST: usize = 34;

const NIGHT: Color = Color::srgba(0.05, 0.04, 0.08, 0.86);
const TITLE: Color = Color::srgb(0.98, 0.72, 0.36);

/// Hors de Bevy : ceux qui mesurent n'y ont pas tous acces.
static OPEN: AtomicBool = AtomicBool::new(false);

fn is_open() -> bool {
    OPEN.load(Relaxed)
}

/// Ceux qui ecoutent Bevy : le journal de plantage, et les chronometres.
pub fn listeners(app: &mut App) -> Option<BoxedLayer> {
    let mut all: Vec<BoxedLayer> = vec![Box::new(meter::Listener)];
    all.extend(crash::listener(app));
    Some(Box::new(all))
}

/// Un niveau s'installe, depuis cet instant (voir `spawn_level`).
#[derive(Resource)]
pub struct Loading(pub usize, pub Instant);

/// Les derniers chargements, le plus recent d'abord.
#[derive(Resource, Default)]
struct Loads(VecDeque<(usize, Duration)>);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Section {
    Frames,
    Memory,
    Loads,
    Entities,
    Systems,
}

impl Section {
    /// Colonne par colonne.
    const ALL: [&[Self]; 2] = [
        &[Self::Frames, Self::Memory, Self::Loads],
        &[Self::Entities, Self::Systems],
    ];

    fn title(self) -> &'static str {
        match self {
            Self::Frames => tr("Images", "Frames"),
            Self::Memory => tr("Mémoire", "Memory"),
            Self::Loads => tr("Chargements", "Loading"),
            Self::Entities => tr("Entités", "Entities"),
            Self::Systems => tr("Systèmes, par image", "Systems, per frame"),
        }
    }
}

#[derive(Component)]
struct Panel;

#[derive(Component)]
struct Title(Section);

/// Une section : les noms, ou les valeurs, une par ligne.
#[derive(Component)]
struct Column(Section, bool);

/// Les images depuis le dernier releve.
#[derive(Resource, Default)]
struct Sample {
    age: f32,
    frames: u32,
    worst: f32,
    /// La memoire la plus haute, en octets.
    peak: u64,
}

pub struct DiagnosticPlugin;

impl Plugin for DiagnosticPlugin {
    fn build(&self, app: &mut App) {
        machine::plug(app);
        app.init_resource::<Loads>()
            .init_resource::<Sample>()
            .add_systems(Startup, spawn_panel)
            .add_systems(
                PreUpdate,
                // Le menu de debug ouvert garde tout le clavier pour lui.
                toggle.after(InputSystems).before(read_input),
            )
            .add_systems(Update, update_panel.run_if(is_open))
            .add_systems(
                Last,
                note_load
                    .before(limit_fps)
                    .run_if(resource_exists::<Loading>),
            );
    }
}

fn toggle(
    mut messages: ResMut<Messages<KeyboardInput>>,
    mut cursor: Local<MessageCursor<KeyboardInput>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut sample: ResMut<Sample>,
    rebinding: Res<Rebinding>,
    mut panel: Single<&mut Node, With<Panel>>,
) {
    let pressed = cursor
        .read(&messages)
        .any(|event| event.key_code == KeyCode::KeyT && event.state.is_pressed() && !event.repeat);
    if !shortcut(&keys) || rebinding.target.is_some() {
        return;
    }
    // Ce T ne doit ni agir dans le jeu, ni s'ecrire dans un nom.
    keys.reset(KeyCode::KeyT);
    if !pressed {
        return;
    }
    messages.clear();
    let open = !is_open();
    OPEN.store(open, Relaxed);
    panel.display = if open { Display::Flex } else { Display::None };
    // Ce qui restait de la derniere fois.
    *sample = Sample::default();
    let _ = (Reading::take(), machine::gpu_time());
}

fn note_load(mut commands: Commands, loading: Res<Loading>, mut loads: ResMut<Loads>) {
    loads.0.push_front((loading.0, loading.1.elapsed()));
    loads.0.truncate(MOST_LOADS);
    commands.remove_resource::<Loading>();
}

fn spawn_panel(mut commands: Commands) {
    let column = || Node {
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(10.0),
        ..default()
    };
    commands
        .spawn((
            Panel,
            // Par-dessus tous les ecrans, sans gener la souris.
            GlobalZIndex(99),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                right: Val::Px(12.0),
                top: Val::Px(84.0),
                padding: UiRect::all(Val::Px(12.0)),
                column_gap: Val::Px(28.0),
                ..default()
            },
            BackgroundColor(NIGHT),
            Pickable::IGNORE,
        ))
        .with_children(|panel| {
            for sections in Section::ALL {
                let mut side = panel.spawn((column(), Pickable::IGNORE));
                side.with_children(|side| {
                    for &section in sections {
                        side.spawn((
                            Node {
                                flex_direction: FlexDirection::Column,
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Title(section),
                                label(section.title(), SMALL, TITLE),
                                Pickable::IGNORE,
                            ));
                            parent.spawn((
                                Node {
                                    justify_content: JustifyContent::SpaceBetween,
                                    column_gap: Val::Px(20.0),
                                    ..default()
                                },
                                Pickable::IGNORE,
                                children![
                                    (
                                        Column(section, false),
                                        label("", SMALL, Color::WHITE),
                                        TextLayout::no_wrap(),
                                        Pickable::IGNORE,
                                    ),
                                    (
                                        Column(section, true),
                                        label("", SMALL, Color::WHITE),
                                        TextLayout {
                                            justify: Justify::Right,
                                            linebreak: LineBreak::NoWrap,
                                        },
                                        Pickable::IGNORE,
                                    ),
                                ],
                            ));
                        });
                    }
                });
            }
        });
}

/// Un nom, et ce qu'il vaut.
type Lines = Vec<(String, String)>;

#[allow(clippy::too_many_arguments)]
fn update_panel(
    time: Res<Time<Real>>,
    mut sample: ResMut<Sample>,
    loads: Res<Loads>,
    levels: Res<Levels>,
    entities: Query<Traits>,
    mut titles: Query<(&Title, &mut Text), Without<Column>>,
    mut columns: Query<(&Column, &mut Text)>,
) {
    sample.age += time.delta_secs();
    sample.frames += 1;
    sample.worst = sample.worst.max(time.delta_secs());
    if sample.age < PERIOD {
        return;
    }
    let reading = Reading::take();
    let gpu = machine::gpu_time();
    let memory = machine::memory();
    sample.peak = sample.peak.max(memory.unwrap_or(0));
    let show = |section| match section {
        Section::Frames => frame_lines(&sample, &reading, gpu),
        Section::Memory => vec![
            (tr("Utilisée", "Used").into(), megabytes(memory)),
            (
                tr("Maximum", "Peak").into(),
                megabytes(memory.map(|_| sample.peak)),
            ),
        ],
        Section::Loads => load_lines(&loads, &levels),
        Section::Entities => entity_lines(entities.iter().map(Group::of)),
        Section::Systems => system_lines(&reading, sample.frames),
    };
    for section in Section::ALL.into_iter().flatten().copied() {
        let (names, values): (Vec<_>, Vec<_>) = show(section).into_iter().unzip();
        for (column, mut text) in &mut columns {
            if column.0 == section {
                text.0 = if column.1 { &values } else { &names }.join("\n");
            }
        }
    }
    // La langue a pu changer.
    for (title, mut text) in &mut titles {
        if text.0 != title.0.title() {
            text.0 = title.0.title().into();
        }
    }
    (sample.age, sample.frames, sample.worst) = (0.0, 0, 0.0);
}

fn milliseconds(time: Duration) -> String {
    format!("{:.2} ms", time.as_secs_f64() * 1000.0)
}

fn megabytes(bytes: Option<u64>) -> String {
    bytes.map_or("...".into(), |bytes| {
        format!("{} {}", bytes / 1_000_000, tr("Mo", "MB"))
    })
}

fn frame_lines(sample: &Sample, reading: &Reading, gpu: Option<Duration>) -> Lines {
    let frames = sample.frames.max(1);
    let per_frame =
        |work: Duration, waiting: Duration| milliseconds(work.saturating_sub(waiting) / frames);
    let average = Duration::from_secs_f32(sample.age / frames as f32);
    vec![
        (
            "FPS".into(),
            format!("{:.0}", frames as f32 / sample.age.max(f32::EPSILON)),
        ),
        (tr("Durée", "Duration").into(), milliseconds(average)),
        (
            tr("La pire", "Worst").into(),
            milliseconds(Duration::from_secs_f32(sample.worst)),
        ),
        (
            tr("CPU, jeu", "CPU, game").into(),
            per_frame(reading.schedule("Main"), reading.system(LIMIT)),
        ),
        (
            tr("CPU, rendu", "CPU, rendering").into(),
            per_frame(reading.schedule("Render"), reading.system(SCREEN)),
        ),
        ("GPU".into(), gpu.map_or("...".into(), milliseconds)),
    ]
}

/// Ceux-la attendent, l'image suivante ou l'ecran : ce n'est pas du travail.
const LIMIT: &str = "graphics::limit_fps";
const SCREEN: &str = "window::prepare_windows";

fn system_lines(reading: &Reading, frames: u32) -> Lines {
    let mut systems: Vec<_> = reading
        .systems
        .iter()
        .filter(|(name, _)| !name.ends_with(LIMIT) && !name.ends_with(SCREEN))
        .collect();
    systems.sort_by_key(|(_, time)| std::cmp::Reverse(*time));
    systems.truncate(MOST_SYSTEMS);
    let line =
        |(name, time): &(String, Duration)| (short_name(name), milliseconds(*time / frames.max(1)));
    systems.into_iter().map(line).collect()
}

/// `kitsu::enemy::enemy_movement` : `enemy::enemy_movement`.
fn short_name(name: &str) -> String {
    let plain = name.split('<').next().unwrap_or(name);
    let parts: Vec<_> = plain.split("::").filter(|part| !part.is_empty()).collect();
    // Trop long, il perd le nom de son fichier, puis sa fin.
    let fits = |name: &String| name.chars().count() <= LONGEST;
    let from = |count| parts[parts.len().saturating_sub(count)..].join("::");
    let short = from(1);
    if let Some(name) = Some(from(2)).filter(fits) {
        return name;
    }
    if fits(&short) {
        return short;
    }
    let start: String = short.chars().take(LONGEST - 3).collect();
    format!("{start}...")
}

fn load_lines(loads: &Loads, levels: &Levels) -> Lines {
    let name = |level| match level {
        LESSON => tr("Leçon", "Lesson").into(),
        _ => levels
            .get(level)
            .map_or(level.to_string(), |file| file.name().to_string()),
    };
    let lines = loads.0.iter();
    lines
        .map(|(level, time)| (name(*level), format!("{} ms", time.as_millis())))
        .collect()
}

/// Ce qui dit de quel groupe est une entite.
type Traits = (
    (Has<Node>, Has<TextSpan>),
    Has<Enemy>,
    Has<Item>,
    (Has<Debris>, Has<Film>, Has<Drifting>),
    Has<Halo>,
    Has<AudioPlayer>,
    Has<Sprite>,
);

/// Chaque entite est dans un seul groupe.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Group {
    Enemies,
    Items,
    Particles,
    Halos,
    Sprites,
    Interface,
    Sounds,
    Others,
}

impl Group {
    const ALL: [Self; 8] = [
        Self::Enemies,
        Self::Items,
        Self::Particles,
        Self::Halos,
        Self::Sprites,
        Self::Interface,
        Self::Sounds,
        Self::Others,
    ];

    #[allow(clippy::type_complexity)]
    fn of(
        ((node, span), enemy, item, (debris, film, drifting), halo, sound, sprite): (
            (bool, bool),
            bool,
            bool,
            (bool, bool, bool),
            bool,
            bool,
            bool,
        ),
    ) -> Self {
        match () {
            _ if node || span => Self::Interface,
            _ if enemy => Self::Enemies,
            _ if item => Self::Items,
            _ if debris || film || drifting => Self::Particles,
            _ if halo => Self::Halos,
            _ if sound => Self::Sounds,
            _ if sprite => Self::Sprites,
            _ => Self::Others,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Enemies => tr("Ennemis", "Enemies"),
            Self::Items => tr("Objets", "Items"),
            Self::Particles => tr("Particules", "Particles"),
            Self::Halos => tr("Halos", "Halos"),
            Self::Sprites => tr("Décor et mécanismes", "Scenery and devices"),
            Self::Interface => tr("Interface", "Interface"),
            Self::Sounds => tr("Sons", "Sounds"),
            Self::Others => tr("Autres", "Others"),
        }
    }
}

fn entity_lines(groups: impl Iterator<Item = Group>) -> Lines {
    let mut counts = [0; Group::ALL.len()];
    groups.for_each(|group| counts[group as usize] += 1);
    let total: u32 = counts.iter().sum();
    let mut lines = vec![(tr("Total", "Total").to_string(), total.to_string())];
    let all = Group::ALL.iter().zip(counts);
    lines.extend(all.map(|(group, count)| (group.name().into(), count.to_string())));
    lines
}

#[cfg(test)]
mod tests {
    use bevy::log::{tracing, tracing_subscriber::prelude::*};

    use super::*;

    #[test]
    fn names_are_short() {
        assert_eq!(
            short_name("kitsu::enemy::enemy_movement"),
            "enemy::enemy_movement"
        );
        assert_eq!(short_name("bevy_ui::a::b<x::Y, z::W>"), "a::b");
        assert_eq!(short_name("seul"), "seul");
        let long = short_name(&format!("a::{}", "x".repeat(80)));
        assert_eq!(long.chars().count(), LONGEST);
    }

    #[test]
    fn groups_are_in_order() {
        for (index, group) in Group::ALL.into_iter().enumerate() {
            assert_eq!(group as usize, index);
        }
        let lines = entity_lines([Group::Items, Group::Items, Group::Others].into_iter());
        assert_eq!(lines[0].1, "3");
        assert_eq!(lines[1 + Group::Items as usize].1, "2");
    }

    /// Ferme, rien n'est mesure. Ouvert, un systeme n'est pas charge du temps
    /// de ceux qu'il lance, et Bevy donne bien leurs vrais noms.
    #[test]
    fn systems_are_timed() {
        const LONG: Duration = Duration::from_millis(30);
        fn slow_child() {
            std::thread::sleep(LONG);
        }
        fn parent(world: &mut World) {
            world.run_schedule(Update);
        }
        let layers = tracing_subscriber_registry();
        tracing::subscriber::with_default(layers, || {
            let mut world = World::new();
            let mut inner = Schedule::new(Update);
            inner.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
            inner.add_systems(slow_child);
            world.add_schedule(inner);
            let mut outer = Schedule::new(First);
            outer.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
            outer.add_systems(parent);
            outer.run(&mut world);
            assert_eq!(Reading::take().system("slow_child"), Duration::ZERO);
            OPEN.store(true, Relaxed);
            outer.run(&mut world);
            OPEN.store(false, Relaxed);
            let reading = Reading::take();
            assert!(reading.system("slow_child") >= LONG);
            assert!(reading.system("::parent") < LONG);
            assert!(reading.schedule("First") >= LONG);
        });
    }

    fn tracing_subscriber_registry() -> impl tracing::Subscriber + Send + Sync {
        bevy::log::tracing_subscriber::registry().with(meter::Listener)
    }
}
