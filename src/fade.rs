//! Le meme fondu entre tous les ecrans : la nuit tombe, l'ecran change dans le
//! noir, puis elle se leve. Personne ne l'appelle : il retient chaque
//! changement d'`AppState` le temps qu'il faut.

use bevy::{ecs::message::Messages, picking::PickingSystems, prelude::*};

use crate::{
    gallery::Gallery,
    gamepad::{Pad, read_pads},
    level::spawn_level,
    menu::{Action, AppState},
};

/// La nuit tombe, puis se leve, en secondes.
const FALL: f32 = 0.16;
const LIFT: f32 = 0.26;
/// Au plus, ce que les images du nouvel ecran peuvent faire durer le noir.
const PATIENCE: f32 = 2.0;
/// La meme nuit que dans l'histoire.
const NIGHT: Color = Color::srgb(0.05, 0.04, 0.08);

/// Comment on passe d'un ecran a un autre.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    /// D'un coup : l'ecran suivant a deja son voile, ou c'est le meme.
    Cut,
    /// La pause se referme : son voile se leve sur le niveau, deja reparti.
    Lift,
    Fade,
}

/// `new_level` : on entre dans un niveau, au lieu d'y revenir.
fn way(from: &AppState, to: &AppState, new_level: bool) -> Way {
    use AppState::*;
    match (from, to) {
        _ if from == to => Way::Cut,
        // Ceux-la ont leur propre fondu (voir splash.rs et transition.rs).
        (Splash | Transition, _) | (_, Transition) => Way::Cut,
        // Un voile descend sur le niveau, qu'on devine derriere.
        (Playing, Paused | Lost | Welcome) => Way::Cut,
        // Deux onglets du meme ecran.
        (Achievements, Podium) | (Podium, Achievements) => Way::Cut,
        (Paused, Playing) if !new_level => Way::Lift,
        _ => Way::Fade,
    }
}

#[derive(Resource, Default, Debug, PartialEq)]
pub enum Night {
    #[default]
    Gone,
    /// Vers cet ecran, depuis ce temps.
    Falling(AppState, f32),
    /// Depuis ce temps, en partant de cette obscurite.
    Lifting(f32, f32),
}

impl Night {
    /// De 0, le jour, a 1, le noir complet.
    fn darkness(&self) -> f32 {
        let part = match self {
            Self::Gone => 0.0,
            Self::Falling(_, age) => age / FALL,
            Self::Lifting(age, from) => from * (1.0 - age / LIFT),
        };
        part.clamp(0.0, 1.0)
    }
}

/// L'ecran s'en va : ce que ses boutons ou le jeu demandent ne compte plus.
pub fn is_leaving(night: Res<Night>) -> bool {
    matches!(*night, Night::Falling(..))
}

/// Le niveau a installer en arrivant dans `Playing`.
#[derive(Resource)]
struct NewLevel;

/// Commence le niveau de `Game`. Il apparait une fois l'ecran d'avant cache.
pub fn start_level(commands: &mut Commands, next: &mut NextState<AppState>) {
    commands.insert_resource(NewLevel);
    next.set(AppState::Playing);
}

#[derive(Component)]
struct Curtain;

pub struct FadePlugin;

impl Plugin for FadePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Night>()
            .add_systems(Startup, spawn_curtain)
            // Juste avant que Bevy ne change d'etat, et apres les clics.
            .add_systems(
                PreUpdate,
                (hold, draw)
                    .chain()
                    .after(read_pads)
                    .after(PickingSystems::Last),
            )
            .add_systems(
                OnEnter(AppState::Playing),
                (spawn_level, |mut commands: Commands| {
                    commands.remove_resource::<NewLevel>();
                })
                    .chain()
                    .run_if(resource_exists::<NewLevel>),
            );
    }
}

fn spawn_curtain(mut commands: Commands) {
    commands.spawn((
        Curtain,
        // Devant les menus, derriere les succes et le menu de debug.
        GlobalZIndex(15),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::NONE),
        Visibility::Hidden,
        // On peut deja cliquer pendant qu'il se leve.
        Pickable::IGNORE,
    ));
}

/// Retient le changement d'ecran jusqu'a ce que tout soit noir.
#[allow(clippy::too_many_arguments)]
fn hold(
    time: Res<Time<Real>>,
    state: Res<State<AppState>>,
    new_level: Option<Res<NewLevel>>,
    mut night: ResMut<Night>,
    mut next: ResMut<NextState<AppState>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut pad: ResMut<Pad>,
    mut actions: ResMut<Messages<Action>>,
    (assets, mut gallery): (Option<Res<AssetServer>>, ResMut<Gallery>),
) {
    // Un ecran long a installer ne fait pas sauter le fondu.
    let dt = time.delta_secs().min(1.0 / 30.0);
    match &mut *night {
        Night::Falling(_, age) | Night::Lifting(age, _) => *age += dt,
        Night::Gone => {}
    }
    if let Night::Falling(to, age) = &*night {
        // Plus rien ne repond : un second appui viserait l'ecran suivant.
        keys.clear();
        mouse.clear();
        pad.release();
        actions.clear();
        let ready = assets.is_none_or(|assets| {
            gallery.open(to, &assets);
            gallery.is_ready(&assets)
        });
        if *age >= FALL && (ready || *age >= FALL + PATIENCE) {
            next.set(to.clone());
            *night = Night::Lifting(0.0, 1.0);
        } else {
            *next = NextState::Unchanged;
        }
        return;
    }
    if let NextState::Pending(to) | NextState::PendingIfDifferent(to) = &*next {
        match way(state.get(), to, new_level.is_some()) {
            Way::Cut => {}
            Way::Lift => *night = Night::Lifting(0.0, 0.86),
            Way::Fade => {
                // S'il n'a pas fini de se lever, il redescend de la ou il est.
                *night = Night::Falling(to.clone(), night.darkness() * FALL);
                *next = NextState::Unchanged;
                actions.clear();
            }
        }
    }
    if matches!(*night, Night::Lifting(age, _) if age >= LIFT) {
        *night = Night::Gone;
    }
}

fn draw(
    night: Res<Night>,
    curtain: Single<(&mut BackgroundColor, &mut Visibility), With<Curtain>>,
) {
    let (mut color, mut visibility) = curtain.into_inner();
    let dark = night.darkness();
    // Doux au depart comme a l'arrivee.
    let alpha = dark * dark * (3.0 - 2.0 * dark);
    color.set_if_neq(BackgroundColor(NIGHT.with_alpha(alpha)));
    visibility.set_if_neq(if alpha > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use std::time::Duration;

    /// Un jeu sans fenetre, avec seulement les ecrans et le fondu.
    fn game(state: AppState) -> App {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .insert_state(state)
            .init_resource::<Time<Real>>()
            .init_resource::<Night>()
            .init_resource::<Gallery>()
            .init_resource::<Pad>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_message::<Action>()
            .add_systems(PreUpdate, hold);
        app.update();
        app
    }

    fn frame(app: &mut App) -> (AppState, f32) {
        let mut time = app.world_mut().resource_mut::<Time<Real>>();
        time.advance_by(Duration::from_millis(16));
        app.update();
        let state = app.world().resource::<State<AppState>>().get().clone();
        (state, app.world().resource::<Night>().darkness())
    }

    fn go(app: &mut App, to: AppState) {
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(to);
    }

    #[test]
    fn screens_change_in_the_dark() {
        let mut app = game(AppState::MainMenu);
        go(&mut app, AppState::Shop);
        let mut last = 0.0;
        let mut changed = false;
        for _ in 0..60 {
            let (state, dark) = frame(&mut app);
            if state == AppState::Shop && !changed {
                changed = true;
                assert_eq!(dark, 1.0);
            }
            // Ni eclair, ni saut.
            assert!(
                changed && dark == 1.0 || (dark - last).abs() < 0.25,
                "{last} {dark}"
            );
            last = dark;
        }
        assert!(changed && last == 0.0);
    }

    /// Pendant que la nuit tombe, on ne peut plus rien demander d'autre.
    #[test]
    fn a_second_press_does_nothing() {
        let mut app = game(AppState::MainMenu);
        go(&mut app, AppState::Shop);
        frame(&mut app);
        go(&mut app, AppState::Stats);
        app.world_mut().write_message(Action::Quit);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Enter);
        frame(&mut app);
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(!keys.just_pressed(KeyCode::Enter));
        assert!(app.world().resource::<Messages<Action>>().is_empty());
        let states: Vec<_> = (0..60).map(|_| frame(&mut app).0).collect();
        assert!(!states.contains(&AppState::Stats));
        assert_eq!(states.last(), Some(&AppState::Shop));
    }

    /// Un retour tout de suite apres : le noir revient sans sauter.
    #[test]
    fn turning_back_is_smooth() {
        let mut app = game(AppState::MainMenu);
        go(&mut app, AppState::Shop);
        while frame(&mut app).0 != AppState::Shop {}
        (0..6).for_each(|_| _ = frame(&mut app));
        let before = app.world().resource::<Night>().darkness();
        go(&mut app, AppState::MainMenu);
        let (state, after) = frame(&mut app);
        assert!(state == AppState::Shop && (0.2..0.95).contains(&before));
        assert!((after - before).abs() < 0.15, "{before} {after}");
        (0..60).for_each(|_| _ = frame(&mut app));
        assert_eq!(frame(&mut app), (AppState::MainMenu, 0.0));
    }

    /// Le jeu n'attend jamais : ni pour la pause, ni pour y revenir.
    #[test]
    fn the_game_never_waits() {
        for (from, to, dark) in [
            (AppState::Playing, AppState::Paused, 0.0),
            (AppState::Playing, AppState::Lost, 0.0),
            (AppState::Achievements, AppState::Podium, 0.0),
            (AppState::Paused, AppState::Playing, 0.86),
        ] {
            let mut app = game(from);
            go(&mut app, to.clone());
            assert_eq!(frame(&mut app), (to, dark));
        }
        // Mais recommencer le niveau le remplace dans le noir.
        assert_eq!(way(&AppState::Paused, &AppState::Playing, true), Way::Fade);
    }
}
