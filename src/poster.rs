//! Les avis de recherche que Kuro a colles un peu partout : Kitsu y porte sa
//! tenue du moment, et sa prime monte d'un monde a l'autre. Une fois Kuro battu,
//! ils sont dechires. Rien que du decor. Les images viennent de
//! generate_posters.py ; ce que Kitsu en dit est dans chatter/lines.rs.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    lang::tr,
    level::{Level, LevelEntity},
    physics::TILE,
    shop::{OutfitArt, Wardrobe},
    times::BestTimes,
};

/// Le niveau, et la colonne ou l'affiche est plantee. Dans l'ordre des lignes de
/// posters.png : la prime ne fait que monter.
const POSTERS: [(usize, i32); 8] = [
    (2, 272),
    (3, 358),
    (4, 272),
    (6, 318),
    (8, 292),
    (10, 219),
    (12, 349),
    (CASTLE, 380),
];
/// Apres ce niveau, Kuro ne cherche plus personne.
const CASTLE: usize = 13;

/// Une image de posters.png, affichee deux fois plus grande comme tout le jeu.
const SIZE: Vec2 = Vec2::new(48.0, 64.0);
const GAP: f32 = 2.0;
const ZOOM: f32 = 2.0;
/// Le portrait : son coin dans l'image, et ce qu'on y voit de Kitsu, dans la
/// case d'un vetement (voir shop/clothes.rs). De son chapeau a son echarpe.
const CORNER: Vec2 = Vec2::new(11.0, 15.0);
const WINDOW: Rect = Rect {
    min: Vec2::new(14.0, 4.0),
    max: Vec2::new(40.0, 32.0),
};
/// Ce qu'il en reste sur une affiche dechiree.
const SCRAP: f32 = 13.0;
/// Les couleurs d'un vieux papier.
const SEPIA: Color = Color::srgb(1.0, 0.9, 0.74);

/// Derriere tout ce qui bouge, devant le decor.
const DEPTH: f32 = -0.5;
/// Kitsu en parle une fois passe devant, entre ces deux distances : plus tot, sa
/// bulle la cacherait.
const PAST: std::ops::Range<f32> = 4.0 * TILE..7.0 * TILE;
const HIGH: f32 = 4.0 * TILE;

#[derive(Component)]
pub struct Poster {
    row: usize,
    /// Son pied, sur le sol.
    foot: Vec2,
    pub torn: bool,
}

impl Poster {
    /// Vient-il de passer devant ?
    pub fn is_behind(&self, hero: Vec2) -> bool {
        let gap = hero - self.foot;
        PAST.contains(&gap.x) && gap.y.abs() < HIGH
    }
}

/// Ou elle est plantee dans ce niveau, et sa ligne.
fn find(level: &Level, number: usize) -> Option<(usize, Vec2)> {
    let row = POSTERS.iter().position(|(home, _)| *home == number)?;
    let x = POSTERS[row].1;
    // Le sol, en descendant depuis le milieu de l'ecran.
    let ground = (0..8).rev().find(|&y| level.is_solid(IVec2::new(x, y)))?;
    Some((row, Vec2::new(x as f32 + 0.5, (ground + 1) as f32) * TILE))
}

pub fn spawn_poster(commands: &mut Commands, level: &Level, number: usize) {
    if let Some((row, foot)) = find(level, number) {
        commands.spawn((
            LevelEntity,
            Poster {
                row,
                foot,
                torn: false,
            },
            Transform::from_translation(foot.extend(DEPTH)),
            Visibility::default(),
        ));
    }
}

pub struct PosterPlugin;

impl Plugin for PosterPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(hang);
    }
}

/// Colle le papier, puis le portrait : il garde la tenue qu'avait Kitsu en
/// arrivant.
fn hang(
    added: On<Add<Poster>>,
    mut commands: Commands,
    mut posters: Query<&mut Poster>,
    assets: Res<AssetServer>,
    outfits: Res<OutfitArt>,
    wardrobe: Res<Wardrobe>,
    best: Res<BestTimes>,
) {
    let Ok(mut poster) = posters.get_mut(added.entity) else {
        return;
    };
    poster.torn = best.is_finished(CASTLE);
    let column = tr(0, 1) + if poster.torn { 2 } else { 0 };
    let corner = Vec2::new(column as f32, poster.row as f32) * (SIZE + GAP);
    let mut window = WINDOW;
    if poster.torn {
        window.max.y = window.min.y + SCRAP;
    }
    let portrait = outfits.portrait(&wardrobe, window);
    commands
        .entity(added.entity)
        .insert((
            Sprite {
                image: assets.load("posters.png"),
                rect: Some(Rect::from_corners(corner, corner + SIZE)),
                custom_size: Some(SIZE * ZOOM),
                ..default()
            },
            Anchor::BOTTOM_CENTER,
        ))
        .with_children(|paper| {
            for (index, (image, source, place)) in portrait.into_iter().enumerate() {
                let middle = CORNER + place.center();
                let middle = Vec2::new(middle.x - SIZE.x / 2.0, SIZE.y - middle.y) * ZOOM;
                paper.spawn((
                    Sprite {
                        image,
                        rect: Some(source),
                        custom_size: Some(source.size() * ZOOM),
                        color: SEPIA,
                        ..default()
                    },
                    Transform::from_translation(middle.extend(0.01 * (index + 1) as f32)),
                ));
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{item::Item, level::Levels};

    /// Sur un sol plat, avec toute sa place, et rien devant.
    #[test]
    fn every_poster_has_room() {
        let levels = Levels::load();
        for (number, _) in POSTERS {
            let level = Level::new(levels.get(number).unwrap());
            let (_, foot) = find(&level, number).unwrap();
            assert!(!level.is_apart(foot.x) && foot.x < level.flag.x);
            for side in [-1.5, -0.5, 0.5, 1.5] {
                let at = |up: f32| foot + Vec2::new(side, up) * TILE;
                assert!(level.is_ground(at(-0.5)), "niveau {number}");
                for up in [0.5, 1.5, 2.5, 3.5] {
                    assert!(!level.is_ground(at(up)), "niveau {number}");
                }
            }
            let covers = |place: Vec2| {
                let gap = place - foot;
                gap.x.abs() < 2.5 * TILE && (0.0..4.5 * TILE).contains(&gap.y)
            };
            // Une piece peut passer devant, pas un drapeau ni un piege.
            let flags = level.items.iter();
            let mut flags = flags.filter(|(item, _)| *item == Item::Checkpoint);
            assert!(!flags.any(|(_, at)| covers(*at)), "niveau {number}");
            assert!(!level.hazards.iter().any(|hazard| covers(hazard.home)));
            assert!(level.door_at(foot + Vec2::Y * 16.0).is_none());
        }
    }

    /// Une ligne par affiche, quatre images chacune.
    #[test]
    fn the_sheet_matches() {
        let png = std::fs::read("assets/posters.png").unwrap();
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        let wanted = (SIZE + GAP) * Vec2::new(4.0, POSTERS.len() as f32);
        assert_eq!([side(16), side(20)], [wanted.x as u32, wanted.y as u32]);
        assert!(POSTERS.is_sorted_by_key(|(level, _)| *level));
    }
}
