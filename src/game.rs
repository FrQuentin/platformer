//! Regles : pieces, vies, victoire et redemarrage.

use bevy::prelude::*;

use crate::{
    art::Animated,
    enemy::{Dying, ENEMY_SIZE, Enemy},
    hazard::Hazard,
    level::{Coin, Flag, Level, spawn_level},
    physics::{TILE, Velocity, overlaps},
    player::{INVINCIBLE_TIME, PLAYER_SIZE, Player},
    sound::Sfx,
};

pub const STOMP_BOUNCE: f32 = 420.0;

#[derive(PartialEq, Clone, Copy, Default)]
pub enum Status {
    #[default]
    Playing,
    Won,
    Lost,
}

#[derive(Resource)]
pub struct Game {
    /// Numero du niveau en cours (1 = 1.json).
    pub level: usize,
    pub coins: u32,
    /// Pieces en arrivant dans ce niveau, rendues si on le recommence.
    start_coins: u32,
    pub lives: u32,
    pub status: Status,
}

impl Default for Game {
    fn default() -> Self {
        Self::at_level(1, 0)
    }
}

impl Game {
    /// Debut d'un niveau : on a toujours toutes ses vies.
    pub fn at_level(level: usize, coins: u32) -> Self {
        Self {
            level,
            coins,
            start_coins: coins,
            lives: 3,
            status: Status::Playing,
        }
    }

    pub fn restart_level(&mut self) {
        *self = Self::at_level(self.level, self.start_coins);
    }
}

pub fn restart(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>, mut game: ResMut<Game>) {
    if !keys.just_pressed(KeyCode::KeyR) {
        return;
    }
    game.restart_level();
    commands.run_system_cached(spawn_level);
}

#[allow(clippy::too_many_arguments)]
pub fn interactions(
    mut commands: Commands,
    mut game: ResMut<Game>,
    level: Res<Level>,
    player: Single<(&mut Transform, &mut Velocity, &mut Player)>,
    coins: Query<(Entity, &Transform), (With<Coin>, Without<Player>)>,
    mut enemies: Query<(Entity, &Transform, &mut Sprite), (With<Enemy>, Without<Player>)>,
    hazards: Query<(&Transform, &Hazard), Without<Player>>,
    flag: Single<&Transform, (With<Flag>, Without<Player>)>,
    mut sfx: MessageWriter<Sfx>,
) {
    if game.status != Status::Playing {
        return;
    }
    let (mut transform, mut velocity, mut player) = player.into_inner();
    let position = transform.translation.truncate();

    for (entity, coin) in &coins {
        if overlaps(
            position,
            PLAYER_SIZE,
            coin.translation.truncate(),
            Vec2::splat(16.0),
        ) {
            commands.entity(entity).despawn();
            game.coins += 1;
            sfx.write(Sfx::Coin);
        }
    }

    let mut dead = position.y < -TILE; // tombe dans un trou

    for (entity, enemy, mut sprite) in &mut enemies {
        let enemy_position = enemy.translation.truncate();
        if !overlaps(position, PLAYER_SIZE, enemy_position, ENEMY_SIZE) {
            continue;
        }
        if velocity.0.y < 0.0 && position.y > enemy_position.y + 8.0 {
            if let Some(atlas) = &mut sprite.texture_atlas {
                atlas.index = 2;
            }
            commands
                .entity(entity)
                .remove::<(Enemy, Velocity, Animated)>()
                .insert(Dying(Timer::from_seconds(0.4, TimerMode::Once)));
            velocity.0.y = STOMP_BOUNCE;
            sfx.write(Sfx::Stomp);
        } else if player.invincible <= 0.0 {
            dead = true;
        }
    }

    for (danger, hazard) in &hazards {
        let center = danger.translation.truncate() + hazard.offset;
        if (hazard.always || player.invincible <= 0.0)
            && overlaps(position, PLAYER_SIZE, center, hazard.size)
        {
            dead = true;
        }
    }

    if dead {
        game.lives -= 1;
        if game.lives == 0 {
            game.status = Status::Lost;
        } else {
            sfx.write(Sfx::Hurt);
            transform.translation = level.spawn.extend(3.0);
            velocity.0 = Vec2::ZERO;
            player.invincible = INVINCIBLE_TIME;
        }
    } else if position.x >= flag.translation.x {
        game.status = Status::Won;
    }
}
