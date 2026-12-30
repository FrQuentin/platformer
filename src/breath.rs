//! La buee que soufflent Kitsu, son compagnon et les ennemis dans le monde de
//! glace : de petits nuages au bout de leur museau, plus vite quand ils sont
//! essouffles. Rien que du decor. Leurs images sont dans bits.png
//! (generate_bits.py).

use bevy::prelude::*;

use crate::{
    bits::{Bit, Toss, throw},
    enemy::{Enemy, Kind},
    level::{Level, Theme},
    menu::AppState,
    note::Dip,
    pet::Pet,
    physics::{TILE, step},
    player::{Player, RUN_SPEED},
    prints::Walk,
    second::Second,
};

/// Plus loin de Kitsu, on ne voit pas les ennemis respirer.
const SIGHT: f32 = 20.0 * TILE;
/// Le temps entre deux souffles : au repos, puis essouffle ; et s'il dort.
const CALM: f32 = 2.6;
const PANTING: f32 = 0.7;
const ASLEEP: f32 = 3.6;
/// Il s'essouffle en courant, et recupere bien moins vite.
const TIRES: f32 = 0.7;
const RECOVERS: f32 = 0.15;
/// Immobile depuis ce temps-la, il dort (voir hero.rs).
const DOZES: f32 = 8.0;

/// Du milieu de son corps au bout de son museau : le renard, puis le loup.
const MOUTH: Vec2 = Vec2::new(20.0, 4.0);
const WOLF_MOUTH: Vec2 = Vec2::new(66.0, 28.0);

/// La respiration de quelqu'un.
#[derive(Component, Clone, Default)]
pub struct Lungs {
    /// Le temps depuis son dernier souffle.
    since: f32,
    /// De 0, bien repose, a 1, essouffle.
    effort: f32,
    still: f32,
}

impl Lungs {
    /// Chacun son tour : le premier souffle depend de sa place.
    fn start(&mut self, x: f32) {
        self.since = (x * 0.37).rem_euclid(CALM);
    }

    /// Vrai quand il souffle.
    fn breathe(&mut self, speed: f32, dt: f32) -> bool {
        let run = (speed.abs() / RUN_SPEED).min(1.0);
        let pace = if run > self.effort { TIRES } else { RECOVERS };
        self.effort += (run - self.effort).clamp(-pace * dt, pace * dt);
        self.still = if run < 0.05 { self.still + dt } else { 0.0 };
        self.since += dt;
        let wait = if self.still > DOZES {
            ASLEEP
        } else {
            CALM + (PANTING - CALM) * self.effort
        };
        let blows = self.since >= wait;
        if blows {
            self.since = 0.0;
        }
        blows
    }
}

/// Fait-il assez froid ici, et peut-il souffler ?
fn is_misty(player: &Player, level: &Level, position: Vec2) -> bool {
    level.theme == Theme::Ice
        && !level.swims(position)
        && player.death.is_none()
        && player.trip.is_none()
        && player.morph.is_none()
        // En boule, ou la gueule pleine.
        && player.pound.is_none()
        && player.bite.is_none()
        && !player.is_dashing()
}

pub struct BreathPlugin;

impl Plugin for BreathPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, blow_mist.run_if(in_state(AppState::Playing)));
    }
}

#[allow(clippy::type_complexity)]
fn blow_mist(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    mut heroes: Query<(
        &Transform,
        &Player,
        &Sprite,
        &Walk,
        &mut Lungs,
        &Dip,
        Has<Second>,
    )>,
    mut pets: Query<(&Pet, &Transform, &Sprite, &Walk, &mut Lungs), Without<Player>>,
    mut enemies: Query<(&Enemy, &Walk, &mut Lungs), (Without<Player>, Without<Pet>)>,
) {
    let dt = step(&time);
    if level.theme != Theme::Ice || dt == 0.0 {
        return;
    }
    let mut breathe =
        |mouth: Option<Vec2>, left: bool, bit: Bit, walk: &Walk, lungs: &mut Lungs| {
            let speed = walk.moved() / dt;
            // Meme quand on ne la voit pas, il respire.
            if lungs.breathe(speed.x, dt)
                && let Some(mouth) = mouth
            {
                throw(&mut commands, mouth, bit, Color::WHITE, drift(speed, left));
            }
        };
    let ahead = |mouth: Vec2, left: bool| mouth * Vec2::new(if left { -1.0 } else { 1.0 }, 1.0);
    // Ce que voit l'hote.
    let mut main = None;
    for (transform, player, sprite, walk, mut lungs, dip, second) in &mut heroes {
        let hero = transform.translation.truncate();
        let mouth = if player.looks_wolf() {
            WOLF_MOUTH
        } else {
            MOUTH
        };
        // Plus haut sur le tanuki.
        let place = hero + ahead(mouth, sprite.flip_x) + Vec2::Y * dip.seat;
        let place = is_misty(player, &level, hero).then_some(place);
        breathe(place, sprite.flip_x, Bit::Breath, walk, &mut lungs);
        if !second {
            main = Some((hero, player.trip.is_some()));
        }
    }
    let Some((hero, piped)) = main else {
        return;
    };
    for (pet, transform, sprite, walk, mut lungs) in &mut pets {
        if lungs.is_added() {
            lungs.start(hero.x);
        }
        let place = transform.translation.truncate();
        // Il suit Kitsu dans les tuyaux.
        let hidden = piped || level.swims(place);
        let mouth = pet.mouth().filter(|_| !hidden);
        let mouth = mouth.map(|mouth| place + ahead(mouth, sprite.flip_x));
        breathe(mouth, sprite.flip_x, Bit::Wisp, walk, &mut lungs);
    }
    for (enemy, walk, mut lungs) in &mut enemies {
        if lungs.is_added() {
            lungs.start(enemy.position.x);
        }
        let hidden = (enemy.position.x - hero.x).abs() > SIGHT || level.swims(enemy.position);
        let left = enemy.faces_left();
        let feet = enemy.position - Vec2::Y * enemy.size().y / 2.0;
        let mouth = enemy.mouth().filter(|_| !hidden);
        let mouth = mouth.map(|mouth| feet + ahead(mouth, left));
        let big = enemy.kind == Kind::Stag;
        let bit = if big { Bit::Breath } else { Bit::Wisp };
        breathe(mouth, left, bit, walk, &mut lungs);
    }
}

/// Son elan emporte un peu la buee, puis il la depasse. Dans une montee, elle
/// suit la pente au lieu d'entrer dedans ; pas dans un saut.
fn drift(speed: Vec2, left: bool) -> Toss {
    let side = if left { -1.0 } else { 1.0 };
    let climbs = speed.y > 0.0 && speed.y <= speed.x.abs() * 1.1;
    let climb = if climbs { speed.y } else { 0.0 };
    Toss {
        velocity: Vec2::new(side * 20.0 + speed.x * 0.35, 13.0 + climb * 0.35),
        gravity: -8.0,
        life: 1.2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    /// Le nombre de souffles pendant ces secondes, a cette vitesse.
    fn count(lungs: &mut Lungs, speed: f32, seconds: f32) -> usize {
        let dt = 1.0 / 60.0;
        (0..(seconds / dt) as usize)
            .filter(|_| lungs.breathe(speed, dt))
            .count()
    }

    #[test]
    fn running_makes_him_pant() {
        let mut lungs = Lungs::default();
        let calm = count(&mut lungs, 0.0, 6.0);
        let running = count(&mut lungs, RUN_SPEED, 6.0);
        assert!(calm == 2 && running >= 6, "{calm} {running}");
        // Il reste essouffle un moment, puis se calme, puis dort.
        let after = count(&mut lungs, 0.0, 3.0);
        assert!(after >= 2, "{after}");
        count(&mut lungs, 0.0, 6.0);
        assert!(count(&mut lungs, 0.0, 10.8) <= 3);
    }

    #[test]
    fn only_the_cold_shows_it() {
        let levels = Levels::load();
        let mut player = Player::default();
        for (number, cold) in [(1, false), (4, false), (5, true), (11, false)] {
            let level = Level::new(levels.get(number).unwrap());
            assert_eq!(is_misty(&player, &level, level.spawn), cold, "{number}");
        }
        let level = Level::new(levels.get(5).unwrap());
        player.pound = Some(0.1);
        assert!(!is_misty(&player, &level, level.spawn));
    }

    #[test]
    fn stone_and_plants_do_not_breathe() {
        let breathes = |kind| Enemy::new(kind, Vec2::ZERO).mouth().is_some();
        for kind in [Kind::Walker, Kind::Charger, Kind::Flyer, Kind::Stag] {
            assert!(breathes(kind), "{kind:?}");
        }
        for kind in [Kind::Spitter, Kind::Golem, Kind::Rover, Kind::Shark] {
            assert!(!breathes(kind), "{kind:?}");
        }
    }

    #[test]
    fn mist_follows_a_slope_but_not_a_jump() {
        let up = |speed| drift(speed, false).velocity.y;
        assert!(up(Vec2::new(200.0, 200.0)) > 60.0);
        assert_eq!(up(Vec2::new(200.0, 500.0)), up(Vec2::X * 200.0));
        assert!(drift(Vec2::ZERO, true).velocity.x < 0.0);
    }
}
