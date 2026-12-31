//! La Taupinouille : une taupe cachee sous sa motte de terre, une paquerette
//! sur la tete. Quand le heros approche, la motte tremble, puis elle jaillit et
//! lui court apres. Ses mouvements sont dans enemy.rs, avec ceux des autres. Ses
//! images : generate_mole.py.

use bevy::prelude::*;

use crate::{
    bits::{Bit, Toss, throw_small},
    enemy::Enemy,
    physics::{GRAVITY, step},
    times::LevelTime,
};

/// Son symbole en memoire. Dans les fichiers, '£' (voir note.rs).
pub const MOLE: char = '\u{14}';

const SOIL: Color = Color::srgb(0.57, 0.38, 0.24);
/// Une motte vole tous les...
const CRUMBS: f32 = 0.07;

/// La terre vole quand elle creuse, puis quand elle jaillit. Juste apres les
/// mouvements des ennemis.
pub fn throw_soil(
    mut commands: Commands,
    time: Res<Time>,
    now: Res<LevelTime>,
    moles: Query<&Enemy>,
) {
    let dt = step(&time);
    if dt <= 0.0 {
        return;
    }
    let now = now.seconds();
    for mole in &moles {
        let feet = mole.position - Vec2::Y * mole.size().y / 2.0;
        if mole.bursts_out() {
            for i in 0..9 {
                let angle = std::f32::consts::PI * (i as f32 + 0.5) / 9.0;
                let speed = Vec2::new(130.0, 260.0 + 30.0 * (i % 3) as f32);
                let toss = Toss {
                    velocity: Vec2::from_angle(angle) * speed,
                    gravity: GRAVITY / 2.0,
                    life: 0.6,
                };
                throw_small(&mut commands, feet + Vec2::Y * 8.0, Bit::Shard, SOIL, toss);
            }
        } else if mole.stirs() && (now / CRUMBS) as i32 != ((now - dt) / CRUMBS) as i32 {
            let side = if (now / CRUMBS) as i32 % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            let toss = Toss {
                velocity: Vec2::new(side * 60.0, 150.0),
                gravity: GRAVITY / 2.0,
                life: 0.4,
            };
            let place = feet + Vec2::new(side * 12.0, 8.0);
            throw_small(&mut commands, place, Bit::Shard, SOIL, toss);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        enemy::Contact,
        level::{Level, LevelFile, Levels},
        physics::TILE,
        player::PLAYER_SIZE,
    };

    const DT: f32 = 1.0 / 60.0;

    /// Un sol de 60 cases, et la taupe colonne 30.
    fn scene() -> (Level, Enemy) {
        let mut file = LevelFile::blank("Essai".into());
        file.paint(IVec2::new(30, 2), MOLE).unwrap();
        let level = Level::new(&file);
        let mole = level.enemies[0].clone();
        (level, mole)
    }

    fn hero(mole: &Enemy, tiles: f32) -> Vec2 {
        Vec2::new(
            mole.position.x + tiles * TILE,
            2.0 * TILE + PLAYER_SIZE.y / 2.0,
        )
    }

    /// Loin, elle reste cachee ; et cachee, elle ne blesse personne.
    #[test]
    fn it_hides_until_the_hero_is_near() {
        let (level, mut mole) = scene();
        let far = hero(&mole, -9.0);
        (0..300).for_each(|_| mole.act(far, &level, DT));
        assert!(mole.is_buried() && !mole.stirs() && !mole.can_fear());
        let above = hero(&mole, 0.0);
        assert_eq!(mole.contact(above, Vec2::ZERO), None);
        assert_eq!(mole.contact(above, -200.0 * Vec2::Y), None);
    }

    /// La motte tremble d'abord. Puis elle rattrape un heros immobile.
    #[test]
    fn it_warns_then_chases() {
        for side in [-1.0, 1.0] {
            let (level, mut mole) = scene();
            let hero = hero(&mole, side * 3.5);
            let warned = (0..200)
                .take_while(|_| {
                    mole.act(hero, &level, DT);
                    mole.is_buried()
                })
                .count();
            assert!(warned as f32 * DT > 0.45, "{warned}");
            let caught = (0..200).any(|_| {
                mole.act(hero, &level, DT);
                mole.contact(hero, Vec2::ZERO) == Some(Contact::Body)
            });
            assert!(caught, "{side}");
        }
    }

    /// Jaillir juste sous ses pieds ne le blesse pas tout de suite.
    #[test]
    fn it_is_harmless_while_it_bursts_out() {
        let (level, mut mole) = scene();
        let hero = hero(&mole, 0.0);
        while mole.is_buried() {
            mole.act(hero, &level, DT);
        }
        assert!(mole.bursts_out());
        for _ in 0..15 {
            assert_ne!(mole.contact(hero, Vec2::ZERO), Some(Contact::Body));
            mole.act(hero, &level, DT);
            assert!(!mole.bursts_out(), "une seule fois");
        }
    }

    /// Un seul saut suffit.
    #[test]
    fn one_stomp_beats_it() {
        let (level, mut mole) = scene();
        let near = hero(&mole, 3.0);
        (0..90).for_each(|_| mole.act(near, &level, DT));
        let above = mole.position + Vec2::Y * 26.0;
        assert_eq!(mole.contact(above, -200.0 * Vec2::Y), Some(Contact::Stomp));
        assert!(mole.take_stomp(above));
    }

    /// Celles des niveaux sont posees sur du sol, loin du depart.
    #[test]
    fn the_first_levels_have_some() {
        let levels = Levels::load();
        for number in [1, 2] {
            let level = Level::new(levels.get(number).unwrap());
            let moles = level.enemies.iter().filter(|foe| foe.is_buried());
            let places: Vec<_> = moles.map(|mole| mole.position).collect();
            assert!(places.len() >= 3, "niveau {number}");
            for place in places {
                assert!(level.is_ground(place - Vec2::Y * TILE));
                assert!(place.x > level.spawn.x + 15.0 * TILE);
            }
        }
    }
}
