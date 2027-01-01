//! L'ecran de chargement, au lancement : le logo, et une barre qui suit le vrai
//! chargement des images et des sons.

use std::{fs, path::Path};

use bevy::{
    asset::{RenderAssetUsages, UntypedAssetId, io::file::FileAssetReader},
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
};

use crate::{
    gallery::is_borrowed,
    home::{LETTER, LETTERS, TAIL, TAIL_FRAMES},
    menu::AppState,
    muffle::{Song, is_layer},
    physics::step,
    results::overshoot,
    settings::Settings,
    sound::{Sfx, is_song},
};

/// Le logo est orange : il ressort sur la nuit.
const NIGHT: Color = Color::srgb_u8(44, 30, 62);
const ORANGE: Color = Color::srgb_u8(235, 125, 35);
const CREAM: Color = Color::srgb_u8(255, 245, 225);

/// Il reste au moins ce temps, pour qu'on puisse lire le logo.
const SHORTEST: f32 = 2.0;
/// Duree du fondu vers l'accueil.
const FADE: f32 = 0.4;
/// La barre met au moins ce temps a se remplir.
const FILL: f32 = 1.6;

/// Le fond de la fenetre, derriere le decor du jeu.
const SKY: Color = Color::srgb(0.45, 0.70, 0.98);

/// Le carillon attend un peu que la fenetre soit ouverte.
const CHIME: f32 = 0.2;

/// Le logo de l'accueil, en plus grand.
const ZOOM: f32 = 5.0;
/// D'une lettre a la suivante : elles se touchent presque.
const SPACING: f32 = 27.0 * ZOOM;
/// Ou s'accroche la queue.
const TAIL_PLACE: Vec2 = Vec2::new(129.6 * ZOOM, 5.5 * ZOOM);
const BAR: Vec2 = Vec2::new(520.0, 26.0);

/// Presque tout ce que le jeu charge. Garde ensuite : seules les plus grandes
/// images sont relues, a chaque visite de leur ecran (voir gallery.rs).
#[derive(Resource)]
struct Loading(Vec<UntypedHandle>);

#[derive(Component, Default)]
pub struct Splash {
    elapsed: f32,
    /// Ce que montre la barre, de 0 a 1.
    shown: f32,
    /// Le temps passe dans le fondu.
    leaving: Option<f32>,
}

#[derive(Component)]
struct Fill;

/// Une lettre du logo, qui tombe a son tour.
#[derive(Component)]
struct Letter(usize);

/// La queue, qui remue derriere la derniere lettre.
#[derive(Component)]
struct Tail;

pub struct SplashPlugin;

impl Plugin for SplashPlugin {
    fn build(&self, app: &mut App) {
        // Des la premiere image, avant meme que l'ecran soit pret.
        app.insert_resource(ClearColor(NIGHT))
            .add_systems(OnEnter(AppState::Splash), (load_everything, spawn_splash))
            .add_systems(OnExit(AppState::Splash), show_sky)
            // Il finit de s'effacer sur l'accueil.
            .add_systems(Update, (advance, move_logo, fade).chain());
    }
}

/// Les images et les sons de ce dossier et de ses sous-dossiers, comme les
/// demande `AssetServer`.
pub fn files(root: &Path, folder: &str) -> Vec<String> {
    let Ok(entries) = fs::read_dir(root.join(folder)) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if folder.is_empty() {
            name
        } else {
            format!("{folder}/{name}")
        };
        if entry.path().is_dir() {
            // Les apercus de la carte ont leurs propres reglages (voir select.rs).
            if path != "previews" {
                found.extend(files(root, &path));
            }
        } else if path.ends_with(".png") || path.ends_with(".ogg") {
            found.push(path);
        }
    }
    found
}

fn load_everything(mut commands: Commands, assets: Res<AssetServer>) {
    let root = FileAssetReader::get_base_path().join("assets");
    let wanted = files(&root, "").into_iter();
    let handles = wanted.filter(|path| !is_borrowed(path)).filter_map(|path| {
        Some(if path.ends_with(".png") {
            assets.load::<Image>(path).untyped()
        } else if is_layer(&path) {
            // Lue avec sa musique.
            return None;
        } else if is_song(&path) {
            assets.load::<Song>(path).untyped()
        } else {
            assets.load::<AudioSource>(path).untyped()
        })
    });
    commands.insert_resource(Loading(handles.collect()));
}

/// Le logo est dans le programme : il s'affiche avant tout le reste.
fn embedded(png: &[u8]) -> Image {
    Image::from_buffer(
        png,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::nearest(),
        RenderAssetUsages::default(),
    )
    .expect("le logo est valide")
}

fn letters() -> Image {
    embedded(include_bytes!("../assets/ui/logo.png"))
}

fn tail() -> Image {
    embedded(include_bytes!("../assets/ui/logo_tail.png"))
}

/// Une image d'une bande : elles ont un pixel de marge tout autour.
fn cut(size: UVec2, index: usize) -> Rect {
    let corner = UVec2::new(index as u32 * (size.x + 2) + 1, 1);
    Rect::from_corners(corner.as_vec2(), (corner + size).as_vec2())
}

fn spawn_splash(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let piece = |image: &Handle<Image>, size: UVec2, index: usize, place: Vec2| {
        (
            ImageNode::new(image.clone()).with_rect(cut(size, index)),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(place.x),
                top: Val::Px(place.y),
                width: Val::Px(size.x as f32 * ZOOM),
                height: Val::Px(size.y as f32 * ZOOM),
                ..default()
            },
            Visibility::Hidden,
        )
    };
    let (letters, tail) = (images.add(letters()), images.add(tail()));
    let bar = (
        Node {
            width: Val::Px(BAR.x),
            height: Val::Px(BAR.y),
            margin: UiRect::top(Val::Px(56.0)),
            border: UiRect::all(Val::Px(4.0)),
            padding: UiRect::all(Val::Px(4.0)),
            ..default()
        },
        BorderColor::all(CREAM),
        children![(
            Fill,
            Node {
                width: Val::Percent(0.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(ORANGE),
        )],
    );
    let logo = Node {
        width: Val::Px(TAIL_PLACE.x + TAIL.x as f32 * ZOOM),
        height: Val::Px(LETTER.y as f32 * ZOOM),
        flex_shrink: 0.0,
        ..default()
    };
    let screen = (
        Splash::default(),
        // Devant tout : l'accueil s'installe derriere.
        GlobalZIndex(20),
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(20.0),
            ..default()
        },
        BackgroundColor(NIGHT),
        Pickable::IGNORE,
    );
    commands.spawn(screen).with_children(|screen| {
        screen.spawn(logo).with_children(|logo| {
            logo.spawn((Tail, piece(&tail, TAIL, 0, TAIL_PLACE)));
            for i in 0..LETTERS {
                let place = Vec2::X * SPACING * i as f32;
                logo.spawn((Letter(i), piece(&letters, LETTER, i, place)));
            }
        });
        screen.spawn(bar);
    });
}

fn show_sky(mut color: ResMut<ClearColor>) {
    color.0 = SKY;
}

/// La part de ce qui est pret. Un fichier abime compte aussi : il ne doit pas
/// empecher de jouer.
fn progress(assets: &AssetServer, loading: &[UntypedHandle]) -> f32 {
    if loading.is_empty() {
        return 1.0;
    }
    let ready = |id: UntypedAssetId| {
        let state = assets.load_state(id);
        state.is_loaded() || state.is_failed()
    };
    let count = loading.iter().filter(|handle| ready(handle.id())).count();
    count as f32 / loading.len() as f32
}

/// La barre rejoint le vrai chargement sans jamais sauter ni reculer.
fn follow(shown: f32, real: f32, dt: f32) -> f32 {
    (shown + dt / FILL).min(real).max(shown)
}

fn advance(
    time: Res<Time>,
    assets: Res<AssetServer>,
    loading: Res<Loading>,
    mut splash: Single<&mut Splash>,
    mut fill: Single<&mut Node, With<Fill>>,
    mut sfx: MessageWriter<Sfx>,
    settings: Res<Settings>,
    mut next: ResMut<NextState<AppState>>,
) {
    if splash.leaving.is_some() {
        return;
    }
    let dt = step(&time);
    let before = splash.elapsed;
    splash.elapsed += dt;
    if before < CHIME && splash.elapsed >= CHIME {
        sfx.write(Sfx::Studio);
    }
    splash.shown = follow(splash.shown, progress(&assets, &loading.0), dt);
    fill.width = Val::Percent(splash.shown * 100.0);
    if splash.shown >= 1.0 && splash.elapsed >= SHORTEST {
        splash.leaving = Some(0.0);
        next.set(if settings.welcomed {
            AppState::MainMenu
        } else {
            AppState::Welcome
        });
    }
}

/// Depuis quand cette lettre tombe. La queue vient apres la derniere.
fn falling(elapsed: f32, index: usize) -> f32 {
    elapsed - 0.1 - 0.09 * index as f32
}

/// Les lettres tombent l'une apres l'autre, puis la queue sort et remue.
#[allow(clippy::type_complexity)]
fn move_logo(
    time: Res<Time>,
    splash: Single<&Splash>,
    mut letters: Query<(&Letter, &mut UiTransform, &mut Visibility)>,
    tail: Single<
        (&mut ImageNode, &mut UiTransform, &mut Visibility),
        (With<Tail>, Without<Letter>),
    >,
    mut wagged: Local<f32>,
) {
    let shown = |since: f32| {
        if since >= 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for (&Letter(index), mut transform, mut visibility) in &mut letters {
        let since = falling(splash.elapsed, index);
        visibility.set_if_neq(shown(since));
        let height = 420.0 * (1.0 - overshoot(since / 0.45));
        transform.translation = Val2::px(0.0, -height);
    }
    // Elle remue encore pendant le fondu.
    *wagged += step(&time);
    let (mut image, mut transform, mut visibility) = tail.into_inner();
    let since = falling(splash.elapsed, LETTERS) - 0.25;
    visibility.set_if_neq(shown(since));
    transform.scale = Vec2::splat(overshoot(since / 0.32));
    let rect = cut(TAIL, (*wagged * 8.0) as usize % TAIL_FRAMES);
    if image.rect != Some(rect) {
        image.rect = Some(rect);
    }
}

#[allow(clippy::too_many_arguments)]
fn fade(
    mut commands: Commands,
    time: Res<Time>,
    splash: Single<(Entity, &mut Splash)>,
    children: Query<&Children>,
    mut backgrounds: Query<&mut BackgroundColor>,
    mut borders: Query<&mut BorderColor>,
    mut texts: Query<&mut TextColor>,
    mut images: Query<&mut ImageNode>,
) {
    let (entity, mut splash) = splash.into_inner();
    let Some(elapsed) = &mut splash.leaving else {
        return;
    };
    *elapsed += step(&time);
    let alpha = 1.0 - *elapsed / FADE;
    if alpha <= 0.0 {
        commands.entity(entity).despawn();
        return;
    }
    for part in std::iter::once(entity).chain(children.iter_descendants(entity)) {
        // Un noeud sans fond en a quand meme un, transparent.
        if let Ok(mut background) = backgrounds.get_mut(part)
            && background.0.alpha() > 0.0
        {
            background.0.set_alpha(alpha);
        }
        if let Ok(mut border) = borders.get_mut(part)
            && border.top.alpha() > 0.0
        {
            *border = BorderColor::all(CREAM.with_alpha(alpha));
        }
        if let Ok(mut text) = texts.get_mut(part) {
            text.0.set_alpha(alpha);
        }
        if let Ok(mut image) = images.get_mut(part) {
            image.color.set_alpha(alpha);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_loads_the_images_and_the_sounds() {
        let found = files(Path::new("assets"), "");
        for file in ["hero.png", "ui/panel.png", "sounds/levels/1.ogg"] {
            assert!(found.iter().any(|path| path == file), "{file}");
        }
        let wanted = |path: &String| {
            (path.ends_with(".png") || path.ends_with(".ogg")) && !path.starts_with("previews/")
        };
        assert!(found.iter().all(wanted));
    }

    #[test]
    fn the_bar_never_jumps_nor_goes_back() {
        let dt = 1.0 / 60.0;
        assert!(follow(0.0, 1.0, dt) < 0.02);
        assert_eq!(follow(0.5, 0.5, dt), 0.5);
        assert_eq!(follow(0.5, 0.2, dt), 0.5);
        let mut shown = 0.0;
        for _ in 0..(FILL / dt) as usize + 2 {
            shown = follow(shown, 1.0, dt);
        }
        assert_eq!(shown, 1.0);
    }

    #[test]
    fn the_logo_is_whole_before_leaving() {
        let last = |size: UVec2, count: usize| cut(size, count - 1).max + 1.0;
        assert_eq!(letters().size().as_vec2(), last(LETTER, LETTERS));
        assert_eq!(tail().size().as_vec2(), last(TAIL, TAIL_FRAMES));
        // Tout est en place bien avant la fin du plus court chargement.
        assert!(falling(SHORTEST, LETTERS) - 0.25 > 0.32 + 0.5);
    }
}
