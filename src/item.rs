//! Ce que le heros ramasse : pieces, bonus et points de passage.

use std::hash::{BuildHasher, RandomState};

use bevy::prelude::*;

use crate::{
    art::{Animated, Art, COIN_FRAMES, MEDAL_FRAMES, bonus},
    checkpoint,
    hero::Acting,
    level::{LevelEntity, Theme},
    note::{EGG, EGG_BLOCK},
    physics::{TILE, step},
    player::Player,
    sound::Sfx,
    tanuki,
};

#[derive(Component, Clone, Copy, PartialEq)]
pub enum Item {
    Coin,
    /// Vaut plusieurs pieces.
    Gem,
    /// Une des trois grosses pieces du niveau (voir medal.rs).
    Medal(usize),
    /// Rend une vie (ou des pieces si on les a toutes).
    Heart,
    /// Invincible un moment, et ecrase les ennemis au contact.
    Star,
    /// Un second saut en l'air, jusqu'a la prochaine mort.
    Wings,
    /// Encaisse un coup.
    Bubble,
    /// Une charge de dash.
    Flame,
    /// Le feu de renard : il peut en lancer, jusqu'a la prochaine mort.
    Fox,
    /// Des flammes tournent autour de lui un moment.
    Ring,
    /// Foudroie tous les ennemis a l'ecran.
    Thunder,
    /// La pleine lune : il devient loup, jusqu'au prochain coup.
    Moon,
    /// L'oeuf du tanuki (voir tanuki.rs).
    Egg,
    /// On repart d'ici apres une mort.
    Checkpoint,
}

pub const GEM_VALUE: u32 = 5;
pub const STAR_TIME: f32 = 8.0;

/// Les blocs surprise : leur symbole, et celui du bonus qui en sort. En jeu, ils
/// ressemblent tous au bloc "?", qui donne une piece.
const GIFTS: [(char, char); 11] = [
    ('3', 's'),
    ('4', 'W'),
    ('5', 'b'),
    ('6', 'r'),
    ('7', 'n'),
    ('8', 't'),
    ('9', 'h'),
    ('0', '*'),
    ('&', '$'),
    (':', '+'),
    (EGG_BLOCK, EGG),
];

/// Le symbole du bonus que cache ce bloc.
pub fn content(block: char) -> Option<char> {
    let mut gifts = GIFTS.iter();
    gifts.find(|gift| gift.0 == block).map(|gift| gift.1)
}

/// Le bloc qui cache ce bonus.
pub fn wrapped(item: char) -> Option<char> {
    let mut gifts = GIFTS.iter();
    gifts.find(|gift| gift.1 == item).map(|gift| gift.0)
}

/// Ce bloc s'ouvre-t-il d'un coup de tete ?
pub fn is_lucky(block: char) -> bool {
    matches!(block, '?' | '=') || content(block).is_some()
}

/// La taille d'une grosse piece a l'ecran : elle depasse de sa case.
const MEDAL: f32 = 1.5 * TILE;

/// De combien ecarter une grosse piece du sol et des murs qui touchent sa case,
/// pour qu'elle ne s'y enfonce pas. Entre deux murs, elle reste au milieu.
pub fn medal_shift(is_solid: impl Fn(IVec2) -> bool) -> Vec2 {
    let push = |step: IVec2| if is_solid(step) { 1.0 } else { 0.0 };
    let along = |step: IVec2| push(-step) - push(step);
    Vec2::new(along(IVec2::X), along(IVec2::Y)) * (MEDAL - TILE) / 2.0
}

impl Item {
    /// Un des bonus des blocs surprise, au hasard.
    pub fn random() -> Self {
        // Chaque `RandomState` a sa propre graine.
        let number = RandomState::new().hash_one(0) as usize;
        let (_, symbol) = GIFTS[number % GIFTS.len()];
        Self::from_symbol(symbol).unwrap_or(Self::Coin)
    }

    pub fn from_symbol(symbol: char) -> Option<Self> {
        Some(match symbol {
            'o' => Self::Coin,
            '$' => Self::Gem,
            // Numerotees une fois le niveau lu.
            'U' => Self::Medal(0),
            'h' => Self::Heart,
            's' => Self::Star,
            'W' => Self::Wings,
            'b' => Self::Bubble,
            '*' => Self::Flame,
            'r' => Self::Fox,
            'n' => Self::Ring,
            't' => Self::Thunder,
            '+' => Self::Moon,
            'c' => Self::Checkpoint,
            EGG => Self::Egg,
            _ => return None,
        })
    }

    /// Ce que cache ce bloc surprise.
    pub fn inside(block: char) -> Option<Self> {
        content(block).and_then(Self::from_symbol)
    }

    /// Le bruit quand on le ramasse.
    pub fn sound(self) -> Sfx {
        match self {
            Self::Coin => Sfx::Coin,
            Self::Gem => Sfx::Gem,
            Self::Medal(_) => Sfx::Medal,
            Self::Heart => Sfx::Heart,
            Self::Star => Sfx::Star,
            Self::Wings => Sfx::Wings,
            Self::Bubble => Sfx::Bubble,
            Self::Flame => Sfx::Flame,
            // L'eclair ne tonne qu'en frappant (voir power.rs).
            Self::Fox | Self::Ring | Self::Thunder => Sfx::Power,
            Self::Moon => Sfx::Howl,
            Self::Checkpoint => Sfx::Checkpoint,
            Self::Egg => Sfx::Hatch,
        }
    }

    pub fn size(self) -> Vec2 {
        match self {
            Self::Coin => Vec2::splat(16.0),
            Self::Medal(_) => Vec2::splat(40.0),
            // Haut, pour ne pas le rater en sautant.
            Self::Checkpoint => Vec2::new(20.0, 160.0),
            _ => Vec2::splat(24.0),
        }
    }
}

/// Il sort de son bloc : on ne peut pas encore le prendre.
#[derive(Component)]
pub struct Emerging {
    age: f32,
    block: Vec2,
}

const EMERGE: f32 = 0.35;

/// Le bonus d'un bloc "?", dont voici le centre.
pub fn spawn_gift(commands: &mut Commands, art: &Art, item: Item, block: Vec2) {
    let gift = spawn_item(commands, art, item, block);
    commands.entity(gift).insert((
        Emerging { age: 0.0, block },
        // Derriere le bloc.
        Transform::from_translation(block.extend(-0.2)),
    ));
}

pub fn raise_gifts(
    mut commands: Commands,
    time: Res<Time>,
    mut gifts: Query<(Entity, &mut Emerging, &mut Transform)>,
) {
    for (entity, mut gift, mut transform) in &mut gifts {
        gift.age += step(&time);
        let part = (gift.age / EMERGE).min(1.0);
        transform.translation.y = gift.block.y + TILE * part;
        // Plus large que le bloc : il grandit en sortant.
        transform.scale = Vec3::splat(0.5 + 0.5 * part);
        if part == 1.0 {
            transform.translation.z = 1.0;
            commands.entity(entity).remove::<Emerging>();
        }
    }
}

impl Item {
    pub fn sprite(self, art: &Art, theme: Theme) -> Sprite {
        match self {
            Item::Coin => art.coin.sprite(0),
            Item::Gem => art.bonus.looped(bonus::GEM),
            Item::Medal(_) => Sprite {
                custom_size: Some(Vec2::splat(MEDAL)),
                ..art.medal.sprite(0)
            },
            Item::Heart => art.bonus.looped(bonus::HEART),
            Item::Star => art.bonus.looped(bonus::STAR),
            Item::Wings => art.bonus.looped(bonus::WINGS),
            Item::Bubble => art.bonus.looped(bonus::SHIELD),
            Item::Flame => art.bonus.looped(bonus::FLAME),
            Item::Fox => art.bonus.looped(bonus::FOX),
            Item::Ring => art.bonus.looped(bonus::RING),
            Item::Thunder => art.bonus.looped(bonus::THUNDER),
            Item::Moon => art.bonus.looped(bonus::MOON),
            Item::Checkpoint => checkpoint::sprite(art, theme),
            Item::Egg => Sprite {
                custom_size: Some(tanuki::SIZE.as_vec2() * 2.0),
                ..art.tanuki.sprite(tanuki::image::EGG)
            },
        }
    }
}

pub fn spawn_item(commands: &mut Commands, art: &Art, item: Item, center: Vec2) -> Entity {
    let mut sprite = item.sprite(art, Theme::default());
    // Tout de suite a la couleur de son tanuki : l'editeur n'anime rien.
    if let Some(atlas) = sprite.texture_atlas.as_mut().filter(|_| item == Item::Egg) {
        atlas.index = tanuki::egg(center);
    }
    let mut entity = commands.spawn((
        LevelEntity,
        item,
        sprite,
        Transform::from_translation(center.extend(1.0)),
    ));
    let animation = match item {
        Item::Coin => Animated {
            first: 0,
            frames: COIN_FRAMES,
            fps: 14.0,
        },
        Item::Medal(_) => Animated {
            first: 0,
            frames: MEDAL_FRAMES,
            fps: 10.0,
        },
        Item::Gem => Animated::looped(bonus::GEM, 8.0),
        Item::Heart => Animated::looped(bonus::HEART, 9.0),
        Item::Star => Animated::looped(bonus::STAR, 9.0),
        Item::Wings => Animated::looped(bonus::WINGS, 10.0),
        Item::Bubble => Animated::looped(bonus::SHIELD, 8.0),
        Item::Flame => Animated::looped(bonus::FLAME, 11.0),
        Item::Fox => Animated::looped(bonus::FOX, 10.0),
        Item::Ring => Animated::looped(bonus::RING, 11.0),
        Item::Thunder => Animated::looped(bonus::THUNDER, 9.0),
        Item::Moon => Animated::looped(bonus::MOON, 8.0),
        Item::Egg => Animated {
            first: tanuki::egg(center),
            frames: 4,
            fps: 6.0,
        },
        // Il a sa propre animation (voir checkpoint.rs).
        Item::Checkpoint => return entity.id(),
    };
    entity.insert(animation).id()
}

/// Ce que porte le heros, dessine sur lui.
#[derive(Component)]
pub enum Aura {
    Bubble,
    /// Celle du loup : elle a sa propre image.
    WolfBubble,
    Wings,
}

pub fn spawn_auras(player: &mut ChildSpawnerCommands, art: &Art) {
    let worn = |sprite: Sprite, size: f32| Sprite {
        custom_size: Some(Vec2::splat(size)),
        ..sprite
    };
    let big = Sprite {
        custom_size: Some(Vec2::splat(144.0)),
        ..art.wolf_bubble.sprite(0)
    };
    for (aura, sprite, animation, position) in [
        (
            Aura::Wings,
            worn(art.bonus.looped(bonus::WORN_WINGS), 60.0),
            Animated::looped(bonus::WORN_WINGS, 12.0),
            Vec3::new(0.0, 9.0, -0.5),
        ),
        (
            Aura::Bubble,
            worn(art.bonus.looped(bonus::WORN_BUBBLE), 66.0),
            Animated::looped(bonus::WORN_BUBBLE, 8.0),
            Vec3::new(0.0, 6.0, 0.5),
        ),
        (
            Aura::WolfBubble,
            big,
            Animated::looped(0, 8.0),
            Vec3::new(0.0, 26.0, 0.5),
        ),
    ] {
        player.spawn((
            aura,
            sprite,
            animation,
            Transform::from_translation(position),
            Visibility::Hidden,
        ));
    }
}

pub fn update_auras(
    hero: Single<(&Player, &Acting)>,
    mut auras: Query<(&Aura, &mut Transform, &mut Visibility)>,
) {
    let (player, acting) = *hero;
    let wolf = player.looks_wolf();
    // Trop large pour un tuyau.
    let bubble = player.shows_bubble() && player.trip.is_none();
    for (aura, mut transform, mut visibility) in &mut auras {
        // Devant un mur, l'image du heros recule : ce qu'il porte aussi.
        transform.translation.x = acting.shift;
        let worn = match aura {
            Aura::Bubble => bubble && !wolf,
            Aura::WolfBubble => bubble && wolf,
            Aura::Wings => {
                // Sur le dos du loup, derriere son cou.
                let side = if player.facing_left { 1.0 } else { -1.0 };
                let (x, y) = if wolf {
                    (side * 20.0, 42.0)
                } else {
                    (side * 4.0, 10.0)
                };
                transform.translation.x += x;
                transform.translation.y = y;
                player.wings && !player.awaits(Item::Wings)
            }
        };
        visibility.set_if_neq(if worn {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Devant un mur, l'image du heros recule : sa bulle, ses ailes et ses
    /// flammes reculent d'autant.
    #[test]
    fn what_he_wears_steps_back_with_him() {
        use crate::power::{Glow, update_glows};
        use bevy::ecs::system::RunSystemOnce;

        for wolf in [false, true] {
            let places = [0.0, -30.0, 12.0].map(|shift| {
                let mut world = World::new();
                world.init_resource::<Time>();
                let mut player = Player::default();
                (player.wolf, player.bubble, player.wings) = (wolf, true, true);
                (player.ring, player.shots) = (9.0, 3);
                let mut acting = Acting::default();
                acting.shift = shift;
                world.spawn((player, acting));
                let auras = [Aura::Bubble, Aura::WolfBubble, Aura::Wings].map(|aura| {
                    world
                        .spawn((aura, Transform::default(), Visibility::Hidden))
                        .id()
                });
                let glows = [Glow::Tail, Glow::Ring(0), Glow::Ring(1)].map(|glow| {
                    let place = (Transform::default(), Visibility::Hidden);
                    world.spawn((glow, Sprite::default(), place)).id()
                });
                // Deux fois : le recul ne s'ajoute pas a chaque image.
                for _ in 0..2 {
                    world.run_system_once(update_auras).unwrap();
                    world.run_system_once(update_glows).unwrap();
                }
                let all = auras.into_iter().chain(glows);
                let place = |entity| world.get::<Transform>(entity).unwrap().translation.x;
                all.map(place).collect::<Vec<_>>()
            });
            for (index, still) in places[0].iter().enumerate() {
                assert!((places[1][index] - still + 30.0).abs() < 0.01, "{index}");
                assert!((places[2][index] - still - 12.0).abs() < 0.01, "{index}");
            }
        }
    }

    #[test]
    fn mystery_blocks_give_any_bonus() {
        let drawn: Vec<_> = (0..2000).map(|_| Item::random()).collect();
        for (block, _) in GIFTS {
            let item = Item::inside(block).unwrap();
            assert!(drawn.contains(&item), "{block}");
        }
    }
}
