//! La carapace d'une tortue, une fois lancee : elle fauche les ennemis et casse
//! les briques. Ses mouvements sont dans enemy.rs, avec ceux des autres.

use bevy::prelude::*;

use crate::{
    achievements::Feat,
    art::Art,
    enemy::{Enemy, Look, squash},
    game::{Game, Status},
    level::{Level, brick_sprite},
    particles::float_gain,
    physics::{TILE, overlaps},
    player::Player,
    smash::{Knocked, shatter},
    sound::Sfx,
    times::HitStop,
};

/// Juste apres les mouvements des ennemis.
#[allow(clippy::too_many_arguments)]
pub fn roll_shells(
    mut commands: Commands,
    art: Res<Art>,
    mut game: ResMut<Game>,
    mut level: ResMut<Level>,
    hero: Single<&Transform, With<Player>>,
    mut enemies: Query<(Entity, &mut Enemy, &Look, &mut Sprite)>,
    mut knocked: MessageWriter<Knocked>,
    mut stop: ResMut<HitStop>,
    mut sfx: MessageWriter<Sfx>,
    mut feats: MessageWriter<Feat>,
) {
    if game.status != Status::Playing {
        return;
    }
    let hero = hero.translation.truncate();
    let mut shells = Vec::new();
    for (entity, enemy, ..) in &enemies {
        if enemy.is_lost(hero) {
            commands.entity(entity).despawn();
        } else if enemy.is_spinning() {
            shells.push((entity, enemy.position, enemy.size()));
        }
        let Some(cells) = enemy.bumped() else {
            continue;
        };
        let mut broken = false;
        for cell in cells {
            let Some(brick) = level.break_brick(cell) else {
                continue;
            };
            broken = true;
            commands.entity(brick).despawn();
            let look = brick_sprite(&art, level.theme);
            shatter(&mut commands, (cell.as_vec2() + 0.5) * TILE, &look);
            feats.write(Feat::Brick);
            knocked.write(Knocked(cell));
        }
        sfx.write(if broken { Sfx::Smash } else { Sfx::Shell });
    }

    // Deux carapaces lancees l'une contre l'autre se battent toutes les deux.
    let mut hits = Vec::new();
    for (victim, enemy, look, mut sprite) in &mut enemies {
        let shell = shells.iter().find(|(entity, place, size)| {
            *entity != victim && overlaps(*place, *size, enemy.position, enemy.size())
        });
        let Some(&(shell, ..)) = shell.filter(|_| !enemy.is_lost(hero)) else {
            continue;
        };
        hits.push((shell, enemy.position));
        squash(&mut commands, victim, look, &mut sprite);
        feats.write(Feat::Enemy);
        feats.write_batch(enemy.is_rover().then_some(Feat::Rover));
        sfx.write(Sfx::Stomp);
        stop.hit();
    }
    // 1 piece, puis 2, puis 3...
    for (shell, place) in hits {
        if let Ok((_, mut enemy, ..)) = enemies.get_mut(shell) {
            enemy.mowed += 1;
            game.add_bonus(enemy.mowed);
            float_gain(&mut commands, place, enemy.mowed);
            sfx.write(Sfx::Combo(enemy.mowed));
        }
    }
}
