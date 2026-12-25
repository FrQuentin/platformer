//! Chargement des images et animation.

use bevy::prelude::*;

use crate::{
    geyser, hazard,
    hero::{effect_layout, pose},
    pet,
    physics::TILE,
    shop,
};

/// Une bande d'images de 16x16 et son decoupage.
pub struct Sheet {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
}

impl Sheet {
    pub fn sprite(&self, index: usize) -> Sprite {
        let atlas = TextureAtlas {
            layout: self.layout.clone(),
            index,
        };
        Sprite {
            // Les images de 16 px sont affichees en 32 px.
            custom_size: Some(Vec2::splat(TILE)),
            ..Sprite::from_atlas_image(self.image.clone(), atlas)
        }
    }
}

#[derive(Resource)]
pub struct Art {
    /// Voir `pose` dans hero.rs.
    pub hero: Sheet,
    /// Flammes, bulles... autour du heros.
    pub effects: Sheet,
    /// La gelee de l'ecran titre.
    pub slime: Sheet,
    pub coin: Sheet,
    pub tiles: Sheet,
    pub flag: Sheet,
    pub fireball: Sheet,
    /// Les ennemis de tous les mondes (voir `foe`).
    pub foes: Sheet,
    /// Sols des dimensions (voir `Theme::ground`).
    pub grounds: Sheet,
    /// Pieges et bonus (voir `object`).
    pub objects: Sheet,
    /// Un ressort au repos, puis pendant son rebond (voir `Spring`).
    pub springs: Sheet,
    /// Les compagnons (voir pet.rs).
    pub pets: Sheet,
    /// Le geyser de sable, et celui des baleines (voir geyser.rs).
    pub geyser: Sheet,
    /// Flocons, bulles, braises, sable et feuilles (voir particles.rs).
    pub particles: Sheet,
    /// Le grand cactus du desert.
    pub cactus: Sprite,
    /// Les grands decors de l'ile et du bateau.
    pub palm: Sprite,
    pub mast: Sprite,
    /// Voir `whale_movement` et `Gun` dans hazard.rs.
    pub whale: Sheet,
    pub cannon: Sheet,
}

/// Les cases de objects.png, dans l'ordre de generate_worlds.py.
pub mod object {
    pub const MOVING: usize = 0;
    pub const CRUMBLE: usize = 1;
    pub const BLINK: usize = 2; // deux couleurs
    pub const ICE: usize = 4;
    pub const BELT: usize = 6; // deux images
    pub const SAW: usize = 8;
    pub const CRUSHER: usize = 10;
    pub const METEOR: usize = 11;
    pub const GHOST: usize = 13;
    pub const JELLY: usize = 15;
    pub const EMITTER: usize = 17;
    pub const BEAM: usize = 18;
    pub const PORTAL_IN: usize = 19;
    pub const PORTAL_OUT: usize = 21;
    pub const HEART: usize = 23;
    pub const STAR: usize = 24;
    pub const WINGS: usize = 25;
    pub const SHIELD: usize = 26;
    pub const GEM: usize = 27;
    pub const CHECKPOINT: usize = 28; // eteint, puis allume
    pub const BUBBLE: usize = 30;
    pub const CACTUS: usize = 31;
    pub const FLAME: usize = 32; // deux images
    pub const SEA: usize = 34; // deux images
    pub const SEA_BODY: usize = 36;
    // 37 : le canon des mini images (en jeu, c'est cannon.png).
    pub const CANNONBALL: usize = 38;
    pub const SHELL: usize = 39; // deux images
    pub const CRATE: usize = 41;
}

/// foes.png : une ligne par monde (voir `Kind::first_image` dans enemy.rs),
/// puis une ligne avec le reste.
pub mod foe {
    use crate::level::Theme;

    /// Les images par ennemi : quatre pour bouger, l'elan (ou le contrecoup),
    /// puis ecrase.
    pub const FRAMES: usize = 6;
    pub const EFFORT: usize = 4;
    pub const FLAT: usize = 5;
    pub const COLUMNS: usize = 6 * FRAMES;
    pub const ROWS: usize = Theme::Pirate as usize + 2;
    pub const SEED: usize = (ROWS - 1) * COLUMNS;
    pub const PENGUIN_SLIDE: usize = SEED + 1;
}

pub fn load_art(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let effects = Sheet {
        image: assets.load("effects.png"),
        layout: layouts.add(effect_layout()),
    };
    let springs = Sheet {
        image: assets.load("springs.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(16, 32),
            5,
            1,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let pets = Sheet {
        image: assets.load("pets.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(16),
            pet::FRAMES as u32,
            shop::COLUMNS as u32,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let geyser = Sheet {
        image: assets.load("geyser.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(24, 16),
            geyser::COLUMNS as u32,
            2,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let particles = Sheet {
        image: assets.load("particles.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(8),
            10,
            1,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let foes = Sheet {
        image: assets.load("foes.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(16),
            foe::COLUMNS as u32,
            foe::ROWS as u32,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let mut strip = |path: &'static str, size: UVec2, frames: usize| Sheet {
        image: assets.load(path),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            size,
            frames as u32,
            1,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let whale = strip("whale.png", UVec2::new(56, 26), hazard::WHALE_FRAMES);
    let cannon = strip("cannon.png", UVec2::new(40, 16), hazard::GUN_FRAMES);
    // `border` : marge autour de chaque case dans l'image.
    let mut grid = |path: &'static str, frames: u32, border: u32| Sheet {
        image: assets.load(path),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(16),
            frames,
            1,
            Some(UVec2::splat(border * 2)),
            Some(UVec2::splat(border)),
        )),
    };
    let tiles = grid("tiles.png", 16, 1);
    let grounds = grid("grounds.png", 24, 1);
    let objects = grid("objects.png", 42, 1);
    let mut sheet = |path, frames| grid(path, frames, 0);
    commands.insert_resource(Art {
        hero: sheet("hero.png", pose::COUNT as u32),
        effects,
        slime: sheet("slime.png", 3),
        coin: sheet("coin.png", 4),
        tiles,
        flag: sheet("flag.png", 2),
        fireball: sheet("fireball.png", 2),
        foes,
        grounds,
        objects,
        springs,
        pets,
        geyser,
        particles,
        cactus: Sprite::from_image(assets.load("cactus.png")),
        palm: Sprite::from_image(assets.load("palm.png")),
        mast: Sprite::from_image(assets.load("mast.png")),
        whale,
        cannon,
    });
}

/// Fait defiler en boucle les images `first..first + frames`.
#[derive(Component)]
pub struct Animated {
    pub first: usize,
    pub frames: usize,
    pub fps: f32,
}

pub fn animate(time: Res<Time>, mut sprites: Query<(&Animated, &mut Sprite)>) {
    for (animation, mut sprite) in &mut sprites {
        let frame = (time.elapsed_secs() * animation.fps) as usize % animation.frames;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = animation.first + frame;
        }
    }
}
