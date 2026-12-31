//! Les courants sous l'eau : des cases qui emportent le heros. Ils sont plus
//! forts que lui : on ne les remonte pas a la nage. A cote, l'eau est calme.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    platform::collections::{HashMap, HashSet},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

use crate::{
    access::{Notice, What},
    art::Art,
    level::{Level, LevelEntity, LevelFile, SOLID},
    physics::{TILE, step},
    player::Player,
    sound::Sfx,
    water::blow_bubbles,
};

/// Leurs symboles en memoire, ecrits '←', '→', '↑' et '↓' dans les fichiers (voir
/// note.rs).
pub const LEFT: char = '\u{f}';
pub const RIGHT: char = '\u{10}';
pub const UP: char = '\u{11}';
pub const DOWN: char = '\u{12}';

/// Leur force. Il nage a 190 sur les cotes, et a 270 au mieux vers le haut.
const SIDEWAYS: f32 = 230.0;
const UPRIGHT: f32 = 290.0;
/// Il prend cette vitesse, puis la perd dans l'eau calme, en unites par seconde.
const GRIP: f32 = 2200.0;
const CALM: f32 = 700.0;

/// Ou vont ces courants, et a quelle vitesse.
pub type Currents = HashMap<IVec2, Vec2>;

/// La vitesse du courant de ce symbole.
pub fn flow(symbol: char) -> Option<Vec2> {
    match symbol {
        LEFT => Some(Vec2::new(-SIDEWAYS, 0.0)),
        RIGHT => Some(Vec2::new(SIDEWAYS, 0.0)),
        UP => Some(Vec2::new(0.0, UPRIGHT)),
        DOWN => Some(Vec2::new(0.0, -UPRIGHT)),
        _ => None,
    }
}

/// Une piece posee dans un courant ne l'arrete pas : il passe aussi dans sa case.
pub fn through_items(file: &LevelFile) -> Currents {
    let items = file
        .cells()
        .filter(|&(_, symbol)| symbol != '.' && flow(symbol).is_none());
    let items = items.filter(|(_, symbol)| !SOLID.contains(*symbol));
    let found = items.filter_map(|(cell, _)| {
        [IVec2::X, IVec2::Y].into_iter().find_map(|side| {
            let ends = [cell - side, cell + side].map(|cell| flow(file.at(cell)));
            let flow = ends[0].filter(|_| ends[0] == ends[1])?;
            (flow.dot(side.as_vec2()) != 0.0).then_some((cell, flow))
        })
    });
    found.collect()
}

/// Le courant a cet endroit ; nul dans l'eau calme, et hors de l'eau.
pub fn at(level: &Level, place: Vec2) -> Vec2 {
    let cell = (place / TILE).floor().as_ivec2();
    let flow = level.currents.get(&cell).copied().unwrap_or_default();
    if level.swims(place) { flow } else { Vec2::ZERO }
}

/// Peut-on nager de cette case a sa voisine ? Pas contre un courant.
pub fn lets_through(level: &Level, from: IVec2, to: IVec2) -> bool {
    let way = (to - from).as_vec2();
    [from, to]
        .iter()
        .filter_map(|cell| level.currents.get(cell))
        .all(|flow| flow.dot(way) >= 0.0)
}

/// Ce qui emporte le heros se rapproche du courant ou il est.
pub fn carry(drift: Vec2, flow: Vec2, dt: f32) -> Vec2 {
    let rate = if flow == Vec2::ZERO { CALM } else { GRIP };
    drift.move_towards(flow, rate * dt)
}

/// Pour l'editeur : une case de currents.png, vers la droite ou vers le haut, qu'on
/// retourne.
pub fn sprite(art: &Art, symbol: char) -> Sprite {
    let flow = flow(symbol).unwrap_or(Vec2::X);
    let corner = Vec2::X * if flow.x == 0.0 { 80.0 } else { 0.0 };
    Sprite {
        image: art.currents.clone(),
        rect: Some(Rect::from_corners(corner, corner + 16.0)),
        custom_size: Some(Vec2::splat(TILE)),
        flip_x: flow.x < 0.0,
        flip_y: flow.y < 0.0,
        ..default()
    }
}

/// Un pixel de flow.png (voir generate_currents.py), dans le jeu.
const PIXEL: f32 = 2.0;
/// Son dessin se repete tous les 64 pixels.
const PERIOD: f32 = 64.0;
/// Devant le decor, derriere tout ce qui vit.
const BEHIND: f32 = 0.4;
/// En combien de morceaux on coupe chaque cote d'une case : son bord est doux.
const CUTS: i32 = 4;
/// Il apparait un peu avant sa premiere case, et n'est entier que bien apres : en
/// cases, de travers. Dans le sens du courant, c'est `LONG` fois plus.
const OUTSIDE: f32 = 0.5;
const INSIDE: f32 = 1.1;
const LONG: f32 = 2.0;

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct FlowMaterial {
    #[texture(0)]
    drawing: Handle<Image>,
    /// Le chemin fait, en pixels du dessin.
    #[uniform(1)]
    gone: Vec4,
}

impl Material2d for FlowMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/current.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

pub struct CurrentPlugin;

impl Plugin for CurrentPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<FlowMaterial>::default())
            .add_systems(PostUpdate, draw_currents);
    }
}

/// Tous les courants d'un niveau qui vont dans ce sens.
#[derive(Component)]
pub struct Stream(Vec2);

pub fn spawn_currents(commands: &mut Commands, level: &Level) {
    for flow in [LEFT, RIGHT, UP, DOWN].into_iter().filter_map(flow) {
        if level.currents.values().any(|one| *one == flow) {
            let place = Transform::from_xyz(0.0, 0.0, BEHIND);
            commands.spawn((LevelEntity, Stream(flow), place, Visibility::default()));
        }
    }
}

/// Ce qu'on voit d'un courant a cet endroit, en cases : de 0 a 1. Il se fond dans
/// l'eau calme, mais pas contre la roche. Un faux mur compte comme elle : il ne
/// doit pas se trahir.
fn strength(level: &Level, flow: Vec2, place: Vec2) -> f32 {
    let here = place.floor().as_ivec2();
    let along = flow.normalize().abs();
    // De travers, les distances comptent plus.
    let gap = |cell: IVec2| {
        let low = cell.as_vec2();
        let far = (low - place).max(place - low - 1.0).max(Vec2::ZERO);
        (far * (1.0 - along * (1.0 - 1.0 / LONG))).length()
    };
    let (mut inside, mut outside) = (INSIDE, OUTSIDE);
    for x in -3..=3 {
        for y in -3..=3 {
            let cell = here + IVec2::new(x, y);
            if level.currents.get(&cell) == Some(&flow) {
                outside = outside.min(gap(cell));
            } else if !is_rock(level, cell) {
                inside = inside.min(gap(cell));
            }
        }
    }
    // Un bord droit se verrait encore.
    let wave = 0.14 * ((place.x * 2.3).sin() + (place.y * 2.9 + 1.0).sin());
    let depth = if outside > 0.0 { -outside } else { inside };
    let way = ((depth + wave + OUTSIDE - 0.28) / (OUTSIDE + INSIDE - 0.56)).clamp(0.0, 1.0);
    way * way * (3.0 - 2.0 * way)
}

fn is_rock(level: &Level, cell: IVec2) -> bool {
    level.is_solid(cell) || level.veils.iter().any(|veil| veil.contains(&cell))
}

/// Leur dessin : une nappe qui deborde sur les cases voisines, sauf la roche.
fn sheet(level: &Level, flow: Vec2) -> Mesh {
    let mine = level.currents.iter().filter(|(_, one)| **one == flow);
    let mut cells: HashSet<IVec2> = HashSet::default();
    for (cell, _) in mine {
        for x in -1..=1 {
            for y in -1..=1 {
                let near = *cell + IVec2::new(x, y);
                if !is_rock(level, near) {
                    cells.insert(near);
                }
            }
        }
    }
    let way = flow.normalize();
    let (mut places, mut spots, mut colors) = (Vec::new(), Vec::new(), Vec::new());
    let mut corners = Vec::new();
    for cell in cells {
        let first = places.len() as u32;
        for y in 0..=CUTS {
            for x in 0..=CUTS {
                let place = cell.as_vec2() + IVec2::new(x, y).as_vec2() / CUTS as f32;
                let world = place * TILE;
                places.push([world.x, world.y, 0.0]);
                spots.push([world.dot(way) / PIXEL, world.dot(way.perp()) / PIXEL]);
                colors.push([1.0, 1.0, 1.0, strength(level, flow, place)]);
            }
        }
        let line = CUTS as u32 + 1;
        for y in 0..CUTS as u32 {
            for x in 0..CUTS as u32 {
                let corner = first + y * line + x;
                let square = [0, 1, line, line, 1, line + 1];
                corners.extend(square.map(|step| corner + step));
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, spots)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(corners))
}

/// Un courant tout neuf recoit son image.
fn draw_currents(
    mut commands: Commands,
    art: Res<Art>,
    level: Res<Level>,
    streams: Query<(Entity, &Stream), Added<Stream>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut looks: ResMut<Assets<FlowMaterial>>,
) {
    for (entity, stream) in &streams {
        commands.entity(entity).insert((
            Mesh2d(meshes.add(sheet(&level, stream.0))),
            MeshMaterial2d(looks.add(FlowMaterial {
                drawing: art.flow.clone(),
                gone: Vec4::ZERO,
            })),
        ));
    }
}

/// Le bruit ne revient pas a chaque remous.
const QUIET: f32 = 1.0;

/// Ils coulent, et on entend quand l'un d'eux emporte le heros.
#[allow(clippy::too_many_arguments)]
pub fn current_movement(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    hero: Single<(&Transform, &Player)>,
    streams: Query<(&Stream, &MeshMaterial2d<FlowMaterial>)>,
    mut looks: ResMut<Assets<FlowMaterial>>,
    mut inside: Local<Vec2>,
    mut quiet: Local<f32>,
    mut sfx: MessageWriter<Sfx>,
    mut notices: MessageWriter<Notice>,
) {
    for (stream, look) in &streams {
        if let Some(mut look) = looks.get_mut(&look.0) {
            look.gone.x = (time.elapsed_secs_wrapped() * stream.0.length() / PIXEL) % PERIOD;
        }
    }
    let (place, player) = hero.into_inner();
    let place = place.translation.truncate();
    let away = player.death.is_some() || player.trip.is_some();
    let flow = if away { Vec2::ZERO } else { at(&level, place) };
    *quiet -= step(&time);
    if flow != Vec2::ZERO && flow != *inside && *quiet <= 0.0 {
        *quiet = QUIET;
        sfx.write(Sfx::Current);
        notices.write(Notice::new(What::Current(flow.as_ivec2().signum())));
        blow_bubbles(&mut commands, place, 4);
    }
    *inside = flow;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        level::{LevelFile, Theme},
        player::{Input, advance},
    };

    const DT: f32 = 1.0 / 60.0;

    /// Une mer ou ce courant remplit ces colonnes.
    fn sea(symbol: char) -> Level {
        let mut file = LevelFile::blank("Essai".into());
        file.set_theme(Theme::Ocean);
        for x in 40..60 {
            for y in 3..12 {
                file.paint(IVec2::new(x, y), symbol).unwrap();
            }
        }
        Level::new(&file)
    }

    /// Il part de la, et nage de toutes ses forces. Donne le chemin fait.
    fn swim(level: &Level, from: Vec2, direction: f32, strokes: bool, frames: usize) -> Vec2 {
        let (mut player, mut place, mut velocity) = (Player::default(), from, Vec2::ZERO);
        for frame in 0..frames {
            let input = Input {
                direction,
                // Des brasses pour rester a sa hauteur.
                jump_pressed: strokes && frame % 8 == 0 && place.y <= from.y,
                ..default()
            };
            let mut touched = level.touched.clone();
            let time = frame as f32 * DT;
            advance(
                &mut player,
                &mut place,
                &mut velocity,
                input,
                level,
                &mut touched,
                time,
                DT,
            );
        }
        place - from
    }

    #[test]
    fn nobody_swims_against_a_current() {
        let middle = Vec2::new(50.0, 7.5) * TILE;
        assert!(swim(&sea(RIGHT), middle, -1.0, true, 120).x > 0.5 * TILE);
        assert!(swim(&sea(LEFT), middle, 1.0, true, 120).x < -0.5 * TILE);
        assert!(swim(&sea(DOWN), middle, 0.0, true, 60).y < -0.2 * TILE);
        // Il monte sans rien faire.
        assert!(swim(&sea(UP), middle, 0.0, false, 60).y > 1.5 * TILE);
        // Et s'en ecarte quand il veut.
        assert!(swim(&sea(UP), middle, 1.0, false, 60).x > 4.0 * TILE);
    }

    /// Hors du courant, il se reprend vite ; hors de l'eau, rien ne coule.
    #[test]
    fn calm_water_gives_control_back() {
        let mut drift = flow(RIGHT).unwrap();
        for _ in 0..24 {
            drift = carry(drift, Vec2::ZERO, DT);
        }
        assert_eq!(drift, Vec2::ZERO);
        let mut level = sea(RIGHT);
        let middle = Vec2::new(50.0, 7.5) * TILE;
        assert!(at(&level, middle).x > 0.0 && at(&level, middle + 11.0 * TILE) == Vec2::ZERO);
        level.water = false;
        assert_eq!(at(&level, middle), Vec2::ZERO);
    }

    #[test]
    fn a_coin_does_not_stop_a_current() {
        let mut file = LevelFile::blank("Essai".into());
        for x in [40, 42, 44] {
            file.paint(IVec2::new(x, 5), RIGHT).unwrap();
        }
        file.paint(IVec2::new(41, 5), 'o').unwrap();
        let level = Level::new(&file);
        assert!(level.currents.contains_key(&IVec2::new(41, 5)));
        // Un trou voulu, lui, reste calme.
        assert!(!level.currents.contains_key(&IVec2::new(43, 5)));
    }

    /// Pas de bord net avec l'eau calme ; contre la roche, il reste entier.
    #[test]
    fn currents_melt_into_calm_water() {
        let mut file = LevelFile::blank("Essai".into());
        file.set_theme(Theme::Ocean);
        for x in 40..60 {
            for y in 2..8 {
                file.paint(IVec2::new(x, y), RIGHT).unwrap();
            }
        }
        let level = Level::new(&file);
        let flow = flow(RIGHT).unwrap();
        let at = |x: f32, y: f32| strength(&level, flow, Vec2::new(x, y));
        assert!(at(50.5, 5.0) > 0.99);
        assert!(at(50.5, 2.0) > 0.99, "au ras du sol");
        assert_eq!(at(50.5, 8.6), 0.0);
        // Jamais un saut, ni en travers, ni dans le sens du courant.
        for step in 0..80 {
            let far = step as f32 * 0.05;
            let up = (at(50.5, 5.0 + far) - at(50.5, 5.05 + far)).abs();
            let side = (at(37.0 + far, 5.0) - at(37.05 + far, 5.0)).abs();
            assert!(up < 0.12 && side < 0.12, "{far} {up} {side}");
        }
    }

    /// Dans les abysses, rien ne montre ou sont les faux murs.
    #[test]
    fn a_current_does_not_give_a_veil_away() {
        let levels = crate::level::Levels::load();
        let level = Level::new(levels.get(11).unwrap());
        let mut count = 0;
        for (&cell, &flow) in &level.currents {
            for side in [IVec2::X, -IVec2::X, IVec2::Y, -IVec2::Y] {
                if level.veils.iter().any(|veil| veil.contains(&(cell + side))) {
                    let edge = cell.as_vec2() + 0.5 + side.as_vec2() * 0.49;
                    assert!(strength(&level, flow, edge) > 0.95, "{cell}");
                    count += 1;
                }
            }
        }
        assert!(count >= 6);
    }
}
