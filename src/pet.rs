//! Le compagnon achete dans la boutique : il suit le chemin du heros, un peu
//! en retrait. Il ne touche a rien et ne craint rien.

use std::{
    collections::VecDeque,
    f32::consts::{PI, TAU},
    ops::Range,
};

use bevy::prelude::*;

use crate::{
    art::Art,
    breath::Lungs,
    cuddle::Cuddle,
    dirt::Dirt,
    finish::Stage,
    game::{Game, Status},
    level::{Level, LevelEntity},
    particles::puff,
    physics::{TILE, step},
    pipe,
    player::{PLAYER_SIZE, Player},
    prints::Walk,
    shop::Wardrobe,
    sound::Sfx,
    times::LevelTime,
};

/// Images par compagnon dans pets.png (voir generate_pets.py).
pub const FRAMES: usize = 40;
/// Celle qui le represente dans la boutique : debout.
pub const PORTRAIT: usize = image::STAND;
/// La premiere image de chaque animation.
pub mod image {
    pub const WALK: usize = 0; // 6 images
    pub const STAND: usize = 6; // 4 images
    pub const BLINK: usize = 10;
    pub const SIT: usize = 11; // 2 images
    pub const TRICK: usize = 13; // 4 images
    pub const SLEEP: usize = 17; // 4 images
    pub const JUMP: usize = 21;
    pub const FALL: usize = 22;
    pub const LAND: usize = 23;
    pub const PLAY: usize = 24; // 8 images
    pub const JOY: usize = 32; // 4 images
    pub const YAWN: usize = 36; // 4 images
}
/// Sans bouger, il s'assoit, fait son tour, joue, baille, puis s'endort un peu
/// apres le heros. Entre deux, il est assis.
const SIT_AFTER: f32 = 3.0;
/// Son tour : le chien halete, la chouette tourne la tete, le dragon crache...
const TRICK: Range<f32> = 4.2..5.7;
/// Son jeu : le chien invite a jouer, le renardeau plonge le museau dans le sol,
/// le pingouin glisse sur le ventre, le dragon fait un looping...
const PLAY: Range<f32> = 6.9..8.9;
const YAWN: Range<f32> = 9.8..11.4;
const SLEEP_AFTER: f32 = YAWN.end;
/// Une bonne nouvelle : il saute de joie ce temps-la, des qu'il s'arrete, si ce
/// n'est pas trop tard.
const JOY_TIME: f32 = 1.2;
const JOY_LASTS: f32 = 3.0;
/// Combien de fois de suite, par compagnon.
const TRICK_TURNS: [f32; 8] = [3.0, 2.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0];
/// Il flechit les pattes en touchant le sol, s'il est reste assez en l'air.
const LANDING: f32 = 0.1;
const REAL_JUMP: f32 = 0.15;
/// Vitesse a laquelle ceux qui volent se posent et redecollent.
const LIFT_SPEED: f32 = 40.0;
/// Ceux qui volent : la chouette, le fantome et le dragon.
const FLYING: [usize; 3] = [5, GHOST, DRAGON];
const GHOST: usize = 6;
const DRAGON: usize = 7;
/// La moitie de son image.
const HALF: f32 = 16.0;

/// Leur bouche (voir `Pet::mouth`), dans l'ordre de la boutique.
const MOUTHS: [Option<Vec2>; 8] = [
    Some(Vec2::new(18.0, -1.0)),
    Some(Vec2::new(17.0, -4.0)),
    Some(Vec2::new(17.0, -3.0)),
    Some(Vec2::new(18.0, -2.0)),
    Some(Vec2::new(8.0, -2.0)),
    Some(Vec2::new(4.0, -5.0)),
    None,
    Some(Vec2::new(18.0, -3.0)),
];

/// Juste derriere le heros.
const DEPTH: f32 = 2.9;
/// Distance gardee derriere le heros.
const GAP: f32 = 42.0;
/// La meme, derriere les neuf queues : elles ne doivent pas se melanger.
const TAILS_GAP: f32 = 54.0;
/// Derriere le loup.
const WOLF_GAP: f32 = 84.0;
/// Il ne saute pas quand le heros saute sur place, mais suit au-dela.
const TOO_HIGH: f32 = 5.0 * TILE;
/// Vitesse, et ce qui s'y ajoute par unite de retard.
const SPEED: f32 = 200.0;
const HURRY: f32 = 4.0;
/// Celle a laquelle il vient se faire caresser.
const NESTLE: f32 = 80.0;
/// Le heros ne va jamais aussi loin en une image : c'est un portail ou une
/// reapparition.
const JUMP_CUT: f32 = 2.0 * TILE;

/// Un endroit ou le heros est passe, et la plateforme qui le portait.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Place {
    at: Vec2,
    riding: Option<usize>,
}

impl Place {
    /// La meme place, un peu plus loin sur le cote.
    fn beside(self, x: f32) -> Self {
        Self {
            at: self.at + Vec2::X * x,
            ..self
        }
    }

    /// Y a-t-il la place, et de quoi se tenir debout ?
    fn is_free(&self, level: &Level, time: f32) -> bool {
        let on_platform = self.riding.is_none_or(|index| {
            let platform = &level.platforms[index];
            (self.at.x - platform.top(time).x).abs() < platform.width / 2.0
        });
        on_platform && !level.is_ground(self.at) && self.holds(level, time)
    }

    /// Peut-on s'y tenir debout ?
    fn holds(&self, level: &Level, time: f32) -> bool {
        if let Some(index) = self.riding {
            return level.platform_present(&level.touched, index, time);
        }
        let feet = self.at.y - PLAYER_SIZE.y / 2.0 - 1.2;
        [-10.0, 0.0, 10.0]
            .into_iter()
            .any(|x| level.is_ground(Vec2::new(self.at.x + x, feet)))
    }
}

#[derive(Component)]
#[require(Walk, Lungs, Dirt)]
pub struct Pet {
    /// Le numero du compagnon : sa ligne dans pets.png.
    kind: usize,
    /// La distance a garder, selon la tenue du heros.
    gap: f32,
    place: Place,
    /// Le chemin du heros, du plus ancien au plus recent.
    trail: VecDeque<Place>,
    /// La derniere place du heros.
    hero: Vec2,
    /// L'instant de l'image d'avant, pour suivre les plateformes.
    before: f32,
    left: bool,
    /// Temps depuis son dernier pas.
    still: f32,
    /// Monte-t-il ?
    rising: bool,
    /// Temps passe en l'air, et temps depuis qu'il a touche le sol.
    air: f32,
    landed: f32,
    /// Part de sa hauteur de vol : 0 quand il s'est pose pour dormir.
    lift: f32,
    body: Body,
    /// Le temps de joie qui reste, et depuis quand il l'attend.
    joy: f32,
    waited: f32,
}

/// Son corps est souple : il s'etire en sautant, s'ecrase en touchant le sol,
/// se penche en courant, et pivote en se retournant.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Body {
    /// De combien il est etire (ou ecrase, sous 0) ; un ressort le ramene.
    stretch: f32,
    speed: f32,
    /// Son inclinaison, le nez en l'air au-dessus de 0.
    lean: f32,
    /// Ou en est son demi-tour, de 0 a 1.
    turn: f32,
    left: bool,
}

/// Le ressort : sa raideur, et ce qui l'arrete.
const SPRING: f32 = 420.0;
const DAMPING: f32 = 15.0;
const MOST: f32 = 0.28;
const TURN_TIME: f32 = 0.13;

impl Default for Body {
    fn default() -> Self {
        Self {
            stretch: 0.0,
            speed: 0.0,
            lean: 0.0,
            turn: 1.0,
            left: false,
        }
    }
}

impl Body {
    /// Un coup : il s'etire (ou s'ecrase, sous 0).
    fn kick(&mut self, force: f32) {
        self.speed = force;
    }

    fn advance(&mut self, lean: f32, left: bool, dt: f32) {
        self.speed += (-SPRING * self.stretch - DAMPING * self.speed) * dt;
        self.stretch = (self.stretch + self.speed * dt).clamp(-MOST, MOST);
        self.lean += (lean - self.lean) * (1.0 - (-14.0 * dt).exp());
        if std::mem::replace(&mut self.left, left) != left {
            self.turn = 0.0;
        }
        self.turn = (self.turn + dt / TURN_TIME).min(1.0);
    }

    /// Plus il est haut, plus il est mince.
    fn scale(&self) -> Vec2 {
        let turn = 0.4 + 0.6 * (self.turn * PI / 2.0).sin();
        Vec2::new((1.0 - 0.8 * self.stretch) * turn, 1.0 + self.stretch)
    }
}

/// Ces bruits-la le rejouissent aussi.
fn is_good_news(sfx: &Sfx) -> bool {
    matches!(
        sfx,
        Sfx::Medal | Sfx::Checkpoint | Sfx::Star | Sfx::Heart | Sfx::Achievement
    )
}

impl Pet {
    /// Il est content : il sursaute, puis saute de joie une fois arrete.
    fn rejoice(&mut self) {
        (self.joy, self.waited) = (JOY_TIME, 0.0);
        self.body.kick(4.0);
        // Ca le reveille.
        self.still = self.still.min(0.5);
    }

    /// Ou en est sa joie, de 0 a 1, s'il est arrete.
    fn celebrate(&mut self, rests: bool, dt: f32) -> Option<f32> {
        if self.joy <= 0.0 {
            return None;
        }
        if !rests {
            self.waited += dt;
            if self.waited > JOY_LASTS {
                self.joy = 0.0;
            }
            return None;
        }
        self.joy -= dt;
        // Son tour et sa sieste attendront.
        self.still = self.still.min(0.5);
        Some((1.0 - self.joy / JOY_TIME).clamp(0.0, 1.0))
    }

    /// Le bas de ses pattes, et son numero, s'il marche.
    pub fn feet(&self) -> Option<(Vec2, usize)> {
        let feet = self.place.at - Vec2::Y * PLAYER_SIZE.y / 2.0;
        (!FLYING.contains(&self.kind)).then_some((feet, self.kind))
    }

    /// Ou est sa bouche, depuis le milieu de son image et devant lui. Le petit
    /// fantome ne respire pas.
    pub fn mouth(&self) -> Option<Vec2> {
        MOUTHS[self.kind]
    }

    /// Rien n'accroche au petit fantome : tout passe au travers.
    pub fn stays_clean(&self) -> bool {
        self.kind == GHOST
    }

    /// Le milieu de son corps, et depuis quand il n'a pas bouge.
    pub fn rest(&self) -> (Vec2, f32) {
        (self.place.at, self.still)
    }

    #[cfg(test)]
    pub fn resting(kind: usize, hero: Vec2, level: &Level) -> Self {
        Self::new(kind, GAP, hero, level, 0.0)
    }

    #[cfg(test)]
    pub fn wait(&mut self, seconds: f32) {
        self.still += seconds;
    }

    fn new(kind: usize, gap: f32, hero: Vec2, level: &Level, time: f32) -> Self {
        let mut pet = Self {
            kind,
            gap,
            place: Place {
                at: hero,
                riding: None,
            },
            trail: VecDeque::new(),
            hero,
            before: time,
            left: false,
            still: 1.0,
            rising: false,
            air: 0.0,
            landed: LANDING,
            lift: 1.0,
            body: Body::default(),
            joy: 0.0,
            waited: 0.0,
        };
        pet.appear(hero, level, time);
        pet
    }

    /// A cote du heros s'il y a la place, sinon au meme endroit.
    fn appear(&mut self, hero: Vec2, level: &Level, time: f32) {
        self.trail.clear();
        let here = Place {
            at: hero,
            riding: None,
        };
        self.place = [-self.gap, self.gap, -GAP, GAP]
            .map(|x| here.beside(x))
            .into_iter()
            .find(|place| place.is_free(level, time))
            .unwrap_or(here);
    }

    /// Le heros peut-il le toucher, a peu pres sans bouger ?
    pub fn is_beside(&self, hero: Vec2) -> bool {
        let gap = (self.place.at - hero).abs();
        gap.x < self.gap + 14.0 && gap.y < 12.0
    }

    /// Il vient se mettre a cette distance du heros, tourne vers lui, s'il y a la
    /// place. Vrai quand il y est.
    fn nestle(&mut self, hero: Vec2, gap: f32, level: &Level, time: f32, dt: f32) -> bool {
        // Ca le reveille.
        self.still = self.still.min(0.5);
        let away = self.place.at.x - hero.x;
        self.left = away > 0.0;
        let side = if away > 0.0 { 1.0 } else { -1.0 };
        let way = hero.x + side * gap - self.place.at.x;
        let reach = NESTLE * dt;
        let next = self.place.beside(way.clamp(-reach, reach));
        if next.is_free(level, time) {
            self.place = next;
        }
        way.abs() <= reach
    }

    /// Avance d'une image. Repond vrai s'il a du reapparaitre pres du heros.
    fn follow(
        &mut self,
        hero: Vec2,
        riding: Option<usize>,
        level: &Level,
        time: f32,
        dt: f32,
    ) -> bool {
        // Les plateformes emportent ceux qui sont dessus.
        let before = std::mem::replace(&mut self.before, time);
        for place in self.trail.iter_mut().chain([&mut self.place]) {
            if let Some(index) = place.riding {
                place.at += level.platform_shift(&level.touched, index, time, time - before);
            }
        }

        let step = hero.distance(std::mem::replace(&mut self.hero, hero));
        let cut = step > JUMP_CUT;
        if cut {
            self.appear(hero, level, time);
        }
        let here = Place { at: hero, riding };
        let hero_stands = here.holds(level, time);
        self.remember(here, hero_stands, level, time);

        let start = self.place.at;
        let mut budget = (SPEED + HURRY * self.length()) * dt;
        while budget > 0.0 && !self.may_stop(hero, hero_stands, level, time) {
            let Some(&next) = self.trail.front() else {
                break;
            };
            let gap = next.at - self.place.at;
            if gap.length() <= budget {
                budget -= gap.length();
                self.place = next;
                self.trail.pop_front();
            } else {
                self.place = Place {
                    at: self.place.at + gap.normalize() * budget,
                    riding: self.place.riding.filter(|_| next.riding.is_some()),
                };
                budget = 0.0;
            }
        }

        if hero_stands && step < 0.1 && self.place.riding == riding {
            self.step_aside(here, level, time, SPEED * dt);
        }

        let moved = self.place.at - start;
        if moved.length() > 0.1 {
            self.still = 0.0;
            self.rising = moved.y > 0.0;
        } else {
            self.still += dt;
        }
        // En marche, il regarde devant lui ; a l'arret, le heros.
        let toward = if self.still == 0.0 {
            moved.x
        } else {
            hero.x - self.place.at.x
        };
        if toward.abs() > 0.1 {
            self.left = toward < 0.0;
        }
        cut
    }

    /// Arrive au meme endroit que le heros arrete, il serait cache derriere
    /// lui : il s'ecarte.
    fn step_aside(&mut self, here: Place, level: &Level, time: f32, reach: f32) {
        let gap = self.place.at - here.at;
        if gap.y.abs() > 1.5 || gap.x.abs() >= self.gap - 6.0 {
            return;
        }
        // Du cote ou il est deja, si possible.
        let side = if gap.x > 0.1 { 1.0 } else { -1.0 };
        let (far, near) = (side * self.gap, side * GAP);
        let goal = [far, -far, near, -near]
            .map(|x| here.beside(x))
            .into_iter()
            .find(|place| place.is_free(level, time));
        if let Some(goal) = goal {
            let way = goal.at.x - self.place.at.x;
            self.place.at.x += way.clamp(-reach, reach);
            self.place.at.y = here.at.y;
        }
    }

    /// Ajoute la place du heros au chemin, sans garder les boucles : apres un
    /// saut sur place ou un demi-tour, le chemin repart du premier passage.
    fn remember(&mut self, here: Place, stands: bool, level: &Level, time: f32) {
        let same = |place: &Place| place.at.distance(here.at) < 6.0 && place.holds(level, time);
        if stands {
            if same(&self.place) {
                self.trail.clear();
            } else if let Some(first) = self.trail.iter().position(same) {
                self.trail.truncate(first);
            }
        }
        let last = self.trail.back().unwrap_or(&self.place);
        if last.at.distance(here.at) > 1.0 {
            self.trail.push_back(here);
        }
    }

    /// Longueur du chemin qui reste.
    fn length(&self) -> f32 {
        let mut from = self.place.at;
        self.trail
            .iter()
            .map(|place| std::mem::replace(&mut from, place.at).distance(place.at))
            .sum()
    }

    fn may_stop(&self, hero: Vec2, hero_stands: bool, level: &Level, time: f32) -> bool {
        let gap = (hero - self.place.at).abs();
        if self.place.holds(level, time) {
            // Il le rejoint si le heros s'est pose plus haut ou plus bas.
            gap.x <= self.gap && gap.y <= if hero_stands { 20.0 } else { TOO_HIGH }
        } else {
            // En l'air ou dans l'eau, il attend seulement si le heros y est.
            !hero_stands && gap.length() <= self.gap
        }
    }
}

/// L'image de la marche, ou du vol : six pas, ou un battement d'ailes.
pub fn walk(kind: usize, clock: f32) -> usize {
    let fps = if FLYING.contains(&kind) { 14.0 } else { 18.0 };
    kind * FRAMES + image::WALK + (clock * fps) as usize % 6
}

/// L'image d'un compagnon arrete depuis ce temps, dans les menus, et sa hauteur :
/// ceux qui volent se posent en baillant.
pub fn rest(kind: usize, clock: f32, still: f32) -> (usize, f32) {
    let lift = 1.0 - part(&YAWN, still);
    let image = frame(kind, clock, Mood::Resting(still), true);
    (image, height(kind, clock) * lift)
}

/// A la boutique, il montre tout ce qu'il sait faire : il marche, fait son tour,
/// marche, joue, puis se rejouit.
pub fn show_off(kind: usize, clock: f32) -> usize {
    let (tricks, plays) = (TRICK.end - TRICK.start, PLAY.end - PLAY.start);
    let mood = match clock % 9.5 {
        t if (2.0..2.0 + tricks).contains(&t) => Mood::Resting(TRICK.start + t - 2.0),
        t if (5.0..5.0 + plays).contains(&t) => Mood::Resting(PLAY.start + t - 5.0),
        t if t >= 8.2 => Mood::Happy,
        _ => Mood::Moving,
    };
    frame(kind, clock, mood, true)
}

/// Ou en est-on dans ce moment : 0 avant, 1 apres.
fn part(when: &Range<f32>, still: f32) -> f32 {
    ((still - when.start) / (when.end - when.start)).clamp(0.0, 1.0)
}

/// Ce que fait le compagnon.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Mood {
    Moving,
    /// En l'air : monte-t-il ?
    Jumping(bool),
    /// Il vient de toucher le sol.
    Landing,
    /// Au sol, sans bouger depuis ce temps.
    Resting(f32),
    /// On le caresse, ou il fete quelque chose.
    Happy,
}

/// L'image de son tour, de son jeu ou de son baillement, s'il en est la.
fn act(kind: usize, still: f32) -> Option<usize> {
    let step = |when: &Range<f32>, count: f32| (part(when, still) * count) as usize;
    if TRICK.contains(&still) {
        Some(image::TRICK + step(&TRICK, 4.0 * TRICK_TURNS[kind]) % 4)
    } else if PLAY.contains(&still) {
        Some(image::PLAY + step(&PLAY, 8.0).min(7))
    } else if YAWN.contains(&still) {
        Some(image::YAWN + step(&YAWN, 4.0).min(3))
    } else {
        None
    }
}

/// Pendant son jeu, le dragon fait un looping : son angle, et son ecart.
fn looping(kind: usize, still: f32) -> (f32, Vec2) {
    // Il souffle a la fin.
    let turn = part(&(PLAY.start..PLAY.end - 0.5), still);
    if kind != DRAGON || turn == 0.0 || turn == 1.0 {
        return (0.0, Vec2::ZERO);
    }
    let angle = TAU * turn * turn * (3.0 - 2.0 * turn);
    let radius = 15.0;
    (angle, radius * Vec2::new(angle.sin(), 1.0 - angle.cos()))
}

/// L'image a montrer. `low` : il est pose, et peut dormir.
fn frame(kind: usize, clock: f32, mood: Mood, low: bool) -> usize {
    let cycle = |first: usize, count: usize, fps: f32| first + (clock * fps) as usize % count;
    let flies = FLYING.contains(&kind);
    let blinks = clock % 2.9 < 0.15;
    let image = match mood {
        Mood::Happy => cycle(image::JOY, 4, 8.0),
        Mood::Resting(still) if still > SLEEP_AFTER && low => cycle(image::SLEEP, 4, 2.0),
        Mood::Resting(still) if let Some(image) = act(kind, still) => image,
        Mood::Resting(_) if flies && blinks => image::BLINK,
        Mood::Resting(still) if !flies => match still {
            ..SIT_AFTER if blinks => image::BLINK,
            ..SIT_AFTER => cycle(image::STAND, 4, 5.0),
            _ => cycle(image::SIT, 2, 3.0),
        },
        Mood::Jumping(true) if !flies => image::JUMP,
        Mood::Jumping(false) if !flies => image::FALL,
        Mood::Landing if !flies => image::LAND,
        _ => return walk(kind, clock),
    };
    kind * FRAMES + image
}

/// Ceux qui volent flottent un peu au-dessus du sol.
pub fn height(kind: usize, clock: f32) -> f32 {
    if FLYING.contains(&kind) {
        12.0 + 4.0 * (clock * 3.0).sin()
    } else {
        0.0
    }
}

/// De combien il se penche : le nez vers la ou il va.
fn lean(kind: usize, speed: Vec2, mood: Mood) -> f32 {
    let ahead = (speed.x.abs() / 260.0).min(1.0);
    match mood {
        Mood::Moving if FLYING.contains(&kind) => -0.24 * ahead,
        // Il suit la pente.
        Mood::Moving if speed.x.abs() > 20.0 => (speed.y / speed.x.abs()).atan().clamp(-0.6, 0.6),
        Mood::Jumping(_) => (speed.y / 900.0).clamp(-0.3, 0.3),
        _ => 0.0,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn pet_movement(
    mut commands: Commands,
    clock: Res<Time>,
    time: Res<LevelTime>,
    art: Res<Art>,
    level: Res<Level>,
    game: Res<Game>,
    wardrobe: Res<Wardrobe>,
    hero: Single<(&Transform, &Player, &Cuddle), Without<Pet>>,
    mut pets: Query<(&mut Pet, &mut Transform, &mut Sprite)>,
    mut heard: MessageReader<Sfx>,
) {
    let (hero, player, cuddle) = hero.into_inner();
    let place = hero.translation.truncate();
    let now = time.seconds();
    let good_news = heard.read().filter(|sfx| is_good_news(sfx)).count() > 0;
    let gap = if player.wolf || player.mount {
        WOLF_GAP
    } else if wardrobe.has_tails() {
        TAILS_GAP
    } else {
        GAP
    };
    let Ok((mut pet, mut transform, mut sprite)) = pets.single_mut() else {
        if let Some(kind) = wardrobe.pet() {
            commands.spawn((
                LevelEntity,
                Pet::new(kind, gap, place, &level, now),
                art.pets.sprite(walk(kind, 0.0)),
                // Il prend sa place a l'image suivante.
                Transform::from_xyz(place.x, -1000.0, DEPTH),
            ));
        }
        return;
    };
    let cuddled = cuddle.gap(player);
    pet.gap = cuddled.unwrap_or(gap);
    // Il attend pendant que le heros est assomme, ou qu'il remonte d'un tuyau :
    // il reapparait ensuite pres de lui.
    let start = pet.place.at;
    let mut cut = false;
    let rises = player.trip.is_some_and(|trip| trip.is_rising());
    if player.death.is_none() && !rises {
        // Pendant la fin du niveau, `riding` n'est plus a jour.
        let riding = player.riding.filter(|_| game.status == Status::Playing);
        cut = pet.follow(place, riding, &level, now, step(&clock));
        if cut {
            let feet = pet.place.at - Vec2::Y * PLAYER_SIZE.y / 2.0;
            puff(&mut commands, feet, level.theme, false);
        }
    }
    let dt = step(&clock);
    let nestled = cuddled.is_some_and(|gap| pet.nestle(place, gap, &level, now, dt));
    let clock = clock.elapsed_secs();
    let at = pet.place.at;
    let holds = pet.place.holds(&level, now);
    if !holds && !level.swims(at) {
        if pet.air == 0.0 && pet.rising {
            pet.body.kick(5.0); // il s'elance
        }
        pet.air += dt;
    } else {
        pet.landed += dt;
        let air = std::mem::take(&mut pet.air);
        if air > REAL_JUMP && holds {
            pet.landed = 0.0;
            // De plus haut, il s'ecrase plus.
            pet.body.kick(-3.5 - 5.0 * air.min(0.8));
        }
    }
    if good_news {
        pet.rejoice();
    }
    let mut mood = if holds {
        if pet.landed < LANDING {
            Mood::Landing
        } else if pet.still < 0.1 {
            Mood::Moving
        } else {
            Mood::Resting(pet.still)
        }
    } else if level.swims(at) {
        Mood::Moving // il nage
    } else {
        Mood::Jumping(pet.rising)
    };
    if nestled {
        mood = Mood::Happy;
    }
    // Pour dormir ou se faire caresser, ceux qui volent se posent.
    let asleep = matches!(mood, Mood::Resting(still) if still > SLEEP_AFTER);
    let goal = if asleep || cuddled.is_some() {
        0.0
    } else {
        1.0
    };
    let reach = LIFT_SPEED / 12.0 * dt;
    pet.lift += (goal - pet.lift).clamp(-reach, reach);
    let mut up = height(pet.kind, clock) * pet.lift;
    if nestled && (clock * 3.0) % 1.0 < 0.5 {
        up += 2.0; // il se frotte a sa main
    }
    // Il saute de joie avec le heros.
    let cheers = player
        .finale
        .is_some_and(|finale| matches!(finale.stage, Stage::Cheer | Stage::Done));
    if cheers && matches!(mood, Mood::Resting(_)) {
        let turn = clock * 2.5 % 1.0;
        up += 48.0 * turn * (1.0 - turn);
        mood = Mood::Happy;
    } else if let Some(part) = pet.celebrate(matches!(mood, Mood::Resting(_)), dt) {
        // Trois petits bonds.
        let turn = part * 3.0 % 1.0;
        up += 40.0 * turn * (1.0 - turn);
        mood = Mood::Happy;
    }
    let low = pet.lift < 0.05 || !FLYING.contains(&pet.kind);
    let speed = if cut || dt == 0.0 {
        Vec2::ZERO
    } else {
        (at - start) / dt
    };
    let left = pet.left;
    let lean = lean(pet.kind, speed, mood);
    pet.body.advance(lean, left, dt);
    let (angle, shift) = match mood {
        Mood::Resting(still) => looping(pet.kind, still),
        _ => (0.0, Vec2::ZERO),
    };
    let side = if left { -1.0 } else { 1.0 };
    let scale = pet.body.scale();
    transform.scale = scale.extend(1.0);
    transform.rotation = Quat::from_rotation_z(side * (pet.body.lean + angle));
    // Son image touche le sol une unite plus haut que le corps du heros, et ses
    // pattes y restent quand il s'ecrase.
    let y = at.y + 1.0 + up + shift.y + HALF * (scale.y - 1.0);
    transform.translation.x = at.x + side * shift.x;
    transform.translation.y = y;
    // Il suit le heros derriere le tuyau.
    let paws = at - Vec2::Y * (PLAYER_SIZE.y / 2.0 - 2.0);
    let inside = level.solid((paws / TILE).floor().as_ivec2()) == 'T';
    transform.translation.z = if inside { pipe::BEHIND } else { DEPTH };
    sprite.flip_x = pet.left;
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = frame(pet.kind, clock, mood, low);
    }
}

/// Le compagnon qui court derriere le heros sur l'ecran-titre.
#[derive(Component)]
pub struct TitlePet;

/// Sa place, derriere le heros.
pub const TITLE_X: f32 = -278.0;

pub fn update_title_pet(
    time: Res<Time>,
    wardrobe: Res<Wardrobe>,
    pet: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<TitlePet>>,
    mut ground: Local<Option<f32>>,
) {
    let (mut sprite, mut transform, mut visibility) = pet.into_inner();
    let ground = *ground.get_or_insert(transform.translation.y);
    let Some(kind) = wardrobe.pet() else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    let clock = time.elapsed_secs();
    let far = if wardrobe.has_tails() { 10.0 } else { 0.0 };
    transform.translation.x = TITLE_X - far;
    transform.translation.y = ground + height(kind, clock);
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = walk(kind, clock);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn it_sits_then_sleeps() {
        let image = |kind, still, low| frame(kind, 1.0, Mood::Resting(still), low) - kind * FRAMES;
        assert_eq!(image(0, 1.0, true), image::STAND + 1);
        assert_eq!(image(0, SIT_AFTER + 1.0, true), image::SIT + 1);
        assert_eq!(image(0, TRICK.start, true), image::TRICK);
        assert_eq!(image(0, PLAY.start, true), image::PLAY);
        assert_eq!(image(0, PLAY.end - 0.01, true), image::PLAY + 7);
        assert_eq!(image(0, YAWN.end - 0.01, true), image::YAWN + 3);
        assert_eq!(image(0, SLEEP_AFTER + 1.0, true), image::SLEEP + 2);
        // Un fantome se pose avant de dormir.
        assert!(image(6, SLEEP_AFTER + 1.0, false) < image::STAND);
        assert_eq!(image(6, SLEEP_AFTER + 1.0, true), image::SLEEP + 2);
    }

    /// Aucune pose ne deborde sur celles du compagnon d'a cote.
    #[test]
    fn every_pose_is_its_own() {
        for kind in 0..MOUTHS.len() {
            let own = kind * FRAMES..(kind + 1) * FRAMES;
            for step in 0..900 {
                let time = step as f32 / 60.0;
                for image in [show_off(kind, time), rest(kind, time, time).0] {
                    assert!(own.contains(&image), "{kind} {time}");
                }
            }
        }
    }

    /// Il s'ecrase en touchant le sol, puis reprend sa taille, meme si le jeu
    /// rame.
    #[test]
    fn its_body_springs_back() {
        for dt in [DT, 1.0 / 30.0, 1.0 / 240.0] {
            let mut body = Body::default();
            body.kick(-7.5);
            let mut lowest: f32 = 0.0;
            for _ in 0..(1.2 / dt) as usize {
                body.advance(0.0, true, dt);
                lowest = lowest.min(body.stretch);
            }
            assert!((-MOST..-0.1).contains(&lowest), "{lowest}");
            assert!(body.scale().distance(Vec2::ONE) < 0.02, "{body:?}");
        }
    }

    #[test]
    fn good_news_wait_for_a_stop_but_not_forever() {
        let (_, mut pet, _) = scene();
        pet.rejoice();
        assert_eq!(pet.celebrate(false, 1.0), None);
        assert!(pet.celebrate(true, DT).is_some());
        let left = (0..200).filter(|_| pet.celebrate(true, DT).is_some());
        assert!(left.count() < 80);
        pet.rejoice();
        pet.celebrate(false, JOY_LASTS + 0.1);
        assert_eq!(pet.celebrate(true, DT), None);
    }

    /// Le looping finit ou il commence, et seul le dragon en fait.
    #[test]
    fn the_dragon_loops_the_loop() {
        let top = looping(DRAGON, (PLAY.start + PLAY.end - 0.5) / 2.0);
        assert!((top.0 - PI).abs() < 0.01 && top.1.y > 29.0);
        assert_eq!(looping(DRAGON, PLAY.end), (0.0, Vec2::ZERO));
        assert_eq!(looping(0, PLAY.start + 0.5), (0.0, Vec2::ZERO));
    }

    /// Le premier niveau, dont le depart est plat.
    fn scene() -> (Level, Pet, Vec2) {
        scene_with(GAP)
    }

    fn scene_with(gap: f32) -> (Level, Pet, Vec2) {
        let level = Level::new(Levels::load().get(1).unwrap());
        let hero = Vec2::new(level.spawn.x, 2.0 * TILE + PLAYER_SIZE.y / 2.0);
        let pet = Pet::new(0, gap, hero, &level, 0.0);
        (level, pet, hero)
    }

    #[test]
    fn it_walks_behind_the_hero() {
        for wanted in [GAP, TAILS_GAP] {
            let (level, mut pet, mut hero) = scene_with(wanted);
            for _ in 0..60 {
                hero.x += 260.0 * DT;
                pet.follow(hero, None, &level, 0.0, DT);
            }
            let gap = hero.x - pet.place.at.x;
            assert!((wanted - 8.0..wanted + 12.0).contains(&gap), "{gap}");
            assert!(!pet.left && pet.place.at.y == hero.y);
        }
    }

    #[test]
    fn it_comes_close_for_a_cuddle() {
        for (from, wanted) in [(GAP, 28.0), (WOLF_GAP, 78.0)] {
            let (level, mut pet, mut hero) = scene_with(from);
            for _ in 0..60 {
                hero.x += 260.0 * DT;
                pet.follow(hero, None, &level, 0.0, DT);
            }
            assert!(pet.is_beside(hero));
            assert!(!pet.is_beside(hero + Vec2::Y * TILE));
            pet.gap = wanted;
            let there = (0..60).any(|_| {
                pet.follow(hero, None, &level, 0.0, DT);
                pet.nestle(hero, wanted, &level, 0.0, DT)
            });
            let gap = hero.x - pet.place.at.x;
            assert!(there && (gap - wanted).abs() < 2.0, "{gap}");
            assert!(!pet.left);
        }
    }

    #[test]
    fn a_jump_on_the_spot_is_forgotten() {
        let (level, mut pet, hero) = scene();
        let start = pet.place;
        for i in 0..=60 {
            let up = (i as f32 / 60.0 * std::f32::consts::PI).sin() * 140.0;
            let hero = if i == 60 { hero } else { hero + Vec2::Y * up };
            pet.follow(hero, None, &level, 0.0, DT);
        }
        assert_eq!(pet.place, start);
        assert!(pet.length() < GAP + 2.0, "{}", pet.length());
    }

    /// Le heros atterrit : le compagnon ne reste pas suspendu en l'air.
    #[test]
    fn it_never_hangs_in_the_air() {
        let (level, mut pet, hero) = scene();
        for i in 0..=40 {
            let part = i as f32 / 40.0;
            let up = (part * std::f32::consts::PI).sin() * 140.0;
            let hero = hero + Vec2::new(part * 120.0, if i == 40 { 0.0 } else { up });
            pet.follow(hero, None, &level, 0.0, DT);
        }
        for _ in 0..90 {
            pet.follow(hero + Vec2::X * 120.0, None, &level, 0.0, DT);
        }
        assert!(pet.place.holds(&level, 0.0), "{:?}", pet.place);
        // Ni cache derriere le heros.
        let gap = (hero.x + 120.0 - pet.place.at.x).abs();
        assert!(gap > GAP - 8.0, "{gap}");
    }

    /// Quelle que soit la fin de la chute, il finit au sol, a cote du heros.
    #[test]
    fn it_lands_beside_the_hero() {
        for case in 0..120 {
            let (tenths, wanted) = (case % 60, if case < 60 { GAP } else { TAILS_GAP });
            let (level, mut pet, hero) = scene_with(wanted);
            let mut fall = Vec2::new(-30.0, 100.0 + tenths as f32 / 10.0);
            while fall.y > 0.0 {
                pet.follow(hero + fall, None, &level, 0.0, DT);
                fall += Vec2::new(0.7, -4.0);
            }
            for _ in 0..120 {
                pet.follow(hero, None, &level, 0.0, DT);
            }
            let gap = hero - pet.place.at;
            assert!(gap.y.abs() < 1.3 && gap.x.abs() > wanted - 8.0, "{gap}");
        }
    }

    #[test]
    fn it_takes_the_portals_too() {
        let (level, mut pet, hero) = scene();
        assert!(!pet.follow(hero, None, &level, 0.0, DT));
        let far = hero + Vec2::X * 10.0 * TILE;
        assert!(pet.follow(far, None, &level, 0.0, DT));
        assert!(pet.place.at.distance(far) <= GAP + 1.0);
    }
}
