//! Les boss : comportement, tirs, coups recus, et leur affichage.
//!
//! `Boss` ne depend que de ses arguments, comme `advance` : un joueur
//! automatique verifie que chaque combat peut etre gagne.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    achievements::Feat,
    camera::{SHAKE_TIME, Shake},
    difficulty::Difficulty,
    game::{Game, STOMP_BOUNCE, Status},
    item::{Item, spawn_item},
    lang::tr,
    level::{Level, LevelEntity},
    menu::AppState,
    particles::smoke,
    physics::{TILE, overlaps, step},
    player::{PLAYER_SIZE, Player},
    smash::{break_apart, raise_dust},
    sound::Sfx,
    title::OnTitle,
    ui::{MEDIUM, SMALL, UiArt, framed, label},
};

/// Gemmes laissees par un boss battu.
pub const BOSS_GEMS: u32 = 6;

/// Ecrit dans le fichier du niveau.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Scarab,
    Queen,
    Jelly,
    Kuro,
    Captain,
}

/// Une facon d'attaquer, et donc un point faible quand il est sonne.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    /// Fonce jusqu'au mur et s'y cogne : on lui saute dessus.
    Charge,
    /// Tire en volant, puis pique vers le heros : on le touche avec le dash.
    Fly,
    /// Bondit et fait trembler le sol : on l'ecrase par le haut.
    Leap,
    /// Tire une salve depuis un coin, puis son canon surchauffe : on lui saute
    /// dessus.
    Barrage,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mood {
    /// Attend le heros.
    Asleep,
    Intro,
    Idle,
    /// Annonce son attaque.
    Warn,
    Attack,
    Stunned,
    Hurt,
    Dying,
    Gone,
}

const INTRO: f32 = 1.5;
const HURT: f32 = 1.0;
const DYING: f32 = 1.8;
/// Duree de son recul apres un tir.
const RECOIL: f32 = 0.3;
const LEAP_TIME: f32 = 0.95;
const LEAP_GRAVITY: f32 = 1500.0;
/// Hauteur du vol au-dessus du sol.
const FLIGHT: f32 = 225.0;

#[derive(Clone, Copy, PartialEq)]
pub enum ShotKind {
    Sting,
    Wave,
    Rock,
    Fire,
    /// Boulet qui file au ras du pont, ou a hauteur de saut.
    Ball,
    /// Boulet enflamme qui tombe du ciel.
    Shell,
}

#[derive(Clone, Copy)]
pub struct Shot {
    kind: ShotKind,
    position: Vec2,
    velocity: Vec2,
}

impl Shot {
    fn size(self) -> Vec2 {
        match self.kind {
            ShotKind::Sting => Vec2::new(14.0, 10.0),
            ShotKind::Wave => Vec2::new(16.0, 20.0),
            ShotKind::Rock => Vec2::splat(20.0),
            ShotKind::Fire => Vec2::splat(14.0),
            ShotKind::Ball | ShotKind::Shell => Vec2::splat(18.0),
        }
    }

    fn falls(self) -> bool {
        matches!(self.kind, ShotKind::Rock | ShotKind::Shell)
    }

    /// Sa case dans boss_shots.png, ou l'etoile et la grille sont au milieu.
    fn image(self) -> usize {
        match self.kind {
            ShotKind::Ball => BARS + 1,
            ShotKind::Shell => BARS + 2,
            kind => kind as usize,
        }
    }
}

/// Ce que le heros est en train de faire en touchant le boss.
#[derive(Clone, Copy, Default)]
pub struct Blow {
    pub dash: bool,
    pub pound: bool,
}

/// Ce qui se passe quand ils se touchent.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Touch {
    /// Le boss perd un point de vie.
    Hit,
    /// Le heros rebondit sans lui faire mal.
    Bounce,
    /// Le heros est blesse.
    Hurt,
}

/// Ce que le jeu doit montrer apres un pas de temps.
#[derive(Default)]
pub struct Cue {
    slam: bool,
    shoot: bool,
    /// Un coup de canon part d'ici.
    cannon: Option<Vec2>,
    /// Il vient de disparaitre.
    beaten: bool,
}

#[derive(Clone)]
pub struct Boss {
    pub kind: Kind,
    /// L'interieur de l'arene : gauche, droite, et le sol.
    left: f32,
    right: f32,
    floor: f32,
    home: Vec2,
    pub position: Vec2,
    velocity: Vec2,
    facing_left: bool,
    hp: u32,
    max_hp: u32,
    /// Sa vitesse, selon la difficulte.
    pace: f32,
    state: Mood,
    clock: f32,
    aim: Vec2,
    /// Nombre d'attaques deja faites.
    attacks: u32,
    shots: Vec<Shot>,
    /// Le temps depuis son dernier tir, et sa place : pour l'affichage.
    fired: (f32, Vec2),
    /// Le heros l'a frappe de la mauvaise facon : on lui donne l'indice.
    puzzling: bool,
}

impl Boss {
    pub fn new(kind: Kind, left: f32, right: f32, floor: f32, x: f32) -> Self {
        let home = Vec2::new(x, floor + size(kind).y / 2.0);
        Self {
            kind,
            left,
            right,
            floor,
            home,
            position: home,
            velocity: Vec2::ZERO,
            facing_left: true,
            hp: max_hp(kind),
            max_hp: max_hp(kind),
            pace: 1.0,
            state: Mood::Asleep,
            clock: 0.0,
            aim: home,
            attacks: 0,
            shots: Vec::new(),
            fired: (RECOIL, home),
            puzzling: false,
        }
    }

    /// Avant le combat.
    pub fn adapt(&mut self, difficulty: Difficulty) {
        self.max_hp = difficulty.boss_hp(max_hp(self.kind));
        self.hp = self.max_hp;
        self.pace = difficulty.pace();
    }

    /// Le combat est en cours : les grilles sont fermees.
    pub fn is_fighting(&self) -> bool {
        !matches!(self.state, Mood::Asleep | Mood::Gone)
    }

    pub fn is_beaten(&self) -> bool {
        self.state == Mood::Gone
    }

    /// La grille d'entree : l'ecran qui avance seul s'arrete la.
    pub fn entrance(&self) -> f32 {
        self.left - TILE
    }

    pub fn center(&self) -> f32 {
        (self.left + self.right) / 2.0
    }

    /// Devant la grille d'entree (voir debug.rs).
    pub fn doorstep(&self) -> Vec2 {
        Vec2::new(self.left - 3.0 * TILE, self.floor + PLAYER_SIZE.y / 2.0)
    }

    /// Battu d'un coup. S'il dort, il disparait sans combattre.
    pub fn give_up(&mut self) {
        self.shots.clear();
        match self.state {
            Mood::Dying | Mood::Gone => {}
            Mood::Asleep => self.enter(Mood::Gone),
            _ => self.enter(Mood::Dying),
        }
    }

    /// Ses points de vie et son humeur, pour les infos de debug.
    pub fn status(&self) -> String {
        format!("{}/{} {:?}", self.hp, self.max_hp, self.state)
    }

    /// Les zones qui blessent : lui, puis ses tirs.
    pub fn areas(&self) -> Vec<(Vec2, Vec2)> {
        let there = !matches!(self.state, Mood::Dying | Mood::Gone);
        let body = there.then(|| (self.position, size(self.kind)));
        let shots = self.shots.iter().map(|shot| (shot.position, shot.size()));
        body.into_iter().chain(shots).collect()
    }

    /// Largeur de l'arene, sans les grilles.
    pub fn width(&self) -> f32 {
        self.right - self.left
    }

    /// Kuro change de style tous les deux coups.
    fn style(&self) -> Style {
        match self.kind {
            Kind::Scarab => Style::Charge,
            Kind::Queen => Style::Fly,
            Kind::Jelly => Style::Leap,
            Kind::Kuro => match self.hp {
                5.. => Style::Charge,
                3..5 => Style::Leap,
                _ => Style::Fly,
            },
            // Au milieu du combat, il charge une fois avec son crochet.
            Kind::Captain if self.hp == 3 => Style::Charge,
            Kind::Captain => Style::Barrage,
        }
    }

    /// De 0 (en pleine forme) a presque 1.
    fn rage(&self) -> f32 {
        1.0 - self.hp as f32 / self.max_hp as f32
    }

    fn enter(&mut self, state: Mood) {
        self.state = state;
        self.clock = 0.0;
    }

    /// Le heros est mort ou reparti : il se rendort, mais garde ses blessures.
    fn reset(&mut self) {
        self.position = self.home;
        self.velocity = Vec2::ZERO;
        self.facing_left = true;
        self.shots.clear();
        self.enter(Mood::Asleep);
    }

    pub fn act(&mut self, hero: Vec2, dt: f32) -> Cue {
        let dt = dt * self.pace;
        let mut cue = Cue::default();
        let old_clock = self.clock;
        self.clock += dt;
        self.fired.0 += dt;
        let crossed = |moment: f32| (old_clock..old_clock + dt).contains(&moment);
        self.move_shots(dt);

        let half = size(self.kind) / 2.0;
        let ground = self.floor + half.y;
        let rage = self.rage();
        let kuro = self.kind == Kind::Kuro;
        match self.state {
            Mood::Asleep => {
                // Les grilles se ferment quand il est bien entre.
                // Au-dela de l'arene, il est dans la cale (voir dark.rs).
                if hero.x > self.left + TILE && hero.x < self.right {
                    self.enter(Mood::Intro);
                    cue.slam = true;
                }
            }
            Mood::Intro => {
                if self.clock > INTRO {
                    self.enter(Mood::Idle);
                }
            }
            Mood::Idle => {
                self.facing_left = hero.x < self.position.x;
                let mut target = Vec2::new(self.position.x, ground);
                let (mut pull, mut rest) = (6.0, 0.7 - 0.25 * rage);
                match self.style() {
                    Style::Charge => {
                        let side = if self.facing_left { -1.0 } else { 1.0 };
                        target.x += side * 45.0 * dt * 60.0 / pull;
                        rest = 1.2 - 0.4 * rage;
                        if kuro && crossed(0.4) {
                            self.shoot_at(hero, 1, ShotKind::Fire, 230.0);
                            cue.shoot = true;
                        }
                    }
                    Style::Leap => {}
                    Style::Barrage => {
                        // Il bondit par-dessus le heros, vers le coin oppose.
                        if old_clock == 0.0 {
                            let corner = if hero.x < self.center() {
                                self.right - half.x
                            } else {
                                self.left + half.x
                            };
                            let gap = corner - self.position.x;
                            let up = if gap.abs() > TILE { 1.0 } else { 0.0 };
                            self.velocity =
                                Vec2::new(gap, up * LEAP_GRAVITY / 2.0 * LEAP_TIME.powi(2))
                                    / LEAP_TIME;
                        }
                        self.velocity.y -= LEAP_GRAVITY * dt;
                        target = self.position + self.velocity * dt;
                        if target.y <= ground {
                            target.y = ground;
                            self.velocity = Vec2::ZERO;
                        }
                        (pull, rest) = (1.0 / dt, LEAP_TIME + 0.3);
                    }
                    Style::Fly => {
                        let wave = 12.0 * (self.clock * 4.0).sin();
                        target = Vec2::new(hero.x, self.floor + FLIGHT + wave);
                        (pull, rest) = (1.8, 2.7);
                        let volleys: &[f32] = if rage > 0.5 {
                            &[0.8, 1.5, 2.2]
                        } else {
                            &[1.0, 1.9]
                        };
                        if volleys.iter().any(|&moment| crossed(moment)) {
                            let (kind, speed) = if kuro {
                                (ShotKind::Fire, 240.0)
                            } else {
                                (ShotKind::Sting, 215.0)
                            };
                            self.shoot_at(hero, 3, kind, speed);
                            cue.shoot = true;
                        }
                    }
                }
                self.position += (target - self.position) * (pull * dt).min(1.0);
                if self.clock > rest {
                    self.enter(Mood::Warn);
                    self.aim = hero;
                }
            }
            Mood::Warn => {
                let (length, velocity) = match self.style() {
                    Style::Charge => {
                        let side = if self.facing_left { -1.0 } else { 1.0 };
                        let speed = if kuro { 440.0 } else { 330.0 + 90.0 * rage };
                        (if kuro { 0.55 } else { 0.7 }, Vec2::X * side * speed)
                    }
                    Style::Fly => {
                        let target = Vec2::new(self.aim.x, ground);
                        let way = (target - self.position).normalize_or(Vec2::NEG_Y);
                        (0.6, way * if kuro { 460.0 } else { 400.0 })
                    }
                    Style::Leap => {
                        let gap =
                            hero.x.clamp(self.left + half.x, self.right - half.x) - self.position.x;
                        let up = LEAP_GRAVITY * LEAP_TIME / 2.0;
                        (0.45, Vec2::new(gap / LEAP_TIME, up))
                    }
                    Style::Barrage => (0.6, Vec2::ZERO),
                };
                if self.clock > length {
                    self.velocity = velocity;
                    self.attacks += 1;
                    self.enter(Mood::Attack);
                }
            }
            Mood::Attack if self.style() == Style::Barrage => {
                // Un boulet haut de temps en temps : la, il ne faut pas sauter.
                let count = if rage > 0.5 { 5 } else { 4 };
                let pause = 1.05 - 0.25 * rage;
                for i in 0..count {
                    if crossed(0.1 + i as f32 * pause) {
                        let high = (i + self.attacks) % 3 == 0;
                        cue.cannon = Some(self.fire(high, 240.0 + 50.0 * rage));
                        if rage > 0.5 && i % 2 == 1 {
                            self.drop(ShotKind::Shell, hero.x);
                        }
                    }
                }
                if self.clock > count as f32 * pause {
                    self.enter(Mood::Stunned);
                }
            }
            Mood::Attack => {
                let style = self.style();
                if style == Style::Leap {
                    self.velocity.y -= LEAP_GRAVITY * dt;
                }
                self.position += self.velocity * dt;
                let wall =
                    self.position.x <= self.left + half.x || self.position.x >= self.right - half.x;
                let landed = self.velocity.y < 0.0 && self.position.y <= ground;
                if (style == Style::Charge && wall) || landed {
                    cue.slam = true;
                    self.velocity = Vec2::ZERO;
                    self.position.y = ground;
                    self.enter(Mood::Stunned);
                    match style {
                        // Le choc fait tomber des pierres du plafond.
                        Style::Charge if rage > 0.5 || kuro => {
                            for shift in [-95.0, 0.0, 95.0] {
                                self.drop(ShotKind::Rock, hero.x + shift);
                            }
                        }
                        Style::Leap => {
                            for side in [-1.0, 1.0] {
                                self.shots.push(Shot {
                                    kind: ShotKind::Wave,
                                    position: Vec2::new(
                                        self.position.x + side * half.x,
                                        self.floor + 10.0,
                                    ),
                                    velocity: Vec2::X * side * (200.0 + 60.0 * rage),
                                });
                            }
                            // Blesse, il enchaine deux bonds.
                            if rage > 0.4 && self.attacks % 2 == 1 {
                                self.enter(Mood::Warn);
                            }
                        }
                        _ => {}
                    }
                }
            }
            Mood::Stunned => {
                let length = match (self.style(), kuro) {
                    (Style::Charge | Style::Fly, false) => 2.8,
                    (Style::Charge | Style::Fly, true) => 2.1,
                    (Style::Leap, _) => 1.6,
                    // Le temps de traverser l'arene.
                    (Style::Barrage, _) => 3.4,
                };
                if self.clock > length {
                    self.enter(Mood::Idle);
                }
            }
            Mood::Hurt => {
                if self.clock > HURT {
                    self.enter(Mood::Idle);
                }
            }
            Mood::Dying => {
                cue.slam = crossed(0.4) || crossed(0.8) || crossed(1.2);
                if self.clock > DYING {
                    self.enter(Mood::Gone);
                    cue.beaten = true;
                }
            }
            Mood::Gone => {}
        }
        self.position.x = self
            .position
            .x
            .clamp(self.left + half.x, self.right - half.x);
        cue
    }

    /// Tombe du haut de l'arene.
    fn drop(&mut self, kind: ShotKind, x: f32) {
        self.shots.push(Shot {
            kind,
            position: Vec2::new(x, self.floor + 400.0),
            velocity: Vec2::ZERO,
        });
    }

    /// Un boulet a l'horizontale. Donne la place de la fumee.
    fn fire(&mut self, high: bool, speed: f32) -> Vec2 {
        let side = if self.facing_left { -1.0 } else { 1.0 };
        let height = if high { 62.0 } else { 15.0 };
        let muzzle = Vec2::new(self.position.x + side * 34.0, self.floor + height);
        self.fired = (0.0, muzzle);
        self.shots.push(Shot {
            kind: ShotKind::Ball,
            position: muzzle,
            velocity: Vec2::X * side * speed,
        });
        muzzle
    }

    /// Un eventail de tirs vers le heros.
    fn shoot_at(&mut self, hero: Vec2, count: i32, kind: ShotKind, speed: f32) {
        self.fired = (0.0, self.position);
        let way = (hero - self.position).normalize_or(Vec2::NEG_Y);
        for i in 0..count {
            let angle = (i as f32 - (count - 1) as f32 / 2.0) * 0.38;
            self.shots.push(Shot {
                kind,
                position: self.position,
                velocity: Vec2::from_angle(angle).rotate(way) * speed,
            });
        }
    }

    fn move_shots(&mut self, dt: f32) {
        for shot in &mut self.shots {
            if shot.falls() {
                shot.velocity.y -= 480.0 * dt;
            }
            shot.position += shot.velocity * dt;
        }
        let (left, right, floor) = (self.left, self.right, self.floor);
        self.shots.retain(|shot| {
            (left..right).contains(&shot.position.x) && shot.position.y > floor + 4.0
        });
    }

    /// Arrete-t-il ce projectile ? Rien d'autre ne lui arrive.
    pub fn blocks(&self, place: Vec2, reach: Vec2) -> bool {
        !matches!(self.state, Mood::Dying | Mood::Gone)
            && overlaps(place, reach, self.position, size(self.kind))
    }

    /// Le contact avec le heros, tirs compris. Un coup reussi est compte.
    pub fn touch(&mut self, hero: Vec2, velocity: Vec2, blow: Blow) -> Option<Touch> {
        if matches!(self.state, Mood::Dying | Mood::Gone) {
            return None;
        }
        let body = size(self.kind);
        let harmless = matches!(self.state, Mood::Asleep | Mood::Intro | Mood::Hurt);
        if !harmless && overlaps(hero, PLAYER_SIZE, self.position, body) {
            let above = velocity.y < 0.0 && hero.y > self.position.y + body.y * 0.25;
            let stunned = self.state == Mood::Stunned;
            let right_blow = match self.style() {
                Style::Charge | Style::Barrage => above,
                // Kuro vient de changer de style : lui sauter dessus marche encore.
                Style::Fly => blow.dash || (above && self.kind == Kind::Kuro),
                Style::Leap => blow.pound && above,
            };
            if stunned && right_blow {
                self.hp -= 1;
                self.shots.clear();
                self.attacks = 0;
                self.enter(if self.hp == 0 {
                    Mood::Dying
                } else {
                    Mood::Hurt
                });
                return Some(Touch::Hit);
            }
            if above {
                self.puzzling |= stunned;
                return Some(Touch::Bounce);
            }
            if !stunned {
                return Some(Touch::Hurt);
            }
        }
        self.shots
            .iter()
            .any(|shot| overlaps(hero, PLAYER_SIZE, shot.position, shot.size()))
            .then_some(Touch::Hurt)
    }

    /// Applique le contact au heros : rebond, attaque arretee. Vrai s'il est
    /// blesse.
    pub fn strike(&mut self, hero: Vec2, velocity: &mut Vec2, player: &mut Player) -> bool {
        let blow = Blow {
            dash: player.is_dashing(),
            pound: player.pound.is_some(),
        };
        match self.touch(hero, *velocity, blow) {
            None => false,
            Some(Touch::Hurt) => !player.is_safe(),
            Some(touch) => {
                // Le geant de gelee renvoie tres haut : de quoi l'ecraser.
                velocity.y = match (touch, self.style()) {
                    (Touch::Hit, _) => 520.0,
                    (_, Style::Leap) => 620.0,
                    _ => STOMP_BOUNCE,
                };
                player.pound = None;
                if touch == Touch::Hit {
                    player.invincible = player.invincible.max(HURT);
                }
                false
            }
        }
    }

    /// Ce qu'il faut pour le dash : une flamme, du cote oppose au heros.
    fn flame_place(&self, hero: Vec2) -> Option<Vec2> {
        let wanted = self.is_fighting() && self.style() == Style::Fly;
        let width = self.right - self.left;
        let part = if hero.x < self.center() { 0.75 } else { 0.25 };
        wanted.then(|| Vec2::new(self.left + width * part, self.floor + TILE / 2.0))
    }

    fn name(&self) -> &'static str {
        match self.kind {
            Kind::Scarab => tr("Le Roi Scarabée", "The Scarab King"),
            Kind::Queen => tr("La Reine des abeilles", "The Queen Bee"),
            Kind::Jelly => tr("Le Géant de gelée", "The Jelly Giant"),
            Kind::Kuro => tr("Kuro, le renard noir", "Kuro, the Black Fox"),
            Kind::Captain => tr("Le capitaine Croc-Salé", "Captain Saltfang"),
        }
    }

    fn hint(&self) -> &'static str {
        match self.style() {
            Style::Charge => tr(
                "Sonné contre le mur ? Saute-lui sur la tête !",
                "Dazed against the wall? Jump on its head!",
            ),
            Style::Fly if self.kind == Kind::Kuro => tr(
                "Sonné au sol ? Saute-lui dessus, ou fonce avec le dash !",
                "Dazed on the ground? Jump on him, or dash right in!",
            ),
            Style::Fly => tr(
                "Sonné au sol ? Fonce dessus avec le dash !",
                "Dazed on the ground? Dash right into it!",
            ),
            Style::Barrage => tr(
                "Son canon fume ? Saute-lui sur la tête !",
                "Is his cannon smoking? Jump on his head!",
            ),
            Style::Leap => tr(
                "Sonné après son bond ? Attaque vers le bas !",
                "Dazed after its leap? Ground pound it!",
            ),
        }
    }
}

fn max_hp(kind: Kind) -> u32 {
    match kind {
        Kind::Scarab | Kind::Queen => 3,
        Kind::Jelly => 4,
        Kind::Captain => 5,
        Kind::Kuro => 6,
    }
}

/// La zone qui touche, un peu plus petite que le dessin.
fn size(kind: Kind) -> Vec2 {
    match kind {
        Kind::Scarab => Vec2::new(80.0, 58.0),
        Kind::Queen => Vec2::new(62.0, 62.0),
        Kind::Jelly => Vec2::new(72.0, 60.0),
        Kind::Kuro => Vec2::new(62.0, 60.0),
        Kind::Captain => Vec2::new(56.0, 66.0),
    }
}

// --- Affichage ---

/// Taille d'une image de bosses.png, affichee deux fois plus grande.
const IMAGE: u32 = 48;
/// Les images par boss, une ligne chacun : voir `pose`.
const POSES: usize = 24;

/// Meme ordre que POSES dans generate_bosses.py.
mod pose {
    pub const MOVE: usize = 0; // huit images
    pub const WARN: usize = 8; // quatre images
    pub const ATTACK: usize = 12; // quatre images : deux en montant, deux en retombant
    pub const DAZED: usize = 16; // quatre images
    pub const OUCH: usize = 20; // deux images
    pub const ROAR: usize = 22; // deux images : il crie, ou tire
}
/// L'etoile et la grille dans boss_shots.png. Voir `Shot::image`.
const STAR: usize = 4;
const BARS: usize = 5;
/// Les tirs et les etoiles sont des sprites reutilises.
const SHOTS: usize = 16;
const STARS: usize = 3;
/// L'eclair du canon, dans boss_shots.png : deux images.
const FLASH: usize = BARS + 3;

#[derive(Resource)]
pub struct BossArt {
    bosses: Handle<Image>,
    boss_layout: Handle<TextureAtlasLayout>,
    shots: Handle<Image>,
    shot_layout: Handle<TextureAtlasLayout>,
}

impl FromWorld for BossArt {
    fn from_world(world: &mut World) -> Self {
        let mut layouts = world.resource_mut::<Assets<TextureAtlasLayout>>();
        let mut grid = |side: u32, count: u32, rows: u32| {
            layouts.add(TextureAtlasLayout::from_grid(
                UVec2::splat(side),
                count,
                rows,
                Some(UVec2::splat(2)),
                Some(UVec2::splat(1)),
            ))
        };
        let boss_layout = grid(IMAGE, POSES as u32, Kind::Captain as u32 + 1);
        let shot_layout = grid(16, FLASH as u32 + 2, 1);
        let assets = world.resource::<AssetServer>();
        Self {
            bosses: assets.load("bosses.png"),
            boss_layout,
            shots: assets.load("boss_shots.png"),
            shot_layout,
        }
    }
}

impl BossArt {
    /// Son portrait, pour l'editeur.
    pub fn portrait(&self, kind: Kind) -> Sprite {
        let atlas = TextureAtlas {
            layout: self.boss_layout.clone(),
            index: kind as usize * POSES + pose::MOVE,
        };
        Sprite::from_atlas_image(self.bosses.clone(), atlas)
    }

    fn small(&self, index: usize) -> Sprite {
        let atlas = TextureAtlas {
            layout: self.shot_layout.clone(),
            index,
        };
        Sprite {
            custom_size: Some(Vec2::splat(TILE)),
            ..Sprite::from_atlas_image(self.shots.clone(), atlas)
        }
    }
}

#[derive(Component)]
struct BossSprite;

/// Un tir, ou une etoile a partir de `SHOTS`, puis l'eclair du canon.
#[derive(Component)]
struct ShotSprite(usize);

/// Une case d'une grille ; vrai pour celle de sortie.
#[derive(Component)]
struct Gate(bool);

/// La barre de vie, en bas de l'ecran.
#[derive(Component)]
struct BossBar;

#[derive(Component)]
struct BossName;

#[derive(Component)]
struct BossHint;

#[derive(Component)]
struct Pip(u32);

/// Le nombre d'essais rates : au deuxieme, on donne un indice (ou des qu'il
/// frappe de la mauvaise facon : voir `Boss::puzzling`).
#[derive(Resource, Default)]
pub struct Tries(u32);

pub struct BossPlugin;

impl Plugin for BossPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BossArt>()
            .init_resource::<Tries>()
            .add_systems(Startup, spawn_bar)
            .add_systems(
                PostUpdate,
                (
                    // A l'accueil, tout le niveau reste cache (voir title.rs).
                    (show_boss, show_shots, show_gates).run_if(resource_equals(OnTitle(false))),
                    show_bar,
                ),
            );
    }
}

/// Appele par `spawn_level`. `gates` : les cases des grilles.
pub fn spawn_boss(commands: &mut Commands, art: &BossArt, gates: &[(Vec2, bool)]) {
    commands.insert_resource(Tries::default());
    let atlas = TextureAtlas {
        layout: art.boss_layout.clone(),
        index: 0,
    };
    commands.spawn((
        LevelEntity,
        BossSprite,
        Sprite {
            custom_size: Some(Vec2::splat(2.0 * IMAGE as f32)),
            ..Sprite::from_atlas_image(art.bosses.clone(), atlas)
        },
        Transform::from_xyz(0.0, 0.0, 2.5),
    ));
    for i in 0..=SHOTS + STARS {
        commands.spawn((
            LevelEntity,
            ShotSprite(i),
            art.small(STAR),
            Transform::from_xyz(0.0, 0.0, 3.4),
            Visibility::Hidden,
        ));
    }
    for &(place, exit) in gates {
        commands.spawn((
            LevelEntity,
            Gate(exit),
            art.small(BARS),
            Transform::from_translation(place.extend(1.0)),
            Visibility::Hidden,
        ));
    }
}

/// Fait vivre le boss. Avant `interactions`, qui s'occupe des coups.
#[allow(clippy::too_many_arguments)]
pub fn boss_fight(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    art: Res<crate::art::Art>,
    mut level: ResMut<Level>,
    player: Single<(&Transform, &Player)>,
    items: Query<(&Transform, &Item)>,
    mut tries: ResMut<Tries>,
    mut shake: ResMut<Shake>,
    mut sfx: MessageWriter<Sfx>,
    mut feats: MessageWriter<Feat>,
) {
    let (transform, player) = player.into_inner();
    if game.status != Status::Playing || player.death.is_some() {
        return;
    }
    let hero = transform.translation.truncate();
    let Some(boss) = &mut level.boss else {
        return;
    };
    // Revenu au point de passage.
    if boss.is_fighting() && hero.x < boss.left {
        boss.reset();
        tries.0 += 1;
    }
    let cue = boss.act(hero, step(&time));
    if cue.slam {
        shake.0 = 1.5 * SHAKE_TIME;
        sfx.write(Sfx::Smash);
        let feet = boss.position.with_y(boss.floor);
        if boss.state == Mood::Dying {
            break_apart(&mut commands, boss.position);
        } else if boss.state != Mood::Intro {
            raise_dust(&mut commands, feet);
        }
    }
    if cue.shoot {
        sfx.write(Sfx::Dash);
    }
    if let Some(muzzle) = cue.cannon {
        sfx.write(Sfx::Cannon);
        smoke(&mut commands, muzzle);
    }
    if cue.beaten {
        sfx.write(Sfx::Coin);
        feats.write(Feat::Boss(boss.kind));
        for i in 0..BOSS_GEMS {
            let x = boss.center() + (i as f32 - (BOSS_GEMS - 1) as f32 / 2.0) * 1.5 * TILE;
            let place = Vec2::new(x, boss.floor + TILE / 2.0);
            spawn_item(&mut commands, &art, Item::Gem, place);
        }
    }
    if player.dashes == 0
        && let Some(place) = boss.flame_place(hero)
        && !items.iter().any(|(item_place, item)| {
            *item == Item::Flame && (boss.left..boss.right).contains(&item_place.translation.x)
        })
    {
        spawn_item(&mut commands, &art, Item::Flame, place);
    }
}

/// Sa deformation, autour de ses pieds.
struct Shape {
    scale: Vec2,
    /// Penche vers l'avant (positif) ou l'arriere.
    lean: f32,
    /// Recule de quelques pixels.
    back: f32,
}

impl Boss {
    fn image(&self, time: f32) -> usize {
        let step = |fps: f32, count: usize| (time * fps) as usize % count;
        let style = self.style();
        let fires = self.fired.0 < 0.2;
        let airborne = self.velocity.y != 0.0;
        let roar = pose::ROAR + step(10.0, 2);
        let leap = pose::ATTACK + 2 * usize::from(self.velocity.y < 0.0) + step(8.0, 2);
        match self.state {
            Mood::Asleep | Mood::Gone => pose::MOVE + 2 * step(1.2, 2),
            // Il se ramasse, puis pousse un cri.
            Mood::Intro if self.clock < 0.4 => pose::WARN + step(12.0, 4),
            Mood::Intro => roar,
            Mood::Idle | Mood::Attack if fires => roar,
            Mood::Idle if style == Style::Fly => pose::MOVE + step(44.0, 8),
            Mood::Idle if style == Style::Barrage && airborne => leap,
            Mood::Idle => pose::MOVE + step(18.0, 8),
            Mood::Warn => pose::WARN + step(16.0, 4),
            // Entre deux boulets, la meche brule.
            Mood::Attack if style == Style::Barrage => pose::WARN + step(16.0, 4),
            Mood::Attack if style == Style::Leap => leap,
            Mood::Attack => pose::ATTACK + step(24.0, 4),
            Mood::Stunned => pose::DAZED + step(6.0, 4),
            Mood::Hurt if self.clock < 0.6 => pose::OUCH + usize::from(self.clock > 0.15),
            Mood::Hurt => pose::DAZED + step(6.0, 4),
            Mood::Dying => [pose::OUCH, pose::DAZED][step(5.0, 2)],
        }
    }

    fn shape(&self, time: f32) -> Shape {
        // Plus haut et plus mince si `amount` est positif, tasse sinon.
        let stretch = |amount: f32| Vec2::new(1.0 - 0.8 * amount, 1.0 + amount);
        // Un rebond qui s'amortit.
        let wobble = |force: f32| -force * (-6.0 * self.clock).exp() * (self.clock * 24.0).cos();
        let mut shape = Shape {
            scale: Vec2::ONE,
            lean: 0.0,
            back: 0.0,
        };
        let style = self.style();
        let flight = stretch((self.velocity.y.abs() / 710.0).min(1.0) * 0.16);
        match self.state {
            Mood::Asleep => shape.scale = stretch(0.02 * (time * 2.0).sin()),
            Mood::Intro => {
                let pushed = if self.clock < 0.4 { -0.12 } else { 0.08 };
                shape.scale = stretch(pushed + 0.02 * (time * 40.0).sin());
            }
            Mood::Idle => {
                shape.scale = match style {
                    Style::Barrage if self.velocity.y != 0.0 => flight,
                    _ if self.kind == Kind::Jelly => stretch(0.05 * (time * 7.0).sin()),
                    _ => stretch(0.015 * (time * 6.0).sin()),
                };
            }
            // Il prend son elan : tasse, et penche en arriere.
            Mood::Warn => {
                let ready = (self.clock / 0.3).min(1.0);
                shape.scale = stretch(-0.14 * ready);
                if style == Style::Charge {
                    shape.lean = -0.1 * ready;
                    shape.back = 8.0 * ready;
                }
            }
            Mood::Attack => match style {
                Style::Charge => shape.lean = 0.1,
                Style::Fly => {
                    shape.lean = 0.3;
                    shape.scale = stretch(0.06);
                }
                Style::Leap => shape.scale = flight,
                Style::Barrage => {}
            },
            Mood::Stunned => {
                shape.scale = stretch(wobble(0.24));
                shape.lean = 0.05 * (time * 3.0).sin();
            }
            Mood::Hurt => shape.scale = stretch(wobble(0.34)),
            Mood::Dying => {
                // Il gonfle, puis disparait d'un coup.
                let end = ((self.clock - (DYING - 0.25)) / 0.25).clamp(0.0, 1.0);
                shape.scale = Vec2::splat((1.0 + 0.12 * self.clock / DYING) * (1.0 - end));
                shape.lean = 0.12 * (time * 22.0).sin();
            }
            Mood::Gone => {}
        }
        // Le recul d'un tir, par-dessus le reste.
        let kick = (1.0 - self.fired.0 / RECOIL).max(0.0).powi(2);
        if kick > 0.0 && matches!(self.state, Mood::Idle | Mood::Attack) {
            shape.back += 12.0 * kick;
            shape.lean -= 0.12 * kick;
            shape.scale *= stretch(-0.08 * kick);
        }
        shape
    }
}

fn show_boss(
    time: Res<Time>,
    level: Res<Level>,
    sprite: Option<Single<(&mut Transform, &mut Sprite, &mut Visibility), With<BossSprite>>>,
) {
    let (Some(boss), Some(sprite)) = (&level.boss, sprite) else {
        return;
    };
    let (mut transform, mut sprite, mut visibility) = sprite.into_inner();
    let clock = time.elapsed_secs();
    let blink = (clock * 16.0) as usize % 2 == 0;
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = boss.kind as usize * POSES + boss.image(clock);
    }
    sprite.flip_x = !boss.facing_left;
    sprite.color = match boss.state {
        Mood::Asleep => Color::srgb(0.65, 0.62, 0.75),
        Mood::Warn if blink => Color::srgb(1.0, 0.5, 0.45),
        Mood::Hurt | Mood::Dying if blink => Color::srgba(1.0, 1.0, 1.0, 0.35),
        _ => Color::WHITE,
    };
    let shiver = matches!(boss.state, Mood::Intro | Mood::Warn | Mood::Dying);
    let shift = if shiver {
        (clock * 60.0).sin() * 2.5
    } else {
        0.0
    };
    let shape = boss.shape(clock);
    let forward = if boss.facing_left { -1.0 } else { 1.0 };
    // Ses pieds restent en place : le dessin a deux pixels de marge en bas.
    let feet = boss.position - Vec2::Y * size(boss.kind).y / 2.0;
    let turn = Quat::from_rotation_z(-forward * shape.lean);
    let middle = turn * Vec3::Y * (IMAGE as f32 - 2.0) * shape.scale.y;
    transform.translation.x = feet.x + middle.x + shift - forward * shape.back;
    transform.translation.y = feet.y + middle.y;
    transform.rotation = turn;
    transform.scale = shape.scale.extend(1.0);
    visibility.set_if_neq(if boss.is_beaten() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
}

fn show_shots(
    time: Res<Time>,
    level: Res<Level>,
    mut sprites: Query<(&ShotSprite, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let Some(boss) = &level.boss else {
        return;
    };
    let clock = time.elapsed_secs();
    for (&ShotSprite(i), mut transform, mut sprite, mut visibility) in &mut sprites {
        let shown = if let Some(shot) = boss.shots.get(i).filter(|_| i < SHOTS) {
            let angle = match shot.kind {
                ShotKind::Sting => shot.velocity.to_angle(),
                ShotKind::Wave | ShotKind::Shell => 0.0,
                ShotKind::Rock | ShotKind::Fire | ShotKind::Ball => clock * 7.0,
            };
            // Le feu et les ondes palpitent.
            let scale = match shot.kind {
                ShotKind::Wave | ShotKind::Fire => 1.0 + 0.15 * (clock * 18.0 + i as f32).sin(),
                _ => 1.0,
            };
            Some((shot.image(), shot.position, angle, scale))
        } else if i == SHOTS + STARS {
            // Seulement pour un canon.
            let (age, muzzle) = boss.fired;
            let shown = boss.kind == Kind::Captain && age < 0.12;
            shown.then(|| (FLASH + usize::from(age > 0.06), muzzle, 0.0, 1.5))
        } else if i >= SHOTS && boss.state == Mood::Stunned {
            // Des etoiles tournent au-dessus de sa tete.
            let turn = clock * 5.0 + (i - SHOTS) as f32 * std::f32::consts::TAU / STARS as f32;
            let top = size(boss.kind).y / 2.0 + 26.0;
            let place = boss.position + Vec2::new(turn.cos() * 34.0, top + turn.sin() * 8.0);
            Some((STAR, place, 0.0, 0.6))
        } else {
            None
        };
        let Some((image, place, angle, scale)) = shown else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = image;
        }
        transform.translation.x = place.x;
        transform.translation.y = place.y;
        transform.rotation = Quat::from_rotation_z(angle);
        transform.scale = Vec3::splat(scale);
    }
}

fn show_gates(level: Res<Level>, mut gates: Query<(&Gate, &mut Visibility)>) {
    for (gate, mut visibility) in &mut gates {
        visibility.set_if_neq(if level.gate_closed(gate.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

fn spawn_bar(mut commands: Commands, art: Res<UiArt>) {
    commands
        .spawn((
            BossBar,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(8.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|line| {
            line.spawn((framed(art.panel.clone()), Node::default()))
                .with_children(|frame| {
                    frame
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(4.0),
                            padding: UiRect::axes(Val::Px(28.0), Val::Px(12.0)),
                            ..default()
                        })
                        .with_children(|panel| {
                            panel.spawn((BossName, label("", MEDIUM, Color::WHITE)));
                            panel
                                .spawn(Node {
                                    column_gap: Val::Px(4.0),
                                    ..default()
                                })
                                .with_children(|bar| {
                                    for i in 0..Difficulty::Hard.boss_hp(max_hp(Kind::Kuro)) {
                                        bar.spawn((
                                            Pip(i),
                                            BackgroundColor(Color::NONE),
                                            Node {
                                                width: Val::Px(48.0),
                                                height: Val::Px(12.0),
                                                ..default()
                                            },
                                        ));
                                    }
                                });
                            let gold = Color::srgb(1.0, 0.80, 0.25);
                            panel.spawn((BossHint, label("", SMALL, gold)));
                        });
                });
        });
}

#[allow(clippy::type_complexity)]
fn show_bar(
    level: Res<Level>,
    on_title: Res<OnTitle>,
    state: Res<State<AppState>>,
    tries: Res<Tries>,
    mut bar: Single<&mut Visibility, With<BossBar>>,
    mut name: Single<&mut Text, (With<BossName>, Without<BossHint>)>,
    hint: Single<(&mut Text, &mut Node), With<BossHint>>,
    mut pips: Query<(&Pip, &mut Node, &mut BackgroundColor), Without<BossHint>>,
) {
    let boss = level.boss.as_ref().filter(|boss| boss.is_fighting());
    let playing = *state.get() == AppState::Playing && !on_title.0;
    let Some(boss) = boss.filter(|_| playing) else {
        bar.set_if_neq(Visibility::Hidden);
        return;
    };
    bar.set_if_neq(Visibility::Inherited);
    name.set_if_neq(Text(boss.name().into()));
    let (mut text, mut node) = hint.into_inner();
    let help = tries.0 > 0 || boss.puzzling;
    let shown = if help { Display::Flex } else { Display::None };
    if node.display != shown {
        node.display = shown;
    }
    if help {
        text.set_if_neq(Text(boss.hint().into()));
    }
    for (&Pip(i), mut node, mut color) in &mut pips {
        let display = if i < boss.max_hp {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        color.set_if_neq(BackgroundColor(if i < boss.hp {
            Color::srgb(0.90, 0.25, 0.25)
        } else {
            Color::srgb(0.16, 0.12, 0.24)
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        level::Levels,
        player::{Input, advance},
    };

    const DT: f32 = 1.0 / 60.0;
    const HOLD: usize = 6;

    #[derive(Clone)]
    struct Duel {
        boss: Boss,
        player: Player,
        position: Vec2,
        velocity: Vec2,
        jump_held: bool,
        time: f32,
        /// Faux : il ne se sert jamais du dash.
        dashes: bool,
        /// Celle qui apparait dans l'arene, comme dans `boss_fight`.
        flame: Option<Vec2>,
    }

    /// Direction, saut, dash, attaque vers le bas.
    type Choice = (f32, bool, bool, bool);

    impl Duel {
        /// Une image. Faux si le heros est touche.
        fn step(&mut self, level: &Level, (direction, jump, dash, pound): Choice) -> bool {
            self.time += DT;
            let input = Input {
                direction,
                jump_held: jump,
                jump_pressed: jump && !self.jump_held,
                dash_pressed: dash && self.dashes,
                pound_pressed: pound,
                enter_pressed: false,
            };
            self.jump_held = jump;
            advance(
                &mut self.player,
                &mut self.position,
                &mut self.velocity,
                input,
                level,
                &mut [],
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

    struct Dice(u64);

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

    /// Joue le combat en imaginant a chaque instant plusieurs suites au
    /// hasard, et en gardant la meilleure. Donne sa duree.
    fn duel(
        number: usize,
        dashes: bool,
        wolf: bool,
        difficulty: Difficulty,
    ) -> Result<f32, String> {
        let mut level = Level::new(Levels::load().get(number).unwrap());
        level.platforms.clear();
        level.guarded = true;
        level.adapt(difficulty);
        let boss = level.boss.as_mut().ok_or("pas de boss")?;
        boss.enter(Mood::Intro); // les grilles sont fermees
        let boss = boss.clone();
        let mut player = Player::default();
        player.wall_jumps = false;
        player.wolf = wolf;
        let mut now = Duel {
            position: Vec2::new(boss.left + 1.5 * TILE, boss.floor + PLAYER_SIZE.y / 2.0),
            boss,
            player,
            velocity: Vec2::ZERO,
            jump_held: false,
            time: 0.0,
            dashes,
            flame: None,
        };
        let mut dice = Dice(number as u64 + 123);
        let mut plan: Vec<Choice> = Vec::new();
        while !now.boss.is_beaten() {
            if now.time > 150.0 {
                return Err(format!("trop long, {} points de vie", now.boss.hp));
            }
            let mut best = (f32::MIN, vec![(0.0, false, false, false)]);
            for attempt in 0..70 {
                let mut choices = if attempt == 0 {
                    plan.clone()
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
                        if !duel.step(&level, choice) {
                            score = -1e6 + i as f32;
                            break 'future;
                        }
                    }
                    let hits = now.boss.hp - duel.boss.hp;
                    score += 1000.0 * hits as f32;
                    if duel.boss.state == Mood::Stunned {
                        score -= duel.position.distance(duel.boss.position) / 100.0;
                    }
                    if let Some(flame) = duel.flame {
                        score -= duel.position.distance(flame) / 100.0;
                    }
                }
                if score > best.0 {
                    best = (score, choices);
                }
            }
            plan = best.1;
            let choice = plan.remove(0);
            for frame in 0..HOLD {
                let first = frame == 0;
                let choice = (choice.0, choice.1, choice.2 && first, choice.3 && first);
                if !now.step(&level, choice) {
                    return Err(format!(
                        "touche apres {:.0} s, {} points de vie",
                        now.time, now.boss.hp
                    ));
                }
            }
        }
        let arena = now.boss.left..now.boss.right;
        assert!(arena.contains(&now.position.x), "sorti de l'arene");
        Ok(now.time)
    }

    #[test]
    fn every_boss_can_be_beaten() {
        beat_them_all(false);
    }

    /// Le loup saute plus haut, mais n'a rien de plus contre eux.
    #[test]
    fn a_wolf_can_beat_every_boss() {
        beat_them_all(true);
    }

    fn beat_them_all(wolf: bool) {
        let results: Vec<_> = std::thread::scope(|scope| {
            // Kuro, une deuxieme fois sans le dash : on ne doit pas rester
            // bloque si on n'y pense pas.
            let all = [
                (4, true),
                (7, true),
                (10, true),
                (13, true),
                (15, true),
                (13, false),
            ];
            let fights = Difficulty::ALL
                .into_iter()
                .flat_map(|difficulty| all.map(|(number, dashes)| (number, dashes, difficulty)));
            let fights: Vec<_> = fights
                .map(|fight @ (number, dashes, difficulty)| {
                    scope.spawn(move || (fight, duel(number, dashes, wolf, difficulty)))
                })
                .collect();
            fights
                .into_iter()
                .map(|fight| fight.join().unwrap())
                .collect()
        });
        println!("{results:?}");
        assert!(
            results.iter().all(|(_, result)| result.is_ok()),
            "{results:?}"
        );
    }

    /// Lance a pleine vitesse, il renverse les ennemis, mais pas un boss.
    #[test]
    fn a_running_wolf_is_not_a_blow() {
        for kind in [
            Kind::Scarab,
            Kind::Queen,
            Kind::Jelly,
            Kind::Kuro,
            Kind::Captain,
        ] {
            let mut wolf = Player::default();
            (wolf.wolf, wolf.rampage) = (true, true);
            assert!(wolf.is_charging());
            let mut boss = Boss::new(kind, 0.0, 800.0, 64.0, 400.0);
            let hp = boss.hp;
            for (state, hurts) in [(Mood::Attack, true), (Mood::Stunned, false)] {
                boss.state = state;
                let mut velocity = Vec2::X * 260.0;
                let hurt = boss.strike(boss.position, &mut velocity, &mut wolf);
                assert_eq!((hurt, boss.hp), (hurts, hp), "{kind:?}");
            }
        }
    }

    /// Les dessins ont une ligne par boss : relancer generate_bosses.py.
    #[test]
    fn every_boss_has_its_images() {
        let png = include_bytes!("../assets/bosses.png");
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        let wanted = [POSES, Kind::Captain as usize + 1].map(|cells| (IMAGE + 2) * cells as u32);
        assert_eq!([side(16), side(20)], wanted);
    }

    #[test]
    fn only_the_right_blow_hurts() {
        let falling = Vec2::new(0.0, -200.0);
        let dash = Blow {
            dash: true,
            pound: false,
        };
        let pound = Blow {
            dash: false,
            pound: true,
        };
        for (kind, stomped, dashed, pounded) in [
            (Kind::Scarab, true, false, true),
            (Kind::Queen, false, true, false),
            (Kind::Jelly, false, false, true),
            (Kind::Captain, true, false, true),
        ] {
            let hit = |falling: Vec2, height: f32, blow: Blow| {
                let mut boss = Boss::new(kind, 0.0, 800.0, 64.0, 400.0);
                let place = boss.position + Vec2::Y * height;
                boss.state = Mood::Attack;
                assert_ne!(boss.touch(place, falling, blow), Some(Touch::Hit));
                boss.state = Mood::Stunned;
                boss.touch(place, falling, blow) == Some(Touch::Hit)
            };
            assert_eq!(hit(falling, 35.0, Blow::default()), stomped, "{kind:?}");
            assert_eq!(hit(Vec2::X, 0.0, dash), dashed, "{kind:?}");
            assert_eq!(hit(falling, 35.0, pound), pounded, "{kind:?}");
        }
    }

    /// Kuro change de point faible en plein combat : sauter dessus ne sert plus
    /// a rien quand il bondit, mais on le dit aussitot.
    #[test]
    fn a_wrong_blow_shows_the_hint() {
        let mut boss = Boss::new(Kind::Kuro, 0.0, 800.0, 64.0, 400.0);
        let above = boss.position + Vec2::Y * 35.0;
        for (hp, touch) in [(5, Touch::Hit), (3, Touch::Bounce), (2, Touch::Hit)] {
            (boss.hp, boss.state, boss.puzzling) = (hp, Mood::Stunned, false);
            let found = boss.touch(above, Vec2::NEG_Y, Blow::default());
            assert_eq!(found, Some(touch), "{hp}");
            assert_eq!(boss.puzzling, touch == Touch::Bounce);
        }
    }

    #[test]
    fn wounds_are_kept_after_a_death() {
        let mut boss = Boss::new(Kind::Kuro, 0.0, 800.0, 64.0, 400.0);
        boss.act(Vec2::new(100.0, 80.0), DT);
        assert!(boss.is_fighting());
        boss.state = Mood::Stunned;
        let above = boss.position + Vec2::Y * 35.0;
        let blow = boss.touch(above, Vec2::NEG_Y, Blow::default());
        assert_eq!(blow, Some(Touch::Hit));
        boss.reset();
        assert!(!boss.is_fighting());
        assert_eq!(boss.hp, 5);
    }
}
