//! Les options graphiques : definition du rendu et FSR, anticrenelage, lueurs,
//! effets d'image, limite de FPS.
//!
//! Sans effet, ni agrandissement, ni mine qui trouble l'eau (voir shock.rs), la
//! camera du jeu dessine droit dans la fenetre. Sinon elle dessine dans une image, qu'une seconde camera affiche
//! avec assets/shaders/screen.wgsl ; l'interface, elle, reste toujours nette.

use std::{
    thread,
    time::{Duration, Instant},
};

use bevy::{
    anti_alias::{
        contrast_adaptive_sharpening::ContrastAdaptiveSharpening, fxaa::Fxaa, smaa::Smaa,
    },
    asset::RenderAssetUsages,
    camera::{Hdr, ImageRenderTarget, RenderTarget, ScalingMode, visibility::RenderLayers},
    image::ImageSampler,
    post_process::bloom::{Bloom, BloomPrefilter},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType, TextureFormat},
    shader::ShaderRef,
    sprite_render::{Material2d, Material2dPlugin},
    window::PrimaryWindow,
};
use serde::{Deserialize, Serialize};

use crate::{
    access::is_calm,
    camera::GameCamera,
    lang::tr,
    level::{Level, SEA_LEVEL},
    settings::Settings,
    shock::{MOST, Shock},
};

/// Un reglage a plusieurs valeurs, qu'on parcourt en boucle.
pub trait Choice: Copy + PartialEq + 'static {
    const ALL: &'static [Self];

    fn turned(self, step: i8) -> Self {
        let index = Self::ALL.iter().position(|&one| one == self).unwrap_or(0);
        let count = Self::ALL.len() as isize;
        Self::ALL[(index as isize + isize::from(step)).rem_euclid(count) as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Upscaler {
    /// Le jeu est dessine a la definition de l'ecran.
    #[default]
    Off,
    Simple,
    Fsr,
}

impl Choice for Upscaler {
    const ALL: &'static [Self] = &[Self::Off, Self::Simple, Self::Fsr];
}

impl Upscaler {
    pub fn name(self) -> &'static str {
        match self {
            Self::Off => tr("Désactivé", "Off"),
            Self::Simple => tr("Simple", "Simple"),
            Self::Fsr => "AMD FSR 1",
        }
    }
}

/// Les quatre modes de FSR 1.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    Performance,
    Balanced,
    #[default]
    Quality,
    Ultra,
}

impl Choice for Quality {
    const ALL: &'static [Self] = &[
        Self::Performance,
        Self::Balanced,
        Self::Quality,
        Self::Ultra,
    ];
}

impl Quality {
    pub fn name(self) -> &'static str {
        match self {
            Self::Performance => "Performance",
            Self::Balanced => tr("Équilibré", "Balanced"),
            Self::Quality => tr("Qualité", "Quality"),
            Self::Ultra => tr("Ultra qualité", "Ultra quality"),
        }
    }

    /// La taille du rendu, par rapport a celle de l'ecran.
    fn scale(self) -> f32 {
        1.0 / match self {
            Self::Performance => 2.0,
            Self::Balanced => 1.7,
            Self::Quality => 1.5,
            Self::Ultra => 1.3,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AntiAliasing {
    /// "msaa" : longtemps le reglage d'office, alors qu'il coutait cher sans
    /// rien changer a l'image. Qui le veut vraiment peut le remettre.
    #[default]
    #[serde(alias = "msaa")]
    Off,
    Fxaa,
    Smaa,
    #[serde(rename = "msaa4")]
    Msaa,
}

impl Choice for AntiAliasing {
    const ALL: &'static [Self] = &[Self::Off, Self::Fxaa, Self::Smaa, Self::Msaa];
}

impl AntiAliasing {
    pub fn name(self) -> &'static str {
        match self {
            Self::Off => tr("Désactivé", "Off"),
            Self::Fxaa => "FXAA",
            Self::Smaa => "SMAA",
            Self::Msaa => "MSAA x4",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Glow {
    /// Pas meme les halos de gleam.rs. Avant eux, `Objects` s'appelait "off".
    #[serde(rename = "none")]
    Off,
    /// Seulement ces halos, sans bloom.
    #[default]
    #[serde(alias = "off")]
    Objects,
    Soft,
    Strong,
}

impl Choice for Glow {
    const ALL: &'static [Self] = &[Self::Off, Self::Objects, Self::Soft, Self::Strong];
}

impl Glow {
    pub fn name(self) -> &'static str {
        match self {
            Self::Off => tr("Désactivé", "Off"),
            Self::Objects => tr("Objets", "Objects"),
            Self::Soft => tr("Léger", "Soft"),
            Self::Strong => tr("Fort", "Strong"),
        }
    }

    fn bloom(self) -> Option<Bloom> {
        let intensity = match self {
            Self::Off | Self::Objects => return None,
            Self::Soft => 0.12,
            Self::Strong => 0.32,
        };
        Some(Bloom {
            intensity,
            // Seulement ce qui brille : un ciel clair ne doit pas tout blanchir.
            prefilter: BloomPrefilter {
                threshold: 0.65,
                threshold_softness: 0.3,
            },
            ..Bloom::OLD_SCHOOL
        })
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Amount {
    Few,
    #[default]
    Normal,
    Many,
}

impl Choice for Amount {
    const ALL: &'static [Self] = &[Self::Few, Self::Normal, Self::Many];
}

impl Amount {
    pub fn name(self) -> &'static str {
        match self {
            Self::Few => tr("Peu", "Few"),
            Self::Normal => tr("Normal", "Normal"),
            Self::Many => tr("Beaucoup", "Many"),
        }
    }

    /// Par rapport au nombre normal.
    pub fn ratio(self) -> f32 {
        match self {
            Self::Few => 0.4,
            Self::Normal => 1.0,
            Self::Many => 2.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorFilter {
    #[default]
    Off,
    Protan,
    Deutan,
    Tritan,
}

impl Choice for ColorFilter {
    const ALL: &'static [Self] = &[Self::Off, Self::Protan, Self::Deutan, Self::Tritan];
}

impl ColorFilter {
    pub fn name(self) -> &'static str {
        match self {
            Self::Off => tr("Désactivé", "Off"),
            Self::Protan => tr("Protanopie", "Protanopia"),
            Self::Deutan => tr("Deutéranopie", "Deuteranopia"),
            Self::Tritan => tr("Tritanopie", "Tritanopia"),
        }
    }
}

/// Un choix qui regle toute la page des graphismes. Il n'est pas enregistre :
/// on le retrouve d'apres les autres reglages.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Preset {
    Low,
    Medium,
    High,
    Ultra,
}

impl Choice for Preset {
    const ALL: &'static [Self] = &[Self::Low, Self::Medium, Self::High, Self::Ultra];
}

type Recipe = (Upscaler, Quality, AntiAliasing, Glow, Amount);

impl Preset {
    pub fn name(self) -> &'static str {
        match self {
            Self::Low => tr("Bas", "Low"),
            Self::Medium => tr("Moyen", "Medium"),
            Self::High => tr("Élevé", "High"),
            Self::Ultra => "Ultra",
        }
    }

    fn recipe(self) -> Recipe {
        let quality = Quality::default();
        match self {
            Self::Low => (
                Upscaler::Fsr,
                Quality::Performance,
                AntiAliasing::Off,
                Glow::Objects,
                Amount::Few,
            ),
            Self::Medium => (
                Upscaler::Fsr,
                Quality::Ultra,
                AntiAliasing::Fxaa,
                Glow::Objects,
                Amount::Normal,
            ),
            Self::High => (
                Upscaler::Off,
                quality,
                AntiAliasing::Off,
                Glow::Objects,
                Amount::Normal,
            ),
            Self::Ultra => (
                Upscaler::Off,
                quality,
                AntiAliasing::Off,
                Glow::Soft,
                Amount::Many,
            ),
        }
    }

    /// Rien si le joueur a fait son propre melange.
    pub fn of(settings: &Settings) -> Option<Self> {
        let same = |preset: &&Self| {
            let (upscaler, quality, antialiasing, glow, particles) = preset.recipe();
            settings.upscaler == upscaler
                // Sans agrandissement, sa qualite ne change rien.
                && (upscaler == Upscaler::Off || settings.quality == quality)
                && settings.antialiasing == antialiasing
                && settings.glow == glow
                && settings.particles == particles
        };
        Self::ALL.iter().find(same).copied()
    }

    pub fn apply(self, settings: &mut Settings) {
        (
            settings.upscaler,
            settings.quality,
            settings.antialiasing,
            settings.glow,
            settings.particles,
        ) = self.recipe();
    }
}

/// Les limites de FPS proposees ; 0 : aucune.
pub const FPS_LIMITS: [u16; 7] = [0, 30, 60, 90, 120, 144, 240];

/// La taille a laquelle le jeu est dessine, avant d'etre agrandi.
pub fn render_size(settings: &Settings, screen: UVec2) -> UVec2 {
    if settings.upscaler == Upscaler::Off {
        return screen.max(UVec2::ONE);
    }
    let size = screen.as_vec2() * settings.quality.scale();
    size.round().as_uvec2().max(UVec2::ONE)
}

/// Les reglages lus par le shader, dans le meme ordre que `Look`.
#[derive(ShaderType, Clone, Copy, PartialEq, Debug)]
struct Look {
    input: Vec2,
    output: Vec2,
    fsr: u32,
    color_filter: u32,
    color_strength: f32,
    brightness: f32,
    contrast: f32,
    saturation: f32,
    vignette: f32,
    aberration: f32,
    grain: f32,
    crt: f32,
    time: f32,
    /// Un pixel des images du jeu, en pixels de l'ecran.
    dot: f32,
    /// La hauteur de la surface de l'eau, et l'eclat des ondes.
    surface: f32,
    glint: f32,
    /// Leur centre, leur rayon, et leur force : 0, il n'y en a pas.
    waves: [Vec4; MOST],
}

impl Look {
    fn new(settings: &Settings, screen: UVec2, time: f32) -> Self {
        let part = |percent: u8| f32::from(percent) / 100.0;
        // 50 % est le milieu, sans effet.
        let around = |percent: u8| (f32::from(percent) - 50.0) / 50.0;
        Self {
            input: render_size(settings, screen).as_vec2(),
            output: screen.max(UVec2::ONE).as_vec2(),
            fsr: (settings.upscaler == Upscaler::Fsr).into(),
            color_filter: match settings.color_filter {
                ColorFilter::Off => 0,
                ColorFilter::Protan => 1,
                ColorFilter::Deutan => 2,
                ColorFilter::Tritan => 3,
            },
            color_strength: part(settings.color_strength),
            brightness: around(settings.brightness),
            contrast: 1.0 + 0.5 * around(settings.contrast),
            saturation: 1.0 + around(settings.saturation),
            vignette: part(settings.vignette),
            aberration: part(settings.aberration),
            grain: part(settings.grain),
            crt: f32::from(u8::from(settings.crt)),
            // Sans grain, rien ne bouge : inutile de changer a chaque image.
            time: if settings.grain > 0 { time } else { 0.0 },
            dot: 1.0,
            surface: 0.0,
            glint: 0.0,
            waves: [Vec4::ZERO; MOST],
        }
    }

    /// Les ondes de choc, vues par une camera a cette place qui montre `area`.
    fn add_waves<'a>(
        &mut self,
        level: &Level,
        camera: Vec2,
        area: Rect,
        shocks: impl Iterator<Item = (&'a Shock, Vec2)>,
    ) {
        let zoom = self.output.y / area.height().max(1.0);
        let corner = camera + Vec2::new(area.min.x, area.max.y);
        let seen = |place: Vec2| (place - corner) * Vec2::new(zoom, -zoom);
        let mut waves: Vec<_> = shocks
            .flat_map(|(shock, center)| {
                let at = seen(center);
                let ring = move |(radius, force)| Vec4::new(at.x, at.y, radius * zoom, force);
                shock.fronts().map(ring)
            })
            .collect();
        if waves.is_empty() {
            return;
        }
        // S'il y en a trop, on garde les plus fortes.
        waves.sort_by(|a, b| b.w.total_cmp(&a.w));
        for (slot, wave) in self.waves.iter_mut().zip(waves) {
            *slot = wave;
        }
        self.dot = 2.0 * zoom;
        // Rien ne se deforme hors de l'eau.
        self.surface = match level.water {
            true => -1.0e6,
            false => seen(Vec2::Y * SEA_LEVEL).y,
        };
        self.glint = if is_calm() { 0.3 } else { 1.0 };
    }

    /// Faut-il passer par le shader ?
    fn is_needed(&self, settings: &Settings) -> bool {
        settings.upscaler != Upscaler::Off
            || self.color_filter != 0
            || self.brightness != 0.0
            || self.contrast != 1.0
            || self.saturation != 1.0
            || self.vignette + self.aberration + self.grain + self.crt > 0.0
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct ScreenMaterial {
    #[uniform(0)]
    look: Look,
    #[texture(1)]
    #[sampler(2)]
    image: Handle<Image>,
}

impl Material2d for ScreenMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/screen.wgsl".into()
    }
}

/// La camera qui affiche l'image du jeu dans la fenetre.
#[derive(Component)]
struct ScreenCamera;

/// Ce qu'elle seule voit.
const SCREEN_LAYER: usize = 31;

pub struct GraphicsPlugin;

impl Plugin for GraphicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<ScreenMaterial>::default())
            .add_systems(Startup, spawn_screen_camera)
            .add_systems(
                PostUpdate,
                (route_cameras, apply_camera_effects)
                    // Avant que Bevy ne calcule la taille des cameras.
                    .before(bevy::camera::CameraUpdateSystems)
                    .before(bevy::ui::UiSystems::Prepare),
            )
            .add_systems(Last, limit_fps);
    }
}

fn spawn_screen_camera(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.spawn((
        ScreenCamera,
        Camera2d,
        Camera {
            order: 1,
            is_active: false,
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            // Le rectangle remplit la fenetre, quelle que soit sa forme.
            scaling_mode: ScalingMode::Fixed {
                width: 1.0,
                height: 1.0,
            },
            ..OrthographicProjection::default_2d()
        }),
        Msaa::Off,
        RenderLayers::layer(SCREEN_LAYER),
    ));
    commands.spawn((
        ScreenQuad,
        Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
        RenderLayers::layer(SCREEN_LAYER),
    ));
}

#[derive(Component)]
struct ScreenQuad;

fn target_image(size: UVec2) -> Image {
    let format = TextureFormat::Rgba8UnormSrgb;
    let mut image = Image::new_target_texture(size.x, size.y, format, None);
    // Le reste du jeu n'a pas de lissage, mais l'agrandissement simple, si.
    image.sampler = ImageSampler::linear();
    image.asset_usage = RenderAssetUsages::default();
    image
}

/// Choisit ou dessine la camera du jeu, et laquelle affiche l'interface.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn route_cameras(
    mut commands: Commands,
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    window: Single<&Window, With<PrimaryWindow>>,
    level: Res<Level>,
    shocks: Query<(&Shock, &Transform)>,
    game: Single<(Entity, &mut RenderTarget, &mut Projection, &Transform), With<GameCamera>>,
    screen: Single<(Entity, &mut Camera), (With<ScreenCamera>, Without<GameCamera>)>,
    quad: Single<(Entity, Option<&MeshMaterial2d<ScreenMaterial>>), With<ScreenQuad>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<ScreenMaterial>>,
    mut routed: Local<Option<bool>>,
) {
    let (game, mut target, mut projection, camera) = game.into_inner();
    let (screen, mut screen_camera) = screen.into_inner();
    let (quad, material) = quad.into_inner();
    let mut look = Look::new(
        &settings,
        window.physical_size(),
        time.elapsed_secs_wrapped(),
    );
    if let Projection::Orthographic(ortho) = &*projection {
        let shocks = shocks
            .iter()
            .map(|(shock, place)| (shock, place.translation.truncate()));
        look.add_waves(&level, camera.translation.truncate(), ortho.area, shocks);
    }
    // Des le debut du niveau : changer de camera en pleine explosion se verrait.
    let needed = look.is_needed(&settings) || !level.mines.is_empty();

    if *routed != Some(needed) {
        *routed = Some(needed);
        screen_camera.is_active = needed;
        let (shown, hidden) = if needed {
            (screen, game)
        } else {
            (game, screen)
        };
        commands.entity(hidden).remove::<IsDefaultUiCamera>();
        commands.entity(shown).insert(IsDefaultUiCamera);
        if !needed {
            *target = RenderTarget::default();
            projection.set_changed();
            commands
                .entity(quad)
                .remove::<MeshMaterial2d<ScreenMaterial>>();
        }
    }
    if !needed {
        return;
    }

    let size = look.input.as_uvec2();
    let current = target.as_image().filter(|&image| {
        let image = images.get(image);
        image.is_some_and(|image| image.size() == size)
    });
    let image = match current {
        Some(image) => image.clone(),
        None => {
            let image = images.add(target_image(size));
            *target = RenderTarget::Image(ImageRenderTarget {
                handle: image.clone(),
                scale_factor: 1.0,
            });
            projection.set_changed();
            image
        }
    };
    let known = material.and_then(|handle| materials.get(&handle.0));
    if known.is_some_and(|known| known.look == look && known.image == image) {
        return;
    }
    if let Some(handle) = material
        && let Some(mut material) = materials.get_mut(&handle.0)
    {
        (material.look, material.image) = (look, image);
        return;
    }
    let material = materials.add(ScreenMaterial { look, image });
    commands.entity(quad).insert(MeshMaterial2d(material));
}

/// L'anticrenelage, les lueurs et la nettete.
fn apply_camera_effects(
    mut commands: Commands,
    settings: Res<Settings>,
    game: Single<Entity, With<GameCamera>>,
    screen: Single<Entity, With<ScreenCamera>>,
    mut applied: Local<Option<(AntiAliasing, Glow, Option<u8>)>>,
) {
    // La nettete (RCAS) est la seconde moitie de FSR 1.
    let sharpness = (settings.upscaler == Upscaler::Fsr).then_some(settings.sharpness);
    let wanted = Some((settings.antialiasing, settings.glow, sharpness));
    if *applied == wanted {
        return;
    }
    *applied = wanted;
    let mut camera = commands.entity(*game);
    camera.remove::<(Fxaa, Smaa, Bloom, Hdr)>();
    camera.insert(match settings.antialiasing {
        AntiAliasing::Msaa => Msaa::Sample4,
        _ => Msaa::Off,
    });
    match settings.antialiasing {
        AntiAliasing::Fxaa => {
            camera.insert(Fxaa::default());
        }
        AntiAliasing::Smaa => {
            camera.insert(Smaa::default());
        }
        AntiAliasing::Off | AntiAliasing::Msaa => {}
    }
    if let Some(bloom) = settings.glow.bloom() {
        camera.insert(bloom);
    }
    let sharpness = sharpness.unwrap_or(0);
    commands.entity(*screen).insert(ContrastAdaptiveSharpening {
        enabled: sharpness > 0,
        sharpening_strength: f32::from(sharpness) / 100.0,
        denoise: false,
    });
}

/// Attend avant l'image suivante. Le depart de chacune est calcule d'apres la
/// precedente : une attente un peu longue est rattrapee.
pub fn limit_fps(settings: Res<Settings>, mut next: Local<Option<Instant>>) {
    if settings.fps_limit == 0 {
        *next = None;
        return;
    }
    let period = Duration::from_secs_f64(1.0 / f64::from(settings.fps_limit));
    let now = Instant::now();
    let due = next.unwrap_or(now);
    if let Some(wait) = due.checked_duration_since(now) {
        thread::sleep(wait);
    }
    // Tres en retard (un chargement) : on ne cherche pas a rattraper.
    *next = Some(if now > due + period { now } else { due } + period);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_look_changes_nothing() {
        let mut settings = Settings::default();
        let screen = UVec2::new(1920, 1080);
        let needed = |settings: &Settings| Look::new(settings, screen, 1.0).is_needed(settings);
        assert!(!needed(&settings));
        assert_eq!(Preset::of(&settings), Some(Preset::High));
        settings.saturation = 60;
        assert!(needed(&settings));
        settings.saturation = 50;
        settings.color_filter = ColorFilter::Deutan;
        assert!(needed(&settings));
    }

    #[test]
    fn old_settings_lose_the_useless_antialiasing() {
        let read = |text: &str| serde_json::from_str::<AntiAliasing>(text).unwrap();
        assert_eq!(read("\"msaa\""), AntiAliasing::Off);
        for &choice in AntiAliasing::ALL {
            assert_eq!(read(&serde_json::to_string(&choice).unwrap()), choice);
        }
    }

    /// Ceux d'avant les halos les decouvrent ; qui n'en veut pas le reste.
    #[test]
    fn old_settings_get_the_halos() {
        let read = |text: &str| serde_json::from_str::<Glow>(text).unwrap();
        assert_eq!(read("\"off\""), Glow::Objects);
        assert_eq!(read("\"soft\""), Glow::Soft);
        for &glow in Glow::ALL {
            assert_eq!(read(&serde_json::to_string(&glow).unwrap()), glow);
        }
    }

    #[test]
    fn presets_are_recognized() {
        let mut settings = Settings::default();
        for &preset in Preset::ALL {
            preset.apply(&mut settings);
            assert_eq!(Preset::of(&settings), Some(preset));
        }
        settings.antialiasing = AntiAliasing::Smaa;
        assert_eq!(Preset::of(&settings), None);
    }

    #[test]
    fn fsr_renders_fewer_pixels() {
        let screen = UVec2::new(2880, 1800);
        let mut settings = Settings::default();
        assert_eq!(render_size(&settings, screen), screen);
        settings.upscaler = Upscaler::Fsr;
        settings.quality = Quality::Performance;
        assert_eq!(render_size(&settings, screen), screen / 2);
        // Une fenetre reduite.
        assert_eq!(render_size(&settings, UVec2::ZERO), UVec2::ONE);
    }
}
