//! Ce que font les ennemis tant qu'ils n'ont pas vu Kitsu : une sieste, une
//! dispute, ou une partie de ballon a deux. Des qu'ils le voient, ils
//! sursautent, et redeviennent des ennemis pour de bon. Le solveur (solver.rs)
//! ne connait que ceux-la.

use bevy::prelude::*;

use crate::{
    art::Art,
    bits::{Bit, FRAMES, Toss, throw},
    enemy::{Enemy, Kind, Pose, Stance},
    game::Game,
    level::{LESSON, Level, LevelEntity},
    physics::{GRAVITY, TILE, step},
    player::Player,
    second::Second,
};

/// Ils le voient a cette distance ; un dormeur, de plus pres.
const SIGHT: Vec2 = Vec2::new(6.0 * TILE, 4.0 * TILE);
const NAP_SIGHT: Vec2 = Vec2::new(3.5 * TILE, 3.0 * TILE);
/// Aussi pres, ils l'entendent, meme derriere un mur.
const EARSHOT: f32 = 2.0 * TILE;
/// Plus loin l'un de l'autre, ils ne font rien ensemble.
const APART: f32 = 3.2 * TILE;

/// L'ecart entre eux deux, et leur pas pour s'y mettre.
const QUARREL_GAP: f32 = 42.0;
const GAME_GAP: f32 = 88.0;
const STROLL: f32 = 35.0;
/// Ils commencent au plus tard apres ce temps, meme mal places.
const PATIENCE: f32 = 4.0;

/// Chacun son tour, il crie, saute, et avance sur l'autre.
const TURN: f32 = 0.9;
const RANT: f32 = 130.0;
/// La duree d'une passe, sa hauteur, et le petit saut de celui qui renvoie.
const PASS: f32 = 0.8;
const LOB: f32 = 44.0;
const HEADER: f32 = 110.0;
/// Une respiration du dormeur, et ses "Z".
const BREATH: f32 = 2.4;
const SNORE: f32 = 1.2;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Fun {
    Nap,
    Quarrel,
    Ball,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Pastime {
    fun: Fun,
    /// L'autre, et est-ce a lui de commencer ?
    partner: Option<Entity>,
    first: bool,
    clock: f32,
    /// Depuis quand ils sont en place.
    play: f32,
}

impl Pastime {
    fn new(fun: Fun, partner: Option<Entity>, first: bool) -> Self {
        Self {
            fun,
            partner,
            first,
            clock: 0.0,
            play: 0.0,
        }
    }

    /// Une image de plus. `gap` : d'ici a l'autre. Repond ce qu'il fait, et la
    /// particule qui l'accompagne.
    fn advance(&mut self, gap: f32, faces: f32, dt: f32) -> (Stance, Option<Bit>) {
        let before = self.clock;
        self.clock += dt;
        let ticks =
            |before: f32, now: f32, every: f32| (now / every) as u32 > (before / every) as u32;
        if self.fun == Fun::Nap {
            let stance = Stance {
                face: faces,
                pose: Pose::Asleep,
                height: 0.95 + 0.05 * (self.clock * std::f32::consts::TAU / BREATH).sin(),
                ..default()
            };
            let snores = ticks(before, self.clock, SNORE);
            return (stance, snores.then_some(Bit::Snooze));
        }
        let toward = gap.signum();
        let wanted = if self.fun == Fun::Ball {
            GAME_GAP
        } else {
            QUARREL_GAP
        };
        let extra = gap.abs() - wanted;
        let mut stance = Stance {
            face: toward,
            walk: if extra.abs() > 4.0 {
                toward * extra.signum() * STROLL
            } else {
                0.0
            },
            ..default()
        };
        if self.play == 0.0 && extra.abs() > 5.0 && self.clock < PATIENCE {
            return (stance, None);
        }
        let start = self.play == 0.0;
        let before = self.play;
        self.play += dt;
        let length = if self.fun == Fun::Ball { PASS } else { TURN };
        let mine = (self.play / length) as u32 % 2 == u32::from(!self.first);
        let begins = mine && (start || ticks(before, self.play, length));
        if self.fun == Fun::Ball {
            // Le ballon arrive sur lui : il le renvoie.
            stance.jump = if begins { HEADER } else { 0.0 };
            // En place, ils ne bougent plus.
            if extra.abs() < 14.0 {
                stance.walk = 0.0;
            }
            return (stance, None);
        }
        if mine {
            stance.walk = toward * STROLL * 0.8;
            stance.pose = Pose::Shouts;
        }
        let again = mine && ticks(before, self.play, TURN / 2.0);
        stance.jump = if begins || again { RANT } else { 0.0 };
        (stance, begins.then_some(Bit::Grumble))
    }

    /// Ou en est le ballon entre celui qui commence et l'autre : de 0 a 1, et sa
    /// hauteur.
    fn pass(&self) -> (f32, f32) {
        let part = (self.play / PASS).fract();
        let far = if ((self.play / PASS) as u32).is_multiple_of(2) {
            part
        } else {
            1.0 - part
        };
        (far, 4.0 * LOB * part * (1.0 - part))
    }
}

/// Le ballon, et celui qui commence.
#[derive(Component)]
pub struct Ball(Entity);

/// Les betes ordinaires, a terre.
fn has_fun(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Walker | Kind::Spiky | Kind::Hopper | Kind::Charger
    )
}

/// Le sol est-il plat et libre entre ces deux-la ?
fn share_ground(a: Vec2, b: Vec2, level: &Level) -> bool {
    let steps = ((b.x - a.x).abs() / 8.0).ceil().max(1.0) as i32;
    (0..=steps).all(|i| {
        let at = a.lerp(b, i as f32 / steps as f32);
        !level.is_ground(at) && level.is_ground(at - Vec2::Y * 0.75 * TILE)
    })
}

/// Qui fait quoi, d'apres leur place : toujours pareil dans un niveau.
fn share_out(foes: &[(Entity, Kind, Vec2)], level: &Level) -> Vec<(Entity, Pastime)> {
    let mut foes = foes.to_vec();
    foes.sort_by(|a, b| a.2.x.total_cmp(&b.2.x).then(a.2.y.total_cmp(&b.2.y)));
    let mut found: Vec<(Entity, Pastime)> = Vec::new();
    let mut taken = vec![false; foes.len()];
    // Chacun son tour, pour en voir de toutes les sortes. Le premier depend de sa
    // place : les niveaux ne commencent pas tous pareil.
    let (mut quarrels, mut naps) = (None, None);
    for i in 0..foes.len() {
        let (me, kind, place) = foes[i];
        if taken[i] {
            continue;
        }
        let even = ((place.x / TILE) as u32).is_multiple_of(2);
        let near = (i + 1..foes.len()).find(|&j| {
            let (_, other, there) = foes[j];
            !taken[j]
                && has_fun(kind)
                && has_fun(other)
                && (there.y - place.y).abs() < 4.0
                && (TILE * 0.9..APART).contains(&(there.x - place.x))
                && share_ground(place, there, level)
        });
        if let Some(j) = near {
            taken[j] = true;
            let fun = if *quarrels.insert(quarrels.map_or(even, |last: bool| !last)) {
                Fun::Quarrel
            } else {
                Fun::Ball
            };
            found.push((me, Pastime::new(fun, Some(foes[j].0), true)));
            found.push((foes[j].0, Pastime::new(fun, Some(me), false)));
        } else if has_fun(kind) || kind == Kind::Spitter {
            // Les autres font leur ronde.
            if *naps.insert(naps.map_or(even, |last: bool| !last)) {
                found.push((me, Pastime::new(Fun::Nap, None, true)));
            }
        }
    }
    found
}

pub fn start_pastimes(
    mut commands: Commands,
    art: Option<Res<Art>>,
    game: Res<Game>,
    level: Res<Level>,
    fresh: Query<(Entity, &Enemy), Added<Enemy>>,
) {
    // La lecon a besoin de ses ennemis comme ils sont.
    if fresh.is_empty() || game.level == LESSON {
        return;
    }
    let foes: Vec<_> = fresh
        .iter()
        .map(|(e, foe)| (e, foe.kind, foe.position))
        .collect();
    for (entity, pastime) in share_out(&foes, &level) {
        commands.entity(entity).insert(pastime);
        if pastime.fun == Fun::Ball
            && pastime.first
            && let Some(art) = &art
        {
            commands.spawn((
                LevelEntity,
                Ball(entity),
                Bit::Ball.sprite(art, 0),
                Transform::from_xyz(0.0, -1000.0, 2.1),
            ));
        }
    }
}

/// L'a-t-il remarque ?
fn sees(enemy: &Enemy, fun: Fun, hero: Vec2, level: &Level) -> bool {
    let gap = (hero - enemy.position).abs();
    let reach = if fun == Fun::Nap { NAP_SIGHT } else { SIGHT };
    gap.length() < EARSHOT || (gap.x < reach.x && gap.y < reach.y && enemy.notices(hero, level))
}

/// Avant leurs mouvements.
pub fn have_fun(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    hero: Single<&Transform, (With<Player>, Without<Ball>, Without<Second>)>,
    mut foes: Query<(Entity, &mut Enemy, &mut Pastime)>,
    mut balls: Query<(Entity, &Ball, &mut Transform, &mut Sprite)>,
) {
    let hero = hero.translation.truncate();
    let dt = step(&time);
    let watching: Vec<_> = foes
        .iter()
        .filter(|(_, foe, pastime)| !foe.is_afraid() && !sees(foe, pastime.fun, hero, &level))
        .map(|(entity, foe, _)| (entity, foe.position))
        .collect();
    let place = |who: Entity| watching.iter().find(|(e, _)| *e == who).map(|(_, at)| *at);
    for (entity, mut enemy, mut pastime) in &mut foes {
        let partner = pastime.partner.map(place);
        // Il l'a vu, ou l'autre l'a vu, ou l'autre n'est plus la.
        if place(entity).is_none() || partner == Some(None) {
            enemy.startle(hero);
            commands.entity(entity).remove::<Pastime>();
            continue;
        }
        if !enemy.is_awake(hero) {
            continue; // trop loin du heros : rien ne bouge
        }
        let gap = partner.flatten().map_or(0.0, |at| at.x - enemy.position.x);
        let faces = if enemy.faces_left() { -1.0 } else { 1.0 };
        let (stance, bit) = pastime.advance(gap, faces, dt);
        enemy.stance = Some(stance);
        if let Some(bit) = bit {
            let head = enemy.position + Vec2::new(faces * 6.0, enemy.size().y / 2.0 + 12.0);
            let toss = Toss {
                velocity: Vec2::new(faces * 8.0, 24.0),
                gravity: 0.0,
                life: if bit == Bit::Snooze { 1.6 } else { 0.7 },
            };
            throw(&mut commands, head, bit, Color::WHITE, toss);
        }
    }
    for (entity, ball, mut transform, mut sprite) in &mut balls {
        let pair = foes
            .get(ball.0)
            .ok()
            .and_then(|(_, _, pastime)| Some((*pastime, place(ball.0)?, place(pastime.partner?)?)));
        let Some((pastime, from, to)) = pair else {
            // La partie est finie : il roule par terre.
            commands.entity(entity).despawn();
            let toss = Toss {
                velocity: Vec2::new(40.0, 120.0),
                gravity: GRAVITY / 2.0,
                life: 2.0,
            };
            let at = transform.translation.truncate();
            if at.y > 0.0 {
                throw(&mut commands, at, Bit::Ball, Color::WHITE, toss);
            }
            continue;
        };
        let (far, up) = pastime.pass();
        let side = (to.x - from.x).signum() * 15.0;
        // Leurs petits sauts ne le font pas trembler.
        let floor = from.y.min(to.y);
        let (from, to) = (from.x + side, to.x - side);
        transform.translation.x = from + (to - from) * far;
        transform.translation.y = floor + 6.0 + up;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = Bit::Ball as usize * FRAMES + (pastime.play * 12.0) as usize % FRAMES;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{LevelFile, Levels};

    const DT: f32 = 1.0 / 60.0;

    /// Un sol de 60 cases, avec ces ennemis, et le heros a cette colonne.
    fn stage(foes: &[(i32, char)], hero: f32) -> App {
        let mut file = LevelFile::blank("Essai".into());
        for &(x, symbol) in foes {
            file.paint(IVec2::new(x, 2), symbol).unwrap();
        }
        let level = Level::new(&file);
        let mut app = App::new();
        let hero = Transform::from_xyz(hero * TILE, 2.5 * TILE, 0.0);
        app.world_mut().spawn((Player::default(), hero));
        for foe in &level.enemies {
            app.world_mut().spawn(foe.clone());
        }
        let act = |level: Res<Level>,
                   hero: Single<&Transform, With<Player>>,
                   mut foes: Query<&mut Enemy>| {
            let hero = hero.translation.truncate();
            foes.iter_mut()
                .for_each(|mut foe| foe.act(hero, &level, DT));
        };
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(DT));
        app.insert_resource(level)
            .insert_resource(time)
            .init_resource::<Game>()
            .add_systems(Update, (start_pastimes, have_fun, act).chain());
        app
    }

    fn funs(app: &mut App) -> Vec<Fun> {
        let mut query = app.world_mut().query::<&Pastime>();
        query.iter(app.world()).map(|pastime| pastime.fun).collect()
    }

    fn places(app: &mut App) -> Vec<Vec2> {
        let mut query = app.world_mut().query::<&Enemy>();
        query.iter(app.world()).map(|foe| foe.position).collect()
    }

    fn run(app: &mut App, seconds: f32) {
        (0..(seconds / DT) as usize).for_each(|_| app.update());
    }

    #[test]
    fn a_nap_lasts_until_he_comes() {
        let mut app = stage(&[(20, 'E')], 10.0);
        run(&mut app, 5.0);
        assert_eq!(funs(&mut app), [Fun::Nap]);
        assert!((places(&mut app)[0].x - 20.5 * TILE).abs() < 1.0);
        let mut hero = app
            .world_mut()
            .query_filtered::<&mut Transform, With<Player>>();
        hero.single_mut(app.world_mut()).unwrap().translation.x = 17.5 * TILE;
        run(&mut app, 0.5);
        assert!(funs(&mut app).is_empty());
        // Reveille, il vient vers lui.
        assert!(places(&mut app)[0].x < 20.5 * TILE - 10.0);
    }

    #[test]
    fn two_neighbours_play_or_quarrel() {
        for (first, fun, gap) in [(20, Fun::Quarrel, QUARREL_GAP), (21, Fun::Ball, GAME_GAP)] {
            let mut app = stage(&[(first, 'E'), (first + 2, 'H')], 10.0);
            run(&mut app, 8.0);
            assert_eq!(funs(&mut app), [fun; 2]);
            let at = places(&mut app);
            let far = (at[1].x - at[0].x).abs();
            assert!((far - gap).abs() < 18.0, "{fun:?} : {far}");
            // L'un disparait : l'autre reprend sa vie d'ennemi.
            let mut foes = app.world_mut().query_filtered::<Entity, With<Enemy>>();
            let gone = foes.iter(app.world()).next().unwrap();
            app.world_mut().despawn(gone);
            run(&mut app, 0.1);
            assert!(funs(&mut app).is_empty());
        }
    }

    /// Le ballon va de l'un a l'autre, et chacun saute quand il l'a.
    #[test]
    fn the_ball_meets_the_one_who_jumps() {
        for first in [true, false] {
            let mut pastime = Pastime::new(Fun::Ball, None, first);
            for _ in 0..600 {
                let (stance, _) = pastime.advance(GAME_GAP, 1.0, DT);
                if stance.jump > 0.0 {
                    let (far, up) = pastime.pass();
                    assert!((far - if first { 0.0 } else { 1.0 }).abs() < 0.05, "{far}");
                    assert!(up < 8.0);
                }
            }
        }
    }

    /// Dans les vrais niveaux : ils s'occupent sans jamais tomber dans un trou, et il
    /// y a un peu de tout.
    #[test]
    fn every_level_stays_safe() {
        let levels = Levels::load();
        let mut seen = [0; 3];
        for (number, name) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            let mut world = World::new();
            let foes: Vec<_> = level
                .enemies
                .iter()
                .map(|foe| (world.spawn_empty().id(), foe.kind, foe.position))
                .collect();
            let mut shared = share_out(&foes, &level);
            let mut enemies = level.enemies.clone();
            let index = |who: Entity| foes.iter().position(|foe| foe.0 == who).unwrap();
            shared.iter().for_each(|(_, p)| seen[p.fun as usize] += 1);
            for _ in 0..60 * 15 {
                for (entity, pastime) in &mut shared {
                    let me = index(*entity);
                    let at = enemies[me].position;
                    let gap = pastime
                        .partner
                        .map_or(0.0, |p| enemies[index(p)].position.x - at.x);
                    enemies[me].stance = Some(pastime.advance(gap, -1.0, DT).0);
                    enemies[me].act(at + Vec2::X * 10.0 * TILE, &level, DT);
                    let low = foes[me].2.y - 0.6 * TILE;
                    let what = format!("{name} : {pastime:?} en {}", foes[me].2 / TILE);
                    assert!(enemies[me].position.y > low, "{what} tombe");
                }
            }
        }
        println!("{seen:?}");
        assert!(seen.iter().all(|&count| count > 10), "{seen:?}");
    }
}
