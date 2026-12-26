//! La boutique : on y depense ses pieces pour habiller le renard. Les
//! vetements sont des calques poses sur chaque image du heros ; ils ne
//! changent rien a la physique. On y trouve aussi les compagnons (voir pet.rs).

use std::{collections::BTreeSet, fs};

use bevy::{prelude::*, sprite::Anchor};
use serde::{Deserialize, Serialize};

use crate::{
    art::Art,
    difficulty::{Difficulty, FACES},
    editor::{self, icon_image},
    gamepad::{ShownWithPad, icon_index, pad_icon},
    hero::{self, Acting, FEET, pose},
    lang::tr,
    level::Levels,
    medal::{self, Medals},
    menu::{Action, AppState, BUTTON, Hovered, Selection, add_back, spawn_screen},
    pet,
    physics::TILE,
    player::Player,
    save::{Save, write_json},
    settings::data_path,
    sound::Sfx,
    ui::{MEDIUM, SMALL, UiArt, button, label},
};

const FILE: &str = "shop.json";

pub struct Article {
    /// Ecrit dans la sauvegarde : ne pas le changer.
    id: &'static str,
    /// En francais, puis en anglais.
    names: (&'static str, &'static str),
    price: u32,
}

const fn article(
    id: &'static str,
    french: &'static str,
    english: &'static str,
    price: u32,
) -> Article {
    Article {
        id,
        names: (french, english),
        price,
    }
}

/// Articles par emplacement, donc par onglet de la boutique.
pub const COLUMNS: usize = 8;
/// Un onglet par emplacement ; meme ordre que generate_outfits.py. Un nouvel
/// emplacement va a la fin : shop.json garde les tenues dans cet ordre.
const SLOTS: [(&str, &str); 7] = [
    ("Chapeaux", "Hats"),
    ("Manteaux", "Coats"),
    ("Bottes", "Boots"),
    ("Écharpes", "Scarves"),
    ("Pelages", "Furs"),
    ("Animaux", "Pets"),
    ("Légende", "Legend"),
];
/// Leurs icones dans editor_icons.png, dans le meme ordre.
const TAB_ICONS: usize = FACES + Difficulty::ALL.len();
const COIN: usize = TAB_ICONS + SLOTS.len();
const GIFT: usize = COIN + 1;
/// Les emplacements d'avant sont des vetements.
const PETS: usize = 5;
/// Une tenue d'un seul tenant, offerte avec toutes les grosses pieces.
const COSTUMES: usize = 6;
const COSTUME: usize = COSTUMES * COLUMNS;
/// Elle remplace le chapeau, le manteau, les bottes et l'echarpe.
const REPLACED: std::ops::Range<usize> = 0..FURS;
/// Sa ligne dans outfits.png, apres les vetements.
const COSTUME_ROW: usize = PETS * COLUMNS;
const ARTICLES: [Article; COSTUME + 1] = [
    article("cap", "Casquette", "Cap", 15),
    article("santa_hat", "Bonnet de Noël", "Santa hat", 25),
    article("top_hat", "Haut-de-forme", "Top hat", 40),
    article("wizard_hat", "Chapeau de sorcier", "Wizard hat", 60),
    article("crown", "Couronne", "Crown", 100),
    article("pirate_hat", "Chapeau de pirate", "Pirate hat", 120),
    article("viking_helmet", "Casque viking", "Viking helmet", 160),
    article("fire_crown", "Couronne de feu bleu", "Blue fire crown", 250),
    article("vest", "Gilet bleu", "Blue vest", 20),
    article("raincoat", "Imperméable", "Raincoat", 30),
    article("santa_coat", "Manteau de Noël", "Santa coat", 40),
    article("cape", "Cape de héros", "Hero cape", 60),
    article("armor", "Armure", "Armor", 80),
    article("ninja_suit", "Tenue de ninja", "Ninja suit", 120),
    article("vampire_cape", "Cape de vampire", "Vampire cape", 160),
    article("nine_tails", "Neuf queues", "Nine tails", 250),
    article("sneakers", "Baskets rouges", "Red sneakers", 10),
    article("rubber_boots", "Bottes de pluie", "Rain boots", 15),
    article("leather_boots", "Bottes de cuir", "Leather boots", 20),
    article("snow_boots", "Bottes de neige", "Snow boots", 30),
    article("gold_boots", "Bottes en or", "Golden boots", 50),
    article("space_boots", "Bottes de l'espace", "Space boots", 80),
    article("lava_boots", "Bottes de lave", "Lava boots", 120),
    article("rainbow_boots", "Bottes arc-en-ciel", "Rainbow boots", 180),
    article("red_scarf", "Écharpe rouge", "Red scarf", 10),
    article("green_scarf", "Écharpe verte", "Green scarf", 10),
    article("pink_scarf", "Écharpe rose", "Pink scarf", 15),
    article(
        "candy_scarf",
        "Écharpe sucre d'orge",
        "Candy cane scarf",
        25,
    ),
    article("rainbow_scarf", "Écharpe arc-en-ciel", "Rainbow scarf", 40),
    article("star_scarf", "Écharpe étoilée", "Starry scarf", 60),
    article("fire_scarf", "Écharpe de feu", "Fire scarf", 90),
    article("gold_scarf", "Écharpe en or", "Golden scarf", 150),
    article("arctic_fur", "Renard polaire", "Arctic fox", 80),
    article("panda_fur", "Panda roux", "Red panda", 100),
    article("pink_fur", "Renard bonbon", "Candy fox", 120),
    article("shadow_fur", "Renard de l'ombre", "Shadow fox", 150),
    article("spirit_fur", "Esprit bleu", "Blue spirit", 200),
    article("lava_fur", "Renard de lave", "Lava fox", 250),
    article("rainbow_fur", "Renard arc-en-ciel", "Rainbow fox", 300),
    article("gold_fur", "Renard en or", "Golden fox", 500),
    // Meme ordre que generate_pets.py.
    article("pet_dog", "Chien", "Dog", 60),
    article("pet_cat", "Chat", "Cat", 60),
    article("pet_rabbit", "Lapin", "Rabbit", 80),
    article("pet_fox", "Renardeau", "Fox cub", 100),
    article("pet_penguin", "Bébé pingouin", "Baby penguin", 120),
    article("pet_owl", "Chouette", "Owl", 160),
    article("pet_ghost", "Petit fantôme", "Little ghost", 200),
    article("pet_dragon", "Bébé dragon", "Baby dragon", 400),
    article("fox_king", "Roi des renards", "King of foxes", 0),
];

/// Nombre d'articles d'un onglet.
fn cells(slot: usize) -> usize {
    if slot == COSTUMES { 1 } else { COLUMNS }
}

/// Le porte-monnaie et la garde-robe, enregistres dans shop.json.
#[derive(Resource, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Wardrobe {
    coins: u32,
    owned: BTreeSet<String>,
    /// Ce qui est porte, pour chaque emplacement.
    /// Une ancienne sauvegarde peut avoir moins d'emplacements.
    worn: Vec<Option<String>>,
}

impl Wardrobe {
    pub fn load() -> Self {
        let Ok(text) = fs::read_to_string(data_path(FILE)) else {
            // Premiere visite : on compte les pieces de la partie en cours.
            return Self {
                coins: Save::load(&Levels::load()).map_or(0, |save| save.coins),
                ..default()
            };
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            warn!("Garde-robe illisible : {error}");
            // Mise de cote, pour ne pas ecraser les achats.
            let _ = fs::rename(data_path(FILE), data_path("shop.bad.json"));
            Self::default()
        })
    }

    fn store(&self) {
        if let Err(error) = write_json(FILE, self) {
            warn!("Impossible d'enregistrer la garde-robe : {error}");
        }
    }

    pub fn earn(&mut self, coins: u32) {
        self.coins += coins;
        self.store();
    }

    fn owns(&self, index: usize) -> bool {
        self.owned.contains(ARTICLES[index].id)
    }

    fn wears(&self, index: usize) -> bool {
        let worn = self.worn.get(index / COLUMNS).and_then(Option::as_deref);
        worn == Some(ARTICLES[index].id)
    }

    /// Le numero de l'article porte a cet emplacement.
    fn worn(&self, slot: usize) -> Option<usize> {
        (slot * COLUMNS..slot * COLUMNS + cells(slot)).find(|&index| self.wears(index))
    }

    /// La ligne de outfits.png a afficher sur cette couche. La tenue d'un seul
    /// tenant prend celle du chapeau, au-dessus des autres.
    fn row(&self, slot: usize) -> Option<usize> {
        if slot == HATS && self.worn(COSTUMES).is_some() {
            return Some(COSTUME_ROW);
        }
        self.worn(slot)
    }

    /// Nombre de vetements portes en meme temps.
    pub fn outfit(&self) -> usize {
        (0..PETS).filter(|&slot| self.worn(slot).is_some()).count()
    }

    /// Nombre de compagnons achetes.
    pub fn pets(&self) -> usize {
        (PETS * COLUMNS..COSTUME)
            .filter(|&index| self.owns(index))
            .count()
    }

    /// Le numero du compagnon qui nous suit.
    pub fn pet(&self) -> Option<usize> {
        self.worn(PETS).map(|index| index - PETS * COLUMNS)
    }

    /// Porte-t-il les neuf queues ? Le compagnon le suit alors de plus loin.
    pub fn has_tails(&self) -> bool {
        self.worn(COATS).is_some_and(has_tails)
    }

    /// Achete et enfile l'article, ou l'enfile / l'enleve s'il est deja a
    /// nous. Repond faux s'il manque des pieces.
    fn choose(&mut self, index: usize) -> bool {
        let article = &ARTICLES[index];
        if !self.owns(index) {
            let Some(left) = self.coins.checked_sub(article.price) else {
                return false;
            };
            self.coins = left;
            self.owned.insert(article.id.into());
        }
        let worn = (!self.wears(index)).then(|| article.id.into());
        if self.worn.len() < SLOTS.len() {
            self.worn.resize(SLOTS.len(), None);
        }
        let slot = index / COLUMNS;
        self.worn[slot] = worn;
        if slot == COSTUMES {
            self.worn[REPLACED].fill(None);
        } else if REPLACED.contains(&slot) {
            self.worn[COSTUMES] = None;
        }
        true
    }
}

/// outfits.png (une ligne par article, une image par pose) et outfit_icons.png.
#[derive(Resource)]
pub struct OutfitArt {
    clothes: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
    icons: Handle<Image>,
    hero: Handle<Image>,
    hero_layout: Handle<TextureAtlasLayout>,
}

const FRAMES: usize = pose::COUNT;
/// Taille d'un vetement : le heros, plus la place d'un chapeau au-dessus et de
/// neuf queues derriere.
const CLOTH: UVec2 = UVec2::new(32, 24);
/// Largeur du heros sans sa queue, et d'un compagnon.
const HERO: f32 = 16.0;

impl FromWorld for OutfitArt {
    fn from_world(world: &mut World) -> Self {
        let mut layouts = world.resource_mut::<Assets<TextureAtlasLayout>>();
        let layout = layouts.add(TextureAtlasLayout::from_grid(
            CLOTH,
            FRAMES as u32,
            (COSTUME_ROW + 1) as u32,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        ));
        let hero_layout = layouts.add(TextureAtlasLayout::from_grid(
            hero::SIZE,
            FRAMES as u32,
            1,
            None,
            None,
        ));
        let assets = world.resource::<AssetServer>();
        Self {
            clothes: assets.load("outfits.png"),
            layout,
            icons: assets.load("outfit_icons.png"),
            hero: assets.load("hero.png"),
            hero_layout,
        }
    }
}

/// Le renard peut porter des vetements : on lui ajoute les calques.
#[derive(Component)]
pub struct Dressed;

/// Un calque, enfant du heros ; le nombre est l'emplacement.
#[derive(Component)]
struct Cloth(usize);

/// Un calque de l'apercu. `None` : le renard lui-meme.
#[derive(Component)]
struct Preview(Option<usize>);

/// L'onglet ouvert : un emplacement.
#[derive(Resource, Default)]
pub struct Tab(pub usize);

/// Le bouton d'un onglet, et son icone.
#[derive(Component)]
struct TabButton(usize);

/// Une case ; celles en trop sont cachees.
#[derive(Component)]
struct Cell(usize);

/// L'image et le prix d'une case ; ils changent avec l'onglet.
#[derive(Component)]
struct Icon(usize);
#[derive(Component)]
struct PriceTag(usize);
/// L'icone a gauche du prix.
#[derive(Component)]
struct PriceIcon(usize);

#[derive(Component)]
struct Wallet;

/// Le nom de l'article choisi, et ce qu'on peut en faire.
#[derive(Component)]
struct ArticleInfo;

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Wardrobe::load())
            .init_resource::<OutfitArt>()
            .init_resource::<Tab>()
            .add_observer(add_clothes)
            .add_systems(OnEnter(AppState::Shop), spawn_shop)
            .add_systems(
                Update,
                (choose_article, update_page, update_texts, update_preview)
                    .chain()
                    .run_if(in_state(AppState::Shop)),
            )
            // Apres les animations du heros, qui ont lieu pendant Update.
            .add_systems(PostUpdate, (update_clothes, update_dolls));
    }
}

/// Ordre d'affichage : le pelage sur le renard, le chapeau par-dessus tout.
fn depth(slot: usize) -> f32 {
    [0.4, 0.1, 0.2, 0.3, 0.05][slot]
}

fn add_clothes(hero: On<Add<Dressed>>, mut commands: Commands, art: Res<OutfitArt>) {
    commands.entity(hero.entity).with_children(|hero| {
        for slot in 0..PETS {
            let atlas = TextureAtlas {
                layout: art.layout.clone(),
                index: 0,
            };
            hero.spawn((
                Cloth(slot),
                Sprite {
                    custom_size: Some(CLOTH.as_vec2() * 2.0),
                    ..Sprite::from_atlas_image(art.clothes.clone(), atlas)
                },
                // Les pieds du vetement sur ceux du heros, dont l'image est
                // remontee d'une unite.
                Transform::from_xyz(0.0, 1.0 + (48.0 - TILE) / 2.0, depth(slot)),
                Visibility::Hidden,
            ));
        }
    });
}

/// Les vetements suivent l'image, le sens et la couleur du heros. Le loup a les
/// siens, une bande par article dans assets/wolf/ : seules celles qu'il porte
/// sont chargees, des qu'il les met.
#[allow(clippy::type_complexity)]
fn update_clothes(
    wardrobe: Res<Wardrobe>,
    art: Res<OutfitArt>,
    wolf_art: Option<Res<Art>>,
    assets: Res<AssetServer>,
    mut giant: Local<[Option<(usize, Handle<Image>)>; PETS]>,
    heroes: Query<
        (&Sprite, &Anchor, Option<&Acting>, Option<&Player>),
        (With<Dressed>, Without<Cloth>),
    >,
    mut clothes: Query<(
        &Cloth,
        &ChildOf,
        &mut Sprite,
        &mut Anchor,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    for (&Cloth(slot), parent, mut sprite, mut anchor, mut transform, mut visibility) in
        &mut clothes
    {
        let (Some(article), Ok((hero, hero_anchor, acting, player))) =
            (wardrobe.row(slot), heroes.get(parent.parent()))
        else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let frame = hero.texture_atlas.as_ref().map_or(0, |atlas| atlas.index);
        sprite.flip_x = hero.flip_x;
        sprite.color = hero.color;
        if player.is_some() && giant[slot].as_ref().is_none_or(|worn| worn.0 != article) {
            giant[slot] = Some((article, assets.load(format!("wolf/{article}.png"))));
        }
        if player.is_some_and(Player::looks_wolf)
            && let (Some((_, image)), Some(wolf)) = (&giant[slot], &wolf_art)
        {
            let atlas = TextureAtlas {
                layout: wolf.wolf.layout.clone(),
                index: frame,
            };
            (sprite.image, sprite.texture_atlas) = (image.clone(), Some(atlas));
            // Des calques de la meme taille que lui.
            sprite.custom_size = hero.custom_size;
            *anchor = *hero_anchor;
            transform.translation.y = 0.0;
            continue;
        }
        let atlas = TextureAtlas {
            layout: art.layout.clone(),
            index: article * FRAMES + frame,
        };
        (sprite.image, sprite.texture_atlas) = (art.clothes.clone(), Some(atlas));
        *anchor = Anchor::CENTER;
        // Ils s'etirent avec lui, sans quitter ses pieds.
        let size = CLOTH.as_vec2() * 2.0 * acting.map_or(Vec2::ONE, Acting::shape);
        sprite.custom_size = Some(size);
        transform.translation.y = size.y / 2.0 - FEET;
    }
}

/// Une couche de la tete du heros sur la barre d'avancement : la tete, ou ce
/// qu'il porte a cet emplacement.
#[derive(Component)]
pub struct Head(Option<usize>);

/// Le chapeau, le manteau et le pelage, dans SLOTS.
const HATS: usize = 0;
const COATS: usize = 1;
const FURS: usize = 4;
/// Pixels de l'image -> pixels de l'interface.
const HEAD_ZOOM: f32 = 3.0;
/// La tete dans progress_hero.png, et dans la case d'un vetement : tout ce qui
/// est au-dessus de l'echarpe, avec la place d'un chapeau.
const HEAD: Vec2 = Vec2::new(14.0, 9.0);
const HEAD_CLOTH: Vec2 = Vec2::new(16.0, 18.0);

/// Le morceau de outfits.png qui habille la tete, dans la premiere pose.
fn head_rect(article: usize) -> Rect {
    let cell = CLOTH.y as f32 + 2.0;
    let left = 1.0 + (CLOTH.x as f32 - HEAD_CLOTH.x) / 2.0;
    let min = Vec2::new(left, article as f32 * cell + 1.0);
    Rect::from_corners(min, min + HEAD_CLOTH)
}

/// La tete, centree sur son parent, puis son pelage et son chapeau.
pub fn spawn_head(parent: &mut ChildSpawnerCommands, head: Handle<Image>, art: &OutfitArt) {
    let layers = [
        (None, head, HEAD),
        (Some(FURS), art.clothes.clone(), HEAD_CLOTH),
        (Some(HATS), art.clothes.clone(), HEAD_CLOTH),
    ];
    for (slot, image, size) in layers {
        let size = size * HEAD_ZOOM;
        parent.spawn((
            Head(slot),
            ImageNode::new(image),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                left: Val::Px(-size.x / 2.0),
                // Le bas de toutes les couches est au meme endroit.
                bottom: Val::Px(-HEAD.y * HEAD_ZOOM / 2.0),
                display: if slot.is_some() {
                    Display::None
                } else {
                    Display::Flex
                },
                ..default()
            },
        ));
    }
}

/// La tete regarde du meme cote que le heros, avec sa tenue.
pub fn update_head(
    wardrobe: Res<Wardrobe>,
    hero: Single<&Player>,
    mut layers: Query<(&Head, &mut ImageNode, &mut Node)>,
) {
    for (&Head(slot), mut image, mut node) in &mut layers {
        if image.flip_x != hero.facing_left {
            image.flip_x = hero.facing_left;
        }
        let Some(slot) = slot else {
            continue;
        };
        let article = wardrobe.row(slot);
        let rect = article.map(head_rect);
        if rect.is_some() && image.rect != rect {
            image.rect = rect;
        }
        let display = if article.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
}

/// Le heros en tenue dans un menu, les pieds au coin de son noeud.
#[derive(Component, Default)]
pub struct Doll {
    /// Voir `pose`.
    pub image: usize,
    pub left: bool,
}

/// Une de ses couches : lui, ou ce qu'il porte a cet emplacement.
#[derive(Component)]
struct DollLayer(Option<usize>);

pub fn spawn_doll(parent: &mut ChildSpawnerCommands, art: &OutfitArt, zoom: f32) {
    // Dans l'ordre de `depth`.
    for slot in [None, Some(FURS), Some(1), Some(2), Some(3), Some(HATS)] {
        let (image, layout, size) = match slot {
            None => (&art.hero, &art.hero_layout, hero::SIZE.as_vec2()),
            Some(_) => (&art.clothes, &art.layout, CLOTH.as_vec2()),
        };
        let size = size * zoom;
        parent.spawn((
            DollLayer(slot),
            ImageNode::from_atlas_image(image.clone(), layout.clone().into()),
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

fn update_dolls(
    wardrobe: Res<Wardrobe>,
    dolls: Query<&Doll>,
    mut layers: Query<(&DollLayer, &ChildOf, &mut ImageNode, &mut Visibility)>,
) {
    for (&DollLayer(slot), parent, mut image, mut visibility) in &mut layers {
        let Ok(doll) = dolls.get(parent.parent()) else {
            continue;
        };
        let row = match slot {
            None => Some(0),
            Some(slot) => wardrobe.row(slot),
        };
        visibility.set_if_neq(if row.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        image.flip_x = doll.left;
        if let (Some(row), Some(atlas)) = (row, &mut image.texture_atlas) {
            atlas.index = row * FRAMES + doll.image;
        }
    }
}

/// Numeros des boutons : les cases, "Retour", puis les onglets.
const BACK: usize = COLUMNS;
const TABS: usize = BACK + 1;
/// Cases par ligne.
const ROW: usize = 4;

/// Deplacement au clavier : `cells` cases numerotees de 0, puis "Retour".
fn move_in_grid(index: usize, cells: usize, columns: usize, right: i32, down: i32) -> usize {
    let back = cells;
    let last = cells - 1;
    if index >= back {
        return match down {
            0 => back,
            1 => 0,
            _ => last,
        };
    }
    let index = index.saturating_add_signed(right as isize).min(last);
    match down {
        0 => index,
        1 if index + columns <= last => index + columns,
        // La derniere ligne peut etre plus courte.
        1 if index / columns < last / columns => last,
        1 => back,
        _ => index.checked_sub(columns).unwrap_or(back),
    }
}

/// Au clavier ou a la manette : le bouton choisi, et l'onglet a ouvrir.
/// `turn` : onglet precedent (-1) ou suivant (1), d'ou qu'on soit.
pub fn navigate(index: usize, tab: usize, right: i32, down: i32, turn: i32) -> (usize, usize) {
    let on_tabs = index >= TABS;
    let shift = turn + if on_tabs { right } else { 0 };
    if shift != 0 {
        let count = SLOTS.len() as i32;
        let open = (tab as i32 + shift).rem_euclid(count) as usize;
        let index = match index {
            _ if on_tabs => TABS + open,
            BACK => BACK,
            _ => index.min(cells(open) - 1),
        };
        return (index, open);
    }
    let index = match (on_tabs, down) {
        (true, 1) => 0,
        (true, -1) => BACK,
        (true, _) => index,
        // Les onglets sont entre "Retour" et la premiere ligne.
        (false, -1) if index < ROW => TABS + tab,
        (false, 1) if index == BACK => TABS + tab,
        (false, _) if (right, down) == (0, 0) => index,
        (false, _) => match move_in_grid(index, cells(tab), ROW, right, down) {
            cell if cell < cells(tab) => cell,
            _ => BACK,
        },
    };
    (index, tab)
}

const CELL: Vec2 = Vec2::new(132.0, 112.0);
const TAB: Vec2 = Vec2::new(144.0, 48.0);
const INK: Color = Color::srgb(0.14, 0.10, 0.16);
const GOLD: Color = Color::srgb(1.0, 0.80, 0.25);
/// L'apercu agrandit le renard 8 fois.
const ZOOM: f32 = 8.0;

fn spawn_shop(mut commands: Commands, ui: Res<UiArt>, outfits: Res<OutfitArt>, art: Res<Art>) {
    spawn_screen(
        &mut commands,
        &ui,
        AppState::Shop,
        ui.title_shop.image(),
        |panel| {
            panel
                .spawn(Node {
                    column_gap: Val::Px(4.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|tabs| {
                    tabs.spawn((
                        ShownWithPad(true),
                        Node::default(),
                        children![pad_icon(&ui, icon_index(GamepadButton::LeftTrigger))],
                    ));
                    for (slot, (french, english)) in SLOTS.into_iter().enumerate() {
                        add_tab(tabs, &ui, slot, tr(french, english));
                    }
                    tabs.spawn((
                        ShownWithPad(true),
                        Node::default(),
                        children![pad_icon(&ui, icon_index(GamepadButton::RightTrigger))],
                    ));
                });
            panel
                .spawn(Node {
                    column_gap: Val::Px(32.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        row_gap: Val::Px(8.0),
                        // La meme place, meme avec un seul article.
                        width: Val::Px(ROW as f32 * (CELL.x + 8.0) - 8.0),
                        height: Val::Px((COLUMNS / ROW) as f32 * (CELL.y + 8.0) - 8.0),
                        ..default()
                    })
                    .with_children(|grid| {
                        for line in 0..COLUMNS / ROW {
                            grid.spawn(Node {
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|cells| {
                                for column in 0..ROW {
                                    add_cell(cells, &ui, &outfits, line * ROW + column);
                                }
                            });
                        }
                    });
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(16.0),
                        ..default()
                    })
                    .with_children(|side| {
                        add_preview(side, &outfits, &art);
                        side.spawn(Node {
                            column_gap: Val::Px(8.0),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|purse| {
                            purse.spawn((
                                ImageNode::new(ui.coin.clone()),
                                Node {
                                    height: Val::Px(28.0),
                                    ..default()
                                },
                            ));
                            purse.spawn((Wallet, label("", MEDIUM, GOLD)));
                        });
                    });
                });
            panel.spawn((ArticleInfo, label(" ", MEDIUM, Color::WHITE)));
            add_back(panel, &ui, BACK, BUTTON);
        },
    );
}

fn add_tab(tabs: &mut ChildSpawnerCommands, ui: &UiArt, slot: usize, name: &str) {
    let action = Action::ShopTab(slot);
    tabs.spawn((TabButton(slot), button(ui, TABS + slot, action, TAB)))
        .with_children(|tab| {
            tab.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(4.0),
                ..default()
            })
            .insert(Pickable::IGNORE)
            .with_children(|row| {
                let icon = icon_image(ui, TAB_ICONS + slot, 24.0);
                row.spawn((TabButton(slot), icon, Pickable::IGNORE));
                row.spawn((label(name, MEDIUM, INK), Pickable::IGNORE));
            });
        })
        .observe(
            move |_: On<PointerClick>,
                  mut hovered: MessageWriter<Hovered>,
                  mut actions: MessageWriter<Action>| {
                hovered.write(Hovered(TABS + slot));
                actions.write(action);
            },
        );
}

fn add_cell(line: &mut ChildSpawnerCommands, ui: &UiArt, art: &OutfitArt, index: usize) {
    let action = Action::Article(index);
    line.spawn((Cell(index), button(ui, index, action, CELL)))
        .insert(children![(
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(4.0),
                ..default()
            },
            Pickable::IGNORE,
            children![
                (
                    Icon(index),
                    ImageNode::new(art.icons.clone()),
                    Node {
                        width: Val::Px(64.0),
                        height: Val::Px(64.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ),
                (
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(4.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![
                        (
                            PriceIcon(index),
                            icon_image(ui, COIN, 24.0),
                            Pickable::IGNORE,
                        ),
                        (PriceTag(index), label("", SMALL, INK), Pickable::IGNORE),
                    ],
                ),
            ],
        )])
        .observe(
            move |_: On<PointerOver>, mut hovered: MessageWriter<Hovered>| {
                hovered.write(Hovered(index));
            },
        )
        .observe(
            move |_: On<PointerClick>, mut actions: MessageWriter<Action>| {
                actions.write(action);
            },
        );
}

/// Largeur de l'apercu : le compagnon, puis le renard.
const STAGE: f32 = 244.0;
/// Avec les neuf queues, chacun s'ecarte : le compagnon, puis le renard.
const APART: (f32, f32) = (-16.0, 62.0);

fn has_tails(article: usize) -> bool {
    ARTICLES[article].id == "nine_tails"
}

/// La place d'un calque de l'apercu.
fn preview_left(layer: Option<usize>, apart: bool) -> f32 {
    let hero = HERO * ZOOM;
    let (middle, shift) = if layer == Some(PETS) {
        (hero / 2.0, APART.0)
    } else {
        (STAGE - hero / 2.0, APART.1)
    };
    let width = match layer {
        None => hero::SIZE.x as f32 * ZOOM,
        Some(PETS) => hero,
        Some(_) => CLOTH.x as f32 * ZOOM,
    };
    middle - width / 2.0 + if apart { shift } else { 0.0 }
}

fn add_preview(parent: &mut ChildSpawnerCommands, outfits: &OutfitArt, art: &Art) {
    let size = CLOTH.as_vec2() * ZOOM;
    let hero = HERO * ZOOM;
    parent
        .spawn(Node {
            width: Val::Px(STAGE),
            height: Val::Px(size.y),
            ..default()
        })
        .with_children(|stack| {
            // Du fond vers l'avant : renard, pelage, manteau, bottes, echarpe,
            // chapeau, compagnon.
            for layer in [
                None,
                Some(4),
                Some(1),
                Some(2),
                Some(3),
                Some(0),
                Some(PETS),
            ] {
                let (image, layout, width, height) = match layer {
                    None => {
                        let width = hero::SIZE.x as f32 * ZOOM;
                        (&outfits.hero, &outfits.hero_layout, width, hero)
                    }
                    Some(PETS) => (&art.pets.image, &art.pets.layout, hero, hero),
                    Some(_) => (&outfits.clothes, &outfits.layout, size.x, size.y),
                };
                let atlas = TextureAtlas {
                    layout: layout.clone(),
                    index: 0,
                };
                stack.spawn((
                    Preview(layer),
                    ImageNode::from_atlas_image(image.clone(), atlas),
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(0.0),
                        left: Val::Px(preview_left(layer, false)),
                        width: Val::Px(width),
                        height: Val::Px(height),
                        ..default()
                    },
                ));
            }
        });
}

/// Les images de l'onglet ouvert ; les autres onglets sont assombris.
fn update_page(
    tab: Res<Tab>,
    outfits: Res<OutfitArt>,
    art: Res<Art>,
    mut icons: Query<(&Icon, &mut ImageNode)>,
    mut tabs: Query<(&TabButton, &mut ImageNode), Without<Icon>>,
    mut places: Query<(&Cell, &mut Node)>,
) {
    for (&Cell(column), mut node) in &mut places {
        let display = if column < cells(tab.0) {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (&Icon(column), mut image) in &mut icons {
        // Une marge d'un pixel entoure chaque image.
        let (sheet, corner) = if tab.0 == PETS {
            {
                let x = pet::PORTRAIT as f32 * 18.0 + 1.0;
                (&art.pets.image, Vec2::new(x, column as f32 * 18.0 + 1.0))
            }
        } else {
            let index = if tab.0 == COSTUMES {
                COSTUME_ROW
            } else {
                tab.0 * COLUMNS + column
            };
            (&outfits.icons, Vec2::new(index as f32 * 18.0 + 1.0, 1.0))
        };
        let rect = Some(Rect::from_corners(corner, corner + 16.0));
        if image.rect != rect || image.image != *sheet {
            image.rect = rect;
            image.image = sheet.clone();
        }
    }
    for (&TabButton(slot), mut image) in &mut tabs {
        let color = if slot == tab.0 {
            Color::WHITE
        } else {
            Color::srgb(0.62, 0.58, 0.66)
        };
        if image.color != color {
            image.color = color;
        }
    }
}

fn choose_article(
    mut actions: MessageReader<Action>,
    mut wardrobe: ResMut<Wardrobe>,
    medals: Res<Medals>,
    mut tab: ResMut<Tab>,
    mut sfx: MessageWriter<Sfx>,
) {
    for action in actions.read() {
        let index = match *action {
            Action::Article(column) => tab.0 * COLUMNS + column,
            Action::ShopTab(open) => {
                tab.0 = open;
                continue;
            }
            _ => continue,
        };
        let new = !wardrobe.owns(index);
        if index == COSTUME && new && medals.total() < medal::ALL {
            continue;
        }
        if wardrobe.choose(index) {
            wardrobe.store();
            if new {
                sfx.write(Sfx::Coin);
            }
        }
    }
}

/// L'article de la case choisie, s'il y en a une.
fn chosen(selection: &Selection, tab: &Tab) -> Option<usize> {
    (selection.index < cells(tab.0)).then(|| tab.0 * COLUMNS + selection.index)
}

fn article_info(wardrobe: &Wardrobe, medals: usize, index: Option<usize>) -> String {
    let Some(index) = index else {
        return " ".into(); // garde la hauteur de la ligne
    };
    let Article { names, price, .. } = &ARTICLES[index];
    let name = tr(names.0, names.1);
    let pet = index / COLUMNS == PETS;
    if wardrobe.wears(index) && pet {
        format!(
            "{name}{}",
            tr(" : valide pour le laisser", ": confirm to leave it home")
        )
    } else if wardrobe.owns(index) && pet {
        format!(
            "{name}{}",
            tr(" : valide pour l'emmener", ": confirm to take it along")
        )
    } else if wardrobe.wears(index) {
        format!(
            "{name}{}",
            tr(" : valide pour l'enlever", ": confirm to take it off")
        )
    } else if wardrobe.owns(index) {
        format!(
            "{name}{}",
            tr(" : valide pour le mettre", ": confirm to wear it")
        )
    } else if index == COSTUME && medals < medal::ALL {
        let all = medal::ALL;
        tr(
            format!("{name} : trouve les {all} grosses pièces des niveaux"),
            format!("{name}: find all {all} big coins in the levels"),
        )
    } else if index == COSTUME {
        format!("{name}{}", tr(" : elle est à toi !", ": it's yours!"))
    } else if wardrobe.coins >= *price {
        format!(
            "{name}{}",
            tr(" : valide pour acheter", ": confirm to buy it")
        )
    } else {
        let missing = price - wardrobe.coins;
        tr(
            format!("{name} : il manque {missing} pièces"),
            format!("{name}: {missing} more coins needed"),
        )
    }
}

/// Porte, achete, offert, ou encore a payer.
fn price_icon(wardrobe: &Wardrobe, medals: usize, index: usize) -> usize {
    if wardrobe.wears(index) {
        editor::CHECK
    } else if wardrobe.owns(index) {
        editor::BAG
    } else if index == COSTUME && medals >= medal::ALL {
        GIFT
    } else {
        COIN
    }
}

#[allow(clippy::too_many_arguments)]
fn update_texts(
    wardrobe: Res<Wardrobe>,
    medals: Res<Medals>,
    selection: Res<Selection>,
    tab: Res<Tab>,
    mut tags: Query<(&PriceTag, &mut Text, &mut TextColor)>,
    mut icons: Query<(&PriceIcon, &mut ImageNode)>,
    mut wallet: Single<&mut Text, (With<Wallet>, Without<PriceTag>)>,
    mut info: Single<&mut Text, (With<ArticleInfo>, Without<PriceTag>, Without<Wallet>)>,
) {
    for (&PriceTag(column), mut text, mut color) in &mut tags {
        if column >= cells(tab.0) {
            continue;
        }
        let index = tab.0 * COLUMNS + column;
        let price = ARTICLES[index].price;
        let (wanted, tint) = if wardrobe.wears(index) {
            let text = if tab.0 == PETS {
                tr("Avec toi", "With you")
            } else {
                tr("Équipé", "Worn")
            };
            (text.into(), Color::srgb(0.05, 0.42, 0.20))
        } else if wardrobe.owns(index) {
            (tr("À toi", "Owned").into(), Color::srgb(0.10, 0.30, 0.60))
        } else if index == COSTUME && medals.total() < medal::ALL {
            let text = format!("{} / {}", medals.total(), medal::ALL);
            (text, Color::srgb(0.75, 0.12, 0.12))
        } else if index == COSTUME {
            (
                tr("Cadeau !", "Gift!").into(),
                Color::srgb(0.05, 0.42, 0.20),
            )
        } else if wardrobe.coins >= price {
            (price.to_string(), INK)
        } else {
            (price.to_string(), Color::srgb(0.75, 0.12, 0.12))
        };
        text.set_if_neq(Text(wanted));
        color.set_if_neq(TextColor(tint));
    }
    for (&PriceIcon(column), mut image) in &mut icons {
        if column >= cells(tab.0) {
            continue;
        }
        let wanted = price_icon(&wardrobe, medals.total(), tab.0 * COLUMNS + column);
        if image.texture_atlas.as_ref().map(|atlas| atlas.index) != Some(wanted)
            && let Some(atlas) = &mut image.texture_atlas
        {
            atlas.index = wanted;
        }
    }
    wallet.set_if_neq(Text(wardrobe.coins.to_string()));
    info.set_if_neq(Text(article_info(
        &wardrobe,
        medals.total(),
        chosen(&selection, &tab),
    )));
}

/// Comme `Wardrobe::row`, avec l'article a l'essai.
fn tried_row(wardrobe: &Wardrobe, tried: Option<usize>, slot: usize) -> Option<usize> {
    match tried.map(|index| (index, index / COLUMNS)) {
        Some((_, COSTUMES)) if slot == HATS => Some(COSTUME_ROW),
        Some((_, COSTUMES)) if REPLACED.contains(&slot) => None,
        Some((index, at)) if at == slot => Some(index),
        // Un vetement a l'essai enleve la tenue d'un seul tenant.
        Some((_, at)) if REPLACED.contains(&at) => wardrobe.worn(slot),
        _ => wardrobe.row(slot),
    }
}

/// Le renard court, avec sa tenue et l'article choisi a l'essai.
fn update_preview(
    time: Res<Time>,
    wardrobe: Res<Wardrobe>,
    selection: Res<Selection>,
    tab: Res<Tab>,
    mut layers: Query<(&Preview, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    let clock = time.elapsed_secs();
    let frame = pose::RUN + (clock * 16.0) as usize % pose::RUN_FRAMES;
    let tried = chosen(&selection, &tab);
    let row = |slot| tried_row(&wardrobe, tried, slot);
    let apart = row(PETS).is_some() && row(COATS).is_some_and(has_tails);
    for (&Preview(layer), mut image, mut node, mut visibility) in &mut layers {
        let row = match layer {
            None => Some(0),
            Some(slot) => row(slot),
        };
        let left = Val::Px(preview_left(layer, apart));
        if node.left != left {
            node.left = left;
        }
        visibility.set_if_neq(if row.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let (Some(row), Some(atlas)) = (row, &mut image.texture_atlas) {
            atlas.index = if layer == Some(PETS) {
                let kind = row - PETS * COLUMNS;
                // Les images du jeu sont deux fois plus grandes que les pixels.
                node.bottom = Val::Px(pet::height(kind, clock) * ZOOM / 2.0);
                pet::walk(kind, clock)
            } else {
                row * FRAMES + frame
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les neuf queues et le compagnon ne se touchent pas dans l'apercu.
    #[test]
    fn the_preview_keeps_the_pet_off_the_tails() {
        let tails = preview_left(Some(COATS), true);
        let pet = preview_left(Some(PETS), true) + HERO * ZOOM;
        assert!(pet < tails, "{pet} {tails}");
        assert_eq!((0..COSTUME).filter(|&index| has_tails(index)).count(), 1);
    }

    #[test]
    fn grid_navigation() {
        // 0 1 2 3 4 / 5 6 7 / Retour (8)
        let go = |index, right, down| move_in_grid(index, 8, 5, right, down);
        assert_eq!([go(0, 1, 0), go(0, -1, 0), go(7, 1, 0)], [1, 0, 7]);
        assert_eq!([go(1, 0, 1), go(4, 0, 1), go(6, 0, 1)], [6, 7, 8]);
        assert_eq!([go(6, 0, -1), go(2, 0, -1)], [1, 8]);
        assert_eq!([go(8, 0, -1), go(8, 0, 1), go(8, 1, 0)], [7, 0, 8]);
        // Un seul niveau debloque.
        assert_eq!(move_in_grid(0, 1, 5, 0, 1), 1);
        assert_eq!(move_in_grid(1, 1, 5, 0, -1), 0);
    }

    #[test]
    fn buying_and_wearing() {
        let mut wardrobe = Wardrobe {
            coins: 45,
            ..default()
        };
        assert!(!wardrobe.choose(2 + 2), "la couronne est trop chere");
        assert_eq!((wardrobe.coins, wardrobe.worn(0)), (45, None));
        assert!(wardrobe.choose(0)); // achete et mis
        assert_eq!((wardrobe.coins, wardrobe.worn(0)), (30, Some(0)));
        assert!(wardrobe.choose(1)); // remplace le premier chapeau
        assert_eq!((wardrobe.coins, wardrobe.worn(0)), (5, Some(1)));
        assert!(wardrobe.choose(0)); // deja a nous : gratuit
        assert_eq!((wardrobe.coins, wardrobe.worn(0)), (5, Some(0)));
        assert!(wardrobe.choose(0)); // enleve
        assert_eq!((wardrobe.coins, wardrobe.worn(0)), (5, None));
        assert!(wardrobe.owns(0) && wardrobe.owns(1));
    }

    /// Les sauvegardes d'avant les pelages gardent leur tenue.
    #[test]
    fn old_wardrobes_are_kept() {
        let text =
            r#"{"coins": 90, "owned": ["cap", "vest"], "worn": ["cap", "vest", null, null]}"#;
        let mut wardrobe: Wardrobe = serde_json::from_str(text).unwrap();
        assert_eq!(wardrobe.worn(0), Some(0));
        assert_eq!(wardrobe.worn(1), Some(COLUMNS));
        assert_eq!(wardrobe.worn(4), None);
        assert!(wardrobe.choose(4 * COLUMNS));
        assert_eq!(wardrobe.worn(4), Some(4 * COLUMNS));
        assert_eq!((wardrobe.coins, wardrobe.worn(0)), (10, Some(0)));
    }

    #[test]
    fn pets_are_not_clothes() {
        let mut wardrobe = Wardrobe {
            coins: 60,
            ..default()
        };
        assert_eq!(wardrobe.pet(), None);
        assert!(wardrobe.choose(PETS * COLUMNS + 1));
        assert_eq!((wardrobe.pet(), wardrobe.outfit()), (Some(1), 0));
        // Laisse a la maison, il est toujours a nous.
        assert!(wardrobe.choose(PETS * COLUMNS + 1));
        assert_eq!((wardrobe.pet(), wardrobe.pets()), (None, 1));
    }

    /// Elle remplace les vetements, mais garde le pelage et le compagnon.
    #[test]
    fn the_costume_replaces_the_clothes() {
        let mut wardrobe = Wardrobe {
            coins: 1000,
            ..default()
        };
        let (fur, pet) = (FURS * COLUMNS, PETS * COLUMNS);
        for index in [0, COLUMNS, 2 * COLUMNS, 3 * COLUMNS, fur, pet] {
            assert!(wardrobe.choose(index));
        }
        let rows = |wardrobe: &Wardrobe| [0, 1, 2, 3, 4].map(|slot| wardrobe.row(slot));
        let king = [Some(COSTUME_ROW), None, None, None, Some(fur)];
        assert_eq!(
            [0, 1, 2, 3, 4].map(|slot| tried_row(&wardrobe, Some(COSTUME), slot)),
            king
        );
        assert!(wardrobe.choose(COSTUME));
        assert_eq!(rows(&wardrobe), king);
        assert_eq!(wardrobe.pet(), Some(0));
        // Un manteau a l'essai, puis mis : la tenue s'enleve.
        assert_eq!(tried_row(&wardrobe, Some(COLUMNS), HATS), None);
        assert!(wardrobe.choose(COLUMNS));
        assert_eq!(
            rows(&wardrobe),
            [None, Some(COLUMNS), None, None, Some(fur)]
        );
        assert_eq!(wardrobe.pets(), 1);
    }

    #[test]
    fn moving_between_tabs_and_cells() {
        let tabs = |tab| TABS + tab;
        assert_eq!(navigate(2, 3, 0, 0, 0), (2, 3));
        assert_eq!(navigate(2, 3, 0, -1, 0), (tabs(3), 3)); // monte aux onglets
        assert_eq!(navigate(tabs(3), 3, 1, 0, 0), (tabs(4), 4));
        assert_eq!(navigate(tabs(0), 0, -1, 0, 0), (tabs(COSTUMES), COSTUMES));
        assert_eq!(navigate(tabs(4), 4, 0, 1, 0), (0, 4));
        assert_eq!(navigate(1, 0, 0, 1, 0), (1 + ROW, 0));
        assert_eq!(navigate(1 + ROW, 0, 0, 1, 0), (BACK, 0));
        assert_eq!(navigate(6, 0, 0, 0, 1), (6, 1)); // L1 et R1, ou Tab
        // Un seul article dans le dernier onglet.
        assert_eq!(navigate(6, PETS, 0, 0, 1), (0, COSTUMES));
        assert_eq!(navigate(BACK, PETS, 0, 0, 1), (BACK, COSTUMES));
        assert_eq!(navigate(0, COSTUMES, 1, 0, 0), (0, COSTUMES));
        assert_eq!(navigate(0, COSTUMES, 0, 1, 0), (BACK, COSTUMES));
        assert_eq!(navigate(BACK, COSTUMES, 0, -1, 0), (0, COSTUMES));
    }

    #[test]
    fn icons_follow_the_wardrobe() {
        // Apres elles, il y a celle de la hauteur.
        assert_eq!(GIFT + 1, editor::TALL);
        let mut wardrobe = Wardrobe::default();
        wardrobe.earn(1000);
        assert_eq!(price_icon(&wardrobe, 0, 0), COIN);
        assert!(wardrobe.choose(0));
        assert_eq!(price_icon(&wardrobe, 0, 0), editor::CHECK);
        assert!(wardrobe.choose(0));
        assert_eq!(price_icon(&wardrobe, 0, 0), editor::BAG);
        assert_eq!(price_icon(&wardrobe, 0, COSTUME), COIN);
        assert_eq!(price_icon(&wardrobe, medal::ALL, COSTUME), GIFT);
    }

    #[test]
    fn ids_are_unique() {
        let ids: BTreeSet<_> = ARTICLES.iter().map(|article| article.id).collect();
        assert_eq!(ids.len(), ARTICLES.len());
    }
}
