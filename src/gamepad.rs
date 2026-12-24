//! Manettes (PS5, Xbox...). Les autres systemes lisent `Pad`, sans savoir
//! combien de manettes sont branchees ni lesquelles.

use bevy::{
    input::{InputSystems, gamepad::GamepadConnectionEvent},
    prelude::*,
    ui_widgets::ScrollArea,
};

use crate::{lang::tr, menu::AppState, settings::Settings};

/// Identifiant USB de Sony.
const SONY: u16 = 0x054c;
/// En dessous, le stick est considere comme au repos.
const DEAD_ZONE: f32 = 0.2;
/// A partir d'ici, on court a pleine vitesse.
const FULL_TILT: f32 = 0.8;
/// Inclinaison du stick qui compte comme un appui dans les menus.
const MENU_TILT: f32 = 0.5;
/// Direction maintenue dans un menu : attente, puis repetition.
const REPEAT_DELAY: f32 = 0.4;
const REPEAT_EVERY: f32 = 0.14;
/// Defilement au stick droit, en pixels par seconde.
const SCROLL_SPEED: f32 = 400.0;

/// Ce que demandent les manettes pendant cette image.
#[derive(Resource, Default)]
pub struct Pad {
    pub connected: bool,
    /// Pour ecrire "Croix" plutot que "A".
    pub playstation: bool,
    /// Le bouton qui vient d'etre appuye, quel qu'il soit.
    pub pressed: Option<GamepadButton>,
    /// De -1 (gauche) a 1 (droite) : un stick peu incline fait marcher.
    pub direction: f32,
    pub jump_held: bool,
    pub jump_pressed: bool,
    pub dash_pressed: bool,
    pub pound_pressed: bool,
    /// Un pas dans un menu : x vers la droite, y vers le bas.
    pub step: IVec2,
    pub confirm: bool,
    pub back: bool,
    pub pause: bool,
    scroll: f32,
    /// Direction maintenue dans un menu, et temps avant de la repeter.
    pub held: IVec2,
    repeat: f32,
}

/// Un texte d'aide qui change quand une manette est branchee.
#[derive(Component)]
pub struct Hint {
    pub keyboard: &'static str,
    pub pad: &'static str,
}

pub struct GamepadPlugin;

impl Plugin for GamepadPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pad>()
            .add_systems(PreUpdate, read_pads.after(InputSystems))
            .add_systems(
                Update,
                (
                    update_hints,
                    scroll_lists,
                    pause_when_unplugged.run_if(in_state(AppState::Playing)),
                ),
            );
    }
}

fn read_pads(
    time: Res<Time>,
    settings: Res<Settings>,
    pads: Query<&Gamepad>,
    mut pad: ResMut<Pad>,
) {
    let buttons = &settings.pad;
    let held = |button| pads.iter().any(|pad| pad.pressed(button));
    let pressed = |button| pads.iter().any(|pad| pad.just_pressed(button));
    // La manette dont le stick (ou la croix) est le plus incline.
    let strongest = |read: fn(&Gamepad) -> f32| {
        pads.iter()
            .map(read)
            .max_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(0.0)
    };
    let x = strongest(|pad| pad.left_stick().x + pad.dpad().x);
    let y = strongest(|pad| pad.left_stick().y + pad.dpad().y);

    pad.connected = !pads.is_empty();
    pad.playstation = pads.iter().any(|pad| pad.vendor_id() == Some(SONY));
    pad.pressed = pads
        .iter()
        .find_map(|pad| pad.get_just_pressed().next().copied());

    // En jeu : boutons choisis dans les reglages.
    let stick = strongest(|pad| pad.left_stick().x);
    let sides = f32::from(held(buttons.right)) - f32::from(held(buttons.left));
    pad.direction = (run_speed(stick) + sides).clamp(-1.0, 1.0);
    pad.jump_held = held(buttons.jump);
    pad.jump_pressed = pressed(buttons.jump);
    pad.dash_pressed = pressed(buttons.dash);
    pad.pound_pressed = pressed(buttons.pound);
    pad.pause = pressed(buttons.pause);

    // Dans les menus : toujours les memes, pour ne jamais rester bloque.
    // Croix sur PS5, A sur Xbox.
    pad.confirm = pressed(GamepadButton::South);
    // Rond ou B.
    pad.back = pressed(GamepadButton::East);
    pad.scroll = strongest(|pad| pad.right_stick().y);

    let held = menu_direction(x, y);
    pad.menu_step(held, time.delta_secs());
}

/// L'inclinaison du stick vers une vitesse de -1 a 1.
fn run_speed(x: f32) -> f32 {
    ((x.abs() - DEAD_ZONE) / (FULL_TILT - DEAD_ZONE)).clamp(0.0, 1.0) * x.signum()
}

/// Une seule direction a la fois : la plus marquee.
fn menu_direction(x: f32, y: f32) -> IVec2 {
    if x.abs().max(y.abs()) < MENU_TILT {
        IVec2::ZERO
    } else if x.abs() > y.abs() {
        IVec2::new(x.signum() as i32, 0)
    } else {
        // Le stick monte vers +1, les menus descendent.
        IVec2::new(0, -y.signum() as i32)
    }
}

/// Le nom ecrit sur le bouton, selon la marque.
pub fn button_name(button: GamepadButton, playstation: bool) -> String {
    use GamepadButton::*;
    let (sony, xbox) = match button {
        South => (tr("Croix", "Cross"), "A"),
        East => (tr("Rond", "Circle"), "B"),
        West => (tr("Carré", "Square"), "X"),
        North => ("Triangle", "Y"),
        LeftTrigger => ("L1", "LB"),
        RightTrigger => ("R1", "RB"),
        LeftTrigger2 => ("L2", "LT"),
        RightTrigger2 => ("R2", "RT"),
        LeftThumb => ("L3", tr("Stick gauche", "Left stick")),
        RightThumb => ("R3", tr("Stick droit", "Right stick")),
        Select => ("Create", tr("Affichage", "View")),
        Start => ("Options", "Menu"),
        Mode => ("PS", "Xbox"),
        DPadUp => (tr("Flèche haut", "D-pad up"), tr("Flèche haut", "D-pad up")),
        DPadDown => (
            tr("Flèche bas", "D-pad down"),
            tr("Flèche bas", "D-pad down"),
        ),
        DPadLeft => (
            tr("Flèche gauche", "D-pad left"),
            tr("Flèche gauche", "D-pad left"),
        ),
        DPadRight => (
            tr("Flèche droite", "D-pad right"),
            tr("Flèche droite", "D-pad right"),
        ),
        other => return format!("{other:?}"),
    };
    if playstation { sony } else { xbox }.into()
}

impl Pad {
    fn menu_step(&mut self, held: IVec2, dt: f32) {
        self.step = IVec2::ZERO;
        self.repeat -= dt;
        if held != self.held {
            self.held = held;
            self.step = held;
            self.repeat = REPEAT_DELAY;
        } else if self.repeat <= 0.0 {
            self.step = held;
            self.repeat = REPEAT_EVERY;
        }
    }
}

fn update_hints(pad: Res<Pad>, mut hints: Query<(&Hint, &mut Text)>) {
    for (hint, mut text) in &mut hints {
        let wanted = if pad.connected {
            hint.pad
        } else {
            hint.keyboard
        };
        if text.0 != wanted {
            text.0 = wanted.into();
        }
    }
}

/// Le stick droit fait defiler les listes, comme la molette.
fn scroll_lists(
    time: Res<Time>,
    pad: Res<Pad>,
    mut lists: Query<(&mut ScrollPosition, &ComputedNode), With<ScrollArea>>,
) {
    if pad.scroll.abs() < DEAD_ZONE {
        return;
    }
    for (mut position, node) in &mut lists {
        let hidden = (node.content_size() - node.size()) * node.inverse_scale_factor();
        let target = position.y - pad.scroll * SCROLL_SPEED * time.delta_secs();
        position.y = target.clamp(0.0, hidden.y.max(0.0));
    }
}

/// Batterie vide ou cable debranche : on n'abandonne pas le heros.
fn pause_when_unplugged(
    mut events: MessageReader<GamepadConnectionEvent>,
    mut next: ResMut<NextState<AppState>>,
) {
    if events.read().any(|event| event.disconnected()) {
        next.set(AppState::Paused);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stick_controls_speed() {
        assert_eq!(run_speed(0.1), 0.0);
        assert_eq!(run_speed(1.0), 1.0);
        assert_eq!(run_speed(-0.9), -1.0);
        assert!((run_speed(-0.5) + 0.5).abs() < 0.001);
    }

    #[test]
    fn menu_moves_once_then_repeats() {
        assert_eq!(menu_direction(0.2, 0.3), IVec2::ZERO);
        assert_eq!(menu_direction(0.4, 0.9), IVec2::new(0, -1));
        let mut pad = Pad::default();
        let down = menu_direction(0.0, -1.0);
        let steps = |pad: &mut Pad, held, frames| {
            (0..frames)
                .filter(|_| {
                    pad.menu_step(held, 0.02);
                    pad.step == IVec2::Y
                })
                .count()
        };
        assert_eq!(steps(&mut pad, down, 15), 1); // 0,3 s : un seul pas
        // 1 s : l'attente se termine, puis environ un pas toutes les 0,14 s.
        assert!((5..=7).contains(&steps(&mut pad, down, 50)));
        assert_eq!(steps(&mut pad, IVec2::ZERO, 50), 0);
    }
}
