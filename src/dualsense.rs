//! La manette PS5 sous Windows. Le systeme ne la montre pas toujours aux jeux :
//! une mise a jour de Microsoft la cache (GameInput 4.0.306), et en Bluetooth
//! elle se tait des que Steam lui a parle. On la lit donc directement, puis on
//! la presente a Bevy comme les autres.

use std::sync::{Mutex, mpsc::Receiver};

use bevy::{
    input::{
        InputSystems,
        gamepad::{
            GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent,
            RawGamepadButtonChangedEvent, RawGamepadEvent,
        },
    },
    prelude::*,
    window::PrimaryWindow,
};

use crate::gamepad::SONY;

/// La DualSense, et la DualSense Edge.
const PRODUCTS: [u16; 2] = [0x0ce6, 0x0df2];
/// La manette Xbox 360 qu'imitent Steam et DS4Windows. Ils lui passent deja tout
/// ce que fait la vraie : lire les deux compterait chaque appui deux fois.
const COPY: (u16, u16) = (0x045e, 0x028e);

const AXES: [GamepadAxis; 4] = [
    GamepadAxis::LeftStickX,
    GamepadAxis::LeftStickY,
    GamepadAxis::RightStickX,
    GamepadAxis::RightStickY,
];

/// Dans l'ordre des bits de la manette, puis la croix.
const BUTTONS: [GamepadButton; 17] = [
    GamepadButton::West,
    GamepadButton::South,
    GamepadButton::East,
    GamepadButton::North,
    GamepadButton::LeftTrigger,
    GamepadButton::RightTrigger,
    GamepadButton::LeftTrigger2,
    GamepadButton::RightTrigger2,
    GamepadButton::Select,
    GamepadButton::Start,
    GamepadButton::LeftThumb,
    GamepadButton::RightThumb,
    GamepadButton::Mode,
    GamepadButton::DPadUp,
    GamepadButton::DPadRight,
    GamepadButton::DPadDown,
    GamepadButton::DPadLeft,
];

/// Ou en sont les sticks et les boutons, dans l'ordre d'`AXES` et `BUTTONS`.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct State {
    axes: [f32; 4],
    buttons: [f32; 17],
}

/// Traduit un message de la manette. Par cable, il fait 64 octets ; en Bluetooth
/// il y en a un court, et un long quand un autre programme l'a demande.
fn read(report: &[u8]) -> Option<State> {
    // Ou sont les sticks, les gachettes et les boutons.
    let (sticks, triggers, bits) = match (report.first()?, report.len()) {
        (0x01, 64) => (1, 5, 8),
        (0x01, _) => (1, 8, 5),
        (0x31, _) => (2, 6, 9),
        _ => return None,
    };
    let sticks = report.get(sticks..sticks + 4)?;
    let triggers = report.get(triggers..triggers + 2)?;
    let bits = report.get(bits..bits + 3)?;

    let tilt = |value: u8| (f32::from(value) - 127.5) / 127.5;
    // Vers le bas, la manette compte en montant.
    let axes = [
        tilt(sticks[0]),
        -tilt(sticks[1]),
        tilt(sticks[2]),
        -tilt(sticks[3]),
    ];
    let mut buttons = [0.0; 17];
    let held = u32::from(bits[0] >> 4) | u32::from(bits[1]) << 4 | u32::from(bits[2] & 1) << 12;
    for (index, button) in buttons[..13].iter_mut().enumerate() {
        *button = (held >> index & 1) as f32;
    }
    // Les gachettes s'enfoncent plus ou moins.
    buttons[6] = f32::from(triggers[0]) / 255.0;
    buttons[7] = f32::from(triggers[1]) / 255.0;
    // La croix fait le tour, depuis le haut ; 8 quand on n'y touche pas.
    let around = bits[0] & 0x0f;
    for (index, button) in (0..).zip(&mut buttons[13..]) {
        let near = around < 8 && matches!((around + 8 - 2 * index) % 8, 0 | 1 | 7);
        *button = f32::from(u8::from(near));
    }
    Some(State { axes, buttons })
}

/// Ce que dit le fil qui lit la manette : ou elle en est, ou rien quand elle
/// n'est plus la.
type News = Option<State>;

#[derive(Resource)]
struct Line(Mutex<Receiver<News>>);

/// La manette lue directement.
#[derive(Component)]
struct Direct;

pub struct DualsensePlugin;

impl Plugin for DualsensePlugin {
    fn build(&self, app: &mut App) {
        #[cfg(windows)]
        {
            let (sender, receiver) = std::sync::mpsc::channel();
            app.insert_resource(Line(Mutex::new(receiver)));
            let thread = std::thread::Builder::new().name("dualsense".into());
            if let Err(error) = thread.spawn(move || listen(&sender)) {
                warn!("Manette PS5 : {error}");
            }
        }
        app.add_systems(
            PreUpdate,
            pass_on.run_if(resource_exists::<Line>).before(InputSystems),
        );
    }
}

/// Attend la manette, puis la lit tant qu'elle est la.
#[cfg(windows)]
fn listen(sender: &std::sync::mpsc::Sender<News>) {
    use std::{thread::sleep, time::Duration};

    let mut api = match hidapi::HidApi::new() {
        Ok(api) => api,
        Err(error) => return warn!("Manette PS5 : {error}"),
    };
    loop {
        let _ = api.reset_devices();
        for product in PRODUCTS {
            let _ = api.add_devices(SONY, product);
        }
        // La manette a aussi d'autres prises : on veut celle du jeu.
        let device = api
            .device_list()
            .filter(|device| device.usage_page() == 1 && device.usage() == 5)
            .find_map(|device| device.open_device(&api).ok());
        if let Some(device) = device {
            let mut last = None;
            let mut report = [0; 1024];
            while let Ok(size) = device.read_timeout(&mut report, 1000) {
                let state = read(&report[..size]);
                if state.is_some() && state != last {
                    last = state;
                    if sender.send(state).is_err() {
                        return;
                    }
                }
            }
            if sender.send(None).is_err() {
                return;
            }
        }
        sleep(Duration::from_secs(1));
    }
}

/// Raconte a Bevy ce que fait la manette, comme le ferait gilrs.
#[allow(clippy::too_many_arguments)]
fn pass_on(
    mut commands: Commands,
    line: Res<Line>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    others: Query<(Entity, &Gamepad), Without<Direct>>,
    direct: Query<(Entity, Has<Gamepad>), With<Direct>>,
    mut now: Local<News>,
    mut told: Local<State>,
    mut connections: MessageWriter<GamepadConnectionEvent>,
    mut events: MessageWriter<RawGamepadEvent>,
) {
    let mut news = Vec::new();
    if let Ok(line) = line.0.lock() {
        news.extend(line.try_iter());
    }
    *now = news.last().copied().unwrap_or(*now);

    let copied = others
        .iter()
        .any(|(_, pad)| (pad.vendor_id(), pad.product_id()) == (Some(COPY.0), Some(COPY.1)));
    let wanted = now.is_some() && !copied;
    let (entity, connected) = match direct.single() {
        Ok(found) => found,
        Err(_) if wanted => (commands.spawn(Direct).id(), false),
        Err(_) => return,
    };
    if wanted != connected {
        let connection = if wanted {
            GamepadConnection::Connected {
                name: "DualSense".into(),
                vendor_id: Some(SONY),
                product_id: Some(PRODUCTS[0]),
            }
        } else {
            GamepadConnection::Disconnected
        };
        let event = GamepadConnectionEvent::new(entity, connection);
        events.write(event.clone().into());
        connections.write(event);
        *told = State::default();
        return;
    }
    if !wanted {
        return;
    }

    // Windows la montre aussi : une seule des deux suffit.
    for (other, pad) in &others {
        let ours = pad.product_id().is_some_and(|id| PRODUCTS.contains(&id));
        if ours && pad.vendor_id() == Some(SONY) {
            commands.entity(other).remove::<Gamepad>();
        }
    }

    // Quand on joue a autre chose, elle ne commande rien ici.
    let focused = window.is_none_or(|window| window.focused);
    let states: Vec<State> = if focused {
        news.into_iter().flatten().chain(*now).collect()
    } else {
        vec![State::default()]
    };
    for state in states {
        for (index, axis) in AXES.into_iter().enumerate() {
            let value = state.axes[index];
            if value != told.axes[index] {
                events.write(RawGamepadAxisChangedEvent::new(entity, axis, value).into());
            }
        }
        for (index, button) in BUTTONS.into_iter().enumerate() {
            let value = state.buttons[index];
            if value != told.buttons[index] {
                events.write(RawGamepadButtonChangedEvent::new(entity, button, value).into());
            }
        }
        *told = state;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Sender, channel};

    use bevy::input::InputPlugin;

    use super::*;

    /// Croix et L1 tenus, croix en haut a droite, stick gauche a fond a droite
    /// et en haut, R2 enfoncee.
    fn cable() -> Vec<u8> {
        let mut report = vec![0; 64];
        report[..11].copy_from_slice(&[1, 255, 0, 128, 128, 0, 255, 9, 0x21, 0x09, 0]);
        report
    }

    fn held(state: &State) -> Vec<GamepadButton> {
        let buttons = BUTTONS.into_iter().zip(state.buttons);
        buttons.filter(|(_, v)| *v == 1.0).map(|(b, _)| b).collect()
    }

    #[test]
    fn the_three_kinds_of_reports_say_the_same() {
        let state = read(&cable()).unwrap();
        assert_eq!(state.axes[..2], [1.0, 1.0]);
        assert!(state.axes[2..].iter().all(|tilt| tilt.abs() < 0.01));
        use GamepadButton as B;
        let wanted = [
            B::South,
            B::LeftTrigger,
            B::RightTrigger2,
            B::DPadUp,
            B::DPadRight,
        ];
        assert_eq!(held(&state), wanted);

        let mut short = vec![0; 78];
        short[..10].copy_from_slice(&[1, 255, 0, 128, 128, 0x21, 0x09, 0, 0, 255]);
        assert_eq!(read(&short), Some(state));
        let mut long = vec![0; 78];
        long[0] = 0x31;
        long[2..12].copy_from_slice(&cable()[1..11]);
        assert_eq!(read(&long), Some(state));

        // Un message inconnu, vide ou coupe ne fait rien.
        for report in [&[][..], &[0x05; 64], &[1, 128, 128], &[0x31]] {
            assert_eq!(read(report), None);
        }
    }

    #[test]
    fn every_button_has_its_bit() {
        for (index, button) in BUTTONS.into_iter().enumerate() {
            let mut report = cable();
            report[1..11].copy_from_slice(&[128, 128, 128, 128, 0, 0, 0, 8, 0, 0]);
            match index {
                0..4 => report[8] |= 0x10 << index,
                6 | 7 => report[index - 1] = 255,
                4..12 => report[9] = 1 << (index - 4),
                12 => report[10] = 1,
                _ => report[8] = 2 * (index as u8 - 13),
            }
            assert_eq!(held(&read(&report).unwrap()), [button]);
        }
    }

    fn app() -> (App, Sender<News>) {
        let (sender, receiver) = channel();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, InputPlugin, DualsensePlugin))
            .insert_resource(Line(Mutex::new(receiver)));
        (app, sender)
    }

    fn pads(app: &mut App) -> Vec<Gamepad> {
        let mut pads = app.world_mut().query::<&Gamepad>();
        pads.iter(app.world())
            .map(|pad| {
                let mut copy = Gamepad::default();
                for button in pad.get_pressed() {
                    copy.digital_mut().press(*button);
                }
                copy
            })
            .collect()
    }

    fn connect(app: &mut App, vendor: u16, product: u16) {
        let gamepad = app.world_mut().spawn_empty().id();
        let connection = GamepadConnection::Connected {
            name: "Autre".into(),
            vendor_id: Some(vendor),
            product_id: Some(product),
        };
        app.world_mut()
            .write_message(GamepadConnectionEvent::new(gamepad, connection));
    }

    #[test]
    fn bevy_sees_the_pad_once() {
        let (mut app, sender) = app();
        app.update();
        assert!(pads(&mut app).is_empty());
        // Windows la montre aussi.
        connect(&mut app, SONY, PRODUCTS[0]);
        sender.send(read(&cable())).unwrap();
        for _ in 0..3 {
            app.update();
        }
        let seen = pads(&mut app);
        assert_eq!(seen.len(), 1);
        assert!(seen[0].pressed(GamepadButton::South));
        // Un appui plus court qu'une image compte quand meme.
        sender.send(Some(State::default())).unwrap();
        app.update();
        assert!(!pads(&mut app)[0].pressed(GamepadButton::South));
        sender.send(read(&cable())).unwrap();
        sender.send(Some(State::default())).unwrap();
        app.update();
        let mut query = app.world_mut().query::<&Gamepad>();
        let pad = query.single(app.world()).unwrap();
        assert!(pad.just_pressed(GamepadButton::South));
        assert!(!pad.pressed(GamepadButton::South));
        // Debranchee, puis rebranchee.
        sender.send(None).unwrap();
        app.update();
        assert!(pads(&mut app).is_empty());
        sender.send(read(&cable())).unwrap();
        for _ in 0..3 {
            app.update();
        }
        assert!(pads(&mut app)[0].pressed(GamepadButton::South));
    }

    /// Steam ou DS4Windows la montrent deja comme une manette Xbox.
    #[test]
    fn a_copy_replaces_the_pad() {
        let (mut app, sender) = app();
        sender.send(read(&cable())).unwrap();
        for _ in 0..3 {
            app.update();
        }
        connect(&mut app, COPY.0, COPY.1);
        for _ in 0..3 {
            app.update();
        }
        let mut query = app.world_mut().query::<&Gamepad>();
        let pad = query.single(app.world()).unwrap();
        assert_eq!(pad.vendor_id(), Some(COPY.0));
    }

    #[test]
    fn it_rests_when_the_window_is_behind() {
        let (mut app, sender) = app();
        let window = Window {
            focused: false,
            ..default()
        };
        let window = app.world_mut().spawn((window, PrimaryWindow)).id();
        sender.send(read(&cable())).unwrap();
        for _ in 0..3 {
            app.update();
        }
        assert!(!pads(&mut app)[0].pressed(GamepadButton::South));
        app.world_mut().get_mut::<Window>(window).unwrap().focused = true;
        app.update();
        assert!(pads(&mut app)[0].pressed(GamepadButton::South));
    }
}
