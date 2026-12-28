//! La salle des machines : le decor des reglages. Un tableau de commande, une
//! plaque qui explique, et un hublot sur le vrai jeu, pour voir l'effet des
//! reglages de l'image. Ses images viennent de generate_machine.py.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::{
    lang::tr,
    menu::AppState,
    results::{Clock, How, SCREEN, add_ribbon, enter, play, sized},
};

const PIXEL: f32 = 4.0;
/// Les engrenages et les petites pieces.
const SMALL_PIXEL: f32 = 3.0;

/// Le tableau de commande, puis ce qui tient dans son cadre.
const RACK: Rect = Rect {
    min: Vec2::new(560.0, 212.0),
    max: Vec2::new(1256.0, 604.0),
};
const RACK_EDGE: Vec2 = Vec2::new(26.0, 24.0);
/// La plaque qui explique le reglage choisi.
const SHEET: Rect = Rect {
    min: Vec2::new(28.0, 212.0),
    max: Vec2::new(540.0, 480.0),
};
const SHEET_EDGE: f32 = 30.0;
/// Le cadre du hublot : le mur est perce derriere (voir HOLE dans
/// generate_machine.py).
const WINDOW: Rect = Rect {
    min: Vec2::new(28.0, 488.0),
    max: Vec2::new(540.0, 656.0),
};
/// Le mur continue au-dessus, pour les ecrans hauts.
const ABOVE: f32 = 82.0;
const WALL_TOP: Color = Color::srgb_u8(48, 50, 66);

const TABS: f32 = 160.0;
const FOOTER: f32 = 610.0;
/// La fente du tableau, et le milieu de ses engrenages.
const VENT: Vec2 = Vec2::new(640.0, 88.0);
const SLOT: Rect = Rect {
    min: Vec2::new(148.0, 4.0),
    max: Vec2::new(492.0, 84.0),
};

/// Tout est deja en place quand on change seulement d'onglet.
const SETTLED: f32 = 10.0;
/// La vitesse d'un grand engrenage, en radians par seconde.
const SPIN: f32 = 0.6;

#[derive(Component)]
pub struct Machine;

/// Un engrenage qui tourne : sa vitesse, et son angle au depart.
#[derive(Component, Clone, Copy)]
struct Gear {
    big: bool,
    speed: f32,
    angle: f32,
}

impl Gear {
    const FIRST: Self = Self {
        big: true,
        speed: SPIN,
        angle: 0.0,
    };

    fn teeth(self) -> f32 {
        if self.big { 12.0 } else { 8.0 }
    }

    /// Du milieu jusqu'a l'endroit ou il touche son voisin.
    fn radius(self) -> f32 {
        SMALL_PIXEL * if self.big { 15.0 } else { 10.0 }
    }

    fn size(self) -> Vec2 {
        Vec2::splat(SMALL_PIXEL * if self.big { 39.0 } else { 29.0 })
    }

    /// Son voisin, dans cette direction : une dent de l'un entre toujours entre
    /// deux dents de l'autre.
    fn beside(self, way: f32) -> Self {
        let next = Self {
            big: !self.big,
            ..self
        };
        let ratio = self.teeth() / next.teeth();
        Self {
            speed: -self.speed * ratio,
            angle: way + PI + (way - self.angle) * ratio - PI / next.teeth(),
            ..next
        }
    }

    fn at(self, time: f32) -> f32 {
        (self.angle + self.speed * time) % TAU
    }
}

pub struct MachinePlugin;

impl Plugin for MachinePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (advance.before(play), turn_gears).run_if(in_state(AppState::Settings)),
        );
    }
}

pub fn image(assets: &AssetServer, name: &str) -> ImageNode {
    ImageNode::new(assets.load(format!("ui/{name}.png")))
}

/// Les places a remplir : les onglets, la plaque, le tableau, puis les boutons
/// du bas.
pub struct Slots<'a> {
    pub tabs: &'a dyn Fn(&mut ChildSpawnerCommands),
    pub sheet: &'a dyn Fn(&mut ChildSpawnerCommands),
    pub rack: &'a dyn Fn(&mut ChildSpawnerCommands),
    pub footer: &'a dyn Fn(&mut ChildSpawnerCommands),
    pub help: &'a dyn Fn(&mut ChildSpawnerCommands),
}

/// Dessine la salle dans `root`. `inside` : on y etait deja.
pub fn furnish(root: &mut EntityCommands, assets: &AssetServer, inside: bool, slots: Slots) {
    let now = if inside { SETTLED } else { 0.0 };
    root.insert((
        Machine,
        Clock { now, ..default() },
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            overflow: Overflow::clip(),
            ..default()
        },
    ));
    // Pas de fond : le hublot est un vrai trou.
    // La salle est posee en bas de l'ecran, comme le sol du jeu : on y voit
    // toujours le heros.
    let filler = Node {
        width: Val::Percent(100.0),
        flex_grow: 1.0,
        flex_basis: Val::Px(0.0),
        ..default()
    };
    root.with_children(|root| {
        root.spawn((filler, BackgroundColor(WALL_TOP)));
        let screen = Node {
            width: Val::Px(SCREEN.x),
            height: Val::Px(SCREEN.y),
            flex_shrink: 0.0,
            ..default()
        };
        root.spawn(screen).with_children(|screen| {
            // Le mur depasse des deux cotes.
            let size = Vec2::new(640.0, 180.0 + ABOVE) * PIXEL;
            let wall = sized((SCREEN.x - size.x) / 2.0, -ABOVE * PIXEL, size);
            screen.spawn((image(assets, "machine_wall"), wall));
            fill(screen, assets, slots);
        });
    });
}

fn fill(screen: &mut ChildSpawnerCommands, assets: &AssetServer, slots: Slots) {
    let left = Gear::FIRST;
    let down = 0.45;
    add_gear(screen, assets, left, Vec2::new(150.0, 84.0));
    let step = (left.radius() + left.beside(0.0).radius()) * Vec2::from_angle(down);
    add_gear(
        screen,
        assets,
        left.beside(down),
        Vec2::new(150.0, 84.0) + step,
    );
    let up = PI - down;
    let step = Vec2::new(-step.x, step.y);
    add_gear(screen, assets, left, Vec2::new(1130.0, 84.0));
    add_gear(
        screen,
        assets,
        left.beside(up),
        Vec2::new(1130.0, 84.0) + step,
    );
    let title = tr("Réglages", "Settings");
    add_ribbon(screen, image(assets, "machine_sign"), title, 0.05);

    let tabs = Node {
        justify_content: JustifyContent::Center,
        ..sized(28.0, TABS, Vec2::new(SCREEN.x - 56.0, 44.0))
    };
    screen
        .spawn((tabs, enter(0.2, How::Slide(Vec2::NEG_Y * 260.0))))
        .with_children(|line| (slots.tabs)(line));

    // Le hublot ne bouge pas : le trou non plus.
    screen.spawn((
        image(assets, "machine_window"),
        sized(WINDOW.min.x, WINDOW.min.y, WINDOW.size()),
        Pickable::IGNORE,
    ));
    let inside = Vec2::splat(SHEET_EDGE);
    screen
        .spawn((
            image(assets, "machine_sheet"),
            sized(SHEET.min.x, SHEET.min.y, SHEET.size()),
            enter(0.1, How::Slide(Vec2::X * -620.0)),
        ))
        .with_children(|sheet| {
            let column = Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..sized(inside.x, inside.y - 6.0, SHEET.size() - 2.0 * inside)
            };
            sheet
                .spawn(column)
                .with_children(|column| (slots.sheet)(column));
        });
    screen
        .spawn((
            image(assets, "machine_rack"),
            sized(RACK.min.x, RACK.min.y, RACK.size()),
            enter(0.1, How::Slide(Vec2::X * 760.0)),
        ))
        .with_children(|rack| {
            let column = Node {
                flex_direction: FlexDirection::Column,
                ..sized(RACK_EDGE.x, RACK_EDGE.y, RACK.size() - 2.0 * RACK_EDGE)
            };
            rack.spawn(column)
                .with_children(|column| (slots.rack)(column));
        });
    let footer = Node {
        justify_content: JustifyContent::Center,
        column_gap: Val::Px(16.0),
        ..sized(RACK.min.x, FOOTER, Vec2::new(RACK.width(), 44.0))
    };
    screen
        .spawn((footer, enter(0.2, How::Slide(Vec2::Y * 160.0))))
        .with_children(|line| (slots.footer)(line));
    (slots.help)(screen);
}

/// `middle` : son milieu.
fn add_gear(parent: &mut ChildSpawnerCommands, assets: &AssetServer, gear: Gear, middle: Vec2) {
    let name = if gear.big { "gear_big" } else { "gear_small" };
    let corner = middle - gear.size() / 2.0;
    parent.spawn((
        gear,
        image(assets, name),
        sized(corner.x, corner.y, gear.size()),
        Pickable::IGNORE,
    ));
}

/// Sous une liste courte : une fente ou l'on voit tourner la machine.
pub fn add_vent(list: &mut ChildSpawnerCommands, assets: &AssetServer) {
    let rest = Node {
        flex_grow: 1.0,
        align_items: AlignItems::End,
        justify_content: JustifyContent::Center,
        ..default()
    };
    list.spawn((rest, Pickable::IGNORE)).with_children(|rest| {
        let node = Node {
            width: Val::Px(VENT.x),
            height: Val::Px(VENT.y),
            flex_shrink: 0.0,
            ..default()
        };
        rest.spawn((image(assets, "machine_vent"), node, Pickable::IGNORE))
            .with_children(|vent| {
                let slot = Node {
                    overflow: Overflow::clip(),
                    ..sized(SLOT.min.x, SLOT.min.y, SLOT.size())
                };
                vent.spawn((slot, Pickable::IGNORE)).with_children(|slot| {
                    let mut gear = Gear::FIRST;
                    let mut middle = Vec2::new(SLOT.width() / 2.0 - 150.0, SLOT.height() / 2.0);
                    for _ in 0..5 {
                        add_gear(slot, assets, gear, middle);
                        let next = gear.beside(0.0);
                        middle.x += gear.radius() + next.radius();
                        gear = next;
                    }
                });
            });
    });
}

/// Meme en pause, la salle vit : c'est l'horloge du monde reel.
fn advance(time: Res<Time<Real>>, mut clock: Single<&mut Clock, With<Machine>>) {
    clock.now += time.delta_secs().min(0.05);
}

fn turn_gears(time: Res<Time<Real>>, mut gears: Query<(&Gear, &mut UiTransform)>) {
    for (gear, mut transform) in &mut gears {
        transform.rotation = Rot2::radians(gear.at(time.elapsed_secs_wrapped()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Au point de contact, la dent de l'un tombe dans le creux de l'autre, a
    /// tout moment.
    #[test]
    fn gears_mesh() {
        for way in [0.0, 0.45, PI - 0.45] {
            let mut gear = Gear::FIRST;
            for _ in 0..4 {
                let next = gear.beside(way);
                for time in [0.0, 0.3, 1.7, 12.9] {
                    let a = (way - gear.at(time)) * gear.teeth() / TAU;
                    let b = (way + PI - next.at(time)) * next.teeth() / TAU;
                    let gap = (a + b).rem_euclid(1.0);
                    assert!((gap - 0.5).abs() < 0.01, "{gap}");
                }
                gear = next;
            }
        }
    }

    /// Le trou du mur est juste derriere le cadre du hublot.
    #[test]
    fn the_window_covers_its_hole() {
        let side = (640.0 * PIXEL - SCREEN.x) / 2.0;
        let hole = Rect::new(
            170.0 * PIXEL - side,
            125.0 * PIXEL,
            292.0 * PIXEL - side,
            161.0 * PIXEL,
        );
        assert!(WINDOW.contains(hole.min) && WINDOW.contains(hole.max));
        // Et plus grand que la vitre : quatre pixels de cadre.
        let glass = WINDOW.inflate(-4.0 * PIXEL);
        assert!(hole.contains(glass.min) && hole.contains(glass.max));
    }
}
