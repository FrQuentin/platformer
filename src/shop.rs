//! La boutique : on y depense ses pieces pour habiller le renard. Les
//! vetements sont des calques poses sur chaque image du heros ; ils ne
//! changent rien a la physique. On y trouve aussi les compagnons (voir pet.rs).

use std::collections::BTreeSet;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    art::Art,
    difficulty::{Difficulty, FACES},
    disk,
    editor::{self, icon_image},
    gamepad::{ShownWithPad, icon_index, pad_icon},
    hero::{self, Acting, FEET, pose},
    lang::tr,
    level::{Levels, SECRET, SECRETS},
    medal::{self, Medals},
    menu::{Action, AppState, BUTTON, Hovered, Selection, add_back},
    pet,
    player::Player,
    players::{self, path_of},
    save::{Save, write_json},
    sound::Sfx,
    times::BestTimes,
    ui::{MEDIUM, SMALL, UiArt, button, label},
};

mod clothes;
mod stall;

use clothes::{CLOTH, LAYERS, add_clothes, update_clothes, update_dolls, whole};
pub use clothes::{Doll, Dressed, Outfit, OutfitArt, spawn_doll, spawn_head, update_head};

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
/// Un onglet par emplacement ; memes noms que generate_wardrobe.py. Un nouvel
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
/// Le chapeau, le manteau, les bottes et le pelage, dans SLOTS.
const HATS: usize = 0;
const COATS: usize = 1;
const BOOTS: usize = 2;
const FURS: usize = 4;
/// Les emplacements d'avant sont des vetements.
const PETS: usize = 5;
/// Des tenues d'un seul tenant : l'une est offerte avec toutes les grosses
/// pieces, l'autre a la fin du monde secret.
const COSTUMES: usize = 6;
const COSTUME: usize = COSTUMES * COLUMNS;
const GUARDIAN: usize = COSTUME + 1;
/// Elle remplace le chapeau, le manteau, les bottes et l'echarpe.
const REPLACED: std::ops::Range<usize> = 0..FURS;
const ARTICLES: [Article; GUARDIAN + 1] = [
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
    article(
        "star_guardian",
        "Gardien des étoiles",
        "Guardian of the stars",
        0,
    ),
];

/// Nombre d'articles d'un onglet.
fn cells(slot: usize) -> usize {
    if slot == COSTUMES { 2 } else { COLUMNS }
}

/// Ce qui offre les tenues d'un seul tenant : combien on en a, et combien il en
/// faut. Rien pour les autres articles.
fn feat(index: usize, medals: &Medals, best: &BestTimes) -> Option<(usize, usize)> {
    let secrets = (SECRET + 1..=SECRET + SECRETS).filter(|&level| best.is_finished(level));
    match index {
        COSTUME => Some((medals.total(), medal::ALL)),
        GUARDIAN => Some((secrets.count(), SECRETS)),
        _ => None,
    }
}

fn is_locked(feat: Option<(usize, usize)>) -> bool {
    feat.is_some_and(|(done, all)| done < all)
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
        Self::load_of(players::current())
    }

    pub fn load_of(player: usize) -> Self {
        // Premiere visite : on compte les pieces de la partie en cours.
        disk::read(&path_of(player, FILE)).unwrap_or_else(|| Self {
            coins: Save::load_of(player, &Levels::load()).map_or(0, |save| save.coins),
            ..default()
        })
    }

    pub fn store(&self) {
        if let Err(error) = write_json(FILE, self) {
            warn!("Impossible d'enregistrer la garde-robe : {error}");
        }
    }

    pub fn earn(&mut self, coins: u32) {
        self.coins = self.coins.saturating_add(coins);
        self.store();
    }

    /// Tout est achete, sans rien payer ni changer de tenue.
    pub fn own_all(&mut self) {
        self.owned = ARTICLES.iter().map(|article| article.id.into()).collect();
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
    fn shown(&self, slot: usize) -> Option<usize> {
        if slot == HATS
            && let Some(costume) = self.worn(COSTUMES)
        {
            return Some(costume);
        }
        self.worn(slot)
    }

    /// Ce qu'il porte, pour l'ecran de l'autre joueur.
    #[cfg(any(feature = "steam", test))]
    pub fn look(&self) -> Vec<Option<String>> {
        self.worn.clone()
    }

    /// Un ami, avec sa tenue. S'il a la meme que nous, on le reconnait a son
    /// pelage. Un article inconnu ne se voit pas.
    #[cfg(any(feature = "steam", test))]
    pub fn of_a_friend_in(&self, look: &[Option<String>]) -> Self {
        let friend = Self {
            worn: look.iter().take(SLOTS.len()).cloned().collect(),
            ..default()
        };
        let same = (0..PETS)
            .chain([COSTUMES])
            .all(|slot| friend.worn(slot) == self.worn(slot));
        if same { self.of_a_friend() } else { friend }
    }

    #[cfg(any(feature = "steam", test))]
    fn of_a_friend(&self) -> Self {
        let polar = FURS * COLUMNS;
        let fur = if self.wears(polar) { polar + 1 } else { polar };
        let mut worn = vec![None; SLOTS.len()];
        worn[FURS] = Some(ARTICLES[fur].id.into());
        Self { worn, ..default() }
    }

    /// Nombre d'articles achetes dans cet onglet.
    fn owned_in(&self, slot: usize) -> usize {
        (0..cells(slot))
            .filter(|column| self.owns(slot * COLUMNS + column))
            .count()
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

    /// Plus large que le renard : les neuf queues, ou une tenue et ses etoiles.
    pub fn is_wide(&self) -> bool {
        self.has_tails() || self.worn(COSTUMES).is_some()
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

/// Largeur du heros sans sa queue, et celle d'un compagnon.
const HERO: f32 = 24.0;
const PET: f32 = 16.0;

/// L'onglet ouvert : un emplacement.
#[derive(Resource, Default)]
pub struct Tab(pub usize);

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Wardrobe::load())
            .init_resource::<OutfitArt>()
            .init_resource::<Tab>()
            .add_observer(add_clothes)
            .add_message::<Deal>()
            .add_plugins(stall::StallPlugin)
            .add_systems(
                Update,
                choose_article
                    .before(stall::Shown)
                    .run_if(in_state(AppState::Shop)),
            )
            // Apres les animations du heros, qui ont lieu pendant Update.
            .add_systems(PostUpdate, (update_clothes, update_dolls));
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

/// Combien de compagnons se vendent.
#[cfg(test)]
pub fn pet_count() -> usize {
    cells(PETS)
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

/// L'apercu agrandit les pixels 6 fois.
const ZOOM: f32 = 6.0;
/// Largeur de l'apercu : le compagnon, puis le renard.
const STAGE: f32 = 244.0;
/// Avec les neuf queues, chacun s'ecarte : le compagnon, puis le renard.
const APART: (f32, f32) = (-16.0, 62.0);

fn has_tails(article: usize) -> bool {
    ARTICLES[article].id == "nine_tails"
}

/// La place d'un calque de l'apercu.
fn preview_left(layer: Option<usize>, apart: bool) -> f32 {
    let (middle, shift) = if layer == Some(PETS) {
        (PET * ZOOM / 2.0, APART.0)
    } else {
        (STAGE - HERO * ZOOM / 2.0, APART.1)
    };
    let width = match layer {
        None => hero::SIZE.x as f32 * ZOOM,
        Some(PETS) => PET * ZOOM,
        Some(_) => CLOTH.x as f32 * ZOOM,
    };
    middle - width / 2.0 + if apart { shift } else { 0.0 }
}

/// Ce qui vient de se passer : l'echoppe le montre.
#[derive(Message, Clone, Copy, PartialEq)]
enum Deal {
    Bought,
    /// Mis ou enleve.
    Changed,
    /// Il manque des pieces.
    Refused,
}

fn choose_article(
    mut actions: MessageReader<Action>,
    mut wardrobe: ResMut<Wardrobe>,
    (medals, best): (Res<Medals>, Res<BestTimes>),
    mut tab: ResMut<Tab>,
    mut deals: MessageWriter<Deal>,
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
        if new && is_locked(feat(index, &medals, &best)) {
            deals.write(Deal::Refused);
            continue;
        }
        if wardrobe.choose(index) {
            wardrobe.store();
            if new {
                sfx.write(Sfx::Coin);
                deals.write(Deal::Bought);
            } else {
                deals.write(Deal::Changed);
            }
        } else {
            deals.write(Deal::Refused);
        }
    }
}

/// L'article de la case choisie, s'il y en a une.
fn chosen(selection: &Selection, tab: &Tab) -> Option<usize> {
    (selection.index < cells(tab.0)).then(|| tab.0 * COLUMNS + selection.index)
}

/// Porte, achete, offert, ou encore a payer.
fn price_icon(wardrobe: &Wardrobe, feat: Option<(usize, usize)>, index: usize) -> usize {
    if wardrobe.wears(index) {
        editor::CHECK
    } else if wardrobe.owns(index) {
        editor::BAG
    } else if feat.is_some() && !is_locked(feat) {
        GIFT
    } else {
        COIN
    }
}

/// Comme `Wardrobe::shown`, avec l'article a l'essai.
fn tried_on(wardrobe: &Wardrobe, tried: Option<usize>, slot: usize) -> Option<usize> {
    match tried.map(|index| (index, index / COLUMNS)) {
        Some((index, COSTUMES)) if slot == HATS => Some(index),
        Some((_, COSTUMES)) if REPLACED.contains(&slot) => None,
        Some((index, at)) if at == slot => Some(index),
        // Un vetement a l'essai enleve la tenue d'un seul tenant.
        Some((_, at)) if REPLACED.contains(&at) => wardrobe.worn(slot),
        _ => wardrobe.shown(slot),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les neuf queues et le compagnon ne se touchent pas dans l'apercu.
    #[test]
    fn the_preview_keeps_the_pet_off_the_tails() {
        let tails = preview_left(Some(COATS), true);
        let pet = preview_left(Some(PETS), true) + PET * ZOOM;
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
    fn everything_can_be_owned() {
        let mut wardrobe = Wardrobe::default();
        wardrobe.own_all();
        assert!((0..ARTICLES.len()).all(|index| wardrobe.owns(index)));
        assert_eq!((wardrobe.coins, wardrobe.outfit()), (0, 0));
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
        let rows = |wardrobe: &Wardrobe| [0, 1, 2, 3, 4].map(|slot| wardrobe.shown(slot));
        let king = [Some(COSTUME), None, None, None, Some(fur)];
        assert_eq!(
            [0, 1, 2, 3, 4].map(|slot| tried_on(&wardrobe, Some(COSTUME), slot)),
            king
        );
        assert!(wardrobe.choose(COSTUME));
        assert_eq!(rows(&wardrobe), king);
        assert_eq!(wardrobe.pet(), Some(0));
        // L'autre tenue prend sa place.
        assert!(wardrobe.choose(GUARDIAN));
        assert_eq!(wardrobe.shown(HATS), Some(GUARDIAN));
        // Un manteau a l'essai, puis mis : la tenue s'enleve.
        assert_eq!(tried_on(&wardrobe, Some(COLUMNS), HATS), None);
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
        // Deux articles dans le dernier onglet.
        assert_eq!(navigate(6, PETS, 0, 0, 1), (1, COSTUMES));
        assert_eq!(navigate(BACK, PETS, 0, 0, 1), (BACK, COSTUMES));
        assert_eq!(navigate(0, COSTUMES, 1, 0, 0), (1, COSTUMES));
        assert_eq!(navigate(0, COSTUMES, 0, 1, 0), (BACK, COSTUMES));
        assert_eq!(navigate(BACK, COSTUMES, 0, -1, 0), (1, COSTUMES));
    }

    #[test]
    fn icons_follow_the_wardrobe() {
        // Apres elles, il y a celle de la hauteur.
        assert_eq!(GIFT + 1, editor::TALL);
        let mut wardrobe = Wardrobe {
            coins: 1000,
            ..default()
        };
        assert_eq!(price_icon(&wardrobe, None, 0), COIN);
        assert!(wardrobe.choose(0));
        assert_eq!(price_icon(&wardrobe, None, 0), editor::CHECK);
        assert!(wardrobe.choose(0));
        assert_eq!(price_icon(&wardrobe, None, 0), editor::BAG);
        // Les tenues de legende se gagnent.
        let (mut medals, mut best) = (Medals::default(), BestTimes::default());
        let icon = |index, medals: &Medals, best: &BestTimes| {
            price_icon(&wardrobe, feat(index, medals, best), index)
        };
        assert_eq!(icon(COSTUME, &medals, &best), COIN);
        for level in 1..=medal::ALL / 3 {
            medals.keep(level, [true; 3]);
        }
        assert_eq!(icon(COSTUME, &medals, &best), GIFT);
        for level in 1..=SECRETS {
            assert_eq!(icon(GUARDIAN, &medals, &best), COIN);
            best.finish(SECRET + level);
        }
        assert_eq!(icon(GUARDIAN, &medals, &best), GIFT);
    }

    #[test]
    fn ids_are_unique() {
        let ids: BTreeSet<_> = ARTICLES.iter().map(|article| article.id).collect();
        assert_eq!(ids.len(), ARTICLES.len());
    }
}
