//! La ou Kitsu meurt souvent, une petite fleur pousse. Elle grandit a chaque
//! echec de plus, jusqu'au bouquet, et reste la pour toujours (flowers.json).
//! Rien que du decor : le jeu n'en parle pas. Les images viennent de
//! generate_flowers.py.

use std::collections::BTreeMap;

use bevy::{prelude::*, sprite::Anchor};
use serde::{Deserialize, Serialize};

use crate::{
    achievements::Feat,
    disk,
    game::Game,
    grass::Supple,
    level::{Level, LevelEntity},
    menu::AppState,
    particles::leaves,
    physics::{TILE, step},
    player::{PLAYER_SIZE, Player},
    players::{self, path_of},
    save::write_json,
    times::LevelTime,
};

pub const FILE: &str = "flowers.json";

/// Les morts qu'il faut pour chaque ligne de flowers.png : une fleur, deux, trois,
/// puis le bouquet.
const STAGES: [u32; 4] = [3, 5, 7, 10];
/// Une image, en pixels, et son balancement. Les images ou elle est couchee
/// viennent apres (voir grass.rs).
const SIZE: Vec2 = Vec2::new(48.0, 24.0);
const FRAMES: usize = 6;
const FPS: f32 = 5.0;

/// Deux morts aussi proches sont au meme endroit.
const SAME: Vec2 = Vec2::new(2.5 * TILE, 2.5 * TILE);
/// Par niveau, les endroits dont on se souvient.
const MOST: usize = 80;
/// On cherche le sol jusque-la, sous lui.
const DEEP: i32 = 6;
/// Son pied ne depasse pas dans le vide.
const HALF: f32 = 10.0;

/// Derriere le heros et les pieges, devant l'herbe.
const DEPTH: f32 = -0.1;
/// Elle attend qu'il revienne aussi pres pour pousser sous ses yeux.
const SEEN: f32 = 6.0 * TILE;
/// Et que le niveau soit bien ouvert.
const OPENED: f32 = 1.2;
const GROWS: f32 = 0.9;

/// Un endroit ou il est mort.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
struct Spot {
    /// Le pied de la fleur.
    x: f32,
    y: f32,
    deaths: u32,
    /// Ce qu'il a deja vu pousser.
    #[serde(default)]
    grown: usize,
}

impl Spot {
    fn foot(&self) -> Vec2 {
        Vec2::new(self.x, self.y)
    }

    /// 0 : rien encore. Sinon, sa ligne dans flowers.png, plus un.
    fn stage(&self) -> usize {
        STAGES.iter().filter(|&&need| self.deaths >= need).count()
    }
}

/// Tous ces endroits, par niveau.
#[derive(Resource, Serialize, Deserialize, Default)]
#[serde(transparent)]
pub struct Flowers(BTreeMap<usize, Vec<Spot>>);

impl Flowers {
    pub fn load() -> Self {
        disk::read(&path_of(players::current(), FILE)).unwrap_or_default()
    }

    fn store(&self) {
        if let Err(error) = write_json(FILE, self) {
            warn!("Impossible d'enregistrer les fleurs : {error}");
        }
    }

    /// Il est mort la. Donne le pied de la fleur, si c'est la premiere.
    fn mourn(&mut self, level: usize, foot: Vec2) -> Option<Vec2> {
        let spots = self.0.entry(level).or_default();
        let near = spots
            .iter_mut()
            .filter(|spot| (spot.foot() - foot).abs().cmplt(SAME).all())
            .min_by(|a, b| {
                let far = |spot: &Spot| spot.foot().distance(foot);
                far(a).total_cmp(&far(b))
            });
        if let Some(spot) = near {
            let bare = spot.stage() == 0;
            spot.deaths += 1;
            return (bare && spot.stage() > 0).then_some(spot.foot());
        }
        // On oublie d'abord un endroit ou rien n'a pousse.
        if spots.len() >= MOST {
            let old = spots.iter().position(|spot| spot.stage() == 0);
            spots.remove(old.unwrap_or(0));
        }
        spots.push(Spot {
            x: foot.x,
            y: foot.y,
            deaths: 1,
            grown: 0,
        });
        None
    }

    fn spot(&mut self, level: usize, foot: Vec2) -> Option<&mut Spot> {
        let spots = self.0.get_mut(&level)?;
        spots.iter_mut().find(|spot| spot.foot() == foot)
    }
}

/// La hauteur du sol a decouvert dans cette colonne, en descendant depuis la.
fn ground(level: &Level, from: Vec2) -> Option<f32> {
    let start = (from / TILE).floor().as_ivec2();
    let cells = (0..DEEP).map(|down| start - IVec2::Y * down);
    let mut solid = cells.filter(|&cell| level.is_solid(cell) || level.has_slope(cell));
    let cell = solid.next()?;
    let (left, right) = level.bare_top(cell)?;
    Some(left.lerp(right, from.x / TILE - cell.x as f32))
}

/// Peut-elle pousser la ? Pas dans la mer, ni au milieu d'un piege.
fn bed(level: &Level, from: Vec2) -> Option<Vec2> {
    let foot = Vec2::new(from.x, ground(level, from)?);
    let flat = [-HALF, HALF].into_iter().all(|side| {
        let edge = ground(level, from + Vec2::X * side);
        edge.is_some_and(|top| (top - foot.y).abs() <= HALF)
    });
    let drowned = !level.water && level.swims(foot + Vec2::Y);
    let trapped = level.hazards.iter().any(|hazard| {
        let gap = hazard.home - foot;
        gap.x.abs() < 0.8 * TILE && (-TILE..1.5 * TILE).contains(&gap.y)
    });
    (flat && !drowned && !trapped).then_some(foot)
}

/// Le pied de la fleur pour une mort a cet endroit. Dans un trou ou un piege :
/// juste au bord, du cote ou il a marche pour la derniere fois.
fn resting_place(level: &Level, place: Vec2, stood: Vec2) -> Option<Vec2> {
    let back = stood.x - place.x;
    let steps = (back.abs() / (TILE / 4.0)).ceil() as usize;
    let along = (0..=steps).map(|i| {
        let x = place.x + back * i as f32 / steps.max(1) as f32;
        // Au fond d'un trou, on repart de la hauteur du bord.
        let y = if i == 0 {
            place.y
        } else {
            place.y.max(stood.y + TILE / 2.0)
        };
        Vec2::new(x, y)
    });
    let mut beds = along.filter_map(|from| bed(level, from));
    // Sur la grille des pixels.
    beds.next().map(|foot| (foot / 2.0).round() * 2.0)
}

/// Une fleur a l'ecran. Ce qu'elle est devenue est dans `Flowers`.
#[derive(Component)]
struct Flower {
    foot: Vec2,
    /// Depuis quand elle pousse.
    growing: f32,
}

/// Celles de ce niveau, a son debut.
pub fn spawn_flowers(
    commands: &mut Commands,
    assets: &AssetServer,
    flowers: &Flowers,
    level: &Level,
    number: usize,
) {
    for spot in flowers.0.get(&number).into_iter().flatten() {
        // Le niveau a pu changer depuis, avec une mise a jour.
        let stands = || ground(level, spot.foot() + Vec2::Y * 8.0);
        if spot.stage() > 0 && stands().is_some_and(|top| (top - spot.y).abs() < 4.0) {
            spawn(commands, assets, spot.foot());
        }
    }
}

fn spawn(commands: &mut Commands, assets: &AssetServer, foot: Vec2) {
    commands.spawn((
        LevelEntity,
        Flower { foot, growing: 0.0 },
        Supple::default(),
        Sprite {
            image: assets.load("flowers.png"),
            rect: Some(Rect::default()),
            custom_size: Some(Vec2::ZERO),
            ..default()
        },
        Anchor::BOTTOM_CENTER,
        // Un peu dans l'epaisseur du sol, comme l'herbe.
        Transform::from_translation((foot + Vec2::Y * 2.0).extend(DEPTH)),
    ));
}

pub struct FlowerPlugin;

impl Plugin for FlowerPlugin {
    fn build(&self, app: &mut App) {
        let playing = in_state(AppState::Playing);
        app.insert_resource(Flowers::load())
            .add_systems(PostUpdate, (mourn, grow).chain().run_if(playing));
    }
}

/// Ou il etait a l'image d'avant, et ou il a marche pour la derniere fois.
#[derive(Default)]
struct Steps {
    time: f32,
    place: Vec2,
    stood: Option<Vec2>,
}

#[allow(clippy::too_many_arguments)]
fn mourn(
    mut commands: Commands,
    assets: Res<AssetServer>,
    (game, now): (Res<Game>, Res<LevelTime>),
    level: Res<Level>,
    hero: Single<(&Transform, &Player)>,
    mut feats: MessageReader<Feat>,
    mut flowers: ResMut<Flowers>,
    mut steps: Local<Steps>,
) {
    let (transform, player) = *hero;
    let place = transform.translation.truncate();
    if now.seconds() < steps.time {
        *steps = Steps { place, ..default() };
    }
    steps.time = now.seconds();
    let died = feats
        .read()
        .filter(|feat| matches!(feat, Feat::Death { .. }));
    if died.count() > 0 && game.counts() {
        // Apres une chute, il a deja reapparu plus loin.
        let stood = steps.stood.unwrap_or(level.spawn);
        if let Some(foot) = resting_place(&level, steps.place, stood) {
            if let Some(foot) = flowers.mourn(game.level, foot) {
                spawn(&mut commands, &assets, foot);
            }
            flowers.store();
        }
    }
    steps.place = place;
    let feet = place - Vec2::Y * PLAYER_SIZE.y / 2.0;
    if player.grounded && player.death.is_none() && bed(&level, feet + Vec2::Y * 4.0).is_some() {
        steps.stood = Some(feet);
    }
}

/// Elles se balancent, et poussent quand il revient.
fn grow(
    mut commands: Commands,
    time: Res<Time>,
    (game, now): (Res<Game>, Res<LevelTime>),
    hero: Single<(&Transform, &Player)>,
    mut flowers: ResMut<Flowers>,
    mut shown: Query<(&mut Flower, &Supple, &mut Sprite)>,
) {
    let (transform, player) = *hero;
    let hero = transform.translation.truncate();
    for (mut flower, supple, mut sprite) in &mut shown {
        let Some(spot) = flowers
            .bypass_change_detection()
            .spot(game.level, flower.foot)
        else {
            continue;
        };
        let (stage, mut part) = (spot.stage(), 1.0);
        let mut row = spot.grown.min(stage);
        if spot.grown < stage {
            let near = (hero.x - flower.foot.x).abs() < SEEN
                && player.death.is_none()
                && now.seconds() > OPENED;
            if near || flower.growing > 0.0 {
                flower.growing += step(&time);
                part = (flower.growing / GROWS).min(1.0);
                // La nouvelle sort de terre, ou prend la place de l'ancienne.
                let from = if spot.grown == 0 { 0.0 } else { 0.5 };
                part = from + (1.0 - from) * (1.0 - (1.0 - part).powi(3));
                row = stage;
            }
            if flower.growing >= GROWS {
                spot.grown = stage;
                flower.growing = 0.0;
                let colors = [0xf47c24, 0xfffaec, 0x68b854].map(|hex: u32| {
                    let [_, r, g, b] = hex.to_be_bytes();
                    Color::srgb_u8(r, g, b)
                });
                leaves(&mut commands, flower.foot + Vec2::Y * 24.0, colors);
                flowers.store();
            }
        }
        // Le haut de l'image sort du sol.
        let tall = if row == 0 {
            0.0
        } else {
            (SIZE.y * part).round()
        };
        let sway = time.elapsed_secs() * FPS + flower.foot.x / TILE;
        let wind = sway as usize % FRAMES;
        let column = supple.image().map_or(wind, |bent| FRAMES + bent);
        let corner = Vec2::new(column as f32, row.max(1) as f32 - 1.0) * (SIZE + 2.0) + 1.0;
        let size = Vec2::new(SIZE.x, tall);
        let rect = Some(Rect::from_corners(corner, corner + size));
        if sprite.rect != rect {
            sprite.rect = rect;
            sprite.custom_size = Some(2.0 * size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{art::tuft, level::Levels};

    fn level(rows: [&str; 3]) -> Level {
        let wide = rows[0].len();
        let mut tiles = vec![".".repeat(wide); 12];
        tiles.extend(rows.map(String::from));
        let json = serde_json::json!({ "name": "test", "tiles": tiles }).to_string();
        Level::new(&serde_json::from_str(&json).unwrap())
    }

    #[test]
    fn the_sheet_matches() {
        let png = std::fs::read("assets/flowers.png").unwrap();
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        let wanted =
            (SIZE + 2.0) * Vec2::new((FRAMES + 2 * tuft::BENDS) as f32, STAGES.len() as f32);
        assert_eq!([side(16), side(20)], [wanted.x as u32, wanted.y as u32]);
    }

    /// Une fleur au 3e echec, un bouquet au 10e.
    #[test]
    fn it_grows_with_every_failure() {
        let mut flowers = Flowers::default();
        let stages: Vec<_> = (0..12)
            .map(|i| {
                // Jamais tout a fait au meme endroit.
                let foot = Vec2::new(400.0 + 9.0 * (i % 3) as f32, 64.0);
                let first = flowers.mourn(2, foot);
                assert_eq!(first.is_some(), i == 2);
                flowers.0[&2][0].stage()
            })
            .collect();
        assert_eq!(stages, [0, 0, 1, 1, 2, 2, 3, 3, 3, 4, 4, 4]);
        // Ni plus loin, ni dans un autre niveau.
        assert_eq!(flowers.mourn(2, Vec2::new(600.0, 64.0)), None);
        assert_eq!(flowers.mourn(3, Vec2::new(400.0, 64.0)), None);
        assert_eq!((flowers.0[&2].len(), flowers.0[&3].len()), (2, 1));
    }

    #[test]
    fn old_places_without_a_flower_are_forgotten_first() {
        let mut flowers = Flowers::default();
        let at = |i: usize| Vec2::new(200.0 * i as f32, 64.0);
        (0..3).for_each(|_| _ = flowers.mourn(1, at(0)));
        (1..MOST + 20).for_each(|i| _ = flowers.mourn(1, at(i)));
        let spots = &flowers.0[&1];
        assert!(spots.len() == MOST && spots[0].stage() == 1);
    }

    #[test]
    fn it_grows_under_him_or_at_the_edge_of_the_hole() {
        let hole = level([".P..........", "#####..#####", "#####..#####"]);
        let stood = Vec2::new(4.0, 2.0) * TILE;
        // Touche en l'air, au-dessus du sol.
        let place = Vec2::new(3.0, 4.0) * TILE;
        let foot = resting_place(&hole, place, stood).unwrap();
        assert_eq!(foot, Vec2::new(3.0, 2.0) * TILE);
        // Tombe : du cote d'ou il venait, le pied bien sur le sol.
        for (stood, side) in [(4.0, 4.0..5.0), (8.0, 7.0..8.0)] {
            let bottom = Vec2::new(6.0 * TILE, -90.0);
            let stood = Vec2::new(stood, 2.0) * TILE;
            let foot = resting_place(&hole, bottom, stood).unwrap();
            assert!(side.contains(&(foot.x / TILE)) && foot.y == 2.0 * TILE);
        }
    }

    #[test]
    fn it_never_grows_in_lava_or_spikes() {
        for trap in ['L', '^'] {
            let rows = [
                ".P..........".into(),
                format!("#####{trap}{trap}#####"),
                "#".repeat(12),
            ];
            let pit = level([&rows[0], &rows[1], &rows[2]]);
            let stood = Vec2::new(3.0, 2.0) * TILE;
            let foot = resting_place(&pit, Vec2::new(6.0, 1.6) * TILE, stood).unwrap();
            assert!(
                foot.x < 5.0 * TILE && foot.y == 2.0 * TILE,
                "{trap} : {foot}"
            );
        }
    }

    /// Dans tous les vrais niveaux, ou qu'il meure pres de son chemin.
    #[test]
    fn there_is_room_in_every_level() {
        let levels = Levels::load();
        for number in 1..=15 {
            let level = Level::new(levels.get(number).unwrap());
            let start = level.spawn - Vec2::Y * PLAYER_SIZE.y / 2.0;
            let (mut stood, mut found, mut all) = (start, 0, 0);
            for x in (start.x as i32..level.flag.x as i32).step_by(40) {
                let place = Vec2::new(x as f32, start.y + 20.0);
                all += 1;
                if let Some(foot) = resting_place(&level, place, stood) {
                    found += 1;
                    stood = foot;
                }
            }
            assert!(found * 10 > all * 9, "niveau {number} : {found} sur {all}");
        }
    }
}
