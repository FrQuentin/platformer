//! Camera qui suit le joueur.

use bevy::{camera::ScalingMode, prelude::*};

use crate::{
    level::{DEPTH, HEIGHT, Level},
    physics::TILE,
    player::Player,
};

pub fn spawn_camera(mut commands: Commands) {
    // Hauteur visible fixe = hauteur du niveau, quelle que soit la fenetre.
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: HEIGHT as f32 * TILE,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_xyz(0.0, HEIGHT as f32 * TILE / 2.0, 0.0),
    ));
}

/// Secousse de la camera, en temps restant.
#[derive(Resource, Default)]
pub struct Shake(pub f32);

pub const SHAKE_TIME: f32 = 0.18;

pub fn camera_follow(
    time: Res<Time>,
    mut shake: ResMut<Shake>,
    level: Res<Level>,
    player: Single<&Transform, With<Player>>,
    camera: Single<(&mut Transform, &Projection), (With<Camera2d>, Without<Player>)>,
) {
    let (mut transform, projection) = camera.into_inner();
    let Projection::Orthographic(ortho) = projection else {
        return;
    };
    // La camera ne sort pas du niveau.
    let half = ortho.area.width() / 2.0;
    let max = (level.width as f32 * TILE - half).max(half);
    transform.translation.x = player.translation.x.clamp(half, max);
    // Dans un trou, elle descend plus vite que lui : on voit ou il tombe.
    let dive = ((player.translation.y - 2.0 * TILE) * 2.0).clamp(-DEPTH as f32 * TILE, 0.0);
    shake.0 = (shake.0 - time.delta_secs()).max(0.0);
    let jolt = (shake.0 * 90.0).sin() * 7.0 * shake.0 / SHAKE_TIME;
    transform.translation.y = level.height as f32 * TILE / 2.0 + dive + jolt.round();
}
