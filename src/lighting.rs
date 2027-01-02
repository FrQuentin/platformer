//! La lumiere du jeu. Chaque monde a la sienne, plus ou moins sombre ; la lave,
//! les flammes, les lasers et tout ce qui porte un `Gleam` eclairent autour
//! d'eux, et les murs les arretent.
//!
//! Une petite carte est calculee ici a chaque image, un point tous les quatre
//! pixels des images du jeu, puis assets/shaders/lighting.wesl la multiplie avec
//! ce qui est dessine derriere.

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    mesh::MeshVertexBufferLayoutRef,
    prelude::*,
    render::render_resource::{
        AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, Extent3d,
        RenderPipelineDescriptor, SpecializedMeshPipelineError, TextureDimension, TextureFormat,
    },
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, Material2dPlugin},
};

use crate::{
    access::is_calm,
    camera::GameCamera,
    gleam::{self, Gleam, Halo},
    hazard::Trap,
    level::{Level, Theme},
    menu::AppState,
    physics::TILE,
    player::Player,
    puddle::UNSEEN,
    settings::Settings,
    times::LevelTime,
    tnt::Flash,
};

/// Devant le niveau, mais derriere les gains et l'obscurite de dark.rs.
const DEPTH: f32 = 4.6;
/// Un point de la carte, en unites du monde.
const GRAIN: f32 = 8.0;
const PER_TILE: i32 = (TILE / GRAIN) as i32;
/// La carte depasse un peu de l'ecran, en cases : une lampe juste dehors, et
/// les secousses de la camera.
const MARGIN: i32 = 2;
/// Le plus clair que la carte sache dire : le double de l'image.
const MOST: f32 = 2.0;
/// Ce qu'il reste d'une lumiere apres un point de mur. Elle entre de deux ou
/// trois cases dans celui qu'elle touche, pour qu'on le voie bien eclaire...
const SURFACE: f32 = 0.84;
/// ... mais derriere lui, il fait sombre.
const WALL: f32 = 0.4;
const DIMMEST: f32 = 0.02;

const LAVA: Color = Color::srgb_u8(255, 112, 36);
const LASER: Color = Color::srgb_u8(255, 60, 70);
const NEON: Color = Color::srgb_u8(40, 200, 235);
const BLAST: Color = Color::srgb_u8(255, 176, 90);
/// Un peu de chaleur autour du heros : on le voit toujours bien.
const HERO: Color = Color::srgb_u8(255, 226, 190);

/// La lumiere qu'il fait partout dans ce monde : 1, l'image comme elle est.
fn ambient(theme: Theme) -> Vec3 {
    let (red, green, blue) = match theme {
        Theme::Cave => (0.30, 0.28, 0.46),
        Theme::Haunted => (0.32, 0.36, 0.56),
        Theme::Castle => (0.42, 0.30, 0.38),
        Theme::Neon => (0.44, 0.36, 0.64),
        Theme::Factory => (0.46, 0.44, 0.54),
        Theme::Space => (0.50, 0.52, 0.74),
        Theme::Pirate => (0.74, 0.64, 0.76),
        Theme::Ocean => (0.80, 0.90, 0.98),
        _ => (1.0, 1.0, 1.0),
    };
    Vec3::new(red, green, blue)
}

/// Une source de lumiere, a cet instant.
#[derive(Clone, Copy, Debug)]
struct Lamp {
    place: Vec2,
    reach: f32,
    /// Sa couleur, deja multipliee par sa force.
    light: Vec3,
}

impl Lamp {
    fn new(place: Vec2, reach: f32, color: Color, force: f32) -> Self {
        Self {
            place,
            reach,
            light: color.to_linear().to_vec3() * force,
        }
    }
}

/// La carte : `size` points, a partir de son coin en bas a gauche.
struct LightMap {
    /// En points.
    corner: IVec2,
    size: IVec2,
    /// Un mur, ou un faux mur : ligne du bas d'abord.
    walls: Vec<bool>,
    light: Vec<Vec3>,
}

impl LightMap {
    /// Assez grande pour cette partie du niveau.
    fn new(seen: Rect, level: &Level, hero: Vec2) -> Self {
        let low = (seen.min / TILE).floor().as_ivec2() - MARGIN;
        let high = (seen.max / TILE).ceil().as_ivec2() + MARGIN;
        let cells = high - low;
        let size = cells * PER_TILE;
        let cell = (hero / TILE).floor().as_ivec2();
        // Un faux mur arrete la lumiere tant que le heros n'y est pas : elle
        // ne doit pas le trahir.
        let closed: Vec<_> = level.veils.iter().filter(|v| !v.contains(&cell)).collect();
        let mut walls = vec![false; (size.x * size.y) as usize];
        for y in 0..cells.y {
            for x in 0..cells.x {
                let cell = low + IVec2::new(x, y);
                let whole = level.is_solid(cell) || closed.iter().any(|veil| veil.contains(&cell));
                if !whole && !level.has_slope(cell) {
                    continue;
                }
                for part in 0..PER_TILE * PER_TILE {
                    let point =
                        IVec2::new(x, y) * PER_TILE + IVec2::new(part % PER_TILE, part / PER_TILE);
                    let place = ((low * PER_TILE + point).as_vec2() + 0.5) * GRAIN;
                    walls[(point.y * size.x + point.x) as usize] = whole || level.is_ground(place);
                }
            }
        }
        Self {
            corner: low * PER_TILE,
            size,
            light: vec![Vec3::ZERO; walls.len()],
            walls,
        }
    }

    fn index(&self, point: IVec2) -> usize {
        (point.y * self.size.x + point.x) as usize
    }

    fn add(&mut self, lamp: Lamp) {
        let center = lamp.place / GRAIN - self.corner.as_vec2();
        let reach = lamp.reach / GRAIN;
        let low = (center - reach).floor().as_ivec2().max(IVec2::ZERO);
        let high = (center + reach).ceil().as_ivec2().min(self.size);
        for y in low.y..high.y {
            for x in low.x..high.x {
                let point = IVec2::new(x, y);
                let far = (point.as_vec2() + 0.5).distance(center) / reach;
                if far >= 1.0 {
                    continue;
                }
                // Vive pres d'elle, elle s'eteint en douceur.
                let force = (1.0 - far * far).powi(2) * self.passes(point, center);
                let index = self.index(point);
                self.light[index] += lamp.light * force;
            }
        }
    }

    /// La part de la lumiere de `lamp` qui arrive a ce point.
    fn passes(&self, point: IVec2, lamp: Vec2) -> f32 {
        let from = point.as_vec2() + 0.5;
        let steps = (lamp - from).abs().max_element().ceil().max(1.0);
        let mut left = 1.0;
        let mut surface = true;
        for step in 0..steps as i32 {
            let at = from.lerp(lamp, step as f32 / steps).floor().as_ivec2();
            let inside = at.cmpge(IVec2::ZERO).all() && at.cmplt(self.size).all();
            let wall = inside && self.walls[self.index(at)];
            surface &= wall;
            if wall {
                left *= if surface { SURFACE } else { WALL };
                if left < DIMMEST {
                    return 0.0;
                }
            }
        }
        left
    }

    /// Les couleurs de l'image, ligne du haut d'abord. Le carre se lit dans le
    /// shader : les tons sombres y gagnent en finesse.
    fn pixels(&self, ambient: Vec3) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(4 * self.light.len());
        for line in self.light.chunks(self.size.x as usize).rev() {
            for &light in line {
                let light = brighten(ambient, light) / MOST;
                let parts = light
                    .to_array()
                    .map(|part| (part.sqrt() * 255.0).round() as u8);
                bytes.extend([parts[0], parts[1], parts[2], 255]);
            }
        }
        bytes
    }
}

/// Dix lampes au meme endroit n'eblouissent pas : on s'approche du plus clair
/// sans jamais le depasser, et sans perdre leur teinte. En plein jour, une
/// flamme se remarque a peine.
fn brighten(ambient: Vec3, light: Vec3) -> Vec3 {
    let strongest = light.max_element();
    if strongest <= 0.0 {
        return ambient;
    }
    let day = ambient.max_element();
    let room = 1.9 - 0.55 * day - day;
    ambient + light / strongest * room * (1.0 - (-strongest / room).exp())
}

/// La lumiere tremble comme une flamme, chacune a son rythme.
fn flicker(clock: f32, x: f32) -> f32 {
    0.9 + 0.06 * (clock * 5.0 + x).sin() + 0.04 * (clock * 8.7 + 2.0 * x).sin()
}

/// Ce que le niveau lui-meme eclaire : la lave, les lasers et les sols de neon.
fn level_lamps(level: &Level, seen: Rect, now: f32, lamps: &mut Vec<Lamp>) {
    let near = |place: Vec2, reach: f32| seen.inflate(reach).contains(place);
    for hazard in &level.hazards {
        let home = hazard.home;
        match hazard.trap {
            // Une lampe toutes les deux cases, en damier dans un bassin profond.
            Trap::Lava => {
                let cell = (home / TILE).floor().as_ivec2();
                let reach = 6.5 * TILE;
                if (cell.x + cell.y).rem_euclid(2) == 0 && near(home, reach) {
                    let force = 1.6 * flicker(now, home.x);
                    lamps.push(Lamp::new(home, reach, LAVA, force));
                }
            }
            Trap::Laser { length } => {
                let pose = hazard.pose(now);
                let reach = 4.5 * TILE;
                let count = (length / (1.5 * TILE)).ceil().max(1.0);
                if pose.alpha == 0.0
                    || (home.x - seen.center().x).abs() > seen.half_size().x + reach
                {
                    continue;
                }
                for part in 0..count as i32 {
                    let along = (part as f32 + 0.5) / count - 0.5;
                    let place = pose.center + Vec2::Y * along * length;
                    lamps.push(Lamp::new(place, reach, LASER, 1.3 * pose.alpha));
                }
            }
            _ => {}
        }
    }
    for tide in &level.tides {
        let Some(surface) = tide.surface else {
            continue;
        };
        // Dedans aussi : les corniches englouties y feraient de l'ombre.
        let rows = ((surface - tide.bottom) / (2.0 * TILE)).ceil() as i32;
        let columns = ((tide.right - tide.left) / TILE) as i32;
        for (x, row) in (0..columns).flat_map(|x| (0..rows).map(move |row| (x, row))) {
            let place = Vec2::new(
                tide.left + (x as f32 + 0.5) * TILE,
                surface - (0.5 + 2.0 * row as f32) * TILE,
            );
            let solid = level.is_solid((place / TILE).floor().as_ivec2());
            if (x + row) % 2 == 0 && !solid && near(place, 6.5 * TILE) {
                let force = 1.6 * flicker(now, place.x);
                lamps.push(Lamp::new(place, 6.5 * TILE, LAVA, force));
            }
        }
    }
    if level.theme == Theme::Neon {
        let low = (seen.min / TILE).floor().as_ivec2() - 1;
        let high = (seen.max / TILE).ceil().as_ivec2() + 1;
        for x in (low.x..high.x).filter(|x| x.rem_euclid(2) == 0) {
            for y in low.y..high.y {
                let cell = IVec2::new(x, y);
                if level.is_solid(cell) && level.bare_top(cell).is_some() {
                    let place = (cell.as_vec2() + Vec2::new(0.5, 1.1)) * TILE;
                    lamps.push(Lamp::new(place, 3.6 * TILE, NEON, 0.8));
                }
            }
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct LightMaterial {
    #[uniform(0)]
    frame: Vec4,
    #[texture(1)]
    #[sampler(2)]
    map: Handle<Image>,
}

impl Material2d for LightMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/lighting.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }

    /// Deux fois l'un par l'autre : la lumiere peut assombrir ou eclaircir.
    fn specialize(
        _: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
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

/// Le rectangle qui porte la carte, devant le niveau.
#[derive(Component)]
struct LightSheet;

fn blank(size: IVec2) -> Image {
    let mut image = Image::new_fill(
        Extent3d {
            width: size.x as u32,
            height: size.y as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[180, 180, 180, 255],
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::linear();
    image
}

fn spawn_sheet(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut looks: ResMut<Assets<LightMaterial>>,
) {
    let look = LightMaterial {
        frame: Vec4::ONE,
        map: images.add(blank(IVec2::ONE)),
    };
    commands.spawn((
        LightSheet,
        bevy::camera::visibility::RenderLayers::layer(UNSEEN),
        Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial2d(looks.add(look)),
        Transform::from_xyz(0.0, 0.0, DEPTH),
        Visibility::Hidden,
    ));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn light_level(
    state: Res<State<AppState>>,
    settings: Res<Settings>,
    time: Res<LevelTime>,
    level: Res<Level>,
    camera: Single<(&Transform, &Projection), (With<GameCamera>, Without<LightSheet>)>,
    hero: Query<&Transform, (With<Player>, Without<LightSheet>)>,
    halos: Query<(&ChildOf, &Halo)>,
    sources: Query<(&Gleam, &GlobalTransform, &InheritedVisibility)>,
    flashes: Query<(&Flash, &Transform), Without<LightSheet>>,
    sheet: Single<
        (
            &MeshMaterial2d<LightMaterial>,
            &mut Transform,
            &mut Visibility,
        ),
        With<LightSheet>,
    >,
    mut images: ResMut<Assets<Image>>,
    mut looks: ResMut<Assets<LightMaterial>>,
) {
    let (look, mut transform, mut visibility) = sheet.into_inner();
    let (camera, projection) = camera.into_inner();
    let Projection::Orthographic(ortho) = projection else {
        return;
    };
    // L'editeur montre les blocs tels quels.
    if !settings.lights || *state.get() == AppState::Editor || ortho.area.is_empty() {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);

    let place = camera.translation.truncate();
    let seen = Rect::from_corners(ortho.area.min + place, ortho.area.max + place);
    let hero = hero
        .single()
        .map_or(place, |hero| hero.translation.truncate());
    let now = time.seconds();
    // Dans le noir, celui de dark.rs suffit.
    let ambient = if level.is_dark(place.x) {
        Vec3::splat(0.9)
    } else {
        ambient(level.theme)
    };

    let mut lamps = Vec::new();
    level_lamps(&level, seen, now, &mut lamps);
    lamps.push(Lamp::new(
        hero,
        6.0 * TILE,
        HERO,
        1.1 * (1.0 - ambient.max_element()).max(0.0),
    ));
    for (parent, halo) in &halos {
        if let Ok((gleam, place, shown)) = sources.get(parent.parent())
            && shown.get()
            && halo.lit > 0.0
        {
            let place = place.translation().truncate() + gleam.shift;
            // Une luciole passe derriere le sol : elle ne l'eclaire pas.
            if level.is_ground(place) {
                continue;
            }
            let reach = 1.5 * gleam.reach;
            lamps.push(Lamp::new(place, reach, gleam.color, 3.2 * halo.lit));
        }
    }
    let blast = if is_calm() { 0.5 } else { 2.5 };
    for (flash, place) in &flashes {
        let force = blast * flash.light();
        lamps.push(Lamp::new(
            place.translation.truncate(),
            8.0 * TILE,
            BLAST,
            force,
        ));
    }

    let mut map = LightMap::new(seen, &level, hero);
    for lamp in lamps {
        map.add(lamp);
    }
    let Some(mut look) = looks.get_mut(&look.0) else {
        return;
    };
    // Le changer previent aussi Bevy que son image est nouvelle.
    let (corner, size) = (map.corner.as_vec2() * GRAIN, map.size.as_vec2() * GRAIN);
    look.frame = Vec4::new(corner.x, corner.y, size.x, size.y);
    let mut image = blank(map.size);
    image.data = Some(map.pixels(ambient));
    let _ = images.insert(&look.map, image);
    transform.translation = (corner + size / 2.0).extend(DEPTH);
    transform.scale = size.extend(1.0);
}

pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<LightMaterial>::default())
            .add_systems(Startup, spawn_sheet)
            .add_systems(
                PostUpdate,
                light_level
                    .after(gleam::shine)
                    .before(TransformSystems::Propagate)
                    .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::LevelFile;

    /// La camera depasse des bords : la ville neon plantait pres de son drapeau.
    #[test]
    fn every_level_is_lit_up_to_its_edges() {
        let levels = crate::level::Levels::load();
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            let size = Vec2::new(level.width as f32, level.height as f32) * TILE;
            let seen = Rect::from_corners(Vec2::splat(-12.0 * TILE), size + 12.0 * TILE);
            level_lamps(&level, seen, 1.0, &mut Vec::new());
            for y in -12..level.height + 12 {
                for x in [-2, -1, level.width, level.width + 1] {
                    assert_eq!(level.bare_top(IVec2::new(x, y)), None, "{number}");
                }
            }
        }
    }

    /// Un sol, et un mur de trois cases colonne 20.
    fn scene(symbol: char) -> Level {
        let mut file = LevelFile::blank("Essai".into());
        for y in 2..5 {
            file.paint(IVec2::new(20, y), symbol).unwrap();
        }
        Level::new(&file)
    }

    fn at(map: &LightMap, x: f32, y: f32) -> f32 {
        let point = (Vec2::new(x, y) * PER_TILE as f32).floor().as_ivec2() - map.corner;
        map.light[map.index(point)].x
    }

    fn lit(level: &Level) -> LightMap {
        let seen = Rect::new(10.0 * TILE, 0.0, 30.0 * TILE, 15.0 * TILE);
        let mut map = LightMap::new(seen, level, Vec2::ZERO);
        let place = Vec2::new(18.0, 3.0) * TILE;
        map.add(Lamp::new(place, 6.0 * TILE, Color::WHITE, 1.0));
        map
    }

    #[test]
    fn walls_cast_shadows() {
        let map = lit(&scene('#'));
        // A la meme distance, a gauche et derriere le mur.
        let (open, hidden) = (at(&map, 14.5, 3.0), at(&map, 21.5, 3.0));
        assert!(open > 0.2 && hidden < 0.03, "{open} {hidden}");
        // Sa face est eclairee, mais pas son autre cote.
        assert!(at(&map, 20.1, 3.0) > 1.5 * at(&map, 20.9, 3.0));
        // Par-dessus, la lumiere passe.
        assert!(at(&map, 20.5, 6.5) > 0.1);
        // Et rien au-dela de sa portee.
        assert_eq!(at(&map, 11.0, 3.0), 0.0);
    }

    /// Un faux mur fait la meme ombre qu'un vrai, sauf quand on y est.
    #[test]
    fn fake_walls_are_not_betrayed() {
        let mut level = scene('B');
        let wall = lit(&level).light;
        for y in 2..5 {
            level.break_brick(IVec2::new(20, y));
        }
        assert_ne!(lit(&level).light, wall);
        level.veils = vec![(2..5).map(|y| IVec2::new(20, y)).collect()];
        assert_eq!(lit(&level).light, wall);
        let seen = Rect::new(10.0 * TILE, 0.0, 30.0 * TILE, 15.0 * TILE);
        let inside = LightMap::new(seen, &level, Vec2::new(20.5, 2.5) * TILE);
        assert!(!inside.walls[inside.index(IVec2::new(20, 3) * PER_TILE - inside.corner)]);
    }

    /// Sans lampe, le jour ne change rien ; et on y voit partout.
    #[test]
    fn every_world_stays_readable() {
        let themes = Theme::DIMENSIONS.map(|(theme, _)| theme);
        for theme in [Theme::Meadow, Theme::Cave].into_iter().chain(themes) {
            let light = ambient(theme);
            assert!(light.min_element() >= 0.28 && light.max_element() <= 1.0);
            assert!((brighten(light, Vec3::ZERO) - light).length() < 1e-6);
            let blinding = brighten(light, Vec3::splat(50.0));
            assert!(blinding.max_element() <= MOST);
            // Une lampe rouge reste rouge, meme tres forte.
            let red = brighten(light, Vec3::new(50.0, 5.0, 5.0)) - light;
            assert!(red.x > 9.0 * red.y);
        }
        assert_eq!(ambient(Theme::Meadow), Vec3::ONE);
    }

    /// Un octet qui vaut 1 : l'image comme elle est, a un rien pres.
    #[test]
    fn a_plain_map_changes_nothing() {
        let level = scene('#');
        let map = LightMap::new(Rect::new(0.0, 0.0, TILE, TILE), &level, Vec2::ZERO);
        let bytes = map.pixels(Vec3::ONE);
        assert_eq!(bytes.len(), 4 * map.walls.len());
        let light = MOST * (f32::from(bytes[0]) / 255.0).powi(2);
        assert!((light - 1.0).abs() < 0.01, "{light}");
    }
}
