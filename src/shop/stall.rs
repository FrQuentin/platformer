//! L'echoppe : les articles sont poses sur des etageres, et Kitsu les essaie
//! dans la cabine. Ses images viennent de generate_shop.py.

use super::*;
use crate::{
    gamepad::spawn_menu_bar,
    physics::step,
    results::{CREAM, Clock, GOLD, How, SCREEN, add_ribbon, at, enter, overshoot, play, sized},
    ui::{BIG, MenuButton, framed},
};

const INK: Color = Color::srgb(0.14, 0.10, 0.16);
const RED: Color = Color::srgb(1.0, 0.45, 0.42);
/// Le sol, qui continue sous le mur sur les ecrans hauts.
const FLOOR: Color = Color::srgb_u8(58, 34, 46);

const TAB: Vec2 = Vec2::new(144.0, 48.0);
const CELL: Vec2 = Vec2::new(140.0, 112.0);
const CELL_GAP: f32 = 12.0;
/// Le coin de la premiere case, et la hauteur entre deux etageres.
const GRID: Vec2 = Vec2::new(574.0, 214.0);
const LEVEL: f32 = 138.0;
const WIDTH: f32 = ROW as f32 * (CELL.x + CELL_GAP) - CELL_GAP;

const PIXEL: f32 = 4.0;
/// La cabine, puis son ouverture, en pixels de l'image.
const BOOTH: Vec2 = Vec2::new(115.0, 109.0);
const BOOTH_PLACE: Vec2 = Vec2::new(40.0, 212.0);
const OPENING: Rect = Rect {
    min: Vec2::new(6.0, 9.0),
    max: Vec2::new(109.0, 103.0),
};
/// Les pieds, sur l'estrade.
const STAGE_FLOOR: f32 = 89.0;
const CURTAIN: Vec2 = Vec2::new(54.0, 94.0);
/// Ce qui depasse d'un rideau ouvert ; moins, quand il faut de la place.
const DRAPE: (f32, f32) = (60.0, 24.0);

const AWNING: UVec2 = UVec2::new(16, 24);
/// Assez de bandes pour les ecrans tres larges.
const STRIPES: usize = 44;
const LANTERN: Vec2 = Vec2::new(18.0, 28.0);

/// Quand les cases sortent, puis le temps entre deux.
const CELLS: f32 = 0.3;
const CELL_DELAY: f32 = 0.035;
const CURTAINS: f32 = 0.45;
const OPENING_TIME: f32 = 0.7;
const HOP: f32 = 0.28;
const CHEER: f32 = 1.5;
const SHAKE: f32 = 0.4;
const SPARKS: usize = 14;
const SPARK_TIME: f32 = 0.7;

/// Un calque de l'apercu. `None` : le renard lui-meme.
#[derive(Component)]
struct Preview(Option<usize>);
/// Le renard et son compagnon.
#[derive(Component)]
struct Models;
/// Un rideau : -1 a gauche, 1 a droite.
#[derive(Component)]
struct Curtain(f32);
#[derive(Component)]
struct Spark(usize);
/// "Acheté !", au-dessus du renard.
#[derive(Component)]
struct Shout;

/// Le bouton d'un onglet, et son icone.
#[derive(Component)]
struct TabButton(usize);
/// Une case, et combien elle est grossie ; celles en trop sont cachees.
#[derive(Component)]
struct Cell(usize, f32);
/// L'image et le prix d'une case ; ils changent avec l'onglet.
#[derive(Component)]
struct Icon(usize);
#[derive(Component)]
struct PriceTag(usize);
/// L'icone a gauche du prix.
#[derive(Component)]
struct PriceIcon(usize);

/// Une ligne de texte qui change.
#[derive(Component, Clone, Copy, PartialEq)]
enum Line {
    Wallet,
    /// Tout ce qui est achete.
    Collection,
    /// Le nom de l'article choisi, ce qu'on peut en faire, et ce qu'on a deja
    /// dans cet onglet.
    Name,
    Advice,
    Owned,
}
/// Il tremble quand il manque des pieces.
#[derive(Component)]
struct Purse;

#[derive(Component)]
struct Stripe(usize);
#[derive(Component)]
struct Lantern(f32);

/// Ce que montre l'echoppe en ce moment.
#[derive(Component)]
struct Stall {
    tab: usize,
    /// Depuis quand cet onglet est ouvert, et cet article a l'essai.
    opened: f32,
    tried: Option<usize>,
    tried_at: f32,
    deal: Option<(Deal, f32)>,
    /// Le compteur rejoint le vrai nombre de pieces.
    coins: f32,
    /// La place des modeles et des rideaux, qui glissent.
    shift: f32,
    drape: f32,
}

impl Stall {
    /// Depuis quand cela vient de se passer.
    fn since(&self, now: f32, wanted: &[Deal]) -> Option<f32> {
        let (deal, at) = self.deal?;
        wanted.contains(&deal).then_some(now - at)
    }
}

/// Les systemes qui montrent l'echoppe.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Shown;

pub struct StallPlugin;

impl Plugin for StallPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Shop), spawn_shop)
            .add_systems(
                Update,
                (
                    watch,
                    update_page,
                    update_prices,
                    update_lines,
                    update_preview,
                    move_shelves,
                    move_booth,
                    sway,
                )
                    .chain()
                    .in_set(Shown)
                    .before(play)
                    .run_if(in_state(AppState::Shop)),
            );
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_shop(
    mut commands: Commands,
    (ui, art, outfits): (Res<UiArt>, Res<Art>, Res<OutfitArt>),
    wardrobe: Res<Wardrobe>,
    tab: Res<Tab>,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    commands.insert_resource(Selection::at(0));
    let mut strip = |name: &str, size: UVec2, count: usize| {
        let layout = layouts.add(TextureAtlasLayout::from_grid(
            size,
            count as u32,
            1,
            Some(UVec2::splat(2)),
            Some(UVec2::ONE),
        ));
        ImageNode::from_atlas_image(assets.load(format!("ui/{name}.png")), layout.into())
    };
    let awning = strip("awning", AWNING, 2);
    let glint = strip("glint", UVec2::splat(5), 4);
    let image = |name: &str| ImageNode::new(assets.load(format!("ui/{name}.png")));

    commands
        .spawn((
            DespawnOnExit(AppState::Shop),
            Clock::default(),
            Stall {
                tab: tab.0,
                opened: CELLS,
                tried: None,
                tried_at: -1.0,
                deal: None,
                coins: wardrobe.coins as f32,
                shift: 0.0,
                drape: DRAPE.0,
            },
            GlobalZIndex(1),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(FLOOR),
        ))
        .with_children(|root| {
            // Le mur et le store depassent des deux cotes.
            let size = Vec2::new(640.0, 180.0) * PIXEL;
            root.spawn((
                image("shop_wall"),
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(size.x),
                    height: Val::Px(size.y),
                    ..default()
                },
            ));
            let size = AWNING.as_vec2() * PIXEL;
            root.spawn(Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                width: Val::Px(size.x * STRIPES as f32),
                height: Val::Px(size.y),
                ..default()
            })
            .with_children(|line| {
                for i in 0..STRIPES {
                    let mut stripe = awning.clone();
                    if let Some(atlas) = &mut stripe.texture_atlas {
                        atlas.index = i % 2;
                    }
                    line.spawn((Stripe(i), stripe, sized(size.x * i as f32, -8.0, size)));
                }
            });
            root.spawn(Node {
                width: Val::Px(SCREEN.x),
                height: Val::Px(SCREEN.y),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|screen| {
                for x in [290.0, 990.0] {
                    let size = LANTERN * 3.0;
                    let place = sized(x - size.x / 2.0, 74.0, size);
                    screen.spawn((Lantern(x), image("lantern"), place));
                }
                add_ribbon(screen, image("sign"), tr("Boutique", "Shop"), 0.05);
                let bag = icon_image(&ui, editor::BAG, 24.0);
                add_counter(screen, &ui, 32.0, Line::Collection, bag);
                let coin = (
                    ImageNode::new(ui.coin.clone()),
                    Node {
                        height: Val::Px(28.0),
                        ..default()
                    },
                );
                add_counter(screen, &ui, SCREEN.x - 32.0 - COUNTER.x, Line::Wallet, coin);
                add_tabs(screen, &ui);
                add_booth(screen, &outfits, &art, &image, &glint);
                for line in 0..COLUMNS / ROW {
                    let place = Vec2::new(GRID.x - 14.0, GRID.y + LEVEL * line as f32 + CELL.y);
                    let size = Vec2::new(156.0, 9.0) * PIXEL;
                    screen.spawn((
                        image("shelf"),
                        sized(place.x, place.y, size),
                        enter(0.1, How::Slide(Vec2::X * 760.0)),
                    ));
                }
                for index in 0..COLUMNS {
                    add_cell(screen, &ui, &outfits, index);
                }
                add_card(screen, &ui);
                screen
                    .spawn((
                        at(GRID.x + (WIDTH - BUTTON.x) / 2.0, 602.0),
                        enter(0.2, How::Slide(Vec2::Y * 160.0)),
                    ))
                    .with_children(|place| add_back(place, &ui, BACK, BUTTON));
                spawn_menu_bar(screen, &ui, true);
            });
        });
}

const COUNTER: Vec2 = Vec2::new(176.0, 52.0);

/// Un petit panneau sous le store : une image et un nombre.
fn add_counter(
    screen: &mut ChildSpawnerCommands,
    ui: &UiArt,
    left: f32,
    line: Line,
    icon: impl Bundle,
) {
    screen
        .spawn((
            sized(left, 98.0, COUNTER),
            enter(0.15, How::Slide(Vec2::NEG_Y * 180.0)),
        ))
        .with_children(|place| {
            let mut frame = place.spawn((
                framed(ui.panel.clone()),
                Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(10.0),
                    ..sized(0.0, 0.0, COUNTER)
                },
            ));
            if line == Line::Wallet {
                frame.insert(Purse);
            }
            frame.with_children(|frame| {
                frame.spawn(icon);
                frame.spawn((line, label("", MEDIUM, GOLD)));
            });
        });
}

fn add_tabs(screen: &mut ChildSpawnerCommands, ui: &UiArt) {
    let shoulder = |button: GamepadButton| {
        (
            ShownWithPad(true),
            Node::default(),
            children![pad_icon(ui, icon_index(button))],
        )
    };
    screen
        .spawn((
            Node {
                width: Val::Px(SCREEN.x),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(4.0),
                ..at(0.0, 158.0)
            },
            enter(0.1, How::Slide(Vec2::NEG_Y * 260.0)),
        ))
        .with_children(|tabs| {
            tabs.spawn(shoulder(GamepadButton::LeftTrigger));
            for (slot, (french, english)) in SLOTS.into_iter().enumerate() {
                add_tab(tabs, ui, slot, tr(french, english));
            }
            tabs.spawn(shoulder(GamepadButton::RightTrigger));
        });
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

/// La place d'une case sur les etageres. Seule, elle est au milieu.
fn cell_place(index: usize, count: usize) -> Vec2 {
    if count == 1 {
        return GRID + Vec2::X * (WIDTH - CELL.x) / 2.0;
    }
    let (column, line) = ((index % ROW) as f32, (index / ROW) as f32);
    GRID + Vec2::new(column * (CELL.x + CELL_GAP), line * LEVEL)
}

fn add_cell(screen: &mut ChildSpawnerCommands, ui: &UiArt, art: &OutfitArt, index: usize) {
    let action = Action::Article(index);
    let place = cell_place(index, COLUMNS);
    screen
        .spawn((
            Cell(index, 0.0),
            button(ui, index, action, CELL),
            UiTransform::from_scale(Vec2::ZERO),
        ))
        .insert(Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..sized(place.x, place.y, CELL)
        })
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
                    ImageNode::new(art.clothes.clone()),
                    Node {
                        width: Val::Px(72.0),
                        height: Val::Px(72.0),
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

/// L'etiquette sous les etageres : l'article choisi.
fn add_card(screen: &mut ChildSpawnerCommands, ui: &UiArt) {
    let size = Vec2::new(WIDTH, 84.0);
    screen
        .spawn((
            framed(ui.panel.clone()),
            sized(GRID.x, 504.0, size),
            enter(0.15, How::Slide(Vec2::X * 760.0)),
        ))
        .with_children(|card| {
            card.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    ..at(24.0, 9.0)
                },
                children![
                    (Line::Name, label(" ", MEDIUM, GOLD)),
                    (Line::Advice, label(" ", MEDIUM, CREAM)),
                ],
            ));
            card.spawn((
                Line::Owned,
                label(" ", SMALL, Color::srgb(0.72, 0.66, 0.82)),
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(24.0),
                    top: Val::Px(18.0),
                    ..default()
                },
            ));
        });
}

/// La cabine : le fond, les modeles, les rideaux, puis le cadre.
fn add_booth(
    screen: &mut ChildSpawnerCommands,
    outfits: &OutfitArt,
    art: &Art,
    image: &dyn Fn(&str) -> ImageNode,
    glint: &ImageNode,
) {
    let size = BOOTH * PIXEL;
    let opening = OPENING.size() * PIXEL;
    screen
        .spawn((
            sized(BOOTH_PLACE.x, BOOTH_PLACE.y, size),
            enter(0.1, How::Slide(Vec2::NEG_X * 560.0)),
        ))
        .with_children(|booth| {
            booth.spawn((image("booth"), sized(0.0, 0.0, size)));
            booth
                .spawn(Node {
                    overflow: Overflow::clip(),
                    ..sized(OPENING.min.x * PIXEL, OPENING.min.y * PIXEL, opening)
                })
                .with_children(|inside| {
                    let floor = (STAGE_FLOOR - OPENING.min.y) * PIXEL;
                    let height = CLOTH.y as f32 * ZOOM;
                    let left = (opening.x - STAGE) / 2.0;
                    inside
                        .spawn((
                            Models,
                            sized(left, floor - height, Vec2::new(STAGE, height)),
                        ))
                        .with_children(|stack| add_models(stack, outfits, art));
                    let size = CURTAIN * PIXEL;
                    for (side, left) in [(-1.0, 0.0), (1.0, opening.x - size.x)] {
                        let mut curtain = image("curtain");
                        curtain.flip_x = side > 0.0;
                        inside.spawn((Curtain(side), curtain, sized(left, 0.0, size)));
                    }
                    for i in 0..SPARKS {
                        inside.spawn((
                            Spark(i),
                            glint.clone(),
                            sized(opening.x / 2.0 - 12.0, floor - 90.0, Vec2::splat(25.0)),
                            Visibility::Hidden,
                        ));
                    }
                    inside.spawn((
                        Shout,
                        label("", BIG, GOLD),
                        TextShadow {
                            offset: Vec2::new(0.0, 4.0),
                            color: INK,
                        },
                        TextLayout::justify(Justify::Center),
                        Node {
                            width: Val::Px(opening.x),
                            ..at(0.0, 52.0)
                        },
                        Visibility::Hidden,
                    ));
                });
            booth.spawn((image("booth_front"), sized(0.0, 0.0, size)));
        });
}

/// Du fond vers l'avant : renard, pelage, manteau, bottes, echarpe, chapeau,
/// compagnon.
fn add_models(stack: &mut ChildSpawnerCommands, outfits: &OutfitArt, art: &Art) {
    let hero = hero::SIZE.as_vec2() * ZOOM;
    let pet = ImageNode::from_atlas_image(art.pets.image.clone(), art.pets.layout.clone().into());
    let layers = LAYERS.map(|slot| (slot, outfits.layer(slot), hero));
    let pet = (Some(PETS), pet, Vec2::splat(PET * ZOOM));
    for (layer, image, size) in layers.into_iter().chain([pet]) {
        stack.spawn((
            Preview(layer),
            image,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(0.0),
                left: Val::Px(preview_left(layer, false)),
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                ..default()
            },
        ));
    }
}

/// Le temps passe : l'onglet, l'article a l'essai, et les achats.
fn watch(
    time: Res<Time>,
    tab: Res<Tab>,
    selection: Res<Selection>,
    wardrobe: Res<Wardrobe>,
    mut deals: MessageReader<Deal>,
    stall: Single<(&mut Clock, &mut Stall)>,
) {
    let (mut clock, mut stall) = stall.into_inner();
    let dt = step(&time);
    clock.now += dt;
    let now = clock.now;
    if stall.tab != tab.0 {
        stall.tab = tab.0;
        stall.opened = now;
    }
    let tried = chosen(&selection, &tab);
    if stall.tried != tried {
        stall.tried = tried;
        // La joie de l'achat ne vaut pas pour l'article d'a cote.
        stall.deal = None;
        if tried.is_some() {
            stall.tried_at = now;
        }
    }
    if let Some(&deal) = deals.read().last() {
        stall.deal = Some((deal, now));
    }
    stall.coins = count(stall.coins, wardrobe.coins as f32, dt);
}

/// Le compteur va vite quand il est loin, et s'arrete pile sur le bon nombre.
fn count(shown: f32, real: f32, dt: f32) -> f32 {
    let pace = ((real - shown).abs() * 6.0).max(20.0) * dt;
    shown + (real - shown).clamp(-pace, pace)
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
    let count = cells(tab.0);
    for (&Cell(column, _), mut node) in &mut places {
        let mut wanted = node.clone();
        wanted.display = if column < count {
            Display::Flex
        } else {
            Display::None
        };
        wanted.left = Val::Px(cell_place(column, count).x);
        node.set_if_neq(wanted);
    }
    for (&Icon(column), mut image) in &mut icons {
        // Une marge d'un pixel entoure chaque image.
        let (sheet, corner, side) = if tab.0 == PETS {
            let x = pet::PORTRAIT as f32 * 18.0 + 1.0;
            (
                &art.pets.image,
                Vec2::new(x, column as f32 * 18.0 + 1.0),
                16.0,
            )
        } else {
            let Some(icon) = outfits.icon(tab.0 * COLUMNS + column) else {
                continue;
            };
            (&outfits.clothes, icon.min, icon.width())
        };
        let rect = Some(Rect::from_corners(corner, corner + side));
        if image.rect != rect || image.image != *sheet {
            image.rect = rect;
            image.image = sheet.clone();
        }
    }
    for (&TabButton(slot), mut image) in &mut tabs {
        let color = if slot == tab.0 {
            Color::WHITE
        } else {
            Color::srgb(0.68, 0.62, 0.68)
        };
        if image.color != color {
            image.color = color;
        }
    }
}

fn update_prices(
    wardrobe: Res<Wardrobe>,
    (medals, best): (Res<Medals>, Res<BestTimes>),
    tab: Res<Tab>,
    mut tags: Query<(&PriceTag, &mut Text, &mut TextColor)>,
    mut icons: Query<(&PriceIcon, &mut ImageNode)>,
) {
    let (green, red) = (Color::srgb(0.05, 0.42, 0.20), Color::srgb(0.75, 0.12, 0.12));
    for (&PriceTag(column), mut text, mut color) in &mut tags {
        if column >= cells(tab.0) {
            continue;
        }
        let index = tab.0 * COLUMNS + column;
        let price = ARTICLES[index].price;
        let feat = feat(index, &medals, &best);
        let (wanted, tint) = if wardrobe.wears(index) {
            let text = if tab.0 == PETS {
                tr("Avec toi", "With you")
            } else {
                tr("Équipé", "Worn")
            };
            (text.into(), green)
        } else if wardrobe.owns(index) {
            (tr("À toi", "Owned").into(), Color::srgb(0.10, 0.30, 0.60))
        } else if let Some((done, all)) = feat.filter(|_| is_locked(feat)) {
            (format!("{done} / {all}"), red)
        } else if feat.is_some() {
            (tr("Cadeau !", "Gift!").into(), green)
        } else {
            let tint = if wardrobe.coins >= price { INK } else { red };
            (price.to_string(), tint)
        };
        text.set_if_neq(Text(wanted));
        color.set_if_neq(TextColor(tint));
    }
    for (&PriceIcon(column), mut image) in &mut icons {
        if column >= cells(tab.0) {
            continue;
        }
        let index = tab.0 * COLUMNS + column;
        let wanted = price_icon(&wardrobe, feat(index, &medals, &best), index);
        if let Some(atlas) = &mut image.texture_atlas
            && atlas.index != wanted
        {
            atlas.index = wanted;
        }
    }
}

/// Ce qu'on peut faire de cet article.
fn advice(wardrobe: &Wardrobe, feat: Option<(usize, usize)>, index: usize) -> String {
    let is_pet = index / COLUMNS == PETS;
    let price = ARTICLES[index].price;
    let text = match (wardrobe.wears(index), wardrobe.owns(index)) {
        (true, _) if is_pet => tr("Valide pour le laisser", "Confirm to leave it home"),
        (true, _) => tr("Valide pour l'enlever", "Confirm to take it off"),
        (_, true) if is_pet => tr("Valide pour l'emmener", "Confirm to take it along"),
        (_, true) => tr("Valide pour le mettre", "Confirm to wear it"),
        _ if index == GUARDIAN && is_locked(feat) => {
            tr("Termine le monde secret", "Finish the secret world")
        }
        _ if is_locked(feat) => {
            let all = medal::ALL;
            return tr(
                format!("Trouve les {all} grosses pièces des niveaux"),
                format!("Find all {all} big coins in the levels"),
            );
        }
        _ if feat.is_some() => tr("Elle est à toi !", "It's yours!"),
        _ if wardrobe.coins >= price => tr("Valide pour acheter", "Confirm to buy it"),
        _ => {
            let missing = price - wardrobe.coins;
            let s = if missing == 1 { "" } else { "s" };
            return tr(
                format!("Il manque {missing} pièce{s}"),
                format!("{missing} more coin{s} needed"),
            );
        }
    };
    text.into()
}

fn update_lines(
    wardrobe: Res<Wardrobe>,
    (medals, best): (Res<Medals>, Res<BestTimes>),
    tab: Res<Tab>,
    selection: Res<Selection>,
    stall: Single<(&Clock, &Stall)>,
    mut lines: Query<(&Line, &mut Text, &mut TextColor)>,
) {
    let (clock, stall) = *stall;
    let refused = stall
        .since(clock.now, &[Deal::Refused])
        .is_some_and(|age| age < 2.0 * SHAKE);
    let article = chosen(&selection, &tab);
    let (owned, among) = (wardrobe.owned_in(tab.0), cells(tab.0));
    for (&line, mut text, mut color) in &mut lines {
        let wanted = match line {
            Line::Wallet => stall.coins.round().to_string(),
            Line::Collection => {
                let all: usize = (0..SLOTS.len()).map(|slot| wardrobe.owned_in(slot)).sum();
                format!("{all} / {}", ARTICLES.len())
            }
            Line::Name => match article {
                Some(index) => {
                    let names = ARTICLES[index].names;
                    tr(names.0, names.1).into()
                }
                None if selection.index == BACK => tr("À bientôt !", "See you soon!").into(),
                None => tr(SLOTS[tab.0].0, SLOTS[tab.0].1).into(),
            },
            Line::Advice => match article {
                Some(index) => advice(&wardrobe, feat(index, &medals, &best), index),
                None if selection.index == BACK => {
                    tr("Kitsu garde sa tenue", "Kitsu keeps the outfit on").into()
                }
                None => tr("Descends pour choisir", "Go down to choose").into(),
            },
            Line::Owned => tr(
                format!("{owned} / {among} à toi"),
                format!("{owned} / {among} owned"),
            ),
        };
        text.set_if_neq(Text(wanted));
        if matches!(line, Line::Wallet | Line::Advice) {
            let usual = if line == Line::Wallet { GOLD } else { CREAM };
            color.set_if_neq(TextColor(if refused { RED } else { usual }));
        }
    }
}

/// Le renard court, avec sa tenue et l'article choisi a l'essai. Un achat le
/// rend tout content.
fn update_preview(
    time: Res<Time>,
    wardrobe: Res<Wardrobe>,
    outfits: Res<OutfitArt>,
    stall: Single<(&Clock, &mut Stall)>,
    mut layers: Query<(&Preview, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    let (clock, mut stall) = stall.into_inner();
    let seconds = time.elapsed_secs();
    let frame = match stall.since(clock.now, &[Deal::Bought]) {
        Some(age) if age < CHEER => pose::WIN + (age * 9.0) as usize % 4,
        _ => pose::RUN + (seconds * 16.0) as usize % pose::RUN_FRAMES,
    };
    let tried = stall.tried;
    let shown = |slot| tried_on(&wardrobe, tried, slot);
    let has_pet = shown(PETS).is_some();
    let apart = has_pet && shown(COATS).is_some_and(has_tails);
    // Seul, il est au milieu ; avec ses neuf queues, il lui faut de la place.
    let (shift, drape) = match (has_pet, apart) {
        (_, true) => (-24.0, DRAPE.1),
        (true, _) => (0.0, DRAPE.0),
        _ => (HERO * ZOOM / 2.0 - STAGE / 2.0, DRAPE.0),
    };
    let quick = if clock.now < CURTAINS {
        1.0
    } else {
        1.0 - (-14.0 * time.delta_secs()).exp()
    };
    stall.shift += (shift - stall.shift) * quick;
    stall.drape += (drape - stall.drape) * quick;
    for (&Preview(layer), mut image, mut node, mut visibility) in &mut layers {
        let mut wanted = node.clone();
        let left = preview_left(layer, apart);
        wanted.left = Val::Px(left);
        let seen = match layer {
            None => {
                set_image(&mut image, frame);
                true
            }
            Some(PETS) => shown(PETS).is_some_and(|article| {
                let kind = article - PETS * COLUMNS;
                set_image(&mut image, pet::show_off(kind, seconds));
                // Les images du jeu sont deux fois plus grandes que les pixels.
                wanted.bottom = Val::Px(pet::height(kind, seconds) * ZOOM / 2.0);
                true
            }),
            Some(slot) => {
                let place = shown(slot)
                    .and_then(|article| outfits.dress(&mut image, article, frame, whole(), false));
                if let Some(place) = place {
                    wanted.left = Val::Px(left + place.min.x * ZOOM);
                    wanted.bottom = Val::Px((CLOTH.y as f32 - place.max.y) * ZOOM);
                    wanted.width = Val::Px(place.width() * ZOOM);
                    wanted.height = Val::Px(place.height() * ZOOM);
                }
                place.is_some()
            }
        };
        node.set_if_neq(wanted);
        visibility.set_if_neq(if seen {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

fn set_image(image: &mut ImageNode, index: usize) {
    if let Some(atlas) = &mut image.texture_atlas {
        atlas.index = index;
    }
}

/// Les cases sortent l'une apres l'autre ; celle choisie grossit, et son image
/// sautille. L'onglet ouvert remonte un peu.
#[allow(clippy::type_complexity)]
fn move_shelves(
    time: Res<Time>,
    selection: Res<Selection>,
    stall: Single<(&Clock, &Stall)>,
    mut cells: Query<(&mut Cell, &mut UiTransform)>,
    mut icons: Query<(&Icon, &mut UiTransform), Without<Cell>>,
    mut tabs: Query<
        (&TabButton, &mut UiTransform),
        (With<MenuButton>, Without<Cell>, Without<Icon>),
    >,
    mut purse: Single<
        &mut UiTransform,
        (
            With<Purse>,
            Without<Cell>,
            Without<Icon>,
            Without<TabButton>,
        ),
    >,
) {
    let (clock, stall) = *stall;
    let now = clock.now;
    let quick = 1.0 - (-18.0 * time.delta_secs()).exp();
    for (mut cell, mut transform) in &mut cells {
        let wanted = f32::from(cell.0 == selection.index);
        cell.1 += (wanted - cell.1) * quick;
        let age = now - stall.opened - CELL_DELAY * cell.0 as f32;
        let scale = overshoot(age / 0.3).max(0.0) * (1.0 + 0.06 * cell.1);
        transform.scale = Vec2::splat(scale);
    }
    for (&Icon(index), mut transform) in &mut icons {
        let hop = if index == selection.index {
            6.0 * (now * 5.0).sin().abs()
        } else {
            0.0
        };
        transform.translation = Val2::px(0.0, -hop);
    }
    for (&TabButton(slot), mut transform) in &mut tabs {
        let wanted = if slot == stall.tab { 1.06 } else { 0.96 };
        let scale = transform.scale.x + (wanted - transform.scale.x) * quick;
        transform.scale = Vec2::splat(scale);
    }
    let shake = match stall.since(now, &[Deal::Refused]) {
        Some(age) if age < SHAKE => 9.0 * (age * 50.0).sin() * (1.0 - age / SHAKE),
        _ => 0.0,
    };
    let swell = match stall.since(now, &[Deal::Bought]) {
        Some(age) if age < SHAKE => 0.12 * (1.0 - age / SHAKE),
        _ => 0.0,
    };
    purse.translation = Val2::px(shake, 0.0);
    purse.scale = Vec2::splat(1.0 + swell);
}

/// Combien les rideaux sont ouverts, de 0 a 1.
fn opened(now: f32) -> f32 {
    let t = ((now - CURTAINS) / OPENING_TIME).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[allow(clippy::type_complexity)]
fn move_booth(
    stall: Single<(&Clock, &Stall)>,
    mut models: Single<&mut UiTransform, With<Models>>,
    mut curtains: Query<(&Curtain, &mut UiTransform), Without<Models>>,
    mut sparks: Query<
        (&Spark, &mut UiTransform, &mut ImageNode, &mut Visibility),
        (Without<Models>, Without<Curtain>),
    >,
    shout: Single<
        (&mut Text, &mut UiTransform, &mut Visibility),
        (
            With<Shout>,
            Without<Models>,
            Without<Curtain>,
            Without<Spark>,
        ),
    >,
) {
    let (clock, stall) = *stall;
    let now = clock.now;
    // Un petit saut a chaque nouvel article.
    let hop = ((now - stall.tried_at) / HOP).clamp(0.0, 1.0);
    let hop = 26.0 * (hop * std::f32::consts::PI).sin();
    models.translation = Val2::px(stall.shift, -hop);
    for (&Curtain(side), mut transform) in &mut curtains {
        // Le bas flotte un peu, meme ouverts.
        let sway = 2.0 * (now * 1.3 + side).sin();
        let shift = (CURTAIN.x * PIXEL - stall.drape) * opened(now) + sway;
        transform.translation = Val2::px(side * shift.max(0.0), 0.0);
    }
    let burst = stall.since(now, &[Deal::Bought, Deal::Changed]);
    for (&Spark(i), mut transform, mut image, mut visibility) in &mut sparks {
        let age = burst.unwrap_or(f32::MAX) - 0.012 * i as f32;
        let t = age / SPARK_TIME;
        if !(0.0..1.0).contains(&t) {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        let angle = std::f32::consts::TAU * i as f32 / SPARKS as f32;
        let far = (60.0 + 95.0 * (1.0 - (1.0 - t).powi(3))) * if i % 2 == 0 { 1.0 } else { 0.7 };
        let place = Vec2::from_angle(angle) * far;
        transform.translation = Val2::px(place.x, place.y);
        transform.scale = Vec2::splat(1.3 * (1.0 - t * t));
        if let Some(atlas) = &mut image.texture_atlas {
            atlas.index = 1 + (age * 14.0) as usize % 3;
        }
    }
    let (mut text, mut transform, mut visibility) = shout.into_inner();
    match stall.since(now, &[Deal::Bought]) {
        Some(age) if age < CHEER => {
            text.set_if_neq(Text(tr("C'est à toi !", "It's yours!").into()));
            visibility.set_if_neq(Visibility::Inherited);
            // Il grandit, puis se referme.
            let scale = overshoot(age / 0.3).min((CHEER - age) / 0.15).max(0.0);
            transform.scale = Vec2::splat(scale);
            transform.rotation = Rot2::radians(0.05 * (age * 7.0).sin());
        }
        _ => {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

/// Le store ondule, et les lanternes se balancent sous lui.
fn sway(
    clock: Single<&Clock>,
    mut stripes: Query<(&Stripe, &mut UiTransform)>,
    mut lanterns: Query<(&Lantern, &mut UiTransform), Without<Stripe>>,
) {
    let now = clock.now;
    for (&Stripe(i), mut transform) in &mut stripes {
        let y = 4.0 * (now * 1.8 + i as f32 * 0.45).sin();
        transform.translation = Val2::px(0.0, y.round());
    }
    for (&Lantern(late), mut transform) in &mut lanterns {
        // Il tourne autour de son crochet, en haut de l'image.
        let angle = 0.09 * (now * 1.6 + late).sin();
        let arm = LANTERN.y * 3.0 / 2.0;
        transform.rotation = Rot2::radians(angle);
        transform.translation = Val2::px(-arm * angle.sin(), arm * (angle.cos() - 1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_counter_stops_on_the_right_number() {
        let mut shown = 420.0;
        for _ in 0..120 {
            let next = count(shown, 405.0, 1.0 / 60.0);
            assert!((405.0..=shown).contains(&next));
            shown = next;
        }
        assert_eq!(shown, 405.0);
    }

    /// Les cases tiennent sur l'ecran, sous les onglets et au-dessus de la carte.
    #[test]
    fn cells_stay_on_the_shelves() {
        for index in 0..COLUMNS {
            let place = cell_place(index, COLUMNS);
            assert!(place.x + CELL.x <= SCREEN.x && place.y + CELL.y < 504.0);
        }
        let alone = cell_place(0, 1);
        assert_eq!(alone.x + CELL.x / 2.0, GRID.x + WIDTH / 2.0);
    }

    #[test]
    fn the_advice_matches_the_purse() {
        let mut wardrobe = Wardrobe::default();
        wardrobe.coins = 14;
        assert!(advice(&wardrobe, None, 0).contains('1'));
        wardrobe.coins = 15;
        let buy = advice(&wardrobe, None, 0);
        assert!(wardrobe.choose(0));
        assert_ne!(advice(&wardrobe, None, 0), buy);
        assert_eq!((wardrobe.owned_in(0), wardrobe.owned_in(1)), (1, 0));
    }

    #[test]
    fn the_images_match() {
        let size = |name: &str| {
            let png = std::fs::read(format!("assets/ui/{name}.png")).unwrap();
            [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()))
        };
        let whole = |size: Vec2| [size.x as u32, size.y as u32];
        assert_eq!(size("awning"), [(AWNING.x + 2) * 2, AWNING.y + 2]);
        assert_eq!(size("booth"), whole(BOOTH));
        assert_eq!(size("booth_front"), whole(BOOTH));
        assert_eq!(size("curtain"), whole(CURTAIN));
        assert_eq!(size("lantern"), whole(LANTERN));
        assert_eq!(size("sign"), size("ribbon"));
    }
}
