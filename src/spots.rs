//! Ou poser du decor : un sol plat, loin des pieges et de ce qui est deja la.

use bevy::prelude::*;

use crate::{level::Level, physics::TILE};

pub struct Spots<'a> {
    level: &'a Level,
    busy: Vec<Vec2>,
}

impl<'a> Spots<'a> {
    pub fn new(level: &'a Level) -> Self {
        let mut busy = vec![level.spawn, level.flag];
        busy.extend(level.hazards.iter().map(|hazard| hazard.home));
        busy.extend(level.items.iter().map(|(_, place)| *place));
        busy.extend(&level.plates);
        for (one, other) in level.portals.iter().chain(&level.doors) {
            busy.extend([one, other]);
        }
        Self { level, busy }
    }

    /// Le sol est-il plat de chaque cote de cette place, et libre encore un peu
    /// plus loin ?
    pub fn is_free(&self, middle: Vec2, half: f32, aside: f32) -> bool {
        let y = (middle.y / TILE).round() as i32 - 1;
        let flat = |x: i32| {
            let cell = IVec2::new(x, y);
            self.level.solid(cell) == '#' && self.level.bare_top(cell) == Some((middle.y, middle.y))
        };
        let (from, to) = (middle.x - half, middle.x + half);
        ((from / TILE).floor() as i32..=(to / TILE).floor() as i32).all(flat)
            && !self.level.is_dark(to)
            && !self.busy.iter().any(|place| {
                (place.x - middle.x).abs() < half + aside
                    && (-TILE..2.0 * TILE).contains(&(place.y - middle.y))
            })
    }
}

/// Un hasard de 0 a 1, toujours le meme pour ces nombres.
pub fn chance(x: i32, salt: u32) -> f32 {
    let dice = (x as u32)
        .wrapping_mul(2_654_435_761)
        .wrapping_add(salt.wrapping_mul(40_503));
    ((dice ^ (dice >> 15)) % 1000) as f32 / 1000.0
}
