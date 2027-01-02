//! Les traces noires que laissent les explosions et le feu sur le sol : une
//! braise s'y eteint, puis la suie s'efface doucement. Elles ne changent rien au
//! jeu. Les images viennent de generate_scorches.py.

use bevy::prelude::*;

use crate::{
    hazard::Trap,
    level::{Level, LevelEntity},
    menu::AppState,
    physics::{TILE, step},
    player::Player,
    times::LevelTime,
};

/// Ce qui a brule le sol, dans l'ordre des lignes de scorches.png.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Burn {
    Flame,
    Bomb,
    Tnt,
    Boss,
}

/// Une image de scorches.png : toute la largeur ne sert qu'au dernier boss.
const SIZE: Vec2 = Vec2::new(64.0, 10.0);
/// Le nombre de dessins pour chaque taille.
const LOOKS: usize = 2;

/// Sur le dessus du sol (voir tops.rs), derriere les touffes et les traces.
const DEPTH: f32 = -0.25;
/// La braise s'eteint, la suie reste nette, puis palit.
const EMBER: f32 = 1.1;
/// Plus loin que ca du heros, une meteorite tombe sans temoin.
const SIGHT: f32 = 30.0 * TILE;

impl Burn {
    /// La largeur du dessin, en unites du jeu.
    fn width(self) -> f32 {
        match self {
            Self::Flame => 36.0,
            Self::Bomb => 72.0,
            Self::Tnt => 108.0,
            Self::Boss => 128.0,
        }
    }

    /// De si haut, il noircit encore le sol.
    fn reach(self) -> f32 {
        match self {
            Self::Flame => 0.5 * TILE,
            Self::Bomb => 1.5 * TILE,
            Self::Tnt | Self::Boss => 3.0 * TILE,
        }
    }

    /// Le temps ou la suie reste nette, puis celui ou elle s'efface.
    fn stays(self) -> (f32, f32) {
        match self {
            Self::Flame => (2.5, 3.5),
            Self::Bomb => (5.0, 5.0),
            Self::Tnt | Self::Boss => (8.0, 7.0),
        }
    }
}

/// Quelque chose a brule ici.
#[derive(Message, Clone, Copy)]
pub struct Scorched {
    place: Vec2,
    burn: Burn,
}

/// Noircit le sol sous cet endroit, s'il y en a.
pub fn scorch(commands: &mut Commands, place: Vec2, burn: Burn) {
    commands.write_message(Scorched { place, burn });
}

/// Un morceau de trace : elle en a un par case.
#[derive(Component)]
struct Mark {
    burn: Burn,
    /// Le milieu de toute la trace.
    middle: Vec2,
    age: f32,
    ember: bool,
}

impl Mark {
    /// Sa force, de 1 a 0. Rien : il a disparu.
    fn strength(&self) -> Option<f32> {
        let (fresh, fading) = if self.ember {
            (0.0, EMBER)
        } else {
            self.burn.stays()
        };
        let left = 1.0 - (self.age - fresh).max(0.0) / fading;
        (left > 0.0).then_some(left)
    }
}

/// Un bout de sol sous la trace : ses deux bords, a leur hauteur.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Patch {
    left: Vec2,
    right: Vec2,
}

/// Le dessus du sol dans cette colonne, en descendant depuis la.
fn surface(level: &Level, place: Vec2, reach: f32) -> Option<(IVec2, Patch)> {
    // Un feu qui s'ecrase est deja un peu dans le sol.
    let start = (place + Vec2::Y * 6.0) / TILE;
    let mut cell = start.floor().as_ivec2();
    let lowest = ((place.y - reach) / TILE).floor() as i32 - 1;
    while !level.is_solid(cell) && !level.has_slope(cell) {
        cell.y -= 1;
        if cell.y < lowest {
            return None;
        }
    }
    let patch = patch(level, cell)?;
    let along = place.x / TILE - cell.x as f32;
    let top = patch.left.y.lerp(patch.right.y, along);
    (place.y - top <= reach).then_some((cell, patch))
}

fn patch(level: &Level, cell: IVec2) -> Option<Patch> {
    // Une caisse posee dessus cache la trace, mais ne l'arrete pas.
    let block = || {
        let above = level.solid(cell + IVec2::Y);
        let under_block = level.solid(cell) == '#' && !matches!(above, '#' | '.');
        under_block.then_some((cell.y as f32 + 1.0) * TILE)
    };
    let (left, right) = level
        .bare_top(cell)
        .or_else(|| block().map(|top| (top, top)))?;
    let x = cell.x as f32 * TILE;
    Some(Patch {
        left: Vec2::new(x, left),
        right: Vec2::new(x + TILE, right),
    })
}

/// Le sol que couvre une trace de cette largeur : il suit les pentes, et s'arrete
/// a une marche ou a un trou.
fn patches(level: &Level, place: Vec2, burn: Burn) -> Vec<Patch> {
    let Some((cell, middle)) = surface(level, place, burn.reach()) else {
        return Vec::new();
    };
    let (from, to) = (place.x - burn.width() / 2.0, place.x + burn.width() / 2.0);
    let mut found = vec![middle];
    for side in [-1, 1] {
        let (mut cell, mut last) = (cell, middle);
        loop {
            let edge = if side < 0 { last.left } else { last.right };
            if edge.x <= from || edge.x >= to {
                break;
            }
            let next = [1, 0, -1].into_iter().find_map(|up| {
                let near = cell + IVec2::new(side, up);
                let patch = patch(level, near)?;
                let joins = if side < 0 { patch.right } else { patch.left };
                (joins.y == edge.y).then_some((near, patch))
            });
            let Some(next) = next else { break };
            (cell, last) = next;
            found.push(last);
        }
    }
    // Les bouts depassent : on les coupe.
    for patch in &mut found {
        let whole = *patch;
        let at = |x: f32| whole.left.lerp(whole.right, (x - whole.left.x) / TILE);
        patch.left = at(whole.left.x.max(from));
        patch.right = at(whole.right.x.min(to));
    }
    found.retain(|patch| patch.right.x > patch.left.x);
    found
}

pub struct ScorchPlugin;

impl Plugin for ScorchPlugin {
    fn build(&self, app: &mut App) {
        let playing = in_state(AppState::Playing);
        app.add_message::<Scorched>()
            // Pas dans PostUpdate : Bevy y prepare les images qui ont change, et
            // plante si l'une d'elles disparait au meme moment.
            .add_systems(Update, fade_marks.run_if(playing.clone()))
            .add_systems(
                PostUpdate,
                (watch_meteors, leave_marks).chain().run_if(playing),
            );
    }
}

/// Une meteorite touche le sol.
fn watch_meteors(
    time: Res<LevelTime>,
    level: Res<Level>,
    hero: Single<&Transform, With<Player>>,
    mut last: Local<f32>,
    mut scorched: MessageWriter<Scorched>,
) {
    let now = time.seconds();
    let before = std::mem::replace(&mut *last, now);
    // En pause, ou dans un nouveau niveau.
    if now <= before {
        return;
    }
    let hero = hero.translation.x;
    for hazard in &level.hazards {
        if let Trap::Meteor { drop } = hazard.trap
            && (hazard.home.x - hero).abs() < SIGHT
            && hazard.pose(before).deadly
            && !hazard.pose(now).deadly
        {
            scorched.write(Scorched {
                place: hazard.home - Vec2::Y * drop,
                burn: Burn::Bomb,
            });
        }
    }
}

fn leave_marks(
    mut commands: Commands,
    assets: Res<AssetServer>,
    level: Res<Level>,
    mut scorched: MessageReader<Scorched>,
    mut marks: Query<&mut Mark>,
) {
    for &Scorched { mut place, burn } in scorched.read() {
        // Sous l'eau, rien ne brule.
        if level.swims(place) {
            continue;
        }
        // Sur la grille des pixels.
        place.x = (place.x / 2.0).round() * 2.0;
        // Au meme endroit, la trace est ravivee : elle ne devient pas un trou noir.
        let mut again = false;
        for mut mark in &mut marks {
            if mark.burn == burn && mark.middle.distance(place) < burn.width() / 4.0 {
                mark.age = 0.0;
                again |= !mark.ember;
            }
        }
        if again {
            continue;
        }
        let look = (place.x / TILE) as usize % LOOKS;
        for patch in patches(&level, place, burn) {
            let slope = patch.right - patch.left;
            // Ce morceau de l'image.
            let from = (patch.left.x - place.x) / 2.0 + SIZE.x / 2.0;
            for ember in [false, true] {
                let column = look + if ember { LOOKS } else { 0 };
                let corner = Vec2::new(column as f32, burn as usize as f32) * (SIZE + 2.0) + 1.0;
                let corner = corner + Vec2::X * from;
                let size = Vec2::new(slope.x / 2.0, SIZE.y);
                let center = (patch.left + patch.right) / 2.0 + Vec2::Y * SIZE.y;
                let depth = DEPTH + if ember { 0.01 } else { 0.0 };
                commands.spawn((
                    LevelEntity,
                    Mark {
                        burn,
                        middle: place,
                        age: 0.0,
                        ember,
                    },
                    Sprite {
                        image: assets.load("scorches.png"),
                        rect: Some(Rect::from_corners(corner, corner + size)),
                        custom_size: Some(Vec2::new(slope.length(), 2.0 * SIZE.y)),
                        ..default()
                    },
                    Transform::from_translation(center.extend(depth))
                        .with_rotation(Quat::from_rotation_z(slope.to_angle())),
                ));
            }
        }
    }
}

fn fade_marks(
    mut commands: Commands,
    time: Res<Time>,
    mut marks: Query<(Entity, &mut Mark, &mut Sprite)>,
) {
    for (entity, mut mark, mut sprite) in &mut marks {
        mark.age += step(&time);
        match mark.strength() {
            Some(strength) if strength != sprite.color.alpha() => {
                sprite.color.set_alpha(strength);
            }
            Some(_) => {}
            None => commands.entity(entity).despawn(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::LevelFile;

    /// Un petit monde : ces lignes, au-dessus d'un sol.
    fn level(rows: [&str; 3]) -> Level {
        let wide = rows[0].len();
        let mut tiles = vec![".".repeat(wide); 12];
        tiles.extend(rows.map(String::from));
        let json = serde_json::json!({ "name": "test", "tiles": tiles }).to_string();
        Level::new(&serde_json::from_str::<LevelFile>(&json).unwrap())
    }

    fn span(patches: &[Patch]) -> (f32, f32) {
        let left = patches.iter().map(|patch| patch.left.x);
        let right = patches.iter().map(|patch| patch.right.x);
        (left.fold(f32::MAX, f32::min), right.fold(0.0, f32::max))
    }

    #[test]
    fn the_sheet_matches() {
        let png = std::fs::read("assets/scorches.png").unwrap();
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        let rows = Burn::Boss as usize + 1;
        let wanted = (SIZE + 2.0) * Vec2::new(2.0 * LOOKS as f32, rows as f32);
        assert_eq!([side(16), side(20)], [wanted.x as u32, wanted.y as u32]);
        assert_eq!(Burn::Boss.width(), 2.0 * SIZE.x);
    }

    #[test]
    fn a_mark_covers_the_ground_and_stops_at_a_hole() {
        let flat = level([".P..........", "############", "############"]);
        let place = Vec2::new(6.0, 2.5) * TILE;
        let all = patches(&flat, place, Burn::Tnt);
        assert_eq!(span(&all), (place.x - 54.0, place.x + 54.0));
        assert!(all.iter().all(|patch| patch.left.y == 2.0 * TILE));
        // Elle passe derriere une caisse.
        let boxed = level([".P..._._....", "############", "############"]);
        assert_eq!(patches(&boxed, place + Vec2::X * 16.0, Burn::Tnt).len(), 5);
        // Un trou a gauche, une marche a droite.
        let edge = level([".P.....#....", "#####.######", "#####.######"]);
        let all = patches(&edge, Vec2::new(6.5, 2.5) * TILE, Burn::Tnt);
        assert_eq!(span(&all), (6.0 * TILE, 7.0 * TILE));
    }

    #[test]
    fn a_mark_follows_a_slope() {
        let hill = level([".P.../###...", "############", "############"]);
        let all = patches(&hill, Vec2::new(5.5, 2.5) * TILE, Burn::Tnt);
        assert_eq!(span(&all), (5.5 * TILE - 54.0, 5.5 * TILE + 54.0));
        let mut tops: Vec<_> = all
            .iter()
            .map(|patch| (patch.left.y, patch.right.y))
            .collect();
        tops.sort_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)));
        let (low, high) = (2.0 * TILE, 3.0 * TILE);
        let flat = |top: f32| (top, top);
        let wanted = [flat(low), flat(low), (low, high), flat(high), flat(high)];
        assert_eq!(tops, wanted);
    }

    #[test]
    fn nothing_burns_too_far_below() {
        let flat = level([".P..........", "############", "############"]);
        let at = |up: f32, burn| !patches(&flat, Vec2::new(6.0, 2.0 + up) * TILE, burn).is_empty();
        assert!(at(0.2, Burn::Flame) && !at(1.0, Burn::Flame));
        assert!(at(1.4, Burn::Bomb) && !at(2.0, Burn::Bomb));
        // Un feu qui s'ecrase un peu dans le sol.
        assert!(at(-0.15, Burn::Flame));
    }

    #[test]
    fn the_ember_dies_long_before_the_soot() {
        let mark = |age, ember| Mark {
            burn: Burn::Tnt,
            middle: Vec2::ZERO,
            age,
            ember,
        };
        assert_eq!(mark(EMBER, true).strength(), None);
        assert_eq!(mark(EMBER, false).strength(), Some(1.0));
        let (fresh, fading) = Burn::Tnt.stays();
        assert_eq!(mark(fresh + fading / 2.0, false).strength(), Some(0.5));
        assert_eq!(mark(fresh + fading, false).strength(), None);
    }
}
