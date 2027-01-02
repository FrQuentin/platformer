//! Le regard de Kitsu : il suit des yeux ce qui compte pres de lui. Un ennemi,
//! une grosse piece, un faux mur : un indice, sans un mot. Si c'est derriere lui
//! et qu'il ne fait rien, il tourne la tete (voir hero.rs).
//! Il ne regarde pas les fantomes : eux savent quand il leur tourne le dos.

use std::fs;

use bevy::{
    asset::io::file::FileAssetReader, platform::collections::HashSet, prelude::*, sprite::Anchor,
};
use serde::Deserialize;

use crate::{
    art::Retouch,
    enemy::Enemy,
    hero,
    item::Item,
    level::{Level, center},
    menu::AppState,
    physics::{TILE, step},
    player::Player,
    wolf,
};

/// Une case de gaze.png : une colonne par direction, de haut en bas puis de
/// gauche a droite ; une ligne par tete (voir generate_gaze.py).
const EYE: UVec2 = UVec2::new(4, 5);
const WAYS: u32 = 9;
const HEADS: u32 = 4;
/// Par-dessus son pelage et ses vetements, sous son chapeau.
const DEPTH: f32 = 0.35;

/// Il les remarque a cette distance.
const FOE: f32 = 6.5 * TILE;
const MEDAL: f32 = 7.0 * TILE;
const WALL: f32 = 4.5 * TILE;
/// Un ennemi aussi pres passe avant tout le reste.
const DANGER: f32 = 3.0 * TILE;
/// Il ne change pas d'avis avant ce temps, ni pour si peu.
const HOLD: f32 = 0.5;
const LOYAL: f32 = 0.75;
/// Du milieu de son corps a ses yeux : le renard, puis le loup.
const EYES: f32 = 14.0;
const WOLF_EYES: f32 = 34.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum What {
    Foe(Entity),
    /// Une des trois grosses pieces.
    Medal(Entity),
    /// Un faux mur, par son numero.
    Wall(usize),
    Boss,
}

/// Quelque chose a regarder, et son importance : la plus petite gagne.
#[derive(Clone, Copy, Debug)]
struct Sight {
    what: What,
    at: Vec2,
    score: f32,
}

/// Ce qu'il regarde.
#[derive(Component, Default)]
pub struct Watch {
    target: Option<Sight>,
    /// Depuis combien de temps.
    held: f32,
    /// D'ici a la, depuis ses yeux.
    gap: Vec2,
    /// Les faux murs ou il est deja entre : il les connait.
    known: HashSet<usize>,
}

impl Watch {
    /// Regarde-t-il quelque chose ?
    pub fn is_busy(&self) -> bool {
        self.target.is_some()
    }

    /// Un ennemi tout pres, ou un boss.
    pub fn fears(&self) -> bool {
        match self.target.map(|target| target.what) {
            Some(What::Foe(_)) => self.gap.length() < DANGER,
            what => what == Some(What::Boss),
        }
    }

    /// C'est derriere lui, s'il est tourne de ce cote. Rien s'il ne regarde rien.
    pub fn behind(&self, left: bool) -> Option<bool> {
        self.target?;
        let back = if left { self.gap.x } else { -self.gap.x };
        Some(back > TILE / 2.0)
    }

    fn choose(&mut self, sights: impl Iterator<Item = Sight>, dt: f32) {
        self.held += dt;
        let now = self.target.map(|target| target.what);
        let (mut same, mut best) = (None, None::<Sight>);
        for mut sight in sights {
            if Some(sight.what) == now {
                same = Some(sight);
                sight.score *= LOYAL;
            }
            if best.is_none_or(|best| sight.score < best.score) {
                best = Some(sight);
            }
        }
        self.target = if self.held < HOLD {
            same.or(best)
        } else {
            best
        };
        if self.target.map(|target| target.what) != now {
            self.held = 0.0;
        }
    }

    /// La colonne de gaze.png. `left` : son image est retournee.
    fn way(&self, left: bool) -> Option<usize> {
        self.target?;
        let gap = if left {
            self.gap * Vec2::new(-1.0, 1.0)
        } else {
            self.gap
        };
        // Juste sur lui : droit devant.
        let look = gap.try_normalize().unwrap_or(Vec2::X);
        // Un peu plus d'un quart de tour pour chaque cote.
        let part = |along: f32| match along {
            ..-0.4 => 0,
            0.4.. => 2,
            _ => 1,
        };
        Some(part(-look.y) * 3 + part(look.x))
    }
}

/// Est-ce assez pres, et le voit-il ? Son importance va avec la distance.
fn notice(what: What, at: Vec2, eyes: Vec2, reach: f32, level: &Level) -> Option<Sight> {
    let far = eyes.distance(at);
    let danger = matches!(what, What::Foe(_)) && far < DANGER;
    let score = far / reach * if danger { 0.3 } else { 1.0 };
    (far < reach && level.is_clear(eyes, at)).then_some(Sight { what, at, score })
}

/// La case la plus proche de ce faux mur.
fn nearest(veil: &HashSet<IVec2>, eyes: Vec2) -> Option<Vec2> {
    let cells = veil.iter().map(|&cell| center(cell));
    cells.min_by(|a, b| {
        eyes.distance_squared(*a)
            .total_cmp(&eyes.distance_squared(*b))
    })
}

fn watch(
    time: Res<Time>,
    level: Res<Level>,
    hero: Option<Single<(&Transform, &Player, &mut Watch)>>,
    enemies: Query<(Entity, &Enemy)>,
    items: Query<(Entity, &Transform, &Item)>,
) {
    let Some(hero) = hero else {
        return;
    };
    let (transform, player, mut watch) = hero.into_inner();
    let position = transform.translation.truncate();
    let busy = player.death.is_some()
        || player.finale.is_some()
        || player.trip.is_some()
        || player.morph.is_some()
        || player.boost.is_some();
    if busy {
        watch.target = None;
        return;
    }
    let up = if player.looks_wolf() { WOLF_EYES } else { EYES };
    let eyes = position + Vec2::Y * up;
    let cell = (position / TILE).floor().as_ivec2();
    if let Some(inside) = level.veils.iter().position(|veil| veil.contains(&cell)) {
        watch.known.insert(inside);
    }
    let foes = enemies
        .iter()
        .filter(|(_, enemy)| !enemy.is_held() && !enemy.is_buried() && !enemy.is_camouflaged())
        .filter_map(|(entity, enemy)| notice(What::Foe(entity), enemy.position, eyes, FOE, &level));
    let medals = items
        .iter()
        .filter(|(.., item)| matches!(item, Item::Medal(_)))
        .filter_map(|(entity, place, _)| {
            let at = place.translation.truncate();
            notice(What::Medal(entity), at, eyes, MEDAL, &level)
        });
    let known = watch.known.clone();
    let walls = level.veils.iter().enumerate().filter_map(|(index, veil)| {
        let at = nearest(veil, eyes).filter(|_| !known.contains(&index))?;
        notice(What::Wall(index), at, eyes, WALL, &level)
    });
    // Un boss qui se bat : on ne le quitte pas des yeux.
    let boss = level.boss.as_ref().filter(|boss| boss.is_fighting());
    let boss = boss.map(|boss| Sight {
        what: What::Boss,
        at: boss.position,
        score: 0.1,
    });
    watch.choose(foes.chain(medals).chain(walls).chain(boss), step(&time));
    watch.gap = watch.target.map_or(Vec2::ZERO, |target| target.at - eyes);
}

/// gaze.json : le coin de son oeil dans chaque image, et s'il a la tete tournee.
/// Rien quand il ferme les yeux, ou qu'il grimace.
#[derive(Deserialize)]
struct Places {
    fox: Vec<Option<(f32, f32, bool)>>,
    wolf: Vec<Option<(f32, f32, bool)>>,
}

#[derive(Resource)]
struct GazeArt {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
    places: Places,
}

impl FromWorld for GazeArt {
    fn from_world(world: &mut World) -> Self {
        let mut layouts = world.resource_mut::<Assets<TextureAtlasLayout>>();
        let layout = layouts.add(TextureAtlasLayout::from_grid(
            EYE,
            WAYS,
            HEADS,
            Some(UVec2::splat(2)),
            Some(UVec2::ONE),
        ));
        let path = FileAssetReader::get_base_path().join("assets/gaze.json");
        let places = fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
            .unwrap_or_else(|error| panic!("Regard invalide {} : {error}", path.display()));
        Self {
            image: world.resource::<AssetServer>().load("gaze.png"),
            layout,
            places,
        }
    }
}

/// L'oeil dessine par-dessus le sien, enfant du heros.
#[derive(Component)]
struct Eye;

fn add_eye(hero: On<Add<Watch>>, mut commands: Commands, art: Res<GazeArt>) {
    let atlas = TextureAtlas::from(art.layout.clone());
    commands.entity(hero.entity).with_child((
        Eye,
        Sprite::from_atlas_image(art.image.clone(), atlas),
        Transform::from_xyz(0.0, 0.0, DEPTH),
        Visibility::Hidden,
    ));
}

/// Son oeil suit l'image, le sens et la couleur du heros, comme ses vetements.
#[allow(clippy::type_complexity)]
fn move_eye(
    art: Res<GazeArt>,
    heroes: Query<(&Sprite, &Anchor, &Player, &Watch), Without<Eye>>,
    mut eyes: Query<(&ChildOf, &mut Sprite, &mut Transform, &mut Visibility), With<Eye>>,
) {
    for (parent, mut sprite, mut transform, mut visibility) in &mut eyes {
        let shown = heroes.get(parent.parent()).ok().and_then(|hero| {
            let (body, _, player, watch) = hero;
            let way = watch.way(body.flip_x)?;
            let pose = body.texture_atlas.as_ref()?.index;
            let (places, cell, row) = if player.looks_wolf() {
                (&art.places.wolf, wolf::SIZE, 2)
            } else {
                (&art.places.fox, hero::SIZE, 0)
            };
            let (x, y, turned) = (*places.get(pose)?)?;
            let row = row + usize::from(turned);
            Some((
                hero,
                Vec2::new(x, y),
                cell.as_vec2(),
                row * WAYS as usize + way,
            ))
        });
        let Some(((body, anchor, ..), corner, cell, image)) = shown else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let size = body.custom_size.unwrap_or(cell * 2.0);
        let zoom = size / cell;
        let mut aside = corner + EYE.as_vec2() / 2.0 - cell / 2.0;
        if body.flip_x {
            aside.x = -aside.x;
        }
        let place = -anchor.0 * size + aside * zoom * Vec2::new(1.0, -1.0);
        transform.translation = place.extend(DEPTH);
        sprite.custom_size = Some(EYE.as_vec2() * zoom);
        sprite.flip(body.flip_x);
        sprite.paint(body.color);
        sprite.show(image);
    }
}

pub struct GazePlugin;

impl Plugin for GazePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GazeArt>()
            .add_observer(add_eye)
            .add_systems(Update, watch.run_if(in_state(AppState::Playing)))
            .add_systems(PostUpdate, move_eye.before(TransformSystems::Propagate));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{hero::pose, level::Levels};

    fn sight(what: What, score: f32) -> Sight {
        Sight {
            what,
            at: Vec2::ZERO,
            score,
        }
    }

    #[test]
    fn every_pose_has_a_place_for_the_eye() {
        let text = fs::read_to_string("assets/gaze.json").unwrap();
        let places: Places = serde_json::from_str(&text).unwrap();
        assert_eq!(places.fox.len(), pose::COUNT);
        assert_eq!(places.wolf.len(), wolf::POSES);
        for places in [&places.fox, &places.wolf] {
            assert!(places[pose::BLINK].is_none() && places[pose::SLEEP].is_none());
            // Il ne tourne la tete que dans les images ou il regarde derriere.
            for index in (0..pose::COUNT).filter(|&index| places[index].is_some()) {
                let looks = (pose::LOOK..pose::LOOK + 2).contains(&index);
                assert_eq!(places[index].unwrap().2, looks, "image {index}");
            }
            assert!(places[pose::IDLE].is_some() && places[pose::LOOK].is_some());
        }
        let png = fs::read("assets/gaze.png").unwrap();
        let size = [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()));
        assert_eq!(UVec2::from(size), (EYE + 2) * UVec2::new(WAYS, HEADS));
    }

    #[test]
    fn he_looks_the_right_way_even_turned() {
        let mut watch = Watch::default();
        assert_eq!((watch.way(false), watch.behind(false)), (None, None));
        watch.target = Some(sight(What::Boss, 0.0));
        watch.gap = Vec2::new(100.0, 0.0);
        assert_eq!((watch.way(false), watch.way(true)), (Some(5), Some(3)));
        assert_eq!(watch.behind(false), Some(false));
        assert_eq!(watch.behind(true), Some(true));
        // En haut a droite, puis en bas.
        watch.gap = Vec2::new(100.0, 100.0);
        assert_eq!(watch.way(false), Some(2));
        watch.gap = Vec2::new(0.0, -50.0);
        assert_eq!(watch.way(false), Some(7));
    }

    #[test]
    fn he_does_not_change_his_mind_for_nothing() {
        let mut watch = Watch::default();
        let (medal, wall) = (What::Medal(Entity::PLACEHOLDER), What::Wall(0));
        let mut choose = |a: f32, b: f32, dt: f32| {
            watch.choose([sight(medal, a), sight(wall, b)].into_iter(), dt);
            watch.target.unwrap().what
        };
        assert_eq!(choose(0.5, 0.6, 1.0), medal);
        assert_eq!(choose(0.6, 0.55, 1.0), medal);
        assert_eq!(choose(0.6, 0.3, 1.0), wall);
        // Il vient de changer : il attend un peu.
        assert_eq!(choose(0.1, 0.6, 0.1), wall);
        assert_eq!(choose(0.1, 0.6, 1.0), medal);
    }

    #[test]
    fn a_close_enemy_comes_first_and_walls_hide_things() {
        let level = Level::new(Levels::load().get(1).unwrap());
        let eyes = level.spawn + Vec2::Y * EYES;
        let see = |what, x: f32, y: f32| notice(what, eyes + Vec2::new(x, y), eyes, MEDAL, &level);
        let foe = see(What::Foe(Entity::PLACEHOLDER), 2.5 * TILE, 0.0).unwrap();
        let medal = see(What::Medal(Entity::PLACEHOLDER), 1.5 * TILE, 0.0).unwrap();
        assert!(foe.score < medal.score);
        // Trop loin, ou sous le sol.
        assert!(see(What::Boss, 8.0 * TILE, 0.0).is_none());
        assert!(see(What::Boss, 0.0, -3.0 * TILE).is_none());
    }

    /// L'indice sert a quelque chose : du bon endroit, on voit chaque faux mur.
    #[test]
    fn every_false_wall_can_be_noticed() {
        let levels = Levels::load();
        for number in 1..=15 {
            let level = Level::new(levels.get(number).unwrap());
            for (index, veil) in level.veils.iter().enumerate() {
                let seen = veil.iter().any(|&cell| {
                    let sides = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];
                    sides.iter().any(|&side| {
                        let out = cell + side;
                        let eyes = center(out);
                        !veil.contains(&out)
                            && !level.is_solid(out)
                            && notice(What::Wall(index), center(cell), eyes, WALL, &level).is_some()
                    })
                });
                assert!(seen, "niveau {number}, faux mur {index}");
            }
        }
    }
}
