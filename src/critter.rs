//! Les petites betes : des lezards dans le desert, des crabes minuscules sur
//! l'ile, des souris dans le chateau. Quand Kitsu arrive, elles filent dans le trou
//! du cote oppose, guettent, et ressortent quand il est parti. Rien que du decor :
//! on ne peut ni les toucher ni les attraper. Leurs images viennent de
//! generate_critters.py.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Art, Retouch},
    bits::{Bit, Toss, throw},
    level::{DEPTH, Level, LevelEntity, LevelFile, Theme},
    menu::AppState,
    pan::Heard,
    physics::{TILE, step},
    player::{Player, RUN_SPEED},
    prints::Walk,
    sound::Sfx,
    spots::{Spots, chance},
};

/// critters.png : deux lignes par bete.
pub const SIZE: UVec2 = UVec2::new(16, 11);
pub const FRAMES: usize = 7;
pub const LOOKS: usize = 2;
pub const KINDS: usize = 3;
const OTHER: usize = 1;
const RUN: usize = 2;
const DIVE: usize = 4;
const PEEK: usize = 5;
const HOLE: usize = 6;

/// Sur le dessus du sol, derriere tous ceux qui marchent ; son trou, sous elle.
const LAYER: f32 = -0.11;
const HOLE_LAYER: f32 = -0.14;
/// Ses pattes sont un peu en retrait du bord, et son trou aussi.
const BACK: f32 = 6.0;

/// Kitsu lui fait peur a cette distance, et de plus loin en courant.
const SHY: f32 = 3.0 * TILE;
const RUSH: f32 = 2.0 * TILE;
/// Les autres doivent passer tout pres.
const BRUSHED: f32 = 1.3 * TILE;
/// Plus haut ou plus bas que ca, on ne la derange pas.
const LEVEL: f32 = 2.5 * TILE;
/// Elle ressort quand il est a cette distance depuis un moment : elle guette
/// d'abord.
const SAFE: f32 = 5.5 * TILE;
const CALM: f32 = 2.5;
const PEEKS: f32 = 1.8;
/// Le temps de plonger dans son trou, ou d'en sortir.
const DIVES: f32 = 0.1;

/// Plus loin que ca de Kitsu, on n'entend pas ses pattes.
const EARSHOT: f32 = 9.0 * TILE;

const SPRINT: f32 = 250.0;
const STROLL: f32 = 34.0;
/// De combien elle s'eloigne de chez elle quand elle se promene.
const ROAM: f32 = 0.9 * TILE;

/// Un coin de sol pour une bete, toutes les tant de cases, et la distance entre
/// son milieu et ses deux trous.
const EVERY: i32 = 22;
/// Kitsu doit la voir vivre un peu avant de lui faire peur.
const START: f32 = 7.0 * TILE;
const REACHES: [f32; 3] = [2.5 * TILE, 3.0 * TILE, 3.5 * TILE];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mood {
    /// Elle est tranquille.
    Idle,
    /// Elle file a gauche, -1, ou a droite, 1.
    Fleeing(f32),
    /// Depuis combien de temps elle est dans son trou, sans rien entendre.
    Hidden(f32),
    Peeking(f32),
}

#[derive(Component)]
struct Critter {
    /// Le milieu de son coin, et la distance de ses deux trous.
    home: Vec2,
    reach: f32,
    x: f32,
    mood: Mood,
    /// Ou elle se promene, et dans combien de temps elle change d'avis.
    goal: f32,
    wait: f32,
    /// Ce qu'elle a parcouru, pour ses pattes.
    path: f32,
    moving: bool,
    left: bool,
    clock: f32,
    walks: u32,
    row: usize,
}

impl Critter {
    fn new(home: Vec2, reach: f32, row: usize) -> Self {
        let luck = chance(home.x as i32, 3);
        Self {
            home,
            reach,
            x: home.x,
            mood: Mood::Idle,
            goal: home.x,
            wait: 1.0 + 3.0 * luck,
            path: 0.0,
            moving: false,
            left: luck < 0.5,
            clock: 10.0 * luck,
            walks: 0,
            row,
        }
    }

    fn place(&self) -> Vec2 {
        Vec2::new(self.x, self.home.y)
    }

    /// `hero` : les pattes de Kitsu, et sa vitesse. `brushed` : ou est un autre,
    /// tout pres. Vrai si elle vient de detaler.
    fn update(&mut self, hero: Option<(Vec2, f32)>, brushed: Option<Vec2>, dt: f32) -> bool {
        self.clock += dt;
        self.moving = false;
        let place = self.place();
        let near = |feet: Vec2, reach: f32| {
            (feet.y - place.y).abs() < LEVEL && (feet.x - place.x).abs() < reach
        };
        let shy = |speed: f32| SHY + RUSH * (speed.abs() / RUN_SPEED).min(1.0);
        let scare = hero
            .filter(|&(feet, speed)| near(feet, shy(speed)))
            .map(|(feet, _)| feet)
            .or(brushed);
        let watched = brushed.is_some() || hero.is_some_and(|(feet, _)| near(feet, SAFE));
        match self.mood {
            Mood::Idle => {
                if let Some(feet) = scare {
                    let side = if feet.x > place.x { -1.0 } else { 1.0 };
                    self.mood = Mood::Fleeing(side);
                    return true;
                }
                self.stroll(dt);
            }
            Mood::Fleeing(side) => {
                let hole = self.home.x + side * self.reach;
                if self.go(hole, SPRINT, dt) {
                    self.mood = Mood::Hidden(0.0);
                }
            }
            Mood::Hidden(quiet) => {
                let quiet = if watched {
                    quiet.min(DIVES)
                } else {
                    quiet + dt
                };
                // Meme si Kitsu reste la, elle finit de plonger.
                self.mood = if quiet > CALM {
                    Mood::Peeking(0.0)
                } else {
                    Mood::Hidden(quiet.max((quiet + dt).min(DIVES)))
                };
            }
            Mood::Peeking(age) => {
                self.mood = if watched {
                    Mood::Hidden(0.0)
                } else if age > PEEKS {
                    (self.goal, self.wait) = (self.home.x, 2.0);
                    Mood::Idle
                } else {
                    Mood::Peeking(age + dt)
                };
            }
        }
        false
    }

    /// Avance jusque la. Vrai si elle y est.
    fn go(&mut self, goal: f32, speed: f32, dt: f32) -> bool {
        let step = (goal - self.x).clamp(-speed * dt, speed * dt);
        self.x += step;
        self.path += step.abs();
        self.moving = step != 0.0;
        if self.moving {
            self.left = step < 0.0;
        }
        self.x == goal
    }

    /// Quelques pas, puis elle se repose.
    fn stroll(&mut self, dt: f32) {
        if !self.go(self.goal, STROLL, dt) {
            return;
        }
        self.wait -= dt;
        if self.wait < 0.0 {
            self.walks += 1;
            let luck = |salt| chance(self.home.x as i32, 9 * self.walks + salt);
            self.goal = self.home.x + (2.0 * luck(1) - 1.0) * ROAM;
            self.wait = 2.0 + 4.0 * luck(2);
        }
    }

    /// Rien : elle est au fond de son trou.
    fn image(&self) -> Option<usize> {
        let frame = match self.mood {
            Mood::Hidden(quiet) if quiet < DIVES => DIVE,
            Mood::Hidden(_) => return None,
            Mood::Peeking(_) => PEEK,
            _ if self.moving => {
                let stride = if matches!(self.mood, Mood::Idle) {
                    5.0
                } else {
                    11.0
                };
                RUN + (self.path / stride) as usize % 2
            }
            // De temps en temps, elle leve la tete, ou les pinces.
            _ => OTHER * usize::from((self.clock * 0.55).fract() > 0.62),
        };
        Some(self.row * FRAMES + frame)
    }
}

/// Sa place dans critters.png, et la couleur de la poussiere qu'elle souleve.
fn kind(theme: Theme) -> Option<(usize, Color)> {
    match theme {
        Theme::Desert => Some((0, Color::srgb_u8(236, 200, 130))),
        Theme::Island => Some((1, Color::srgb_u8(244, 222, 170))),
        Theme::Castle => Some((2, Color::srgb_u8(190, 160, 180))),
        _ => None,
    }
}

/// Jamais dans l'arene d'un boss : elles n'y auraient pas la paix.
fn critters(level: &Level, file: &LevelFile) -> Vec<Critter> {
    let Some((kind, _)) = kind(level.theme) else {
        return Vec::new();
    };
    let spots = Spots::new(level);
    let arena = file.arena();
    let mut found = Vec::new();
    for y in -DEPTH..level.height {
        let mut next = 0;
        for x in 0..level.width {
            let boxed = arena.as_ref().is_some_and(|arena| arena.contains(&x));
            if x < next || boxed {
                continue;
            }
            let reach = REACHES[(chance(x, 1) * REACHES.len() as f32) as usize];
            let home = Vec2::new(x as f32 + 0.5, y as f32 + 1.0) * TILE;
            let calm = home.distance(level.spawn) > START && !level.swims(home);
            if calm && spots.is_free(home, reach + 0.6 * TILE, 0.0) {
                let look = usize::from(chance(x, 4) < 0.35);
                found.push(Critter::new(home, reach, kind * LOOKS + look));
                next = x + EVERY + (chance(x, 2) * 14.0) as i32;
            }
        }
    }
    found
}

pub fn spawn_critters(commands: &mut Commands, art: &Art, level: &Level, file: &LevelFile) {
    let picture = |image: usize| Sprite {
        custom_size: Some(SIZE.as_vec2() * 2.0),
        ..art.critters.sprite(image)
    };
    for critter in critters(level, file) {
        for side in [-1.0, 1.0] {
            let hole = critter.home + Vec2::new(side * critter.reach, BACK - 2.0);
            commands.spawn((
                LevelEntity,
                picture(critter.row * FRAMES + HOLE),
                Anchor::BOTTOM_CENTER,
                Transform::from_translation(hole.extend(HOLE_LAYER)),
            ));
        }
        let place = critter.place() + Vec2::Y * BACK;
        commands.spawn((
            LevelEntity,
            picture(critter.row * FRAMES),
            Anchor::BOTTOM_CENTER,
            Transform::from_translation(place.extend(LAYER)),
            critter,
        ));
    }
}

pub struct CritterPlugin;

impl Plugin for CritterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, scurry.run_if(in_state(AppState::Playing)));
    }
}

fn scurry(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    walkers: Query<(&Walk, Has<Player>)>,
    mut heard: MessageWriter<Heard>,
    mut critters: Query<(&mut Critter, &mut Transform, &mut Sprite)>,
) {
    let (dt, Some((_, dust))) = (step(&time), kind(level.theme)) else {
        return;
    };
    if dt == 0.0 {
        return;
    }
    let hero = walkers
        .iter()
        .find(|(_, hero)| *hero)
        .map(|(walk, _)| (walk.feet(), walk.moved().x / dt));
    for (mut critter, mut transform, mut sprite) in &mut critters {
        let place = critter.place();
        let brushed = walkers
            .iter()
            .filter(|(_, hero)| !hero)
            .map(|(walk, _)| walk.feet())
            .find(|feet| feet.distance(place) < BRUSHED);
        let was = critter.mood;
        let bolts = critter.update(hero, brushed, dt);
        let dives = matches!((was, critter.mood), (Mood::Fleeing(_), Mood::Hidden(_)));
        if bolts && hero.is_some_and(|(feet, _)| feet.distance(place) < EARSHOT) {
            let stone = level.theme == Theme::Castle;
            heard.write(Heard(Sfx::Scurry(stone), place));
        }
        if bolts || dives {
            let back = if critter.left { 1.0 } else { -1.0 };
            let toss = Toss {
                velocity: Vec2::new(if dives { 0.0 } else { 26.0 * back }, 16.0),
                gravity: 20.0,
                life: 0.35,
            };
            let from = critter.place() + Vec2::Y * (BACK + 4.0);
            throw(&mut commands, from, Bit::Wisp, dust, toss);
        }
        transform.translation.x = critter.x;
        sprite.flip(critter.left);
        match critter.image() {
            Some(image) => {
                sprite.show(image);
                sprite.fade(1.0);
            }
            None => sprite.fade(0.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    const DT: f32 = 1.0 / 60.0;

    fn sitting() -> Critter {
        Critter::new(Vec2::new(500.0, 64.0), 3.0 * TILE, 0)
    }

    #[test]
    fn the_image_matches() {
        let png = std::fs::read("assets/critters.png").unwrap();
        let size = [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()));
        let cells = UVec2::new(FRAMES as u32, (KINDS * LOOKS) as u32);
        assert_eq!(UVec2::from(size), (SIZE + 2) * cells);
    }

    /// Elle file du cote oppose, et Kitsu qui court ne la rattrape pas.
    #[test]
    fn it_always_reaches_its_hole_first() {
        for side in [-1.0, 1.0] {
            let mut critter = sitting();
            let mut hero = critter.home - Vec2::X * side * 9.0 * TILE;
            for _ in 0..180 {
                hero.x += side * RUN_SPEED * DT;
                critter.update(Some((hero, side * RUN_SPEED)), None, DT);
                let ahead = (critter.x - hero.x) * side;
                assert!(ahead > 0.5 * TILE || critter.image().is_none(), "{ahead}");
                if critter.image().is_none() {
                    break;
                }
            }
            assert_eq!(critter.x, critter.home.x + side * critter.reach);
            assert_eq!(critter.image(), None);
        }
    }

    #[test]
    fn it_peeks_then_comes_home_once_he_is_gone() {
        let mut critter = sitting();
        let near = Some((critter.home - Vec2::X * TILE, 0.0));
        // Tant qu'il est la, elle ne se montre pas.
        (0..600).for_each(|_| {
            critter.update(near, None, DT);
        });
        assert!(matches!(critter.mood, Mood::Hidden(_)) && critter.image().is_none());
        let far = Some((critter.home - Vec2::X * 20.0 * TILE, 0.0));
        let mut peeked = false;
        for _ in 0..(12.0 / DT) as usize {
            critter.update(far, None, DT);
            peeked |= critter.image() == Some(PEEK);
        }
        assert!(peeked && critter.mood == Mood::Idle);
        assert!((critter.x - critter.home.x).abs() <= ROAM);
    }

    #[test]
    fn it_minds_its_own_business_when_he_is_far_above() {
        let mut critter = sitting();
        let above = Some((critter.home + Vec2::Y * 4.0 * TILE, 0.0));
        for _ in 0..600 {
            assert!(!critter.update(above, None, DT));
            assert!((critter.x - critter.home.x).abs() <= ROAM);
        }
    }

    #[test]
    fn three_worlds_have_some() {
        let levels = Levels::load();
        for (number, _) in levels.all() {
            let file = levels.get(number).unwrap();
            let count = critters(&Level::new(file), file).len();
            let wanted = kind(file.theme).is_some();
            assert!(wanted || count == 0, "niveau {number} : {count}");
            assert!(
                !wanted || (4..=30).contains(&count),
                "niveau {number} : {count}"
            );
        }
    }
}
