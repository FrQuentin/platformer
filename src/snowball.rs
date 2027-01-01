//! La boule de neige geante : un bonhomme de neige pris dans sa propre boule. Elle
//! attend au sommet. Des que le heros l'a depassee, elle tremble, puis devale la
//! pente derriere lui, grossit en roulant, et se brise contre un mur ou tombe dans
//! un trou. Ses mouvements sont dans enemy.rs. Ses images : generate_snowball.py.

use bevy::prelude::*;

use crate::{
    access::{Notice, What},
    bits::{Bit, Toss, cloud, throw},
    camera::{SHAKE_TIME, Shake},
    enemy::{Enemy, Kind, Look, squash},
    pan::Heard,
    physics::{GRAVITY, TILE, overlaps},
    player::Player,
    sound::Sfx,
};

/// Son symbole en memoire. Dans les fichiers, '®' (voir note.rs).
pub const SNOWBALL: char = '\u{17}';

/// snowball.png : ses tailles, puis ses images pour faire un tour ; puis un tas.
pub const SIZES: usize = 6;
pub const TURNS: usize = 8;
pub const FLAT: usize = SIZES * TURNS;
pub const COUNT: usize = FLAT + 1;
pub const IMAGE: Vec2 = Vec2::splat(112.0);
/// Sa largeur au depart, et ce qu'elle prend a chaque taille.
pub const SMALLEST: f32 = 56.0;
const GROWTH: f32 = 8.0;
/// Elle change de taille tous les...
const GROWS_EVERY: f32 = 4.0 * TILE;

/// Il est passe pres d'elle ; puis il l'a depassee d'autant.
pub const NEAR: Vec2 = Vec2::new(5.0 * TILE, 7.0 * TILE);
pub const PASSED: f32 = 3.5 * TILE;
pub const TREMBLE: f32 = 0.5;
/// Sa vitesse au depart, ce qu'elle gagne dans la pente et perd sur le plat.
pub const START: f32 = 170.0;
pub const FASTEST: f32 = 345.0;
pub const GAIN: f32 = 190.0;
pub const LOSS: f32 = 110.0;
pub const LIFE: f32 = 14.0;

/// Contre les murs, elle est plus etroite : sinon, elle accrocherait le coin de
/// la colline en arrivant en bas.
pub const CORE: f32 = 60.0;

/// Sa taille apres avoir roule sur cette distance.
pub fn rank(rolled: f32) -> usize {
    ((rolled / GROWS_EVERY) as usize).min(SIZES - 1)
}

pub fn width(rolled: f32) -> f32 {
    SMALLEST + GROWTH * rank(rolled) as f32
}

/// Ce qu'elle a laisse derriere elle en dernier.
#[derive(Component)]
pub struct Powder(f32);

/// Juste apres les mouvements des ennemis : elle emporte les autres, laisse de la
/// poudreuse, puis eclate.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn roll_snowballs(
    mut commands: Commands,
    mut enemies: Query<(Entity, &Enemy, &Look, &mut Sprite, Option<&mut Powder>)>,
    hero: Single<&Transform, With<Player>>,
    mut shake: ResMut<Shake>,
    mut heard: MessageWriter<Heard>,
    mut notices: MessageWriter<Notice>,
) {
    let mut areas = Vec::new();
    for (entity, enemy, look, mut sprite, powder) in &mut enemies {
        if enemy.kind != Kind::Snowball || !enemy.avalanches() {
            continue;
        }
        let (place, size) = (enemy.position, enemy.size());
        if enemy.is_broken() {
            burst(&mut commands, place, size.x);
            squash(&mut commands, entity, look, &mut sprite);
            heard.write(Heard(Sfx::Shatter, place));
            if hero.translation.truncate().distance(place) < 16.0 * TILE {
                shake.0 = shake.0.max(SHAKE_TIME);
            }
            continue;
        }
        areas.push((entity, place, size * 0.85));
        let Some(mut powder) = powder else {
            commands.entity(entity).insert(Powder(place.x));
            continue;
        };
        if (place.x - powder.0).abs() > 0.6 * TILE {
            let back = (powder.0 - place.x).signum();
            powder.0 = place.x;
            let foot = place + Vec2::new(back * size.x * 0.3, 6.0 - size.y / 2.0);
            for high in [50.0, 120.0] {
                let toss = Toss {
                    velocity: Vec2::new(back * (40.0 + high / 2.0), high),
                    gravity: 220.0,
                    life: 0.45,
                };
                throw(&mut commands, foot, Bit::Dust, Color::WHITE, toss);
            }
        }
    }
    for (victim, enemy, look, mut sprite, _) in &mut enemies {
        let hit = |&(ball, place, size): &(Entity, Vec2, Vec2)| {
            ball != victim && overlaps(place, size, enemy.position, enemy.size())
        };
        if !enemy.is_untouchable() && areas.iter().any(hit) {
            squash(&mut commands, victim, look, &mut sprite);
            notices.write(Notice::at(What::Beaten, enemy.position));
            heard.write(Heard(Sfx::Stomp, enemy.position));
        }
    }
}

/// De gros paquets de neige, et des nuages.
fn burst(commands: &mut Commands, place: Vec2, width: f32) {
    for i in 0..16 {
        let angle = std::f32::consts::PI * (i as f32 + 0.5) / 16.0;
        let out = Vec2::from_angle(angle);
        let toss = Toss {
            velocity: out * Vec2::new(260.0, 320.0 + 50.0 * (i % 3) as f32),
            gravity: GRAVITY / 2.0,
            life: 0.8,
        };
        let pale = Color::srgb_u8(198, 222, 248);
        let color = if i % 3 == 0 { pale } else { Color::WHITE };
        throw(commands, place + out * width / 4.0, Bit::Shard, color, toss);
    }
    for side in [-0.35, 0.0, 0.35] {
        cloud(commands, place + Vec2::X * side * width, Color::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        enemy::Contact,
        level::{Level, LevelFile, Levels},
        player::{Input, PLAYER_SIZE, advance},
    };

    const DT: f32 = 1.0 / 60.0;

    fn scene(more: &[(IVec2, char)]) -> (Level, Enemy) {
        let mut file = LevelFile::blank("Essai".into());
        file.paint(IVec2::new(30, 2), SNOWBALL).unwrap();
        for &(cell, symbol) in more {
            file.paint(cell, symbol).unwrap();
        }
        let level = Level::new(&file);
        let ball = level.enemies[0].clone();
        (level, ball)
    }

    /// Elle ne bouge que si on la depasse, d'un cote ou de l'autre ; et elle ne
    /// blesse pas avant de rouler.
    #[test]
    fn it_wakes_once_passed() {
        for side in [-1.0, 1.0] {
            let (level, mut ball) = scene(&[]);
            let start = ball.position;
            let hero = |far: f32| start + Vec2::new(side * far * TILE, -13.0);
            (0..200).for_each(|_| ball.act(hero(-3.0), &level, DT));
            assert!(!ball.avalanches());
            assert_eq!(ball.contact(hero(0.0), Vec2::ZERO), None);
            (0..20).for_each(|_| ball.act(hero(5.0), &level, DT));
            assert!(!ball.avalanches(), "elle previent");
            let mut hit = false;
            for _ in 0..180 {
                ball.act(hero(5.0), &level, DT);
                hit |= ball.contact(hero(5.0), -100.0 * Vec2::Y) == Some(Contact::Body);
            }
            assert!(hit, "{side}");
        }
    }

    /// L'eclair du pic gele est juste sous elle : il ne la casse pas avant qu'elle
    /// roule. Ensuite, un pouvoir peut l'arreter.
    #[test]
    fn powers_spare_it_until_it_rolls() {
        let (level, mut ball) = scene(&[]);
        let start = ball.position;
        assert!(ball.is_untouchable());
        (0..5).for_each(|_| ball.act(start - Vec2::X * 2.0 * TILE, &level, DT));
        let hero = start + Vec2::X * 5.0 * TILE;
        ball.act(hero, &level, DT);
        assert!(ball.is_untouchable(), "elle tremble");
        (0..60).for_each(|_| ball.act(hero, &level, DT));
        assert!(ball.avalanches() && !ball.is_untouchable());
    }

    /// Celui qui la regarde de loin ne risque rien.
    #[test]
    fn it_ignores_who_stays_away() {
        let (level, mut ball) = scene(&[]);
        let start = ball.position;
        for side in [-9.0, 9.0] {
            let hero = start + Vec2::X * side * TILE;
            (0..200).for_each(|_| ball.act(hero, &level, DT));
        }
        assert!(!ball.avalanches());
    }

    #[test]
    fn it_breaks_on_a_wall() {
        let walls: Vec<_> = (2..6).map(|y| (IVec2::new(40, y), '#')).collect();
        let (level, mut ball) = scene(&walls);
        let start = ball.position;
        (0..5).for_each(|_| ball.act(start - Vec2::X * 2.0 * TILE, &level, DT));
        for _ in 0..600 {
            ball.act(start + Vec2::X * 5.0 * TILE, &level, DT);
            if ball.is_broken() {
                break;
            }
        }
        assert!(ball.is_broken());
        assert_eq!(ball.contact(ball.position, Vec2::ZERO), None);
    }

    /// Le pic gele : elle suit toute la descente, atteint sa plus grande taille,
    /// finit dans le trou du bas, et n'attrape pas un heros qui court.
    #[test]
    fn it_chases_down_the_peak() {
        let levels = Levels::load();
        let level = Level::new(levels.get(5).unwrap());
        let found = level.enemies.iter().find(|one| one.kind == Kind::Snowball);
        let mut ball = found.expect("la boule du niveau 5").clone();
        let start = ball.position;
        // Il court sans s'arreter, avec les vrais mouvements du jeu.
        let mut hero = start - Vec2::new(1.0 * TILE, (SMALLEST - PLAYER_SIZE.y) / 2.0);
        let (mut player, mut velocity) = (Player::default(), Vec2::ZERO);
        let mut touched = level.touched.clone();
        let input = Input {
            direction: 1.0,
            ..default()
        };
        let (mut closest, mut biggest) = (f32::MAX, 0.0_f32);
        for frame in 0..60 * 20 {
            let time = frame as f32 * DT;
            // Au bord du trou, il l'attend.
            if hero.x < 260.0 * TILE {
                advance(
                    &mut player,
                    &mut hero,
                    &mut velocity,
                    input,
                    &level,
                    &mut touched,
                    time,
                    DT,
                );
            }
            ball.act(hero, &level, DT);
            if ball.is_broken() {
                break;
            }
            if ball.avalanches() && hero.x < 260.0 * TILE {
                closest = closest.min(hero.distance(ball.position) - ball.size().x / 2.0);
                biggest = biggest.max(ball.size().x);
            }
        }
        let end = ball.position.x / TILE;
        assert!(ball.is_broken() && (262.0..268.0).contains(&end), "{end}");
        assert_eq!(biggest, width(f32::MAX));
        // Tout pres, mais pas sur lui.
        assert!(
            (1.5 * TILE..7.0 * TILE).contains(&closest),
            "{} {closest}",
            hero.x / TILE
        );
    }
}
