//! La pierre du golem : elle tombe devant lui, puis roule vers le heros. Elle
//! ecrase les autres ennemis, et se brise contre les murs, avec leurs briques.
//! Le golem lui-meme est dans enemy.rs. Ses images : generate_golem.py. Le tronc
//! du castor roule pareil, en plus gros (voir beaver.rs).

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    access::{Notice, What},
    achievements::Feat,
    art::Art,
    bits::{Bit, Toss, cloud, throw},
    enemy::{Enemy, Kind, Look, squash},
    hazard::Trap,
    level::{BOTTOM, Level, LevelEntity, brick_sprite},
    pan::Heard,
    physics::{GRAVITY, MAX_FALL, TILE, move_and_collide, overlaps},
    smash::{Knocked, shatter},
    sound::Sfx,
};

/// Sa place dans le decor, puis ce qui blesse : un peu moins que son image.
const SIZE: Vec2 = Vec2::splat(28.0);
const HARM: Vec2 = Vec2::splat(22.0);
const IMAGE: Vec2 = Vec2::splat(36.0);
pub const TURNS: usize = 8;
/// Elle avance d'autant entre deux de ses images.
const TURN: f32 = std::f32::consts::PI * SIZE.x / TURNS as f32;
/// Oubliee, elle finit par s'effriter.
const LIFE: f32 = 5.0;
/// Son petit rebond en touchant le sol.
const HOP: f32 = 150.0;

/// Le tronc du castor : plus gros, et il prend de la vitesse dans une descente.
pub const LOG_SIZE: Vec2 = Vec2::splat(40.0);
const LOG_HARM: Vec2 = Vec2::splat(32.0);
const LOG_IMAGE: Vec2 = Vec2::new(56.0, 76.0);
/// Le bout du tronc est en bas de son image : le reste part derriere.
const LOG_ANCHOR: Anchor = Anchor(Vec2::new(0.0, 28.0 / 76.0 - 0.5));
const LOG_LIFE: f32 = 7.0;
const LOG_FASTEST: f32 = 235.0;
const LOG_GAIN: f32 = 90.0;
/// Pose, il grossit en arrivant : le castor vient de l'abattre.
const LOG_GROWS: f32 = 0.25;

#[derive(Clone)]
pub struct Boulder {
    /// Un tronc, et s'il attend encore qu'on le pousse : il ne blesse pas.
    log: bool,
    waits: bool,
    /// La vitesse de sa poussee : il y revient sur le plat.
    push: f32,
    pub position: Vec2,
    velocity: Vec2,
    /// Sa vitesse, negative vers la gauche.
    speed: f32,
    age: f32,
    /// A-t-elle deja touche le sol ?
    pub landed: bool,
    rolling: bool,
}

/// Comment elle finit.
pub enum End {
    /// Contre un mur : les cases touchees.
    Wall(Vec<IVec2>),
    /// Usee, tombee, ou dans la lave.
    Gone,
}

impl Boulder {
    pub fn thrown(position: Vec2, speed: f32) -> Self {
        Self {
            log: false,
            waits: false,
            push: speed,
            position,
            velocity: Vec2::new(speed, 60.0),
            speed,
            age: 0.0,
            landed: false,
            rolling: false,
        }
    }

    /// Un tronc pose la, que le castor va pousser.
    pub fn felled(position: Vec2) -> Self {
        Self {
            log: true,
            waits: true,
            velocity: Vec2::ZERO,
            ..Self::thrown(position, 0.0)
        }
    }

    pub fn push(&mut self, speed: f32) {
        (self.waits, self.age) = (false, 0.0);
        (self.speed, self.push) = (speed, speed);
    }

    pub fn waits(&self) -> bool {
        self.waits
    }

    /// Ce qui blesse : rien, tant qu'il attend.
    pub fn area(&self) -> Option<(Vec2, Vec2)> {
        (!self.waits).then_some((self.position, self.harm()))
    }

    fn size(&self) -> Vec2 {
        if self.log { LOG_SIZE } else { SIZE }
    }

    fn harm(&self) -> Vec2 {
        if self.log { LOG_HARM } else { HARM }
    }

    /// Un pas de temps, comme pour les ennemis : le solveur a les memes.
    pub fn act(&mut self, level: &Level, dt: f32) -> Option<End> {
        self.age += dt;
        let size = self.size();
        if self.log && self.rolling {
            // Il devale la pente, puis ralentit sur le plat.
            let feet = self.position - Vec2::Y * size.y / 2.0;
            let slope = level.slope(feet).filter(|slope| feet.y - slope.top < 4.0);
            let down = slope.is_some_and(|slope| slope.downhill == self.speed.signum());
            let change = if down { LOG_GAIN } else { -LOG_GAIN } * dt;
            let fast = (self.speed.abs() + change).clamp(self.push.abs(), LOG_FASTEST);
            self.speed = fast * self.push.signum();
        }
        self.velocity.x = self.speed;
        self.velocity.y = (self.velocity.y - GRAVITY * dt).max(-MAX_FALL);
        let hits = move_and_collide(&mut self.position, &mut self.velocity, size, level, dt);
        if hits.wall {
            let half = size / 2.0;
            let side = self.position.x + self.speed.signum() * (half.x + 4.0);
            let cell = |y: f32| (Vec2::new(side, y) / TILE).floor().as_ivec2();
            let ends = [1.0, -1.0].map(|end| cell(self.position.y + end * (half.y - 2.0)));
            let mut cells = ends.to_vec();
            cells.dedup();
            return Some(End::Wall(cells));
        }
        self.rolling = hits.ground;
        if hits.ground && !self.landed {
            self.landed = true;
            self.velocity.y = if self.log { 0.0 } else { HOP };
        }
        let (place, harm) = (self.position, self.harm());
        let melts = level.hazards.iter().any(|hazard| {
            hazard.trap == Trap::Lava && overlaps(place, harm, hazard.home, Vec2::splat(TILE))
        });
        let life = if self.log { LOG_LIFE } else { LIFE };
        let old = self.age > life && !self.waits;
        let gone = old || place.y < BOTTOM || melts || level.swims(place);
        gone.then_some(End::Gone)
    }
}

/// L'image de la pierre de ce golem.
#[derive(Component)]
pub struct Rolling {
    owner: Entity,
    dust: f32,
    log: bool,
}

/// Juste apres les mouvements des ennemis.
#[allow(clippy::too_many_arguments)]
pub fn roll_boulders(
    mut commands: Commands,
    art: Res<Art>,
    mut level: ResMut<Level>,
    mut enemies: Query<(Entity, &mut Enemy, &Look, &mut Sprite)>,
    mut stones: Query<(Entity, &mut Rolling, &mut Transform, &mut Sprite), Without<Enemy>>,
    mut knocked: MessageWriter<Knocked>,
    mut heard: MessageWriter<Heard>,
    mut sfx: MessageWriter<Sfx>,
    mut feats: MessageWriter<Feat>,
    mut notices: MessageWriter<Notice>,
) {
    let mut areas = Vec::new();
    for (entity, mut enemy, ..) in &mut enemies {
        for cell in std::mem::take(&mut enemy.crash) {
            let Some(brick) = level.break_brick(cell) else {
                continue;
            };
            commands.entity(brick).despawn();
            let look = brick_sprite(&art, level.theme);
            shatter(&mut commands, (cell.as_vec2() + 0.5) * TILE, &look);
            feats.write(Feat::Brick);
            knocked.write(Knocked(cell));
        }
        let Some(boulder) = &enemy.boulder else {
            continue;
        };
        areas.extend(boulder.area());
        if stones.iter().all(|(_, stone, ..)| stone.owner != entity) {
            commands.spawn((
                LevelEntity,
                Rolling {
                    owner: entity,
                    dust: boulder.position.x,
                    log: boulder.log,
                },
                if boulder.log {
                    Sprite {
                        custom_size: Some(LOG_IMAGE),
                        ..art.log.sprite(0)
                    }
                } else {
                    Sprite {
                        custom_size: Some(IMAGE),
                        ..art.boulder.sprite(0)
                    }
                },
                if boulder.log {
                    LOG_ANCHOR
                } else {
                    Anchor::CENTER
                },
                Transform::from_translation(boulder.position.extend(2.2)),
            ));
        }
    }

    for (entity, mut stone, mut transform, mut sprite) in &mut stones {
        let owner = enemies.get(stone.owner).ok();
        let Some(boulder) = owner.and_then(|(_, enemy, ..)| enemy.boulder.as_ref()) else {
            // Elle s'est brisee, ou son golem est battu.
            commands.entity(entity).despawn();
            let place = transform.translation.truncate();
            if stone.log {
                splinter(&mut commands, place);
            } else {
                crumble(&mut commands, place);
            }
            let crash = if stone.log { Sfx::Smash } else { Sfx::Boulder };
            heard.write(Heard(crash, place));
            continue;
        };
        transform.translation.x = boulder.position.x;
        transform.translation.y = boulder.position.y;
        if boulder.waits {
            let grown = (boulder.age / LOG_GROWS).clamp(0.1, 1.0);
            sprite.custom_size = Some(LOG_IMAGE * grown);
        } else if boulder.log {
            sprite.custom_size = Some(LOG_IMAGE);
        }
        if let Some(atlas) = &mut sprite.texture_atlas {
            // Plus gros, il tourne moins vite.
            let step = TURN * boulder.size().x / SIZE.x;
            let turn = (boulder.position.x / step).floor() as i32;
            atlas.index = turn.rem_euclid(TURNS as i32) as usize;
        }
        // Un peu de poussiere derriere elle.
        if (boulder.position.x - stone.dust).abs() > TILE {
            stone.dust = boulder.position.x;
            if boulder.rolling {
                let back = -boulder.speed.signum();
                let toss = Toss {
                    velocity: Vec2::new(back * 30.0, 40.0),
                    gravity: 60.0,
                    life: 0.35,
                };
                let place = boulder.position + Vec2::new(back * 10.0, 6.0 - boulder.size().y / 2.0);
                throw(&mut commands, place, Bit::Dust, Color::WHITE, toss);
            }
        }
    }

    for (victim, enemy, look, mut sprite) in &mut enemies {
        let hit =
            |&(place, size): &(Vec2, Vec2)| overlaps(place, size, enemy.position, enemy.size());
        let spared = matches!(enemy.kind, Kind::Golem | Kind::Beaver);
        if !spared && !enemy.is_untouchable() && areas.iter().any(hit) {
            squash(&mut commands, victim, look, &mut sprite);
            notices.write(Notice::at(What::Beaten, enemy.position));
            sfx.write(Sfx::Stomp);
        }
    }
}

/// Ses eclats.
fn crumble(commands: &mut Commands, place: Vec2) {
    let stone = Color::srgb_u8(138, 130, 146);
    for i in 0..8 {
        let angle = std::f32::consts::PI * (i as f32 + 0.5) / 8.0;
        let toss = Toss {
            velocity: Vec2::from_angle(angle) * Vec2::new(150.0, 230.0 + 20.0 * (i % 3) as f32),
            gravity: GRAVITY / 2.0,
            life: 0.6,
        };
        throw(commands, place, Bit::Shard, stone, toss);
    }
    cloud(commands, place, Color::srgb(0.8, 0.72, 0.7));
}

/// Un tronc qui se brise : des eclats de bois et quelques feuilles.
fn splinter(commands: &mut Commands, place: Vec2) {
    for i in 0..12 {
        let angle = std::f32::consts::PI * (i as f32 + 0.5) / 12.0;
        let toss = Toss {
            velocity: Vec2::from_angle(angle) * Vec2::new(210.0, 260.0 + 30.0 * (i % 3) as f32),
            gravity: GRAVITY / 2.0,
            life: 0.7,
        };
        let (bit, color) = match i % 4 {
            0 => (Bit::Leaf, Color::srgb_u8(112, 168, 70)),
            1 => (Bit::Shard, Color::srgb_u8(122, 80, 54)),
            _ => (Bit::Shard, Color::srgb_u8(232, 186, 122)),
        };
        throw(commands, place, bit, color, toss);
    }
    cloud(commands, place, Color::srgb(0.86, 0.74, 0.58));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{enemy::Contact, level::LevelFile};

    const DT: f32 = 1.0 / 60.0;

    /// Un sol de 60 cases, avec un golem colonne 30, et ce qu'on y ajoute.
    fn scene(more: &[(IVec2, char)]) -> (Level, Enemy) {
        let mut file = LevelFile::blank("Essai".into());
        file.paint(IVec2::new(30, 2), '`').unwrap();
        for &(cell, symbol) in more {
            file.paint(cell, symbol).unwrap();
        }
        let level = Level::new(&file);
        let golem = level.enemies[0].clone();
        (level, golem)
    }

    /// Il previent, puis sa pierre roule vers le heros, a gauche ou a droite.
    #[test]
    fn the_boulder_rolls_to_the_hero() {
        for side in [-1.0, 1.0] {
            let (level, mut golem) = scene(&[]);
            let hero = golem.position + Vec2::new(side * 7.0 * TILE, -11.0);
            let (mut warned, mut hit) = (0, None);
            for frame in 0..240 {
                golem.act(hero, &level, DT);
                match &golem.boulder {
                    None => warned += 1,
                    Some(boulder) if boulder.rolling => {
                        let gap = boulder.position.y - SIZE.y / 2.0 - 2.0 * TILE;
                        assert!(gap.abs() < 0.1, "{gap}");
                    }
                    Some(_) => {}
                }
                if golem.contact(hero, Vec2::ZERO) == Some(Contact::Boulder) {
                    hit = Some(frame);
                    break;
                }
            }
            assert!(warned > 60, "{warned}");
            assert!(hit.is_some());
        }
    }

    /// Un heros qui court peut sauter par-dessus, sans avoir a viser juste.
    #[test]
    fn a_jump_clears_the_boulder() {
        let above = Vec2::Y * (HARM.y / 2.0 + crate::player::PLAYER_SIZE.y / 2.0);
        let rise = crate::player::JUMP_SPEED;
        // Le temps passe plus haut que la pierre, et celui qu'elle met a passer.
        let height = above.y + (SIZE.y - crate::player::PLAYER_SIZE.y) / 2.0;
        let air = 2.0 * (rise * rise - 2.0 * GRAVITY * height).sqrt() / GRAVITY;
        let pass = (HARM.x + crate::player::PLAYER_SIZE.x) / 165.0;
        assert!(air > 2.0 * pass, "{air} {pass}");
    }

    /// Contre une brique, elle se brise et la designe ; la lave l'avale.
    #[test]
    fn walls_and_lava_stop_it() {
        let wall = IVec2::new(24, 2);
        for (more, broken) in [
            (vec![(wall, 'B')], vec![wall]),
            (
                vec![(IVec2::new(25, 1), 'L'), (IVec2::new(24, 1), 'L')],
                vec![],
            ),
        ] {
            let (level, mut golem) = scene(&more);
            let hero = golem.position - 9.0 * TILE * Vec2::X;
            let mut thrown = false;
            for _ in 0..240 {
                golem.act(hero, &level, DT);
                thrown |= golem.boulder.is_some();
                if thrown && golem.boulder.is_none() {
                    break;
                }
            }
            assert!(thrown && golem.boulder.is_none());
            assert_eq!(golem.crash, broken);
        }
    }

    /// Deux sauts sur la tete ; entre les deux, il est sonne, puis plus vif.
    #[test]
    fn it_takes_two_stomps() {
        let (level, mut golem) = scene(&[]);
        let above = golem.position + Vec2::Y * 36.0;
        let falling = -200.0 * Vec2::Y;
        assert_eq!(golem.contact(above, falling), Some(Contact::Stomp));
        assert!(!golem.take_stomp(above));
        assert_eq!(golem.contact(golem.position, Vec2::ZERO), None);
        let far = golem.position + 20.0 * TILE * Vec2::Y;
        (0..60).for_each(|_| golem.act(far, &level, DT));
        assert_eq!(
            golem.contact(golem.position, Vec2::ZERO),
            Some(Contact::Body)
        );
        assert!(golem.take_stomp(above));
    }
}
