//! L'onde de choc d'une explosion sous l'eau : un cercle fin qui grandit et
//! deforme ce qu'on voit au travers, puis un second, plus faible, quand la poche
//! de gaz se referme. Dessinee par assets/shaders/screen.wgsl (voir graphics.rs).

use bevy::prelude::*;

use crate::{
    level::LevelEntity,
    menu::AppState,
    physics::step,
    water::{Rising, burst_bubbles},
};

/// Le depart de chaque cercle, sa portee, sa duree et sa force.
const FRONTS: [Front; 2] = [
    Front {
        delay: 0.0,
        reach: 320.0,
        life: 0.85,
        force: 1.0,
    },
    Front {
        delay: 0.34,
        reach: 190.0,
        life: 0.6,
        force: 0.5,
    },
];
/// Il part du bord de la mine, vite, puis ralentit.
const START: f32 = 18.0;
const SLOWS: f32 = 3.2;
/// Il chasse les bulles qu'il croise, a cette vitesse.
const SHOVE: f32 = 260.0;
/// Autant de cercles a la fois, comme dans screen.wgsl.
pub const MOST: usize = 8;

struct Front {
    delay: f32,
    reach: f32,
    life: f32,
    force: f32,
}

impl Front {
    /// Son rayon et sa force, `age` secondes apres l'explosion.
    fn at(&self, age: f32) -> Option<(f32, f32)> {
        let part = (age - self.delay) / self.life;
        if !(0.0..1.0).contains(&part) {
            return None;
        }
        let grown = (1.0 - (-SLOWS * part).exp()) / (1.0 - (-SLOWS).exp());
        let radius = START + (self.reach - START) * grown;
        Some((radius, self.force * (1.0 - part)))
    }
}

/// Une explosion, a la place de son `Transform`.
#[derive(Component)]
pub struct Shock {
    age: f32,
}

impl Shock {
    /// Ses cercles : leur rayon et leur force, de 0 a 1.
    pub fn fronts(&self) -> impl Iterator<Item = (f32, f32)> {
        let age = self.age;
        FRONTS.iter().filter_map(move |front| front.at(age))
    }

    fn is_over(&self) -> bool {
        FRONTS
            .iter()
            .all(|front| self.age >= front.delay + front.life)
    }
}

/// L'onde, et les bulles que l'explosion projette.
pub fn shock(commands: &mut Commands, center: Vec2) {
    commands.spawn((
        LevelEntity,
        Shock { age: 0.0 },
        Transform::from_translation(center.extend(0.0)),
    ));
    burst_bubbles(commands, center, 18);
}

fn spread(
    mut commands: Commands,
    time: Res<Time>,
    mut shocks: Query<(Entity, &mut Shock, &Transform)>,
    mut bubbles: Query<(&mut Rising, &Transform), Without<Shock>>,
) {
    let dt = step(&time);
    for (entity, mut shock, center) in &mut shocks {
        let before = shock.fronts().next().map_or(0.0, |(radius, _)| radius);
        shock.age += dt;
        // Seul le premier cercle pousse.
        if let Some((radius, force)) = FRONTS[0].at(shock.age) {
            for (mut bubble, place) in &mut bubbles {
                let away = (place.translation - center.translation).truncate();
                if (before..radius).contains(&away.length()) {
                    bubble.velocity += away.normalize_or_zero() * SHOVE * force;
                }
            }
        }
        if shock.is_over() {
            commands.entity(entity).despawn();
        }
    }
}

pub struct ShockPlugin;

impl Plugin for ShockPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, spread.run_if(not(in_state(AppState::Paused))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le cercle grandit en faiblissant, le second reste en retard, et tout
    /// finit par disparaitre.
    #[test]
    fn rings_grow_and_fade() {
        let mut shock = Shock { age: 0.0 };
        let mut last = (0.0, 2.0);
        let mut both = false;
        while let Some((radius, force)) = FRONTS[0].at(shock.age) {
            assert!(radius > last.0 && force < last.1);
            last = (radius, force);
            let rings: Vec<_> = shock.fronts().collect();
            if let [first, second] = rings[..] {
                both = true;
                assert!(second.0 < first.0 && second.1 < 0.6);
            }
            assert!(!shock.is_over());
            shock.age += 1.0 / 60.0;
        }
        assert!(both && last.0 > 300.0 && last.1 < 0.05);
        shock.age = 2.0;
        assert!(shock.is_over() && shock.fronts().next().is_none());
    }

    #[test]
    fn a_shock_pushes_bubbles_away_and_ends() {
        let mut app = App::new();
        app.init_resource::<Time>().add_systems(Update, spread);
        let mut bubble = |x: f32| {
            let place = Transform::from_xyz(x, 0.0, 0.0);
            app.world_mut().spawn((Rising::default(), place)).id()
        };
        let sides = [bubble(-90.0), bubble(90.0)];
        let shock = (Shock { age: 0.0 }, Transform::default());
        app.world_mut().spawn(shock);
        for _ in 0..90 {
            let mut time = app.world_mut().resource_mut::<Time>();
            time.advance_by(std::time::Duration::from_millis(16));
            app.update();
        }
        let speed = sides.map(|side| app.world().get::<Rising>(side).unwrap().velocity.x);
        assert!(speed[0] < -50.0 && speed[1] > 50.0, "{speed:?}");
        let mut shocks = app.world_mut().query::<&Shock>();
        assert_eq!(shocks.iter(app.world()).count(), 0);
    }
}
