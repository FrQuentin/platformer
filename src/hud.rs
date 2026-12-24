//! Texte affiche : pieces et vies.

use bevy::prelude::*;

use crate::game::Game;

#[derive(Component)]
pub struct Hud;

pub fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Hud,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(24.0),
            ..default()
        },
        TextColor(Color::BLACK),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(16.0),
            ..default()
        },
    ));
}

pub fn update_hud(game: Res<Game>, mut hud: Single<&mut Text, With<Hud>>) {
    hud.0 = format!("Pieces : {}   Vies : {}", game.coins, game.lives);
}
