//! Decor en parallaxe : plus un calque est loin, moins il defile.
//! Les images viennent de generate_background.py.

use bevy::{camera::ScalingMode, prelude::*};

use crate::{
    camera::GameCamera,
    game::Game,
    level::{HEIGHT, Levels, Theme},
    physics::TILE,
    title::OnTitle,
};

/// Taille affichee d'un calque (512x240 pixels, affiches en double).
const LAYER: Vec2 = Vec2::new(1024.0, HEIGHT as f32 * TILE);
/// Le paysage descend moins vite qu'il ne defile sur les cotes : il en reste
/// toujours un peu.
const SINK: f32 = 0.45;
/// Assez de copies cote a cote pour couvrir aussi les ecrans tres larges.
const COPIES: i32 = 4;

/// (ambiance, image, profondeur, defilement par rapport au niveau, vent en unites/s)
const LAYERS: [(Theme, &str, f32, f32, f32); 6] = [
    (Theme::Meadow, "background/clouds.png", -80.0, 0.10, 6.0),
    (Theme::Meadow, "background/mountains.png", -70.0, 0.20, 0.0),
    (Theme::Meadow, "background/hills.png", -60.0, 0.35, 0.0),
    (Theme::Meadow, "background/forest.png", -50.0, 0.55, 0.0),
    (Theme::Cave, "background/cave_far.png", -70.0, 0.20, 0.0),
    (Theme::Cave, "background/cave_near.png", -50.0, 0.45, 0.0),
];

/// Distance parcourue sur l'ecran titre, ou la camera ne bouge pas.
#[derive(Resource, Default)]
pub struct Stroll(pub f32);

/// Un element du decor, place par rapport a la camera.
#[derive(Component)]
pub struct Parallax {
    /// 0 = immobile a l'ecran, 1 = avance comme le niveau.
    speed: f32,
    wind: f32,
    /// Position a l'ecran quand rien n'a defile.
    offset: Vec2,
    /// Se repete a l'infini (sinon l'element est unique).
    looping: bool,
}

pub fn spawn_background(mut commands: Commands, assets: Res<AssetServer>) {
    let mut spawn = |theme: Theme, path: String, size: Vec2, z: f32, parallax: Parallax| {
        commands.spawn((
            theme,
            parallax,
            Sprite {
                custom_size: Some(size),
                ..Sprite::from_image(assets.load(path))
            },
            Transform::from_xyz(0.0, 0.0, z),
        ));
    };

    let fixed = |speed: f32, offset: Vec2| Parallax {
        speed,
        wind: 0.0,
        offset,
        looping: false,
    };
    let sky_size = Vec2::new(LAYER.x * COPIES as f32, LAYER.y);
    for (theme, path) in [
        (Theme::Meadow, "background/sky.png"),
        (Theme::Cave, "background/cave_wall.png"),
    ] {
        spawn(theme, path.into(), sky_size, -100.0, fixed(0.0, Vec2::ZERO));
    }
    spawn(
        Theme::Meadow,
        "background/sun.png".into(),
        Vec2::splat(192.0),
        -90.0,
        fixed(0.04, Vec2::new(270.0, 130.0)),
    );

    // Les autres dimensions ont toutes les memes quatre images.
    let mut layers = LAYERS
        .map(|(a, path, b, c, d)| (a, path.to_string(), b, c, d))
        .to_vec();
    for (theme, name) in Theme::DIMENSIONS {
        let path = |part: &str| format!("background/{name}_{part}.png");
        spawn(theme, path("sky"), sky_size, -100.0, fixed(0.0, Vec2::ZERO));
        let orb = fixed(0.04, Vec2::new(270.0, 130.0));
        spawn(theme, path("orb"), Vec2::splat(192.0), -90.0, orb);
        // Les nuages bougent tout seuls.
        let wind = if theme == Theme::Clouds { 8.0 } else { 0.0 };
        layers.push((theme, path("far"), -70.0, 0.20, wind));
        layers.push((theme, path("near"), -50.0, 0.45, wind));
    }

    for (theme, path, z, speed, wind) in layers {
        for copy in 0..COPIES {
            let parallax = Parallax {
                speed,
                wind,
                offset: Vec2::new((copy - 1) as f32 * LAYER.x, 0.0),
                looping: true,
            };
            spawn(theme, path.clone(), LAYER, z, parallax);
        }
    }
}

/// N'affiche que le decor du niveau en cours (l'ecran titre est dehors).
pub fn show_theme(
    on_title: Res<OnTitle>,
    game: Res<Game>,
    levels: Res<Levels>,
    mut layers: Query<(&Theme, &mut Visibility)>,
) {
    let current = match levels.get(game.level) {
        Some(level) if !on_title.0 => level.theme,
        _ => Theme::Meadow,
    };
    for (theme, mut visibility) in &mut layers {
        visibility.set_if_neq(if *theme == current {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// A lancer apres `camera_follow`, sinon le decor a une image de retard.
pub fn scroll_background(
    time: Res<Time>,
    stroll: Res<Stroll>,
    camera: Single<(&Transform, &Projection), With<GameCamera>>,
    mut layers: Query<(&Theme, &Parallax, &mut Transform), Without<GameCamera>>,
) {
    let (camera, projection) = camera.into_inner();
    // Si la camera recule, le decor grandit pour couvrir tout l'ecran.
    let zoom = match projection {
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical { viewport_height },
            ..
        }) => viewport_height / LAYER.y,
        _ => 1.0,
    };
    let camera = camera.translation.truncate();
    // En haut d'une tour, le paysage descend. Pas dans une grotte : ses images
    // vont jusqu'en haut.
    let lift = (camera.y - LAYER.y / 2.0).max(0.0);
    for (theme, parallax, mut transform) in &mut layers {
        let mut scroll = camera.x * parallax.speed + time.elapsed_secs() * parallax.wind;
        if parallax.looping {
            // Pas pour le soleil : il finirait par sortir de l'ecran.
            scroll = (scroll + stroll.0 * parallax.speed).rem_euclid(LAYER.x);
        }
        transform.translation.x = camera.x + (parallax.offset.x - scroll) * zoom;
        let sink = if *theme == Theme::Cave {
            0.0
        } else {
            lift * parallax.speed * SINK
        };
        transform.translation.y = camera.y + parallax.offset.y * zoom - sink;
        transform.scale = Vec2::splat(zoom).extend(1.0);
    }
}
