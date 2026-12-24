//! Decor en parallaxe : plus un calque est loin, moins il defile.
//! Les images viennent de generate_background.py.

use bevy::prelude::*;

use crate::{
    game::Game,
    level::{HEIGHT, Levels, Theme},
    physics::TILE,
    title::OnTitle,
};

/// Taille affichee d'un calque (512x240 pixels, affiches en double).
const LAYER: Vec2 = Vec2::new(1024.0, HEIGHT as f32 * TILE);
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
    let mut spawn = |theme: Theme, path: &'static str, size: Vec2, z: f32, parallax: Parallax| {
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
        spawn(theme, path, sky_size, -100.0, fixed(0.0, Vec2::ZERO));
    }
    spawn(
        Theme::Meadow,
        "background/sun.png",
        Vec2::splat(192.0),
        -90.0,
        fixed(0.04, Vec2::new(270.0, 130.0)),
    );

    for (theme, path, z, speed, wind) in LAYERS {
        for copy in 0..COPIES {
            let parallax = Parallax {
                speed,
                wind,
                offset: Vec2::new((copy - 1) as f32 * LAYER.x, 0.0),
                looping: true,
            };
            spawn(theme, path, LAYER, z, parallax);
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
    camera: Single<&Transform, With<Camera2d>>,
    mut layers: Query<(&Parallax, &mut Transform), Without<Camera2d>>,
) {
    let camera = camera.translation.truncate();
    for (parallax, mut transform) in &mut layers {
        let mut scroll = camera.x * parallax.speed + time.elapsed_secs() * parallax.wind;
        if parallax.looping {
            // Pas pour le soleil : il finirait par sortir de l'ecran.
            scroll = (scroll + stroll.0 * parallax.speed).rem_euclid(LAYER.x);
        }
        transform.translation.x = camera.x + parallax.offset.x - scroll;
        transform.translation.y = camera.y + parallax.offset.y;
    }
}
