//! Le choix du niveau : une carte en relief ou le heros marche d'etape en
//! etape, suivi par la camera. Elle est dessinee par generate_map.py ; le chemin
//! est dans assets/map/trails.json. Une fois toutes les grosses pieces trouvees,
//! un portail mene a la carte secrete (generate_secret_map.py).

use bevy::{
    asset::io::file::FileAssetReader,
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
    window::PrimaryWindow,
};
use serde::Deserialize;

use crate::{
    art::Art,
    debug::Debug,
    disk,
    game::Game,
    gamepad::{Pad, spawn_menu_bar},
    hero::pose,
    lang::tr,
    level::{CUSTOM, Levels, SECRET, tag},
    medal::{self, Medals, PER_LEVEL, Slot, fill_slot, spawn_slots},
    menu::{Action, AppState, Hovered, Selection, add_back},
    pet,
    players::player_path,
    save::{Save, write_json},
    shop::{Doll, OutfitArt, Wardrobe, spawn_doll},
    sound::Sfx,
    times::{BestTimes, format_time},
    ui::{MEDIUM, SMALL, UiArt, label},
};

/// Le niveau devant lequel il attend, d'un lancement du jeu a l'autre.
const FILE: &str = "map.json";

/// Pixels de la carte -> pixels de l'interface. Kitsu a la meme finesse.
const ZOOM: f32 = 2.0;
/// Plus grande que l'ecran : la camera la parcourt.
const MAP: Vec2 = Vec2::new(1024.0, 620.0);
/// Les images de sea.png et night.png, par ligne.
const SEA_COLUMNS: usize = 4;
/// Une case de life.png : 24 images par ligne, une ligne par etape. L'etape est
/// au milieu, a 12 pixels du bas.
const LIFE: Vec2 = Vec2::new(150.0, 188.0);
const LIFE_FRAMES: usize = 24;
const LIFE_FEET: f32 = 12.0;
/// La duree des boucles.
const SEA_LOOP: f32 = 3.0;
const LIFE_LOOP: f32 = 3.0;

/// La camera rejoint Kitsu a ce rythme. Il est un peu sous le milieu de l'ecran,
/// a cause du panneau.
const FOLLOW: f32 = 4.0;
const HERO_DROP: f32 = 50.0;
/// Au bord de l'ecran, la souris fait voir la carte plus loin.
const LOOK: Vec2 = Vec2::new(480.0, 260.0);
const LOOK_EDGE: f32 = 0.45;

/// Des nuages entre la carte et l'oeil : ils passent plus vite que le sol, et
/// leur ombre glisse dessus. (Leur place dans la carte, et leur image.)
const PUFFS: [(Vec2, usize); 5] = [
    (Vec2::new(90.0, 60.0), 0),
    (Vec2::new(420.0, 250.0), 1),
    (Vec2::new(760.0, 110.0), 2),
    (Vec2::new(980.0, 400.0), 0),
    (Vec2::new(200.0, 500.0), 2),
];
const PUFF: Vec2 = Vec2::new(120.0, 52.0);
const PUFF_NEAR: f32 = 1.35;
const PUFF_ZOOM: f32 = 3.0;
const PUFF_SHADOW: Vec2 = Vec2::new(60.0, 110.0);
const WIND: f32 = 9.0;
const BIRD: Vec2 = Vec2::new(14.0, 9.0);

/// Vitesse de marche, en pixels de la carte par seconde. Un clic sur une etape
/// lointaine fait courir.
const WALK: f32 = 230.0;
const HURRY: f32 = 180.0;
/// Le compagnon suit a cette distance, en etapes.
const LEASH: f32 = 0.24;
/// La meme, derriere les neuf queues.
const TAILS_LEASH: f32 = 0.36;
/// Sa taille, en pixels de l'interface : ses images font 16 pixels.
const PET: f32 = 48.0;
/// Points dessines entre deux etapes.
const DOTS: usize = 16;

/// Pendant ce temps, le cadenas tremble et le panneau dit pourquoi.
const REFUSED: f32 = 1.6;
/// Un nouveau niveau : attente, puis le nuage se dissipe.
const OPEN_WAIT: f32 = 0.9;
const OPEN_TIME: f32 = 0.9;

/// La traversee du portail : la moitie pour l'aller au noir.
const WARP: f32 = 1.0;
/// Les images de portal.png : eteint, puis allume.
const PORTAL: Vec2 = Vec2::new(60.0, 72.0);
const PORTAL_FRAMES: usize = 8;
/// La carte tremble quand il s'allume.
const QUAKE: f32 = 1.2;

const PREVIEW: Vec2 = Vec2::new(152.0, 80.0);

/// Les deux cartes. Le portail est la derniere etape de l'une, et la premiere
/// de l'autre.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
enum World {
    #[default]
    Adventure,
    Secret,
}

impl World {
    /// Ou est ce niveau.
    fn find(level: usize) -> (Self, usize) {
        match level.checked_sub(SECRET) {
            Some(rank) => (Self::Secret, rank),
            None => (Self::Adventure, level - 1),
        }
    }

    /// Le niveau de cette etape, ou rien si c'est le portail.
    fn level(self, stop: usize) -> Option<usize> {
        match self {
            Self::Adventure => (stop < medal::ALL / PER_LEVEL).then_some(stop + 1),
            Self::Secret => (stop > 0).then_some(SECRET + stop),
        }
    }

    /// Le nombre d'images de la mer, ou des etoiles.
    fn frames(self) -> usize {
        match self {
            Self::Adventure => 12,
            Self::Secret => 8,
        }
    }

    /// Dans la nuit, les nuages sont violets.
    fn clouds(self) -> Color {
        match self {
            Self::Adventure => Color::WHITE,
            Self::Secret => Color::srgb(0.62, 0.55, 0.92),
        }
    }

    /// Autour de l'image, sur un ecran tres large.
    fn around(self) -> Color {
        match self {
            Self::Adventure => Color::srgb_u8(47, 143, 208),
            Self::Secret => Color::srgb_u8(24, 18, 56),
        }
    }
}

#[derive(Resource, Deserialize)]
struct Trails {
    adventure: Trail,
    secret: Trail,
}

impl Trails {
    fn load() -> Self {
        serde_json::from_str(include_str!("../assets/map/trails.json"))
            .expect("trails.json est valide")
    }

    fn of(&self, world: World) -> &Trail {
        match world {
            World::Adventure => &self.adventure,
            World::Secret => &self.secret,
        }
    }
}

/// Le chemin : les etapes, et le point qui courbe chaque trajet.
#[derive(Deserialize)]
struct Trail {
    places: Vec<Vec2>,
    bends: Vec<Vec2>,
}

impl Trail {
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
    world: World,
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
    /// Etapes ouvertes, et ce nombre a la visite d'avant, sur chaque carte.
    open: usize,
    seen: [Option<usize>; 2],
    refused: f32,
    /// L'etape fermee qu'il a demandee.
    wanted: usize,
    /// Il traverse le portail, depuis ce temps.
    warp: Option<f32>,
    /// "Nouvelle partie" : le niveau 1 la commencera. L'ancienne sauvegarde
    /// reste la tant qu'il n'est pas fini.
    pub fresh: bool,
}

impl Journey {
    /// Il attendra sur ce niveau a la prochaine visite.
    pub fn wait_at(&mut self, level: usize) {
        let (world, stop) = World::find(level);
        (self.world, self.stop) = (world, Some(stop));
    }

    /// Retient sa place pour le prochain lancement.
    fn store(&self) {
        // Devant le portail, on retient le niveau d'avant.
        if let Some(level) = self.stop.and_then(|stop| self.world.level(stop))
            && let Err(error) = write_json(FILE, &level)
        {
            warn!("Impossible d'enregistrer la place sur la carte : {error}");
        }
    }

    /// Oublie tout, comme avant la premiere visite.
    pub fn erase(&mut self) {
        *self = Self::default();
        if let Err(error) = disk::remove(&player_path(FILE)) {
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
        if self.warp.is_some() {
            return true;
        }
        if stop >= self.open {
            (self.refused, self.wanted) = (REFUSED, stop);
            return false;
        }
        self.goal = stop;
        self.refused = 0.0;
        true
    }

    /// Entre dans l'etape ou il est : un niveau a lancer, ou le portail.
    fn enter(&mut self) -> Option<usize> {
        let stop = self.stop.filter(|_| self.warp.is_none())?;
        let level = self.world.level(stop);
        if level.is_none() {
            self.warp = Some(0.0);
        }
        level
    }

    pub fn in_secret(&self) -> bool {
        self.world == World::Secret
    }

    /// "Retour" : de la carte secrete, il reprend le portail, ou qu'il soit.
    /// Faux s'il est deja sur la grande carte.
    pub fn leaves_secret(&mut self) -> bool {
        if self.warp.is_none() && self.world == World::Secret {
            self.warp = Some(0.0);
        }
        self.warp.is_some()
    }

    /// De l'autre cote du portail.
    fn cross(&mut self) {
        (self.world, self.stop) = match self.world {
            World::Adventure => (World::Secret, Some(0)),
            World::Secret => (World::Adventure, Some(medal::ALL / PER_LEVEL)),
        };
    }
}

/// Chargees au lancement : elles sont grandes, et doivent etre pretes a
/// l'ouverture.
#[derive(Resource)]
struct MapArt {
    nodes: Handle<Image>,
    pips: Handle<Image>,
    marker: Handle<Image>,
    cloud: Handle<Image>,
    lock: Handle<Image>,
    puff: Handle<Image>,
    birds: Handle<Image>,
    card: Handle<Image>,
}

impl MapArt {
    fn load(assets: &AssetServer) -> Self {
        let load = |name: &str| assets.load(format!("map/{name}.png"));
        Self {
            nodes: load("nodes"),
            pips: load("pips"),
            marker: load("marker"),
            cloud: load("cloud"),
            lock: load("lock"),
            puff: load("puff"),
            birds: load("birds"),
            card: load("card"),
        }
    }
}

/// Tout l'ecran de la carte.
#[derive(Component)]
struct MapScreen;
/// Le sol, et tout ce qui est pose dessus.
#[derive(Component)]
struct MapImage;
/// L'endroit de la carte au milieu de l'ecran, en pixels de l'interface. Vide a
/// l'ouverture : la camera est tout de suite sur Kitsu.
#[derive(Component, Default)]
struct Lens(Option<Vec2>);
/// La mer, ou les etoiles.
#[derive(Component)]
struct Sea;
/// Ce qui bouge autour de cette etape.
#[derive(Component)]
struct Life(usize);
/// Un nuage qui passe ; son ombre est sur le sol.
#[derive(Component)]
struct Puff {
    home: Vec2,
    shadow: bool,
}
#[derive(Component)]
struct Bird(usize);
/// La fleche au-dessus du prochain niveau a finir.
#[derive(Component)]
struct Marker(usize);
/// Le noir pendant la traversee.
#[derive(Component)]
struct Veil;
/// Le portail ; le temps avant qu'il s'allume.
#[derive(Component)]
struct Gate {
    lit: bool,
    opening: Option<f32>,
}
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
        let art = MapArt::load(app.world().resource::<AssetServer>());
        app.insert_resource(art)
            .insert_resource(Trails::load())
            .init_resource::<Journey>()
            .add_systems(OnEnter(AppState::LevelSelect), spawn_map)
            .add_systems(
                OnExit(AppState::LevelSelect),
                |mut journey: ResMut<Journey>| {
                    journey.warp = None;
                },
            )
            .add_systems(OnEnter(AppState::Playing), remember_level)
            .add_systems(
                Update,
                (
                    travel,
                    show_travelers,
                    lift_fog,
                    follow_hero,
                    animate_map,
                    drift_clouds,
                    animate_gate,
                    update_card,
                    update_card_medals,
                    cross_portal,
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
    (best, medals): (Res<BestTimes>, Res<Medals>),
    mut journey: ResMut<Journey>,
) {
    if game.level >= CUSTOM {
        return;
    }
    journey.wait_at(game.level);
    journey.store();
    // Partie lancee sans passer par la carte : elle saura quand meme ce qui
    // s'est ouvert entre-temps.
    let world = journey.world;
    if journey.seen[world as usize].is_none() {
        let open = open_stops(world, &levels, &best, &medals);
        journey.seen[world as usize] = Some(open);
    }
}

/// Le nombre d'etapes ouvertes sur cette carte, portail compris.
fn open_stops(world: World, levels: &Levels, best: &BestTimes, medals: &Medals) -> usize {
    match world {
        World::Adventure if medals.open_portal() => levels.names().count() + 1,
        World::Adventure => unlocked(levels, best, Save::load(levels).as_ref()),
        World::Secret => {
            let finished = levels.secrets().take_while(|&n| best.is_finished(n));
            1 + (finished.count() + 1).min(levels.secrets().count())
        }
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
    disk::read(&player_path(FILE)).filter(|&level: &usize| level > 0)
}

/// Le niveau ou en est l'aventure, rien si elle n'a jamais commence. La partie
/// est effacee quand le jeu est fini, mais pas ce qu'on y a fait : on reprend
/// alors au dernier niveau, sans rechoisir la difficulte.
pub fn current_level(levels: &Levels, best: &BestTimes, save: Option<&Save>) -> Option<usize> {
    let started = levels.names().any(|(level, _)| best.is_finished(level));
    save.map(|save| save.level)
        .or_else(|| started.then(|| unlocked(levels, best, None)))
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
    trails: Res<Trails>,
    picture: Res<MapArt>,
    mut journey: ResMut<Journey>,
    wardrobe: Res<Wardrobe>,
) {
    let save = Save::load(&levels);
    if journey.stop.is_none() {
        let level = stored_level().unwrap_or_else(|| first_level(&levels, &best, save.as_ref()));
        journey.wait_at(level);
    }
    // Les grosses pieces ont pu etre effacees depuis.
    if journey.world == World::Secret && !medals.open_portal() && !debug.opens_map() {
        journey.wait_at(levels.names().count());
    }
    let world = journey.world;
    let trail = trails.of(world);
    let count = trail.places.len();
    let open = match world {
        World::Adventure if debug.opens_map() => count,
        World::Secret if debug.opens_map() => 1 + levels.secrets().count(),
        _ => open_stops(world, &levels, &best, &medals),
    }
    .min(count);
    let leash = if wardrobe.has_tails() {
        TAILS_LEASH
    } else {
        LEASH
    };
    journey.arrive(open, leash);
    // Ce qui s'est ouvert depuis la derniere visite s'ouvre sous nos yeux.
    let seen = journey.seen[world as usize].replace(open).unwrap_or(open);

    // Seul "Retour" est un bouton, choisi en le survolant.
    commands.insert_resource(Selection::at(1));
    commands
        .spawn((
            MapScreen,
            DespawnOnExit(AppState::LevelSelect),
            GlobalZIndex(1),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(world.around()),
        ))
        .with_children(|screen| {
            let size = MAP * ZOOM;
            // Le sol, la mer ou les etoiles, et ce qui bouge.
            let [land, sea, life] = &match world {
                World::Adventure => ["land", "sea", "life"],
                World::Secret => ["secret", "night", "secret_life"],
            }
            .map(|name| assets.load::<Image>(format!("map/{name}.png")));
            screen
                .spawn((
                    MapImage,
                    Lens::default(),
                    ImageNode::new(land.clone()),
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Px(size.x),
                        height: Val::Px(size.y),
                        ..default()
                    },
                ))
                .with_children(|map| {
                    map.spawn((
                        Sea,
                        ImageNode::new(sea.clone()).with_rect(sea_rect(0)),
                        centered(MAP / 2.0, MAP),
                        Pickable::IGNORE,
                    ));
                    add_dots(map, trail, count, open);
                    // Ce qui est devant recouvre ce qui est derriere.
                    let mut order: Vec<_> = (0..open).collect();
                    order.sort_by(|&a, &b| trail.places[a].y.total_cmp(&trail.places[b].y));
                    for stop in order {
                        if world.level(stop).is_some() {
                            let feet = Vec2::Y * (LIFE.y / 2.0 - LIFE_FEET);
                            map.spawn((
                                Life(stop),
                                ImageNode::new(life.clone()).with_rect(life_rect(stop, 0)),
                                centered(trail.places[stop] - feet, LIFE),
                                Pickable::IGNORE,
                            ));
                        }
                    }
                    let seen = seen.min(open);
                    for stop in 0..count {
                        let Some(level) = world.level(stop) else {
                            let opening = (stop < open && stop >= seen).then_some(OPEN_WAIT);
                            add_gate(map, &assets, trail.places[stop], stop, stop < open, opening);
                            continue;
                        };
                        let boss = levels.get(level).is_some_and(|level| level.has_boss());
                        let done = best.is_finished(level);
                        let look = match (stop < open, done) {
                            (false, _) => 0,
                            (true, false) => 1,
                            (true, true) => 2,
                        } + if boss { 3 } else { 0 };
                        let taken = (stop < open).then(|| medals.get(level));
                        add_stop(map, &picture, trail.places[stop], stop, look, taken);
                    }
                    let next = (0..open).find(|&stop| {
                        let level = world.level(stop);
                        level.is_some_and(|level| !best.is_finished(level))
                    });
                    if let Some(stop) = next {
                        let size = Vec2::new(19.0, 22.0);
                        map.spawn((
                            Marker(stop),
                            ImageNode::new(picture.marker.clone()),
                            centered(trail.places[stop] - Vec2::Y * 30.0, size),
                            Pickable::IGNORE,
                        ));
                    }
                    map.spawn((
                        Follower,
                        ImageNode::from_atlas_image(
                            sprites.pets.image.clone(),
                            sprites.pets.layout.clone().into(),
                        ),
                        Node {
                            position_type: PositionType::Absolute,
                            width: Val::Px(PET),
                            height: Val::Px(PET),
                            ..default()
                        },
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
                    // L'un apres l'autre, sans trainer s'il y en a beaucoup.
                    let pause = (1.5 / (open - seen).max(1) as f32).min(0.3);
                    for stop in (seen..count).filter(|&stop| world.level(stop).is_some()) {
                        let opening =
                            (stop < open).then(|| OPEN_WAIT + pause * (stop - seen) as f32);
                        add_fog(map, &picture, trail.places[stop], stop, opening, world);
                    }
                    if world == World::Adventure {
                        add_puffs(map, &picture, world, true);
                        for bird in 0..5 {
                            map.spawn((
                                Bird(bird),
                                ImageNode::new(picture.birds.clone()).with_rect(bird_rect(0)),
                                centered(Vec2::ZERO, BIRD),
                                Pickable::IGNORE,
                            ));
                        }
                    }
                });
            add_puffs(screen, &picture, world, false);
            let (taken, among) = match world {
                World::Adventure => (medals.total(), medal::ALL),
                World::Secret => {
                    let all = PER_LEVEL * levels.secrets().count();
                    (medals.secret_total(), all)
                }
            };
            let total = format!("Total : {taken} / {among}");
            add_card(screen, (&art, &picture), &assets, world, count, &total);
            add_help(screen, &art);
        });
}

/// Une image de sea.png ou de night.png.
fn sea_rect(frame: usize) -> Rect {
    let cell = UVec2::new((frame % SEA_COLUMNS) as u32, (frame / SEA_COLUMNS) as u32);
    let min = cell.as_vec2() * MAP;
    Rect::from_corners(min, min + MAP)
}

fn life_rect(stop: usize, frame: usize) -> Rect {
    let min = Vec2::new(frame as f32, stop as f32) * LIFE;
    Rect::from_corners(min, min + LIFE)
}

fn bird_rect(frame: usize) -> Rect {
    let min = Vec2::X * frame as f32 * BIRD.x;
    Rect::from_corners(min, min + BIRD)
}

/// Les nuages qui passent, ou leurs ombres.
fn add_puffs(parent: &mut ChildSpawnerCommands, art: &MapArt, world: World, shadow: bool) {
    for (home, look) in PUFFS {
        let min = Vec2::X * look as f32 * PUFF.x;
        let (color, zoom) = if shadow {
            (Color::srgba(0.0, 0.05, 0.25, 0.2), ZOOM)
        } else {
            (world.clouds(), PUFF_ZOOM)
        };
        parent.spawn((
            Puff { home, shadow },
            ImageNode::new(art.puff.clone())
                .with_rect(Rect::from_corners(min, min + PUFF))
                .with_color(color),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(PUFF.x * zoom),
                height: Val::Px(PUFF.y * zoom),
                ..default()
            },
            Pickable::IGNORE,
        ));
    }
}

fn add_dots(map: &mut ChildSpawnerCommands, trail: &Trail, count: usize, open: usize) {
    for leg in 0..count.saturating_sub(1) {
        let color = if leg + 1 < open {
            Color::srgb(1.0, 0.95, 0.75)
        } else {
            Color::srgba(0.14, 0.1, 0.2, 0.45)
        };
        // Pas sous les socles.
        for i in 2..DOTS - 1 {
            let at = trail.at(leg as f32 + i as f32 / DOTS as f32).round();
            map.spawn((
                centered(at, Vec2::new(4.0, 2.0)),
                BackgroundColor(color),
                Pickable::IGNORE,
            ));
        }
    }
}

/// `look` : l'image de nodes.png (ferme, a faire, fini ; puis les boss).
/// `taken` : ses grosses pieces, s'il est ouvert.
fn add_stop(
    map: &mut ChildSpawnerCommands,
    art: &MapArt,
    at: Vec2,
    stop: usize,
    look: usize,
    taken: Option<[bool; PER_LEVEL]>,
) {
    // Un clic sur le decor, derriere le socle, compte aussi.
    let area = Vec2::new(110.0, 90.0);
    let middle = Vec2::new(area.x / 2.0, area.y - 22.0);
    let size = Vec2::new(34.0, 26.0);
    let min = Vec2::X * look as f32 * size.x;
    map.spawn(centered(at + Vec2::Y * (area.y / 2.0 - middle.y), area))
        .with_children(|place| {
            place.spawn((
                ImageNode::new(art.nodes.clone()).with_rect(Rect::from_corners(min, min + size)),
                centered(middle + Vec2::Y, size),
                Pickable::IGNORE,
            ));
            for (i, taken) in taken.into_iter().flatten().enumerate() {
                let size = Vec2::splat(9.0);
                let min = Vec2::X * if taken { size.x } else { 0.0 };
                let across = 11.0 * (i as f32 - (PER_LEVEL as f32 - 1.0) / 2.0);
                place.spawn((
                    ImageNode::new(art.pips.clone()).with_rect(Rect::from_corners(min, min + size)),
                    centered(middle + Vec2::new(across, 17.0), size),
                    Pickable::IGNORE,
                ));
            }
        })
        .observe(
            move |_: On<PointerClick>,
                  mut journey: ResMut<Journey>,
                  mut sfx: MessageWriter<Sfx>,
                  mut actions: MessageWriter<Action>| {
                if journey.stop == Some(stop) && !journey.moving() {
                    let level = journey.enter();
                    actions.write_batch(level.map(Action::StartLevel));
                } else {
                    let left = journey.go(stop);
                    sfx.write(if left { Sfx::Select } else { Sfx::Pop });
                }
            },
        );
}

fn add_fog(
    map: &mut ChildSpawnerCommands,
    art: &MapArt,
    at: Vec2,
    stop: usize,
    opening: Option<f32>,
    world: World,
) {
    let tint = world.clouds();
    // Il couvre l'etape, et surtout son decor, au-dessus.
    let place = at - Vec2::Y * 38.0;
    map.spawn((
        Fog { stop, opening },
        centered(place, Vec2::ZERO),
        Pickable::IGNORE,
    ))
    .with_children(|fog| {
        for (image, size, y, tint) in [
            (&art.cloud, Vec2::new(172.0, 128.0), 0.0, tint),
            (&art.lock, Vec2::new(24.0, 28.0), 8.0, Color::WHITE),
        ] {
            fog.spawn((
                FogImage,
                ImageNode::new(image.clone()).with_color(tint),
                centered(Vec2::Y * y, size),
                Pickable::IGNORE,
            ));
        }
    });
}

/// Le portail entre les deux cartes. Il se clique comme une etape.
fn add_gate(
    map: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    at: Vec2,
    stop: usize,
    lit: bool,
    opening: Option<f32>,
) {
    map.spawn((
        Gate { lit, opening },
        ImageNode::new(assets.load("portal.png")).with_rect(gate_rect(0)),
        // Ses pieds sont sur l'etape.
        centered(at - Vec2::Y * (PORTAL.y / 2.0 - 8.0), PORTAL),
    ))
    .observe(
        move |_: On<PointerClick>, mut journey: ResMut<Journey>, mut sfx: MessageWriter<Sfx>| {
            if journey.stop == Some(stop) && !journey.moving() {
                journey.enter();
            } else {
                let left = journey.go(stop);
                sfx.write(if left { Sfx::Select } else { Sfx::Pop });
            }
        },
    );
}

fn gate_rect(frame: usize) -> Rect {
    let min = Vec2::new(frame as f32 * (PORTAL.x + 2.0) + 1.0, 1.0);
    Rect::from_corners(min, min + PORTAL)
}

/// Il tremble si on force, s'allume en secouant la carte, puis tourne.
fn animate_gate(
    time: Res<Time>,
    journey: Res<Journey>,
    mut sfx: MessageWriter<Sfx>,
    mut gates: Query<(&mut Gate, &mut ImageNode, &mut UiTransform), Without<MapImage>>,
    mut map: Single<&mut UiTransform, With<MapImage>>,
) {
    let clock = time.elapsed_secs();
    for (mut gate, mut image, mut transform) in &mut gates {
        let shaken =
            journey.refused > REFUSED - 0.4 && journey.world.level(journey.wanted).is_none();
        let mut shake = if shaken {
            (clock * 60.0).sin() * 6.0
        } else {
            0.0
        };
        let mut lit = gate.lit;
        if let Some(wait) = &mut gate.opening {
            let before = *wait;
            *wait -= time.delta_secs();
            if before == OPEN_WAIT {
                sfx.write(Sfx::Thunder);
            }
            // La carte tremble d'abord, puis il s'allume d'un coup.
            let left = (*wait + QUAKE - OPEN_WAIT + 0.3).clamp(0.0, 1.0);
            shake = (clock * 70.0).sin() * 8.0 * left;
            map.translation = Val2::px(shake, (clock * 83.0).cos() * 5.0 * left);
            lit = *wait <= 0.0;
            if before > 0.0 && lit {
                sfx.write(Sfx::Portal);
            }
            let pop = (1.0 + *wait / 0.4).clamp(0.0, 1.0);
            transform.scale = Vec2::splat(if lit { 1.0 + 0.4 * pop } else { 1.0 });
            if *wait < -1.0 {
                gate.opening = None;
                map.translation = Val2::ZERO;
            }
        }
        transform.translation = Val2::px(shake, 0.0);
        let frame = if lit {
            1 + (clock * 10.0) as usize % PORTAL_FRAMES
        } else {
            0
        };
        let rect = Some(gate_rect(frame));
        if image.rect != rect {
            image.rect = rect;
        }
    }
}

/// Il entre dans le portail : tout devient noir, et l'autre carte apparait.
fn cross_portal(
    mut commands: Commands,
    time: Res<Time>,
    mut journey: ResMut<Journey>,
    screen: Single<Entity, With<MapScreen>>,
    veil: Option<Single<(Entity, &mut BackgroundColor), With<Veil>>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let Some(before) = journey.warp else {
        return;
    };
    let now = before + time.delta_secs();
    journey.warp = Some(now);
    let Some(veil) = veil else {
        sfx.write(Sfx::Portal);
        commands.spawn((
            Veil,
            DespawnOnExit(AppState::LevelSelect),
            GlobalZIndex(2),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ));
        return;
    };
    let (veil, mut color) = veil.into_inner();
    let half = WARP / 2.0;
    let dark = 1.0 - ((now - half) / half).abs();
    color.0 = Color::srgba(0.09, 0.05, 0.2, (dark * 1.6).clamp(0.0, 1.0));
    if before < half && now >= half {
        journey.cross();
        color.0.set_alpha(1.0);
        commands.entity(*screen).despawn();
        commands.run_system_cached(spawn_map);
    }
    if now >= WARP {
        journey.warp = None;
        commands.entity(veil).despawn();
    }
}

/// Le panneau du haut : le niveau ou il se trouve.
fn add_card(
    screen: &mut ChildSpawnerCommands,
    (art, picture): (&UiArt, &MapArt),
    assets: &AssetServer,
    world: World,
    count: usize,
    total: &str,
) {
    let images: Vec<_> = (0..count)
        .map(|stop| match world.level(stop) {
            Some(number) => preview(number),
            None => Some("previews/portal.png".into()),
        })
        .map(|picture| match picture {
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
            // Du bois et des coins de laiton, comme dans les autres menus.
            ImageNode {
                image: picture.card.clone(),
                image_mode: NodeImageMode::Sliced(TextureSlicer {
                    border: BorderRect::all(24.0),
                    ..default()
                }),
                ..default()
            },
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
                    padding: UiRect::axes(Val::Px(26.0), Val::Px(21.0)),
                    ..default()
                })
                .with_children(|card| {
                    card.spawn((
                        ImageNode::new(images[0].clone()),
                        CardImage(images),
                        Node {
                            width: Val::Px(PREVIEW.x),
                            height: Val::Px(PREVIEW.y),
                            border: UiRect::all(Val::Px(3.0)),
                            box_sizing: BoxSizing::ContentBox,
                            ..default()
                        },
                        BorderColor::all(INK),
                    ));
                    card.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        width: Val::Px(350.0),
                        row_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|lines| {
                        lines.spawn((CardName, label(" ", MEDIUM, INK)));
                        lines.spawn((CardRecord, label(" ", MEDIUM, RECORD)));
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
                        column.spawn(label(total, SMALL, INK));
                    });
                });
        });
}

/// Les encres du parchemin.
const INK: Color = Color::srgb(0.17, 0.11, 0.18);
const RECORD: Color = Color::srgb(0.68, 0.36, 0.04);
const FAINT: Color = Color::srgb(0.45, 0.38, 0.42);
const WARNING: Color = Color::srgb(0.78, 0.14, 0.12);

fn add_help(screen: &mut ChildSpawnerCommands, art: &UiArt) {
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
    spawn_menu_bar(screen, art, true);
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
    trails: Res<Trails>,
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
    if journey.warp.is_some() {
        return;
    }
    let trail = trails.of(journey.world);
    let arrived = journey.walk(trail, dt);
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
            if next < journey.open || !arrived {
                let left = journey.go(next);
                sfx.write(if left { Sfx::Select } else { Sfx::Pop });
            }
        }
    } else if keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]) || pad.confirm {
        let level = journey.enter();
        actions.write_batch(level.map(Action::StartLevel));
    }
}

/// Place le heros et son compagnon, et choisit leur image.
#[allow(clippy::type_complexity)]
fn show_travelers(
    time: Res<Time>,
    trails: Res<Trails>,
    journey: Res<Journey>,
    wardrobe: Res<Wardrobe>,
    hero: Single<(&mut Node, &mut Doll), (With<Traveler>, Without<Follower>)>,
    pet: Single<(&mut Node, &mut ImageNode, &mut Visibility), With<Follower>>,
    opened: Query<(), Added<Follower>>,
    mut arrived: Local<f32>,
) {
    let clock = time.elapsed_secs();
    if journey.moving() || !opened.is_empty() {
        *arrived = clock;
    }
    let trail = trails.of(journey.world);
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
    // Arrive, il joue, puis s'endort.
    let (pose, up) = if journey.moving() {
        (pet::walk(kind, clock), pet::height(kind, clock))
    } else {
        pet::rest(kind, clock, clock - *arrived)
    };
    let up = up * PET / 32.0;
    node.left = Val::Px(at.x * ZOOM - PET / 2.0);
    node.top = Val::Px(at.y * ZOOM - PET * 15.0 / 16.0 - up);
    image.flip_x = if journey.moving() {
        journey.left
    } else {
        at.x > place.x
    };
    if let Some(atlas) = &mut image.texture_atlas {
        atlas.index = pose;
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
        let shaken = journey.refused > REFUSED - 0.4 && fog.stop == journey.wanted;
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

/// Le coin de la carte a l'ecran, si `at` doit etre au milieu : sans jamais
/// montrer ce qu'il y a autour, sauf si l'ecran est plus grand qu'elle.
fn frame_map(at: Vec2, screen: Vec2) -> (Vec2, Vec2) {
    let (half, size) = (screen / 2.0, MAP * ZOOM);
    let middle = |at: f32, half: f32, size: f32| {
        if half * 2.0 >= size {
            size / 2.0
        } else {
            at.clamp(half, size - half)
        }
    };
    let at = Vec2::new(middle(at.x, half.x, size.x), middle(at.y, half.y, size.y));
    (at, half - at)
}

/// La camera suit Kitsu. La souris, pres d'un bord, fait regarder plus loin.
fn follow_hero(
    time: Res<Time>,
    trails: Res<Trails>,
    journey: Res<Journey>,
    scale: Res<UiScale>,
    window: Single<&Window, With<PrimaryWindow>>,
    keys: Res<ButtonInput<KeyCode>>,
    pad: Res<Pad>,
    mut mouse: MessageReader<CursorMoved>,
    mut looking: Local<bool>,
    map: Single<(&mut Node, &mut Lens), With<MapImage>>,
) {
    let screen = window.size() / scale.0.max(0.01);
    if mouse.read().last().is_some() {
        *looking = true;
    }
    if keys.get_just_pressed().next().is_some() || pad.step != IVec2::ZERO {
        *looking = false;
    }
    let hero = trails.of(journey.world).at(journey.spot) * ZOOM;
    let (mut goal, _) = frame_map(hero - Vec2::Y * HERO_DROP, screen);
    if let Some(cursor) = window.cursor_position().filter(|_| *looking) {
        let from = (cursor / window.size() * 2.0 - 1.0).clamp(Vec2::NEG_ONE, Vec2::ONE);
        let past = (from.abs() - LOOK_EDGE).max(Vec2::ZERO) / (1.0 - LOOK_EDGE);
        goal += past * from.signum() * LOOK;
    }
    let (goal, _) = frame_map(goal, screen);
    let (mut node, mut lens) = map.into_inner();
    let part = 1.0 - (-FOLLOW * time.delta_secs()).exp();
    let at = lens.0.map_or(goal, |at| at.lerp(goal, part));
    lens.0 = Some(at);
    let (_, corner) = frame_map(at, screen);
    (node.left, node.top) = (Val::Px(corner.x.round()), Val::Px(corner.y.round()));
}

fn animate_map(
    time: Res<Time>,
    journey: Res<Journey>,
    mut sea: Single<&mut ImageNode, With<Sea>>,
    mut lives: Query<(&Life, &mut ImageNode), Without<Sea>>,
    mut markers: Query<(&Marker, &mut UiTransform, &mut Visibility)>,
) {
    let clock = time.elapsed_secs();
    let show = |image: &mut Mut<ImageNode>, rect: Rect| {
        if image.rect != Some(rect) {
            image.rect = Some(rect);
        }
    };
    let turn = |long: f32, frames: usize| (clock / long * frames as f32) as usize % frames;
    let frame = turn(SEA_LOOP, journey.world.frames());
    show(&mut sea, sea_rect(frame));
    for (life, mut image) in &mut lives {
        // Pas tous au meme instant.
        let frame = (turn(LIFE_LOOP, LIFE_FRAMES) + life.0 * 7) % LIFE_FRAMES;
        show(&mut image, life_rect(life.0, frame));
    }
    for (marker, mut transform, mut visibility) in &mut markers {
        let hop = (clock * 4.0).sin().abs() * 5.0;
        transform.translation = Val2::px(0.0, -(hop * ZOOM / 2.0).round() * 2.0);
        // Kitsu dessus, elle ne sert plus.
        let here = (journey.spot - marker.0 as f32).abs() < 0.3;
        visibility.set_if_neq(if here {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// Le vent pousse les nuages, leurs ombres et les oiseaux, qui reviennent par
/// l'autre cote.
#[allow(clippy::type_complexity)]
fn drift_clouds(
    time: Res<Time>,
    scale: Res<UiScale>,
    window: Single<&Window, With<PrimaryWindow>>,
    lens: Single<&Lens>,
    mut puffs: Query<(&Puff, &mut Node, &mut ImageNode), Without<Bird>>,
    mut birds: Query<(&Bird, &mut Node, &mut ImageNode), Without<Puff>>,
) {
    let clock = time.elapsed_secs();
    let screen = window.size() / scale.0.max(0.01);
    let at = lens.0.unwrap_or(MAP * ZOOM / 2.0);
    for (puff, mut node, mut image) in &mut puffs {
        let x = (puff.home.x + clock * WIND).rem_euclid(MAP.x + 2.0 * PUFF.x) - PUFF.x;
        let ground = Vec2::new(x, puff.home.y) * ZOOM;
        let place = if puff.shadow {
            ground + PUFF_SHADOW - PUFF * ZOOM / 2.0
        } else {
            // Plus pres de l'oeil : il glisse plus vite que le sol.
            let from = (ground - at) * PUFF_NEAR;
            // Il encadre la vue, sans jamais cacher Kitsu.
            let away = (from / screen).length();
            image
                .color
                .set_alpha(((away - 0.38) * 9.0).clamp(0.0, 0.88));
            from + (screen - PUFF * PUFF_ZOOM) / 2.0
        };
        (node.left, node.top) = (Val::Px(place.x.round()), Val::Px(place.y.round()));
    }
    for (&Bird(rank), mut node, mut image) in &mut birds {
        // Un vol en V, qui traverse la carte de temps en temps.
        let side = rank as f32 - 2.0;
        let flight = (clock * 46.0).rem_euclid(MAP.x * 2.0) - 60.0;
        let turn = (clock / (MAP.x * 2.0 / 46.0)) as usize;
        let y = 90.0 + (turn * 170 % 400) as f32;
        let place = Vec2::new(
            flight - side.abs() * 15.0,
            y + side * 10.0 + 4.0 * (clock * 1.3 + side).sin(),
        ) * ZOOM;
        (node.left, node.top) = (Val::Px(place.x.round()), Val::Px(place.y.round()));
        let rect = Some(bird_rect((clock * 8.0 + rank as f32 * 1.3) as usize % 4));
        if image.rect != rect {
            image.rect = rect;
        }
    }
}

fn update_card_medals(
    journey: Res<Journey>,
    medals: Res<Medals>,
    art: Res<UiArt>,
    row: Single<&Children, With<CardMedals>>,
    mut slots: Query<(&Slot, &mut ImageNode)>,
) {
    let level = journey.world.level(journey.goal);
    let taken = level.map_or([medals.open_portal(); PER_LEVEL], |level| medals.get(level));
    for &child in *row {
        if let Ok((slot, mut image)) = slots.get_mut(child) {
            fill_slot(slot, taken, &mut image, &art);
        }
    }
}

fn update_card(
    journey: Res<Journey>,
    levels: Res<Levels>,
    (best, medals): (Res<BestTimes>, Res<Medals>),
    image: Single<(&CardImage, &mut ImageNode)>,
    mut name: Single<&mut Text, With<CardName>>,
    record: Single<(&mut Text, &mut TextColor), (With<CardRecord>, Without<CardName>)>,
) {
    let world = journey.world;
    let level = world.level(journey.goal);
    let number = level.unwrap_or_default();
    let title = match level {
        Some(number) => {
            let name = levels.get(number).map_or("", |level| level.name());
            format!("{}. {name}", tag(number))
        }
        None if world == World::Secret => tr("Le portail", "The portal").into(),
        None => tr("Le portail étoilé", "The starry portal").into(),
    };
    let (line, color) = if journey.refused > 0.0 {
        let why = match world.level(journey.wanted) {
            None => {
                let found = Medals::summary(medals.total(), medal::ALL);
                format!("??? {found}")
            }
            Some(level) if levels.get(level).is_none() => tr("Bientôt...", "Coming soon...").into(),
            Some(_) => {
                let last = world.level(journey.open - 1).map(tag).unwrap_or_default();
                tr(
                    format!("Finis d'abord le niveau {last} !"),
                    format!("Finish level {last} first!"),
                )
            }
        };
        (why, WARNING)
    } else if level.is_none() {
        let line = match world {
            World::Adventure => tr("Vers l'archipel secret", "To the secret islands"),
            World::Secret => tr("Vers la grande carte", "Back to the main map"),
        };
        (line.into(), RECORD)
    } else if let Some(tenths) = best.get(number) {
        let record = tr("Record :", "Best time:");
        (format!("{record} {}", format_time(tenths)), RECORD)
    } else if best.is_finished(number) {
        (tr("Terminé", "Finished").into(), RECORD)
    } else {
        (tr("Pas encore terminé", "Not finished yet").into(), FAINT)
    };
    name.set_if_neq(Text(title));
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
        for (number, name) in Levels::load().all() {
            assert!(preview(number).is_some(), "{number}. {name}");
        }
    }

    /// Un nouveau niveau sans etape : l'ajouter dans generate_map.py.
    #[test]
    fn every_level_is_on_the_map() {
        let (trails, levels) = (Trails::load(), Levels::load());
        // Le portail est une etape de plus.
        assert_eq!(trails.adventure.places.len(), levels.names().count() + 1);
        assert!(trails.secret.places.len() > levels.secrets().count());
        for world in [World::Adventure, World::Secret] {
            let trail = trails.of(world);
            assert_eq!(trail.bends.len() + 1, trail.places.len());
            for stop in 0..trail.places.len() {
                if let Some(level) = world.level(stop) {
                    assert_eq!(World::find(level), (world, stop));
                }
            }
        }
    }

    /// Le nombre d'images est ecrit ici et dans generate_map.py.
    #[test]
    fn the_map_has_all_its_frames() {
        let gates = gate_rect(PORTAL_FRAMES).max + 1.0;
        for (name, size) in [
            ("map/land", MAP),
            ("map/secret", MAP),
            ("map/sea", sea_rect(World::Adventure.frames() - 1).max),
            ("map/night", sea_rect(World::Secret.frames() - 1).max),
            ("map/life", life_rect(14, LIFE_FRAMES - 1).max),
            ("map/secret_life", life_rect(4, LIFE_FRAMES - 1).max),
            ("portal", gates),
        ] {
            let file = FileAssetReader::get_base_path().join(format!("assets/{name}.png"));
            let bytes = std::fs::read(file).unwrap();
            let side = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
            assert_eq!(UVec2::new(side(16), side(20)), size.as_uvec2(), "{name}");
        }
    }

    /// Kitsu reste visible partout, et l'ecran est toujours rempli.
    #[test]
    fn the_camera_never_leaves_the_map() {
        let trails = Trails::load();
        for screen in [Vec2::new(1280.0, 720.0), Vec2::new(1706.0, 720.0)] {
            for trail in [&trails.adventure, &trails.secret] {
                for &place in &trail.places {
                    let hero = place * ZOOM;
                    let (_, corner) = frame_map(hero - Vec2::Y * HERO_DROP, screen);
                    assert!(corner.cmple(Vec2::ZERO).all());
                    assert!((corner + MAP * ZOOM).cmpge(screen).all());
                    // Ni sous le panneau, ni sous le rappel des touches.
                    let shown = hero + corner;
                    assert!(shown.x > 60.0 && shown.x < screen.x - 60.0, "{shown}");
                    assert!(shown.y > 230.0 && shown.y < screen.y - 80.0, "{shown}");
                }
            }
        }
        // Un ecran immense : la carte est au milieu.
        let (_, corner) = frame_map(Vec2::ZERO, Vec2::splat(4000.0));
        assert_eq!(corner, (Vec2::splat(4000.0) - MAP * ZOOM) / 2.0);
    }

    /// Une fleche mene toujours a l'etape d'apres, et une autre a celle
    /// d'avant.
    #[test]
    fn arrows_follow_the_trail() {
        let trails = Trails::load();
        for trail in [&trails.adventure, &trails.secret] {
            check_arrows(trail);
        }
    }

    fn check_arrows(trail: &Trail) {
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
        let trail = Trails::load().adventure;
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

    /// Le portail n'est pas un niveau : il mene d'une carte a l'autre.
    #[test]
    fn the_portal_links_the_two_maps() {
        let (levels, mut best) = (Levels::load(), BestTimes::default());
        let mut medals = Medals::default();
        let count = levels.names().count();
        (1..count).for_each(|level| assert!(medals.keep(level, [true; PER_LEVEL])));
        // Les grosses pieces secretes ne comptent pas.
        medals.keep(SECRET + 1, [true; PER_LEVEL]);
        assert!(!medals.open_portal());
        medals.keep(count, [true; PER_LEVEL]);
        let open = open_stops(World::Adventure, &levels, &best, &medals);
        assert_eq!(open, count + 1);

        let mut journey = Journey::default();
        journey.wait_at(count);
        journey.arrive(open, LEASH);
        assert_eq!(journey.enter(), Some(count));
        journey.stop = Some(count);
        assert!(journey.enter().is_none() && journey.warp.is_some());
        journey.warp = None;
        journey.cross();
        assert_eq!((journey.world, journey.stop), (World::Secret, Some(0)));
        let open = |best: &BestTimes| open_stops(World::Secret, &levels, best, &medals);
        assert_eq!(open(&best), 2);
        journey.stop = Some(1);
        assert_eq!(journey.enter(), Some(SECRET + 1));
        best.finish(SECRET + 1);
        assert_eq!(open(&best), 1 + levels.secrets().count().min(2));
        // "Retour" marche de partout, et ne quitte pas la carte.
        assert!(journey.leaves_secret() && journey.warp.is_some());
        journey.cross();
        journey.warp = None;
        assert!(!journey.leaves_secret());
        assert_eq!(
            (journey.world, journey.stop),
            (World::Adventure, Some(count))
        );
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

    /// Le jeu fini, la partie est effacee : le menu propose quand meme de
    /// continuer, sans redemander la difficulte.
    #[test]
    fn a_finished_game_still_goes_on() {
        let levels = Levels::load();
        let count = levels.names().count();
        let mut best = BestTimes::default();
        assert_eq!(current_level(&levels, &best, None), None);
        let save = Save { level: 4, coins: 0 };
        assert_eq!(current_level(&levels, &best, Some(&save)), Some(4));
        best.finish(1);
        assert_eq!(current_level(&levels, &best, None), Some(2));
        (1..=count).for_each(|level| best.finish(level));
        assert_eq!(current_level(&levels, &best, None), Some(count));
        // Une nouvelle partie passe avant.
        assert_eq!(current_level(&levels, &best, Some(&save)), Some(4));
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
