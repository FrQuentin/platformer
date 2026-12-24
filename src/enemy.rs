//! Les ennemis : apparition, comportements et disparition.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Animated, Art, foe},
    game::{Game, Status},
    level::{Level, LevelEntity, Theme},
    physics::{GRAVITY, MAX_FALL, TILE, move_and_collide, overlaps, step},
    player::{PLAYER_SIZE, Player},
};

/// Au-dela de cette distance du heros, ils attendent.
const SLEEP: f32 = 600.0;
pub const ENEMY_SIZE: Vec2 = Vec2::new(28.0, 24.0);

const SLIME_SPEED: f32 = 70.0;
const HEDGEHOG_SPEED: f32 = 45.0;

/// Le saut de la grenouille, et son repos au sol.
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

/// Le scarabee marche, rougit en voyant le heros, fonce, puis souffle.
const BEETLE_SPEED: f32 = 50.0;
const BEETLE_SIGHT: f32 = 7.0 * TILE;
const CHARGE_SPEED: f32 = 235.0;
const CHARGE_START: f32 = 0.55;
const CHARGE_END: f32 = 1.6;
const CHARGE_REST: f32 = 2.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Slime,
    /// Ses piques interdisent de lui sauter dessus.
    Hedgehog,
    Frog,
    Plant,
    Beetle,
    /// Vole en ondulant. Son apparence depend de la dimension.
    Flyer,
}

impl Kind {
    pub fn from_symbol(symbol: char) -> Option<Self> {
        Some(match symbol {
            'E' => Self::Slime,
            'H' => Self::Hedgehog,
            'R' => Self::Frog,
            'N' => Self::Plant,
            'K' => Self::Beetle,
            'V' => Self::Flyer,
            _ => return None,
        })
    }

    /// La premiere de ses trois images (la troisieme : ecrase).
    fn first_image(self, theme: Theme) -> usize {
        match self {
            Self::Slime => 0, // dans slime.png
            Self::Hedgehog => foe::HEDGEHOG,
            Self::Frog => foe::FROG,
            Self::Plant => foe::PLANT,
            Self::Beetle => foe::BEETLE,
            Self::Flyer => match theme {
                Theme::Ocean => foe::FISH,
                Theme::Space | Theme::Factory | Theme::Neon => foe::UFO,
                Theme::Cave | Theme::Haunted | Theme::Castle => foe::BAT,
                _ => foe::BEE,
            },
        }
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
    pub seed: Option<Seed>,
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
        }
    }

    /// Un pas de temps. Ne depend que de ses arguments : le solveur
    /// (solver.rs) a donc exactement les memes ennemis que le jeu.
    pub fn act(&mut self, hero: Vec2, level: &Level, dt: f32) {
        let gap = hero - self.position;
        if gap.x.abs() > SLEEP {
            return;
        }
        match self.kind {
            Kind::Slime => self.walk(SLIME_SPEED, level, dt),
            Kind::Hedgehog => self.walk(HEDGEHOG_SPEED, level, dt),
            Kind::Frog => self.hop(level, dt),
            Kind::Plant => {
                self.direction = if gap.x < 0.0 { -1.0 } else { 1.0 };
                self.fall(level, dt);
                self.spit(gap, dt);
            }
            Kind::Beetle => self.hunt(gap, level, dt),
            Kind::Flyer => {
                self.clock += dt;
                self.position = self.flight(self.clock);
                self.direction = -(self.clock * 0.9).cos().signum();
            }
        }
        if let Some(seed) = &mut self.seed {
            seed.age += dt;
            seed.position.x += seed.direction * SEED_SPEED * dt;
            let cell = (seed.position / TILE).floor().as_ivec2();
            if seed.age > SEED_LIFE || level.is_solid(cell) {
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
        let hits = move_and_collide(
            &mut self.position,
            &mut self.velocity,
            ENEMY_SIZE,
            level,
            dt,
        );
        self.grounded = hits.ground;
        hits.wall
    }

    /// Y a-t-il du sol juste en dessous, `ahead` plus loin ?
    fn ground_at(&self, ahead: f32, level: &Level) -> bool {
        let point = self.position + Vec2::new(ahead, -TILE / 2.0);
        level.is_solid((point / TILE).floor().as_ivec2())
    }

    /// Marche, et fait demi-tour contre un mur ou au bord d'un trou.
    fn walk(&mut self, speed: f32, level: &Level, dt: f32) {
        self.velocity.x = self.direction * speed;
        let wall = self.fall(level, dt);
        let ahead = self.direction * ENEMY_SIZE.x / 2.0;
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

    fn hunt(&mut self, gap: Vec2, level: &Level, dt: f32) {
        if self.clock == 0.0 {
            self.walk(BEETLE_SPEED, level, dt);
            let toward = if gap.x < 0.0 { -1.0 } else { 1.0 };
            let sees = gap.x.abs() < BEETLE_SIGHT && gap.y.abs() < 1.5 * TILE;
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

    fn is_charging(&self) -> bool {
        (CHARGE_START..CHARGE_END).contains(&self.clock)
    }

    pub fn contact(&self, hero: Vec2, hero_velocity: Vec2) -> Option<Contact> {
        if overlaps(hero, PLAYER_SIZE, self.position, ENEMY_SIZE) {
            let above = hero_velocity.y < 0.0 && hero.y > self.position.y + 8.0;
            return Some(if above && self.kind != Kind::Hedgehog {
                Contact::Stomp
            } else {
                Contact::Body
            });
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
    let sheet = if enemy.kind == Kind::Slime {
        &art.slime
    } else {
        &art.foes
    };
    let mut entity = commands.spawn((
        LevelEntity,
        enemy.clone(),
        Look { first },
        sheet.sprite(first),
        Anchor(Vec2::new(0.0, -4.0 / TILE)),
        Animated {
            first,
            frames: 2,
            fps: 4.0,
        },
        Transform::from_translation(enemy.position.extend(2.0)),
    ));
    if enemy.kind == Kind::Plant {
        entity.with_child((SeedSprite, art.foes.sprite(foe::SEED), Visibility::Hidden));
    }
}

/// Le numero de sa premiere image.
#[derive(Component)]
pub struct Look {
    first: usize,
}

/// Remplace l'ennemi par son image ecrasee, bientot effacee.
pub fn squash(commands: &mut Commands, entity: Entity, look: &Look, sprite: &mut Sprite) {
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = look.first + 2;
    }
    sprite.color = Color::WHITE;
    commands
        .entity(entity)
        .remove::<(Enemy, Animated)>()
        .despawn_related::<Children>()
        .insert(Dying(Timer::from_seconds(0.4, TimerMode::Once)));
}

pub fn enemy_movement(
    time: Res<Time>,
    game: Res<Game>,
    level: Res<Level>,
    player: Single<&Transform, (With<Player>, Without<Enemy>)>,
    mut enemies: Query<(&mut Enemy, &mut Transform)>,
) {
    if game.status != Status::Playing {
        return;
    }
    let hero = player.translation.truncate();
    for (mut enemy, mut transform) in &mut enemies {
        enemy.act(hero, &level, step(&time));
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
        let still = |second: bool| (look.first + usize::from(second), 1, 1.0);
        let mut color = Color::WHITE;
        let (first, frames, fps) = match enemy.kind {
            Kind::Slime | Kind::Hedgehog => (look.first, 2, 4.0),
            Kind::Frog => still(!enemy.grounded),
            Kind::Plant => still(enemy.clock > SPIT_EVERY - SPIT_WARNING),
            Kind::Beetle if enemy.clock > 0.0 && enemy.clock < CHARGE_END => {
                color = Color::srgb(1.0, 0.45, 0.45);
                (look.first, 2, 16.0)
            }
            Kind::Beetle => (look.first, 2, 4.0),
            Kind::Flyer => (look.first, 2, 8.0),
        };
        (animation.first, animation.frames, animation.fps) = (first, frames, fps);
        sprite.color = color;
        // Dessines tournes vers la gauche ; la gelee est vue de face.
        sprite.flip_x = enemy.direction > 0.0 && enemy.kind != Kind::Slime;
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

    #[test]
    fn hedgehogs_cannot_be_stomped() {
        let falling = Vec2::new(0.0, -200.0);
        let above = Vec2::new(0.0, 20.0);
        let contact = |kind| Enemy::new(kind, Vec2::ZERO).contact(above, falling);
        assert_eq!(contact(Kind::Beetle), Some(Contact::Stomp));
        assert_eq!(contact(Kind::Hedgehog), Some(Contact::Body));
    }
}
