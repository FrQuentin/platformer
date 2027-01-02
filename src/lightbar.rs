//! La lumiere de la manette PS5 : bleue comme son echarpe, rouge au dernier
//! coeur, doree avec l'etoile. Celle de la PS4 aussi, sur Mac.
//!
//! Ici, on choisit la couleur ; haptics.rs (Mac) et dualsense.rs (Windows) la
//! passent a la manette. Linux la garde pour lui : un jeu n'y a pas droit.

use std::sync::atomic::{AtomicU32, Ordering};

use bevy::prelude::*;

use crate::{
    game::{Game, Status},
    menu::AppState,
    player::Player,
};

/// Rouge, vert, bleu. Une lumiere n'est pas un ecran : avec autant de vert que
/// sur une image, l'or serait jaune citron.
pub type Light = [u8; 3];
const BLUE: Light = [0, 50, 255];
const RED: Light = [255, 0, 0];
const GOLD: Light = [255, 130, 0];

/// Celle de maintenant. La manette est lue par un autre fil (voir dualsense.rs).
static LIGHT: AtomicU32 = AtomicU32::new(pack(BLUE));

const fn pack([red, green, blue]: Light) -> u32 {
    u32::from_be_bytes([0, red, green, blue])
}

pub fn light() -> Light {
    let [_, red, green, blue] = LIGHT.load(Ordering::Relaxed).to_be_bytes();
    [red, green, blue]
}

pub struct LightbarPlugin;

impl Plugin for LightbarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, choose);
    }
}

fn choose(state: Res<State<AppState>>, game: Res<Game>, hero: Option<Single<&Player>>) {
    let plays = matches!(state.get(), AppState::Playing | AppState::Paused)
        && game.status == Status::Playing;
    let star = hero.is_some_and(|hero| hero.star > 0.0);
    LIGHT.store(pack(wanted(plays, game.lives, star)), Ordering::Relaxed);
}

/// L'etoile passe avant : rien ne peut plus le toucher.
fn wanted(plays: bool, lives: u32, star: bool) -> Light {
    match (plays, lives) {
        (true, _) if star => GOLD,
        (true, 0 | 1) => RED,
        _ => BLUE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn the_light_follows_the_game() {
        let mut world = World::new();
        world.init_resource::<Game>();
        let hero = world.spawn(Player::default()).id();
        for (state, lives, star, light_wanted) in [
            (AppState::MainMenu, 3, 0.0, BLUE),
            (AppState::Playing, 3, 0.0, BLUE),
            (AppState::Playing, 1, 0.0, RED),
            // La pause ne change rien.
            (AppState::Paused, 1, 0.0, RED),
            (AppState::Playing, 1, 5.0, GOLD),
            (AppState::Playing, 3, 5.0, GOLD),
            // Il a quitte le niveau.
            (AppState::LevelSelect, 1, 5.0, BLUE),
        ] {
            world.insert_resource(State::new(state.clone()));
            world.resource_mut::<Game>().lives = lives;
            world.get_mut::<Player>(hero).unwrap().star = star;
            world.run_system_once(choose).unwrap();
            assert_eq!(light(), light_wanted, "{state:?}, {lives}, {star}");
        }
    }
}
