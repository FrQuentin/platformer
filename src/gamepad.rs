//! Manettes (PS5, Xbox...). Les autres systemes lisent `Pad`, sans savoir
//! combien de manettes sont branchees ni lesquelles.

use std::time::Duration;

use bevy::{
    input::{
        InputSystems,
        gamepad::{GamepadConnectionEvent, GamepadRumbleIntensity, GamepadRumbleRequest},
        mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    },
    prelude::*,
    ui_widgets::ScrollArea,
};

use crate::{
    camera::{SHAKE_TIME, Shake},
    keycap::{Cap, Device, device_icon, key_cap},
    lang::tr,
    menu::AppState,
    player::Player,
    second::Second,
    settings::Settings,
    ui::{BAR_PADDING, MEDIUM, UiArt, label, pad_bar},
};

/// Identifiant USB de Sony.
pub const SONY: u16 = 0x054c;
/// En dessous, le stick est considere comme au repos.
const DEAD_ZONE: f32 = 0.2;
/// La souris ne reprend la main qu'au-dela de ce petit mouvement : la table bouge.
const NUDGE: f32 = 3.0;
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
    connected: bool,
    /// Le joueur s'en est servi en dernier, plutot que du clavier ou de la
    /// souris : les rappels montrent ses boutons.
    used: bool,
    /// Un stick ou la croix est pousse.
    tilted: bool,
    /// Pour dessiner une croix plutot que "A".
    pub playstation: bool,
    /// Le bouton qui vient d'etre appuye, quel qu'il soit.
    pub pressed: Option<GamepadButton>,
    /// De -1 (gauche) a 1 (droite) : un stick peu incline fait marcher.
    pub direction: f32,
    pub jump_held: bool,
    pub jump_pressed: bool,
    pub dash_pressed: bool,
    pub pound_held: bool,
    pub pound_pressed: bool,
    /// Le stick ou la croix vient d'etre pousse vers le bas.
    pub down: bool,
    was_low: bool,
    /// Grimper a une corde : de -1 (descendre) a 1 (monter).
    pub climb: f32,
    pub throw_pressed: bool,
    pub enter_pressed: bool,
    pub eat_pressed: bool,
    /// Un pas dans un menu : x vers la droite, y vers le bas.
    pub step: IVec2,
    pub confirm: bool,
    /// Onglet precedent (-1) ou suivant (1), avec L1 et R1.
    pub turn: i32,
    pub back: bool,
    pub pause: bool,
    scroll: f32,
    /// Direction maintenue dans un menu, et temps avant de la repeter.
    pub held: IVec2,
    repeat: f32,
}

/// Un texte d'aide qui change quand le joueur prend la manette.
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
                    show_with_pad,
                    update_icons,
                    scroll_lists,
                    // Posee sur la table, elle ne vibre pas.
                    rumble
                        .run_if(in_state(AppState::Playing))
                        .run_if(|pad: Res<Pad>| pad.used),
                    try_vibration.run_if(in_state(AppState::Settings)),
                    pause_when_unplugged.run_if(in_state(AppState::Playing)),
                ),
            );
    }
}

/// Fait vibrer les manettes : un choc quand l'ecran tremble, plus fort quand
/// le heros est touche.
fn rumble(
    settings: Res<Settings>,
    shake: Res<Shake>,
    player: Single<&Player, Without<Second>>,
    pads: Query<Entity, With<Gamepad>>,
    mut before: Local<(f32, f32, bool)>,
    mut requests: MessageWriter<GamepadRumbleRequest>,
) {
    let (shaken, invincible, dead) = *before;
    let dying = player.death.is_some();
    *before = (shake.0, player.invincible, dying);
    // Il devient invincible en perdant sa bulle, mais aussi en repartant.
    let hurt = (dying && !dead) || (player.invincible > invincible && !dead);
    let (strength, seconds) = if hurt {
        (1.0, 0.3)
    } else if shake.0 > shaken + 0.01 {
        (0.6 * shake.0 / SHAKE_TIME, 0.15)
    } else {
        return;
    };
    let strength = strength.min(1.0) * f32::from(settings.vibration) / 100.0;
    requests.write_batch(buzz(&pads, strength, seconds));
}

/// Une vibration de toutes les manettes ; aucune si `strength` est nul.
fn buzz(
    pads: &Query<Entity, With<Gamepad>>,
    strength: f32,
    seconds: f32,
) -> impl Iterator<Item = GamepadRumbleRequest> {
    pads.iter()
        .filter(move |_| strength > 0.0)
        .map(move |gamepad| GamepadRumbleRequest::Add {
            gamepad,
            duration: Duration::from_secs_f32(seconds),
            intensity: GamepadRumbleIntensity {
                strong_motor: strength,
                weak_motor: 0.6 * strength,
            },
        })
}

/// Dans les reglages, fait sentir la force choisie des qu'elle ne bouge plus.
fn try_vibration(
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    pads: Query<Entity, With<Gamepad>>,
    mut last: Local<Option<u8>>,
    mut wait: Local<Option<f32>>,
    mut requests: MessageWriter<GamepadRumbleRequest>,
) {
    let before = last.replace(settings.vibration);
    if before.is_some_and(|before| before != settings.vibration) {
        *wait = Some(0.2);
    }
    let Some(left) = &mut *wait else { return };
    *left -= time.delta_secs();
    if *left <= 0.0 {
        *wait = None;
        let strength = f32::from(settings.vibration) / 100.0;
        requests.write_batch(buzz(&pads, strength, 0.3));
    }
}

pub fn read_pads(
    time: Res<Time>,
    settings: Res<Settings>,
    pads: Query<&Gamepad>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    wheel: Res<AccumulatedMouseScroll>,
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

    let tilt = strongest(|pad| pad.right_stick().length());
    let tilted = x.abs().max(y.abs()).max(tilt) > MENU_TILT;
    let pushed = pads
        .iter()
        .any(|pad| pad.get_just_pressed().next().is_some());
    let typed = keys.get_just_pressed().next().is_some()
        || mouse.get_just_pressed().next().is_some()
        || wheel.delta != Vec2::ZERO;
    pad.choose_device(
        !pads.is_empty(),
        tilted,
        pushed,
        typed,
        motion.delta.length() > NUDGE,
    );
    pad.playstation = pads.iter().any(|pad| pad.vendor_id() == Some(SONY));
    pad.pressed = pads
        .iter()
        .flat_map(|pad| pad.get_just_pressed().copied())
        // Sous Windows, L2 et R2 envoient aussi un bouton sans nom.
        .find(|button| icon_index(*button).is_some());

    // En jeu : boutons choisis dans les reglages.
    let stick = strongest(|pad| pad.left_stick().x);
    let sides = f32::from(held(buttons.right)) - f32::from(held(buttons.left));
    pad.direction = (run_speed(stick) + sides).clamp(-1.0, 1.0);
    pad.jump_held = held(buttons.jump);
    pad.jump_pressed = pressed(buttons.jump);
    pad.dash_pressed = pressed(buttons.dash);
    pad.pound_held = held(buttons.pound);
    pad.pound_pressed = pressed(buttons.pound);
    let low = y < -0.7;
    pad.down = low && !pad.was_low;
    pad.was_low = low;
    pad.climb = climb_speed(x, y);
    pad.throw_pressed = pressed(buttons.throw);
    pad.enter_pressed = pressed(buttons.enter);
    pad.eat_pressed = pressed(buttons.eat);
    pad.pause = pressed(buttons.pause);

    // Dans les menus : toujours les memes, pour ne jamais rester bloque.
    // Croix sur PS5, A sur Xbox.
    pad.confirm = pressed(GamepadButton::South);
    pad.turn = i32::from(pressed(GamepadButton::RightTrigger))
        - i32::from(pressed(GamepadButton::LeftTrigger));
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

/// Le stick doit etre pousse surtout vers le haut ou le bas : se balancer ne fait
/// pas grimper.
fn climb_speed(x: f32, y: f32) -> f32 {
    if y.abs() > x.abs() { run_speed(y) } else { 0.0 }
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

/// Nombre d'icones par marque dans `pad_buttons.png` : une ligne PlayStation,
/// puis une ligne Xbox (voir generate_pad.py).
pub const PAD_ICONS: usize = 18;
/// La derniere : le stick gauche.
pub const STICK: usize = PAD_ICONS - 1;
const ICON_SIZE: f32 = 32.0;

/// La colonne du bouton, ou rien s'il n'a pas d'icone.
pub fn icon_index(button: GamepadButton) -> Option<usize> {
    use GamepadButton::*;
    [
        South,
        East,
        West,
        North,
        LeftTrigger,
        RightTrigger,
        LeftTrigger2,
        RightTrigger2,
        LeftThumb,
        RightThumb,
        Select,
        Start,
        Mode,
        DPadUp,
        DPadDown,
        DPadLeft,
        DPadRight,
    ]
    .iter()
    .position(|known| *known == button)
}

/// L'icone d'un bouton. Vide (`None`), elle ne prend pas de place.
#[derive(Component)]
pub struct PadIcon(pub Option<usize>);

pub fn pad_icon(art: &UiArt, icon: Option<usize>) -> impl Bundle + use<> {
    (
        PadIcon(icon),
        ImageNode::from_atlas_image(art.pad_buttons.clone(), art.pad_layout.clone().into()),
        Node {
            width: Val::Px(ICON_SIZE),
            height: Val::Px(ICON_SIZE),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
    )
}

/// Visible seulement quand on joue a la manette (vrai), ou au clavier (faux).
#[derive(Component)]
pub struct ShownWithPad(pub bool);

/// Un dessin dans un rappel de touches.
#[derive(Clone)]
pub enum Icon {
    Pad(Option<usize>),
    Key(Cap),
    Device(Device),
}

impl Icon {
    pub fn pad(button: GamepadButton) -> Self {
        Self::Pad(icon_index(button))
    }

    pub fn key(code: KeyCode) -> Self {
        Self::Key(Cap::key(code))
    }

    pub fn spawn(self, parent: &mut ChildSpawnerCommands, art: &UiArt) {
        match self {
            Self::Pad(icon) => parent.spawn(pad_icon(art, icon)),
            Self::Key(cap) => parent.spawn(key_cap(art, Some(cap))),
            Self::Device(device) => parent.spawn(device_icon(art, device)),
        };
    }
}

/// Des touches, et ce qu'elles font.
pub type Entry<'a> = (Vec<Icon>, &'a str);

/// Le rappel des touches d'un menu, en bas de `parent`. `back` : Echap, Rond ou
/// B y sert.
pub fn spawn_menu_bar(parent: &mut ChildSpawnerCommands, art: &UiArt, back: bool) {
    let names = [
        tr("Choisir", "Select"),
        tr("Valider", "Confirm"),
        tr("Retour", "Back"),
    ];
    let pad = [
        Icon::Pad(Some(STICK)),
        Icon::pad(GamepadButton::South),
        Icon::pad(GamepadButton::East),
    ];
    let keys = [
        Icon::Device(Device::Arrows),
        Icon::key(KeyCode::Enter),
        Icon::key(KeyCode::Escape),
    ];
    let count = if back { 3 } else { 2 };
    let entries = |icons: [Icon; 3]| -> Vec<Entry> {
        let entries = icons.into_iter().map(|icon| vec![icon]).zip(names);
        entries.take(count).collect()
    };
    spawn_bars(parent, art, entries(pad), entries(keys));
}

/// Pareil, pour ecrire un nom avec le clavier a l'ecran.
pub fn spawn_name_bar(parent: &mut ChildSpawnerCommands, art: &UiArt) {
    let (confirm, back) = (tr("Valider", "Confirm"), tr("Annuler", "Cancel"));
    let rub = tr("Effacer une lettre", "Erase a letter");
    let pad = vec![
        (vec![Icon::Pad(Some(STICK))], tr("Choisir", "Select")),
        (vec![Icon::pad(GamepadButton::South)], confirm),
        (vec![Icon::pad(GamepadButton::West)], rub),
        (vec![Icon::pad(GamepadButton::East)], back),
    ];
    let keys = vec![
        (vec![Icon::key(KeyCode::Enter)], confirm),
        (vec![Icon::key(KeyCode::Escape)], back),
    ];
    spawn_bars(parent, art, pad, keys);
}

/// Pareil, dans un ecran a onglets.
pub fn spawn_tab_bar(parent: &mut ChildSpawnerCommands, art: &UiArt) {
    let tab = tr("Autre onglet", "Other tab");
    let (choose, back) = (tr("Choisir", "Select"), tr("Retour", "Back"));
    let turns = [GamepadButton::LeftTrigger, GamepadButton::RightTrigger];
    let pad = vec![
        (turns.map(Icon::pad).into(), tab),
        (vec![Icon::Pad(Some(STICK))], choose),
        (vec![Icon::pad(GamepadButton::East)], back),
    ];
    let keys = vec![
        (vec![Icon::key(KeyCode::Tab)], tab),
        (vec![Icon::Device(Device::Arrows)], choose),
        (vec![Icon::key(KeyCode::Escape)], back),
    ];
    spawn_bars(parent, art, pad, keys);
}

/// Pareil, dans un ecran a plusieurs pages.
pub fn spawn_page_bar(parent: &mut ChildSpawnerCommands, art: &UiArt) {
    let page = tr("Autre page", "Other page");
    let (choose, confirm) = (tr("Choisir", "Select"), tr("Valider", "Confirm"));
    let back = tr("Retour", "Back");
    let turns = [GamepadButton::LeftTrigger, GamepadButton::RightTrigger];
    let pad = vec![
        (turns.map(Icon::pad).into(), page),
        (vec![Icon::Pad(Some(STICK))], choose),
        (vec![Icon::pad(GamepadButton::South)], confirm),
        (vec![Icon::pad(GamepadButton::East)], back),
    ];
    let keys = vec![
        (vec![Icon::key(KeyCode::Tab)], page),
        (vec![Icon::Device(Device::Arrows)], choose),
        (vec![Icon::key(KeyCode::Enter)], confirm),
        (vec![Icon::key(KeyCode::Escape)], back),
    ];
    spawn_bars(parent, art, pad, keys);
}

/// En bas de `parent`, l'un ou l'autre rappel : a la manette, ou au clavier.
pub fn spawn_bars(
    parent: &mut ChildSpawnerCommands,
    art: &UiArt,
    pad: Vec<Entry>,
    keys: Vec<Entry>,
) {
    spawn_bar(parent, art, true, pad);
    spawn_bar(parent, art, false, keys);
}

fn spawn_bar(parent: &mut ChildSpawnerCommands, art: &UiArt, with_pad: bool, entries: Vec<Entry>) {
    parent
        .spawn((
            ShownWithPad(with_pad),
            Node {
                // Montre par `show_with_pad`.
                display: Display::None,
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(10.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            let mut bar = line.spawn((
                Node {
                    column_gap: Val::Px(24.0),
                    padding: BAR_PADDING,
                    ..default()
                },
                pad_bar(art),
                Pickable::IGNORE,
            ));
            bar.with_children(|bar| {
                for (icons, text) in entries {
                    spawn_entry(bar, art, icons, label(text, MEDIUM, Color::WHITE));
                }
            });
        });
}

/// Des touches, puis leur texte.
pub fn spawn_entry(
    bar: &mut ChildSpawnerCommands,
    art: &UiArt,
    icons: Vec<Icon>,
    text: impl Bundle,
) {
    bar.spawn((
        Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|entry| {
        entry
            .spawn((
                Node {
                    column_gap: Val::Px(3.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|group| {
                for icon in icons {
                    icon.spawn(group, art);
                }
            });
        entry.spawn((text, Pickable::IGNORE));
    });
}

impl Pad {
    /// Oublie ce qui vient d'etre appuye dans un menu (voir fade.rs).
    pub fn release(&mut self) {
        (self.pressed, self.step, self.turn) = (None, IVec2::ZERO, 0);
        (self.confirm, self.back, self.pause) = (false, false, false);
    }

    /// Oublie tout ce qui vient d'etre demande : un autre menu s'en est servi.
    pub fn silence(&mut self) {
        *self = Self {
            connected: self.connected,
            used: self.used,
            tilted: self.tilted,
            playstation: self.playstation,
            held: self.held,
            repeat: self.repeat,
            ..default()
        };
    }

    /// Le dernier appareil touche. `pushed`, `typed` : un bouton de la manette, une
    /// touche ou un clic, a l'instant ; `moved` : la souris a bouge.
    fn choose_device(
        &mut self,
        connected: bool,
        tilted: bool,
        pushed: bool,
        typed: bool,
        moved: bool,
    ) {
        // Un stick deja pousse ne dit rien de nouveau.
        let taken = pushed || (tilted && !self.tilted) || (connected && !self.connected);
        if taken {
            self.used = true;
        } else if typed || (moved && !tilted) {
            self.used = false;
        }
        self.used &= connected;
        (self.connected, self.tilted) = (connected, tilted);
    }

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

fn show_with_pad(pad: Res<Pad>, mut nodes: Query<(&ShownWithPad, &mut Node)>) {
    for (shown, mut node) in &mut nodes {
        set_display(&mut node, shown.0 == pad.used);
    }
}

/// Les icones suivent la marque de la manette, et les boutons choisis.
fn update_icons(pad: Res<Pad>, mut icons: Query<(&PadIcon, &mut ImageNode, &mut Node)>) {
    let row = if pad.playstation { 0 } else { PAD_ICONS };
    for (icon, mut image, mut node) in &mut icons {
        set_display(&mut node, icon.0.is_some());
        let Some(column) = icon.0 else { continue };
        if image.texture_atlas.as_ref().map(|atlas| atlas.index) != Some(row + column)
            && let Some(atlas) = &mut image.texture_atlas
        {
            atlas.index = row + column;
        }
    }
}

fn set_display(node: &mut Mut<Node>, visible: bool) {
    let wanted = if visible {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != wanted {
        node.display = wanted;
    }
}

fn update_hints(pad: Res<Pad>, mut hints: Query<(&Hint, &mut Text)>) {
    for (hint, mut text) in &mut hints {
        let wanted = if pad.used { hint.pad } else { hint.keyboard };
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
    fn only_a_vertical_stick_climbs() {
        assert_eq!(climb_speed(0.0, 1.0), 1.0);
        assert_eq!(climb_speed(0.3, -1.0), -1.0);
        assert_eq!(climb_speed(0.9, 0.5), 0.0);
        assert_eq!(climb_speed(0.0, 0.15), 0.0);
    }

    /// Les rappels suivent l'appareil que le joueur vient de toucher.
    #[test]
    fn the_last_device_wins() {
        let mut pad = Pad::default();
        let mut then = |connected, tilted, pushed, typed, moved| {
            pad.choose_device(connected, tilted, pushed, typed, moved);
            pad.used
        };
        assert!(!then(false, false, false, true, true));
        // On la branche, puis on tape au clavier : elle reste branchee.
        assert!(then(true, false, false, false, false));
        assert!(!then(true, false, false, true, false));
        assert!(!then(true, false, false, false, false));
        // Un bouton, ou le stick.
        assert!(then(true, false, true, false, false));
        assert!(!then(true, false, false, false, true));
        assert!(then(true, true, false, false, false));
        // La table tremble pendant qu'on pousse le stick.
        assert!(then(true, true, false, false, true));
        assert!(!then(true, true, false, true, false));
        assert!(!then(true, true, false, false, false));
        // Debranchee.
        assert!(then(true, false, true, false, false));
        assert!(!then(false, false, false, false, false));
    }

    /// Une nouvelle icone : relancer generate_pad.py.
    #[test]
    fn icons_fill_the_image() {
        assert_eq!(icon_index(GamepadButton::DPadRight), Some(STICK - 1));
        assert_eq!(icon_index(GamepadButton::Other(6)), None);
        let png = include_bytes!("../assets/ui/pad_buttons.png");
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        assert_eq!([side(16), side(20)], [32 * PAD_ICONS as u32, 64]);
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
