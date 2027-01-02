//! Les animations du renard, et sa mise en scene quand il est touche.

use std::f32::consts::TAU;

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    access::{blink, is_calm},
    art::{Animated, Art, Retouch},
    cuddle::Cuddle,
    dirt::Dirt,
    finish::Stage,
    flurry::Flurry,
    game::{Game, Status},
    gaze::Watch,
    hum::Hum,
    level::{Level, LevelEntity, SEA_LEVEL},
    note::Dip,
    particles::{crumble, dust_off, shake_off},
    physics::{GRAVITY, TILE, Velocity, step},
    pipe,
    player::{Flip, INVINCIBLE_TIME, PLAYER_SIZE, POUND_SPIN, Player, START_DASHES, on_cloud},
    shop::Wardrobe,
    sound::Sfx,
    tanuki,
    tide::Tide,
    times::LevelTime,
    winded::Winded,
    wolf,
};

/// Les images de hero.png : la premiere de chaque animation, dans l'ordre de
/// generate_hero.py (qui affiche ces nombres).
pub mod pose {
    pub const COUNT: usize = 142;
    pub const IDLE: usize = 0; // IDLE_FRAMES images
    pub const IDLE_FRAMES: usize = 6;
    pub const BLINK: usize = 6;
    pub const LOOK: usize = 7; // 2 images
    pub const RUN: usize = 9; // RUN_FRAMES images
    pub const RUN_FRAMES: usize = 8;
    pub const JUMP: usize = 17; // 2 images
    pub const APEX: usize = 19; // 2 images
    pub const FALL: usize = 21; // 2 images
    pub const LAND: usize = 23; // 2 images
    pub const SKID: usize = 25; // 2 images
    pub const SWIM: usize = 27; // 4 images
    pub const BURN: usize = 31; // 4 images
    pub const HURT: usize = 35; // 2 images
    pub const WIN: usize = 37; // 4 images
    pub const SIT: usize = 41; // 4 images
    pub const YAWN: usize = 45; // 2 images
    pub const SLEEP: usize = 47; // 4 images
    pub const WALL: usize = 51; // 2 images
    pub const DASH: usize = 53; // 2 images
    pub const CURL: usize = 55;
    pub const DIVE: usize = 56; // 2 images
    pub const SCRATCH: usize = 58; // 4 images
    pub const SHAKE: usize = 62; // 4 images
    pub const SHAKE_RUN: usize = 66; // RUN_FRAMES images, les memes pas que RUN
    pub const TEETER: usize = 74; // 4 images
    pub const PANIC: usize = 78; // 4 images
    pub const CLIMB: usize = 82; // 4 images
    pub const STROKE: usize = 86; // 4 images
    pub const PADDLE: usize = 90; // PADDLE_FRAMES images
    pub const PADDLE_FRAMES: usize = 8;
    pub const SURGE: usize = 98; // 6 images
    pub const SINK: usize = 104; // 4 images
    pub const FLIP: usize = 108; // 4 images
    pub const BRACE: usize = 112; // 4 images, face au vent de sable
    pub const BRACE_RUN: usize = 116; // RUN_FRAMES images, les memes pas que RUN
    pub const TASTE: usize = 124; // 5 images, avec un flocon
    pub const PANT: usize = 129; // 4 images essouffle, et un soupir
    pub const PROP: usize = 134; // 4 images, une patte contre un mur
    pub const HUM: usize = 138; // 4 images, il fredonne
}

/// Une image de hero.png : plus large que lui, pour sa queue.
pub const SIZE: UVec2 = UVec2::new(36, 24);
/// Sa hauteur a l'ecran, oreilles comprises.
pub const TALL: f32 = 44.0;
/// Du milieu de son image au bout de son museau, a peu pres, et a ses pattes
/// quand il s'accroche a un mur.
const MUZZLE: f32 = 16.0;

/// Le renard dans cette pose, a sa taille en jeu.
pub fn sprite(art: &Art, pose: usize) -> Sprite {
    Sprite {
        custom_size: Some(SIZE.as_vec2() * 2.0),
        ..art.hero.sprite(pose)
    }
}

/// Les images de effects.png : (premiere, nombre, images par seconde).
mod effect {
    pub const COUNT: usize = 12;
    pub const FIRE: (usize, usize, f32) = (0, 3, 12.0);
    pub const STARS: (usize, usize, f32) = (3, 2, 8.0);
    pub const BUBBLES: (usize, usize, f32) = (5, 2, 2.0);
    pub const SNORE: (usize, usize, f32) = (7, 2, 1.2);
    pub const SWEAT: (usize, usize, f32) = (9, 3, 11.0);
}

/// Si on ne touche a rien, il s'assoit, se gratte, baille, puis s'endort.
const SIT_AFTER: f32 = 4.5;
const YAWN_AFTER: f32 = 7.0;
const SLEEP_AFTER: f32 = 8.0;
const LAND_TIME: f32 = 0.14;
/// Arrete contre un mur, a si peu pres, il y pose une patte apres ce temps.
const TOUCH: f32 = 3.0;
const PROP_AFTER: f32 = 0.2;
/// De chaque cote d'un tuyau, le vide entre sa colonne et le bord de la case.
const STEM: f32 = 4.0;
/// Arrete au bord du vide si peu de temps apres avoir atterri, il se rattrape.
const CATCH_TIME: f32 = 0.35;
const TEETER_TIME: f32 = 0.7;
/// Il est au bord si le vide commence a cette distance de son milieu, et s'il
/// est au moins aussi large et profond que ca.
const EDGE: f32 = 4.0;
const GAP: f32 = 16.0;
const DROP: f32 = 2.0 * TILE;
/// Sorti de l'eau, il secoue ses oreilles ; et entre deux gerbes de gouttes.
pub const SHAKE_TIME: f32 = 0.65;
const SPRAY_EVERY: f32 = 0.2;
/// Du milieu de son corps a ses oreilles : le renard, puis le loup.
const EARS: Vec2 = Vec2::new(3.0, 22.0);
const WOLF_EARS: Vec2 = Vec2::new(40.0, 58.0);
/// En l'air sous cette vitesse, il est au sommet de son saut.
const APEX_SPEED: f32 = 90.0;
/// Dans l'eau, il s'allonge pour avancer au-dela de cette vitesse, et ne se
/// redresse qu'en dessous de l'autre. Il monte ou coule au-dela de la derniere.
const CRUISE: f32 = 70.0;
const UPRIGHT: f32 = 35.0;
const DRIFT: f32 = 70.0;
/// Une impulsion le fait accelerer d'au moins ca d'un coup.
const PUSH: f32 = 60.0;
/// Il s'etire d'autant en sautant, puis reprend sa forme a cette vitesse.
const STRETCH: f32 = 0.2;
const REBOUND: f32 = 12.0;
/// En dessous de cette vitesse de chute, il atterrit sans plier les pattes.
const HARD_LANDING: f32 = 300.0;
/// Et en dessous de celle-la, il n'a fait que descendre d'une bosse.
const SOFT_LANDING: f32 = 100.0;

/// Le renard touche saute en l'air, puis reapparait au bout de ce temps.
const DEATH_TIME: f32 = 0.9;
const DEATH_JUMP: f32 = 430.0;

#[derive(Clone, Copy)]
pub struct Death {
    pub burning: bool,
    elapsed: f32,
}

impl Death {
    pub fn new(burning: bool) -> Self {
        Self {
            burning,
            elapsed: 0.0,
        }
    }
}

/// Ce dont les animations doivent se souvenir d'une image a l'autre.
#[derive(Component, Default)]
pub struct Acting {
    /// Depuis quand il ne fait rien.
    idle: f32,
    /// Temps restant de l'atterrissage.
    landing: f32,
    /// Le temps qu'il a, apres un atterrissage, pour s'arreter au bord.
    catch: f32,
    /// Temps restant a battre des bras au bord, et le cote du vide.
    teeter: f32,
    brink: f32,
    /// Des cailloux sont deja tombes pour cet atterrissage.
    crumbled: bool,
    /// Ou il en est sur sa corde ou sa plante, et le temps pendant lequel on le
    /// montre encore grimper.
    haul: Option<f32>,
    climbing: f32,
    /// Laquelle des quatre images de l'escalade, s'il grimpe : son tanuki la suit.
    pub hauls: Option<usize>,
    /// Il est tombe dans l'eau, et n'a pas encore retouche la terre ferme.
    wet: bool,
    /// Temps restant a secouer ses oreilles.
    shake: f32,
    grounded: bool,
    velocity: Vec2,
    /// L'animation en cours, et depuis combien d'images.
    first: usize,
    played: f32,
    /// Son inclinaison dans une pente.
    lean: f32,
    /// Etire en hauteur (positif) ou ecrase (negatif).
    stretch: f32,
    /// Loup sous un plafond bas ; sa taille, 1 quand il a la place ; et de
    /// combien son image recule devant un mur.
    low: bool,
    shrink: f32,
    /// De combien le renard se fait petit sous un plafond bas.
    tuck: f32,
    /// Son tanuki recule avec lui (voir tanuki.rs).
    pub back: f32,
    /// Le meme recul, vers la droite s'il est positif : ce qui l'entoure recule
    /// avec lui.
    pub shift: f32,
    /// En plein salto, de combien tout ce qu'il porte se deplace, dans son
    /// repere, pour qu'il tourne autour de son ventre.
    pub roll: Vec2,
    /// Sa taille en plus quand il prend un pouvoir (voir boost.rs).
    swell: f32,
}

impl Acting {
    /// Depuis quand il ne fait rien.
    pub fn idle(&self) -> f32 {
        self.idle
    }

    /// Largeur et hauteur du dessin, 1 au repos. Les vetements suivent.
    pub fn shape(&self) -> Vec2 {
        Vec2::new(1.0 - 0.8 * self.stretch, 1.0 + self.stretch)
            * (1.0 + self.swell)
            * (1.0 - self.tuck)
    }

    /// Ce qui vient de le secouer : un elan vers le haut, ou le sol.
    fn deform(&mut self, player: &Player, velocity: Vec2, dt: f32) {
        let hold = if player.death.is_some() || player.finale.is_some() {
            0.0
        } else if player.is_dashing() {
            -0.14
        } else if player.pound.is_some_and(|t| t >= POUND_SPIN) {
            0.14
        } else if !player.grounded && velocity.y < -500.0 {
            0.07
        } else {
            0.0
        };
        self.stretch = hold + (self.stretch - hold) * (-REBOUND * dt).exp();
        if player.death.is_some() {
            return;
        }
        let fall = -self.velocity.y;
        if player.grounded && !self.grounded && fall > 150.0 {
            self.stretch = -(fall / 2600.0).min(0.26);
        } else if velocity.y > 100.0 && velocity.y - self.velocity.y > 150.0 {
            self.stretch = STRETCH;
        }
    }

    /// `edge` : le cote du vide, s'il est au bord. Il ne se rattrape qu'une fois
    /// par atterrissage, et des qu'il repart, c'est fini.
    fn balance(&mut self, landed: bool, still: bool, edge: impl FnOnce() -> Option<f32>, dt: f32) {
        self.catch = if landed { CATCH_TIME } else { self.catch - dt };
        self.teeter = if still { self.teeter - dt } else { 0.0 };
        if still && self.catch > 0.0 {
            self.catch = 0.0;
            if let Some(side) = edge() {
                (self.teeter, self.brink) = (TEETER_TIME, side);
            }
        }
    }

    /// Il penche vers le vide, se redresse, et de moins en moins.
    fn sway(&self) -> f32 {
        let left = (self.teeter / TEETER_TIME).clamp(0.0, 1.0);
        -self.brink * left * (0.1 + 0.14 * ((1.0 - left) * 2.0 * TAU).sin())
    }

    /// Mouille, il s'ebroue des qu'il est au sec. Vrai quand des gouttes giclent.
    fn dry(&mut self, soaked: bool, grounded: bool, dt: f32) -> bool {
        if soaked {
            (self.wet, self.shake) = (true, 0.0);
        } else if self.wet && grounded {
            (self.wet, self.shake) = (false, SHAKE_TIME);
            return true;
        }
        let sprays = |left: f32| (left / SPRAY_EVERY).ceil();
        let before = self.shake;
        self.shake = (before - dt).max(0.0);
        self.shake > 0.0 && sprays(self.shake) < sprays(before)
    }

    /// Son image recule d'un coup devant un mur, et revient en douceur, meme
    /// s'il s'est retourne.
    fn retreat(&mut self, too_far: f32, turned: bool, dt: f32) {
        if turned {
            self.back = -self.back;
        }
        self.back = if too_far > 0.0 && too_far > self.back {
            too_far
        } else {
            self.back + (too_far - self.back) * (1.0 - (-14.0 * dt).exp())
        };
    }

    /// L'image de l'escalade, s'il est en train de grimper. Elle suit la corde,
    /// pas le temps : une patte attrape a chaque bruit, et a la descente, tout
    /// se joue a l'envers. `reached` : voir `Swing::reached`.
    fn climb(&mut self, reached: Option<f32>, dt: f32) -> Option<usize> {
        let moves = match (self.haul, reached) {
            (Some(before), Some(now)) => before != now,
            _ => false,
        };
        self.haul = reached;
        self.climbing = match reached {
            Some(_) if moves => CLIMB_REST,
            Some(_) => self.climbing - dt,
            None => 0.0,
        };
        let step = reached.map(|reached| (-2.0 * reached).floor() as i32);
        self.hauls = step
            .filter(|_| self.climbing > 0.0)
            .map(|step| step.rem_euclid(4) as usize);
        self.hauls.map(|step| pose::CLIMB + step)
    }

    /// L'image a montrer ; une nouvelle animation part de son debut.
    fn play(&mut self, first: usize, frames: usize, fps: f32, dt: f32) -> usize {
        if first != self.first {
            (self.first, self.played) = (first, 0.0);
        }
        let step = self.played as usize;
        self.played += fps * dt;
        // Celles-la ne tournent pas en boucle.
        let once = [pose::JUMP, pose::LAND, pose::YAWN, pose::SURGE].contains(&first);
        first
            + if once {
                step.min(frames - 1)
            } else {
                step % frames
            }
    }
}

/// L'image du salto, et de combien il a tourne, a `part` de sa duree : il
/// s'elance, tourne en boule, puis s'ouvre pour finir plus doucement.
fn somersault(flip: Flip) -> (usize, f32) {
    let part = flip.part();
    let step = match part {
        ..0.14 => 0,
        ..0.44 => 1,
        ..0.74 => 2,
        _ => 3,
    };
    (
        pose::FLIP + step,
        -flip.side * TAU * part * (1.5 - 0.5 * part),
    )
}

/// Ce qu'il faut ajouter a la place d'une image, dans un repere tourne de
/// `angle`, pour que `middle` ne bouge pas.
fn around(middle: Vec2, angle: f32) -> Vec2 {
    Vec2::from_angle(-angle).rotate(middle) - middle
}

/// Sous l'eau : (premiere image, nombre, par seconde). `before` : l'animation
/// d'avant, pour qu'il n'hesite pas entre deux.
fn swimming(before: usize, velocity: Vec2) -> (usize, usize, f32) {
    let flat = if before == pose::PADDLE {
        UPRIGHT
    } else {
        CRUISE
    };
    if velocity.x.abs() > flat {
        // Il brasse plus vite en remontant.
        let fps = if velocity.y > 0.0 { 17.0 } else { 11.0 };
        (pose::PADDLE, pose::PADDLE_FRAMES, fps)
    } else if velocity.y > DRIFT {
        (pose::SURGE, 6, 15.0)
    } else if velocity.y < -DRIFT {
        (pose::SINK, 4, 5.0)
    } else {
        (pose::SWIM, 4, 10.0)
    }
}

/// A plat, il pointe le museau vers ou il va : l'angle, tourne vers la droite.
fn heading(velocity: Vec2) -> f32 {
    (velocity.y / 500.0).clamp(-0.3, 0.45)
}

/// Immobile depuis `idle` secondes : (premiere image, nombre, par seconde).
fn resting(idle: f32) -> (usize, usize, f32) {
    match idle {
        1.35..1.5 | 4.1..4.25 => (pose::BLINK, 1, 1.0),
        2.7..3.5 => (pose::LOOK, 2, 4.0),
        ..SIT_AFTER => (pose::IDLE, pose::IDLE_FRAMES, 4.5),
        5.4..6.4 => (pose::SCRATCH, 4, 12.0),
        ..YAWN_AFTER => (pose::SIT, 4, 4.0),
        ..SLEEP_AFTER => (pose::YAWN, 2, 4.0),
        _ => (pose::SLEEP, 4, 1.6),
    }
}

/// Tant qu'il n'a pas sommeil, il tourne la tete vers ce qui l'intrigue derriere
/// lui, et ne la tourne pas si c'est devant (voir gaze.rs).
fn curious(rest: (usize, usize, f32), idle: f32, behind: Option<bool>) -> (usize, usize, f32) {
    match behind {
        Some(true) if idle < YAWN_AFTER => (pose::LOOK, 2, 1.5),
        Some(false) if rest.0 == pose::LOOK => (pose::IDLE, pose::IDLE_FRAMES, 4.5),
        _ => rest,
    }
}

/// Y a-t-il un mur tout contre lui, de ce cote, a la hauteur de sa patte ? Le
/// bord de l'ecran n'en est pas un. Le loup est plus grand : il lui en faut deux
/// cases.
fn has_wall(level: &Level, position: Vec2, side: f32, is_wolf: bool) -> bool {
    let near = wolf::wall_ahead(level, position, side, false) < PLAYER_SIZE.x / 2.0 + TOUCH;
    let base = (position / TILE).floor().as_ivec2() + IVec2::X * side as i32;
    near && (0..=i32::from(is_wolf)).all(|up| level.solid(base + IVec2::Y * up) != '.')
}

/// Ce mur est-il un tuyau ?
fn is_pipe(level: &Level, position: Vec2, side: f32) -> bool {
    level.solid((position / TILE).floor().as_ivec2() + IVec2::X * side as i32) == 'T'
}

/// Le cote du vide (-1 ou 1) si ses pieds depassent du bord. Une marche, ou un
/// trou trop etroit pour y tomber, n'en est pas un.
fn brink(level: &Level, position: Vec2, time: f32) -> Option<f32> {
    let feet = position - Vec2::Y * PLAYER_SIZE.y / 2.0;
    let held = |x: f32| {
        level.platforms.iter().enumerate().any(|(index, platform)| {
            let top = level.platform_top(&level.touched, index, time);
            (x - top.x).abs() < platform.width / 2.0
                && (-DROP..TILE).contains(&(top.y - feet.y))
                && level.platform_present(&level.touched, index, time)
        })
    };
    let empty = |x: f32| {
        let steps = (DROP / GAP) as i32;
        // Ni mur a cote de lui, ni sol plus bas.
        let ground = (-1..steps).any(|down| {
            let y = feet.y - 2.0 - down as f32 * GAP;
            level.is_ground(Vec2::new(x, y))
        });
        !ground && !held(x)
    };
    let void = |side: f32| empty(feet.x + side * EDGE) && empty(feet.x + side * GAP);
    match (void(-1.0), void(1.0)) {
        (true, false) => Some(-1.0),
        (false, true) => Some(1.0),
        _ => None,
    }
}

/// Les flammes, bulles, etoiles et "zzz", enfants du heros.
#[derive(Component)]
pub struct Effect;

/// Du milieu du heros au bas de son image.
pub const FEET: f32 = 15.0;

/// Du milieu du renard au bout de sa queue, ou de ses neuf queues.
const TAIL: f32 = 36.0;
const WIDE: f32 = 48.0;

/// Accroche a une corde, son image recule d'autant.
/// Il s'arrete de grimper : le temps de reprendre sa pose accrochee.
const CLIMB_REST: f32 = 0.12;
const PAWS: f32 = 13.0;

const EFFECT_SIZE: UVec2 = UVec2::new(16, 24);

pub fn effect_layout() -> TextureAtlasLayout {
    TextureAtlasLayout::from_grid(
        EFFECT_SIZE,
        effect::COUNT as u32,
        1,
        Some(UVec2::splat(2)),
        Some(UVec2::splat(1)),
    )
}

pub fn spawn_effect(hero: &mut ChildSpawnerCommands, art: &Art) {
    hero.spawn((
        Effect,
        Sprite {
            custom_size: Some(EFFECT_SIZE.as_vec2() * 2.0),
            ..art.effects.sprite(0)
        },
        // Cale comme les vetements (voir shop.rs), mais devant eux.
        Transform::from_xyz(0.0, 1.0 + (48.0 - TILE) / 2.0, 0.6),
        Visibility::Hidden,
    ));
}

/// Pendant la mise en scene, plus rien ne l'arrete ni ne le blesse.
pub fn play_death(
    time: Res<Time>,
    level_time: Res<LevelTime>,
    mut level: ResMut<Level>,
    mut game: ResMut<Game>,
    hero: Single<(&mut Transform, &mut Velocity, &mut Player)>,
) {
    let (mut transform, mut velocity, mut player) = hero.into_inner();
    let Some(death) = &mut player.death else {
        return;
    };
    let dt = step(&time);
    if death.elapsed == 0.0 {
        velocity.0 = Vec2::new(0.0, DEATH_JUMP);
    }
    death.elapsed += dt;
    velocity.0.y -= GRAVITY * 0.75 * dt;
    transform.translation.y += velocity.0.y * dt;
    if death.elapsed < DEATH_TIME {
        return;
    }
    if game.lives == 0 {
        game.status = Status::Lost;
    } else {
        let now = level_time.seconds();
        respawn(&mut level, now, &mut transform, &mut velocity, &mut player);
        player.bubble = game.difficulty.gives_bubble();
    }
}

pub fn respawn(
    level: &mut Level,
    time: f32,
    transform: &mut Transform,
    velocity: &mut Velocity,
    player: &mut Player,
) {
    transform.translation = level.spawn.extend(3.0);
    let spawn = level.spawn;
    level.revive = true;
    level.return_boxes();
    level.rest_plates();
    level.tides.iter_mut().for_each(Tide::calm);
    if let Some(scroll) = &mut level.scroll {
        scroll.restart(spawn, time);
    }
    velocity.0 = Vec2::ZERO;
    // Les bonus sont perdus, sauf les charges de dash.
    let dashes = player.dashes.max(START_DASHES);
    *player = Player::default();
    player.dashes = dashes;
    player.invincible = INVINCIBLE_TIME;
}

/// Choisit l'image, l'inclinaison, la couleur et l'effet du renard.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn animate_hero(
    mut commands: Commands,
    mut sfx: MessageWriter<Sfx>,
    time: Res<Time>,
    level_time: Res<LevelTime>,
    level: Res<Level>,
    art: Res<Art>,
    wardrobe: Res<Wardrobe>,
    hero: Single<
        (
            &Player,
            &Velocity,
            &mut Acting,
            &mut Animated,
            &mut Sprite,
            &mut Transform,
            &mut Anchor,
            &Watch,
            &mut Dirt,
            &Cuddle,
            &Flurry,
            &Winded,
            &Hum,
        ),
        Without<Effect>,
    >,
    effect: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<Effect>>,
) {
    let (
        player,
        velocity,
        mut acting,
        mut animation,
        mut sprite,
        mut transform,
        mut anchor,
        watch,
        mut dirt,
        cuddle,
        flurry,
        winded,
        hum,
    ) = hero.into_inner();
    let velocity = velocity.0;
    let dt = step(&time);

    if player.grounded && !acting.grounded && acting.velocity.y < -HARD_LANDING {
        acting.landing = LAND_TIME;
    }
    acting.landing -= dt;
    // Dans la mer, meme celle ou il a perdu une vie. Un niveau tout sous l'eau
    // n'a pas de terre ferme.
    let place = transform.translation.truncate();
    let soaked = !level.water && place.y < SEA_LEVEL && level.is_sea(place.x);
    let dry_land = player.grounded && player.death.is_none();
    // Trop sale, il s'ebroue aussi.
    let itches = dry_land && acting.shake <= 0.0 && dirt.itches(acting.idle);
    if itches {
        acting.shake = SHAKE_TIME;
        dirt.shake();
    }
    if acting.dry(soaked, dry_land, dt) || itches {
        let mut ears = if player.looks_wolf() { WOLF_EARS } else { EARS };
        ears.x *= if sprite.flip_x { -1.0 } else { 1.0 };
        match dirt.flies(level.theme) {
            Some(color) => dust_off(&mut commands, place + ears, color),
            None => shake_off(&mut commands, place + ears),
        }
    }
    acting.deform(player, velocity, dt);
    let still = player.grounded && velocity.x.abs() < 10.0;
    let landed = player.grounded && !acting.grounded && acting.velocity.y < -SOFT_LANDING;
    let firm = !player.mount && player.downhill == 0.0 && !level.water;
    let steady = still && firm;
    let edge = || {
        brink(
            &level,
            transform.translation.truncate(),
            level_time.seconds(),
        )
    };
    let teetering = acting.teeter > 0.0;
    acting.balance(landed, steady, edge, dt);
    // Des cailloux tombent du bord, meme s'il ne fait qu'y passer en courant.
    if landed {
        acting.crumbled = false;
    }
    let caught = !teetering && acting.teeter > 0.0;
    if (landed || caught)
        && firm
        && !acting.crumbled
        && let Some(side) = edge()
    {
        acting.crumbled = true;
        let feet = transform.translation.truncate() - Vec2::Y * PLAYER_SIZE.y / 2.0;
        let cloud = on_cloud(player, &level);
        let edge = feet + Vec2::X * side * EDGE;
        // Sous le pied qui touche encore.
        let under = feet - Vec2::X * side * (PLAYER_SIZE.x / 2.0 - 1.0);
        crumble(&mut commands, (edge, under), side, level.theme, cloud);
        // Des flocons ne font pas de bruit.
        sfx.write_batch((!cloud).then_some(Sfx::Pebbles));
    }
    // La corde de sa poulie va casser.
    let panics = player.grounded
        && level
            .ridden(&level.touched, player)
            .is_some_and(|index| level.creaks(&level.touched, index));
    // Un pouvoir le reveille, et la peur aussi.
    acting.idle =
        if still && player.boost.is_none() && !panics && !cuddle.is_on() && !winded.is_on() {
            // Il fredonne : sa sieste attend.
            acting.idle + if hum.is_on() { 0.0 } else { dt }
        } else {
            0.0
        };
    // Il ralentit : on freine, ou on repart dans l'autre sens.
    let braking = velocity.x.abs() > 60.0 && velocity.x.abs() < acting.velocity.x.abs() - 0.01;
    let pushes = velocity.y > 0.0 && velocity.y - acting.velocity.y > PUSH;
    acting.grounded = player.grounded;
    acting.velocity = velocity;

    let mut shown = None;
    // Dans un tuyau, la place qu'il a est celle du bord.
    let away = player.trip.map_or(0.0, |trip| trip.away());
    let position = match player.trip {
        Some(trip) => trip.end(),
        None => transform.translation.truncate(),
    };
    let is_wolf = player.looks_wolf();
    let reached = player.swing.and_then(|swing| swing.reached());
    let hauls = acting.climb(reached, dt);
    let (first, frames, fps) = if let Some(morph) = player.morph {
        if morph.grows {
            (pose::WIN, 4, 7.0)
        } else {
            (pose::HURT, 2, 10.0)
        }
    } else if player.is_losing() {
        (pose::HURT, 2, 10.0)
    } else if player.boost.is_some() {
        (pose::WIN, 4, 9.0)
    } else if let Some(death) = player.death {
        if death.burning {
            shown = Some(effect::FIRE);
            (pose::BURN, 4, 14.0)
        } else {
            shown = Some(effect::STARS);
            (pose::HURT, 2, 8.0)
        }
    } else if let Some(stage) = player.finale.map(|finale| finale.stage) {
        match stage {
            Stage::Leap => (pose::JUMP, 2, 14.0),
            Stage::Hop => (pose::APEX, 2, 8.0),
            Stage::Slide => (pose::WALL, 2, 8.0),
            Stage::Cheer | Stage::Done => (pose::WIN, 4, 8.0),
        }
    } else if player.mount && !player.is_hanging() {
        (pose::SIT, 4, 4.0) // sur le dos du tanuki
    } else if player.is_dashing() {
        (pose::DASH, 2, 20.0)
    } else if let Some(pound) = player.pound {
        if pound < POUND_SPIN {
            (pose::CURL, 1, 1.0)
        } else {
            (pose::DIVE, 2, 16.0)
        }
    } else if let Some(image) = hauls {
        (image, 1, 1.0)
    } else if player.sliding || player.is_hanging() {
        (pose::WALL, 2, 8.0)
    } else if player.gliding {
        (pose::SIT, 4, 14.0)
    } else if !player.grounded && level.swims(transform.translation.truncate()) {
        shown = Some(effect::BUBBLES);
        if pushes && acting.first == pose::SURGE {
            acting.played = 0.0; // une brassee par impulsion
        }
        swimming(acting.first, velocity)
    } else if let Some(flip) = player.flip.filter(|_| !player.grounded) {
        (somersault(flip).0, 1, 1.0)
    } else if !player.grounded {
        if velocity.y > APEX_SPEED {
            (pose::JUMP, 2, 10.0)
        } else if velocity.y > -APEX_SPEED {
            (pose::APEX, 2, 8.0)
        } else {
            (pose::FALL, 2, 10.0)
        }
    } else if away > 0.0 {
        (pose::RUN, pose::RUN_FRAMES, 14.0) // il passe une porte
    } else if acting.landing > 0.0 {
        (pose::LAND, 2, 2.0 / LAND_TIME)
    } else if braking {
        (pose::SKID, 2, 12.0)
    } else if !still {
        shown = panics.then_some(effect::SWEAT);
        // Ses pattes suivent sa vitesse.
        (pose::RUN, pose::RUN_FRAMES, 8.0 + velocity.x.abs() / 18.0)
    } else if panics {
        shown = Some(effect::SWEAT);
        (pose::PANIC, 4, 11.0)
    } else if cuddle.is_on() {
        (pose::STROKE, 4, 6.0)
    } else if acting.teeter > 0.0 {
        (pose::TEETER, 4, 16.0)
    } else if acting.shake > 0.0 {
        (pose::SHAKE, 4, 20.0)
    } else if let Some(image) = winded.image() {
        shown = winded.sweats().then_some(effect::SWEAT);
        (image, 1, 1.0)
    } else if let Some(image) = flurry.image().or(hum.image()) {
        (image, 1, 1.0)
    } else {
        if acting.idle > SLEEP_AFTER {
            shown = Some(effect::SNORE);
        }
        let back = watch.behind(sprite.flip_x);
        let side = if sprite.flip_x { -1.0 } else { 1.0 };
        let props = (PROP_AFTER..SIT_AFTER).contains(&acting.idle)
            && !player.carries
            && player.lifts.is_none()
            && has_wall(&level, position, side, is_wolf);
        let rest = match resting(acting.idle) {
            // Le mur l'abrite aussi du vent.
            _ if props => (pose::PROP, 4, 2.0),
            // Assis, il ne s'en soucie plus.
            _ if flurry.squints() && acting.idle < SIT_AFTER => (pose::BRACE, 4, 9.0),
            rest => rest,
        };
        curious(rest, acting.idle, back)
    };
    let free = if is_wolf && player.death.is_none() && player.finale.is_none() {
        wolf::headroom(&level, position, wolf::SIDES)
    } else {
        f32::INFINITY
    };
    // En sautant sous un bloc, il ne s'abaisse pas : il le cogne.
    acting.low = free < wolf::TALL && (player.grounded || acting.low) && player.morph.is_none();
    let creeping = acting.low && player.grounded && !player.gliding;
    let (first, frames, fps) = match (creeping, still) {
        (false, _) => (first, frames, fps),
        (true, true) => wolf::CROUCH,
        (true, false) => wolf::CREEP,
    };
    let bite = player.bite.filter(|_| is_wolf && player.finale.is_none());
    let image = match bite {
        // Il gobe : la gueule suit son propre temps (voir wolf.rs).
        Some(bite) if player.pound.is_none() && player.death.is_none() => {
            let body = if creeping {
                wolf::Stance::Flat
            } else if still {
                wolf::Stance::Standing
            } else {
                wolf::Stance::Running
            };
            bite.image(body)
        }
        _ => match acting.play(first, frames, fps, dt) {
            // En courant aussi, sans perdre le pas.
            step if first == pose::RUN && acting.shake > 0.0 => step - pose::RUN + pose::SHAKE_RUN,
            step if first == pose::RUN && flurry.squints() => step - pose::RUN + pose::BRACE_RUN,
            image => image,
        },
    };
    (animation.first, animation.frames, animation.fps) = (image, 1, 1.0);
    // Il s'etire et s'ecrase, les pieds toujours au meme endroit.
    let (sheet, cell) = if is_wolf {
        (&art.wolf, wolf::SIZE)
    } else {
        (&art.hero, SIZE)
    };
    if sprite.image != sheet.image {
        sprite.image = sheet.image.clone();
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.layout = sheet.layout.clone();
        }
    }
    let wanted = if acting.low {
        let tall = if creeping { wolf::FLAT } else { wolf::TALL };
        (free / tall).clamp(0.45, 1.0)
    } else {
        1.0
    };
    // Une valeur nulle : sa toute premiere image.
    acting.shrink = if acting.shrink == 0.0 || !is_wolf {
        wanted
    } else {
        acting.shrink + (wanted - acting.shrink) * (1.0 - (-24.0 * dt).exp())
    };
    // Les oreilles du renard n'entrent pas dans le plafond : il se fait petit
    // d'un coup, et se redresse en douceur.
    let tuck = if is_wolf || player.death.is_some() || player.finale.is_some() {
        0.0
    } else {
        let free = wolf::headroom(&level, position, PLAYER_SIZE.x / 2.0 - 1.0);
        1.0 - (free / TALL).clamp(0.7, 1.0)
    };
    acting.tuck = if tuck > acting.tuck {
        tuck
    } else {
        acting.tuck + (tuck - acting.tuck) * (1.0 - (-16.0 * dt).exp())
    };
    acting.swell = if player.boost.is_some() {
        let (tall, sides) = if is_wolf {
            (wolf::TALL, wolf::SIDES)
        } else {
            (TALL, PLAYER_SIZE.x / 2.0)
        };
        player.swell(wolf::headroom(&level, position, sides), tall)
    } else {
        0.0
    };
    let size = acting.shape() * cell.as_vec2() * 2.0 * acting.shrink;
    sprite.custom_size = Some(size);
    // Tout ce qu'il porte s'amincit avec lui.
    let squeeze = player.trip.map_or(0.0, |trip| trip.squeeze());
    let thin = match (is_wolf, wardrobe.is_wide()) {
        (true, wide) => wolf::thin(wide),
        (false, true) => Vec2::new(pipe::INSIDE / WIDE, 1.0),
        (false, false) => Vec2::new(pipe::INSIDE / TAIL, 1.0),
    };
    let far = if is_wolf { 0.5 } else { 0.65 };
    let thin = Vec2::ONE.lerp(thin, squeeze) * (1.0 + (far - 1.0) * away);
    transform.scale = thin.extend(1.0);
    anchor.0.y = FEET / (size.y * thin.y) - 0.5;

    let flipped = sprite.flip_x;
    if player.finale.is_some() {
        sprite.flip(false); // le mat est a sa droite
    } else if player.sliding || player.is_hanging() || cuddle.is_on() {
        sprite.flip(player.facing_left);
    } else if velocity.x.abs() > 1.0 {
        sprite.flip(velocity.x < 0.0);
    } else if still {
        // Colle a un mur, il n'avance pas, mais il se tourne vers lui.
        let side = if player.facing_left { -1.0 } else { 1.0 };
        if has_wall(&level, position, side, false) {
            sprite.flip(player.facing_left);
        }
    }
    let side = if sprite.flip_x { -1.0 } else { 1.0 };
    // Son museau n'entre pas dans les murs : son image recule.
    let mut too_far = match player.finale.map(|finale| finale.stage) {
        // Ni celui du tanuki : ils reculent ensemble.
        None if player.mount && !player.is_hanging() => {
            let gap = wolf::wall_ahead(&level, position, side, player.rampage);
            let muzzle = if is_wolf { wolf::MUZZLE } else { MUZZLE };
            (tanuki::reach(is_wolf).max(muzzle * acting.shrink) - gap).max(0.0)
        }
        Some(Stage::Slide) if !is_wolf => MUZZLE - PLAYER_SIZE.x / 2.0,
        None if !is_wolf && !player.is_hanging() => {
            let gap = wolf::wall_ahead(&level, position, side, false);
            (MUZZLE * (1.0 - acting.tuck) - gap).max(0.0)
        }
        _ if !is_wolf => 0.0,
        Some(Stage::Slide) => wolf::CLAWS - PLAYER_SIZE.x / 2.0,
        Some(_) => 0.0,
        None if player.sliding => wolf::CLAWS - PLAYER_SIZE.x / 2.0,
        None if player.is_hanging() => wolf::CLAWS,
        None => {
            let gap = wolf::wall_ahead(&level, position, side, player.rampage);
            (wolf::MUZZLE * acting.shrink - gap).max(0.0)
        }
    };
    if first == pose::PROP && is_pipe(&level, position, side) {
        // Un tuyau est plus mince que ses cases : sa patte va jusqu'a lui.
        too_far -= STEM;
    }
    acting.retreat(too_far, sprite.flip_x != flipped, dt);
    // Son corps est dessine un pixel derriere le milieu de l'image.
    let ahead = match is_wolf {
        true => 2.0 - acting.back,
        // La corde passe entre ses pattes de devant.
        false if player.is_hanging() => -PAWS,
        false => -acting.back,
    };
    anchor.0.x = -side * ahead * (1.0 - squeeze) / size.x;
    // Le loup est bien plus grand que la boite ou il tourne.
    let spin = player
        .flip
        .filter(|_| (pose::FLIP..pose::FLIP + 4).contains(&first))
        .map(|flip| somersault(flip).1);
    acting.roll = match spin {
        Some(angle) if is_wolf => around(wolf::BELLY, angle),
        _ => Vec2::ZERO,
    };
    anchor.0 -= acting.roll / (size * thin);
    acting.shift = if player.is_hanging() && !is_wolf {
        0.0
    } else {
        -side * acting.back * (1.0 - squeeze)
    };
    // Assis, il est couche contre la pente ; debout, il se penche un peu.
    let steep = if player.gliding { 0.7 } else { 0.25 };
    let lean = if first == pose::PADDLE {
        side * heading(velocity)
    } else {
        -player.downhill * steep
    };
    acting.lean += (lean - acting.lean) * (1.0 - (-18.0 * dt).exp());
    // Les vetements et les effets, ses enfants, penchent avec lui.
    let tilt = match player.death {
        Some(death) if !death.burning => side * death.elapsed * 3.0,
        // Il brandit son bonus bien droit.
        None if player.boost.is_some() => 0.0,
        None if player.mount && !player.is_hanging() => acting.lean,
        None if first == pose::TEETER => acting.sway(),
        None if player.is_dashing() => -side * if is_wolf { 0.08 } else { 0.3 },
        None if spin.is_some() => spin.unwrap_or(0.0),
        // Un tour complet avant de foncer vers le bas.
        None if player.pound.is_some_and(|t| t < POUND_SPIN) => {
            -side * TAU * player.pound.unwrap_or(0.0) / POUND_SPIN
        }
        None if player.is_hanging() => player
            .swing
            .map_or(0.0, |swing| swing.angle + swing.wiggle()),
        _ => acting.lean,
    };
    transform.rotation = Quat::from_rotation_z(tilt);
    let boss = level.boss.as_ref();
    let slow = boss.is_some_and(|boss| boss.is_struck_down());
    sprite.paint(tint(player, time.elapsed_secs(), slow));

    let (mut image, mut place, mut visibility) = effect.into_inner();
    let Some((first, frames, fps)) = shown else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    // Les flammes couvrent tout le loup ; le reste est pres de sa tete.
    let (x, scale) = match (is_wolf, first == effect::FIRE.0) {
        (false, _) => (0.0, 1.35),
        (true, true) => (0.0, 2.0),
        (true, false) => (side * 26.0, 1.5),
    };
    place.translation.x = x + acting.shift;
    place.translation.y = EFFECT_SIZE.y as f32 * scale - FEET;
    place.scale = Vec3::splat(scale);
    image.flip_x = sprite.flip_x;
    if let Some(atlas) = &mut image.texture_atlas {
        atlas.index = first + (time.elapsed_secs() * fps) as usize % frames;
    }
}

/// La trainee de feu bleu du dash : des copies du renard qui s'effacent.
#[derive(Component)]
pub struct Trail {
    age: f32,
}

const TRAIL_TIME: f32 = 0.3;
const TRAIL_EVERY: f32 = 0.025;

pub fn dash_trail(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    dip: Res<Dip>,
    mut wait: Local<f32>,
    hero: Single<(&Player, &Sprite, &Anchor, &Transform), Without<Trail>>,
    mut trails: Query<(Entity, &mut Trail, &mut Sprite)>,
) {
    let dt = step(&time);
    for (entity, mut trail, mut sprite) in &mut trails {
        trail.age += dt;
        let left = 1.0 - trail.age / TRAIL_TIME;
        if left <= 0.0 {
            commands.entity(entity).despawn();
        } else {
            // Du bleu clair au bleu nuit, comme les flammes de la jauge.
            // L'orange ne contient presque pas de bleu : il faut le pousser fort.
            sprite.paint(Color::linear_rgba(0.06, 2.4 * left, 40.0, left.sqrt()));
        }
    }

    let (player, sprite, anchor, transform) = hero.into_inner();
    *wait -= dt;
    if player.is_dashing() && game.status == Status::Playing && *wait <= 0.0 {
        *wait = TRAIL_EVERY;
        let mut place = *transform;
        place.translation.z -= 0.1;
        place.translation.y += dip.seat;
        let sprite = Sprite {
            color: Color::NONE, // colore des l'image suivante
            ..sprite.clone()
        };
        commands.spawn((LevelEntity, Trail { age: 0.0 }, sprite, *anchor, place));
    }
}

fn tint(player: &Player, time: f32, slow: bool) -> Color {
    if let Some(death) = player.death {
        // Il noircit peu a peu dans les flammes.
        let light = if death.burning {
            (1.0 - death.elapsed * 1.3).max(0.25)
        } else {
            1.0
        };
        return Color::srgb(light, light, light);
    }
    if let Some(boost) = player.boost {
        return boost.tint();
    }
    // L'etoile le fait changer de couleur, puis clignoter vers la fin.
    let calm = is_calm();
    let shining = player.star > 1.5 || player.star > 0.0 && blink(player.star, 5.0);
    let color = if shining {
        Color::hsl(time * if calm { 60.0 } else { 500.0 } % 360.0, 1.0, 0.7)
    } else {
        Color::WHITE
    };
    // Clignote tant qu'il est invincible. Pas au ralenti du dernier coup d'un
    // boss : il resterait transparent.
    let hurt = player.morph.is_none() && player.invincible > 0.0 && !slow;
    color.with_alpha(match hurt {
        // Sans flashs, il reste un peu transparent.
        true if calm => 0.55,
        true if !blink(player.invincible, 5.0) => 0.3,
        _ => 1.0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une patte sur un vrai mur, des deux cotes ; pas sur le bord de l'ecran, ni
    /// de loin, et le loup pas sur un muret.
    #[test]
    fn he_leans_on_walls_he_touches() {
        let mut file = crate::level::LevelFile::blank("Essai".into());
        for cell in [(10, 2), (20, 2), (20, 3)] {
            file.paint(IVec2::from(cell), '#').unwrap();
        }
        let level = Level::new(&file);
        let half = PLAYER_SIZE.x / 2.0;
        let at = |x: f32| Vec2::new(x, 2.0 * TILE + PLAYER_SIZE.y / 2.0);
        let (left, right) = (at(20.0 * TILE - half), at(21.0 * TILE + half));
        for is_wolf in [false, true] {
            assert!(has_wall(&level, left, 1.0, is_wolf));
            assert!(has_wall(&level, right, -1.0, is_wolf));
            assert!(!has_wall(&level, left, -1.0, is_wolf));
            assert!(!has_wall(&level, left - Vec2::X * 10.0, 1.0, is_wolf));
            assert!(!has_wall(&level, at(half), -1.0, is_wolf));
            let low = at(10.0 * TILE - half);
            assert_eq!(has_wall(&level, low, 1.0, is_wolf), !is_wolf);
        }
    }

    /// Il saute, retombe, et reprend sa forme.
    #[test]
    fn jumps_stretch_and_landings_squash() {
        const DT: f32 = 1.0 / 60.0;
        let mut acting = Acting {
            grounded: true,
            ..default()
        };
        let mut player = Player::default();
        acting.deform(&player, Vec2::new(0.0, 600.0), DT);
        assert!(acting.shape().y > 1.1 && acting.shape().x < 0.9);
        (acting.grounded, acting.velocity.y) = (false, -600.0);
        player.grounded = true;
        acting.deform(&player, Vec2::ZERO, DT);
        assert!(acting.shape().y < 0.9 && acting.shape().x > 1.1);
        (acting.grounded, acting.velocity.y) = (true, 0.0);
        for _ in 0..60 {
            acting.deform(&player, Vec2::ZERO, DT);
        }
        assert!((acting.shape() - Vec2::ONE).length() < 0.01);
    }

    /// Le vide est du bon cote, au bord seulement, et une marche n'effraie pas.
    #[test]
    fn it_knows_when_it_stands_on_the_brink() {
        // Une colonne de quatre blocs, avec une marche a sa gauche.
        let mut tiles = vec![".".repeat(12); 9];
        let rows = [
            "....##......",
            "...###......",
            "...###......",
            "P..###......",
        ];
        tiles.extend(rows.map(String::from));
        tiles.extend(vec!["#".repeat(12); 2]);
        let json = serde_json::json!({ "name": "test", "tiles": tiles }).to_string();
        let level = Level::new(&serde_json::from_str(&json).unwrap());
        let at = |x: f32| brink(&level, Vec2::new(x, 6.0 * TILE + PLAYER_SIZE.y / 2.0), 0.0);
        assert_eq!(at(6.0 * TILE), Some(1.0));
        assert_eq!(at(6.0 * TILE + 9.0), Some(1.0));
        assert_eq!(at(6.0 * TILE - 8.0), None);
        assert_eq!(at(5.0 * TILE), None);
        assert_eq!(at(4.0 * TILE), None); // la marche
    }

    /// Une seule fois par atterrissage, et plus rien des qu'il repart.
    #[test]
    fn it_catches_its_balance_once() {
        const DT: f32 = 1.0 / 60.0;
        let edge = || Some(1.0);
        let mut acting = Acting::default();
        acting.balance(false, true, edge, DT); // il marche jusqu'au bord
        assert!(acting.teeter <= 0.0);
        acting.balance(true, false, edge, DT); // il atterrit en courant
        assert!(acting.teeter <= 0.0);
        acting.balance(false, true, edge, DT); // puis s'arrete
        assert!(acting.teeter > 0.0 && acting.sway() < 0.0);
        let frames = (0..120).filter(|_| {
            acting.balance(false, true, edge, DT);
            acting.teeter > 0.0
        });
        assert!((40..45).contains(&frames.count()));
        acting.balance(true, true, edge, DT);
        acting.balance(false, false, edge, DT);
        assert!(acting.teeter == 0.0);
        acting.balance(true, true, || None, DT); // loin du bord
        assert!(acting.teeter <= 0.0);
    }

    /// Il ne s'ebroue qu'une fois, et seulement de retour sur la terre ferme.
    #[test]
    fn it_shakes_its_ears_once_out_of_the_water() {
        const DT: f32 = 1.0 / 60.0;
        let mut acting = Acting::default();
        assert!(!acting.dry(false, true, DT) && acting.shake == 0.0);
        acting.dry(true, true, DT); // au fond de l'eau
        assert!(acting.shake == 0.0);
        acting.dry(false, false, DT); // il saute hors de l'eau
        assert!(acting.wet && acting.shake == 0.0);
        let sprays = (0..120).filter(|_| acting.dry(false, true, DT)).count();
        assert_eq!(sprays, 4);
        assert!(!acting.wet && acting.shake == 0.0);
    }

    /// Devant un mur, il recule d'un coup ; s'il se retourne, son image part
    /// de la ou elle etait.
    #[test]
    fn it_steps_back_from_walls_smoothly() {
        const DT: f32 = 1.0 / 60.0;
        let mut acting = Acting::default();
        acting.retreat(37.0, false, DT);
        assert_eq!(acting.back, 37.0);
        acting.retreat(0.0, true, DT);
        assert!((-37.0..-25.0).contains(&acting.back), "{}", acting.back);
        (0..60).for_each(|_| acting.retreat(0.0, false, DT));
        assert!(acting.back.abs() < 0.1);
    }

    /// Les pattes suivent la corde : les quatre images dans l'ordre en montant,
    /// a l'envers en descendant, puis la pose accrochee quand il s'arrete.
    #[test]
    fn paws_follow_the_rope() {
        const DT: f32 = 1.0 / 60.0;
        let mut acting = Acting::default();
        let mut see = |reached: Option<f32>| acting.climb(reached, DT);
        assert_eq!(see(Some(4.0)), None, "il vient de l'attraper");
        let mut images = |steps: [f32; 5]| steps.map(|at| see(Some(at)).unwrap() - pose::CLIMB);
        let up = images([3.9, 3.4, 2.9, 2.4, 1.9]);
        assert_eq!(up, [0, 1, 2, 3, 0]);
        assert_eq!(images([2.4, 2.9, 3.4, 3.9, 4.4]), [3, 2, 1, 0, 3]);
        assert!(see(Some(4.4)).is_some());
        assert_eq!((0..10).filter_map(|_| see(Some(4.4))).count(), 6);
        assert_eq!(see(None), None);
    }

    /// Il s'allonge pour avancer, pousse pour monter, se laisse couler, et
    /// n'hesite pas entre deux nages.
    #[test]
    fn each_way_of_swimming_has_its_own_pose() {
        let at = |before, x, y| swimming(before, Vec2::new(x, y)).0;
        for side in [-1.0, 1.0] {
            assert_eq!(at(pose::SWIM, side * 190.0, 270.0), pose::PADDLE);
            assert_eq!(at(pose::SINK, side * 190.0, -160.0), pose::PADDLE);
            assert_eq!(at(pose::PADDLE, side * 50.0, -160.0), pose::PADDLE);
            assert_eq!(at(pose::SINK, side * 50.0, -160.0), pose::SINK);
        }
        assert_eq!(at(pose::SINK, 0.0, 270.0), pose::SURGE);
        assert_eq!(at(pose::SURGE, 0.0, 0.0), pose::SWIM);
        assert_eq!(at(pose::SWIM, 0.0, -160.0), pose::SINK);
        assert!(heading(Vec2::new(190.0, 270.0)) > 0.3);
        assert!(heading(Vec2::new(190.0, -160.0)) < -0.2);
    }

    /// La poussee ne se joue qu'une fois : il file ensuite sur son elan.
    #[test]
    fn a_push_upwards_ends_in_a_glide() {
        let mut acting = Acting::default();
        let (first, frames, fps) = swimming(0, Vec2::Y * 270.0);
        let images: Vec<_> = (0..60)
            .map(|_| acting.play(first, frames, fps, 1.0 / 60.0) - first)
            .collect();
        assert_eq!((images[0], images[59]), (0, 5));
        assert!(images.is_sorted());
    }

    /// Un tour complet, toujours dans le meme sens, vers la ou il va ; et son
    /// ventre reste a sa place.
    #[test]
    fn a_somersault_is_one_full_turn_around_his_belly() {
        for side in [-1.0, 1.0] {
            let at = |part: f32| {
                somersault(Flip {
                    age: part * crate::player::FLIP_TIME,
                    side,
                })
            };
            let turns: Vec<_> = (0..=20).map(|i| at(i as f32 / 20.0)).collect();
            assert!(
                turns
                    .windows(2)
                    .all(|two| (two[1].1 - two[0].1) * side < 0.0)
            );
            assert!(turns.windows(2).all(|two| two[1].0 >= two[0].0));
            assert!((turns[20].1 + side * TAU).abs() < 0.001);
            for (_, angle) in turns {
                let place = wolf::BELLY + around(wolf::BELLY, angle);
                let seen = Vec2::from_angle(angle).rotate(place);
                assert!(seen.distance(wolf::BELLY) < 0.01);
            }
        }
    }

    /// Une image par pose, pour le renard comme pour ses vetements.
    #[test]
    fn sheets_match_the_poses() {
        let width = |file: &str| {
            let bytes = std::fs::read(format!("assets/{file}")).unwrap();
            // La largeur d'un PNG est ecrite aux octets 16 a 19.
            u32::from_be_bytes(bytes[16..20].try_into().unwrap()) as usize
        };
        assert_eq!(width("hero.png"), pose::COUNT * SIZE.x as usize);
        assert_eq!(width("effects.png"), effect::COUNT * 18);
        assert_eq!(width("pets.png"), crate::pet::FRAMES * 18);
    }
}
