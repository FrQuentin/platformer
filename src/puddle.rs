//! Les flaques de la grotte et de la ville neon, avec leur reflet : une petite
//! camera filme la scene, et chaque flaque la montre a l'envers (voir puddle.wesl).
//! Les pas et les gouttes y font des ronds. Elles ne changent rien au jeu.

use bevy::{
    asset::RenderAssetUsages,
    camera::{ImageRenderTarget, RenderTarget, ScalingMode, visibility::RenderLayers},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType, TextureFormat},
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

use crate::{
    camera::GameCamera,
    level::{Level, LevelEntity, Theme},
    menu::AppState,
    physics::{TILE, step},
    player::Player,
    prints::{PrintSystems, Walk},
    water::scatter,
};

/// Ce que le reflet ne montre pas : les flaques, le dessus du sol, et la carte de
/// lumiere, qui les assombrit deja.
pub const UNSEEN: usize = 1;

/// Devant le sol, derriere tout ce qui marche dessus.
const DEPTH: f32 = 0.04;
/// Ce qui depasse du sol derriere elle, et sa profondeur : voir puddle.wesl.
const BACK: f32 = 12.0;
const DEEP: f32 = 30.0;
/// Un pixel des images du jeu.
const PIXEL: f32 = 2.0;

/// Une flaque toutes les tant de cases, sa moitie en unites, et la place qu'elle
/// laisse a ce qui est pose sur le sol.
const EVERY: i32 = 11;
const HALVES: [f32; 3] = [38.0, 50.0, 64.0];
const ASIDE: f32 = 1.2 * TILE;

/// Les ronds dans l'eau : combien a la fois, et leur vie.
const MOST: usize = 8;
const LIFE: f32 = 1.3;
/// La distance entre deux pas qui en font.
const STRIDE: f32 = 30.0;
/// Le temps entre deux gouttes qui tombent du plafond.
const DRIP: f32 = 3.4;

#[derive(Clone, Copy)]
struct Ripple {
    x: f32,
    age: f32,
    force: f32,
}

#[derive(Component)]
pub struct Puddle {
    /// Son milieu, sur le dessus du sol.
    place: Vec2,
    half: f32,
    ripples: Vec<Ripple>,
    /// Avant la prochaine goutte, et celle qui tombe : ou, et dans combien de temps.
    wait: f32,
    falling: Option<(f32, f32)>,
    drips: u32,
}

impl Puddle {
    fn new(place: Vec2, half: f32) -> Self {
        Self {
            place,
            half,
            ripples: Vec::new(),
            wait: DRIP * chance(place.x as i32, 5),
            falling: None,
            drips: 0,
        }
    }

    /// Ces pattes sont-elles dedans ?
    pub fn holds(&self, feet: Vec2) -> bool {
        // Tout au bord, il n'y a presque plus d'eau.
        (feet.x - self.place.x).abs() < self.half - 6.0 && (feet.y - self.place.y).abs() < 3.0
    }

    fn stir(&mut self, x: f32, force: f32) {
        if self.ripples.len() >= MOST {
            self.ripples.remove(0);
        }
        self.ripples.push(Ripple { x, age: 0.0, force });
    }

    fn advance(&mut self, dt: f32) {
        for ripple in &mut self.ripples {
            ripple.age += dt;
        }
        self.ripples.retain(|ripple| ripple.age < LIFE);
    }
}

/// Un hasard de 0 a 1, toujours le meme pour ces nombres.
fn chance(x: i32, salt: u32) -> f32 {
    let dice = (x as u32)
        .wrapping_mul(2_654_435_761)
        .wrapping_add(salt.wrapping_mul(40_503));
    ((dice ^ (dice >> 15)) % 1000) as f32 / 1000.0
}

/// Les gouttes qui giclent. Rien la ou il n'y a pas de flaques.
fn drops(theme: Theme) -> Option<[Color; 2]> {
    match theme {
        Theme::Cave => Some([Color::srgb_u8(206, 222, 255), Color::srgb_u8(122, 140, 196)]),
        Theme::Neon => Some([Color::srgb_u8(255, 196, 240), Color::srgb_u8(96, 216, 255)]),
        _ => None,
    }
}

/// Leurs places : sur un sol plat, loin des pieges et de ce qui est pose la.
fn places(level: &Level) -> Vec<(Vec2, f32)> {
    if drops(level.theme).is_none() || level.water {
        return Vec::new();
    }
    let mut busy = vec![level.spawn, level.flag];
    busy.extend(level.hazards.iter().map(|hazard| hazard.home));
    busy.extend(level.items.iter().map(|(_, place)| *place));
    busy.extend(&level.plates);
    for (one, other) in level.portals.iter().chain(&level.doors) {
        busy.extend([one, other]);
    }
    let flat = |x: i32, y: i32| {
        let cell = IVec2::new(x, y);
        let top = (y as f32 + 1.0) * TILE;
        level.solid(cell) == '#' && level.bare_top(cell) == Some((top, top))
    };
    let mut found = Vec::new();
    for y in -crate::level::DEPTH..level.height {
        let mut next = 0;
        for x in 0..level.width {
            if x < next {
                continue;
            }
            let half = HALVES[(chance(x, 1) * HALVES.len() as f32) as usize];
            let middle = Vec2::new(x as f32, y as f32 + 1.0) * TILE;
            let (from, to) = (middle.x - half - 8.0, middle.x + half + 8.0);
            let cells = (from / TILE).floor() as i32..=(to / TILE).floor() as i32;
            let free = cells.into_iter().all(|x| flat(x, y))
                && !level.is_dark(to)
                && !busy.iter().any(|place| {
                    (place.x - middle.x).abs() < half + ASIDE
                        && (-TILE..2.0 * TILE).contains(&(place.y - middle.y))
                });
            if free {
                found.push((middle, half));
                next = x + EVERY + (chance(x, 2) * 8.0) as i32;
            }
        }
    }
    found
}

pub fn spawn_puddles(commands: &mut Commands, level: &Level) {
    for (place, half) in places(level) {
        let middle = place + Vec2::Y * (BACK - DEEP) / 2.0;
        commands.spawn((
            LevelEntity,
            Puddle::new(place, half),
            Transform::from_translation(middle.extend(DEPTH)).with_scale(Vec3::new(
                2.0 * half,
                BACK + DEEP,
                1.0,
            )),
            Visibility::default(),
            RenderLayers::layer(UNSEEN),
        ));
    }
}

#[derive(ShaderType, Clone, Default)]
struct Shape {
    /// Son milieu, le dessus du sol, sa moitie, et l'heure.
    place: Vec4,
    /// Le coin en bas a gauche de ce que filme la camera, et ce que l'eau en cache.
    view: Vec4,
    /// La couleur de l'eau, et l'eclat du reflet.
    tint: Vec4,
    /// Leur place, leur age de 0 a 1, et leur force.
    ripples: [Vec4; MOST],
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct PuddleMaterial {
    #[texture(0)]
    scene: Handle<Image>,
    #[uniform(1)]
    shape: Shape,
}

impl Material2d for PuddleMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/puddle.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// La camera qui filme le reflet, un pixel pour un pixel du jeu : il en faut peu.
#[derive(Component)]
struct Mirror;

pub struct PuddlePlugin;

impl Plugin for PuddlePlugin {
    fn build(&self, app: &mut App) {
        let playing = in_state(AppState::Playing);
        app.add_plugins(Material2dPlugin::<PuddleMaterial>::default())
            .add_systems(Startup, spawn_mirror)
            .add_systems(Update, drip.run_if(playing.clone()))
            .add_systems(
                PostUpdate,
                (
                    wade.after(PrintSystems).run_if(playing),
                    reflect
                        .before(bevy::camera::CameraUpdateSystems)
                        .before(TransformSystems::Propagate),
                )
                    .chain(),
            );
    }
}

fn spawn_mirror(mut commands: Commands) {
    commands.spawn((
        Mirror,
        Camera2d,
        Camera {
            order: -1,
            is_active: false,
            ..default()
        },
        Projection::Orthographic(OrthographicProjection::default_2d()),
        Msaa::Off,
    ));
}

/// Les gouttes qui tombent du plafond de la grotte. En ville, c'est la pluie.
fn drip(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    mut puddles: Query<(&mut Puddle, &ViewVisibility)>,
) {
    let (dt, Some(colors)) = (step(&time), drops(level.theme)) else {
        return;
    };
    for (mut puddle, seen) in &mut puddles {
        puddle.advance(dt);
        if let Some((x, left)) = puddle.falling {
            puddle.falling = (left > dt).then_some((x, left - dt));
            if left <= dt {
                puddle.stir(x, 0.5);
            }
        }
        puddle.wait -= dt;
        if puddle.wait > 0.0 || !seen.get() {
            continue;
        }
        puddle.drips += 1;
        let luck = |salt| chance(puddle.place.x as i32, 7 * puddle.drips + salt);
        let x = puddle.place.x + (luck(1) - 0.5) * 1.3 * puddle.half;
        puddle.wait = DRIP * (0.5 + luck(2));
        if level.theme != Theme::Cave {
            puddle.stir(x, 0.35);
            continue;
        }
        // Depuis le premier plafond au-dessus.
        let from = Vec2::new(x, puddle.place.y + 6.0);
        let open = |up: &i32| !level.is_ground(from + Vec2::Y * (*up as f32) * TILE);
        let high = (1..14).take_while(open).last().unwrap_or(0) as f32 * TILE;
        if high >= 3.0 * TILE {
            scatter(
                &mut commands,
                vec![(from + Vec2::Y * high, Vec2::ZERO)],
                colors,
            );
            puddle.falling = Some((x, (2.0 * high / 900.0).sqrt()));
        }
    }
}

/// Ceux qui marchent dedans : des ronds, et des gouttes sous les pattes du heros.
fn wade(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    walkers: Query<(Entity, &Walk, Has<Player>)>,
    mut puddles: Query<&mut Puddle>,
    mut wet: Local<HashMap<Entity, f32>>,
) {
    let (dt, Some(colors)) = (step(&time), drops(level.theme)) else {
        wet.clear();
        return;
    };
    if dt == 0.0 {
        return;
    }
    for (entity, walk, is_hero) in &walkers {
        let feet = walk.feet();
        let Some(mut puddle) = puddles.iter_mut().find(|puddle| puddle.holds(feet)) else {
            wet.remove(&entity);
            continue;
        };
        let moved = walk.moved();
        let fresh = !wet.contains_key(&entity);
        let since = wet.entry(entity).or_insert(0.0);
        *since += moved.x.abs();
        // Il retombe dedans, ou il y pose une patte.
        let falls = fresh && moved.y < -1.0;
        if !falls && !fresh && *since < STRIDE {
            continue;
        }
        *since = 0.0;
        let speed = (moved.x.abs() / dt / 300.0).min(1.0);
        let force = if falls { 1.0 } else { 0.35 + 0.35 * speed };
        puddle.stir(feet.x, force);
        if !is_hero || (!falls && speed < 0.3) {
            continue;
        }
        let count = if falls { 10 } else { 4 };
        let ahead = moved.x.signum() * 45.0 * speed;
        let water = (0..count).map(|i| {
            let side = 2.0 * i as f32 / (count - 1) as f32 - 1.0;
            let luck = chance(i, feet.x as u32);
            let up = (110.0 + 90.0 * force) * (0.6 + 0.5 * luck);
            let velocity = Vec2::new(side * (50.0 + 60.0 * force) + ahead, up);
            (feet + Vec2::new(side * 9.0, 4.0), velocity)
        });
        scatter(&mut commands, water.collect(), colors);
    }
}

/// Filme la scene si une flaque est a l'ecran, et la leur montre.
#[allow(clippy::type_complexity)]
fn reflect(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    game: Single<(&Transform, &Projection), (With<GameCamera>, Without<Mirror>)>,
    mirror: Single<
        (
            &mut Camera,
            &mut RenderTarget,
            &mut Projection,
            &mut Transform,
        ),
        With<Mirror>,
    >,
    puddles: Query<(Entity, &Puddle, Option<&MeshMaterial2d<PuddleMaterial>>)>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut looks: ResMut<Assets<PuddleMaterial>>,
    mut square: Local<Option<Handle<Mesh>>>,
) {
    let (place, projection) = *game;
    let (mut camera, mut target, mut frame, mut stand) = mirror.into_inner();
    let Projection::Orthographic(ortho) = projection else {
        return;
    };
    let middle = place.translation.truncate();
    let seen = Rect::from_corners(ortho.area.min + middle, ortho.area.max + middle);
    let near = |puddle: &Puddle| {
        (puddle.place.x - middle.x).abs() < seen.width() / 2.0 + puddle.half + TILE
            && (puddle.place.y - middle.y).abs() < seen.height() / 2.0 + TILE
    };
    let active = !ortho.area.is_empty() && puddles.iter().any(|(_, puddle, _)| near(puddle));
    if camera.is_active != active {
        camera.is_active = active;
    }
    if !active {
        return;
    }
    // Sur la grille des pixels, sinon le reflet tremble quand la camera glisse.
    let corner = (seen.min / PIXEL).floor() * PIXEL;
    let size = (seen.size() / PIXEL).ceil().as_uvec2() + 1;
    let view = size.as_vec2() * PIXEL;
    let current = target.as_image().filter(|&image| {
        let image = images.get(image);
        image.is_some_and(|image| image.size() == size)
    });
    let scene = match current {
        Some(image) => image.clone(),
        None => {
            let format = TextureFormat::Rgba8UnormSrgb;
            let mut image = Image::new_target_texture(size.x, size.y, format, None);
            image.asset_usage = RenderAssetUsages::default();
            let image = images.add(image);
            *target = RenderTarget::Image(ImageRenderTarget {
                handle: image.clone(),
                scale_factor: 1.0,
            });
            *frame = Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::Fixed {
                    width: view.x,
                    height: view.y,
                },
                ..OrthographicProjection::default_2d()
            });
            image
        }
    };
    stand.translation = (corner + view / 2.0).extend(place.translation.z);

    // Les lumieres de la ville s'y voient plus que les murs de la grotte.
    let (tint, murk) = match level.theme {
        Theme::Neon => (Vec4::new(0.035, 0.02, 0.10, 1.5), 0.14),
        _ => (Vec4::new(0.05, 0.13, 0.32, 1.35), 0.34),
    };
    for (entity, puddle, look) in &puddles {
        if !near(puddle) {
            continue;
        }
        let mut ripples = [Vec4::ZERO; MOST];
        for (slot, ripple) in ripples.iter_mut().zip(&puddle.ripples) {
            *slot = Vec4::new(ripple.x, ripple.age / LIFE, ripple.force, 0.0);
        }
        let Vec2 { x, y } = puddle.place;
        let shape = Shape {
            place: Vec4::new(x, y, puddle.half, time.elapsed_secs_wrapped()),
            view: corner.extend(murk).extend(0.0),
            tint,
            ripples,
        };
        if let Some(look) = look {
            if let Some(mut look) = looks.get_mut(&look.0) {
                (look.scene, look.shape) = (scene.clone(), shape);
            }
            continue;
        }
        let mesh = square.get_or_insert_with(|| meshes.add(Rectangle::new(1.0, 1.0)));
        let look = looks.add(PuddleMaterial {
            scene: scene.clone(),
            shape,
        });
        commands
            .entity(entity)
            .insert((Mesh2d(mesh.clone()), MeshMaterial2d(look)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    #[test]
    fn only_the_cave_and_the_city_have_some() {
        let levels = Levels::load();
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            let found = places(&level);
            let wanted = matches!(level.theme, Theme::Cave | Theme::Neon);
            assert_eq!(found.len() >= 6, wanted, "{number} : {}", found.len());
            assert!(wanted || found.is_empty(), "{number}");
        }
    }

    /// Jamais au bord d'un trou, ni sous un mur.
    #[test]
    fn they_lie_on_flat_ground() {
        let levels = Levels::load();
        for number in [3, 12] {
            let level = Level::new(levels.get(number).unwrap());
            for (place, half) in places(&level) {
                for x in [-half, 0.0, half] {
                    let edge = place + Vec2::X * x;
                    assert!(level.is_ground(edge - Vec2::Y), "{number} {place}");
                    assert!(!level.is_ground(edge + Vec2::Y), "{number} {place}");
                }
            }
        }
    }

    #[test]
    fn ripples_fade_away() {
        let mut puddle = Puddle::new(Vec2::new(100.0, 64.0), 50.0);
        assert!(puddle.holds(Vec2::new(120.0, 64.0)));
        assert!(!puddle.holds(Vec2::new(120.0, 90.0)));
        assert!(!puddle.holds(Vec2::new(160.0, 64.0)));
        (0..20).for_each(|_| puddle.stir(100.0, 1.0));
        assert_eq!(puddle.ripples.len(), MOST);
        puddle.advance(LIFE);
        assert!(puddle.ripples.is_empty());
    }
}
