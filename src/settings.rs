//! Reglages : leurs valeurs, les touches et leur sauvegarde (l'ecran est dans
//! options.rs).

use std::{env, fs, path::PathBuf};

use bevy::{
    input::{
        InputSystems,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
    window::{MonitorSelection, PresentMode, WindowMode},
};
use serde::{Deserialize, Serialize};

use crate::{
    difficulty::Difficulty,
    display::next_resolution,
    gamepad::Pad,
    graphics::{
        Amount, AntiAliasing, Choice, ColorFilter, FPS_LIMITS, Glow, Preset, Quality, Upscaler,
    },
    lang::{Language, tr},
    menu::AppState,
    options::Field,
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
    pub const ALL: [Self; 7] = [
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
    pub const ALL: [Self; 8] = [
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

    pub fn get(&self, key: PadKey) -> GamepadButton {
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
    /// Images par seconde au plus ; 0 : pas de limite.
    pub fps_limit: u16,
    pub show_timer: bool,
    pub show_progress: bool,
    /// Pause, ou silence, quand une autre fenetre passe devant.
    pub pause_away: bool,
    pub mute_away: bool,
    pub upscaler: Upscaler,
    pub quality: Quality,
    pub sharpness: u8,
    pub antialiasing: AntiAliasing,
    pub glow: Glow,
    pub particles: Amount,
    /// 50 : normaux.
    pub brightness: u8,
    pub contrast: u8,
    pub saturation: u8,
    pub crt: bool,
    pub vignette: u8,
    pub aberration: u8,
    pub grain: u8,
    /// En %, de `SLOWEST` a 100.
    pub game_speed: u8,
    pub shake: u8,
    pub vibration: u8,
    pub color_filter: ColorFilter,
    pub color_strength: u8,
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
            fps_limit: 0,
            show_timer: true,
            show_progress: true,
            pause_away: true,
            mute_away: false,
            upscaler: Upscaler::default(),
            quality: Quality::default(),
            sharpness: 60,
            antialiasing: AntiAliasing::default(),
            glow: Glow::default(),
            particles: Amount::default(),
            brightness: 50,
            contrast: 50,
            saturation: 50,
            crt: false,
            vignette: 0,
            aberration: 0,
            grain: 0,
            game_speed: 100,
            shake: 100,
            vibration: 100,
            color_filter: ColorFilter::default(),
            color_strength: 100,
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

    /// La valeur reglee par une barre, de 0 a 100 %.
    pub fn slider_mut(&mut self, field: Field) -> Option<&mut u8> {
        Some(match field {
            Field::General => &mut self.general,
            Field::Music => &mut self.music,
            Field::Sfx => &mut self.sfx,
            Field::Sharpness => &mut self.sharpness,
            Field::Brightness => &mut self.brightness,
            Field::Contrast => &mut self.contrast,
            Field::Saturation => &mut self.saturation,
            Field::Vignette => &mut self.vignette,
            Field::Aberration => &mut self.aberration,
            Field::Grain => &mut self.grain,
            Field::Shake => &mut self.shake,
            Field::Vibration => &mut self.vibration,
            Field::ColorStrength => &mut self.color_strength,
            _ => return None,
        })
    }

    pub fn slider(&self, field: Field) -> u8 {
        match field {
            Field::General => self.general,
            Field::Music => self.music,
            Field::Sfx => self.sfx,
            Field::Sharpness => self.sharpness,
            Field::Brightness => self.brightness,
            Field::Contrast => self.contrast,
            Field::Saturation => self.saturation,
            Field::Vignette => self.vignette,
            Field::Aberration => self.aberration,
            Field::Grain => self.grain,
            Field::Shake => self.shake,
            Field::Vibration => self.vibration,
            Field::ColorStrength => self.color_strength,
            _ => 0,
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
        for percent in [
            &mut self.general,
            &mut self.music,
            &mut self.sfx,
            &mut self.sharpness,
            &mut self.brightness,
            &mut self.contrast,
            &mut self.saturation,
            &mut self.vignette,
            &mut self.aberration,
            &mut self.grain,
            &mut self.shake,
            &mut self.vibration,
            &mut self.color_strength,
        ] {
            *percent = (*percent).min(100);
        }
        self.game_speed = self.game_speed.clamp(SLOWEST, 100);
        if self.fps_limit > 0 {
            self.fps_limit = self.fps_limit.max(FPS_LIMITS[1]);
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
            Field::FpsLimit => {
                let index = FPS_LIMITS.iter().position(|&one| one == self.fps_limit);
                let count = FPS_LIMITS.len();
                let next = (index.unwrap_or(0) + count).saturating_add_signed(step.into()) % count;
                self.fps_limit = FPS_LIMITS[next];
            }
            Field::PauseAway => self.pause_away = !self.pause_away,
            Field::MuteAway => self.mute_away = !self.mute_away,
            Field::Timer => self.show_timer = !self.show_timer,
            Field::Progress => self.show_progress = !self.show_progress,
            Field::Preset => {
                // D'un melange personnel, on revient d'abord a la qualite normale.
                let preset = Preset::of(self).map_or(Preset::High, |preset| preset.turned(step));
                preset.apply(self);
            }
            Field::Upscaler => self.upscaler = self.upscaler.turned(step),
            Field::Quality => self.quality = self.quality.turned(step),
            Field::AntiAliasing => self.antialiasing = self.antialiasing.turned(step),
            Field::Glow => self.glow = self.glow.turned(step),
            Field::Particles => self.particles = self.particles.turned(step),
            Field::Crt => self.crt = !self.crt,
            Field::GameSpeed => {
                // Six vitesses, de 50 a 100 %, en boucle.
                let turn =
                    (i32::from(self.game_speed - SLOWEST) / 10 + i32::from(step)).rem_euclid(6);
                self.game_speed = SLOWEST + 10 * turn as u8;
            }
            Field::ColorFilter => self.color_filter = self.color_filter.turned(step),
            _ => {
                if let Some(value) = self.slider_mut(field) {
                    *value = value.saturating_add_signed(step).min(100);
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

/// La vitesse la plus lente du jeu, en %.
const SLOWEST: u8 = 50;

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

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Rebinding>()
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

#[cfg(test)]
mod tests {
    use bevy::{ecs::system::RunSystemOnce, input::ButtonState};

    use super::*;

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
