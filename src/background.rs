//! Decor en parallaxe : plus un calque est loin, moins il defile.
//! Les images viennent de generate_background.py.

use bevy::{camera::ScalingMode, prelude::*};

use crate::{
    art::Retouch,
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

/// Les plans d'un monde : (image, profondeur, defilement par rapport au niveau).
const DRIFT: (&str, f32, f32) = ("drift", -80.0, 0.10);
const FAR: (&str, f32, f32) = ("far", -70.0, 0.20);
const MID: (&str, f32, f32) = ("mid", -60.0, 0.33);
/// Les lumieres du milieu, posees juste dessus.
const GLOW: (&str, f32, f32) = ("glow", -59.0, 0.33);
const NEAR: (&str, f32, f32) = ("near", -50.0, 0.48);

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

/// Des lumieres qui palpitent : fenetres, cristaux, enseignes.
#[derive(Component)]
pub struct Glow;

/// Le fichier d'un plan. La prairie et la grotte ont garde leurs anciens noms.
fn picture(theme: Theme, part: &str) -> String {
    let name = Theme::DIMENSIONS.iter().find(|(other, _)| *other == theme);
    let file = match (name, theme, part) {
        (Some((_, name)), ..) => format!("{name}_{part}"),
        (_, Theme::Cave, "sky") => "cave_wall".into(),
        (_, Theme::Cave, _) => format!("cave_{part}"),
        (.., "orb") => "sun".into(),
        (.., "drift") => "clouds".into(),
        (.., "far") => "mountains".into(),
        (.., "mid") => "hills".into(),
        (.., "near") => "forest".into(),
        _ => part.into(),
    };
    format!("background/{file}.png")
}

/// Les images d'un monde, du fond vers l'avant.
pub fn pictures(theme: Theme) -> Vec<(&'static str, String)> {
    let mut parts = vec!["sky"];
    let behind = drift(theme).is_some_and(|(_, behind)| behind);
    if behind {
        parts.push(DRIFT.0);
    }
    if theme != Theme::Cave {
        parts.push("orb");
    }
    if drift(theme).is_some() && !behind {
        parts.push(DRIFT.0);
    }
    parts.extend([FAR.0, MID.0]);
    if has_glow(theme) {
        parts.push(GLOW.0);
    }
    parts.push(NEAR.0);
    let named = |part| (part, picture(theme, part));
    parts.into_iter().map(named).collect()
}

fn themes() -> impl Iterator<Item = Theme> {
    let dimensions = Theme::DIMENSIONS.into_iter().map(|(theme, _)| theme);
    [Theme::Meadow, Theme::Cave].into_iter().chain(dimensions)
}

/// Ses lumieres s'allument et baissent.
fn has_glow(theme: Theme) -> bool {
    matches!(
        theme,
        Theme::Cave | Theme::Haunted | Theme::Factory | Theme::Space | Theme::Neon | Theme::Castle
    )
}

/// Ce qui derive dans son ciel : le vent (unites/s), et si ca passe derriere
/// l'astre (etoiles, aurores) ou devant (nuages).
fn drift(theme: Theme) -> Option<(f32, bool)> {
    match theme {
        Theme::Cave => None,
        Theme::Ice => Some((4.0, true)),
        Theme::Haunted => Some((3.0, true)),
        Theme::Space => Some((1.5, true)),
        Theme::Neon => Some((0.0, true)),
        Theme::Castle => Some((5.0, true)),
        Theme::Factory | Theme::Clouds => Some((9.0, false)),
        _ => Some((6.0, false)),
    }
}

pub fn spawn_background(mut commands: Commands, assets: Res<AssetServer>) {
    let mut spawn = |theme: Theme, part: &str, size: Vec2, z: f32, parallax: Parallax| {
        let mut layer = commands.spawn((
            theme,
            parallax,
            Sprite {
                custom_size: Some(size),
                ..Sprite::from_image(assets.load(picture(theme, part)))
            },
            Transform::from_xyz(0.0, 0.0, z),
        ));
        if part == GLOW.0 {
            layer.insert(Glow);
        }
    };

    let fixed = |speed: f32, offset: Vec2| Parallax {
        speed,
        wind: 0.0,
        offset,
        looping: false,
    };
    let sky_size = Vec2::new(LAYER.x * COPIES as f32, LAYER.y);
    for theme in themes() {
        spawn(theme, "sky", sky_size, -100.0, fixed(0.0, Vec2::ZERO));
        if theme != Theme::Cave {
            let orb = fixed(0.04, Vec2::new(270.0, 130.0));
            spawn(theme, "orb", Vec2::splat(192.0), -90.0, orb);
        }
        let mut layers = vec![(FAR, 0.0), (MID, 0.0), (NEAR, 0.0)];
        if theme == Theme::Clouds {
            // Les nuages bougent tout seuls ; le palais, lui, reste en place.
            layers[0].1 = 4.0;
            layers[2].1 = 8.0;
        }
        if let Some((wind, behind)) = drift(theme) {
            let (part, z, speed) = DRIFT;
            layers.push(((part, if behind { -95.0 } else { z }, speed), wind));
        }
        if has_glow(theme) {
            layers.push((GLOW, 0.0));
        }
        for ((part, z, speed), wind) in layers {
            for copy in 0..COPIES {
                let parallax = Parallax {
                    speed,
                    wind,
                    offset: Vec2::new((copy - 1) as f32 * LAYER.x, 0.0),
                    looping: true,
                };
                spawn(theme, part, LAYER, z, parallax);
            }
        }
    }
}

/// Les lumieres du decor respirent, doucement.
pub fn breathe(time: Res<Time>, mut glows: Query<(&mut Sprite, &InheritedVisibility), With<Glow>>) {
    let clock = time.elapsed_secs();
    let power = 0.72 + 0.2 * (clock * 1.7).sin() + 0.08 * (clock * 4.3).sin();
    // Les autres mondes sont caches.
    for (mut sprite, _) in glows.iter_mut().filter(|(_, shown)| shown.get()) {
        sprite.fade(power);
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
    mut layers: Query<(&Theme, &Parallax, &Visibility, &mut Transform), Without<GameCamera>>,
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
    for (theme, parallax, visibility, mut transform) in &mut layers {
        // Le decor d'un autre monde.
        if *visibility == Visibility::Hidden {
            continue;
        }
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

#[cfg(test)]
mod tests {
    use bevy::asset::io::file::FileAssetReader;

    use super::*;

    /// Une image qui manque : relancer generate_background.py.
    #[test]
    fn every_world_has_its_scenery() {
        let folder = FileAssetReader::get_base_path().join("assets");
        for theme in themes() {
            let mut parts = vec!["sky", FAR.0, MID.0, NEAR.0];
            if theme != Theme::Cave {
                parts.push("orb");
            }
            if drift(theme).is_some() {
                parts.push(DRIFT.0);
            }
            if has_glow(theme) {
                parts.push(GLOW.0);
            }
            for path in parts.into_iter().map(|part| picture(theme, part)) {
                assert!(folder.join(&path).exists(), "{path}");
            }
        }
    }
}
