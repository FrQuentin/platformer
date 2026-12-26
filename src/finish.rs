//! La fin d'un niveau : le renard attrape le mat, glisse avec le drapeau,
//! saute de l'autre cote et fait la fete.

use bevy::prelude::*;

use crate::{
    game::{Game, Status},
    item::Item,
    level::Level,
    particles::{puff, sparkle},
    physics::{TILE, Velocity, step},
    player::{PLAYER_SIZE, Player},
    sound::Sfx,
};

/// Le mat fait 6 tuiles, a partir du sol.
pub const POLE: f32 = 6.0 * TILE;
/// Le drapeau, par rapport au milieu du mat : en haut, puis en bas.
pub const FLAG_TOP: f32 = POLE / 2.0 - 24.0;
/// L'image du mat, avec sa boule doree.
pub const POLE_SIZE: Vec2 = Vec2::new(32.0, 208.0);

/// Il s'agrippe un peu a gauche du mat, et retombe a droite du drapeau.
const HOLD: f32 = -12.0;
const LANDING: f32 = 74.0;
/// Hauteurs ou il peut s'agripper, au-dessus du sol. Meme arrive a pied, il
/// saute assez haut pour glisser.
const LOWEST: f32 = 3.5 * TILE;
const HIGHEST: f32 = POLE - 0.5 * TILE;

const LEAP_SPEED: f32 = 700.0;
const SLIDE_SPEED: f32 = 230.0;
const HOP_TIME: f32 = 0.35;
const HOP_HEIGHT: f32 = 26.0;
const CHEER_TIME: f32 = 0.8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    /// Il bondit vers le mat.
    Leap,
    Slide,
    Hop,
    Cheer,
    Done,
}

/// La scene en cours. Tout se deduit du temps ecoule.
#[derive(Clone, Copy)]
pub struct Finale {
    from: Vec2,
    pub stage: Stage,
    elapsed: f32,
}

impl Finale {
    pub fn new(from: Vec2) -> Self {
        Self {
            from,
            stage: Stage::Leap,
            elapsed: 0.0,
        }
    }

    /// Ou il en est, sa place, et ce que le drapeau est descendu (de 0 a 1).
    fn at(&self, flag: Vec2) -> (Stage, Vec2, f32) {
        let ground = flag.y - TILE / 2.0;
        let feet = PLAYER_SIZE.y / 2.0;
        let height = (self.from.y - ground).clamp(LOWEST, HIGHEST);
        let grip = Vec2::new(flag.x + HOLD, ground + height);
        let foot = Vec2::new(grip.x, ground + feet);
        let end = Vec2::new(flag.x + LANDING, foot.y);

        let leap = (self.from.distance(grip) / LEAP_SPEED).clamp(0.15, 0.5);
        let mut time = self.elapsed;
        if time < leap {
            // Il ralentit en arrivant.
            let t = time / leap;
            return (Stage::Leap, self.from.lerp(grip, t * (2.0 - t)), 0.0);
        }
        time -= leap;
        let slide = (grip.y - foot.y) / SLIDE_SPEED;
        if time < slide {
            let t = time / slide;
            return (Stage::Slide, grip.lerp(foot, t), t);
        }
        time -= slide;
        if time < HOP_TIME {
            let t = time / HOP_TIME;
            let arc = Vec2::Y * HOP_HEIGHT * 4.0 * t * (1.0 - t);
            return (Stage::Hop, foot.lerp(end, t) + arc, 1.0);
        }
        let stage = if time < HOP_TIME + CHEER_TIME {
            Stage::Cheer
        } else {
            Stage::Done
        };
        (stage, end, 1.0)
    }
}

/// Le drapeau, enfant de son mat.
#[derive(Component)]
pub struct Flag;

pub fn play_finale(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    mut game: ResMut<Game>,
    hero: Single<(&mut Transform, &mut Velocity, &mut Player), Without<Flag>>,
    mut flag: Single<&mut Transform, With<Flag>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let (mut transform, mut velocity, mut player) = hero.into_inner();
    let Some(finale) = &mut player.finale else {
        return;
    };
    finale.elapsed += step(&time);
    let (stage, place, lowered) = finale.at(level.flag);
    let changed = stage != finale.stage;
    finale.stage = stage;
    velocity.0 = Vec2::ZERO;
    transform.translation.x = place.x;
    transform.translation.y = place.y;
    flag.translation.y = FLAG_TOP * (1.0 - 2.0 * lowered);
    if !changed {
        return;
    }
    match stage {
        Stage::Leap => {}
        Stage::Slide => {
            sfx.write(Sfx::Slide);
        }
        Stage::Hop => {
            sfx.write(Sfx::Jump);
        }
        Stage::Cheer => {
            player.grounded = true;
            sfx.write(Sfx::Win);
            let feet = place - Vec2::Y * PLAYER_SIZE.y / 2.0;
            puff(&mut commands, feet, level.theme, true);
            for (x, item) in [(-34.0, Item::Star), (0.0, Item::Gem), (34.0, Item::Heart)] {
                let center = place + Vec2::new(x, 44.0 - x.abs() * 0.5);
                sparkle(&mut commands, center, item);
            }
        }
        Stage::Done => game.status = Status::Won,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    /// A pied, en l'air ou par-dessus le mat : il glisse toujours, sans
    /// a-coup, et finit debout sur le sol.
    #[test]
    fn he_always_slides_down_the_pole() {
        let flag = Vec2::new(100.5, 2.5) * TILE;
        for height in [0.0, 3.0, 6.0, 10.0] {
            let mut finale = Finale::new(flag + Vec2::Y * height * TILE);
            let (mut before, mut sliding) = (finale.from, 0.0);
            while finale.at(flag).0 != Stage::Done {
                finale.elapsed += 1.0 / 60.0;
                let (stage, place, _) = finale.at(flag);
                let jump = place.distance(before);
                assert!(jump < 30.0, "{height} : saute de {jump} en {stage:?}");
                before = place;
                sliding += if stage == Stage::Slide {
                    1.0 / 60.0
                } else {
                    0.0
                };
            }
            assert!(sliding > 0.35, "{height} : glisse {sliding} s");
            assert!(finale.elapsed < 3.0);
            assert_eq!(before.y, flag.y - TILE / 2.0 + PLAYER_SIZE.y / 2.0);
        }
    }

    /// Il faut du sol, et de la place, la ou il retombe.
    #[test]
    fn every_flag_has_room() {
        let levels = Levels::load();
        for (number, name) in levels.names() {
            let level = Level::new(levels.get(number).unwrap());
            for side in [-0.5, 0.5] {
                let x = level.flag.x + LANDING + side * PLAYER_SIZE.x;
                let cell = (Vec2::new(x, level.flag.y) / TILE).floor().as_ivec2();
                assert!(!level.is_solid(cell), "{name}");
                assert!(level.is_solid(cell - IVec2::Y), "{name}");
            }
        }
    }
}
