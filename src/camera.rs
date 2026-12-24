//! Camera qui suit le joueur.

use bevy::{camera::ScalingMode, prelude::*};

use crate::{
    level::{LEVEL, Level},
    physics::TILE,
    player::Player,
};

pub fn spawn_camera(mut commands: Commands) {
    // Hauteur visible fixe = hauteur du niveau, quelle que soit la fenetre.
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: LEVEL.len() as f32 * TILE,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_xyz(0.0, LEVEL.len() as f32 * TILE / 2.0, 0.0),
    ));
}

pub fn camera_follow(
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
    transform.translation.y = level.height as f32 * TILE / 2.0;
}
