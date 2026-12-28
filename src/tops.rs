//! Le relief des niveaux : le dessus du sol, des blocs et des tuyaux, qu'on voit
//! derriere les pieds, et l'ombre de ceux qui marchent dessus. Rien n'est solide
//! ici : le heros se pose toujours sur le haut de sa case. Les images viennent de
//! generate_depth.py.

use bevy::prelude::*;

use crate::{
    art::{Art, LOOP, ground},
    enemy::Enemy,
    level::{Level, LevelEntity, LevelFile, SOLID, Theme},
    physics::TILE,
    player::{PLAYER_SIZE, Player},
};

/// tops.png : quatre places dans la texture, par bords libres, puis les memes
/// dans l'ombre d'un mur, puis les pentes.
pub const PLACES: usize = 4;
pub const COLUMNS: usize = PLACES * 10;
const SHADED: usize = 4;
const RISES: usize = 8;
/// Les images, en pixels.
pub const GROUND: UVec2 = UVec2::new(16, 26);
/// Celle d'un bloc descend de deux pixels derriere lui : ses coins sont ronds.
pub const BLOCK: UVec2 = UVec2::new(16, 8);
pub const PIPE: UVec2 = UVec2::new(16, 9);
pub const LIQUID: UVec2 = UVec2::new(16, 14);
/// La lave et les deux mers, par place dans la texture.
pub const LIQUIDS: usize = 3 * PLACES;

/// Derriere tout ce qui bouge et les touffes d'herbe, devant le decor.
const BEHIND: f32 = -0.3;
/// Les plantes sortent devant le bord du fond.
const MOUTH: f32 = -0.6;

/// Le dessus d'un bloc : il change avec lui.
#[derive(Component)]
struct BlockTop;

/// L'ombre de quelqu'un, sur le sol dessous.
#[derive(Component)]
struct Shade;

pub struct TopsPlugin;

impl Plugin for TopsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, (follow_blocks, cast_shades));
    }
}

/// Une image de `size` pixels, sur une case ou posee dessus.
fn above(sprite: Sprite, size: UVec2, from: f32, z: f32) -> (Sprite, Transform) {
    let size = size.as_vec2() * 2.0;
    (
        Sprite {
            custom_size: Some(size),
            ..sprite
        },
        Transform::from_xyz(0.0, from + size.y / 2.0, z),
    )
}

/// Le dessus d'une case de sol. `kind` : ses bords, ou une pente (voir `ground`
/// dans art.rs).
pub fn ground_top(
    art: &Art,
    theme: Theme,
    x: i32,
    kind: usize,
    shaded: bool,
) -> Option<(Sprite, Transform)> {
    let look = match kind {
        ground::RISES => RISES,
        ground::FALLS => RISES + 1,
        // Sous une pente, ou enterree.
        _ if kind >= ground::RISES || kind & ground::TOP == 0 => return None,
        _ => (kind / ground::LEFT) % 4 + if shaded { SHADED } else { 0 },
    };
    let place = x.rem_euclid(PLACES as i32) as usize;
    let image = theme.row() * COLUMNS + look * PLACES + place;
    let sprite = art.tops.sprite(image);
    Some(above(sprite, GROUND, -TILE / 2.0, BEHIND))
}

/// Le dessus de cette case, et sa place par rapport a elle. `image` et `kind` :
/// voir `block_sprite` et `ground_kind` dans level.rs.
pub fn top_of(
    art: &Art,
    file: &LevelFile,
    cell: IVec2,
    symbol: char,
    image: usize,
    kind: Option<usize>,
) -> Option<(Sprite, Transform)> {
    if let Some(kind) = kind {
        // Le soleil vient de la gauche.
        let shaded = SOLID.contains(file.at(cell + IVec2::new(-1, 1)));
        return ground_top(art, file.theme, cell.x, kind, shaded);
    }
    let above_it = file.at(cell + IVec2::Y);
    match symbol {
        'T' if above_it != 'T' => {
            // Sa ligne de pipes.png a quatre morceaux, les deux du haut d'abord.
            let mouth = file.theme.row() * 2 + image % 2;
            Some(above(art.pipe_tops.sprite(mouth), PIPE, TILE / 2.0, MOUTH))
        }
        // Le ressort et le canon ont leur propre forme.
        'T' | 'S' | 'Q' | 'q' => None,
        // Meme sous une brique : elle peut casser.
        _ if SOLID.contains(symbol) => {
            let sprite = art.block_tops.sprite(image);
            Some(above(sprite, BLOCK, TILE / 2.0 - 4.0, BEHIND))
        }
        _ => None,
    }
}

/// Attache son dessus a cette case : il tremble et casse avec elle. S'il n'est
/// pas `still`, il change aussi d'image avec elle.
pub fn crown(entity: &mut EntityCommands, top: Option<(Sprite, Transform)>, still: bool) {
    match top {
        Some(top) if still => entity.with_child(top),
        Some(top) => entity.with_child((BlockTop, top)),
        None => entity,
    };
}

/// Le dessus d'une plateforme : il change et palit avec elle.
pub fn platform_top(art: &Art) -> impl Bundle + use<> {
    let sprite = art.platform_tops.sprite(0);
    (BlockTop, above(sprite, BLOCK, TILE / 2.0 - 4.0, BEHIND))
}

/// La surface d'un liquide, qui s'eloigne derriere ses vagues : son image, sa
/// place par rapport a sa case, et sa ligne. `kind` : voir `liquid`.
pub fn liquid_top(art: &Art, kind: usize, x: i32) -> (Sprite, Transform, usize) {
    let row = kind * PLACES + x.rem_euclid(PLACES as i32) as usize;
    let sprite = art.liquid_tops.sprite(row * LOOP);
    let (sprite, place) = above(sprite, LIQUID, TILE / 2.0 - 12.0, 0.0);
    (sprite, place, row)
}

/// Un bloc vide, une TNT allumee : leur dessus aussi.
#[allow(clippy::type_complexity)]
fn follow_blocks(
    blocks: Query<(&Sprite, &Children), (Changed<Sprite>, Without<BlockTop>)>,
    mut tops: Query<&mut Sprite, With<BlockTop>>,
) {
    for (block, children) in &blocks {
        for &child in children {
            let Ok(mut top) = tops.get_mut(child) else {
                continue;
            };
            let index = block.texture_atlas.as_ref().map_or(0, |atlas| atlas.index);
            if top.color != block.color {
                top.color = block.color;
            }
            if let Some(atlas) = &mut top.bypass_change_detection().texture_atlas
                && atlas.index != index
            {
                atlas.index = index;
                top.set_changed();
            }
        }
    }
}

/// Jusqu'ou son ombre le suit quand il saute.
const FAR: f32 = 5.0 * TILE;
const SHADE: Vec2 = Vec2::new(18.0, 5.0);

/// Le sol sous ce point, s'il n'est pas trop loin.
fn ground_under(level: &Level, from: Vec2) -> Option<f32> {
    const STEP: f32 = 4.0;
    if level.is_ground(from) {
        return None;
    }
    let steps = (FAR / STEP) as i32;
    let mut points = (1..=steps).map(|i| from - Vec2::Y * STEP * i as f32);
    let point = points.find(|&point| level.is_ground(point))?;
    let slope = level.slope(point).filter(|slope| point.y < slope.top);
    Some(match slope {
        Some(slope) => slope.top,
        None => ((point.y / TILE).floor() + 1.0) * TILE,
    })
}

/// Une ombre ronde sous le heros et les ennemis : on voit ou l'on retombe.
#[allow(clippy::type_complexity)]
fn cast_shades(
    mut commands: Commands,
    art: Res<Art>,
    level: Res<Level>,
    walkers: Query<(&Transform, Option<&Enemy>), (Or<(With<Player>, With<Enemy>)>, Without<Shade>)>,
    mut shades: Query<(&mut Transform, &mut Sprite, &mut Visibility), With<Shade>>,
) {
    let mut wanted = walkers.iter().filter_map(|(transform, enemy)| {
        let from = transform.translation.truncate();
        let ground = ground_under(&level, from)?;
        let size = enemy.map_or(PLAYER_SIZE, Enemy::size);
        // Plus petite et plus pale quand il est haut.
        let high = ((from.y - size.y / 2.0 - ground) / FAR).clamp(0.0, 1.0);
        let grown = size.x / PLAYER_SIZE.x * (1.0 - 0.5 * high);
        let slope = level.slope(Vec2::new(from.x, ground - 1.0));
        let turn = slope.map_or(0.0, |slope| -slope.downhill * std::f32::consts::FRAC_PI_4);
        let place = Transform::from_xyz(from.x, ground, 0.05)
            .with_scale(Vec3::new(grown, 1.0 - 0.3 * high, 1.0))
            .with_rotation(Quat::from_rotation_z(turn));
        Some((place, 0.42 * (1.0 - 0.7 * high)))
    });
    for (mut transform, mut sprite, mut visibility) in &mut shades {
        let shown = match wanted.next() {
            Some((place, alpha)) => {
                *transform = place;
                sprite.color.set_alpha(alpha);
                Visibility::Inherited
            }
            None => Visibility::Hidden,
        };
        visibility.set_if_neq(shown);
    }
    for (place, alpha) in wanted {
        let sprite = Sprite {
            color: Color::WHITE.with_alpha(alpha),
            custom_size: Some(SHADE * 2.0),
            ..Sprite::from_image(art.shade.clone())
        };
        commands.spawn((LevelEntity, Shade, sprite, place));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{art::platform, level::Levels};

    #[test]
    fn the_images_match() {
        let size = |name: &str| {
            let png = std::fs::read(format!("assets/{name}.png")).unwrap();
            [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()))
        };
        let grid = |cell: UVec2, columns: usize, rows: usize| {
            [(cell.x + 2) * columns as u32, (cell.y + 2) * rows as u32]
        };
        let worlds = Theme::DIMENSIONS.len() + 2;
        assert_eq!(size("tops"), grid(GROUND, COLUMNS, worlds));
        assert_eq!(size("liquid_tops"), grid(LIQUID, LOOP, LIQUIDS));
        assert_eq!(size("platform_tops"), grid(BLOCK, LOOP, platform::ROWS));
        assert_eq!(size("pipe_tops"), grid(PIPE, 2, worlds));
        let rows = crate::art::block::ROWS;
        assert_eq!(size("block_tops"), grid(BLOCK, LOOP, rows));
        assert_eq!(UVec2::from(size("shade")).as_vec2(), SHADE);
    }

    #[test]
    fn a_shadow_lies_on_the_ground() {
        let level = Level::new(Levels::load().get(1).unwrap());
        let feet = 2.0 * TILE;
        let above = |up: f32| ground_under(&level, Vec2::new(level.spawn.x, feet + up));
        assert_eq!([above(15.0), above(90.0)], [Some(feet); 2]);
        assert_eq!(above(FAR + 40.0), None);
        assert_eq!(above(-10.0), None);
    }
}
