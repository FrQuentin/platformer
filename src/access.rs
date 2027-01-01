//! Les aides de l'onglet Confort : un decor estompe, des reperes autour du heros
//! et des dangers, et moins de flashs. Les sous-titres sont dans
//! access/subtitles.rs, et les aides de l'onglet Aides dans player.rs et game.rs.

mod subtitles;

pub use subtitles::{Notice, Subtitles, Topic, Topics, What};

use std::sync::atomic::{AtomicBool, Ordering};

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{
    art::Retouch,
    camera::{GameCamera, camera_follow},
    enemy::{Dying, Enemy},
    hazard::{Hazard, Trap},
    menu::AppState,
    physics::TILE,
    player::Player,
    settings::Settings,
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
            sprite.paint(color);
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
        Trap::Lava | Trap::Laser { .. } | Trap::Grinder => None,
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

pub struct AccessPlugin;

impl Plugin for AccessPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(subtitles::SubtitlesPlugin)
            .add_systems(Startup, (spawn_backdrop, draw_shapes))
            .add_systems(
                Update,
                (
                    follow_settings,
                    dim_backdrop.after(camera_follow),
                    (mark, hide_marks).chain(),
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
}
