//! La lave qui monte dans une tour. Elle se reveille quand le heros y entre, et
//! grimpe derriere lui : vite s'il est loin, lentement s'il est tout pres. S'il
//! sort de la salle, elle redescend ; s'il meurt, elle repart sous son point de
//! passage. Dessinee dans water.rs, comme les autres bassins de lave.

use bevy::prelude::*;

use crate::{
    access::{Notice, What},
    camera::{SHAKE_TIME, Shake},
    enemy::{Enemy, Look, squash},
    game::{Game, Status},
    level::{Level, LevelFile},
    pan::Heard,
    physics::{TILE, step},
    player::{PLAYER_SIZE, Player},
    sound::Sfx,
    water::splash,
};

/// Son symbole en memoire, ecrit '÷' dans les fichiers (voir note.rs). Un en bas
/// de la salle, d'ou elle part ; un autre au-dessus, ou elle s'arrete.
pub const TIDE: char = '\u{19}';

/// Sous le bas de la salle, s'il y a un trou : juste sous l'ecran.
const BELOW: f32 = 7.0 * TILE;
/// Au depart, elle n'est jamais plus loin que ca du heros.
const AWAY: f32 = 9.0 * TILE;
/// Elle gronde avant de monter.
const REST: f32 = 1.0;
/// Sa vitesse tout pres du heros, au plus vite, et ce qu'elle gagne par pixel
/// d'ecart au-dela de `NEAR`.
const SLOWEST: f32 = 16.0;
const FASTEST: f32 = 110.0;
const NEAR: f32 = 4.5 * TILE;
const HASTE: f32 = 0.5;
/// Le heros sorti, elle redescend a cette vitesse, et le laisse tranquille.
const SINKS: f32 = 70.0;
const PEACE: f32 = 7.0 * TILE;
/// Ses pattes peuvent s'y tremper d'autant.
const MERCY: f32 = 8.0;
/// Sans marque au-dessus, elle s'arrete a cette distance du plafond.
const ROOM: i32 = 5;
/// Entre deux grondements, et deux eclaboussures.
const RUMBLES: f32 = 3.2;
const SPITS: f32 = 0.4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tide {
    pub left: f32,
    pub right: f32,
    pub bottom: f32,
    start: f32,
    end: f32,
    /// Plus haut que ca, le heros la reveille.
    wakes: f32,
    /// Sa surface. Rien quand elle dort.
    pub surface: Option<f32>,
    rest: f32,
}

impl Tide {
    /// Un pas de temps. Ne depend que de ses arguments, pour le solveur. Vrai
    /// quand elle se reveille.
    pub fn act(&mut self, hero: Vec2, dt: f32) -> bool {
        let inside = self.holds(hero.x);
        let Some(surface) = &mut self.surface else {
            let wakes = inside && hero.y > self.wakes;
            if wakes {
                self.surface = Some((hero.y - AWAY).clamp(self.start, self.end));
                self.rest = REST;
            }
            return wakes;
        };
        if !inside {
            let peace = self.bottom.max(hero.y - PEACE);
            *surface = surface.min(peace.max(*surface - SINKS * dt));
            // Videe jusqu'au fond : elle ne disparait pas d'un coup.
            if *surface <= self.bottom {
                self.surface = None;
            }
            return false;
        }
        self.rest -= dt;
        if self.rest <= 0.0 {
            let gap = hero.y - *surface;
            let speed = (SLOWEST + (gap - NEAR) * HASTE).clamp(SLOWEST, FASTEST);
            *surface = (*surface + speed * dt).min(self.end);
        }
        false
    }

    pub fn holds(&self, x: f32) -> bool {
        (self.left..self.right).contains(&x)
    }

    /// Ce corps trempe-t-il dedans ? Son milieu, et sa hauteur.
    pub fn burns(&self, place: Vec2, height: f32) -> bool {
        self.holds(place.x)
            && place.y > self.bottom - TILE
            && self
                .surface
                .is_some_and(|surface| place.y - height / 2.0 < surface - MERCY)
    }

    /// Monte-t-elle derriere le heros ?
    pub fn chases(&self, hero: Vec2) -> bool {
        self.surface.is_some_and(|surface| surface < self.end) && self.holds(hero.x)
    }

    /// Comme au debut.
    pub fn calm(&mut self) {
        self.surface = None;
    }
}

/// Les salles de ce niveau : chaque marque va avec la suivante, au-dessus.
pub fn find(file: &LevelFile, level: &Level) -> Vec<Tide> {
    let mut marks: Vec<IVec2> = file
        .cells()
        .filter(|(_, symbol)| *symbol == TIDE)
        .map(|(cell, _)| cell)
        .collect();
    marks.sort_by_key(|cell| (cell.y, cell.x));
    let free = |cell: IVec2| !level.is_solid(cell);
    let mut tides = Vec::new();
    while !marks.is_empty() {
        let low = marks.remove(0);
        let edge = |way: i32| (1..).find(|i| !free(low + IVec2::X * way * i)).unwrap_or(1);
        let (left, right) = (low.x - edge(-1) + 1, low.x + edge(1));
        // Jusqu'au vrai sol : de l'autre cote du mur, on voit tout ce qu'elle remplit.
        let floor = (-crate::level::DEPTH..low.y)
            .rev()
            .take_while(|&y| free(IVec2::new(low.x, y)))
            .last();
        let bottom = floor.unwrap_or(low.y) as f32 * TILE;
        let high = marks
            .iter()
            .position(|cell| (left..right).contains(&cell.x));
        let end = match high {
            Some(index) => marks.remove(index).y,
            None => {
                (low.y..level.height)
                    .find(|&y| !free(IVec2::new(low.x, y)))
                    .unwrap_or(level.height)
                    - ROOM
            }
        };
        let wakes = low.y as f32 * TILE;
        let start = bottom.max(wakes - BELOW);
        tides.push(Tide {
            left: left as f32 * TILE,
            right: right as f32 * TILE,
            bottom,
            start,
            end: (end as f32 * TILE).max(start),
            wakes: wakes + 4.0,
            surface: None,
            rest: 0.0,
        });
    }
    tides
}

/// Le temps depuis le dernier grondement, la derniere eclaboussure, et un compte
/// pour varier leur place.
#[derive(Default)]
pub struct Simmer {
    rumble: f32,
    spit: f32,
    count: usize,
}

/// Elle monte, gronde, crache, et brule les autres en passant. Pour le heros,
/// voir game.rs.
#[allow(clippy::too_many_arguments)]
pub fn tide_movement(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    mut level: ResMut<Level>,
    hero: Single<(&Transform, &Player)>,
    mut enemies: Query<(Entity, &Enemy, &Look, &mut Sprite)>,
    mut simmer: Local<Simmer>,
    mut shake: ResMut<Shake>,
    mut heard: MessageWriter<Heard>,
    mut notices: MessageWriter<Notice>,
) {
    if level.tides.is_empty() || game.status != Status::Playing {
        return;
    }
    let (place, player) = *hero;
    let place = place.translation.truncate();
    let dt = step(&time);
    simmer.rumble += dt;
    simmer.spit += dt;
    let pace = level.pace;
    // Le temps qu'il reparte, elle l'attend.
    let alive = player.death.is_none();
    for tide in level.tides.iter_mut().filter(|_| alive) {
        let wakes = tide.act(place, dt * pace);
        let Some(surface) = tide.surface else {
            continue;
        };
        let at = Vec2::new(place.x.clamp(tide.left, tide.right), surface);
        if wakes {
            notices.write(Notice::at(What::LavaRises, at));
            shake.0 = shake.0.max(2.5 * SHAKE_TIME);
        }
        if wakes || (simmer.rumble > RUMBLES && tide.chases(place)) {
            simmer.rumble = 0.0;
            heard.write(Heard(Sfx::Lava, at));
        }
        if simmer.spit > SPITS && (surface - place.y).abs() < 12.0 * TILE {
            simmer.spit = 0.0;
            simmer.count += 1;
            let luck = (simmer.count as f32 * 0.618_034).fract();
            let x = tide.left + TILE + luck * (tide.right - tide.left - 2.0 * TILE);
            splash(&mut commands, Vec2::new(x, surface), 0.1 + 0.25 * luck);
        }
        for (entity, enemy, look, mut sprite) in &mut enemies {
            if !enemy.is_untouchable() && tide.burns(enemy.position, enemy.size().y) {
                squash(&mut commands, entity, look, &mut sprite);
            }
        }
    }
}

/// Le heros y trempe-t-il ?
pub fn burns_hero(tides: &[Tide], hero: Vec2) -> bool {
    tides.iter().any(|tide| tide.burns(hero, PLAYER_SIZE.y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{item::Item, level::Levels};

    const DT: f32 = 1.0 / 60.0;

    fn cave() -> (Level, Tide) {
        let level = Level::new(Levels::load().get(3).unwrap());
        let tide = level.tides[0];
        (level, tide)
    }

    /// Dans la grotte : d'un mur a l'autre, et pas plus haut que la sortie.
    #[test]
    fn it_fills_the_great_tower() {
        let (level, tide) = cave();
        assert_eq!(level.tides.len(), 1);
        let cells = |x: f32| x / TILE;
        assert_eq!((cells(tide.left), cells(tide.right)), (193.0, 212.0));
        assert_eq!((cells(tide.start), cells(tide.end)), (8.0, 37.0));
    }

    /// Elle dort tant qu'il est en bas, previent, puis le rattrape s'il attend.
    #[test]
    fn it_wakes_then_rises() {
        let (_, mut tide) = cave();
        let below = Vec2::new(200.0, 12.0) * TILE;
        (0..600).for_each(|_| assert!(!tide.act(below, DT)));
        assert_eq!(tide.surface, None);
        let hero = Vec2::new(205.0, 15.5) * TILE;
        assert!(tide.act(hero, DT));
        let frames = (0..3600).take_while(|_| {
            tide.act(hero, DT);
            !tide.burns(hero, PLAYER_SIZE.y)
        });
        let seconds = frames.count() as f32 * DT;
        assert!((8.0..20.0).contains(&seconds), "{seconds}");
    }

    /// Elle talonne celui qui grimpe, sans le depasser.
    #[test]
    fn it_follows_a_climber() {
        let (_, mut tide) = cave();
        let mut hero = Vec2::new(205.0, 15.5) * TILE;
        tide.act(hero, DT);
        while hero.y < 38.0 * TILE {
            hero.y += 48.0 * DT;
            tide.act(hero, DT);
            let gap = hero.y - tide.surface.unwrap();
            assert!((4.5 * TILE..9.0 * TILE).contains(&gap), "{gap}");
        }
        (0..1200).for_each(|_| {
            tide.act(hero, DT);
        });
        assert_eq!(tide.surface, Some(tide.end));
        assert!(!tide.burns(hero, PLAYER_SIZE.y) && !tide.chases(hero));
    }

    /// De l'autre cote du mur, elle touche le sol, et se vide jusqu'au fond.
    #[test]
    fn it_drains_to_the_floor() {
        let (level, mut tide) = cave();
        let under = Vec2::new(tide.left + 2.5 * TILE, tide.bottom - 1.0);
        assert!(level.is_ground(under), "elle flotte");
        tide.act(Vec2::new(205.0, 30.0) * TILE, DT);
        let outside = Vec2::new(218.0, 2.5) * TILE;
        let mut last = tide.surface.unwrap();
        while let Some(surface) = tide.surface {
            assert!(last - surface < 2.0);
            last = surface;
            tide.act(outside, DT);
        }
        assert!(last < tide.bottom + 2.0);
    }

    /// Dans la cachette de la grosse piece, elle le laisse en paix ; et il
    /// repart du drapeau avec de la marge.
    #[test]
    fn it_leaves_room_to_breathe() {
        let (level, mut tide) = cave();
        let flag = level.items.iter().find(|(item, place)| {
            *item == Item::Checkpoint && tide.holds(place.x) && place.y > tide.wakes
        });
        let flag = flag.expect("un drapeau dans la tour").1;
        assert!(tide.act(flag, DT));
        assert!(flag.y - tide.surface.unwrap() > 8.0 * TILE);
        (0..60 * 6).for_each(|_| {
            tide.act(flag, DT);
        });
        assert!(!tide.burns(flag, PLAYER_SIZE.y));
        let den = flag - Vec2::X * 4.0 * TILE;
        (0..600).for_each(|_| {
            tide.act(den, DT);
        });
        assert!(
            tide.surface
                .is_none_or(|surface| flag.y - surface > 6.5 * TILE)
        );
    }
}
