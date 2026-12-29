//! Le passage d'un niveau fini a la carte (ou a l'histoire) : un voile sombre,
//! l'ecran de fin de niveau (voir results.rs), puis un fondu.

use bevy::prelude::*;

use crate::{
    game::Game,
    gamepad::Pad,
    level::{Levels, SECRET},
    menu::AppState,
    physics::step,
    results::{self, Celebration, Clock, LEAVE, READY},
    save::Save,
    story::Story,
    times::BestTimes,
};

/// Duree du fondu, dans chaque sens.
const FADE: f32 = 0.5;
/// Pendant l'ecran de fin, le niveau se devine encore derriere.
const VEIL: f32 = 0.86;
/// Pour ne rien passer en appuyant encore sur saut.
const PATIENCE: f32 = 0.5;

#[derive(Component, Default)]
struct Curtain {
    /// La partie est enregistree.
    saved: bool,
    /// La carte, ou l'histoire, est en place derriere le rideau, depuis ce
    /// temps.
    switched: Option<f32>,
}

pub struct TransitionPlugin;

impl Plugin for TransitionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Transition), spawn_curtain)
            // Il finit de se lever sur la carte.
            .add_systems(
                Update,
                (results::fill, move_curtain, results::play, results::dance).chain(),
            );
    }
}

fn spawn_curtain(mut commands: Commands) {
    commands.spawn((
        Curtain::default(),
        Clock::default(),
        Celebration,
        // Devant tout, compteur compris.
        GlobalZIndex(10),
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(Color::NONE),
        // On peut deja cliquer sur la carte pendant qu'il se leve.
        Pickable::IGNORE,
    ));
}

/// L'opacite du voile.
fn darkness(now: f32, leaving: Option<f32>, switched: Option<f32>) -> f32 {
    match (leaving, switched) {
        (_, Some(age)) => 1.0 - (age / FADE).min(1.0),
        (Some(age), _) => VEIL + (1.0 - VEIL) * (age / LEAVE).min(1.0),
        _ => VEIL * (now / FADE).min(1.0),
    }
}

#[allow(clippy::too_many_arguments)]
fn move_curtain(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pad: Res<Pad>,
    curtain: Single<(Entity, &mut Curtain, &mut Clock, &mut BackgroundColor)>,
    game: Res<Game>,
    (levels, best): (Res<Levels>, Res<BestTimes>),
    story: Res<Story>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
) {
    let (entity, mut curtain, mut clock, mut background) = curtain.into_inner();
    // Le menu de debug est parti ailleurs.
    if curtain.switched.is_none() && *state.get() != AppState::Transition {
        commands.entity(entity).despawn();
        return;
    }
    let dt = step(&time);
    clock.now += dt;
    if let Some(age) = &mut clock.leaving {
        *age += dt;
    }
    if let Some(age) = &mut curtain.switched {
        *age += dt;
    }
    background.0 = Color::srgba(
        0.05,
        0.04,
        0.08,
        darkness(clock.now, clock.leaving, curtain.switched),
    );

    if !curtain.saved {
        curtain.saved = true;
        let level = game.level + 1;
        // Sans partie, rejouer un niveau n'en commence pas une nouvelle.
        let further = match Save::load(&levels) {
            Some(save) => level > save.level,
            None => !best.is_finished(level),
        };
        // Apres le dernier niveau, il n'y a plus rien a continuer ; et les
        // niveaux secrets ne font pas partie de l'aventure.
        let goes_on = level < SECRET && levels.get(level).is_some();
        if goes_on && !game.debugged && (!game.free || further) {
            let coins = game.coins;
            Save { level, coins }.store();
        }
    }

    // Un premier appui montre tout, le suivant s'en va.
    let pressed = keys.any_just_pressed([KeyCode::Enter, KeyCode::Space, KeyCode::Escape])
        || mouse.just_pressed(MouseButton::Left)
        || pad.confirm
        || pad.pause;
    if pressed && clock.now > PATIENCE && clock.leaving.is_none() {
        if clock.now < READY {
            (clock.now, clock.hurried) = (READY, true);
        } else {
            clock.leaving = Some(0.0);
        }
    }
    // Tout est noir : la suite s'installe sans que ca se voie.
    if clock.leaving.is_some_and(|age| age >= LEAVE + 0.05) && curtain.switched.is_none() {
        curtain.switched = Some(0.0);
        commands.entity(entity).despawn_children();
        // Certains niveaux font avancer l'histoire avant de revoir la carte.
        next.set(if story.is_waiting() {
            AppState::Story
        } else {
            AppState::LevelSelect
        });
    }
    if curtain.switched.is_some_and(|age| age >= FADE) {
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pas d'eclair entre deux etapes, et tout est cache au changement d'ecran.
    #[test]
    fn the_veil_never_jumps() {
        assert_eq!(darkness(0.0, None, None), 0.0);
        assert_eq!(
            darkness(READY, None, None),
            darkness(READY, Some(0.0), None)
        );
        assert_eq!(darkness(READY, Some(LEAVE), None), 1.0);
        assert_eq!(darkness(READY, Some(1.0), Some(0.0)), 1.0);
        assert_eq!(darkness(READY, Some(1.0), Some(FADE)), 0.0);
    }
}
