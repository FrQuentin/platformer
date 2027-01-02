//! L'air de chaque monde : ce qui y flotte (feuilles, lucioles, sable, bulles,
//! etincelles...) et sa brume, dessinee par assets/shaders/mist.wesl. Rien que
//! du decor, toujours derriere le sol et ceux qui marchent.

use std::f32::consts::{PI, TAU};

use bevy::{
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

use crate::{
    art::{Art, Retouch},
    camera::GameCamera,
    dark::SHINE,
    gleam::Gleam,
    graphics::Amount,
    level::{Level, LevelEntity, SEA_LEVEL, Theme},
    particles::{image, picture},
    physics::{TILE, step},
    settings::Settings,
};

/// Devant le decor, derriere le sol. La brume est juste derriere.
const DEPTH: f32 = -1.0;
const MIST_DEPTH: f32 = -1.2;

/// Comment ca brille.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Look {
    /// Toujours pareil, plus ou moins transparent.
    Steady(f32),
    /// Comme une braise.
    Flicker,
    /// S'allume et s'eteint tout doucement, comme une luciole.
    Blink,
    /// Brille un instant de temps en temps.
    Twinkle,
    /// Une seconde seulement, une fois par ce nombre de secondes.
    Rare(f32),
}

/// Comment ca tourne.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Turn {
    Never,
    /// Se balance de cet angle, comme une feuille.
    Swing(f32),
    /// Tourne sur soi, a cette vitesse.
    Spin(f32),
    /// Sa tete, a gauche de l'image, va devant.
    Ahead,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Moves {
    /// Largeur du balancement.
    sway: f32,
    /// Va et vient dans tous les sens, jusqu'a cette distance.
    wander: f32,
    /// Force des rafales : 0, un vent regulier ; 1, il s'arrete entre deux.
    gust: f32,
    turn: Turn,
    look: Look,
}

/// Ce qui flotte dans l'air d'un monde. Il y en a toujours autant : ce qui
/// sort de l'ecran rentre de l'autre cote.
#[derive(Component, Clone, Copy)]
pub struct Drifting {
    /// Sa place de depart, de 0 a 1.
    seed: Vec2,
    /// Montre si les particules demandees depassent ce nombre ; 1 : le normal.
    rank: f32,
    /// Vitesse, en unites par seconde.
    speed: Vec2,
    moves: Moves,
    /// Celles qui eclairent se voient aussi dans la foret sans lumiere : d'autres y
    /// volent, devant le noir. Est-ce l'une d'elles ? Rien pour ce qui n'eclaire pas.
    dark: Option<bool>,
}

/// Marge autour de l'ecran, pour entrer et sortir sans etre vu.
const MARGIN: f32 = 24.0;
/// Assez grand pour le recul de la camera devant un boss : si la zone changeait
/// de taille a ce moment, tout glisserait d'un coup.
const SMALLEST: Vec2 = Vec2::new(960.0, 680.0);

fn zone(view: Vec2) -> Vec2 {
    (view + 2.0 * MARGIN).max(SMALLEST)
}

/// Une rafale toutes les neuf secondes.
const GUSTS: f32 = TAU / 9.0;

/// Le chemin fait par le vent depuis le debut, en secondes de vent regulier. Il
/// ne souffle jamais a l'envers.
fn blown(clock: f32, gust: f32) -> f32 {
    clock + gust * (clock * GUSTS).sin() / GUSTS
}

/// L'heure du vent, la meme pour tout ce qu'il pousse.
#[derive(Resource, Default)]
pub struct Wind(f32);

impl Wind {
    /// 1 au plus fort d'une rafale, -1 entre deux.
    pub fn strength(&self) -> f32 {
        (self.0 * GUSTS).cos()
    }
}

impl Drifting {
    fn swing(&self, clock: f32) -> f32 {
        (clock * 1.3 + self.seed.x * 40.0).sin()
    }

    /// Sa place dans le niveau, toujours autour de l'ecran.
    fn place(&self, clock: f32, camera: Vec2, view: Vec2) -> Vec2 {
        let size = zone(view);
        let corner = camera - size / 2.0;
        let wind = Vec2::new(blown(clock, self.moves.gust), clock);
        // Deux ondes par axe : il ne repasse jamais au meme endroit.
        let (a, b) = (self.seed.x * 50.0, self.seed.y * 50.0);
        let roam = Vec2::new(
            0.6 * (clock * 0.7 + a).sin() + 0.4 * (clock * 1.9 + b).sin(),
            0.6 * (clock * 0.9 + b).cos() + 0.4 * (clock * 2.3 + a).sin(),
        );
        let moved = self.seed * size
            + self.speed * wind
            + Vec2::X * self.moves.sway * self.swing(clock)
            + roam * self.moves.wander
            - corner;
        corner + moved.rem_euclid(size)
    }

    fn angle(&self, clock: f32) -> f32 {
        match self.moves.turn {
            Turn::Never => 0.0,
            Turn::Swing(angle) => angle * self.swing(clock),
            Turn::Spin(speed) => {
                let side = if self.seed.y < 0.5 { -1.0 } else { 1.0 };
                self.seed.x * TAU + side * speed * clock
            }
            Turn::Ahead => self.speed.to_angle() - PI,
        }
    }

    fn alpha(&self, clock: f32) -> f32 {
        let seed = self.seed.y * 50.0;
        let wave = |speed: f32| 0.5 + 0.5 * (clock * speed + seed).sin();
        match self.moves.look {
            Look::Steady(alpha) => alpha,
            Look::Flicker => 0.3 + 0.7 * wave(7.0),
            Look::Blink => {
                let wave = wave(1.7);
                wave * wave * (3.0 - 2.0 * wave)
            }
            Look::Twinkle => 0.12 + 0.88 * wave(2.6).powi(4),
            Look::Rare(period) => {
                let since = (clock + self.seed.x * 7.0 * period).rem_euclid(period);
                (since.min(1.0) * PI).sin().max(0.0)
            }
        }
    }
}

/// Tout ce qui flotte de la meme facon.
struct Flock {
    count: usize,
    /// Sa petite image ; la grosse est juste apres.
    image: usize,
    /// Les images blanches prennent ces couleurs, chacune la sienne.
    colors: &'static [Color],
    /// Vitesse la plus lente, et ce qui s'y ajoute au hasard.
    speed: Vec2,
    vary: Vec2,
    moves: Moves,
    /// La largeur de son halo, s'il eclaire.
    halo: Option<f32>,
}

const fn flock(count: usize, image: usize, speed: (f32, f32), vary: (f32, f32)) -> Flock {
    Flock {
        count,
        image,
        colors: &[Color::WHITE],
        speed: Vec2::new(speed.0, speed.1),
        vary: Vec2::new(vary.0, vary.1),
        moves: Moves {
            sway: 0.0,
            wander: 0.0,
            gust: 0.0,
            turn: Turn::Never,
            look: Look::Steady(0.85),
        },
        halo: None,
    }
}

impl Flock {
    fn colors(self, colors: &'static [Color]) -> Self {
        Self { colors, ..self }
    }

    fn moves(mut self, change: impl FnOnce(&mut Moves)) -> Self {
        change(&mut self.moves);
        self
    }

    fn halo(self, reach: f32) -> Self {
        Self {
            halo: Some(reach),
            ..self
        }
    }
}

const fn rgb(red: u8, green: u8, blue: u8) -> Color {
    Color::srgb_u8(red, green, blue)
}

const FIREFLIES: &[Color] = &[rgb(226, 255, 110), rgb(255, 232, 110), rgb(190, 255, 130)];
const CRYSTALS: &[Color] = &[rgb(120, 220, 255), rgb(255, 180, 90)];
const DUST: &[Color] = &[rgb(214, 160, 130)];
const HAZE: &[Color] = &[rgb(255, 228, 160)];
const FROST: &[Color] = &[rgb(255, 255, 255), rgb(190, 236, 255)];
const SUNLIGHT: &[Color] = &[rgb(255, 236, 150)];
const STARS: &[Color] = &[
    rgb(255, 255, 255),
    rgb(170, 210, 255),
    rgb(255, 226, 170),
    rgb(214, 180, 255),
];
const SUGAR: &[Color] = &[
    rgb(255, 92, 150),
    rgb(90, 214, 190),
    rgb(255, 208, 70),
    rgb(170, 120, 255),
    rgb(255, 255, 255),
];
const PLANKTON: &[Color] = &[rgb(110, 255, 226), rgb(130, 190, 255)];
const SNOW: &[Color] = &[rgb(150, 190, 214)];
const NEON: &[Color] = &[rgb(255, 70, 200), rgb(60, 240, 255), rgb(170, 110, 255)];
const ASH: &[Color] = &[rgb(150, 138, 152), rgb(104, 92, 110)];
const SPRAY: &[Color] = &[rgb(226, 246, 255)];

/// Ce qui flotte dans l'air de ce monde.
fn flocks(theme: Theme) -> Vec<Flock> {
    match theme {
        // Les feuilles volent par rafales, avec des graines de pissenlit.
        Theme::Meadow => vec![
            flock(26, image::LEAF, (-46.0, -22.0), (-34.0, -18.0)).moves(|moves| {
                (moves.sway, moves.gust) = (22.0, 0.85);
                moves.turn = Turn::Spin(1.4);
            }),
            flock(14, image::SEED, (-26.0, -5.0), (-14.0, -7.0)).moves(|moves| {
                (moves.sway, moves.gust) = (10.0, 0.7);
                moves.turn = Turn::Swing(0.35);
            }),
        ],
        // La lave rougeoie, et des cristaux scintillent dans la poussiere.
        Theme::Cave => vec![
            flock(22, image::EMBER, (4.0, 18.0), (8.0, 26.0)).moves(|moves| {
                (moves.sway, moves.look) = (12.0, Look::Flicker);
            }),
            flock(26, image::MOTE, (-3.0, -7.0), (6.0, -8.0))
                .colors(DUST)
                .moves(|moves| (moves.wander, moves.look) = (10.0, Look::Steady(0.6))),
            flock(9, image::GLINT, (0.0, 0.0), (2.0, 2.0))
                .colors(CRYSTALS)
                .moves(|moves| moves.look = Look::Twinkle)
                .halo(1.6 * TILE),
        ],
        // Le vent souffle fort, presque a l'horizontale.
        Theme::Desert => vec![
            flock(84, image::SAND, (-170.0, -8.0), (-170.0, -14.0))
                .moves(|moves| moves.gust = 0.55),
            flock(34, image::MOTE, (-90.0, 4.0), (-70.0, 12.0))
                .colors(HAZE)
                .moves(|moves| {
                    (moves.sway, moves.gust) = (14.0, 0.55);
                    moves.look = Look::Steady(0.7);
                }),
        ],
        // La neige, et le givre qui scintille au soleil.
        Theme::Ice => vec![
            flock(120, image::SNOW, (-26.0, -38.0), (-16.0, -40.0))
                .moves(|moves| (moves.sway, moves.gust) = (8.0, 0.7)),
            flock(14, image::GLINT, (-6.0, -8.0), (4.0, -6.0))
                .colors(FROST)
                .moves(|moves| moves.look = Look::Twinkle),
        ],
        Theme::Haunted => vec![
            flock(26, image::SNOW, (-3.0, 1.0), (6.0, 3.0))
                .colors(FIREFLIES)
                .moves(|moves| (moves.wander, moves.look) = (44.0, Look::Blink))
                .halo(1.9 * TILE),
        ],
        // Des plumes, et de la lumiere.
        Theme::Clouds => vec![
            flock(14, image::FEATHER, (-10.0, -14.0), (-8.0, -12.0)).moves(|moves| {
                (moves.sway, moves.turn) = (34.0, Turn::Swing(0.7));
                moves.look = Look::Steady(0.95);
            }),
            flock(20, image::GLINT, (-6.0, 4.0), (-6.0, 6.0))
                .colors(SUNLIGHT)
                .moves(|moves| moves.look = Look::Twinkle),
        ],
        // La suie monte, les etincelles tombent.
        Theme::Factory => vec![
            flock(26, image::MOTE, (10.0, 16.0), (12.0, 20.0))
                .colors(ASH)
                .moves(|moves| (moves.sway, moves.look) = (12.0, Look::Steady(0.8))),
            flock(20, image::EMBER, (-8.0, -90.0), (16.0, -90.0))
                .moves(|moves| moves.look = Look::Flicker),
        ],
        // De la poussiere d'etoiles, et parfois une etoile filante.
        Theme::Space => vec![
            flock(44, image::GLINT, (-3.0, -1.0), (-5.0, -2.0))
                .colors(STARS)
                .moves(|moves| moves.look = Look::Twinkle),
            flock(3, image::STREAK, (-460.0, -170.0), (-120.0, -40.0)).moves(|moves| {
                (moves.turn, moves.look) = (Turn::Ahead, Look::Rare(9.0));
            }),
        ],
        Theme::Candy => vec![
            flock(40, image::SUGAR, (-6.0, -22.0), (-8.0, -24.0))
                .colors(SUGAR)
                .moves(|moves| {
                    (moves.sway, moves.turn) = (10.0, Turn::Spin(1.6));
                    moves.look = Look::Steady(1.0);
                }),
        ],
        // Les bulles, le plancton qui luit, et la neige des profondeurs.
        Theme::Ocean => vec![
            flock(30, image::BUBBLE, (0.0, 26.0), (0.0, 26.0)).moves(|moves| moves.sway = 5.0),
            flock(16, image::SNOW, (-3.0, 1.0), (6.0, 3.0))
                .colors(PLANKTON)
                .moves(|moves| (moves.wander, moves.look) = (26.0, Look::Blink))
                .halo(1.7 * TILE),
            flock(36, image::MOTE, (-4.0, -9.0), (-4.0, -10.0))
                .colors(SNOW)
                .moves(|moves| (moves.sway, moves.look) = (6.0, Look::Steady(0.55))),
        ],
        // Une pluie de donnees, et des pixels qui s'en echappent.
        Theme::Neon => vec![
            flock(26, image::STREAK, (0.0, -190.0), (0.0, -190.0))
                .colors(NEON)
                .moves(|moves| {
                    (moves.turn, moves.look) = (Turn::Ahead, Look::Steady(0.6));
                }),
            flock(24, image::PIXEL, (0.0, 16.0), (0.0, 26.0))
                .colors(NEON)
                .moves(|moves| moves.look = Look::Flicker),
        ],
        Theme::Castle => vec![
            flock(50, image::EMBER, (10.0, 30.0), (16.0, 45.0)).moves(|moves| {
                (moves.sway, moves.look) = (12.0, Look::Flicker);
            }),
            flock(34, image::MOTE, (-8.0, -16.0), (-10.0, -18.0))
                .colors(ASH)
                .moves(|moves| (moves.sway, moves.look) = (16.0, Look::Steady(0.85))),
        ],
        // La brise emporte des petales, et la mer scintille.
        Theme::Island => vec![
            flock(22, image::PETAL, (-34.0, -14.0), (-22.0, -14.0)).moves(|moves| {
                (moves.sway, moves.gust) = (20.0, 0.6);
                (moves.turn, moves.look) = (Turn::Spin(1.1), Look::Steady(0.95));
            }),
            flock(16, image::GLINT, (-4.0, 2.0), (-4.0, 4.0))
                .colors(SUNLIGHT)
                .moves(|moves| moves.look = Look::Twinkle),
        ],
        // Les embruns, pousses par le vent du large.
        Theme::Pirate => vec![
            flock(46, image::SPRAY, (-120.0, -34.0), (-90.0, -40.0))
                .colors(SPRAY)
                .moves(|moves| {
                    moves.gust = 0.75;
                    moves.look = Look::Steady(0.8);
                }),
        ],
    }
}

/// La brume d'un monde.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Mist {
    color: Color,
    /// 0 : rien, 1 : on ne voit plus le decor.
    thick: f32,
    /// Au-dessus de cette hauteur, il n'y en a plus.
    top: f32,
    wind: f32,
    gust: f32,
}

fn mist(theme: Theme) -> Option<Mist> {
    let (color, thick, top, wind, gust) = match theme {
        // L'air y est limpide.
        Theme::Meadow | Theme::Space | Theme::Neon | Theme::Island => return None,
        Theme::Cave => (rgb(255, 110, 50), 0.3, 260.0, 8.0, 0.0),
        Theme::Desert => (rgb(244, 204, 132), 0.5, 380.0, -120.0, 0.55),
        Theme::Ice => (rgb(240, 250, 255), 0.5, 280.0, -45.0, 0.7),
        Theme::Haunted => (rgb(150, 132, 206), 0.55, 270.0, -10.0, 0.0),
        Theme::Clouds => (rgb(255, 255, 255), 0.5, 260.0, -14.0, 0.0),
        Theme::Factory => (rgb(92, 78, 88), 0.55, 700.0, 14.0, 0.0),
        Theme::Candy => (rgb(255, 176, 220), 0.5, 240.0, -8.0, 0.0),
        Theme::Ocean => (rgb(124, 206, 222), 0.5, 400.0, -9.0, 0.0),
        Theme::Castle => (rgb(96, 30, 64), 0.6, 420.0, 12.0, 0.0),
        Theme::Pirate => (rgb(226, 226, 244), 0.55, 380.0, -26.0, 0.75),
    };
    Some(Mist {
        color,
        thick,
        top,
        wind,
        gust,
    })
}

pub fn spawn_weather(commands: &mut Commands, art: &Art, level: &Level) {
    let theme = level.theme;
    if let Some(mist) = mist(theme) {
        commands.spawn((
            LevelEntity,
            mist,
            Transform::from_xyz(0.0, -1000.0, MIST_DEPTH),
            Visibility::default(),
        ));
    }
    // Un compte commun : deux sortes ne partent pas des memes places.
    let mut n: f32 = 0.5;
    // Le noir commence quelque part, et va jusqu'au bout du niveau.
    let has_dark = level.is_dark(f32::INFINITY);
    for flock in flocks(theme) {
        let places: &[_] = match flock.halo {
            None => &[None],
            Some(_) if has_dark => &[Some(false), Some(true)],
            Some(_) => &[Some(false)],
        };
        // Toutes sont la ; `drift` cache celles que le joueur ne veut pas.
        let count = (flock.count as f32 * Amount::Many.ratio()) as usize;
        for (&dark, i) in places
            .iter()
            .flat_map(|dark| (0..count).map(move |i| (dark, i)))
        {
            n += 1.0;
            // Bien reparties, sans alignement visible.
            let seed = Vec2::new((n * 0.754_877_7).fract(), (n * 0.569_840_3).fract());
            let big = usize::from(i % 3 == 0);
            let color = flock.colors[i % flock.colors.len()];
            let depth = if dark == Some(true) { SHINE } else { DEPTH };
            let mut one = commands.spawn((
                LevelEntity,
                Drifting {
                    seed,
                    rank: i as f32 / flock.count as f32,
                    speed: flock.speed + flock.vary * (n * 0.618_034).fract(),
                    moves: flock.moves,
                    dark,
                },
                Sprite {
                    color,
                    ..picture(art, flock.image + big)
                },
                Transform::from_xyz(0.0, -1000.0, depth),
            ));
            if let Some(reach) = flock.halo {
                one.insert(Gleam::calm(color, reach, 0.5));
            }
        }
    }
}

pub fn drift(
    time: Res<Time>,
    settings: Res<Settings>,
    level: Res<Level>,
    mut wind: ResMut<Wind>,
    camera: Single<(&Transform, &Projection), With<GameCamera>>,
    mut drifting: Query<(&Drifting, &mut Transform, &mut Sprite), Without<GameCamera>>,
) {
    wind.0 += step(&time);
    let clock = wind.0;
    let (camera, projection) = camera.into_inner();
    let Projection::Orthographic(ortho) = projection else {
        return;
    };
    for (particle, mut transform, mut sprite) in &mut drifting {
        let place = particle.place(clock, camera.translation.truncate(), ortho.area.size());
        // Sa profondeur ne change jamais : son halo garderait l'ancienne.
        transform.translation.x = place.x;
        transform.translation.y = place.y;
        transform.rotation = Quat::from_rotation_z(particle.angle(clock));
        // Rien sous terre : les salles secretes sont fermees. Dans le noir, elles
        // passeraient devant le sol.
        let floor = if particle.dark == Some(true) {
            2.0 * TILE
        } else {
            0.0
        };
        let home = particle
            .dark
            .is_none_or(|dark| dark == level.is_dark(place.x));
        let wanted = particle.rank < settings.particles.ratio();
        // Rien du ciel ne vole dans la mer.
        let soaked = level.is_sea(place.x) && place.y < SEA_LEVEL;
        let visible = wanted && home && !soaked && place.y > floor;
        sprite.fade(if visible { particle.alpha(clock) } else { 0.0 });
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct MistMaterial {
    /// Sa couleur, et son epaisseur.
    #[uniform(0)]
    color: LinearRgba,
    /// Le chemin fait par le vent, l'heure, et sa hauteur.
    #[uniform(1)]
    flow: Vec4,
}

impl Material2d for MistMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/mist.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

pub struct WeatherPlugin;

impl Plugin for WeatherPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<MistMaterial>::default())
            .init_resource::<Wind>()
            .add_systems(PostUpdate, unroll.before(TransformSystems::Propagate));
    }
}

/// Une brume toute neuve recoit son image, aussi grande que l'ecran.
fn unroll(
    mut commands: Commands,
    fresh: Query<(Entity, &Mist), Added<Mist>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<MistMaterial>>,
) {
    for (entity, mist) in &fresh {
        commands.entity(entity).insert((
            Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
            MeshMaterial2d(materials.add(MistMaterial {
                color: mist.color.to_linear().with_alpha(0.0),
                flow: Vec4::ZERO,
            })),
        ));
    }
}

/// La brume suit l'ecran, mais ses volutes restent dans le niveau.
pub fn roll_mist(
    time: Res<Time>,
    settings: Res<Settings>,
    mut clock: Local<f32>,
    camera: Single<(&Transform, &Projection), With<GameCamera>>,
    mut mists: Query<(&Mist, &MeshMaterial2d<MistMaterial>, &mut Transform), Without<GameCamera>>,
    mut materials: ResMut<Assets<MistMaterial>>,
) {
    *clock += step(&time);
    let (camera, projection) = camera.into_inner();
    let Projection::Orthographic(ortho) = projection else {
        return;
    };
    for (mist, material, mut transform) in &mut mists {
        let place = camera.translation.truncate();
        transform.translation = place.extend(MIST_DEPTH);
        transform.scale = zone(ortho.area.size()).extend(1.0);
        if let Some(mut material) = materials.get_mut(&material.0) {
            // Beaucoup de particules ne doit pas tout cacher.
            let thick = mist.thick * settings.particles.ratio().clamp(0.6, 1.2);
            material.color.alpha = thick;
            let travel = mist.wind * blown(*clock, mist.gust);
            material.flow = Vec4::new(travel, *clock, mist.top, 0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAKE: Drifting = Drifting {
        seed: Vec2::new(0.3, 0.9),
        rank: 0.0,
        speed: Vec2::new(-14.0, -60.0),
        moves: Moves {
            sway: 8.0,
            wander: 0.0,
            gust: 0.7,
            turn: Turn::Never,
            look: Look::Steady(0.85),
        },
        dark: None,
    };

    #[test]
    fn the_weather_stays_around_the_screen() {
        let view = Vec2::new(853.0, 480.0);
        for i in 0..2000 {
            let camera = Vec2::new(i as f32 * 7.0, 240.0);
            let offset = (FLAKE.place(i as f32 * 0.1, camera, view) - camera).abs();
            let half = zone(view) / 2.0;
            assert!(offset.x <= half.x + 0.1, "{offset}");
            assert!(offset.y <= half.y + 0.1, "{offset}");
        }
        // Quand seule la camera bouge, le flocon ne la suit pas.
        let still = |x| FLAKE.place(1.0, Vec2::new(x, 240.0), view);
        assert!((still(500.0) - still(501.0)).length() < 0.01);
    }

    /// Le sable file au plus fort de la rafale, et traine entre deux.
    #[test]
    fn a_strong_wind_carries_further() {
        let pace = |clock: f32| blown(clock + 0.1, 0.55) - blown(clock, 0.55);
        for i in 0..90 {
            let clock = i as f32 * 0.1;
            let strength = Wind(clock).strength();
            assert!(strength.abs() < 0.1 || (pace(clock) > 0.1) == (strength > 0.0));
        }
    }

    /// La camera recule de 480 a 538 sur un Mac, et a 624 en 4:3.
    #[test]
    fn nothing_slides_when_the_camera_backs_up() {
        for (aspect, wanted) in [(2880.0 / 1864.0, 538.5), (4.0 / 3.0, 624.0)] {
            let place = |height: f32| {
                let view = Vec2::new(height * aspect, height);
                FLAKE.place(3.0, Vec2::new(14000.0, 240.0), view)
            };
            assert_eq!(place(480.0), place(wanted), "{aspect}");
        }
    }

    fn themes() -> impl Iterator<Item = Theme> {
        let dimensions = Theme::DIMENSIONS.map(|(theme, _)| theme);
        [Theme::Meadow, Theme::Cave].into_iter().chain(dimensions)
    }

    /// Chaque monde a son air a lui, et jamais assez pour ralentir le jeu.
    #[test]
    fn every_world_has_its_own_air() {
        let mut seen = Vec::new();
        for theme in themes() {
            let flocks = flocks(theme);
            let count: usize = flocks.iter().map(|flock| flock.count).sum();
            assert!((20..=140).contains(&count), "{theme:?} {count}");
            assert!(flocks.iter().all(|flock| flock.image + 1 < image::COUNT));
            let air: Vec<_> = flocks
                .iter()
                .map(|flock| (flock.image, flock.colors[0].to_srgba().to_hex()))
                .collect();
            assert!(!seen.contains(&air), "{theme:?}");
            seen.push(air);
        }
    }

    #[test]
    fn the_sheet_has_every_image() {
        let bytes = std::fs::read("assets/particles.png").unwrap();
        // La largeur d'un PNG est ecrite aux octets 16 a 19.
        let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
        assert_eq!(width as usize, image::COUNT * 10);
    }

    #[test]
    fn the_wind_never_blows_backwards() {
        for theme in themes() {
            let gusts = flocks(theme).into_iter().map(|flock| flock.moves.gust);
            for gust in gusts.chain(mist(theme).map(|mist| mist.gust)) {
                for i in 0..600 {
                    let clock = i as f32 / 60.0;
                    assert!(blown(clock + 0.1, gust) > blown(clock, gust), "{theme:?}");
                }
            }
        }
    }

    /// Une etoile filante est rare, et rien ne depasse 1.
    #[test]
    fn everything_shines_in_its_own_way() {
        for theme in themes() {
            for flock in flocks(theme) {
                let one = Drifting {
                    moves: flock.moves,
                    ..FLAKE
                };
                let alphas = (0..1800).map(|i| one.alpha(i as f32 / 60.0));
                assert!(alphas.clone().all(|alpha| (0.0..=1.0).contains(&alpha)));
                if let Look::Rare(_) = flock.moves.look {
                    let lit = alphas.filter(|&alpha| alpha > 0.0).count();
                    assert!((60..400).contains(&lit), "{lit}");
                }
            }
        }
    }
}
