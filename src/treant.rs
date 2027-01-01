//! L'arbre geant du bois hante. Il ronfle au bord du chemin. Des que le heros l'a
//! depasse, il se reveille, puis le poursuit sur ses racines, et en fait jaillir
//! d'autres devant lui. Rien ne le bat : il faut courir, jusqu'a un passage trop
//! etroit pour lui. Ses mouvements sont ici, et ses images dans generate_treant.py.

use bevy::prelude::*;

use crate::{
    art::Art,
    bits::{Bit, Toss, throw},
    camera::{SHAKE_TIME, Shake},
    enemy::{Enemy, Kind, Look, squash},
    level::{Level, LevelEntity},
    pan::Heard,
    physics::{TILE, overlaps},
    player::{Player, RUN_SPEED},
    sound::Sfx,
};

/// Son symbole en memoire. Dans les fichiers, '¿' (voir note.rs).
pub const TREANT: char = '\u{18}';

/// treant.png : il dort, se reveille, court, puis s'essouffle.
pub mod image {
    pub const SLEEPS: usize = 4;
    pub const OPENS: usize = 4;
    pub const GLARES: usize = 5;
    pub const ROARS: usize = 6;
    pub const RUNS: usize = 8;
    pub const STEPS: usize = 8;
    pub const TIRED: usize = 16;
    pub const COUNT: usize = 18;
    /// root.png : la terre tremble, la racine sort, reste, puis rentre.
    pub const ROOTS: usize = 7;
}

pub const IMAGE: Vec2 = Vec2::splat(256.0);
/// Son tronc : ses branches et ses racines ne blessent pas.
pub const SIZE: Vec2 = Vec2::new(56.0, 150.0);
const ROOT_IMAGE: Vec2 = Vec2::new(56.0, 88.0);
const ROOT_SIZE: Vec2 = Vec2::new(14.0, 46.0);

/// Il est passe pres de lui ; puis il l'a depasse d'autant.
const NEAR: Vec2 = Vec2::new(6.0 * TILE, 7.0 * TILE);
const PASSED: f32 = 0.5 * TILE;
pub const WAKE: f32 = 0.9;
/// Il court plus vite quand le heros est loin, et moins vite tout pres : un heros
/// qui court sans s'arreter le garde a `CLOSE` derriere lui.
const CLOSE: f32 = 7.0 * TILE;
const SLOWEST: f32 = 205.0;
const FASTEST: f32 = 360.0;
/// Ce qu'il gagne par pixel d'ecart.
const HASTE: f32 = 0.7;
/// La hauteur d'un obstacle qu'il enjambe, et sa vitesse pour monter.
const STRIDE: f32 = 3.5 * TILE;
const CLIMB: f32 = 260.0;
const LIFE: f32 = 40.0;
/// Essouffle, il se rendort au bout de ce temps.
pub const PANTS: f32 = 4.0;

/// La terre tremble, puis la racine est dangereuse, puis elle rentre.
const WARNS: f32 = 0.7;
const GROWS: f32 = 0.12;
const STAYS: f32 = 1.5;
const GONE: f32 = 1.7;
/// Entre deux racines ; et la premiere, apres le depart.
const EVERY: f32 = 1.2;
const FIRST: f32 = 0.7;
/// Devant le heros : il y arrive en courant juste apres qu'elle est sortie.
const LEAD: f32 = RUN_SPEED * 1.0;
/// Autour d'elle, il faut du sol plat : avant, et surtout apres, pour se
/// recevoir puis sauter encore.
const BEFORE: i32 = 6;
const AFTER: i32 = 6;

/// Une racine : le sol d'ou elle sort, et depuis quand.
#[derive(Clone, Copy, Debug)]
pub struct Sprout {
    pub foot: Vec2,
    pub age: f32,
}

impl Sprout {
    /// Zone mortelle (centre, taille).
    pub fn area(&self) -> Option<(Vec2, Vec2)> {
        (WARNS + GROWS..STAYS)
            .contains(&self.age)
            .then_some((self.foot + Vec2::Y * ROOT_SIZE.y / 2.0, ROOT_SIZE))
    }

    fn image(&self) -> usize {
        match self.age {
            age if age < WARNS => (age * 12.0) as usize % 2,
            age if age < WARNS + GROWS / 2.0 => 2,
            age if age < WARNS + GROWS => 3,
            age if age < STAYS => 4 + (age * 6.0) as usize % 2,
            _ => 6,
        }
    }
}

/// Ce que fait l'arbre.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Mood {
    #[default]
    Asleep,
    Wakes,
    Hunts,
    /// Il ne se relevera plus, sauf si le heros meurt (voir `Enemy::revive`).
    Tired,
}

#[derive(Clone, Default, Debug)]
pub struct Tree {
    pub mood: Mood,
    /// Depuis quand.
    pub clock: f32,
    /// Le cote d'ou le heros est venu : 0 s'il est loin.
    came: f32,
    rest: f32,
    pub sprouts: Vec<Sprout>,
}

impl Tree {
    fn turn(&mut self, mood: Mood) {
        (self.mood, self.clock) = (mood, 0.0);
    }

    /// Un pas de temps. Deplace ses pieds, et donne le cote qu'il regarde.
    pub fn act(&mut self, feet: &mut Vec2, side: f32, hero: Vec2, level: &Level, dt: f32) -> f32 {
        self.clock += dt;
        for sprout in &mut self.sprouts {
            sprout.age += dt;
        }
        self.sprouts.retain(|sprout| sprout.age < GONE);
        let gap = hero - *feet;
        match self.mood {
            Mood::Asleep => {
                if gap.y.abs() > NEAR.y {
                    return side;
                }
                let here = if gap.x < 0.0 { -1.0 } else { 1.0 };
                if gap.x.abs() > NEAR.x {
                    self.came = 0.0;
                } else if self.came == 0.0 {
                    self.came = here;
                }
                if self.came == -here && gap.x.abs() > PASSED {
                    self.turn(Mood::Wakes);
                    return here;
                }
            }
            Mood::Wakes if self.clock >= WAKE => {
                self.turn(Mood::Hunts);
                self.rest = FIRST;
            }
            Mood::Hunts => {
                let ahead = gap.x * side;
                let speed = RUN_SPEED + (ahead - CLOSE) * HASTE;
                feet.x += side * speed.clamp(SLOWEST, FASTEST) * dt;
                let Some(top) = footing(*feet, side, level) else {
                    self.turn(Mood::Tired);
                    return side;
                };
                feet.y += (top - feet.y).clamp(-CLIMB * dt, CLIMB * dt);
                // Le heros est derriere lui, ou bien trop loin.
                let lost = !(-3.0 * TILE..25.0 * TILE).contains(&ahead);
                if lost || self.clock > LIFE {
                    self.turn(Mood::Tired);
                    return side;
                }
                self.rest -= dt;
                if self.rest <= 0.0
                    && let Some(foot) = soil(Vec2::new(hero.x + side * LEAD, feet.y), side, level)
                {
                    self.sprouts.push(Sprout { foot, age: 0.0 });
                    self.rest = EVERY;
                }
            }
            _ => {}
        }
        side
    }

    /// (premiere image, leur nombre, leur rythme).
    pub fn look(&self) -> (usize, usize, f32) {
        match self.mood {
            Mood::Wakes if self.clock < 0.3 => (image::OPENS, 1, 1.0),
            Mood::Wakes if self.clock < 0.45 => (image::GLARES, 1, 1.0),
            Mood::Wakes => (image::ROARS, 2, 14.0),
            Mood::Hunts => (image::RUNS, image::STEPS, 15.0),
            Mood::Tired if self.clock < PANTS => (image::TIRED, 2, 3.0),
            Mood::Asleep | Mood::Tired => (0, image::SLEEPS, 2.5),
        }
    }
}

/// Le dessus du sol, la ou ses pieds se posent : le plus haut sous lui, et jusqu'a
/// l'autre bord d'un trou. Rien s'il ne peut plus avancer.
fn footing(feet: Vec2, side: f32, level: &Level) -> Option<f32> {
    let wall = feet + Vec2::new(side * (SIZE.x / 2.0 + 6.0), STRIDE);
    if level.is_ground(wall) {
        return None;
    }
    let tops = [-40.0, 0.0, 40.0, 80.0, 120.0, 160.0]
        .into_iter()
        .enumerate()
        .filter_map(|(i, x)| Some((i, top(feet + Vec2::X * side * x, level)?)));
    let (under, far): (Vec<_>, Vec<_>) = tops.partition(|(i, _)| *i < 3);
    let highest = |tops: Vec<(usize, f32)>| tops.into_iter().map(|(_, y)| y).reduce(f32::max);
    highest(under).or(highest(far))
}

/// Le sol a decouvert le plus haut, a peu pres a cette hauteur.
fn top(place: Vec2, level: &Level) -> Option<f32> {
    let row = ((place.y + 1.0) / TILE).floor() as i32;
    (row - 4..=row + 2).rev().find_map(|y| {
        let middle = (y as f32 + 0.5) * TILE;
        let here = Vec2::new(place.x, middle);
        let free = !level.is_ground(here + Vec2::Y * TILE);
        (free && level.is_ground(here)).then_some((y + 1) as f32 * TILE)
    })
}

/// Une racine peut-elle sortir la ? Seulement d'un sol bien plat, sans trou
/// autour, et sous le ciel : il faut pouvoir la sauter.
fn soil(place: Vec2, side: f32, level: &Level) -> Option<Vec2> {
    let x = ((place.x / TILE).floor() + 0.5) * TILE;
    let height = top(Vec2::new(x, place.y), level)?;
    let flat = (-BEFORE..=AFTER).all(|i| {
        let there = Vec2::new(x + side * i as f32 * TILE, place.y);
        let sky = Vec2::new(there.x, height + TILE / 2.0);
        top(there, level) == Some(height) && level.is_clear(sky, sky + Vec2::Y * 4.0 * TILE)
    });
    flat.then_some(Vec2::new(x, height))
}

/// Une racine a l'ecran : il y en a autant que dans le niveau.
#[derive(Component)]
pub struct RootSprite;

/// Le dernier pas de l'arbre.
#[derive(Component)]
pub struct Tread(f32);

/// Juste apres les mouvements des ennemis : il ecrase les autres, fait trembler
/// le sol et perd ses feuilles ; et ses racines sortent.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn run_treants(
    mut commands: Commands,
    art: Res<Art>,
    mut trees: Query<(Entity, &Enemy, &Look, &mut Sprite, Option<&mut Tread>)>,
    mut roots: Query<
        (Entity, &mut Transform, &mut Sprite),
        (With<RootSprite>, Without<Enemy>, Without<Player>),
    >,
    hero: Single<&Transform, With<Player>>,
    mut shake: ResMut<Shake>,
    mut heard: MessageWriter<Heard>,
) {
    let hero = hero.translation.truncate();
    let mut sprouts = Vec::new();
    let mut areas = Vec::new();
    for (entity, enemy, _, _, tread) in &mut trees {
        if enemy.kind != Kind::Treant {
            continue;
        }
        sprouts.extend(enemy.tree.sprouts.iter().copied());
        let place = enemy.position;
        let feet = place - Vec2::Y * SIZE.y / 2.0;
        let roars = enemy.tree.mood == Mood::Wakes && enemy.tree.clock > 0.45;
        let close = 1.0 - (place.distance(hero) / (18.0 * TILE)).min(1.0);
        if roars {
            shake.0 = shake.0.max(0.5 * SHAKE_TIME);
        }
        if !enemy.hunts() {
            continue;
        }
        areas.push((entity, place, SIZE));
        let Some(mut tread) = tread else {
            commands.entity(entity).insert(Tread(place.x));
            fall_leaves(&mut commands, place, 14);
            continue;
        };
        if (place.x - tread.0).abs() > 2.2 * TILE {
            tread.0 = place.x;
            shake.0 = shake.0.max(0.45 * close * SHAKE_TIME);
            heard.write(Heard(Sfx::Stride, feet));
            for side in [-1.0, 1.0] {
                let toss = Toss {
                    velocity: Vec2::new(side * 90.0, 70.0),
                    gravity: 220.0,
                    life: 0.45,
                };
                let soil = Color::srgb_u8(124, 104, 124);
                throw(
                    &mut commands,
                    feet + Vec2::new(side * 40.0, 6.0),
                    Bit::Dust,
                    soil,
                    toss,
                );
            }
            fall_leaves(&mut commands, place, 2);
        }
    }
    for (victim, enemy, look, mut sprite, _) in &mut trees {
        let hit = |&(tree, place, size): &(Entity, Vec2, Vec2)| {
            tree != victim && overlaps(place, size, enemy.position, enemy.size())
        };
        if !enemy.is_untouchable() && areas.iter().any(hit) {
            squash(&mut commands, victim, look, &mut sprite);
            heard.write(Heard(Sfx::Stomp, enemy.position));
        }
    }
    let mut left = sprouts.into_iter();
    let place = |sprout: &Sprout| (sprout.foot + Vec2::Y * (ROOT_IMAGE.y / 2.0 - 4.0)).extend(2.2);
    for (entity, mut transform, mut sprite) in &mut roots {
        let Some(sprout) = left.next() else {
            commands.entity(entity).despawn();
            continue;
        };
        transform.translation = place(&sprout);
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = sprout.image();
        }
    }
    for sprout in left {
        commands.spawn((
            LevelEntity,
            RootSprite,
            Sprite {
                custom_size: Some(ROOT_IMAGE),
                ..art.root.sprite(sprout.image())
            },
            Transform::from_translation(place(&sprout)),
        ));
    }
}

/// Des feuilles tombent de ses branches.
fn fall_leaves(commands: &mut Commands, place: Vec2, count: usize) {
    for i in 0..count {
        let spread = (i as f32 * 2.4 + place.x).sin();
        let toss = Toss {
            velocity: Vec2::new(70.0 * spread, 40.0),
            gravity: 130.0,
            life: 1.3,
        };
        let color = if i % 2 == 0 { 0xc45264 } else { 0x883262 };
        let from = place + Vec2::new(80.0 * spread, 80.0 + 12.0 * (i % 4) as f32);
        throw(commands, from, Bit::Leaf, Srgba::from_u32(color), toss);
    }
}

trait FromHex {
    fn from_u32(hex: u32) -> Color;
}

impl FromHex for Srgba {
    fn from_u32(hex: u32) -> Color {
        let [_, r, g, b] = hex.to_be_bytes();
        Color::srgb_u8(r, g, b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        enemy::Contact,
        level::{LevelFile, Levels},
        player::{Input, PLAYER_SIZE, advance},
    };

    const DT: f32 = 1.0 / 60.0;

    fn scene(more: &[(IVec2, char)]) -> (Level, Enemy) {
        let mut file = LevelFile::blank("Essai".into());
        file.paint(IVec2::new(20, 2), TREANT).unwrap();
        for &(cell, symbol) in more {
            file.paint(cell, symbol).unwrap();
        }
        let level = Level::new(&file);
        let tree = level.enemies[0].clone();
        (level, tree)
    }

    /// Endormi, il ne blesse pas ; et rien ne le bat.
    #[test]
    fn it_wakes_once_passed() {
        let (level, mut tree) = scene(&[]);
        let hero = |far: f32| tree.position + Vec2::new(far * TILE, 15.0 - SIZE.y / 2.0);
        let (before, on, after) = (hero(-3.0), hero(0.0), hero(5.0));
        (0..200).for_each(|_| tree.act(before, &level, DT));
        assert_eq!(tree.tree.mood, Mood::Asleep);
        assert_eq!(tree.contact(on, -Vec2::Y), None);
        assert!(tree.is_untouchable());
        tree.act(after, &level, DT);
        assert_eq!(tree.tree.mood, Mood::Wakes);
        let hit = (0..240).any(|_| {
            tree.act(after, &level, DT);
            // Meme en lui tombant dessus.
            tree.contact(after, -100.0 * Vec2::Y) == Some(Contact::Grip)
        });
        assert!(hit);
    }

    /// Ses racines previennent, et laissent toujours de quoi se recevoir.
    #[test]
    fn roots_warn_first() {
        let sprout = |age| Sprout {
            foot: Vec2::ZERO,
            age,
        };
        assert!(sprout(WARNS).area().is_none());
        assert!(sprout(1.0).area().is_some());
        assert!(sprout(STAYS).area().is_none());
        let level = Level::new(Levels::load().get(6).unwrap());
        for x in 0..level.width {
            let place = Vec2::new((x as f32 + 0.5) * TILE, 2.0 * TILE);
            if let Some(foot) = soil(place, 1.0, &level) {
                for i in -BEFORE..=AFTER {
                    assert!(level.is_ground(foot + Vec2::new(i as f32 * TILE, -4.0)));
                }
            }
        }
    }

    /// Le bois hante : un heros qui court et saute a temps lui echappe, de peu,
    /// et l'arbre reste coince devant le passage. Un heros qui s'arrete, non.
    #[test]
    fn it_chases_through_the_woods() {
        let level = Level::new(Levels::load().get(6).unwrap());
        let found = level.enemies.iter().find(|one| one.kind == Kind::Treant);
        let sleeping = found.expect("l'arbre du niveau 6");
        for stops in [false, true] {
            let mut tree = sleeping.clone();
            let mut hero = Vec2::new(tree.position.x - 5.0 * TILE, 2.0 * TILE + 15.0);
            let (mut player, mut velocity) = (Player::default(), Vec2::ZERO);
            let mut touched = level.touched.clone();
            let (mut closest, mut roots, mut caught, mut held) = (f32::MAX, 0, false, false);
            for frame in 0..60 * 20 {
                let waits = stops && hero.x > sleeping.position.x + 25.0 * TILE;
                // Il saute au bord d'un trou, et devant une racine.
                let edge = hero + Vec2::new(0.8 * TILE, -TILE);
                let thorn = |one: &Sprout| {
                    let far = one.foot.x - hero.x;
                    (0.0..1.9 * TILE).contains(&far) && one.age < STAYS
                };
                let jumps = !level.is_ground(edge) || tree.tree.sprouts.iter().any(thorn);
                let jump = jumps || (held && velocity.y > 0.0);
                let input = Input {
                    direction: if waits { 0.0 } else { 1.0 },
                    jump_held: jump,
                    jump_pressed: jump && player.grounded && !held,
                    ..default()
                };
                held = jump;
                let time = frame as f32 * DT;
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
                let before = tree.tree.sprouts.len();
                tree.act(hero, &level, DT);
                roots += usize::from(tree.tree.sprouts.len() > before);
                caught |= tree.contact(hero, velocity).is_some();
                if tree.hunts() {
                    closest = closest.min(hero.x - tree.position.x);
                }
                if caught || tree.tree.mood == Mood::Tired {
                    break;
                }
            }
            assert_eq!(caught, stops, "{} {closest}", hero.x / TILE);
            if !stops {
                assert_eq!(tree.tree.mood, Mood::Tired);
                let run = (tree.position.x - sleeping.position.x) / TILE;
                assert!(run > 60.0 && roots >= 4, "{run} {roots}");
                assert!((4.0 * TILE..9.0 * TILE).contains(&closest), "{closest}");
                assert!(hero.x - PLAYER_SIZE.x > tree.position.x + SIZE.x / 2.0);
            }
        }
    }
}
