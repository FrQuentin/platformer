//! Reglages : affichage, son, clavier, manette, sauvegarde et ecran.

use std::{env, fs, path::PathBuf};

use bevy::{
    input::{
        InputSystems,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
    ui_widgets::{
        Slider, SliderDragState, SliderPrecision, SliderRange, SliderThumb, SliderValue,
        TrackClick, ValueChange,
    },
    window::{MonitorSelection, PresentMode, WindowMode},
};
use serde::{Deserialize, Serialize};

use crate::{
    difficulty::Difficulty,
    display::next_resolution,
    editor::{self, icon_image},
    gamepad::{Hint, Pad, PadIcon, icon_index, pad_icon},
    lang::{Language, tr},
    menu::{Action, AppState, Hovered, Selection, add_image, spawn_screen},
    sound::Sfx,
    ui::{MEDIUM, MenuButton, UiArt, button, framed, label},
};

#[derive(Clone, Copy, PartialEq)]
pub enum GameKey {
    Left,
    Right,
    Jump,
    Dash,
    Pound,
    /// Lancer un feu de renard.
    Throw,
    /// Prendre une porte.
    Enter,
}

impl GameKey {
    const ALL: [Self; 7] = [
        Self::Left,
        Self::Right,
        Self::Jump,
        Self::Dash,
        Self::Pound,
        Self::Throw,
        Self::Enter,
    ];
}

impl Binding {
    /// La touche des portes, si le clavier est en AZERTY : l'aide dirait
    /// d'appuyer sur W, qui y est ailleurs.
    fn is_misnamed(&self) -> bool {
        self.code == KeyCode::KeyW && self.name == "W"
    }

    /// Les touches sans caractere ont un nom dans chaque langue.
    fn label(&self) -> String {
        match self.code {
            KeyCode::Space => tr("Espace", "Space"),
            KeyCode::ShiftLeft => tr("Maj gauche", "Left Shift"),
            KeyCode::ShiftRight => tr("Maj droite", "Right Shift"),
            KeyCode::ControlLeft => tr("Ctrl gauche", "Left Ctrl"),
            KeyCode::ControlRight => tr("Ctrl droite", "Right Ctrl"),
            KeyCode::Enter => tr("Entrée", "Enter"),
            KeyCode::Tab => tr("Tab", "Tab"),
            KeyCode::Backspace => tr("Effacer", "Backspace"),
            KeyCode::ArrowLeft => tr("Flèche gauche", "Left arrow"),
            KeyCode::ArrowRight => tr("Flèche droite", "Right arrow"),
            KeyCode::ArrowUp => tr("Flèche haut", "Up arrow"),
            KeyCode::ArrowDown => tr("Flèche bas", "Down arrow"),
            _ => &self.name,
        }
        .into()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum PadKey {
    Left,
    Right,
    Jump,
    Dash,
    Pound,
    Throw,
    Enter,
    Pause,
}

impl PadKey {
    const ALL: [Self; 8] = [
        Self::Left,
        Self::Right,
        Self::Jump,
        Self::Dash,
        Self::Pound,
        Self::Throw,
        Self::Enter,
        Self::Pause,
    ];
}

/// Un reglage qu'on change avec gauche / droite.
#[derive(Clone, Copy, PartialEq)]
pub enum Field {
    Difficulty,
    Language,
    Fullscreen,
    Resolution,
    Vsync,
    Fps,
    /// Le volume de tout le jeu.
    General,
    Music,
    Sfx,
}

/// Les pages de l'ecran des reglages.
#[derive(Resource, Clone, Copy, PartialEq, Default)]
pub enum Page {
    #[default]
    Home,
    Display,
    Sound,
    Keyboard,
    Gamepad,
}

/// Une touche : sa position physique, et le nom ecrit dessus sur ton clavier.
#[derive(Clone, Serialize, Deserialize)]
pub struct Binding {
    pub code: KeyCode,
    pub name: String,
}

/// Les boutons de la manette. Le stick gauche deplace toujours le heros.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PadBindings {
    pub left: GamepadButton,
    pub right: GamepadButton,
    pub jump: GamepadButton,
    pub dash: GamepadButton,
    pub pound: GamepadButton,
    pub throw: GamepadButton,
    pub enter: GamepadButton,
    pub pause: GamepadButton,
}

impl Default for PadBindings {
    fn default() -> Self {
        Self {
            left: GamepadButton::DPadLeft,
            right: GamepadButton::DPadRight,
            jump: GamepadButton::South,
            // Carre ou X, juste a cote du saut.
            dash: GamepadButton::West,
            // Rond ou B.
            pound: GamepadButton::East,
            // R1 ou RB : on peut lancer en courant et en sautant.
            throw: GamepadButton::RightTrigger,
            // Triangle ou Y.
            enter: GamepadButton::North,
            pause: GamepadButton::Start,
        }
    }
}

impl PadBindings {
    fn get_mut(&mut self, key: PadKey) -> &mut GamepadButton {
        match key {
            PadKey::Left => &mut self.left,
            PadKey::Right => &mut self.right,
            PadKey::Jump => &mut self.jump,
            PadKey::Dash => &mut self.dash,
            PadKey::Pound => &mut self.pound,
            PadKey::Throw => &mut self.throw,
            PadKey::Enter => &mut self.enter,
            PadKey::Pause => &mut self.pause,
        }
    }

    fn get(&self, key: PadKey) -> GamepadButton {
        *self.clone().get_mut(key)
    }

    /// Comme au clavier : un bouton deja pris est echange.
    fn rebind(&mut self, key: PadKey, new: GamepadButton) {
        let old = self.get(key);
        for other in PadKey::ALL {
            if other != key && self.get(other) == new {
                *self.get_mut(other) = old;
            }
        }
        *self.get_mut(key) = new;
    }
}

#[derive(Resource, Serialize, Deserialize)]
// Une valeur absente du fichier prend sa valeur par defaut.
#[serde(default)]
pub struct Settings {
    pub difficulty: Difficulty,
    pub language: Language,
    pub fullscreen: bool,
    /// Taille de la fenetre (sans effet en plein ecran).
    pub resolution: [u32; 2],
    pub vsync: bool,
    pub show_fps: bool,
    /// Invincible, et tous les niveaux ouverts, mais rien n'est enregistre.
    /// Voir `toggle_developer` ; coupe a chaque lancement.
    #[serde(skip)]
    pub developer: bool,
    /// Volumes, de 0 a 100 %.
    #[serde(rename = "general_volume")]
    pub general: u8,
    #[serde(rename = "music_volume")]
    pub music: u8,
    #[serde(rename = "sfx_volume")]
    pub sfx: u8,
    /// Les volumes d'avant les sliders allaient de 0 a 10.
    #[serde(rename = "music", skip_serializing)]
    old_music: Option<u8>,
    #[serde(rename = "sfx", skip_serializing)]
    old_sfx: Option<u8>,
    left: Binding,
    right: Binding,
    jump: Binding,
    dash: Binding,
    pound: Binding,
    throw: Binding,
    enter: Binding,
    pub pad: PadBindings,
}

impl Default for Settings {
    fn default() -> Self {
        let binding = |code, name: &str| Binding {
            code,
            name: name.to_string(),
        };
        Self {
            difficulty: Difficulty::default(),
            language: Language::default(),
            fullscreen: true,
            resolution: [1280, 720],
            vsync: true,
            show_fps: false,
            developer: false,
            general: 100,
            music: 40,
            sfx: 70,
            old_music: None,
            old_sfx: None,
            // La meme touche est marquee Q en AZERTY.
            left: binding(KeyCode::KeyA, "A"),
            right: binding(KeyCode::KeyD, "D"),
            jump: binding(KeyCode::Space, "Espace"),
            dash: binding(KeyCode::KeyE, "E"),
            pound: binding(KeyCode::KeyS, "S"),
            throw: binding(KeyCode::KeyF, "F"),
            // Vers le haut : Z en AZERTY.
            enter: binding(KeyCode::KeyW, "W"),
            pad: PadBindings::default(),
        }
    }
}

impl Settings {
    fn binding(&self, key: GameKey) -> &Binding {
        match key {
            GameKey::Left => &self.left,
            GameKey::Right => &self.right,
            GameKey::Jump => &self.jump,
            GameKey::Dash => &self.dash,
            GameKey::Pound => &self.pound,
            GameKey::Throw => &self.throw,
            GameKey::Enter => &self.enter,
        }
    }

    fn binding_mut(&mut self, key: GameKey) -> &mut Binding {
        match key {
            GameKey::Left => &mut self.left,
            GameKey::Right => &mut self.right,
            GameKey::Jump => &mut self.jump,
            GameKey::Dash => &mut self.dash,
            GameKey::Pound => &mut self.pound,
            GameKey::Throw => &mut self.throw,
            GameKey::Enter => &mut self.enter,
        }
    }

    /// Le nom de la touche choisie, dans la langue du jeu.
    pub fn key_name(&self, key: GameKey) -> String {
        self.binding(key).label()
    }

    /// Les touches d'une action : celle choisie, plus la fleche habituelle
    /// tant qu'elle n'a pas ete attribuee a une action.
    pub fn keys(&self, key: GameKey) -> [KeyCode; 2] {
        let chosen = self.binding(key).code;
        let arrow = match key {
            GameKey::Left => KeyCode::ArrowLeft,
            GameKey::Right => KeyCode::ArrowRight,
            GameKey::Jump => KeyCode::ArrowUp,
            // Pas de fleche pour eux : celle du haut fait sauter.
            GameKey::Dash | GameKey::Throw | GameKey::Enter => return [chosen; 2],
            GameKey::Pound => KeyCode::ArrowDown,
        };
        let taken = GameKey::ALL
            .iter()
            .any(|&other| self.binding(other).code == arrow);
        [chosen, if taken { chosen } else { arrow }]
    }

    /// Attribue une touche. Si elle servait deja, les deux actions echangent.
    fn rebind(&mut self, key: GameKey, new: Binding) {
        let old = self.binding(key).clone();
        for other in GameKey::ALL {
            if other != key && self.binding(other).code == new.code {
                *self.binding_mut(other) = old.clone();
            }
        }
        *self.binding_mut(key) = new;
    }

    /// Un fichier d'avant le dash, l'attaque vers le bas, le feu ou les portes a pu donner
    /// leur touche a une autre action : ils en prennent alors une libre.
    fn free_new_keys(&mut self) {
        use GamepadButton::*;
        let old = [GameKey::Left, GameKey::Right, GameKey::Jump];
        for (key, others) in [
            (GameKey::Dash, &old[..]),
            (GameKey::Pound, &[&old[..], &[GameKey::Dash]].concat()),
            (
                GameKey::Throw,
                &[&old[..], &[GameKey::Dash, GameKey::Pound]].concat(),
            ),
            (GameKey::Enter, &GameKey::ALL[..6]),
        ] {
            let code = |key: &GameKey| self.binding(*key).code;
            if !others.iter().any(|other| code(other) == code(&key)) {
                continue;
            }
            let free = [
                (KeyCode::KeyE, "E"),
                (KeyCode::KeyF, "F"),
                (KeyCode::KeyV, "V"), // R recommence le niveau
                (KeyCode::KeyC, "C"),
                (KeyCode::KeyX, "X"),
            ]
            .into_iter()
            .find(|(free, _)| GameKey::ALL.iter().all(|key| code(key) != *free));
            if let Some((code, name)) = free {
                *self.binding_mut(key) = Binding {
                    code,
                    name: name.into(),
                };
            }
        }
        let old = [PadKey::Left, PadKey::Right, PadKey::Jump, PadKey::Pause];
        for (key, others) in [
            (PadKey::Dash, &old[..]),
            (PadKey::Pound, &[&old[..], &[PadKey::Dash]].concat()),
            (
                PadKey::Throw,
                &[&old[..], &[PadKey::Dash, PadKey::Pound]].concat(),
            ),
            (
                PadKey::Enter,
                &[&old[..], &[PadKey::Dash, PadKey::Pound, PadKey::Throw]].concat(),
            ),
        ] {
            let pad = &mut self.pad;
            if !others.iter().any(|other| pad.get(*other) == pad.get(key)) {
                continue;
            }
            let free = [West, East, RightTrigger, LeftTrigger, North, RightTrigger2]
                .into_iter()
                .find(|free| PadKey::ALL.iter().all(|key| pad.get(*key) != *free));
            if let Some(button) = free {
                *pad.get_mut(key) = button;
            }
        }
    }

    /// Le volume regle par un slider.
    fn volume_mut(&mut self, field: Field) -> Option<&mut u8> {
        match field {
            Field::General => Some(&mut self.general),
            Field::Music => Some(&mut self.music),
            Field::Sfx => Some(&mut self.sfx),
            _ => None,
        }
    }

    fn volume(&self, field: Field) -> u8 {
        match field {
            Field::General => self.general,
            Field::Music => self.music,
            _ => self.sfx,
        }
    }

    /// Verifie ce qu'on vient de lire : le fichier a pu etre modifie a la main,
    /// ou dater d'une version precedente.
    fn repair(&mut self) {
        if let Some(old) = self.old_music.take() {
            self.music = old.min(10) * 10;
        }
        if let Some(old) = self.old_sfx.take() {
            self.sfx = old.min(10) * 10;
        }
        for volume in [&mut self.general, &mut self.music, &mut self.sfx] {
            *volume = (*volume).min(100);
        }
        self.free_new_keys();
        if is_azerty(self.left.code, &self.left.name) && self.enter.is_misnamed() {
            self.enter.name = "Z".into();
        }
        self.resolution = self.resolution.map(|side| side.clamp(360, 7680));
    }

    /// `screen` : taille du plus grand ecran, pour la resolution.
    pub fn adjust(&mut self, field: Field, step: i8, screen: Vec2) {
        match field {
            Field::Difficulty => self.difficulty = self.difficulty.turned(step),
            Field::Language => {
                self.language = self.language.other();
                self.language.activate();
            }
            Field::Fullscreen => self.fullscreen = !self.fullscreen,
            Field::Resolution if self.fullscreen => {}
            Field::Resolution => self.resolution = next_resolution(self.resolution, step, screen),
            Field::Vsync => self.vsync = !self.vsync,
            Field::Fps => self.show_fps = !self.show_fps,
            Field::General | Field::Music | Field::Sfx => {
                if let Some(volume) = self.volume_mut(field) {
                    *volume = volume.saturating_add_signed(step).min(100);
                }
            }
        }
    }

    /// Tout par defaut, sauf la langue : on doit pouvoir relire l'ecran.
    pub fn reset(&mut self) {
        *self = Self {
            language: self.language,
            ..Self::default()
        };
    }

    pub fn window_mode(&self) -> WindowMode {
        if self.fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        }
    }

    pub fn present_mode(&self) -> PresentMode {
        if self.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        }
    }
}

/// Ou enregistrer un fichier du joueur.
/// Sur macOS : ~/Library/Application Support/Platformer/
/// Sur Windows : %APPDATA%\Kitsu\
pub fn data_path(file: &str) -> PathBuf {
    let (variable, folder) = if cfg!(windows) {
        ("APPDATA", "Kitsu")
    } else {
        ("HOME", "Library/Application Support/Platformer")
    };
    match env::var_os(variable) {
        Some(root) => PathBuf::from(root).join(folder).join(file),
        None => PathBuf::from(file),
    }
}

impl Settings {
    /// Relit les reglages enregistres, ou prend ceux par defaut.
    pub fn load() -> Self {
        let mut settings = match fs::read_to_string(data_path("settings.json")) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|error| {
                // Lus avant la creation de la fenetre : `warn!` ne marche pas encore.
                eprintln!("Reglages illisibles, valeurs par defaut : {error}");
                Self::default()
            }),
            // Premier lancement.
            Err(_) => Self {
                language: Language::of_system(),
                ..Self::default()
            },
        };
        settings.repair();
        settings.language.activate();
        settings
    }

    fn save(&self) -> std::io::Result<()> {
        let path = data_path("settings.json");
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(path, serde_json::to_string_pretty(self)?)
    }
}

/// Enregistre peu apres un changement : un slider qu'on glisse change a chaque
/// image. En quittant, on n'attend pas.
fn save_settings(
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    mut wait: Local<Option<f32>>,
    mut exit: MessageReader<AppExit>,
) {
    // `is_added` : ne pas reecrire le fichier qu'on vient de lire.
    if settings.is_changed() && !settings.is_added() {
        *wait = Some(0.3);
    }
    let Some(left) = &mut *wait else { return };
    *left -= time.delta_secs();
    if *left > 0.0 && exit.read().next().is_none() {
        return;
    }
    *wait = None;
    if let Err(error) = settings.save() {
        warn!("Impossible d'enregistrer les reglages : {error}");
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Target {
    Key(GameKey),
    Pad(PadKey),
}

/// L'action qui attend une nouvelle touche ou un nouveau bouton.
#[derive(Resource, Default)]
pub struct Rebinding {
    pub target: Option<Target>,
    /// Vrai pendant l'image ou la touche est choisie, pour que les menus
    /// ne reagissent pas a cette meme touche.
    pub just_finished: bool,
}

/// Le texte d'un bouton de l'ecran des reglages.
#[derive(Component, Clone, Copy)]
enum Caption {
    Field(Field),
    Rebind(Target),
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Rebinding>()
            .init_resource::<Page>()
            .add_systems(OnExit(AppState::Settings), cancel_rebinding)
            .add_systems(
                Update,
                (
                    show_page,
                    slide_held,
                    update_captions,
                    update_bound_icons,
                    update_sliders,
                )
                    .chain()
                    .run_if(in_state(AppState::Settings)),
            )
            .add_systems(PreUpdate, toggle_developer.after(InputSystems))
            .add_systems(Update, learn_names)
            // En dernier, pour voir aussi la fermeture de la fenetre.
            .add_systems(Last, save_settings);
    }
}

/// Le mode developpeur n'est dans aucun menu : Cmd + D sur Mac, Ctrl + Maj + D
/// ailleurs (Ctrl seul peut servir a sauter en courant vers la droite).
fn toggle_developer(
    mut events: MessageReader<KeyboardInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    rebinding: Res<Rebinding>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
    mut settings: ResMut<Settings>,
) {
    let asked = events
        .read()
        .any(|event| event.key_code == KeyCode::KeyD && event.state.is_pressed() && !event.repeat);
    let combination = if cfg!(target_os = "macos") {
        keys.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight])
    } else {
        keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])
            && keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
    };
    if !combination || rebinding.target.is_some() {
        return;
    }
    // Ce D ne doit ni deplacer le heros, ni changer un reglage.
    keys.reset(KeyCode::KeyD);
    if asked {
        settings.developer = !settings.developer;
        // Les niveaux s'ouvrent ou se referment tout de suite.
        if *state.get() == AppState::LevelSelect {
            next.set(AppState::LevelSelect);
        }
    }
}

/// Lit la prochaine touche appuyee quand on change une commande.
pub fn capture_key(
    mut events: MessageReader<KeyboardInput>,
    mut rebinding: ResMut<Rebinding>,
    mut settings: ResMut<Settings>,
    pad: Res<Pad>,
) {
    rebinding.just_finished = false;
    let Some(target) = rebinding.target else {
        // On oublie les touches appuyees avant la demande.
        events.clear();
        return;
    };
    let key = events.read().find(|e| e.state.is_pressed() && !e.repeat);
    let escape = key.is_some_and(|event| event.key_code == KeyCode::Escape);
    match target {
        // Echap annule ; Rond ou B aussi, sauf si on attend un bouton.
        _ if escape => {}
        Target::Key(_) if pad.back => {}
        Target::Key(target) => {
            let Some(event) = key else { return };
            let binding = Binding {
                code: event.key_code,
                name: key_name(event),
            };
            settings.rebind(target, binding);
        }
        Target::Pad(target) => {
            let Some(button) = pad.pressed else { return };
            settings.pad.rebind(target, button);
        }
    }
    rebinding.target = None;
    rebinding.just_finished = true;
}

/// Au depart, les noms sont ceux d'un clavier QWERTY. La premiere fois qu'une
/// touche sert, on apprend ce qui est ecrit dessus : Q au lieu de A en AZERTY.
fn learn_names(
    mut events: MessageReader<KeyboardInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mut settings: ResMut<Settings>,
) {
    use KeyCode::*;
    // Avec elles, une touche ecrit autre chose que son nom.
    let modified = keys.any_pressed([
        ShiftLeft,
        ShiftRight,
        AltLeft,
        AltRight,
        ControlLeft,
        ControlRight,
        SuperLeft,
        SuperRight,
    ]);
    let mut azerty = false;
    for event in events.read() {
        if modified || !event.state.is_pressed() {
            continue;
        }
        let name = key_name(event);
        if is_azerty(event.key_code, &name) {
            azerty = true;
        }
        // Un caractere que la police ne connait pas : on garde l'ancien nom.
        if name == format!("{:?}", event.key_code) {
            continue;
        }
        for key in GameKey::ALL {
            let binding = settings.binding(key);
            // Rien a enregistrer si le nom est deja le bon.
            if binding.code == event.key_code && binding.name != name {
                settings.binding_mut(key).name = name.clone();
            }
        }
    }
    if azerty && settings.enter.is_misnamed() {
        settings.enter.name = "Z".into();
    }
}

/// Cette touche ne porte ce nom que sur un clavier AZERTY.
fn is_azerty(code: KeyCode, name: &str) -> bool {
    use KeyCode::*;
    matches!((code, name), (KeyA, "Q") | (KeyQ, "A") | (KeyZ, "W"))
}

/// Le nom affiche, d'apres la disposition du clavier (AZERTY, QWERTY...).
fn key_name(event: &KeyboardInput) -> String {
    match &event.logical_key {
        // La police ne connait que l'alphabet latin, accents compris.
        Key::Character(text) if text.chars().all(|c| c < '\u{180}') => text.to_uppercase(),
        _ => format!("{:?}", event.key_code),
    }
}

fn caption_text(caption: Caption, settings: &Settings, rebinding: &Rebinding) -> String {
    let on_off = |on| {
        if on {
            tr("oui", "yes")
        } else {
            tr("non", "no")
        }
    };
    let target = match caption {
        Caption::Field(field) => {
            return match field {
                Field::Difficulty => format!(
                    "{} {}",
                    tr("Difficulté :", "Difficulty:"),
                    settings.difficulty.name()
                ),
                Field::Language => tr("Langue : Français", "Language: English").into(),
                Field::Fullscreen => format!(
                    "{} {}",
                    tr("Plein écran :", "Fullscreen:"),
                    on_off(settings.fullscreen)
                ),
                Field::Resolution if settings.fullscreen => {
                    tr("Résolution : écran entier", "Resolution: full screen").into()
                }
                Field::Resolution => {
                    let [width, height] = settings.resolution;
                    format!("{} {width} x {height}", tr("Résolution :", "Resolution:"))
                }
                Field::Vsync => format!(
                    "{} {}",
                    tr("Synchro verticale :", "V-Sync:"),
                    on_off(settings.vsync)
                ),
                Field::Fps => format!(
                    "{} {}",
                    tr("Compteur de FPS :", "FPS counter:"),
                    on_off(settings.show_fps)
                ),
                Field::Music => format!("{} {}%", tr("Musique :", "Music:"), settings.music),
                Field::Sfx => format!("{} {}%", tr("Bruitages :", "Sounds:"), settings.sfx),
                Field::General => {
                    let name = tr("Volume général :", "Master volume:");
                    format!("{name} {}%", settings.general)
                }
            };
        }
        Caption::Rebind(target) => target,
    };
    let (action, current) = match target {
        Target::Key(key) => {
            let action = match key {
                GameKey::Left => tr("Gauche", "Left"),
                GameKey::Right => tr("Droite", "Right"),
                GameKey::Jump => tr("Sauter", "Jump"),
                GameKey::Dash => "Dash",
                GameKey::Pound => tr("Attaque bas", "Ground pound"),
                GameKey::Throw => tr("Lancer le feu", "Throw fire"),
                GameKey::Enter => tr("Prendre une porte", "Use a door"),
            };
            (action, settings.binding(key).label())
        }
        Target::Pad(key) => {
            let action = match key {
                PadKey::Left => tr("Gauche", "Left"),
                PadKey::Right => tr("Droite", "Right"),
                PadKey::Jump => tr("Sauter", "Jump"),
                PadKey::Dash => "Dash",
                PadKey::Pound => tr("Attaque bas", "Ground pound"),
                PadKey::Throw => tr("Lancer le feu", "Throw fire"),
                PadKey::Enter => tr("Prendre une porte", "Use a door"),
                PadKey::Pause => "Pause",
            };
            let button = settings.pad.get(key);
            // L'icone suit le texte ; sans icone, le nom donne par Bevy.
            let name = match icon_index(button) {
                Some(_) => String::new(),
                None => format!("{button:?}"),
            };
            (action, name)
        }
    };
    if rebinding.target == Some(target) {
        tr(
            format!("{action} : appuie..."),
            format!("{action}: press..."),
        )
    } else {
        tr(
            format!("{action} : {current}"),
            format!("{action}: {current}"),
        )
    }
}

const ROW: Vec2 = Vec2::new(460.0, 44.0);
const TIGHT_ROW: Vec2 = Vec2::new(460.0, 40.0);

// Les places de leurs icones dans editor_icons.png, apres celles des menus.
pub const KEYBOARD: usize = 46;
const GAMEPAD: usize = 47;
const SPEAKER: usize = 48;
const BUBBLE: usize = 49;
const SKULL: usize = 50;
const CORNERS: usize = 51;
const VSYNC: usize = 52;
const GAUGE: usize = 53;
const NOTE: usize = 54;
const BELL: usize = 55;
const LEFT: usize = 56;
const RIGHT: usize = 57;
const JUMP: usize = 58;
const POUND: usize = 59;
const FIRE: usize = 60;
const DOOR: usize = 61;
const PAUSE: usize = 62;

impl Field {
    fn icon(self) -> usize {
        match self {
            Self::Difficulty => SKULL,
            Self::Language => BUBBLE,
            Self::Fullscreen => CORNERS,
            Self::Resolution => editor::RULER,
            Self::Vsync => VSYNC,
            Self::Fps => GAUGE,
            Self::General => SPEAKER,
            Self::Music => NOTE,
            Self::Sfx => BELL,
        }
    }
}

impl Target {
    fn icon(self) -> usize {
        match self {
            Self::Key(GameKey::Left) | Self::Pad(PadKey::Left) => LEFT,
            Self::Key(GameKey::Right) | Self::Pad(PadKey::Right) => RIGHT,
            Self::Key(GameKey::Jump) | Self::Pad(PadKey::Jump) => JUMP,
            Self::Key(GameKey::Dash) | Self::Pad(PadKey::Dash) => editor::FAST,
            Self::Key(GameKey::Pound) | Self::Pad(PadKey::Pound) => POUND,
            Self::Key(GameKey::Throw) | Self::Pad(PadKey::Throw) => FIRE,
            Self::Key(GameKey::Enter) | Self::Pad(PadKey::Enter) => DOOR,
            Self::Pad(PadKey::Pause) => PAUSE,
        }
    }
}

/// Les pages accessibles depuis la premiere, dans l'ordre des boutons.
const PAGES: [Page; 4] = [Page::Display, Page::Sound, Page::Keyboard, Page::Gamepad];

impl Page {
    fn name(self) -> &'static str {
        match self {
            Page::Home => tr("Réglages", "Settings"),
            Page::Display => tr("Affichage", "Display"),
            Page::Sound => tr("Son", "Sound"),
            Page::Keyboard => tr("Clavier", "Keyboard"),
            Page::Gamepad => tr("Manette", "Controller"),
        }
    }

    fn icon(self) -> usize {
        match self {
            Page::Home => editor::GEAR,
            Page::Display => editor::SCREEN,
            Page::Sound => SPEAKER,
            Page::Keyboard => KEYBOARD,
            Page::Gamepad => GAMEPAD,
        }
    }
}

/// La ligne de la langue, juste apres les pages.
const LANGUAGE_ROW: usize = PAGES.len();

/// La page actuellement a l'ecran, et sa langue.
#[derive(Component, PartialEq)]
struct ShownPage(Page, Language);

/// Affiche la page demandee a la place de la precedente, ou la meme quand la
/// langue change.
fn show_page(
    mut commands: Commands,
    art: Res<UiArt>,
    page: Res<Page>,
    shown: Query<(Entity, &ShownPage)>,
) {
    let previous = shown.iter().next();
    let wanted = ShownPage(*page, Language::current());
    if previous.is_some_and(|(_, shown)| *shown == wanted) {
        return;
    }
    let screen = spawn_screen(
        &mut commands,
        &art,
        AppState::Settings,
        art.title_settings.image(),
        |panel| fill_page(panel, &art, *page),
    );
    commands.entity(screen).insert(wanted);
    if let Some((entity, left)) = previous {
        commands.entity(entity).despawn();
        // De retour a la premiere page : on retrouve le bouton d'ou l'on vient.
        if let Some(index) = PAGES.iter().position(|page| *page == left.0) {
            commands.insert_resource(Selection::at(index));
        } else if left.0 == *page {
            commands.insert_resource(Selection::at(LANGUAGE_ROW));
        }
    }
}

fn fill_page(panel: &mut ChildSpawnerCommands, art: &UiArt, page: Page) {
    let hint = match page {
        Page::Home => {
            for (index, page) in PAGES.into_iter().enumerate() {
                text_row(panel, art, index, page.name(), Action::OpenPage(page));
            }
            field_row(panel, art, LANGUAGE_ROW, Field::Language);
            field_row(panel, art, LANGUAGE_ROW + 1, Field::Difficulty);
            let reset = tr("Tout par défaut", "Reset all");
            text_row(panel, art, LANGUAGE_ROW + 2, reset, Action::ResetSettings);
            let back = tr("Retour", "Back");
            text_row(panel, art, LANGUAGE_ROW + 3, back, Action::Back);
            return;
        }
        Page::Display => {
            subtitle(panel, page.name());
            field_row(panel, art, 0, Field::Fullscreen);
            field_row(panel, art, 1, Field::Resolution);
            field_row(panel, art, 2, Field::Vsync);
            field_row(panel, art, 3, Field::Fps);
            text_row(panel, art, 4, tr("Retour", "Back"), Action::Back);
            Hint {
                keyboard: tr("Gauche / droite pour changer", "Left / right to change"),
                pad: tr("Gauche / droite pour changer", "Left / right to change"),
            }
        }
        Page::Sound => {
            subtitle(panel, page.name());
            for (index, field) in VOLUMES.into_iter().enumerate() {
                volume_row(panel, art, index, field);
            }
            text_row(
                panel,
                art,
                VOLUMES.len(),
                tr("Retour", "Back"),
                Action::Back,
            );
            Hint {
                keyboard: tr(
                    "Souris, ou gauche / droite (maintenir pour aller vite)",
                    "Mouse, or left / right (hold to go fast)",
                ),
                pad: tr(
                    "Gauche / droite (maintenir pour aller vite)",
                    "Left / right (hold to go fast)",
                ),
            }
        }
        Page::Keyboard => {
            subtitle(panel, page.name());
            rebind_rows(panel, art, GameKey::ALL.map(Target::Key));
            text_row(
                panel,
                art,
                GameKey::ALL.len(),
                tr("Retour", "Back"),
                Action::Back,
            );
            Hint {
                keyboard: tr(
                    "Les flèches restent actives. Échap : pause ou annuler.",
                    "Arrow keys always work. Esc: pause or cancel.",
                ),
                pad: tr(
                    "Les flèches restent actives. Échap : pause ou annuler.",
                    "Arrow keys always work. Esc: pause or cancel.",
                ),
            }
        }
        Page::Gamepad => {
            subtitle(panel, page.name());
            rebind_rows(panel, art, PadKey::ALL.map(Target::Pad));
            text_row(
                panel,
                art,
                PadKey::ALL.len(),
                tr("Retour", "Back"),
                Action::Back,
            );
            Hint {
                keyboard: tr("Aucune manette branchée", "No controller connected"),
                pad: tr(
                    "Le stick gauche déplace toujours le héros.",
                    "The left stick always moves the hero.",
                ),
            }
        }
    };
    let color = Color::srgb(0.75, 0.70, 0.85);
    panel.spawn((label(hint.keyboard, MEDIUM, color), hint));
}

fn subtitle(panel: &mut ChildSpawnerCommands, text: &str) {
    panel.spawn(label(text, MEDIUM, Color::srgb(1.0, 0.80, 0.25)));
}

fn text_row(
    panel: &mut ChildSpawnerCommands,
    art: &UiArt,
    index: usize,
    text: &str,
    action: Action,
) {
    let icon = match action {
        Action::OpenPage(page) => page.icon(),
        Action::ResetSettings => editor::RESTART,
        _ => editor::BACK,
    };
    let mut row = add_row(panel, art, index, action, ROW);
    row.insert(children![label(text, MEDIUM, INK)]);
    add_image(&mut row, icon_image(art, icon, 24.0));
}

/// Les commandes, plus serrees que les autres lignes pour tenir a l'ecran.
fn rebind_rows<const N: usize>(
    panel: &mut ChildSpawnerCommands,
    art: &UiArt,
    targets: [Target; N],
) {
    panel
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            // Huit lignes doivent tenir a l'ecran.
            row_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|rows| {
            for (index, target) in targets.into_iter().enumerate() {
                let mut row = add_row(rows, art, index, Action::Rebind(target), TIGHT_ROW);
                add_image(&mut row, icon_image(art, target.icon(), 24.0));
                row.with_children(|row| {
                    row.spawn((label("", MEDIUM, INK), Caption::Rebind(target)));
                    if let Target::Pad(key) = target {
                        row.spawn((BoundIcon(key), pad_icon(art, None)));
                    }
                });
            }
        });
}

const INK: Color = Color::srgb(0.14, 0.10, 0.16);

/// Un bouton vide, cliquable ; son texte est ajoute ensuite.
fn add_row<'a>(
    panel: &'a mut ChildSpawnerCommands,
    art: &UiArt,
    index: usize,
    action: Action,
    size: Vec2,
) -> EntityCommands<'a> {
    let mut row = add_hover_row(panel, art, index, action, size);
    row.observe(
        move |_: On<PointerClick>, mut actions: MessageWriter<Action>| {
            actions.write(action);
        },
    );
    row
}

/// Comme `add_row`, mais cliquer dessus ne fait rien.
fn add_hover_row<'a>(
    panel: &'a mut ChildSpawnerCommands,
    art: &UiArt,
    index: usize,
    action: Action,
    size: Vec2,
) -> EntityCommands<'a> {
    let mut row = panel.spawn(button(art, index, action, size));
    row.observe(
        move |_: On<PointerOver>, mut hovered: MessageWriter<Hovered>| {
            hovered.write(Hovered(index));
        },
    );
    row
}

/// Les sliders de la page du son, dans l'ordre.
const VOLUMES: [Field; 3] = [Field::General, Field::Music, Field::Sfx];
const VOLUME_ROW: Vec2 = Vec2::new(480.0, 84.0);
const TRACK: Vec2 = Vec2::new(420.0, 24.0);
const THUMB: f32 = 18.0;

/// La barre d'un slider.
#[derive(Component)]
struct VolumeSlider(Field);

/// Sa partie remplie.
#[derive(Component)]
struct VolumeFill(Field);

/// Sa poignee.
#[derive(Component)]
struct VolumeThumb(Field);

/// Une ligne avec le nom du volume, et son slider dessous.
fn volume_row(panel: &mut ChildSpawnerCommands, art: &UiArt, index: usize, field: Field) {
    let mut row = add_hover_row(panel, art, index, Action::Adjust(field, 1), VOLUME_ROW);
    row.with_children(|row| {
        // Le bouton aligne ses enfants cote a cote : une colonne a part.
        row.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(2.0),
            ..default()
        })
        .with_children(|column| {
            column
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|title| {
                    title.spawn(icon_image(art, field.icon(), 24.0));
                    title.spawn((label("", MEDIUM, INK), Caption::Field(field)));
                });
            column
                .spawn(volume_slider(field))
                .observe(slide_volume)
                .observe(click_volume);
        });
    });
}

fn volume_slider(field: Field) -> impl Bundle {
    let part = |width: f32, height: f32| Node {
        position_type: PositionType::Absolute,
        width: Val::Px(width),
        height: Val::Px(height),
        ..default()
    };
    (
        VolumeSlider(field),
        Slider {
            // Cliquer sur la barre y amene la poignee.
            track_click: TrackClick::Snap,
            ..default()
        },
        SliderRange::new(0.0, 100.0),
        SliderPrecision(0),
        Node {
            width: Val::Px(TRACK.x),
            height: Val::Px(TRACK.y),
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            (
                part(TRACK.x, 12.0),
                BackgroundColor(Color::srgb(0.14, 0.10, 0.20)),
            ),
            (
                VolumeFill(field),
                part(0.0, 12.0),
                BackgroundColor(Color::srgb(0.92, 0.49, 0.14)),
            ),
            (
                VolumeThumb(field),
                SliderThumb,
                Node {
                    border: UiRect::all(Val::Px(3.0)),
                    ..part(THUMB, TRACK.y)
                },
                BackgroundColor(Color::srgb(1.0, 0.96, 0.85)),
                BorderColor::all(INK),
            ),
        ],
    )
}

/// La souris a glisse la poignee ou touche la barre.
fn slide_volume(
    change: On<ValueChange<f32>>,
    sliders: Query<&VolumeSlider>,
    mut settings: ResMut<Settings>,
    mut sfx: MessageWriter<Sfx>,
) {
    let Ok(&VolumeSlider(field)) = sliders.get(change.source) else {
        return;
    };
    let wanted = change.value.round() as u8;
    if settings.volume(field) != wanted
        && let Some(volume) = settings.volume_mut(field)
    {
        *volume = wanted;
    }
    if change.is_final && field != Field::Music {
        sfx.write(Sfx::Coin); // pour juger du volume
    }
}

/// Un simple clic sur la barre : meme essai qu'en relachant la poignee.
fn click_volume(
    click: On<PointerClick>,
    sliders: Query<(&VolumeSlider, &SliderDragState)>,
    mut sfx: MessageWriter<Sfx>,
) {
    if let Ok((slider, drag)) = sliders.get(click.entity)
        && !drag.dragging
        && slider.0 != Field::Music
    {
        sfx.write(Sfx::Coin);
    }
}

/// Gauche ou droite maintenu : le volume defile. Le premier pas de 1 % est
/// fait par les menus.
fn slide_held(
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    pad: Res<Pad>,
    selection: Res<Selection>,
    buttons: Query<&MenuButton>,
    mut held: Local<f32>,
    mut settings: ResMut<Settings>,
) {
    let pressed = |pair: [KeyCode; 2]| i32::from(keys.any_pressed(pair));
    let side = pressed([KeyCode::ArrowRight, KeyCode::KeyD])
        - pressed([KeyCode::ArrowLeft, KeyCode::KeyA])
        + pad.held.x;
    let selected = buttons.iter().find(|b| b.index == selection.index);
    let Some(Action::Adjust(field, _)) = selected.map(|b| b.action) else {
        *held = 0.0;
        return;
    };
    if side == 0 || !VOLUMES.contains(&field) {
        *held = 0.0;
        return;
    }
    let steps = |held: f32| ((held - HOLD_DELAY).max(0.0) * HOLD_SPEED) as i32;
    let before = steps(*held);
    *held += time.delta_secs();
    let change = (steps(*held) - before) * side.signum();
    let wanted = (i32::from(settings.volume(field)) + change).clamp(0, 100) as u8;
    if settings.volume(field) != wanted
        && let Some(volume) = settings.volume_mut(field)
    {
        *volume = wanted;
    }
}

/// Attente avant le defilement, puis % par seconde.
const HOLD_DELAY: f32 = 0.35;
const HOLD_SPEED: f32 = 45.0;

/// Place les poignees, quelle que soit la facon dont le volume a change.
fn update_sliders(
    mut commands: Commands,
    settings: Res<Settings>,
    sliders: Query<(Entity, &VolumeSlider, &SliderValue)>,
    mut fills: Query<(&VolumeFill, &mut Node), Without<VolumeThumb>>,
    mut thumbs: Query<(&VolumeThumb, &mut Node), Without<VolumeFill>>,
) {
    for (entity, slider, value) in &sliders {
        let wanted = SliderValue(settings.volume(slider.0).into());
        if *value != wanted {
            commands.entity(entity).insert(wanted);
        }
    }
    let left = |field| f32::from(settings.volume(field)) / 100.0 * (TRACK.x - THUMB);
    for (thumb, mut node) in &mut thumbs {
        let wanted = Val::Px(left(thumb.0));
        if node.left != wanted {
            node.left = wanted;
        }
    }
    for (fill, mut node) in &mut fills {
        let wanted = Val::Px(left(fill.0) + THUMB / 2.0);
        if node.width != wanted {
            node.width = wanted;
        }
    }
}

/// Une ligne [-] Reglage [+].
fn field_row(panel: &mut ChildSpawnerCommands, art: &UiArt, index: usize, field: Field) {
    panel
        .spawn(Node {
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|row| {
            side_button(row, art, "-", Action::Adjust(field, -1));
            let mut middle = add_row(row, art, index, Action::Adjust(field, 1), ROW);
            middle.insert(children![(label("", MEDIUM, INK), Caption::Field(field))]);
            add_image(&mut middle, icon_image(art, field.icon(), 24.0));
            side_button(row, art, "+", Action::Adjust(field, 1));
        });
}

fn side_button(row: &mut ChildSpawnerCommands, art: &UiArt, text: &str, action: Action) {
    row.spawn((
        framed(art.button.clone()),
        Node {
            width: Val::Px(44.0),
            height: Val::Px(44.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![label(text, MEDIUM, INK)],
    ))
    .observe(
        move |_: On<PointerClick>, mut actions: MessageWriter<Action>| {
            actions.write(action);
        },
    );
}

/// L'icone du bouton choisi pour une action.
#[derive(Component)]
struct BoundIcon(PadKey);

/// Pas d'icone tant qu'on attend le nouveau bouton.
fn update_bound_icons(
    settings: Res<Settings>,
    rebinding: Res<Rebinding>,
    mut icons: Query<(&BoundIcon, &mut PadIcon)>,
) {
    for (&BoundIcon(key), mut icon) in &mut icons {
        let waiting = rebinding.target == Some(Target::Pad(key));
        let wanted = icon_index(settings.pad.get(key)).filter(|_| !waiting);
        if icon.0 != wanted {
            icon.0 = wanted;
        }
    }
}

/// Ecrit (et remet a jour) les textes qui affichent un reglage.
fn update_captions(
    settings: Res<Settings>,
    rebinding: Res<Rebinding>,
    mut captions: Query<(&Caption, &mut Text)>,
) {
    for (&caption, mut text) in &mut captions {
        let wanted = caption_text(caption, &settings, &rebinding);
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
}

fn cancel_rebinding(mut rebinding: ResMut<Rebinding>) {
    rebinding.target = None;
}

#[cfg(test)]
mod tests {
    use bevy::{ecs::system::RunSystemOnce, input::ButtonState};

    use super::*;

    #[test]
    fn every_row_has_its_own_icon() {
        use Field::*;
        let pages = [
            PAGES.map(Page::icon).to_vec(),
            [Difficulty, Language, Fullscreen, Resolution, Vsync, Fps]
                .map(Field::icon)
                .to_vec(),
            VOLUMES.map(Field::icon).to_vec(),
            GameKey::ALL.map(|key| Target::Key(key).icon()).to_vec(),
            PadKey::ALL.map(|key| Target::Pad(key).icon()).to_vec(),
        ];
        // Aucun dessin ne manque, ni ne reste sans servir.
        let used = pages.concat();
        let end = crate::difficulty::FACES;
        assert!((KEYBOARD..end).all(|icon| used.contains(&icon)));
        assert!(used.iter().all(|&icon| icon < end));
        for mut icons in pages {
            let count = icons.len();
            icons.sort();
            icons.dedup();
            assert_eq!(icons.len(), count);
        }
    }

    #[test]
    fn key_names_follow_the_keyboard() {
        // Le nom de la touche "gauche", apres avoir ecrit ce caractere avec.
        let left = |text: &str, held: Option<KeyCode>| {
            let mut world = World::new();
            let mut keys = ButtonInput::<KeyCode>::default();
            held.into_iter().for_each(|key| keys.press(key));
            world.insert_resource(keys);
            world.insert_resource(Settings::default());
            world.init_resource::<Messages<KeyboardInput>>();
            world.write_message(KeyboardInput {
                key_code: KeyCode::KeyA,
                logical_key: Key::Character(text.into()),
                state: ButtonState::Pressed,
                text: None,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            world.run_system_once(learn_names).unwrap();
            let settings = world.resource::<Settings>();
            assert_eq!(settings.key_name(GameKey::Right), "D");
            let door = if text == "q" { "Z" } else { "W" };
            assert_eq!(settings.key_name(GameKey::Enter), door);
            settings.key_name(GameKey::Left)
        };
        assert_eq!(left("q", None), "Q"); // AZERTY
        assert_eq!(left("a", None), "A"); // QWERTY
        assert_eq!(left("ф", None), "A"); // cyrillique
        assert_eq!(left("æ", Some(KeyCode::AltLeft)), "A");
    }

    #[test]
    fn pad_buttons_are_swapped() {
        let mut pad = PadBindings::default();
        pad.rebind(PadKey::Jump, GamepadButton::West);
        assert_eq!(pad.jump, GamepadButton::West);
        pad.rebind(PadKey::Pause, GamepadButton::West);
        assert_eq!(pad.pause, GamepadButton::West);
        assert_eq!(pad.jump, GamepadButton::Start);
    }

    /// E et Carre etaient deja choisis avant l'arrivee du dash.
    #[test]
    fn dash_takes_a_free_key() {
        let old = r#"{"jump":{"code":"KeyE","name":"E"}}"#;
        let mut settings: Settings = serde_json::from_str(old).unwrap();
        settings.pad.jump = GamepadButton::West;
        settings.free_new_keys();
        assert_eq!(settings.jump.code, KeyCode::KeyE);
        // F et R1 servent deja a lancer le feu.
        assert_eq!(settings.dash.code, KeyCode::KeyV);
        assert_eq!(settings.pad.dash, GamepadButton::LeftTrigger);
        // L'attaque vers le bas garde les siennes : elles etaient libres.
        assert_eq!(settings.pound.code, KeyCode::KeyS);
        assert_eq!(settings.pad.pound, GamepadButton::East);
        assert_eq!(settings.throw.code, KeyCode::KeyF);

        // F etait deja choisi avant l'arrivee du feu.
        let old = r#"{"dash":{"code":"KeyF","name":"F"}}"#;
        let mut settings: Settings = serde_json::from_str(old).unwrap();
        settings.free_new_keys();
        assert_eq!(settings.dash.code, KeyCode::KeyF);
        assert_eq!(settings.throw.code, KeyCode::KeyE);
        assert_eq!(settings.enter.code, KeyCode::KeyW);

        // On sautait deja avec Z et Triangle avant de devoir ouvrir les portes.
        let old = r#"{"jump":{"code":"KeyW","name":"Z"}}"#;
        let mut settings: Settings = serde_json::from_str(old).unwrap();
        settings.pad.jump = GamepadButton::North;
        settings.free_new_keys();
        assert_eq!(settings.jump.code, KeyCode::KeyW);
        assert_eq!(settings.enter.code, KeyCode::KeyV);
        assert_eq!(settings.pad.jump, GamepadButton::North);
        assert_eq!(settings.pad.enter, GamepadButton::LeftTrigger);
    }

    /// Un fichier d'avant les portes sait deja si le clavier est en AZERTY.
    #[test]
    fn the_door_key_is_named_after_the_keyboard() {
        for (left, door) in [("Q", "Z"), ("A", "W")] {
            let old = format!(r#"{{"left":{{"code":"KeyA","name":"{left}"}}}}"#);
            let mut settings: Settings = serde_json::from_str(&old).unwrap();
            settings.repair();
            assert_eq!(settings.key_name(GameKey::Enter), door);
        }
    }

    /// Un fichier d'avant les nouvelles options garde ses valeurs.
    #[test]
    fn old_files_still_load() {
        let old = r#"{"music":2,"sfx":3,"jump":{"code":"KeyJ","name":"J"}}"#;
        let mut settings: Settings = serde_json::from_str(old).unwrap();
        settings.repair();
        assert_eq!((settings.music, settings.sfx), (20, 30));
        assert_eq!(settings.general, 100);
        assert_eq!(settings.difficulty, Difficulty::Medium);
        assert!(!settings.developer);
        assert!(settings.jump.code == KeyCode::KeyJ);
        assert_eq!(settings.resolution, [1280, 720]);
        // Et les boutons de manette survivent a l'enregistrement.
        settings
            .pad
            .rebind(PadKey::Jump, GamepadButton::RightTrigger2);
        let text = serde_json::to_string(&settings).unwrap();
        let again: Settings = serde_json::from_str(&text).unwrap();
        assert_eq!(again.pad.jump, GamepadButton::RightTrigger2);
        assert_eq!((again.music, again.old_music), (20, None));
    }
}
