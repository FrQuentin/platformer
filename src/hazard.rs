//! Les dangers du decor : lave, piques et boules de feu.

use bevy::prelude::*;

use crate::{
    art::{Animated, Art},
    level::LevelEntity,
    physics::{TILE, step},
};

/// Tue le heros au contact.
#[derive(Component)]
pub struct Hazard {
    /// Zone dangereuse, plus petite que l'image pour rester juste.
    pub size: Vec2,
    pub offset: Vec2,
    /// Tue aussi pendant l'invincibilite (la lave).
    pub always: bool,
}

impl Hazard {
    pub const LAVA: Self = Self {
        size: Vec2::new(TILE, 20.0),
        offset: Vec2::new(0.0, -6.0),
        always: true,
    };
    pub const FLOOR_SPIKES: Self = Self {
        size: Vec2::new(22.0, 16.0),
        offset: Vec2::new(0.0, -8.0),
        always: false,
    };
    pub const CEILING_SPIKES: Self = Self {
        size: Vec2::new(22.0, 16.0),
        offset: Vec2::new(0.0, 8.0),
        always: false,
    };
    const FIREBALL: Self = Self {
        size: Vec2::splat(18.0),
        offset: Vec2::ZERO,
        always: false,
    };
}

/// Hauteur du saut d'une boule de feu.
const FIREBALL_JUMP: f32 = TILE * 5.0;
/// Duree du saut, puis du repos dans la lave.
const FIREBALL_AIR: f32 = 1.3;
const FIREBALL_REST: f32 = 1.2;

#[derive(Component)]
pub struct Fireball {
    /// Hauteur de depart, sous la surface de la lave.
    base: f32,
    clock: f32,
}

pub fn spawn_fireball(commands: &mut Commands, art: &Art, lava: Vec2) {
    let base = lava.y - TILE / 2.0;
    commands.spawn((
        LevelEntity,
        Hazard::FIREBALL,
        Fireball {
            base,
            // Decalage selon la position : elles ne sautent pas toutes ensemble.
            clock: lava.x / TILE * 0.37,
        },
        art.fireball.sprite(0),
        Animated {
            first: 0,
            frames: 2,
            fps: 8.0,
        },
        // Derriere la lave, pour en sortir.
        Transform::from_xyz(lava.x, base, -1.0),
    ));
}

pub fn fireball_movement(
    time: Res<Time>,
    mut fireballs: Query<(&mut Fireball, &mut Transform, &mut Sprite)>,
) {
    for (mut fireball, mut transform, mut sprite) in &mut fireballs {
        fireball.clock = (fireball.clock + step(&time)) % (FIREBALL_AIR + FIREBALL_REST);
        // Une parabole de 0 a 1 puis 0 ; au repos, elle reste a 0.
        let t = (fireball.clock / FIREBALL_AIR).min(1.0);
        transform.translation.y = fireball.base + FIREBALL_JUMP * 4.0 * t * (1.0 - t);
        // La queue de flamme est toujours a l'arriere.
        sprite.flip_y = t > 0.5;
    }
}
