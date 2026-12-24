//! Les gelees : apparition, marche et disparition.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Animated, Art},
    game::{Game, Status},
    level::{Level, LevelEntity},
    physics::{GRAVITY, MAX_FALL, TILE, Velocity, move_and_collide, step},
    player::Player,
};

pub const ENEMY_SPEED: f32 = 70.0;
/// Au-dela de cette distance du heros, elles attendent.
pub const ENEMY_SLEEP: f32 = 600.0;
pub const ENEMY_SIZE: Vec2 = Vec2::new(28.0, 24.0);

/// Le heros lui saute-t-il dessus, plutot que de la toucher ?
pub fn is_stomp(hero: Vec2, hero_velocity: Vec2, enemy: Vec2) -> bool {
    hero_velocity.y < 0.0 && hero.y > enemy.y + 8.0
}

#[derive(Component)]
pub struct Enemy {
    pub direction: f32,
}

/// Ennemi ecrase : reste visible un court instant.
#[derive(Component)]
pub struct Dying(pub Timer);

pub fn spawn_enemy(commands: &mut Commands, art: &Art, position: Vec2) {
    commands.spawn((
        LevelEntity,
        Enemy { direction: -1.0 },
        Velocity::default(),
        art.slime.sprite(0),
        Anchor(Vec2::new(0.0, -4.0 / TILE)),
        Animated {
            first: 0,
            frames: 2,
            fps: 4.0,
        },
        Transform::from_translation(position.extend(2.0)),
    ));
}

/// Un pas de gelee : elle marche, et fait demi-tour contre un mur ou au bord
/// d'un trou.
pub fn walk(position: &mut Vec2, velocity: &mut Vec2, direction: &mut f32, level: &Level, dt: f32) {
    velocity.x = *direction * ENEMY_SPEED;
    velocity.y = (velocity.y - GRAVITY * dt).max(-MAX_FALL);
    let hits = move_and_collide(position, velocity, ENEMY_SIZE, level, dt);

    let ahead = *position + Vec2::new(*direction * ENEMY_SIZE.x / 2.0, -TILE / 2.0);
    let ledge = hits.ground && !level.is_solid((ahead / TILE).floor().as_ivec2());
    if hits.wall || ledge {
        *direction = -*direction;
    }
}

pub fn enemy_movement(
    time: Res<Time>,
    game: Res<Game>,
    level: Res<Level>,
    player: Single<&Transform, With<Player>>,
    mut enemies: Query<(&mut Transform, &mut Velocity, &mut Enemy), Without<Player>>,
) {
    if game.status != Status::Playing {
        return;
    }
    let dt = step(&time);

    for (mut transform, mut velocity, mut enemy) in &mut enemies {
        let mut position = transform.translation.truncate();
        // Les ennemis loin du joueur attendent.
        if (position.x - player.translation.x).abs() > ENEMY_SLEEP {
            continue;
        }

        walk(
            &mut position,
            &mut velocity.0,
            &mut enemy.direction,
            &level,
            dt,
        );

        transform.translation.x = position.x;
        transform.translation.y = position.y;
    }
}

pub fn remove_dying(
    mut commands: Commands,
    time: Res<Time>,
    mut dying: Query<(Entity, &mut Dying)>,
) {
    for (entity, mut timer) in &mut dying {
        if timer.0.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
        }
    }
}
