//! L'herbe et les fleurs se couchent sous les pas de Kitsu, de son compagnon et
//! des ennemis, puis se relevent en se balancant. Rien n'est solide ici. Les
//! fleurs de flower.rs aussi. Leurs images viennent de generate_grounds.py.

use std::f32::consts::TAU;

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::tuft,
    menu::AppState,
    physics::{TILE, step},
    player::RUN_SPEED,
    prints::{PrintSystems, Walk},
};

/// Elle touche une touffe a cette distance, et plus loin en courant : l'air qu'on
/// deplace la couche aussi.
const REACH: f32 = 14.0;
const GUST: f32 = 12.0;
/// Entre ses pattes et le pied de la touffe.
const LOW: f32 = 8.0;
/// Sans bouger dessus, on ne la couche pas tout a fait.
const WEIGHT: f32 = 0.6;
/// Ce qui la couche, puis son balancement une fois relachee : ses allers-retours
/// par seconde, et ce qui les calme.
const PRESS: f32 = 18.0;
const SWING: f32 = 1.7;
const CALM: f32 = 4.5;
/// Plus droite que ca, le vent la reprend.
const STRAIGHT: f32 = 0.2;

/// Une touffe qui plie : -1 couchee a gauche, 1 a droite.
#[derive(Component, Default)]
pub struct Supple {
    lean: f32,
    speed: f32,
}

impl Supple {
    /// L'image pliee, apres celles du vent. Rien si elle est presque droite.
    pub fn image(&self) -> Option<usize> {
        let bent = (self.lean.abs() - STRAIGHT) / (1.0 - STRAIGHT);
        let level = ((bent * tuft::BENDS as f32) as usize).min(tuft::BENDS - 1);
        let side = if self.lean > 0.0 { tuft::BENDS } else { 0 };
        (bent > 0.0).then_some(side + level)
    }

    /// `push` : ou on la couche, si on est dessus.
    fn bend(&mut self, push: Option<f32>, dt: f32) {
        if let Some(goal) = push {
            self.lean += (goal - self.lean) * (1.0 - (-PRESS * dt).exp());
            self.speed = 0.0;
            return;
        }
        let pull = (TAU * SWING).powi(2);
        self.speed -= (pull * self.lean + CALM * self.speed) * dt;
        self.lean += self.speed * dt;
        if self.lean.abs() < 0.01 && self.speed.abs() < 0.1 {
            *self = Self::default();
        }
    }

    fn is_resting(&self) -> bool {
        self.lean == 0.0 && self.speed == 0.0
    }

    /// Ce que fait quelqu'un dont les pattes sont a `gap` du pied de la touffe, et
    /// qui avance a cette vitesse.
    fn pushed(&self, gap: Vec2, speed: f32) -> Option<f32> {
        let rush = (speed / RUN_SPEED).clamp(-1.0, 1.0);
        if gap.x.abs() > REACH + GUST * rush.abs() || gap.y.abs() > LOW {
            return None;
        }
        // Couchee dans le sens de la course ; a l'arret, elle reste comme elle est,
        // ou s'ecarte.
        let side = if rush.abs() > 0.05 {
            rush.signum()
        } else if self.lean != 0.0 {
            self.lean.signum()
        } else {
            -gap.x.signum()
        };
        Some(side * rush.abs().max(WEIGHT))
    }
}

pub struct GrassPlugin;

impl Plugin for GrassPlugin {
    fn build(&self, app: &mut App) {
        let playing = in_state(AppState::Playing);
        app.add_systems(PostUpdate, bend_grass.after(PrintSystems).run_if(playing));
    }
}

fn bend_grass(
    time: Res<Time>,
    walkers: Query<&Walk>,
    mut tufts: Query<(&Transform, &Anchor, &mut Supple)>,
) {
    let dt = step(&time);
    if dt == 0.0 {
        return;
    }
    for (transform, anchor, mut supple) in &mut tufts {
        // Les fleurs de flower.rs sont deja posees par leur pied.
        let low = if *anchor == Anchor::BOTTOM_CENTER {
            0.0
        } else {
            TILE / 2.0
        };
        let foot = transform.translation.truncate() - Vec2::Y * low;
        // Le plus fort l'emporte.
        let push = walkers
            .iter()
            .filter_map(|walk| supple.pushed(walk.feet() - foot, walk.moved().x / dt))
            .max_by(|a, b| a.abs().total_cmp(&b.abs()));
        if push.is_some() || !supple.is_resting() {
            supple.bend(push, dt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn it_lies_down_along_the_run_then_stands_up_again() {
        let mut blade = Supple::default();
        assert_eq!(blade.image(), None);
        // Il arrive de la gauche en courant.
        for x in (-30..30).step_by(4) {
            let push = blade.pushed(Vec2::new(x as f32, 0.0), RUN_SPEED);
            blade.bend(push, DT);
        }
        assert_eq!(blade.image(), Some(2 * tuft::BENDS - 1));
        // Relachee, elle depasse le milieu, puis se calme.
        let mut other_side = false;
        for _ in 0..180 {
            blade.bend(None, DT);
            other_side |= blade.image().is_some_and(|image| image < tuft::BENDS);
        }
        assert!(other_side && blade.is_resting(), "{}", blade.lean);
    }

    #[test]
    fn only_feet_on_the_ground_press_it() {
        let blade = Supple::default();
        assert_eq!(blade.pushed(Vec2::new(0.0, 40.0), RUN_SPEED), None);
        assert_eq!(blade.pushed(Vec2::new(60.0, 0.0), RUN_SPEED), None);
        // On la couche de plus loin en courant.
        let near = Vec2::new(-REACH - 5.0, 0.0);
        assert_eq!(blade.pushed(near, 0.0), None);
        assert_eq!(blade.pushed(near, -RUN_SPEED), Some(-1.0));
        assert_eq!(blade.pushed(Vec2::ZERO, 0.0).map(f32::abs), Some(WEIGHT));
    }

    #[test]
    fn a_slow_frame_does_not_break_it() {
        let mut blade = Supple {
            lean: 1.0,
            speed: 0.0,
        };
        (0..60).for_each(|_| blade.bend(None, 1.0 / 30.0));
        assert!(blade.lean.abs() < 0.3, "{}", blade.lean);
    }
}
