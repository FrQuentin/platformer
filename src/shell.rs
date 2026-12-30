//! La carapace d'une tortue. Le heros la pousse, ou la ramasse et la lance avec
//! la touche de l'attaque vers le bas. Une fois lancee, elle fauche les ennemis
//! et casse les briques. Ses mouvements sont dans enemy.rs, avec ceux des autres.

use bevy::prelude::*;

use crate::{
    achievements::Feat,
    art::Art,
    enemy::{Enemy, Look, squash},
    game::{Game, Status},
    level::{Level, brick_sprite},
    particles::float_gain,
    physics::{TILE, overlaps},
    player::{PLAYER_SIZE, Player},
    second::{Cast, Orders, Spot},
    smash::{Knocked, shatter},
    sound::Sfx,
    times::HitStop,
};

/// Il la ramasse d'aussi loin en appuyant ; en gardant la touche, juste avant de
/// la toucher.
const REACH: f32 = 26.0;
const TOUCH: f32 = 9.0;
/// Ou il la porte : devant lui, un peu au-dessus de ses pieds.
const AHEAD: f32 = 26.0;
const LIFT: f32 = 4.0;

/// La place d'une carapace dans ses pattes : contre un mur, elle recule.
pub fn in_paws(level: &Level, hero: Vec2, size: Vec2, side: f32) -> Vec2 {
    let y = hero.y + (size.y - PLAYER_SIZE.y) / 2.0 + LIFT;
    let free = |ahead: f32| {
        let x = hero.x + side * (ahead + size.x / 2.0);
        [-0.5, 0.5].iter().all(|end| {
            let corner = Vec2::new(x, y + end * (size.y - 2.0));
            !level.is_solid((corner / TILE).floor().as_ivec2())
        })
    };
    // Elle est plus large que lui : tout contre, elle passe un peu derriere.
    let mut ahead = AHEAD;
    while ahead > -6.0 && !free(ahead) {
        ahead -= 2.0;
    }
    Vec2::new(hero.x + side * ahead, y)
}

/// Avant les mouvements du heros : la touche ne sert alors qu'a ca.
pub fn grab_shell(
    game: Res<Game>,
    mut heroes: Query<(&Transform, &mut Player, &Orders)>,
    mut enemies: Query<&mut Enemy>,
    mut sfx: MessageWriter<Sfx>,
) {
    for (place, mut player, orders) in &mut heroes {
        (player.busy, player.near_shell) = (false, false);
        if game.status != Status::Playing || player.death.is_some() || player.wolf || player.mount {
            continue;
        }
        let (pressed, held) = (orders.low || orders.pound, orders.pound_held);
        if player.lifts.is_some() {
            continue; // ses pattes sont prises (voir boxes.rs)
        }
        if player.carries {
            let hero = place.translation.truncate();
            let own = enemies
                .iter_mut()
                .filter(|enemy| enemy.is_held())
                .min_by(|a, b| nearer(hero, a, b));
            if pressed && let Some(mut shell) = own {
                shell.throw(if player.facing_left { -1.0 } else { 1.0 });
                (player.carries, player.busy) = (false, true);
                sfx.write(Sfx::Shell);
            }
            continue;
        }
        if !player.grounded || player.pound.is_some() {
            continue;
        }
        let hero = place.translation.truncate();
        // L'espace entre eux deux.
        let gap = |enemy: &Enemy| {
            let gap = (enemy.position - hero).abs() - (enemy.size() + PLAYER_SIZE) / 2.0;
            (gap.y < 0.0).then_some(gap.x)
        };
        let near = enemies
            .iter_mut()
            .filter(|enemy| enemy.is_still())
            .filter_map(|enemy| gap(&enemy).map(|gap| (gap, enemy)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((gap, mut shell)) = near.filter(|near| near.0 < REACH) else {
            continue;
        };
        player.near_shell = true;
        if pressed || (held && gap < TOUCH) {
            shell.pick_up();
            (player.carries, player.busy) = (true, true);
            sfx.write(Sfx::Rope);
        }
    }
}

/// A deux, chacun porte la sienne : la plus proche de lui.
fn nearer(hero: Vec2, a: &Enemy, b: &Enemy) -> std::cmp::Ordering {
    let gap = |enemy: &Enemy| enemy.position.distance_squared(hero);
    gap(a).total_cmp(&gap(b))
}

/// Apres les mouvements du heros et des ennemis : elle le suit. Il la lache s'il
/// est touche, s'accroche a une corde, ou devient loup.
pub fn hold_shell(
    level: Res<Level>,
    mut heroes: Query<(&Transform, &mut Player), Without<Enemy>>,
    mut enemies: Query<(&mut Enemy, &mut Transform)>,
) {
    let mut shells: Vec<_> = enemies
        .iter_mut()
        .filter(|(enemy, _)| enemy.is_held())
        .collect();
    for (place, mut player) in &mut heroes {
        if !player.carries {
            continue;
        }
        let hero = place.translation.truncate();
        let own = (0..shells.len()).min_by(|&a, &b| nearer(hero, &shells[a].0, &shells[b].0));
        let Some((mut shell, mut transform)) = own.map(|index| shells.swap_remove(index)) else {
            player.carries = false; // quelque chose l'a cassee
            continue;
        };
        let side = if player.facing_left { -1.0 } else { 1.0 };
        shell.position = in_paws(&level, place.translation.truncate(), shell.size(), side);
        let lost = player.death.is_some() || player.finale.is_some();
        if lost || player.is_hanging() || player.wolf {
            shell.drop_shell();
            player.carries = false;
        }
        // Devant le heros tant qu'il la porte.
        let depth = if player.carries { 3.4 } else { 2.0 };
        transform.translation = shell.position.extend(depth);
    }
    // Celui qui la portait est parti.
    for (mut shell, _) in shells {
        shell.drop_shell();
    }
}

/// Juste apres les mouvements des ennemis.
#[allow(clippy::too_many_arguments)]
pub fn roll_shells(
    mut commands: Commands,
    art: Res<Art>,
    mut game: ResMut<Game>,
    mut level: ResMut<Level>,
    heroes: Query<Spot>,
    mut enemies: Query<(Entity, &mut Enemy, &Look, &mut Sprite)>,
    mut knocked: MessageWriter<Knocked>,
    mut stop: ResMut<HitStop>,
    mut sfx: MessageWriter<Sfx>,
    mut feats: MessageWriter<Feat>,
) {
    if game.status != Status::Playing {
        return;
    }
    let Some(cast) = Cast::of(&heroes) else {
        return;
    };
    let mut shells = Vec::new();
    for (entity, enemy, ..) in &enemies {
        if enemy.is_lost(cast.near(enemy.position)) {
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
        let Some(&(shell, ..)) = shell.filter(|_| !enemy.is_lost(cast.near(enemy.position))) else {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::LevelFile;

    #[test]
    fn a_carried_shell_stays_out_of_the_walls() {
        let mut file = LevelFile::blank("Essai".into());
        file.paint(IVec2::new(20, 2), '#').unwrap();
        let level = Level::new(&file);
        let size = Vec2::new(28.0, 24.0);
        let feet = 2.0 * TILE + PLAYER_SIZE.y / 2.0;
        let ahead = |x: f32, side| in_paws(&level, Vec2::new(x, feet), size, side).x - x;
        assert_eq!(ahead(10.0 * TILE, 1.0), AHEAD);
        assert_eq!(ahead(10.0 * TILE, -1.0), -AHEAD);
        // Contre le mur, puis dos a lui.
        let close = 20.0 * TILE - PLAYER_SIZE.x / 2.0;
        assert!((-5.0..=-3.0).contains(&ahead(close, 1.0)));
        assert_eq!(ahead(close, -1.0), -AHEAD);
    }
}
