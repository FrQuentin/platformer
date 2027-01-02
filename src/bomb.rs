//! Les bombes du blaireau artificier. Il en lance une vers le heros, qui peut la
//! ramasser avec la touche de l'attaque vers le bas, comme une carapace (voir
//! shell.rs), et la lui renvoyer : elle saute alors sur le premier ennemi
//! touche. Le blaireau est dans enemy.rs. Leurs images : generate_bomber.py.

use bevy::prelude::*;

use crate::{
    access::{Notice, What, is_calm},
    art::{Art, Retouch},
    bits::cloud,
    camera::{SHAKE_TIME, Shake},
    enemy::Enemy,
    game::Game,
    hazard::Trap,
    level::{BOTTOM, Level, LevelEntity},
    pan::Heard,
    physics::{GRAVITY, MAX_FALL, TILE, move_and_collide, overlaps},
    player::Player,
    power::Prey,
    scorch::{Burn, scorch},
    smash::Knocked,
    sound::Sfx,
    tnt::{burst, flash},
};

/// Le symbole du blaireau en memoire. Dans les fichiers, '¢' (voir note.rs).
pub const BOMBER: char = '\u{13}';

pub const SIZE: Vec2 = Vec2::splat(24.0);
const IMAGE: Vec2 = Vec2::splat(36.0);
/// La boule est sous le milieu de son image, a cause de la meche.
const SHIFT: f32 = 4.0;
/// Les images de bomb.png : la meche brule, puis les memes en rouge.
pub const SPARKS: usize = 4;

/// Du lancer a l'explosion. Rouge, elle va sauter.
const FUSE: f32 = 2.8;
const RED: f32 = 0.9;
/// Ramassee, il lui reste au moins ce temps : assez pour viser.
const SPARE: f32 = 1.6;
/// L'explosion blesse pendant ce temps, si le heros est a cette distance.
const BLAST: f32 = 0.15;
const REACH: f32 = 56.0;
/// Les ennemis que touche ce carre.
const CATCH: Vec2 = Vec2::splat(3.4 * TILE);
const FLASH: Vec2 = Vec2::splat(124.0);
/// On ne l'entend et on ne la sent que de moins loin que ca.
const EARSHOT: f32 = 20.0 * TILE;

/// L'elan du blaireau, puis celui du heros, et le temps de retomber.
const LOB: f32 = 430.0;
const FASTEST_LOB: f32 = 330.0;
const THROW: f32 = 360.0;
const AIR: f32 = 2.0 * THROW / GRAVITY;
/// Il vise tout seul le blaireau d'en face, jusqu'a cette distance.
const AIM: f32 = 11.0 * TILE;
const SPEEDS: (f32, f32) = (220.0, 520.0);
/// Son petit rebond, puis ce qu'elle perd en roulant, par seconde.
const HOP: f32 = 150.0;
const SOFT: f32 = 0.35;
const DRAG: f32 = 300.0;
const RETURNED_DRAG: f32 = 120.0;

/// Une piece par ennemi, trois fois.
const REWARD: u32 = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hands {
    /// Le blaireau vient de la lancer.
    Loose,
    /// Dans les pattes du heros.
    Held,
    /// Il l'a renvoyee : elle ne lui fait plus rien.
    Returned,
}

#[derive(Clone)]
pub struct Bomb {
    pub position: Vec2,
    velocity: Vec2,
    age: f32,
    hands: Hands,
    landed: bool,
    /// Depuis quand elle explose.
    blast: Option<f32>,
    /// L'explosion n'a pas encore ete annoncee.
    fresh: bool,
}

impl Bomb {
    /// Le blaireau vise le heros, a `gap` d'ici.
    pub fn lobbed(position: Vec2, gap: f32) -> Self {
        let speed = gap / (2.0 * LOB / GRAVITY);
        Self {
            position,
            velocity: Vec2::new(speed.clamp(-FASTEST_LOB, FASTEST_LOB), LOB),
            age: 0.0,
            hands: Hands::Loose,
            landed: false,
            blast: None,
            fresh: false,
        }
    }

    /// Un pas de temps, comme pour les ennemis : le solveur a les memes. Faux
    /// quand il n'en reste rien.
    pub fn act(&mut self, level: &Level, dt: f32) -> bool {
        if let Some(age) = &mut self.blast {
            *age += dt;
            return *age < BLAST;
        }
        self.age += dt;
        if self.age >= FUSE {
            self.explode();
            return true;
        }
        if self.hands == Hands::Held {
            return true; // elle suit le heros
        }
        self.velocity.y = (self.velocity.y - GRAVITY * dt).max(-MAX_FALL);
        let speed = self.velocity.x;
        let hits = move_and_collide(&mut self.position, &mut self.velocity, SIZE, level, dt);
        if hits.wall {
            self.velocity.x = -0.4 * speed;
        }
        if hits.ground {
            if !self.landed {
                self.landed = true;
                self.velocity.y = HOP;
                if self.hands == Hands::Loose {
                    self.velocity.x *= SOFT; // elle reste pres du heros
                }
            }
            let drag = if self.hands == Hands::Returned {
                RETURNED_DRAG
            } else {
                DRAG
            };
            let slower = (self.velocity.x.abs() - drag * dt).max(0.0);
            self.velocity.x = slower * self.velocity.x.signum();
        }
        let place = self.position;
        let melts = level.hazards.iter().any(|hazard| {
            hazard.trap == Trap::Lava && overlaps(place, SIZE, hazard.home, Vec2::splat(TILE))
        });
        !(place.y < BOTTOM || melts || level.swims(place))
    }

    fn explode(&mut self) {
        if self.blast.is_none() {
            (self.blast, self.fresh) = (Some(0.0), true);
        }
    }

    pub fn is_lit(&self) -> bool {
        self.blast.is_none()
    }

    pub fn is_held(&self) -> bool {
        self.is_lit() && self.hands == Hands::Held
    }

    /// Le heros peut-il la ramasser ?
    pub fn is_free(&self) -> bool {
        self.is_lit() && self.hands == Hands::Loose
    }

    pub fn pick_up(&mut self) {
        self.hands = Hands::Held;
        self.velocity = Vec2::ZERO;
        self.age = self.age.min(FUSE - SPARE);
    }

    /// Elle tombe de ses pattes.
    pub fn slip(&mut self) {
        self.hands = Hands::Loose;
    }

    /// Il la lance de ce cote : -1 a gauche, 1 a droite. `target` : le blaireau.
    pub fn throw(&mut self, side: f32, target: Vec2) {
        let gap = (target.x - self.position.x) * side;
        let speed = if (0.0..AIM).contains(&gap) {
            (gap / AIR).clamp(SPEEDS.0, SPEEDS.1)
        } else {
            0.6 * SPEEDS.1
        };
        self.velocity = Vec2::new(side * speed, THROW);
        (self.hands, self.landed) = (Hands::Returned, false);
    }

    /// Son explosion touche-t-elle le heros ? Pas celle qu'il a renvoyee.
    pub fn hurts(&self, hero: Vec2) -> bool {
        let blows = self.blast.is_some() && self.hands != Hands::Returned;
        blows && hero.distance(self.position) < REACH
    }

    /// L'image a montrer.
    fn image(&self) -> usize {
        let spark = (self.age * 12.0) as usize % SPARKS;
        let left = FUSE - self.age;
        let red = left < RED && (is_calm() || ((left * 10.0) as usize).is_multiple_of(2));
        spark + if red { SPARKS } else { 0 }
    }
}

/// Une bombe vient de sauter.
#[derive(Message)]
pub struct Boom {
    place: Vec2,
    owner: Entity,
    /// Le heros l'a eue en main.
    returned: bool,
}

/// Juste apres les mouvements des ennemis.
pub fn hit_with_bombs(mut enemies: Query<(Entity, &mut Enemy)>, mut booms: MessageWriter<Boom>) {
    let bodies: Vec<_> = enemies
        .iter()
        .filter(|(_, enemy)| !enemy.is_untouchable())
        .map(|(_, enemy)| (enemy.position, enemy.size()))
        .collect();
    for (owner, mut enemy) in &mut enemies {
        let Some(bomb) = &enemy.bomb else {
            continue;
        };
        let place = bomb.position;
        let touches = bomb.hands == Hands::Returned
            && bodies
                .iter()
                .any(|&(center, size)| overlaps(place, SIZE, center, size));
        if !touches && !bomb.fresh {
            continue;
        }
        let Some(bomb) = &mut enemy.bomb else {
            continue;
        };
        if touches {
            bomb.explode();
        }
        if std::mem::take(&mut bomb.fresh) {
            booms.write(Boom {
                place,
                owner,
                returned: bomb.hands != Hands::Loose,
            });
        }
    }
}

/// Une bombe renvoyee casse aussi les briques et allume la TNT. Les autres
/// n'abiment pas le niveau, et epargnent celui qui les lance.
#[allow(clippy::too_many_arguments)]
pub fn blow_bombs(
    mut commands: Commands,
    art: Res<Art>,
    mut booms: MessageReader<Boom>,
    mut prey: Prey,
    mut game: ResMut<Game>,
    hero: Single<&Transform, With<Player>>,
    mut shake: ResMut<Shake>,
    mut sfx: MessageWriter<Heard>,
    mut knocked: MessageWriter<Knocked>,
    mut notices: MessageWriter<Notice>,
) {
    for boom in booms.read() {
        let place = boom.place;
        flash(&mut commands, &art, place, FLASH);
        scorch(&mut commands, place, Burn::Bomb);
        if hero.translation.truncate().distance(place) < EARSHOT {
            sfx.write(Heard(Sfx::Tnt, place));
            notices.write(Notice::at(What::Explosion, place));
            shake.0 = shake.0.max(SHAKE_TIME);
        }
        let spared = (!boom.returned).then_some(boom.owner);
        let hits = prey.strike_but(&[(place, CATCH)], false, spared);
        if !boom.returned {
            continue;
        }
        let cell = (place / TILE).floor().as_ivec2();
        burst(&mut commands, &art, &mut prey, &mut knocked, cell);
        if !hits.is_empty() {
            let coins = REWARD * hits.len() as u32;
            game.add_bonus(coins);
            prey.show_gain(place, coins);
        }
    }
}

/// L'image de la bombe de ce blaireau.
#[derive(Component)]
pub struct BombSprite(Entity);

/// Quand le heros a bouge, et la bombe avec lui.
pub fn show_bombs(
    mut commands: Commands,
    art: Res<Art>,
    enemies: Query<(Entity, &Enemy)>,
    mut sprites: Query<(Entity, &BombSprite, &mut Transform, &mut Sprite), Without<Enemy>>,
) {
    let look = |bomb: &Bomb| {
        let depth = if bomb.is_held() { 3.4 } else { 2.2 };
        (bomb.position + Vec2::Y * SHIFT).extend(depth)
    };
    for (entity, owner, mut transform, mut sprite) in &mut sprites {
        let bomb = enemies.get(owner.0).ok();
        let bomb = bomb.and_then(|(_, enemy)| enemy.bomb.as_ref());
        if let Some(bomb) = bomb.filter(|bomb| bomb.is_lit()) {
            transform.translation = look(bomb);
            sprite.show(bomb.image());
            continue;
        }
        commands.entity(entity).despawn();
        if bomb.is_none() {
            // Sa meche s'eteint : plus de blaireau, ou un plongeon.
            cloud(
                &mut commands,
                transform.translation.truncate(),
                Color::WHITE,
            );
        }
    }
    for (entity, enemy) in &enemies {
        let Some(bomb) = enemy.bomb.as_ref().filter(|bomb| bomb.is_lit()) else {
            continue;
        };
        if sprites.iter().all(|(_, owner, ..)| owner.0 != entity) {
            commands.spawn((
                LevelEntity,
                BombSprite(entity),
                Sprite {
                    custom_size: Some(IMAGE),
                    ..art.bomb.sprite(bomb.image())
                },
                Transform::from_translation(look(bomb)),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        enemy::Contact,
        level::LevelFile,
        player::{JUMP_SPEED, PLAYER_SIZE},
    };

    const DT: f32 = 1.0 / 60.0;

    /// Un sol de 60 cases, et le blaireau colonne 30.
    fn scene(more: &[(IVec2, char)]) -> (Level, Enemy) {
        let mut file = LevelFile::blank("Essai".into());
        file.paint(IVec2::new(30, 2), BOMBER).unwrap();
        for &(cell, symbol) in more {
            file.paint(cell, symbol).unwrap();
        }
        let level = Level::new(&file);
        let badger = level.enemies[0].clone();
        (level, badger)
    }

    fn feet(x: f32) -> Vec2 {
        Vec2::new(x, 2.0 * TILE + PLAYER_SIZE.y / 2.0)
    }

    /// Jusqu'a sa premiere bombe. Donne le temps qu'il a mis.
    fn wait(level: &Level, badger: &mut Enemy, hero: Vec2) -> usize {
        let frames = (0..300).take_while(|_| {
            badger.act(hero, level, DT);
            badger.bomb.is_none()
        });
        frames.count()
    }

    /// Elle tombe pres du heros, lui laisse le temps de fuir, puis le blesse.
    #[test]
    fn it_lands_near_the_hero_then_blows() {
        for side in [-1.0, 1.0] {
            let (level, mut badger) = scene(&[]);
            let hero = feet(badger.position.x + side * 5.0 * TILE);
            assert!(wait(&level, &mut badger, hero) > 30, "il previent");
            let mut quiet = 0;
            while badger.contact(hero, Vec2::ZERO) != Some(Contact::Blast) {
                quiet += 1;
                assert!(quiet < 300, "elle ne l'a jamais touche");
                badger.act(hero, &level, DT);
            }
            assert!(quiet as f32 * DT > 2.5, "{quiet}");
        }
    }

    /// Ramassee puis relancee, elle retombe sur lui, de pres comme de loin.
    #[test]
    fn a_returned_bomb_reaches_its_owner() {
        for tiles in [2.0, 4.0, 7.0] {
            for side in [-1.0, 1.0] {
                let (level, mut badger) = scene(&[]);
                let hero = feet(badger.position.x + side * tiles * TILE);
                wait(&level, &mut badger, hero);
                let target = badger.position;
                let bomb = badger.bomb.as_mut().unwrap();
                bomb.pick_up();
                bomb.position = hero - Vec2::X * side * 20.0;
                bomb.throw(-side, target);
                let hit = (0..150).any(|_| {
                    badger.act(hero, &level, DT);
                    let bomb = badger.bomb.as_ref();
                    bomb.is_some_and(|bomb| {
                        bomb.is_lit()
                            && overlaps(bomb.position, SIZE, badger.position, badger.size())
                    })
                });
                assert!(hit, "{tiles} cases, cote {side}");
            }
        }
    }

    /// Gardee trop longtemps, elle saute dans ses pattes ; renvoyee, elle ne lui
    /// fait rien.
    #[test]
    fn only_a_held_bomb_hurts_its_thief() {
        let (level, _) = scene(&[]);
        let hero = feet(10.0 * TILE);
        for returned in [false, true] {
            let mut bomb = Bomb::lobbed(hero, 0.0);
            bomb.age = FUSE - 0.1;
            bomb.pick_up();
            if returned {
                bomb.throw(1.0, hero);
                bomb.explode();
            }
            let mut frames = 0;
            while bomb.is_lit() {
                frames += 1;
                assert!(bomb.act(&level, DT));
            }
            assert!(returned || frames as f32 * DT > SPARE - 0.05);
            assert_eq!(bomb.hurts(bomb.position), !returned);
        }
    }

    /// Il a le temps de s'eloigner d'un saut.
    #[test]
    fn it_can_be_avoided() {
        let air = 2.0 * JUMP_SPEED / GRAVITY;
        assert!(FUSE - 2.0 * LOB / GRAVITY > air);
    }

    /// Un premier saut lui fait perdre son chapeau.
    #[test]
    fn it_takes_two_stomps() {
        let (_, mut badger) = scene(&[]);
        let above = badger.position + Vec2::Y * 34.0;
        assert_eq!(
            badger.contact(above, -200.0 * Vec2::Y),
            Some(Contact::Stomp)
        );
        assert!(!badger.take_stomp(above) && badger.take_stomp(above));
    }

    #[test]
    fn water_puts_it_out() {
        let (level, _) = scene(&[]);
        let mut bomb = Bomb::lobbed(Vec2::new(5.0 * TILE, BOTTOM - 80.0), 0.0);
        assert!((0..60).any(|_| !bomb.act(&level, DT)));
        assert!(bomb.is_lit(), "elle s'eteint sans sauter");
    }
}
