//! Le compagnon achete dans la boutique : il suit le chemin du heros, un peu
//! en retrait. Il ne touche a rien et ne craint rien.

use std::collections::VecDeque;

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
    second::Second,
    shop::Wardrobe,
    times::LevelTime,
};

/// Images par compagnon dans pets.png (voir generate_pets.py).
pub const FRAMES: usize = 24;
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
}
/// Sans bouger, il s'assoit puis s'endort, un peu apres le heros.
const SIT_AFTER: f32 = 3.0;
const SLEEP_AFTER: f32 = 9.0;
/// Entre les deux, il fait son tour a lui : une pause, puis le tour, chacun de
/// cette duree. Le chien halete, la chouette tourne la tete, le dragon crache...
const TRICK_TIME: f32 = 1.5;
/// Combien de fois de suite, par compagnon.
const TRICK_TURNS: [f32; 8] = [3.0, 2.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0];
/// Il flechit les pattes en touchant le sol, s'il est reste assez en l'air.
const LANDING: f32 = 0.1;
const REAL_JUMP: f32 = 0.15;
/// Vitesse a laquelle ceux qui volent se posent et redecollent.
const LIFT_SPEED: f32 = 40.0;
/// Ceux qui volent : la chouette, le fantome et le dragon.
const FLYING: [usize; 3] = [5, GHOST, 7];
const GHOST: usize = 6;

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
}

impl Pet {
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

/// L'image d'un compagnon arrete, sur la carte des niveaux.
pub fn stand(kind: usize, clock: f32) -> usize {
    frame(kind, clock, Mood::Resting(0.0), false)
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
    /// On le caresse : il ferme les yeux.
    Cuddled,
}

/// Ou en est son tour (de 0 a 3), s'il en fait un apres ce temps sans bouger.
fn trick(kind: usize, still: f32) -> Option<usize> {
    if !(SIT_AFTER..SLEEP_AFTER).contains(&still) {
        return None;
    }
    let part = (still - SIT_AFTER) / TRICK_TIME % 2.0 - 1.0;
    (part >= 0.0).then(|| (part * TRICK_TURNS[kind] * 4.0) as usize % 4)
}

/// L'image a montrer. `low` : il est pose, et peut dormir.
fn frame(kind: usize, clock: f32, mood: Mood, low: bool) -> usize {
    let cycle = |first: usize, count: usize, fps: f32| first + (clock * fps) as usize % count;
    let flies = FLYING.contains(&kind);
    let blinks = clock % 2.9 < 0.15;
    let image = match mood {
        Mood::Cuddled => image::BLINK,
        Mood::Resting(still) if still > SLEEP_AFTER && low => cycle(image::SLEEP, 4, 2.0),
        Mood::Resting(still) if let Some(step) = trick(kind, still) => image::TRICK + step,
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

#[allow(clippy::too_many_arguments)]
pub fn pet_movement(
    mut commands: Commands,
    clock: Res<Time>,
    time: Res<LevelTime>,
    art: Res<Art>,
    level: Res<Level>,
    game: Res<Game>,
    wardrobe: Res<Wardrobe>,
    hero: Single<(&Transform, &Player, &Cuddle), (Without<Pet>, Without<Second>)>,
    mut pets: Query<(&mut Pet, &mut Transform, &mut Sprite)>,
) {
    let (hero, player, cuddle) = hero.into_inner();
    let place = hero.translation.truncate();
    let now = time.seconds();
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
    let rises = player.trip.is_some_and(|trip| trip.is_rising());
    if player.death.is_none() && !rises {
        // Pendant la fin du niveau, `riding` n'est plus a jour.
        let riding = player.riding.filter(|_| game.status == Status::Playing);
        if pet.follow(place, riding, &level, now, step(&clock)) {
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
        pet.air += dt;
    } else {
        pet.landed += dt;
        if std::mem::take(&mut pet.air) > REAL_JUMP && holds {
            pet.landed = 0.0;
        }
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
        mood = Mood::Cuddled;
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
        mood = Mood::Jumping(turn < 0.5);
    }
    let low = pet.lift < 0.05 || !FLYING.contains(&pet.kind);
    // Son image touche le sol une unite plus haut que le corps du heros.
    let y = at.y + 1.0 + up;
    transform.translation.x = pet.place.at.x;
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
        assert_eq!(image(0, SIT_AFTER + 1.6, true), image::TRICK);
        assert_eq!(image(0, SIT_AFTER + 1.0, true), image::SIT + 1);
        assert_eq!(image(0, SLEEP_AFTER + 1.0, true), image::SLEEP + 2);
        // Un fantome se pose avant de dormir.
        assert!(image(6, SLEEP_AFTER + 1.0, false) < image::STAND);
        assert_eq!(image(6, SLEEP_AFTER + 1.0, true), image::SLEEP + 2);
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
