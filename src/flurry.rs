//! Kitsu et le temps qu'il fait : face au vent de sable, il plisse les yeux a
//! chaque rafale ; dans la neige, s'il s'arrete, il tire parfois la langue et
//! attrape un flocon. Rien que du decor : ses images sont choisies dans hero.rs.

use bevy::prelude::*;

use crate::{
    art::{Art, Retouch},
    chatter::Bubble,
    cuddle::{Cuddle, is_free},
    gaze::Watch,
    hero::{Acting, pose},
    level::{Level, LevelEntity, Theme},
    particles::{image, picture},
    physics::{TILE, Velocity, step},
    player::Player,
    weather::Wind,
    winded::Winded,
    wolf::wall_ahead,
};

/// Le vent de sable le gene au-dela de cette force, de -1 a 1.
const STRONG: f32 = 0.25;

/// Il s'arrete depuis ce temps-la : il leve le museau, tire la langue, le flocon
/// s'y pose, et il le savoure jusqu'a la fin.
const PAUSE: f32 = 1.6;
/// Apres, il s'assoit : c'est trop tard.
const LATE: f32 = 4.2;
const TONGUE: f32 = 0.6;
const LANDS: f32 = 1.9;
const DONE: f32 = 3.1;
/// Avant le suivant ; et s'il est parti sans l'avoir eu.
const REST: f32 = 45.0;
const MISSED: f32 = 8.0;
/// Il lui faut autant de cases de ciel au-dessus de lui.
const SKY: f32 = 8.0;
/// Et autant de place devant lui.
const ROOM: f32 = 2.5 * TILE;

/// Du milieu de son corps au bout de sa langue : le renard, puis le loup.
const TIP: Vec2 = Vec2::new(13.0, 13.0);
const WOLF_TIP: Vec2 = Vec2::new(63.0, 50.0);

/// La chute du flocon, sans se presser, et le temps de disparaitre s'il le rate.
const FALL: Vec2 = Vec2::new(-8.0, -58.0);
const SWAY: f32 = 9.0;
const MELTS: f32 = 0.5;
/// Devant lui.
const DEPTH: f32 = 3.5;

/// Ce que le temps lui fait.
#[derive(Component, Default)]
pub struct Flurry {
    /// Du sable lui arrive dans les yeux.
    squints: bool,
    still: f32,
    /// Ou il en est avec son flocon.
    taste: Option<f32>,
    rest: f32,
}

impl Flurry {
    pub fn squints(&self) -> bool {
        self.squints
    }

    /// L'image a montrer, s'il s'occupe d'un flocon.
    pub fn image(&self) -> Option<usize> {
        let clock = self.taste?;
        let wag = (clock * 5.0) as usize % 2;
        Some(
            pose::TASTE
                + match clock {
                    ..TONGUE => 0,
                    ..LANDS => 1 + wag,
                    _ => 3 + wag,
                },
        )
    }

    /// `free` : rien d'autre ne l'occupe, sous la neige ; `talks` : il finit
    /// d'abord sa phrase. Vrai quand un flocon commence a tomber vers lui.
    fn advance(&mut self, free: bool, talks: bool, dt: f32) -> bool {
        self.rest = (self.rest - dt).max(0.0);
        if !free {
            // Il a bouge trop tot : il retentera sa chance.
            if let Some(clock) = self.taste.take() {
                self.rest = if clock < LANDS { MISSED } else { REST };
            }
            self.still = 0.0;
            return false;
        }
        self.still += dt;
        if let Some(clock) = &mut self.taste {
            *clock += dt;
            if *clock >= DONE {
                (self.taste, self.rest) = (None, REST);
            }
            return false;
        }
        let starts = !talks && self.rest == 0.0 && (PAUSE..LATE).contains(&self.still);
        if starts {
            self.taste = Some(0.0);
        }
        starts
    }
}

/// Le flocon qu'il a choisi : ou il doit se poser, et son age.
#[derive(Component)]
pub struct Flake {
    tongue: Vec2,
    age: f32,
}

impl Flake {
    /// Il se balance de moins en moins, et arrive pile sur sa langue.
    fn place(&self) -> Vec2 {
        let left = LANDS - self.age;
        let sway = SWAY * (left / LANDS).max(0.0) * (left * 3.5).sin();
        self.tongue - FALL * left + Vec2::X * sway
    }

    fn alpha(&self) -> f32 {
        let shows = (self.age / 0.4).min(1.0);
        shows * (1.0 - (self.age - LANDS) / MELTS).clamp(0.0, 1.0)
    }
}

/// Le ciel est-il ouvert au-dessus de lui ? Sous terre, il n'y a pas de neige.
fn under_the_sky(level: &Level, place: Vec2) -> bool {
    place.y > 0.0 && level.is_clear(place, place + Vec2::Y * SKY * TILE)
}

/// Avant animate_hero.
#[allow(clippy::type_complexity)]
pub fn feel_weather(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    wind: Res<Wind>,
    art: Res<Art>,
    bubbles: Query<(), With<Bubble>>,
    hero: Option<
        Single<(
            &Transform,
            &Velocity,
            &Player,
            &Sprite,
            &Acting,
            &Watch,
            &Cuddle,
            &Winded,
            &mut Flurry,
        )>,
    >,
) {
    let Some(hero) = hero else {
        return;
    };
    let (transform, velocity, player, sprite, acting, watch, cuddle, winded, mut flurry) =
        hero.into_inner();
    let place = transform.translation.truncate();
    // Le sable vient de la droite : il ne gene que celui qui lui fait face.
    flurry.squints =
        level.theme == Theme::Desert && !sprite.flip_x && place.y > 0.0 && wind.strength() > STRONG;
    let side = if sprite.flip_x { -1.0 } else { 1.0 };
    let free = level.theme == Theme::Ice
        && is_free(player, velocity.0.x, &level)
        && !(cuddle.is_on() || winded.is_on())
        // Quelque chose l'intrigue, ou l'inquiete.
        && !watch.is_busy()
        && !level.swims(place)
        && under_the_sky(&level, place)
        // Ni langue ni flocon dans un mur.
        && wall_ahead(&level, place, side, false) > ROOM;
    if flurry.advance(free, !bubbles.is_empty(), step(&time)) {
        let mut tip = if player.looks_wolf() { WOLF_TIP } else { TIP };
        tip.x *= side;
        tip.x += acting.shift;
        let flake = Flake {
            tongue: place + tip,
            age: 0.0,
        };
        let mut look = picture(&art, image::SNOW + 1);
        look.color = Color::WHITE.with_alpha(0.0);
        commands.spawn((
            LevelEntity,
            Transform::from_translation(flake.place().extend(DEPTH)),
            flake,
            look,
        ));
    }
}

pub fn drop_flake(
    mut commands: Commands,
    time: Res<Time>,
    hero: Option<Single<&Flurry>>,
    mut flakes: Query<(Entity, &mut Flake, &mut Transform, &mut Sprite)>,
) {
    let waits = hero.is_some_and(|flurry| flurry.taste.is_some());
    for (entity, mut flake, mut transform, mut sprite) in &mut flakes {
        flake.age += step(&time);
        // Pose sur sa langue, il fond ; sinon, il continue de tomber.
        if flake.age >= if waits { LANDS } else { LANDS + MELTS } {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation = flake.place().extend(DEPTH);
        sprite.fade(flake.alpha());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    const DT: f32 = 1.0 / 60.0;

    /// Immobile pendant ce temps : combien de flocons, et les images montrees.
    fn stand(flurry: &mut Flurry, seconds: f32) -> (usize, Vec<usize>) {
        let (mut flakes, mut images) = (0, Vec::new());
        for _ in 0..(seconds / DT) as usize {
            flakes += usize::from(flurry.advance(true, false, DT));
            images.extend(flurry.image());
        }
        images.dedup();
        (flakes, images)
    }

    #[test]
    fn he_tastes_one_flake_then_waits() {
        let mut flurry = Flurry::default();
        assert_eq!(stand(&mut flurry, PAUSE - 0.1), (0, vec![]));
        let (flakes, images) = stand(&mut flurry, 200.0);
        assert_eq!(flakes, 1, "pas pendant sa sieste");
        assert_eq!(images[0], pose::TASTE);
        assert!(
            images
                .iter()
                .all(|i| (pose::TASTE..pose::TASTE + 5).contains(i))
        );
        assert!(*images.last().unwrap() >= pose::TASTE + 3);
        // Il repart, et s'arrete encore.
        flurry.advance(false, false, DT);
        assert_eq!(stand(&mut flurry, 5.0).0, 1);
        flurry.advance(false, false, DT);
        assert_eq!(stand(&mut flurry, 5.0).0, 0);
    }

    #[test]
    fn he_finishes_his_sentence_first() {
        let mut flurry = Flurry::default();
        for _ in 0..180 {
            assert!(!flurry.advance(true, true, DT));
        }
        assert_eq!(stand(&mut flurry, 1.0).0, 1);
    }

    #[test]
    fn moving_away_misses_the_flake() {
        let mut flurry = Flurry::default();
        assert_eq!(stand(&mut flurry, PAUSE + 1.0).0, 1);
        flurry.advance(false, false, DT);
        assert!(flurry.image().is_none());
        assert_eq!(flurry.rest, MISSED);
    }

    #[test]
    fn the_flake_lands_on_his_tongue() {
        let mut flake = Flake {
            tongue: Vec2::new(300.0, 90.0),
            age: 0.0,
        };
        assert_eq!(flake.alpha(), 0.0);
        assert!(flake.place().y > 180.0);
        let mut before = flake.place();
        while flake.age < LANDS {
            flake.age += DT;
            let now = flake.place();
            assert!(now.y < before.y && now.distance(before) < 2.0);
            before = now;
        }
        assert!(before.distance(flake.tongue) < 1.5, "{before}");
        // Rate, il finit par disparaitre.
        flake.age = LANDS + MELTS;
        assert_eq!(flake.alpha(), 0.0);
    }

    /// Il y a de la place pour un flocon des le depart du monde de glace, et
    /// jamais sous terre.
    #[test]
    fn snow_needs_an_open_sky() {
        let levels = Levels::load();
        let level = Level::new(levels.get(5).unwrap());
        assert_eq!(level.theme, Theme::Ice);
        assert!(under_the_sky(&level, level.spawn));
        assert!(!under_the_sky(&level, Vec2::new(level.spawn.x, -40.0)));
    }
}
