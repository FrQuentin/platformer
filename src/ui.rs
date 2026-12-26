//! Images et elements d'interface (panneaux, boutons).

use bevy::prelude::*;

use crate::{gamepad::PAD_ICONS, lang::tr, menu::Action};

/// Un titre dessine, dans les deux langues.
pub struct Title {
    french: Handle<Image>,
    english: Handle<Image>,
}

impl Title {
    pub fn image(&self) -> &Handle<Image> {
        tr(&self.french, &self.english)
    }
}

#[derive(Resource)]
pub struct UiArt {
    pub panel: Handle<Image>,
    pub button: Handle<Image>,
    pub button_selected: Handle<Image>,
    pub title_main: Handle<Image>,
    pub title_won: Title,
    pub title_pause: Handle<Image>,
    pub title_settings: Title,
    pub title_shop: Title,
    pub title_achievements: Title,
    pub title_stats: Title,
    pub title_difficulty: Title,
    pub title_editor: Title,
    pub title_lost: Title,
    pub star_full: Handle<Image>,
    pub star_empty: Handle<Image>,
    pub trophy: Handle<Image>,
    pub coin: Handle<Image>,
    pub medal_full: Handle<Image>,
    pub medal_empty: Handle<Image>,
    pub heart_full: Handle<Image>,
    pub heart_empty: Handle<Image>,
    pub flame_full: Handle<Image>,
    /// Sur la barre d'avancement.
    pub progress_hero: Handle<Image>,
    pub progress_flag: Handle<Image>,
    pub progress_boss: Handle<Image>,
    pub flame_empty: Handle<Image>,
    pub clock: Handle<Image>,
    pub digits: Handle<Image>,
    /// Boutons de manette (voir gamepad.rs).
    pub pad_buttons: Handle<Image>,
    pub pad_layout: Handle<TextureAtlasLayout>,
    /// Boutons de l'editeur (voir `icon` dans editor.rs).
    pub editor_icons: Handle<Image>,
    pub editor_layout: Handle<TextureAtlasLayout>,
}

/// Le nombre d'icones dans editor_icons.png.
pub const EDITOR_ICONS: u32 = 77;

// FromWorld : les images doivent etre pretes avant le premier menu,
// qui s'affiche avant les systemes Startup.
impl FromWorld for UiArt {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        let title = |name: &str| Title {
            french: assets.load(format!("ui/title_{name}.png")),
            english: assets.load(format!("ui/title_{name}_en.png")),
        };
        Self {
            panel: assets.load("ui/panel.png"),
            button: assets.load("ui/button.png"),
            button_selected: assets.load("ui/button_selected.png"),
            title_main: assets.load("ui/title_main.png"),
            title_won: title("won"),
            title_pause: assets.load("ui/title_pause.png"),
            title_settings: title("settings"),
            title_shop: title("shop"),
            title_achievements: title("achievements"),
            title_stats: title("stats"),
            title_difficulty: title("difficulty"),
            title_editor: title("editor"),
            title_lost: title("lost"),
            star_full: assets.load("ui/star_full.png"),
            star_empty: assets.load("ui/star_empty.png"),
            trophy: assets.load("ui/trophy.png"),
            coin: assets.load("ui/coin.png"),
            medal_full: assets.load("ui/medal_full.png"),
            medal_empty: assets.load("ui/medal_empty.png"),
            heart_full: assets.load("ui/heart_full.png"),
            heart_empty: assets.load("ui/heart_empty.png"),
            flame_full: assets.load("ui/flame_full.png"),
            progress_hero: assets.load("ui/progress_hero.png"),
            progress_flag: assets.load("ui/progress_flag.png"),
            progress_boss: assets.load("ui/progress_boss.png"),
            flame_empty: assets.load("ui/flame_empty.png"),
            clock: assets.load("ui/clock.png"),
            digits: assets.load("ui/digits.png"),
            pad_buttons: assets.load("ui/pad_buttons.png"),
            pad_layout: assets.add(TextureAtlasLayout::from_grid(
                UVec2::splat(32),
                PAD_ICONS as u32,
                2,
                None,
                None,
            )),
            editor_icons: assets.load("ui/editor_icons.png"),
            editor_layout: assets.add(TextureAtlasLayout::from_grid(
                UVec2::splat(12),
                EDITOR_ICONS,
                1,
                // Un pixel transparent autour de chacune.
                Some(UVec2::splat(2)),
                Some(UVec2::ONE),
            )),
        }
    }
}

/// Image etirable : les coins (12 px) gardent leur taille.
pub fn framed(image: Handle<Image>) -> ImageNode {
    ImageNode {
        image,
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(12.0),
            ..default()
        }),
        ..default()
    }
}

/// Tailles de texte. La police est dessinee sur une grille : a ces tailles,
/// ses pixels tombent juste sur ceux de l'ecran.
pub const SMALL: f32 = 2.0 * FONT_PIXEL;
pub const MEDIUM: f32 = 3.0 * FONT_PIXEL;
/// Les boutons des menus.
pub const BIG: f32 = 4.0 * FONT_PIXEL;
pub const LARGE: f32 = 6.0 * FONT_PIXEL;
/// Taille de police pour laquelle un pixel de lettre fait un demi-pixel, soit
/// un vrai pixel sur un ecran Retina (Jersey 10 : 1400 unites, pixels de 75).
const FONT_PIXEL: f32 = 1400.0 / 75.0 / 2.0;

/// Remplace la police par defaut de Bevy : tous les textes l'utilisent.
pub struct FontPlugin;

impl Plugin for FontPlugin {
    fn build(&self, app: &mut App) {
        let font = include_bytes!("../assets/fonts/Jersey10-Regular.ttf");
        app.world_mut()
            .resource_mut::<Assets<Font>>()
            .insert(AssetId::default(), Font::from_bytes(font.to_vec()))
            .expect("la police par defaut est remplacable");
    }
}

// `use<>` : le bundle n'emprunte pas `text`.
pub fn label(text: &str, size: f32, color: Color) -> impl Bundle + use<> {
    (
        Text::new(text),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

#[derive(Component)]
pub struct MenuButton {
    pub index: usize,
    pub action: Action,
}

/// Un bouton sans texte : on lui ajoute son contenu ensuite.
pub fn button(art: &UiArt, index: usize, action: Action, size: Vec2) -> impl Bundle + use<> {
    (
        MenuButton { index, action },
        framed(art.button.clone()),
        Node {
            width: Val::Px(size.x),
            height: Val::Px(size.y),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
    )
}
