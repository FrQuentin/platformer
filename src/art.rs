//! Chargement des images et animation.

use bevy::prelude::*;

use crate::{
    geyser, hazard,
    hero::{self, effect_layout, pose},
    icicle,
    level::Theme,
    mine, pet,
    physics::TILE,
    plant, shop,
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
    /// Une grosse piece qui tourne.
    pub medal: Sheet,
    pub tiles: Sheet,
    /// Les memes cases, en violet : les blocs mysteres.
    pub mystery: Sheet,
    /// Le petit, pour l'editeur, et le grand, au bout du niveau.
    pub flag: Sheet,
    pub finish_flag: Sheet,
    pub flag_pole: Handle<Image>,
    /// Les petits drapeaux des points de passage (voir checkpoint.rs).
    pub checkpoints: Sheet,
    pub fireball: Sheet,
    /// Les ennemis de tous les mondes (voir `foe`).
    pub foes: Sheet,
    /// Une pente, puis la case en dessous : herbe, sable, neige.
    pub slopes: Sheet,
    /// Voir `rover`.
    pub rover: Sheet,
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
    pub palm: Sheet,
    pub mast: Sheet,
    /// Voir `whale_movement`, `Gun` et `Press` dans hazard.rs.
    pub whale: Sheet,
    pub crusher: Sheet,
    pub cannon: Sheet,
    /// Le canon du pic gele, et le bloc de glace qu'il tire.
    pub ice_cannon: Sheet,
    /// Voir `cloud_image` dans hazard.rs.
    pub cloud: Sheet,
    pub ice_block: Sheet,
    /// Voir icicle.rs.
    pub icicle: Sheet,
    /// Voir plant.rs.
    pub plant: Sheet,
    /// Les pouvoirs (voir `power`), et la foudre.
    pub power: Sheet,
    pub bolt: Sheet,
    pub pipes: Sheet,
    pub spit: Sheet,
    /// Voir mine.rs.
    pub mine: Sheet,
    pub blast: Sheet,
    pub chain: Handle<Image>,
    /// La foret sans lumiere (voir `night`, `light` et dark.rs).
    pub night: Sheet,
    pub night_eyes: Sheet,
    pub night_lights: Sheet,
    pub door: Sheet,
    pub dark: Sheet,
}

/// Les cases de objects.png, dans l'ordre de generate_worlds.py.
pub mod object {
    pub const MOVING: usize = 0;
    pub const CRUMBLE: usize = 1;
    pub const BLINK: usize = 2; // deux couleurs
    pub const ICE: usize = 4;
    pub const BELT: usize = 6; // deux images
    pub const SAW: usize = 8;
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
    // 28 et 29 : libres
    pub const BUBBLE: usize = 30;
    pub const CACTUS: usize = 31;
    pub const FLAME: usize = 32; // deux images
    pub const SEA: usize = 34; // deux images
    pub const SEA_BODY: usize = 36;
    /// Le canon des mini images et de l'editeur (en jeu, c'est cannon.png).
    pub const GUN: usize = 37;
    pub const CANNONBALL: usize = 38;
    pub const SHELL: usize = 39; // deux images
    pub const CRATE: usize = 41;
}

/// checkpoints.png : une ligne par niveau (voir generate_checkpoints.py).
pub mod checkpoint {
    use super::{Theme, UVec2};
    pub const SIZE: UVec2 = UVec2::new(26, 30);
    pub const REST: usize = 0; // il pend au mat
    pub const RESTS: usize = 2;
    pub const RAISE: usize = 2; // il se hisse
    pub const RAISES: usize = 3;
    pub const WAVE: usize = 5; // il flotte
    pub const WAVES: usize = 8;
    pub const COLUMNS: usize = WAVE + WAVES;
    /// La prairie, les collines, la grotte, puis les dimensions.
    pub const ROWS: usize = Theme::DIMENSIONS.len() + 3;
}

pub const MEDAL_FRAMES: usize = 6;

/// power.png
pub mod power {
    pub const FOX: usize = 0; // deux images
    pub const RING: usize = 2;
    pub const THUNDER: usize = 3;
    pub const FIRE: usize = 4;
    pub const FIRE_FRAMES: usize = 4;
    /// Dans bolt.png.
    pub const BOLT_FRAMES: usize = 3;
}

/// foes.png : une ligne par monde (voir `Kind::first_image` dans enemy.rs),
/// puis une ligne avec le reste.
pub mod foe {
    use crate::level::Theme;

    /// Les images par ennemi, dans l'ordre de generate_foes.py : d'abord six
    /// pour bouger.
    pub const FRAMES: usize = 15;
    pub const MOVES: usize = 6;
    pub const REST: usize = 6; // quatre images
    /// Il monte, puis retombe. Pour une plante : le contrecoup.
    pub const RISE: usize = 10;
    pub const FALL: usize = 11;
    /// Il prend son elan ; une plante gonfle.
    pub const READY: usize = 12; // deux images
    pub const FLAT: usize = 14;
    pub const COLUMNS: usize = 6 * FRAMES;
    pub const ROWS: usize = Theme::Pirate as usize + 2;
    pub const SEED: usize = (ROWS - 1) * COLUMNS;
    pub const PENGUIN_SLIDE: usize = SEED + 1; // deux images
}

/// rover.png, dans l'ordre de generate_foes.py. L'epave est a la place
/// `WRECK`.
pub mod rover {
    pub const WRECK: usize = 5;
    pub const FIRE: usize = 4;
    pub const AIM: usize = 6; // deux images
    /// Abime : il roule, vise, tire.
    pub const HURT: usize = 8; // quatre images
    pub const HURT_AIM: usize = 12; // deux images
    pub const HURT_FIRE: usize = 14;
    pub const STUNNED: usize = 15; // deux images
    pub const LASER: usize = 17;
    pub const COUNT: usize = 18;
}

/// night.png : une ligne par animal, dans l'ordre de generate_night.py. Les
/// quatre premieres images pour bouger ; ecrase est a la place `FLAT`.
pub mod night {
    pub const FLAT: usize = 5;
    pub const READY: usize = 4;
    pub const ATTACK: usize = 6; // deux images
    /// La chauve-souris dort, les autres soufflent.
    pub const REST: usize = 8; // deux images
    pub const COLUMNS: usize = 10;
    pub const ROWS: usize = 3;
}

/// night_lights.png : le champignon (deux images), l'etincelle, puis la
/// lanterne du bateau (deux images).
pub mod light {
    pub const SPARK: usize = 2;
    pub const LANTERN: usize = 3;
    pub const COUNT: usize = 5;
}

/// door.png : la porte de chaque monde, eteinte puis allumee, dans l'ordre de
/// `Theme::row`.
pub const DOOR_IMAGES: usize = 28;

/// Le grand drapeau : une image, en pixels, et leur nombre.
pub const FLAG_SIZE: UVec2 = UVec2::new(28, 22);
pub const FLAG_FRAMES: usize = 8;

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
    // Une ligne par monde : voir `Theme::row`.
    let mut garden = |path: &'static str, size, columns| Sheet {
        image: assets.load(path),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            size,
            columns as u32,
            Theme::DIMENSIONS.len() as u32 + 2,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let pipes = garden("pipes.png", UVec2::splat(16), 4);
    let plant = garden("plant.png", UVec2::new(20, 32), plant::FRAMES);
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
    let finish_flag = Sheet {
        image: assets.load("finish_flag.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            FLAG_SIZE,
            FLAG_FRAMES as u32,
            // Un embleme par monde.
            Theme::DIMENSIONS.len() as u32 + 2,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let checkpoints = Sheet {
        image: assets.load("checkpoints.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            checkpoint::SIZE,
            checkpoint::COLUMNS as u32,
            checkpoint::ROWS as u32,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let hero = Sheet {
        image: assets.load("hero.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            hero::SIZE,
            pose::COUNT as u32,
            1,
            None,
            None,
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
    let mut animals = |path: &'static str| Sheet {
        image: assets.load(path),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(32),
            night::COLUMNS as u32,
            night::ROWS as u32,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let (night, night_eyes) = (animals("night.png"), animals("night_eyes.png"));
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
    let ice_cannon = strip("ice_cannon.png", UVec2::new(40, 16), hazard::GUN_FRAMES);
    let rover = strip("rover.png", UVec2::new(28, 40), rover::COUNT);
    let mine = strip("mine.png", UVec2::splat(22), mine::LOOKS);
    let blast = strip("blast.png", UVec2::splat(72), mine::FLASHES);
    let powers = strip(
        "power.png",
        UVec2::splat(16),
        power::FIRE + power::FIRE_FRAMES,
    );
    let bolt = strip("bolt.png", UVec2::new(24, 96), power::BOLT_FRAMES);
    let medal = strip("medal.png", UVec2::splat(24), MEDAL_FRAMES);
    let spit = strip("spit.png", UVec2::splat(16), 4);
    let icicle = strip("icicle.png", UVec2::new(16, 24), icicle::LOOKS);
    let ice_block = strip("ice_block.png", UVec2::splat(16), 2);
    let cloud = strip("cloud.png", UVec2::new(16, 24), hazard::CLOUD_FRAMES);
    let crusher = strip("crusher.png", UVec2::splat(16), hazard::PRESS_FRAMES + 1);
    let night_lights = strip("night_lights.png", UVec2::splat(32), light::COUNT);
    let door = strip("door.png", UVec2::new(28, 36), DOOR_IMAGES);
    let dark = strip("dark.png", UVec2::splat(240), 3);
    let palm = strip("palm.png", UVec2::new(60, 80), WIND_FRAMES);
    let mast = strip("mast.png", UVec2::new(96, 144), WIND_FRAMES);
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
    let mystery = grid("mystery.png", 16, 1);
    let slopes = grid("slopes.png", 28, 1);
    let grounds = grid("grounds.png", 24, 1);
    let objects = grid("objects.png", 42, 1);
    let mut sheet = |path, frames| grid(path, frames, 0);
    commands.insert_resource(Art {
        hero,
        effects,
        slime: sheet("slime.png", 3),
        coin: sheet("coin.png", 4),
        tiles,
        mystery,
        flag: sheet("flag.png", 2),
        finish_flag,
        flag_pole: assets.load("flag_pole.png"),
        checkpoints,
        fireball: sheet("fireball.png", 2),
        foes,
        slopes,
        rover,
        grounds,
        objects,
        springs,
        pets,
        geyser,
        particles,
        cactus: Sprite::from_image(assets.load("cactus.png")),
        palm,
        mast,
        whale,
        crusher,
        cannon,
        ice_cannon,
        cloud,
        ice_block,
        icicle,
        plant,
        medal,
        power: powers,
        bolt,
        pipes,
        spit,
        mine,
        blast,
        chain: assets.load("chain.png"),
        night,
        night_eyes,
        night_lights,
        door,
        dark,
    });
}

/// Un palmier ou un mat dans le vent, et ses images par seconde.
#[derive(Component)]
pub struct Swaying(pub f32);

const WIND_FRAMES: usize = 8;
/// La rafale met une image a parcourir autant de cases du niveau.
const GUST: f32 = 1.3;

/// Ils se balancent l'un apres l'autre, quand la rafale les atteint.
pub fn sway(time: Res<Time>, mut scenery: Query<(&Swaying, &Transform, &mut Sprite)>) {
    for (&Swaying(fps), transform, mut sprite) in &mut scenery {
        let gust = time.elapsed_secs() * fps - transform.translation.x / TILE / GUST;
        let frame = gust.rem_euclid(WIND_FRAMES as f32) as usize % WIND_FRAMES;
        // Un palmier retourne plie quand meme dans le sens du vent.
        let image = if sprite.flip_x {
            (frame + WIND_FRAMES / 2) % WIND_FRAMES
        } else {
            frame
        };
        if let Some(atlas) = &mut sprite.texture_atlas
            && atlas.index != image
        {
            atlas.index = image;
        }
    }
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
