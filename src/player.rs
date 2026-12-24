//! Le heros : apparition, deplacement et animation.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Animated, Art},
    game::{Game, Status},
    level::{Level, LevelEntity},
    physics::{GRAVITY, MAX_FALL, TILE, Velocity, move_and_collide, step},
    settings::{GameKey, Settings},
    sound::Sfx,
};

pub const RUN_SPEED: f32 = 260.0;
pub const ACCEL: f32 = 1800.0;
pub const JUMP_SPEED: f32 = 680.0;
pub const COYOTE_TIME: f32 = 0.10; // on peut encore sauter juste apres un rebord
pub const JUMP_BUFFER: f32 = 0.12; // saut memorise juste avant d'atterrir
/// Duree sans danger apres une mort, en secondes.
pub const INVINCIBLE_TIME: f32 = 1.5;
pub const PLAYER_SIZE: Vec2 = Vec2::new(22.0, 30.0);

#[derive(Component, Default)]
pub struct Player {
    pub grounded: bool,
    pub coyote: f32,
    pub jump_buffer: f32,
    /// Temps d'invincibilite restant : les ennemis ne blessent pas.
    pub invincible: f32,
}

pub fn spawn_player(commands: &mut Commands, art: &Art, position: Vec2) {
    commands.spawn((
        LevelEntity,
        Player::default(),
        Velocity::default(),
        art.hero.sprite(0),
        Anchor(Vec2::new(0.0, -1.0 / TILE)),
        Animated {
            first: 0,
            frames: 1,
            fps: 1.0,
        },
        Transform::from_translation(position.extend(3.0)),
    ));
}

pub fn player_movement(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    mut game: ResMut<Game>,
    mut level: ResMut<Level>,
    player: Single<(&mut Transform, &mut Velocity, &mut Player)>,
    mut sprites: Query<&mut Sprite>,
    mut sfx: MessageWriter<Sfx>,
) {
    if game.status != Status::Playing {
        return;
    }
    let dt = step(&time);
    let (mut transform, mut velocity, mut player) = player.into_inner();

    player.invincible = (player.invincible - dt).max(0.0);

    // Les touches choisies dans les reglages.
    let left = keys.any_pressed(settings.keys(GameKey::Left));
    let right = keys.any_pressed(settings.keys(GameKey::Right));
    let jump_keys = settings.keys(GameKey::Jump);

    let direction = (right as i32 - left as i32) as f32;
    let target = direction * RUN_SPEED;
    let change = target - velocity.0.x;
    velocity.0.x += change.clamp(-ACCEL * dt, ACCEL * dt);

    player.coyote = if player.grounded {
        COYOTE_TIME
    } else {
        player.coyote - dt
    };
    player.jump_buffer = if keys.any_just_pressed(jump_keys) {
        JUMP_BUFFER
    } else {
        player.jump_buffer - dt
    };

    if player.jump_buffer > 0.0 && player.coyote > 0.0 {
        velocity.0.y = JUMP_SPEED;
        sfx.write(Sfx::Jump);
        player.jump_buffer = 0.0;
        player.coyote = 0.0;
    }

    // Relacher la touche tot = petit saut.
    let gravity = if velocity.0.y > 0.0 && !keys.any_pressed(jump_keys) {
        GRAVITY * 2.2
    } else {
        GRAVITY
    };
    velocity.0.y = (velocity.0.y - gravity * dt).max(-MAX_FALL);

    let mut position = transform.translation.truncate();
    let hits = move_and_collide(&mut position, &mut velocity.0, PLAYER_SIZE, &level, dt);
    player.grounded = hits.ground;

    // Coup de tete dans un bloc "?"
    if let Some(cell) = hits.ceiling {
        if let Some((entity, symbol)) = level.solids.get_mut(&cell) {
            if *symbol == '?' {
                *symbol = 'B';
                game.coins += 1;
                sfx.write(Sfx::Coin);
                if let Ok(mut sprite) = sprites.get_mut(*entity) {
                    if let Some(atlas) = &mut sprite.texture_atlas {
                        atlas.index = 5;
                    }
                    commands.entity(*entity).remove::<Animated>();
                }
            }
        }
    }

    transform.translation.x = position.x;
    transform.translation.y = position.y;
}

/// Choisit l'animation du heros selon ce qu'il fait.
pub fn animate_player(
    time: Res<Time>,
    game: Res<Game>,
    player: Single<(&Player, &Velocity, &mut Animated, &mut Sprite)>,
) {
    let (player, velocity, mut animation, mut sprite) = player.into_inner();
    let playing = game.status == Status::Playing;

    if playing && velocity.0.x.abs() > 1.0 {
        sprite.flip_x = velocity.0.x < 0.0;
    }

    // Clignote tant qu'il est invincible.
    let faded = player.invincible % 0.2 > 0.1;
    sprite.color = Color::WHITE.with_alpha(if faded { 0.3 } else { 1.0 });

    let (first, frames, fps) = if playing && !player.grounded {
        (6, 1, 1.0) // saut
    } else if playing && velocity.0.x.abs() > 10.0 {
        (2, 4, 12.0) // course
    } else if time.elapsed_secs() % 3.0 < 0.15 {
        (1, 1, 1.0) // clignement des yeux
    } else {
        (0, 1, 1.0) // repos
    };
    animation.first = first;
    animation.frames = frames;
    animation.fps = fps;
}
