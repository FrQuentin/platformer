//! L'eau vivante, et la lave : la mer se creuse et ondule quand on y plonge, clapote contre
//! les bords, laisse passer la lumiere, qui danse sur le fond, et des bulles en
//! remontent. Dessinee par assets/shaders/water.wesl, avec les images de liquids.png.

use std::collections::{HashMap, HashSet};

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    prelude::*,
    render::render_resource::{
        AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState,
        RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, Material2dPlugin},
};

use crate::{
    art::{Art, Retouch, liquid},
    bits::{Bit, Toss, throw},
    camera::GameCamera,
    current,
    enemy::Enemy,
    gleam::add_light,
    graphics::{Amount, Glow},
    hazard::{Hazard, Trap},
    level::{DEPTH, HEIGHT, Level, LevelEntity, SEA_LEVEL, Theme},
    menu::AppState,
    particles::{image, picture},
    pet::Pet,
    physics::{TILE, step},
    player::Player,
    settings::Settings,
    sound::Sfx,
    tanuki::Tanuki,
    times::LevelTime,
    veil::{Curtain, FRONT},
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
/// La surface est un peu sous le haut de sa case.
const DIP: f32 = TOP - SEA_LEVEL;
/// Du milieu d'un corps a ses pieds.
const FEET: f32 = 15.0;
/// Celui qui patauge dans la lave la remue jusqu'a cette profondeur.
const WADE: f32 = 2.5 * TILE;
/// Les gouttes et l'ecume de la lave.
const EMBERS: [Color; 2] = [Color::srgb_u8(255, 226, 120), Color::srgb_u8(247, 104, 28)];

/// L'eau remuee : ou, depuis quand, et avec quelle force (de 0 a 1).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Ripple {
    x: f32,
    /// La surface remuee.
    surface: f32,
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
    /// La lave de ce niveau.
    lava: Vec<Lava>,
}

/// Un bassin de lave.
#[derive(Clone, PartialEq, Debug)]
struct Lava {
    left: f32,
    right: f32,
    /// Le haut de sa premiere case.
    top: f32,
    /// Rien juste au-dessus ? Sinon, ses vagues restent dans leur case.
    open: bool,
    /// Le fond de chaque colonne.
    floors: Vec<f32>,
}

impl Lava {
    fn surface(&self) -> f32 {
        self.top - DIP
    }

    /// Dans ce bassin, ou un peu au-dessus.
    fn holds(&self, place: Vec2) -> bool {
        let floor = self.floors.iter().copied().fold(self.top, f32::min);
        (self.left..self.right).contains(&place.x)
            && (floor - TILE..self.top + 8.0 * TILE).contains(&place.y)
    }
}

impl Water {
    /// `place` : a la surface.
    fn stir(&mut self, place: Vec2, force: f32) {
        if self.ripples.len() >= MOST {
            // Le plus faible laisse sa place.
            let weakest = (0..MOST)
                .min_by(|&a, &b| self.ripples[a].left().total_cmp(&self.ripples[b].left()));
            if let Some(weakest) = weakest {
                self.ripples.swap_remove(weakest);
            }
        }
        self.ripples.push(Ripple {
            x: place.x,
            surface: place.y,
            age: 0.0,
            force,
        });
    }

    /// La surface de la lave, la plus haute sous cette place.
    fn lava_at(&self, place: Vec2) -> Option<f32> {
        let pools = self.lava.iter().filter(|lava| lava.holds(place));
        pools.map(Lava::surface).reduce(f32::max)
    }

    /// Et celle de la mer, ou de la lave.
    fn surface(&self, level: &Level, place: Vec2) -> Option<f32> {
        if level.is_sea(place.x) {
            Some(SEA_LEVEL)
        } else {
            self.lava_at(place)
        }
    }

    fn colors(&self, theme: Theme, place: Vec2) -> [Color; 2] {
        self.lava_at(place).map_or(drops(theme), |_| EMBERS)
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
        let theme = level.map_or(Theme::Island, |level| level.theme);
        let bathing = level.is_some_and(|level| level.is_bathing(place.x));
        let mut colors = drops(theme);
        if let Some(mut water) = world.get_resource_mut::<Water>() {
            colors = water.colors(theme, place);
            water.stir(place, force);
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
                    release(world, place + shift, fan(i, -90.0 * force * luck), i, 6.0);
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
    // En jaune, celle de la lave ressemblerait a des cailloux.
    let foam = colors[usize::from(colors == EMBERS)];
    for side in [-1.0, 1.0] {
        for i in 0..2 {
            let i = i as f32;
            let toss = Toss {
                velocity: Vec2::new(side * (50.0 + 55.0 * i) * (0.5 + force), 34.0 - 12.0 * i),
                gravity: 60.0,
                life: 0.45,
            };
            let from = place + Vec2::new(side * 10.0, 4.0);
            throw(commands, from, Bit::Dust, foam, toss);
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
pub fn scatter(commands: &mut Commands, water: Vec<(Vec2, Vec2)>, colors: [Color; 2]) {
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
    water: Res<Water>,
    mut droplets: Query<(Entity, &mut Droplet, &mut Transform)>,
) {
    let dt = step(&time);
    for (entity, mut droplet, mut transform) in &mut droplets {
        droplet.age += dt;
        droplet.velocity.y -= 900.0 * dt;
        transform.translation += (droplet.velocity * dt).extend(0.0);
        let place = transform.translation.truncate();
        let surface = water.surface(&level, place);
        let back = droplet.velocity.y < 0.0 && surface.is_some_and(|surface| place.y < surface);
        if back || level.is_ground(place) || droplet.age > 2.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Une bulle qui remonte, et eclate a la surface.
#[derive(Component, Default)]
pub struct Rising {
    /// Vitesse : elle accelere jusqu'a la sienne.
    pub velocity: Vec2,
    top: f32,
    seed: f32,
    age: f32,
    life: f32,
}

fn release(world: &mut World, place: Vec2, velocity: Vec2, i: usize, life: f32) {
    let Some(art) = world.get_resource::<Art>() else {
        return;
    };
    let big = usize::from(i % 3 == 1);
    let sprite = picture(art, image::BUBBLE + big);
    let rising = Rising {
        velocity,
        top: 58.0 + 26.0 * big as f32 + 5.0 * (i % 4) as f32,
        seed: i as f32 * 2.4 + place.x,
        age: 0.0,
        life,
    };
    let place = Transform::from_translation(place.extend(3.3));
    world.spawn((LevelEntity, rising, sprite, place));
}

/// Elles partent vers le haut, un peu en eventail.
fn fan(i: usize, up: f32) -> Vec2 {
    Vec2::new(((i % 5) as f32 - 2.0) * 12.0, up)
}

/// Une explosion en projette de tous les cotes ; l'eau les freine aussitot.
pub fn burst_bubbles(commands: &mut Commands, center: Vec2, count: usize) {
    commands.queue(move |world: &mut World| {
        for i in 0..count {
            let way = Vec2::from_angle(i as f32 * 2.4);
            let speed = 150.0 + 60.0 * (i % 4) as f32;
            release(world, center + way * 14.0, way * speed, i, 2.4);
        }
    });
}

/// Les bulles que souffle le heros sous l'eau.
pub fn blow_bubbles(commands: &mut Commands, mouth: Vec2, count: usize) {
    commands.queue(move |world: &mut World| {
        for i in 0..count {
            let shift = i as f32 - (count as f32 - 1.0) / 2.0;
            release(world, mouth + Vec2::X * shift * 9.0, fan(i, 40.0), i, 2.4);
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
        // Les courants les emportent aussi.
        let flow = current::at(&level, transform.translation.truncate());
        let speed = bubble.velocity + Vec2::X * sway + flow;
        transform.translation += (speed * dt).extend(0.0);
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
        sprite.fade(left.clamp(0.0, 1.0));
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
            release(world, place, fan(first + i, 10.0), first + i, 8.0);
        }
    });
}

/// Ceux qui entrent dans la mer ou la lave, en sortent ou y avancent la remuent.
/// Le plongeon du heros dans la mer est dans player.rs.
#[allow(clippy::type_complexity)]
fn stir(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    mut water: ResMut<Water>,
    mut sfx: MessageWriter<Sfx>,
    bodies: Query<
        (Entity, &Transform, Has<Player>),
        Or<(With<Player>, With<Pet>, With<Enemy>, With<Tanuki>)>,
    >,
    // Sa place d'avant, et son chemin depuis son dernier remous.
    mut before: Local<HashMap<Entity, (Vec2, f32)>>,
) {
    let dt = step(&time);
    if (!level.theme.has_sea() && water.lava.is_empty()) || dt <= 0.0 {
        before.clear();
        return;
    }
    let mut now = HashMap::new();
    for (entity, transform, hero) in &bodies {
        let mut place = transform.translation.truncate();
        let sea = level.is_sea(place.x);
        if !sea {
            // Dans la lave, on patauge : elle bouge des qu'on y met les pieds.
            place.y -= FEET;
        }
        let Some(surface) = water.surface(&level, place) else {
            continue;
        };
        let (last, mut path) = before.get(&entity).copied().unwrap_or((place, 0.0));
        let moved = place - last;
        let top = Vec2::new(place.x, surface);
        // Un portail ne fait pas de vagues.
        if moved.length() < 2.0 * TILE {
            if (last.y > surface) != (place.y > surface) {
                let speed = moved.y.abs() / dt;
                if speed < PLUNGE || (hero && sea) {
                    water.stir(top, 0.22);
                } else if hero {
                    splash(&mut commands, top, (speed / 850.0).clamp(0.35, 1.0));
                    sfx.write(Sfx::Splash);
                } else {
                    splash(&mut commands, top, 0.3);
                }
            }
            let wades = !sea && (surface - WADE..surface).contains(&place.y);
            if wades || (sea && (place.y - surface).abs() < NEAR_SURFACE) {
                path += moved.x.abs();
            }
            if path > WAKE {
                path = 0.0;
                let side = moved.x.signum();
                let force = if sea { 0.16 } else { 0.3 };
                water.stir(top + Vec2::X * 8.0 * side, force);
                if !sea {
                    // Quelques gouttes, devant lui.
                    let flung = [(60.0, 170.0), (110.0, 120.0), (-40.0, 130.0)];
                    let flung = flung.map(|(x, y)| (top + Vec2::Y * 3.0, Vec2::new(x * side, y)));
                    scatter(&mut commands, flung.to_vec(), EMBERS);
                }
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
    /// Le haut de la case ou est sa surface.
    top: f32,
    theme: Theme,
    /// Devant les nageurs, ou derriere eux ?
    front: bool,
    lava: bool,
    /// L'opacite de la lave.
    shade: f32,
}

/// Une lave qui monte : son numero dans le niveau (voir tide.rs).
#[derive(Component)]
struct Swell(usize);

/// La lumiere qui descend dans l'eau.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Rays {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
    force: f32,
}

/// Ce que le soleil dessine sur le fond, sous ces rayons.
#[derive(Component)]
struct Caustics {
    /// Sur ce faux mur : elle s'efface avec lui.
    veil: Option<usize>,
}

/// Elle s'eteint a cette profondeur dans le sol.
const SOAK: f32 = 58.0;
/// Le sable ou l'on marche depasse de sa case (voir tops.rs) : au moins d'autant.
const SAND: f32 = 18.0;
/// Juste devant le sol et son herbe, ou devant un faux mur.
const ON_GROUND: f32 = 0.07;
const ON_VEIL: f32 = FRONT + 0.07;
/// A l'ombre d'un rocher.
const SHADE: f32 = 0.3;
/// Un dessin toutes les tant de colonnes : hors de l'ecran, il ne coute rien.
const CHUNK: i32 = 16;

/// Un morceau de fond, large d'une case.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Bed {
    cell: IVec2,
    /// Sa hauteur, et le soleil qu'il recoit, a gauche et a droite.
    tops: (f32, f32),
    suns: (f32, f32),
    /// Le bas de ce qu'elle eclaire : une corniche s'arrete a sa case.
    bottom: f32,
    veil: Option<usize>,
}

/// Le fond ou arrivent ces rayons.
fn beds(level: &Level, rays: &Rays) -> Vec<Bed> {
    let column = |x: f32| (x / TILE).round() as i32;
    let rows = column(rays.bottom)..column(rays.top);
    let sun = |x: i32, y: i32| {
        // Le plafond du niveau laisse passer la lumiere.
        let mut over = y + 1..rows.end.min(HEIGHT as i32 - 1);
        let hidden = over.any(|y| level.solid(IVec2::new(x, y)) == '#');
        if hidden { SHADE } else { 1.0 }
    };
    let mut beds = Vec::new();
    for x in column(rays.left)..column(rays.right) {
        for y in rows.clone() {
            let cell = IVec2::new(x, y);
            let Some(tops) = level.bare_top(cell) else {
                continue;
            };
            if tops.0.max(tops.1) > rays.top {
                continue;
            }
            // L'ombre a un bord doux.
            let here = sun(x, y);
            let suns = [-1, 1].map(|side| (here + sun(x + side, y)) / 2.0);
            let below = cell - IVec2::Y;
            let mut veils = level.veils.iter();
            let same = veils.any(|veil| veil.contains(&cell) && veil.contains(&below));
            let thick = same || level.solid(below) == '#';
            let row = if thick { y - 1 } else { y };
            beds.push(Bed {
                cell,
                tops,
                suns: suns.into(),
                bottom: row as f32 * TILE,
                veil: level.veils.iter().position(|veil| veil.contains(&cell)),
            });
        }
    }
    beds
}

/// Leur dessin. Dans les coordonnees de l'image : le soleil recu, et la profondeur
/// dans le sol, de 0 a 1 ; negative sur le sable qui depasse.
fn bed_mesh<'a>(beds: impl Iterator<Item = &'a Bed>) -> Mesh {
    let (mut places, mut lights, mut corners) = (Vec::new(), Vec::new(), Vec::new());
    for bed in beds {
        let first = places.len() as u32;
        let left = bed.cell.x as f32 * TILE;
        for (x, top, sun) in [
            (left, bed.tops.0, bed.suns.0),
            (left + TILE, bed.tops.1, bed.suns.1),
        ] {
            places.extend([[x, top + SAND, 0.0], [x, bed.bottom, 0.0]]);
            lights.extend([[sun, -SAND / SOAK], [sun, (top - bed.bottom) / SOAK]]);
        }
        corners.extend([0, 1, 2, 2, 1, 3].map(|corner| first + corner));
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, lights)
    .with_inserted_indices(Indices::U32(corners))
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
                top: TOP,
                theme,
                front,
                lava: false,
                shade: 1.0,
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

/// Les bassins de lave : les cases de surface qui se suivent.
fn lava_pools(level: &Level) -> Vec<Lava> {
    let cell = |hazard: &Hazard| (hazard.home / TILE).floor().as_ivec2();
    let lava = level.hazards.iter().filter(|h| h.trap == Trap::Lava);
    let cells: HashSet<IVec2> = lava.map(cell).collect();
    let mut tops: Vec<IVec2> = cells
        .iter()
        .copied()
        .filter(|&cell| !cells.contains(&(cell + IVec2::Y)))
        .collect();
    tops.sort_by_key(|cell| (cell.y, cell.x));
    let mut pools: Vec<Lava> = Vec::new();
    for cell in tops {
        let left = cell.x as f32 * TILE;
        let top = (cell.y + 1) as f32 * TILE;
        let open = !level.is_solid(cell + IVec2::Y);
        let mut floor = cell.y;
        while cells.contains(&IVec2::new(cell.x, floor - 1)) {
            floor -= 1;
        }
        let floor = floor as f32 * TILE;
        match pools.last_mut() {
            Some(pool) if (pool.right, pool.top, pool.open) == (left, top, open) => {
                pool.right += TILE;
                pool.floors.push(floor);
            }
            _ => pools.push(Lava {
                left,
                right: left + TILE,
                top,
                open,
                floors: vec![floor],
            }),
        }
    }
    pools
}

/// La lave, qui bouge comme l'eau.
pub fn spawn_lava(commands: &mut Commands, level: &Level) {
    let mut pools = lava_pools(level);
    for pool in &pools {
        // Son dessus, derriere les boules de feu ; elle-meme, devant ; et un voile
        // devant le heros, qui y est enfonce.
        for (z, front, shade) in [(-1.1, false, 0.0), (0.0, true, 1.0), (3.4, true, 0.35)] {
            let sea = Sea {
                left: pool.left,
                right: pool.right,
                top: pool.top,
                theme: level.theme,
                front,
                lava: true,
                shade,
            };
            let crest = pool.top + if pool.open { CRESTS } else { 0.0 };
            let mut x = pool.left;
            // Les colonnes de meme profondeur se dessinent ensemble.
            for same in pool.floors.chunk_by(|a, b| a == b) {
                let (wide, floor) = (same.len() as f32 * TILE, same[0]);
                let middle = Vec3::new(x + wide / 2.0, (floor + crest) / 2.0, z);
                let size = Vec3::new(wide, crest - floor, 1.0);
                commands.spawn((
                    LevelEntity,
                    sea,
                    Transform::from_translation(middle).with_scale(size),
                    Visibility::default(),
                ));
                x += wide;
            }
        }
    }
    for (index, tide) in level.tides.iter().enumerate() {
        // Devant les corniches et ce qu'elles portent : tout y est englouti.
        for (z, shade) in [(2.9, 1.0), (3.4, 0.35)] {
            let sea = Sea {
                left: tide.left,
                right: tide.right,
                top: tide.bottom,
                theme: level.theme,
                front: true,
                lava: true,
                shade,
            };
            let place = Transform::from_xyz((tide.left + tide.right) / 2.0, tide.bottom, z);
            let wide = Vec3::new(tide.right - tide.left, 1.0, 1.0);
            commands.spawn((
                LevelEntity,
                Swell(index),
                sea,
                place.with_scale(wide),
                Visibility::Hidden,
            ));
        }
        // Les dernieres de la liste, dans le meme ordre.
        let wide = ((tide.right - tide.left) / TILE) as usize;
        pools.push(Lava {
            left: tide.left,
            right: tide.right,
            top: f32::MIN,
            open: true,
            floors: vec![tide.bottom; wide],
        });
    }
    commands.queue(move |world: &mut World| {
        if let Some(mut water) = world.get_resource_mut::<Water>() {
            water.lava = pools;
        }
    });
}

/// La lave qui monte suit sa surface.
fn swell(
    level: Res<Level>,
    mut water: ResMut<Water>,
    mut seas: Query<(&Swell, &mut Sea, &mut Transform, &mut Visibility)>,
) {
    let first = water.lava.len().saturating_sub(level.tides.len());
    for (tide, pool) in level.tides.iter().zip(&mut water.lava[first..]) {
        pool.top = tide.surface.map_or(f32::MIN, |surface| surface + DIP);
    }
    for (swell, mut sea, mut transform, mut visibility) in &mut seas {
        let tide = level.tides.get(swell.0);
        let Some((tide, surface)) = tide.and_then(|tide| tide.surface.map(|at| (tide, at))) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        sea.top = surface + DIP;
        let crest = sea.top + CRESTS;
        transform.translation.y = (tide.bottom + crest) / 2.0;
        transform.scale.y = crest - tide.bottom;
    }
}

/// Les boules de feu eclaboussent en sortant de la lave, et en y retombant.
fn spit(
    mut commands: Commands,
    time: Res<LevelTime>,
    level: Res<Level>,
    water: Res<Water>,
    camera: Single<&Transform, With<GameCamera>>,
    mut before: Local<f32>,
) {
    let now = time.seconds();
    let last = std::mem::replace(&mut *before, now);
    // Un autre niveau, ou le jeu etait en pause.
    if water.lava.is_empty() || !(0.0..0.2).contains(&(now - last)) {
        return;
    }
    let near = |hazard: &&Hazard| (hazard.home.x - camera.translation.x).abs() < 16.0 * TILE;
    let balls = level.hazards.iter().filter(|h| h.trap == Trap::Fireball);
    for ball in balls.filter(near) {
        let (old, new) = (ball.pose(last).center, ball.pose(now).center);
        if let Some(surface) = water.lava_at(ball.home)
            && (old.y > surface) != (new.y > surface)
        {
            splash(&mut commands, Vec2::new(new.x, surface), 0.25);
        }
    }
}

#[derive(ShaderType, Clone, Default)]
struct SeaShape {
    /// Son bord gauche, son bord droit, l'heure, et le haut de sa surface.
    place: Vec4,
    /// Sa ligne dans liquids.png, sa transparence en haut et au fond, et si elle
    /// est devant.
    look: Vec4,
    foam: Vec4,
    /// Leur place, leur age, leur force, et le haut de leur liquide.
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

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct CausticMaterial {
    /// Comme pour les rayons, mais la force va de 0 a 1.
    #[uniform(0)]
    shape: Vec4,
}

impl Material2d for CausticMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/caustics.wesl".into()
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
        // Le sol, multiplie par deux fois cette couleur.
        let targets = descriptor.fragment.iter_mut().flat_map(|f| &mut f.targets);
        for target in targets.flatten() {
            target.blend = Some(BlendState {
                color: BlendComponent {
                    src_factor: BlendFactor::Dst,
                    dst_factor: BlendFactor::Src,
                    operation: BlendOperation::Add,
                },
                alpha: BlendComponent {
                    src_factor: BlendFactor::Zero,
                    dst_factor: BlendFactor::One,
                    operation: BlendOperation::Add,
                },
            });
        }
        Ok(())
    }
}

pub struct WaterPlugin;

impl Plugin for WaterPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            Material2dPlugin::<SeaMaterial>::default(),
            Material2dPlugin::<RayMaterial>::default(),
            Material2dPlugin::<CausticMaterial>::default(),
        ))
        .init_resource::<Water>()
        .add_systems(
            Update,
            (swell, stir, spit, seep, rise, fall, flow).chain().run_if(
                in_state(AppState::Playing)
                    .or_else(in_state(AppState::Transition))
                    .or_else(in_state(AppState::Won)),
            ),
        )
        .add_systems(PostUpdate, (fill, (show_water, show_caustics)).chain());
    }
}

/// Le temps passe, et les jets partent.
fn flow(mut commands: Commands, time: Res<Time>, level: Res<Level>, mut water: ResMut<Water>) {
    let dt = step(&time);
    water.advance(dt);
    let mut jets = std::mem::take(&mut water.jets);
    let colors = |place| water.colors(level.theme, place);
    jets.retain_mut(|(place, wait, force)| {
        *wait -= dt;
        if *wait <= 0.0 {
            spout(&mut commands, *place, *force, colors(*place));
        }
        *wait > 0.0
    });
    water.jets = jets;
}

/// Une mer toute neuve recoit son image. Elle est calme.
#[allow(clippy::too_many_arguments)]
fn fill(
    mut commands: Commands,
    art: Res<Art>,
    level: Res<Level>,
    mut water: ResMut<Water>,
    seas: Query<(Entity, &Sea), Added<Sea>>,
    rays: Query<(Entity, &Rays), Added<Rays>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut sea_looks: ResMut<Assets<SeaMaterial>>,
    mut ray_looks: ResMut<Assets<RayMaterial>>,
    mut caustic_looks: ResMut<Assets<CausticMaterial>>,
) {
    if seas.is_empty() && rays.is_empty() {
        return;
    }
    water.ripples.clear();
    water.jets.clear();
    let square = meshes.add(Rectangle::new(1.0, 1.0));
    for (entity, sea) in &seas {
        let (kind, foam) = match sea.theme {
            _ if sea.lava => (liquid::LAVA, EMBERS[0]),
            Theme::Pirate => (liquid::PIRATE_SEA, Color::srgb_u8(255, 230, 208)),
            _ => (liquid::ISLAND_SEA, Color::WHITE),
        };
        let (surface, deep) = match (sea.theme, sea.front) {
            _ if sea.lava => (sea.shade, sea.shade),
            (Theme::Pirate, true) => (1.0, 1.0),
            // On n'en voit que le dessus, derriere les vagues.
            (Theme::Pirate, false) => (0.0, 0.0),
            (_, true) => (0.55, 0.2),
            (_, false) => (1.0, 1.0),
        };
        let front = if sea.front { 1.0 } else { 0.0 };
        let shape = SeaShape {
            place: Vec4::new(sea.left, sea.right, 0.0, sea.top),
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
        let mut chunks: HashMap<_, Vec<Bed>> = HashMap::new();
        for bed in beds(&level, rays) {
            let key = (bed.cell.x.div_euclid(CHUNK), bed.veil);
            chunks.entry(key).or_default().push(bed);
        }
        for ((_, veil), beds) in chunks {
            let z = if veil.is_some() { ON_VEIL } else { ON_GROUND };
            commands.spawn((
                LevelEntity,
                Caustics { veil },
                Mesh2d(meshes.add(bed_mesh(beds.iter()))),
                MeshMaterial2d(caustic_looks.add(CausticMaterial { shape })),
                Transform::from_xyz(0.0, 0.0, z),
            ));
        }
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
        *slot = Vec4::new(ripple.x, ripple.age, ripple.force, ripple.surface + DIP);
    }
    for (sea, look) in &seas {
        if seen(sea.left, sea.right)
            && let Some(mut look) = sea_looks.get_mut(&look.0)
        {
            look.shape.place.z = water.clock;
            look.shape.place.w = sea.top;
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

/// A la meme heure que les rayons, qui la traversent.
fn show_caustics(
    water: Res<Water>,
    settings: Res<Settings>,
    curtains: Query<(&Curtain, &Sprite)>,
    mut lights: Query<(
        &Caustics,
        &MeshMaterial2d<CausticMaterial>,
        &ViewVisibility,
        &mut Visibility,
    )>,
    mut looks: ResMut<Assets<CausticMaterial>>,
) {
    let allowed = settings.glow != Glow::Off;
    for (light, look, seen, mut visibility) in &mut lights {
        visibility.set_if_neq(if allowed {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !allowed || !seen.get() {
            continue;
        }
        let left = light.veil.map_or(1.0, |veil| {
            let curtain = curtains.iter().find(|(curtain, _)| curtain.0 == veil);
            curtain.map_or(0.0, |(_, sprite)| sprite.color.alpha())
        });
        if let Some(mut look) = looks.get_mut(&look.0) {
            look.shape.z = water.clock;
            look.shape.w = left;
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
        water.stir(Vec2::new(7.0, SEA_LEVEL), 1.0);
        for i in 0..100 {
            water.stir(Vec2::new(i as f32, SEA_LEVEL), 0.1);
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
            .add_message::<Sfx>()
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

    /// Le fond eclaire de tout un niveau.
    fn sunny(number: usize) -> (Level, Vec<(Rays, Bed)>) {
        let level = Level::new(Levels::load().get(number).unwrap());
        let abyss = Rays {
            left: 0.0,
            right: level.width as f32 * TILE,
            top: HEIGHT as f32 * TILE,
            bottom: 0.0,
            force: 0.3,
        };
        let sea = (0..level.width).map(|x| level.is_sea((x as f32 + 0.5) * TILE));
        let mut all: Vec<_> = pools(sea)
            .into_iter()
            .map(|(left, right)| Rays {
                left,
                right,
                top: SEA_LEVEL - 6.0,
                bottom: -DEPTH as f32 * TILE,
                ..abyss
            })
            .collect();
        if level.water {
            all = vec![abyss];
        }
        let lit = all.iter().flat_map(|rays| {
            let beds = beds(&level, rays);
            beds.into_iter().map(|bed| (*rays, bed)).collect::<Vec<_>>()
        });
        let lit = lit.collect();
        (level, lit)
    }

    /// La lumiere se pose sur le fond, a decouvert, sous l'eau et nulle part
    /// ailleurs ; et un faux mur ne se trahit pas en restant sombre.
    #[test]
    fn the_light_lands_on_the_sea_bed() {
        for number in [11, 14] {
            let (level, lit) = sunny(number);
            assert!(lit.len() > 50, "{number}");
            for (rays, bed) in &lit {
                let top = (bed.tops.0 + bed.tops.1) / 2.0;
                let x = (bed.cell.x as f32 + 0.5) * TILE;
                assert!((rays.bottom..rays.top).contains(&top), "{number} {bed:?}");
                let above = Vec2::new(x, top + 2.0);
                assert!(level.swims(above), "{number} {bed:?}");
                assert!(!level.is_ground(above), "{number} {bed:?}");
                let ground = level.is_ground(Vec2::new(x, top - 2.0));
                assert!(ground || bed.veil.is_some(), "{number} {bed:?}");
            }
            assert!(lit.iter().any(|(_, bed)| bed.suns.0 == 1.0));
        }
        let (_, lit) = sunny(11);
        assert!(lit.iter().any(|(_, bed)| bed.veil.is_some()));
        assert!(lit.iter().any(|(_, bed)| bed.suns.0 == SHADE));
    }

    /// Toute la lave est dessinee, une seule fois, et chaque bassin a son fond.
    #[test]
    fn lava_cells_become_pools() {
        for number in [3, 13, 104] {
            let level = Level::new(Levels::load().get(number).unwrap());
            let pools = lava_pools(&level);
            let cells = level.hazards.iter().filter(|h| h.trap == Trap::Lava);
            let columns = |pool: &Lava| ((pool.right - pool.left) / TILE) as usize;
            assert!(pools.iter().all(|pool| columns(pool) == pool.floors.len()));
            let drawn = pools.iter().flat_map(|pool| {
                let depth = |floor: &f32| (pool.top - floor) / TILE;
                pool.floors.iter().map(depth).collect::<Vec<_>>()
            });
            assert_eq!(drawn.sum::<f32>(), cells.count() as f32, "{number}");
        }
    }

    /// Le heros marche au fond de la lave : elle bouge. Arrete, elle se calme.
    #[test]
    fn wading_stirs_the_lava() {
        let mut app = world(3);
        let pools = lava_pools(app.world().resource::<Level>());
        let pool = pools.iter().max_by_key(|pool| pool.floors.len()).unwrap();
        let (left, floor, top) = (pool.left, pool.floors[0], pool.surface());
        app.world_mut().resource_mut::<Water>().lava = pools.clone();
        let start = Transform::from_xyz(left + 40.0, floor + FEET, 0.0);
        let hero = app.world_mut().spawn((Player::default(), start)).id();
        for _ in 0..30 {
            let mut transform = app.world_mut().get_mut::<Transform>(hero).unwrap();
            transform.translation.x += 4.0;
            tick(&mut app);
        }
        let water = app.world().resource::<Water>();
        assert!(water.ripples.len() >= 3);
        assert!(water.ripples.iter().all(|ripple| ripple.surface == top));
        for _ in 0..(CALM / DT) as usize + 2 {
            tick(&mut app);
        }
        assert!(app.world().resource::<Water>().ripples.is_empty());
    }
}
