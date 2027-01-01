//! Le decor de l'accueil : la maison de Kitsu au bord de la mer. Chaque monde
//! fini apparait au loin ; le jour baisse a mesure, et la Flamme brule devant
//! la maison quand tout est fini : Kuro et Barnabe viennent s'y chauffer. Les images viennent de generate_menu.py.

use bevy::{prelude::*, window::PrimaryWindow};

use super::advance;
use crate::{
    art::Art,
    chatter::{MEADOW, Portrait, SAG, SNAIL, portrait, rug_image},
    hero::pose,
    menu::{AppState, Selection},
    pet,
    results::{Clock, How, SCREEN, at, enter, sized},
    shop::{Doll, OutfitArt, Wardrobe, spawn_doll},
};

/// Pixels du dessin -> pixels de l'interface.
const ZOOM: f32 = 2.0;
/// La taille du dessin, et le coin de l'ecran dedans.
const PICTURE: Vec2 = Vec2::new(900.0, 560.0);
const CORNER: Vec2 = Vec2::new(130.0, 120.0);
const HORIZON: f32 = 215.0;
const FRONT: Vec2 = Vec2::new(980.0, 54.0);

const ISLE: Vec2 = Vec2::new(76.0, 108.0);
/// Les rangs d'iles, du plus proche au plus loin : la premiere, puis l'ecart.
const RANKS: [(Vec2, f32); 3] = [
    (Vec2::new(440.0, 302.0), 70.0),
    (Vec2::new(475.0, 263.0), 64.0),
    (Vec2::new(507.0, 230.0), 61.0),
];
const PER_RANK: usize = 5;

/// Ou sont assis Kitsu, son compagnon et Kuro : leurs pieds.
const HERO: Vec2 = Vec2::new(428.0, 437.0);
const FRIEND: Vec2 = Vec2::new(410.0, 449.0);
const KURO: Vec2 = Vec2::new(515.0, 440.0);
const KURO_SIZE: Vec2 = Vec2::splat(48.0);
/// Barnabe, sur son tapis : ses pieds.
const SNAIL_AT: Vec2 = Vec2::new(546.0, 448.0);
const PET: f32 = 24.0;
const BIRD: Vec2 = Vec2::new(12.0, 8.0);

/// Sans toucher a rien, il baille, puis s'endort.
const YAWNS: f32 = 24.0;
const SLEEPS: f32 = 25.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Day,
    Dusk,
    Night,
}

impl Mood {
    /// Le soir vient a mi-chemin, la nuit quand tout est fini.
    pub fn after(finished: usize, total: usize) -> Self {
        if finished >= total {
            Self::Night
        } else if finished * 2 >= total {
            Self::Dusk
        } else {
            Self::Day
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Dusk => "dusk",
            Self::Night => "night",
        }
    }

    /// La lumiere sur ce qui n'est dessine qu'en plein jour.
    fn light(self) -> Color {
        match self {
            Self::Day => Color::WHITE,
            Self::Dusk => Color::srgb(1.0, 0.8, 0.8),
            Self::Night => Color::srgb(0.5, 0.58, 0.88),
        }
    }

    /// Autour du dessin, sur un ecran immense.
    fn around(self) -> Color {
        match self {
            Self::Day => Color::srgb_u8(0x37, 0x96, 0xd4),
            Self::Dusk => Color::srgb_u8(0x6f, 0x52, 0x8a),
            Self::Night => Color::srgb_u8(0x22, 0x2c, 0x60),
        }
    }
}

/// Un plan : il monte a l'ouverture, et suit un peu la souris.
#[derive(Component)]
pub(super) struct Plane {
    rise: f32,
    lean: f32,
}

/// Une image qui tourne en boucle.
#[derive(Component)]
pub(super) struct Reel {
    first: usize,
    frames: usize,
    columns: usize,
    fps: f32,
    size: Vec2,
}

impl Reel {
    fn rect(&self, frame: usize) -> Rect {
        let index = self.first + frame % self.frames;
        let cell = Vec2::new((index % self.columns) as f32, (index / self.columns) as f32);
        Rect::from_corners(cell * self.size, (cell + 1.0) * self.size)
    }
}

/// Une ile, qui flotte a son rythme.
#[derive(Component)]
pub(super) struct Isle(usize);

#[derive(Component)]
pub(super) struct Sitter;

#[derive(Component)]
pub(super) struct Friend;

/// Kuro respire.
#[derive(Component)]
pub(super) struct Breather;

#[derive(Component)]
pub(super) struct Bird(usize);

pub struct SceneryPlugin;

impl Plugin for SceneryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (move_planes, turn_reels, float_isles, sit, fly)
                .after(advance)
                .run_if(in_state(AppState::MainMenu)),
        );
    }
}

/// Un morceau du dessin, a sa place dans le dessin.
fn piece(corner: Vec2, size: Vec2) -> Node {
    let corner = corner * ZOOM;
    sized(corner.x, corner.y, size * ZOOM)
}

fn isle_place(world: usize) -> Vec2 {
    let (first, step) = RANKS[(world / PER_RANK).min(RANKS.len() - 1)];
    first + Vec2::X * step * (world % PER_RANK) as f32
}

/// `finished` : les mondes finis, dans l'ordre de la carte.
pub fn add_scenery(
    root: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    art: &Art,
    outfits: &OutfitArt,
    mood: Mood,
    finished: &[bool],
) {
    let load = |name: &str| ImageNode::new(assets.load(format!("home/{name}.png")));
    let light = mood.light();
    let reel = |name: &str, first, frames, columns, fps, size| {
        let reel = Reel {
            first,
            frames,
            columns,
            fps,
            size,
        };
        let image = load(name).with_rect(reel.rect(0));
        (reel, image, Pickable::IGNORE)
    };
    let plane = |rise, lean| {
        // Au milieu de la fenetre, quelle que soit sa taille.
        let node = Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            ..default()
        };
        (Plane { rise, lean }, node, Pickable::IGNORE)
    };
    // Le coin du dessin, vu du milieu de la fenetre.
    let corner = -CORNER * ZOOM - SCREEN / 2.0;
    let whole = move || sized(corner.x, corner.y, PICTURE * ZOOM);

    root.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..at(0.0, 0.0)
        },
        BackgroundColor(mood.around()),
        Pickable::IGNORE,
    ))
    .with_children(|scene| {
        scene.spawn(plane(0.0, 0.0)).with_children(|plane| {
            plane
                .spawn((load(&format!("back_{}", mood.name())), whole()))
                .with_children(|sky| {
                    if mood == Mood::Night {
                        let size = Vec2::new(PICTURE.x, HORIZON - 30.0);
                        sky.spawn((reel("stars", 0, 6, 2, 3.0, size), piece(Vec2::ZERO, size)));
                    }
                    let size = PICTURE - Vec2::Y * HORIZON;
                    let (mut image, place) = (
                        reel("glints", 0, 8, 2, 5.0, size),
                        piece(Vec2::Y * HORIZON, size),
                    );
                    image.1.color = light;
                    sky.spawn((image, place));
                    if mood != Mood::Night {
                        for rank in 0..PER_RANK {
                            let image = ImageNode::new(assets.load("map/birds.png"));
                            let reel = Reel {
                                first: 0,
                                frames: 4,
                                columns: 4,
                                fps: 8.0 + 0.4 * rank as f32,
                                size: BIRD,
                            };
                            sky.spawn((
                                Bird(rank),
                                image.with_rect(reel.rect(0)),
                                reel,
                                piece(Vec2::ZERO, BIRD),
                                Pickable::IGNORE,
                            ));
                        }
                    }
                });
        });
        scene.spawn(plane(0.0, 5.0)).with_children(|plane| {
            plane
                .spawn((whole(), Pickable::IGNORE))
                .with_children(|sea| {
                    // Du plus loin au plus proche.
                    let mut order: Vec<_> = (0..finished.len()).filter(|&i| finished[i]).collect();
                    order.sort_by_key(|&world| (std::cmp::Reverse(world / PER_RANK), world));
                    for (late, world) in order.into_iter().enumerate() {
                        let rect = Rect::from_corners(
                            Vec2::X * ISLE.x * world as f32,
                            Vec2::new(ISLE.x * (world + 1) as f32, ISLE.y),
                        );
                        let feet = Vec2::new(ISLE.x / 2.0, ISLE.y);
                        sea.spawn((
                            piece(isle_place(world) - feet, ISLE),
                            enter(0.5 + 0.05 * late as f32, How::Pop),
                            Pickable::IGNORE,
                        ))
                        .with_child((
                            Isle(world),
                            load("isles").with_rect(rect).with_color(light),
                            sized(0.0, 0.0, ISLE * ZOOM),
                            Pickable::IGNORE,
                        ));
                    }
                });
        });
        scene.spawn(plane(70.0, 12.0)).with_children(|plane| {
            plane
                .spawn((load(&format!("land_{}", mood.name())), whole()))
                .with_children(|land| {
                    let mut lit = |name: &str, frames, fps, corner, size| {
                        let mut image = reel(name, 0, frames, frames, fps, size);
                        image.1.color = light;
                        land.spawn((image, piece(corner, size)));
                    };
                    let (sails, puff) = (Vec2::splat(92.0), Vec2::new(44.0, 60.0));
                    lit("mill", 12, 6.0, Vec2::new(680.0, 262.0), sails);
                    lit("smoke", 16, 6.0, Vec2::new(640.0, 262.0), puff);
                    let blue = if mood == Mood::Night { 8 } else { 0 };
                    let size = Vec2::new(44.0, 60.0);
                    land.spawn((
                        reel("fire", blue, 8, 8, 10.0, size),
                        piece(Vec2::new(444.0, 374.0), size),
                    ));
                    if mood == Mood::Night {
                        let rect = Rect::from_corners(Vec2::ZERO, KURO_SIZE);
                        land.spawn((
                            Breather,
                            ImageNode::new(assets.load("story/kuro.png"))
                                .with_rect(rect)
                                .with_flip_x(),
                            piece(KURO - KURO_SIZE * Vec2::new(0.5, 1.0), KURO_SIZE),
                            Pickable::IGNORE,
                        ));
                        // Son tour des mondes est fini, a lui aussi.
                        let rug = Vec2::new(2.0 * SNAIL.x + 2.0, SNAIL.y);
                        let feet = Vec2::new(0.5, 1.0);
                        land.spawn((
                            rug_image(assets, MEADOW),
                            piece(SNAIL_AT + Vec2::Y * SAG / 2.0 - rug * feet, rug),
                            Pickable::IGNORE,
                        ));
                        let (him, image) = portrait(assets, MEADOW, 0.0);
                        land.spawn((
                            him,
                            image.with_flip_x(),
                            piece(SNAIL_AT - SNAIL * feet, SNAIL),
                            Pickable::IGNORE,
                        ));
                    }
                    land.spawn((
                        Friend,
                        // Devant Kitsu.
                        ZIndex(1),
                        ImageNode::from_atlas_image(
                            art.pets.image.clone(),
                            art.pets.layout.clone().into(),
                        ),
                        piece(FRIEND - Vec2::new(PET / 2.0, PET), Vec2::splat(PET)),
                        Visibility::Hidden,
                        Pickable::IGNORE,
                    ));
                    land.spawn((
                        Sitter,
                        Doll::default(),
                        piece(HERO, Vec2::ZERO),
                        Pickable::IGNORE,
                    ))
                    .with_children(|hero| spawn_doll(hero, outfits, ZOOM));
                });
        });
        // Les hautes herbes restent au bas de la fenetre.
        let size = FRONT * ZOOM;
        scene.spawn((
            Plane {
                rise: 120.0,
                lean: 26.0,
            },
            load("front").with_color(light),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                bottom: Val::Px(-8.0),
                margin: UiRect::left(Val::Px(-size.x / 2.0)),
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                ..default()
            },
            Pickable::IGNORE,
        ));
    });
}

/// Le decor se met en place, puis penche doucement vers la souris.
fn move_planes(
    time: Res<Time>,
    clock: Single<&Clock>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut look: Local<Vec2>,
    mut planes: Query<(&Plane, &mut UiTransform)>,
) {
    let wanted = window
        .and_then(|window| {
            let half = window.size() / 2.0;
            window.cursor_position().map(|at| (at - half) / half)
        })
        .unwrap_or(Vec2::ZERO)
        .clamp(Vec2::NEG_ONE, Vec2::ONE);
    let near = 1.0 - (-3.0 * time.delta_secs()).exp();
    let seen = *look;
    *look = seen + (wanted - seen) * near;
    let left = 1.0 - (clock.now / 1.1).clamp(0.0, 1.0);
    for (plane, mut transform) in &mut planes {
        let x = -look.x * plane.lean;
        let y = plane.rise * left.powi(3) - look.y * plane.lean * 0.3;
        transform.translation = Val2::px(x.round(), y.round());
    }
}

fn turn_reels(clock: Single<&Clock>, mut reels: Query<(&Reel, &mut ImageNode)>) {
    for (reel, mut image) in &mut reels {
        let rect = Some(reel.rect((clock.now * reel.fps) as usize));
        if image.rect != rect {
            image.rect = rect;
        }
    }
}

fn float_isles(clock: Single<&Clock>, mut isles: Query<(&Isle, &mut UiTransform)>) {
    for (&Isle(world), mut transform) in &mut isles {
        let y = 2.4 * (clock.now * 1.1 + world as f32 * 1.7).sin();
        transform.translation = Val2::px(0.0, y.round());
    }
}

/// Un vol en V, qui passe de temps en temps.
fn fly(clock: Single<&Clock>, mut birds: Query<(&Bird, &mut Node)>) {
    for (&Bird(rank), mut node) in &mut birds {
        let side = rank as f32 - 2.0;
        let flight = (clock.now * 34.0 + 330.0).rem_euclid(PICTURE.x * 1.6);
        let lift = 4.0 * (clock.now * 1.3 + side).sin();
        let place = Vec2::new(
            flight - side.abs() * 14.0,
            182.0 + side * 8.0 + lift - flight * 0.05,
        );
        let place = (place * ZOOM).round();
        (node.left, node.top) = (Val::Px(place.x), Val::Px(place.y));
    }
}

/// Sa pose, quand on n'a rien choisi depuis `still` secondes.
fn resting(still: f32) -> usize {
    let turn = |fps: f32, count: usize| (still * fps) as usize % count;
    match still {
        ..YAWNS => pose::SIT + turn(4.0, 4),
        ..SLEEPS => pose::YAWN + turn(4.0, 2),
        _ => pose::SLEEP + turn(1.6, 4),
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn sit(
    clock: Single<&Clock>,
    selection: Res<Selection>,
    wardrobe: Res<Wardrobe>,
    mut moved: Local<(usize, f32)>,
    mut hero: Single<&mut Doll, With<Sitter>>,
    friend: Single<(&mut Node, &mut ImageNode, &mut Visibility), With<Friend>>,
    mut kuro: Query<&mut UiTransform, With<Breather>>,
    mut snail: Query<&mut Portrait>,
) {
    let now = clock.now;
    if moved.0 != selection.index || now < moved.1 {
        *moved = (selection.index, now);
    }
    hero.image = resting(now - moved.1);
    for mut snail in &mut snail {
        snail.asleep = now - moved.1 > SLEEPS;
    }
    for mut transform in &mut kuro {
        // Ses pattes ne bougent pas.
        let grown = 0.015 * (now * 1.8).sin();
        transform.scale = Vec2::new(1.0, 1.0 + grown);
        transform.translation = Val2::px(0.0, -grown * KURO_SIZE.y * ZOOM / 2.0);
    }
    let (mut node, mut image, mut visibility) = friend.into_inner();
    let Some(kind) = wardrobe.pet() else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    // Il joue, puis s'endort avec lui.
    let (pose, up) = pet::rest(kind, now, now - moved.1);
    let up = up * PET / 32.0;
    node.top = Val::Px((FRIEND.y - PET - up) * ZOOM);
    if let Some(atlas) = &mut image.texture_atlas {
        atlas.index = pose;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_goes_by() {
        let mood = |finished| Mood::after(finished, 15);
        assert_eq!([mood(0), mood(7)], [Mood::Day; 2]);
        assert_eq!([mood(8), mood(14)], [Mood::Dusk; 2]);
        assert_eq!(mood(15), Mood::Night);
    }

    #[test]
    fn he_ends_up_asleep() {
        assert_eq!(resting(0.0), pose::SIT);
        assert_eq!(resting(YAWNS), pose::YAWN);
        assert!((pose::SLEEP..pose::SLEEP + 4).contains(&resting(60.0)));
    }

    #[test]
    fn the_images_match() {
        let size = |name: &str| {
            let png = std::fs::read(format!("assets/home/{name}.png")).unwrap();
            let read = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
            Vec2::new(read(16) as f32, read(20) as f32)
        };
        for mood in [Mood::Day, Mood::Dusk, Mood::Night] {
            assert_eq!(size(&format!("back_{}", mood.name())), PICTURE);
            assert_eq!(size(&format!("land_{}", mood.name())), PICTURE);
        }
        let isles = (PER_RANK * RANKS.len()) as f32;
        assert_eq!(size("isles"), ISLE * Vec2::new(isles, 1.0));
        assert_eq!(size("front"), FRONT);
        assert_eq!(size("mill"), Vec2::new(92.0 * 12.0, 92.0));
        assert_eq!(size("fire"), Vec2::new(44.0 * 8.0, 120.0));
        assert_eq!(size("smoke"), Vec2::new(44.0 * 16.0, 60.0));
        let sea = PICTURE - Vec2::Y * HORIZON;
        assert_eq!(size("glints"), sea * Vec2::new(2.0, 4.0));
        let sky = Vec2::new(PICTURE.x, HORIZON - 30.0);
        assert_eq!(size("stars"), sky * Vec2::new(2.0, 3.0));
    }
}
