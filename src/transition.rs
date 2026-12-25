//! Fondu au noir entre un niveau fini et la carte (ou l'histoire).

use bevy::prelude::*;

use crate::{
    game::Game,
    lang::tr,
    level::Levels,
    medal::{self, Medals, PER_LEVEL},
    menu::AppState,
    physics::step,
    save::Save,
    story::Story,
    times::LevelTime,
    ui::{LARGE, MEDIUM, label},
};

/// Duree du fondu, dans chaque sens.
const FADE: f32 = 0.6;
/// Temps passe dans le noir, a lire le resultat et l'astuce.
const HOLD: f32 = 2.0;

#[derive(Component, Default)]
struct Curtain {
    elapsed: f32,
    /// La partie est enregistree.
    saved: bool,
    /// La carte, ou l'histoire, est en place derriere le rideau.
    switched: bool,
}

pub struct TransitionPlugin;

impl Plugin for TransitionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Transition), spawn_curtain)
            // Il finit de se lever sur la carte.
            .add_systems(Update, move_curtain);
    }
}

fn spawn_curtain(
    mut commands: Commands,
    game: Res<Game>,
    levels: Res<Levels>,
    time: Res<LevelTime>,
    medals: Res<Medals>,
) {
    let number = game.level;
    let title = tr(
        format!("Niveau {number} terminé !"),
        format!("Level {number} complete!"),
    );
    let (name, hint) = levels
        .get(number + 1)
        .map_or(("", ""), |level| (level.name(), level.hint()));
    let following = format!("{} {name}", tr("À suivre :", "Up next:"));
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
    let big = Medals::summary(medal::count(medals.get(number)), PER_LEVEL);
    commands.spawn((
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
        // On peut deja cliquer sur la carte pendant qu'il se leve.
        Pickable::IGNORE,
        children![
            (label(&title, LARGE, Color::NONE), Pickable::IGNORE),
            (
                label(&time.summary(), MEDIUM, Color::NONE),
                Pickable::IGNORE
            ),
            (label(&gain, MEDIUM, Color::NONE), Pickable::IGNORE),
            (label(&big, MEDIUM, Color::NONE), Pickable::IGNORE),
            (
                label(&following, MEDIUM, Color::NONE),
                Node {
                    margin: UiRect::top(Val::Px(28.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ),
            (label(hint, MEDIUM, Color::NONE), Pickable::IGNORE),
        ],
    ));
}

#[allow(clippy::too_many_arguments)]
fn move_curtain(
    mut commands: Commands,
    time: Res<Time>,
    curtain: Single<(Entity, &mut Curtain, &mut BackgroundColor, &Children)>,
    mut texts: Query<&mut TextColor>,
    game: Res<Game>,
    levels: Res<Levels>,
    story: Res<Story>,
    mut next: ResMut<NextState<AppState>>,
) {
    let (entity, mut curtain, mut background, children) = curtain.into_inner();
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

    if !curtain.saved {
        curtain.saved = true;
        let level = game.level + 1;
        let further = Save::load(&levels).is_none_or(|save| level > save.level);
        if !game.developer && (!game.free || further) {
            let coins = game.coins;
            Save { level, coins }.store();
        }
    }
    // Tout est noir : la suite s'installe sans que ca se voie.
    if elapsed >= FADE + HOLD - 0.1 && !curtain.switched {
        curtain.switched = true;
        // Certains niveaux font avancer l'histoire avant de revoir la carte.
        next.set(if story.is_waiting() {
            AppState::Story
        } else {
            AppState::LevelSelect
        });
    }
    if elapsed >= end {
        commands.entity(entity).despawn();
    }
}
