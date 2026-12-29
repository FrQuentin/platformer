//! Les plateformes a poulie : deux plateformes pendues a la meme corde. Celle
//! ou le heros se pose descend, et l'autre monte. Vides, elles reviennent
//! doucement a la meme place.

use bevy::prelude::*;

use crate::{
    art::{Art, pulley as image, rigging},
    hazard::Kind,
    level::{DEPTH, Level, LevelEntity, Theme},
    physics::TILE,
};

/// Son symbole en memoire, ecrit '±' dans les fichiers (voir note.rs).
pub const PULLEY: char = '\u{4}';

/// Jusqu'ou elles montent et descendent.
const REACH: f32 = 3.0 * TILE;
/// Leur vitesse sous le poids du heros, puis quand elles reviennent.
const FALL: f32 = 60.0;
const BACK: f32 = 40.0;
/// Elles demarrent et freinent en douceur.
const PULL: f32 = 5.0;
const GRIP: f32 = 420.0;
/// La part de sa chute qu'il donne en se posant, et le plus grand choc.
const SHOCK: f32 = 0.25;
const HARDEST: f32 = 190.0;
/// Deux plateformes plus loin que cela, en cases, ne vont pas ensemble.
const FARTHEST: Vec2 = Vec2::new(12.0, 8.0);
/// De la plus haute a la poutre, en cases : au plus, et au moins.
const ABOVE: i32 = 6;
const NEAREST: i32 = 3;
/// Jusqu'ou l'on cherche un sol pour son mat.
const MAST: i32 = 4;

/// Deux plateformes, par leur numero. Leur etat est dans `Level::touched`, pour
/// que le solveur puisse essayer plusieurs suites : a la place de celle de
/// gauche, de combien elle est montee ; a la place de l'autre, sa vitesse.
pub struct Pulley {
    left: usize,
    right: usize,
    /// La ligne de la poutre.
    row: i32,
    /// Jusqu'ou descend, et monte, celle de gauche.
    low: f32,
    high: f32,
}

impl Pulley {
    /// Ce qui bouge a gauche bouge a l'envers a droite.
    fn side(&self, index: usize) -> f32 {
        if index == self.left { 1.0 } else { -1.0 }
    }

    /// Une image de plus. `riding` : la plateforme qui porte le heros.
    pub fn advance(&self, touched: &mut [f32], riding: Option<usize>, dt: f32) {
        let (before, mut speed) = (touched[self.left], touched[self.right]);
        let (goal, fastest) = match riding {
            Some(index) if index == self.left => (self.low, FALL),
            Some(index) if index == self.right => (self.high, FALL),
            _ => (0.0, BACK),
        };
        let wanted = ((goal - before) * PULL).clamp(-fastest, fastest);
        speed += (wanted - speed).clamp(-GRIP * dt, GRIP * dt);
        let mut now = (before + speed * dt).clamp(self.low, self.high);
        if (goal - now).abs() < 0.1 && speed.abs() < 3.0 {
            now = goal;
        }
        touched[self.left] = now;
        touched[self.right] = if dt > 0.0 { (now - before) / dt } else { 0.0 };
    }

    /// Le heros vient de se poser dessus, a cette vitesse.
    pub fn land(&self, touched: &mut [f32], index: usize, fall: f32) {
        let shock = (fall * SHOCK).clamp(0.0, HARDEST);
        touched[self.right] -= self.side(index) * shock;
    }
}

impl Level {
    /// La poulie de cette plateforme.
    pub fn pulley(&self, index: usize) -> Option<&Pulley> {
        match self.platforms[index].kind {
            Kind::Pulley(pulley) => pulley.map(|pulley| &self.pulleys[pulley]),
            _ => None,
        }
    }

    /// Le milieu du bord superieur d'une plateforme, a cet instant.
    pub fn platform_top(&self, touched: &[f32], index: usize, time: f32) -> Vec2 {
        let lift = self
            .pulley(index)
            .map_or(0.0, |pulley| pulley.side(index) * touched[pulley.left]);
        self.platforms[index].top(time) + Vec2::Y * lift
    }

    /// De combien elle vient de bouger.
    pub fn platform_shift(&self, touched: &[f32], index: usize, time: f32, dt: f32) -> Vec2 {
        let platform = &self.platforms[index];
        let speed = self
            .pulley(index)
            .map_or(0.0, |pulley| pulley.side(index) * touched[pulley.right]);
        platform.top(time) - platform.top(time - dt) + Vec2::Y * speed * dt
    }

    /// De quoi distinguer deux moments ou les poulies ne sont pas pareilles.
    pub fn pulley_key(&self, touched: &[f32]) -> i32 {
        let steps = self.pulleys.iter().zip(1..);
        steps
            .map(|(pulley, rank)| rank * (touched[pulley.left] / 12.0).round() as i32)
            .sum()
    }

    /// Les cases d'une plateforme : la premiere, et la derniere.
    fn platform_cells(&self, index: usize) -> (IVec2, IVec2) {
        let platform = &self.platforms[index];
        let first = platform.home - Vec2::new((platform.width - TILE) / 2.0, TILE / 2.0);
        let first = (first / TILE).floor().as_ivec2();
        let count = (platform.width / TILE) as i32;
        (first, first + IVec2::X * (count - 1))
    }

    /// Attache ensemble les plateformes a poulie les plus proches, de gauche a
    /// droite. Une plateforme seule reste immobile.
    pub fn tie_pulleys(&mut self) {
        let mut alone: Vec<_> = (0..self.platforms.len())
            .filter(|&index| matches!(self.platforms[index].kind, Kind::Pulley(_)))
            .collect();
        alone.sort_by(|&a, &b| {
            let place = |index: usize| self.platforms[index].home;
            place(a).x.total_cmp(&place(b).x)
        });
        while !alone.is_empty() {
            let left = alone.remove(0);
            let (_, end) = self.platform_cells(left);
            let gap = |right: usize| {
                let gap = self.platform_cells(right).0 - end;
                (gap.as_vec2() - Vec2::X).abs()
            };
            let fits = |right: usize| {
                let beside = self.platform_cells(right).0.x > end.x;
                beside && gap(right).cmple(FARTHEST).all()
            };
            let far = |right: usize| gap(right).dot(Vec2::new(1.0, 2.0));
            let nearest = (0..alone.len())
                .filter(|&at| fits(alone[at]))
                .min_by(|&a, &b| far(alone[a]).total_cmp(&far(alone[b])));
            let Some(right) = nearest.map(|at| alone.remove(at)) else {
                continue;
            };
            let pulley = self.tie(left, right);
            for index in [left, right] {
                self.platforms[index].kind = Kind::Pulley(Some(self.pulleys.len()));
                self.touched[index] = 0.0;
            }
            self.pulleys.push(pulley);
        }
    }

    fn tie(&self, left: usize, right: usize) -> Pulley {
        let ends = [left, right].map(|index| self.platform_cells(index));
        let free = |(first, last): (IVec2, IVec2), y: i32| {
            (first.x..=last.x).all(|x| !self.is_solid(IVec2::new(x, y)))
        };
        let highest = ends[0].0.y.max(ends[1].0.y);
        // La poutre passe au-dessus de tout ce qu'il y a entre elles.
        let across = (ends[0].0, ends[1].1);
        let clear = (1..=ABOVE).take_while(|up| free(across, highest + up));
        // Ni trop haut : le bandeau de l'ecran la cacherait.
        let roofs = self.ceilings[across.0.x as usize..=across.1.x as usize].iter();
        let visible = roofs.min().map_or(ABOVE, |roof| roof - 4 - highest);
        let row = highest + (clear.count() as i32).min(visible).max(NEAREST);
        let room = |cells: (IVec2, IVec2)| {
            let y = cells.0.y;
            let up = (y + 1..row - 1).take_while(|&y| free(cells, y)).count();
            let down = (-DEPTH..y).rev().take_while(|&y| free(cells, y)).count();
            [up, down].map(|cells| (cells as f32 * TILE).min(REACH))
        };
        let [[up, down], [other_up, other_down]] = ends.map(room);
        Pulley {
            left,
            right,
            row,
            low: -down.min(other_up),
            high: up.min(other_down),
        }
    }
}

/// Jusqu'ou va une plateforme, pour l'editeur : vers le bas, et vers le haut.
pub fn reach(level: &Level, index: usize) -> Option<(f32, f32)> {
    let pulley = level.pulley(index)?;
    Some(if index == pulley.left {
        (pulley.low, pulley.high)
    } else {
        (-pulley.high, -pulley.low)
    })
}

/// Une case de la planche ; ou l'anneau ou la corde s'attache.
#[derive(Component)]
pub struct Board {
    index: usize,
    shift: Vec2,
}

/// Un morceau de corde, a cette distance de sa plateforme.
#[derive(Component)]
pub struct Strand {
    index: usize,
    along: f32,
    /// La hauteur ou la roue le cache.
    end: f32,
}

/// Un morceau de la corde qui passe d'une roue a l'autre.
#[derive(Component)]
pub struct Across {
    index: usize,
    x: f32,
}

/// Une roue : elle tourne avec la corde.
#[derive(Component)]
pub struct Wheel(usize);

/// Un morceau de corde, et le rayon d'une roue.
const PART: f32 = TILE / 2.0;
const RADIUS: f32 = 13.0;

/// L'image d'une planche d'une case, pour l'editeur.
pub fn sprite(art: &Art, theme: Theme) -> Sprite {
    art.pulleys.sprite(image::first(theme) + image::ALONE)
}

pub fn spawn_pulleys(commands: &mut Commands, art: &Art, level: &Level) {
    let first = image::first(level.theme);
    for (index, platform) in level.platforms.iter().enumerate() {
        if !matches!(platform.kind, Kind::Pulley(_)) {
            continue;
        }
        let count = (platform.width / TILE) as usize;
        for i in 0..count {
            let x = (i as f32 - (count as f32 - 1.0) / 2.0) * TILE;
            commands.spawn((
                LevelEntity,
                Board {
                    index,
                    shift: Vec2::new(x, -TILE / 2.0),
                },
                art.pulleys
                    .sprite(first + crate::hazard::platform_part(i, count)),
                // pulley_movement place tout des la premiere image.
                Transform::from_xyz(-TILE, 0.0, 0.5),
            ));
        }
        commands.spawn((
            LevelEntity,
            Board {
                index,
                shift: Vec2::Y * TILE / 2.0,
            },
            art.pulleys.sprite(first + image::RING),
            Transform::from_xyz(-TILE, 0.0, 0.45),
        ));
    }
    for pulley in &level.pulleys {
        spawn_pulley(commands, art, level, pulley);
    }
}

fn spawn_pulley(commands: &mut Commands, art: &Art, level: &Level, pulley: &Pulley) {
    let first = image::first(level.theme);
    let rope = rigging::first(level.theme) + rigging::ROPE;
    let height = (pulley.row as f32 + 0.5) * TILE;
    let [left, right] = [pulley.left, pulley.right].map(|index| level.platforms[index].home);
    // La corde passe sur le bord exterieur de chaque roue.
    let wheels = [left.x + RADIUS, right.x - RADIUS];
    for (index, home, x) in [
        (pulley.left, left, wheels[0]),
        (pulley.right, right, wheels[1]),
    ] {
        commands.spawn((
            LevelEntity,
            Wheel(index),
            art.pulleys.sprite(first + image::WHEEL),
            Transform::from_xyz(x, height, 0.42),
        ));
        // Assez longue pour la plateforme tout en bas.
        let longest = height - home.y + REACH;
        for part in 0..(longest / PART).ceil() as usize {
            commands.spawn((
                LevelEntity,
                Strand {
                    index,
                    along: (part as f32 + 0.5) * PART,
                    end: height,
                },
                art.ropes.sprite(rope),
                Transform::from_xyz(-TILE, 0.0, 0.35),
            ));
        }
    }
    // Entre les roues, posee dessus.
    let between = ((wheels[1] - wheels[0]) / PART).ceil() as usize;
    for part in 0..between {
        commands.spawn((
            LevelEntity,
            Across {
                index: pulley.left,
                x: wheels[0] + part as f32 * PART,
            },
            art.ropes.sprite(rope),
            Transform::from_xyz(-TILE, height + RADIUS, 0.35)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ));
    }
    for (sprite, place) in frame(art, level, pulley) {
        commands.spawn((LevelEntity, sprite, Transform::from_translation(place)));
    }
}

/// La poutre, et le mat qui la porte s'il n'y a pas de plafond.
fn frame(art: &Art, level: &Level, pulley: &Pulley) -> Vec<(Sprite, Vec3)> {
    let row = pulley.row;
    let middle = |index: usize| (level.platforms[index].home.x / TILE).floor() as i32;
    let (from, to) = (middle(pulley.left), middle(pulley.right));
    let hung = (from..=to).any(|x| level.is_solid(IVec2::new(x, row + 1)));
    let mast = stand(level, pulley).filter(|_| !hung);
    let piece = |image: usize, cell: IVec2, z: f32| {
        let sprite = art.ropes.sprite(rigging::first(level.theme) + image);
        (sprite, ((cell.as_vec2() + 0.5) * TILE).extend(z))
    };
    let (mut start, mut end) = (from, to);
    let mut pieces = Vec::new();
    if let Some(foot) = mast {
        (start, end) = (from.min(foot.x + 1), to.max(foot.x - 1));
        let head = IVec2::new(foot.x, row);
        pieces.extend((foot.y..row).map(|y| piece(rigging::MAST, IVec2::new(foot.x, y), -0.32)));
        pieces.push(piece(rigging::CROSS, head, -0.3));
        pieces.push(piece(rigging::TOP, head + IVec2::Y, -0.31));
    }
    pieces.extend((start..=end).map(|x| piece(rigging::YARD, IVec2::new(x, row), -0.31)));
    pieces
}

/// Le pied du mat : le sol le plus proche, a cote d'une des plateformes.
fn stand(level: &Level, pulley: &Pulley) -> Option<IVec2> {
    let left = level.platform_cells(pulley.left).0.x;
    let right = level.platform_cells(pulley.right).1.x;
    let sides = (1..=MAST).flat_map(|far| [left - far, right + far]);
    sides
        .filter(|&x| (0..level.width).contains(&x))
        .find_map(|x| {
            let solid = |&y: &i32| level.is_solid(IVec2::new(x, y));
            let floor = (-DEPTH..=pulley.row + 1).rev().find(solid)?;
            // Pas dans un mur, ni au fond d'un trou.
            (floor < pulley.row - 1 && floor >= 0).then_some(IVec2::new(x, floor + 1))
        })
}

/// Dans le jeu, et dans l'editeur ou rien ne bouge.
#[allow(clippy::type_complexity)]
pub fn pulley_movement(
    level: Res<Level>,
    mut boards: Query<(&Board, &mut Transform)>,
    mut strands: Query<(&Strand, &mut Transform), Without<Board>>,
    mut across: Query<(&Across, &mut Transform), (Without<Board>, Without<Strand>)>,
    mut wheels: Query<(&Wheel, &mut Transform), (Without<Board>, Without<Strand>, Without<Across>)>,
) {
    // Une plateforme a poulie ne depend pas du temps.
    let top = |index: usize| level.platform_top(&level.touched, index, 0.0);
    let lift = |index: usize| top(index).y - level.platforms[index].home.y;
    for (board, mut place) in &mut boards {
        let wanted = top(board.index) + board.shift;
        place.translation = wanted.extend(place.translation.z);
    }
    for (strand, mut place) in &mut strands {
        let mut wanted = top(strand.index) + Vec2::Y * strand.along;
        // Ce qui depasse attend derriere la roue.
        wanted.y = wanted.y.min(strand.end);
        place.translation = wanted.extend(place.translation.z);
    }
    // Quand la gauche monte, la corde file vers la droite.
    for (piece, mut place) in &mut across {
        place.translation.x = piece.x + lift(piece.index).rem_euclid(PART);
    }
    for (wheel, mut place) in &mut wheels {
        let pulley = level.pulley(wheel.0);
        let turned = pulley.map_or(0.0, |pulley| lift(pulley.left)) / RADIUS;
        place.rotation = Quat::from_rotation_z(-turned);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        level::{HEIGHT, LevelFile},
        player::{Input, PLAYER_SIZE, Player, advance},
    };

    /// Un niveau vide, avec ces cases en plus.
    fn level(cells: &[(i32, i32, char)]) -> Level {
        let mut file = LevelFile::blank("Essai".into());
        for x in 38..70 {
            for y in 0..HEIGHT as i32 {
                file.paint(IVec2::new(x, y), '.').ok();
            }
        }
        for &(x, y, symbol) in cells {
            file.paint(IVec2::new(x, y), symbol).unwrap();
        }
        Level::new(&file)
    }

    fn row(x: i32, y: i32) -> [(i32, i32, char); 3] {
        [0, 1, 2].map(|i| (x + i, y, PULLEY))
    }

    /// Le heros reste sur une plateforme. Les hauteurs des deux, a chaque image.
    fn ride(level: &Level, on: usize, seconds: f32, rate: f32) -> (Vec<Vec2>, Player) {
        let mut touched = level.touched.clone();
        let mut position = level.platforms[on].home + Vec2::Y * (PLAYER_SIZE.y / 2.0 + 4.0);
        let (mut player, mut velocity) = (Player::default(), Vec2::ZERO);
        let frames = (seconds * rate) as i32;
        let run = |frame: i32| {
            advance(
                &mut player,
                &mut position,
                &mut velocity,
                Input::default(),
                level,
                &mut touched,
                frame as f32 / rate,
                1.0 / rate,
            );
            let top = |index| level.platform_top(&touched, index, 0.0).y;
            if frame > rate as i32 / 5 {
                let feet = position.y - PLAYER_SIZE.y / 2.0;
                assert!((feet - top(on)).abs() < 0.01, "il ne la suit pas");
            }
            Vec2::new(top(0), top(1))
        };
        let heights = (1..=frames).map(run).collect();
        (heights, player)
    }

    /// Celle du heros descend, l'autre monte d'autant ; et l'inverse. Pareil sur
    /// un ecran lent ou rapide.
    #[test]
    fn one_goes_down_and_the_other_goes_up() {
        let level = level(&[row(44, 6), row(51, 6)].concat());
        let home = level.platforms[0].home.y;
        for rate in [30.0, 60.0, 144.0] {
            for (on, side) in [(0, -1.0), (1, 1.0)] {
                let (heights, player) = ride(&level, on, 3.0, rate);
                assert_eq!(player.riding, Some(on));
                for both in &heights {
                    assert!((both.x + both.y - 2.0 * home).abs() < 0.01);
                }
                let last = heights.last().unwrap();
                assert!((last.x - home - side * REACH).abs() < 0.5, "{last}");
            }
        }
    }

    /// Elles demarrent sans a-coup, et reviennent quand il s'en va.
    #[test]
    fn they_come_back_when_empty() {
        let level = level(&[row(44, 6), row(51, 6)].concat());
        let mut touched = level.touched.clone();
        let mut run = |riding, seconds: f32| {
            for _ in 0..(seconds * 60.0) as i32 {
                level.pulleys[0].advance(&mut touched, riding, 1.0 / 60.0);
            }
            touched[0]
        };
        assert!(run(Some(0), 0.1) > -8.0);
        assert!((run(Some(0), 3.0) + REACH).abs() < 0.5);
        let back = run(None, 0.5);
        assert!((-REACH + 5.0..-60.0).contains(&back), "{back}");
        assert_eq!(run(None, 6.0), 0.0);
        assert!((run(Some(1), 3.0) - REACH).abs() < 0.5);
    }

    /// Une attaque vers le bas la fait partir plus vite.
    #[test]
    fn a_hard_landing_gives_a_push() {
        let level = level(&[row(44, 6), row(51, 6)].concat());
        let after = |fall| {
            let mut touched = level.touched.clone();
            level.pulleys[0].land(&mut touched, 1, fall);
            for _ in 0..12 {
                level.pulleys[0].advance(&mut touched, Some(1), 1.0 / 60.0);
            }
            touched[0]
        };
        assert!(after(880.0) > after(300.0) && after(300.0) > after(0.0));
        assert!(after(5000.0) <= REACH);
    }

    /// Le sol sous l'une, ou un plafond sur l'autre, arretent les deux.
    #[test]
    fn they_stop_before_the_ground_and_the_ceiling() {
        let mut cells = [row(44, 6), row(51, 6)].concat();
        cells.push((45, 4, '#'));
        let floor = level(&cells);
        assert_eq!(
            (floor.pulleys[0].low, floor.pulleys[0].high),
            (-TILE, REACH)
        );
        cells.pop();
        cells.push((52, 9, '#'));
        let ceiling = level(&cells);
        assert_eq!(ceiling.pulleys[0].low, -TILE);
        // La poutre est plus basse : celle de gauche monte moins aussi.
        assert_eq!(ceiling.pulleys[0].high, TILE);
    }

    /// Meme tres haut, la poutre reste sous le bandeau de l'ecran.
    #[test]
    fn the_beam_stays_on_screen() {
        for (y, beam) in [(3, 9), (6, 11), (8, 11), (10, 13)] {
            let level = level(&[row(44, y), row(51, y)].concat());
            assert_eq!(level.pulleys[0].row, beam);
        }
    }

    /// Chacune avec la plus proche ; celle qui reste ne bouge pas.
    #[test]
    fn the_nearest_ones_go_together() {
        let ties = |cells: &[(i32, i32, char)]| {
            let level = level(cells);
            let place = |index| level.platform_cells(index).0;
            let pairs = level.pulleys.iter();
            let pairs = pairs.map(|one| (place(one.left), place(one.right)));
            let pairs: Vec<_> = pairs.map(|(a, b)| (a.x, a.y, b.x, b.y)).collect();
            let alone = level.platforms.iter();
            let alone = alone.filter(|one| one.kind == Kind::Pulley(None)).count();
            (pairs, alone)
        };
        assert_eq!(
            ties(&[row(40, 3), row(46, 3), row(53, 5), row(60, 5)].concat()),
            (vec![(40, 3, 46, 3), (53, 5, 60, 5)], 0)
        );
        // Deux etages : chacun la sienne.
        assert_eq!(
            ties(&[row(40, 2), row(41, 9), row(48, 9), row(49, 2)].concat()),
            (vec![(40, 2, 49, 2), (41, 9, 48, 9)], 0)
        );
        assert_eq!(ties(&row(44, 5)), (vec![], 1));
        assert_eq!(ties(&[row(39, 5), row(62, 5)].concat()), (vec![], 2));
    }

    /// Seule, elle porte le heros sans bouger.
    #[test]
    fn a_lonely_one_stays_still() {
        let level = level(&row(44, 5));
        let mut touched = level.touched.clone();
        let mut position = level.platforms[0].home + Vec2::Y * 40.0;
        let (mut player, mut velocity) = (Player::default(), Vec2::ZERO);
        for frame in 0..120 {
            let time = frame as f32 / 60.0;
            let still = Input::default();
            advance(
                &mut player,
                &mut position,
                &mut velocity,
                still,
                &level,
                &mut touched,
                time,
                1.0 / 60.0,
            );
        }
        let feet = position.y - PLAYER_SIZE.y / 2.0;
        assert_eq!((player.riding, feet), (Some(0), level.platforms[0].home.y));
    }
}
