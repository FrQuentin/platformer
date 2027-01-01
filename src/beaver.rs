//! Le castor bucheron. Il garde un tronc geant en haut d'une pente et le pousse
//! vers le heros, puis en abat un autre. Si le heros passe derriere lui, il saute
//! par-dessus son tronc pour le pousser de l'autre cote. Un seul saut le bat. Ses
//! mouvements sont dans enemy.rs, et le tronc roule comme la pierre du golem (voir
//! golem.rs). Ses images : generate_beaver.py.

use bevy::prelude::*;

use crate::physics::TILE;

/// Son symbole en memoire. Dans les fichiers, '¡' (voir note.rs).
pub const BEAVER: char = '\u{16}';

/// Il voit loin, surtout en bas de sa colline.
pub const SIGHT: Vec2 = Vec2::new(16.0 * TILE, 10.0 * TILE);
/// Trop pres, il n'a pas la place de pousser : on peut lui sauter dessus.
pub const TOO_NEAR: f32 = 3.5 * TILE;
/// Il s'arc-boute pendant ce temps, puis le tronc part ; son geste finit.
pub const PUSH: f32 = 0.9;
pub const HEAVE: f32 = 0.45;
pub const LOG_SPEED: f32 = 150.0;
/// L'espace entre le tronc et lui.
pub const LOG_GAP: f32 = 2.0;
/// Le temps d'en abattre un autre.
pub const RELOAD: f32 = 1.8;
/// L'elan de son saut par-dessus le tronc.
pub const HOP_OVER: f32 = 470.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        enemy::{Contact, Enemy},
        level::{Level, LevelFile, Levels},
        player::{PLAYER_SIZE, RUN_SPEED},
    };

    const DT: f32 = 1.0 / 60.0;

    /// Un sol de 60 cases, avec un castor colonne 30, et ce qu'on y ajoute.
    fn scene(more: &[(IVec2, char)]) -> (Level, Enemy) {
        let mut file = LevelFile::blank("Essai".into());
        file.paint(IVec2::new(30, 2), BEAVER).unwrap();
        for &(cell, symbol) in more {
            file.paint(cell, symbol).unwrap();
        }
        let level = Level::new(&file);
        let beaver = level.enemies[0].clone();
        (level, beaver)
    }

    fn rolls(beaver: &Enemy) -> bool {
        beaver.boulder.as_ref().is_some_and(|log| !log.waits())
    }

    /// Le tronc attend sans blesser, puis roule vers le heros, a gauche ou a
    /// droite : il saute alors par-dessus.
    #[test]
    fn the_log_rolls_to_the_hero() {
        for side in [-1.0, 1.0] {
            let (level, mut beaver) = scene(&[]);
            let hero = beaver.position + Vec2::new(side * 9.0 * TILE, -5.0);
            let (mut warned, mut hit) = (0, false);
            for _ in 0..400 {
                beaver.act(hero, &level, DT);
                if let Some(log) = &beaver.boulder
                    && log.waits()
                {
                    warned += 1;
                    let touched = beaver.contact(log.position, Vec2::ZERO);
                    assert_ne!(touched, Some(Contact::Boulder));
                }
                if beaver.contact(hero, Vec2::ZERO) == Some(Contact::Boulder) {
                    hit = true;
                    break;
                }
            }
            assert!(warned > 50 && hit, "{side} : {warned} {hit}");
        }
    }

    /// Un seul tronc a la fois, et il lui faut du temps pour le suivant.
    #[test]
    fn it_fells_another_log() {
        let (level, mut beaver) = scene(&[(IVec2::new(22, 2), '#'), (IVec2::new(22, 3), '#')]);
        let hero = beaver.position - 12.0 * TILE * Vec2::X + 3.0 * TILE * Vec2::Y;
        let (mut pushes, mut was) = (Vec::new(), false);
        for frame in 0..60 * 12 {
            beaver.act(hero, &level, DT);
            if rolls(&beaver) && !was {
                pushes.push(frame);
            }
            was = rolls(&beaver);
        }
        assert!(pushes.len() >= 2, "{pushes:?}");
        let wait = pushes[1] - pushes[0];
        assert!(wait as f32 * DT >= RELOAD + PUSH, "{wait}");
    }

    #[test]
    fn one_stomp_beats_it() {
        let (_, mut beaver) = scene(&[]);
        let above = beaver.position + Vec2::Y * 30.0;
        assert_eq!(
            beaver.contact(above, -200.0 * Vec2::Y),
            Some(Contact::Stomp)
        );
        assert!(beaver.take_stomp(above));
    }

    /// La colline du niveau 2 : il guette du sommet, son tronc suit la pente
    /// sans decoller, moins vite que le heros, et se brise contre le tuyau.
    #[test]
    fn its_log_goes_down_the_hill() {
        let levels = Levels::load();
        let level = Level::new(levels.get(2).unwrap());
        let found = level.enemies.iter();
        let mut beaver = found
            .clone()
            .find(|enemy| enemy.kind == crate::enemy::Kind::Beaver)
            .expect("le castor du niveau 2")
            .clone();
        // Au pied de la colline, puis hors de portee du tronc.
        let hero = Vec2::new(357.5 * TILE, 2.0 * TILE + PLAYER_SIZE.y / 2.0);
        let (mut path, mut last) = (Vec::new(), None);
        for _ in 0..60 * 10 {
            beaver.act(hero, &level, DT);
            match &beaver.boulder {
                Some(log) if !log.waits() => {
                    path.push(log.position);
                    last = Some(log.position);
                }
                _ if last.is_some() => break,
                _ => {}
            }
        }
        let end = last.expect("il pousse").x / TILE;
        assert!((352.0..353.5).contains(&end), "{end}");
        let steps = path.windows(2).map(|pair| pair[1] - pair[0]);
        for step in steps {
            assert!(step.x < 0.0 && -step.x < RUN_SPEED * DT, "{step}");
            // Sur la pente, il descend d'autant qu'il avance.
            assert!(step.y > 1.3 * step.x && step.y < 0.1, "{step}");
        }
    }
}
