//! La roue des outils : R2 l'ouvre, le stick vise, relacher choisit.

use std::f32::consts::TAU;

use super::*;

/// En dessous, le stick ne vise rien.
const TILT: f32 = 0.5;
/// Du milieu de la roue au milieu d'un bouton, puis la taille de tout.
const RADIUS: f32 = 132.0;
const WHOLE: f32 = 392.0;

type Slot = (Order, &'static str, &'static str);

/// Les huit outils, en partant du haut et vers la droite. Ceux de gauche ne
/// bougent pas d'une roue a l'autre.
pub fn tools(piece: bool) -> [Slot; 8] {
    let [brush, rectangle, fill, select] =
        MODES.map(|(mode, french, english)| (Order::Mode(mode), french, english));
    let paste = (Order::Paste, "Coller", "Paste");
    let undo = (Order::Undo, "Annuler", "Undo");
    let redo = (Order::Redo, "Rétablir", "Redo");
    if piece {
        return [
            (Order::Copy, "Copier", "Copy"),
            (Order::Cut, "Couper", "Cut"),
            (Order::Flip, "Retourner", "Flip"),
            (Order::Clear, "Vider", "Clear"),
            brush,
            paste,
            undo,
            redo,
        ];
    }
    let sample = (Order::Sample, "Pipette", "Pick block");
    [brush, rectangle, fill, select, sample, paste, undo, redo]
}

/// L'outil vise. Le stick monte vers +1.
pub fn aimed(stick: Vec2) -> Option<usize> {
    let turn = stick.x.atan2(stick.y) / TAU * 8.0;
    (stick.length() > TILT).then(|| (turn.round() as i32).rem_euclid(8) as usize)
}

/// La roue montree, et si c'est celle d'un morceau.
#[derive(Component)]
pub struct Wheel(bool);

pub fn show(
    mut commands: Commands,
    ui: Res<UiArt>,
    (desk, hand): (Res<Desk>, Res<Hand>),
    wheels: Query<(Entity, &Wheel)>,
) {
    let mut found = false;
    for (entity, wheel) in &wheels {
        if Some(wheel.0) == hand.wheel {
            found = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    let Some(piece) = hand.wheel.filter(|_| !found) else {
        return;
    };
    let screen = Node {
        position_type: PositionType::Absolute,
        top: Val::Px(TOP_BAR),
        bottom: Val::Px(BOTTOM_BAR),
        left: Val::Px(if desk.folded { 0.0 } else { SIDE }),
        right: Val::Px(0.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let disk = Node {
        width: Val::Px(WHOLE),
        height: Val::Px(WHOLE),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border: UiRect::all(Val::Px(3.0)),
        border_radius: BorderRadius::MAX,
        ..default()
    };
    commands
        .spawn((
            DespawnOnExit(AppState::Editor),
            Wheel(piece),
            GlobalZIndex(2),
            Pickable::IGNORE,
            screen,
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    disk,
                    BackgroundColor(BAR.with_alpha(0.88)),
                    BorderColor::all(super::EDGE),
                ))
                .with_children(|disk| {
                    disk.spawn(pad_icon(&ui, Some(STICK)));
                    for (slot, (order, french, english)) in tools(piece).into_iter().enumerate() {
                        let (across, up) = (slot as f32 / 8.0 * TAU).sin_cos();
                        let middle = Vec2::splat(WHOLE / 2.0 - 3.0);
                        let corner = middle + RADIUS * Vec2::new(across, -up) - DOCK / 2.0;
                        let place = Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(corner.x.round()),
                            top: Val::Px(corner.y.round()),
                            ..default()
                        };
                        disk.spawn(place).with_children(|place| {
                            dock_button(place, &ui, tr(french, english), order)
                                .insert(Spot(Zone::Wheel));
                        });
                    }
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stick_aims_at_every_tool() {
        assert_eq!(aimed(Vec2::ZERO), None);
        assert_eq!(aimed(Vec2::new(0.2, -0.3)), None);
        assert_eq!(aimed(Vec2::Y), Some(0));
        assert_eq!(aimed(Vec2::X), Some(2));
        assert_eq!(aimed(Vec2::NEG_Y), Some(4));
        assert_eq!(aimed(Vec2::NEG_X), Some(6));
        assert_eq!(aimed(Vec2::new(-0.7, 0.7)), Some(7));
        for piece in [false, true] {
            let tools = tools(piece);
            for (i, tool) in tools.iter().enumerate() {
                assert!(icon(tool.0).is_some(), "{}", tool.1);
                assert!(tools[..i].iter().all(|other| other.0 != tool.0));
            }
        }
        // Les gestes communs restent au meme endroit.
        assert_eq!(tools(false)[5..], tools(true)[5..]);
    }
}
