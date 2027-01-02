//! Les particules dessinees (bits.png, voir generate_bits.py) : l'eclair d'un
//! coup, les nuages, et ce qui reste d'un ennemi : gelee, plumes, boulons...

use bevy::prelude::*;

use crate::{
    art::Art,
    boss,
    enemy::Kind,
    level::{Level, LevelEntity, Theme},
    physics::TILE,
    smash::Debris,
};

/// Une ligne de bits.png, dans le meme ordre.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bit {
    Impact,
    Cloud,
    Dust,
    Goo,
    Feather,
    Fur,
    Leaf,
    Gear,
    Bolt,
    Shard,
    Quill,
    Bone,
    Star,
    Bubble,
    Flame,
    Twinkle,
    /// La buee (voir breath.rs), et celle des petites betes.
    Breath,
    Wisp,
    /// Une caresse (voir cuddle.rs).
    Heart,
    /// Il a peur (voir fear.rs).
    Sweat,
    /// Leurs occupations (voir pastime.rs) : la sieste, la dispute, le ballon.
    Snooze,
    Grumble,
    Ball,
    /// Il fredonne (voir hum.rs) : une croche, et deux.
    Note,
    Notes,
}

impl Bit {
    /// Son image seule, pour qui la deplace lui-meme.
    pub fn sprite(self, art: &Art, frame: usize) -> Sprite {
        Sprite {
            custom_size: Some(Vec2::splat(2.0 * SIDE as f32)),
            ..art.bits.sprite(self as usize * FRAMES + frame)
        }
    }
}

pub const ROWS: u32 = Bit::Notes as u32 + 1;
pub const FRAMES: usize = 8;
pub const SIDE: u32 = 32;
/// Images par seconde de ce qui tournoie.
const TUMBLE: f32 = 16.0;

/// Une particule dessinee, et l'image ou elle commence a tournoyer : elles ne
/// tournent pas toutes ensemble.
#[derive(Component, Clone, Copy)]
pub struct Film(Bit, usize);

impl Film {
    /// Il tournoie jusqu'a la fin ; les autres jouent leurs images une fois.
    pub fn tumbles(self) -> bool {
        use Bit::*;
        matches!(
            self.0,
            Feather | Fur | Leaf | Gear | Bolt | Shard | Quill | Bone | Star | Ball
        )
    }

    /// Il rebondit sur le sol.
    pub fn bounces(self) -> bool {
        self.0 == Bit::Goo || (self.tumbles() && !self.floats())
    }

    /// Il tombe doucement.
    fn floats(self) -> bool {
        matches!(self.0, Bit::Feather | Bit::Fur | Bit::Leaf)
    }

    /// Il en faut un, et un seul : les reglages n'y touchent pas.
    pub fn alone(self) -> bool {
        matches!(
            self.0,
            Bit::Impact
                | Bit::Cloud
                | Bit::Heart
                | Bit::Sweat
                | Bit::Snooze
                | Bit::Grumble
                | Bit::Ball
        )
    }

    /// Ses images sont surtout grises (MID, dans generate_bits.py) : on les
    /// eclaire pour retrouver la couleur demandee, et de vrais reflets.
    fn tint(self, color: Color) -> Color {
        // Le ballon a deja ses couleurs.
        if self.0 == Bit::Ball {
            color
        } else if self.tumbles() || matches!(self.0, Bit::Goo | Bit::Flame) {
            let bright = color.to_linear();
            let light = |part: f32| part * 1.32;
            Color::linear_rgb(light(bright.red), light(bright.green), light(bright.blue))
        } else {
            color
        }
    }

    pub fn image(self, age: f32, life: f32) -> usize {
        let frame = if self.tumbles() {
            ((age * TUMBLE) as usize + self.1) % FRAMES
        } else {
            ((age / life * FRAMES as f32) as usize).min(FRAMES - 1)
        };
        self.0 as usize * FRAMES + frame
    }
}

/// Le mouvement d'une particule.
#[derive(Clone, Copy, Default)]
pub struct Toss {
    pub velocity: Vec2,
    pub gravity: f32,
    pub life: f32,
}

pub fn throw(commands: &mut Commands, place: Vec2, bit: Bit, color: Color, toss: Toss) {
    commands.queue(move |world: &mut World| add(world, place, bit, color, toss));
}

/// Pareil, mais deux fois plus petit : une goutte, un gravier.
pub fn throw_small(commands: &mut Commands, place: Vec2, bit: Bit, color: Color, toss: Toss) {
    commands.queue(move |world: &mut World| add_sized(world, place, bit, color, toss, 1.0));
}

fn add(world: &mut World, place: Vec2, bit: Bit, color: Color, toss: Toss) {
    add_sized(world, place, bit, color, toss, 2.0);
}

fn add_sized(world: &mut World, place: Vec2, bit: Bit, color: Color, toss: Toss, scale: f32) {
    let Some(art) = world.get_resource::<Art>() else {
        return;
    };
    let film = Film(
        bit,
        (toss.velocity.x.abs() + toss.velocity.y.abs()) as usize,
    );
    let sprite = Sprite {
        custom_size: Some(Vec2::splat(scale * SIDE as f32)),
        color: film.tint(color),
        ..art.bits.sprite(film.image(0.0, toss.life))
    };
    let depth = if bit == Bit::Impact { 3.6 } else { 3.5 };
    world.spawn((
        LevelEntity,
        film,
        Debris {
            velocity: toss.velocity,
            gravity: toss.gravity,
            spin: 0.0,
            life: toss.life,
            age: 0.0,
        },
        sprite,
        Transform::from_translation(place.extend(depth)),
    ));
}

/// L'eclair d'un coup.
pub fn impact(commands: &mut Commands, place: Vec2) {
    commands.queue(move |world: &mut World| flash(world, place));
}

fn flash(world: &mut World, place: Vec2) {
    let toss = Toss {
        life: 0.32,
        ..default()
    };
    add(world, place, Bit::Impact, Color::WHITE, toss);
}

/// Un nuage qui se disperse.
pub fn cloud(commands: &mut Commands, place: Vec2, color: Color) {
    let toss = Toss {
        velocity: Vec2::Y * 16.0,
        gravity: 0.0,
        life: 0.5,
    };
    throw(commands, place, Bit::Cloud, color, toss);
}

/// Ce qui reste de quelqu'un : deux sortes de morceaux, et leurs couleurs.
#[derive(Clone, Copy, Debug)]
pub struct Remains([(Bit, u32); 2]);

/// Un ennemi en laisse autant.
const PIECES: usize = 9;

/// Une ligne par monde, dans l'ordre de `Theme` ; dessus, les six premiers
/// `Kind`. Les couleurs de leurs images dans foes.png.
#[rustfmt::skip]
const FOES: [[(Bit, u32); 6]; Theme::Pirate as usize + 1] = {
    use Bit::*;
    [
        [(Goo, 0x5fc850), (Quill, 0xa0683c), (Goo, 0x4688e6), (Leaf, 0xe03c5a), (Shard, 0x7a6ed2), (Fur, 0xffcd28)],
        [(Flame, 0xe6502d), (Quill, 0xdc5a32), (Goo, 0xc85a46), (Leaf, 0xff823c), (Shard, 0xd25a3c), (Fur, 0x8c5ac8)],
        [(Shard, 0xe0a069), (Quill, 0xd2a05a), (Fur, 0xe6b478), (Leaf, 0xff78a0), (Shard, 0x3ca0aa), (Fur, 0xffcd28)],
        [(Fur, 0xc3d2e6), (Quill, 0x78bef5), (Fur, 0xf0f5ff), (Leaf, 0x82c8ff), (Feather, 0x5a6ea8), (Feather, 0xfff8e8)],
        [(Fur, 0xa38cb4), (Quill, 0x78649b), (Fur, 0x8470b4), (Leaf, 0xf08c32), (Fur, 0x87644f), (Fur, 0x8c5ac8)],
        [(Fur, 0xfff8e8), (Quill, 0xffd24b), (Feather, 0xffdc46), (Leaf, 0x78a0f0), (Shard, 0x78b4f0), (Fur, 0xffcd28)],
        [(Gear, 0xaab4c8), (Quill, 0xa0aac3), (Gear, 0xaab4c8), (Gear, 0xc86446), (Shard, 0xf0963c), (Gear, 0xf0b43c)],
        [(Goo, 0x78d25a), (Quill, 0xb4bed2), (Goo, 0xaa78e6), (Leaf, 0x5ae6d2), (Shard, 0x5ac896), (Gear, 0xb4bed2)],
        [(Goo, 0xff5a78), (Quill, 0xf578b4), (Fur, 0x965a37), (Leaf, 0xf05a96), (Shard, 0xff8cbe), (Leaf, 0xff82d2)],
        [(Shard, 0xff643c), (Quill, 0x6e4baa), (Goo, 0x4688e6), (Leaf, 0xf0648c), (Shard, 0x7a6ed2), (Shard, 0xff8c3c)],
        [(Gear, 0x46dce6), (Quill, 0xd746b4), (Goo, 0xff5ac8), (Gear, 0x46dce6), (Shard, 0xb464ff), (Gear, 0xff5ac8)],
        [(Fur, 0x82788c), (Quill, 0x6e6e87), (Goo, 0xb43c46), (Leaf, 0xb43c78), (Fur, 0x786c8a), (Flame, 0xf06432)],
        [(Shard, 0x4696eb), (Quill, 0x6e4baa), (Goo, 0x50be5a), (Leaf, 0xff7850), (Fur, 0xc87d5a), (Feather, 0xeb3c46)],
        [(Bone, 0xfff8e8), (Quill, 0x50a0a5), (Fur, 0x5a5a78), (Leaf, 0xa05ad2), (Fur, 0x9b8c82), (Feather, 0xfff8e8)],
    ]
};

fn color(hex: u32) -> Color {
    let [_, red, green, blue] = hex.to_be_bytes();
    Color::srgb_u8(red, green, blue)
}

/// La meme couleur, plus claire.
fn paler(hex: u32) -> u32 {
    let bytes = hex.to_be_bytes().map(|part| part + (255 - part) / 2);
    u32::from_be_bytes(bytes) & 0xff_ffff
}

impl Remains {
    pub fn of(kind: Kind, theme: Theme) -> Self {
        let (bit, main) = match kind {
            Kind::Rover => (Bit::Gear, 0xdce1eb),
            Kind::Bat => (Bit::Fur, 0x8c5ac8),
            Kind::Snake => (Bit::Shard, 0x78be5a),
            Kind::Stag => (Bit::Fur, 0xa0683c),
            Kind::Shark => (Bit::Shard, 0x7d9bc3),
            Kind::Turtle => (Bit::Shard, 0x3cb46e),
            Kind::Golem => (Bit::Shard, 0xa47062),
            Kind::Bomber => (Bit::Fur, 0x707490),
            Kind::Mole => (Bit::Fur, 0x5c689e),
            Kind::Chameleon => (Bit::Shard, 0x4abe78),
            Kind::Beaver => (Bit::Fur, 0xb06c3e),
            Kind::Snowball => (Bit::Shard, 0xc6def8),
            Kind::Treant => (Bit::Leaf, 0xc45264),
            foe => FOES[theme as usize][foe as usize],
        };
        let second = match (bit, kind) {
            // Des engrenages et des vis, des petales et des feuilles.
            (Bit::Gear, _) => (Bit::Bolt, paler(main)),
            (_, Kind::Spitter) => (Bit::Leaf, 0x5abe50),
            (Bit::Quill, _) => (Bit::Fur, paler(main)),
            // La lave qui l'animait.
            (_, Kind::Golem) => (Bit::Flame, 0xff7a24),
            // Ses dents.
            (_, Kind::Shark) => (Bit::Bone, 0xfff8e8),
            _ => (bit, paler(main)),
        };
        Self([(bit, main), second])
    }

    /// Le cameleon camoufle : les couleurs de generate_chameleon.py, dans
    /// l'ordre de `Theme::row`.
    pub fn of_camouflage(theme: Theme) -> Self {
        const SKINS: [u32; 14] = [
            0xa06c40, 0x6a6088, 0xd8a058, 0x7cb0dc, 0x4c4064, 0xc0b0ec, 0x68707e, 0x8084a0,
            0xf4a8cc, 0xc4b074, 0x3a2470, 0x70424e, 0xe8cc8c, 0x925e38,
        ];
        let skin = SKINS[theme.row()];
        Self([(Bit::Shard, skin), (Bit::Shard, paler(skin))])
    }

    /// Les ecailles et les dents d'un piranha.
    pub fn of_piranha() -> Self {
        Self([(Bit::Shard, 0xff7a4a), (Bit::Bone, 0xfff8e8)])
    }

    pub fn of_boss(kind: boss::Kind) -> Self {
        Self(match kind {
            boss::Kind::Scarab => [(Bit::Shard, 0x1e8c8c), (Bit::Star, 0xffcd28)],
            boss::Kind::Queen => [(Bit::Fur, 0xffcd28), (Bit::Fur, 0x55465f)],
            boss::Kind::Jelly => [(Bit::Goo, 0xff6eaa), (Bit::Goo, 0xfff5e6)],
            boss::Kind::Kuro => [(Bit::Flame, 0xa04cf0), (Bit::Fur, 0x645a8c)],
            boss::Kind::Captain => [(Bit::Star, 0xffcd28), (Bit::Bone, 0xfff8e8)],
            boss::Kind::Kraken => [(Bit::Goo, 0xc8374f), (Bit::Goo, 0x5a3c96)],
        })
    }

    /// L'eclair, puis `count` morceaux tout autour.
    fn burst(self, world: &mut World, center: Vec2, count: usize) {
        let level = world.get_resource::<Level>();
        let water = level.is_some_and(|level| level.swims(center));
        flash(world, center);
        for i in 0..count {
            let (bit, hex) = self.0[usize::from(i % 3 == 2)];
            // En eventail, sans deux morceaux qui se suivent.
            let part = (i as f32 * 0.618_034 + 0.3).fract();
            let angle = std::f32::consts::PI * (0.04 + 0.92 * part);
            let speed = 150.0 + 40.0 * (i % 4) as f32;
            let away = Vec2::from_angle(angle);
            let mut toss = Toss {
                velocity: away * speed + Vec2::Y * 90.0,
                gravity: 800.0,
                life: 0.7 + 0.07 * (i % 4) as f32,
            };
            if Film(bit, 0).floats() {
                toss.gravity = 330.0;
                toss.velocity *= 0.8;
            } else if bit == Bit::Flame {
                toss.gravity = -60.0;
                toss.velocity = away * 0.5 * speed;
            }
            // L'eau freine tout.
            if water {
                toss.velocity *= 0.7;
                toss.gravity *= 0.3;
                toss.life *= 1.3;
            }
            add(world, center + away * 6.0, bit, color(hex), toss);
        }
        for i in 0..if water { 5 } else { 0 } {
            let shift = i as f32 - 2.0;
            let toss = Toss {
                velocity: Vec2::new(24.0 * shift, 50.0 + 14.0 * (i % 3) as f32),
                gravity: -40.0,
                life: 0.8 + 0.1 * (i % 3) as f32,
            };
            let place = center + Vec2::X * shift * 7.0;
            add(world, place, Bit::Bubble, Color::WHITE, toss);
        }
    }

    pub fn scatter(self, commands: &mut Commands, center: Vec2, count: usize) {
        commands.queue(move |world: &mut World| self.burst(world, center, count));
    }

    /// La ou se trouve cet ennemi.
    pub fn scatter_from(self, commands: &mut Commands, enemy: Entity) {
        commands.queue(move |world: &mut World| {
            if let Some(place) = world.get::<Transform>(enemy) {
                let center = place.translation.truncate();
                self.burst(world, center, PIECES);
            }
        });
    }
}

/// Un boss vaincu eclate, un peu partout sur lui.
pub fn blow_up(commands: &mut Commands, kind: boss::Kind, center: Vec2, size: Vec2, clock: f32) {
    let shift = Vec2::from_angle(clock * 5.0) * size * 0.3;
    cloud(commands, center - shift, Color::WHITE);
    Remains::of_boss(kind).scatter(commands, center + shift, 12);
}

/// La vitesse apres un rebond sur le sol ; `None` : il ne touche rien.
pub fn bounce(level: &Level, place: Vec2, velocity: Vec2, dt: f32) -> Option<Vec2> {
    // Le bas du morceau.
    let foot = place - Vec2::Y * TILE / 5.0;
    let lands = velocity.y < 0.0
        && level.is_ground(foot + velocity * dt)
        && !level.is_ground(foot + Vec2::Y * 4.0);
    lands.then(|| Vec2::new(velocity.x * 0.6, (velocity.y * -0.45).max(0.0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    #[test]
    fn the_sheet_matches() {
        let png = std::fs::read("assets/bits.png").unwrap();
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        let cell = SIDE + 2;
        assert_eq!([side(16), side(20)], [cell * FRAMES as u32, cell * ROWS]);
    }

    /// Aucune image ne deborde sur la ligne d'une autre particule.
    #[test]
    fn a_film_stays_on_its_row() {
        for bit in [Bit::Impact, Bit::Goo, Bit::Gear, Bit::Twinkle] {
            for i in 0..=20 {
                let image = Film(bit, 3).image(0.05 * i as f32, 1.0);
                assert_eq!(image / FRAMES, bit as usize, "{bit:?}");
            }
        }
    }

    /// Un morceau rebondit de moins en moins, sans traverser le sol.
    #[test]
    fn pieces_bounce_on_the_ground() {
        const DT: f32 = 1.0 / 60.0;
        let level = Level::new(Levels::load().get(1).unwrap());
        let start = level.start;
        let (mut place, mut velocity) = (start + Vec2::Y * 40.0, Vec2::ZERO);
        let mut bounces = 0;
        for _ in 0..90 {
            velocity.y -= 800.0 * DT;
            if let Some(after) = bounce(&level, place, velocity, DT) {
                assert!(after.y < velocity.y.abs());
                velocity = after;
                bounces += 1;
            }
            place += velocity * DT;
            assert!(!level.is_ground(place), "{place}");
        }
        assert!(bounces > 1);
    }
}
