//! Les petites particules : poussiere, eclats des pieces, et ce qui
//! flotte dans l'air de certains mondes (neige, bulles, braises, sable, feuilles).

use bevy::prelude::*;

use crate::{
    art::Art,
    bits::{Bit, Toss, cloud, impact, throw, throw_small},
    camera::GameCamera,
    graphics::Amount,
    item::Item,
    level::{LevelEntity, Theme},
    physics::{TILE, step},
    settings::Settings,
    smash::{Debris, spawn},
    ui::LARGE,
};

/// Les cases de particles.png (8x8 pixels), dans l'ordre de generate_worlds.py :
/// une petite image, puis une grosse.
mod image {
    pub const SNOW: usize = 0;
    pub const BUBBLE: usize = 2;
    pub const EMBER: usize = 4;
    pub const SAND: usize = 6;
    pub const LEAF: usize = 8;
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
pub struct Gain {
    age: f32,
    /// Pour l'invite (voir mirror.rs).
    #[cfg_attr(not(feature = "steam"), allow(dead_code))]
    pub from: Vec2,
    #[cfg_attr(not(feature = "steam"), allow(dead_code))]
    pub coins: u32,
}

const GAIN_LIFE: f32 = 0.9;

/// "+2" : plus le gain est gros, plus il se voit, et plus il part de haut pour
/// ne pas cacher le precedent.
pub fn float_gain(commands: &mut Commands, hero: Vec2, coins: u32) {
    let rank = coins.min(4) as f32;
    let place = hero + Vec2::Y * (6.0 + 30.0 * rank);
    // Une grande police reduite : nette malgre le zoom de la camera.
    let scale = Vec2::splat(0.5 + 0.08 * rank);
    let text = |color| {
        (
            Text2d::new(format!("+{coins}")),
            TextFont {
                font_size: FontSize::Px(LARGE),
                ..default()
            },
            TextColor(color),
        )
    };
    commands.spawn((
        LevelEntity,
        Gain {
            age: 0.0,
            from: hero,
            coins,
        },
        text(Color::srgb_u8(255, 214, 64)),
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
        gain.age += dt;
        // Il ralentit en montant.
        transform.translation.y += 90.0 * (1.0 - gain.age / GAIN_LIFE).max(0.0) * dt;
        if gain.age >= GAIN_LIFE {
            commands.entity(entity).despawn();
        }
    }
}

/// Les gouttes d'un plongeon.
pub fn splash(commands: &mut Commands, place: Vec2) {
    for i in 0..10 {
        let side = i as f32 / 4.5 - 1.0;
        let toss = Toss {
            velocity: Vec2::new(side * 130.0, 330.0 - 170.0 * side.abs()),
            gravity: 900.0,
            life: 0.75,
        };
        let color = if i % 2 == 0 {
            Color::srgb_u8(196, 240, 255)
        } else {
            Color::srgb_u8(74, 159, 214)
        };
        let from = place + Vec2::X * side * 10.0;
        throw(commands, from, Bit::Goo, color, toss);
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

/// Les bulles que souffle le heros sous l'eau.
pub fn blow_bubbles(commands: &mut Commands, art: &Art, mouth: Vec2, count: usize) {
    for i in 0..count {
        let shift = i as f32 - (count as f32 - 1.0) / 2.0;
        let debris = Debris {
            velocity: Vec2::new(shift * 22.0, 45.0 + 12.0 * i as f32),
            gravity: -50.0,
            spin: 0.0,
            life: 1.1,
            age: 0.0,
        };
        let sprite = picture(art, image::BUBBLE + usize::from(i % 3 == 1));
        spawn(commands, mouth + Vec2::X * shift * 9.0, sprite, debris);
    }
}

fn picture(art: &Art, index: usize) -> Sprite {
    Sprite {
        custom_size: Some(Vec2::splat(16.0)),
        ..art.particles.sprite(index)
    }
}

/// Ce qui flotte dans l'air d'un monde. Il y en a toujours autant : ce qui
/// sort de l'ecran rentre de l'autre cote.
#[derive(Component, Clone, Copy)]
pub struct Drifting {
    /// Sa place de depart, de 0 a 1.
    seed: Vec2,
    /// Montre si les particules demandees depassent ce nombre ; 1 : le normal.
    rank: f32,
    /// Vitesse, en unites par seconde.
    speed: Vec2,
    /// Largeur du balancement.
    sway: f32,
    /// Angle du balancement, pour les feuilles.
    tilt: f32,
    /// Scintille, pour les braises.
    flicker: bool,
}

/// Marge autour de l'ecran, pour entrer et sortir sans etre vu.
const MARGIN: f32 = 24.0;
/// Assez grand pour le recul de la camera devant un boss : si la zone changeait
/// de taille a ce moment, tout glisserait d'un coup.
const SMALLEST: Vec2 = Vec2::new(960.0, 680.0);

fn zone(view: Vec2) -> Vec2 {
    (view + 2.0 * MARGIN).max(SMALLEST)
}

impl Drifting {
    fn swing(&self, clock: f32) -> f32 {
        (clock * 1.3 + self.seed.x * 40.0).sin()
    }

    /// Sa place dans le niveau, toujours autour de l'ecran.
    fn place(&self, clock: f32, camera: Vec2, view: Vec2) -> Vec2 {
        let size = zone(view);
        let corner = camera - size / 2.0;
        let moved = self.seed * size + self.speed * clock - corner;
        let sway = self.sway * self.swing(clock);
        corner
            + Vec2::new(
                moved.x.rem_euclid(size.x) + sway,
                moved.y.rem_euclid(size.y),
            )
    }

    fn alpha(&self, clock: f32) -> f32 {
        if self.flicker {
            0.65 + 0.35 * (clock * 7.0 + self.seed.y * 50.0).sin()
        } else {
            0.85
        }
    }
}

/// La meteo d'un monde.
struct Weather {
    count: usize,
    /// Sa petite image ; la grosse est juste apres.
    image: usize,
    /// Vitesse la plus lente, et ce qui s'y ajoute au hasard.
    speed: Vec2,
    vary: Vec2,
    sway: f32,
    tilt: f32,
}

fn weather(theme: Theme) -> Option<Weather> {
    let (count, image, speed, vary, sway, tilt) = match theme {
        Theme::Ice => (125, image::SNOW, (-14.0, -38.0), (0.0, -40.0), 8.0, 0.0),
        Theme::Ocean => (36, image::BUBBLE, (0.0, 26.0), (0.0, 26.0), 5.0, 0.0),
        Theme::Castle => (60, image::EMBER, (10.0, 30.0), (16.0, 45.0), 12.0, 0.0),
        // Le vent souffle fort, presque a l'horizontale.
        Theme::Desert => (80, image::SAND, (-150.0, -8.0), (-170.0, -14.0), 0.0, 0.0),
        Theme::Meadow => (24, image::LEAF, (-22.0, -24.0), (-20.0, -18.0), 22.0, 0.9),
        _ => return None,
    };
    Some(Weather {
        count,
        image,
        speed: speed.into(),
        vary: vary.into(),
        sway,
        tilt,
    })
}

pub fn spawn_weather(commands: &mut Commands, art: &Art, theme: Theme) {
    let Some(weather) = weather(theme) else {
        return;
    };
    // Toutes sont la ; `drift` cache celles que le joueur ne veut pas.
    for i in 0..(weather.count as f32 * Amount::Many.ratio()) as usize {
        // Bien reparties, sans alignement visible.
        let n = i as f32 + 0.5;
        let seed = Vec2::new((n * 0.754_877_7).fract(), (n * 0.569_840_3).fract());
        let big = usize::from(i % 3 == 0);
        commands.spawn((
            LevelEntity,
            Drifting {
                seed,
                rank: i as f32 / weather.count as f32,
                speed: weather.speed + weather.vary * (n * 0.618_034).fract(),
                sway: weather.sway,
                tilt: weather.tilt,
                flicker: theme == Theme::Castle,
            },
            picture(art, weather.image + big),
            // Devant le decor, derriere le sol.
            Transform::from_xyz(0.0, -1000.0, -1.0),
        ));
    }
}

pub fn drift(
    time: Res<Time>,
    settings: Res<Settings>,
    mut clock: Local<f32>,
    camera: Single<(&Transform, &Projection), With<GameCamera>>,
    mut drifting: Query<(&Drifting, &mut Transform, &mut Sprite), Without<GameCamera>>,
) {
    *clock += step(&time);
    let (camera, projection) = camera.into_inner();
    let Projection::Orthographic(ortho) = projection else {
        return;
    };
    for (particle, mut transform, mut sprite) in &mut drifting {
        let place = particle.place(*clock, camera.translation.truncate(), ortho.area.size());
        transform.translation.x = place.x;
        transform.translation.y = place.y;
        transform.rotation = Quat::from_rotation_z(particle.tilt * particle.swing(*clock));
        // Rien sous terre : les salles secretes sont fermees.
        let wanted = particle.rank < settings.particles.ratio();
        let visible = wanted && place.y > 0.0;
        sprite
            .color
            .set_alpha(if visible { particle.alpha(*clock) } else { 0.0 });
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

    const FLAKE: Drifting = Drifting {
        seed: Vec2::new(0.3, 0.9),
        rank: 0.0,
        speed: Vec2::new(-14.0, -60.0),
        sway: 8.0,
        tilt: 0.0,
        flicker: false,
    };

    #[test]
    fn the_weather_stays_around_the_screen() {
        let view = Vec2::new(853.0, 480.0);
        for i in 0..2000 {
            let camera = Vec2::new(i as f32 * 7.0, 240.0);
            let offset = (FLAKE.place(i as f32 * 0.1, camera, view) - camera).abs();
            let half = zone(view) / 2.0;
            assert!(offset.x <= half.x + FLAKE.sway + 0.1, "{offset}");
            assert!(offset.y <= half.y + 0.1, "{offset}");
        }
        // Quand seule la camera bouge, le flocon ne la suit pas.
        let still = |x| FLAKE.place(1.0, Vec2::new(x, 240.0), view);
        assert!((still(500.0) - still(501.0)).length() < 0.01);
    }

    /// La camera recule de 480 a 538 sur un Mac, et a 624 en 4:3.
    #[test]
    fn nothing_slides_when_the_camera_backs_up() {
        for (aspect, wanted) in [(2880.0 / 1864.0, 538.5), (4.0 / 3.0, 624.0)] {
            let place = |height: f32| {
                let view = Vec2::new(height * aspect, height);
                FLAKE.place(3.0, Vec2::new(14000.0, 240.0), view)
            };
            assert_eq!(place(480.0), place(wanted), "{aspect}");
        }
    }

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
