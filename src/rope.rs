//! Les cordes qui pendent d'un mat : le heros les attrape au vol, se balance,
//! et saute pour les lacher.

use bevy::prelude::*;

use crate::{
    art::{Animated, Art, LOOP, rigging},
    level::{DEPTH, Level, LevelEntity},
    physics::{TILE, is_stuck, step},
    player::{PLAYER_SIZE, Player},
};

/// Du bout de la vergue au noeud.
pub const LENGTH: f32 = 5.0 * TILE;
/// Il ne s'accroche pas sous le noeud. Pris trop haut, il se laisse glisser
/// jusqu'a `SNUG`, a cette vitesse.
const HIGHEST: f32 = 0.3 * TILE;
const SNUG: f32 = 3.2 * TILE;
const SLIP: f32 = 130.0;
const LOWEST: f32 = LENGTH - 10.0;
/// A cette distance de la corde, il l'attrape.
const GRIP: f32 = 13.0;
/// La pesanteur du balancier, et l'elan qu'il se donne en poussant.
const PULL: f32 = 1300.0;
const PUMP: f32 = 3.0;
const FRICTION: f32 = 0.35;
/// Le plus grand angle, et la plus grande vitesse, en radians.
const WIDEST: f32 = 1.15;
const FASTEST: f32 = 3.2;
/// Il ne reprend pas tout de suite la corde qu'il vient de lacher.
const REST: f32 = 0.45;

/// Une corde : l'endroit ou elle est attachee.
#[derive(Clone, Copy)]
pub struct Rope(pub Vec2);

/// La derniere corde prise par le heros. Elle fait partie de lui, pour que le
/// solveur puisse essayer plusieurs suites.
#[derive(Clone, Copy)]
pub struct Swing {
    pub rope: usize,
    /// 0 a la verticale, positif vers la droite.
    pub angle: f32,
    pub spin: f32,
    /// Ou il la tient, depuis le haut.
    along: f32,
    pub held: bool,
    /// Depuis combien de temps il l'a lachee.
    free: f32,
}

/// Une image du balancier.
fn swing(angle: &mut f32, spin: &mut f32, push: f32, dt: f32) {
    *spin += (push * PUMP * angle.cos() - PULL / LENGTH * angle.sin() - FRICTION * *spin) * dt;
    *spin = spin.clamp(-FASTEST, FASTEST);
    *angle += *spin * dt;
    if angle.abs() > WIDEST {
        *angle = angle.clamp(-WIDEST, WIDEST);
        *spin = 0.0;
    }
}

fn along(angle: f32) -> Vec2 {
    Vec2::new(angle.sin(), -angle.cos())
}

impl Swing {
    /// La corde que touche ce heros en l'air. `last` : celle qu'il a lachee.
    pub fn grab(level: &Level, last: Option<Swing>, hero: Vec2, velocity: Vec2) -> Option<Self> {
        level
            .ropes
            .iter()
            .enumerate()
            .find_map(|(rope, &Rope(top))| {
                let last = last.filter(|last| last.rope == rope);
                if last.is_some_and(|last| last.free < REST) {
                    return None;
                }
                let down = along(last.map_or(0.0, |last| last.angle));
                let place = hero - top;
                let (depth, aside) = (place.dot(down), place.perp_dot(down).abs());
                if !(HIGHEST..LENGTH + 6.0).contains(&depth) || aside > GRIP {
                    return None;
                }
                let angle = place.x.atan2(-place.y);
                let along = place.length().min(LOWEST);
                let spin = (velocity.x * angle.cos() + velocity.y * angle.sin()) / along;
                let swing = Self {
                    rope,
                    angle,
                    spin: spin.clamp(-FASTEST, FASTEST),
                    along,
                    held: true,
                    free: 0.0,
                };
                (!is_stuck(swing.place(level), PLAYER_SIZE, level)).then_some(swing)
            })
    }

    /// Ou est le heros qui la tient.
    pub fn place(&self, level: &Level) -> Vec2 {
        level.ropes[self.rope].0 + self.along * along(self.angle)
    }

    /// Le bord droit de l'ecran l'arrete ici, sans qu'il lache.
    pub fn stop_at(&mut self, level: &Level, x: f32) {
        let aside = (x - level.ropes[self.rope].0.x) / self.along;
        self.angle = aside.clamp(-1.0, 1.0).asin().clamp(-WIDEST, WIDEST);
        self.spin = self.spin.min(0.0);
    }

    pub fn velocity(&self) -> Vec2 {
        self.along * self.spin * Vec2::new(self.angle.cos(), self.angle.sin())
    }

    /// Le heros se balance ; ou la corde, seule, se calme.
    pub fn advance(&mut self, level: &Level, push: f32, dt: f32) {
        let before = self.angle;
        if self.held {
            let height = self.along;
            self.along = height.max((height + SLIP * dt).min(SNUG));
            swing(&mut self.angle, &mut self.spin, push, dt);
            if is_stuck(self.place(level), PLAYER_SIZE, level) {
                (self.angle, self.along) = (before, height);
                self.spin *= -0.3;
            }
        } else {
            self.free += dt;
            settle(&mut self.angle, &mut self.spin, dt);
        }
    }
}

/// Personne ne la tient : elle s'arrete bien plus vite.
fn settle(angle: &mut f32, spin: &mut f32, dt: f32) {
    swing(angle, spin, 0.0, dt);
    *spin *= (-1.2 * dt).exp();
}

/// Le pied du mat : la colonne et la premiere ligne au-dessus du sol. Le plus
/// pres possible de la corde, sinon il sort de l'eau.
fn mast(level: &Level, tip: IVec2) -> IVec2 {
    let floor = |x: i32| {
        let inside = (0..level.width).contains(&x);
        let mut rows = (0..tip.y - 1).rev().filter(|_| inside);
        rows.find(|&y| level.is_solid(IVec2::new(x, y)))
    };
    let sides = (2..=7).flat_map(|far| [-far, far]);
    let found = sides.into_iter().find_map(|far| {
        let y = floor(tip.x + far)?;
        // Un pas de plus, pour ne pas etre tout au bord.
        let inland = far + far.signum();
        let far = if floor(tip.x + inland) == Some(y) {
            inland
        } else {
            far
        };
        Some(IVec2::new(tip.x + far, y + 1))
    });
    found.unwrap_or(IVec2::new(tip.x - 2, -DEPTH))
}

const PARTS: usize = 10;
const PART: f32 = LENGTH / PARTS as f32;

/// Un morceau de corde ; le dernier est le noeud.
#[derive(Component)]
pub struct Strand {
    rope: usize,
    part: usize,
}

/// La corde telle qu'on la voit : elle continue de bouger quand le heros est
/// mort, ou en a pris une autre.
#[derive(Component, Default)]
pub struct Sway {
    rope: usize,
    angle: f32,
    spin: f32,
    /// Ou il la tient.
    held: Option<f32>,
}

pub fn spawn_ropes(commands: &mut Commands, art: &Art, level: &Level) {
    let look = rigging::first(level.theme);
    for (rope, &Rope(top)) in level.ropes.iter().enumerate() {
        let tip = (top / TILE).floor().as_ivec2();
        let foot = mast(level, tip);
        let left = foot.x > tip.x;
        let toward = (tip.x - foot.x).signum();
        let mut piece = |image: usize, cell: IVec2, shift: Vec2, z: f32| {
            let sprite = Sprite {
                flip_x: left,
                ..art.ropes.sprite(look + image)
            };
            let shift = Vec2::new(shift.x * toward as f32, shift.y);
            let place = (cell.as_vec2() + 0.5) * TILE + shift;
            let place = Transform::from_translation(place.extend(z));
            commands.spawn((LevelEntity, sprite, place)).id()
        };
        for y in foot.y..tip.y {
            piece(rigging::MAST, IVec2::new(foot.x, y), Vec2::ZERO, -0.32);
        }
        let head = IVec2::new(foot.x, tip.y);
        piece(rigging::CROSS, head, Vec2::ZERO, -0.3);
        piece(rigging::TOP, head + IVec2::Y, Vec2::ZERO, -0.31);
        // Cale dans le coin du mat et de la vergue.
        let corner = head + IVec2::new(toward, -1);
        piece(rigging::STAY, corner, Vec2::new(-10.0, 10.0), -0.33);
        piece(rigging::TIP, tip, Vec2::ZERO, -0.3);
        for x in foot.x.min(tip.x) + 1..foot.x.max(tip.x) {
            piece(rigging::YARD, IVec2::new(x, tip.y), Vec2::ZERO, -0.31);
        }
        let flag = piece(rigging::FLAG, head + IVec2::Y, Vec2::new(20.0, -3.0), -0.34);
        commands.entity(flag).insert(Animated {
            first: look + rigging::FLAG,
            frames: LOOP,
            fps: 9.0,
        });
        commands.spawn((LevelEntity, Sway { rope, ..default() }));
        for part in 0..=PARTS {
            let image = if part == PARTS {
                rigging::KNOT
            } else {
                rigging::ROPE
            };
            let place = top - Vec2::Y * (part as f32 + 0.5) * PART;
            commands.spawn((
                LevelEntity,
                Strand { rope, part },
                art.ropes.sprite(look + image),
                // Le noeud cache le dernier morceau.
                Transform::from_translation(place.extend(2.4 + part as f32 * 0.001)),
            ));
        }
    }
}

/// Un point de la corde, a cette distance du haut.
fn point(sway: &Sway, far: f32, time: f32) -> Vec2 {
    // Le vent, quand elle est libre ; tenue, elle passe par ses mains.
    let wind = match sway.held {
        Some(_) => 0.0,
        None => 0.05 * (time * 1.4 + sway.rope as f32 * 1.7).sin(),
    };
    let angle = sway.angle + wind;
    let hand = sway.held.unwrap_or(LENGTH);
    let bend = -sway.spin * if sway.held.is_some() { 3.0 } else { 7.0 };
    let side = Vec2::new(angle.cos(), angle.sin());
    // Sous ses mains, le bout traine derriere.
    let tail = (far - hand).max(0.0) * -sway.spin * 0.1;
    let curve = (std::f32::consts::PI * (far / hand).min(1.0)).sin() * bend;
    far * along(angle) + side * (curve + tail)
}

pub fn rope_movement(
    time: Res<Time>,
    level: Res<Level>,
    player: Single<&Player>,
    mut sways: Query<&mut Sway>,
    mut strands: Query<(&Strand, &mut Transform)>,
) {
    let dt = step(&time);
    let now = time.elapsed_secs();
    for mut sway in &mut sways {
        let own = player.swing.filter(|swing| swing.rope == sway.rope);
        match own.filter(|_| player.death.is_none()) {
            Some(swing) => {
                (sway.angle, sway.spin) = (swing.angle, swing.spin);
                sway.held = swing.held.then_some(swing.along);
            }
            None => {
                let sway = &mut *sway;
                sway.held = None;
                settle(&mut sway.angle, &mut sway.spin, dt);
            }
        }
    }
    for (strand, mut transform) in &mut strands {
        let (Some(sway), Some(&Rope(top))) = (
            sways.iter().find(|sway| sway.rope == strand.rope),
            level.ropes.get(strand.rope),
        ) else {
            continue;
        };
        let start = point(sway, strand.part as f32 * PART, now);
        let end = point(sway, (strand.part + 1) as f32 * PART, now);
        let z = transform.translation.z;
        transform.translation = (top + (start + end) / 2.0).extend(z);
        let way = end - start;
        transform.rotation = Quat::from_rotation_z(way.x.atan2(-way.y));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        level::LevelFile,
        player::{Input, advance},
    };

    /// Un trou de douze cases, et une corde au milieu.
    fn gap() -> Level {
        let mut file = LevelFile::blank("Essai".into());
        for x in 40..52 {
            for y in 0..2 {
                file.paint(IVec2::new(x, y), '.').unwrap();
            }
        }
        file.paint(IVec2::new(45, 8), ';').unwrap();
        Level::new(&file)
    }

    struct Run {
        player: Player,
        position: Vec2,
        velocity: Vec2,
        time: f32,
    }

    impl Run {
        fn new() -> Self {
            Self {
                player: Player::default(),
                position: Vec2::new(30.0, 2.5) * TILE,
                velocity: Vec2::ZERO,
                time: 0.0,
            }
        }

        fn step(&mut self, level: &Level, input: Input, dt: f32) {
            self.time += dt;
            advance(
                &mut self.player,
                &mut self.position,
                &mut self.velocity,
                input,
                level,
                &mut level.touched.clone(),
                self.time,
                dt,
            );
        }

        fn holds(&self) -> bool {
            self.player.swing.is_some_and(|swing| swing.held)
        }

        /// Court, saute au bord, et s'accroche.
        fn catch(&mut self, level: &Level, dt: f32) {
            while !self.holds() {
                let edge = self.position.x > 39.2 * TILE;
                let input = Input {
                    direction: 1.0,
                    jump_held: edge,
                    jump_pressed: edge && self.player.grounded,
                    ..default()
                };
                self.step(level, input, dt);
                assert!(self.position.y > 0.0, "il n'attrape pas la corde");
            }
        }
    }

    /// Sans la corde, il tombe ; avec elle, il passe. A toutes les vitesses
    /// d'ecran.
    #[test]
    fn a_rope_crosses_a_wide_gap() {
        for rate in [30, 60, 144, 240] {
            let level = gap();
            let dt = 1.0 / rate as f32;
            let mut run = Run::new();
            run.catch(&level, dt);
            let right = |jump| Input {
                direction: 1.0,
                jump_held: jump,
                jump_pressed: jump,
                ..default()
            };
            // Il lache en remontant vers la droite.
            while run.player.swing.unwrap().angle < 0.45 {
                run.step(&level, right(false), dt);
                assert!(run.holds() && run.time < 10.0, "{rate} Hz");
            }
            run.step(&level, right(true), dt);
            assert!(!run.holds() && run.velocity.y > 400.0, "{rate} Hz");
            while !run.player.grounded {
                let held = Input {
                    jump_pressed: false,
                    ..right(true)
                };
                run.step(&level, held, dt);
                assert!(run.position.y > TILE, "{rate} Hz : tombe");
            }
            assert!(run.position.x > 51.5 * TILE, "{rate} Hz");
        }
    }

    /// Sans rien faire, il ne tombe pas ; en poussant dans le bon sens, il va
    /// de plus en plus haut ; vers le bas, il lache.
    #[test]
    fn it_can_hang_pump_and_let_go() {
        let (level, dt) = (gap(), 1.0 / 60.0);
        let mut run = Run::new();
        run.catch(&level, dt);
        for _ in 0..900 {
            run.step(&level, Input::default(), dt);
        }
        assert!(run.holds());
        assert!(run.player.swing.unwrap().angle.abs() < 0.1);
        let mut widest: f32 = 0.0;
        for _ in 0..600 {
            let spin = run.player.swing.unwrap().spin;
            let input = Input {
                direction: if spin < 0.0 { -1.0 } else { 1.0 },
                ..default()
            };
            run.step(&level, input, dt);
            widest = widest.max(run.player.swing.unwrap().angle.abs());
        }
        assert!(widest > 1.0 && widest <= WIDEST, "{widest}");
        let down = Input {
            pound_pressed: true,
            ..default()
        };
        run.step(&level, down, dt);
        assert!(!run.holds() && run.player.pound.is_none());
    }

    /// Le mat est sur le pont le plus proche.
    #[test]
    fn the_mast_stands_on_the_ground() {
        let level = gap();
        assert_eq!(mast(&level, IVec2::new(45, 8)), IVec2::new(38, 2));
        assert_eq!(mast(&level, IVec2::new(48, 8)), IVec2::new(53, 2));
    }
}
