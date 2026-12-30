//! Un pouvoir ramasse : le jeu se fige un instant, comme pour le loup (voir
//! wolf.rs). Le heros brandit le bonus et grossit par a-coups, en clignotant,
//! devant une lueur ; puis le bonus fond sur lui, et le pouvoir apparait.
//! Quand sa bulle encaisse un coup, c'est l'inverse : il rapetisse, le bouclier
//! lui echappe en clignotant, et elle eclate.

use bevy::prelude::*;

use crate::{
    art::Art,
    hero::Acting,
    item::Item,
    level::{Level, Theme},
    particles::{puff, sparkle, tone},
    physics::step,
    player::{PLAYER_SIZE, Player},
    second::Orders,
    sound::Sfx,
};

/// Sa taille en plus, un a-coup apres l'autre.
const SWELL: [f32; 9] = [0.12, 0.0, 0.22, 0.06, 0.32, 0.14, 0.38, 0.24, 0.1];
/// Le meme nombre d'a-coups quand il perd sa bulle : il rapetisse.
const SHRINK: [f32; SWELL.len()] = [0.3, 0.1, 0.24, 0.02, 0.14, -0.08, 0.04, -0.14, -0.04];
const BEAT: f32 = 0.065;
const LENGTH: f32 = SWELL.len() as f32 * BEAT;
/// Le loup est deja bien assez grand.
const WOLF_SWELL: f32 = 0.4;
/// Le bonus reste en l'air jusque-la, puis rejoint le heros.
const HOLD: f32 = 0.62 * LENGTH;
/// La hauteur ou il le brandit : renard, puis loup.
const HEIGHTS: [f32; 2] = [58.0, 104.0];

/// La lueur, boost.png : quatre images ou ses rayons tournent.
pub const HALO: UVec2 = UVec2::splat(72);
pub const HALO_FRAMES: usize = 4;

#[derive(Clone, Copy)]
pub struct Boost {
    item: Item,
    elapsed: f32,
    /// Il perd ce pouvoir.
    lost: bool,
}

impl Boost {
    fn beat(&self) -> usize {
        (self.elapsed / BEAT) as usize
    }

    fn swell(&self) -> f32 {
        let sizes = if self.lost { SHRINK } else { SWELL };
        sizes.get(self.beat()).copied().unwrap_or(0.0)
    }

    /// Un a-coup sur deux, il s'illumine de la couleur du bonus.
    pub fn tint(&self) -> Color {
        if self.beat() % 2 == 1 {
            return Color::WHITE;
        }
        let tone = tone(self.item).to_linear();
        let light = |part: f32| 0.6 + 4.0 * part;
        Color::linear_rgb(light(tone.red), light(tone.green), light(tone.blue))
    }

    /// Le pouvoir perdu clignote, d'abord sur lui, puis en s'en allant.
    fn blinks(&self) -> bool {
        self.lost && self.beat() % 2 == 1
    }

    /// La hauteur et la taille du bonus brandi.
    fn held(&self, height: f32) -> (f32, f32) {
        if self.lost {
            // Il quitte le heros, de plus en plus lentement.
            let left = 1.0 - (self.elapsed / LENGTH).min(1.0);
            return (height * (1.0 - left * left), 0.7 + 0.5 * (1.0 - left));
        }
        if self.elapsed < HOLD {
            // Il jaillit un peu trop haut, puis se pose.
            let part = (self.elapsed / 0.12).min(1.0);
            let bounce = 1.0 + 0.35 * (part * std::f32::consts::PI).sin();
            return (height * part * bounce, 0.6 + 0.6 * part);
        }
        let part = ((self.elapsed - HOLD) / (LENGTH - HOLD)).min(1.0);
        (height * (1.0 - part * part), 1.2 - 0.9 * part)
    }
}

impl Player {
    /// Un pouvoir merite sa mise en scene ; pas une piece, ni un coeur. La lune
    /// a deja la sienne, et un pouvoir qu'il porte encore ne change rien.
    pub fn deserves_boost(&self, item: Item) -> bool {
        match item {
            Item::Star | Item::Fox | Item::Ring | Item::Thunder => true,
            Item::Wings => !self.wings,
            Item::Bubble => !self.bubble,
            _ => false,
        }
    }

    pub fn start_boost(&mut self, item: Item) {
        self.boost = Some(Boost {
            item,
            elapsed: 0.0,
            lost: false,
        });
    }

    /// Sa bulle a pris le coup pour lui.
    pub fn lose_bubble(&mut self) {
        self.bubble = false;
        self.boost = Some(Boost {
            item: Item::Bubble,
            elapsed: 0.0,
            lost: true,
        });
    }

    /// La bulle a montrer autour de lui : elle clignote avant d'eclater.
    pub fn shows_bubble(&self) -> bool {
        match self.boost {
            Some(boost) if boost.lost => !boost.blinks(),
            _ => self.bubble && !self.awaits(Item::Bubble),
        }
    }

    pub fn is_losing(&self) -> bool {
        self.boost.is_some_and(|boost| boost.lost)
    }

    /// Ce pouvoir est encore dans ses mains : on ne le montre pas sur lui.
    pub fn awaits(&self, item: Item) -> bool {
        self.boost.is_some_and(|boost| boost.item == item)
    }

    /// De combien il grossit, sans entrer dans le plafond a `free` de ses pieds.
    pub fn swell(&self, free: f32, tall: f32) -> f32 {
        let part = if self.wolf { WOLF_SWELL } else { 1.0 };
        let wanted = self.boost.map_or(0.0, |boost| boost.swell() * part);
        wanted.min((free / tall - 1.0).max(0.0))
    }
}

/// Pour figer le niveau pendant ce temps.
pub fn is_boosted(players: Query<&Player>) -> bool {
    players.iter().any(|player| player.boost.is_some())
}

/// Enfants du heros : la lueur derriere lui, et le bonus au-dessus.
#[derive(Component)]
pub enum Show {
    Halo,
    Held,
}

pub fn spawn_shows(hero: &mut ChildSpawnerCommands, art: &Art) {
    let halo = Sprite {
        custom_size: Some(HALO.as_vec2() * 2.0),
        ..art.boost.sprite(0)
    };
    let held = Item::Star.sprite(art, Theme::default());
    for (show, sprite, depth) in [(Show::Halo, halo, -0.7), (Show::Held, held, 0.7)] {
        hero.spawn((
            show,
            sprite,
            Transform::from_xyz(0.0, 0.0, depth),
            Visibility::Hidden,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
pub fn play_boost(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    level: Res<Level>,
    mut heroes: Query<(Entity, &Transform, &mut Player, &Acting, &Orders), Without<Show>>,
    mut sfx: MessageWriter<Sfx>,
    mut shows: Query<(
        &ChildOf,
        &Show,
        &mut Sprite,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    for (hero, place, mut player, acting, orders) in &mut heroes {
        let (wolf, grounded) = (player.wolf, player.grounded);
        if orders.jump && player.boost.is_some() {
            player.remember_jump(); // il sautera des que le jeu reprend
        }
        if let Some(boost) = &mut player.boost {
            boost.elapsed += step(&time);
            if boost.elapsed >= LENGTH {
                let center = place.translation.truncate();
                sparkle(&mut commands, center, boost.item);
                if boost.lost {
                    sfx.write(Sfx::Pop);
                } else if grounded {
                    let feet = center - Vec2::Y * PLAYER_SIZE.y / 2.0;
                    puff(&mut commands, feet, level.theme, true);
                }
                player.boost = None;
            }
        }
        let boost = player.boost;
        for (parent, show, mut sprite, mut transform, mut visibility) in &mut shows {
            if parent.parent() != hero {
                continue;
            }
            let Some(boost) = boost else {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            };
            let gone = boost.blinks() && matches!(show, Show::Held);
            visibility.set_if_neq(if gone {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
            let (height, scale) = match show {
                Show::Halo => {
                    let fade = (boost.elapsed / 0.1).min((LENGTH - boost.elapsed) / 0.15);
                    sprite.color = tone(boost.item).with_alpha(0.85 * fade.clamp(0.0, 1.0));
                    if let Some(atlas) = &mut sprite.texture_atlas {
                        atlas.index = boost.beat() % HALO_FRAMES;
                    }
                    if wolf { (30.0, 1.6) } else { (6.0, 1.0) }
                }
                Show::Held => {
                    *sprite = boost.item.sprite(&art, Theme::default());
                    boost.held(HEIGHTS[usize::from(wolf)])
                }
            };
            // Droit, meme si le heros penche.
            let upright = place.rotation.inverse();
            let offset = upright * Vec3::Y * height;
            (transform.translation.x, transform.translation.y) =
                (offset.x + acting.shift, offset.y);
            transform.rotation = upright;
            transform.scale = Vec3::splat(scale);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Il grossit par a-coups, mais jamais dans un plafond.
    #[test]
    fn he_swells_but_not_through_ceilings() {
        let mut player = Player::default();
        assert_eq!(player.swell(f32::INFINITY, 32.0), 0.0);
        player.start_boost(Item::Star);
        let mut most: f32 = 0.0;
        for frame in 0..40 {
            player.boost.as_mut().unwrap().elapsed = frame as f32 / 60.0;
            most = most.max(player.swell(f32::INFINITY, 32.0));
            assert_eq!(player.swell(32.0, 32.0), 0.0);
        }
        assert_eq!(most, 0.38);
    }

    /// Le coup lui prend sa bulle : elle clignote, il rapetisse, et le bouclier
    /// s'en va.
    #[test]
    fn a_lost_bubble_blinks_away() {
        let mut player = Player::default();
        player.bubble = true;
        assert!(player.shows_bubble() && !player.is_losing());
        player.lose_bubble();
        assert!(!player.bubble && player.is_losing() && player.shows_bubble());
        let start = player.boost.unwrap();
        assert!(start.held(46.0).0 < 0.1 && start.swell() > 0.2);
        let late = Boost {
            elapsed: LENGTH - 0.01,
            ..start
        };
        assert!(late.held(46.0).0 > 45.0 && late.swell() < 0.0);
        player.boost = Some(Boost {
            elapsed: 1.5 * BEAT,
            ..start
        });
        assert!(!player.shows_bubble());
        player.boost = None;
        assert!(!player.shows_bubble());
    }

    /// Le bonus finit sur lui ; ce qu'il porte deja ne fige pas le jeu.
    #[test]
    fn only_new_powers_stop_the_game() {
        let boost = |elapsed| Boost {
            item: Item::Fox,
            elapsed,
            lost: false,
        };
        assert!(boost(0.2).held(46.0).0 > 40.0);
        assert!(boost(LENGTH).held(46.0).0 < 0.1);
        let mut player = Player::default();
        assert!(player.deserves_boost(Item::Wings) && player.deserves_boost(Item::Bubble));
        (player.wings, player.bubble) = (true, true);
        for item in [
            Item::Wings,
            Item::Bubble,
            Item::Coin,
            Item::Heart,
            Item::Moon,
        ] {
            assert!(!player.deserves_boost(item));
        }
    }
}
