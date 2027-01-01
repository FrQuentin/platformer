//! Reglages : leurs valeurs, les touches et leur sauvegarde (l'ecran est dans
//! options.rs).

use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
    window::{MonitorSelection, PresentMode, WindowMode},
};
use serde::{Deserialize, Serialize};

use crate::{
    access::{Subtitles, Topic, Topics},
    difficulty::Difficulty,
    disk,
    display::next_resolution,
    gamepad::Pad,
    graphics::{
        Amount, AntiAliasing, Choice, ColorFilter, FPS_LIMITS, Glow, Preset, Quality, Upscaler,
    },
    keycap::Cap,
    lang::Language,
    lettering::TextSize,
    options::Field,
    players,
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
    /// Gober un monstre, en loup.
    Eat,
}

impl GameKey {
    pub const ALL: [Self; 8] = [
        Self::Left,
        Self::Right,
        Self::Jump,
        Self::Dash,
        Self::Pound,
        Self::Throw,
        Self::Enter,
        Self::Eat,
    ];
}

impl Binding {
    /// La touche des portes, si le clavier est en AZERTY : l'aide dirait
    /// d'appuyer sur W, qui y est ailleurs.
    fn is_misnamed(&self) -> bool {
        self.code == KeyCode::KeyW && self.name == "W"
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
    Eat,
    Pause,
}

impl PadKey {
    pub const ALL: [Self; 9] = [
        Self::Left,
        Self::Right,
        Self::Jump,
        Self::Dash,
        Self::Pound,
        Self::Throw,
        Self::Enter,
        Self::Eat,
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
    pub eat: GamepadButton,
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
            // L1 ou LB.
            eat: GamepadButton::LeftTrigger,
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
            PadKey::Eat => &mut self.eat,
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
    /// L'ecran de bienvenue a deja ete montre (voir lesson.rs).
    pub welcomed: bool,
    pub difficulty: Difficulty,
    /// Celui qui joue (voir players.rs), et la difficulte laissee par les autres.
    pub player: usize,
    difficulties: [Difficulty; players::COUNT],
    /// Leurs prenoms ; vide : "Joueur 1".
    pub names: [String; players::COUNT],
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
    /// Le fantome de sa meilleure course (voir race.rs).
    pub show_race: bool,
    /// Les petites phrases (voir chatter.rs).
    pub chatter: bool,
    /// Pause, ou silence, quand une autre fenetre passe devant.
    pub pause_away: bool,
    pub mute_away: bool,
    pub upscaler: Upscaler,
    pub quality: Quality,
    pub sharpness: u8,
    pub antialiasing: AntiAliasing,
    pub glow: Glow,
    /// La lumiere de lighting.rs.
    pub lights: bool,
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
    /// Voir access.rs : moins de flashs, un decor estompe, des reperes, et les
    /// bruits par ecrit.
    pub calm: bool,
    pub text_size: TextSize,
    pub backdrop: u8,
    pub marks: bool,
    pub captions: bool,
    /// Ce qui se passe, par ecrit (voir access/subtitles.rs).
    pub subtitles: Subtitles,
    pub subtitle_size: TextSize,
    /// Seulement pour les sous-titres personnalises.
    #[serde(rename = "subtitle_topics")]
    pub topics: Topics,
    /// Un appui suffit pour courir ; ou pour sauter au plus haut.
    pub auto_run: bool,
    pub full_jump: bool,
    /// Plus de temps pour sauter au bord du vide.
    pub gentle: bool,
    pub shield: bool,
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
    eat: Binding,
    pub pad: PadBindings,
}

impl Default for Settings {
    fn default() -> Self {
        let binding = |code, name: &str| Binding {
            code,
            name: name.to_string(),
        };
        Self {
            welcomed: true,
            difficulty: Difficulty::default(),
            player: 0,
            difficulties: default(),
            names: default(),
            language: Language::default(),
            fullscreen: true,
            resolution: [1280, 720],
            vsync: true,
            show_fps: false,
            fps_limit: 0,
            show_timer: true,
            show_progress: true,
            show_race: true,
            chatter: true,
            pause_away: true,
            mute_away: false,
            upscaler: Upscaler::default(),
            quality: Quality::default(),
            sharpness: 60,
            antialiasing: AntiAliasing::default(),
            glow: Glow::default(),
            lights: true,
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
            calm: false,
            text_size: TextSize::default(),
            backdrop: 0,
            marks: false,
            captions: false,
            subtitles: Subtitles::default(),
            subtitle_size: TextSize::default(),
            topics: Topics::default(),
            auto_run: false,
            full_jump: false,
            gentle: false,
            shield: false,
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
            eat: binding(KeyCode::KeyC, "C"),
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
            GameKey::Eat => &self.eat,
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
            GameKey::Eat => &mut self.eat,
        }
    }

    /// La touche choisie, dessinee.
    pub fn key_cap(&self, key: GameKey) -> Cap {
        let binding = self.binding(key);
        Cap::new(binding.code, &binding.name)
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
            GameKey::Dash | GameKey::Throw | GameKey::Enter | GameKey::Eat => {
                return [chosen; 2];
            }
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

    /// Un fichier d'avant le dash, l'attaque vers le bas, le feu, les portes ou la gueule du loup a pu donner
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
            (GameKey::Eat, &GameKey::ALL[..7]),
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
                (KeyCode::KeyG, "G"),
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
            (
                PadKey::Eat,
                &PadKey::ALL
                    .into_iter()
                    .filter(|key| *key != PadKey::Eat)
                    .collect::<Vec<_>>(),
            ),
        ] {
            let pad = &mut self.pad;
            if !others.iter().any(|other| pad.get(*other) == pad.get(key)) {
                continue;
            }
            let free = [
                West,
                East,
                RightTrigger,
                LeftTrigger,
                North,
                RightTrigger2,
                LeftTrigger2,
            ]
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
            Field::Backdrop => &mut self.backdrop,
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
            Field::Backdrop => self.backdrop,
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
            &mut self.backdrop,
        ] {
            *percent = (*percent).min(100);
        }
        self.player = self.player.min(players::COUNT - 1);
        for name in &mut self.names {
            *name = players::tidy(name);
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
            Field::Race => self.show_race = !self.show_race,
            Field::Chatter => self.chatter = !self.chatter,
            Field::Preset => {
                // D'un melange personnel, on revient d'abord a la qualite normale.
                let preset = Preset::of(self).map_or(Preset::High, |preset| preset.turned(step));
                preset.apply(self);
            }
            Field::Upscaler => self.upscaler = self.upscaler.turned(step),
            Field::Quality => self.quality = self.quality.turned(step),
            Field::AntiAliasing => self.antialiasing = self.antialiasing.turned(step),
            Field::Glow => self.glow = self.glow.turned(step),
            Field::Lights => self.lights = !self.lights,
            Field::Particles => self.particles = self.particles.turned(step),
            Field::Crt => self.crt = !self.crt,
            Field::GameSpeed => {
                // Six vitesses, de 50 a 100 %, en boucle.
                let turn =
                    (i32::from(self.game_speed - SLOWEST) / 10 + i32::from(step)).rem_euclid(6);
                self.game_speed = SLOWEST + 10 * turn as u8;
            }
            Field::ColorFilter => self.color_filter = self.color_filter.turned(step),
            Field::TextSize => self.text_size = self.text_size.turned(step),
            Field::Calm => self.calm = !self.calm,
            Field::Marks => self.marks = !self.marks,
            Field::Captions => self.captions = !self.captions,
            Field::Subtitles => self.subtitles = self.subtitles.turned(step),
            Field::SubtitleSize => self.subtitle_size = self.subtitle_size.turned(step),
            Field::TellPlayer => self.topics.toggle(Topic::Player),
            Field::TellEnemies => self.topics.toggle(Topic::Enemies),
            Field::TellBoss => self.topics.toggle(Topic::Boss),
            Field::TellDangers => self.topics.toggle(Topic::Dangers),
            Field::TellWorld => self.topics.toggle(Topic::World),
            Field::TellSounds => self.topics.toggle(Topic::Sounds),
            Field::AutoRun => self.auto_run = !self.auto_run,
            Field::FullJump => self.full_jump = !self.full_jump,
            Field::Gentle => self.gentle = !self.gentle,
            Field::Shield => self.shield = !self.shield,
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
            player: self.player,
            difficulties: self.difficulties,
            names: std::mem::take(&mut self.names),
            ..Self::fresh(on_deck())
        };
    }

    /// Un autre joueur : chacun retrouve sa difficulte.
    pub fn hand_over(&mut self, player: usize) {
        self.difficulties[self.player] = self.difficulty;
        self.player = player;
        self.difficulty = self.difficulties[player];
    }

    /// Une aide qui rend le jeu plus facile : le temps ne compte pas pour les
    /// records.
    pub fn eases(&self) -> bool {
        self.game_speed < 100 || self.shield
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
/// Sur macOS : ~/Library/Application Support/Kitsu/
/// Sur Windows : %APPDATA%\Kitsu\
/// Sur Linux : ~/.local/share/kitsu/
/// Avec Steam, dans le dossier du compte qui joue (voir account.rs).
pub fn data_path(file: &str) -> PathBuf {
    let base = base_path("");
    match ACCOUNT.get() {
        Some(&account) => account_folder(&base, account).join(file),
        None => base.join(file),
    }
}

/// Le compte Steam qui joue. Choisi avant de lire quoi que ce soit.
static ACCOUNT: OnceLock<u32> = OnceLock::new();

/// Le dossier des comptes Steam.
pub const STEAM: &str = "steam";

#[cfg(feature = "steam")]
pub fn choose_account(account: u32) {
    let _ = ACCOUNT.set(account);
}

pub fn account_folder(base: &Path, account: u32) -> PathBuf {
    base.join(STEAM).join(account.to_string())
}

/// A cote du dossier du compte : Steam ne doit pas les copier sur un autre
/// ordinateur, qui n'a pas le meme ecran.
pub fn account_settings(base: &Path, account: u32) -> PathBuf {
    base.join(STEAM).join(format!("settings_{account}.json"))
}

fn settings_path() -> PathBuf {
    let base = base_path("");
    match ACCOUNT.get() {
        Some(&account) => account_settings(&base, account),
        None => base.join("settings.json"),
    }
}

/// Dans le dossier du jeu, quel que soit le compte.
/// Pendant les tests : un dossier a part, jamais celui du joueur.
pub fn base_path(file: &str) -> PathBuf {
    if cfg!(test) {
        let folder = format!("kitsu_tests_{}", std::process::id());
        return env::temp_dir().join(folder).join(file);
    }
    #[cfg(feature = "capture")]
    return crate::capture::saves().join(file);
    #[cfg(not(feature = "capture"))]
    data_folder(|name| env::var_os(name).map(PathBuf::from))
        .unwrap_or_default()
        .join(file)
}

#[cfg_attr(feature = "capture", allow(dead_code))]
fn data_folder(variable: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    if cfg!(windows) {
        return Some(variable("APPDATA")?.join("Kitsu"));
    }
    if cfg!(target_os = "macos") {
        return Some(variable("HOME")?.join("Library/Application Support/Kitsu"));
    }
    linux_folder(variable)
}

/// La norme XDG : un chemin relatif ne compte pas.
#[cfg_attr(feature = "capture", allow(dead_code))]
fn linux_folder(variable: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    let chosen = variable("XDG_DATA_HOME").filter(|path| path.has_root());
    let root = chosen.or_else(|| Some(variable("HOME")?.join(".local/share")))?;
    Some(root.join("kitsu"))
}

/// Sans reglages, a-t-il quand meme deja joue ? Il a alors d'autres fichiers.
pub fn has_played(folder: &Path) -> bool {
    let files = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut names = files.map(|file| file.file_name().to_string_lossy().into_owned());
    names.any(|name| name.ends_with(".json"))
}

/// Le jeu tourne-t-il sur un Steam Deck ? C'est Steam qui le dit.
fn on_deck() -> bool {
    env::var_os("SteamDeck").is_some_and(|value| value == "1")
}

impl Settings {
    /// Au depart. L'ecran du Steam Deck est petit : les textes y sont plus gros.
    fn fresh(deck: bool) -> Self {
        let mut settings = Self::default();
        if deck {
            settings.text_size = TextSize::Huge;
            settings.subtitle_size = TextSize::Large;
        }
        settings
    }

    /// Relit les reglages enregistres, ou prend ceux par defaut.
    pub fn load() -> Self {
        let mut settings = Self::read(&settings_path(), &data_path(""));
        settings.repair();
        settings.language.activate();
        players::choose(settings.player);
        players::finish_erasing(&mut settings);
        settings
    }

    /// `folder` : la ou sont les parties.
    fn read(path: &Path, folder: &Path) -> Self {
        // Regarde avant : illisible, il est mis de cote.
        let known = path.exists();
        match disk::read(path) {
            Some(settings) => return settings,
            None if known => return Self::fresh(on_deck()),
            None => {}
        }
        // Premier lancement.
        let settings = Self {
            welcomed: has_played(folder),
            language: Language::of_system(),
            ..Self::fresh(on_deck())
        };
        // Note tout de suite : d'autres fichiers vont arriver, et s'il ferme le jeu
        // avant d'avoir choisi, on croirait la fois d'apres qu'il a deja joue.
        if let Err(error) = disk::write(path, &settings) {
            eprintln!("Impossible d'enregistrer les reglages : {error}");
        }
        settings
    }

    pub fn store(&self) {
        if let Err(error) = disk::write_later(&settings_path(), self) {
            warn!("Impossible d'enregistrer les reglages : {error}");
        }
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
    settings.store();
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
            .add_systems(Update, learn_names)
            // En dernier, pour voir aussi la fermeture de la fenetre.
            .add_systems(Last, save_settings);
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

    /// Un test qui enregistre ne doit pas toucher a la vraie sauvegarde.
    #[test]
    fn tests_never_touch_the_real_save() {
        let real = data_folder(|name| env::var_os(name).map(PathBuf::from));
        assert!(data_path("").starts_with(env::temp_dir()));
        assert!(real.is_none_or(|real| !data_path("shop.json").starts_with(real)));
    }

    /// Le dossier de Linux suit XDG_DATA_HOME, s'il est bien rempli.
    /// L'ecran de bienvenue : au premier lancement, et apres un reset. Pas pour
    /// qui jouait deja avant qu'il existe.
    #[test]
    fn only_new_players_are_welcomed() {
        let folder = env::temp_dir().join(format!("kitsu_welcome_{}", std::process::id()));
        assert!(!has_played(&folder));
        fs::create_dir_all(&folder).unwrap();
        assert!(!has_played(&folder));
        fs::write(folder.join("save.json"), "{}").unwrap();
        assert!(has_played(&folder));
        fs::remove_dir_all(&folder).unwrap();
        let welcomed = |text: &str| serde_json::from_str::<Settings>(text).unwrap().welcomed;
        assert!(welcomed("{}") && !welcomed(r#"{"welcomed": false}"#));
    }

    /// Il ferme le jeu sur l'ecran de bienvenue : il le retrouve la fois d'apres,
    /// meme si le carnet a deja ete enregistre.
    #[test]
    fn leaving_the_welcome_screen_brings_it_back() {
        let folder = env::temp_dir().join(format!("kitsu_leaving_{}", std::process::id()));
        let path = folder.join("settings.json");
        assert!(!Settings::read(&path, &folder).welcomed);
        fs::write(folder.join("memoir.json"), "{}").unwrap();
        assert!(!Settings::read(&path, &folder).welcomed);
        // Mais qui jouait avant que cet ecran existe ne le voit pas.
        fs::remove_file(&path).unwrap();
        fs::remove_file(path.with_extension("bak")).unwrap();
        assert!(Settings::read(&path, &folder).welcomed);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn each_player_keeps_his_difficulty() {
        let mut settings = Settings {
            difficulty: Difficulty::Hard,
            ..default()
        };
        settings.hand_over(1);
        assert_eq!(settings.difficulty, Difficulty::Medium);
        settings.difficulty = Difficulty::Easy;
        settings.hand_over(0);
        assert_eq!(settings.difficulty, Difficulty::Hard);
        settings.hand_over(1);
        settings.names[1] = "Léo".into();
        settings.reset();
        assert_eq!((settings.player, &*settings.names[1]), (1, "Léo"));
        settings.hand_over(0);
        assert_eq!(settings.difficulty, Difficulty::Hard);
    }

    #[test]
    fn linux_saves_go_to_the_usual_folder() {
        let folder = |xdg: Option<&str>, home: Option<&str>| {
            linux_folder(|name| match name {
                "XDG_DATA_HOME" => xdg.map(PathBuf::from),
                _ => home.map(PathBuf::from),
            })
        };
        let usual = Some(PathBuf::from("/home/kitsu/.local/share/kitsu"));
        assert_eq!(folder(None, Some("/home/kitsu")), usual);
        assert_eq!(folder(Some(""), Some("/home/kitsu")), usual);
        assert_eq!(folder(Some("/data"), None), Some("/data/kitsu".into()));
        assert_eq!(folder(None, None), None);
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
            assert_eq!(settings.binding(GameKey::Right).name, "D");
            let door = if text == "q" { "Z" } else { "W" };
            assert_eq!(settings.binding(GameKey::Enter).name, door);
            settings.binding(GameKey::Left).name.clone()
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
        // R1 lance le feu, L1 fait gober le loup.
        assert_eq!(settings.pad.dash, GamepadButton::RightTrigger2);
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
        assert_eq!(settings.pad.enter, GamepadButton::RightTrigger2);

        // C et L1 servaient deja avant que le loup ne gobe les monstres.
        let old = r#"{"dash":{"code":"KeyC","name":"C"}}"#;
        let mut settings: Settings = serde_json::from_str(old).unwrap();
        settings.pad.dash = GamepadButton::LeftTrigger;
        settings.free_new_keys();
        assert_eq!(settings.dash.code, KeyCode::KeyC);
        assert_eq!(settings.eat.code, KeyCode::KeyE);
        assert_eq!(settings.pad.dash, GamepadButton::LeftTrigger);
        assert_eq!(settings.pad.eat, GamepadButton::West);
    }

    /// Un fichier d'avant les portes sait deja si le clavier est en AZERTY.
    #[test]
    fn the_door_key_is_named_after_the_keyboard() {
        for (left, door) in [("Q", "Z"), ("A", "W")] {
            let old = format!(r#"{{"left":{{"code":"KeyA","name":"{left}"}}}}"#);
            let mut settings: Settings = serde_json::from_str(&old).unwrap();
            settings.repair();
            assert_eq!(settings.binding(GameKey::Enter).name, door);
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

    /// Ce que le joueur a choisi reste, meme sur un Steam Deck.
    #[test]
    fn texts_are_bigger_on_a_steam_deck() {
        assert_eq!(Settings::fresh(false).text_size, TextSize::Normal);
        let mut settings = Settings::fresh(true);
        assert_eq!(settings.text_size, TextSize::Huge);
        assert!(settings.fullscreen);
        settings.text_size = TextSize::Normal;
        let text = serde_json::to_string(&settings).unwrap();
        let again: Settings = serde_json::from_str(&text).unwrap();
        assert_eq!(again.text_size, TextSize::Normal);
    }

    /// Les bruits par ecrit d'avant restent comme ils etaient, et un fichier
    /// incomplet garde les sujets qu'il connait.
    #[test]
    fn subtitles_do_not_break_old_files() {
        let read = |text: &str| serde_json::from_str::<Settings>(text).unwrap();
        let old = read(r#"{"captions":true,"text_size":"large"}"#);
        assert!(old.captions && old.subtitles == Subtitles::Off);
        assert_eq!(old.topics, Topics::default());
        let mut some = read(r#"{"subtitles":"custom","subtitle_topics":{"boss":false}}"#);
        assert_eq!(some.subtitles, Subtitles::Custom);
        assert!(!some.topics.boss && some.topics.dangers);
        some.subtitle_size = TextSize::Huge;
        let again = read(&serde_json::to_string(&some).unwrap());
        assert_eq!(again.topics, some.topics);
        assert_eq!(again.subtitle_size, TextSize::Huge);
    }
}
