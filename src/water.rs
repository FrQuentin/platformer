//! L'eau vivante : la mer se creuse et ondule quand on y plonge, clapote contre
//! les bords, laisse passer la lumiere, et des bulles remontent du fond. Dessinee
//! par assets/shaders/water.wesl, avec les images de liquids.png.

use std::collections::HashMap;

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, Material2dPlugin},
};

use crate::{
    art::{Art, liquid},
    bits::{Bit, Toss, throw},
    camera::GameCamera,
    enemy::Enemy,
    gleam::add_light,
    graphics::{Amount, Glow},
    level::{DEPTH, HEIGHT, Level, LevelEntity, SEA_LEVEL, Theme},
    menu::AppState,
    particles::{image, picture},
    pet::Pet,
    physics::{TILE, step},
    player::Player,
    settings::Settings,
    tanuki::Tanuki,
};

/// Le haut de la case ou est la surface.
const TOP: f32 = 2.0 * TILE;
/// De la place au-dessus pour les plus hautes vagues.
const CRESTS: f32 = 48.0;
/// Autant de remous a la fois, comme dans water.wesl.
const MOST: usize = 16;
/// Au-dela, un remous s'est calme.
const CALM: f32 = 3.2;
/// Entre deux remous de celui qui nage a la surface.
const WAKE: f32 = 26.0;
const NEAR_SURFACE: f32 = 20.0;
/// En dessous de cette vitesse, on y entre sans eclabousser.
const PLUNGE: f32 = 250.0;
/// Le jet du milieu part quand le creux se referme.
const JET: f32 = 0.17;

/// L'eau remuee : ou, depuis quand, et avec quelle force (de 0 a 1).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Ripple {
    x: f32,
    age: f32,
    force: f32,
}

impl Ripple {
    /// Ce qu'il en reste.
    fn left(&self) -> f32 {
        self.force * (-1.5 * self.age).exp()
    }
}

#[derive(Resource, Default)]
pub struct Water {
    clock: f32,
    ripples: Vec<Ripple>,
    /// Les jets a venir : leur place, le temps qui reste, et leur force.
    jets: Vec<(Vec2, f32, f32)>,
}

impl Water {
    fn stir(&mut self, x: f32, force: f32) {
        if self.ripples.len() >= MOST {
            // Le plus faible laisse sa place.
            let weakest = (0..MOST)
                .min_by(|&a, &b| self.ripples[a].left().total_cmp(&self.ripples[b].left()));
            if let Some(weakest) = weakest {
                self.ripples.swap_remove(weakest);
            }
        }
        self.ripples.push(Ripple { x, age: 0.0, force });
    }

    fn advance(&mut self, dt: f32) {
        self.clock += dt;
        for ripple in &mut self.ripples {
            ripple.age += dt;
        }
        self.ripples.retain(|ripple| ripple.age < CALM);
    }
}

/// L'ecume et l'eau de cette mer.
fn drops(theme: Theme) -> [Color; 2] {
    if theme == Theme::Pirate {
        [Color::srgb_u8(255, 230, 208), Color::srgb_u8(90, 124, 192)]
    } else {
        [Color::srgb_u8(214, 246, 255), Color::srgb_u8(74, 175, 214)]
    }
}

/// Un plongeon : une couronne de gouttes, de l'ecume, puis un jet au milieu, des
/// remous et des bulles. `force` : de 0, une petite bete, a 1, une grande chute.
pub fn splash(commands: &mut Commands, place: Vec2, force: f32) {
    commands.queue(move |world: &mut World| {
        let level = world.get_resource::<Level>();
        let colors = drops(level.map_or(Theme::Island, |level| level.theme));
        let bathing = level.is_some_and(|level| level.is_bathing(place.x));
        if let Some(mut water) = world.get_resource_mut::<Water>() {
            water.stir(place.x, force);
            if force > 0.45 {
                water.jets.push((place, JET, force));
            }
        }
        let mut commands = world.commands();
        crown(&mut commands, place, force, colors);
        if bathing {
            let count = 4 + (10.0 * force) as usize;
            commands.queue(move |world: &mut World| {
                for i in 0..count {
                    let luck = (i as f32 * 0.618_034 + 0.3).fract();
                    let shift = Vec2::new((luck - 0.5) * 44.0, -14.0 - 60.0 * force * luck);
                    // Il les entraine vers le fond, puis elles remontent.
                    release(world, place + shift, -90.0 * force * luck, i, 6.0);
                }
            });
        }
        world.flush();
    });
}

fn crown(commands: &mut Commands, place: Vec2, force: f32, colors: [Color; 2]) {
    let count = 14 + (22.0 * force) as usize;
    let mut water = Vec::new();
    for i in 0..count {
        let side = 2.0 * i as f32 / (count - 1) as f32 - 1.0;
        let luck = (i as f32 * 0.618_034).fract();
        let velocity = Vec2::new(
            side * (70.0 + 120.0 * force) * (0.7 + 0.5 * luck),
            (190.0 + 260.0 * force) * (1.0 - 0.5 * side.abs()) * (0.6 + 0.5 * luck),
        );
        water.push((place + Vec2::new(side * 14.0, 3.0), velocity));
    }
    scatter(commands, water, colors);
    // L'ecume file de chaque cote, a ras de l'eau.
    for side in [-1.0, 1.0] {
        for i in 0..2 {
            let i = i as f32;
            let toss = Toss {
                velocity: Vec2::new(side * (50.0 + 55.0 * i) * (0.5 + force), 34.0 - 12.0 * i),
                gravity: 60.0,
                life: 0.45,
            };
            let from = place + Vec2::new(side * 10.0, 4.0);
            throw(commands, from, Bit::Dust, colors[0], toss);
        }
    }
}

/// Le jet qui jaillit quand l'eau se referme : une colonne, grosse en bas.
fn spout(commands: &mut Commands, place: Vec2, force: f32, colors: [Color; 2]) {
    let water = (0..12)
        .map(|i| {
            let up = 1.0 - 0.06 * i as f32;
            let side = ((i * 5 % 7) as f32 - 3.0) * 4.0;
            (place + Vec2::Y * 3.0, Vec2::new(side, 460.0 * force * up))
        })
        .collect();
    scatter(commands, water, colors);
}

/// Une goutte : elle retombe, et disparait dans la mer.
#[derive(Component)]
struct Droplet {
    velocity: Vec2,
    age: f32,
}

/// Lance ces gouttes, chacune d'ou elle part et a sa vitesse.
fn scatter(commands: &mut Commands, water: Vec<(Vec2, Vec2)>, colors: [Color; 2]) {
    commands.queue(move |world: &mut World| {
        let (Some(art), Some(settings)) = (
            world.get_resource::<Art>(),
            world.get_resource::<Settings>(),
        ) else {
            return;
        };
        let few = settings.particles == Amount::Few;
        // Une grosse, trois moyennes, deux petites.
        const SIZES: [usize; 6] = [
            image::SNOW + 1,
            image::SNOW,
            image::MOTE + 1,
            image::SNOW,
            image::MOTE + 1,
            image::SNOW,
        ];
        let drops: Vec<_> = water
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !few || i % 2 == 0)
            .map(|(i, (place, velocity))| {
                let sprite = Sprite {
                    color: colors[usize::from(i % 3 == 1)],
                    ..picture(art, SIZES[i % SIZES.len()])
                };
                let droplet = Droplet { velocity, age: 0.0 };
                let place = Transform::from_translation(place.extend(3.5));
                (LevelEntity, droplet, sprite, place)
            })
            .collect();
        world.spawn_batch(drops);
    });
}

fn fall(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    mut droplets: Query<(Entity, &mut Droplet, &mut Transform)>,
) {
    let dt = step(&time);
    for (entity, mut droplet, mut transform) in &mut droplets {
        droplet.age += dt;
        droplet.velocity.y -= 900.0 * dt;
        transform.translation += (droplet.velocity * dt).extend(0.0);
        let place = transform.translation.truncate();
        let back = droplet.velocity.y < 0.0 && level.is_sea(place.x) && place.y < SEA_LEVEL;
        if back || level.is_ground(place) || droplet.age > 2.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Une bulle qui remonte, et eclate a la surface.
#[derive(Component)]
struct Rising {
    /// Vitesse : elle accelere jusqu'a la sienne.
    velocity: Vec2,
    top: f32,
    seed: f32,
    age: f32,
    life: f32,
}

fn release(world: &mut World, place: Vec2, up: f32, i: usize, life: f32) {
    let Some(art) = world.get_resource::<Art>() else {
        return;
    };
    let big = usize::from(i % 3 == 1);
    let sprite = picture(art, image::BUBBLE + big);
    let rising = Rising {
        velocity: Vec2::new(((i % 5) as f32 - 2.0) * 12.0, up),
        top: 58.0 + 26.0 * big as f32 + 5.0 * (i % 4) as f32,
        seed: i as f32 * 2.4 + place.x,
        age: 0.0,
        life,
    };
    let place = Transform::from_translation(place.extend(3.3));
    world.spawn((LevelEntity, rising, sprite, place));
}

/// Les bulles que souffle le heros sous l'eau.
pub fn blow_bubbles(commands: &mut Commands, mouth: Vec2, count: usize) {
    commands.queue(move |world: &mut World| {
        for i in 0..count {
            let shift = i as f32 - (count as f32 - 1.0) / 2.0;
            release(world, mouth + Vec2::X * shift * 9.0, 40.0, i, 2.4);
        }
    });
}

fn rise(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    mut bubbles: Query<(Entity, &mut Rising, &mut Transform, &mut Sprite)>,
) {
    let dt = step(&time);
    for (entity, mut bubble, mut transform, mut sprite) in &mut bubbles {
        bubble.age += dt;
        let ease = 1.0 - (-3.0 * dt).exp();
        let goal = Vec2::new(0.0, bubble.top);
        let change = (goal - bubble.velocity) * ease;
        bubble.velocity += change;
        let sway = 14.0 * (bubble.age * 5.0 + bubble.seed).sin();
        transform.translation += ((bubble.velocity + Vec2::X * sway) * dt).extend(0.0);
        let place = transform.translation.truncate();
        if !level.swims(place) {
            // Deux gouttelettes, la ou elle a eclate.
            let pop = [-1.0, 1.0].map(|side| (place, Vec2::new(24.0 * side, 90.0)));
            scatter(&mut commands, pop.to_vec(), drops(level.theme));
            commands.entity(entity).despawn();
        } else if bubble.age > bubble.life || level.is_ground(place) {
            commands.entity(entity).despawn();
        }
        let left = (bubble.life - bubble.age) * 3.0;
        sprite.color.set_alpha(left.clamp(0.0, 1.0));
    }
}

/// Du fond de la mer remontent des chapelets de bulles.
fn seep(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    settings: Res<Settings>,
    camera: Single<(&Transform, &Projection), With<GameCamera>>,
    mut wait: Local<(f32, usize)>,
) {
    wait.0 -= step(&time);
    if wait.0 > 0.0 {
        return;
    }
    wait.0 = if settings.particles == Amount::Few {
        1.1
    } else {
        0.45
    };
    wait.1 += 1;
    let (camera, projection) = camera.into_inner();
    let Projection::Orthographic(ortho) = projection else {
        return;
    };
    let luck = (wait.1 as f32 * 0.618_034).fract();
    let x = camera.translation.x + (luck - 0.5) * ortho.area.width();
    if !level.is_bathing(x) {
        return;
    }
    let steps = (SEA_LEVEL + DEPTH as f32 * TILE) as usize / 8;
    let floor = (1..steps)
        .map(|i| Vec2::new(x, SEA_LEVEL - 8.0 * i as f32))
        .find(|&place| level.is_ground(place));
    let Some(floor) = floor else {
        return;
    };
    let (first, count) = (wait.1, 1 + wait.1 % 3);
    commands.queue(move |world: &mut World| {
        for i in 0..count {
            let place = floor + Vec2::new(0.0, 10.0 + 9.0 * i as f32);
            release(world, place, 10.0, first + i, 8.0);
        }
    });
}

/// Ceux qui entrent dans la mer, en sortent ou y nagent la remuent. Le plongeon
/// du heros est dans player.rs : il s'entend aussi.
#[allow(clippy::type_complexity)]
fn stir(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    mut water: ResMut<Water>,
    bodies: Query<
        (Entity, &Transform, Has<Player>),
        Or<(With<Player>, With<Pet>, With<Enemy>, With<Tanuki>)>,
    >,
    // Sa place d'avant, et son chemin depuis son dernier remous.
    mut before: Local<HashMap<Entity, (Vec2, f32)>>,
) {
    let dt = step(&time);
    if !level.theme.has_sea() || dt <= 0.0 {
        before.clear();
        return;
    }
    let mut now = HashMap::new();
    for (entity, transform, hero) in &bodies {
        let place = transform.translation.truncate();
        if !level.is_sea(place.x) {
            continue;
        }
        let (last, mut path) = before.get(&entity).copied().unwrap_or((place, 0.0));
        let moved = place - last;
        // Un portail ne fait pas de vagues.
        if moved.length() < 2.0 * TILE {
            if (last.y > SEA_LEVEL) != (place.y > SEA_LEVEL) {
                let speed = moved.y.abs() / dt;
                if hero || speed < PLUNGE {
                    water.stir(place.x, 0.22);
                } else {
                    splash(&mut commands, Vec2::new(place.x, SEA_LEVEL), 0.3);
                }
            }
            if (place.y - SEA_LEVEL).abs() < NEAR_SURFACE {
                path += moved.x.abs();
            }
            if path > WAKE {
                path = 0.0;
                water.stir(place.x + 8.0 * moved.x.signum(), 0.16);
            }
        }
        now.insert(entity, (place, path));
    }
    *before = now;
}

/// Une etendue d'eau, d'un bord a l'autre.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Sea {
    left: f32,
    right: f32,
    theme: Theme,
    /// Devant les nageurs, ou derriere eux ?
    front: bool,
}

/// La lumiere qui descend dans l'eau.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Rays {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
    force: f32,
}

/// Les colonnes d'eau qui se suivent, en unites.
fn pools(columns: impl Iterator<Item = bool>) -> Vec<(f32, f32)> {
    let mut pools = Vec::new();
    let mut start = None;
    let mut count = 0;
    for (x, wet) in columns.enumerate() {
        count = x + 1;
        match (start, wet) {
            (None, true) => start = Some(x),
            (Some(from), false) => {
                pools.push((from as f32 * TILE, x as f32 * TILE));
                start = None;
            }
            _ => {}
        }
    }
    pools.extend(start.map(|from| (from as f32 * TILE, count as f32 * TILE)));
    pools
}

/// La mer, et la lumiere sous l'eau. `wet` : les colonnes ou l'on voit la mer.
pub fn spawn_water(commands: &mut Commands, level: &Level, wet: impl Iterator<Item = bool>) {
    let theme = level.theme;
    let floor = -DEPTH as f32 * TILE;
    let place = |left: f32, right: f32, bottom: f32, top: f32, z: f32| {
        let middle = Vec3::new((left + right) / 2.0, (bottom + top) / 2.0, z);
        let size = Vec3::new(right - left, top - bottom, 1.0);
        (
            LevelEntity,
            Transform::from_translation(middle).with_scale(size),
            Visibility::default(),
        )
    };
    if level.water {
        let (right, top) = (level.width as f32 * TILE, HEIGHT as f32 * TILE);
        let rays = Rays {
            left: 0.0,
            right,
            top,
            bottom: 0.0,
            force: 0.3,
        };
        commands.spawn((rays, place(0.0, right, 0.0, top, -1.1)));
    }
    if !theme.has_sea() {
        return;
    }
    for (left, right) in pools(wet) {
        // Autour de l'ile, ou l'on nage, elle est surtout derriere le heros : on
        // voit bien ce qu'il y a dans l'eau.
        for (front, z) in [(false, -1.4), (true, 3.4)] {
            let sea = Sea {
                left,
                right,
                theme,
                front,
            };
            commands.spawn((sea, place(left, right, floor, TOP + CRESTS, z)));
        }
        if theme == Theme::Island {
            let rays = Rays {
                left,
                right,
                top: SEA_LEVEL - 6.0,
                bottom: floor,
                force: 0.28,
            };
            commands.spawn((rays, place(left, right, floor, rays.top, 3.45)));
        }
    }
}

#[derive(ShaderType, Clone, Default)]
struct SeaShape {
    /// Son bord gauche, son bord droit, et l'heure.
    place: Vec4,
    /// Sa ligne dans liquids.png, sa transparence en haut et au fond, et si elle
    /// est devant.
    look: Vec4,
    foam: Vec4,
    /// Leur place, leur age, et leur force.
    ripples: [Vec4; MOST],
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct SeaMaterial {
    #[texture(0)]
    liquids: Handle<Image>,
    #[texture(1)]
    tops: Handle<Image>,
    #[uniform(2)]
    shape: SeaShape,
}

impl Material2d for SeaMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/water.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct RayMaterial {
    /// Le haut, la profondeur, l'heure, et la force.
    #[uniform(0)]
    shape: Vec4,
}

impl Material2d for RayMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/rays.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }

    fn specialize(
        _: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        add_light(descriptor);
        Ok(())
    }
}

pub struct WaterPlugin;

impl Plugin for WaterPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            Material2dPlugin::<SeaMaterial>::default(),
            Material2dPlugin::<RayMaterial>::default(),
        ))
        .init_resource::<Water>()
        .add_systems(
            Update,
            (stir, seep, rise, fall, flow).chain().run_if(
                in_state(AppState::Playing)
                    .or_else(in_state(AppState::Transition))
                    .or_else(in_state(AppState::Won)),
            ),
        )
        .add_systems(PostUpdate, (fill, show_water).chain());
    }
}

/// Le temps passe, et les jets partent.
fn flow(mut commands: Commands, time: Res<Time>, level: Res<Level>, mut water: ResMut<Water>) {
    let dt = step(&time);
    water.advance(dt);
    water.jets.retain_mut(|(place, wait, force)| {
        *wait -= dt;
        if *wait <= 0.0 {
            spout(&mut commands, *place, *force, drops(level.theme));
        }
        *wait > 0.0
    });
}

/// Une mer toute neuve recoit son image. Elle est calme.
#[allow(clippy::too_many_arguments)]
fn fill(
    mut commands: Commands,
    art: Res<Art>,
    mut water: ResMut<Water>,
    seas: Query<(Entity, &Sea), Added<Sea>>,
    rays: Query<(Entity, &Rays), Added<Rays>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut sea_looks: ResMut<Assets<SeaMaterial>>,
    mut ray_looks: ResMut<Assets<RayMaterial>>,
) {
    if seas.is_empty() && rays.is_empty() {
        return;
    }
    water.ripples.clear();
    water.jets.clear();
    let square = meshes.add(Rectangle::new(1.0, 1.0));
    for (entity, sea) in &seas {
        let (kind, foam) = match sea.theme {
            Theme::Pirate => (liquid::PIRATE_SEA, Color::srgb_u8(255, 230, 208)),
            _ => (liquid::ISLAND_SEA, Color::WHITE),
        };
        let (surface, deep) = match (sea.theme, sea.front) {
            (Theme::Pirate, true) => (1.0, 1.0),
            // On n'en voit que le dessus, derriere les vagues.
            (Theme::Pirate, false) => (0.0, 0.0),
            (_, true) => (0.55, 0.2),
            (_, false) => (1.0, 1.0),
        };
        let front = if sea.front { 1.0 } else { 0.0 };
        let shape = SeaShape {
            place: Vec4::new(sea.left, sea.right, 0.0, 0.0),
            look: Vec4::new(kind as f32, surface, deep, front),
            foam: foam.to_linear().to_vec4(),
            ..default()
        };
        commands.entity(entity).insert((
            Mesh2d(square.clone()),
            MeshMaterial2d(sea_looks.add(SeaMaterial {
                liquids: art.liquids.image.clone(),
                tops: art.liquid_tops.image.clone(),
                shape,
            })),
        ));
    }
    for (entity, rays) in &rays {
        let shape = Vec4::new(rays.top, rays.top - rays.bottom, 0.0, rays.force);
        commands.entity(entity).insert((
            Mesh2d(square.clone()),
            MeshMaterial2d(ray_looks.add(RayMaterial { shape })),
        ));
    }
}

/// Seules les mers a l'ecran bougent.
#[allow(clippy::type_complexity)]
fn show_water(
    water: Res<Water>,
    settings: Res<Settings>,
    camera: Single<(&Transform, &Projection), With<GameCamera>>,
    seas: Query<(&Sea, &MeshMaterial2d<SeaMaterial>)>,
    mut rays: Query<(&Rays, &MeshMaterial2d<RayMaterial>, &mut Visibility)>,
    mut sea_looks: ResMut<Assets<SeaMaterial>>,
    mut ray_looks: ResMut<Assets<RayMaterial>>,
) {
    let (camera, projection) = camera.into_inner();
    let Projection::Orthographic(ortho) = projection else {
        return;
    };
    let reach = ortho.area.width() / 2.0 + TILE;
    let x = camera.translation.x;
    let seen = |left: f32, right: f32| left < x + reach && right > x - reach;
    let mut ripples = [Vec4::ZERO; MOST];
    for (slot, ripple) in ripples.iter_mut().zip(&water.ripples) {
        *slot = Vec4::new(ripple.x, ripple.age, ripple.force, 0.0);
    }
    for (sea, look) in &seas {
        if seen(sea.left, sea.right)
            && let Some(mut look) = sea_looks.get_mut(&look.0)
        {
            look.shape.place.z = water.clock;
            look.shape.ripples = ripples;
        }
    }
    let allowed = settings.glow != Glow::Off;
    for (ray, look, mut visibility) in &mut rays {
        visibility.set_if_neq(if allowed {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if allowed
            && seen(ray.left, ray.right)
            && let Some(mut look) = ray_looks.get_mut(&look.0)
        {
            look.shape.z = water.clock;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn columns_become_pools() {
        let wet = [true, false, true, true, false, true];
        let wanted = [(0.0, 1.0), (2.0, 4.0), (5.0, 6.0)];
        let wanted = wanted.map(|(left, right)| (left * TILE, right * TILE));
        assert_eq!(pools(wet.into_iter()), wanted);
        assert!(pools([false, false].into_iter()).is_empty());
    }

    /// Meme tres remuee, la mer garde les plus gros remous, puis se calme.
    #[test]
    fn the_sea_calms_down() {
        let mut water = Water::default();
        water.stir(7.0, 1.0);
        for i in 0..100 {
            water.stir(i as f32, 0.1);
            water.advance(DT / 10.0);
        }
        assert_eq!(water.ripples.len(), MOST);
        assert!(water.ripples.iter().any(|ripple| ripple.force == 1.0));
        for _ in 0..(CALM / DT) as usize + 2 {
            water.advance(DT);
        }
        assert!(water.ripples.is_empty());
    }

    fn world(number: usize) -> App {
        let mut app = App::new();
        app.insert_resource(Level::new(Levels::load().get(number).unwrap()))
            .init_resource::<Time>()
            .init_resource::<Water>()
            .add_systems(Update, (stir, rise, fall, flow).chain());
        app
    }

    fn tick(app: &mut App) {
        let dt = std::time::Duration::from_secs_f32(DT);
        app.world_mut().resource_mut::<Time>().advance_by(dt);
        app.update();
    }

    fn some_sea(level: &Level) -> f32 {
        let columns = (0..level.width).map(|x| (x as f32 + 0.5) * TILE);
        columns.into_iter().find(|&x| level.is_sea(x)).unwrap()
    }

    /// Un compagnon tombe dans la mer : il eclabousse. Une fois dedans, s'il ne
    /// bouge plus, elle se calme.
    #[test]
    fn falling_in_stirs_the_sea() {
        let mut app = world(14);
        let level = app.world().resource::<Level>();
        let x = some_sea(level);
        let pet = Pet::resting(0, Vec2::new(x, SEA_LEVEL + 40.0), level);
        let start = Transform::from_xyz(x, SEA_LEVEL + 40.0, 0.0);
        let pet = app.world_mut().spawn((pet, start)).id();
        for _ in 0..12 {
            let mut transform = app.world_mut().get_mut::<Transform>(pet).unwrap();
            transform.translation.y -= 6.0;
            tick(&mut app);
        }
        let water = app.world().resource::<Water>();
        assert_eq!(water.ripples.len(), 1);
        assert_eq!(water.ripples[0].force, 0.3);
        for _ in 0..(CALM / DT) as usize + 2 {
            tick(&mut app);
        }
        assert!(app.world().resource::<Water>().ripples.is_empty());
    }

    /// Les bulles eclatent a la surface, jamais dans l'air.
    #[test]
    fn bubbles_stop_at_the_surface() {
        let mut app = world(14);
        let x = some_sea(app.world().resource::<Level>());
        let rising = Rising {
            velocity: Vec2::ZERO,
            top: 80.0,
            seed: 0.0,
            age: 0.0,
            life: 60.0,
        };
        let place = Transform::from_xyz(x, SEA_LEVEL - 60.0, 0.0);
        let bubble = (rising, Sprite::default(), place);
        let bubble = app.world_mut().spawn(bubble).id();
        for _ in 0..600 {
            tick(&mut app);
            if let Some(place) = app.world().get::<Transform>(bubble) {
                assert!(place.translation.y < SEA_LEVEL + 2.0);
            }
        }
        assert!(app.world().get::<Transform>(bubble).is_none());
    }
}
