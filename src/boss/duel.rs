//! Un joueur automatique pour les combats : les tests verifient que chaque boss
//! peut etre battu, et le mode capture les filme (voir capture.rs).

use super::*;
use crate::player::{Input, advance};

const DT: f32 = 1.0 / 60.0;
/// Chaque decision est gardee ce nombre d'images.
pub const HOLD: usize = 6;

#[derive(Clone)]
pub struct Duel {
    pub boss: Boss,
    pub player: Player,
    pub position: Vec2,
    pub velocity: Vec2,
    pub jump_held: bool,
    pub time: f32,
    /// Faux : il ne se sert jamais du dash.
    pub dashes: bool,
    /// Celle qui apparait dans l'arene, comme dans `boss_fight`.
    pub flame: Option<Vec2>,
}

/// Direction, saut, dash, attaque vers le bas.
pub type Choice = (f32, bool, bool, bool);

impl Duel {
    /// Une image. Faux si le heros est touche.
    pub fn step(&mut self, level: &Level, (direction, jump, dash, pound): Choice) -> bool {
        self.time += DT;
        let input = Input {
            direction,
            jump_held: jump,
            jump_pressed: jump && !self.jump_held,
            dash_pressed: dash && self.dashes,
            pound_pressed: pound,
            grab_pressed: false,
            enter_pressed: false,
            down: false,
            climb: 0.0,
        };
        self.jump_held = jump;
        advance(
            &mut self.player,
            &mut self.position,
            &mut self.velocity,
            input,
            level,
            &mut level.touched.clone(),
            self.time,
            DT,
        );
        self.player.invincible -= DT;
        self.boss.act(self.position, DT);
        if self.player.dashes == 0 && self.flame.is_none() {
            self.flame = self.boss.flame_place(self.position);
        }
        if let Some(flame) = self.flame
            && overlaps(self.position, PLAYER_SIZE, flame, Item::Flame.size())
        {
            self.flame = None;
            self.player.dashes += 1;
        }
        !self
            .boss
            .strike(self.position, &mut self.velocity, &mut self.player)
    }
}

pub struct Dice(pub u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }

    fn choice(&mut self) -> Choice {
        let direction = [-1.0, 1.0, 0.0][self.roll(3) as usize];
        (
            direction,
            self.roll(2) == 0,
            self.roll(8) == 0,
            self.roll(8) == 0,
        )
    }
}

/// Le dash et l'attaque vers le bas ne durent qu'une image.
pub fn at(choice: Choice, frame: usize) -> Choice {
    let first = frame == 0;
    (choice.0, choice.1, choice.2 && first, choice.3 && first)
}

/// Imagine plusieurs suites au hasard, et garde la meilleure. `plan` : celle
/// d'avant.
pub fn imagine(now: &Duel, level: &Level, dice: &mut Dice, plan: &[Choice]) -> Vec<Choice> {
    let mut best = (f32::MIN, vec![(0.0, false, false, false)]);
    for attempt in 0..70 {
        let mut choices = if attempt == 0 {
            plan.to_vec()
        } else {
            Vec::new()
        };
        while choices.len() < 15 {
            // Une decision est souvent gardee un moment.
            let choice = dice.choice();
            choices.push(choice);
            let held = (choice.0, choice.1, false, false);
            choices.extend(std::iter::repeat_n(held, dice.roll(4) as usize));
        }
        let mut duel = now.clone();
        let mut score = 0.0;
        'future: for (i, &choice) in choices.iter().enumerate() {
            for frame in 0..HOLD {
                let first = frame == 0;
                let choice = (choice.0, choice.1, choice.2 && first, choice.3 && first);
                if !duel.step(level, at(choice, frame)) {
                    score = -1e6 + i as f32;
                    break 'future;
                }
            }
            let hits = now.boss.hp - duel.boss.hp;
            score += 1000.0 * hits as f32;
            if duel.boss.state == Mood::Stunned {
                let arm = duel.boss.stuck_arm();
                let target = arm.map_or(duel.boss.position, |(center, _)| center);
                score -= duel.position.distance(target) / 100.0;
            }
            if let Some(flame) = duel.flame {
                score -= duel.position.distance(flame) / 100.0;
            }
        }
        if score > best.0 {
            best = (score, choices);
        }
    }
    best.1
}

/// Celui qui joue pendant qu'on filme.
#[cfg(feature = "capture")]
pub struct Fighter {
    dice: Dice,
    plan: Vec<Choice>,
    choice: Choice,
    frame: usize,
    jump_held: bool,
}

#[cfg(feature = "capture")]
impl Fighter {
    pub fn new(seed: u64) -> Self {
        Self {
            dice: Dice(seed),
            plan: Vec::new(),
            choice: (0.0, false, false, false),
            frame: 0,
            jump_held: false,
        }
    }

    /// Ce qu'il fait a cette image, s'il y a un boss a combattre.
    pub fn play(
        &mut self,
        level: &Level,
        player: &Player,
        position: Vec2,
        velocity: Vec2,
        time: f32,
    ) -> Option<Choice> {
        let boss = level.boss.clone().filter(Boss::is_fighting)?;
        if self.frame == 0 {
            let now = Duel {
                boss,
                player: player.clone(),
                position,
                velocity,
                jump_held: self.jump_held,
                time,
                dashes: true,
                flame: None,
            };
            self.plan = imagine(&now, level, &mut self.dice, &self.plan);
            self.choice = self.plan.remove(0);
        }
        let choice = at(self.choice, self.frame);
        self.frame = (self.frame + 1) % HOLD;
        self.jump_held = choice.1;
        Some(choice)
    }
}
