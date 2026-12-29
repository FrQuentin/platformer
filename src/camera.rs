//! Camera qui suit le joueur.

use bevy::{camera::ScalingMode, prelude::*};

use crate::{
    level::{DEPTH, HEIGHT, Level},
    physics::TILE,
    player::Player,
    settings::Settings,
    times::LevelTime,
    title::OnTitle,
};

/// Hauteur visible = hauteur du niveau, quelle que soit la fenetre.
const VIEW: f32 = HEIGHT as f32 * TILE;

/// Au-dessus de cette hauteur, la camera monte avec le heros dans une tour.
const LIFT_FROM: f32 = 0.5 * VIEW;
/// En plein air, plus tard : elle garde le sol a l'ecran pour un simple saut.
const SKY_FROM: f32 = 0.6 * VIEW;
const LIFT_PACE: f32 = 7.0;

/// La hauteur visible pour que l'arene, de largeur `width`, tienne a l'ecran
/// avec ses grilles. `aspect` : largeur de l'ecran / hauteur.
fn arena_view(width: f32, aspect: f32) -> f32 {
    ((width + 2.0 * TILE) / aspect).max(VIEW)
}

/// La largeur visible.
pub fn view_width(projection: &Projection) -> f32 {
    match projection {
        Projection::Orthographic(ortho) => VIEW * ortho.area.width() / ortho.area.height(),
        _ => 0.0,
    }
}

/// La camera qui filme le jeu. Une autre peut afficher son image (graphics.rs).
#[derive(Component)]
pub struct GameCamera;

pub fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        GameCamera,
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: VIEW,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_xyz(0.0, VIEW / 2.0, 0.0),
    ));
}

/// Secousse de la camera, en temps restant.
#[derive(Resource, Default)]
pub struct Shake(pub f32);

pub const SHAKE_TIME: f32 = 0.18;

#[allow(clippy::too_many_arguments)]
pub fn camera_follow(
    time: Res<Time>,
    settings: Res<Settings>,
    mut shake: ResMut<Shake>,
    mut lock: Local<f32>,
    mut lift: Local<f32>,
    mut edge: Local<f32>,
    on_title: Res<OnTitle>,
    level: Res<Level>,
    level_time: Res<LevelTime>,
    player: Single<&Transform, With<Player>>,
    camera: Single<(&mut Transform, &mut Projection), (With<GameCamera>, Without<Player>)>,
) {
    let (mut transform, mut projection) = camera.into_inner();
    let Projection::Orthographic(ortho) = &mut *projection else {
        return;
    };
    // Le heros est peut-etre reste dans un trou ou face a un boss : la scene
    // de titre, elle, veut toujours la meme vue.
    if on_title.0 {
        (*lock, *lift, shake.0) = (0.0, 0.0, 0.0);
        ortho.scaling_mode = ScalingMode::FixedVertical {
            viewport_height: VIEW,
        };
        transform.translation.y = VIEW / 2.0;
        return;
    }
    // Pendant un combat, elle glisse vers le milieu de l'arene.
    let arena = level.boss.as_ref();
    let fighting = arena.is_some_and(|boss| boss.is_fighting());
    let change = time.delta_secs() * if fighting { 1.2 } else { -1.2 };
    *lock = (*lock + change).clamp(0.0, 1.0);
    let middle = arena.map_or(0.0, |boss| boss.center());
    // Loin de l'arene (il vient de mourir), on revient tout de suite.
    if (player.translation.x - middle).abs() > 20.0 * TILE {
        *lock = 0.0;
    }
    let smooth = *lock * *lock * (3.0 - 2.0 * *lock);
    // Sur un ecran peu large, elle recule pour montrer les deux grilles.
    let aspect = ortho.area.width() / ortho.area.height();
    let wanted = arena.map_or(VIEW, |boss| arena_view(boss.width(), aspect));
    let view = VIEW.lerp(wanted, smooth);
    ortho.scaling_mode = ScalingMode::FixedVertical {
        viewport_height: view,
    };
    // La camera ne sort pas du niveau.
    let half = view * aspect / 2.0;
    let (left, wanted) = level.bounds(player.translation.x);
    // Le mur de la taniere s'ouvre : elle glisse, au lieu de sauter.
    let gap = wanted - *edge;
    *edge = if gap.abs() > 2.0 * VIEW {
        wanted
    } else {
        *edge + gap * (1.0 - (-LIFT_PACE * time.delta_secs()).exp())
    };
    let right = *edge;
    let min = left + half;
    let max = (right - half).max(min);
    let mut x = player.translation.x;
    // Le bateau tangue doucement.
    let mut roll = 0.0;
    if let Some(scroll) = &level.scroll {
        // Le boss battu, elle suit le heros jusqu'au drapeau. Dans la cale aussi.
        let free = arena.is_some_and(|boss| boss.is_beaten()) || level.is_dark(x);
        if !free {
            x = scroll.left(level_time.seconds()) + half;
        }
        roll = 3.0 * (level_time.seconds() * 1.1).sin();
    }
    transform.translation.x = x.lerp(middle, smooth).clamp(min, max);
    // Dans un trou, elle descend plus vite que lui : on voit ou il tombe.
    // Dans la mer, elle le suit plus calmement.
    let pace = if level.is_bathing(player.translation.x) {
        1.2
    } else {
        2.0
    };
    let dive = ((player.translation.y - 2.0 * TILE) * pace).clamp(-DEPTH as f32 * TILE, 0.0);
    // Dans une tour, elle monte avec lui ; tout en haut d'un niveau aussi, sinon
    // les compteurs cacheraient ce qui l'attend.
    let top = level.headroom(player.translation.x);
    let column = (player.translation.x / TILE).max(0.0) as usize;
    let sky = level.skies.get(column) == Some(&true);
    let from = if sky { SKY_FROM } else { LIFT_FROM };
    let wanted = (player.translation.y - from).clamp(0.0, top);
    let gap = wanted - *lift;
    *lift = if gap.abs() > VIEW {
        wanted // il est reparti d'un point de passage
    } else {
        *lift + gap * (1.0 - (-LIFT_PACE * time.delta_secs()).exp())
    };
    shake.0 = (shake.0 - time.delta_secs()).max(0.0);
    let strength = 7.0 * f32::from(settings.shake) / 100.0;
    let jolt = (shake.0 * 90.0).sin() * strength * shake.0 / SHAKE_TIME;
    // Le haut de l'ecran reste en haut du niveau : on voit plus de sol.
    transform.translation.y = VIEW - view / 2.0 + *lift + dive + jolt.round() + roll;
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::{item::Item, level::Levels};

    /// Quitter le niveau du fond d'un trou ne decale pas l'ecran titre.
    #[test]
    fn the_title_ignores_where_the_hero_is() {
        let mut world = World::new();
        world.insert_resource(Level::new(Levels::load().get(1).unwrap()));
        world.insert_resource(OnTitle(false));
        world.init_resource::<Time>();
        world.init_resource::<Shake>();
        world.insert_resource(Settings::default());
        world.init_resource::<LevelTime>();
        world.spawn((Player::default(), Transform::from_xyz(400.0, -100.0, 0.0)));
        world.run_system_once(spawn_camera).unwrap();
        let mut look = |on_title| {
            world.insert_resource(OnTitle(on_title));
            world.run_system_once(camera_follow).unwrap();
            let mut camera = world.query_filtered::<&Transform, With<GameCamera>>();
            camera.single(&world).unwrap().translation.y
        };
        assert!(look(false) < 0.0);
        assert_eq!(look(true), VIEW / 2.0);
    }

    /// En haut de chaque tour, on voit le heros et rien au-dessus du plafond.
    #[test]
    fn it_climbs_the_towers() {
        let levels = Levels::load();
        let mut towers = 0;
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            let checkpoints = level.items.iter().map(|(item, place)| (*item, *place));
            let high =
                checkpoints.filter(|(item, place)| *item == Item::Checkpoint && place.y > VIEW);
            let places: Vec<_> = high.map(|(_, place)| place).collect();
            let height = level.height as f32 * TILE;
            let mut world = World::new();
            world.insert_resource(level);
            world.insert_resource(OnTitle(false));
            // Le temps de monter jusqu'a lui.
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs(5));
            world.insert_resource(time);
            world.init_resource::<Shake>();
            world.insert_resource(Settings::default());
            world.init_resource::<LevelTime>();
            world.run_system_once(spawn_camera).unwrap();
            for place in places {
                let hero = (
                    Player::default(),
                    Transform::from_translation(place.extend(0.0)),
                );
                let hero = world.spawn(hero).id();
                world.run_system_once(camera_follow).unwrap();
                world.despawn(hero);
                let mut camera = world.query_filtered::<&Transform, With<GameCamera>>();
                let y = camera.single(&world).unwrap().translation.y;
                assert!(
                    (y - place.y).abs() < VIEW / 2.0 - TILE,
                    "niveau {number} : {y}"
                );
                assert!(y + VIEW / 2.0 <= height, "niveau {number} : {y}");
                towers += 1;
            }
        }
        assert!(towers >= 8, "{towers}");
    }

    #[test]
    fn both_gates_are_always_visible() {
        let arena = 24.0 * TILE;
        // 16:9 n'a pas besoin de reculer.
        assert_eq!(arena_view(arena, 16.0 / 9.0), VIEW);
        for aspect in [2880.0 / 1864.0, 16.0 / 10.0, 4.0 / 3.0, 1.0] {
            let width = arena_view(arena, aspect) * aspect;
            assert!(width >= arena + 2.0 * TILE - 0.1, "{aspect} : {width}");
        }
    }
}
