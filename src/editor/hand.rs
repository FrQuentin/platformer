//! L'editeur a la manette : un curseur sur le niveau, et une case choisie dans
//! les barres et les reglages.

use std::ops::Range;

use bevy::ui::{ComputedNode, UiGlobalTransform};

use super::*;
use crate::{gamepad::Pad, settings::Settings};

/// La vitesse du curseur, en hauteurs d'ecran par seconde.
const SPEED: f32 = 0.85;
const DEAD_ZONE: f32 = 0.2;
/// Defiler avec le stick droit enfonce.
const FAST: f32 = 4.0;
/// La croix avance case par case : attente, puis repetition.
const DELAY: f32 = 0.28;
const EVERY: f32 = 0.055;
/// La souris reprend la main au-dela de ce petit mouvement.
const NUDGE: f32 = 3.0;
/// Le curseur pousse la vue avant d'arriver au bord de l'ecran.
const EDGE: Vec2 = Vec2::new(0.22, 0.14);

/// Ce que fait la manette. La souris et elle ne dessinent jamais ensemble : la
/// derniere touchee a la main.
#[derive(Resource, Default)]
pub struct Hand {
    pub active: bool,
    /// Sa place dans le niveau.
    pub cursor: Option<Vec2>,
    /// Le bouton choisi, quand elle est dans les barres ou les reglages.
    pub focus: Option<Order>,
    /// Ou il est : le meme bouton peut etre dans une barre et dans le menu.
    pub place: Zone,
    /// La roue des outils est ouverte, et c'est celle d'un morceau.
    pub wheel: Option<bool>,
    /// La roue vient de se fermer : le stick ne sert pas avant d'etre lache.
    pub numb: bool,
    /// Le stick droit : defiler et zoomer.
    pub pan: Vec2,
    /// Poser et effacer : vient d'etre appuye, est maintenu.
    pub pressed: [bool; 2],
    pub held: bool,
    pub step: IVec2,
    pub wait: f32,
}

impl Hand {
    pub fn cell(&self) -> Option<IVec2> {
        let cell = |place: Vec2| (place / TILE).floor().as_ivec2();
        self.cursor.filter(|_| self.active).map(cell)
    }

    /// En arrivant : la manette garde la main si elle l'avait.
    pub fn rest(&mut self) {
        *self = Self {
            active: self.active,
            cursor: self.cursor,
            ..default()
        };
    }

    /// Les pas de la croix.
    fn walk(&mut self, step: IVec2, dt: f32) -> IVec2 {
        self.wait -= dt;
        if step != self.step {
            self.step = step;
            self.wait = DELAY;
            step
        } else if self.wait <= 0.0 {
            self.wait = EVERY;
            step
        } else {
            IVec2::ZERO
        }
    }

    /// Avance le curseur sans quitter le niveau.
    fn travel(
        &mut self,
        level: &LevelFile,
        part: Range<i32>,
        start: Vec2,
        stick: Vec2,
        step: IVec2,
    ) {
        let mut place = self.cursor.unwrap_or(start) + stick;
        if step != IVec2::ZERO {
            place = center((place / TILE).floor().as_ivec2() + step);
        }
        let low = center(IVec2::new(part.start, -DEPTH));
        let high = center(IVec2::new(part.end, level.height()) - 1);
        self.cursor = Some(place.clamp(low, high));
    }
}

/// La vue suit le curseur.
pub fn follow(view: &mut View, frame: Frame, cursor: Vec2) {
    let tall = frame.size.y - frame.top - frame.bottom;
    let edge = EDGE * Vec2::new(frame.size.x - frame.left, tall);
    let low = Vec2::new(frame.left + edge.x, frame.size.y - frame.bottom - edge.y);
    let high = Vec2::new(frame.size.x - edge.x, frame.top + edge.y);
    let (low, high) = (view.world(frame, low), view.world(frame, high));
    view.center += cursor - cursor.clamp(low, high);
}

/// Un stick, sans son jeu au repos ; peu incline, il est precis.
fn curve(stick: Vec2) -> Vec2 {
    let tilt = ((stick.length() - DEAD_ZONE) / (1.0 - DEAD_ZONE)).clamp(0.0, 1.0);
    stick.normalize_or_zero() * tilt * tilt.sqrt()
}

/// Le bouton d'a cote : sur la meme ligne vers les cotes, sinon le plus proche
/// de la ligne suivante. Les places sont a l'ecran, y vers le bas.
fn neighbour(places: &[(Order, Vec2, Vec2)], from: Order, step: IVec2) -> Option<Order> {
    let &(_, start, size) = places.iter().find(|place| place.0 == from)?;
    let same_row =
        |place: &Vec2, other: &Vec2| (place.y - start.y).abs() < (size.y + other.y) / 4.0;
    let others = places.iter().filter(|place| place.0 != from);
    if step.x != 0 {
        let ahead = |place: &Vec2| (place.x - start.x) * step.x as f32;
        return others
            .filter(|(_, place, other)| same_row(place, other) && ahead(place) > 0.0)
            .min_by(|a, b| ahead(&a.1).total_cmp(&ahead(&b.1)))
            .map(|place| place.0);
    }
    let ahead = |place: &Vec2| (place.y - start.y) * step.y as f32;
    let others: Vec<_> = others
        .filter(|(_, place, other)| !same_row(place, other) && ahead(place) > 0.0)
        .collect();
    let row = others.iter().map(|place| ahead(&place.1));
    let row = row.min_by(f32::total_cmp)?;
    others
        .into_iter()
        .filter(|place| ahead(&place.1) < row + size.y / 2.0)
        .min_by(|a, b| {
            let far = |place: &Vec2| (place.x - start.x).abs();
            far(&a.1).total_cmp(&far(&b.1))
        })
        .map(|place| place.0)
}

/// Les outils de cet onglet, dans ce monde.
fn tools(level: &LevelFile, tab: usize) -> Vec<char> {
    let tools = TABS[tab].2.iter().map(|tool| tool.0);
    tools.filter(|&symbol| exists(symbol, level)).collect()
}

/// L'outil rapide d'a cote, en boucle.
fn next_tool(desk: &Desk, level: &LevelFile, turn: i32) -> Option<char> {
    let tools = desk.recent.shown(level);
    let here = tools.iter().position(|&symbol| symbol == desk.symbol());
    let index = match here {
        Some(index) => (index as i32 + turn).rem_euclid(tools.len() as i32) as usize,
        None => 0,
    };
    tools.get(index).copied()
}

/// Ou l'on arrive quand quelque chose s'ouvre.
fn first_focus(desk: &Desk, level: &LevelFile, zone: Zone) -> Order {
    match zone {
        Zone::Sheet => Order::Close,
        Zone::Bars | Zone::Wheel => Order::Mode(desk.mode),
        Zone::Panel(Panel::More) => Order::Save,
        Zone::Panel(Panel::Keys) => Order::Shut,
        Zone::Side => side_focus(desk, level),
    }
}

/// Dans les blocs de gauche : celui qu'on tient, sinon le premier.
fn side_focus(desk: &Desk, level: &LevelFile) -> Order {
    let tools = tools(level, desk.tab);
    let here = tools.contains(&desk.symbol()).then(|| desk.symbol());
    here.or(tools.first().copied())
        .map_or(Order::Tab(desk.tab), Order::Pick)
}

/// Ce que devient la case choisie une fois ce bouton valide.
fn after(order: Order) -> Option<Order> {
    match order {
        Order::Pick(_)
        | Order::Recall(_)
        | Order::Mode(_)
        | Order::Part(_)
        | Order::Paste
        | Order::Judge
        | Order::Begin
        | Order::Shut
        | Order::Close => None,
        Order::Keyboard => Some(Order::Letter('A')),
        Order::Written => Some(Order::Keyboard),
        same => Some(same),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn drive(
    time: Res<Time<Real>>,
    pads: Query<&Gamepad>,
    pad: Res<Pad>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut motion: MessageReader<MouseMotion>,
    levels: Res<Levels>,
    desk: Res<Desk>,
    mut hand: ResMut<Hand>,
    buttons: Query<(&Trigger, Option<&Spot>, &ComputedNode, &UiGlobalTransform)>,
    mut orders: MessageWriter<Order>,
) {
    use GamepadButton::{
        East, LeftThumb, LeftTrigger2, North, RightThumb, RightTrigger2, Select, South, Start, West,
    };
    let dt = time.delta_secs().min(0.1);
    let moved: Vec2 = motion.read().map(|motion| motion.delta).sum();
    let hand = &mut *hand;
    let sum = |read: fn(&Gamepad) -> Vec2| pads.iter().map(read).sum::<Vec2>();
    let (left, right) = (sum(Gamepad::left_stick), sum(Gamepad::right_stick));
    let cross = sum(Gamepad::dpad).as_ivec2().signum();
    let tilted = left.length().max(right.length()) > 0.5 || cross != IVec2::ZERO;
    if tilted || pad.pressed.is_some() {
        hand.active = true;
    } else if moved.length() > NUDGE || mouse.get_just_pressed().next().is_some() {
        hand.active = false;
    }
    hand.pressed = [false; 2];
    hand.held = false;
    hand.pan = Vec2::ZERO;
    let (Some(level), Some(view)) = (&levels.custom, desk.view) else {
        return;
    };
    if !hand.active {
        hand.focus = None;
        hand.wheel = None;
        return;
    }
    let pressed = |button| pads.iter().any(|pad| pad.just_pressed(button));
    let held = |button| pads.iter().any(|pad| pad.pressed(button));
    let sheet = desk.name.is_some();
    if let Some(piece) = hand.wheel {
        let aimed = wheel::aimed(left + right + cross.as_vec2());
        if let Some(slot) = aimed {
            hand.focus = Some(wheel::tools(piece)[slot].0);
        }
        // On relache : c'est choisi. Sans rien viser, elle se referme.
        let done = !held(RightTrigger2) || pressed(South);
        if done && let Some(order) = hand.focus {
            orders.write(order);
        }
        if done || pressed(East) {
            hand.wheel = None;
            hand.focus = None;
            hand.place = Zone::Bars;
            hand.numb = true;
        }
        return;
    }
    let (left, right, cross) = if hand.numb {
        hand.numb = left.length().max(right.length()) > DEAD_ZONE || cross != IVec2::ZERO;
        default()
    } else {
        (left, right, cross)
    };
    // Start : le menu, ou "c'est fini" dans les reglages. Select : essayer, comme
    // il ramene de l'essai.
    if pressed(Start) {
        orders.write(match () {
            _ if desk.typing => Order::Written,
            _ if sheet => Order::Close,
            _ if desk.panel.is_some() => Order::Shut,
            _ => Order::More,
        });
        hand.focus = desk.typing.then_some(Order::Keyboard);
        return;
    }
    if pressed(Select) && !sheet {
        orders.write(Order::Test);
        hand.focus = None;
        return;
    }
    // Quelque chose vient de s'ouvrir, ou de se fermer.
    let mut zone = desk.zone();
    // Les blocs de gauche restent ouverts pendant qu'on dessine.
    let here = hand.focus.map(|_| hand.place);
    if zone == Zone::Bars && here == Some(Zone::Side) && !desk.folded {
        zone = Zone::Side;
    }
    if here != Some(zone) && (here.is_some() || zone != Zone::Bars) {
        hand.focus = (zone != Zone::Bars).then(|| first_focus(&desk, level, zone));
    }
    hand.place = zone;

    let Some(focus) = hand.focus else {
        hand.pan = curve(right);
        // Le stick enfonce : d'un bout a l'autre d'un long niveau.
        if held(RightThumb) {
            hand.pan.x *= FAST;
        }
        let step = hand.walk(cross, dt);
        let stick = curve(left) * SPEED * view.height * dt;
        hand.travel(
            level,
            level.part(desk.inside),
            view.center,
            stick,
            step * IVec2::new(1, 1),
        );
        hand.pressed = [pressed(South), pressed(West)];
        hand.held = held(South) || held(West);
        if pressed(North) {
            if desk.folded {
                orders.write(Order::Box);
            }
            hand.focus = Some(side_focus(&desk, level));
            hand.place = Zone::Side;
        } else if pressed(East) {
            orders.write(Order::Cancel);
        } else if pressed(LeftThumb) {
            orders.write(Order::Sample);
        } else if pressed(LeftTrigger2) {
            orders.write(Order::Undo);
        } else if pressed(RightTrigger2) {
            hand.wheel = Some(desk.selection.is_some() || desk.aim == Some(Aim::Paste));
            hand.place = Zone::Wheel;
            hand.pressed = [false; 2];
            hand.held = false;
            hand.pan = Vec2::ZERO;
        } else if pad.turn != 0
            && desk.mode != Mode::Select
            && let Some(symbol) = next_tool(&desk, level, pad.turn)
        {
            orders.write(Order::Recall(symbol));
        }
        return;
    };

    let places: Vec<_> = buttons
        .iter()
        .filter(|(_, _, node, _)| node.size().min_element() > 0.0)
        .filter(|(trigger, spot, _, _)| trigger.zone(*spot) == zone)
        .map(|(trigger, _, node, place)| (trigger.0, place.translation, node.size()))
        .collect();
    if pad.step != IVec2::ZERO {
        hand.focus = neighbour(&places, focus, pad.step).or(Some(focus));
    }
    // Une autre famille : son premier bloc.
    if pad.turn != 0 && zone == Zone::Side {
        let tab = (desk.tab as i32 + pad.turn).rem_euclid(TABS.len() as i32) as usize;
        orders.write(Order::Tab(tab));
        hand.focus = Some(
            tools(level, tab)
                .first()
                .map_or(Order::Tab(tab), |&tool| Order::Pick(tool)),
        );
    } else if pad.confirm {
        orders.write(focus);
        hand.focus = after(focus);
    } else if desk.typing && pressed(West) {
        orders.write(Order::Rub);
    } else if pad.back && desk.typing {
        orders.write(Order::Written);
        hand.focus = Some(Order::Keyboard);
    } else if pad.back && sheet {
        orders.write(Order::Close);
        hand.focus = None;
    } else if matches!(zone, Zone::Panel(_)) && pad.back {
        orders.write(Order::Shut);
        hand.focus = None;
    } else if pressed(North) && zone == Zone::Side {
        // Une seconde fois : on les range, pour mieux voir.
        orders.write(Order::Box);
        hand.focus = None;
    } else if pad.back {
        hand.focus = None;
    }
}

/// Select ramene de l'essai a l'editeur, s'il ne sert a rien d'autre.
pub fn leaves_test(pads: &Query<&Gamepad>, settings: &Settings) -> bool {
    let button = GamepadButton::Select;
    let keys = &settings.pad;
    let used = [
        keys.left, keys.right, keys.jump, keys.dash, keys.pound, keys.throw, keys.enter, keys.eat,
        keys.pause,
    ];
    !used.contains(&button) && pads.iter().any(|pad| pad.just_pressed(button))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cursor_moves_by_cells_and_stays_on_the_level() {
        let level = LevelFile::blank("Essai".into());
        let mut hand = Hand {
            active: true,
            ..default()
        };
        let start = Vec2::new(10.2, 5.7) * TILE;
        hand.travel(
            &level,
            level.part(false),
            start,
            Vec2::ZERO,
            IVec2::new(1, 0),
        );
        assert_eq!(hand.cell(), Some(IVec2::new(11, 5)));
        assert_eq!(hand.cursor, Some(center(IVec2::new(11, 5))));
        hand.travel(
            &level,
            level.part(false),
            start,
            Vec2::splat(-1e6),
            IVec2::ZERO,
        );
        assert_eq!(hand.cell(), Some(IVec2::new(0, -DEPTH)));
        hand.travel(
            &level,
            level.part(false),
            start,
            Vec2::splat(1e6),
            IVec2::ONE,
        );
        assert!(level.contains(hand.cell().unwrap()));
        // La souris a repris la main.
        hand.active = false;
        assert_eq!(hand.cell(), None);
    }

    /// Un appui : un pas. Maintenue, la croix attend puis repart.
    #[test]
    fn the_cross_repeats() {
        let mut hand = Hand::default();
        let right = IVec2::X;
        assert_eq!(hand.walk(right, 0.016), right);
        assert_eq!(hand.walk(right, 0.016), IVec2::ZERO);
        assert_eq!(hand.walk(right, DELAY), right);
        assert_eq!(hand.walk(IVec2::ZERO, 0.016), IVec2::ZERO);
        assert_eq!(hand.walk(right, 0.016), right);
    }

    #[test]
    fn the_focus_goes_to_the_next_button() {
        let size = Vec2::splat(40.0);
        let place = |order, x, y| (order, Vec2::new(x, y), size);
        let places = [
            place(Order::Test, 900.0, 20.0),
            place(Order::Tab(0), 100.0, 500.0),
            place(Order::Tab(1), 200.0, 502.0),
            place(Order::Pick('#'), 90.0, 560.0),
            place(Order::Pick('B'), 140.0, 560.0),
        ];
        let go = |from, x, y| neighbour(&places, from, IVec2::new(x, y));
        assert_eq!(go(Order::Tab(0), 1, 0), Some(Order::Tab(1)));
        assert_eq!(go(Order::Tab(1), 1, 0), None);
        assert_eq!(go(Order::Tab(1), 0, 1), Some(Order::Pick('B')));
        assert_eq!(go(Order::Pick('#'), 0, -1), Some(Order::Tab(0)));
        assert_eq!(go(Order::Tab(0), 0, -1), Some(Order::Test));
        assert_eq!(go(Order::Test, 0, -1), None);
    }

    #[test]
    fn the_view_follows_the_cursor() {
        let frame = Frame::new(Vec2::new(1280.0, 720.0), 1.0);
        let level = LevelFile::blank("Essai".into());
        let mut view = View::whole(frame);
        view.keep(frame, &level, false);
        let still = view;
        let middle = view.world(frame, Vec2::new(640.0, 300.0));
        follow(&mut view, frame, middle);
        assert_eq!(view, still);
        let far = Vec2::new(60.0, 5.0) * TILE;
        follow(&mut view, frame, far);
        let edge = view.world(frame, Vec2::new(1280.0 * (1.0 - EDGE.x), 0.0)).x;
        assert!((edge - far.x).abs() < 0.1);
    }

    #[test]
    fn tools_turn_in_a_loop() {
        let level = LevelFile::blank("Essai".into());
        let mut desk = Desk::default();
        assert_eq!(next_tool(&desk, &level, 1), Some('B'));
        assert_eq!(next_tool(&desk, &level, -1), Some('c'));
        desk.symbol = Some(ERASER);
        assert_eq!(next_tool(&desk, &level, 1), Some('#'));
        // A gauche, on arrive sur le bloc qu'on tient.
        assert_eq!(side_focus(&desk, &level), Order::Pick('#'));
        desk.symbol = Some('B');
        assert_eq!(side_focus(&desk, &level), Order::Pick('B'));
        // Le menu s'ouvre sur ce qu'on y cherche le plus.
        let menu = Zone::Panel(Panel::More);
        assert_eq!(first_focus(&desk, &level, menu), Order::Save);
        // Chaque onglet a des outils dans ce monde.
        assert!((0..TABS.len()).all(|tab| !tools(&level, tab).is_empty()));
    }
}
