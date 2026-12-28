//! La mini-carte : tout le niveau au milieu de la barre du haut, et un
//! cadre autour de ce qu'on voit. On clique dessus pour y aller.

use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::*;

/// La place des boutons de chaque cote, puis sa hauteur.
const LEFT: f32 = 330.0;
const RIGHT: f32 = 452.0;
const TALL: f32 = 40.0;
/// Ses cases sont plus larges que hautes, mais pas trop.
const STRETCH: f32 = 2.0;

/// L'image : un point par case.
#[derive(Component)]
pub struct Map;
/// Ce qu'on voit.
#[derive(Component)]
pub struct Seen;

/// La carte a l'ecran, dans la taille de reference de l'interface.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Place {
    corner: Vec2,
    size: Vec2,
    /// Le niveau, en cases, et sa premiere colonne.
    cells: Vec2,
    first: f32,
}

/// Le niveau entier, sous-sol et tours compris, ou son niveau cache.
pub fn cells(level: &LevelFile, inside: bool) -> IVec2 {
    let part = level.part(inside);
    IVec2::new(part.end - part.start, level.height() + DEPTH)
}

impl Place {
    /// Au milieu de sa place, aussi grande que possible.
    fn new(level: &LevelFile, inside: bool, width: f32) -> Self {
        let cells = cells(level, inside).as_vec2();
        let room = (width - LEFT - RIGHT).max(1.0);
        let size = Vec2::new(room.min(cells.x * STRETCH * TALL / cells.y), TALL);
        let top = (TOP_BAR - 3.0 - TALL) / 2.0;
        let corner = Vec2::new(LEFT + (room - size.x) / 2.0, top);
        Self {
            corner,
            size,
            cells,
            first: level.part(inside).start as f32,
        }
    }

    /// Du coin de la carte a la case zero.
    fn shift(self) -> Vec2 {
        Vec2::new(self.first, -DEPTH as f32)
    }

    fn contains(self, cursor: Vec2) -> bool {
        Rect::from_corners(self.corner, self.corner + self.size).contains(cursor)
    }

    /// De l'ecran au niveau, puis l'inverse.
    fn world(self, cursor: Vec2) -> Vec2 {
        let part = (cursor - self.corner) / self.size;
        let cell = Vec2::new(part.x, 1.0 - part.y) * self.cells;
        (cell + self.shift()) * TILE
    }

    fn screen(self, world: Vec2) -> Vec2 {
        let part = (world / TILE - self.shift()) / self.cells;
        self.corner + Vec2::new(part.x, 1.0 - part.y) * self.size
    }
}

pub fn spawn(commands: &mut Commands) {
    commands
        .spawn((
            DespawnOnExit(AppState::Editor),
            GlobalZIndex(1),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Px(TOP_BAR),
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .with_children(|bar| {
            let node = || Node {
                position_type: PositionType::Absolute,
                ..default()
            };
            // Sans ca, elle garderait ses proportions.
            let image = ImageNode::default().with_mode(NodeImageMode::Stretch);
            bar.spawn((Map, image, node(), Pickable::IGNORE));
            bar.spawn((
                Seen,
                Pickable::IGNORE,
                BorderColor::all(Color::WHITE),
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.16)),
                Node {
                    border: UiRect::all(Val::Px(2.0)),
                    ..node()
                },
            ));
        });
}

/// Va la ou l'on clique. Le bouton maintenu, la vue suit la souris.
pub fn touch(
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    levels: Res<Levels>,
    mut desk: ResMut<Desk>,
    mut held: Local<bool>,
) {
    let cursor = window.cursor_position().map(|cursor| cursor / scale.0);
    let place = levels.custom.as_ref();
    let place = place.map(|level| Place::new(level, desk.inside, window.width() / scale.0));
    let busy = desk.name.is_some() || desk.panel.is_some();
    if !mouse.pressed(MouseButton::Left) || busy {
        *held = false;
    } else if mouse.just_pressed(MouseButton::Left) {
        *held = cursor
            .zip(place)
            .is_some_and(|(cursor, place)| place.contains(cursor));
    }
    let (true, Some(cursor), Some(place), Some(view)) = (*held, cursor, place, desk.view) else {
        return;
    };
    let target = place.world(cursor);
    let frame = desk.frame(window.size(), scale.0);
    desk.bypass_change_detection().view = Some(go_to(view, frame, target));
}

/// Cet endroit au milieu. En hauteur, la vue ne bouge que s'il est cache : on
/// longe le niveau sans qu'elle saute.
fn go_to(mut view: View, frame: Frame, target: Vec2) -> View {
    let (low, high) = view.canvas(frame);
    view.center.x = target.x;
    view.center.y += target.y - target.y.clamp(low.y, high.y);
    view
}

/// Redessine la carte quand le niveau change, et deplace le cadre.
pub fn show(
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    levels: Res<Levels>,
    desk: Res<Desk>,
    mut images: ResMut<Assets<Image>>,
    map: Single<(&mut ImageNode, &mut Node), With<Map>>,
    mut seen: Single<&mut Node, (With<Seen>, Without<Map>)>,
) {
    let (Some(level), Some(view)) = (&levels.custom, desk.view) else {
        return;
    };
    let (mut image, mut node) = map.into_inner();
    if desk.stale {
        image.image = images.add(picture(level, desk.inside));
    }
    let place = Place::new(level, desk.inside, window.width() / scale.0);
    let put = |node: &mut Mut<Node>, corner: Vec2, size: Vec2| {
        let mut wanted = Node::clone(node);
        wanted.left = Val::Px(corner.x);
        wanted.top = Val::Px(corner.y);
        wanted.width = Val::Px(size.x);
        wanted.height = Val::Px(size.y);
        node.set_if_neq(wanted);
    };
    put(&mut node, place.corner, place.size);
    let (low, high) = view.canvas(desk.frame(window.size(), scale.0));
    let end = place.corner + place.size;
    let from = place.screen(Vec2::new(low.x, high.y));
    let to = place.screen(Vec2::new(high.x, low.y));
    // Un peu autour de la carte, pour voir le trait.
    let from = from.clamp(place.corner - 2.0, end);
    let to = to.clamp(place.corner, end + 2.0);
    put(&mut seen, from, (to - from).max(Vec2::splat(6.0)));
}

/// La couleur du sol de chaque monde.
fn ground(theme: Theme) -> [u8; 3] {
    match theme {
        Theme::Meadow => [122, 170, 72],
        Theme::Cave => [128, 116, 148],
        Theme::Desert => [218, 176, 104],
        Theme::Ice => [176, 220, 240],
        Theme::Haunted => [122, 104, 150],
        Theme::Clouds => [232, 236, 248],
        Theme::Factory => [158, 150, 146],
        Theme::Space => [150, 150, 178],
        Theme::Candy => [240, 160, 196],
        Theme::Ocean => [208, 186, 126],
        Theme::Neon => [150, 90, 214],
        Theme::Castle => [150, 146, 158],
        Theme::Island => [226, 200, 130],
        Theme::Pirate => [176, 124, 78],
    }
}

/// Un point de la carte. Chaque famille a la couleur de son onglet, en plus
/// clair.
fn color(level: &LevelFile, symbol: char, tab: Option<usize>) -> Option<[u8; 3]> {
    Some(match symbol {
        ERASER | '!' => return None,
        '#' | '/' | '|' => ground(level.theme),
        'L' | 'f' => [255, 108, 30],
        'o' | '$' | 'U' => [255, 222, 70],
        'P' => [255, 150, 40],
        'F' => [255, 255, 255],
        '(' | ')' | 'Z' => [190, 120, 255],
        _ => {
            let color = TAB_COLORS[tab?].to_srgba().mix(&Srgba::WHITE, 0.25);
            let [red, green, blue, _] = color.to_u8_array();
            [red, green, blue]
        }
    })
}

fn points(level: &LevelFile, inside: bool) -> (UVec2, Vec<u8>) {
    let size = cells(level, inside);
    let first = level.part(inside).start;
    let mut data = vec![0; (size.x * size.y * 4) as usize];
    let mut put = |cell: IVec2, [red, green, blue]: [u8; 3]| {
        let row = size.y - 1 - (cell.y + DEPTH);
        let column = cell.x - first;
        if (0..size.x).contains(&column) && (0..size.y).contains(&row) {
            let first = ((row * size.x + column) * 4) as usize;
            data[first..first + 4].copy_from_slice(&[red, green, blue, 255]);
        }
    };
    let tabs: HashMap<char, usize> = TABS
        .iter()
        .enumerate()
        .flat_map(|(tab, (_, _, tools))| tools.iter().map(move |tool| (tool.0, tab)))
        .collect();
    let mut marks = Vec::new();
    for (cell, symbol) in level.cells() {
        let sky = match level.dark {
            Some(dark) if cell.x >= dark as i32 => [22, 18, 34],
            _ if level.water => [26, 78, 124],
            _ => [52, 66, 108],
        };
        let color = color(level, symbol, tabs.get(&symbol).copied());
        put(cell, color.unwrap_or(sky));
        if let Some(color) = color.filter(|_| "PFZ".contains(symbol)) {
            marks.push((cell, color));
        }
    }
    // Le depart, le drapeau et le boss, plus gros, par-dessus le reste.
    for (cell, color) in marks {
        for shift in Area::new(IVec2::new(-1, 0), IVec2::new(1, 2)).cells() {
            put(cell + shift, color);
        }
    }
    (size.as_uvec2(), data)
}

pub fn picture(level: &LevelFile, inside: bool) -> Image {
    let (size, data) = points(level, inside);
    let mut image = Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    // Nette en grand ; en petit, une ligne fine ne disparait pas.
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_fits_in_its_bar() {
        let mut level = LevelFile::blank("Essai".into());
        for (change, rise) in [(0, 0), (600, 0), (-2000, 0), (0, 60)] {
            level.resize(change).unwrap();
            level.rise(rise).unwrap();
            for width in [1280.0, 1700.0] {
                let place = Place::new(&level, false, width);
                let end = place.corner + place.size;
                assert!(place.corner.x >= LEFT - 0.01 && end.x <= width - RIGHT + 0.01);
                assert!(place.corner.y > 0.0 && end.y < TOP_BAR);
                // D'un coin a l'autre du niveau, et retour.
                let low = Vec2::new(0.0, -DEPTH as f32) * TILE;
                let high = Vec2::new(level.width() as f32, level.height() as f32) * TILE;
                assert!(place.world(Vec2::new(place.corner.x, end.y)).distance(low) < 0.1);
                assert!(place.world(Vec2::new(end.x, place.corner.y)).distance(high) < 0.1);
                assert!(place.screen(low).distance(Vec2::new(place.corner.x, end.y)) < 0.1);
            }
        }
    }

    #[test]
    fn a_click_brings_the_place_to_the_middle() {
        let frame = Frame::new(Vec2::new(1280.0, 720.0), 1.0);
        let view = View::whole(frame);
        // Deja visible en hauteur : seulement vers le cote.
        let there = go_to(view, frame, Vec2::new(60.5, 7.0) * TILE);
        assert_eq!(there.center, Vec2::new(60.5 * TILE, view.center.y));
        // Le sous-sol etait cache.
        let target = Vec2::new(60.5, -5.0) * TILE;
        let there = go_to(view, frame, target);
        assert!((there.canvas(frame).0.y - target.y).abs() < 0.1);
    }

    #[test]
    fn every_symbol_is_on_the_map() {
        let mut level = LevelFile::blank("Essai".into());
        let at = |level: &LevelFile, cell: IVec2| {
            let (size, data) = points(level, false);
            assert_eq!(data.len() as u32, size.x * size.y * 4);
            let row = size.y as i32 - 1 - cell.y - DEPTH;
            let first = ((row * size.x as i32 + cell.x) * 4) as usize;
            [data[first], data[first + 1], data[first + 2]]
        };
        let cell = IVec2::new(50, 9);
        let sky = at(&level, cell);
        for (symbol, tab) in TABS
            .iter()
            .zip(0..)
            .flat_map(|(tab, index)| tab.2.iter().map(move |tool| (tool.0, index)))
            .filter(|&(symbol, _)| !is_area(symbol) && symbol != '!')
        {
            level.write(cell, symbol);
            assert_ne!(at(&level, cell), sky, "{symbol} {tab}");
        }
        assert_eq!(at(&level, IVec2::new(50, 0)), ground(Theme::Meadow));
        assert_eq!(at(&level, IVec2::new(50, -DEPTH)), ground(Theme::Meadow));
    }
}
