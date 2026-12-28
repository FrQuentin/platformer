//! La petite image d'un niveau : le decor de son monde, puis ses cases, dessines
//! comme dans le jeu a l'endroit le plus rempli.

use std::collections::HashSet;

use bevy::prelude::*;

use crate::{
    art::{Art, LOOP, liquid},
    background,
    editor::place,
    level::{HEIGHT, LevelFile, Theme, tile_sprite, tile_top},
    physics::TILE,
};

/// Ce qu'elle montre, en cases : comme assets/previews/.
pub const COLUMNS: i32 = 19;
pub const ROWS: i32 = 10;
/// Une image du decor : 16 pixels par case.
const PIXELS: f32 = 16.0;
const SCENERY: f32 = 240.0;
/// Les grands decors depassent de leur case.
const AROUND: i32 = 5;

/// La case en bas a gauche de l'endroit le plus varie. Rien de special : le
/// depart.
pub fn best_place(level: &LevelFile) -> IVec2 {
    let (width, height) = (level.width(), level.height());
    let mut things = vec![Vec::new(); width as usize];
    for (cell, symbol) in level.cells() {
        let edge = level.dark.or(level.hidden.as_ref().map(|hidden| hidden.x));
        let dark = edge.is_some_and(|dark| cell.x >= dark as i32);
        if cell.y >= 0 && !dark && !".#()\"\\\u{2}\u{3}".contains(symbol) {
            things[cell.x as usize].push((cell.y, symbol));
        }
    }
    let mut best = (0, IVec2::ZERO);
    for y in 0..=(height - ROWS).min(HEIGHT as i32) {
        for x in 0..=(width - COLUMNS).max(0) {
            let end = (x + COLUMNS).min(width);
            let seen = things[x as usize..end as usize].iter().flatten();
            let seen = seen.filter(|thing| (y..y + ROWS).contains(&thing.0));
            let (mut kinds, mut count) = (HashSet::new(), 0);
            for &(_, symbol) in seen {
                kinds.insert(symbol);
                count += 1;
            }
            // Dix sortes de choses valent mieux que cent pieces.
            let score = 6 * kinds.len() + count.min(30);
            if score > best.0 {
                best = (score, IVec2::new(x, y));
            }
        }
    }
    best.1
}

/// Sur le bouton ou la fiche. `cell` : la taille d'une case.
pub fn add(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    assets: &AssetServer,
    level: &LevelFile,
    cell: f32,
) {
    let from = best_place(level);
    let size = Vec2::new(COLUMNS as f32, ROWS as f32) * cell;
    parent
        .spawn((
            Pickable::IGNORE,
            Node {
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                flex_shrink: 0.0,
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .with_children(|picture| {
            add_scenery(picture, assets, level.theme, cell);
            let to_screen = |world: Vec2| {
                let shift = (world / TILE - from.as_vec2()) * cell;
                Vec2::new(shift.x, size.y - shift.y)
            };
            let mut put = |sprite: Sprite, middle: Vec2| {
                let size = sprite.custom_size.unwrap_or(Vec2::splat(TILE)) / TILE * cell;
                add_image(picture, sprite, to_screen(middle), size);
            };
            let columns = from.x - AROUND..from.x + COLUMNS + AROUND;
            let rows = from.y - AROUND..from.y + ROWS + 1;
            let mut cells: Vec<_> = level
                .cells()
                .filter(|(at, symbol)| {
                    columns.contains(&at.x)
                        && rows.contains(&at.y)
                        && !".()Z\"\\\u{2}\u{3}".contains(*symbol)
                })
                .collect();
            for &(at, symbol) in &cells {
                if let Some((top, place)) = tile_top(art, level, at, symbol) {
                    let middle = crate::level::center(at) + place.translation.truncate();
                    put(top, middle);
                }
            }
            // Les grands decors derriere, les personnages devant.
            cells.sort_by_key(|(_, symbol)| match symbol {
                '!' => 0,
                'x' | 'y' | 'z' => 1,
                'P' | 'F' => 3,
                _ => 2,
            });
            for (at, symbol) in cells {
                let sprite = tile_sprite(art, level, at, symbol);
                let middle = place(symbol, at, &sprite);
                put(sprite, middle);
            }
            // La mer, dans les trous.
            let sea = match level.theme {
                Theme::Pirate => liquid::PIRATE_SEA,
                theme if theme.has_sea() => liquid::ISLAND_SEA,
                _ => return,
            };
            for x in from.x..from.x + COLUMNS {
                let hole = ".,".contains(level.at(IVec2::new(x, 0)));
                if !hole && level.theme != Theme::Pirate {
                    continue;
                }
                for y in 0..2 {
                    let at = IVec2::new(x, y);
                    let sprite = art.liquids.sprite(LOOP * liquid::row(sea, at, y == 1));
                    put(sprite, crate::level::center(at));
                }
            }
        });
}

/// Le bas du paysage, sur toute l'image.
fn add_scenery(picture: &mut ChildSpawnerCommands, assets: &AssetServer, theme: Theme, cell: f32) {
    let size = Vec2::new(COLUMNS as f32, ROWS as f32);
    let seen = size * PIXELS;
    for (part, file) in background::pictures(theme) {
        let image = ImageNode::new(assets.load(file)).with_mode(NodeImageMode::Stretch);
        let (image, middle, wide) = match part {
            "orb" => (image, Vec2::new(14.5, 2.5), Vec2::splat(6.0)),
            _ => {
                // Le ciel n'a qu'une colonne.
                let left = if part == "sky" { 0.0 } else { 60.0 };
                let right = if part == "sky" { 1.0 } else { left + seen.x };
                let rect = Rect::new(left, SCENERY - seen.y, right, SCENERY);
                (image.with_rect(rect), size / 2.0, size)
            }
        };
        picture.spawn((image, spot(middle * cell, wide * cell), Pickable::IGNORE));
    }
}

fn spot(middle: Vec2, size: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(middle.x - size.x / 2.0),
        top: Val::Px(middle.y - size.y / 2.0),
        width: Val::Px(size.x),
        height: Val::Px(size.y),
        ..default()
    }
}

/// Une image du jeu, dans l'interface.
fn add_image(picture: &mut ChildSpawnerCommands, sprite: Sprite, middle: Vec2, size: Vec2) {
    let image = ImageNode {
        color: sprite.color,
        image: sprite.image,
        texture_atlas: sprite.texture_atlas,
        flip_x: sprite.flip_x,
        flip_y: sprite.flip_y,
        rect: sprite.rect,
        image_mode: NodeImageMode::Stretch,
        ..default()
    };
    picture.spawn((image, spot(middle, size), Pickable::IGNORE));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    #[test]
    fn the_picture_shows_the_busiest_place() {
        let mut level = LevelFile::blank("Essai".into());
        // Rien que le depart.
        assert_eq!(best_place(&level), IVec2::ZERO);
        for (x, symbol) in (70..).zip("BoE?S".chars()) {
            level.paint(IVec2::new(x, 5), symbol).unwrap();
        }
        let place = best_place(&level);
        assert!(place.x <= 70 && place.x + COLUMNS >= 75, "{place}");
        assert_eq!(place.y, 0);
    }

    #[test]
    fn the_picture_stays_on_the_level() {
        let levels = Levels::load();
        for (number, _) in levels.all() {
            let level = levels.get(number).unwrap();
            let place = best_place(level);
            assert!(place.min_element() >= 0, "{number}");
            assert!(place.x + COLUMNS <= level.width(), "{number}");
            assert!(place.y + ROWS <= level.height(), "{number}");
        }
    }
}
