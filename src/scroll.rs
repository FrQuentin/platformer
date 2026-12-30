//! L'ecran qui avance tout seul : le bord gauche pousse le heros, et l'ecrase
//! s'il est coince contre un mur.

use bevy::prelude::*;

use crate::{
    boss::Boss,
    camera::{GameCamera, view_width},
    level::Level,
    physics::{TILE, is_stuck},
    player::PLAYER_SIZE,
};

/// Un repos avant de partir, au debut et apres une mort.
const REST: f32 = 1.5;
/// Le heros commence a cette distance du bord gauche...
const START: f32 = 7.0 * TILE;
/// ... et l'ecran s'arrete a cette distance avant le drapeau, s'il n'y a pas
/// de boss.
const END: f32 = 13.0 * TILE;
/// L'ecran le moins large (4:3) : le solveur joue avec celui-la.
const NARROWEST: f32 = 640.0;

#[derive(Clone, Copy)]
pub struct Scroll {
    /// En unites par seconde.
    speed: f32,
    /// Le bord gauche au depart, et l'instant de ce depart.
    from: f32,
    since: f32,
    end: f32,
    /// Largeur de l'ecran : le heros ne peut pas en sortir par la droite.
    view: f32,
}

impl Scroll {
    pub fn new(speed: f32, spawn: Vec2, flag: Vec2, boss: Option<&Boss>) -> Self {
        let mut scroll = Self {
            speed,
            from: 0.0,
            since: 0.0,
            end: boss.map_or(flag.x - END, Boss::entrance),
            view: NARROWEST,
        };
        scroll.restart(spawn, 0.0);
        scroll
    }

    /// Repart d'un point de passage, ou de la porte de la cale.
    pub fn restart(&mut self, spawn: Vec2, time: f32) {
        self.from = (spawn.x - START).clamp(0.0, self.end.max(0.0));
        self.since = time;
    }

    /// D'ou il est parti, et quand : pour l'invite (voir mirror.rs).
    #[cfg(any(feature = "steam", test))]
    pub fn pulse(&self) -> (f32, f32) {
        (self.from, self.since)
    }

    #[cfg(any(feature = "steam", test))]
    pub fn follow(&mut self, (from, since): (f32, f32)) {
        (self.from, self.since) = (from, since);
    }

    /// Le bord gauche de l'ecran.
    pub fn left(&self, time: f32) -> f32 {
        let elapsed = (time - self.since - REST).max(0.0);
        (self.from + self.speed * elapsed).min(self.end.max(self.from))
    }

    /// Garde le heros dans l'ecran. Vrai s'il est ecrase.
    pub fn hold(&self, position: &mut Vec2, velocity: &mut Vec2, level: &Level, time: f32) -> bool {
        // Dans la cale, l'ecran l'attend.
        if level.is_dark(position.x) {
            return false;
        }
        // Dans l'arene, ce sont les grilles qui le retiennent.
        let arena = level.boss.as_ref();
        if arena.is_some_and(|boss| boss.is_beaten() || position.x > boss.entrance() + TILE) {
            return false;
        }
        let half = PLAYER_SIZE.x / 2.0;
        let left = self.left(time) + half;
        let right = self.left(time) + self.view - half;
        if position.x > right {
            position.x = right;
            velocity.x = velocity.x.min(0.0);
        }
        if position.x >= left {
            return false;
        }
        position.x = left;
        velocity.x = velocity.x.max(0.0);
        is_stuck(*position, PLAYER_SIZE, level)
    }
}

pub fn measure_view(mut level: ResMut<Level>, camera: Single<&Projection, With<GameCamera>>) {
    // Lu d'abord, pour ne pas marquer le niveau comme change a chaque image.
    let width = view_width(&camera).max(NARROWEST);
    if level.scroll.is_some_and(|scroll| scroll.view != width)
        && let Some(scroll) = &mut level.scroll
    {
        scroll.view = width;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_waits_then_moves_then_stops() {
        let spawn = Vec2::new(400.0, 80.0);
        let mut scroll = Scroll::new(100.0, spawn, Vec2::new(2416.0, 80.0), None);
        assert_eq!(scroll.left(REST), 176.0);
        assert_eq!(scroll.left(REST + 2.0), 376.0);
        assert_eq!(scroll.left(1000.0), 2000.0);
        // Apres une mort, il repart du point de passage.
        scroll.restart(Vec2::new(1224.0, 80.0), 30.0);
        assert_eq!(scroll.left(30.0 + REST + 1.0), 1100.0);
    }
}
