//! Ce que le heros ramasse : pieces, bonus et points de passage.

use bevy::prelude::*;

use crate::{
    art::{Animated, Art, object},
    level::LevelEntity,
    physics::TILE,
    player::Player,
    sound::Sfx,
};

#[derive(Component, Clone, Copy, PartialEq)]
pub enum Item {
    Coin,
    /// Vaut plusieurs pieces.
    Gem,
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
    /// On repart d'ici apres une mort.
    Checkpoint,
}

pub const GEM_VALUE: u32 = 5;
pub const STAR_TIME: f32 = 8.0;

impl Item {
    pub fn from_symbol(symbol: char) -> Option<Self> {
        Some(match symbol {
            'o' => Self::Coin,
            '$' => Self::Gem,
            'h' => Self::Heart,
            's' => Self::Star,
            'W' => Self::Wings,
            'b' => Self::Bubble,
            '*' => Self::Flame,
            'c' => Self::Checkpoint,
            _ => return None,
        })
    }

    /// Le bruit quand on le ramasse.
    pub fn sound(self) -> Sfx {
        match self {
            Self::Coin => Sfx::Coin,
            Self::Gem => Sfx::Gem,
            Self::Heart => Sfx::Heart,
            Self::Star => Sfx::Star,
            Self::Wings => Sfx::Wings,
            Self::Bubble => Sfx::Bubble,
            Self::Flame => Sfx::Flame,
            Self::Checkpoint => Sfx::Checkpoint,
        }
    }

    pub fn size(self) -> Vec2 {
        match self {
            Self::Coin => Vec2::splat(16.0),
            // Haut, pour ne pas le rater en sautant.
            Self::Checkpoint => Vec2::new(20.0, 160.0),
            _ => Vec2::splat(24.0),
        }
    }
}

pub fn spawn_item(commands: &mut Commands, art: &Art, item: Item, center: Vec2) {
    let sprite = match item {
        Item::Coin => art.coin.sprite(0),
        Item::Gem => art.objects.sprite(object::GEM),
        Item::Heart => art.objects.sprite(object::HEART),
        Item::Star => art.objects.sprite(object::STAR),
        Item::Wings => art.objects.sprite(object::WINGS),
        Item::Bubble => art.objects.sprite(object::SHIELD),
        Item::Flame => art.objects.sprite(object::FLAME),
        Item::Checkpoint => art.objects.sprite(object::CHECKPOINT),
    };
    let mut entity = commands.spawn((
        LevelEntity,
        item,
        sprite,
        Transform::from_translation(center.extend(1.0)),
    ));
    let animation = match item {
        Item::Coin => (0, 4, 8.0),
        Item::Flame => (object::FLAME, 2, 6.0),
        _ => return,
    };
    let (first, frames, fps) = animation;
    entity.insert(Animated { first, frames, fps });
}

/// Ce que porte le heros, dessine sur lui.
#[derive(Component)]
pub enum Aura {
    Bubble,
    Wings,
}

pub fn spawn_auras(player: &mut ChildSpawnerCommands, art: &Art) {
    for (aura, index, size, position) in [
        (Aura::Wings, object::WINGS, 1.3, Vec3::new(0.0, 4.0, -0.5)),
        (Aura::Bubble, object::BUBBLE, 1.4, Vec3::new(0.0, 0.0, 0.5)),
    ] {
        player.spawn((
            aura,
            Sprite {
                custom_size: Some(Vec2::splat(TILE * size)),
                ..art.objects.sprite(index)
            },
            Transform::from_translation(position),
            Visibility::Hidden,
        ));
    }
}

pub fn update_auras(player: Single<&Player>, mut auras: Query<(&Aura, &mut Visibility)>) {
    for (aura, mut visibility) in &mut auras {
        let worn = match aura {
            Aura::Bubble => player.bubble,
            Aura::Wings => player.wings,
        };
        visibility.set_if_neq(if worn {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
