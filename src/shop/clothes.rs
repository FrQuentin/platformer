//! Les vetements a l'ecran : des calques poses sur chaque image du heros, dans
//! le jeu, dans les menus et sur la barre d'avancement. Le renard et le loup ont
//! chacun les leurs, tous dans outfits.png ; outfits.json dit ou (voir
//! generate_wardrobe.py).

use std::{collections::HashMap, fs};

use bevy::{asset::io::file::FileAssetReader, sprite::Anchor};

use super::*;
use crate::{
    art::Retouch,
    dirt::{Dirt, tint},
    level::Level,
    wolf,
};

/// La case d'un vetement du renard : lui, plus la place d'un chapeau au-dessus
/// et de neuf queues derriere. Celle du loup est aussi grande que lui.
pub(super) const CLOTH: UVec2 = UVec2::new(48, 36);
const ICON: f32 = 24.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Body {
    Fox,
    Wolf,
}

impl Body {
    fn cell(self) -> Vec2 {
        match self {
            Self::Fox => CLOTH.as_vec2(),
            Self::Wolf => wolf::SIZE.as_vec2(),
        }
    }
}

/// Un vetement sur une pose : son morceau de la planche, et le coin ou le poser
/// dans sa case.
#[derive(Clone, Copy, PartialEq, Debug, Deserialize)]
#[serde(from = "[f32; 6]")]
struct Piece {
    rect: Rect,
    corner: Vec2,
}

impl From<[f32; 6]> for Piece {
    fn from([x, y, width, height, left, top]: [f32; 6]) -> Self {
        Self {
            rect: Rect::new(x, y, x + width, y + height),
            corner: Vec2::new(left, top),
        }
    }
}

impl Piece {
    /// Ce qu'on en voit a travers cette fenetre de sa case : le morceau de la
    /// planche, et sa place dans la fenetre. `left` : il regarde a gauche.
    fn through(&self, window: Rect, left: bool) -> Option<(Rect, Rect)> {
        let place = Rect::from_corners(self.corner, self.corner + self.rect.size());
        let seen = place.intersect(window);
        if seen.is_empty() {
            return None;
        }
        let shift = self.rect.min - self.corner;
        let source = Rect::from_corners(seen.min + shift, seen.max + shift);
        let mut place = Rect::from_corners(seen.min - window.min, seen.max - window.min);
        if left {
            let width = window.width();
            (place.min.x, place.max.x) = (width - place.max.x, width - place.min.x);
        }
        Some((source, place))
    }
}

/// outfits.json : pour chaque article, une image par pose, puis son icone. Rien
/// quand on ne voit pas le vetement.
#[derive(Deserialize)]
struct Plan {
    fox: HashMap<String, Vec<Option<Piece>>>,
    wolf: HashMap<String, Vec<Option<Piece>>>,
    icons: HashMap<String, Vec2>,
}

impl Plan {
    fn load() -> Self {
        let path = FileAssetReader::get_base_path().join("assets/outfits.json");
        fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
            .unwrap_or_else(|error| panic!("Vetements invalides {} : {error}", path.display()))
    }

    fn piece(&self, body: Body, article: usize, pose: usize) -> Option<&Piece> {
        let clothes = match body {
            Body::Fox => &self.fox,
            Body::Wolf => &self.wolf,
        };
        clothes.get(ARTICLES.get(article)?.id)?.get(pose)?.as_ref()
    }

    /// Rien pour un compagnon, ou une case vide de la boutique.
    fn icon(&self, article: usize) -> Option<Rect> {
        let &corner = self.icons.get(ARTICLES.get(article)?.id)?;
        Some(Rect::from_corners(corner, corner + ICON))
    }
}

/// stains.json : les taches des bottes et du bas des manteaux, du moins au plus
/// sale (voir generate_stains.py).
#[derive(Deserialize)]
struct Stains {
    fox: HashMap<String, Vec<Option<Piece>>>,
    wolf: HashMap<String, Vec<Option<Piece>>>,
}

impl Stains {
    fn load() -> Vec<Self> {
        let path = FileAssetReader::get_base_path().join("assets/stains.json");
        fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
            .unwrap_or_else(|error| panic!("Taches invalides {} : {error}", path.display()))
    }

    fn piece(&self, body: Body, article: usize, pose: usize) -> Option<&Piece> {
        let clothes = match body {
            Body::Fox => &self.fox,
            Body::Wolf => &self.wolf,
        };
        clothes.get(ARTICLES.get(article)?.id)?.get(pose)?.as_ref()
    }
}

/// Le heros et tout ce qu'il peut porter.
#[derive(Resource)]
pub struct OutfitArt {
    pub(super) clothes: Handle<Image>,
    plan: Plan,
    stain: Handle<Image>,
    stains: Vec<Stains>,
    pub(super) hero: Handle<Image>,
    pub(super) hero_layout: Handle<TextureAtlasLayout>,
}

impl FromWorld for OutfitArt {
    fn from_world(world: &mut World) -> Self {
        let mut layouts = world.resource_mut::<Assets<TextureAtlasLayout>>();
        let hero_layout = layouts.add(TextureAtlasLayout::from_grid(
            hero::SIZE,
            pose::COUNT as u32,
            1,
            None,
            None,
        ));
        let assets = world.resource::<AssetServer>();
        Self {
            clothes: assets.load("outfits.png"),
            plan: Plan::load(),
            stain: assets.load("stains.png"),
            stains: Stains::load(),
            hero: assets.load("hero.png"),
            hero_layout,
        }
    }
}

impl OutfitArt {
    /// Le morceau de la planche ou est l'icone d'un article.
    pub(super) fn icon(&self, article: usize) -> Option<Rect> {
        self.plan.icon(article)
    }

    /// Habille un noeud d'interface, avec ce qu'on voit du vetement du renard
    /// dans cette fenetre de sa case. Donne sa place dans la fenetre, en pixels
    /// de l'image.
    pub(super) fn dress(
        &self,
        image: &mut Mut<ImageNode>,
        article: usize,
        pose: usize,
        window: Rect,
        left: bool,
    ) -> Option<Rect> {
        let piece = self.plan.piece(Body::Fox, article, pose)?;
        let (source, place) = piece.through(window, left)?;
        if image.rect != Some(source) {
            image.rect = Some(source);
        }
        if image.flip_x != left {
            image.flip_x = left;
        }
        Some(place)
    }
}

impl OutfitArt {
    /// Kitsu debout, dans cette tenue, vu par cette fenetre de la case d'un
    /// vetement. Du fond vers l'avant : l'image, son morceau, et sa place dans la
    /// fenetre.
    pub fn portrait(&self, wardrobe: &Wardrobe, window: Rect) -> Vec<(Handle<Image>, Rect, Rect)> {
        // Il est au milieu du bas de la case : voir `CLOTH`.
        let size = hero::SIZE.as_vec2();
        let corner = (CLOTH.as_vec2() - size) * Vec2::new(0.5, 1.0);
        let fox = Piece {
            rect: Rect::from_corners(Vec2::ZERO, size),
            corner,
        };
        LAYERS
            .into_iter()
            .filter_map(|slot| {
                let (image, piece) = match slot {
                    None => (&self.hero, &fox),
                    Some(slot) => {
                        let article = wardrobe.shown(slot)?;
                        (&self.clothes, self.plan.piece(Body::Fox, article, 0)?)
                    }
                };
                let (source, place) = piece.through(window, false)?;
                Some((image.clone(), source, place))
            })
            .collect()
    }
}

/// La case entiere d'un vetement du renard.
pub(super) fn whole() -> Rect {
    Rect::from_corners(Vec2::ZERO, CLOTH.as_vec2())
}

// --- Dans le jeu ---

/// Le renard peut porter des vetements : on lui ajoute les calques.
#[derive(Component)]
pub struct Dressed;

/// Un calque, enfant du heros ; le nombre est l'emplacement.
#[derive(Component)]
pub(super) struct Cloth(usize);

/// Ce calque est la salete du vetement, juste par-dessus lui.
#[derive(Component)]
pub(super) struct Stain;

/// Ordre d'affichage : le pelage sur le renard, le chapeau par-dessus tout.
fn depth(slot: usize) -> f32 {
    [0.4, 0.1, 0.2, 0.3, 0.05][slot]
}

pub(super) fn add_clothes(hero: On<Add<Dressed>>, mut commands: Commands, art: Res<OutfitArt>) {
    commands.entity(hero.entity).with_children(|hero| {
        for slot in 0..PETS {
            hero.spawn((
                Cloth(slot),
                Sprite::from_image(art.clothes.clone()),
                Transform::from_xyz(0.0, 0.0, depth(slot)),
                Visibility::Hidden,
            ));
        }
        // Les bottes, le manteau, et la tenue d'un seul tenant.
        for slot in [HATS, COATS, BOOTS] {
            hero.spawn((
                Cloth(slot),
                Stain,
                Sprite::from_image(art.stain.clone()),
                Transform::from_xyz(0.0, 0.0, depth(slot) + 0.01),
                Visibility::Hidden,
            ));
        }
    });
}

/// La taille affichee de la case d'un vetement, et son milieu, vu du heros.
fn frame(body: Body, hero: Vec2, anchor: Vec2, shape: Vec2) -> (Vec2, Vec2) {
    // Ils reculent avec lui devant un mur, ou sur une corde.
    let middle = -anchor * hero;
    match body {
        // Des calques de la meme taille que lui.
        Body::Wolf => (hero, middle),
        // Ils s'etirent avec lui, sans quitter ses pieds.
        Body::Fox => {
            let size = CLOTH.as_vec2() * 2.0 * shape;
            (size, Vec2::new(middle.x, size.y / 2.0 - FEET))
        }
    }
}

/// Les vetements suivent l'image, le sens et la couleur du heros.
#[allow(clippy::type_complexity)]
pub(super) fn update_clothes(
    wardrobe: Res<Wardrobe>,
    art: Res<OutfitArt>,
    level: Option<Res<Level>>,
    heroes: Query<
        (
            &Sprite,
            &Anchor,
            Option<&Acting>,
            Option<&Player>,
            Option<&Dirt>,
        ),
        (With<Dressed>, Without<Cloth>),
    >,
    mut clothes: Query<(
        &Cloth,
        Has<Stain>,
        &ChildOf,
        &mut Sprite,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    for (&Cloth(slot), stain, parent, mut sprite, mut transform, mut visibility) in &mut clothes {
        let shown = heroes.get(parent.parent()).ok().and_then(|hero| {
            let body = match hero.3 {
                Some(player) if player.looks_wolf() => Body::Wolf,
                _ => Body::Fox,
            };
            let pose = hero.0.texture_atlas.as_ref().map_or(0, |atlas| atlas.index);
            let article = wardrobe.shown(slot)?;
            if !stain {
                let piece = art.plan.piece(body, article, pose)?;
                return Some((hero, body, piece, hero.0.color));
            }
            let (degree, color) = hero.4?.stain(level.as_ref()?.theme)?;
            let piece = art.stains.get(degree)?.piece(body, article, pose)?;
            Some((hero, body, piece, tint(color, hero.0.color)))
        });
        let Some(((hero, anchor, acting, ..), body, piece, color)) = shown else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let shape = acting.map_or(Vec2::ONE, Acting::shape);
        let (size, middle) = frame(body, hero.custom_size.unwrap_or_default(), anchor.0, shape);
        let zoom = size / body.cell();
        let mut aside = piece.corner + piece.rect.size() / 2.0 - body.cell() / 2.0;
        if hero.flip_x {
            aside.x = -aside.x;
        }
        let place = middle + aside * zoom * Vec2::new(1.0, -1.0);
        transform.translation = place.extend(transform.translation.z);
        sprite.rect = Some(piece.rect);
        sprite.custom_size = Some(piece.rect.size() * zoom);
        sprite.flip(hero.flip_x);
        sprite.paint(color);
    }
}

// --- Sa tete, sur la barre d'avancement ---

/// Une couche de la tete du heros sur la barre d'avancement : la tete, ou ce
/// qu'il porte a cet emplacement.
#[derive(Component)]
pub struct Head(Option<usize>);

/// Pixels de l'image -> pixels de l'interface.
const HEAD_ZOOM: f32 = 2.0;
/// La tete dans progress_hero.png, et dans la case d'un vetement : tout ce qui
/// est au-dessus de l'echarpe, avec la place d'un chapeau.
const HEAD: Vec2 = Vec2::new(18.0, 15.0);
const HAT: Vec2 = Vec2::new(26.0, 27.0);

/// Ce qui habille la tete, dans la case d'un vetement.
fn head_window(size: Vec2) -> Rect {
    let left = (CLOTH.x as f32 - size.x) / 2.0;
    // Le bas du menton : la derniere ligne d'un chapeau.
    Rect::new(left, HAT.y - size.y, left + size.x, HAT.y)
}

/// La tete, centree sur son parent, puis son pelage et son chapeau.
pub fn spawn_head(parent: &mut ChildSpawnerCommands, head: Handle<Image>, art: &OutfitArt) {
    for (slot, image) in [
        (None, &head),
        (Some(FURS), &art.clothes),
        (Some(HATS), &art.clothes),
    ] {
        let whole = Rect::from_corners(Vec2::ZERO, HEAD);
        let mut node = Node {
            position_type: PositionType::Absolute,
            ..default()
        };
        place_on_head(&mut node, HEAD, whole);
        if slot.is_some() {
            node.display = Display::None;
        }
        parent.spawn((Head(slot), ImageNode::new(image.clone()), node));
    }
}

/// Pose une couche de la tete. Le bas de toutes est au meme endroit.
fn place_on_head(node: &mut Node, window: Vec2, place: Rect) {
    node.left = Val::Px((place.min.x - window.x / 2.0) * HEAD_ZOOM);
    node.bottom = Val::Px((window.y - place.max.y - HEAD.y / 2.0) * HEAD_ZOOM);
    node.width = Val::Px(place.width() * HEAD_ZOOM);
    node.height = Val::Px(place.height() * HEAD_ZOOM);
    node.display = Display::Flex;
}

/// La tete regarde du meme cote que le heros, avec sa tenue.
pub fn update_head(
    wardrobe: Res<Wardrobe>,
    art: Res<OutfitArt>,
    hero: Single<&Player>,
    mut layers: Query<(&Head, &mut ImageNode, &mut Node)>,
) {
    let left = hero.facing_left;
    for (&Head(slot), mut image, mut node) in &mut layers {
        let Some(slot) = slot else {
            if image.flip_x != left {
                image.flip_x = left;
            }
            continue;
        };
        let size = if slot == HATS { HAT } else { HEAD };
        let place = wardrobe
            .shown(slot)
            .and_then(|article| art.dress(&mut image, article, 0, head_window(size), left));
        let mut wanted = node.clone();
        match place {
            Some(place) => place_on_head(&mut wanted, size, place),
            None => wanted.display = Display::None,
        }
        node.set_if_neq(wanted);
    }
}

// --- Dans les menus ---

/// Le heros en tenue dans un menu, les pieds au coin de son noeud.
#[derive(Component, Default)]
pub struct Doll {
    /// Voir `pose`.
    pub image: usize,
    pub left: bool,
}

/// Il porte cette garde-robe, au lieu de celle du joueur.
#[derive(Component)]
pub struct Outfit(pub Wardrobe);

/// Une de ses couches : lui, ou ce qu'il porte a cet emplacement.
#[derive(Component)]
pub(super) struct DollLayer {
    slot: Option<usize>,
    zoom: f32,
}

/// Les couches, du fond vers l'avant : dans l'ordre de `depth`.
pub(super) const LAYERS: [Option<usize>; 6] =
    [None, Some(FURS), Some(COATS), Some(2), Some(3), Some(HATS)];

pub fn spawn_doll(parent: &mut ChildSpawnerCommands, art: &OutfitArt, zoom: f32) {
    let size = hero::SIZE.as_vec2() * zoom;
    for slot in LAYERS {
        parent.spawn((
            DollLayer { slot, zoom },
            art.layer(slot),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(-size.x / 2.0),
                top: Val::Px(-size.y),
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
        ));
    }
}

impl OutfitArt {
    /// L'image d'une couche : le renard, ou un vetement.
    pub(super) fn layer(&self, slot: Option<usize>) -> ImageNode {
        match slot {
            None => ImageNode::from_atlas_image(self.hero.clone(), self.hero_layout.clone().into()),
            Some(_) => ImageNode::new(self.clothes.clone()),
        }
    }
}

pub(super) fn update_dolls(
    wardrobe: Res<Wardrobe>,
    art: Res<OutfitArt>,
    dolls: Query<(&Doll, Option<&Outfit>)>,
    mut layers: Query<(
        &DollLayer,
        &ChildOf,
        &mut ImageNode,
        &mut Node,
        &mut Visibility,
    )>,
) {
    for (&DollLayer { slot, zoom }, parent, mut image, mut node, mut visibility) in &mut layers {
        let Ok((doll, outfit)) = dolls.get(parent.parent()) else {
            continue;
        };
        let Some(slot) = slot else {
            visibility.set_if_neq(Visibility::Inherited);
            image.flip_x = doll.left;
            if let Some(atlas) = &mut image.texture_atlas {
                atlas.index = doll.image;
            }
            continue;
        };
        let article = outfit.map_or(&*wardrobe, |outfit| &outfit.0).shown(slot);
        let place = article
            .and_then(|article| art.dress(&mut image, article, doll.image, whole(), doll.left));
        let Some(place) = place else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        // Les pieds au milieu du bas de la case.
        let corner = (place.min - Vec2::new(CLOTH.x as f32 / 2.0, CLOTH.y as f32)) * zoom;
        let mut wanted = node.clone();
        (wanted.left, wanted.top) = (Val::Px(corner.x), Val::Px(corner.y));
        wanted.width = Val::Px(place.width() * zoom);
        wanted.height = Val::Px(place.height() * zoom);
        node.set_if_neq(wanted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dirt::DEGREES;

    /// Les taches restent sur l'habit, et il est de plus en plus sale.
    #[test]
    fn stains_stay_on_boots_coats_and_costumes() {
        let png = fs::read("assets/stains.png").unwrap();
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as f32;
        let sheet = Rect::new(0.0, 0.0, side(16), side(20));
        assert!(sheet.max.max_element() <= 8192.0);
        let (plan, stains) = (Plan::load(), Stains::load());
        assert_eq!(stains.len(), DEGREES);
        let whole =
            |piece: &Piece| Rect::from_corners(piece.corner, piece.corner + piece.rect.size());
        for (body, poses) in [(Body::Fox, pose::COUNT), (Body::Wolf, wolf::POSES)] {
            for article in 0..ARTICLES.len() {
                let dirty = [COATS, BOOTS, COSTUMES].contains(&(article / COLUMNS));
                let id = ARTICLES[article].id;
                let mut last = 0.0;
                for degree in &stains {
                    let mut seen = 0.0;
                    for pose in 0..poses {
                        let Some(spot) = degree.piece(body, article, pose) else {
                            continue;
                        };
                        let cloth = whole(plan.piece(body, article, pose).unwrap());
                        assert_eq!(cloth.union(whole(spot)), cloth, "{body:?} {id} {pose}");
                        assert_eq!(sheet.union(spot.rect), sheet, "{body:?} {id} {pose}");
                        seen += spot.rect.size().element_product();
                    }
                    assert_eq!(seen > last, dirty, "{body:?} {id}");
                    last = seen;
                }
            }
        }
    }

    /// Chaque vetement est dessine sur chaque pose des deux heros, a sa place
    /// dans la planche et dans sa case ; et chacun a son icone.
    #[test]
    fn every_article_fits_every_pose() {
        let png = fs::read("assets/outfits.png").unwrap();
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as f32;
        let sheet = Rect::new(0.0, 0.0, side(16), side(20));
        // Au-dela, certaines cartes graphiques refusent l'image.
        assert!(sheet.max.max_element() <= 8192.0);
        let plan = Plan::load();
        let clothes: Vec<_> = (0..ARTICLES.len())
            .filter(|i| i / COLUMNS != PETS)
            .collect();
        for body in [Body::Fox, Body::Wolf] {
            let (rows, poses) = match body {
                Body::Fox => (&plan.fox, pose::COUNT),
                Body::Wolf => (&plan.wolf, wolf::POSES),
            };
            assert_eq!(rows.len(), clothes.len(), "{body:?}");
            for &article in &clothes {
                let id = ARTICLES[article].id;
                assert_eq!(rows[id].len(), poses, "{body:?} {id}");
                assert!(rows[id][0].is_some(), "{body:?} {id}");
                for piece in rows[id].iter().flatten() {
                    let inside = piece.corner + piece.rect.size();
                    assert!(inside.cmple(body.cell()).all(), "{body:?} {id}");
                    assert_eq!(sheet.union(piece.rect), sheet, "{body:?} {id}");
                }
            }
        }
        assert_eq!(plan.icons.len(), clothes.len());
        // Le dernier onglet a moins d'articles que de cases.
        for article in 0..SLOTS.len() * COLUMNS {
            let icon = plan.icon(article);
            assert_eq!(icon.is_some(), clothes.contains(&article), "{article}");
            assert!(icon.is_none_or(|icon| sheet.union(icon) == sheet));
        }
    }

    #[test]
    fn a_window_cuts_and_mirrors_a_piece() {
        // 10x8, a (5, 3) dans sa case.
        let piece = Piece::from([100.0, 50.0, 10.0, 8.0, 5.0, 3.0]);
        let all = Rect::new(0.0, 0.0, 48.0, 36.0);
        assert_eq!(
            piece.through(all, false),
            Some((piece.rect, Rect::new(5.0, 3.0, 15.0, 11.0)))
        );
        let (source, place) = piece.through(all, true).unwrap();
        assert_eq!(
            (source, place),
            (piece.rect, Rect::new(33.0, 3.0, 43.0, 11.0))
        );
        let half = Rect::new(10.0, 0.0, 20.0, 6.0);
        assert_eq!(
            piece.through(half, false),
            Some((
                Rect::new(105.0, 50.0, 110.0, 53.0),
                Rect::new(0.0, 3.0, 5.0, 6.0)
            ))
        );
        assert_eq!(piece.through(Rect::new(20.0, 0.0, 30.0, 9.0), false), None);
    }

    /// Le renard s'etire sans que ses vetements quittent ses pieds ; le loup et
    /// les siens ont la meme case.
    #[test]
    fn clothes_stay_on_his_feet() {
        let hero = Vec2::new(72.0, 48.0);
        for shape in [Vec2::ONE, Vec2::new(0.8, 1.3)] {
            let (size, middle) = frame(Body::Fox, hero, Vec2::new(0.25, 0.0), shape);
            assert_eq!(middle.x, -18.0);
            assert!((middle.y - size.y / 2.0 + FEET).abs() < 1e-3);
        }
        let big = Vec2::new(160.0, 136.0);
        let (size, middle) = frame(Body::Wolf, big, Vec2::new(0.0, -0.5), Vec2::ONE);
        assert_eq!((size, middle), (big, Vec2::new(0.0, 68.0)));
    }
}
