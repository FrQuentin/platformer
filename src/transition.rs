//! Fondu au noir entre deux niveaux.

use bevy::prelude::*;

use crate::{
    game::Game,
    lang::tr,
    level::{Levels, spawn_level},
    menu::AppState,
    physics::step,
    save::Save,
    times::LevelTime,
    ui::{LARGE, MEDIUM, label},
};

/// Duree du fondu, dans chaque sens.
const FADE: f32 = 0.6;
/// Temps passe dans le noir, a lire le nom du niveau et l'astuce.
const HOLD: f32 = 2.0;

#[derive(Component, Default)]
struct Curtain {
    elapsed: f32,
    /// Le niveau suivant est en place derriere le rideau.
    switched: bool,
}

pub struct TransitionPlugin;

impl Plugin for TransitionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Transition), spawn_curtain)
            .add_systems(Update, move_curtain.run_if(in_state(AppState::Transition)));
    }
}

fn spawn_curtain(
    mut commands: Commands,
    game: Res<Game>,
    levels: Res<Levels>,
    time: Res<LevelTime>,
) {
    let number = game.level + 1;
    let (name, hint) = levels
        .get(number)
        .map_or(("", ""), |level| (level.name(), level.hint()));
    let gain = if game.developer {
        tr(
            "Mode développeur : rien n'est enregistré",
            "Developer mode: nothing is saved",
        )
        .into()
    } else {
        let shop = tr("pièces pour la boutique", "coins for the shop");
        format!("+{} {shop}", game.level_coins())
    };
    commands.spawn((
        DespawnOnExit(AppState::Transition),
        Curtain::default(),
        // Devant tout, compteur compris.
        GlobalZIndex(10),
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(12.0),
            ..default()
        },
        BackgroundColor(Color::NONE),
        children![
            label(
                &format!("{} {number}", tr("Niveau", "Level")),
                LARGE,
                Color::NONE
            ),
            label(name, MEDIUM, Color::NONE),
            label(hint, MEDIUM, Color::NONE),
            label(&time.summary(), MEDIUM, Color::NONE),
            label(&gain, MEDIUM, Color::NONE),
        ],
    ));
}

fn move_curtain(
    mut commands: Commands,
    time: Res<Time>,
    curtain: Single<(&mut Curtain, &mut BackgroundColor, &Children)>,
    mut texts: Query<&mut TextColor>,
    mut game: ResMut<Game>,
    levels: Res<Levels>,
    mut next: ResMut<NextState<AppState>>,
) {
    let (mut curtain, mut background, children) = curtain.into_inner();
    curtain.elapsed += step(&time);
    let elapsed = curtain.elapsed;

    // 0 = transparent, 1 = noir : monte, attend, puis redescend.
    let end = FADE + HOLD + FADE;
    let alpha = (elapsed / FADE).min((end - elapsed) / FADE).clamp(0.0, 1.0);
    background.0 = Color::srgba(0.05, 0.04, 0.08, alpha);
    for child in children {
        if let Ok(mut color) = texts.get_mut(*child) {
            color.0 = Color::srgba(1.0, 0.96, 0.8, alpha);
        }
    }

    // Tout est noir : on change de niveau sans que ca se voie.
    if elapsed >= FADE && !curtain.switched {
        curtain.switched = true;
        let developer = game.developer;
        game.next_level();
        let further = Save::load(&levels).is_none_or(|save| game.level > save.level);
        if !developer && (!game.free || further) {
            Save {
                level: game.level,
                coins: game.coins,
            }
            .store();
        }
        commands.run_system_cached(spawn_level);
    }
    if elapsed >= end {
        next.set(AppState::Playing);
    }
}
