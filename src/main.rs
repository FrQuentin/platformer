//! Mini jeu de plateforme type Mario (Bevy 0.20).
//! Les images sont dans assets/ (voir generate_sprites.py).

mod art;
mod camera;
mod enemy;
mod game;
mod hud;
mod level;
mod menu;
mod physics;
mod player;
mod settings;
mod sound;
mod ui;

use bevy::prelude::*;

use crate::{
    art::{animate, load_art},
    camera::{camera_follow, spawn_camera},
    enemy::{enemy_movement, remove_dying},
    game::{Game, interactions, restart},
    hud::{spawn_hud, update_hud},
    level::spawn_level,
    menu::{AppState, MenuPlugin},
    player::{animate_player, player_movement},
    settings::SettingsPlugin,
    sound::SoundPlugin,
};

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Platformer".into(),
                        resolution: (1280, 720).into(),
                        ..default()
                    }),
                    ..default()
                })
                // Pas de lissage : le pixel art reste net.
                .set(ImagePlugin::default_nearest()),
        )
        .insert_resource(ClearColor(Color::srgb(0.45, 0.70, 0.98)))
        .init_resource::<Game>()
        .add_systems(
            Startup,
            ((load_art, spawn_level).chain(), spawn_camera, spawn_hud),
        )
        // Apres DefaultPlugins, dont les etats ont besoin.
        .add_plugins((MenuPlugin, SettingsPlugin, SoundPlugin))
        .add_systems(
            Update,
            (
                // La logique du jeu s'arrete dans les menus.
                (
                    restart,
                    player_movement,
                    enemy_movement,
                    interactions,
                    animate_player,
                    animate,
                    remove_dying,
                )
                    .chain()
                    .run_if(in_state(AppState::Playing)),
                // Ceux-ci tournent tout le temps.
                camera_follow,
                update_hud,
            )
                .chain(),
        )
        .run();
}
