//! Les papillons poses sur les fleurs. Ils s'envolent quand Kitsu approche,
//! voltigent un peu plus haut, et reviennent quand il est parti. Rien que du
//! decor : on ne peut ni les toucher ni les attraper. Leurs images viennent de
//! generate_depth.py.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::{
    art::Art,
    coral::is_wet,
    level::{LevelEntity, LevelFile, Theme, center, tuft_at},
    menu::AppState,
    physics::{TILE, step},
    player::{Player, RUN_SPEED},
    prints::Walk,
    veil,
};

/// butterflies.png : une ligne par couleur. Pose, les ailes fermees puis
/// ouvertes ; en vol, les ailes en haut, au milieu et en bas.
pub const SIZE: UVec2 = UVec2::new(10, 8);
pub const FRAMES: usize = 5;
pub const COLORS: usize = 6;
const FLAP: [usize; 4] = [2, 3, 4, 3];
const FLAP_FPS: f32 = 16.0;
/// Devant les fleurs, derriere ceux qui marchent ; en vol, devant tout le monde.
const PERCHED: f32 = -0.12;
const ALOFT: f32 = 3.0;

/// Kitsu lui fait peur a cette distance, et de plus loin en courant.
const SHY: f32 = 2.2 * TILE;
const RUSH: f32 = 1.3 * TILE;
/// Les autres doivent presque marcher dessus.
const BRUSHED: f32 = 0.9 * TILE;
/// Il revient quand Kitsu est a cette distance depuis un moment.
const SAFE: f32 = 5.0 * TILE;
const CALM: f32 = 1.5;

const SPEED: f32 = 95.0;
/// Son elan quand il decolle, et sa facon de zigzaguer.
const TAKEOFF: Vec2 = Vec2::new(70.0, 150.0);
const FLUTTER: Vec2 = Vec2::new(45.0, 60.0);
/// Le plus haut et le plus loin qu'il aille, en cases.
const RISE: i32 = 4;
const ROAM: i32 = 2;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mood {
    Resting,
    /// Depuis combien de temps il est tranquille.
    Fleeing(f32),
    Returning,
}

#[derive(Component)]
pub struct Butterfly {
    /// Sa fleur.
    home: Vec2,
    /// Le ciel libre au-dessus d'elle : sa hauteur, a gauche et a droite.
    sky: Vec3,
    position: Vec2,
    velocity: Vec2,
    mood: Mood,
    /// Son horloge a lui : ils ne battent pas des ailes ensemble.
    clock: f32,
    /// Ou il fuit : -1 a gauche, 1 a droite.
    side: f32,
    row: usize,
}

impl Butterfly {
    fn new(home: Vec2, sky: Vec3, row: usize, clock: f32) -> Self {
        Self {
            home,
            sky,
            position: home,
            velocity: Vec2::ZERO,
            mood: Mood::Resting,
            clock,
            side: 1.0,
            row,
        }
    }

    /// `gap` : de Kitsu a lui.
    fn flee(&mut self, gap: Vec2) {
        self.side = if gap.x < 0.0 { -1.0 } else { 1.0 };
        if self.mood == Mood::Resting {
            self.velocity = TAKEOFF * Vec2::new(self.side, 1.0);
        }
        self.mood = Mood::Fleeing(0.0);
    }

    /// `hero` : les pattes de Kitsu, et sa vitesse. `brushed` : un autre le frole.
    fn update(&mut self, hero: Option<(Vec2, f32)>, brushed: Option<Vec2>, dt: f32) {
        self.clock += dt;
        // Kitsu loin de sa fleur ne lui fait plus peur, meme s'il vole encore.
        let gap = hero.map(|(feet, _)| self.home - feet);
        let shy = hero.map_or(0.0, |(_, speed)| {
            SHY + RUSH * (speed.abs() / RUN_SPEED).min(1.0)
        });
        let scare = gap.filter(|gap| gap.length() < shy).or(brushed);
        if let Some(gap) = scare
            && !matches!(self.mood, Mood::Fleeing(_))
        {
            self.flee(gap);
        }
        if let Mood::Fleeing(quiet) = &mut self.mood {
            let near = scare.is_some() || gap.is_some_and(|gap| gap.length() < SAFE);
            *quiet = if near { 0.0 } else { *quiet + dt };
            if *quiet > CALM {
                self.mood = Mood::Returning;
            }
        }
        let goal = match self.mood {
            Mood::Resting => return,
            Mood::Fleeing(_) => {
                let away = if self.side < 0.0 {
                    -self.sky.y
                } else {
                    self.sky.z
                };
                self.home + Vec2::new(away, self.sky.x)
            }
            Mood::Returning => self.home,
        };
        let to_goal = goal - self.position;
        if self.mood == Mood::Returning && to_goal.length() < 4.0 {
            (self.position, self.velocity) = (self.home, Vec2::ZERO);
            self.mood = Mood::Resting;
            return;
        }
        // Il zigzague, de moins en moins quand il se pose.
        let wild = if self.mood == Mood::Returning {
            (to_goal.length() / TILE).min(1.0)
        } else {
            1.0
        };
        let zigzag = Vec2::new((self.clock * 5.3).sin(), (self.clock * 8.7).sin()) * FLUTTER;
        let wish = (to_goal * 3.0).clamp_length_max(SPEED) + zigzag * wild;
        self.velocity += (wish - self.velocity) * (1.0 - (-5.0 * dt).exp());
        self.position += self.velocity * dt;
        self.position.y = self.position.y.max(self.home.y);
    }

    fn image(&self) -> usize {
        let frame = if self.mood == Mood::Resting {
            // De temps en temps, il ouvre les ailes.
            usize::from((self.clock * 0.45).fract() > 0.7)
        } else {
            FLAP[(self.clock * FLAP_FPS) as usize % FLAP.len()]
        };
        self.row * FRAMES + frame
    }
}

/// Le haut de cette fleur, depuis le milieu de son pied. Au pays des bonbons, le
/// papillon est un ennemi : on n'en met pas d'autres.
fn perch(theme: Theme, kind: usize) -> Option<Vec2> {
    let (x, height) = match (theme, kind) {
        (Theme::Meadow, 1) => (-1.0, 6),
        (Theme::Meadow, 2) => (-3.0, 5),
        (Theme::Clouds, 1 | 2) => (0.0, 5),
        (Theme::Island, 0) => (0.0, 4),
        (Theme::Haunted, 0) => (0.0, 4),
        _ => return None,
    };
    // Un pixel plus bas que le haut : ses pattes sont dans la fleur.
    let half = SIZE.y as f32 / 2.0;
    Some(Vec2::new(x, height as f32 - 1.0 + half) * 2.0)
}

/// Les couleurs de ce monde ; des papillons de nuit au manoir.
fn colors(theme: Theme) -> [usize; 3] {
    match theme {
        Theme::Clouds => [1, 2, 3],
        Theme::Island => [0, 3, 1],
        Theme::Haunted => [4, 5, 5],
        _ => [0, 1, 2],
    }
}

/// Le papillon de la touffe qui pousse sur cette case de sol : toujours le meme.
fn butterfly_at(file: &LevelFile, cell: IVec2) -> Option<Butterfly> {
    let perch = perch(file.theme, tuft_at(file, cell)?)?;
    let dice =
        (cell.x as u32 ^ 0x5bd1).wrapping_mul(0x9e37_79b1) ^ (cell.y as u32).wrapping_mul(77);
    let dice = (dice ^ (dice >> 13)) as usize;
    let above = cell + IVec2::Y;
    if is_wet(file, above) {
        return None;
    }
    let free = |cell: IVec2| {
        cell.y < file.ceiling(cell.x) && file.at(cell) == '.' && !veil::covers(file, cell)
    };
    // Un sur deux, et jamais dans un coin ou il ne pourrait pas s'envoler.
    let rise = (1..=RISE)
        .take_while(|up| free(above + IVec2::Y * *up))
        .count() as i32;
    if dice % 2 == 1 || rise < 2 {
        return None;
    }
    let roam = |side: i32| {
        let clear = |x: &i32| (1..=rise).all(|up| free(above + IVec2::new(side * x, up)));
        (1..=ROAM).take_while(clear).count() as f32 * TILE
    };
    let foot = center(above) - Vec2::Y * TILE / 2.0;
    let sky = Vec3::new((rise as f32 - 0.5) * TILE, roam(-1), roam(1));
    let row = colors(file.theme)[dice / 2 % 3];
    let clock = dice as f32 % 100.0 / 100.0 * TAU;
    Some(Butterfly::new(foot + perch, sky, row, clock))
}

pub fn spawn_butterflies(commands: &mut Commands, art: &Art, file: &LevelFile) {
    let cells = file.cells().filter(|(_, symbol)| *symbol == '#');
    for butterfly in cells.filter_map(|(cell, _)| butterfly_at(file, cell)) {
        let sprite = Sprite {
            custom_size: Some(SIZE.as_vec2() * 2.0),
            ..art.butterflies.sprite(butterfly.image())
        };
        let transform = Transform::from_translation(butterfly.home.extend(PERCHED));
        commands.spawn((LevelEntity, butterfly, sprite, transform));
    }
}

pub struct ButterflyPlugin;

impl Plugin for ButterflyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, flutter.run_if(in_state(AppState::Playing)));
    }
}

fn flutter(
    time: Res<Time>,
    walkers: Query<(&Walk, Has<Player>)>,
    mut butterflies: Query<(&mut Butterfly, &mut Transform, &mut Sprite)>,
) {
    let dt = step(&time);
    if dt == 0.0 {
        return;
    }
    let hero = walkers
        .iter()
        .find(|(_, hero)| *hero)
        .map(|(walk, _)| (walk.feet(), walk.moved().x / dt));
    for (mut butterfly, mut transform, mut sprite) in &mut butterflies {
        let brushed = walkers
            .iter()
            .filter(|(_, hero)| !hero)
            .map(|(walk, _)| butterfly.home - walk.feet())
            .find(|gap| gap.length() < BRUSHED);
        butterfly.update(hero, brushed, dt);
        let resting = butterfly.mood == Mood::Resting;
        let depth = if resting { PERCHED } else { ALOFT };
        transform.translation = butterfly.position.extend(depth);
        if butterfly.velocity.x.abs() > 12.0 {
            sprite.flip_x = butterfly.velocity.x < 0.0;
        }
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = butterfly.image();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    const DT: f32 = 1.0 / 60.0;

    fn sitting() -> Butterfly {
        let sky = Vec3::new(3.0 * TILE, 2.0 * TILE, 2.0 * TILE);
        Butterfly::new(Vec2::new(500.0, 80.0), sky, 0, 0.0)
    }

    #[test]
    fn the_image_matches() {
        let png = std::fs::read("assets/butterflies.png").unwrap();
        let size = [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()));
        let cells = UVec2::new(FRAMES as u32, COLORS as u32);
        assert_eq!(UVec2::from(size), (SIZE + 2) * cells);
    }

    #[test]
    fn it_flies_away_from_kitsu_then_comes_back() {
        let mut butterfly = sitting();
        let home = butterfly.home;
        let far = Some((home - Vec2::X * 8.0 * TILE, 0.0));
        (0..120).for_each(|_| butterfly.update(far, None, DT));
        assert_eq!((butterfly.mood, butterfly.position), (Mood::Resting, home));
        // Il arrive de la gauche, et reste la.
        let near = Some((home - Vec2::X * TILE, 0.0));
        for _ in 0..180 {
            butterfly.update(near, None, DT);
        }
        let away = butterfly.position - home;
        assert!(away.x > TILE && away.y > 2.0 * TILE, "{away}");
        // Il est reparti.
        (0..600).for_each(|_| butterfly.update(far, None, DT));
        assert_eq!((butterfly.mood, butterfly.position), (Mood::Resting, home));
    }

    #[test]
    fn running_scares_it_from_further() {
        let gap = Vec2::X * (SHY + RUSH / 2.0);
        for (speed, scared) in [(0.0, false), (RUN_SPEED, true)] {
            let mut butterfly = sitting();
            butterfly.update(Some((butterfly.home - gap, speed)), None, DT);
            assert_eq!(butterfly.mood != Mood::Resting, scared);
        }
    }

    #[test]
    fn every_flowery_world_has_some() {
        let levels = Levels::load();
        for (number, file) in (1..).map_while(|number| Some((number, levels.get(number)?))) {
            let count = file
                .cells()
                .filter(|(cell, _)| butterfly_at(file, *cell).is_some())
                .count();
            let flowery =
                (0..=crate::art::tuft::TALL).any(|kind| perch(file.theme, kind).is_some());
            assert_eq!(count > 0, flowery, "niveau {number}");
            assert!(count < 60, "niveau {number} : {count}");
        }
    }
}
