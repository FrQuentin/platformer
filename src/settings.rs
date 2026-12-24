//! Reglages : volumes, touches, sauvegarde et ecran.

use std::{env, fs, path::PathBuf};

use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
};
use serde::{Deserialize, Serialize};

use crate::{
    gamepad::{Hint, Pad},
    menu::{Action, AppState, Hovered, spawn_screen},
    ui::{MenuButton, UiArt, button, framed, label},
};

#[derive(Clone, Copy, PartialEq)]
pub enum GameKey {
    Left,
    Right,
    Jump,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Channel {
    Music,
    Sfx,
}

/// Une touche : sa position physique, et le nom ecrit dessus sur ton clavier.
#[derive(Clone, Serialize, Deserialize)]
pub struct Binding {
    pub code: KeyCode,
    pub name: String,
}

#[derive(Resource, Serialize, Deserialize)]
// Une valeur absente du fichier prend sa valeur par defaut.
#[serde(default)]
pub struct Settings {
    /// Volumes de 0 a 10.
    pub music: u8,
    pub sfx: u8,
    left: Binding,
    right: Binding,
    jump: Binding,
}

impl Default for Settings {
    fn default() -> Self {
        let binding = |code, name: &str| Binding {
            code,
            name: name.to_string(),
        };
        Self {
            music: 4,
            sfx: 7,
            // KeyA est la touche marquee Q en AZERTY.
            left: binding(KeyCode::KeyA, "Q"),
            right: binding(KeyCode::KeyD, "D"),
            jump: binding(KeyCode::Space, "Espace"),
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

    pub fn change_volume(&mut self, channel: Channel, step: i8) {
        let volume = match channel {
            Channel::Music => &mut self.music,
            Channel::Sfx => &mut self.sfx,
        };
        *volume = volume.saturating_add_signed(step).min(10);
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
    fn load() -> Self {
        let Ok(text) = fs::read_to_string(data_path("settings.json")) else {
            return Self::default(); // premier lancement
        };
        let mut settings: Self = serde_json::from_str(&text).unwrap_or_else(|error| {
            warn!("Reglages illisibles, valeurs par defaut : {error}");
            Self::default()
        });
        // Le fichier a pu etre modifie a la main.
        settings.music = settings.music.min(10);
        settings.sfx = settings.sfx.min(10);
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

/// L'action qui attend une nouvelle touche.
#[derive(Resource, Default)]
pub struct Rebinding {
    pub target: Option<GameKey>,
    /// Vrai pendant l'image ou la touche est choisie, pour que les menus
    /// ne reagissent pas a cette meme touche.
    pub just_finished: bool,
}

/// Le texte d'un bouton de l'ecran des reglages.
#[derive(Component, Clone, Copy)]
enum Caption {
    Volume(Channel),
    Key(GameKey),
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Settings::load())
            .init_resource::<Rebinding>()
            .add_systems(OnEnter(AppState::Settings), spawn_settings_menu)
            .add_systems(OnExit(AppState::Settings), cancel_rebinding)
            .add_systems(Update, update_captions.run_if(in_state(AppState::Settings)))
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
    // Rond ou B annule aussi.
    if pad.back {
        rebinding.target = None;
        rebinding.just_finished = true;
        return;
    }
    let Some(event) = events.read().find(|e| e.state.is_pressed() && !e.repeat) else {
        return;
    };
    // Echap annule.
    if event.key_code != KeyCode::Escape {
        let binding = Binding {
            code: event.key_code,
            name: key_name(event),
        };
        settings.rebind(target, binding);
    }
    rebinding.target = None;
    rebinding.just_finished = true;
}

/// Le nom affiche, d'apres la disposition du clavier (AZERTY, QWERTY...).
fn key_name(event: &KeyboardInput) -> String {
    match &event.logical_key {
        // La police par defaut n'a pas les caracteres accentues.
        Key::Character(text) if text.is_ascii() => text.to_uppercase(),
        Key::Space => "Espace".into(),
        Key::Shift => "Maj".into(),
        Key::ArrowLeft => "Fleche gauche".into(),
        Key::ArrowRight => "Fleche droite".into(),
        Key::ArrowUp => "Fleche haut".into(),
        Key::ArrowDown => "Fleche bas".into(),
        _ => format!("{:?}", event.key_code),
    }
}

fn caption_text(caption: Caption, settings: &Settings, rebinding: &Rebinding) -> String {
    match caption {
        Caption::Volume(Channel::Music) => format!("Musique : {} %", settings.music * 10),
        Caption::Volume(Channel::Sfx) => format!("Bruitages : {} %", settings.sfx * 10),
        Caption::Key(key) => {
            let action = match key {
                GameKey::Left => "Gauche",
                GameKey::Right => "Droite",
                GameKey::Jump => "Sauter",
            };
            if rebinding.target == Some(key) {
                format!("{action} : appuie...")
            } else {
                format!("{action} : {}", settings.binding(key).name)
            }
        }
    }
}

const ROW: Vec2 = Vec2::new(360.0, 44.0);

fn spawn_settings_menu(mut commands: Commands, art: Res<UiArt>) {
    spawn_screen(
        &mut commands,
        &art,
        AppState::Settings,
        &art.title_settings,
        |panel| {
            volume_row(panel, &art, 0, Channel::Music);
            volume_row(panel, &art, 1, Channel::Sfx);
            for (index, key) in [(2, GameKey::Left), (3, GameKey::Right), (4, GameKey::Jump)] {
                add_row(panel, &art, index, Action::Rebind(key), ROW).insert(Caption::Key(key));
            }
            add_row(panel, &art, 5, Action::ResetSettings, ROW).insert(children![label(
                "Par defaut",
                22.0,
                INK
            )]);
            add_row(panel, &art, 6, Action::Back, ROW)
                .insert(children![label("Retour", 22.0, INK)]);
            let hint = Hint {
                keyboard: "Gauche / droite : volume. Les fleches restent actives.",
                pad: "Manette : stick, A ou Croix = sauter, Start = pause",
            };
            let color = Color::srgb(0.75, 0.70, 0.85);
            panel.spawn((label(hint.keyboard, 16.0, color), hint));
        },
    );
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

/// Une ligne [-] Volume [+].
fn volume_row(panel: &mut ChildSpawnerCommands, art: &UiArt, index: usize, channel: Channel) {
    panel
        .spawn(Node {
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|row| {
            side_button(row, art, "-", Action::Volume(channel, -1));
            add_row(row, art, index, Action::Volume(channel, 1), ROW)
                .insert(Caption::Volume(channel));
            side_button(row, art, "+", Action::Volume(channel, 1));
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
        children![label(text, 24.0, INK)],
    ))
    .observe(
        move |_: On<PointerClick>, mut actions: MessageWriter<Action>| {
            actions.write(action);
        },
    );
}

/// Ecrit (et remet a jour) le texte des boutons qui affichent un reglage.
fn update_captions(
    mut commands: Commands,
    settings: Res<Settings>,
    rebinding: Res<Rebinding>,
    buttons: Query<(Entity, &Caption), With<MenuButton>>,
    new: Query<(), Added<Caption>>,
) {
    if !settings.is_changed() && !rebinding.is_changed() && new.is_empty() {
        return;
    }
    for (entity, &caption) in &buttons {
        let text = caption_text(caption, &settings, &rebinding);
        commands
            .entity(entity)
            .despawn_related::<Children>()
            .with_child(label(&text, 22.0, INK));
    }
}

fn cancel_rebinding(mut rebinding: ResMut<Rebinding>) {
    rebinding.target = None;
}
