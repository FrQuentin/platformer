//! Les boss : comportement, tirs, coups recus, et leur affichage.
//!
//! `Boss` ne depend que de ses arguments, comme `advance` : un joueur
//! automatique verifie que chaque combat peut etre gagne. Leurs attaques
//! speciales sont dans boss/tricks.rs.

mod tricks;

use tricks::TRICKS;
pub use tricks::Trick;

use std::collections::VecDeque;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    access::{Notice, What},
    access::{blink, is_calm},
    achievements::Feat,
    bits::{Bit, Remains, Toss, blow_up, cloud, throw},
    camera::{SHAKE_TIME, Shake},
    difficulty::Difficulty,
    dirt::{DEGREES, tint},
    game::{Game, Status},
    gleam::{FIRE, GOLD, Gleam},
    item::{Item, spawn_item},
    lang::tr,
    level::{Level, LevelEntity},
    menu::AppState,
    pan::Heard,
    particles::smoke,
    physics::{TILE, overlaps, step},
    player::{PLAYER_SIZE, Player, STOMP_BOUNCE},
    smash::raise_dust,
    sound::Sfx,
    title::OnTitle,
    ui::{LARGE, MEDIUM, SMALL, UiArt, framed, label},
    water::blow_bubbles,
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
    /// Le calmar geant : seulement dans l'eau. Il a ses propres images
    /// (generate_kraken.py).
    Kraken,
}

/// Il est sale apres sa premiere attaque, puis de plus en plus.
const DIRTY: [u32; DEGREES] = [1, 3, 6];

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
    /// Ses tentacules jaillissent du sol ou du plafond ; l'un d'eux reste
    /// coince : on le frappe.
    Grab,
    /// Il fonce sur le heros et s'assomme : on lui frappe la tete.
    Ram,
}

/// Un tentacule du calmar.
#[derive(Clone, Copy)]
struct Arm {
    x: f32,
    /// Il sort du plafond.
    down: bool,
}

/// Leur longueur dehors : deploye, coince, ou juste le bout qui previent.
const ARM: f32 = 196.0;
const ARM_STUCK: f32 = 88.0;
const ARM_TIP: f32 = 24.0;
/// Une attaque des tentacules : ils sont dehors, ils rentrent, c'est fini.
const ARM_OUT: f32 = 0.16;
const ARM_BACK: f32 = 0.9;
const ARM_END: f32 = 1.15;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mood {
    /// Attend le heros.
    Asleep,
    Intro,
    Idle,
    /// Annonce son attaque.
    Warn,
    Attack,
    /// Prepare une ruse, puis la fait (voir tricks.rs).
    Ready,
    Trick,
    /// Il n'a plus que la moitie de sa vie : il hurle.
    Rage,
    Stunned,
    Hurt,
    Dying,
    Gone,
}

const INTRO: f32 = 2.0;
const HURT: f32 = 1.0;
const DYING: f32 = 1.8;
/// Duree de son recul apres un tir.
const RECOIL: f32 = 0.3;
const LEAP_TIME: f32 = 0.95;
const LEAP_GRAVITY: f32 = 1500.0;
/// Hauteur du vol au-dessus du sol.
const FLIGHT: f32 = 225.0;
const SHOT_GRAVITY: f32 = 480.0;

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
    /// Une boule d'encre.
    Ink,
    /// Une petite abeille.
    Bee,
    /// La boule du scarabee.
    Dung,
    Candy,
    /// Une petite gelee, qui rebondit.
    Blob,
    /// Le crochet du capitaine, au bout de sa chaine.
    Hook,
    /// Un baril de poudre, puis son explosion.
    Keg,
    Blast,
}

#[derive(Clone, Copy)]
pub struct Shot {
    kind: ShotKind,
    position: Vec2,
    velocity: Vec2,
    /// D'ou il est parti, et depuis quand.
    from: Vec2,
    age: f32,
    /// Pour que deux tirs ne bougent pas pareil.
    seed: usize,
    hops: u32,
    /// Il tourne autour du boss avant de partir.
    wait: f32,
}

impl Shot {
    fn new(kind: ShotKind, position: Vec2, velocity: Vec2) -> Self {
        Self {
            kind,
            position,
            velocity,
            from: position,
            age: 0.0,
            seed: 0,
            hops: 0,
            wait: 0.0,
        }
    }

    /// Un baril n'est dangereux que quand il explose.
    fn harms(self) -> bool {
        self.kind != ShotKind::Keg
    }

    fn size(self) -> Vec2 {
        match self.kind {
            ShotKind::Sting => Vec2::new(14.0, 10.0),
            ShotKind::Wave => Vec2::new(16.0, 20.0),
            ShotKind::Rock => Vec2::splat(20.0),
            ShotKind::Fire | ShotKind::Ink => Vec2::splat(14.0),
            ShotKind::Ball | ShotKind::Shell => Vec2::splat(18.0),
            ShotKind::Bee => Vec2::new(16.0, 12.0),
            ShotKind::Dung => Vec2::splat(28.0),
            ShotKind::Candy => Vec2::splat(13.0),
            ShotKind::Blob => Vec2::new(18.0, 16.0),
            ShotKind::Hook => Vec2::splat(18.0),
            ShotKind::Keg => Vec2::new(20.0, 24.0),
            ShotKind::Blast => Vec2::splat(72.0),
        }
    }

    fn falls(self) -> bool {
        matches!(
            self.kind,
            ShotKind::Rock | ShotKind::Shell | ShotKind::Candy | ShotKind::Blob | ShotKind::Keg
        )
    }

    /// Sa case dans boss_shots.png, ou l'etoile et la grille sont au milieu.
    fn image(self) -> usize {
        match self.kind {
            ShotKind::Ball => BARS + 1,
            ShotKind::Shell => BARS + 2,
            ShotKind::Ink => INK,
            ShotKind::Bee => BEE + (self.age * 20.0) as usize % 2,
            ShotKind::Dung => DUNG,
            ShotKind::Candy => CANDY + self.seed % 3,
            // Etiree en l'air, tassee pres du sol.
            ShotKind::Blob => BLOB + usize::from(self.velocity.y < -120.0),
            ShotKind::Hook => HOOK,
            ShotKind::Keg => KEG + (self.age * 14.0) as usize % 2,
            ShotKind::Blast => BLAST + usize::from(self.age > 0.14),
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
    /// Des tentacules jaillissent d'ici.
    bursts: Vec<Vec2>,
    /// De la poussiere, de la fumee, et des explosions.
    puffs: Vec<Vec2>,
    smoke: Vec<Vec2>,
    ink: Vec<Vec2>,
    blasts: Vec<Vec2>,
    /// Il hurle.
    roar: bool,
    /// Il annonce cette ruse.
    omen: Option<Trick>,
}

#[derive(Clone)]
pub struct Boss {
    pub kind: Kind,
    /// L'interieur de l'arene : gauche, droite, et le sol.
    left: f32,
    right: f32,
    floor: f32,
    roof: f32,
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
    /// Le nombre de ruses deja faites, et s'il en a fait une ce tour-ci.
    tricks: u32,
    tricked: bool,
    /// Il n'a plus que la moitie de sa vie.
    furious: bool,
    roared: bool,
    /// La place du heros.
    prey: Vec2,
    /// Toutes ses attaques et tous les coups recus : il se salit.
    mess: u32,
    shots: Vec<Shot>,
    /// Ses tentacules dehors, et celui qui restera coince.
    arms: Vec<Arm>,
    stuck: usize,
    /// Le temps depuis son dernier tir, et sa place : pour l'affichage.
    fired: (f32, Vec2),
    /// Le heros l'a frappe de la mauvaise facon : on lui donne l'indice.
    puzzling: bool,
}

impl Boss {
    /// A quel point il est sale : de plus en plus, a chaque attaque.
    fn dirt(&self) -> Option<usize> {
        DIRTY.iter().rposition(|&mess| self.mess >= mess)
    }

    /// Le bas de ses pattes.
    pub fn feet(&self) -> Vec2 {
        self.position - Vec2::Y * size(self.kind).y / 2.0
    }

    pub fn new(kind: Kind, left: f32, right: f32, floor: f32, x: f32) -> Self {
        let home = Vec2::new(x, floor + size(kind).y / 2.0);
        Self {
            kind,
            left,
            right,
            floor,
            roof: floor + 12.0 * TILE,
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
            tricks: 0,
            tricked: false,
            furious: false,
            roared: false,
            prey: home,
            mess: 0,
            shots: Vec::new(),
            arms: Vec::new(),
            stuck: 0,
            fired: (RECOIL, home),
            puzzling: false,
        }
        .under(floor + 12.0 * TILE)
    }

    /// Le plafond de son arene. Le calmar flotte entre les deux.
    pub fn under(mut self, roof: f32) -> Self {
        self.roof = roof;
        if self.kind == Kind::Kraken {
            self.home.y = self.hover();
            self.position = self.home;
        }
        self
    }

    fn hover(&self) -> f32 {
        self.floor + 0.66 * (self.roof - self.floor)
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

    /// Il n'a plus que la moitie de sa vie, et il se bat encore.
    pub fn is_furious(&self) -> bool {
        self.furious && self.is_fighting() && self.state != Mood::Dying
    }

    /// Il a recu le dernier coup, et n'a pas encore disparu.
    pub fn is_dying(&self) -> bool {
        self.state == Mood::Dying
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
        self.arms.clear();
        match self.state {
            Mood::Dying | Mood::Gone => {}
            Mood::Asleep => self.enter(Mood::Gone),
            _ => self.enter(Mood::Dying),
        }
    }

    /// Ce qui vient de changer dans le combat, pour les sous-titres (voir
    /// access/subtitles.rs). `before` : son humeur a l'image d'avant.
    fn news(&self, before: Mood, cue: &Cue) -> Vec<Notice> {
        let mut news = Vec::new();
        if self.state != before {
            news.extend(match self.state {
                Mood::Warn => Some(What::BossPrepares(self.style())),
                Mood::Trick => Some(What::BossTrick),
                Mood::Stunned => Some(What::BossStunned),
                _ => None,
            });
        }
        news.extend(cue.omen.map(What::BossOmen));
        if cue.roar {
            let rages = self.state == Mood::Rage;
            news.push(if rages {
                What::BossRages
            } else {
                What::BossEnters
            });
        }
        // Ce que `drop` vient de lacher.
        let mut shots = self.shots.iter();
        if shots.any(|shot| shot.age == 0.0 && shot.falls() && shot.velocity == Vec2::ZERO) {
            news.push(What::BossRain);
        }
        let body = news.into_iter().map(|what| Notice::at(what, self.position));
        let shot = cue.shoot.then_some(self.position).or(cue.cannon);
        let shot = shot.map(|place| Notice::at(What::BossShoots, place));
        let blasts = cue.blasts.iter();
        let blasts = blasts.map(|&place| Notice::at(What::Explosion, place));
        body.chain(shot).chain(blasts).collect()
    }

    /// Ses points de vie et son humeur, pour les infos de debug.
    pub fn status(&self) -> String {
        format!("{}/{} {:?}", self.hp, self.max_hp, self.state)
    }

    /// Les zones qui blessent : lui, puis ses tirs.
    pub fn areas(&self) -> Vec<(Vec2, Vec2)> {
        let there = !matches!(self.state, Mood::Dying | Mood::Gone);
        let body = (there && !self.is_away()).then(|| (self.position, size(self.kind)));
        let shots = self.shots.iter().filter(|shot| shot.harms());
        let shots = shots.map(|shot| (shot.position, shot.size()));
        let whips = there && matches!(self.state, Mood::Attack | Mood::Trick);
        let arms = (0..self.arms.len()).filter(|_| whips);
        let arms = arms.map(|i| self.arm_area(i));
        body.into_iter().chain(shots).chain(arms).collect()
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
            // Deux tentacules, puis la tete ; et la tete pour finir.
            Kind::Kraken => {
                let taken = self.max_hp - self.hp;
                if self.hp <= 1 || (taken % 3 == 2 && self.hp > 2) {
                    Style::Ram
                } else {
                    Style::Grab
                }
            }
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

    /// Le heros est mort ou reparti : il se rendort, mais garde ses blessures,
    /// et sa salete.
    fn reset(&mut self) {
        self.position = self.home;
        self.velocity = Vec2::ZERO;
        self.facing_left = true;
        self.shots.clear();
        self.arms.clear();
        self.enter(Mood::Asleep);
    }

    pub fn act(&mut self, hero: Vec2, dt: f32) -> Cue {
        let dt = dt * self.pace;
        let mut cue = Cue::default();
        let old_clock = self.clock;
        self.clock += dt;
        self.fired.0 += dt;
        let crossed = |moment: f32| (old_clock..old_clock + dt).contains(&moment);
        self.prey = hero;
        self.move_shots(dt, &mut cue);

        let half = size(self.kind) / 2.0;
        let ground = self.floor + half.y;
        let rage = self.rage();
        let kuro = self.kind == Kind::Kuro;
        match self.state {
            Mood::Ready | Mood::Trick | Mood::Rage => {
                self.perform(hero, old_clock, dt, &mut cue);
            }
            Mood::Idle | Mood::Warn | Mood::Attack | Mood::Stunned | Mood::Hurt
                if self.kind == Kind::Kraken =>
            {
                self.writhe(hero, old_clock, dt, &mut cue);
            }
            Mood::Asleep => {
                // Les grilles se ferment quand il est bien entre.
                // Au-dela de l'arene, il est dans la cale (voir dark.rs).
                if hero.x > self.left + TILE && hero.x < self.right {
                    self.enter(Mood::Intro);
                    cue.slam = true;
                }
            }
            Mood::Intro => {
                cue.roar = crossed(0.45);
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
                    // Le calmar a ses propres regles : voir `writhe`.
                    Style::Leap | Style::Grab | Style::Ram => {}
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
                    self.enter(self.next_attack());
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
                    Style::Barrage | Style::Grab | Style::Ram => (0.6, Vec2::ZERO),
                };
                if self.clock > length {
                    self.velocity = velocity;
                    self.attacks += 1;
                    self.mess += 1;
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
                                let x = self.position.x + side * half.x;
                                self.shots.push(Shot::new(
                                    ShotKind::Wave,
                                    Vec2::new(x, self.floor + 10.0),
                                    Vec2::X * side * (200.0 + 60.0 * rage),
                                ));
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
                    (Style::Barrage | Style::Grab | Style::Ram, _) => 3.4,
                };
                if self.clock > length {
                    self.recover();
                }
            }
            Mood::Hurt => {
                if self.clock > HURT {
                    self.recover();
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

    /// Il n'est plus sonne. S'il vient de se mettre en colere, il hurle d'abord.
    fn recover(&mut self) {
        self.tricked = false;
        let angry = self.state == Mood::Hurt && self.furious && !self.roared;
        self.roared |= angry;
        self.enter(if angry { Mood::Rage } else { Mood::Idle });
    }

    /// Le calmar flotte vers la.
    fn float(&mut self, x: f32, dt: f32) {
        let wave = 10.0 * (self.clock * 2.5).sin();
        let target = Vec2::new(x, self.hover() + wave);
        self.position += (target - self.position) * (2.4 * dt).min(1.0);
    }

    /// Le combat du calmar. Il flotte, hors de portee, pendant que ses
    /// tentacules attaquent ; quand il en a perdu deux, il fonce lui-meme.
    fn writhe(&mut self, hero: Vec2, old_clock: f32, dt: f32, cue: &mut Cue) {
        let crossed = |moment: f32| (old_clock..old_clock + dt).contains(&moment);
        let half = size(self.kind) / 2.0;
        let ground = self.floor + half.y;
        let rage = self.rage();
        let rams = self.style() == Style::Ram;
        // Il regagne sa place, sauf quand il fonce ou qu'il est assomme.
        if self.state != Mood::Hurt && (!rams || matches!(self.state, Mood::Idle | Mood::Warn)) {
            self.float(if rams { hero.x } else { self.center() }, dt);
        }
        match self.state {
            Mood::Idle => {
                self.arms.clear();
                self.facing_left = hero.x < self.position.x;
                let rest = if rams { 1.5 } else { 1.3 - 0.4 * rage };
                if !rams && rage > 0.4 && crossed(0.4) {
                    self.shoot_at(hero, 3, ShotKind::Ink, 165.0);
                    cue.shoot = true;
                }
                if self.clock > rest {
                    self.enter(self.next_attack());
                    if !rams && self.state == Mood::Warn {
                        // Blesse, il attaque d'abord depuis le plafond.
                        self.raise_arms(hero, rage > 0.4);
                    }
                }
            }
            Mood::Warn if self.clock > 0.8 => {
                self.attacks += 1;
                self.mess += 1;
                self.enter(Mood::Attack);
                if rams {
                    let way = (hero - self.position).normalize_or(Vec2::NEG_Y);
                    self.velocity = way * (350.0 + 60.0 * rage);
                } else {
                    let base = |arm: &Arm| if arm.down { self.roof } else { self.floor };
                    let places = self.arms.iter().map(|arm| Vec2::new(arm.x, base(arm)));
                    cue.bursts = places.collect();
                }
            }
            Mood::Attack if rams => {
                self.position += self.velocity * dt;
                let min = Vec2::new(self.left + half.x, ground);
                let max = Vec2::new(self.right - half.x, self.roof - half.y);
                let inside = self.position.clamp(min, max);
                if inside != self.position {
                    self.position = inside;
                    self.velocity = Vec2::ZERO;
                    cue.slam = true;
                    self.enter(Mood::Stunned);
                }
            }
            Mood::Attack if self.clock > ARM_END => {
                if self.arms.iter().any(|arm| arm.down) {
                    self.enter(Mood::Warn);
                    self.raise_arms(hero, false);
                } else {
                    self.enter(Mood::Stunned);
                }
            }
            Mood::Stunned => {
                if rams {
                    // Il coule jusqu'au fond.
                    self.position.y = (self.position.y - 420.0 * dt).max(ground);
                }
                if self.clock > 3.6 {
                    self.recover();
                }
            }
            Mood::Hurt if self.clock > HURT => self.recover(),
            _ => {}
        }
    }

    /// Un tentacule sous le heros (ou au-dessus), les autres a distance egale :
    /// il y a toujours la place de passer.
    fn raise_arms(&mut self, hero: Vec2, down: bool) {
        let count = if self.rage() > 0.4 { 4 } else { 3 };
        let (left, width) = (self.left + 32.0, self.width() - 64.0);
        let first = (hero.x - left).clamp(0.0, width);
        self.arms = (0..count)
            .map(|i| Arm {
                x: left + (first + i as f32 * width / count as f32) % width,
                down,
            })
            .collect();
        self.stuck = (1 + self.attacks as usize) % count;
    }

    /// Sa longueur hors du sol, ou du plafond.
    fn arm_length(&self, i: usize) -> f32 {
        let long = ARM.min(0.52 * (self.roof - self.floor));
        // Celui qui restera coince ne rentre pas tout a fait.
        let sticks = i == self.stuck && !self.arms[i].down;
        let rest = if sticks { ARM_STUCK } else { 0.0 };
        match self.state {
            Mood::Ready | Mood::Trick => self.wave_length(i, long),
            Mood::Warn => ARM_TIP * (self.clock / 0.25).min(1.0),
            Mood::Attack if self.clock < ARM_OUT => {
                ARM_TIP + (long - ARM_TIP) * self.clock / ARM_OUT
            }
            Mood::Attack => {
                let back = (self.clock - ARM_BACK) / (ARM_END - ARM_BACK);
                long + (rest - long) * back.clamp(0.0, 1.0)
            }
            Mood::Stunned => rest,
            Mood::Hurt => rest * (1.0 - self.clock / 0.35).max(0.0),
            _ => 0.0,
        }
    }

    /// La zone d'un tentacule. Celui qui est coince est replie : plus large.
    fn arm_area(&self, i: usize) -> (Vec2, Vec2) {
        let long = self.arm_length(i);
        let width = if self.state == Mood::Stunned {
            60.0
        } else {
            24.0
        };
        let y = if self.arms[i].down {
            self.roof - long / 2.0
        } else {
            self.floor + long / 2.0
        };
        (Vec2::new(self.arms[i].x, y), Vec2::new(width, long))
    }

    /// Le tentacule qu'on peut frapper maintenant.
    fn stuck_arm(&self) -> Option<(Vec2, Vec2)> {
        let there = self.state == Mood::Stunned && self.stuck < self.arms.len();
        there.then(|| self.arm_area(self.stuck))
    }

    fn touch_kraken(&mut self, hero: Vec2, velocity: Vec2, blow: Blow) -> Option<Touch> {
        let body = size(self.kind);
        let harmless = self.is_harmless();
        let falling = velocity.y < 0.0;
        let hits = |center: Vec2, high: f32| blow.dash || (falling && hero.y > center.y + high);
        if !harmless && overlaps(hero, PLAYER_SIZE, self.position, body) {
            let above = falling && hero.y > self.position.y + body.y * 0.25;
            let stunned = self.state == Mood::Stunned;
            if stunned && self.style() == Style::Ram && hits(self.position, body.y * 0.2) {
                return Some(self.wound());
            }
            // Pendant qu'il tire sur son tentacule, il ne fait pas de mal.
            if above {
                return Some(Touch::Bounce);
            } else if !stunned {
                return Some(Touch::Hurt);
            }
        }
        if let Some((center, reach)) = self.stuck_arm()
            && overlaps(hero, PLAYER_SIZE, center, reach)
            && hits(center, 4.0)
        {
            return Some(self.wound());
        }
        let whips = matches!(self.state, Mood::Attack | Mood::Trick);
        (0..self.arms.len())
            .filter(|_| whips)
            .map(|i| self.arm_area(i))
            .chain(
                self.shots
                    .iter()
                    .filter(|shot| shot.harms())
                    .map(|shot| (shot.position, shot.size())),
            )
            .any(|(center, reach)| overlaps(hero, PLAYER_SIZE, center, reach))
            .then_some(Touch::Hurt)
    }

    /// Tombe du haut de l'arene.
    fn drop(&mut self, kind: ShotKind, x: f32) {
        let mut shot = Shot::new(kind, Vec2::new(x, self.floor + 400.0), Vec2::ZERO);
        shot.seed = self.shots.len();
        self.shots.push(shot);
    }

    /// Un boulet a l'horizontale. Donne la place de la fumee.
    fn fire(&mut self, high: bool, speed: f32) -> Vec2 {
        let side = if self.facing_left { -1.0 } else { 1.0 };
        let height = if high { 62.0 } else { 15.0 };
        let muzzle = Vec2::new(self.position.x + side * 34.0, self.floor + height);
        self.fired = (0.0, muzzle);
        let velocity = Vec2::X * side * speed;
        self.shots.push(Shot::new(ShotKind::Ball, muzzle, velocity));
        muzzle
    }

    /// Un eventail de tirs vers le heros.
    fn shoot_at(&mut self, hero: Vec2, count: i32, kind: ShotKind, speed: f32) {
        self.fired = (0.0, self.position);
        let way = (hero - self.position).normalize_or(Vec2::NEG_Y);
        for i in 0..count {
            let angle = (i as f32 - (count - 1) as f32 / 2.0) * 0.38;
            let velocity = Vec2::from_angle(angle).rotate(way) * speed;
            self.shots.push(Shot::new(kind, self.position, velocity));
        }
    }

    /// Le toucher ne fait rien.
    fn is_harmless(&self) -> bool {
        let calm = matches!(
            self.state,
            Mood::Asleep | Mood::Intro | Mood::Hurt | Mood::Rage
        );
        calm || self.is_away()
    }

    /// Arrete-t-il ce projectile ? Rien d'autre ne lui arrive.
    pub fn blocks(&self, place: Vec2, reach: Vec2) -> bool {
        !matches!(self.state, Mood::Dying | Mood::Gone)
            && !self.is_away()
            && overlaps(place, reach, self.position, size(self.kind))
    }

    /// Le contact avec le heros, tirs compris. Un coup reussi est compte.
    pub fn touch(&mut self, hero: Vec2, velocity: Vec2, blow: Blow) -> Option<Touch> {
        if matches!(self.state, Mood::Dying | Mood::Gone) {
            return None;
        }
        if self.kind == Kind::Kraken {
            return self.touch_kraken(hero, velocity, blow);
        }
        let body = size(self.kind);
        let harmless = self.is_harmless();
        if !harmless && overlaps(hero, PLAYER_SIZE, self.position, body) {
            let above = velocity.y < 0.0 && hero.y > self.position.y + body.y * 0.25;
            let stunned = self.state == Mood::Stunned;
            let right_blow = match self.style() {
                Style::Charge | Style::Barrage | Style::Grab | Style::Ram => above,
                // Kuro vient de changer de style : lui sauter dessus marche encore.
                Style::Fly => blow.dash || (above && self.kind == Kind::Kuro),
                Style::Leap => blow.pound && above,
            };
            if stunned && right_blow {
                return Some(self.wound());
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
            .any(|shot| shot.harms() && overlaps(hero, PLAYER_SIZE, shot.position, shot.size()))
            .then_some(Touch::Hurt)
    }

    /// Il perd un point de vie.
    fn wound(&mut self) -> Touch {
        self.hp -= 1;
        self.shots.clear();
        self.attacks = 0;
        self.tricked = false;
        self.furious |= 2 * self.hp <= self.max_hp;
        self.mess += 1;
        self.enter(if self.hp == 0 {
            Mood::Dying
        } else {
            Mood::Hurt
        });
        Touch::Hit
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
            Kind::Kraken => tr("Tentaclor, le calmar géant", "Tentaclor, the Giant Squid"),
        }
    }

    /// Son titre, quand il entre en scene.
    fn title(&self) -> &'static str {
        match self.kind {
            Kind::Scarab => tr("La terreur des dunes", "The terror of the dunes"),
            Kind::Queen => tr("La souveraine de la ruche", "The ruler of the hive"),
            Kind::Jelly => tr("Le dessert qui te mange", "The dessert that eats you"),
            Kind::Kuro => tr("L'ombre aux cinq queues", "The five-tailed shadow"),
            Kind::Captain => tr("Le fléau des sept mers", "The scourge of the seven seas"),
            Kind::Kraken => tr("Le cauchemar des abysses", "The nightmare of the abyss"),
        }
    }

    pub fn hint(&self) -> &'static str {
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
            Style::Grab => tr(
                "Un tentacule reste coincé ? Tombe dessus, ou fonce avec le dash !",
                "Is a tentacle stuck? Drop onto it, or dash right in!",
            ),
            Style::Ram => tr(
                "Sonné au fond ? Tombe-lui sur la tête, ou fonce avec le dash !",
                "Dazed at the bottom? Drop onto its head, or dash right in!",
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
        Kind::Kuro | Kind::Kraken => 6,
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
        // Son manteau et sa tete, sans les bras.
        Kind::Kraken => Vec2::new(78.0, 104.0),
    }
}

// --- Affichage ---

/// Taille d'une image de bosses.png, affichee deux fois plus grande.
const IMAGE: u32 = 48;
/// Les images par boss, une ligne chacun : voir `pose`.
const POSES: usize = 32;

/// Meme ordre que POSES dans generate_bosses.py.
mod pose {
    pub const MOVE: usize = 0; // huit images
    pub const WARN: usize = 8; // quatre images
    pub const ATTACK: usize = 12; // quatre images : deux en montant, deux en retombant
    pub const DAZED: usize = 16; // quatre images
    pub const OUCH: usize = 20; // deux images
    pub const ROAR: usize = 22; // deux images : il crie, ou tire
    pub const TRICK: usize = 24; // deux fois quatre images : ses deux ruses
    /// Dans kraken.png : quatre images, il a mal en pleine eau.
    pub const PAIN: usize = 24;
    /// Puis quatre ou il dirige ses tentacules, deux ou il gonfle, deux ou il
    /// crache, et quatre ou il est furieux.
    pub const LEAD: usize = 28;
    pub const SPIT: usize = 32;
    pub const FURY: usize = 36;
}
/// L'etoile et la grille dans boss_shots.png. Voir `Shot::image`.
const STAR: usize = 4;
const BARS: usize = 5;
/// Les tirs et les etoiles sont des sprites reutilises.
const SHOTS: usize = 48;
const STARS: usize = 3;
/// L'eclair du canon, dans boss_shots.png : deux images.
const FLASH: usize = BARS + 3;
const INK: usize = FLASH + 2;
/// Ceux des ruses : voir `shots` dans generate_bosses.py.
const BEE: usize = INK + 1;
const DUNG: usize = BEE + 2;
const CANDY: usize = DUNG + 1;
const BLOB: usize = CANDY + 3;
const HOOK: usize = BLOB + 2;
const LINK: usize = HOOK + 1;
const KEG: usize = LINK + 1;
const BLAST: usize = KEG + 2;
const MOUND: usize = BLAST + 2;
const CELLS: usize = MOUND + 2;
/// La plus longue chaine.
const LINKS: usize = 24;
/// Ce qu'il laisse derriere lui quand il file.
const ECHOES: usize = 3;

/// Le cote d'un medaillon d'omens.png, affiche deux fois plus grand.
const OMEN: u32 = 28;

/// Une image de kraken.png, et une de kraken_arm.png.
const KRAKEN: u32 = 96;
const KRAKEN_POSES: usize = pose::FURY + 4;
const TENTACLE: UVec2 = UVec2::new(48, 104);
/// Huit images ou il fouette, puis quatre ou il est coince.
const WHIPS: usize = 8;
const STUCKS: usize = 4;
/// Jamais plus de tentacules a la fois.
const ARMS: usize = 6;
/// Ses bras, sous sa tete, quand il flotte.
const HANG: f32 = 74.0;

#[derive(Resource)]
pub struct BossArt {
    bosses: Handle<Image>,
    boss_layout: Handle<TextureAtlasLayout>,
    dirt: Handle<Image>,
    dirt_layout: Handle<TextureAtlasLayout>,
    shots: Handle<Image>,
    shot_layout: Handle<TextureAtlasLayout>,
    kraken: Handle<Image>,
    kraken_layout: Handle<TextureAtlasLayout>,
    arm: Handle<Image>,
    arm_layout: Handle<TextureAtlasLayout>,
    omen: Handle<Image>,
    omen_layout: Handle<TextureAtlasLayout>,
}

impl FromWorld for BossArt {
    fn from_world(world: &mut World) -> Self {
        let mut layouts = world.resource_mut::<Assets<TextureAtlasLayout>>();
        let mut grid = |size: UVec2, count: u32, rows: u32| {
            layouts.add(TextureAtlasLayout::from_grid(
                size,
                count,
                rows,
                Some(UVec2::splat(2)),
                Some(UVec2::splat(1)),
            ))
        };
        let boss_layout = grid(UVec2::splat(IMAGE), POSES as u32, Kind::Captain as u32 + 1);
        let dirt_rows = (Kind::Captain as usize + 1) * DEGREES;
        let dirt_layout = grid(UVec2::splat(IMAGE), POSES as u32, dirt_rows as u32);
        let shot_layout = grid(UVec2::splat(16), CELLS as u32, 1);
        let kraken_layout = grid(UVec2::splat(KRAKEN), KRAKEN_POSES as u32, 1);
        let arm_layout = grid(TENTACLE, (WHIPS + STUCKS) as u32, 1);
        let omen_layout = grid(UVec2::splat(OMEN), TRICKS as u32, 2);
        let assets = world.resource::<AssetServer>();
        Self {
            bosses: assets.load("bosses.png"),
            boss_layout,
            dirt: assets.load("bosses_dirt.png"),
            dirt_layout,
            shots: assets.load("boss_shots.png"),
            shot_layout,
            kraken: assets.load("kraken.png"),
            kraken_layout,
            arm: assets.load("kraken_arm.png"),
            arm_layout,
            omen: assets.load("omens.png"),
            omen_layout,
        }
    }
}

impl BossArt {
    /// Son portrait, pour l'editeur.
    pub fn portrait(&self, kind: Kind) -> Sprite {
        let (image, layout) = match kind {
            Kind::Kraken => (&self.kraken, &self.kraken_layout),
            _ => (&self.bosses, &self.boss_layout),
        };
        let atlas = TextureAtlas {
            layout: layout.clone(),
            index: first_image(kind) + pose::MOVE,
        };
        Sprite::from_atlas_image(image.clone(), atlas)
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

/// Le debut de sa ligne, dans ses images.
fn first_image(kind: Kind) -> usize {
    match kind {
        Kind::Kraken => 0,
        kind => kind as usize * POSES,
    }
}

/// Le cote de son image, a l'ecran.
fn image_size(kind: Kind) -> f32 {
    2.0 * match kind {
        Kind::Kraken => KRAKEN,
        _ => IMAGE,
    } as f32
}

#[derive(Component)]
struct BossSprite;

/// Son image d'il y a un instant, ou le double de Kuro.
#[derive(Component)]
struct Echo(usize);

/// Le medaillon qui annonce sa ruse (voir `Boss::omen`).
#[derive(Component)]
struct OmenSprite;

/// Ce qui le salit, par-dessus lui.
#[derive(Component)]
struct BossDirt;

/// Ce qui salit chaque boss, chez lui. Rien ne tient sur le calmar : il vit dans
/// l'eau.
fn soil(kind: Kind) -> Option<Color> {
    let [red, green, blue] = match kind {
        Kind::Scarab => [246, 212, 146], // le sable
        Kind::Queen => [255, 150, 40],   // le pollen
        Kind::Jelly => [128, 74, 56],    // le chocolat
        Kind::Kuro => [184, 176, 188],   // la cendre
        Kind::Captain => [70, 62, 74],   // la poudre de son canon
        Kind::Kraken => return None,
    };
    Some(Color::srgb_u8(red, green, blue))
}

#[derive(Component)]
struct ArmSprite(usize);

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

/// Son nom en grand, quand il entre en scene.
#[derive(Component)]
struct Banner;

#[derive(Component)]
struct BannerLine(bool);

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
            .add_systems(Startup, (spawn_bar, spawn_banner))
            .add_systems(
                PostUpdate,
                (
                    // A l'accueil, tout le niveau reste cache (voir title.rs).
                    (
                        (show_boss, (show_dirt, show_echoes)).chain(),
                        show_arms,
                        show_shots,
                        show_omen,
                        show_gates,
                    )
                        .run_if(resource_equals(OnTitle(false))),
                    show_bar,
                    show_banner,
                ),
            );
    }
}

/// Appele par `spawn_level`. `gates` : les cases des grilles.
pub fn spawn_boss(commands: &mut Commands, art: &BossArt, kind: Kind, gates: &[(Vec2, bool)]) {
    commands.insert_resource(Tries::default());
    let arms = if kind == Kind::Kraken { ARMS } else { 0 };
    for i in 0..arms {
        let atlas = TextureAtlas {
            layout: art.arm_layout.clone(),
            index: 0,
        };
        commands.spawn((
            LevelEntity,
            ArmSprite(i),
            Sprite {
                custom_size: Some(2.0 * TENTACLE.as_vec2()),
                ..Sprite::from_atlas_image(art.arm.clone(), atlas)
            },
            // Derriere le sol, d'ou ils sortent.
            Transform::from_xyz(0.0, 0.0, -0.1),
            Visibility::Hidden,
        ));
    }
    commands.spawn((
        LevelEntity,
        BossSprite,
        Sprite {
            custom_size: Some(Vec2::splat(image_size(kind))),
            ..art.portrait(kind)
        },
        Transform::from_xyz(0.0, 0.0, 2.5),
        children![(
            BossDirt,
            Sprite {
                custom_size: Some(Vec2::splat(image_size(kind))),
                ..Sprite::from_atlas_image(art.dirt.clone(), art.dirt_layout.clone().into())
            },
            Transform::from_xyz(0.0, 0.0, 0.05),
            Visibility::Hidden,
        )],
    ));
    for i in 0..ECHOES {
        commands.spawn((
            LevelEntity,
            Echo(i),
            Sprite {
                custom_size: Some(Vec2::splat(image_size(kind))),
                ..art.portrait(kind)
            },
            Transform::from_xyz(0.0, 0.0, 2.4 - 0.01 * i as f32),
            Visibility::Hidden,
        ));
    }
    for i in 0..=SHOTS + STARS {
        commands.spawn((
            LevelEntity,
            ShotSprite(i),
            Gleam::flame(FIRE, 3.0 * TILE),
            art.small(STAR),
            Transform::from_xyz(0.0, 0.0, 3.4),
            Visibility::Hidden,
        ));
    }
    let atlas = TextureAtlas {
        layout: art.omen_layout.clone(),
        index: 0,
    };
    commands.spawn((
        LevelEntity,
        OmenSprite,
        Gleam::calm(FIRE, 3.0 * TILE, 0.0),
        Sprite {
            custom_size: Some(Vec2::splat(2.0 * OMEN as f32)),
            ..Sprite::from_atlas_image(art.omen.clone(), atlas)
        },
        // Devant tout : lui, ses tirs, et le sol ou il s'enfouit.
        Transform::from_xyz(0.0, 0.0, 3.6),
        Visibility::Hidden,
    ));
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
    mut health: Local<u32>,
    mut tries: ResMut<Tries>,
    mut shake: ResMut<Shake>,
    (mut sfx, mut heard): (MessageWriter<Sfx>, MessageWriter<Heard>),
    mut feats: MessageWriter<Feat>,
    mut embers: Local<f32>,
    mut notices: MessageWriter<Notice>,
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
    // Il vient de prendre un coup, sous les pieds du heros.
    if std::mem::replace(&mut *health, boss.hp) == boss.hp + 1 {
        let place = hero - Vec2::Y * TILE / 2.0;
        Remains::of_boss(boss.kind).scatter(&mut commands, place, 7);
    }
    let before = boss.state;
    let cue = boss.act(hero, step(&time));
    notices.write_batch(boss.news(before, &cue));
    if cue.slam {
        shake.0 = 1.5 * SHAKE_TIME;
        heard.write(Heard(Sfx::Smash, boss.position));
        let feet = boss.position.with_y(boss.floor);
        if boss.state == Mood::Dying {
            let size = size(boss.kind);
            blow_up(&mut commands, boss.kind, boss.position, size, boss.clock);
        } else if boss.state != Mood::Intro {
            raise_dust(&mut commands, feet);
        }
    }
    if !cue.bursts.is_empty() {
        shake.0 = SHAKE_TIME;
        heard.write(Heard(Sfx::Splash, cue.bursts[0]));
        for &place in &cue.bursts {
            raise_dust(&mut commands, place);
        }
    }
    if cue.shoot {
        heard.write(Heard(Sfx::Dash, boss.position));
    }
    if let Some(trick) = cue.omen {
        heard.write(Heard(Sfx::Omen(trick), boss.position));
    }
    if cue.roar {
        shake.0 = 1.5 * SHAKE_TIME;
        let roar = match boss.kind {
            Kind::Kuro => Sfx::Howl,
            _ => Sfx::Bellow,
        };
        heard.write(Heard(roar, boss.position));
        if boss.kind != Kind::Kraken {
            raise_dust(&mut commands, boss.feet());
        } else {
            // Un nuage d'encre, et une gerbe de bulles.
            ink_cloud(&mut commands, boss.position);
            blow_bubbles(&mut commands, boss.position, 9);
        }
    }
    // Seulement des bulles : des gouttes d'encre passeraient pour des tirs.
    for &place in &cue.ink {
        blow_bubbles(&mut commands, place, 7);
    }
    for &place in &cue.puffs {
        raise_dust(&mut commands, place);
    }
    for &place in &cue.smoke {
        for shift in [-16.0, 0.0, 16.0] {
            let place = place + Vec2::new(shift, 0.4 * shift);
            cloud(&mut commands, place, Color::srgb_u8(150, 90, 220));
        }
    }
    for &place in &cue.blasts {
        shake.0 = SHAKE_TIME;
        heard.write(Heard(Sfx::Tnt, place));
        smoke(&mut commands, place);
    }
    // En colere, des flammes montent de lui.
    *embers -= step(&time);
    let hot = boss.furious && boss.is_fighting() && !boss.is_away();
    // Le calmar, lui, perd de l'encre et des bulles. Aussi quand il fonce.
    let squid = boss.kind == Kind::Kraken;
    let rams = squid && boss.state == Mood::Attack && boss.style() == Style::Ram;
    if squid && (hot || rams) && *embers <= 0.0 {
        *embers = if rams { 0.06 } else { 0.3 };
        let turn = time.elapsed_secs() * 9.0;
        let place = boss.position + Vec2::new(58.0 * turn.sin(), -40.0 - 20.0 * turn.cos());
        blow_bubbles(&mut commands, place, 1);
        let toss = Toss {
            velocity: Vec2::new(16.0 * turn.cos(), 24.0),
            gravity: 0.0,
            life: 0.7,
        };
        throw(&mut commands, place, Bit::Dust, INKY, toss);
    }
    if hot && !squid && *embers <= 0.0 {
        *embers = 0.32;
        let turn = time.elapsed_secs() * 9.0;
        let size = size(boss.kind);
        let place = boss.position + Vec2::new(0.5 * size.x * turn.sin(), 0.75 * size.y);
        let toss = Toss {
            velocity: Vec2::new(18.0 * (turn * 1.7).cos(), 60.0),
            gravity: -40.0,
            life: 0.5,
        };
        throw(
            &mut commands,
            place,
            Bit::Flame,
            Color::srgb_u8(255, 120, 50),
            toss,
        );
    }
    if let Some(muzzle) = cue.cannon {
        heard.write(Heard(Sfx::Cannon, muzzle));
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

/// La couleur de l'encre.
const INKY: Color = Color::srgb(0.32, 0.20, 0.52);

/// De l'encre se repand tout autour de lui.
fn ink_cloud(commands: &mut Commands, center: Vec2) {
    for i in 0..10 {
        let way = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 10.0);
        let toss = Toss {
            velocity: way * (90.0 + 30.0 * (i % 3) as f32),
            gravity: 0.0,
            life: 0.7,
        };
        // Autour de lui, pas sur ses yeux.
        throw(commands, center + way * 74.0, Bit::Dust, INKY, toss);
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
    /// Le calmar, loin du fond.
    fn afloat(&self) -> bool {
        let ground = self.floor + size(self.kind).y / 2.0;
        self.kind == Kind::Kraken && self.position.y > ground + 4.0
    }

    fn image(&self, time: f32) -> usize {
        let step = |fps: f32, count: usize| (time * fps) as usize % count;
        let style = self.style();
        let fires = self.fired.0 < 0.2;
        let airborne = self.velocity.y != 0.0;
        let roar = match self.kind {
            Kind::Kraken if self.state != Mood::Idle => pose::FURY + step(12.0, 4),
            _ => pose::ROAR + step(10.0, 2),
        };
        let leap = pose::ATTACK + 2 * usize::from(self.velocity.y < 0.0) + step(8.0, 2);
        match self.state {
            // Il tire sur son tentacule coince.
            Mood::Stunned if style == Style::Grab => pose::WARN + step(8.0, 4),
            Mood::Idle if self.kind == Kind::Kraken && !fires => pose::MOVE + step(9.0, 8),
            Mood::Attack if style == Style::Grab => pose::WARN + step(10.0, 4),
            // Affale, il lui faut le sol sous lui.
            Mood::Stunned | Mood::Hurt | Mood::Dying if self.afloat() => pose::PAIN + step(9.0, 4),
            Mood::Asleep | Mood::Gone => pose::MOVE + 2 * step(1.2, 2),
            // Il se ramasse, puis pousse un cri.
            Mood::Intro if self.clock < 0.4 => pose::WARN + step(12.0, 4),
            Mood::Intro => roar,
            Mood::Rage if self.clock < 0.25 => pose::WARN + step(12.0, 4),
            Mood::Rage => roar,
            Mood::Ready | Mood::Trick => self.trick_image(time),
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
            Mood::Intro | Mood::Rage => {
                let pushed = if self.clock < 0.4 { -0.12 } else { 0.1 };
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
            Mood::Ready => {
                shape = self.gesture(time, (self.clock / 0.3).min(1.0));
            }
            Mood::Trick if self.velocity.y != 0.0 => shape.scale = flight,
            Mood::Trick => shape.scale = stretch(0.04 * (time * 14.0).sin()),
            Mood::Attack => match style {
                Style::Charge => shape.lean = 0.1,
                Style::Fly => {
                    shape.lean = 0.3;
                    shape.scale = stretch(0.06);
                }
                Style::Leap => shape.scale = flight,
                Style::Ram => shape.scale = stretch(0.1),
                Style::Barrage | Style::Grab => {}
            },
            Mood::Stunned if style == Style::Grab => {}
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
        if kick > 0.0 && matches!(self.state, Mood::Idle | Mood::Attack | Mood::Trick) {
            shape.back += 12.0 * kick;
            shape.lean -= 0.12 * kick;
            shape.scale *= stretch(-0.08 * kick);
        }
        shape
    }
}

/// Sa salete suit son image, son sens et sa couleur. Il penche et s'ecrase avec
/// elle : c'est son enfant.
fn show_dirt(
    level: Res<Level>,
    boss: Option<Single<&Sprite, (With<BossSprite>, Without<BossDirt>)>>,
    dirt: Option<Single<(&mut Sprite, &mut Visibility), With<BossDirt>>>,
) {
    let (Some(boss), Some(body), Some(dirt)) = (&level.boss, boss, dirt) else {
        return;
    };
    let (mut sprite, mut visibility) = dirt.into_inner();
    let (Some(degree), Some(color)) = (boss.dirt(), soil(boss.kind)) else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    let image = body.texture_atlas.as_ref().map_or(0, |atlas| atlas.index) % POSES;
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = (boss.kind as usize * DEGREES + degree) * POSES + image;
    }
    sprite.flip_x = body.flip_x;
    sprite.color = tint(color, body.color);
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
    // Sans flashs, il garde la couleur qui previent.
    let blink = is_calm() || blink(clock, 8.0);
    let image = boss.image(clock);
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = first_image(boss.kind) + image;
    }
    sprite.flip_x = !boss.facing_left;
    sprite.color = match boss.state {
        Mood::Asleep => Color::srgb(0.65, 0.62, 0.75),
        Mood::Warn if blink => Color::srgb(1.0, 0.5, 0.45),
        Mood::Hurt | Mood::Dying if blink => Color::srgba(1.0, 1.0, 1.0, 0.35),
        // La couleur de sa ruse : c'est autre chose qui se prepare.
        Mood::Ready if blink => boss.trick().color().mix(&Color::WHITE, 0.3),
        Mood::Rage if blink => Color::srgb(1.0, 0.35, 0.3),
        _ if boss.furious => {
            let pulse = 0.08 * (clock * 6.0).sin();
            Color::srgb(1.0, 0.8 + pulse, 0.76 + pulse)
        }
        _ => Color::WHITE,
    };
    let alpha = sprite.color.alpha() * boss.alpha();
    sprite.color.set_alpha(alpha);
    // Il s'enfonce derriere le sol.
    transform.translation.z = if boss.is_low() { -0.1 } else { 2.5 };
    let shiver = matches!(
        boss.state,
        Mood::Intro | Mood::Warn | Mood::Ready | Mood::Rage | Mood::Dying
    );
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
    let mut height = image_size(boss.kind) / 2.0 - 2.0;
    // Affale, le calmar est au bas de son image ; sinon, ses bras pendent.
    if boss.kind == Kind::Kraken && !(pose::DAZED..pose::ROAR).contains(&image) {
        height -= HANG;
    }
    let middle = turn * Vec3::Y * height * shape.scale.y;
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

/// Quand il file, il laisse des images de lui. Et Kuro a un double.
#[allow(clippy::type_complexity)]
fn show_echoes(
    time: Res<Time>,
    level: Res<Level>,
    body: Option<Single<(&Transform, &Sprite), (With<BossSprite>, Without<Echo>)>>,
    mut echoes: Query<(&Echo, &mut Transform, &mut Sprite, &mut Visibility), Without<BossSprite>>,
    mut past: Local<(f32, VecDeque<(Transform, usize, bool)>)>,
) {
    let (Some(boss), Some(body)) = (&level.boss, body) else {
        past.1.clear();
        return;
    };
    let (place, look) = body.into_inner();
    let image = look.texture_atlas.as_ref().map_or(0, |atlas| atlas.index);
    let (wait, trail) = &mut *past;
    let moving = matches!(boss.state, Mood::Attack | Mood::Trick);
    let fast = moving && !boss.is_low() && boss.velocity.length() > 300.0;
    *wait -= step(&time);
    if *wait <= 0.0 {
        *wait = 0.05;
        if fast {
            trail.push_front((*place, image, look.flip_x));
            trail.truncate(ECHOES);
        } else {
            trail.pop_back();
        }
    }
    let shadow = match boss.kind {
        Kind::Kuro => Color::srgb(0.75, 0.45, 1.0),
        _ => Color::srgb(1.0, 0.75, 0.7),
    };
    for (&Echo(i), mut transform, mut sprite, mut visibility) in &mut echoes {
        let double = boss.double().filter(|_| i == 0);
        let shown = if let Some(double) = double {
            let mut place = *place;
            place.translation.x += double.x - boss.position.x;
            Some((place, image, !look.flip_x, 0.6 * boss.alpha()))
        } else {
            let old = trail.get(i);
            old.map(|&(place, image, flip)| (place, image, flip, 0.36 - 0.1 * i as f32))
        };
        let Some((place, image, flip, alpha)) = shown else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let z = transform.translation.z;
        *transform = place;
        transform.translation.z = z;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = image;
        }
        sprite.flip_x = flip;
        sprite.color = shadow.with_alpha(alpha);
    }
}

fn show_arms(
    time: Res<Time>,
    level: Res<Level>,
    mut sprites: Query<(&ArmSprite, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let Some(boss) = &level.boss else {
        return;
    };
    let clock = time.elapsed_secs();
    for (&ArmSprite(i), mut transform, mut sprite, mut visibility) in &mut sprites {
        let long = boss.arms.get(i).map_or(0.0, |_| boss.arm_length(i));
        if long <= 0.0 {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        let arm = boss.arms[i];
        let limp = matches!(boss.state, Mood::Stunned | Mood::Hurt);
        // Ce qui depasse du sol. Replie, il fait la moitie de l'image.
        let tall = 2.0 * TENTACLE.y as f32;
        let hidden = if limp {
            (1.0 - long / ARM_STUCK) * tall / 2.0
        } else {
            tall - 6.0 - long
        };
        let shift = tall / 2.0 - hidden;
        transform.translation.x = arm.x;
        transform.translation.y = if arm.down {
            boss.roof - shift
        } else {
            boss.floor + shift
        };
        sprite.flip_y = arm.down;
        sprite.flip_x = i % 2 == 1;
        let image = if limp {
            WHIPS + (clock * 7.0) as usize % STUCKS
        } else {
            (clock * 15.0 + 3.0 * i as f32) as usize % WHIPS
        };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = image;
        }
    }
}

/// Le feu, les boulets enflammes et les etoiles brillent ; pas les pierres.
fn shot_gleam(image: usize) -> Gleam {
    const FIRES: [usize; 6] = [
        ShotKind::Fire as usize,
        BARS + 2,
        FLASH,
        FLASH + 1,
        BLAST,
        BLAST + 1,
    ];
    match image {
        STAR => Gleam::calm(GOLD, 2.4 * TILE, 0.4),
        image if FIRES.contains(&image) => Gleam::flame(FIRE, 3.0 * TILE),
        _ => Gleam::calm(FIRE, TILE, 0.0),
    }
}

fn show_shots(
    time: Res<Time>,
    level: Res<Level>,
    mut sprites: Query<(
        &ShotSprite,
        &mut Transform,
        &mut Sprite,
        &mut Visibility,
        &mut Gleam,
    )>,
) {
    let Some(boss) = &level.boss else {
        return;
    };
    let clock = time.elapsed_secs();
    let extras = boss.extras(clock);
    for (&ShotSprite(i), mut transform, mut sprite, mut visibility, mut gleam) in &mut sprites {
        let shown = if let Some(shot) = boss.shots.get(i).filter(|_| i < SHOTS) {
            let angle = match shot.kind {
                ShotKind::Sting => shot.velocity.to_angle(),
                ShotKind::Wave | ShotKind::Shell | ShotKind::Blob | ShotKind::Blast => 0.0,
                ShotKind::Rock | ShotKind::Fire | ShotKind::Ball | ShotKind::Ink => clock * 7.0,
                // Elle roule dans le sens ou elle va.
                ShotKind::Dung => -shot.age * shot.velocity.x / 14.0,
                ShotKind::Candy => 5.0 * shot.age,
                ShotKind::Keg if shot.velocity == Vec2::ZERO => 0.12 * (clock * 40.0).sin(),
                ShotKind::Keg => -6.0 * shot.age * shot.velocity.x.signum(),
                // Leurs dessins regardent chacun d'un cote : voir `flip_x`.
                ShotKind::Bee | ShotKind::Hook => 0.0,
            };
            // Le feu et les ondes palpitent.
            let scale = match shot.kind {
                ShotKind::Wave | ShotKind::Fire | ShotKind::Ink => {
                    1.0 + 0.15 * (clock * 18.0 + i as f32).sin()
                }
                ShotKind::Dung => 1.1,
                ShotKind::Blast => 2.4 + 3.0 * shot.age,
                _ => 1.0,
            };
            // L'abeille regarde a droite, le crochet s'ouvre a gauche.
            sprite.flip_x = match shot.kind {
                ShotKind::Bee => shot.velocity.x < 0.0,
                ShotKind::Hook => shot.position.x > shot.from.x,
                _ => false,
            };
            Some((shot.image(), shot.position, angle, scale))
        } else if let Some(&(image, place, scale)) = i
            .checked_sub(boss.shots.len())
            .and_then(|i| extras.get(i))
            .filter(|_| i < SHOTS)
        {
            sprite.flip_x = false;
            Some((image, place, 0.0, scale))
        } else if i == SHOTS + STARS {
            // Seulement pour un canon.
            let (age, muzzle) = boss.fired;
            let shown = boss.kind == Kind::Captain && age < 0.12;
            shown.then(|| (FLASH + usize::from(age > 0.06), muzzle, 0.0, 1.5))
        } else if i >= SHOTS && boss.state == Mood::Stunned {
            // Des etoiles tournent au-dessus de sa tete.
            let turn = clock * 5.0 + (i - SHOTS) as f32 * std::f32::consts::TAU / STARS as f32;
            // Ou du tentacule a frapper.
            let (center, reach) = boss.stuck_arm().unwrap_or((boss.position, size(boss.kind)));
            let top = reach.y / 2.0 + 26.0;
            let place = center + Vec2::new(turn.cos() * 34.0, top + turn.sin() * 8.0);
            Some((STAR, place, 0.0, 0.6))
        } else {
            None
        };
        let Some((image, place, angle, scale)) = shown else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        gleam.set_if_neq(shot_gleam(image));
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = image;
        }
        transform.translation.x = place.x;
        transform.translation.y = place.y;
        transform.rotation = Quat::from_rotation_z(angle);
        transform.scale = Vec3::splat(scale);
    }
}

/// Son bord s'allume, en rythme.
fn show_omen(
    time: Res<Time>,
    level: Res<Level>,
    badge: Option<
        Single<(&mut Transform, &mut Sprite, &mut Visibility, &mut Gleam), With<OmenSprite>>,
    >,
) {
    let (Some(boss), Some(badge)) = (&level.boss, badge) else {
        return;
    };
    let (mut transform, mut sprite, mut visibility, mut gleam) = badge.into_inner();
    let Some(omen) = boss.omen() else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    gleam.set_if_neq(Gleam::calm(
        omen.trick.color(),
        3.0 * TILE,
        0.5 * omen.alpha,
    ));
    let lit = usize::from(blink(time.elapsed_secs(), 6.0));
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = lit * TRICKS + omen.trick as usize;
    }
    sprite.color.set_alpha(omen.alpha);
    transform.translation.x = omen.place.x;
    transform.translation.y = omen.place.y;
    transform.scale = Vec3::splat(omen.scale);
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

fn spawn_banner(mut commands: Commands) {
    commands
        .spawn((
            Banner,
            Visibility::Hidden,
            BackgroundColor(Color::srgba(0.05, 0.03, 0.10, 0.72)),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(24.0),
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::vertical(Val::Px(14.0)),
                ..default()
            },
        ))
        .with_children(|banner| {
            let gold = Color::srgb(1.0, 0.80, 0.25);
            banner.spawn((BannerLine(true), label("", LARGE, gold)));
            banner.spawn((BannerLine(false), label("", MEDIUM, Color::WHITE)));
        });
}

/// Il arrive par la gauche, attend, et repart par la droite.
fn show_banner(
    level: Res<Level>,
    on_title: Res<OnTitle>,
    state: Res<State<AppState>>,
    banner: Single<(&mut Node, &mut Visibility), With<Banner>>,
    mut lines: Query<(&BannerLine, &mut Text)>,
) {
    let (mut node, mut visibility) = banner.into_inner();
    let boss = level.boss.as_ref().filter(|boss| boss.state == Mood::Intro);
    let playing = *state.get() == AppState::Playing && !on_title.0;
    let Some(boss) = boss.filter(|_| playing) else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    // Le calmar flotte en haut : son nom passe dessous.
    node.top = Val::Percent(if boss.kind == Kind::Kraken {
        64.0
    } else {
        24.0
    });
    let ease = |t: f32| 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3);
    let arrives = ease(boss.clock / 0.35) - 1.0;
    let leaves = 1.0 - ease((INTRO - boss.clock) / 0.3);
    node.left = Val::Percent(100.0 * (arrives + leaves));
    for (line, mut text) in &mut lines {
        let words = if line.0 { boss.name() } else { boss.title() };
        text.set_if_neq(Text(words.into()));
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
            // Plus vive quand il est en colere.
            if boss.furious {
                Color::srgb(1.0, 0.50, 0.12)
            } else {
                Color::srgb(0.90, 0.25, 0.25)
            }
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

    /// Un combat entier, sans coup recu puis a la moitie de sa vie : chaque boss
    /// annonce son entree, ses attaques, ses ruses et sa colere.
    #[test]
    fn fights_are_told() {
        for kind in [
            Kind::Scarab,
            Kind::Queen,
            Kind::Jelly,
            Kind::Kuro,
            Kind::Captain,
            Kind::Kraken,
        ] {
            let mut boss = Boss::new(kind, 0.0, 20.0 * TILE, 0.0, 15.0 * TILE);
            let mut news = Vec::new();
            let mut fight = |boss: &mut Boss, seconds: i32| {
                for frame in 0..seconds * 60 {
                    let x = (8.0 + 3.0 * (frame as f32 / 90.0).sin()) * TILE;
                    let before = boss.state;
                    let cue = boss.act(Vec2::new(x, 20.0), DT);
                    news.extend(boss.news(before, &cue));
                }
            };
            fight(&mut boss, 40);
            // Assez de coups pour le mettre en colere, sans le battre.
            while !boss.furious && boss.hp > 1 {
                boss.wound();
                fight(&mut boss, 5);
            }
            fight(&mut boss, 10);
            let count = |wanted: What| news.iter().filter(|news| news.tells(wanted)).count();
            assert_eq!(count(What::BossEnters), 1, "{kind:?}");
            assert_eq!(count(What::BossRages), 1, "{kind:?}");
            assert!(count(What::BossTrick) >= 2, "{kind:?}");
            assert!(count(What::BossStunned) >= 1, "{kind:?}");
            let styles = [
                Style::Charge,
                Style::Fly,
                Style::Leap,
                Style::Barrage,
                Style::Grab,
                Style::Ram,
            ];
            let prepares = styles.map(|style| count(What::BossPrepares(style)));
            assert!(prepares.iter().sum::<usize>() >= 2, "{kind:?}");
        }
    }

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

    /// Un combat le salit sans jamais le nettoyer. Chacun a ses images, sauf le
    /// calmar.
    #[test]
    fn a_long_fight_makes_him_dirty() {
        let png = std::fs::read("assets/bosses_dirt.png").unwrap();
        let size = [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()));
        let rows = (Kind::Captain as usize + 1) * DEGREES;
        let side = IMAGE + 2;
        assert_eq!(size, [side * POSES as u32, side * rows as u32]);
        assert!(soil(Kind::Scarab).is_some() && soil(Kind::Kraken).is_none());

        let mut boss = Boss::new(Kind::Scarab, 0.0, 600.0, 0.0, 400.0);
        assert_eq!(boss.dirt(), None);
        boss.mess = DIRTY[1] - 1;
        assert_eq!(boss.dirt(), Some(0));
        boss.attacks = 2;
        boss.wound();
        assert_eq!((boss.attacks, boss.dirt()), (0, Some(1)));
        boss.mess = 50;
        assert_eq!(boss.dirt(), Some(DEGREES - 1));
        // Il se rendort : ses blessures restent, sa salete aussi.
        boss.reset();
        assert_eq!(boss.dirt(), Some(DEGREES - 1));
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
                (11, true),
                (11, false),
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
            Kind::Kraken,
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
        let size = |name: &str| {
            let png = std::fs::read(format!("assets/{name}.png")).unwrap();
            [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()))
        };
        let kraken = KRAKEN + 2;
        assert_eq!(size("kraken"), [kraken * KRAKEN_POSES as u32, kraken]);
        let arm = TENTACLE + 2;
        assert_eq!(size("kraken_arm"), [arm.x * (WHIPS + STUCKS) as u32, arm.y]);
        assert_eq!(size("boss_shots"), [18 * CELLS as u32, 18]);
    }

    /// Deux tentacules, puis la tete, a toutes les difficultes. Un tentacule
    /// ne blesse que deploye, et on ne frappe que celui qui est coince.
    #[test]
    fn the_squid_loses_its_arms_then_its_head() {
        for (difficulty, order) in [
            (Difficulty::Easy, "AAHAH"),
            (Difficulty::Medium, "AAHAAH"),
            (Difficulty::Hard, "AAHAAAH"),
        ] {
            let mut boss = Boss::new(Kind::Kraken, 0.0, 768.0, 64.0, 400.0);
            boss.adapt(difficulty);
            let hero = Vec2::new(100.0, 80.0);
            boss.act(hero, DT);
            for part in order.chars() {
                let mut whipped = false;
                while boss.state != Mood::Stunned {
                    boss.act(hero, DT);
                    if boss.state == Mood::Attack && part == 'A' && boss.clock > ARM_OUT {
                        whipped = true;
                        let (center, _) = boss.arm_area(0);
                        let touch = boss.clone().touch(center, Vec2::X, Blow::default());
                        assert!(boss.arm_length(0) < 40.0 || touch == Some(Touch::Hurt));
                    }
                }
                assert_eq!(whipped, part == 'A');
                (0..60).for_each(|_| _ = boss.act(hero, DT));
                let arm = boss.stuck_arm();
                assert_eq!(arm.is_some(), part == 'A', "{difficulty:?}");
                let (center, reach) = arm.unwrap_or((boss.position, size(boss.kind)));
                // En nageant contre lui, rien ; en tombant dessus, touche.
                let beside = boss.touch(center, Vec2::X, Blow::default());
                assert_eq!(beside, None);
                let above = center + Vec2::Y * reach.y / 2.0;
                let hit = boss.touch(above, Vec2::NEG_Y, Blow::default());
                assert_eq!(hit, Some(Touch::Hit));
                // Affale seulement s'il est au fond.
                assert_eq!(boss.image(0.0) >= pose::PAIN, part == 'A');
            }
            assert_eq!(boss.state, Mood::Dying);
        }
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
