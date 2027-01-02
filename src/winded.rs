//! Kitsu essouffle : apres une longue course, des qu'il s'arrete, il s'appuie sur
//! ses genoux, la langue pendante, puis se redresse en soufflant un bon coup.
//! Repartir y met fin : ca ne le ralentit jamais. Ses images sont choisies dans
//! hero.rs, et sa buee dans le froid est dans breath.rs.

use bevy::prelude::*;

use crate::{
    bits::{Bit, Toss, throw},
    cuddle::{Cuddle, is_free},
    gaze::Watch,
    hero::pose,
    level::{Level, Theme},
    physics::{Velocity, step},
    player::{Player, RUN_SPEED},
};

/// Il court a partir de cette part de sa vitesse, et se repose en dessous de
/// l'autre. Entre les deux, un demi-tour par exemple, rien ne change.
const RUNS: f32 = 0.6;
const RESTS: f32 = 0.2;
/// Une longue course, en secondes ; il recupere a cette allure.
const LONG: f32 = 9.0;
const RECOVERS: f32 = 1.5;
/// Ce qu'il peut recuperer, le temps de freiner, et rester essouffle.
const MARGIN: f32 = 1.0;
/// Le temps de s'arreter pour de bon.
const STOPS: f32 = 0.2;
/// Il reprend son souffle, le temps de quelques respirations, puis soupire.
const PANTS: f32 = 3.0;
const BREATH: f32 = 0.5;
const SIGH: f32 = 0.7;

/// Du milieu de son corps a sa gueule, penche en avant : le renard, puis le loup.
const MOUTH: Vec2 = Vec2::new(28.0, 2.0);
const WOLF_MOUTH: Vec2 = Vec2::new(66.0, 6.0);

/// Sa fatigue.
#[derive(Component, Default)]
pub struct Winded {
    /// Le temps passe a courir, moins ce qu'il a recupere.
    tired: f32,
    still: f32,
    /// Depuis quand il reprend son souffle.
    pants: Option<f32>,
}

impl Winded {
    pub fn is_on(&self) -> bool {
        self.pants.is_some()
    }

    /// Il sue a grosses gouttes, sauf a la fin.
    pub fn sweats(&self) -> bool {
        self.pants.is_some_and(|clock| clock < PANTS / 2.0)
    }

    /// L'image a montrer, s'il reprend son souffle.
    pub fn image(&self) -> Option<usize> {
        let clock = self.pants?;
        let step = if clock < PANTS {
            (clock / BREATH * 4.0) as usize % 4
        } else {
            4
        };
        Some(pose::PANT + step)
    }

    /// `pace` : sa vitesse a pied, de 0 a 1 ; `free` : arrete, et rien d'autre ne
    /// l'occupe. Vrai quand il souffle.
    fn advance(&mut self, pace: f32, free: bool, dt: f32) -> bool {
        self.still = if free { self.still + dt } else { 0.0 };
        if !free {
            self.pants = None;
        }
        let Some(before) = self.pants else {
            if self.tired >= LONG && self.still >= STOPS {
                self.pants = Some(0.0);
            } else if pace > RUNS {
                self.tired = (self.tired + dt).min(LONG + MARGIN);
            } else if pace < RESTS && (self.tired < LONG || !free) {
                self.tired = (self.tired - RECOVERS * dt).max(0.0);
            }
            return false;
        };
        let now = before + dt;
        self.pants = (now < PANTS + SIGH).then_some(now);
        // Interrompu au debut, il n'a pas fini : il s'y remettra.
        if now > PANTS / 2.0 {
            self.tired = 0.0;
        }
        let breaths = |clock: f32| (clock.min(PANTS) / BREATH + 0.25) as u32;
        breaths(now) > breaths(before)
    }
}

/// Avant animate_hero.
#[allow(clippy::type_complexity)]
pub fn catch_breath(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    hero: Option<
        Single<(
            &Transform,
            &Velocity,
            &Player,
            &Sprite,
            &Watch,
            &Cuddle,
            &mut Winded,
        )>,
    >,
) {
    let Some(hero) = hero else {
        return;
    };
    let (transform, velocity, player, sprite, watch, cuddle, mut winded) = hero.into_inner();
    // Porte par son tanuki, assis dans une pente ou dans l'eau, il ne court pas.
    let carried = player.mount || player.gliding || player.trip.is_some() || level.water;
    let pace = if carried {
        0.0
    } else {
        velocity.0.x.abs() / RUN_SPEED
    };
    // Un ennemi tout pres : ce n'est pas le moment.
    let free = is_free(player, velocity.0.x, &level) && !cuddle.is_on() && !watch.fears();
    // Dans le froid, sa buee se voit deja.
    if winded.advance(pace, free, step(&time)) && level.theme != Theme::Ice {
        let side = if sprite.flip_x { -1.0 } else { 1.0 };
        let mouth = if player.looks_wolf() {
            WOLF_MOUTH
        } else {
            MOUTH
        };
        let toss = Toss {
            velocity: Vec2::new(side * 30.0, 8.0),
            gravity: -8.0,
            life: 0.6,
        };
        let place = transform.translation.truncate() + mouth * Vec2::new(side, 1.0);
        throw(&mut commands, place, Bit::Wisp, Color::WHITE, toss);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn run(winded: &mut Winded, seconds: f32) {
        (0..(seconds / DT) as usize).for_each(|_| {
            winded.advance(1.0, false, DT);
        });
    }

    /// Il freine, puis reste arrete pendant ce temps : ses souffles, et les images montrees.
    fn stop(winded: &mut Winded, seconds: f32) -> (usize, Vec<usize>) {
        let (mut puffs, mut images) = (0, Vec::new());
        for speed in (0..9).rev() {
            winded.advance(speed as f32 / 9.0, false, DT);
        }
        for _ in 0..(seconds / DT) as usize {
            puffs += usize::from(winded.advance(0.0, true, DT));
            images.extend(winded.image());
        }
        images.dedup();
        (puffs, images)
    }

    #[test]
    fn only_a_long_run_tires_him() {
        let mut winded = Winded::default();
        run(&mut winded, LONG - 1.0);
        assert_eq!(stop(&mut winded, 10.0), (0, vec![]));
        run(&mut winded, LONG + 0.5);
        let (puffs, images) = stop(&mut winded, 10.0);
        assert_eq!(puffs, (PANTS / BREATH) as usize);
        assert_eq!(images[..4], [0, 1, 2, 3].map(|i| pose::PANT + i));
        assert_eq!(images.last(), Some(&(pose::PANT + 4)));
        // Repose, il ne recommence pas.
        assert_eq!(stop(&mut winded, 10.0), (0, vec![]));
    }

    #[test]
    fn running_again_ends_it_at_once() {
        let mut winded = Winded::default();
        run(&mut winded, LONG + 0.5);
        stop(&mut winded, 0.8);
        assert!(winded.is_on() && winded.sweats());
        winded.advance(1.0, false, DT);
        assert!(!winded.is_on() && winded.image().is_none());
        // A peine commence : il s'y remet au prochain arret.
        run(&mut winded, 0.5);
        stop(&mut winded, 0.5);
        assert!(winded.is_on());
    }

    #[test]
    fn turning_back_is_no_rest() {
        let mut winded = Winded::default();
        for _ in 0..10 {
            run(&mut winded, 1.0);
            (0..12).for_each(|_| {
                winded.advance(0.4, false, DT);
            });
        }
        stop(&mut winded, 0.5);
        assert!(winded.is_on());
    }

    /// Une course coupee de petits arrets le fatigue moins.
    #[test]
    fn short_breaks_help() {
        let mut winded = Winded::default();
        for _ in 0..10 {
            run(&mut winded, 3.0);
            stop(&mut winded, 2.1);
            assert!(!winded.is_on());
        }
    }
}
