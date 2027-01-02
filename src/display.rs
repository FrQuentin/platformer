//! Fenetre, taille de l'interface et compteur de FPS.

use bevy::{
    asset::RenderAssetUsages,
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    ecs::system::NonSendMarker,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    window::{Monitor, PrimaryWindow, WindowMode},
    winit::WINIT_WINDOWS,
};
use winit::window::Icon;

use crate::{
    settings::Settings,
    ui::{SMALL, label},
};

/// Tailles de fenetre proposees, toutes en 16:9.
const RESOLUTIONS: [[u32; 2]; 6] = [
    [960, 540],
    [1280, 720],
    [1600, 900],
    [1920, 1080],
    [2560, 1440],
    [3840, 2160],
];

/// L'interface est dessinee pour cette taille, puis agrandie ou reduite.
const DESIGN: Vec2 = Vec2::new(1280.0, 720.0);

/// Le temps que macOS finisse son animation de sortie du plein ecran :
/// avant, il ignore les changements de taille.
const FULLSCREEN_EXIT: f32 = 1.5;

#[derive(Component)]
struct FpsCounter;

pub struct DisplayPlugin;

impl Plugin for DisplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FrameTimeDiagnosticsPlugin::default())
            .add_systems(Startup, spawn_fps)
            .add_systems(Update, (apply_display, scale_ui, update_fps, set_icon));
    }
}

/// La fenetre au lancement, d'apres les reglages.
pub fn window(settings: &Settings) -> Window {
    Window {
        title: "Kitsu".into(),
        #[cfg(not(feature = "capture"))]
        resolution: settings.resolution.into(),
        #[cfg(feature = "capture")]
        resolution: crate::capture::resolution(settings.resolution),
        #[cfg(feature = "capture")]
        position: crate::capture::place(),
        #[cfg(feature = "capture")]
        window_level: bevy::window::WindowLevel::AlwaysOnTop,
        mode: settings.window_mode(),
        present_mode: settings.present_mode(),
        ..default()
    }
}

/// L'image de icon/window.png, au format de winit.
fn window_icon() -> Option<Icon> {
    let image = Image::from_buffer(
        include_bytes!("../icon/window.png"),
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::default(),
    )
    .ok()?;
    let size = image.size();
    Icon::from_rgba(image.data?, size.x, size.y).ok()
}

/// L'icone de la fenetre et de la barre des taches, sous Windows et Linux.
/// macOS prend celle de l'application.
fn set_icon(
    mut done: Local<bool>,
    window: Single<Entity, With<PrimaryWindow>>,
    _main_thread: NonSendMarker,
) {
    if *done {
        return;
    }
    WINIT_WINDOWS.with_borrow(|windows| {
        if let Some(window) = windows.get_window(*window) {
            window.set_window_icon(window_icon());
            *done = true;
        }
    });
}

/// Taille du plus grand ecran, dans la meme unite que la fenetre.
pub fn screen_size(monitors: &Query<&Monitor>) -> Vec2 {
    monitors
        .iter()
        .map(|m| UVec2::new(m.physical_width, m.physical_height).as_vec2() / m.scale_factor as f32)
        .max_by(|a, b| a.x.total_cmp(&b.x))
        .unwrap_or(Vec2::INFINITY)
}

/// La resolution suivante ou precedente parmi celles qui tiennent a l'ecran.
pub fn next_resolution(current: [u32; 2], step: i8, screen: Vec2) -> [u32; 2] {
    // Hauteur strictement plus petite : il faut la place de la barre de titre.
    let fits = |[width, height]: [u32; 2]| width as f32 <= screen.x && (height as f32) < screen.y;
    let count = RESOLUTIONS.into_iter().filter(|&r| fits(r)).count().max(1);
    let index = RESOLUTIONS[..count]
        .iter()
        .rposition(|r| r[0] <= current[0])
        .unwrap_or(0);
    RESOLUTIONS[index.saturating_add_signed(step.into()).min(count - 1)]
}

/// Applique les reglages d'affichage quand ils changent.
fn apply_display(
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut applied: Local<Option<[u32; 2]>>,
    mut wait: Local<f32>,
) {
    *wait -= time.delta_secs();
    if window.present_mode != settings.present_mode() {
        window.present_mode = settings.present_mode();
    }
    if window.mode != settings.window_mode() {
        window.mode = settings.window_mode();
        *wait = FULLSCREEN_EXIT;
    }
    // La fenetre est creee a la bonne taille : rien a faire au lancement.
    // Ensuite, on ne touche pas a une fenetre redimensionnee a la souris.
    let applied = applied.get_or_insert(settings.resolution);
    if *applied != settings.resolution && window.mode == WindowMode::Windowed && *wait <= 0.0 {
        *applied = settings.resolution;
        let [width, height] = settings.resolution;
        window.resolution.set(width as f32, height as f32);
    }
}

/// L'interface garde les memes proportions a toutes les tailles.
fn scale_ui(window: Single<&Window, With<PrimaryWindow>>, mut scale: ResMut<UiScale>) {
    let wanted = (window.size() / DESIGN).min_element();
    // Une fenetre reduite peut avoir une taille nulle.
    if wanted > 0.0 && wanted != scale.0 {
        scale.0 = wanted;
    }
}

fn spawn_fps(mut commands: Commands) {
    commands.spawn((
        FpsCounter,
        label("", SMALL, Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(12.0),
            bottom: Val::Px(12.0),
            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.05, 0.12, 0.7)),
        // Par-dessus tous les ecrans, sans gener la souris.
        GlobalZIndex(100),
        Pickable::IGNORE,
        Visibility::Hidden,
    ));
}

fn update_fps(
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    diagnostics: Res<DiagnosticsStore>,
    counter: Single<(&mut Text, &mut Visibility), With<FpsCounter>>,
    mut wait: Local<f32>,
) {
    let (mut text, mut visibility) = counter.into_inner();
    let wanted = if settings.show_fps {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    visibility.set_if_neq(wanted);
    // Quatre fois par seconde : sinon le nombre est illisible.
    *wait -= time.delta_secs();
    if !settings.show_fps || *wait > 0.0 {
        return;
    }
    *wait = 0.25;
    if let Some(fps) = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|fps| fps.smoothed())
    {
        text.0 = format!("{fps:.0} FPS");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_has_an_icon() {
        assert!(window_icon().is_some());
    }

    #[test]
    fn resolutions_fit_the_screen() {
        let screen = Vec2::new(1728.0, 1117.0);
        let next = |current, step| next_resolution(current, step, screen);
        assert_eq!(next([1280, 720], 1), [1600, 900]);
        assert_eq!(next([1600, 900], 1), [1600, 900]);
        assert_eq!(next([960, 540], -1), [960, 540]);
        // Taille choisie sur un ecran plus grand, debranche depuis.
        assert_eq!(next([2560, 1440], 1), [1600, 900]);
        // Minuscule ecran : il reste toujours un choix.
        assert_eq!(
            next_resolution([960, 540], 1, Vec2::splat(100.0)),
            [960, 540]
        );
    }
}
