//! Les lanternes et les chaines pendues aux plafonds : elles se balancent quand
//! Kitsu passe dessous en dash, et fremissent a peine quand il court. Rien n'est
//! solide ici. Leurs images viennent de generate_chains.py.

use std::f32::consts::TAU;

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Animated, Art},
    dark::{Glow, SHINE},
    gleam::{self, Gleam},
    level::{Level, LevelEntity, LevelFile, Theme},
    menu::AppState,
    pan::Heard,
    physics::{TILE, Velocity, step},
    player::{Player, RUN_SPEED},
    sound::Sfx,
    spots::chance,
};

/// chains.png : une ligne par monde.
pub const SIZE: UVec2 = UVec2::new(16, 20);
pub const COLUMNS: usize = 6;
pub const WORLDS: [Theme; 5] = [
    Theme::Cave,
    Theme::Haunted,
    Theme::Factory,
    Theme::Castle,
    Theme::Pirate,
];
const BOLT: usize = 2;
const LANTERN: usize = 3;
const END: usize = 5;
/// D'un maillon au suivant : un de face, un de profil.
const LINK: f32 = 10.0;

/// Derriere tout le jeu, devant le decor du fond.
const DEPTH: f32 = -0.7;
/// Une toutes les tant de cases ; et le plus haut plafond ou l'on en accroche.
const EVERY: i32 = 13;
const TALLEST: i32 = 14;
/// Au-dessus du sol, la place laissee a Kitsu : au moins, et parfois un peu plus.
const ROOM: f32 = 2.9 * TILE;
const MORE: f32 = 1.6 * TILE;
const SHORTEST: f32 = 1.2 * TILE;

/// Ce qui les ramene, et ce qui les calme.
const GRAVITY: f32 = 900.0;
const CALM: f32 = 0.55;
/// Le bout suit le reste avec un peu de retard : la chaine se courbe.
const WHIP: f32 = 70.0;
const WHIP_CALM: f32 = 7.0;

/// Le souffle d'un dash : jusqu'ou, de chaque cote puis au-dessus de lui.
const WIDE: f32 = 1.8 * TILE;
const HIGH: f32 = 6.0 * TILE;
/// De combien il pousse le bout : une part de sa longueur, mais pas trop.
const SWING: f32 = 0.42;
const FAR: f32 = 1.5 * TILE;
/// En courant, l'air bouge a peine.
const BREEZE: f32 = 0.1;
/// Elle cliquette si elle se reposait depuis ce temps-la.
const QUIET: f32 = 0.9;
/// Plus loin que ca de Kitsu, on ne les voit pas.
const SIGHT: f32 = 30.0 * TILE;

#[derive(Component)]
struct Pendulum {
    /// Ou elle est accrochee.
    pivot: Vec2,
    length: f32,
    /// De combien elle est poussee de cote, en bas, et sa vitesse.
    lean: f32,
    speed: f32,
    /// Et son bout, qui traine un peu.
    tip: f32,
    tip_speed: f32,
    /// Le roulis du bateau, et l'heure.
    roll: f32,
    clock: f32,
    /// Depuis le dernier cliquetis.
    quiet: f32,
}

impl Pendulum {
    fn new(pivot: Vec2, length: f32, roll: f32) -> Self {
        Self {
            pivot,
            length,
            lean: 0.0,
            speed: 0.0,
            tip: 0.0,
            tip_speed: 0.0,
            roll,
            clock: TAU * chance(pivot.x as i32, 8),
            quiet: QUIET,
        }
    }

    /// Ses allers-retours : une longue chaine se balance lentement.
    fn pace(&self) -> f32 {
        (GRAVITY / self.length).sqrt()
    }

    /// Ce que l'air deplace par Kitsu lui donne de vitesse, pendant `dt`.
    fn gust(&self, hero: Vec2, speed: f32, dashes: bool, dt: f32) -> f32 {
        let aside = (hero.x - self.pivot.x - self.tip).abs();
        let under = (self.pivot.y - self.length - hero.y).max(0.0);
        if aside > WIDE || under > HIGH || hero.y > self.pivot.y {
            return 0.0;
        }
        let near = ((1.0 - aside / WIDE) * (1.0 - under / HIGH) * 1.6).min(1.0);
        let force = if dashes {
            1.0
        } else {
            BREEZE * (speed.abs() / RUN_SPEED).min(1.0)
        };
        let goal = (SWING * self.length).min(FAR) * self.pace();
        goal * near * force * speed * dt / (1.1 * TILE)
    }

    /// Vrai si elle cliquette : ce coup de vent la reveille.
    fn swing(&mut self, gust: f32, dashes: bool, dt: f32) -> bool {
        self.clock += dt;
        self.quiet += dt;
        let most = 1.3 * (SWING * self.length).min(FAR) * self.pace();
        if gust != 0.0 {
            self.speed = (self.speed + gust).clamp(-most, most);
        }
        let roll = self.roll * (self.clock * 0.9).sin();
        self.speed += (self.pace().powi(2) * (roll - self.lean) - CALM * self.speed) * dt;
        self.lean += self.speed * dt;
        self.tip_speed += (WHIP * (self.lean - self.tip) - WHIP_CALM * self.tip_speed) * dt;
        self.tip += self.tip_speed * dt;
        if self.roll == 0.0 && self.lean.abs() + self.tip.abs() < 0.4 && self.speed.abs() < 1.0 {
            (self.lean, self.speed, self.tip, self.tip_speed) = (0.0, 0.0, 0.0, 0.0);
        }
        let strong = dashes && gust.abs() > 0.05 * most;
        let rings = strong && self.quiet > QUIET;
        if strong {
            self.quiet = 0.0;
        }
        rings
    }

    /// Ou en est la chaine, a cette longueur du plafond, et son angle.
    fn at(&self, down: f32) -> (Vec2, f32) {
        let part = down / self.length;
        let bend = self.tip - self.lean;
        let aside = self.lean * part + bend * part * part;
        // Penchee, elle remonte un peu.
        let down = down - aside * aside / (2.0 * self.length);
        let slope = (self.lean + 2.0 * bend * part) / self.length;
        (self.pivot + Vec2::new(aside, -down), slope.atan())
    }
}

/// Un maillon, ou ce qui pend au bout.
#[derive(Component)]
struct Piece {
    of: Entity,
    down: f32,
    /// Elle penche avec la chaine. Les maillons restent droits : ils sont nets.
    tilts: bool,
}

fn row(theme: Theme) -> Option<usize> {
    WORLDS.iter().position(|&world| world == theme)
}

/// Le feu de sa lanterne.
fn fire(theme: Theme) -> Color {
    match theme {
        Theme::Haunted => gleam::FOX_FIRE,
        Theme::Factory => gleam::GOLD,
        _ => gleam::FIRE,
    }
}

/// Une chaine : son attache, sa longueur, et si elle porte une lanterne.
type Hung = (Vec2, f32, bool);

/// Aux plafonds de roche, la ou rien d'autre ne passe.
fn chains(level: &Level, file: &LevelFile) -> Vec<Hung> {
    if row(level.theme).is_none() || level.water {
        return Vec::new();
    }
    let arena = file.arena();
    let mut found: Vec<Hung> = Vec::new();
    for x in 2..level.width - 2 {
        if arena.as_ref().is_some_and(|arena| arena.contains(&x)) {
            continue;
        }
        // Dehors, le pont du bateau n'a pas de plafond.
        let pivot_x = (x as f32 + 0.5) * TILE;
        if level.theme == Theme::Pirate && !level.is_dark(pivot_x) {
            continue;
        }
        // Au-dessus, ce n'est plus que le bord du niveau : on ne le voit pas.
        for y in 4..file.ceiling(x).min(level.height) {
            let open = |x: i32, y: i32| file.at(IVec2::new(x, y)) == '.';
            let roof = (x - 1..=x + 1).all(|x| file.at(IVec2::new(x, y)) == '#');
            if !roof || !open(x, y - 1) {
                continue;
            }
            let tall = (1..=TALLEST).take_while(|down| open(x, y - down)).count() as i32;
            let floor = file.at(IVec2::new(x, y - 1 - tall)) == '#';
            let top = y as f32 * TILE;
            let room = ROOM + MORE * chance(x, 6);
            let length = tall as f32 * TILE - room;
            let length = (length / LINK).floor() * LINK;
            let drop = (length / TILE).ceil() as i32 + 1;
            // Plus bas, elle va plus loin : elle n'entre pas dans les murs.
            let far = 1.5 * (SWING * length).min(FAR) + TILE / 2.0;
            let clear = (-3..=3_i32).all(|side| {
                let near = (side.abs() as f32 - 1.0).max(0.0) * TILE;
                let from = (length * near / far / TILE) as i32 + 1;
                near > far || (from..=drop).all(|down| open(x + side, y - down))
            });
            let pivot = Vec2::new(pivot_x, top);
            let alone = !found.iter().any(|(other, ..)| {
                let gap = (pivot - *other).abs();
                gap.x < (EVERY as f32 + 5.0 * chance(x, 7)) * TILE && gap.y < 6.0 * TILE
            });
            if floor && length >= SHORTEST && clear && alone {
                found.push((pivot, length, chance(x, 9) < 0.6));
            }
        }
    }
    found
}

pub fn spawn_chains(commands: &mut Commands, art: &Art, level: &Level, file: &LevelFile) {
    let Some(row) = row(level.theme) else {
        return;
    };
    let roll = if level.theme == Theme::Pirate {
        7.0
    } else {
        0.0
    };
    let first = row * COLUMNS;
    for (pivot, length, lit) in chains(level, file) {
        let pendulum = Pendulum::new(pivot, length, roll);
        let of = commands.spawn((LevelEntity, pendulum)).id();
        let piece = |image: usize, down: f32, z: f32| {
            (
                LevelEntity,
                Piece {
                    of,
                    down,
                    tilts: image >= LANTERN,
                },
                Sprite {
                    custom_size: Some(SIZE.as_vec2() * 2.0),
                    ..art.chains.sprite(first + image)
                },
                Anchor::TOP_CENTER,
                Transform::from_translation((pivot - Vec2::Y * down).extend(z)),
            )
        };
        let links = (length / LINK) as usize;
        for link in 0..links {
            // Ceux de face passent devant.
            let z = DEPTH + if link % 2 == 0 { 0.01 } else { 0.0 };
            commands.spawn(piece(link % 2, link as f32 * LINK, z));
        }
        commands.spawn(piece(BOLT, 0.0, DEPTH + 0.02));
        if !lit {
            commands.spawn(piece(END, length, DEPTH + 0.02));
            continue;
        }
        let flame = || Animated {
            first: first + LANTERN,
            frames: 2,
            fps: 1.5 + chance(pivot.x as i32, 3),
        };
        let gleam = Gleam {
            shift: Vec2::new(0.0, -16.0),
            ..Gleam::flame(fire(level.theme), 4.5 * TILE)
        };
        commands.spawn((piece(LANTERN, length, DEPTH + 0.02), flame(), gleam));
        // Dans la cale, on la voit de loin, par-dessus le noir.
        if level.is_dark(pivot.x) {
            commands.spawn((piece(LANTERN, length, SHINE), flame(), Glow));
        }
    }
}

pub struct ChainPlugin;

impl Plugin for ChainPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (blow, follow).chain().run_if(in_state(AppState::Playing)),
        );
    }
}

fn blow(
    time: Res<Time>,
    hero: Single<(&Transform, &Velocity, &Player)>,
    mut pendulums: Query<&mut Pendulum>,
    mut heard: MessageWriter<Heard>,
) {
    let dt = step(&time);
    let (place, velocity, player) = *hero;
    let place = place.translation.truncate();
    if dt == 0.0 {
        return;
    }
    let moves = player.death.is_none() && player.trip.is_none();
    let dashes = moves && player.is_dashing();
    for mut pendulum in &mut pendulums {
        if (pendulum.pivot.x - place.x).abs() > SIGHT {
            continue;
        }
        let speed = if moves { velocity.0.x } else { 0.0 };
        let gust = pendulum.gust(place, speed, dashes, dt);
        if pendulum.swing(gust, dashes, dt) {
            let low = pendulum.at(pendulum.length).0;
            heard.write(Heard(Sfx::Clink, low));
        }
    }
}

/// Chaque maillon a sa place, sur la grille des pixels.
fn follow(
    pendulums: Query<&Pendulum, Changed<Pendulum>>,
    mut pieces: Query<(&Piece, &mut Transform)>,
) {
    for (piece, mut transform) in &mut pieces {
        let Ok(pendulum) = pendulums.get(piece.of) else {
            continue;
        };
        let (place, angle) = pendulum.at(piece.down);
        let place = (place / 2.0).round() * 2.0;
        let turn = if piece.tilts { angle } else { 0.0 };
        let wanted = Transform::from_translation(place.extend(transform.translation.z))
            .with_rotation(Quat::from_rotation_z(turn));
        transform.set_if_neq(wanted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    const DT: f32 = 1.0 / 60.0;
    /// Voir player.rs.
    const DASH: f32 = 620.0;

    fn hung(length: f32) -> Pendulum {
        Pendulum::new(Vec2::new(500.0, 64.0 + ROOM + length), length, 0.0)
    }

    /// Il passe dessous ; jusqu'ou va le bout, puis combien de cliquetis.
    fn pass(pendulum: &mut Pendulum, speed: f32, dashes: bool) -> (f32, usize) {
        let mut hero = Vec2::new(500.0 - speed.signum() * 60.0, 64.0 + 15.0);
        let (mut most, mut rings) = (0.0_f32, 0);
        for _ in 0..90 {
            let gust = pendulum.gust(hero, speed, dashes, DT);
            rings += usize::from(pendulum.swing(gust, dashes, DT));
            hero.x += speed * DT;
            if pendulum.tip.abs() > most.abs() {
                most = pendulum.tip;
            }
        }
        (most, rings)
    }

    #[test]
    fn the_image_matches() {
        let png = std::fs::read("assets/chains.png").unwrap();
        let size = [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()));
        let cells = UVec2::new(COLUMNS as u32, WORLDS.len() as u32);
        assert_eq!(UVec2::from(size), (SIZE + 2) * cells);
    }

    #[test]
    fn a_dash_makes_it_swing_then_it_calms_down() {
        for length in [50.0, 120.0, 260.0] {
            for side in [-1.0, 1.0] {
                let mut pendulum = hung(length);
                let (far, rings) = pass(&mut pendulum, side * DASH, true);
                // Dans le sens du dash, et jamais a l'horizontale.
                assert!(
                    (8.0..0.8 * length).contains(&(far * side)),
                    "{length} : {far}"
                );
                assert_eq!(rings, 1, "{length}");
                for _ in 0..(20.0 / DT) as usize {
                    pendulum.swing(0.0, false, DT);
                }
                assert_eq!((pendulum.lean, pendulum.tip), (0.0, 0.0), "{length}");
            }
        }
    }

    #[test]
    fn running_barely_moves_it() {
        let dash = pass(&mut hung(120.0), DASH, true).0;
        let (run, rings) = pass(&mut hung(120.0), RUN_SPEED, false);
        assert!(run > 0.0 && run < 0.3 * dash, "{run} {dash}");
        assert_eq!(rings, 0);
    }

    /// Meme secouee sans arret par de grosses images, elle ne s'emballe pas.
    #[test]
    fn it_never_goes_wild() {
        let mut pendulum = hung(50.0);
        for i in 0..2000 {
            let side = if i / 7 % 2 == 0 { 1.0 } else { -1.0 };
            pendulum.swing(side * 900.0, true, 1.0 / 30.0);
            assert!(pendulum.tip.abs() < 3.0 * TILE, "{}", pendulum.tip);
        }
    }

    #[test]
    fn worlds_with_ceilings_have_some() {
        let levels = Levels::load();
        for (number, _) in levels.all() {
            let file = levels.get(number).unwrap();
            let level = Level::new(file);
            let found = chains(&level, file);
            let wanted = WORLDS.contains(&file.theme);
            assert_eq!(!found.is_empty(), wanted, "niveau {number}");
            assert!(found.len() < 45, "niveau {number} : {}", found.len());
            for (pivot, length, _) in found {
                // Kitsu passe dessous sans la traverser.
                let low = pivot - Vec2::Y * (length + 1.0);
                assert!(level.is_clear(pivot - Vec2::Y, low), "{number} {pivot}");
                assert!(level.is_clear(low, low - Vec2::Y * 2.0 * TILE), "{number}");
                // Et elle n'entre pas dans les murs, au plus fort d'un dash.
                for side in [-1.0, 1.0] {
                    let mut pendulum = Pendulum::new(pivot, length, 0.0);
                    let mut hero = low - Vec2::new(side * 60.0, 2.0 * TILE);
                    for _ in 0..90 {
                        let gust = pendulum.gust(hero, side * DASH, true, DT);
                        pendulum.swing(gust, true, DT);
                        hero.x += side * DASH * DT;
                        let cell = (pendulum.at(length + 16.0).0 / TILE).floor().as_ivec2();
                        assert_eq!(file.at(cell), '.', "niveau {number} {pivot}");
                    }
                }
            }
        }
    }
}
