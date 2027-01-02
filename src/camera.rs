//! Camera qui suit le joueur.

use bevy::{
    camera::{ScalingMode, visibility::RenderLayers},
    prelude::*,
};

use crate::{
    level::{DEPTH, HEIGHT, Level},
    menu::AppState,
    physics::TILE,
    player::Player,
    puddle::UNSEEN,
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

/// De combien elle regarde devant lui quand il court.
const AHEAD: f32 = 3.0 * TILE;
/// Plus lent que ca, il est presque a l'arret : elle ne bouge plus.
const AHEAD_SPEED: f32 = 60.0;
/// Un petit pas en arriere ne la retourne pas : il doit y courir ce temps-la.
const AHEAD_WAIT: f32 = 0.25;
/// Plus c'est grand, plus elle glisse vite de l'autre cote.
const AHEAD_PACE: f32 = 3.2;
/// Plus loin que ca en une image, c'est un tuyau ou un point de passage.
const AHEAD_CUT: f32 = 3.0 * TILE;

/// Le regard de la camera, un peu devant le heros.
#[derive(Default)]
pub struct Ahead {
    /// Ou etait le heros a l'image d'avant.
    last: Option<f32>,
    /// Le cote ou il court, et depuis combien de temps.
    side: f32,
    since: f32,
    /// Le cote regarde : 0 au depart, puis -1 ou 1.
    looks: f32,
    shift: f32,
    speed: f32,
}

impl Ahead {
    /// Le decalage pour cette image. `still` : on garde le meme cote, par
    /// exemple quand il se balance a une corde.
    fn follow(&mut self, hero: f32, still: bool, dt: f32) -> f32 {
        let moved = hero - self.last.unwrap_or(hero);
        if self.last.is_none() || moved.abs() > AHEAD_CUT {
            *self = Self {
                last: Some(hero),
                ..default()
            };
            return 0.0;
        }
        self.last = Some(hero);
        if dt <= 0.0 {
            return self.shift;
        }
        let side = if still || moved.abs() < AHEAD_SPEED * dt {
            0.0
        } else {
            moved.signum()
        };
        self.since = if side == self.side {
            self.since + dt
        } else {
            0.0
        };
        self.side = side;
        if side != 0.0 && self.since >= AHEAD_WAIT {
            self.looks = side;
        }
        // Un ressort amorti : elle part et s'arrete en douceur, sans depasser.
        let gap = self.shift - self.looks * AHEAD;
        let push = (self.speed + AHEAD_PACE * gap) * dt;
        let fade = (-AHEAD_PACE * dt).exp();
        self.speed = (self.speed - AHEAD_PACE * push) * fade;
        self.shift = self.looks * AHEAD + (gap + push) * fade;
        self.shift
    }
}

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
        RenderLayers::from_layers(&[0, UNSEEN]),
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
    mut ahead: Local<Ahead>,
    on_title: Res<OnTitle>,
    screen: Option<Res<State<AppState>>>,
    level: Res<Level>,
    level_time: Res<LevelTime>,
    hero: Single<(&Transform, &Player)>,
    camera: Single<(&mut Transform, &mut Projection), (With<GameCamera>, Without<Player>)>,
) {
    let (player, state) = *hero;
    let (mut transform, mut projection) = camera.into_inner();
    let Projection::Orthographic(ortho) = &mut *projection else {
        return;
    };
    // Le heros est peut-etre reste dans un trou ou face a un boss : la scene
    // de titre, elle, veut toujours la meme vue.
    if on_title.0 {
        (*lock, *lift, shake.0) = (0.0, 0.0, 0.0);
        *ahead = Ahead::default();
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
    // Derriere le menu de pause, rien ne glisse.
    let paused = screen.is_some_and(|screen| *screen.get() == AppState::Paused);
    let dt = if paused { 0.0 } else { time.delta_secs() };
    let still = state.is_hanging() || state.death.is_some();
    let shift = ahead.follow(player.translation.x, still, dt);
    let mut x = player.translation.x + shift;
    // Le bateau tangue doucement.
    let mut roll = 0.0;
    if let Some(scroll) = &level.scroll {
        // Le boss battu, elle suit le heros jusqu'au drapeau. Dans la cale aussi.
        let free =
            arena.is_some_and(|boss| boss.is_beaten()) || level.is_dark(player.translation.x);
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

    /// Elle glisse devant lui quand il court, sans a-coup, et reste la quand
    /// il s'arrete.
    #[test]
    fn it_looks_where_he_runs() {
        const DT: f32 = 1.0 / 60.0;
        let mut ahead = Ahead::default();
        let mut hero = 1000.0;
        let mut run = |ahead: &mut Ahead, speed: f32, seconds: f32| {
            let mut before = ahead.shift;
            for _ in 0..(seconds / DT) as usize {
                hero += speed * DT;
                let shift = ahead.follow(hero, false, DT);
                assert!((shift - before).abs() < 5.0, "{before} -> {shift}");
                assert!(shift.abs() <= AHEAD + 0.1, "{shift}");
                before = shift;
            }
            before
        };
        assert_eq!(run(&mut ahead, 0.0, 1.0), 0.0);
        assert!((run(&mut ahead, 200.0, 3.0) - AHEAD).abs() < 1.0);
        assert!((run(&mut ahead, 0.0, 2.0) - AHEAD).abs() < 1.0);
        // Un petit pas en arriere ne la fait pas bouger.
        assert!((run(&mut ahead, -200.0, 0.2) - AHEAD).abs() < 1.0);
        run(&mut ahead, 0.0, 0.5);
        assert!((run(&mut ahead, -200.0, 3.0) + AHEAD).abs() < 1.0);
        // Il ressort d'un tuyau, plus loin : elle repart de lui.
        assert_eq!(ahead.follow(9000.0, false, DT), 0.0);
    }

    /// Le meme regard a 30 et a 144 images par seconde.
    #[test]
    fn it_looks_ahead_at_any_frame_rate() {
        let [slow, fast] = [30.0, 144.0].map(|rate: f32| {
            let mut ahead = Ahead::default();
            let frames = 0..=rate as usize;
            let shifts = frames.map(|i| ahead.follow(200.0 * i as f32 / rate, false, 1.0 / rate));
            shifts.last().unwrap()
        });
        assert!((slow - fast).abs() < 5.0, "{slow} {fast}");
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
