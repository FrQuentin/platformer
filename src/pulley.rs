//! Les plateformes a poulie : deux plateformes pendues a la meme corde. Celle
//! ou le heros se pose descend, et l'autre monte. Vides, elles reviennent
//! doucement a la meme place. Une caisse (voir boxes.rs) pese plus que lui. S'il reste trop longtemps en bas, la corde casse :
//! elles tombent toutes les deux, et ne reviennent que plus tard.

use bevy::prelude::*;

use crate::{
    art::{Art, Retouch, pulley as image, rigging},
    hazard::Kind,
    lang::tr,
    level::{DEPTH, Level, LevelEntity, LevelFile, SKY, Theme},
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
/// Le temps qu'elle tient avec lui tout en bas, en tremblant ; puis celui ou
/// elles ne sont plus la, apres la chute.
const HOLDS: f32 = 1.2;
const GONE: f32 = 3.5;
/// Elles tombent comme lui, et s'effacent.
const DROP: f32 = 1500.0;
const FADE: std::ops::Range<f32> = 0.45..0.9;
/// On les voit revenir avant de pouvoir s'y poser.
const GHOST: f32 = 0.5;
/// Deux plateformes plus loin que cela, en cases, ne vont pas ensemble.
const FARTHEST: Vec2 = Vec2::new(12.0, 8.0);
/// De la plus haute a la poutre, en cases : au plus, et au moins.
const ABOVE: i32 = 6;
const NEAREST: i32 = 3;
/// Jusqu'ou l'on cherche un sol pour son mat.
const MAST: i32 = 4;

/// Deux plateformes, par leur numero. Leur etat est dans `Level::touched`, pour
/// que le solveur puisse essayer plusieurs suites : a la place de celle de
/// gauche, de combien elle est montee ; a la place de l'autre, sa vitesse ; et
/// apres toutes les plateformes, l'usure de sa corde.
pub struct Pulley {
    left: usize,
    right: usize,
    /// La place de l'usure : le temps qu'il est reste en bas. Passe `HOLDS`,
    /// elle est cassee, et cela compte le temps depuis.
    wear: usize,
    rig: Rig,
}

/// Une plateforme, de sa premiere a sa derniere case.
pub type Row = (IVec2, IVec2);

/// Ce qui tient deux plateformes : celle de gauche, puis l'autre.
#[derive(Clone, Copy)]
pub struct Rig {
    pub ends: [Row; 2],
    /// La ligne de la poutre.
    row: i32,
    /// Jusqu'ou descend, et monte, celle de gauche.
    low: f32,
    high: f32,
}

impl Rig {
    /// Chacune peut-elle descendre sous le heros ?
    pub fn works(&self) -> bool {
        self.low < 0.0 && self.high > 0.0
    }

    /// Les cases que chacune peut atteindre, de la plus basse a la plus haute.
    pub fn reach(&self) -> [Row; 2] {
        let cells = |shift: f32| IVec2::Y * (shift / TILE).round() as i32;
        let [left, right] = self.ends;
        [
            (left.0 + cells(self.low), left.1 + cells(self.high)),
            (right.0 - cells(self.high), right.1 - cells(self.low)),
        ]
    }
}

/// Le milieu du bord superieur d'une plateforme au repos.
fn home((first, last): Row) -> Vec2 {
    Vec2::new((first.x + last.x + 1) as f32 / 2.0, (first.y + 1) as f32) * TILE
}

/// Celles qui vont ensemble : chacune avec la plus proche, de gauche a droite.
pub fn pairs(rows: &[Row]) -> Vec<(usize, usize)> {
    let mut alone: Vec<_> = (0..rows.len()).collect();
    alone.sort_by(|&a, &b| home(rows[a]).x.total_cmp(&home(rows[b]).x));
    let mut pairs = Vec::new();
    while !alone.is_empty() {
        let left = alone.remove(0);
        let end = rows[left].1;
        let gap = |right: usize| ((rows[right].0 - end).as_vec2() - Vec2::X).abs();
        let fits = |right: usize| rows[right].0.x > end.x && gap(right).cmple(FARTHEST).all();
        let far = |right: usize| gap(right).dot(Vec2::new(1.0, 2.0));
        let nearest = (0..alone.len())
            .filter(|&at| fits(alone[at]))
            .min_by(|&a, &b| far(alone[a]).total_cmp(&far(alone[b])));
        if let Some(at) = nearest {
            pairs.push((left, alone.remove(at)));
        }
    }
    pairs
}

/// Toutes les plateformes a poulie d'un fichier.
pub fn rows(file: &LevelFile) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for (cell, _) in file.cells().filter(|(_, symbol)| *symbol == PULLEY) {
        match rows.last_mut() {
            Some((_, last)) if *last + IVec2::X == cell => *last = cell,
            _ => rows.push((cell, cell)),
        }
    }
    rows
}

/// La plateforme de cette case, et celle qui va avec.
pub fn whole(file: &LevelFile, cell: IVec2) -> Vec<Row> {
    let rows = rows(file);
    let here = |&(first, last): &Row| first.y == cell.y && (first.x..=last.x).contains(&cell.x);
    let Some(index) = rows.iter().position(here) else {
        return Vec::new();
    };
    let pairs = pairs(&rows);
    let pair = pairs.iter().find(|(a, b)| [*a, *b].contains(&index));
    pair.map_or(vec![rows[index]], |&(a, b)| vec![rows[a], rows[b]])
}

/// Largeur d'une plateforme posee dans l'editeur, et de quoi les ecarter, d'un
/// milieu a l'autre : tout seul, au moins, et au plus.
const WIDE: i32 = 3;
const APART: i32 = 6;
const CLOSEST: i32 = 5;
const WIDEST: i32 = 14;

/// Les deux plateformes que poserait l'editeur. La premiere est au debut du
/// trait ; glisser emmene l'autre.
pub fn ahead(file: &LevelFile, start: IVec2, cell: IVec2) -> [Row; 2] {
    let part = file.part(file.is_inside(start.x));
    // Le niveau cache commence par un mur.
    let (first, last) = (part.start + i32::from(part.start > 0) + 1, part.end - 2);
    let start = IVec2::new(start.x.min(last).max(first), start.y);
    let pull = cell - start;
    let by = if pull.x.abs() < CLOSEST {
        IVec2::X
            * if start.x + APART > last {
                -APART
            } else {
                APART
            }
    } else {
        let x = pull.x.clamp(-WIDEST, WIDEST);
        let high = FARTHEST.y as i32;
        IVec2::new(x, pull.y.clamp(-high, high))
    };
    let row = |middle: IVec2| {
        let side = IVec2::X * (WIDE / 2);
        (middle - side, middle + side)
    };
    let other = start + by;
    let other = IVec2::new(other.x.min(last).max(first), other.y);
    if other.x < start.x {
        [row(other), row(start)]
    } else {
        [row(start), row(other)]
    }
}

/// Peut-on les poser la ? Sinon, pourquoi. `level` : ce niveau, construit.
pub fn check(file: &LevelFile, level: &Level, ends: [Row; 2]) -> Result<(), &'static str> {
    let cells = |(first, last): Row| (first.x..=last.x).map(move |x| IVec2::new(x, first.y));
    let free = |cell: IVec2| file.contains(cell) && file.at(cell) == '.';
    let apart = ends[0].1.x < ends[1].0.x;
    if !apart || !ends.into_iter().flat_map(cells).all(free) {
        return Err(tr(
            "Il faut de la place pour les deux plateformes",
            "Both platforms need some room",
        ));
    }
    // Les autres gardent la leur, et ces deux-la vont ensemble.
    let old = rows(file);
    let mut all = old.clone();
    all.extend(ends);
    let touches = |a: Row, b: Row| a.0.y == b.0.y && a.0.x <= b.1.x + 1 && b.0.x <= a.1.x + 1;
    let glued = old.iter().any(|&a| ends.iter().any(|&b| touches(a, b)));
    let mut wanted = pairs(&old);
    wanted.push((old.len(), old.len() + 1));
    let mut found = pairs(&all);
    found.sort();
    wanted.sort();
    // Elles ne se traversent pas en bougeant.
    let rig = level.rig(ends);
    let meets = |a: Row, b: Row| a.0.cmple(b.1).all() && b.0.cmple(a.1).all();
    let others = level.pulleys.iter().flat_map(|pulley| pulley.rig.reach());
    let crosses = others
        .into_iter()
        .any(|a| rig.reach().iter().any(|&b| meets(a, b)));
    if glued || crosses || found != wanted {
        return Err(tr(
            "Trop près d'une autre poulie",
            "Too close to another pulley",
        ));
    }
    if !rig.works() {
        return Err(tr(
            "Il faut du vide au-dessus et en dessous",
            "It needs empty space above and below",
        ));
    }
    Ok(())
}

/// Ce qui arrive a la corde.
pub enum Strain {
    Creaks,
    Snaps,
}

impl Pulley {
    /// Ce qui bouge a gauche bouge a l'envers a droite.
    fn side(&self, index: usize) -> f32 {
        if index == self.left { 1.0 } else { -1.0 }
    }

    /// Celle de gauche, puis l'autre.
    pub fn ends(&self) -> [usize; 2] {
        [self.left, self.right]
    }

    /// Une image de plus. `weights` : ce que porte chaque cote (voir boxes.rs) ;
    /// le plus lourd descend. `riding` : la plateforme qui porte le heros.
    pub fn advance(
        &self,
        touched: &mut [f32],
        weights: [f32; 2],
        riding: Option<usize>,
        dt: f32,
    ) -> Option<Strain> {
        if touched[self.wear] >= HOLDS {
            touched[self.wear] += dt;
            touched[self.right] = 0.0;
            if touched[self.wear] >= HOLDS + GONE {
                (touched[self.left], touched[self.wear]) = (0.0, 0.0);
            }
            return None;
        }
        let (before, mut speed) = (touched[self.left], touched[self.right]);
        let [left, right] = weights;
        let (goal, fastest, heavy) = if left > right {
            (self.rig.low, FALL, Some(self.left))
        } else if right > left {
            (self.rig.high, FALL, Some(self.right))
        } else {
            (0.0, BACK, None)
        };
        let wanted = ((goal - before) * PULL).clamp(-fastest, fastest);
        speed += (wanted - speed).clamp(-GRIP * dt, GRIP * dt);
        let mut now = (before + speed * dt).clamp(self.rig.low, self.rig.high);
        if (goal - now).abs() < 0.1 && speed.abs() < 3.0 {
            now = goal;
        }
        touched[self.left] = now;
        touched[self.right] = if dt > 0.0 { (now - before) / dt } else { 0.0 };
        // Tout en bas, la corde s'use ; ailleurs, elle se remet deux fois plus vite.
        let worn = touched[self.wear];
        // Seulement sous lui : une caisse peut y rester.
        let loaded = heavy.is_some() && riding == heavy;
        if !loaded || (goal - now).abs() > 2.0 {
            touched[self.wear] = (worn - 2.0 * dt).max(0.0);
            return None;
        }
        touched[self.wear] = worn + dt;
        if worn + dt >= HOLDS {
            touched[self.right] = 0.0;
            return Some(Strain::Snaps);
        }
        (worn == 0.0).then_some(Strain::Creaks)
    }

    /// Depuis combien de temps sa corde est cassee.
    fn broken(&self, touched: &[f32]) -> Option<f32> {
        let since = touched[self.wear] - HOLDS;
        (since >= 0.0).then_some(since)
    }

    /// Ce qu'on voit : de combien tout est decale, et son opacite.
    fn look(&self, touched: &[f32]) -> (Vec2, f32) {
        let Some(since) = self.broken(touched) else {
            // Elle tremble de plus en plus.
            let worn = touched[self.wear];
            return (Vec2::X * (worn * 70.0).sin() * 3.0 * worn / HOLDS, 1.0);
        };
        if since > GONE - GHOST {
            return (Vec2::ZERO, 0.4);
        }
        let fade = (FADE.end - since) / (FADE.end - FADE.start);
        let drop = DROP / 2.0 * since.min(FADE.end).powi(2);
        (Vec2::NEG_Y * drop, fade.clamp(0.0, 1.0))
    }

    #[cfg(test)]
    fn ride(&self, touched: &mut [f32], riding: Option<usize>, dt: f32) -> Option<Strain> {
        let weights = self.ends().map(|end| f32::from(riding == Some(end)));
        self.advance(touched, weights, riding, dt)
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

    /// Peut-on s'y poser ?
    pub fn platform_present(&self, touched: &[f32], index: usize, time: f32) -> bool {
        let whole = |pulley: &Pulley| pulley.broken(touched).is_none();
        self.platforms[index].present(time, touched[index]) && self.pulley(index).is_none_or(whole)
    }

    /// Sa corde va-t-elle casser ?
    pub fn creaks(&self, touched: &[f32], index: usize) -> bool {
        let worn = self.pulley(index).map_or(0.0, |one| touched[one.wear]);
        0.0 < worn && worn < HOLDS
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
            .map(|(pulley, rank)| {
                let height = (touched[pulley.left] / 12.0).round() as i32;
                rank * (height + 100 * (touched[pulley.wear] * 3.0).round() as i32)
            })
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

    /// Attache ensemble les plateformes a poulie : voir `pairs`. Une plateforme
    /// seule reste immobile.
    pub fn tie_pulleys(&mut self) {
        let found: Vec<_> = (0..self.platforms.len())
            .filter(|&index| matches!(self.platforms[index].kind, Kind::Pulley(_)))
            .collect();
        let rows: Vec<_> = found.iter().map(|&i| self.platform_cells(i)).collect();
        for (a, b) in pairs(&rows) {
            let (left, right) = (found[a], found[b]);
            for index in [left, right] {
                self.platforms[index].kind = Kind::Pulley(Some(self.pulleys.len()));
                self.touched[index] = 0.0;
            }
            let rig = self.rig([rows[a], rows[b]]);
            let wear = self.touched.len();
            self.touched.push(0.0);
            self.pulleys.push(Pulley {
                left,
                right,
                wear,
                rig,
            });
        }
    }

    /// Ce qui tiendrait ces deux plateformes ici.
    pub fn rig(&self, ends: [Row; 2]) -> Rig {
        let free = |(first, last): Row, y: i32| {
            (first.x..=last.x).all(|x| !self.is_solid(IVec2::new(x, y)))
        };
        let highest = ends[0].0.y.max(ends[1].0.y);
        // La poutre passe au-dessus de tout ce qu'il y a entre elles.
        let across = (ends[0].0, ends[1].1);
        let clear = (1..=ABOVE).take_while(|up| free(across, highest + up));
        // Ni trop haut : le bandeau de l'ecran la cacherait.
        let roofs = (across.0.x..=across.1.x).filter_map(|x| {
            let sky = i32::from(*self.skies.get(x as usize)?) * SKY;
            Some(self.ceilings[x as usize] - sky)
        });
        let visible = roofs.min().map_or(ABOVE, |roof| roof - 4 - highest);
        let row = highest + (clear.count() as i32).min(visible).max(NEAREST);
        let room = |cells: Row| {
            let y = cells.0.y;
            let up = (y + 1..row - 1).take_while(|&y| free(cells, y)).count();
            let down = (-DEPTH..y).rev().take_while(|&y| free(cells, y)).count();
            [up, down].map(|cells| (cells as f32 * TILE).min(REACH))
        };
        let [[up, down], [other_up, other_down]] = ends.map(room);
        Rig {
            ends,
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
        (pulley.rig.low, pulley.rig.high)
    } else {
        (-pulley.rig.high, -pulley.rig.low)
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
    y: f32,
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

/// La hauteur des roues, et leurs places.
fn wheels(rig: &Rig) -> (f32, [f32; 2]) {
    let [left, right] = rig.ends.map(home);
    // La corde passe sur le bord exterieur de chaque roue.
    let across = [left.x + RADIUS, right.x - RADIUS];
    ((rig.row as f32 + 0.5) * TILE, across)
}

/// Entre les roues, la corde est posee dessus.
fn across(rig: &Rig) -> impl Iterator<Item = Transform> + use<> {
    let (height, wheels) = wheels(rig);
    let count = ((wheels[1] - wheels[0]) / PART).ceil() as usize;
    (0..count).map(move |part| {
        let x = wheels[0] + part as f32 * PART;
        Transform::from_xyz(x, height + RADIUS, 0.35)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
    })
}

/// Toute la poulie au repos, comme si elle etait deja posee la.
pub fn preview(art: &Art, level: &Level, rig: &Rig) -> Vec<(Sprite, Transform)> {
    let first = image::first(level.theme);
    let rope = rigging::first(level.theme) + rigging::ROPE;
    let (height, wheels) = wheels(rig);
    let at = |x: f32, y: f32, z: f32| Transform::from_xyz(x, y, z);
    let mut pieces: Vec<_> = frame(art, level, rig)
        .into_iter()
        .map(|(sprite, place)| (sprite, Transform::from_translation(place)))
        .collect();
    pieces.extend(across(rig).map(|place| (art.ropes.sprite(rope), place)));
    for (cells, wheel) in rig.ends.into_iter().zip(wheels) {
        let top = home(cells);
        let parts = ((height - top.y) / PART).ceil() as usize;
        pieces.extend((0..parts).map(|part| {
            let y = (top.y + (part as f32 + 0.5) * PART).min(height);
            (art.ropes.sprite(rope), at(top.x, y, 0.35))
        }));
        let image = |image: usize| art.pulleys.sprite(first + image);
        pieces.push((image(image::WHEEL), at(wheel, height, 0.42)));
        pieces.push((image(image::RING), at(top.x, top.y + TILE / 2.0, 0.45)));
        let count = (cells.1.x - cells.0.x + 1) as usize;
        pieces.extend((0..count).map(|i| {
            let x = (cells.0.x as f32 + i as f32 + 0.5) * TILE;
            let part = crate::hazard::platform_part(i, count);
            (image(part), at(x, top.y - TILE / 2.0, 0.5))
        }));
    }
    pieces
}

fn spawn_pulley(commands: &mut Commands, art: &Art, level: &Level, pulley: &Pulley) {
    let rig = &pulley.rig;
    let rope = rigging::first(level.theme) + rigging::ROPE;
    let (height, wheels) = wheels(rig);
    for (index, cells, x) in [
        (pulley.left, rig.ends[0], wheels[0]),
        (pulley.right, rig.ends[1], wheels[1]),
    ] {
        commands.spawn((
            LevelEntity,
            Wheel(index),
            art.pulleys.sprite(image::first(level.theme) + image::WHEEL),
            Transform::from_xyz(x, height, 0.42),
        ));
        // Assez longue pour la plateforme tout en bas.
        let longest = height - home(cells).y + REACH;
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
    for place in across(rig) {
        let (index, Vec2 { x, y }) = (pulley.left, place.translation.truncate());
        commands.spawn((
            LevelEntity,
            Across { index, x, y },
            art.ropes.sprite(rope),
            place,
        ));
    }
    for (sprite, place) in frame(art, level, rig) {
        commands.spawn((LevelEntity, sprite, Transform::from_translation(place)));
    }
}

/// La poutre, et le mat qui la porte s'il n'y a pas de plafond.
fn frame(art: &Art, level: &Level, rig: &Rig) -> Vec<(Sprite, Vec3)> {
    let row = rig.row;
    let [from, to] = rig.ends.map(|cells| (home(cells).x / TILE).floor() as i32);
    let hung = (from..=to).any(|x| level.is_solid(IVec2::new(x, row + 1)));
    let mast = stand(level, rig).filter(|_| !hung);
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
fn stand(level: &Level, rig: &Rig) -> Option<IVec2> {
    let (left, right) = (rig.ends[0].0.x, rig.ends[1].1.x);
    let sides = (1..=MAST).flat_map(|far| [left - far, right + far]);
    sides
        .filter(|&x| (0..level.width).contains(&x))
        .find_map(|x| {
            let solid = |&y: &i32| level.is_solid(IVec2::new(x, y));
            let floor = (-DEPTH..=rig.row + 1).rev().find(solid)?;
            // Pas dans un mur, ni au fond d'un trou.
            (floor < rig.row - 1 && floor >= 0).then_some(IVec2::new(x, floor + 1))
        })
}

/// Dans le jeu, et dans l'editeur ou rien ne bouge.
#[allow(clippy::type_complexity)]
pub fn pulley_movement(
    level: Res<Level>,
    mut boards: Query<(&Board, &mut Transform, &mut Sprite)>,
    mut strands: Query<(&Strand, &mut Transform, &mut Sprite), Without<Board>>,
    mut across: Query<(&Across, &mut Transform, &mut Sprite), (Without<Board>, Without<Strand>)>,
    mut wheels: Query<(&Wheel, &mut Transform), (Without<Board>, Without<Strand>, Without<Across>)>,
) {
    // Une plateforme a poulie ne depend pas du temps.
    let look = |index: usize| {
        let pulley = level.pulley(index);
        pulley.map_or((Vec2::ZERO, 1.0), |pulley| pulley.look(&level.touched))
    };
    let top = |index: usize| {
        let broken = level
            .pulley(index)
            .and_then(|one| one.broken(&level.touched));
        if broken.is_some_and(|since| since > GONE - GHOST) {
            return level.platforms[index].home;
        }
        level.platform_top(&level.touched, index, 0.0)
    };
    let lift = |index: usize| top(index).y - level.platforms[index].home.y;
    for (board, mut place, mut sprite) in &mut boards {
        let (shift, alpha) = look(board.index);
        let wanted = top(board.index) + board.shift + shift;
        sprite.fade(alpha);
        let wanted = place.with_translation(wanted.extend(place.translation.z));
        place.set_if_neq(wanted);
    }
    for (strand, mut place, mut sprite) in &mut strands {
        let (shift, alpha) = look(strand.index);
        sprite.fade(alpha);
        let mut wanted = top(strand.index) + Vec2::Y * strand.along;
        // Ce qui depasse attend derriere la roue.
        wanted.y = wanted.y.min(strand.end);
        wanted += shift;
        let wanted = place.with_translation(wanted.extend(place.translation.z));
        place.set_if_neq(wanted);
    }
    // Quand la gauche monte, la corde file vers la droite.
    for (piece, mut place, mut sprite) in &mut across {
        let (shift, alpha) = look(piece.index);
        sprite.fade(alpha);
        let x = piece.x + lift(piece.index).rem_euclid(PART);
        let wanted = Vec3::new(x, piece.y + shift.y, place.translation.z);
        let wanted = place.with_translation(wanted);
        place.set_if_neq(wanted);
    }
    for (wheel, mut place) in &mut wheels {
        let pulley = level.pulley(wheel.0);
        let turned = pulley.map_or(0.0, |pulley| lift(pulley.left)) / RADIUS;
        let wanted = place.with_rotation(Quat::from_rotation_z(-turned));
        place.set_if_neq(wanted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        level::HEIGHT,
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
                let (heights, player) = ride(&level, on, 2.7, rate);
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
                level.pulleys[0].ride(&mut touched, riding, 1.0 / 60.0);
            }
            touched[0]
        };
        assert!(run(Some(0), 0.1) > -8.0);
        assert!((run(Some(0), 2.7) + REACH).abs() < 0.5);
        let back = run(None, 0.5);
        assert!((-REACH + 5.0..-60.0).contains(&back), "{back}");
        assert_eq!(run(None, 6.0), 0.0);
        assert!((run(Some(1), 2.7) - REACH).abs() < 0.5);
    }

    /// Une attaque vers le bas la fait partir plus vite.
    #[test]
    fn a_hard_landing_gives_a_push() {
        let level = level(&[row(44, 6), row(51, 6)].concat());
        let after = |fall| {
            let mut touched = level.touched.clone();
            level.pulleys[0].land(&mut touched, 1, fall);
            for _ in 0..12 {
                level.pulleys[0].ride(&mut touched, Some(1), 1.0 / 60.0);
            }
            touched[0]
        };
        assert!(after(880.0) > after(300.0) && after(300.0) > after(0.0));
        assert!(after(5000.0) <= REACH);
    }

    /// S'il reste trop longtemps en bas, elles tombent toutes les deux, et lui
    /// avec ; puis elles reviennent. Pareil a toutes les vitesses d'ecran.
    #[test]
    fn the_rope_snaps_when_he_stays() {
        let level = level(&[row(44, 6), row(51, 6)].concat());
        for rate in [30.0, 60.0, 144.0] {
            let mut touched = level.touched.clone();
            let mut position = level.platforms[0].home + Vec2::Y * 30.0;
            let (mut player, mut velocity) = (Player::default(), Vec2::ZERO);
            let (mut creaked, mut snapped, mut back) = (0.0, 0.0, 0.0);
            for frame in 1..(9.0 * rate) as i32 {
                let time = frame as f32 / rate;
                let moved = advance(
                    &mut player,
                    &mut position,
                    &mut velocity,
                    Input::default(),
                    &level,
                    &mut touched,
                    time,
                    1.0 / rate,
                );
                // Il ne panique qu'entre les deux.
                let scared = creaked > 0.0 && snapped == 0.0 && moved.strained.is_none();
                assert!(!scared || level.creaks(&touched, 0));
                assert!(creaked > 0.0 || moved.strained.is_some() || !level.creaks(&touched, 0));
                let there = [0, 1].map(|index| level.platform_present(&touched, index, time));
                assert_eq!(there[0], there[1]);
                match moved.strained {
                    Some(Strain::Creaks) => creaked = time,
                    Some(Strain::Snaps) => snapped = time,
                    None => {}
                }
                if snapped > 0.0 && back == 0.0 {
                    assert!(player.riding.is_none());
                    if there[0] {
                        back = time;
                    }
                }
            }
            assert!((1.5..2.3).contains(&creaked), "{creaked}");
            assert!((snapped - creaked - HOLDS).abs() < 0.1, "{snapped}");
            assert!((back - snapped - GONE).abs() < 0.1, "{back}");
            assert!(position.y < 0.0, "il tombe avec");
            assert_eq!(
                level.platform_top(&touched, 0, 0.0),
                level.platforms[0].home
            );
        }
    }

    /// S'il s'en va a temps, la corde tient ; et elle se remet.
    #[test]
    fn leaving_in_time_saves_the_rope() {
        let level = level(&[row(44, 6), row(51, 6)].concat());
        let (pulley, mut touched) = (&level.pulleys[0], level.touched.clone());
        for _ in 0..3 {
            for (riding, seconds) in [(Some(0), 2.7), (None, 3.0)] {
                for _ in 0..(seconds * 60.0) as i32 {
                    let strain = pulley.ride(&mut touched, riding, 1.0 / 60.0);
                    assert!(!matches!(strain, Some(Strain::Snaps)));
                }
            }
        }
        assert_eq!(touched[pulley.wear], 0.0);
    }

    /// Tout pres du sol, il se retrouve dessus, debout.
    #[test]
    fn he_lands_when_the_ground_is_near() {
        let mut cells = [row(44, 6), row(51, 6)].concat();
        cells.extend((40..60).map(|x| (x, 3, '#')));
        let level = level(&cells);
        let mut touched = level.touched.clone();
        let mut position = level.platforms[0].home + Vec2::Y * 30.0;
        let (mut player, mut velocity) = (Player::default(), Vec2::ZERO);
        for frame in 1..240 {
            advance(
                &mut player,
                &mut position,
                &mut velocity,
                Input::default(),
                &level,
                &mut touched,
                frame as f32 / 60.0,
                1.0 / 60.0,
            );
        }
        assert!(!level.platform_present(&touched, 0, 4.0));
        let feet = position.y - PLAYER_SIZE.y / 2.0;
        assert!(player.grounded && (feet - 4.0 * TILE).abs() < 0.1, "{feet}");
    }

    /// Le sol sous l'une, ou un plafond sur l'autre, arretent les deux.
    #[test]
    fn they_stop_before_the_ground_and_the_ceiling() {
        let mut cells = [row(44, 6), row(51, 6)].concat();
        cells.push((45, 4, '#'));
        let floor = level(&cells);
        assert_eq!(
            (floor.pulleys[0].rig.low, floor.pulleys[0].rig.high),
            (-TILE, REACH)
        );
        cells.pop();
        cells.push((52, 9, '#'));
        let ceiling = level(&cells);
        assert_eq!(ceiling.pulleys[0].rig.low, -TILE);
        // La poutre est plus basse : celle de gauche monte moins aussi.
        assert_eq!(ceiling.pulleys[0].rig.high, TILE);
    }

    /// Meme tres haut, la poutre reste sous le bandeau de l'ecran.
    #[test]
    fn the_beam_stays_on_screen() {
        for (y, beam) in [(3, 9), (6, 11), (8, 11), (10, 13)] {
            let level = level(&[row(44, y), row(51, y)].concat());
            assert_eq!(level.pulleys[0].rig.row, beam);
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

    /// Ce que montre l'editeur est ce qu'on aura, et ca marche.
    #[test]
    fn what_the_editor_places_works() {
        let mut file = LevelFile::blank("Essai".into());
        for x in 38..70 {
            for y in 0..HEIGHT as i32 {
                file.paint(IVec2::new(x, y), '.').ok();
            }
        }
        let at = IVec2::new;
        let place = |file: &mut LevelFile, start, cell| {
            let ends = ahead(file, start, cell);
            check(file, &Level::new(file), ends)?;
            for (first, last) in ends {
                for x in first.x..=last.x {
                    file.paint(at(x, first.y), PULLEY).unwrap();
                }
            }
            Ok::<_, &str>(ends)
        };
        // D'un clic, puis en glissant plus loin et plus haut.
        let ends = place(&mut file, at(42, 5), at(42, 5)).unwrap();
        assert_eq!(ends, [(at(41, 5), at(43, 5)), (at(47, 5), at(49, 5))]);
        assert!(place(&mut file, at(48, 6), at(48, 6)).is_err(), "melangees");
        let ends = place(&mut file, at(66, 4), at(56, 7)).unwrap();
        assert_eq!(ends, [(at(55, 7), at(57, 7)), (at(65, 4), at(67, 4))]);
        let level = Level::new(&file);
        assert_eq!(level.pulleys.len(), 2);
        assert!(level.pulleys.iter().all(|pulley| pulley.rig.works()));
        assert_eq!(level.pulleys[1].rig.ends, ends);
        // Sur le sol, elle ne bougerait pas ; dedans, encore moins.
        assert!(place(&mut file, at(20, 2), at(20, 2)).is_err());
        assert!(place(&mut file, at(20, 1), at(20, 1)).is_err());
        // Une case suffit pour retrouver les deux.
        assert_eq!(whole(&file, at(66, 4)), ends);
        assert_eq!(whole(&file, at(60, 4)), []);
        // Au bord du niveau, l'autre passe a gauche, et rien ne depasse.
        let end = file.part(false).end;
        let [left, right] = ahead(&file, at(end - 1, 8), at(end - 1, 8));
        assert_eq!((left.1.x, right.1.x), (end - 7, end - 1));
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
