//! Chargement des images et animation.

use bevy::prelude::*;

use crate::{
    bits,
    bomb::SPARKS,
    boost, butterfly, chain, coral, critter, geyser,
    golem::TURNS,
    grass::Supple,
    hazard,
    hero::{self, effect_layout, pose},
    icicle,
    level::Theme,
    mine, pet,
    physics::TILE,
    plant, prints, scrap, shop, snowball, tanuki, tops, treant, wolf, wreck,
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

impl Sheet {
    /// Une ligne de bonus.png, drifters.png ou traps.png.
    pub fn looped(&self, row: usize) -> Sprite {
        Sprite {
            custom_size: Some(LOOP_SIZE),
            ..self.sprite(row * LOOP)
        }
    }
}

#[derive(Resource)]
pub struct Art {
    /// Voir `pose` dans hero.rs.
    pub hero: Sheet,
    /// Lui en loup : une planche de meme ordre (voir wolf.rs).
    pub wolf: Sheet,
    /// La bulle autour de lui.
    pub wolf_bubble: Sheet,
    /// La grande lune derriere le loup qui hurle.
    pub moon: Handle<Image>,
    pub crates: Handle<Image>,
    /// La lueur d'un pouvoir ramasse (voir boost.rs).
    pub boost: Sheet,
    /// Flammes, bulles... autour du heros.
    pub effects: Sheet,
    /// La gelee de l'ecran titre.
    pub slime: Sheet,
    pub coin: Sheet,
    /// Une grosse piece qui tourne.
    pub medal: Sheet,
    /// Voir `liquid` et `spike`.
    pub liquids: Sheet,
    pub spikes: Sheet,
    /// Voir `block` et `platform`.
    pub blocks: Sheet,
    pub platforms: Sheet,
    /// Le petit, pour l'editeur, et le grand, au bout du niveau.
    pub flag: Sheet,
    pub finish_flag: Sheet,
    pub flag_pole: Handle<Image>,
    /// Les petits drapeaux des points de passage (voir checkpoint.rs).
    pub checkpoints: Sheet,
    pub fireball: Sheet,
    /// Les ennemis de tous les mondes (voir `foe`).
    pub foes: Sheet,
    /// Voir `rover`.
    pub rover: Sheet,
    /// Voir `ground` et `tuft`.
    pub grounds: Sheet,
    pub tufts: Sheet,
    /// Voir coral.rs.
    pub corals: Sheet,
    /// Voir wreck.rs.
    pub wreck: Sheet,
    /// Le relief des niveaux (voir tops.rs).
    pub tops: Sheet,
    pub block_tops: Sheet,
    pub platform_tops: Sheet,
    pub liquid_tops: Sheet,
    pub pipe_tops: Sheet,
    pub shade: Handle<Image>,
    /// Les traces de pas (voir prints.rs).
    pub prints: Sheet,
    /// Voir butterfly.rs.
    pub butterflies: Sheet,
    /// Voir critter.rs.
    pub critters: Sheet,
    /// Voir chain.rs.
    pub chains: Sheet,
    /// Voir `trap` et `gadget`.
    pub traps: Sheet,
    pub gadgets: Sheet,
    pub saw: Sheet,
    /// Voir `bonus` et `drifter`.
    pub bonus: Sheet,
    pub drifters: Sheet,
    /// Un ressort au repos, puis pendant son rebond (voir `Spring`).
    pub springs: Sheet,
    /// Les compagnons (voir pet.rs).
    pub pets: Sheet,
    /// Le geyser de sable, et celui des baleines (voir geyser.rs).
    pub geyser: Sheet,
    /// Flocons, feuilles, plumes... (voir particles.rs et weather.rs).
    pub particles: Sheet,
    /// Les morceaux, nuages et eclairs (voir bits.rs).
    pub bits: Sheet,
    /// Le grand cactus du desert.
    pub cactus: Sheet,
    /// Les grands decors de l'ile et du bateau.
    pub palm: Sheet,
    pub mast: Sheet,
    /// Voir `rigging`.
    pub ropes: Sheet,
    pub switches: Sheet,
    pub climbers: Sheet,
    /// Voir current.rs.
    pub currents: Handle<Image>,
    pub flow: Handle<Image>,
    pub pulleys: Sheet,
    /// Voir `whale_movement`, `Gun` et `Press` dans hazard.rs.
    pub whale: Sheet,
    pub crusher: Sheet,
    /// Le broyeur : voir scrap.rs.
    pub roller: Sheet,
    pub grinder: Sheet,
    pub grinder_face: Sheet,
    pub chute: Sheet,
    pub scrap: Sheet,
    pub cannon: Sheet,
    /// Le canon du pic gele.
    pub ice_cannon: Sheet,
    /// Voir `cloud_image` dans hazard.rs.
    pub cloud: Sheet,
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
    /// Dans le meme ordre que `night`.
    pub shark: Sheet,
    /// Voir `turtle`.
    pub turtle: Sheet,
    /// Voir `golem`, et sa pierre qui roule.
    pub golem: Sheet,
    /// Voir `bomber`, et sa bombe (bomb.rs).
    pub bomber: Sheet,
    pub bomb: Sheet,
    /// Voir `mole`.
    pub mole: Sheet,
    /// Voir `chameleon`.
    pub chameleon: Sheet,
    pub boulder: Sheet,
    /// Voir `beaver`, et son tronc.
    pub beaver: Sheet,
    pub log: Sheet,
    /// Voir snowball.rs.
    pub snowball: Sheet,
    /// Voir treant.rs, et ses racines.
    pub treant: Sheet,
    pub root: Sheet,
    pub night_eyes: Sheet,
    /// Voir tanuki.rs.
    pub tanuki: Sheet,
    pub night_lights: Sheet,
    pub door: Sheet,
    pub dark: Sheet,
}

/// Les lignes de traps.png (voir generate_traps.py), de `LOOP` images.
pub mod trap {
    pub const METEOR: usize = 0;
    pub const SHELL: usize = 1;
    pub const CANNONBALL: usize = 2;
    pub const ICE_SHOT: usize = 3;
    pub const PORTAL_IN: usize = 4;
    pub const PORTAL_OUT: usize = 5;
    pub const ROWS: usize = 6;
}

/// Les lignes de gadgets.png, de `LOOP` images.
pub mod gadget {
    /// Le laser au plafond : eteint, puis en charge, puis allume.
    pub const EMITTER: usize = 0;
    pub const BEAM: usize = 3;
    /// La ou il touche le sol.
    pub const IMPACT: usize = 4;
    pub const ROWS: usize = 6;
}

/// liquids.png : trois liquides de 4 x 4 cases qui se raccordent (voir
/// generate_dangers.py). Une ligne par case, en `LOOP` images.
pub mod liquid {
    use bevy::math::IVec2;

    const SIDE: i32 = 4;
    /// Ses quatre surfaces, puis l'interieur.
    const LINES: usize = 20;
    pub const LAVA: usize = 0;
    pub const ISLAND_SEA: usize = 1;
    pub const PIRATE_SEA: usize = 2;
    /// La lueur au-dessus de la lave.
    pub const GLOW: usize = 3 * LINES;
    pub const ROWS: usize = GLOW + 1;

    pub fn row(kind: usize, cell: IVec2, surface: bool) -> usize {
        let place = |at: i32| at.rem_euclid(SIDE) as usize;
        let inside = if surface { 0 } else { 4 + 4 * place(-cell.y) };
        kind * LINES + inside + place(cell.x)
    }
}

/// ropes.png : les mats a corde de chaque monde (voir generate_ropes.py et
/// rope.rs).
pub mod rigging {
    use crate::level::Theme;

    pub const MAST: usize = 0;
    pub const TOP: usize = 1;
    pub const YARD: usize = 2;
    pub const TIP: usize = 3;
    pub const CROSS: usize = 4;
    pub const ROPE: usize = 5;
    pub const KNOT: usize = 6;
    pub const STAY: usize = 7;
    /// `LOOP` images.
    pub const FLAG: usize = 8;
    /// Deux lignes par monde.
    pub const ROWS: usize = 2 * (Theme::DIMENSIONS.len() + 2);

    /// La premiere image de ce monde.
    pub fn first(theme: Theme) -> usize {
        2 * super::LOOP * theme.row()
    }
}

/// pulleys.png : une ligne par monde (voir generate_pulleys.py et pulley.rs).
/// D'abord la planche : son bout gauche, son milieu, son bout droit, et seule.
pub mod pulley {
    use crate::level::Theme;

    pub const ALONE: usize = super::platform::ALONE;
    pub const WHEEL: usize = 4;
    /// Ou la corde s'attache a la planche.
    pub const RING: usize = 5;
    pub const COLUMNS: usize = 6;
    pub const ROWS: usize = Theme::DIMENSIONS.len() + 2;

    /// La premiere image de ce monde.
    pub fn first(theme: Theme) -> usize {
        COLUMNS * theme.row()
    }
}

/// switches.png (voir generate_switches.py et switch.rs).
pub mod switches {
    /// Levee, puis enfoncee.
    pub const PLATE: usize = 0;
    /// Bout gauche, milieu, bout droit, seule ; allumee, puis eteinte.
    pub const LIT: usize = 2;
    pub const GHOST: usize = 6;
    pub const COLUMNS: usize = 10;
}

/// climbers.png : une ligne par monde (voir generate_climbers.py et climber.rs).
pub mod climber {
    use crate::level::Theme;

    pub const FOOT: usize = 0;
    /// Deux morceaux, un sur deux.
    pub const STEM: usize = 1;
    pub const TIP: usize = 3;
    pub const COLUMNS: usize = 4;
    pub const ROWS: usize = Theme::DIMENSIONS.len() + 2;

    /// La premiere image de ce monde.
    pub fn first(theme: Theme) -> usize {
        COLUMNS * theme.row()
    }
}

/// spikes.png : par monde, deux variantes au sol, puis deux au plafond.
pub mod spike {
    use super::Theme;

    pub const ROWS: usize = 4 * (Theme::DIMENSIONS.len() + 2);

    pub fn row(theme: Theme, column: i32, ceiling: bool) -> usize {
        4 * theme.row() + 2 * usize::from(ceiling) + column.rem_euclid(2) as usize
    }
}

/// grounds.png : par monde, une texture de 4 x 4 cases qui se raccorde avec
/// elle-meme (voir generate_grounds.py).
pub mod ground {
    use super::Theme;
    use bevy::math::IVec2;

    const SIDE: i32 = 4;
    /// Les cotes a l'air libre, a additionner.
    pub const TOP: usize = 1;
    pub const LEFT: usize = 2;
    pub const RIGHT: usize = 4;
    pub const BOTTOM: usize = 8;
    /// Une pente qui monte vers la droite ; `BELOW` plus loin, la case juste en
    /// dessous. Puis celles qui descendent.
    pub const RISES: usize = 16;
    pub const FALLS: usize = 18;
    pub const BELOW: usize = 1;
    const KINDS: usize = 20;
    pub const COLUMNS: usize = KINDS * SIDE as usize;
    pub const ROWS: usize = (Theme::DIMENSIONS.len() + 2) * SIDE as usize;

    /// `kind` : ses bords, ou une pente.
    pub fn image(theme: Theme, cell: IVec2, kind: usize) -> usize {
        let place = |at: i32| at.rem_euclid(SIDE) as usize;
        let row = theme.row() * SIDE as usize + place(-cell.y);
        row * COLUMNS + kind * SIDE as usize + place(cell.x)
    }
}

/// tufts.png : par monde, trois touffes et de hautes herbes. Chacune a `LOOP`
/// images dans le vent, puis les pliees : a gauche, de plus en plus, et a droite.
pub mod tuft {
    pub const KINDS: usize = 3;
    pub const TALL: usize = KINDS;
    /// Dans la grotte seulement.
    pub const CRYSTALS: usize = 2;
    pub const BENDS: usize = 3;
    pub const FRAMES: usize = super::LOOP + 2 * BENDS;
    pub const COLUMNS: usize = (KINDS + 1) * FRAMES;
}

/// blocks.png : des lignes de `LOOP` images (voir generate_blocks.py).
pub mod block {
    use super::{LOOP, Theme};
    pub const LUCKY: usize = 0;
    pub const MYSTERY: usize = LOOP;
    pub const ICE: usize = 2 * LOOP;
    pub const BELT: usize = 3 * LOOP;
    /// Une par monde, dans l'ordre de `Theme::row` ; des caisses en mer.
    pub const BRICKS: usize = 4 * LOOP;
    /// Les blocs surprise et mystere, une fois vides.
    pub const USED: usize = BRICKS + Theme::DIMENSIONS.len() + 2;
    pub const USED_MYSTERY: usize = USED + 1;
    /// L'acier : un par monde, comme les briques. Puis la TNT, eteinte et allumee.
    pub const STEEL: usize = USED_MYSTERY + 1;
    pub const TNT: usize = STEEL + Theme::DIMENSIONS.len() + 2;
    pub const TNT_LIT: usize = TNT + 1;
    /// Les fleches des tuyaux secrets, dans l'editeur.
    pub const PIPE_IN: usize = TNT_LIT + 1;
    pub const PIPE_OUT: usize = PIPE_IN + 1;
    /// Le bloc de note, au repos et enfonce, et la note qui s'en envole.
    pub const NOTE: usize = PIPE_OUT + 1;
    pub const NOTE_LIT: usize = NOTE + 1;
    pub const NOTE_BIT: usize = NOTE_LIT + 1;
    pub const ROWS: usize = 9;
}

/// platforms.png : par sorte, une ligne pour le bout gauche, une pour le
/// milieu, une pour le bout droit, et une pour une case toute seule.
pub mod platform {
    pub const PARTS: usize = 4;
    pub const ALONE: usize = 3;
    pub const SLIDE: usize = 0;
    pub const LIFT: usize = PARTS;
    pub const BLINK: usize = 2 * PARTS; // deux couleurs
    /// De moins en moins solide : quatre images.
    pub const CRUMBLE: usize = 4 * PARTS;
    pub const CRACKS: usize = 4;
    /// Les plateformes clignotantes eteintes, au bout des memes lignes.
    pub const GHOST: usize = CRACKS;
    pub const ROWS: usize = 5 * PARTS;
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

/// saw.png : un quart de tour. Les dents depassent un peu de sa case.
pub const SAW_FRAMES: usize = 8;
pub const SAW_SIZE: Vec2 = Vec2::splat(44.0);

/// coin.png et medal.png : un demi-tour.
pub const COIN_FRAMES: usize = 8;
pub const MEDAL_FRAMES: usize = 8;

/// bonus.png et drifters.png : huit images par ligne (voir generate_bonus.py),
/// dessinees dans une case et demie.
pub const LOOP: usize = 8;
pub const LOOP_SIZE: Vec2 = Vec2::splat(48.0);

/// Les lignes de bonus.png.
pub mod bonus {
    pub const HEART: usize = 0;
    pub const STAR: usize = 1;
    pub const WINGS: usize = 2;
    pub const SHIELD: usize = 3;
    pub const GEM: usize = 4;
    pub const FLAME: usize = 5;
    pub const FOX: usize = 6;
    pub const RING: usize = 7;
    pub const THUNDER: usize = 8;
    /// Sur le heros.
    pub const WORN_BUBBLE: usize = 9;
    pub const WORN_WINGS: usize = 10;
    /// La pleine lune, a ramasser.
    pub const MOON: usize = 11;
    pub const ROWS: usize = 12;
}

/// Les lignes de drifters.png.
pub mod drifter {
    pub const GHOST: usize = 0;
    pub const JELLY: usize = 1;
    pub const URCHIN: usize = 2;
    pub const PIRANHA: usize = 3;
    /// Il ferme les yeux, en rouvre un, puis fonce (voir ghost.rs).
    pub const GHOST_SHY: usize = 4;
    pub const GHOST_PEEK: usize = 5;
    pub const GHOST_CHASE: usize = 6;
    pub const ROWS: usize = 7;
}

/// power.png
pub mod power {
    pub const FIRE: usize = 0;
    pub const FIRE_FRAMES: usize = 4;
    /// Dans bolt.png.
    pub const BOLT_FRAMES: usize = 3;
}

/// foes.png : une ligne par monde (voir `Kind::first_image` dans enemy.rs),
/// puis une ligne avec le reste.
pub mod foe {
    use crate::level::Theme;

    /// Le cote d'une image, en pixels.
    pub const SIDE: u32 = 24;
    /// Les images par ennemi, dans l'ordre de generate_foes.py : d'abord six
    /// pour bouger.
    pub const FRAMES: usize = 15;
    pub const MOVES: usize = 6;
    pub const REST: usize = 6; // quatre images
    pub const DOZE: usize = REST + 2; // les yeux fermes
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
    pub const ROLL: usize = 0;
    pub const ROLLS: usize = 8;
    pub const AIM: usize = 8;
    pub const AIMS: usize = 4;
    pub const FIRE: usize = 12;
    pub const WRECK: usize = 13;
    /// Abime : il roule, vise, tire.
    pub const HURT: usize = 14; // `ROLLS` images
    pub const HURT_AIM: usize = 22; // `AIMS` images
    pub const HURT_FIRE: usize = 26;
    pub const STUNNED: usize = 27; // quatre images
    pub const LASER: usize = 31;
    pub const COUNT: usize = 32;
}

/// turtle.png, dans l'ordre de generate_foes.py.
pub mod turtle {
    pub const STEPS: usize = 4;
    /// La carapace seule, puis avec ses pattes qui ressortent.
    pub const SHELL: usize = 4;
    pub const SPIN: usize = 6;
    pub const SPINS: usize = 4;
    pub const FLAT: usize = 10;
    /// Les memes que `SHELL`, puis que `SPIN`, fissurees.
    pub const CRACKED: usize = 11;
    pub const CRACKED_SPIN: usize = 13;
    pub const COUNT: usize = 17;
}

/// golem.png, dans l'ordre de generate_golem.py. Deux images par geste.
pub mod golem {
    pub const STEPS: usize = 8;
    pub const GRAB: usize = 8;
    pub const LIFT: usize = 10;
    pub const THROW: usize = 12;
    pub const STUNNED: usize = 14;
    /// Les memes, fissure.
    pub const HURT: usize = 16;
    pub const FLAT: usize = 32;
    pub const COUNT: usize = 33;
}

/// bomber.png, dans l'ordre de generate_bomber.py. Deux images par geste.
pub mod bomber {
    pub const STEPS: usize = 6;
    pub const LIFT: usize = 6;
    pub const THROW: usize = 8;
    pub const STUNNED: usize = 10;
    /// Les memes, sans son chapeau.
    pub const HURT: usize = 12;
    pub const FLAT: usize = 24;
    pub const COUNT: usize = 25;
}

/// beaver.png, dans l'ordre de generate_beaver.py. Deux images par geste.
pub mod beaver {
    pub const RESTS: usize = 4;
    pub const PUSH: usize = 4;
    pub const SHOVE: usize = 6;
    pub const GNAW: usize = 8;
    pub const HOP: usize = 10; // une seule
    pub const FLAT: usize = 11;
    pub const COUNT: usize = 12;
}

/// mole.png, dans l'ordre de generate_mole.py. D'abord sa motte, avec ou sans
/// son museau.
pub mod mole {
    pub const HIDES: usize = 4;
    pub const STIR: usize = 4; // deux images
    pub const LEAP: usize = 6;
    pub const RUN: usize = 7;
    pub const STEPS: usize = 6;
    pub const WAIT: usize = 13; // deux images
    pub const FLAT: usize = 15;
    pub const COUNT: usize = 16;
}

/// chameleon.png, dans l'ordre de generate_chameleon.py.
pub mod chameleon {
    /// Il vise puis tire la langue, au mur ; puis les memes, sur ses pattes.
    pub const AIM: usize = 0;
    pub const RUN: usize = 4;
    pub const STEPS: usize = 6;
    pub const CLIMB: usize = 10; // deux images
    pub const FLAT: usize = 12;
    /// Camoufle, aux couleurs de chaque monde (voir `Theme::row`) : accroche au
    /// mur, puis sur ses pattes, trois regards chacun, et enfin ecrase.
    pub const HIDDEN: usize = 13;
    pub const LOOKS: usize = 7;
    pub const COUNT: usize = HIDDEN + 14 * LOOKS;
}

/// night.png : une ligne par animal, dans l'ordre de generate_night.py.
/// D'abord huit images pour bouger.
pub mod night {
    pub const MOVES: usize = 8;
    pub const READY: usize = 8; // deux images
    pub const ATTACK: usize = 10; // quatre images
    /// La chauve-souris dort, les autres soufflent.
    pub const REST: usize = 14; // quatre images
    pub const FLAT: usize = 18; // ecrase
    pub const COLUMNS: usize = 19;
    pub const ROWS: usize = 3;
}

/// night_lights.png : le champignon (deux images), l'etincelle, puis la
/// lanterne du bateau (deux images).
pub mod light {
    pub const SPARK: usize = 2;
    pub const LANTERN: usize = 3;
    pub const COUNT: usize = 5;
}

/// door.png : la porte de chaque monde, eteinte, allumee, puis de plus en plus
/// ouverte, dans l'ordre de `Theme::row`.
pub const DOOR_IMAGES: usize = 14 * DOOR_LOOKS;
pub const DOOR_LOOKS: usize = 2 + DOOR_STEPS;
pub const DOOR_STEPS: usize = 4;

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
    let tops = garden("tops.png", tops::GROUND, tops::COLUMNS);
    let pipe_tops = garden("pipe_tops.png", tops::PIPE, 2);
    let mut strip = |file: &'static str, size: UVec2, rows: usize| Sheet {
        image: assets.load(file),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            size,
            LOOP as u32,
            rows as u32,
            Some(UVec2::splat(2)),
            Some(UVec2::ONE),
        )),
    };
    let block_tops = strip("block_tops.png", tops::BLOCK, block::ROWS);
    let platform_tops = strip("platform_tops.png", tops::BLOCK, platform::ROWS);
    let liquid_tops = strip("liquid_tops.png", tops::LIQUID, tops::LIQUIDS);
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
    let tanuki = Sheet {
        image: assets.load("tanuki.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            tanuki::SIZE,
            tanuki::image::COUNT as u32,
            tanuki::COATS as u32,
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
            crate::particles::image::COUNT as u32,
            1,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let bits = Sheet {
        image: assets.load("bits.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(bits::SIDE),
            bits::FRAMES as u32,
            bits::ROWS,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let slime = Sheet {
        image: assets.load("slime.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(foe::SIDE),
            3,
            1,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let foes = Sheet {
        image: assets.load("foes.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(foe::SIDE),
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
    let mut loops = |path: &'static str, rows: usize| Sheet {
        image: assets.load(path),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(24),
            LOOP as u32,
            rows as u32,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let bonus = loops("bonus.png", bonus::ROWS);
    let traps = loops("traps.png", trap::ROWS);
    let drifters = loops("drifters.png", drifter::ROWS);
    let mut lines = |path: &'static str, columns: usize, rows: usize| Sheet {
        image: assets.load(path),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(16),
            columns as u32,
            rows as u32,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let blocks = lines("blocks.png", LOOP, block::ROWS);
    let platforms = lines("platforms.png", LOOP, platform::ROWS);
    let gadgets = lines("gadgets.png", LOOP, gadget::ROWS);
    let liquids = lines("liquids.png", LOOP, liquid::ROWS);
    let climbers = lines("climbers.png", climber::COLUMNS, climber::ROWS);
    let switches = lines("switches.png", switches::COLUMNS, 1);
    let ropes = lines("ropes.png", LOOP, rigging::ROWS);
    let pulleys = lines("pulleys.png", pulley::COLUMNS, pulley::ROWS);
    let spikes = lines("spikes.png", LOOP, spike::ROWS);
    let grounds = lines("grounds.png", ground::COLUMNS, ground::ROWS);
    let worlds = Theme::DIMENSIONS.len() + 2;
    let tufts = lines("tufts.png", tuft::COLUMNS, worlds);
    let corals = Sheet {
        image: assets.load("corals.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(coral::SIZE),
            coral::COLUMNS as u32,
            coral::KINDS as u32,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let wreck = Sheet {
        image: assets.load("wreck.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(wreck::SIZE),
            WIND_FRAMES as u32,
            wreck::ROWS as u32,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let icicle = Sheet {
        image: assets.load("icicle.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(16, 24),
            icicle::LOOKS as u32,
            worlds as u32,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        )),
    };
    let wolf = Sheet {
        image: assets.load("wolf.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            wolf::SIZE,
            wolf::COLUMNS as u32,
            wolf::POSES.div_ceil(wolf::COLUMNS) as u32,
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
    let ice_cannon = strip("ice_cannon.png", UVec2::new(40, 16), hazard::GUN_FRAMES);
    let rover = strip("rover.png", UVec2::new(28, 40), rover::COUNT);
    let turtle = strip("turtle.png", UVec2::new(24, 20), turtle::COUNT);
    let golem = strip("golem.png", UVec2::new(40, 48), golem::COUNT);
    let bomber = strip("bomber.png", UVec2::new(32, 44), bomber::COUNT);
    let chameleon = strip("chameleon.png", UVec2::new(36, 30), chameleon::COUNT);
    let mole = strip("mole.png", UVec2::splat(28), mole::COUNT);
    let bomb = strip("bomb.png", UVec2::splat(18), 2 * SPARKS);
    let boulder = strip("boulder.png", UVec2::splat(18), TURNS);
    let beaver = strip("beaver.png", UVec2::splat(32), beaver::COUNT);
    let log = strip("log.png", UVec2::new(28, 38), TURNS);
    let snowball = strip("snowball.png", UVec2::splat(56), snowball::COUNT);
    let treant = strip("treant.png", UVec2::splat(128), treant::image::COUNT);
    let root = strip("root.png", UVec2::new(28, 44), treant::image::ROOTS);
    let shark = strip("shark.png", UVec2::new(44, 26), night::COLUMNS);
    let saw = strip("saw.png", UVec2::splat(22), SAW_FRAMES);
    let mine = strip("mine.png", UVec2::splat(22), mine::LOOKS);
    let blast = strip("blast.png", UVec2::splat(72), 2 * mine::FLASHES);
    let powers = strip(
        "power.png",
        UVec2::splat(16),
        power::FIRE + power::FIRE_FRAMES,
    );
    let boost = strip("boost.png", boost::HALO, boost::HALO_FRAMES);
    let bolt = strip("bolt.png", UVec2::new(24, 96), power::BOLT_FRAMES);
    let wolf_bubble = strip("wolf_bubble.png", UVec2::splat(72), LOOP);
    let medal = strip("medal.png", UVec2::splat(24), MEDAL_FRAMES);
    let spit = strip("spit.png", UVec2::splat(16), 4);
    let cloud = strip("cloud.png", UVec2::new(16, 24), hazard::CLOUD_FRAMES);
    let crusher = strip("crusher.png", UVec2::splat(32), 2 * hazard::PRESS_LOOK);
    let roller = strip("roller.png", UVec2::splat(24), LOOP);
    let grinder = strip("grinder.png", UVec2::new(16, 24), 3);
    let grinder_face = strip("grinder_face.png", UVec2::new(36, 13), scrap::FACES);
    let chute = strip("chute.png", UVec2::new(32, 22), 2);
    let scrap = strip("scrap.png", UVec2::splat(16), scrap::LOOKS);
    let night_lights = strip("night_lights.png", UVec2::splat(32), light::COUNT);
    let door = strip("door.png", UVec2::new(28, 36), DOOR_IMAGES);
    let dark = strip("dark.png", UVec2::splat(240), 3);
    let cactus = strip("cactus.png", UVec2::new(24, 32), LOOP);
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
    let mut sheet = |path, frames| grid(path, frames, 0);
    commands.insert_resource(Art {
        hero,
        wolf,
        wolf_bubble,
        moon: assets.load("moon.png"),
        crates: assets.load("crate.png"),
        boost,
        effects,
        slime,
        coin: sheet("coin.png", COIN_FRAMES as u32),
        liquids,
        spikes,
        ropes,
        switches,
        climbers,
        currents: assets.load("currents.png"),
        flow: assets.load("flow.png"),
        pulleys,
        blocks,
        platforms,
        flag: sheet("flag.png", 2),
        finish_flag,
        flag_pole: assets.load("flag_pole.png"),
        checkpoints,
        fireball: sheet("fireball.png", LOOP as u32),
        foes,
        rover,
        grounds,
        tufts,
        corals,
        wreck,
        tops,
        block_tops,
        platform_tops,
        liquid_tops,
        pipe_tops,
        shade: assets.load("shade.png"),
        prints: Sheet {
            image: assets.load("prints.png"),
            layout: layouts.add(TextureAtlasLayout::from_grid(
                prints::SIZE,
                prints::SOILS as u32,
                prints::BEASTS as u32,
                Some(UVec2::splat(2)),
                Some(UVec2::ONE),
            )),
        },
        butterflies: Sheet {
            image: assets.load("butterflies.png"),
            layout: layouts.add(TextureAtlasLayout::from_grid(
                butterfly::SIZE,
                butterfly::FRAMES as u32,
                butterfly::COLORS as u32,
                Some(UVec2::splat(2)),
                Some(UVec2::ONE),
            )),
        },
        critters: Sheet {
            image: assets.load("critters.png"),
            layout: layouts.add(TextureAtlasLayout::from_grid(
                critter::SIZE,
                critter::FRAMES as u32,
                (critter::KINDS * critter::LOOKS) as u32,
                Some(UVec2::splat(2)),
                Some(UVec2::ONE),
            )),
        },
        chains: Sheet {
            image: assets.load("chains.png"),
            layout: layouts.add(TextureAtlasLayout::from_grid(
                chain::SIZE,
                chain::COLUMNS as u32,
                chain::WORLDS.len() as u32,
                Some(UVec2::splat(2)),
                Some(UVec2::ONE),
            )),
        },
        traps,
        gadgets,
        saw,
        bonus,
        drifters,
        springs,
        pets,
        geyser,
        particles,
        bits,
        cactus,
        palm,
        mast,
        whale,
        crusher,
        roller,
        grinder,
        grinder_face,
        chute,
        scrap,
        cannon,
        ice_cannon,
        cloud,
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
        shark,
        turtle,
        golem,
        bomber,
        bomb,
        mole,
        chameleon,
        tanuki,
        boulder,
        beaver,
        log,
        snowball,
        treant,
        root,
        night_eyes,
        night_lights,
        door,
        dark,
    });
}

/// Un palmier, un mat ou une touffe dans le vent.
#[derive(Component)]
pub struct Swaying {
    pub first: usize,
    pub fps: f32,
}

pub const WIND_FRAMES: usize = 8;
/// La rafale met une image a parcourir autant de cases du niveau.
const GUST: f32 = 1.3;

/// Ils se balancent l'un apres l'autre, quand la rafale les atteint.
#[allow(clippy::type_complexity)]
pub fn sway(
    time: Res<Time>,
    mut scenery: Query<(&Swaying, &Transform, &mut Sprite, Option<&Supple>)>,
) {
    for (&Swaying { first, fps }, transform, mut sprite, supple) in &mut scenery {
        let gust = time.elapsed_secs() * fps - transform.translation.x / TILE / GUST;
        let frame = gust.rem_euclid(WIND_FRAMES as f32) as usize % WIND_FRAMES;
        // Un palmier retourne plie quand meme dans le sens du vent.
        let image = first
            + if let Some(bent) = supple.and_then(Supple::image) {
                LOOP + bent
            } else if sprite.flip_x {
                (frame + WIND_FRAMES / 2) % WIND_FRAMES
            } else {
                frame
            };
        sprite.show(image);
    }
}

/// Change une image seulement si ca se voit. Meme reecrite a l'identique, Bevy
/// la croit nouvelle et la reprepare : avec des centaines a l'ecran, ca compte.
pub trait Retouch {
    /// Cette case de sa planche.
    fn show(&mut self, index: usize);
    fn fade(&mut self, alpha: f32);
    fn paint(&mut self, color: Color);
    fn flip(&mut self, flipped: bool);
}

/// La plus petite nuance qu'un ecran sache montrer.
const SHADE: f32 = 1.0 / 255.0;

impl Retouch for Mut<'_, Sprite> {
    fn show(&mut self, index: usize) {
        let shown = self.texture_atlas.as_ref().map(|atlas| atlas.index);
        if shown.is_some_and(|shown| shown != index)
            && let Some(atlas) = &mut self.texture_atlas
        {
            atlas.index = index;
        }
    }

    fn fade(&mut self, alpha: f32) {
        let before = self.color.alpha();
        // Tout a fait visible ou invisible : il faut y arriver vraiment.
        let end = alpha <= 0.0 || alpha >= 1.0;
        if before != alpha && (end || (before - alpha).abs() >= SHADE / 2.0) {
            self.color.set_alpha(alpha);
        }
    }

    fn paint(&mut self, color: Color) {
        if self.color != color {
            self.color = color;
        }
    }

    fn flip(&mut self, flipped: bool) {
        if self.flip_x != flipped {
            self.flip_x = flipped;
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

impl Animated {
    /// Une ligne de bonus.png, drifters.png ou traps.png.
    pub fn looped(row: usize, fps: f32) -> Self {
        Self {
            first: row * LOOP,
            frames: LOOP,
            fps,
        }
    }
}

pub fn animate(time: Res<Time>, mut sprites: Query<(&Animated, &mut Sprite)>) {
    for (animation, mut sprite) in &mut sprites {
        let frame = (time.elapsed_secs() * animation.fps) as usize % animation.frames;
        sprite.show(animation.first + frame);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une image remise telle quelle ne passe pas pour nouvelle.
    #[test]
    fn only_real_changes_count() {
        let mut world = World::new();
        let sprite = Sprite::from_atlas_image(Handle::default(), TextureAtlas::default());
        let id = world.spawn(sprite).id();
        let mut changes = |retouch: &dyn Fn(&mut Mut<Sprite>)| {
            world.clear_trackers();
            let mut sprite = world.get_mut::<Sprite>(id).unwrap();
            retouch(&mut sprite);
            sprite.is_changed()
        };
        for same in [
            (&|s: &mut Mut<Sprite>| s.show(0)) as &dyn Fn(&mut Mut<Sprite>),
            &|s| s.fade(1.0),
            &|s| s.paint(Color::WHITE),
            &|s| s.flip(false),
        ] {
            assert!(!changes(same));
        }
        assert!(changes(&|s| s.show(3)) && !changes(&|s| s.show(3)));
        assert!(changes(&|s| s.fade(0.5)) && !changes(&|s| s.fade(0.501)));
        assert!(changes(&|s| s.fade(0.0)) && changes(&|s| s.flip(true)));
    }

    /// Une planche regeneree sans changer ses constantes ici, ou l'inverse.
    #[test]
    fn sheets_match_their_constants() {
        for (name, width, height) in [
            ("night", 34 * night::COLUMNS, 34 * night::ROWS),
            ("night_eyes", 34 * night::COLUMNS, 34 * night::ROWS),
            ("rover", 30 * rover::COUNT, 42),
            ("turtle", 26 * turtle::COUNT, 22),
            ("golem", 42 * golem::COUNT, 50),
            ("bomber", 34 * bomber::COUNT, 46),
            ("bomb", 20 * 2 * SPARKS, 20),
            ("mole", 30 * mole::COUNT, 30),
            ("chameleon", 38 * chameleon::COUNT, 32),
            ("boost", 74 * boost::HALO_FRAMES, 74),
            ("boulder", 20 * TURNS, 20),
            ("beaver", 34 * beaver::COUNT, 34),
            ("log", 30 * TURNS, 40),
            ("snowball", 58 * snowball::COUNT, 58),
            ("treant", 130 * treant::image::COUNT, 130),
            ("root", 30 * treant::image::ROOTS, 46),
            ("tanuki", 50 * tanuki::image::COUNT, 48 * tanuki::COATS),
            (
                "icicle",
                18 * icicle::LOOKS,
                26 * (Theme::DIMENSIONS.len() + 2),
            ),
            ("shark", 46 * night::COLUMNS, 28),
            ("saw", 24 * SAW_FRAMES, 24),
            ("coin", 16 * COIN_FRAMES, 16),
            ("medal", 26 * MEDAL_FRAMES, 26),
            ("bonus", 26 * LOOP, 26 * bonus::ROWS),
            ("drifters", 26 * LOOP, 26 * drifter::ROWS),
            ("power", 18 * power::FIRE_FRAMES, 18),
            ("traps", 26 * LOOP, 26 * trap::ROWS),
            ("gadgets", 18 * LOOP, 18 * gadget::ROWS),
            ("crusher", 34 * 2 * hazard::PRESS_LOOK, 34),
            ("roller", 26 * LOOP, 26),
            ("grinder", 18 * 3, 26),
            ("grinder_face", 38 * scrap::FACES, 15),
            ("chute", 34 * 2, 24),
            ("scrap", 18 * scrap::LOOKS, 18),
            ("liquids", 18 * LOOP, 18 * liquid::ROWS),
            ("spikes", 18 * LOOP, 18 * spike::ROWS),
            ("switches", 18 * switches::COLUMNS, 18),
            ("climbers", 18 * climber::COLUMNS, 18 * climber::ROWS),
            ("ropes", 18 * LOOP, 18 * rigging::ROWS),
            ("crate", 28, 28),
            ("pulleys", 18 * pulley::COLUMNS, 18 * pulley::ROWS),
            ("cactus", 26 * LOOP, 34),
            ("fireball", 16 * LOOP, 16),
            ("grounds", 18 * ground::COLUMNS, 18 * ground::ROWS),
            (
                "tufts",
                18 * tuft::COLUMNS,
                18 * (Theme::DIMENSIONS.len() + 2),
            ),
            ("corals", 34 * coral::COLUMNS, 34 * coral::KINDS),
            ("wreck", 34 * WIND_FRAMES, 34 * wreck::ROWS),
            ("blocks", 18 * LOOP, 18 * block::ROWS),
            ("platforms", 18 * LOOP, 18 * platform::ROWS),
            (
                "wolf",
                (wolf::SIZE.x as usize + 2) * wolf::COLUMNS,
                (wolf::SIZE.y as usize + 2) * wolf::POSES.div_ceil(wolf::COLUMNS),
            ),
            ("wolf_bubble", 74 * LOOP, 74),
            ("cloud", 18 * hazard::CLOUD_FRAMES, 26),
        ] {
            let png = std::fs::read(format!("assets/{name}.png")).unwrap();
            let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
            assert_eq!(
                (side(16), side(20)),
                (width as u32, height as u32),
                "{name}"
            );
        }
    }
}
