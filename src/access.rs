//! Les aides de l'onglet Confort : un decor estompe, des reperes autour du heros
//! et des dangers, les bruits ecrits a l'ecran, et moins de flashs. Celles de
//! l'onglet Aides sont dans player.rs et game.rs.

use std::sync::atomic::{AtomicBool, Ordering};

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{
    camera::{GameCamera, camera_follow},
    enemy::{Dying, Enemy},
    hazard::{Hazard, Trap},
    lang::tr,
    menu::AppState,
    physics::TILE,
    player::Player,
    settings::Settings,
    ui::{BIG, label},
};

/// Le joueur veut moins de flashs. Lu de partout, comme la langue.
static CALM: AtomicBool = AtomicBool::new(false);

/// Rien ne doit clignoter vite, ni eclairer tout l'ecran d'un coup.
pub fn is_calm() -> bool {
    CALM.load(Ordering::Relaxed)
}

/// Un clignotement : vrai la moitie du temps, `speed` fois par seconde. Une fois
/// par seconde au plus quand le joueur veut du calme.
pub fn blink(clock: f32, speed: f32) -> bool {
    (clock * paced(speed, is_calm())).rem_euclid(1.0) < 0.5
}

fn paced(speed: f32, calm: bool) -> f32 {
    if calm { speed.min(1.0) } else { speed }
}

fn follow_settings(settings: Res<Settings>) {
    if settings.is_changed() {
        CALM.store(settings.calm, Ordering::Relaxed);
    }
}

/// Le voile, juste devant le dernier calque du decor (voir background.rs).
#[derive(Component)]
struct Backdrop;

const VEIL_DEPTH: f32 = -49.0;
const VEIL: Color = Color::srgb(0.20, 0.23, 0.32);
/// A 100 %, on devine encore le decor.
const THICKEST: f32 = 0.92;

fn spawn_backdrop(mut commands: Commands) {
    commands.spawn((
        Backdrop,
        Sprite::from_color(VEIL, Vec2::splat(8000.0)),
        Transform::from_xyz(0.0, 0.0, VEIL_DEPTH),
        Visibility::Hidden,
    ));
}

fn is_in_level(state: &AppState) -> bool {
    use AppState::*;
    matches!(state, Playing | Paused | Transition | Won | Lost)
}

fn dim_backdrop(
    settings: Res<Settings>,
    state: Res<State<AppState>>,
    camera: Single<&Transform, (With<GameCamera>, Without<Backdrop>)>,
    veil: Single<(&mut Transform, &mut Sprite, &mut Visibility), With<Backdrop>>,
) {
    let (mut place, mut sprite, mut visibility) = veil.into_inner();
    let shown = settings.backdrop > 0 && is_in_level(state.get());
    visibility.set_if_neq(if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if shown {
        place.translation.x = camera.translation.x;
        place.translation.y = camera.translation.y;
        let color = VEIL.with_alpha(THICKEST * f32::from(settings.backdrop) / 100.0);
        if sprite.color != color {
            sprite.color = color;
        }
    }
}

/// Un cercle pour le heros, un losange pour les dangers : la forme suffit a qui
/// ne distingue pas les couleurs.
#[derive(Resource)]
struct Shapes {
    circle: Handle<Image>,
    diamond: Handle<Image>,
}

const HERO: Color = Color::srgb(0.35, 0.90, 1.0);
const DANGER: Color = Color::srgb(1.0, 0.22, 0.20);
/// Juste derriere celui qu'il entoure.
const BEHIND: f32 = -0.02;

/// Le cote de leurs images, en pixels.
const SIDE: u32 = 32;

/// Un anneau blanc borde de noir ; `gap` : la distance au milieu.
fn shape(gap: impl Fn(Vec2) -> f32) -> Image {
    let middle = (SIDE as f32 - 1.0) / 2.0;
    let mut data = Vec::new();
    for y in 0..SIDE {
        for x in 0..SIDE {
            let from_edge = middle - gap(Vec2::new(x as f32, y as f32) - middle);
            data.extend(match from_edge {
                edge if edge < 0.0 => [0, 0, 0, 0],
                edge if edge < 1.2 => [0, 0, 0, 255],
                edge if edge < 3.2 => [255, 255, 255, 255],
                edge if edge < 4.2 => [0, 0, 0, 255],
                _ => [255, 255, 255, 80],
            });
        }
    }
    let size = Extent3d {
        width: SIDE,
        height: SIDE,
        depth_or_array_layers: 1,
    };
    let format = TextureFormat::Rgba8UnormSrgb;
    let usage = RenderAssetUsages::RENDER_WORLD;
    Image::new(size, TextureDimension::D2, data, format, usage)
}

fn draw_shapes(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.insert_resource(Shapes {
        circle: images.add(shape(Vec2::length)),
        diamond: images.add(shape(|from| from.x.abs() + from.y.abs())),
    });
}

/// Le repere, enfant de celui qu'il entoure.
#[derive(Component)]
struct Mark;

/// Il a deja le sien.
#[derive(Component)]
struct Marked;

/// La taille du repere d'un piege, en cases. La lave et les rayons se voient de
/// loin, et n'ont pas de milieu a entourer.
fn trap_mark(trap: Trap) -> Option<f32> {
    match trap {
        Trap::Lava | Trap::Laser { .. } => None,
        Trap::Crusher { .. } => Some(4.4),
        _ => Some(2.7),
    }
}

/// Un piege efface, comme un boulet qui n'est pas encore parti, n'a pas de
/// repere.
fn hide_marks(
    owners: Query<&Sprite, Without<Mark>>,
    mut marks: Query<(&ChildOf, &mut Visibility), With<Mark>>,
) {
    for (parent, mut visibility) in &mut marks {
        let faded = owners.get(parent.parent());
        let faded = faded.is_ok_and(|sprite| sprite.color.alpha() < 0.1);
        visibility.set_if_neq(if faded {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

#[allow(clippy::type_complexity)]
fn mark(
    mut commands: Commands,
    settings: Res<Settings>,
    shapes: Res<Shapes>,
    heroes: Query<Entity, (With<Player>, Without<Marked>)>,
    enemies: Query<(Entity, &Enemy), (Without<Marked>, Without<Dying>)>,
    traps: Query<(Entity, &Hazard), Without<Marked>>,
    dying: Query<(), With<Dying>>,
    marks: Query<(Entity, &ChildOf), With<Mark>>,
) {
    for (entity, parent) in &marks {
        if !settings.marks || dying.contains(parent.parent()) {
            commands.entity(entity).despawn();
            commands.entity(parent.parent()).remove::<Marked>();
        }
    }
    if !settings.marks {
        return;
    }
    let mut surround = |entity, image: &Handle<Image>, color, side| {
        commands.entity(entity).insert(Marked).with_child((
            Mark,
            Sprite {
                image: image.clone(),
                color,
                custom_size: Some(Vec2::splat(side)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, BEHIND),
        ));
    };
    for hero in &heroes {
        surround(hero, &shapes.circle, HERO, 2.5 * TILE);
    }
    for (entity, enemy) in &enemies {
        let side = 2.4 * enemy.size().max_element();
        surround(entity, &shapes.diamond, DANGER, side.max(2.7 * TILE));
    }
    for (entity, hazard) in &traps {
        if let Some(side) = trap_mark(hazard.trap) {
            surround(entity, &shapes.diamond, DANGER, side * TILE);
        }
    }
}

/// Ce qu'on ecrit pour un fichier de assets/sounds/. Rien pour les bruits de
/// tous les instants : ils cacheraient ceux qui comptent.
fn caption(sound: &str) -> Option<&'static str> {
    Some(match sound {
        // Des dangers.
        "chomp" => tr("Une plante claque des dents", "A plant snaps its jaws"),
        "spit" => tr("Une plante crache du feu", "A plant spits fire"),
        "crack" => tr("Ça craque au-dessus !", "Something cracks above!"),
        "rubble" => tr("Des pierres tombent", "Rocks are falling"),
        "shatter" => tr("De la glace se brise", "Ice shatters"),
        "explosion" | "tnt" => tr("Explosion !", "Explosion!"),
        "beep" => tr("Bip d'alerte !", "Warning beep!"),
        "laser" => tr("Tir de laser", "Laser shot"),
        "geyser" => tr("Un geyser gronde", "A geyser roars"),
        "crusher" => tr("Une presse s'écrase", "A crusher slams down"),
        "cannon" => tr("Coup de canon", "Cannon shot"),
        "ice_shot" => tr("Un canon à glace tire", "An ice cannon fires"),
        "splash" => tr("Plouf !", "Splash!"),
        "golem" => tr("Un golem arrache une pierre", "A golem rips out a rock"),
        "boulder" => tr("Un rocher tombe", "A boulder lands"),
        "boo" => tr("Un fantôme ouvre les yeux", "A ghost opens its eyes"),
        "squeak" => tr("Petit cri aigu", "High-pitched squeak"),
        "hiss" => tr("Sifflement", "Hissing"),
        "bellow" => tr("Un cerf brame", "A stag bellows"),
        // Les ruses des boss.
        "omen_burrow" => tr("Le scarabée va s'enfouir !", "The scarab digs in!"),
        "omen_dung" => tr(
            "Une grosse boule va rouler !",
            "A big ball is about to roll!",
        ),
        "omen_swarm" => tr("L'essaim arrive !", "The swarm is coming!"),
        "omen_ring" => tr(
            "La reine va lancer ses dards !",
            "The queen readies her stingers!",
        ),
        "omen_candy" => tr("Il va pleuvoir des bonbons !", "Candy is about to rain!"),
        "omen_blobs" => tr("Le géant va cracher !", "The giant is about to spit!"),
        "omen_blink" => tr("Kuro va disparaître !", "Kuro is about to vanish!"),
        "omen_tails" => tr(
            "Les queues de Kuro s'enflamment !",
            "Kuro's tails catch fire!",
        ),
        "omen_hook" => tr("Le crochet tournoie !", "The hook is swinging!"),
        "omen_kegs" => tr("Une mèche grésille !", "A fuse is fizzing!"),
        "omen_spiral" => tr(
            "Le calmar se gonfle d'encre !",
            "The squid swells with ink!",
        ),
        "omen_wave" => tr("Des tentacules montent !", "Tentacles are rising!"),
        // Ce qui presse.
        "tick" => tr("Tic-tac...", "Tick-tock..."),
        "pulley" => tr("Une poulie grince", "A pulley creaks"),
        "snap" => tr("Une corde casse !", "A rope snaps!"),
        "pebbles" => tr("Des cailloux tombent du bord", "Pebbles fall off the edge"),
        "unshield" => tr("Protection perdue", "Protection lost"),
        "pop" => tr("La bulle éclate", "The bubble pops"),
        "yelp" => tr("Le tanuki s'enfuit !", "The tanuki runs away!"),
        "hurt" => tr("Aïe !", "Ouch!"),
        // De bonnes nouvelles.
        "checkpoint" => tr("Point de passage", "Checkpoint"),
        "achievement" => tr("Petite fanfare", "Little fanfare"),
        "plate" => tr("Une dalle s'enfonce", "A pressure plate clicks"),
        "door" | "airlock" => tr("Une porte s'ouvre", "A door opens"),
        "howl" => tr("Kitsu hurle comme un loup", "Kitsu howls like a wolf"),
        "thunder" => tr("Coup de tonnerre", "Thunderclap"),
        _ => return None,
    })
}

/// Le temps de lire une ligne, et combien il y en a au plus.
const READ: f32 = 2.5;
const LINES: usize = 3;

/// Ce qu'on vient d'entendre, la plus ancienne d'abord.
#[derive(Resource, Default)]
struct Heard(Vec<(&'static str, f32)>);

impl Heard {
    /// Un bruit qui se repete garde sa ligne.
    fn hear(&mut self, text: &'static str) {
        if let Some(line) = self.0.iter_mut().find(|line| line.0 == text) {
            line.1 = READ;
            return;
        }
        if self.0.len() == LINES {
            self.0.remove(0);
        }
        self.0.push((text, READ));
    }

    fn fade(&mut self, dt: f32) {
        self.0.retain_mut(|line| {
            line.1 -= dt;
            line.1 > 0.0
        });
    }
}

/// Une des lignes, de haut en bas, et son texte.
#[derive(Component)]
struct CaptionLine(usize);

#[derive(Component)]
struct CaptionText(usize);

fn spawn_captions(mut commands: Commands) {
    let column = Node {
        position_type: PositionType::Absolute,
        left: Val::Px(12.0),
        bottom: Val::Px(12.0),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::FlexStart,
        row_gap: Val::Px(4.0),
        ..default()
    };
    commands
        .spawn((column, Pickable::IGNORE))
        .with_children(|column| {
            for index in 0..LINES {
                let line = Node {
                    display: Display::None,
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                    ..default()
                };
                let dark = BackgroundColor(Color::srgba(0.05, 0.04, 0.09, 0.88));
                column
                    .spawn((CaptionLine(index), line, dark, Pickable::IGNORE))
                    .with_child((CaptionText(index), label("", BIG, Color::WHITE)));
            }
        });
}

/// Tous les bruits passent par un `AudioPlayer`, d'ou qu'ils viennent.
fn listen(
    time: Res<Time>,
    settings: Res<Settings>,
    state: Res<State<AppState>>,
    assets: Res<AssetServer>,
    sounds: Query<&AudioPlayer, Added<AudioPlayer>>,
    mut heard: ResMut<Heard>,
) {
    if !settings.captions || !is_in_level(state.get()) {
        heard.0.clear();
        return;
    }
    if *state.get() == AppState::Paused {
        return;
    }
    heard.fade(time.delta_secs());
    for sound in &sounds {
        let path = assets.get_path(sound.0.id());
        let name = path.as_ref().and_then(|path| path.path().file_stem());
        if let Some(text) = name.and_then(|name| caption(name.to_str()?)) {
            heard.hear(text);
        }
    }
}

fn show_captions(
    heard: Res<Heard>,
    state: Res<State<AppState>>,
    mut lines: Query<(&CaptionLine, &mut Node)>,
    mut texts: Query<(&CaptionText, &mut Text)>,
) {
    let line = |index: usize| {
        let playing = *state.get() == AppState::Playing;
        heard.0.get(index).filter(|_| playing)
    };
    for (row, mut node) in &mut lines {
        let display = if line(row.0).is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (row, mut text) in &mut texts {
        if let Some((wanted, _)) = line(row.0)
            && text.0 != *wanted
        {
            text.0 = (*wanted).into();
        }
    }
}

pub struct AccessPlugin;

impl Plugin for AccessPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Heard>()
            .add_systems(Startup, (spawn_backdrop, draw_shapes, spawn_captions))
            .add_systems(
                Update,
                (
                    follow_settings,
                    dim_backdrop.after(camera_follow),
                    (mark, hide_marks).chain(),
                    (listen, show_captions).chain(),
                ),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calm_blinks_are_slow() {
        assert_eq!(paced(8.0, true), 1.0);
        assert_eq!(paced(0.5, true), 0.5);
        assert_eq!(paced(8.0, false), 8.0);
        assert!(blink(0.01, 5.0) && !blink(0.11, 5.0) && blink(0.21, 5.0));
    }

    /// Chaque legende correspond a un vrai fichier : un nom mal ecrit ne
    /// s'afficherait jamais.
    #[test]
    fn captions_name_real_sounds() {
        let source = include_str!("access.rs");
        let start = source.find("fn caption(").unwrap();
        let body = &source[start..start + source[start..].find("_ => return None").unwrap()];
        let mut count = 0;
        for line in body.lines().filter(|line| line.contains("=>")) {
            let names = line.split("=>").next().unwrap().split('|');
            for name in names.map(|name| name.trim().trim_matches('"')) {
                assert!(caption(name).is_some(), "{name}");
                let file = format!("assets/sounds/{name}.ogg");
                assert!(std::path::Path::new(&file).exists(), "{file}");
                count += 1;
            }
        }
        assert!(count > 30);
        assert_eq!(caption("jump"), None);
    }

    #[test]
    fn captions_leave_and_do_not_repeat() {
        let mut heard = Heard::default();
        for text in ["a", "b", "a", "c", "d"] {
            heard.hear(text);
        }
        let texts: Vec<_> = heard.0.iter().map(|line| line.0).collect();
        assert_eq!(texts, ["b", "c", "d"]);
        heard.fade(READ - 0.1);
        heard.hear("c");
        heard.fade(0.2);
        assert_eq!(heard.0.len(), 1);
    }
}
