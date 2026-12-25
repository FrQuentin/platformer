//! Les ennemis : apparition, comportements et disparition.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    achievements::Feat,
    art::{Animated, Art, foe, rover},
    game::{Game, Status},
    level::{Level, LevelEntity, Theme},
    physics::{GRAVITY, MAX_FALL, TILE, move_and_collide, overlaps, step},
    player::{PLAYER_SIZE, Player},
    smash::{Debris, Knocked},
    sound::Sfx,
};

/// Au-dela de cette distance du heros, ils attendent.
const SLEEP: f32 = 600.0;
const ENEMY_SIZE: Vec2 = Vec2::new(28.0, 24.0);

const WALK_SPEED: f32 = 70.0;
const SPIKY_SPEED: f32 = 45.0;

/// Un saut, et le repos au sol.
const HOP: Vec2 = Vec2::new(130.0, 430.0);
const HOP_REST: f32 = 0.9;

/// La plante crache toutes les `SPIT_EVERY` secondes si le heros est assez
/// pres ; elle ouvre la bouche un peu avant.
const SPIT_EVERY: f32 = 2.6;
const SPIT_WARNING: f32 = 0.6;
const SPIT_RANGE: f32 = 12.0 * TILE;
const SEED_SPEED: f32 = 170.0;
const SEED_LIFE: f32 = 2.4;
const SEED_SIZE: Vec2 = Vec2::splat(10.0);

/// Il marche, rougit en voyant le heros, fonce, puis souffle.
const PROWL_SPEED: f32 = 50.0;
const CHARGE_SIGHT: f32 = 7.0 * TILE;
const CHARGE_SPEED: f32 = 235.0;
const CHARGE_START: f32 = 0.55;
const CHARGE_END: f32 = 1.6;
const CHARGE_REST: f32 = 2.5;

/// Le rover patrouille, s'arrete en voyant le heros, vise, tire un laser et
/// repart. Un premier saut l'abime : il devient plus rapide.
const ROVER_SIZE: Vec2 = Vec2::new(40.0, 28.0);
/// Une case de rover.png, a l'ecran.
const ROVER_IMAGE: Vec2 = Vec2::new(56.0, 80.0);
const ROVER_SIGHT: Vec2 = Vec2::new(9.0 * TILE, 4.5 * TILE);
const LASER_SPEED: f32 = 240.0;
/// Le temps du recul, juste apres le tir.
const RECOIL: f32 = 0.2;
/// Sonne, il ne blesse pas. On peut lui resauter dessus apres `UNTOUCHED`.
const STUN: f32 = 0.8;
const UNTOUCHED: f32 = 0.2;

/// Sa vitesse, la duree de sa visee, et celle de toute son attaque.
struct Mood {
    speed: f32,
    aim: f32,
    end: f32,
}
const LOST: Mood = Mood {
    speed: 40.0,
    aim: 0.8,
    end: 2.5,
};
const ANGRY: Mood = Mood {
    speed: 75.0,
    aim: 0.55,
    end: 1.8,
};

/// Un comportement. L'animal, lui, depend du monde (voir generate_foes.py).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Marche tout droit : gelee, phoque, mouton...
    Walker,
    /// Ses piques interdisent de lui sauter dessus : herisson, oursin.
    Spiky,
    /// Grenouille, lievre, chat...
    Hopper,
    /// Une plante qui crache des graines.
    Spitter,
    /// Fonce sur le heros : scarabee, sanglier, pingouin.
    Charger,
    /// Vole en ondulant : abeille, chauve-souris, poisson...
    Flyer,
    /// Le rover de la lune, qui a perdu la Terre : il tire, et il faut lui
    /// sauter dessus deux fois. Il a ses propres images (rover.png).
    Rover,
}

impl Kind {
    pub fn from_symbol(symbol: char) -> Option<Self> {
        Some(match symbol {
            'E' => Self::Walker,
            'H' => Self::Spiky,
            'R' => Self::Hopper,
            'N' => Self::Spitter,
            'K' => Self::Charger,
            'V' => Self::Flyer,
            'j' => Self::Rover,
            _ => return None,
        })
    }

    /// La premiere de ses images (voir `foe`). Une ligne de
    /// foes.png par monde, et les comportements dans l'ordre de `Kind`.
    fn first_image(self, theme: Theme) -> usize {
        if self == Self::Rover {
            return 0;
        }
        theme as usize * foe::COLUMNS + self as usize * foe::FRAMES
    }

    /// L'image de sa charge, s'il en a une a lui.
    fn charge_image(self, theme: Theme) -> Option<usize> {
        // Le pingouin glisse sur le ventre.
        (self == Self::Charger && theme == Theme::Ice).then_some(foe::PENGUIN_SLIDE)
    }
}

#[derive(Clone, Copy)]
pub struct Seed {
    pub position: Vec2,
    direction: f32,
    age: f32,
}

#[derive(Component, Clone)]
pub struct Enemy {
    pub kind: Kind,
    home: Vec2,
    pub position: Vec2,
    velocity: Vec2,
    /// -1 = gauche, 1 = droite.
    direction: f32,
    grounded: bool,
    /// Avancement de son action en cours, en secondes.
    clock: f32,
    /// Une graine, ou un laser.
    pub seed: Option<Seed>,
    /// Rover : deja abime, et encore sonne pour ce temps.
    hurt: bool,
    stun: f32,
}

/// Comment le heros touche un ennemi.
#[derive(PartialEq, Debug)]
pub enum Contact {
    /// Il lui saute dessus.
    Stomp,
    Body,
    Seed,
}

impl Enemy {
    pub fn new(kind: Kind, home: Vec2) -> Self {
        Self {
            kind,
            home,
            position: home,
            velocity: Vec2::ZERO,
            direction: -1.0,
            grounded: false,
            clock: 0.0,
            seed: None,
            hurt: false,
            stun: 0.0,
        }
    }

    pub fn is_rover(&self) -> bool {
        self.kind == Kind::Rover
    }

    pub fn size(&self) -> Vec2 {
        if self.is_rover() {
            ROVER_SIZE
        } else {
            ENEMY_SIZE
        }
    }

    /// Le heros lui a saute dessus : est-il battu ?
    pub fn take_stomp(&mut self) -> bool {
        if self.kind != Kind::Rover || self.hurt {
            return true;
        }
        self.hurt = true;
        self.stun = STUN;
        self.clock = 0.0;
        false
    }

    /// Est-il pose sur cette case ?
    fn stands_on(&self, cell: IVec2) -> bool {
        let half = self.size() / 2.0;
        let center = (cell.as_vec2() + 0.5) * TILE;
        let height = self.position.y - half.y - (center.y + TILE / 2.0);
        self.kind != Kind::Flyer
            && height.abs() < 6.0
            && (self.position.x - center.x).abs() < half.x + TILE / 2.0
    }

    fn mood(&self) -> Mood {
        if self.hurt { ANGRY } else { LOST }
    }

    /// Un pas de temps. Ne depend que de ses arguments : le solveur
    /// (solver.rs) a donc exactement les memes ennemis que le jeu.
    pub fn act(&mut self, hero: Vec2, level: &Level, dt: f32) {
        let dt = dt * level.pace;
        let gap = hero - self.position;
        if gap.x.abs() > SLEEP {
            return;
        }
        match self.kind {
            Kind::Walker => self.walk(WALK_SPEED, level, dt),
            Kind::Spiky => self.walk(SPIKY_SPEED, level, dt),
            Kind::Hopper => self.hop(level, dt),
            Kind::Spitter => {
                self.direction = if gap.x < 0.0 { -1.0 } else { 1.0 };
                self.fall(level, dt);
                self.spit(gap, dt);
            }
            Kind::Charger => self.hunt(gap, level, dt),
            Kind::Rover => self.drive(gap, level, dt),
            Kind::Flyer => {
                self.clock += dt;
                self.position = self.flight(self.clock);
                self.direction = -(self.clock * 0.9).cos().signum();
            }
        }
        let speed = if self.kind == Kind::Rover {
            LASER_SPEED
        } else {
            SEED_SPEED
        };
        if let Some(seed) = &mut self.seed {
            seed.age += dt;
            seed.position.x += seed.direction * speed * dt;
            if seed.age > SEED_LIFE || level.is_ground(seed.position) {
                self.seed = None;
            }
        }
    }

    /// Sa place pendant le vol, a cet instant.
    fn flight(&self, clock: f32) -> Vec2 {
        let wave = Vec2::new(
            -3.0 * (clock * 0.9).sin(),
            0.6 * (clock * 2.7 + self.home.x).sin(),
        );
        self.home + wave * TILE
    }

    /// Avance, tombe, et repond vrai contre un mur.
    fn fall(&mut self, level: &Level, dt: f32) -> bool {
        self.velocity.y = (self.velocity.y - GRAVITY * dt).max(-MAX_FALL);
        let size = self.size();
        let hits = move_and_collide(&mut self.position, &mut self.velocity, size, level, dt);
        self.grounded = hits.ground;
        hits.wall
    }

    /// Y a-t-il du sol juste en dessous, `ahead` plus loin ?
    fn ground_at(&self, ahead: f32, level: &Level) -> bool {
        let point = self.position + Vec2::new(ahead, -TILE / 2.0);
        // Une pente qui descend compte aussi.
        let slope = level.slope(point);
        level.is_ground(point) || slope.is_some_and(|slope| point.y - slope.top < 0.75 * TILE)
    }

    /// Marche, et fait demi-tour contre un mur ou au bord d'un trou.
    fn walk(&mut self, speed: f32, level: &Level, dt: f32) {
        self.velocity.x = self.direction * speed;
        let wall = self.fall(level, dt);
        let ahead = self.direction * self.size().x / 2.0;
        if wall || (self.grounded && !self.ground_at(ahead, level)) {
            self.direction = -self.direction;
        }
    }

    /// Se repose, puis saute s'il y a du sol a l'arrivee.
    fn hop(&mut self, level: &Level, dt: f32) {
        if self.fall(level, dt) {
            self.direction = -self.direction;
        }
        if !self.grounded {
            return;
        }
        self.velocity.x = 0.0;
        self.clock += dt;
        if self.clock < HOP_REST {
            return;
        }
        self.clock = 0.0;
        let length = HOP.x * 2.0 * HOP.y / GRAVITY;
        let safe = |direction: f32| {
            [-0.5, 0.5]
                .iter()
                .all(|side| self.ground_at(direction * length + side * ENEMY_SIZE.x, level))
        };
        let (ahead, behind) = (safe(self.direction), safe(-self.direction));
        if !ahead {
            self.direction = -self.direction;
        }
        // Coincee : elle saute sur place.
        let speed = if ahead || behind { HOP.x } else { 0.0 };
        self.velocity = Vec2::new(self.direction * speed, HOP.y);
    }

    fn spit(&mut self, gap: Vec2, dt: f32) {
        let near = gap.x.abs() < SPIT_RANGE;
        // Hors de portee, elle garde la bouche fermee.
        if near || self.clock > SPIT_EVERY - SPIT_WARNING {
            self.clock += dt;
        }
        if self.clock >= SPIT_EVERY {
            self.clock = 0.0;
            self.seed = Some(Seed {
                position: self.position,
                direction: self.direction,
                age: 0.0,
            });
        }
    }

    fn drive(&mut self, gap: Vec2, level: &Level, dt: f32) {
        if self.stun > 0.0 {
            self.stun -= dt;
            self.velocity.x = 0.0;
            self.fall(level, dt);
            return;
        }
        let mood = self.mood();
        let toward = if gap.x < 0.0 { -1.0 } else { 1.0 };
        if self.clock == 0.0 {
            self.walk(mood.speed, level, dt);
            let sees = gap.x.abs() < ROVER_SIGHT.x && gap.y.abs() < ROVER_SIGHT.y;
            if sees && self.grounded {
                self.direction = toward;
                self.clock = dt;
            }
            return;
        }
        self.velocity.x = 0.0;
        self.fall(level, dt);
        let before = self.clock;
        self.clock += dt;
        if self.clock < 0.6 * mood.aim {
            self.direction = toward; // ensuite, il ne corrige plus son tir
        }
        if before < mood.aim && self.clock >= mood.aim {
            self.seed = Some(Seed {
                position: self.position + Vec2::X * self.direction * ROVER_SIZE.x / 2.0,
                direction: self.direction,
                age: 0.0,
            });
        }
        // Il repart apres le recul, et ne vise de nouveau qu'a la fin.
        if self.clock > mood.aim + 2.0 * RECOIL {
            self.walk(mood.speed, level, dt);
        }
        if self.clock > mood.end {
            self.clock = 0.0;
        }
    }

    /// Ce qu'on entend du rover, compare a l'image d'avant.
    fn noise(&self, before: &Self) -> Option<Sfx> {
        if self.kind != Kind::Rover {
            return None;
        }
        let age = |enemy: &Self| enemy.seed.map_or(f32::MAX, |seed| seed.age);
        if age(self) < age(before) {
            return Some(Sfx::Laser);
        }
        (before.clock == 0.0 && self.clock > 0.0).then_some(Sfx::Beep)
    }

    fn hunt(&mut self, gap: Vec2, level: &Level, dt: f32) {
        if self.clock == 0.0 {
            self.walk(PROWL_SPEED, level, dt);
            let toward = if gap.x < 0.0 { -1.0 } else { 1.0 };
            let sees = gap.x.abs() < CHARGE_SIGHT && gap.y.abs() < 1.5 * TILE;
            // Au bord d'un trou, il ne fonce pas : il finirait par y tomber.
            if sees && self.grounded && self.ground_at(toward * TILE, level) {
                self.direction = toward;
                self.clock = dt;
            }
            return;
        }
        self.clock += dt;
        if self.is_charging() {
            let direction = self.direction;
            self.walk(CHARGE_SPEED, level, dt);
            // Arrete par un mur ou un trou.
            if self.direction != direction {
                self.clock = CHARGE_END;
            }
        } else {
            self.velocity.x = 0.0;
            self.fall(level, dt);
            if self.clock > CHARGE_REST {
                self.clock = 0.0;
            }
        }
    }

    /// Ses images : la premiere, leur nombre et leur vitesse.
    fn rover_look(&self) -> (usize, usize, f32) {
        let (drive, aim, fire) = if self.hurt {
            (rover::HURT, rover::HURT_AIM, rover::HURT_FIRE)
        } else {
            (0, rover::AIM, rover::FIRE)
        };
        let mood = self.mood();
        if self.stun > 0.0 {
            (rover::STUNNED, 2, 12.0)
        } else if self.clock == 0.0 || self.clock > mood.aim + 2.0 * RECOIL {
            (drive, 4, mood.speed / 6.0)
        } else if self.clock < mood.aim {
            (aim, 2, 10.0)
        } else {
            (fire, 1, 1.0)
        }
    }

    fn is_charging(&self) -> bool {
        (CHARGE_START..CHARGE_END).contains(&self.clock)
    }

    pub fn contact(&self, hero: Vec2, hero_velocity: Vec2) -> Option<Contact> {
        if overlaps(hero, PLAYER_SIZE, self.position, self.size()) {
            let above = hero_velocity.y < 0.0 && hero.y > self.position.y + 8.0;
            let ready = self.stun <= STUN - UNTOUCHED;
            if above && ready && self.kind != Kind::Spiky {
                return Some(Contact::Stomp);
            } else if self.stun <= 0.0 {
                return Some(Contact::Body);
            }
        }
        let seed = self.seed?;
        overlaps(hero, PLAYER_SIZE, seed.position, SEED_SIZE).then_some(Contact::Seed)
    }
}

/// Ennemi ecrase : reste visible un court instant.
#[derive(Component)]
pub struct Dying(Timer);

/// La graine crachee, enfant de sa plante.
#[derive(Component)]
pub struct SeedSprite;

pub fn spawn_enemy(commands: &mut Commands, art: &Art, enemy: &Enemy, theme: Theme) {
    let first = enemy.kind.first_image(theme);
    let is_rover = enemy.kind == Kind::Rover;
    let (body, seed, anchor) = if is_rover {
        let image = |index| Sprite {
            custom_size: Some(ROVER_IMAGE),
            ..art.rover.sprite(index)
        };
        let anchor = ROVER_SIZE.y / 2.0 / ROVER_IMAGE.y - 0.5;
        (image(first), image(rover::LASER), anchor)
    } else {
        let image = |index| art.foes.sprite(index);
        (image(first), image(foe::SEED), -4.0 / TILE)
    };
    let mut entity = commands.spawn((
        LevelEntity,
        enemy.clone(),
        Look {
            first,
            charge: enemy.kind.charge_image(theme),
        },
        body,
        Anchor(Vec2::new(0.0, anchor)),
        Animated {
            first,
            frames: 4,
            fps: 8.0,
        },
        Transform::from_translation(enemy.position.extend(2.0)),
    ));
    if is_rover || enemy.kind == Kind::Spitter {
        entity.with_child((SeedSprite, seed, Visibility::Hidden));
    }
}

/// Les numeros de ses images.
#[derive(Component)]
pub struct Look {
    first: usize,
    charge: Option<usize>,
}

/// Remplace l'ennemi par son image ecrasee, bientot effacee.
pub fn squash(commands: &mut Commands, entity: Entity, look: &Look, sprite: &mut Sprite) {
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = look.first + foe::FLAT;
    }
    sprite.color = Color::WHITE;
    commands
        .entity(entity)
        .remove::<(Enemy, Animated)>()
        .despawn_related::<Children>()
        .insert(Dying(Timer::from_seconds(0.4, TimerMode::Once)));
}

/// Casser une brique ou ouvrir un bloc "?" bat les ennemis poses dessus : ils basculent dans le vide.
pub fn knock_off(
    mut commands: Commands,
    mut knocked: MessageReader<Knocked>,
    mut enemies: Query<(Entity, &Enemy, &Look, &mut Sprite)>,
    mut sfx: MessageWriter<Sfx>,
    mut feats: MessageWriter<Feat>,
) {
    let cells: Vec<_> = knocked.read().map(|block| block.0).collect();
    for (entity, enemy, look, mut sprite) in &mut enemies {
        let Some(cell) = cells.iter().find(|&&cell| enemy.stands_on(cell)) else {
            continue;
        };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = look.first;
        }
        sprite.color = Color::WHITE;
        let side = (enemy.position.x - (cell.x as f32 + 0.5) * TILE).signum();
        commands
            .entity(entity)
            .remove::<(Enemy, Animated)>()
            .despawn_related::<Children>()
            .insert(Debris {
                velocity: Vec2::new(side * 70.0, 330.0),
                gravity: GRAVITY,
                spin: 6.0,
                life: 0.9,
                age: 0.0,
            });
        sfx.write(Sfx::Stomp);
        feats.write(Feat::Enemy);
        feats.write_batch(enemy.is_rover().then_some(Feat::Rover));
    }
}

pub fn enemy_movement(
    time: Res<Time>,
    game: Res<Game>,
    level: Res<Level>,
    player: Single<&Transform, (With<Player>, Without<Enemy>)>,
    mut enemies: Query<(&mut Enemy, &mut Transform)>,
    mut sfx: MessageWriter<Sfx>,
) {
    if game.status != Status::Playing {
        return;
    }
    let hero = player.translation.truncate();
    for (mut enemy, mut transform) in &mut enemies {
        let before = enemy.clone();
        enemy.act(hero, &level, step(&time));
        sfx.write_batch(enemy.noise(&before));
        transform.translation.x = enemy.position.x;
        transform.translation.y = enemy.position.y;
    }
}

/// Le sens, la couleur et le rythme annoncent ce qu'il va faire.
pub fn enemy_look(
    mut enemies: Query<(&Enemy, &Look, &mut Sprite, &mut Animated)>,
    mut seeds: Query<(&ChildOf, &mut Transform, &mut Visibility), With<SeedSprite>>,
) {
    for (enemy, look, mut sprite, mut animation) in &mut enemies {
        let still = |image: usize| (look.first + image, 1, 1.0);
        // Au repos, il respire.
        let breathe = |fps: f32| (look.first, 2, fps);
        let walk = |fps: f32| (look.first, 4, fps);
        let mut color = Color::WHITE;
        let (first, frames, fps) = match enemy.kind {
            Kind::Walker | Kind::Spiky => walk(8.0),
            Kind::Hopper if !enemy.grounded => still(if enemy.velocity.y > 0.0 { 2 } else { 3 }),
            // Il se tasse avant de sauter.
            Kind::Hopper if enemy.clock > HOP_REST - 0.22 => still(foe::EFFORT),
            Kind::Hopper => breathe(2.5),
            Kind::Spitter if enemy.clock > SPIT_EVERY - SPIT_WARNING => (look.first + 2, 2, 10.0),
            // Le contrecoup, quand la graine part.
            Kind::Spitter if enemy.seed.is_some_and(|seed| seed.age < 0.2) => still(foe::EFFORT),
            Kind::Spitter => breathe(2.0),
            Kind::Charger if enemy.clock > 0.0 && enemy.clock < CHARGE_END => {
                color = Color::srgb(1.0, 0.45, 0.45);
                match look.charge {
                    // Reconnaissable a sa pose : pas besoin de rouge.
                    Some(image) if enemy.is_charging() => {
                        color = Color::WHITE;
                        (image, 1, 1.0)
                    }
                    // Il gratte le sol, puis fonce.
                    _ if enemy.is_charging() => walk(24.0),
                    _ => (look.first + 3, 2, 14.0),
                }
            }
            // Essouffle apres sa charge.
            Kind::Charger if enemy.clock > 0.0 => breathe(7.0),
            Kind::Charger => walk(8.0),
            Kind::Flyer => walk(14.0),
            Kind::Rover => enemy.rover_look(),
        };
        (animation.first, animation.frames, animation.fps) = (first, frames, fps);
        sprite.color = color;
        // Dessines tournes vers la gauche.
        sprite.flip_x = enemy.direction > 0.0;
    }
    for (plant, mut transform, mut visibility) in &mut seeds {
        let Ok((enemy, ..)) = enemies.get(plant.parent()) else {
            continue;
        };
        visibility.set_if_neq(if enemy.seed.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(seed) = enemy.seed {
            transform.translation = (seed.position - enemy.position).extend(0.5);
        }
    }
}

pub fn remove_dying(
    mut commands: Commands,
    time: Res<Time>,
    mut dying: Query<(Entity, &mut Dying)>,
) {
    for (entity, mut timer) in &mut dying {
        if timer.0.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    const DT: f32 = 1.0 / 60.0;

    /// Dans tous les niveaux : rien ne vole dans un mur, et rien ne tombe
    /// dans un trou, que le heros soit a gauche ou a droite.
    #[test]
    fn enemies_stay_in_place() {
        let levels = Levels::load();
        for (number, name) in levels.names() {
            let level = Level::new(levels.get(number).unwrap());
            for start in &level.enemies {
                for side in [-5.0, 5.0] {
                    let mut enemy = start.clone();
                    for _ in 0..60 * 30 {
                        let hero = enemy.position + Vec2::X * side * TILE;
                        enemy.act(hero, &level, DT);
                        let column = (start.home.x / TILE) as i32 + 1;
                        let what = format!("{name}, colonne {column} : {:?}", start.kind);
                        let bottom = TILE.min(start.home.y - TILE);
                        assert!(enemy.position.y > bottom, "{what} tombe");
                        if enemy.kind == Kind::Flyer {
                            let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
                            for (x, y) in corners {
                                let corner = enemy.position + Vec2::new(x, y) * ENEMY_SIZE / 2.0;
                                let cell = (corner / TILE).floor().as_ivec2();
                                assert!(!level.is_solid(cell), "{what} vole dans un mur");
                            }
                        }
                    }
                }
            }
        }
    }

    /// Un nouveau monde ou un nouvel ennemi : relancer generate_foes.py.
    #[test]
    fn every_world_has_its_animals() {
        assert_eq!((Kind::Flyer as usize + 1) * foe::FRAMES, foe::COLUMNS);
        let png = include_bytes!("../assets/foes.png");
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        let wanted = [foe::COLUMNS, foe::ROWS].map(|cells| 18 * cells as u32);
        assert_eq!([side(16), side(20)], wanted);
    }

    #[test]
    fn a_knocked_block_beats_what_stands_on_it() {
        let cell = IVec2::new(4, 2);
        let on = |kind, x: f32, lift: f32| {
            let mut enemy = Enemy::new(kind, Vec2::ZERO);
            enemy.position = Vec2::new(x * TILE, 3.0 * TILE + enemy.size().y / 2.0 + lift);
            enemy.stands_on(cell)
        };
        // Au milieu, ou avec une seule patte dessus.
        assert!(on(Kind::Walker, 4.5, 0.0) && on(Kind::Spiky, 5.3, 0.0));
        assert!(on(Kind::Rover, 5.5, 0.0));
        // A cote, en plein saut, ou en vol.
        assert!(!on(Kind::Walker, 6.0, 0.0) && !on(Kind::Hopper, 4.5, 20.0));
        assert!(!on(Kind::Flyer, 4.5, 0.0));
    }

    /// Le rover vise, tire vers le heros, et ne cede qu'au deuxieme saut.
    #[test]
    fn the_rover_shoots_and_takes_two_stomps() {
        let level = Level::new(Levels::load().get(9).unwrap());
        let rovers = level
            .enemies
            .iter()
            .filter(|enemy| enemy.kind == Kind::Rover);
        assert_eq!(rovers.clone().count(), 3);
        for start in rovers {
            for side in [-1.0, 1.0] {
                let mut enemy = start.clone();
                let mut heard = Vec::new();
                for _ in 0..100 {
                    let before = enemy.clone();
                    enemy.act(start.home + Vec2::X * side * 6.0 * TILE, &level, DT);
                    heard.extend(enemy.noise(&before));
                }
                assert_eq!(heard, [Sfx::Beep, Sfx::Laser]);
                assert_eq!(enemy.seed.map(|seed| seed.direction), Some(side));

                enemy.seed = None;
                let above = enemy.position + Vec2::Y * 20.0;
                let contact = |enemy: &Enemy| enemy.contact(above, -200.0 * Vec2::Y);
                assert_eq!(contact(&enemy), Some(Contact::Stomp));
                assert!(!enemy.take_stomp());
                assert_eq!(contact(&enemy), None);
                // Il retombe dessus : son deuxieme saut compte.
                for _ in 0..20 {
                    enemy.act(enemy.position + 900.0 * Vec2::Y, &level, DT);
                }
                assert_eq!(contact(&enemy), Some(Contact::Stomp));
                // Sonne, il ne blesse pas ; ensuite, si.
                let touch = |enemy: &Enemy| enemy.contact(enemy.position, Vec2::ZERO);
                assert_eq!(touch(&enemy), None);
                for _ in 0..60 {
                    enemy.act(enemy.position + 900.0 * Vec2::Y, &level, DT);
                }
                assert_eq!(touch(&enemy), Some(Contact::Body));
                assert!(enemy.take_stomp());
            }
        }
    }

    #[test]
    fn spiky_ones_cannot_be_stomped() {
        let falling = Vec2::new(0.0, -200.0);
        let above = Vec2::new(0.0, 20.0);
        let contact = |kind| Enemy::new(kind, Vec2::ZERO).contact(above, falling);
        assert_eq!(contact(Kind::Charger), Some(Contact::Stomp));
        assert_eq!(contact(Kind::Spiky), Some(Contact::Body));
    }
}
