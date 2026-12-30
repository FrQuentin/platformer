//! La scene de l'ecran titre : le heros court dans le decor, sans montrer
//! le niveau.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Animated, Art, animate, ground, load_art},
    background::{Stroll, scroll_background, show_theme},
    camera::{GameCamera, camera_follow},
    hero::{self, pose},
    hud::Hud,
    level::{LevelEntity, Theme, ground_sprite},
    menu::AppState,
    pet::{TITLE_X, TitlePet},
    physics::TILE,
    shop::Dressed,
    tops::ground_top,
};

/// Vitesse de la promenade, en unites/s.
const SPEED: f32 = 180.0;
/// Demi-largeur du sol en tuiles (couvre aussi les ecrans tres larges).
const HALF_GROUND: i32 = 50;

/// Vrai sur l'accueil, et dans les reglages ouverts depuis l'accueil.
#[derive(Resource, PartialEq)]
pub struct OnTitle(pub bool);

/// Racine de la scene, centree sur la camera.
#[derive(Component)]
struct TitleScene;

#[derive(Component)]
struct TitleGround;

/// Un element d'interface qui flotte doucement de haut en bas.
#[derive(Component)]
pub struct Floating;

pub struct TitlePlugin;

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(OnTitle(true))
            .add_systems(Startup, spawn_title_scene.after(load_art))
            .add_systems(Update, track_title.before(camera_follow))
            .add_systems(
                Update,
                (
                    show_title,
                    show_theme,
                    (stroll, animate, float).run_if(resource_equals(OnTitle(true))),
                )
                    .chain()
                    .after(camera_follow)
                    .before(scroll_background),
            );
    }
}

fn spawn_title_scene(mut commands: Commands, art: Res<Art>) {
    commands
        .spawn((TitleScene, Transform::default(), Visibility::Hidden))
        .with_children(|scene| {
            scene
                .spawn((TitleGround, Transform::default(), Visibility::Inherited))
                .with_children(|scene| {
                    for col in -HALF_GROUND..=HALF_GROUND {
                        // L'herbe, puis la terre.
                        for (kind, y) in [(ground::TOP, 1), (0, 0)] {
                            let mut soil = scene.spawn((
                                ground_sprite(&art, Theme::Meadow, IVec2::new(col, y), kind),
                                Transform::from_xyz(
                                    col as f32 * TILE,
                                    (y as f32 + 0.5) * TILE,
                                    0.0,
                                ),
                            ));
                            if let Some(top) = ground_top(&art, Theme::Meadow, col, kind, false) {
                                soil.with_child(top);
                            }
                        }
                    }
                });
            // Le heros poursuit une gelee, de part et d'autre des boutons.
            scene.spawn((
                Dressed,
                hero::sprite(&art, pose::RUN),
                Anchor(Vec2::new(0.0, -9.0 / (1.5 * TILE))),
                Animated {
                    first: pose::RUN,
                    frames: pose::RUN_FRAMES,
                    fps: 22.0,
                },
                Transform::from_xyz(-230.0, 79.0, 3.0),
            ));
            scene.spawn((
                TitlePet,
                art.pets.sprite(0),
                Transform::from_xyz(TITLE_X, 80.0, 2.9),
                Visibility::Hidden,
            ));
            scene.spawn((
                Sprite {
                    custom_size: Some(Vec2::splat(1.5 * TILE)),
                    ..art.slime.sprite(0)
                },
                Anchor(Vec2::new(0.0, -12.0 / (1.5 * TILE))),
                Animated {
                    first: 0,
                    frames: 2,
                    fps: 8.0,
                },
                Transform::from_xyz(195.0, 76.0, 2.0),
            ));
        });
}

fn track_title(state: Res<State<AppState>>, mut on_title: ResMut<OnTitle>) {
    match state.get() {
        // Derriere l'ecran de chargement, l'accueil se prepare deja.
        AppState::Splash
        | AppState::MainMenu
        | AppState::Welcome
        | AppState::Players
        | AppState::Difficulty
        | AppState::LevelSelect
        | AppState::Shop
        | AppState::Achievements
        | AppState::Podium
        | AppState::Stats
        | AppState::MyLevels => on_title.0 = true,
        #[cfg(any(feature = "steam", test))]
        AppState::Duo => on_title.0 = true,
        // Les reglages et le carnet gardent le fond de l'ecran d'ou l'on vient.
        AppState::Settings | AppState::Memoir => {}
        _ => on_title.0 = false,
    }
}

/// Montre soit la scene de titre, soit le niveau et son compteur.
fn show_title(
    on_title: Res<OnTitle>,
    state: Res<State<AppState>>,
    mut scene: Query<&mut Visibility, With<TitleScene>>,
    mut game: Query<&mut Visibility, (With<LevelEntity>, Without<TitleScene>)>,
    mut hud: Query<&mut Visibility, (With<Hud>, Without<LevelEntity>, Without<TitleScene>)>,
) {
    let visible = |yes: bool| {
        if yes {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for mut visibility in &mut scene {
        visibility.set_if_neq(visible(on_title.0));
    }
    // A chaque image : le niveau est recree quand on revient a l'accueil.
    for mut visibility in &mut game {
        visibility.set_if_neq(visible(!on_title.0));
    }
    let playing = !on_title.0 && *state.get() != AppState::Editor;
    for mut visibility in &mut hud {
        visibility.set_if_neq(visible(playing));
    }
}

/// La camera ne bouge pas : c'est le sol et le decor qui defilent.
fn stroll(
    time: Res<Time>,
    mut stroll: ResMut<Stroll>,
    camera: Single<&Transform, With<GameCamera>>,
    mut scene: Single<&mut Transform, (With<TitleScene>, Without<GameCamera>)>,
    mut ground: Single<
        &mut Transform,
        (With<TitleGround>, Without<TitleScene>, Without<GameCamera>),
    >,
) {
    stroll.0 += SPEED * time.delta_secs();
    scene.translation.x = camera.translation.x;
    // Le motif revient toutes les quatre cases : ce retour ne se voit pas.
    ground.translation.x = -stroll.0.rem_euclid(4.0 * TILE);
}

fn float(time: Res<Time>, mut nodes: Query<&mut UiTransform, With<Floating>>) {
    for mut transform in &mut nodes {
        let y = (time.elapsed_secs() * 2.0).sin() * 6.0;
        transform.translation = Val2::px(0.0, y.round());
    }
}
