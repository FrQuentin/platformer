//! Les vibrations sur Mac, et la lumiere de la manette (voir lightbar.rs). La bibliotheque de manettes de Bevy (gilrs) ne les
//! gere que sous Windows et Linux : ici, on passe les memes demandes a macOS.

use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

use bevy::{ecs::system::NonSendMarker, input::gamepad::GamepadRumbleRequest, prelude::*};
use objc2::{AnyThread, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_core_haptics::{
    CHHapticEngine, CHHapticEvent, CHHapticEventParameter, CHHapticEventParameterIDHapticIntensity,
    CHHapticEventParameterIDHapticSharpness, CHHapticEventTypeHapticContinuous, CHHapticPattern,
    CHHapticPatternPlayer,
};
use objc2_foundation::{NSArray, NSError};
use objc2_game_controller::{GCColor, GCController, GCHapticsLocalityDefault};

use crate::lightbar::{Light, light};

/// Temps entre deux recherches de manettes branchees ou debranchees.
const SEARCH: f32 = 1.0;
/// 0 : sourd, 1 : sec.
const SHARPNESS: f32 = 0.4;

type Player = Retained<ProtocolObject<dyn CHHapticPatternPlayer>>;

/// Une manette. Sans moteur : elle ne sait pas vibrer.
struct Motor {
    controller: Retained<GCController>,
    engine: Option<Retained<CHHapticEngine>>,
    /// Les vibrations en cours, gardees jusqu'a leur fin.
    playing: Vec<(Player, Instant)>,
    /// La derniere couleur demandee.
    lit: Option<Light>,
}

thread_local! {
    // Les objets d'Apple restent sur le fil principal.
    static MOTORS: RefCell<Vec<Motor>> = const { RefCell::new(Vec::new()) };
}

pub struct HapticsPlugin;

impl Plugin for HapticsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, (find_motors, play, shine).chain());
    }
}

/// Prepare le moteur des la connexion : le premier coup ne fait pas d'accroc.
fn find_motors(time: Res<Time<Real>>, mut wait: Local<f32>, _main_thread: NonSendMarker) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = SEARCH;
    // SAFETY : sur le fil principal.
    let found = unsafe { GCController::controllers() }.to_vec();
    MOTORS.with_borrow_mut(|motors| {
        motors.retain(|motor| found.contains(&motor.controller));
        for controller in found {
            if motors.iter().any(|motor| motor.controller == controller) {
                continue;
            }
            let engine = engine(&controller);
            if let Some(Err(error)) = engine.as_deref().map(start) {
                warn!("Le moteur de la manette ne demarre pas : {error}");
            }
            motors.push(Motor {
                controller,
                engine,
                playing: Vec::new(),
                lit: None,
            });
        }
    });
}

fn engine(controller: &GCController) -> Option<Retained<CHHapticEngine>> {
    // SAFETY : cette methode existe depuis macOS 11, et rend un CHHapticEngine
    // ou nil ; objc2-game-controller ne la declare pas sur Mac.
    unsafe {
        let haptics = controller.haptics()?;
        msg_send![&haptics, createEngineWithLocality: GCHapticsLocalityDefault]
    }
}

/// Sans effet s'il tourne deja ; macOS peut l'avoir arrete entre-temps.
fn start(engine: &CHHapticEngine) -> Result<(), Retained<NSError>> {
    // SAFETY : aucun argument.
    unsafe { engine.startAndReturnError() }
}

/// On ne sait pas quelle manette d'Apple est laquelle de Bevy : toutes vibrent,
/// une seule fois par image.
fn play(mut requests: MessageReader<GamepadRumbleRequest>, _main_thread: NonSendMarker) {
    let mut wanted: Option<(f32, Duration)> = None;
    for request in requests.read() {
        if let GamepadRumbleRequest::Add {
            duration,
            intensity,
            ..
        } = request
        {
            let (strength, longest) = wanted.unwrap_or_default();
            let asked = intensity.strong_motor.max(intensity.weak_motor);
            wanted = Some((strength.max(asked), longest.max(*duration)));
        }
    }
    let Some((strength, duration)) = wanted else {
        return;
    };
    MOTORS.with_borrow_mut(|motors| {
        let now = Instant::now();
        for motor in motors {
            motor.playing.retain(|(_, end)| *end > now);
            let Some(engine) = &motor.engine else {
                continue;
            };
            match buzz(engine, strength, duration) {
                Ok(player) => motor.playing.push((player, now + 2 * duration)),
                Err(error) => warn!("La manette n'a pas vibre : {error}"),
            }
        }
    });
}

/// Change la couleur des manettes qui ont une lumiere.
fn shine(_main_thread: NonSendMarker) {
    let wanted = light();
    MOTORS.with_borrow_mut(|motors| {
        for motor in motors {
            if motor.lit.replace(wanted) == Some(wanted) {
                continue;
            }
            let [red, green, blue] = wanted.map(|part| f32::from(part) / 255.0);
            // SAFETY : sur le fil principal, avec des couleurs de 0 a 1.
            unsafe {
                if let Some(lamp) = motor.controller.light() {
                    let color = GCColor::alloc();
                    let color = GCColor::initWithRed_green_blue(color, red, green, blue);
                    lamp.setColor(&color);
                }
            }
        }
    });
}

fn buzz(
    engine: &CHHapticEngine,
    strength: f32,
    duration: Duration,
) -> Result<Player, Retained<NSError>> {
    start(engine)?;
    // SAFETY : les parametres sont dans les bornes demandees par Core Haptics.
    unsafe {
        let parameter = |id, value| {
            let new = CHHapticEventParameter::alloc();
            CHHapticEventParameter::initWithParameterID_value(new, id, value)
        };
        let parameters = NSArray::from_retained_slice(&[
            parameter(
                CHHapticEventParameterIDHapticIntensity,
                strength.clamp(0.0, 1.0),
            ),
            parameter(CHHapticEventParameterIDHapticSharpness, SHARPNESS),
        ]);
        let event = CHHapticEvent::initWithEventType_parameters_relativeTime_duration(
            CHHapticEvent::alloc(),
            CHHapticEventTypeHapticContinuous,
            &parameters,
            0.0,
            duration.as_secs_f64(),
        );
        let pattern = CHHapticPattern::initWithEvents_parameters_error(
            CHHapticPattern::alloc(),
            &NSArray::from_retained_slice(&[event]),
            &NSArray::new(),
        )?;
        let player = engine.createPlayerWithPattern_error(&pattern)?;
        // 0 : tout de suite.
        player.startAtTime_error(0.0)?;
        Ok(player)
    }
}
