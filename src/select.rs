//! Le choix du niveau : une carte ou le heros marche d'etape en etape. Elle est
//! dessinee par generate_map.py ; le chemin est dans assets/map.json.

use std::{fs, io};

use bevy::{
    asset::io::file::FileAssetReader,
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};
use serde::Deserialize;

use crate::{
    art::Art,
    debug::Debug,
    game::Game,
    gamepad::{Pad, ShownWithPad, spawn_pad_bar},
    hero::pose,
    lang::tr,
    level::{CUSTOM, Levels},
    medal::{Medals, PER_LEVEL, Slot, fill_slot, spawn_slots},
    menu::{Action, AppState, Hovered, Selection, add_back},
    pet,
    save::{Save, write_json},
    settings::data_path,
    shop::{Doll, OutfitArt, Wardrobe, spawn_doll},
    sound::Sfx,
    times::{BestTimes, format_time},
    ui::{MEDIUM, SMALL, UiArt, framed, label},
};

/// Le niveau devant lequel il attend, d'un lancement du jeu a l'autre.
const FILE: &str = "map.json";

/// Pixels de la carte -> pixels de l'interface.
const ZOOM: f32 = 3.0;
/// Une des images de map.png, rangees par lignes : l'eau et le decor bougent.
const MAP: Vec2 = Vec2::new(640.0, 330.0);
const MAP_FRAMES: usize = 64;
const MAP_COLUMNS: usize = 8;
const MAP_FPS: f32 = 16.0;
/// La carte est un peu plus bas que le milieu, sous le panneau.
const MAP_DROP: f32 = 8.0;
const SEA: Color = Color::srgb(0.227, 0.624, 0.847);

/// Vitesse de marche, en pixels de la carte par seconde. Un clic sur une etape
/// lointaine fait courir.
const WALK: f32 = 130.0;
const HURRY: f32 = 90.0;
/// Le compagnon suit a cette distance, en etapes.
const LEASH: f32 = 0.24;
/// La meme, derriere les neuf queues.
const TAILS_LEASH: f32 = 0.36;
/// Points dessines entre deux etapes.
const DOTS: usize = 11;

/// Pendant ce temps, le cadenas tremble et le panneau dit pourquoi.
const REFUSED: f32 = 1.6;
/// Un nouveau niveau : attente, puis le nuage se dissipe.
const OPEN_WAIT: f32 = 0.9;
const OPEN_TIME: f32 = 0.9;

const PREVIEW: Vec2 = Vec2::new(114.0, 60.0);

/// Le chemin : les etapes, et le point qui courbe chaque trajet.
#[derive(Resource, Deserialize)]
struct Trail {
    places: Vec<Vec2>,
    bends: Vec<Vec2>,
}

impl Trail {
    fn load() -> Self {
        serde_json::from_str(include_str!("../assets/map.json")).expect("map.json est valide")
    }

    /// L'endroit a `spot` etapes du depart (1.5 : entre la 2e et la 3e).
    fn at(&self, spot: f32) -> Vec2 {
        let leg = (spot.max(0.0) as usize).min(self.bends.len() - 1);
        let t = spot - leg as f32;
        let (from, bend, to) = (self.places[leg], self.bends[leg], self.places[leg + 1]);
        from * (1.0 - t).powi(2) + bend * 2.0 * t * (1.0 - t) + to * t * t
    }

    /// L'etape voisine dans cette direction (y vers le bas), s'il y en a une.
    fn neighbor(&self, stop: usize, direction: IVec2) -> Option<usize> {
        let direction = direction.as_vec2().normalize_or_zero();
        let here = self.places[stop];
        [stop.checked_sub(1), Some(stop + 1)]
            .into_iter()
            .flatten()
            .filter(|&next| next < self.places.len())
            .map(|next| {
                // Le depart du trajet compte, et l'endroit ou il mene aussi.
                let start = self.at(stop as f32 + 0.3 * (next as f32 - stop as f32));
                let aim = |to: Vec2| (to - here).normalize_or_zero().dot(direction);
                (next, aim(start).max(aim(self.places[next])))
            })
            .filter(|(_, aim)| *aim > 0.5)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(next, _)| next)
    }
}

/// Ou en est le heros sur la carte. Garde entre deux visites.
#[derive(Resource, Default)]
pub struct Journey {
    /// L'etape ou il est, ou celle qu'il vient de quitter. Vide avant la
    /// premiere visite.
    stop: Option<usize>,
    goal: usize,
    /// Sa place sur le chemin, et celle du compagnon.
    spot: f32,
    pet: f32,
    /// La distance du compagnon, selon la tenue.
    leash: f32,
    left: bool,
    /// Niveaux ouverts, et ce nombre a la visite d'avant.
    open: usize,
    seen: Option<usize>,
    refused: f32,
    /// "Nouvelle partie" : le niveau 1 la commencera. L'ancienne sauvegarde
    /// reste la tant qu'il n'est pas fini.
    pub fresh: bool,
}

impl Journey {
    /// Il attendra sur ce niveau a la prochaine visite.
    pub fn wait_at(&mut self, level: usize) {
        self.stop = Some(level - 1);
    }

    /// Retient sa place pour le prochain lancement.
    fn store(&self) {
        if let Some(stop) = self.stop
            && let Err(error) = write_json(FILE, &(stop + 1))
        {
            warn!("Impossible d'enregistrer la place sur la carte : {error}");
        }
    }

    /// Oublie tout, comme avant la premiere visite.
    pub fn erase(&mut self) {
        *self = Self::default();
        if let Err(error) = fs::remove_file(data_path(FILE))
            && error.kind() != io::ErrorKind::NotFound
        {
            warn!("Impossible d'effacer la place sur la carte : {error}");
        }
    }

    fn arrive(&mut self, open: usize, leash: f32) {
        self.open = open;
        let stop = self.stop.unwrap_or(0).min(open - 1);
        (self.stop, self.goal, self.spot) = (Some(stop), stop, stop as f32);
        (self.leash, self.pet) = (leash, self.spot - leash);
        self.left = false;
        self.refused = 0.0;
    }

    fn moving(&self) -> bool {
        self.spot != self.goal as f32
    }

    /// Avance vers son but. Repond vrai s'il vient d'arriver.
    fn walk(&mut self, trail: &Trail, dt: f32) -> bool {
        if !self.moving() {
            return false;
        }
        let goal = self.goal as f32;
        let side = (goal - self.spot).signum();
        let ahead = trail.at(self.spot + 0.02 * side) - trail.at(self.spot);
        let speed = WALK + HURRY * ((goal - self.spot).abs() - 1.0).max(0.0);
        let step = speed * dt * 0.02 / ahead.length().max(0.01);
        if ahead.x.abs() > 0.1 {
            self.left = ahead.x < 0.0;
        }
        self.spot = if step >= (goal - self.spot).abs() {
            goal
        } else {
            self.spot + step * side
        };
        self.pet = self
            .pet
            .clamp(self.spot - self.leash, self.spot + self.leash);
        if self.moving() {
            return false;
        }
        self.stop = Some(self.goal);
        true
    }

    /// Part vers cette etape, si elle est ouverte.
    fn go(&mut self, stop: usize) -> bool {
        if stop >= self.open {
            self.refused = REFUSED;
            return false;
        }
        self.goal = stop;
        self.refused = 0.0;
        true
    }
}

/// Chargee au lancement : elle est grande, et doit etre prete a l'ouverture.
#[derive(Resource)]
struct MapPicture(Handle<Image>);

#[derive(Component)]
struct MapImage;
/// Le nuage et le cadenas d'une etape ; le temps avant qu'il s'ouvre.
#[derive(Component)]
struct Fog {
    stop: usize,
    opening: Option<f32>,
}
#[derive(Component)]
struct FogImage;
#[derive(Component)]
struct Traveler;
#[derive(Component)]
struct Follower;

/// Le panneau : la mini image, le nom et le record.
#[derive(Component)]
struct CardImage(Vec<Handle<Image>>);
#[derive(Component)]
struct CardName;
#[derive(Component)]
struct CardRecord;
/// Les grosses pieces du niveau.
#[derive(Component)]
struct CardMedals;

pub struct SelectPlugin;

impl Plugin for SelectPlugin {
    fn build(&self, app: &mut App) {
        let picture = app.world().resource::<AssetServer>().load("map.png");
        app.insert_resource(MapPicture(picture))
            .insert_resource(Trail::load())
            .init_resource::<Journey>()
            .add_systems(OnEnter(AppState::LevelSelect), spawn_map)
            .add_systems(OnEnter(AppState::Playing), remember_level)
            .add_systems(
                Update,
                (
                    travel,
                    show_travelers,
                    lift_fog,
                    animate_map,
                    update_card,
                    update_card_medals,
                )
                    .chain()
                    .run_if(in_state(AppState::LevelSelect)),
            );
    }
}

/// En revenant sur la carte, il sera au niveau qu'on vient de quitter.
fn remember_level(
    game: Res<Game>,
    levels: Res<Levels>,
    best: Res<BestTimes>,
    mut journey: ResMut<Journey>,
) {
    if game.level == CUSTOM {
        return;
    }
    journey.wait_at(game.level);
    journey.store();
    // Partie lancee sans passer par la carte : elle saura quand meme ce qui
    // s'est ouvert entre-temps.
    if journey.seen.is_none() {
        journey.seen = Some(unlocked(&levels, &best, Save::load(&levels).as_ref()));
    }
}

/// Nombre de niveaux jouables : tous ceux deja atteints ou finis, et le
/// suivant.
pub fn unlocked(levels: &Levels, best: &BestTimes, save: Option<&Save>) -> usize {
    let count = levels.names().count();
    let finished = (1..=count).rev().find(|&n| best.is_finished(n));
    let reached = save.map_or(1, |save| save.level);
    reached.max(finished.unwrap_or(0) + 1).min(count)
}

/// Le niveau ou il attend a la premiere visite depuis le lancement.
fn stored_level() -> Option<usize> {
    let text = fs::read_to_string(data_path(FILE)).ok()?;
    let level = serde_json::from_str(&text)
        .inspect_err(|error| warn!("Place sur la carte illisible : {error}"))
        .ok()?;
    (level > 0).then_some(level)
}

/// Sans place retenue : le niveau de la partie en cours, ou le premier qui
/// n'est pas fini. Tout est fini : le debut.
fn first_level(levels: &Levels, best: &BestTimes, save: Option<&Save>) -> usize {
    let mut all = 1..=levels.names().count();
    save.map(|save| save.level)
        .or_else(|| all.find(|&level| !best.is_finished(level)))
        .unwrap_or(1)
}

/// Un noeud centre sur ce point de la carte.
fn centered(at: Vec2, size: Vec2) -> Node {
    let (corner, size) = ((at - size / 2.0) * ZOOM, size * ZOOM);
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(corner.x),
        top: Val::Px(corner.y),
        width: Val::Px(size.x),
        height: Val::Px(size.y),
        ..default()
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_map(
    mut commands: Commands,
    art: Res<UiArt>,
    sprites: Res<Art>,
    outfits: Res<OutfitArt>,
    assets: Res<AssetServer>,
    levels: Res<Levels>,
    (best, medals): (Res<BestTimes>, Res<Medals>),
    debug: Res<Debug>,
    trail: Res<Trail>,
    picture: Res<MapPicture>,
    mut journey: ResMut<Journey>,
    wardrobe: Res<Wardrobe>,
) {
    let count = levels.names().count().min(trail.places.len());
    let save = Save::load(&levels);
    let open = if debug.opens_map() {
        count
    } else {
        unlocked(&levels, &best, save.as_ref()).min(count)
    };
    if journey.stop.is_none() {
        let level = stored_level().unwrap_or_else(|| first_level(&levels, &best, save.as_ref()));
        journey.wait_at(level);
    }
    let leash = if wardrobe.has_tails() {
        TAILS_LEASH
    } else {
        LEASH
    };
    journey.arrive(open, leash);
    // Ce qui s'est ouvert depuis la derniere visite s'ouvre sous nos yeux.
    let seen = journey.seen.replace(open).unwrap_or(open);

    // Seul "Retour" est un bouton, choisi en le survolant.
    commands.insert_resource(Selection::at(1));
    commands
        .spawn((
            DespawnOnExit(AppState::LevelSelect),
            GlobalZIndex(1),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(SEA),
        ))
        .with_children(|screen| {
            let size = MAP * ZOOM;
            screen
                .spawn((
                    MapImage,
                    ImageNode::new(picture.0.clone()).with_rect(map_rect(0)),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(50.0),
                        top: Val::Percent(50.0),
                        width: Val::Px(size.x),
                        height: Val::Px(size.y),
                        margin: UiRect {
                            left: Val::Px(-size.x / 2.0),
                            top: Val::Px(-size.y / 2.0 + MAP_DROP * ZOOM),
                            ..default()
                        },
                        ..default()
                    },
                ))
                .with_children(|map| {
                    add_dots(map, &trail, count, open);
                    let nodes = assets.load("map_nodes.png");
                    for stop in 0..count {
                        let boss = levels.get(stop + 1).is_some_and(|level| level.has_boss());
                        let done = best.is_finished(stop + 1);
                        let look = match (stop < open, done) {
                            (false, _) => 0,
                            (true, false) => 1,
                            (true, true) => 2,
                        } + if boss { 3 } else { 0 };
                        add_stop(map, &nodes, trail.places[stop], stop, look);
                    }
                    map.spawn((
                        Follower,
                        ImageNode::from_atlas_image(
                            sprites.pets.image.clone(),
                            sprites.pets.layout.clone().into(),
                        ),
                        centered(Vec2::ZERO, Vec2::splat(16.0)),
                        Visibility::Hidden,
                        Pickable::IGNORE,
                    ));
                    map.spawn((
                        Traveler,
                        Doll::default(),
                        centered(Vec2::ZERO, Vec2::ZERO),
                        Pickable::IGNORE,
                    ))
                    .with_children(|hero| spawn_doll(hero, &outfits, ZOOM));
                    let seen = seen.min(open);
                    // L'un apres l'autre, sans trainer s'il y en a beaucoup.
                    let pause = (1.5 / (open - seen).max(1) as f32).min(0.3);
                    for stop in seen..count {
                        let opening =
                            (stop < open).then(|| OPEN_WAIT + pause * (stop - seen) as f32);
                        add_fog(map, &assets, trail.places[stop], stop, opening);
                    }
                });
            add_card(screen, &art, &assets, count, medals.total());
            add_help(screen, &art);
        });
}

/// Une image de map.png.
fn map_rect(frame: usize) -> Rect {
    let cell = UVec2::new((frame % MAP_COLUMNS) as u32, (frame / MAP_COLUMNS) as u32);
    let min = cell.as_vec2() * MAP;
    Rect::from_corners(min, min + MAP)
}

fn add_dots(map: &mut ChildSpawnerCommands, trail: &Trail, count: usize, open: usize) {
    for leg in 0..count.saturating_sub(1) {
        let color = if leg + 1 < open {
            Color::srgb(1.0, 0.95, 0.75)
        } else {
            Color::srgba(0.14, 0.1, 0.2, 0.45)
        };
        for i in 1..DOTS {
            let at = trail.at(leg as f32 + i as f32 / DOTS as f32).round();
            map.spawn((
                centered(at, Vec2::new(3.0, 2.0)),
                BackgroundColor(color),
                Pickable::IGNORE,
            ));
        }
    }
}

/// `look` : l'image de map_nodes.png (ferme, a faire, fini ; puis les boss).
fn add_stop(
    map: &mut ChildSpawnerCommands,
    nodes: &Handle<Image>,
    at: Vec2,
    stop: usize,
    look: usize,
) {
    let size = Vec2::new(18.0, 13.0);
    let min = Vec2::new(look as f32 * 20.0 + 1.0, 1.0);
    map.spawn((
        ImageNode::new(nodes.clone()).with_rect(Rect::from_corners(min, min + size)),
        centered(at, size),
    ))
    .observe(
        move |_: On<PointerClick>,
              mut journey: ResMut<Journey>,
              mut sfx: MessageWriter<Sfx>,
              mut actions: MessageWriter<Action>| {
            if journey.stop == Some(stop) && !journey.moving() {
                actions.write(Action::StartLevel(stop + 1));
            } else if !journey.go(stop) {
                sfx.write(Sfx::Pop);
            }
        },
    );
}

fn add_fog(
    map: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    at: Vec2,
    stop: usize,
    opening: Option<f32>,
) {
    // Il couvre l'etape, et surtout son decor, au-dessus.
    let place = at - Vec2::Y * 16.0;
    map.spawn((
        Fog { stop, opening },
        centered(place, Vec2::ZERO),
        Pickable::IGNORE,
    ))
    .with_children(|fog| {
        for (image, size, y) in [
            ("map_cloud.png", Vec2::new(84.0, 62.0), 0.0),
            ("map_lock.png", Vec2::new(13.0, 15.0), 10.0),
        ] {
            fog.spawn((
                FogImage,
                ImageNode::new(assets.load(image)),
                centered(Vec2::Y * y, size),
                Pickable::IGNORE,
            ));
        }
    });
}

/// Le panneau du haut : le niveau ou il se trouve.
fn add_card(
    screen: &mut ChildSpawnerCommands,
    art: &UiArt,
    assets: &AssetServer,
    count: usize,
    medals: usize,
) {
    // Sur toute la partie.
    let total = format!("Total : {medals} / {}", PER_LEVEL * count);
    let images: Vec<_> = (1..=count)
        .map(|number| match preview(number) {
            // Lissee, car affichee plus petite que le fichier.
            Some(image) => assets
                .load_builder()
                .with_settings(|settings: &mut ImageLoaderSettings| {
                    settings.sampler = ImageSampler::linear();
                })
                .load(image),
            None => Handle::default(),
        })
        .collect();
    screen
        .spawn((
            framed(art.panel.clone()),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(8.0),
                ..default()
            },
        ))
        .with_children(|frame| {
            frame
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(18.0),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(17.0)),
                    ..default()
                })
                .with_children(|card| {
                    card.spawn((
                        ImageNode::new(images[0].clone()),
                        CardImage(images),
                        Node {
                            width: Val::Px(PREVIEW.x),
                            height: Val::Px(PREVIEW.y),
                            ..default()
                        },
                    ));
                    card.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        width: Val::Px(380.0),
                        ..default()
                    })
                    .with_children(|lines| {
                        lines.spawn((CardName, label(" ", MEDIUM, Color::WHITE)));
                        lines.spawn((CardRecord, label(" ", MEDIUM, GOLD)));
                    });
                    card.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|column| {
                        column
                            .spawn((
                                CardMedals,
                                Node {
                                    column_gap: Val::Px(4.0),
                                    ..default()
                                },
                            ))
                            .with_children(|row| spawn_slots(row, art));
                        column.spawn(label(&total, SMALL, Color::WHITE));
                    });
                });
        });
}

const GOLD: Color = Color::srgb(1.0, 0.80, 0.16);

fn add_help(screen: &mut ChildSpawnerCommands, art: &UiArt) {
    let ink = Color::srgba_u8(35, 25, 40, 215);
    screen
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(12.0),
            top: Val::Px(12.0),
            ..default()
        })
        .with_children(|corner| {
            add_back(corner, art, 0, Vec2::new(200.0, 46.0));
        })
        // La souris repartie, Entree sert de nouveau a jouer.
        .observe(|_: On<PointerOut>, mut hovered: MessageWriter<Hovered>| {
            hovered.write(Hovered(1));
        });
    let hint = tr(
        "Flèches pour marcher, Entrée pour jouer",
        "Arrows to walk, Enter to play",
    );
    screen.spawn((
        ShownWithPad(false),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(12.0),
            padding: UiRect::axes(Val::Px(16.0), Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(ink),
        children![label(hint, MEDIUM, Color::WHITE)],
        Pickable::IGNORE,
    ));
    spawn_pad_bar(screen, art, true, ink);
}

/// La mini image du niveau (voir generate_previews.py), si elle existe.
pub fn preview(number: usize) -> Option<String> {
    let image = format!("previews/{number}.png");
    let file = FileAssetReader::get_base_path().join("assets").join(&image);
    file.exists().then_some(image)
}

/// Clavier et manette : marcher, jouer, ou revenir a l'accueil.
fn travel(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    pad: Res<Pad>,
    trail: Res<Trail>,
    mut journey: ResMut<Journey>,
    mut sfx: MessageWriter<Sfx>,
    mut actions: MessageWriter<Action>,
) {
    let dt = time.delta_secs();
    journey.refused = (journey.refused - dt).max(0.0);
    if keys.just_pressed(KeyCode::Escape) || pad.back {
        actions.write(Action::Home);
        return;
    }
    // KeyW = Z et KeyA = Q en AZERTY.
    let read = |pressed: &dyn Fn(KeyCode) -> bool| {
        let axis = |more: [KeyCode; 2], less: [KeyCode; 2]| {
            i32::from(more.into_iter().any(pressed)) - i32::from(less.into_iter().any(pressed))
        };
        IVec2::new(
            axis(
                [KeyCode::ArrowRight, KeyCode::KeyD],
                [KeyCode::ArrowLeft, KeyCode::KeyA],
            ),
            axis(
                [KeyCode::ArrowDown, KeyCode::KeyS],
                [KeyCode::ArrowUp, KeyCode::KeyW],
            ),
        )
    };
    let arrived = journey.walk(&trail, dt);
    if arrived {
        journey.store();
    }
    if journey.moving() {
        return;
    }
    let Some(stop) = journey.stop else {
        return;
    };
    // Une direction gardee enfoncee enchaine les etapes.
    let mut direction = read(&|key| keys.just_pressed(key)) + pad.step;
    if arrived && direction == IVec2::ZERO {
        direction = read(&|key| keys.pressed(key)) + pad.held;
    }
    if direction != IVec2::ZERO {
        if let Some(next) = trail.neighbor(stop, direction.signum()) {
            // Sans insister contre un niveau ferme en gardant la touche.
            if (next < journey.open || !arrived) && !journey.go(next) {
                sfx.write(Sfx::Pop);
            }
        }
    } else if keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]) || pad.confirm {
        actions.write(Action::StartLevel(stop + 1));
    }
}

/// Place le heros et son compagnon, et choisit leur image.
#[allow(clippy::type_complexity)]
fn show_travelers(
    time: Res<Time>,
    trail: Res<Trail>,
    journey: Res<Journey>,
    wardrobe: Res<Wardrobe>,
    hero: Single<(&mut Node, &mut Doll), (With<Traveler>, Without<Follower>)>,
    pet: Single<(&mut Node, &mut ImageNode, &mut Visibility), With<Follower>>,
) {
    let clock = time.elapsed_secs();
    let (mut node, mut doll) = hero.into_inner();
    let place = trail.at(journey.spot);
    (node.left, node.top) = (Val::Px(place.x * ZOOM), Val::Px(place.y * ZOOM));
    doll.left = journey.left;
    doll.image = if journey.moving() {
        pose::RUN + (clock * 18.0) as usize % pose::RUN_FRAMES
    } else {
        pose::IDLE + (clock * 4.5) as usize % pose::IDLE_FRAMES
    };

    let (mut node, mut image, mut visibility) = pet.into_inner();
    let Some(kind) = wardrobe.pet() else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    let at = trail.at(journey.pet);
    // Les unites du jeu sont des demi-pixels.
    let up = pet::height(kind, clock) / 2.0;
    node.left = Val::Px((at.x - 8.0) * ZOOM);
    node.top = Val::Px((at.y - 15.0 - up) * ZOOM);
    image.flip_x = if journey.moving() {
        journey.left
    } else {
        at.x > place.x
    };
    if let Some(atlas) = &mut image.texture_atlas {
        atlas.index = if journey.moving() {
            pet::walk(kind, clock)
        } else {
            pet::stand(kind, clock)
        };
    }
}

/// Les nuages flottent, tremblent si on force, et se dissipent.
fn lift_fog(
    mut commands: Commands,
    time: Res<Time>,
    journey: Res<Journey>,
    mut sfx: MessageWriter<Sfx>,
    mut fogs: Query<(Entity, &mut Fog, &mut UiTransform, &Children)>,
    mut images: Query<&mut ImageNode, With<FogImage>>,
) {
    let clock = time.elapsed_secs();
    for (entity, mut fog, mut transform, children) in &mut fogs {
        let drift = (clock * 0.9 + fog.stop as f32 * 1.7).sin() * 2.0;
        let shaken = journey.refused > REFUSED - 0.4 && fog.stop == journey.open;
        let shake = if shaken {
            (clock * 60.0).sin() * 6.0
        } else {
            0.0
        };
        transform.translation = Val2::px((drift + shake) * ZOOM / 2.0, 0.0);
        let Some(wait) = &mut fog.opening else {
            continue;
        };
        let before = *wait;
        *wait -= time.delta_secs();
        if before > 0.0 && *wait <= 0.0 {
            sfx.write(Sfx::Checkpoint);
        }
        let gone = (-*wait / OPEN_TIME).clamp(0.0, 1.0);
        transform.scale = Vec2::splat(1.0 + 0.5 * gone);
        for &child in children {
            if let Ok(mut image) = images.get_mut(child) {
                image.color.set_alpha(1.0 - gone);
            }
        }
        if gone >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn animate_map(time: Res<Time>, mut map: Single<&mut ImageNode, With<MapImage>>) {
    let rect = Some(map_rect(
        (time.elapsed_secs() * MAP_FPS) as usize % MAP_FRAMES,
    ));
    if map.rect != rect {
        map.rect = rect;
    }
}

fn update_card_medals(
    journey: Res<Journey>,
    medals: Res<Medals>,
    art: Res<UiArt>,
    row: Single<&Children, With<CardMedals>>,
    mut slots: Query<(&Slot, &mut ImageNode)>,
) {
    for &child in *row {
        if let Ok((slot, mut image)) = slots.get_mut(child) {
            fill_slot(slot, medals.get(journey.goal + 1), &mut image, &art);
        }
    }
}

fn update_card(
    journey: Res<Journey>,
    levels: Res<Levels>,
    best: Res<BestTimes>,
    image: Single<(&CardImage, &mut ImageNode)>,
    mut name: Single<&mut Text, With<CardName>>,
    record: Single<(&mut Text, &mut TextColor), (With<CardRecord>, Without<CardName>)>,
) {
    let number = journey.goal + 1;
    let title = levels.get(number).map_or("", |level| level.name());
    let (line, color) = if journey.refused > 0.0 {
        let last = journey.open;
        (
            tr(
                format!("Finis d'abord le niveau {last} !"),
                format!("Finish level {last} first!"),
            ),
            Color::srgb(1.0, 0.45, 0.4),
        )
    } else if let Some(tenths) = best.get(number) {
        let record = tr("Record :", "Best time:");
        (format!("{record} {}", format_time(tenths)), GOLD)
    } else if best.is_finished(number) {
        (tr("Terminé", "Finished").into(), GOLD)
    } else {
        (
            tr("Pas encore terminé", "Not finished yet").into(),
            Color::srgb(0.75, 0.7, 0.85),
        )
    };
    name.set_if_neq(Text(format!("{number}. {title}")));
    let (mut text, mut paint) = record.into_inner();
    text.set_if_neq(Text(line));
    paint.set_if_neq(TextColor(color));
    let (CardImage(images), mut shown) = image.into_inner();
    if let Some(wanted) = images.get(journey.goal)
        && shown.image != *wanted
    {
        shown.image = wanted.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un nouveau niveau sans mini image : relancer generate_previews.py.
    #[test]
    fn every_level_has_a_preview() {
        for (number, name) in Levels::load().names() {
            assert!(preview(number).is_some(), "{number}. {name}");
        }
    }

    /// Un nouveau niveau sans etape : l'ajouter dans assets/map.json.
    #[test]
    fn every_level_is_on_the_map() {
        let trail = Trail::load();
        assert_eq!(trail.places.len(), Levels::load().names().count());
        assert_eq!(trail.bends.len() + 1, trail.places.len());
    }

    /// Le nombre d'images est ecrit ici et dans generate_map.py.
    #[test]
    fn the_map_has_all_its_frames() {
        let file = FileAssetReader::get_base_path().join("assets/map.png");
        let bytes = std::fs::read(file).unwrap();
        let size = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
        let last = map_rect(MAP_FRAMES - 1).max.as_uvec2();
        assert_eq!((size(16), size(20)), (last.x, last.y));
    }

    /// Une fleche mene toujours a l'etape d'apres, et une autre a celle
    /// d'avant.
    #[test]
    fn arrows_follow_the_trail() {
        let trail = Trail::load();
        let arrows = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];
        for stop in 0..trail.places.len() {
            let ways = arrows.map(|arrow| trail.neighbor(stop, arrow));
            if stop + 1 < trail.places.len() {
                assert!(ways.contains(&Some(stop + 1)), "{stop} : {ways:?}");
            }
            if stop > 0 {
                assert!(ways.contains(&Some(stop - 1)), "{stop} : {ways:?}");
            }
        }
    }

    #[test]
    fn he_walks_but_not_past_a_locked_level() {
        let trail = Trail::load();
        let mut journey = Journey::default();
        journey.wait_at(3);
        journey.arrive(3, LEASH);
        assert_eq!(journey.stop, Some(2));
        assert!(!journey.go(3) && !journey.moving() && journey.refused > 0.0);
        assert!(journey.go(0) && journey.moving());
        let frames = (0..600).take_while(|_| !journey.walk(&trail, 1.0 / 60.0));
        assert!(frames.count() < 180, "trop lent");
        assert_eq!((journey.stop, journey.spot), (Some(0), 0.0));
        assert!((journey.pet - journey.spot).abs() <= LEASH);
        // Le meme endroit a la visite suivante.
        journey.arrive(4, LEASH);
        assert_eq!(journey.stop, Some(0));
    }

    /// Et non devant le dernier niveau ouvert.
    #[test]
    fn he_first_waits_where_the_game_is() {
        let levels = Levels::load();
        let mut best = BestTimes::default();
        assert_eq!(first_level(&levels, &best, None), 1);
        best.finish(1);
        assert_eq!(first_level(&levels, &best, None), 2);
        (1..=levels.names().count()).for_each(|level| best.finish(level));
        assert_eq!(first_level(&levels, &best, None), 1);
        let save = Save { level: 4, coins: 0 };
        assert_eq!(first_level(&levels, &best, Some(&save)), 4);
    }

    #[test]
    fn levels_unlock_one_by_one() {
        let levels = Levels::load();
        let count = levels.names().count();
        let mut best = BestTimes::default();
        assert_eq!(unlocked(&levels, &best, None), 1);
        best.improve(1, 200);
        best.improve(2, 200);
        assert_eq!(unlocked(&levels, &best, None), 3);
        let save = Save { level: 5, coins: 0 };
        assert_eq!(unlocked(&levels, &best, Some(&save)), 5);
        best.improve(count, 200);
        assert_eq!(unlocked(&levels, &best, None), count);
    }
}
