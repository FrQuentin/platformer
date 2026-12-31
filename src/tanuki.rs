//! Le tanuki, la monture. Il sort d'un oeuf ; on lui saute sur le dos. Il plane
//! en gonflant son ventre (voir `advance`, player.rs) et ecrase les herissons.
//! Il prend les coups a la place du heros, puis s'enfuit : on a quelques
//! secondes pour le rattraper.
//!
//! Le heros garde son corps contre les murs et les plafonds : tous les niveaux
//! restent faisables avec lui, et sans lui. Seule leur image change.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    access::blink,
    achievements::Feat,
    art::Art,
    game::{Game, Status},
    gamepad::Pad,
    hero::{self, Acting},
    level::{BOTTOM, Level, LevelEntity},
    note::Dip,
    particles::puff,
    physics::{GRAVITY, MAX_FALL, TILE, Velocity, is_stuck, move_and_collide, overlaps, step},
    player::{PLAYER_SIZE, Player},
    settings::{GameKey, Settings},
    sound::Sfx,
    times::LevelTime,
    wolf,
};

/// Une image de tanuki.png, affichee deux fois plus grande.
pub const SIZE: UVec2 = UVec2::new(48, 46);
/// Le bas de ses pattes, en pixels sous le haut de l'image.
const FLOOR: f32 = 33.0;
/// La premiere image de chaque animation (voir generate_tanuki.py).
pub mod image {
    pub const WALK: usize = 0; // 6 images
    pub const REST: usize = 6; // 4 images
    pub const RISE: usize = 10;
    pub const FALL: usize = 11;
    pub const PUFF: usize = 12; // il gonfle, puis 2 images
    pub const FLEE: usize = 15; // 4 images
    pub const EGG: usize = 19; // 4 images
    pub const CLIMB: usize = 23; // 4 images
    pub const HOLD: usize = 27; // 4 images
    pub const COUNT: usize = 31;
}

/// Ses pelages, une ligne chacun : brun, roux, neige, or, nuit, cerisier.
pub const COATS: usize = 6;

/// Son pelage depend de la colonne de son oeuf, dont les taches l'annoncent :
/// il garde le meme apres une vie perdue, et change d'une case a l'autre.
fn coat(place: Vec2) -> usize {
    let column = (place.x / TILE).floor() as i32;
    (column + column.div_euclid(7) + 3).rem_euclid(COATS as i32) as usize
}

/// La premiere image de l'oeuf pose ici.
pub fn egg(place: Vec2) -> usize {
    coat(place) * image::COUNT + image::EGG
}

/// La hauteur de son dos, ou est assis le heros.
const SEAT: f32 = 28.0;
/// De combien son image est devant le heros ; plus loin sous le loup, qui
/// cacherait sa tete.
const AHEAD: f32 = 12.0;
const WOLF_AHEAD: f32 = 20.0;
/// Du milieu de son image a son museau.
const NOSE: f32 = 36.0;

fn ahead(wolf: bool) -> f32 {
    if wolf { WOLF_AHEAD } else { AHEAD }
}

/// Du heros sur son dos au bout de son museau.
pub fn reach(wolf: bool) -> f32 {
    ahead(wolf) + NOSE
}
/// Sa hauteur, sans le heros.
const TALL: f32 = 42.0;
/// Le corps que touchent les ennemis et les bonus, quand on le monte.
pub const BODY: Vec2 = Vec2::new(32.0, 56.0);

/// Sur une corde ou une plante, il la serre sous le heros. Ou elle passe dans
/// son image, le haut de sa tete, ses mains et ses pieds, en pixels (voir
/// generate_tanuki.py).
const ROPE: f32 = 33.5;
const CROWN: f32 = 4.0;
const HANDS: f32 = 24.0;
const SOLES: f32 = 41.0;
/// Du heros au haut de sa tete ; le loup est plus grand.
const UNDER: f32 = 10.0;
const WOLF_UNDER: f32 = 18.0;

/// Du heros au haut de sa tete : il remonte derriere lui quand il ne reste plus
/// assez de corde pour ses mains, ou de plante pour ses pieds : le sol est dessous.
fn under(wolf: bool, plant: bool, rope_left: f32) -> f32 {
    let last = if plant { SOLES } else { HANDS };
    let far = if wolf { WOLF_UNDER } else { UNDER };
    far.min(rope_left - 2.0 * (last - CROWN))
}

/// Un peu moins vite que le heros.
const FLEE_SPEED: f32 = 185.0;
/// Le temps pour le rattraper ; il clignote a la fin.
const FLEE_TIME: f32 = 6.0;
const BLINK: f32 = 2.0;
/// On ne remonte pas dessus tout de suite.
const GRACE: f32 = 0.45;
/// Plus loin que ca en une image, c'est un portail ou une porte.
const CUT: f32 = 2.0 * TILE;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mood {
    /// Il attend qu'on lui saute sur le dos.
    Waits,
    Carries,
    /// Effraye, depuis ce temps.
    Flees(f32),
}

#[derive(Component)]
pub struct Tanuki {
    mood: Mood,
    coat: usize,
    /// Le milieu d'un corps de la taille du renard.
    position: Vec2,
    velocity: Vec2,
    left: bool,
    grounded: bool,
    /// La plateforme qui le porte.
    riding: Option<usize>,
    /// Temps avant de pouvoir le monter.
    grace: f32,
    /// Depuis combien de temps il gonfle son ventre.
    puffed: f32,
    /// De combien son image glisse encore vers sa vraie place.
    slide: Vec2,
    played: f32,
}

impl Tanuki {
    fn new(position: Vec2) -> Self {
        Self {
            mood: Mood::Waits,
            coat: coat(position),
            position,
            velocity: Vec2::new(0.0, 260.0),
            left: false,
            grounded: false,
            riding: None,
            grace: 0.0,
            puffed: 0.0,
            slide: Vec2::ZERO,
            played: 0.0,
        }
    }

    pub fn is_ridden(&self) -> bool {
        self.mood == Mood::Carries
    }

    /// Peut-il le monter ? Il faut lui retomber dessus, ou juste le toucher
    /// quand il s'enfuit.
    fn accepts(&self, hero: Vec2, velocity: Vec2) -> bool {
        let touches = overlaps(hero, PLAYER_SIZE, self.position, Vec2::new(40.0, 32.0));
        let lands = velocity.y < 0.0 && hero.y > self.position.y + 6.0;
        let ready = match self.mood {
            Mood::Waits => lands,
            Mood::Carries => false,
            Mood::Flees(_) => true,
        };
        self.grace <= 0.0 && touches && ready
    }

    /// Le heros n'est plus sur son dos.
    fn let_down(&mut self, place: Vec2, left: bool) {
        self.mood = Mood::Waits;
        (self.position, self.velocity) = (place, Vec2::ZERO);
        (self.left, self.riding, self.grounded) = (left, None, false);
        (self.grace, self.puffed, self.slide) = (GRACE, 0.0, Vec2::ZERO);
    }

    /// Il a pris un coup : il part en courant.
    pub fn scare(&mut self, place: Vec2, left: bool) {
        self.let_down(place, left);
        self.mood = Mood::Flees(0.0);
        self.velocity.y = 330.0;
    }

    /// Tout seul : il attend, ou il court. Faux s'il n'est plus la.
    fn wander(&mut self, level: &Level, time: f32, dt: f32) -> bool {
        self.grace -= dt;
        self.velocity.x = 0.0;
        if let Mood::Flees(age) = &mut self.mood {
            *age += dt;
            if *age > FLEE_TIME {
                return false;
            }
            let side = if self.left { -1.0 } else { 1.0 };
            // Il ne saute pas dans les trous.
            let ahead = self.position + Vec2::new(side * 14.0, -PLAYER_SIZE.y / 2.0 - 6.0);
            let floor = [0.0, 0.5, 1.0].map(|down| ahead - Vec2::Y * down * TILE);
            if self.grounded && !floor.iter().any(|&point| level.is_ground(point)) {
                self.left = !self.left;
            } else {
                self.velocity.x = side * FLEE_SPEED;
            }
        }
        if let Some(index) = self.riding {
            self.position += level.platform_shift(&level.touched, index, time, dt);
        }
        let water = level.swims(self.position);
        let (gravity, max_fall) = if water {
            (300.0, 60.0)
        } else {
            (GRAVITY * level.gravity, MAX_FALL)
        };
        self.velocity.y = (self.velocity.y - gravity * dt).max(-max_fall);
        let falling = self.velocity.y <= 0.0;
        let feet = self.position.y - PLAYER_SIZE.y / 2.0;
        let hits = move_and_collide(
            &mut self.position,
            &mut self.velocity,
            PLAYER_SIZE,
            level,
            dt,
        );
        if hits.wall {
            self.left = !self.left;
        }
        self.riding = level
            .platforms
            .iter()
            .enumerate()
            .find_map(|(i, platform)| {
                let top = level.platform_top(&level.touched, i, time);
                let over = (self.position.x - top.x).abs() < (platform.width + PLAYER_SIZE.x) / 2.0;
                let lands = feet >= top.y - 2.0 && self.position.y - PLAYER_SIZE.y / 2.0 <= top.y;
                let there = level.platform_present(&level.touched, i, time);
                (falling && over && lands && there).then_some(i)
            });
        if let Some(index) = self.riding {
            self.position.y =
                level.platform_top(&level.touched, index, time).y + PLAYER_SIZE.y / 2.0;
            self.velocity.y = 0.0;
        }
        self.grounded = hits.ground || self.riding.is_some();
        self.position.y > BOTTOM
    }
}

/// Il sort de son oeuf, d'un petit bond.
/// Ses pattes sont a sa place.
pub fn anchor() -> Anchor {
    Anchor(Vec2::new(0.0, 0.5 - FLOOR / SIZE.y as f32))
}

pub fn hatch(commands: &mut Commands, art: &Art, place: Vec2) {
    let tanuki = Tanuki::new(place);
    let picture = tanuki.coat * image::COUNT + image::RISE;
    commands.spawn((
        LevelEntity,
        tanuki,
        Sprite {
            custom_size: Some(SIZE.as_vec2() * 2.0),
            ..art.tanuki.sprite(picture)
        },
        anchor(),
        Transform::from_translation(place.extend(DEPTH)),
    ));
}

/// Juste derriere le heros, et devant les ennemis.
const DEPTH: f32 = 2.95;

/// Avant les mouvements du heros : il monte, ou il descend.
#[allow(clippy::too_many_arguments)]
pub fn mount(
    game: Res<Game>,
    keys: Res<ButtonInput<KeyCode>>,
    pad: Res<Pad>,
    settings: Res<Settings>,
    level: Res<Level>,
    hero: Single<(&mut Transform, &mut Velocity, &mut Player)>,
    mut tanukis: Query<&mut Tanuki>,
    mut sfx: MessageWriter<Sfx>,
    mut feats: MessageWriter<Feat>,
) {
    let (mut transform, mut velocity, mut player) = hero.into_inner();
    let away = player.death.is_some() || player.trip.is_some() || player.is_hanging();
    if game.status != Status::Playing || away {
        return;
    }
    let position = transform.translation.truncate();
    if player.mount {
        let pressed = keys.any_just_pressed(settings.keys(GameKey::Enter)) || pad.enter_pressed;
        // Devant une porte, la touche l'ouvre.
        if pressed && level.door_at(position).is_none() {
            player.mount = false;
            velocity.0.y = player.hop_off();
            for mut tanuki in tanukis.iter_mut().filter(|tanuki| tanuki.is_ridden()) {
                tanuki.let_down(position, player.facing_left);
                tanuki.grace /= level.gravity;
            }
            sfx.write(Sfx::Jump);
        }
        return;
    }
    let fights = level.boss.as_ref().is_some_and(|boss| boss.is_fighting());
    if player.carries || player.lifts.is_some() || fights {
        return;
    }
    let mut free = tanukis.iter_mut();
    let Some(mut tanuki) = free.find(|tanuki| tanuki.accepts(position, velocity.0)) else {
        return;
    };
    // Le heros prend sa place au sol, mais leurs images n'y sautent pas.
    let mut place = Vec2::new(position.x, tanuki.position.y);
    if is_stuck(place, PLAYER_SIZE, &level) {
        place = tanuki.position;
    }
    tanuki.slide = tanuki.position - place;
    tanuki.mood = Mood::Carries;
    tanuki.puffed = 0.0;
    transform.translation.x = place.x;
    transform.translation.y = place.y;
    velocity.0.y = 0.0;
    player.climb_on();
    sfx.write(Sfx::Tanuki);
    feats.write(Feat::Ride(tanuki.coat));
}

/// Apres les mouvements du heros. Il attend dehors quand le heros prend un
/// tuyau, une porte ou un portail, affronte un boss ou touche le drapeau.
#[allow(clippy::too_many_arguments)]
pub fn tanuki_movement(
    mut commands: Commands,
    time: Res<Time>,
    level_time: Res<LevelTime>,
    level: Res<Level>,
    hero: Single<(&Transform, &mut Player), Without<Tanuki>>,
    mut tanukis: Query<(Entity, &mut Tanuki)>,
    mut before: Local<Vec2>,
    mut sfx: MessageWriter<Sfx>,
) {
    let (transform, mut player) = hero.into_inner();
    let place = transform.translation.truncate();
    let last = std::mem::replace(&mut *before, place);
    let dt = step(&time);
    let boss = level.boss.as_ref().filter(|boss| boss.is_fighting());
    for (entity, mut tanuki) in &mut tanukis {
        if !tanuki.is_ridden() {
            if !tanuki.wander(&level, level_time.seconds(), dt) {
                let feet = tanuki.position - Vec2::Y * PLAYER_SIZE.y / 2.0;
                puff(&mut commands, feet, level.theme, true);
                commands.entity(entity).despawn();
            }
            continue;
        }
        let stays = if let Some(boss) = boss {
            Some(boss.doorstep())
        } else if place.distance(last) > CUT {
            Some(last)
        } else {
            let leaves = player.trip.is_some() || player.death.is_some() || player.finale.is_some();
            leaves.then_some(place)
        };
        if let Some(stays) = stays {
            tanuki.let_down(stays, player.facing_left);
            player.mount = false;
            puff(&mut commands, stays, level.theme, false);
            continue;
        }
        tanuki.position = place;
        tanuki.left = player.facing_left;
        tanuki.grounded = player.grounded;
        if !player.floating {
            tanuki.puffed = 0.0;
        } else {
            if tanuki.puffed == 0.0 {
                sfx.write(Sfx::Inflate);
            }
            tanuki.puffed += dt;
        }
    }
}

/// La hauteur ou est assis le heros : moins sous un plafond bas.
fn seat(level: &Level, player: &Player, position: Vec2) -> f32 {
    if !player.mount || player.is_hanging() {
        return 0.0;
    }
    let (sides, tall) = if player.looks_wolf() {
        (wolf::SIDES, wolf::TALL)
    } else {
        (PLAYER_SIZE.x / 2.0 - 1.0, hero::TALL)
    };
    (wolf::headroom(level, position, sides) - tall).clamp(0.0, SEAT)
}

/// Apres l'image du heros : la sienne, sous lui.
pub fn tanuki_look(
    time: Res<Time>,
    level: Res<Level>,
    hero: Single<(&Player, &Velocity, &Transform, &Sprite, &Acting), Without<Tanuki>>,
    mut dip: ResMut<Dip>,
    mut tanukis: Query<(&mut Tanuki, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let (player, velocity, place, hero_sprite, acting) = hero.into_inner();
    let position = place.translation.truncate();
    let dt = step(&time);
    // Il s'abaisse d'un coup sous un plafond, et se redresse en douceur.
    let goal = seat(&level, player, position);
    dip.seat = if player.mount && goal > dip.seat {
        dip.seat + (goal - dip.seat) * (1.0 - (-22.0 * dt).exp())
    } else {
        goal
    };
    for (mut tanuki, mut transform, mut sprite, mut visibility) in &mut tanukis {
        let ridden = tanuki.is_ridden();
        let speed = if ridden { velocity.0 } else { tanuki.velocity };
        tanuki.played += dt * (6.0 + speed.x.abs() / 16.0);
        let step = |count: usize| tanuki.played as usize % count;
        let picture = match tanuki.mood {
            Mood::Flees(_) => image::FLEE + step(4),
            // Une patte apres l'autre, a l'oppose de celles du heros.
            _ if ridden && player.is_hanging() => match acting.hauls {
                Some(step) => image::CLIMB + (step + 2) % 4,
                None => image::HOLD + (time.elapsed_secs() * 2.5) as usize % 4,
            },
            _ if tanuki.puffed > 0.12 => image::PUFF + 1 + (tanuki.puffed * 5.0) as usize % 2,
            _ if tanuki.puffed > 0.0 => image::PUFF,
            _ if ridden && player.pound.is_some() => image::PUFF + 1,
            _ if !tanuki.grounded && speed.y > 0.0 => image::RISE,
            _ if !tanuki.grounded => image::FALL,
            _ if speed.x.abs() > 10.0 => image::WALK + step(6),
            _ => image::REST + (tanuki.played * 0.5) as usize % 4,
        };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = tanuki.coat * image::COUNT + picture;
        }
        tanuki.slide *= (-14.0 * dt).exp();
        let mut at = tanuki.position + tanuki.slide;
        sprite.flip_x = tanuki.left;
        if ridden {
            sprite.flip_x = hero_sprite.flip_x;
            let side = if sprite.flip_x { -1.0 } else { 1.0 };
            // Devant un mur, il recule avec le heros (voir hero.rs).
            at.x += side * (ahead(player.looks_wolf()) - acting.back);
            at.y -= dip.depth();
        }
        let feet = at.y - PLAYER_SIZE.y / 2.0 + 1.0;
        transform.translation = Vec3::new(at.x, feet, DEPTH);
        transform.rotation = if ridden && !player.is_hanging() {
            place.rotation
        } else {
            Quat::IDENTITY
        };
        if let Some(swing) = player.swing.filter(|_| ridden && player.is_hanging()) {
            // Le milieu de sa case est sur ses pattes : on y va depuis la corde.
            let side = if sprite.flip_x { -1.0 } else { 1.0 };
            let far = under(
                player.looks_wolf(),
                swing.is_plant(&level),
                swing.left_below(&level),
            );
            let (down, angle) = swing.below(far);
            let turn = Quat::from_rotation_z(angle - 0.5 * swing.wiggle());
            let crown = Vec2::new(side * (ROPE - SIZE.x as f32 / 2.0), FLOOR - CROWN) * 2.0;
            let place = position + down - (turn * crown.extend(0.0)).truncate();
            transform.translation = place.extend(DEPTH);
            transform.rotation = turn;
        }
        // Il s'aplatit pour passer dans un petit tunnel.
        let sides = PLAYER_SIZE.x / 2.0 - 1.0;
        let free = wolf::headroom(&level, tanuki.position, sides);
        let flat = if tanuki.grounded {
            (free / TALL).clamp(0.7, 1.0)
        } else {
            1.0
        };
        transform.scale = Vec3::new(1.0, flat, 1.0);
        let blinks = matches!(tanuki.mood, Mood::Flees(age)
            if age > FLEE_TIME - BLINK && blink(age, 5.0));
        visibility.set_if_neq(if blinks {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// Celui qui attend tout pres : le rappel dit quoi faire (voir hud.rs).
pub fn waits_near(tanukis: &Query<&Tanuki>, hero: Vec2) -> bool {
    tanukis
        .iter()
        .any(|tanuki| !tanuki.is_ridden() && tanuki.position.distance(hero) < 3.5 * TILE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        enemy::{Enemy, Kind},
        item::Item,
        level::{LevelFile, Levels, center},
        player::{Input, RUN_SPEED, advance},
    };

    const DT: f32 = 1.0 / 60.0;

    fn meadow() -> Level {
        Level::new(Levels::load().get(1).unwrap())
    }

    /// Il tombe de haut en courant. Donne le temps mis, et s'il a plane.
    fn fall(mount: bool, held: bool) -> (usize, bool) {
        let level = meadow();
        let mut player = Player::default();
        player.mount = mount;
        let mut position = level.spawn + Vec2::Y * 6.0 * TILE;
        let (mut velocity, mut floated) = (Vec2::ZERO, false);
        for frame in 0..600 {
            let input = Input {
                jump_held: held,
                ..default()
            };
            let mut touched = level.touched.clone();
            advance(
                &mut player,
                &mut position,
                &mut velocity,
                input,
                &level,
                &mut touched,
                0.0,
                DT,
            );
            floated |= player.floating;
            if player.grounded {
                assert!(!player.floating);
                return (frame, floated);
            }
        }
        panic!("il ne se pose jamais");
    }

    /// Il est sous le heros ; au bout, il remonte derriere lui : ses mains
    /// tiennent toujours la corde, et ses pieds n'entrent pas dans le sol.
    #[test]
    fn it_never_climbs_below_the_rope() {
        for (wolf, plant) in [(false, false), (false, true), (true, false), (true, true)] {
            let far = if wolf { WOLF_UNDER } else { UNDER };
            assert_eq!(under(wolf, plant, 400.0), far);
            let last = 2.0 * (if plant { SOLES } else { HANDS } - CROWN);
            for left in [10.0, 50.0, 90.0, 130.0] {
                assert!(under(wolf, plant, left) + last <= left);
            }
        }
    }

    #[test]
    fn it_glides_only_when_ridden_and_asked() {
        let (alone, _) = fall(false, true);
        assert!(!fall(false, true).1 && !fall(true, false).1);
        let (slow, floated) = fall(true, true);
        assert!(floated && slow > 3 * alone, "{slow} contre {alone}");
    }

    #[test]
    fn it_is_mounted_from_above_or_caught_while_fleeing() {
        let mut tanuki = Tanuki::new(Vec2::new(100.0, 100.0));
        let (above, down) = (Vec2::new(104.0, 118.0), Vec2::new(0.0, -200.0));
        assert!(tanuki.accepts(above, down));
        assert!(!tanuki.accepts(above, -down));
        assert!(!tanuki.accepts(Vec2::new(110.0, 100.0), down));
        // Effraye, il suffit de le toucher, mais pas tout de suite.
        tanuki.scare(Vec2::new(100.0, 100.0), true);
        assert!(!tanuki.accepts(Vec2::new(110.0, 100.0), Vec2::ZERO));
        tanuki.grace = 0.0;
        assert!(tanuki.accepts(Vec2::new(110.0, 100.0), Vec2::ZERO));
    }

    #[test]
    fn it_flees_for_a_while_and_waits_forever() {
        let level = meadow();
        let mut tanuki = Tanuki::new(level.spawn);
        for frame in 0..3600 {
            assert!(tanuki.wander(&level, frame as f32 * DT, DT));
        }
        assert!(tanuki.grounded && (tanuki.position.x - level.spawn.x).abs() < 1.0);
        tanuki.scare(level.spawn, false);
        let mut frames = 0;
        while tanuki.wander(&level, frames as f32 * DT, DT) {
            frames += 1;
        }
        let far = (tanuki.position.x - level.spawn.x).abs();
        assert!((frames as f32 * DT - FLEE_TIME).abs() < 0.1, "{frames}");
        // Le heros le rattrape.
        assert!(far > 4.0 * TILE && FLEE_SPEED < 0.8 * RUN_SPEED, "{far}");
    }

    #[test]
    fn it_crushes_the_spiky_ones_only_from_above() {
        let spiky = Enemy::new(Kind::Spiky, Vec2::new(100.0, 100.0));
        let above = spiky.position + Vec2::Y * 20.0;
        assert!(spiky.crushed_by(above, Vec2::new(0.0, -100.0)));
        assert!(!spiky.crushed_by(spiky.position, Vec2::new(0.0, -100.0)));
        assert!(!spiky.crushed_by(above, Vec2::new(0.0, 100.0)));
    }

    /// Chaque oeuf est pose sur le sol, avec de la place pour monter dessus.
    #[test]
    fn eggs_are_easy_to_reach() {
        let levels = Levels::load();
        let mut found = Vec::new();
        for (number, _) in levels.names() {
            let level = Level::new(levels.get(number).unwrap());
            for (_, place) in level.items.iter().filter(|(item, _)| *item == Item::Egg) {
                let cell = (*place / TILE).floor().as_ivec2();
                assert!(level.is_solid(cell - IVec2::Y), "niveau {number}");
                for up in 1..=4 {
                    assert!(!level.is_solid(cell + IVec2::Y * up), "niveau {number}");
                }
                found.push(number);
            }
        }
        assert_eq!(found, [2, 3, 5, 12, 14]);
        // Et ceux des blocs surprise : la place de monter dessus aussi.
        let mut hidden = Vec::new();
        for (number, _) in levels.names() {
            let level = Level::new(levels.get(number).unwrap());
            for (cell, _) in level.gifts.iter().filter(|(_, item)| **item == Item::Egg) {
                for up in 1..=5 {
                    assert!(!level.is_solid(cell + IVec2::Y * up), "niveau {number}");
                }
                hidden.push(number);
            }
        }
        assert_eq!(hidden, [1, 4, 8, 13]);
    }

    /// Le brun d'abord, puis tous les autres quelque part.
    #[test]
    fn every_coat_is_in_the_game() {
        let levels = Levels::load();
        let mut coats = Vec::new();
        for (number, _) in levels.names() {
            let level = Level::new(levels.get(number).unwrap());
            let eggs = level.items.iter().filter(|(item, _)| *item == Item::Egg);
            coats.extend(eggs.map(|(_, place)| coat(*place)));
            let gifts = level.gifts.iter().filter(|(_, item)| **item == Item::Egg);
            coats.extend(gifts.map(|(cell, _)| coat(center(*cell))));
        }
        assert_eq!(coats, [0, 3, 1, 4, 5, 3, 3, 2, 5]);
    }

    /// D'un bloc mystere, il ne sort que s'il y a la place de monter dessus.
    #[test]
    fn mystery_blocks_hide_it_only_with_room() {
        let mut file = LevelFile::blank("Essai".into());
        let (open, low) = (IVec2::new(20, 5), IVec2::new(30, 5));
        for cell in [open, low] {
            file.paint(cell, '=').unwrap();
        }
        file.paint(low + IVec2::Y * 3, '#').unwrap();
        let mut found = [false; 2];
        for _ in 0..400 {
            let mut level = Level::new(&file);
            level.draw_mysteries();
            for (found, cell) in found.iter_mut().zip([open, low]) {
                *found |= level.gifts[&cell] == Item::Egg;
            }
        }
        assert_eq!(found, [true, false]);
    }
}
