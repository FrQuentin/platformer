//! La carapace d'une tortue. Le heros la pousse, ou la ramasse et la lance avec
//! la touche de l'attaque vers le bas. Une fois lancee, elle fauche les ennemis
//! et casse les briques. Portee, elle bat aussi ceux qu'elle touche, mais se
//! brise au deuxieme. Les bombes (voir bomb.rs) se portent pareil. Ses mouvements sont dans enemy.rs, avec ceux des autres.

use bevy::prelude::*;

use crate::{
    access::{Notice, What},
    achievements::Feat,
    art::Art,
    bomb,
    enemy::{Enemy, Look, squash},
    game::{Game, Status},
    gamepad::Pad,
    level::{Level, brick_sprite},
    pan::Heard,
    particles::float_gain,
    physics::{TILE, overlaps},
    player::{PLAYER_SIZE, Player},
    settings::{GameKey, Settings},
    smash::{Knocked, shatter},
    sound::Sfx,
    times::HitStop,
};

/// Il la ramasse d'aussi loin en appuyant ; en gardant la touche, juste avant de
/// la toucher.
const REACH: f32 = 26.0;
const TOUCH: f32 = 9.0;
/// Une bombe, un peu plus loin : elle roule encore.
const BOMB_REACH: f32 = 36.0;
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
    keys: Res<ButtonInput<KeyCode>>,
    pad: Res<Pad>,
    settings: Res<Settings>,
    hero: Single<(&Transform, &mut Player)>,
    mut enemies: Query<&mut Enemy>,
    mut sfx: MessageWriter<Sfx>,
) {
    let (place, mut player) = hero.into_inner();
    (player.busy, player.near_shell) = (false, false);
    if game.status != Status::Playing || player.death.is_some() || player.wolf || player.mount {
        return;
    }
    let touch = settings.keys(GameKey::Pound);
    let pressed = keys.any_just_pressed(touch) || pad.pound_pressed;
    let held = keys.any_pressed(touch) || pad.pound_held;
    if player.lifts.is_some() {
        return; // ses pattes sont prises (voir boxes.rs)
    }
    if player.carries {
        let side = if player.facing_left { -1.0 } else { 1.0 };
        if !pressed {
            return;
        }
        for mut enemy in &mut enemies {
            let owner = enemy.position;
            if enemy.is_held() {
                enemy.throw(side);
            } else if let Some(bomb) = enemy.bomb.as_mut().filter(|bomb| bomb.is_held()) {
                bomb.throw(side, owner);
            } else {
                continue;
            }
            (player.carries, player.busy) = (false, true);
            sfx.write(Sfx::Shell);
            return;
        }
        return;
    }
    if !player.grounded || player.pound.is_some() {
        return;
    }
    let hero = place.translation.truncate();
    // L'espace entre eux deux.
    let gap = |place: Vec2, size: Vec2, reach: f32| {
        let gap = (place - hero).abs() - (size + PLAYER_SIZE) / 2.0;
        (gap.y < 0.0 && gap.x < reach).then_some(gap.x)
    };
    let near = enemies
        .iter_mut()
        .filter_map(|enemy| {
            let bomb = enemy.bomb.as_ref().filter(|bomb| bomb.is_free());
            let gap = if enemy.is_still() {
                gap(enemy.position, enemy.size(), REACH)
            } else {
                gap(bomb?.position, bomb::SIZE, BOMB_REACH)
            };
            gap.map(|gap| (gap, enemy))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((gap, mut enemy)) = near else {
        return;
    };
    (player.near_shell, player.bomb) = (true, !enemy.is_still());
    if pressed || (held && gap < TOUCH) {
        match &mut enemy.bomb {
            Some(bomb) if player.bomb => bomb.pick_up(),
            _ => enemy.pick_up(),
        }
        (player.carries, player.busy) = (true, true);
        sfx.write(Sfx::Rope);
    }
}

/// Apres les mouvements du heros et des ennemis : elle le suit. Il la lache s'il
/// est touche, s'accroche a une corde, ou devient loup.
pub fn hold_shell(
    level: Res<Level>,
    hero: Single<(&Transform, &mut Player), Without<Enemy>>,
    mut enemies: Query<(&mut Enemy, &mut Transform)>,
) {
    let (place, mut player) = hero.into_inner();
    let holds = |enemy: &Enemy| enemy.bomb.as_ref().is_some_and(|bomb| bomb.is_held());
    let mut shells = enemies
        .iter_mut()
        .filter(|(enemy, _)| enemy.is_held() || holds(enemy));
    let Some((mut shell, mut transform)) = shells.next() else {
        if player.carries {
            player.carries = false; // quelque chose l'a cassee
        }
        return;
    };
    let side = if player.facing_left { -1.0 } else { 1.0 };
    let hero = place.translation.truncate();
    let lost = player.death.is_some() || player.finale.is_some();
    let lost = lost || player.is_hanging() || player.wolf;
    if let Some(bomb) = shell.bomb.as_mut().filter(|bomb| bomb.is_held()) {
        bomb.position = in_paws(&level, hero, bomb::SIZE, side);
        if lost {
            bomb.slip();
            player.carries = false;
        }
        return; // son image suit : voir bomb.rs
    }
    shell.position = in_paws(&level, hero, shell.size(), side);
    if lost {
        shell.drop_shell();
        player.carries = false;
    }
    // Devant le heros tant qu'il la porte.
    let depth = if player.carries { 3.4 } else { 2.0 };
    transform.translation = shell.position.extend(depth);
}

/// Il fonce dans un ennemi, la carapace en avant : c'est un belier. Une fois
/// qu'elle l'a suivi, et avant que l'ennemi ne le touche.
#[allow(clippy::too_many_arguments)]
pub fn ram_with_shell(
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut hero: Single<&mut Player>,
    mut enemies: Query<(Entity, &mut Enemy, &Look, &mut Sprite)>,
    mut stop: ResMut<HitStop>,
    mut sfx: MessageWriter<Sfx>,
    mut feats: MessageWriter<Feat>,
    mut notices: MessageWriter<Notice>,
) {
    if game.status != Status::Playing || !hero.carries {
        return;
    }
    let held = enemies.iter().find(|(_, enemy, ..)| enemy.is_held());
    let Some((shell, place, size)) = held.map(|(id, enemy, ..)| (id, enemy.position, enemy.size()))
    else {
        return; // c'est une bombe
    };
    let mut victims: Vec<_> = enemies
        .iter()
        .filter(|(id, enemy, ..)| {
            // Une autre carapace au sol ne fait de mal a personne.
            let harmless = *id == shell || enemy.is_untouchable() || enemy.is_still();
            !harmless && overlaps(place, size, enemy.position, enemy.size())
        })
        .map(|(id, enemy, ..)| (id, enemy.position))
        .collect();
    victims.sort_by(|a, b| a.1.distance(place).total_cmp(&b.1.distance(place)));
    for (victim, at) in victims {
        if let Ok((_, enemy, look, mut sprite)) = enemies.get_mut(victim) {
            squash(&mut commands, victim, look, &mut sprite);
            feats.write_batch(enemy.is_rover().then_some(Feat::Rover));
        }
        feats.write(Feat::Enemy);
        notices.write(Notice::at(What::Beaten, at));
        sfx.write(Sfx::Stomp);
        stop.hit();
        let Ok((_, mut enemy, look, mut sprite)) = enemies.get_mut(shell) else {
            return;
        };
        let broken = enemy.dent();
        let coins = enemy.dents();
        game.add_bonus(coins);
        float_gain(&mut commands, at, coins);
        if broken {
            squash(&mut commands, shell, look, &mut sprite);
            hero.carries = false;
            sfx.write(Sfx::Smash);
            return;
        }
        sfx.write(Sfx::Shell);
    }
}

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
    mut heard: MessageWriter<Heard>,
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
        let noise = if broken { Sfx::Smash } else { Sfx::Shell };
        heard.write(Heard(noise, enemy.position));
    }

    // Deux carapaces lancees l'une contre l'autre se battent toutes les deux.
    let mut hits = Vec::new();
    for (victim, enemy, look, mut sprite) in &mut enemies {
        let shell = shells.iter().find(|(entity, place, size)| {
            *entity != victim
                && !enemy.is_untouchable()
                && overlaps(*place, *size, enemy.position, enemy.size())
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{enemy::Kind, level::LevelFile};

    /// Un `Player` portant une carapace, et des marcheurs a ces distances
    /// d'elle. Donne ce qu'il reste apres une image : marcheurs, carapaces.
    fn ram(gaps: &[f32], frames: usize) -> (usize, usize, bool) {
        let mut app = App::new();
        app.insert_resource(Game::at_level(2, 0))
            .init_resource::<HitStop>()
            .add_message::<Sfx>()
            .add_message::<Feat>()
            .add_message::<Notice>()
            .add_systems(Update, ram_with_shell);
        let mut player = Player::default();
        player.carries = true;
        let hero = app.world_mut().spawn(player).id();
        let place = Vec2::splat(200.0);
        let mut shell = Enemy::new(Kind::Turtle, place);
        shell.pick_up();
        let mut foes = vec![shell];
        foes.extend(
            gaps.iter()
                .map(|gap| Enemy::new(Kind::Spiky, place + Vec2::X * *gap)),
        );
        for foe in foes {
            app.world_mut()
                .spawn((foe, Look::plain(), Sprite::default()));
        }
        (0..frames).for_each(|_| app.update());
        let mut left = app.world_mut().query::<&Enemy>();
        let world = app.world();
        let spiky = left.iter(world).filter(|foe| foe.kind == Kind::Spiky);
        let spiky = spiky.count();
        let shells = left.iter(world).count() - spiky;
        (spiky, shells, world.get::<Player>(hero).unwrap().carries)
    }

    /// Un ennemi, elle tient ; deux, elle se brise ; le troisieme est sauf.
    #[test]
    fn a_carried_shell_beats_two_then_breaks() {
        assert_eq!(ram(&[90.0], 3), (1, 1, true));
        assert_eq!(ram(&[10.0], 3), (0, 1, true));
        assert_eq!(ram(&[10.0, 12.0], 3), (0, 0, false));
        assert_eq!(ram(&[10.0, 12.0, 14.0], 3), (1, 0, false));
    }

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
