//! Reglages : affichage, son, clavier, manette, sauvegarde et ecran.

use std::{env, fs, path::PathBuf};

use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
    window::{MonitorSelection, PresentMode, WindowMode},
};
use serde::{Deserialize, Serialize};

use crate::{
    display::next_resolution,
    gamepad::{Hint, Pad, button_name},
    lang::{Language, tr},
    menu::{Action, AppState, Hovered, Selection, spawn_screen},
    ui::{MEDIUM, UiArt, button, framed, label},
};

#[derive(Clone, Copy, PartialEq)]
pub enum GameKey {
    Left,
    Right,
    Jump,
}

impl Binding {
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
    Pause,
}

/// Un reglage qu'on change avec gauche / droite.
#[derive(Clone, Copy, PartialEq)]
pub enum Field {
    Language,
    Fullscreen,
    Resolution,
    Vsync,
    Fps,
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
    pub pause: GamepadButton,
}

impl Default for PadBindings {
    fn default() -> Self {
        Self {
            left: GamepadButton::DPadLeft,
            right: GamepadButton::DPadRight,
            jump: GamepadButton::South,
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
            PadKey::Pause => &mut self.pause,
        }
    }

    fn get(&self, key: PadKey) -> GamepadButton {
        *self.clone().get_mut(key)
    }

    /// Comme au clavier : un bouton deja pris est echange.
    fn rebind(&mut self, key: PadKey, new: GamepadButton) {
        let old = self.get(key);
        for other in [PadKey::Left, PadKey::Right, PadKey::Jump, PadKey::Pause] {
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
    pub language: Language,
    pub fullscreen: bool,
    /// Taille de la fenetre (sans effet en plein ecran).
    pub resolution: [u32; 2],
    pub vsync: bool,
    pub show_fps: bool,
    /// Volumes de 0 a 10.
    pub music: u8,
    pub sfx: u8,
    left: Binding,
    right: Binding,
    jump: Binding,
    pub pad: PadBindings,
}

impl Default for Settings {
    fn default() -> Self {
        let binding = |code, name: &str| Binding {
            code,
            name: name.to_string(),
        };
        Self {
            language: Language::default(),
            fullscreen: false,
            resolution: [1280, 720],
            vsync: true,
            show_fps: false,
            music: 4,
            sfx: 7,
            // KeyA est la touche marquee Q en AZERTY.
            left: binding(KeyCode::KeyA, "Q"),
            right: binding(KeyCode::KeyD, "D"),
            jump: binding(KeyCode::Space, "Espace"),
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
        }
    }

    fn binding_mut(&mut self, key: GameKey) -> &mut Binding {
        match key {
            GameKey::Left => &mut self.left,
            GameKey::Right => &mut self.right,
            GameKey::Jump => &mut self.jump,
        }
    }

    /// Les touches d'une action : celle choisie, plus la fleche habituelle
    /// tant qu'elle n'a pas ete attribuee a une action.
    pub fn keys(&self, key: GameKey) -> [KeyCode; 2] {
        let chosen = self.binding(key).code;
        let arrow = match key {
            GameKey::Left => KeyCode::ArrowLeft,
            GameKey::Right => KeyCode::ArrowRight,
            GameKey::Jump => KeyCode::ArrowUp,
        };
        let taken = [&self.left, &self.right, &self.jump]
            .iter()
            .any(|binding| binding.code == arrow);
        [chosen, if taken { chosen } else { arrow }]
    }

    /// Attribue une touche. Si elle servait deja, les deux actions echangent.
    fn rebind(&mut self, key: GameKey, new: Binding) {
        let old = self.binding(key).clone();
        for other in [GameKey::Left, GameKey::Right, GameKey::Jump] {
            if other != key && self.binding(other).code == new.code {
                *self.binding_mut(other) = old.clone();
            }
        }
        *self.binding_mut(key) = new;
    }

    /// `screen` : taille du plus grand ecran, pour la resolution.
    pub fn adjust(&mut self, field: Field, step: i8, screen: Vec2) {
        let volume = |level: u8| level.saturating_add_signed(step).min(10);
        match field {
            Field::Language => {
                self.language = self.language.other();
                self.language.activate();
            }
            Field::Fullscreen => self.fullscreen = !self.fullscreen,
            Field::Resolution if self.fullscreen => {}
            Field::Resolution => self.resolution = next_resolution(self.resolution, step, screen),
            Field::Vsync => self.vsync = !self.vsync,
            Field::Fps => self.show_fps = !self.show_fps,
            Field::Music => self.music = volume(self.music),
            Field::Sfx => self.sfx = volume(self.sfx),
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
pub fn data_path(file: &str) -> PathBuf {
    match env::var_os("HOME") {
        Some(home) => PathBuf::from(home)
            .join("Library/Application Support/Platformer")
            .join(file),
        None => PathBuf::from(file),
    }
}

impl Settings {
    /// Relit les reglages enregistres, ou prend ceux par defaut.
    pub fn load() -> Self {
        let Ok(text) = fs::read_to_string(data_path("settings.json")) else {
            return Self::default(); // premier lancement
        };
        let mut settings: Self = serde_json::from_str(&text).unwrap_or_else(|error| {
            // Lus avant la creation de la fenetre : `warn!` ne marche pas encore.
            eprintln!("Reglages illisibles, valeurs par defaut : {error}");
            Self::default()
        });
        // Le fichier a pu etre modifie a la main.
        settings.music = settings.music.min(10);
        settings.sfx = settings.sfx.min(10);
        settings.language.activate();
        settings.resolution = settings.resolution.map(|side| side.clamp(360, 7680));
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

/// Enregistre a chaque changement.
fn save_settings(settings: Res<Settings>) {
    // `is_added` : ne pas reecrire le fichier qu'on vient de lire.
    if settings.is_changed()
        && !settings.is_added()
        && let Err(error) = settings.save()
    {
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
                (show_page, update_captions)
                    .chain()
                    .run_if(in_state(AppState::Settings)),
            )
            // Apres les menus, qui modifient les reglages pendant Update.
            .add_systems(PostUpdate, save_settings);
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

/// Le nom affiche, d'apres la disposition du clavier (AZERTY, QWERTY...).
fn key_name(event: &KeyboardInput) -> String {
    match &event.logical_key {
        // La police ne connait que l'alphabet latin, accents compris.
        Key::Character(text) if text.chars().all(|c| c < '\u{180}') => text.to_uppercase(),
        _ => format!("{:?}", event.key_code),
    }
}

fn caption_text(caption: Caption, settings: &Settings, rebinding: &Rebinding, pad: &Pad) -> String {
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
                Field::Language => tr("Langue : français", "Language: English").into(),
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
                Field::Music => format!("{} {}%", tr("Musique :", "Music:"), settings.music * 10),
                Field::Sfx => format!("{} {}%", tr("Bruitages :", "Sounds:"), settings.sfx * 10),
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
            };
            (action, settings.binding(key).label())
        }
        Target::Pad(key) => {
            let action = match key {
                PadKey::Left => tr("Gauche", "Left"),
                PadKey::Right => tr("Droite", "Right"),
                PadKey::Jump => tr("Sauter", "Jump"),
                PadKey::Pause => "Pause",
            };
            (action, button_name(settings.pad.get(key), pad.playstation))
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

const ROW: Vec2 = Vec2::new(360.0, 44.0);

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
            let reset = tr("Tout par défaut", "Reset all");
            text_row(panel, art, 5, reset, Action::ResetSettings);
            text_row(panel, art, 6, tr("Retour", "Back"), Action::Back);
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
            field_row(panel, art, 0, Field::Music);
            field_row(panel, art, 1, Field::Sfx);
            text_row(panel, art, 2, tr("Retour", "Back"), Action::Back);
            Hint {
                keyboard: tr("Gauche / droite pour changer", "Left / right to change"),
                pad: tr("Gauche / droite pour changer", "Left / right to change"),
            }
        }
        Page::Keyboard => {
            subtitle(panel, page.name());
            let keys = [GameKey::Left, GameKey::Right, GameKey::Jump];
            for (index, key) in keys.into_iter().enumerate() {
                rebind_row(panel, art, index, Target::Key(key));
            }
            text_row(panel, art, 3, tr("Retour", "Back"), Action::Back);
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
            let keys = [PadKey::Left, PadKey::Right, PadKey::Jump, PadKey::Pause];
            for (index, key) in keys.into_iter().enumerate() {
                rebind_row(panel, art, index, Target::Pad(key));
            }
            text_row(panel, art, 4, tr("Retour", "Back"), Action::Back);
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
    add_row(panel, art, index, action, ROW).insert(children![label(text, MEDIUM, INK)]);
}

fn rebind_row(panel: &mut ChildSpawnerCommands, art: &UiArt, index: usize, target: Target) {
    add_row(panel, art, index, Action::Rebind(target), ROW)
        .insert(children![(label("", MEDIUM, INK), Caption::Rebind(target))]);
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
    let mut row = panel.spawn(button(art, index, action, size));
    row.observe(
        move |_: On<PointerOver>, mut hovered: MessageWriter<Hovered>| {
            hovered.write(Hovered(index));
        },
    )
    .observe(
        move |_: On<PointerClick>, mut actions: MessageWriter<Action>| {
            actions.write(action);
        },
    );
    row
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
            add_row(row, art, index, Action::Adjust(field, 1), ROW)
                .insert(children![(label("", MEDIUM, INK), Caption::Field(field))]);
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

/// Ecrit (et remet a jour) les textes qui affichent un reglage.
fn update_captions(
    settings: Res<Settings>,
    rebinding: Res<Rebinding>,
    pad: Res<Pad>,
    mut captions: Query<(&Caption, &mut Text)>,
) {
    for (&caption, mut text) in &mut captions {
        let wanted = caption_text(caption, &settings, &rebinding, &pad);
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
    use super::*;

    #[test]
    fn pad_buttons_are_swapped() {
        let mut pad = PadBindings::default();
        pad.rebind(PadKey::Jump, GamepadButton::West);
        assert_eq!(pad.jump, GamepadButton::West);
        pad.rebind(PadKey::Pause, GamepadButton::West);
        assert_eq!(pad.pause, GamepadButton::West);
        assert_eq!(pad.jump, GamepadButton::Start);
    }

    /// Un fichier d'avant les nouvelles options garde ses valeurs.
    #[test]
    fn old_files_still_load() {
        let old = r#"{"music":2,"sfx":3,"jump":{"code":"KeyJ","name":"J"}}"#;
        let settings: Settings = serde_json::from_str(old).unwrap();
        assert_eq!((settings.music, settings.sfx), (2, 3));
        assert!(settings.jump.code == KeyCode::KeyJ);
        assert_eq!(settings.resolution, [1280, 720]);
        // Et les boutons de manette survivent a l'enregistrement.
        let mut settings = settings;
        settings
            .pad
            .rebind(PadKey::Jump, GamepadButton::RightTrigger2);
        let text = serde_json::to_string(&settings).unwrap();
        let again: Settings = serde_json::from_str(&text).unwrap();
        assert_eq!(again.pad.jump, GamepadButton::RightTrigger2);
    }
}
