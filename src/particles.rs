//! Les petites particules : poussiere, eclats des pieces, bulles... Ce qui flotte
//! dans l'air de chaque monde est dans weather.rs.

use bevy::prelude::*;

use crate::{
    art::Art,
    bits::{Bit, Toss, cloud, impact, throw, throw_small},
    item::Item,
    level::{LevelEntity, Theme},
    physics::{TILE, step},
    ui::LARGE,
};

/// Les cases de particles.png (8x8 pixels), dans l'ordre de generate_worlds.py :
/// une petite image, puis une grosse. Les blanches se teintent.
pub mod image {
    pub const SNOW: usize = 0;
    pub const BUBBLE: usize = 2;
    pub const EMBER: usize = 4;
    pub const SAND: usize = 6;
    pub const LEAF: usize = 8;
    /// Un grain, et un petit eclat en croix.
    pub const MOTE: usize = 10;
    pub const GLINT: usize = 12;
    /// Une graine de pissenlit.
    pub const SEED: usize = 14;
    pub const FEATHER: usize = 16;
    pub const PETAL: usize = 18;
    /// Un vermicelle en sucre.
    pub const SUGAR: usize = 20;
    pub const PIXEL: usize = 22;
    /// Une trainee, la tete a gauche.
    pub const STREAK: usize = 24;
    pub const SPRAY: usize = 26;
    pub const COUNT: usize = 28;
}

/// La poussiere a la couleur du sol, pour se voir sur les decors clairs.
fn dust_color(theme: Theme) -> Color {
    match theme {
        Theme::Desert | Theme::Island => Color::srgb_u8(240, 212, 150),
        Theme::Ice => Color::srgb_u8(250, 253, 255),
        Theme::Clouds => Color::srgb_u8(186, 170, 230),
        Theme::Candy => Color::srgb_u8(226, 130, 180),
        Theme::Meadow | Theme::Pirate => Color::srgb_u8(226, 206, 172),
        _ => Color::srgb_u8(190, 186, 204),
    }
}

/// Un nuage sous les pieds : au depart d'un saut, plus large a l'atterrissage.
pub fn puff(commands: &mut Commands, feet: Vec2, theme: Theme, landing: bool) {
    let (speed, count) = if landing { (75.0, 3) } else { (40.0, 2) };
    for side in [-1.0, 1.0] {
        for i in 0..count {
            let i = i as f32;
            let toss = Toss {
                velocity: Vec2::new(side * (speed + 30.0 * i), 45.0 - 14.0 * i),
                gravity: 40.0,
                life: 0.36 - 0.05 * i,
            };
            let place = feet + Vec2::new(side * (4.0 + 4.0 * i), 5.0);
            throw(commands, place, Bit::Dust, dust_color(theme), toss);
        }
    }
}

/// La fumee d'un canon.
pub fn smoke(commands: &mut Commands, muzzle: Vec2) {
    let color = Color::srgb_u8(214, 208, 220);
    cloud(commands, muzzle, color);
    for i in 0..5 {
        let i = i as f32;
        let toss = Toss {
            velocity: Vec2::from_angle(i * 1.3) * (32.0 + 9.0 * i) + Vec2::Y * 18.0,
            gravity: -30.0,
            life: 0.6,
        };
        throw(commands, muzzle, Bit::Dust, color, toss);
    }
}

/// Un bloc de glace en mille morceaux.
pub fn ice_shards(commands: &mut Commands, place: Vec2) {
    let colors = [
        Color::srgb_u8(143, 212, 246),
        Color::WHITE,
        Color::srgb_u8(90, 164, 220),
    ];
    shards(commands, place, Bit::Shard, colors);
}

/// Les morceaux d'une stalactite, aux couleurs de son monde (voir HANGING dans
/// generate_traps.py).
pub fn icicle_shards(commands: &mut Commands, place: Vec2, theme: Theme) {
    let colors = match theme {
        Theme::Meadow => [0xb47c4c, 0x7cd048, 0x684028],
        Theme::Cave => [0x7c6c90, 0xff8a2c, 0x42365a],
        Theme::Desert => [0xeab868, 0xffe8b0, 0xa06830],
        Theme::Ice => [0x8fd4f6, 0xffffff, 0x5aa4dc],
        Theme::Haunted => [0x9858c8, 0x7ca050, 0x4c2470],
        Theme::Clouds => [0xffe460, 0xffffff, 0xe8922c],
        Theme::Factory => [0xb4c0d0, 0xffc830, 0x586480],
        Theme::Space => [0x80f0d0, 0xe0fff4, 0x1c8088],
        Theme::Candy => [0xf04c70, 0xffffff, 0xffb0d0],
        Theme::Ocean => [0xf4a0d0, 0xff9c80, 0x904088],
        Theme::Neon => [0xff48b8, 0x60f8ff, 0x6c2c9c],
        Theme::Castle => [0x8c8898, 0xff6048, 0x484454],
        Theme::Island => [0xb8b888, 0x68c858, 0x68684c],
        Theme::Pirate => [0xdce4f0, 0xffd84c, 0x78849c],
    };
    let colors = colors.map(|hex| Srgba::from_u8_array_no_alpha(rgb(hex)).into());
    shards(commands, place, Bit::Shard, colors);
}

/// Le bord s'effrite sous ses pieds : quelques cailloux tombent dans le vide,
/// du cote `side`, aux couleurs de la case `under` qui le porte. D'un nuage, il
/// ne se detache que des flocons.
pub fn crumble(
    commands: &mut Commands,
    (edge, under): (Vec2, Vec2),
    side: f32,
    theme: Theme,
    cloud: bool,
) {
    commands.queue(move |world: &mut World| {
        let (bit, colors) = if cloud {
            (Bit::Dust, [Color::WHITE; 3])
        } else {
            let colors = tile_colors(world, under);
            (Bit::Shard, colors.unwrap_or([dust_color(theme); 3]))
        };
        let mut commands = world.commands();
        for i in 0..6 {
            // Un peu au hasard, mais toujours pareil.
            let luck = (i as f32 * 0.618_034 + 0.2).fract();
            let toss = Toss {
                velocity: Vec2::new(side * (8.0 + 62.0 * luck), 70.0 - 22.0 * (i % 4) as f32),
                gravity: if bit == Bit::Dust { 160.0 } else { 700.0 },
                life: 0.6 + 0.3 * luck,
            };
            let place = edge + Vec2::new(side * 8.0 * luck, -3.0 - 3.0 * (i % 3) as f32);
            throw_small(&mut commands, place, bit, colors[i % 3], toss);
        }
        world.flush();
    });
}

/// Les couleurs de la case dont voici le dessus, lues dans son image.
fn tile_colors(world: &mut World, top: Vec2) -> Option<[Color; 3]> {
    let center = top - Vec2::Y * TILE / 2.0;
    let mut tiles = world.query_filtered::<(&Sprite, &Transform), With<LevelEntity>>();
    let (sprite, _) = tiles
        .iter(world)
        .filter(|(sprite, _)| sprite.custom_size == Some(Vec2::splat(TILE)))
        .map(|(sprite, place)| (sprite, (place.translation.truncate() - center).abs()))
        .filter(|(_, away)| away.x <= TILE / 2.0 && away.y < TILE / 4.0)
        .min_by(|a, b| a.1.length().total_cmp(&b.1.length()))?;
    let atlas = sprite.texture_atlas.as_ref()?;
    let layouts = world.get_resource::<Assets<TextureAtlasLayout>>()?;
    let cell = layouts.get(&atlas.layout)?.textures.get(atlas.index)?;
    shades(world.resource::<Assets<Image>>().get(&sprite.image)?, *cell)
}

/// Une couleur sombre, une moyenne et une claire de ce morceau d'image, sans
/// son contour ni ses reflets.
fn shades(image: &Image, cell: URect) -> Option<[Color; 3]> {
    let mut colors: Vec<_> = (cell.min.y..cell.max.y)
        .flat_map(|y| (cell.min.x..cell.max.x).map(move |x| (x, y)))
        .filter_map(|(x, y)| image.get_color_at(x, y).ok())
        .filter(|color| color.alpha() > 0.9)
        .collect();
    colors.sort_by(|a, b| a.luminance().total_cmp(&b.luminance()));
    let at = |part: f32| colors.get((colors.len() as f32 * part) as usize).copied();
    Some([at(0.35)?, at(0.6)?, at(0.85)?])
}

fn rgb(hex: u32) -> [u8; 3] {
    let [_, red, green, blue] = hex.to_be_bytes();
    [red, green, blue]
}

/// La coquille d'un oeuf.
pub fn egg_shell(commands: &mut Commands, place: Vec2) {
    let colors = [
        Color::srgb_u8(250, 238, 212),
        Color::WHITE,
        Color::srgb_u8(176, 132, 96),
    ];
    impact(commands, place);
    shards(commands, place, Bit::Shard, colors);
}

/// Ce qui reste d'une meduse.
pub fn jelly_bits(commands: &mut Commands, place: Vec2) {
    let colors = [
        Color::srgb_u8(245, 139, 224),
        Color::srgb_u8(255, 224, 250),
        Color::srgb_u8(176, 74, 168),
    ];
    impact(commands, place);
    shards(commands, place, Bit::Goo, colors);
}

/// Des eclats de ferraille, rouille et acier.
pub fn scrap_bits(commands: &mut Commands, place: Vec2) {
    let colors = [
        Color::srgb_u8(176, 96, 56),
        Color::srgb_u8(208, 216, 232),
        Color::srgb_u8(255, 210, 74),
    ];
    shards(commands, place, Bit::Shard, colors);
}

/// Le feu de renard qui eclate.
pub fn violet_bits(commands: &mut Commands, place: Vec2) {
    let colors = [
        Color::srgb_u8(160, 76, 240),
        Color::srgb_u8(236, 208, 255),
        Color::srgb_u8(96, 36, 180),
    ];
    shards(commands, place, Bit::Flame, colors);
}

/// Ce qui reste d'une plante carnivore, a ses couleurs (voir `Plant::colors`).
pub fn leaves(commands: &mut Commands, place: Vec2, colors: [Color; 3]) {
    impact(commands, place);
    shards(commands, place, Bit::Leaf, colors);
}

/// Elle remue dans son tuyau, sous les pieds du heros : des feuilles en giclent
/// des deux cotes. `place` : le milieu du haut du tuyau.
pub fn rustle(commands: &mut Commands, place: Vec2, colors: [Color; 3]) {
    for i in 0..6 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let toss = Toss {
            velocity: Vec2::new(side * (50.0 + 22.0 * i as f32), 200.0 - 18.0 * i as f32),
            gravity: 800.0,
            life: 0.5,
        };
        // Surtout du vert, et un petale.
        let color = colors[if i == 3 { 0 } else { 1 }];
        throw(
            commands,
            place + Vec2::new(side * 14.0, 4.0),
            Bit::Leaf,
            color,
            toss,
        );
    }
}

fn shards(commands: &mut Commands, place: Vec2, bit: Bit, colors: [Color; 3]) {
    for i in 0..10 {
        let away = Vec2::from_angle(i as f32 / 10.0 * std::f32::consts::TAU);
        // Une flamme monte et s'eteint ; le reste retombe.
        let toss = if bit == Bit::Flame {
            Toss {
                velocity: away * 95.0,
                gravity: -90.0,
                life: 0.4 + 0.05 * (i % 3) as f32,
            }
        } else {
            Toss {
                velocity: away * Vec2::new(150.0, 130.0) + Vec2::Y * 130.0,
                gravity: 800.0,
                life: 0.6 + 0.08 * (i % 3) as f32,
            }
        };
        throw(commands, place + away * 8.0, bit, colors[i % 3], toss);
    }
}

/// Un gain qui monte au-dessus du heros, en secondes.
#[derive(Component)]
pub struct Gain(f32);

const GAIN_LIFE: f32 = 0.9;

/// "+2" : plus le gain est gros, plus il se voit, et plus il part de haut pour
/// ne pas cacher le precedent.
pub fn float_gain(commands: &mut Commands, hero: Vec2, coins: u32) {
    let color = Color::srgb_u8(255, 214, 64);
    float_text(commands, hero, format!("+{coins}"), coins, color);
}

/// En rouge : on vient de le voler.
pub fn float_loss(commands: &mut Commands, hero: Vec2, words: &str) {
    float_text(commands, hero, words.into(), 2, Color::srgb_u8(255, 96, 88));
}

fn float_text(commands: &mut Commands, hero: Vec2, words: String, rank: u32, color: Color) {
    let rank = rank.min(4) as f32;
    let place = hero + Vec2::Y * (6.0 + 30.0 * rank);
    // Une grande police reduite : nette malgre le zoom de la camera.
    let scale = Vec2::splat(0.5 + 0.08 * rank);
    let text = |color| {
        (
            Text2d::new(words.clone()),
            TextFont {
                font_size: FontSize::Px(LARGE),
                ..default()
            },
            TextColor(color),
        )
    };
    commands.spawn((
        LevelEntity,
        Gain(0.0),
        text(color),
        Transform::from_translation(place.extend(5.0)).with_scale(scale.extend(1.0)),
        // `Text2dShadow` passerait devant les chiffres.
        children![(
            text(Color::srgb_u8(40, 24, 48)),
            Transform::from_xyz(4.0, -4.0, -0.1),
        )],
    ));
}

pub fn move_gains(
    mut commands: Commands,
    time: Res<Time>,
    mut gains: Query<(Entity, &mut Gain, &mut Transform)>,
) {
    let dt = step(&time);
    for (entity, mut gain, mut transform) in &mut gains {
        gain.0 += dt;
        // Il ralentit en montant.
        transform.translation.y += 90.0 * (1.0 - gain.0 / GAIN_LIFE).max(0.0) * dt;
        if gain.0 >= GAIN_LIFE {
            commands.entity(entity).despawn();
        }
    }
}

/// Le sable ou la neige qui s'envole de son pelage quand il s'ebroue.
pub fn dust_off(commands: &mut Commands, ears: Vec2, color: Color) {
    for i in 0..8 {
        let luck = (i as f32 * 0.618_034 + 0.2).fract();
        // De chaque cote, pour qu'on le voie s'ebrouer.
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let toss = Toss {
            velocity: Vec2::new(side * (70.0 + 80.0 * luck), 20.0 + 90.0 * luck),
            gravity: 260.0,
            life: 0.35 + 0.25 * luck,
        };
        let place = ears + Vec2::new(side * (16.0 + 6.0 * luck), -4.0 * i as f32);
        throw_small(commands, place, Bit::Dust, color, toss);
    }
}

/// Les gouttes qui giclent de ses oreilles quand il s'ebroue.
pub fn shake_off(commands: &mut Commands, ears: Vec2) {
    for i in 0..9 {
        let luck = (i as f32 * 0.618_034 + 0.2).fract();
        let side = i as f32 / 4.0 - 1.0;
        let toss = Toss {
            velocity: Vec2::new(side * (90.0 + 90.0 * luck), 90.0 + 130.0 * luck),
            gravity: 800.0,
            life: 0.32 + 0.2 * luck,
        };
        let color = if i % 2 == 0 {
            Color::srgb_u8(196, 240, 255)
        } else {
            Color::srgb_u8(74, 159, 214)
        };
        let place = ears + Vec2::new(side * 12.0, 6.0 * luck);
        throw_small(commands, place, Bit::Goo, color, toss);
    }
}

/// La couleur d'un objet ramasse.
pub fn tone(item: Item) -> Color {
    match item {
        Item::Fox | Item::Ring => Color::srgb_u8(178, 104, 255),
        Item::Coin | Item::Medal(_) | Item::Star | Item::Thunder => Color::srgb_u8(255, 214, 64),
        Item::Gem => Color::srgb_u8(70, 220, 180),
        Item::Heart => Color::srgb_u8(240, 70, 90),
        Item::Flame | Item::Bubble => Color::srgb_u8(110, 200, 255),
        Item::Moon => Color::srgb_u8(185, 200, 255),
        Item::Wings | Item::Checkpoint | Item::Egg => Color::WHITE,
    }
}

/// Les eclats d'un objet ramasse, a sa couleur.
pub fn sparkle(commands: &mut Commands, center: Vec2, item: Item) {
    let color = tone(item);
    for i in 0..8 {
        let direction = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 8.0);
        // Un eclat sur deux est blanc et plus lent.
        let (color, speed, life) = if i % 2 == 0 {
            (color, 130.0, 0.45)
        } else {
            (Color::WHITE, 80.0, 0.35)
        };
        let toss = Toss {
            velocity: direction * speed,
            gravity: 160.0,
            life,
        };
        throw(
            commands,
            center + direction * 8.0,
            Bit::Twinkle,
            color,
            toss,
        );
    }
}

pub fn picture(art: &Art, index: usize) -> Sprite {
    Sprite {
        custom_size: Some(Vec2::splat(16.0)),
        ..art.particles.sprite(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::ground;
    use bevy::{
        asset::RenderAssetUsages,
        image::{CompressedImageFormats, ImageSampler, ImageType},
    };

    /// Sur le sable, les cailloux sont couleur sable, et pas verts.
    #[test]
    fn pebbles_have_the_color_of_the_ground() {
        let bytes = std::fs::read("assets/grounds.png").unwrap();
        let image = Image::from_buffer(
            &bytes,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::Default,
            RenderAssetUsages::default(),
        )
        .unwrap();
        let index = ground::image(Theme::Island, IVec2::ZERO, ground::TOP) as u32;
        let columns = ground::COLUMNS as u32;
        let corner = UVec2::new(index % columns, index / columns) * 18 + 1;
        let cell = URect::from_corners(corner, corner + 16);
        for color in shades(&image, cell).unwrap() {
            let color = color.to_srgba();
            assert!(
                color.red > color.green && color.green > color.blue + 0.1,
                "{color:?}"
            );
        }
    }
}
