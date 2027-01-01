//! Le broyeur de l'usine, et la ferraille qu'un tapis lui apporte.
//!
//! Une goulotte lache un morceau toutes les `EVERY` secondes. Il tombe sur le
//! tapis, qui l'emporte jusqu'au broyeur. Comme tous les pieges, il ne depend
//! que du temps : voir hazard.rs.

use bevy::prelude::*;

use crate::{
    art::{Animated, Art, LOOP},
    hazard::{Hazard, Trap},
    level::{Level, LevelEntity, LevelFile},
    physics::TILE,
    player::BELT_SPEED,
    times::LevelTime,
};

/// Un rouleau du broyeur, ecrit '×' dans les fichiers (voir note.rs).
pub const GRINDER: char = '\u{1a}';
/// Une goulotte, ecrite 'ø'.
pub const CHUTE: char = '\u{1b}';

/// Le meme rythme qu'une presse : la ferraille passe toujours dessous au bon
/// moment, si elle y passe une fois.
pub const EVERY: f32 = 3.0;
const FALL: f32 = 1400.0;
/// Le temps de disparaitre entre les rouleaux.
const SINK: f32 = 0.3;
/// La goulotte s'allume un peu avant.
const WARNS: f32 = 0.6;
/// Il mache encore un peu apres.
const CHEWS: f32 = 0.6;

pub const LOOKS: usize = 3;
pub const FACES: usize = 3;
pub const SCRAP: Vec2 = Vec2::splat(TILE);
const ROLLER: Vec2 = Vec2::splat(1.5 * TILE);
const CHUTE_SIZE: Vec2 = Vec2::new(2.0 * TILE, 44.0);

/// Le trajet d'un morceau de ferraille.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ride {
    /// De la goulotte au tapis.
    pub drop: f32,
    /// Le sens du tapis : -1, 1, ou 0 s'il n'y en a pas.
    pub way: f32,
    pub length: f32,
    /// Au bout, un broyeur l'attend.
    pub eaten: bool,
    /// Plusieurs morceaux se suivent : son tour, et combien ils sont.
    pub turn: usize,
    pub count: usize,
}

impl Ride {
    fn fall(&self) -> f32 {
        (2.0 * self.drop / FALL).sqrt()
    }

    /// Quand il quitte le tapis.
    fn end(&self) -> f32 {
        self.fall() + self.length / BELT_SPEED
    }

    /// Depuis combien de temps la goulotte l'a lache. `clock` : voir
    /// `Hazard::clock`.
    fn since(&self, clock: f32) -> f32 {
        (clock + self.turn as f32 * EVERY).rem_euclid(self.count as f32 * EVERY)
    }

    /// Ou il est, par rapport a sa goulotte ; rien s'il n'est plus la.
    pub fn place(&self, clock: f32) -> Option<Vec2> {
        let t = self.since(clock);
        if t < self.fall() {
            return Some(Vec2::NEG_Y * FALL * t * t / 2.0);
        }
        let sunk = t - self.end();
        let gone = (sunk >= SINK || (!self.eaten && sunk > 0.0)).then_some(());
        let along = self.way * BELT_SPEED * (t - self.fall());
        let down = self.drop + FALL * sunk.max(0.0).powi(2) / 2.0;
        gone.is_none().then_some(Vec2::new(along, -down))
    }

    /// Il ne blesse plus une fois dans les rouleaux.
    pub fn is_deadly(&self, clock: f32) -> bool {
        self.since(clock) < self.end()
    }

    /// Depuis combien de temps il est broye.
    fn crunched(&self, clock: f32) -> Option<f32> {
        let since = self.since(clock) - self.end() - SINK / 2.0;
        (self.eaten && since >= 0.0).then_some(since)
    }

    /// Ou il vient d'etre broye, entre ces deux instants.
    pub fn crunch(&self, before: f32, now: f32) -> Option<Vec2> {
        let just = self.crunched(now)?;
        let along = self.length + BELT_SPEED * SINK / 2.0;
        (now > before && just < now - before).then_some(Vec2::new(self.way * along, -self.drop))
    }
}

/// La ferraille que lache la goulotte de cette case.
pub fn rides(file: &LevelFile, level: &Level, cell: IVec2) -> Vec<Ride> {
    let rows = (1..=cell.y).take_while(|&y| !level.is_solid(cell - IVec2::Y * y));
    let free = rows.count() as i32;
    let floor = cell - IVec2::Y * (free + 1);
    let belt = level.solid(floor);
    let way = match belt {
        '<' => -1,
        '>' => 1,
        _ => 0,
    };
    let ahead = (1..).map(|i| floor + IVec2::X * way * i);
    let cells = match way {
        0 => 0,
        _ => ahead.take_while(|&at| level.solid(at) == belt).count() as i32,
    };
    let eaten = way != 0 && file.at(floor + IVec2::X * way * (cells + 1)) == GRINDER;
    let mut ride = Ride {
        drop: free as f32 * TILE,
        way: way as f32,
        length: (cells as f32 + 0.6) * TILE,
        eaten,
        turn: 0,
        count: 1,
    };
    if way == 0 {
        ride.length = 0.2 * TILE;
    }
    ride.count = ((ride.end() + SINK + CHEWS) / EVERY).ceil() as usize;
    (0..ride.count).map(|turn| Ride { turn, ..ride }).collect()
}

/// La tete d'un broyeur : ou elle regarde la ferraille arriver.
#[derive(Component)]
pub struct Face {
    left: f32,
    right: f32,
}

/// Une goulotte, et le premier morceau qu'elle lache.
#[derive(Component)]
pub struct Chute(Hazard);

pub fn roller_sprite(art: &Art) -> Sprite {
    Sprite {
        custom_size: Some(ROLLER),
        ..art.roller.sprite(0)
    }
}

pub fn chute_sprite(art: &Art) -> Sprite {
    Sprite {
        custom_size: Some(CHUTE_SIZE),
        ..art.chute.sprite(0)
    }
}

/// Une case de broyeur. La premiere d'une rangee porte aussi la tete.
pub fn spawn_grinder(commands: &mut Commands, art: &Art, file: &LevelFile, home: Vec2) {
    let cell = (home / TILE).floor().as_ivec2();
    let is = |side: i32| file.at(cell + IVec2::X * side) == GRINDER;
    commands.spawn((
        LevelEntity,
        Sprite {
            // Deux voisins tournent l'un vers l'autre.
            flip_x: cell.x % 2 == 0,
            ..roller_sprite(art)
        },
        Animated {
            first: 0,
            frames: LOOP,
            fps: 16.0,
        },
        Transform::from_translation(home.extend(0.4)),
    ));
    let part = match (is(-1), is(1)) {
        (false, true) => 0,
        (true, false) => 2,
        _ => 1,
    };
    commands.spawn((
        LevelEntity,
        Sprite {
            custom_size: Some(Vec2::new(TILE, 48.0)),
            ..art.grinder.sprite(part)
        },
        Transform::from_translation((home - Vec2::Y * 24.0).extend(0.5)),
    ));
    let count = (0..).take_while(|&i| is(i)).count();
    if !is(-1) && count >= 3 {
        let width = (count as f32 - 1.0) * TILE;
        commands.spawn((
            LevelEntity,
            Face {
                left: home.x - TILE,
                right: home.x + width + TILE,
            },
            Sprite {
                custom_size: Some(Vec2::new(72.0, 26.0)),
                ..art.grinder_face.sprite(0)
            },
            Transform::from_translation((home + Vec2::new(width / 2.0, -30.0)).extend(0.55)),
        ));
    }
}

pub fn spawn_chute(commands: &mut Commands, art: &Art, hazard: &Hazard) {
    commands.spawn((
        LevelEntity,
        Chute(*hazard),
        chute_sprite(art),
        // La ferraille en sort : elle est derriere.
        Transform::from_translation((hazard.home + Vec2::Y * (TILE - 44.0) / 2.0).extend(0.5)),
    ));
}

fn show(sprite: &mut Sprite, image: usize) {
    if let Some(atlas) = &mut sprite.texture_atlas
        && atlas.index != image
    {
        atlas.index = image;
    }
}

/// Le broyeur mache ce qu'il avale, et la goulotte s'allume avant de lacher.
pub fn run_grinders(
    time: Res<LevelTime>,
    level: Res<Level>,
    mut faces: Query<(&Face, &mut Sprite), Without<Chute>>,
    mut chutes: Query<(&Chute, &mut Sprite)>,
) {
    let now = time.seconds();
    for (face, mut sprite) in &mut faces {
        let chewing = level.hazards.iter().find_map(|hazard| {
            let Trap::Scrap(ride) = hazard.trap else {
                return None;
            };
            let end = hazard.home.x + ride.way * ride.length;
            let since = ride.crunched(hazard.clock(now))?;
            (since < CHEWS && (face.left..face.right).contains(&end)).then_some(since)
        });
        let image = chewing.map_or(0, |since| 1 + (since / 0.1) as usize % 2);
        show(&mut sprite, image);
    }
    for (Chute(hazard), mut sprite) in &mut chutes {
        let left = EVERY - hazard.clock(now).rem_euclid(EVERY);
        show(&mut sprite, usize::from(left < WARNS));
    }
}

/// Le tapis emporte-t-il le heros vers un broyeur tout proche ?
pub fn drags(level: &Level, hero: Vec2) -> bool {
    let cell = (hero / TILE).floor().as_ivec2() - IVec2::Y;
    let way = match level.solid(cell) {
        '<' => -1.0,
        '>' => 1.0,
        _ => return false,
    };
    level.hazards.iter().any(|hazard| {
        let gap = hazard.home - hero;
        hazard.trap == Trap::Grinder
            && (0.0..8.0 * TILE).contains(&(gap.x * way))
            && gap.y.abs() < 2.0 * TILE
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    fn factory() -> Level {
        Level::new(Levels::load().get(8).unwrap())
    }

    fn scraps(level: &Level) -> Vec<(Hazard, Ride)> {
        let hazards = level.hazards.iter();
        let scraps = hazards.filter_map(|hazard| match hazard.trap {
            Trap::Scrap(ride) => Some((*hazard, ride)),
            _ => None,
        });
        scraps.collect()
    }

    const DT: f32 = 1.0 / 60.0;

    /// Un morceau toutes les trois secondes, et le broyeur les mange tous.
    #[test]
    fn every_scrap_is_eaten() {
        let level = factory();
        let scraps = scraps(&level);
        let mut homes: Vec<f32> = scraps.iter().map(|(hazard, _)| hazard.home.x).collect();
        homes.dedup();
        assert_eq!(homes.len(), 2);
        for home in homes {
            let mine = || scraps.iter().filter(|(hazard, _)| hazard.home.x == home);
            let mut count = 0;
            for i in 0..3600 {
                let (before, now) = (i as f32 * DT, (i + 1) as f32 * DT);
                for (hazard, _) in mine() {
                    let Some(place) = hazard.crunch(before, now) else {
                        continue;
                    };
                    count += 1;
                    let eats =
                        |h: &Hazard| h.trap == Trap::Grinder && h.home.distance(place) < 1.5 * TILE;
                    assert!(level.hazards.iter().any(eats), "{place}");
                }
            }
            assert!((19..=20).contains(&count), "{count}");
        }
        assert!(
            scraps
                .iter()
                .all(|(hazard, _)| hazard.crunch(50.0, 0.0).is_none())
        );
    }

    /// Il roule pose sur le tapis, sans sauter d'un endroit a l'autre.
    #[test]
    fn a_scrap_rides_the_belt() {
        let level = factory();
        for (hazard, ride) in scraps(&level) {
            for i in 0..3600 {
                let clock = hazard.clock(i as f32 * DT);
                let (Some(a), Some(b)) = (ride.place(clock), ride.place(clock + DT)) else {
                    continue;
                };
                if b == Vec2::ZERO || b.y > a.y {
                    continue;
                }
                assert!(a.distance(b) < 16.0, "{a} {b}");
                if a.y == -ride.drop {
                    let under = hazard.home + a - Vec2::Y * 0.9 * TILE;
                    let belt = level.solid((under / TILE).floor().as_ivec2());
                    assert!("<>.".contains(belt), "{belt}");
                }
            }
        }
    }

    /// Une presse ne traverse jamais la ferraille : elle est remontee quand
    /// elle passe.
    #[test]
    fn no_crusher_hits_a_scrap() {
        let level = factory();
        let presses = || {
            let hazards = level.hazards.iter();
            hazards.filter(|hazard| matches!(hazard.trap, Trap::Crusher { .. }))
        };
        for (scrap, _) in scraps(&level) {
            for i in 0..3600 {
                let now = i as f32 * DT;
                let Some((place, _)) = scrap.area(now) else {
                    continue;
                };
                for press in presses() {
                    let (center, size) = press.area(now).unwrap();
                    let gap = (center - place).abs() - (size + SCRAP) / 2.0;
                    assert!(gap.max_element() > 0.0, "{} a {now}", press.home / TILE);
                }
            }
        }
    }

    /// Le tapis previent avant le broyeur, pas quand on s'en eloigne.
    #[test]
    fn a_belt_drags_towards_its_grinder() {
        let level = factory();
        let teeth = level.hazards.iter().filter(|h| h.trap == Trap::Grinder);
        let xs: Vec<f32> = teeth.map(|hazard| hazard.home.x).collect();
        let y = 2.5 * TILE;
        // Le premier broyeur est a gauche de son tapis, l'autre a droite.
        assert!(drags(&level, Vec2::new(xs[3] + 3.0 * TILE, y)));
        assert!(drags(&level, Vec2::new(xs[4] - 3.0 * TILE, y)));
        assert!(!drags(&level, Vec2::new(xs[3] + 12.0 * TILE, y)));
        assert!(!drags(&level, Vec2::new(xs[0] - 2.0 * TILE, y)));
    }
}
