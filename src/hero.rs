//! Les animations du renard, et sa mise en scene quand il est touche.

use std::f32::consts::TAU;

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Animated, Art},
    finish::Stage,
    game::{Game, Status},
    level::{Level, LevelEntity},
    physics::{GRAVITY, TILE, Velocity, step},
    player::{INVINCIBLE_TIME, POUND_SPIN, Player, START_DASHES},
    times::LevelTime,
};

/// Les images de hero.png, dans l'ordre de generate_hero.py.
pub mod pose {
    pub const COUNT: usize = 22;
    pub const IDLE: usize = 0;
    pub const BLINK: usize = 1;
    pub const RUN: usize = 2; // quatre images
    pub const JUMP: usize = 6;
    pub const FALL: usize = 7;
    pub const LAND: usize = 8;
    pub const SKID: usize = 9;
    pub const SWIM: usize = 10; // quatre images
    pub const BURN: usize = 14; // deux images, comme les suivantes sauf HURT
    pub const HURT: usize = 16;
    pub const WIN: usize = 17;
    pub const SLEEP: usize = 19;
    pub const WALL: usize = 21; // une image
}

/// Les images de effects.png : (premiere, nombre, images par seconde).
mod effect {
    pub const COUNT: usize = 9;
    pub const FIRE: (usize, usize, f32) = (0, 3, 12.0);
    pub const STARS: (usize, usize, f32) = (3, 2, 8.0);
    pub const BUBBLES: (usize, usize, f32) = (5, 2, 2.0);
    pub const SNORE: (usize, usize, f32) = (7, 2, 1.2);
}

/// Il s'endort si on ne touche a rien pendant ce temps.
const SLEEP_AFTER: f32 = 8.0;
const LAND_TIME: f32 = 0.09;
/// En dessous de cette vitesse de chute, il atterrit sans plier les pattes.
const HARD_LANDING: f32 = 300.0;

/// Le renard touche saute en l'air, puis reapparait au bout de ce temps.
const DEATH_TIME: f32 = 0.9;
const DEATH_JUMP: f32 = 430.0;

#[derive(Clone, Copy)]
pub struct Death {
    pub burning: bool,
    elapsed: f32,
}

impl Death {
    pub fn new(burning: bool) -> Self {
        Self {
            burning,
            elapsed: 0.0,
        }
    }
}

/// Ce dont les animations doivent se souvenir d'une image a l'autre.
#[derive(Component, Default)]
pub struct Acting {
    /// Depuis quand il ne fait rien.
    idle: f32,
    /// Temps restant de l'atterrissage.
    landing: f32,
    grounded: bool,
    velocity: Vec2,
}

/// Les flammes, bulles, etoiles et "zzz", enfants du heros.
#[derive(Component)]
pub struct Effect;

const EFFECT_SIZE: UVec2 = UVec2::new(16, 24);

pub fn effect_layout() -> TextureAtlasLayout {
    TextureAtlasLayout::from_grid(
        EFFECT_SIZE,
        effect::COUNT as u32,
        1,
        Some(UVec2::splat(2)),
        Some(UVec2::splat(1)),
    )
}

pub fn spawn_effect(hero: &mut ChildSpawnerCommands, art: &Art) {
    hero.spawn((
        Effect,
        Sprite {
            custom_size: Some(EFFECT_SIZE.as_vec2() * 2.0),
            ..art.effects.sprite(0)
        },
        // Cale comme les vetements (voir shop.rs), mais devant eux.
        Transform::from_xyz(0.0, 1.0 + (48.0 - TILE) / 2.0, 0.6),
        Visibility::Hidden,
    ));
}

/// Pendant la mise en scene, plus rien ne l'arrete ni ne le blesse.
pub fn play_death(
    time: Res<Time>,
    level_time: Res<LevelTime>,
    mut level: ResMut<Level>,
    mut game: ResMut<Game>,
    hero: Single<(&mut Transform, &mut Velocity, &mut Player)>,
) {
    let (mut transform, mut velocity, mut player) = hero.into_inner();
    let Some(death) = &mut player.death else {
        return;
    };
    let dt = step(&time);
    if death.elapsed == 0.0 {
        velocity.0 = Vec2::new(0.0, DEATH_JUMP);
    }
    death.elapsed += dt;
    velocity.0.y -= GRAVITY * 0.75 * dt;
    transform.translation.y += velocity.0.y * dt;
    if death.elapsed < DEATH_TIME {
        return;
    }
    if game.lives == 0 {
        game.status = Status::Lost;
    } else {
        let now = level_time.seconds();
        respawn(&mut level, now, &mut transform, &mut velocity, &mut player);
    }
}

pub fn respawn(
    level: &mut Level,
    time: f32,
    transform: &mut Transform,
    velocity: &mut Velocity,
    player: &mut Player,
) {
    transform.translation = level.spawn.extend(3.0);
    let spawn = level.spawn;
    if let Some(scroll) = &mut level.scroll {
        scroll.restart(spawn, time);
    }
    velocity.0 = Vec2::ZERO;
    // Les bonus sont perdus, sauf les charges de dash : les flammes prises
    // ne reviennent pas.
    let dashes = player.dashes.max(START_DASHES);
    *player = Player::default();
    player.dashes = dashes;
    player.invincible = INVINCIBLE_TIME;
}

/// Choisit l'image, l'inclinaison, la couleur et l'effet du renard.
#[allow(clippy::type_complexity)]
pub fn animate_hero(
    time: Res<Time>,
    level: Res<Level>,
    hero: Single<
        (
            &Player,
            &Velocity,
            &mut Acting,
            &mut Animated,
            &mut Sprite,
            &mut Transform,
        ),
        Without<Effect>,
    >,
    effect: Single<(&mut Sprite, &mut Visibility), With<Effect>>,
) {
    let (player, velocity, mut acting, mut animation, mut sprite, mut transform) =
        hero.into_inner();
    let velocity = velocity.0;
    let dt = step(&time);

    if player.grounded && !acting.grounded && acting.velocity.y < -HARD_LANDING {
        acting.landing = LAND_TIME;
    }
    acting.landing -= dt;
    let still = player.grounded && velocity.x.abs() < 10.0;
    acting.idle = if still { acting.idle + dt } else { 0.0 };
    // Il ralentit : on freine, ou on repart dans l'autre sens.
    let braking = velocity.x.abs() > 60.0 && velocity.x.abs() < acting.velocity.x.abs() - 0.01;
    acting.grounded = player.grounded;
    acting.velocity = velocity;

    let mut shown = None;
    let (first, frames, fps) = if let Some(death) = player.death {
        if death.burning {
            shown = Some(effect::FIRE);
            (pose::BURN, 2, 12.0)
        } else {
            shown = Some(effect::STARS);
            (pose::HURT, 1, 1.0)
        }
    } else if let Some(stage) = player.finale.map(|finale| finale.stage) {
        match stage {
            Stage::Leap | Stage::Hop => (pose::JUMP, 1, 1.0),
            Stage::Slide => (pose::WALL, 1, 1.0),
            Stage::Cheer | Stage::Done => (pose::WIN, 2, 6.0),
        }
    } else if player.is_dashing() {
        (pose::JUMP, 1, 1.0)
    } else if player.pound.is_some() {
        (pose::LAND, 1, 1.0) // roule en boule
    } else if player.sliding {
        (pose::WALL, 1, 1.0)
    } else if !player.grounded && level.swims(transform.translation.truncate()) {
        shown = Some(effect::BUBBLES);
        // Il brasse plus vite en remontant.
        (pose::SWIM, 4, if velocity.y > 0.0 { 12.0 } else { 6.0 })
    } else if !player.grounded {
        let falling = velocity.y < -40.0;
        (if falling { pose::FALL } else { pose::JUMP }, 1, 1.0)
    } else if acting.landing > 0.0 {
        (pose::LAND, 1, 1.0)
    } else if braking {
        (pose::SKID, 1, 1.0)
    } else if !still {
        (pose::RUN, 4, 12.0)
    } else if acting.idle > SLEEP_AFTER {
        shown = Some(effect::SNORE);
        (pose::SLEEP, 2, 1.2)
    } else if time.elapsed_secs() % 3.0 < 0.15 {
        (pose::BLINK, 1, 1.0)
    } else {
        (pose::IDLE, 1, 1.0)
    };
    (animation.first, animation.frames, animation.fps) = (first, frames, fps);

    if player.finale.is_some() {
        sprite.flip_x = false; // le mat est a sa droite
    } else if player.sliding {
        sprite.flip_x = player.facing_left;
    } else if velocity.x.abs() > 1.0 {
        sprite.flip_x = velocity.x < 0.0;
    }
    let side = if sprite.flip_x { -1.0 } else { 1.0 };
    // Les vetements et les effets, ses enfants, penchent avec lui.
    let tilt = match player.death {
        Some(death) if !death.burning => side * death.elapsed * 3.0,
        None if first == pose::SWIM && velocity.x.abs() > 30.0 => {
            -side * (0.45 - velocity.y / 900.0)
        }
        None if player.is_dashing() => -side * 0.3,
        // Un tour complet avant de foncer vers le bas.
        None if player.pound.is_some_and(|t| t < POUND_SPIN) => {
            -side * TAU * player.pound.unwrap_or(0.0) / POUND_SPIN
        }
        _ => 0.0,
    };
    transform.rotation = Quat::from_rotation_z(tilt);
    sprite.color = tint(player, time.elapsed_secs());

    let (mut image, mut visibility) = effect.into_inner();
    let Some((first, frames, fps)) = shown else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    image.flip_x = sprite.flip_x;
    if let Some(atlas) = &mut image.texture_atlas {
        atlas.index = first + (time.elapsed_secs() * fps) as usize % frames;
    }
}

/// La trainee de feu bleu du dash : des copies du renard qui s'effacent.
#[derive(Component)]
pub struct Trail {
    age: f32,
}

const TRAIL_TIME: f32 = 0.3;
const TRAIL_EVERY: f32 = 0.025;

pub fn dash_trail(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    mut wait: Local<f32>,
    hero: Single<(&Player, &Sprite, &Anchor, &Transform), Without<Trail>>,
    mut trails: Query<(Entity, &mut Trail, &mut Sprite)>,
) {
    let dt = step(&time);
    for (entity, mut trail, mut sprite) in &mut trails {
        trail.age += dt;
        let left = 1.0 - trail.age / TRAIL_TIME;
        if left <= 0.0 {
            commands.entity(entity).despawn();
        } else {
            // Du bleu clair au bleu nuit, comme les flammes de la jauge.
            // L'orange ne contient presque pas de bleu : il faut le pousser fort.
            sprite.color = Color::linear_rgba(0.06, 2.4 * left, 40.0, left.sqrt());
        }
    }

    let (player, sprite, anchor, transform) = hero.into_inner();
    *wait -= dt;
    if player.is_dashing() && game.status == Status::Playing && *wait <= 0.0 {
        *wait = TRAIL_EVERY;
        let mut place = *transform;
        place.translation.z -= 0.1;
        let sprite = Sprite {
            color: Color::NONE, // colore des l'image suivante
            ..sprite.clone()
        };
        commands.spawn((LevelEntity, Trail { age: 0.0 }, sprite, *anchor, place));
    }
}

fn tint(player: &Player, time: f32) -> Color {
    if let Some(death) = player.death {
        // Il noircit peu a peu dans les flammes.
        let light = if death.burning {
            (1.0 - death.elapsed * 1.3).max(0.25)
        } else {
            1.0
        };
        return Color::srgb(light, light, light);
    }
    // L'etoile le fait changer de couleur, puis clignoter vers la fin.
    let shining = player.star > 1.5 || player.star % 0.2 > 0.1;
    let color = if shining {
        Color::hsl(time * 500.0 % 360.0, 1.0, 0.7)
    } else {
        Color::WHITE
    };
    // Clignote tant qu'il est invincible.
    let faded = player.invincible % 0.2 > 0.1;
    color.with_alpha(if faded { 0.3 } else { 1.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une image par pose, pour le renard comme pour ses vetements.
    #[test]
    fn sheets_match_the_poses() {
        let width = |file: &str| {
            let bytes = std::fs::read(format!("assets/{file}")).unwrap();
            // La largeur d'un PNG est ecrite aux octets 16 a 19.
            u32::from_be_bytes(bytes[16..20].try_into().unwrap()) as usize
        };
        assert_eq!(width("hero.png"), pose::COUNT * 16);
        assert_eq!(width("outfits.png"), pose::COUNT * 34);
        assert_eq!(width("effects.png"), effect::COUNT * 18);
    }
}
