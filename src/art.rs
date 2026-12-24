//! Chargement des images et animation.

use bevy::prelude::*;

use crate::physics::TILE;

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
    pub hero: Sheet,
    pub slime: Sheet,
    pub coin: Sheet,
    pub tiles: Sheet,
    pub flag: Sheet,
}

pub fn load_art(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let mut sheet = |path: &'static str, frames: u32| Sheet {
        image: assets.load(path),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(16),
            frames,
            1,
            None,
            None,
        )),
    };
    commands.insert_resource(Art {
        hero: sheet("hero.png", 7),
        slime: sheet("slime.png", 3),
        coin: sheet("coin.png", 4),
        tiles: sheet("tiles.png", 10),
        flag: sheet("flag.png", 2),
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
