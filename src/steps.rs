//! Le bruit de ses pas, selon le sol : l'herbe, la pierre, le sable... Les
//! empreintes, elles, sont dans prints.rs. Les sons viennent de
//! generate_sounds.py.

use bevy::prelude::*;

use crate::{
    game::{Game, Status},
    hazard,
    level::{Level, Theme},
    menu::AppState,
    physics::{TILE, Velocity, step},
    player::{PLAYER_SIZE, Player},
    puddle::Puddle,
    sound::Sfx,
};

/// Ce qui sonne sous ses pattes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Floor {
    Grass,
    Stone,
    Sand,
    Snow,
    Ice,
    Metal,
    Wood,
    /// Un nuage, ou de la guimauve.
    Soft,
    /// Une flaque.
    Puddle,
}

impl Floor {
    /// Le sol de ce monde.
    fn of(theme: Theme) -> Self {
        match theme {
            Theme::Meadow | Theme::Haunted => Self::Grass,
            Theme::Cave | Theme::Castle => Self::Stone,
            // Et la poussiere de la lune.
            Theme::Desert | Theme::Island | Theme::Ocean | Theme::Space => Self::Sand,
            Theme::Ice => Self::Snow,
            Theme::Factory | Theme::Neon => Self::Metal,
            Theme::Pirate => Self::Wood,
            Theme::Clouds | Theme::Candy => Self::Soft,
        }
    }
}

/// La distance entre deux pas qu'on entend : moins que d'empreintes, sinon ca
/// crepite.
const STRIDE: f32 = 44.0;
const LONG_STRIDE: f32 = 64.0;
/// Plus lent, il s'arrete, ou il pousse un mur.
const SLOW: f32 = 30.0;
/// Il retombe : on l'entend s'il a quitte le sol au moins ce temps-la.
const AIRBORNE: f32 = 0.1;

/// Le sol sous ces pieds. `platform` : celle qui le porte.
fn floor(level: &Level, feet: Vec2, platform: Option<usize>) -> Floor {
    let ground = Floor::of(level.theme);
    if let Some(platform) = platform.and_then(|index| level.platforms.get(index)) {
        return match ground {
            _ if platform.kind == hazard::Kind::Cloud => Floor::Soft,
            Floor::Metal => Floor::Metal,
            _ => Floor::Wood,
        };
    }
    if level.slope(feet).is_some() {
        return ground;
    }
    // Au bord d'un trou, une seule patte touche.
    let half = PLAYER_SIZE.x / 2.0 - 1.0;
    let under = [0.0, -half, half].map(|x| {
        let point = feet + Vec2::new(x, -4.0);
        level.solid((point / TILE).floor().as_ivec2())
    });
    match under.into_iter().find(|&symbol| symbol != '.') {
        Some('#') => ground,
        Some('I') => Floor::Ice,
        // Un tapis roulant, de l'acier, un tuyau, un ressort.
        Some('<' | '>' | '_' | 'T' | 'S') => Floor::Metal,
        // Une brique, un bloc.
        Some(_) => Floor::Stone,
        // Une caisse.
        None => Floor::Wood,
    }
}

/// Son chemin depuis le dernier pas.
#[derive(Default)]
struct Pace {
    since: f32,
    /// Le temps passe en l'air.
    air: f32,
    speed: f32,
}

impl Pace {
    /// Faut-il entendre un pas ?
    fn advance(&mut self, down: bool, speed: f32, stride: f32, dt: f32) -> bool {
        // Il ralentit : il derape sur sa lancee, sans courir.
        let skids = speed < std::mem::replace(&mut self.speed, speed) - 0.5;
        if !down {
            self.air += dt;
            return false;
        }
        if std::mem::take(&mut self.air) > AIRBORNE {
            self.since = 0.0;
            return true;
        }
        if speed < SLOW {
            // Le premier pas s'entend vite quand il repart.
            self.since = stride / 2.0;
            return false;
        }
        if skids {
            return false;
        }
        self.since += speed * dt;
        let steps = self.since >= stride;
        self.since %= stride;
        steps
    }
}

pub struct StepsPlugin;

impl Plugin for StepsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, walk.run_if(in_state(AppState::Playing)));
    }
}

fn walk(
    time: Res<Time>,
    game: Res<Game>,
    level: Res<Level>,
    hero: Single<(&Transform, &Velocity, &Player)>,
    puddles: Query<&Puddle>,
    mut pace: Local<Pace>,
    mut sfx: MessageWriter<Sfx>,
) {
    let (place, velocity, player) = *hero;
    if game.status != Status::Playing || player.death.is_some() || player.trip.is_some() {
        *pace = Pace::default();
        return;
    }
    // Sur le ventre ou en plein dash, ses pattes ne se posent pas.
    let glides = player.sliding || player.gliding || player.is_dashing();
    let speed = if glides { 0.0 } else { velocity.0.x.abs() };
    let heavy = player.wolf || player.mount;
    let stride = if heavy { LONG_STRIDE } else { STRIDE };
    if pace.advance(player.grounded, speed, stride, step(&time)) {
        let feet = place.translation.truncate() - Vec2::Y * PLAYER_SIZE.y / 2.0;
        let floor = if puddles.iter().any(|puddle| puddle.holds(feet)) {
            Floor::Puddle
        } else {
            floor(&level, feet, player.riding)
        };
        sfx.write(Sfx::Step(floor, heavy));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{LevelFile, Levels};

    const DT: f32 = 1.0 / 60.0;

    fn steps(pace: &mut Pace, down: bool, speed: f32, seconds: f32) -> usize {
        let frames = (seconds / DT).round() as usize;
        let heard = |_: &usize| pace.advance(down, speed, STRIDE, DT);
        (0..frames).filter(heard).count()
    }

    #[test]
    fn steps_follow_his_speed() {
        let mut pace = Pace::default();
        assert_eq!(steps(&mut pace, true, 0.0, 2.0), 0);
        let run = steps(&mut pace, true, 260.0, 2.0);
        assert!((11..=13).contains(&run), "{run}");
        let walk = steps(&mut pace, true, 130.0, 2.0);
        assert!((5..=7).contains(&walk), "{walk}");
        // Sur la glace, il glisse longtemps apres avoir couru.
        let mut slide = Pace::default();
        let mut speeds = (0..100).map(|i| 260.0 - 2.0 * i as f32);
        assert!(!speeds.any(|speed| slide.advance(true, speed, STRIDE, DT)));
        // En l'air, rien ; puis il retombe, une seule fois.
        assert_eq!(steps(&mut pace, false, 260.0, 1.0), 0);
        assert_eq!(steps(&mut pace, true, 0.0, 1.0), 1);
        // Une bosse ne compte pas.
        assert_eq!(steps(&mut pace, false, 0.0, 0.05), 0);
        assert_eq!(steps(&mut pace, true, 0.0, 1.0), 0);
    }

    /// Au depart de chaque niveau, le sol de son monde.
    #[test]
    fn every_world_has_its_floor() {
        let levels = Levels::load();
        for (number, expected) in [
            (1, Floor::Grass),
            (3, Floor::Stone),
            (4, Floor::Sand),
            // Un lac gele.
            (5, Floor::Ice),
            (7, Floor::Soft),
            (8, Floor::Metal),
            (15, Floor::Wood),
        ] {
            let level = Level::new(levels.get(number).unwrap());
            let mut feet = level.spawn;
            while !level.is_ground(feet - Vec2::Y) {
                feet.y -= 1.0;
            }
            assert_eq!(floor(&level, feet, None), expected, "niveau {number}");
        }
    }

    #[test]
    fn blocks_have_their_own_sound() {
        let mut file = LevelFile::blank("Essai".into());
        for (x, symbol) in [(20, 'B'), (25, '<'), (30, 'I')] {
            file.paint(IVec2::new(x, 4), symbol).unwrap();
        }
        let level = Level::new(&file);
        let on = |x: f32, y: f32| floor(&level, Vec2::new(x, y) * TILE, None);
        assert_eq!(on(20.5, 5.0), Floor::Stone);
        assert_eq!(on(25.5, 5.0), Floor::Metal);
        assert_eq!(on(30.5, 5.0), Floor::Ice);
        assert_eq!(on(10.5, 2.0), Floor::Grass);
    }
}
