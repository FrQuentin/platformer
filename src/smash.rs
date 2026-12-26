//! L'attaque vers le bas : briques qui volent en eclats et poussiere.

use bevy::prelude::*;

use crate::{
    bits::{Bit, Film, Toss, bounce, throw},
    graphics::Amount,
    level::{Level, LevelEntity},
    physics::{GRAVITY, TILE, step},
    settings::Settings,
};

/// Une brique vient de casser, ou un bloc "?" de s'ouvrir, dans cette case.
#[derive(Message)]
pub struct Knocked(pub IVec2);

/// Un petit carre qui vole puis s'efface.
#[derive(Component, Clone)]
pub struct Debris {
    pub velocity: Vec2,
    pub gravity: f32,
    /// Vitesse de rotation.
    pub spin: f32,
    pub life: f32,
    pub age: f32,
}

pub fn spawn(commands: &mut Commands, place: Vec2, sprite: Sprite, debris: Debris) {
    commands.spawn((
        LevelEntity,
        debris,
        sprite,
        Transform::from_translation(place.extend(3.5)),
    ));
}

/// Les eclats d'une brique : quatre morceaux de son image, et des miettes.
pub fn shatter(commands: &mut Commands, center: Vec2, brick: &Sprite) {
    for (x, y) in [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        // `side` : en pixels de l'image, affichee deux fois plus grande.
        for (shift, side, speed) in [(0.25, 8.0, 140.0), (0.4, 3.0, 230.0)] {
            let middle = Vec2::splat(8.0) + Vec2::new(x, -y) * 16.0 * shift;
            let piece = Sprite {
                rect: Some(Rect::from_center_size(middle, Vec2::splat(side))),
                custom_size: Some(Vec2::splat(2.0 * side)),
                ..brick.clone()
            };
            let debris = Debris {
                velocity: Vec2::new(x * speed, 260.0 + y * 90.0),
                gravity: GRAVITY,
                spin: 8.0,
                life: 0.8,
                age: 0.0,
            };
            spawn(
                commands,
                center + Vec2::new(x, y) * TILE * shift,
                piece,
                debris,
            );
        }
    }
}

/// Un bloc frappe : il saute, puis retombe a sa place.
#[derive(Component)]
pub struct Bump {
    home: f32,
    age: f32,
}

const BUMP_TIME: f32 = 0.2;

impl Bump {
    pub fn new(home: f32) -> Self {
        Self { home, age: 0.0 }
    }
}

pub fn bump_blocks(
    mut commands: Commands,
    time: Res<Time>,
    mut blocks: Query<(Entity, &mut Bump, &mut Transform)>,
) {
    for (entity, mut bump, mut transform) in &mut blocks {
        bump.age += time.delta_secs();
        let part = (bump.age / BUMP_TIME).min(1.0);
        transform.translation.y = bump.home + 9.0 * (part * std::f32::consts::PI).sin();
        if part == 1.0 {
            transform.translation.y = bump.home;
            commands.entity(entity).remove::<Bump>();
        }
    }
}

/// La poussiere soulevee de chaque cote a l'atterrissage.
pub fn raise_dust(commands: &mut Commands, feet: Vec2) {
    for side in [-1.0, 1.0] {
        for i in 0..4 {
            let i = i as f32;
            let toss = Toss {
                velocity: Vec2::new(side * (70.0 + 55.0 * i), 70.0 - 14.0 * i),
                gravity: 60.0,
                life: 0.4 - 0.03 * i,
            };
            let place = feet + Vec2::new(side * (8.0 + 3.0 * i), 6.0);
            throw(commands, place, Bit::Dust, Color::WHITE, toss);
        }
    }
}

/// Un debris en plus, demande dans les reglages.
#[derive(Component)]
pub struct Extra;

/// Enleve un nouveau debris sur deux, ou les double.
#[allow(clippy::type_complexity)]
pub fn adjust_debris(
    mut commands: Commands,
    settings: Res<Settings>,
    new: Query<
        (Entity, &Debris, &Sprite, &Transform, Option<&Film>),
        (Added<Debris>, Without<Extra>),
    >,
) {
    let new = new
        .iter()
        .filter(|new| !new.4.is_some_and(|film| film.alone()));
    for (index, (entity, debris, sprite, transform, film)) in new.enumerate() {
        match settings.particles {
            Amount::Few if index % 2 == 1 => commands.entity(entity).despawn(),
            Amount::Many => {
                let mut debris = debris.clone();
                // Un peu a cote du premier, sinon on ne le verrait pas.
                debris.velocity = Vec2::from_angle(0.35).rotate(debris.velocity) * 0.75;
                let mut extra =
                    commands.spawn((LevelEntity, Extra, debris, sprite.clone(), *transform));
                if let Some(&film) = film {
                    extra.insert(film);
                }
            }
            _ => {}
        }
    }
}

pub fn move_debris(
    mut commands: Commands,
    time: Res<Time>,
    level: Option<Res<Level>>,
    mut debris: Query<(
        Entity,
        &mut Debris,
        &mut Transform,
        &mut Sprite,
        Option<&Film>,
    )>,
) {
    let dt = step(&time);
    for (entity, mut debris, mut transform, mut sprite, film) in &mut debris {
        debris.age += dt;
        if debris.age >= debris.life {
            commands.entity(entity).despawn();
            continue;
        }
        debris.velocity.y -= debris.gravity * dt;
        if let Some(level) = &level
            && film.is_some_and(|film| film.bounces())
            && let place = transform.translation.truncate()
            && let Some(velocity) = bounce(level, place, debris.velocity, dt)
        {
            debris.velocity = velocity;
        }
        transform.translation += (debris.velocity * dt).extend(0.0);
        transform.rotate_z(-debris.velocity.x.signum() * debris.spin * dt);
        let left = 1.0 - debris.age / debris.life;
        let Some(film) = film else {
            sprite.color.set_alpha((left * 2.0).min(1.0));
            continue;
        };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = film.image(debris.age, debris.life);
        }
        // Les autres rapetissent d'eux-memes.
        if film.tumbles() {
            sprite.color.set_alpha((left * 4.0).min(1.0));
        }
    }
}
