//! La boutique : on y depense ses pieces pour habiller le renard. Les
//! vetements sont des calques poses sur chaque image du heros ; ils ne
//! changent rien a la physique.

use std::{collections::BTreeSet, fs};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    hero::pose,
    lang::tr,
    level::Levels,
    menu::{Action, AppState, Hovered, Selection, add_button, spawn_screen},
    physics::TILE,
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

/// Articles par emplacement, donc par ligne de la boutique.
pub const COLUMNS: usize = 8;
/// Une ligne par emplacement ; meme ordre que generate_outfits.py. Un nouvel
/// emplacement va a la fin : shop.json garde les tenues dans cet ordre.
const SLOTS: [(&str, &str); 5] = [
    ("Chapeaux", "Hats"),
    ("Manteaux", "Coats"),
    ("Bottes", "Boots"),
    ("Écharpes", "Scarves"),
    ("Pelages", "Furs"),
];
const ARTICLES: [Article; SLOTS.len() * COLUMNS] = [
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
];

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
        (slot * COLUMNS..(slot + 1) * COLUMNS).find(|&index| self.wears(index))
    }

    /// Nombre de vetements portes en meme temps.
    pub fn outfit(&self) -> usize {
        (0..SLOTS.len())
            .filter(|&slot| self.worn(slot).is_some())
            .count()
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
        self.worn[index / COLUMNS] = worn;
        true
    }
}

/// outfits.png (une ligne par article, une image par pose) et outfit_icons.png.
#[derive(Resource)]
struct OutfitArt {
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
/// Largeur du heros dans son image.
const HERO: f32 = 16.0;

impl FromWorld for OutfitArt {
    fn from_world(world: &mut World) -> Self {
        let mut layouts = world.resource_mut::<Assets<TextureAtlasLayout>>();
        let layout = layouts.add(TextureAtlasLayout::from_grid(
            CLOTH,
            FRAMES as u32,
            ARTICLES.len() as u32,
            Some(UVec2::splat(2)),
            Some(UVec2::splat(1)),
        ));
        let hero_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(16),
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

#[derive(Component)]
struct PriceTag(usize);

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
            .add_observer(add_clothes)
            .add_systems(OnEnter(AppState::Shop), spawn_shop)
            .add_systems(
                Update,
                (choose_article, update_texts, update_preview)
                    .chain()
                    .run_if(in_state(AppState::Shop)),
            )
            // Apres les animations du heros, qui ont lieu pendant Update.
            .add_systems(PostUpdate, update_clothes);
    }
}

/// Ordre d'affichage : le pelage sur le renard, le chapeau par-dessus tout.
fn depth(slot: usize) -> f32 {
    [0.4, 0.1, 0.2, 0.3, 0.05][slot]
}

fn add_clothes(hero: On<Add<Dressed>>, mut commands: Commands, art: Res<OutfitArt>) {
    commands.entity(hero.entity).with_children(|hero| {
        for slot in 0..SLOTS.len() {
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

/// Les vetements suivent l'image, le sens et la couleur du heros.
fn update_clothes(
    wardrobe: Res<Wardrobe>,
    heroes: Query<&Sprite, (With<Dressed>, Without<Cloth>)>,
    mut clothes: Query<(&Cloth, &ChildOf, &mut Sprite, &mut Visibility)>,
) {
    for (&Cloth(slot), parent, mut sprite, mut visibility) in &mut clothes {
        let (Some(article), Ok(hero)) = (wardrobe.worn(slot), heroes.get(parent.parent())) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let frame = hero.texture_atlas.as_ref().map_or(0, |atlas| atlas.index);
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = article * FRAMES + frame;
        }
        sprite.flip_x = hero.flip_x;
        sprite.color = hero.color;
    }
}

const CELL: Vec2 = Vec2::new(86.0, 66.0);
const INK: Color = Color::srgb(0.14, 0.10, 0.16);
const GOLD: Color = Color::srgb(1.0, 0.80, 0.25);
/// L'apercu agrandit le renard 8 fois.
const ZOOM: f32 = 8.0;

fn spawn_shop(mut commands: Commands, ui: Res<UiArt>, art: Res<OutfitArt>) {
    spawn_screen(
        &mut commands,
        &ui,
        AppState::Shop,
        ui.title_shop.image(),
        |panel| {
            panel
                .spawn(Node {
                    column_gap: Val::Px(32.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|grid| {
                        for (slot, (french, english)) in SLOTS.into_iter().enumerate() {
                            grid.spawn(Node {
                                column_gap: Val::Px(8.0),
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|line| {
                                line.spawn(Node {
                                    width: Val::Px(112.0),
                                    ..default()
                                })
                                .with_child(label(
                                    tr(french, english),
                                    MEDIUM,
                                    GOLD,
                                ));
                                for column in 0..COLUMNS {
                                    add_article(line, &ui, &art, slot * COLUMNS + column);
                                }
                            });
                        }
                    });
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(24.0),
                        ..default()
                    })
                    .with_children(|side| {
                        add_preview(side, &art);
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
            add_button(
                panel,
                &ui,
                ARTICLES.len(),
                tr("Retour", "Back"),
                Action::Home,
            );
        },
    );
}

fn add_article(line: &mut ChildSpawnerCommands, ui: &UiArt, art: &OutfitArt, index: usize) {
    let action = Action::Article(index);
    let left = index as f32 * 18.0 + 1.0;
    line.spawn(button(ui, index, action, CELL))
        .insert(children![(
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
            children![
                (
                    ImageNode {
                        rect: Some(Rect::new(left, 1.0, left + 16.0, 17.0)),
                        ..ImageNode::new(art.icons.clone())
                    },
                    Node {
                        width: Val::Px(36.0),
                        height: Val::Px(36.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ),
                (PriceTag(index), label("", SMALL, INK), Pickable::IGNORE),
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

fn add_preview(parent: &mut ChildSpawnerCommands, art: &OutfitArt) {
    let size = CLOTH.as_vec2() * ZOOM;
    let hero = HERO * ZOOM;
    parent
        .spawn(Node {
            width: Val::Px(hero + 80.0), // les queues depassent un peu
            height: Val::Px(size.y),
            ..default()
        })
        .with_children(|stack| {
            // Du fond vers l'avant : renard, pelage, manteau, bottes, echarpe,
            // chapeau.
            for layer in [None, Some(4), Some(1), Some(2), Some(3), Some(0)] {
                let (image, layout, width, height) = match layer {
                    None => (&art.hero, &art.hero_layout, hero, hero),
                    Some(_) => (&art.clothes, &art.layout, size.x, size.y),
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
                        left: Val::Px((hero + 80.0 - width) / 2.0),
                        width: Val::Px(width),
                        height: Val::Px(height),
                        ..default()
                    },
                ));
            }
        });
}

fn choose_article(
    mut actions: MessageReader<Action>,
    mut wardrobe: ResMut<Wardrobe>,
    mut sfx: MessageWriter<Sfx>,
) {
    for action in actions.read() {
        let &Action::Article(index) = action else {
            continue;
        };
        let new = !wardrobe.owns(index);
        if wardrobe.choose(index) {
            wardrobe.store();
            if new {
                sfx.write(Sfx::Coin);
            }
        }
    }
}

fn article_info(wardrobe: &Wardrobe, index: usize) -> String {
    let Some(Article { names, price, .. }) = ARTICLES.get(index) else {
        return " ".into(); // garde la hauteur de la ligne
    };
    let name = tr(names.0, names.1);
    if wardrobe.wears(index) {
        format!(
            "{name}{}",
            tr(" : valide pour l'enlever", ": confirm to take it off")
        )
    } else if wardrobe.owns(index) {
        format!(
            "{name}{}",
            tr(" : valide pour le mettre", ": confirm to wear it")
        )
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

fn update_texts(
    wardrobe: Res<Wardrobe>,
    selection: Res<Selection>,
    mut tags: Query<(&PriceTag, &mut Text, &mut TextColor)>,
    mut wallet: Single<&mut Text, (With<Wallet>, Without<PriceTag>)>,
    mut info: Single<&mut Text, (With<ArticleInfo>, Without<PriceTag>, Without<Wallet>)>,
) {
    for (&PriceTag(index), mut text, mut color) in &mut tags {
        let price = ARTICLES[index].price;
        let (wanted, tint) = if wardrobe.wears(index) {
            (tr("Équipé", "Worn").into(), Color::srgb(0.05, 0.42, 0.20))
        } else if wardrobe.owns(index) {
            (tr("À toi", "Owned").into(), Color::srgb(0.10, 0.30, 0.60))
        } else if wardrobe.coins >= price {
            (price.to_string(), INK)
        } else {
            (price.to_string(), Color::srgb(0.75, 0.12, 0.12))
        };
        text.set_if_neq(Text(wanted));
        color.set_if_neq(TextColor(tint));
    }
    wallet.set_if_neq(Text(wardrobe.coins.to_string()));
    info.set_if_neq(Text(article_info(&wardrobe, selection.index)));
}

/// Le renard court, avec sa tenue et l'article choisi a l'essai.
fn update_preview(
    time: Res<Time>,
    wardrobe: Res<Wardrobe>,
    selection: Res<Selection>,
    mut layers: Query<(&Preview, &mut ImageNode, &mut Visibility)>,
) {
    let frame = pose::RUN + (time.elapsed_secs() * 8.0) as usize % 4;
    let tried = Some(selection.index).filter(|&index| index < ARTICLES.len());
    for (&Preview(layer), mut image, mut visibility) in &mut layers {
        let row = match layer {
            None => Some(0),
            Some(slot) => tried
                .filter(|index| index / COLUMNS == slot)
                .or(wardrobe.worn(slot)),
        };
        visibility.set_if_neq(if row.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let (Some(row), Some(atlas)) = (row, &mut image.texture_atlas) {
            atlas.index = row * FRAMES + frame;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn ids_are_unique() {
        let ids: BTreeSet<_> = ARTICLES.iter().map(|article| article.id).collect();
        assert_eq!(ids.len(), ARTICLES.len());
    }
}
