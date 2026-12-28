//! Les touches du clavier et la souris, dessinees comme les boutons de manette
//! (voir generate_pad.py). La touche est vide et s'etire : on y ecrit ce qui est
//! grave sur celle du joueur, donc toutes ont leur image.

use bevy::{prelude::*, ui::UiSystems};

use crate::{
    lang::tr,
    ui::{MEDIUM, SMALL, UiArt, framed, label},
};

/// Nombre de signes dans `key_signs.png`, et d'images dans `mouse.png`.
pub const SIGNS: usize = 9;
pub const DEVICES: usize = 4;
/// Comme une icone de manette.
const SIZE: f32 = 32.0;

/// Une touche : un signe, un mot, ou les deux.
#[derive(Clone, PartialEq, Debug)]
pub struct Cap {
    sign: Option<usize>,
    text: String,
}

impl Cap {
    pub fn new(code: KeyCode, name: &str) -> Self {
        let text = match code {
            // Leur signe suffit.
            KeyCode::ArrowLeft | KeyCode::ArrowRight | KeyCode::ArrowUp | KeyCode::ArrowDown => "",
            _ => key_label(code).unwrap_or(name),
        };
        Self {
            sign: sign(code),
            text: text.into(),
        }
    }

    /// Une touche des menus : elle porte toujours le meme nom.
    pub fn key(code: KeyCode) -> Self {
        Self::new(code, "")
    }

    /// Une touche ou l'on ecrit ce qu'on veut.
    pub fn text(text: &str) -> Self {
        Self {
            sign: None,
            text: text.into(),
        }
    }
}

/// Sa place dans `key_signs.png`.
fn sign(code: KeyCode) -> Option<usize> {
    Some(match code {
        KeyCode::ArrowLeft => 0,
        KeyCode::ArrowRight => 1,
        KeyCode::ArrowUp => 2,
        KeyCode::ArrowDown => 3,
        KeyCode::Enter | KeyCode::NumpadEnter => 4,
        KeyCode::ShiftLeft | KeyCode::ShiftRight | KeyCode::CapsLock => 5,
        KeyCode::Tab => 6,
        KeyCode::Backspace => 7,
        KeyCode::Space => 8,
        _ => return None,
    })
}

/// Les touches sans caractere, et celles du pave numerique, ont un nom dans
/// chaque langue.
fn key_label(code: KeyCode) -> Option<&'static str> {
    use KeyCode::*;
    let mac = cfg!(target_os = "macos");
    Some(match code {
        Space => tr("Espace", "Space"),
        ShiftLeft => tr("Maj gauche", "Left Shift"),
        ShiftRight => tr("Maj droite", "Right Shift"),
        ControlLeft => tr("Ctrl gauche", "Left Ctrl"),
        ControlRight => tr("Ctrl droite", "Right Ctrl"),
        AltLeft => tr("Alt gauche", "Left Alt"),
        AltRight if mac => tr("Alt droite", "Right Alt"),
        AltRight => tr("Alt Gr", "Right Alt"),
        SuperLeft if mac => tr("Cmd gauche", "Left Cmd"),
        SuperRight if mac => tr("Cmd droite", "Right Cmd"),
        SuperLeft | SuperRight if cfg!(windows) => "Windows",
        SuperLeft | SuperRight => "Super",
        Enter => tr("Entrée", "Enter"),
        Escape => tr("Échap", "Esc"),
        Tab => "Tab",
        Backspace => tr("Effacer", "Backspace"),
        CapsLock => tr("Verr. maj", "Caps Lock"),
        Delete => tr("Suppr", "Delete"),
        Insert => tr("Inser", "Insert"),
        Home => tr("Début", "Home"),
        End => tr("Fin", "End"),
        PageUp => tr("Page haut", "Page Up"),
        PageDown => tr("Page bas", "Page Down"),
        ContextMenu => "Menu",
        Numpad0 => "Num 0",
        Numpad1 => "Num 1",
        Numpad2 => "Num 2",
        Numpad3 => "Num 3",
        Numpad4 => "Num 4",
        Numpad5 => "Num 5",
        Numpad6 => "Num 6",
        Numpad7 => "Num 7",
        Numpad8 => "Num 8",
        Numpad9 => "Num 9",
        NumpadAdd => "Num +",
        NumpadSubtract => "Num -",
        NumpadMultiply => "Num *",
        NumpadDivide => "Num /",
        NumpadDecimal => "Num .",
        NumpadEnter => tr("Num Entrée", "Num Enter"),
        _ => return None,
    })
}

/// La touche affichee. Vide (`None`), elle ne prend pas de place.
#[derive(Component, Clone, PartialEq)]
pub struct KeyCap(pub Option<Cap>);

pub fn key_cap(art: &UiArt, cap: Option<Cap>) -> impl Bundle + use<> {
    (
        KeyCap(cap),
        ImageNode {
            // Sous la marge aussi.
            visual_box: VisualBox::PaddingBox,
            ..framed(art.keycap.clone())
        },
        Node {
            min_width: Val::Px(SIZE),
            height: Val::Px(SIZE),
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(6.0),
            // En bas, on voit la tranche de la touche.
            padding: UiRect::new(Val::Px(8.0), Val::Px(8.0), Val::Px(0.0), Val::Px(3.0)),
            ..default()
        },
        Pickable::IGNORE,
    )
}

/// Les outils du joueur, dans l'ordre de `mouse.png`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Device {
    /// Les quatre fleches du clavier.
    Arrows,
    LeftClick,
    RightClick,
    Wheel,
}

pub fn device_icon(art: &UiArt, device: Device) -> impl Bundle + use<> {
    (
        ImageNode::from_atlas_image(
            art.mouse.clone(),
            TextureAtlas {
                layout: art.mouse_layout.clone(),
                index: device as usize,
            },
        ),
        Node {
            width: Val::Px(SIZE),
            height: Val::Px(SIZE),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
    )
}

pub struct KeycapPlugin;

impl Plugin for KeycapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, engrave.before(UiSystems::Prepare));
    }
}

/// Grave ce qu'il faut sur les touches qui viennent de changer.
fn engrave(
    mut commands: Commands,
    art: Res<UiArt>,
    mut caps: Query<(Entity, &KeyCap, &mut Node), Changed<KeyCap>>,
) {
    for (entity, cap, mut node) in &mut caps {
        node.display = if cap.0.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        let mut key = commands.entity(entity);
        key.despawn_children();
        let Some(cap) = &cap.0 else { continue };
        key.with_children(|key| {
            if let Some(index) = cap.sign {
                key.spawn((
                    ImageNode::from_atlas_image(
                        art.key_signs.clone(),
                        TextureAtlas {
                            layout: art.key_layout.clone(),
                            index,
                        },
                    ),
                    Node {
                        width: Val::Px(16.0),
                        height: Val::Px(16.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            }
            if !cap.text.is_empty() {
                // Une lettre seule est plus grosse, comme sur un vrai clavier.
                let alone = cap.sign.is_none() && cap.text.chars().count() == 1;
                let size = if alone { MEDIUM } else { SMALL };
                key.spawn((
                    label(&cap.text, size, Color::WHITE),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_says_something() {
        for code in [
            KeyCode::ArrowUp,
            KeyCode::Space,
            KeyCode::CapsLock,
            KeyCode::Numpad4,
            KeyCode::Escape,
        ] {
            let cap = Cap::key(code);
            assert!(cap.sign.is_some() || !cap.text.is_empty(), "{code:?}");
        }
        assert!(Cap::key(KeyCode::ArrowUp).text.is_empty());
        // Une lettre garde le nom du clavier, meme en AZERTY.
        assert_eq!(Cap::new(KeyCode::KeyA, "Q"), Cap::text("Q"));
        assert_eq!(Cap::new(KeyCode::F5, "F5"), Cap::text("F5"));
    }

    /// Une nouvelle image : relancer generate_pad.py.
    #[test]
    fn signs_and_tools_fill_their_images() {
        let width = |png: &[u8]| u32::from_be_bytes(png[16..20].try_into().unwrap());
        let signs = include_bytes!("../assets/ui/key_signs.png");
        assert_eq!(width(signs), 16 * SIGNS as u32);
        assert_eq!(sign(KeyCode::Space), Some(SIGNS - 1));
        let tools = include_bytes!("../assets/ui/mouse.png");
        assert_eq!(width(tools), 32 * DEVICES as u32);
        assert_eq!(Device::Wheel as usize, DEVICES - 1);
    }
}
