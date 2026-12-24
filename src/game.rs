//! Regles : pieces, vies, victoire et redemarrage.

use bevy::prelude::*;

use crate::{
    art::Animated,
    enemy::{Dying, ENEMY_SIZE, Enemy, is_stomp},
    item::{GEM_VALUE, Item, STAR_TIME},
    level::{Level, spawn_level},
    physics::{TILE, Velocity, overlaps},
    player::{INVINCIBLE_TIME, PLAYER_SIZE, Player},
    sound::Sfx,
    times::LevelTime,
};

pub const MAX_LIVES: u32 = 3;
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
    /// Partie lancee depuis l'ecran des niveaux : elle ne doit pas faire
    /// reculer la sauvegarde.
    pub free: bool,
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
            lives: MAX_LIVES,
            free: false,
            status: Status::Playing,
        }
    }

    pub fn from_selection(level: usize) -> Self {
        Self {
            free: true,
            ..Self::at_level(level, 0)
        }
    }

    pub fn restart_level(&mut self) {
        *self = Self {
            free: self.free,
            ..Self::at_level(self.level, self.start_coins)
        };
    }

    pub fn next_level(&mut self) {
        *self = Self {
            free: self.free,
            ..Self::at_level(self.level + 1, self.coins)
        };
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
    time: Res<LevelTime>,
    mut level: ResMut<Level>,
    player: Single<(&mut Transform, &mut Velocity, &mut Player)>,
    mut items: Query<(Entity, &Transform, &Item, &mut Sprite), (Without<Player>, Without<Enemy>)>,
    mut enemies: Query<(Entity, &Transform, &mut Sprite), (With<Enemy>, Without<Player>)>,
    mut sfx: MessageWriter<Sfx>,
) {
    if game.status != Status::Playing {
        return;
    }
    let (mut transform, mut velocity, mut player) = player.into_inner();
    let position = transform.translation.truncate();

    for (entity, place, item, mut sprite) in &mut items {
        let place = place.translation.truncate();
        if !overlaps(position, PLAYER_SIZE, place, item.size()) {
            continue;
        }
        if *item == Item::Checkpoint {
            // Il reste en place : on ne le prend qu'une fois.
            if level.spawn != place {
                level.spawn = place;
                sprite
                    .texture_atlas
                    .iter_mut()
                    .for_each(|atlas| atlas.index += 1);
                commands.entity(entity).remove::<Item>();
                sfx.write(Sfx::Coin);
            }
            continue;
        }
        match item {
            Item::Coin => game.coins += 1,
            Item::Gem => game.coins += GEM_VALUE,
            Item::Heart if game.lives < MAX_LIVES => game.lives += 1,
            Item::Heart => game.coins += GEM_VALUE,
            Item::Star => player.star = STAR_TIME,
            Item::Wings => player.wings = true,
            Item::Bubble => player.bubble = true,
            Item::Checkpoint => {}
        }
        commands.entity(entity).despawn();
        sfx.write(Sfx::Coin);
    }

    // Rien ne protege d'une chute ni de la lave...
    let mut dead = position.y < -TILE;
    // ... alors qu'une bulle, par exemple, protege d'un coup.
    let mut hurt = false;

    for (entity, enemy, mut sprite) in &mut enemies {
        let enemy = enemy.translation.truncate();
        if !overlaps(position, PLAYER_SIZE, enemy, ENEMY_SIZE) {
            continue;
        }
        let stomp = is_stomp(position, velocity.0, enemy);
        if stomp || player.star > 0.0 {
            if let Some(atlas) = &mut sprite.texture_atlas {
                atlas.index = 2;
            }
            commands
                .entity(entity)
                .remove::<(Enemy, Velocity, Animated)>()
                .insert(Dying(Timer::from_seconds(0.4, TimerMode::Once)));
            if stomp {
                velocity.0.y = STOMP_BOUNCE;
            }
            sfx.write(Sfx::Stomp);
        } else {
            hurt = true;
        }
    }

    for hazard in &level.hazards {
        if let Some((center, size)) = hazard.area(time.seconds())
            && overlaps(position, PLAYER_SIZE, center, size)
        {
            if hazard.always() {
                dead = true;
            } else {
                hurt = true;
            }
        }
    }

    if hurt && !player.is_safe() {
        if player.bubble {
            player.bubble = false;
            player.invincible = INVINCIBLE_TIME;
            sfx.write(Sfx::Hurt);
        } else {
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
            // Les bonus sont perdus.
            *player = Player::default();
            player.invincible = INVINCIBLE_TIME;
        }
    } else if position.x >= level.flag.x {
        game.status = Status::Won;
    }
}
