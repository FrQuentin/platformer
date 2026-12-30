//! L'ecran de l'invite. L'hote fait tourner le niveau et filme ce qui bouge pres
//! de lui (`film`) ; l'invite installe le meme decor, sans rien qui bouge, et y
//! pose ces images (`show`). Les regles du jeu n'existent donc que chez l'hote.

use std::collections::{HashMap, VecDeque};

use bevy::{asset::AssetPath, camera::visibility::VisibilitySystems, prelude::*, sprite::Anchor};
use lightyear::prelude::{MessageReceiver, MessageSender, MessageSystems, client::Connected};
use serde::{Deserialize, Serialize};

use crate::{
    camera::{GameCamera, view_width},
    difficulty::Difficulty,
    game::{Game, Status},
    gamepad::Pad,
    hero::Death,
    level::{CUSTOM, Fixture, Level, LevelEntity, LevelFile, Levels, spawn_level},
    medal::Taken,
    menu::AppState,
    net::{Controls, Guest, GuestKeys, Live, Look, Session, Told, Welcomed},
    pack::{self, FLIP_X, FLIP_Y, Pic, Pics, TILED},
    particles::{Gain, float_gain},
    physics::TILE,
    player::Player,
    second::{Orders, Second},
    settings::Settings,
    shop::Wardrobe,
    sound::Sfx,
    times::LevelTime,
    title::OnTitle,
    veil::lift_veils,
};

/// Autant d'images par seconde, au plus.
const RATE: f32 = 60.0;
/// Des deux cotes, on se souvient des dernieres : une seconde et demie.
const MEMORY: usize = 90;
/// Ce qu'on filme en plus de l'ecran de l'invite : il avance pendant le voyage.
const MARGIN: f32 = 3.0 * TILE;
/// Sans savoir ce qu'il voit : de quoi remplir un grand ecran.
const WIDE: f32 = 30.0 * TILE;
/// L'invite montre le niveau avec ce retard, pour que ca reste fluide quand une
/// image arrive en retard ou se perd.
const DELAY: f32 = 0.045;
/// Un plus grand saut n'est pas un mouvement : un portail, un retour.
const JUMP: f32 = 2.5 * TILE;

/// Ce que l'ecran de l'invite doit savoir, en plus des images.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub struct Scene {
    place: Vec2,
    left: bool,
    dead: bool,
    wolf: bool,
    dashes: u32,
    shots: u32,
    star: f32,
    lives: u32,
    coins: u32,
    medals: Taken,
    finale: bool,
    seconds: f32,
    /// Le dernier point de passage.
    spawn: Vec2,
    scroll: Option<(f32, f32)>,
    boss: Option<(u32, u8)>,
}

/// Une image du film.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Film {
    pub number: u32,
    /// Elle dit ce qui a change depuis celle-ci. 0 : depuis rien.
    base: u32,
    /// Change avec chaque niveau commence.
    round: u32,
    /// L'horloge de l'hote.
    clock: f32,
    scene: Scene,
    pub pics: Vec<u8>,
}

/// Ce qui ne doit pas se perdre.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Cue {
    /// Un niveau commence. `file` : s'il n'est que chez l'hote.
    Level {
        round: u32,
        number: usize,
        difficulty: Difficulty,
        file: Option<String>,
    },
    /// L'hote n'est plus dans un niveau.
    Break,
    Sounds(Vec<Sfx>),
    /// Des pieces gagnees ici.
    Gains(Vec<(Vec2, u32)>),
}

pub struct MirrorPlugin;

impl Plugin for MirrorPlugin {
    fn build(&self, app: &mut App) {
        let visiting = in_state(AppState::Visiting);
        app.init_resource::<Studio>()
            .init_resource::<Screen>()
            .init_resource::<Home>()
            .add_systems(
                PostUpdate,
                film.after(TransformSystems::Propagate)
                    .after(VisibilitySystems::VisibilityPropagate)
                    .before(MessageSystems::Send),
            )
            .add_systems(PreUpdate, receive.after(MessageSystems::Receive))
            .add_systems(OnEnter(AppState::Visiting), build)
            .add_systems(OnExit(AppState::Visiting), go_home)
            .add_systems(Update, (show, lift_veils).chain().run_if(visiting))
            .add_systems(
                PostUpdate,
                (send_look, send_keys).before(MessageSystems::Send),
            );
    }
}

// --- Chez l'hote ---

/// Le nom court d'un fichier d'image, le meme chez les deux joueurs.
fn name_of(path: &AssetPath) -> u32 {
    let start = 0x811c_9dc5_u32;
    path.to_string().bytes().fold(start, |name, byte| {
        (name ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    })
}

#[derive(Resource, Default)]
pub struct Studio {
    /// Le Kitsu filme : un nouveau, c'est un nouveau niveau.
    star: Option<Entity>,
    round: u32,
    number: u32,
    wait: f32,
    /// Les dernieres images envoyees.
    sent: VecDeque<(u32, Pics)>,
    ids: HashMap<Entity, u16>,
    next: u16,
    files: HashMap<AssetId<Image>, u32>,
}

impl Studio {
    fn id(&mut self, entity: Entity) -> u16 {
        if let Some(&id) = self.ids.get(&entity) {
            return id;
        }
        // Les plus vieux sont libres depuis longtemps quand on y revient.
        while self.ids.values().any(|&id| id == self.next) {
            self.next = self.next.wrapping_add(1);
        }
        let id = self.next;
        self.next = self.next.wrapping_add(1);
        self.ids.insert(entity, id);
        id
    }

    /// `seen` : la derniere que l'invite a recue.
    fn develop(&mut self, now: Pics, seen: u32) -> (u32, u32, Vec<u8>) {
        self.number += 1;
        let none = (0, Pics::new());
        let base = self
            .sent
            .iter()
            .find(|sent| sent.0 == seen)
            .unwrap_or(&none);
        let (base, bytes) = (base.0, pack::pack(&base.1, &now));
        self.sent.push_back((self.number, now));
        if self.sent.len() > MEMORY {
            self.sent.pop_front();
        }
        (self.number, base, bytes)
    }
}

type Shot = (
    Entity,
    &'static Sprite,
    &'static GlobalTransform,
    &'static InheritedVisibility,
    &'static Anchor,
);

/// Tout ce qui sert a prendre une image.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Lens<'w, 's> {
    sprites: Query<'w, 's, Shot>,
    parents: Query<'w, 's, &'static ChildOf>,
    kinds: Query<'w, 's, (Has<LevelEntity>, Has<Fixture>)>,
    server: Res<'w, AssetServer>,
    layouts: Res<'w, Assets<TextureAtlasLayout>>,
    images: Res<'w, Assets<Image>>,
}

impl Lens<'_, '_> {
    /// Les images entre ces deux bords.
    fn take(&self, studio: &mut Studio, (left, right): (f32, f32)) -> Pics {
        let mut pics = Pics::new();
        let mut seen = Vec::new();
        for (entity, sprite, place, visible, anchor) in &self.sprites {
            if !visible.get() || sprite.color.alpha() <= 0.0 {
                continue;
            }
            let (scale, turn, middle) = place.to_scale_rotation_translation();
            let atlas = sprite.texture_atlas.as_ref();
            let atlas = atlas.and_then(|atlas| atlas.texture_rect(&self.layouts));
            let rect = match (atlas.map(|rect| rect.as_rect()), sprite.rect) {
                (Some(atlas), Some(part)) => Some(Rect {
                    min: atlas.min + part.min,
                    max: atlas.min + part.max,
                }),
                (atlas, part) => atlas.or(part),
            };
            let whole = || self.images.get(&sprite.image).map(|image| image.size_f32());
            let size = sprite.custom_size.or(rect.map(|rect| rect.size()));
            let Some(size) = size.or_else(whole) else {
                continue; // pas encore chargee
            };
            let size = size * scale.truncate().abs();
            let middle = middle + turn * (-anchor.0 * size).extend(0.0);
            let reach = size.max_element() / 2.0;
            if middle.x + reach < left || middle.x - reach > right {
                continue;
            }
            if !self.is_filmed(entity) {
                continue;
            }
            let turn = turn.to_euler(EulerRot::ZYX).0;
            let mut pic = Pic::new(middle, turn, size);
            pic.cut(rect);
            pic.paint(sprite.color);
            pic.file = *studio.files.entry(sprite.image.id()).or_insert_with(|| {
                let path = self.server.get_path(sprite.image.id());
                path.map_or(0, |path| name_of(&path))
            });
            pic.flags = match &sprite.image_mode {
                SpriteImageMode::Tiled { .. } => TILED,
                // La bulle de l'hote : lui seul la lit.
                SpriteImageMode::Sliced(_) => continue,
                _ => 0,
            };
            pic.flags |= if sprite.flip_x { FLIP_X } else { 0 };
            pic.flags |= if sprite.flip_y { FLIP_Y } else { 0 };
            pics.insert(studio.id(entity), pic);
            seen.push(entity);
        }
        studio.ids.retain(|entity, _| seen.contains(entity));
        pics
    }

    /// Fait-il partie de ce qui bouge dans le niveau ?
    fn is_filmed(&self, entity: Entity) -> bool {
        let mut root = entity;
        loop {
            let Ok((level, local)) = self.kinds.get(root) else {
                return false;
            };
            if local {
                return false;
            }
            match self.parents.get(root) {
                Ok(parent) => root = parent.parent(),
                Err(_) => return level,
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn film(
    time: Res<Time<Real>>,
    mut studio: ResMut<Studio>,
    keys: Res<GuestKeys>,
    (game, level, now, levels): (Res<Game>, Option<Res<Level>>, Res<LevelTime>, Res<Levels>),
    (state, on_title): (Res<State<AppState>>, Res<OnTitle>),
    second: Option<Single<(Entity, &Transform, &Player), With<Second>>>,
    gains: Query<&Gain, Added<Gain>>,
    mut sounds: MessageReader<Sfx>,
    lens: Lens,
    mut guests: Query<(&mut MessageSender<Film>, &mut MessageSender<Cue>), (Guest, With<Welcomed>)>,
) {
    let sounds: Vec<Sfx> = sounds.read().copied().collect();
    let Ok((mut films, mut cues)) = guests.single_mut() else {
        studio.star = None;
        return;
    };
    let second = second.as_deref().filter(|_| !on_title.0);
    let (Some(&(star, place, player)), Some(level)) = (second, level) else {
        if studio.star.is_some() && on_title.0 {
            studio.star = None;
            cues.send::<Told>(Cue::Break);
        }
        return;
    };
    if studio.star != Some(star) {
        studio.star = Some(star);
        studio.round += 1;
        studio.sent.clear();
        studio.ids.clear();
        studio.wait = 0.0;
        let custom = levels.get(game.level).filter(|_| game.level == CUSTOM);
        cues.send::<Told>(Cue::Level {
            round: studio.round,
            number: game.level,
            difficulty: game.difficulty,
            file: custom.and_then(|file| serde_json::to_string(file).ok()),
        });
    }
    // Ceux de ses menus ne sont que pour lui.
    if !sounds.is_empty() && *state.get() == AppState::Playing {
        cues.send::<Told>(Cue::Sounds(sounds));
    }
    let gains: Vec<_> = gains.iter().map(|gain| (gain.from, gain.coins)).collect();
    if !gains.is_empty() {
        cues.send::<Told>(Cue::Gains(gains));
    }

    studio.wait -= time.delta_secs();
    if studio.wait > 0.0 {
        return;
    }
    // Sans prendre de retard, ni d'avance, sur la cadence voulue.
    studio.wait = (studio.wait + 1.0 / RATE).max(0.0);
    let place = place.translation.truncate();
    let edges = edges(place.x, keys.now.eye, keys.now.half);
    let pics = lens.take(&mut studio, edges);
    let (number, base, pics) = studio.develop(pics, keys.now.seen);
    films.send::<Live>(Film {
        number,
        base,
        round: studio.round,
        clock: time.elapsed_secs(),
        scene: Scene {
            place,
            left: player.facing_left,
            dead: player.death.is_some(),
            wolf: player.wolf,
            dashes: player.dashes,
            shots: player.shots,
            star: player.star,
            lives: game.lives,
            coins: game.coins,
            medals: game.medals,
            finale: game.status == Status::Finale,
            seconds: now.seconds(),
            spawn: level.spawn,
            scroll: level.scroll.map(|scroll| scroll.pulse()),
            boss: level.boss.as_ref().map(|boss| boss.pulse()),
        },
        pics,
    });
}

/// Ce que l'invite voit : le milieu de son ecran et sa demi-largeur. Son Kitsu
/// vient peut-etre de partir ailleurs : on filme alors autour de lui.
fn edges(hero: f32, eye: i32, half: u16) -> (f32, f32) {
    let (eye, half) = (eye as f32, f32::from(half).min(2.0 * WIDE));
    if half == 0.0 || (hero - eye).abs() > half + MARGIN {
        return (hero - WIDE, hero + WIDE);
    }
    (eye - half - MARGIN, eye + half + MARGIN)
}

// --- Chez l'invite ---

/// Une image recue, prete a montrer.
struct Seen {
    number: u32,
    clock: f32,
    scene: Scene,
    pics: Pics,
}

/// Le niveau de l'hote a installer.
struct Setting {
    round: u32,
    number: usize,
    difficulty: Difficulty,
    file: Option<LevelFile>,
}

/// Ce que l'invite a recu.
#[derive(Resource, Default)]
pub struct Screen {
    /// L'hote est dans un niveau.
    setting: Option<Setting>,
    /// Le decor est la.
    ready: bool,
    seen: VecDeque<Seen>,
    /// Le moment montre, a l'horloge de l'hote.
    clock: f32,
    hands: HashMap<u16, Entity>,
    files: HashMap<u32, Handle<Image>>,
}

impl Screen {
    /// Y a-t-il un niveau a voir ?
    pub fn is_open(&self) -> bool {
        self.setting.is_some()
    }

    pub fn latest(&self) -> u32 {
        self.seen.back().map_or(0, |seen| seen.number)
    }

    fn take(&mut self, film: Film) {
        let round = self.setting.as_ref().map(|setting| setting.round);
        if round != Some(film.round) || film.number <= self.latest() {
            return;
        }
        let none = Pics::new();
        let base = match film.base {
            0 => Some(&none),
            base => {
                let mut seen = self.seen.iter();
                seen.find(|seen| seen.number == base).map(|seen| &seen.pics)
            }
        };
        let Some(pics) = base.and_then(|base| pack::unpack(base, &film.pics)) else {
            return; // la suivante partira de ce qu'on a
        };
        self.seen.push_back(Seen {
            number: film.number,
            clock: film.clock,
            scene: film.scene,
            pics,
        });
        if self.seen.len() > MEMORY {
            self.seen.pop_front();
        }
    }

    /// Fait avancer l'horloge, en suivant celle de l'hote en douceur.
    fn advance(&mut self, dt: f32) {
        let Some(newest) = self.seen.back() else {
            return;
        };
        let goal = newest.clock - DELAY;
        let gap = goal - self.clock;
        self.clock = if gap.abs() > 0.3 {
            goal
        } else {
            (self.clock + dt + gap * (4.0 * dt).min(1.0)).min(newest.clock)
        };
    }

    /// Les deux images autour de ce moment, et ou l'on en est entre elles.
    fn around(&self) -> Option<(&Seen, &Seen, f32)> {
        let after = self.seen.iter().position(|seen| seen.clock >= self.clock);
        let after = after.unwrap_or(self.seen.len().checked_sub(1)?);
        let (a, b) = (&self.seen[after.saturating_sub(1)], &self.seen[after]);
        let length = b.clock - a.clock;
        let part = if length > 0.0 {
            ((self.clock - a.clock) / length).clamp(0.0, 1.0)
        } else {
            1.0
        };
        Some((a, b, part))
    }
}

/// Entre deux places, sauf si c'est un saut.
fn between(a: Vec2, b: Vec2, part: f32) -> Vec2 {
    if a.distance(b) > JUMP {
        b
    } else {
        a.lerp(b, part)
    }
}

type Link = (With<Session>, With<Connected>);

#[allow(clippy::too_many_arguments)]
fn receive(
    mut commands: Commands,
    mut screen: ResMut<Screen>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
    levels: Res<Levels>,
    mut sfx: MessageWriter<Sfx>,
    mut links: Query<(&mut MessageReceiver<Film>, &mut MessageReceiver<Cue>), Link>,
) {
    let Ok((mut films, mut cues)) = links.single_mut() else {
        if screen.is_open() {
            *screen = Screen::default();
        }
        return;
    };
    let visiting = *state.get() == AppState::Visiting;
    for cue in cues.receive() {
        match cue {
            Cue::Level {
                round,
                number,
                difficulty,
                file,
            } => {
                *screen = Screen::default();
                let file = file.and_then(|file| LevelFile::read(&file).ok());
                let known = if number == CUSTOM {
                    file.is_some()
                } else {
                    levels.get(number).is_some()
                };
                if !known {
                    warn!("Le niveau {number} de l'hote est illisible");
                    continue;
                }
                screen.setting = Some(Setting {
                    round,
                    number,
                    difficulty,
                    file,
                });
                match state.get() {
                    AppState::Visiting => commands.run_system_cached(build),
                    AppState::Duo => next.set(AppState::Visiting),
                    _ => {}
                }
            }
            Cue::Break => *screen = Screen::default(),
            Cue::Sounds(sounds) if visiting => {
                sfx.write_batch(sounds);
            }
            Cue::Gains(gains) if visiting => {
                for (place, coins) in gains {
                    float_gain(&mut commands, place, coins);
                }
            }
            Cue::Sounds(_) | Cue::Gains(_) => {}
        }
    }
    for film in films.receive() {
        screen.take(film);
    }
}

/// La partie de l'invite et son niveau, mis de cote pendant la visite.
#[derive(Resource, Default)]
struct Home(Option<(Game, Option<LevelFile>)>);

/// Installe le decor du niveau de l'hote.
fn build(
    mut commands: Commands,
    mut screen: ResMut<Screen>,
    mut game: ResMut<Game>,
    mut levels: ResMut<Levels>,
    mut home: ResMut<Home>,
) {
    let Some(setting) = &screen.setting else {
        return;
    };
    let visited = Game::at_level(setting.number, 0).on(setting.difficulty);
    let own = std::mem::replace(&mut *game, visited);
    let file = std::mem::replace(&mut levels.custom, setting.file.clone());
    // D'un niveau de l'hote a l'autre, on garde la premiere.
    home.0.get_or_insert((own, file));
    screen.hands.clear();
    screen.ready = true;
    commands.run_system_cached(spawn_level);
    commands.run_system_cached(strip);
}

fn go_home(
    mut screen: ResMut<Screen>,
    mut game: ResMut<Game>,
    mut levels: ResMut<Levels>,
    mut home: ResMut<Home>,
) {
    screen.ready = false;
    if let Some((own, file)) = home.0.take() {
        (*game, levels.custom) = (own, file);
    }
}

/// Ne garde que ce qui ne bouge pas. Le heros reste, sans image : la camera et
/// les compteurs le suivent.
#[allow(clippy::type_complexity)]
fn strip(
    mut commands: Commands,
    moving: Query<Entity, (With<LevelEntity>, Without<Fixture>, Without<Player>)>,
    heroes: Query<Entity, With<Player>>,
) {
    for entity in &moving {
        commands.entity(entity).despawn();
    }
    for entity in &heroes {
        commands
            .entity(entity)
            .despawn_children()
            .remove::<Sprite>();
    }
}

#[allow(clippy::too_many_arguments)]
fn show(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut screen: ResMut<Screen>,
    server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut level: ResMut<Level>,
    mut now: ResMut<LevelTime>,
    mut game: ResMut<Game>,
    hero: Option<Single<(&mut Transform, &mut Player), Without<Hand>>>,
    mut hands: Query<(&mut Sprite, &mut Transform), With<Hand>>,
) {
    screen.advance(time.delta_secs());
    if !screen.ready {
        return;
    }
    // Empruntes a part : `a` et `b` restent dans l'ecran.
    let mut hands_of = std::mem::take(&mut screen.hands);
    let mut files = std::mem::take(&mut screen.files);
    let Some((a, b, part)) = screen.around() else {
        (screen.hands, screen.files) = (hands_of, files);
        return;
    };
    let scene = b.scene;
    if let Some(hero) = hero {
        let (mut place, mut player) = hero.into_inner();
        let at = between(a.scene.place, scene.place, part);
        place.translation = at.extend(place.translation.z);
        follow(&mut player, &scene);
    }
    now.follow(a.scene.seconds + (scene.seconds - a.scene.seconds) * part);
    if level.spawn != scene.spawn {
        level.spawn = scene.spawn;
    }
    if let (Some(scroll), Some(pulse)) = (&mut level.scroll, scene.scroll) {
        scroll.follow(pulse);
    }
    if let (Some(boss), Some(pulse)) = (&mut level.boss, scene.boss) {
        boss.follow(pulse);
    }
    let status = if scene.finale {
        Status::Finale
    } else {
        Status::Playing
    };
    // Les compteurs se redessinent quand la partie change.
    if (game.lives, game.coins, game.medals) != (scene.lives, scene.coins, scene.medals)
        || game.status != status
    {
        (game.lives, game.coins) = (scene.lives, scene.coins);
        (game.medals, game.status) = (scene.medals, status);
    }

    // Ce qui n'est plus la, ou n'a pas encore d'image.
    hands_of.retain(|id, hand| {
        let stays = b.pics.contains_key(id);
        if !stays {
            commands.entity(*hand).try_despawn();
        }
        stays
    });
    for (id, pic) in &b.pics {
        let from = a.pics.get(id).unwrap_or(pic);
        let at = between(from.place(), pic.place(), part);
        let place = Transform::from_translation(at.extend(pic.depth()))
            .with_rotation(Quat::from_rotation_z(pic.turn()));
        let hand = hands_of.get(id).copied();
        if let Some((mut sprite, mut transform)) = hand.and_then(|hand| hands.get_mut(hand).ok()) {
            transform.set_if_neq(place);
            // Meme dessin qu'a l'image d'avant : rien a refaire.
            if from != pic || part < 1.0 {
                let image = find(&mut files, pic.file, &server, &images);
                *sprite = draw(pic, image);
            }
        } else if hand.is_none() {
            let image = find(&mut files, pic.file, &server, &images);
            let hand = commands.spawn((LevelEntity, Hand, draw(pic, image), place));
            hands_of.insert(*id, hand.id());
        }
    }
    (screen.hands, screen.files) = (hands_of, files);
}

/// Une image de l'hote, posee chez l'invite.
#[derive(Component)]
struct Hand;

fn find(
    files: &mut HashMap<u32, Handle<Image>>,
    file: u32,
    server: &AssetServer,
    images: &Assets<Image>,
) -> Option<Handle<Image>> {
    if file == 0 {
        return Some(Handle::default());
    }
    if !files.contains_key(&file) {
        for id in images.ids() {
            if let Some(path) = server.get_path(id)
                && let Some(handle) = server.get_id_handle(id)
            {
                files.insert(name_of(&path), handle);
            }
        }
    }
    files.get(&file).cloned()
}

fn draw(pic: &Pic, image: Option<Handle<Image>>) -> Sprite {
    let mode = if pic.flags & TILED != 0 {
        SpriteImageMode::Tiled {
            tile_x: false,
            tile_y: true,
            stretch_value: 2.0,
        }
    } else {
        SpriteImageMode::default()
    };
    Sprite {
        // Un dessin inconnu reste invisible.
        color: if image.is_some() {
            pic.color()
        } else {
            Color::NONE
        },
        image: image.unwrap_or_default(),
        rect: pic.rect(),
        custom_size: Some(pic.size()),
        flip_x: pic.flags & FLIP_X != 0,
        flip_y: pic.flags & FLIP_Y != 0,
        image_mode: mode,
        ..default()
    }
}

/// Le heros sans image fait comme celui de l'hote, pour la camera, la musique
/// et les compteurs.
fn follow(player: &mut Player, scene: &Scene) {
    player.facing_left = scene.left;
    player.wolf = scene.wolf;
    (player.dashes, player.shots) = (scene.dashes, scene.shots);
    player.star = scene.star;
    if player.death.is_some() != scene.dead {
        player.death = scene.dead.then(Death::over);
    }
}

/// Des que le lien est fait : l'hote l'habille comme chez lui.
fn send_look(
    wardrobe: Res<Wardrobe>,
    mut links: Query<&mut MessageSender<Look>, (With<Session>, Added<Connected>)>,
) {
    for mut sender in &mut links {
        sender.send::<Told>(Look(wardrobe.look()));
    }
}

/// L'invite envoie ses touches a chaque image, et ce qu'il a recu et voit.
#[allow(clippy::too_many_arguments)]
fn send_keys(
    keys: Res<ButtonInput<KeyCode>>,
    pad: Res<Pad>,
    settings: Res<Settings>,
    state: Res<State<AppState>>,
    screen: Res<Screen>,
    camera: Option<Single<(&Transform, &Projection), With<GameCamera>>>,
    mut controls: Local<Controls>,
    mut links: Query<&mut MessageSender<Controls>, Link>,
) {
    let Ok(mut sender) = links.single_mut() else {
        return;
    };
    // Dans un menu, ses touches ne sont pas pour son Kitsu.
    let visiting = *state.get() == AppState::Visiting;
    controls.follow(&if visiting {
        Orders::read(&keys, &settings, &pad)
    } else {
        Orders::default()
    });
    controls.seen = screen.latest();
    (controls.eye, controls.half) = (0, 0);
    if let Some(camera) = camera.filter(|_| visiting) {
        let (place, projection) = *camera;
        let half = match projection {
            Projection::Orthographic(ortho) => ortho.area.width() / 2.0,
            _ => view_width(projection) / 2.0,
        };
        (controls.eye, controls.half) = (place.translation.x as i32, half as u16);
    }
    sender.send::<Live>(*controls);
}

#[cfg(test)]
mod tests {
    use bevy::{
        camera::visibility::VisibilityPlugin, ecs::system::RunSystemOnce,
        transform::TransformPlugin,
    };
    use lightyear::prelude::server::RawServer;

    use super::*;
    use crate::{
        achievements::Feat,
        art::load_art,
        boss::BossArt,
        camera::Shake,
        debug::Debug,
        enemy::Enemy,
        hazard::platform_movement,
        hero::play_death,
        medal::Medals,
        net::{self, tests as wire},
        player::player_movement,
        second::{SecondPlugin, take_orders},
        smash::Knocked,
        times::{HitStop, tick_time},
    };

    /// Le jeu sans fenetre, avec ses vrais niveaux.
    fn game(state: AppState) -> App {
        let mut app = wire::bare();
        app.add_plugins((
            AssetPlugin::default(),
            TransformPlugin,
            VisibilityPlugin,
            SecondPlugin,
            MirrorPlugin,
        ))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>()
        .init_asset::<Font>()
        .init_asset::<TextureAtlasLayout>()
        .insert_state(state)
        .insert_resource(Levels::load())
        .insert_resource(OnTitle(false))
        .init_resource::<BossArt>()
        .init_resource::<Medals>()
        .init_resource::<Game>()
        .init_resource::<LevelTime>()
        .init_resource::<Settings>()
        .init_resource::<Pad>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Wardrobe>()
        .init_resource::<Debug>()
        .init_resource::<HitStop>()
        .init_resource::<Shake>()
        .add_message::<Sfx>()
        .add_message::<Feat>()
        .add_message::<Knocked>()
        .add_systems(Startup, (load_art, spawn_level).chain())
        .add_systems(
            Update,
            (
                take_orders,
                (tick_time, player_movement, platform_movement, play_death)
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
                .chain(),
        );
        wire::ready(app)
    }

    fn start(app: &mut App, number: usize) {
        app.insert_resource(Game::at_level(number, 0));
        app.world_mut().run_system_once(spawn_level).unwrap();
    }

    /// L'hote dans ce niveau, et son ami qui vient d'arriver.
    fn together(number: usize) -> (App, App) {
        let mut host = game(AppState::Playing);
        net::host(&mut host.world_mut().commands(), RawServer);
        host.update();
        start(&mut host, number);
        wire::expect(&mut host, 7);
        let mut friend = wire::joined_as(&mut host, 7, game(AppState::Duo));
        wire::run(&mut [&mut host, &mut friend], 60);
        (host, friend)
    }

    fn state(app: &App) -> &AppState {
        app.world().resource::<State<AppState>>().get()
    }

    fn place<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> Vec2 {
        let mut heroes = app
            .world_mut()
            .query_filtered::<&Transform, (With<Player>, F)>();
        heroes.single(app.world()).unwrap().translation.truncate()
    }

    fn press(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
    }

    #[test]
    fn the_guest_sees_the_level_of_the_host() {
        let (mut host, mut friend) = together(1);
        assert_eq!(*state(&friend), AppState::Visiting);
        // Le meme decor, et rien d'autre que des images.
        let decor = wire::count::<With<Fixture>>(&mut host);
        assert!(decor > 100);
        assert_eq!(wire::count::<With<Fixture>>(&mut friend), decor);
        assert_eq!(wire::count::<With<Enemy>>(&mut friend), 0);
        assert_eq!(wire::count::<With<Player>>(&mut friend), 1);
        assert!(wire::count::<With<Hand>>(&mut friend) > 10);

        // Ses touches font avancer son Kitsu chez l'hote, puis a son ecran.
        let before = place::<()>(&mut friend);
        press(&mut friend, KeyCode::ArrowRight);
        wire::run(&mut [&mut friend, &mut host], 40);
        let (here, there) = (place::<()>(&mut friend), place::<With<Second>>(&mut host));
        assert!(here.x > before.x + TILE, "{before} puis {here}");
        assert!(here.distance(there) < TILE, "{here} et {there}");
        // Quelque chose est dessine a sa place.
        let mut hands = friend
            .world_mut()
            .query_filtered::<&Transform, With<Hand>>();
        let drawn = hands.iter(friend.world());
        let near = drawn.filter(|hand| hand.translation.truncate().distance(here) < TILE);
        assert!(near.count() > 0);
    }

    /// Une image perdue ne casse rien : la suivante part de la derniere recue.
    #[test]
    fn a_lost_picture_is_not_missed() {
        let mut studio = Studio::default();
        let mut screen = Screen {
            setting: Some(Setting {
                round: 1,
                number: 1,
                difficulty: Difficulty::Medium,
                file: None,
            }),
            ..default()
        };
        let mut pics = Pics::new();
        for frame in 0..300_u16 {
            let at = Vec3::new(f32::from(frame), 0.0, 1.0);
            pics.insert(frame % 40, Pic::new(at, 0.0, Vec2::ONE));
            pics.remove(&(frame % 7));
            let (number, base, bytes) = studio.develop(pics.clone(), screen.latest());
            // Une sur trois, puis plus rien pendant deux secondes.
            if frame % 3 == 0 || (100..220).contains(&frame) {
                continue;
            }
            screen.take(Film {
                number,
                base,
                round: 1,
                clock: f32::from(frame) / 60.0,
                pics: bytes,
                ..default()
            });
            assert_eq!(screen.latest(), number);
            assert_eq!(screen.seen.back().unwrap().pics, pics);
        }
        assert!(studio.sent.len() <= MEMORY && screen.seen.len() <= MEMORY);
    }

    #[test]
    fn the_guest_follows_from_level_to_level() {
        let (mut host, mut friend) = together(1);
        friend.world_mut().resource_mut::<Home>().0 = Some((Game::at_level(3, 12), None));
        // Un niveau de l'editeur, que l'invite n'a pas.
        let own = LevelFile::blank("A moi".into());
        host.world_mut().resource_mut::<Levels>().custom = Some(own);
        start(&mut host, CUSTOM);
        wire::run(&mut [&mut host, &mut friend], 60);
        assert_eq!(friend.world().resource::<Game>().level, CUSTOM);
        let decor = wire::count::<With<Fixture>>(&mut host);
        assert_eq!(wire::count::<With<Fixture>>(&mut friend), decor);

        // L'hote rentre a la carte : l'invite retrouve sa partie.
        host.insert_resource(OnTitle(true));
        wire::run(&mut [&mut host, &mut friend], 5);
        assert!(!friend.world().resource::<Screen>().is_open());
        let mut next = friend.world_mut().resource_mut::<NextState<AppState>>();
        next.set(AppState::Duo);
        wire::run(&mut [&mut friend], 2);
        let game = friend.world().resource::<Game>();
        assert_eq!((game.level, game.coins), (3, 12));
        assert!(friend.world().resource::<Levels>().custom.is_none());
    }

    /// Tous ont le meme decor des deux cotes, et l'invite voit la barre du boss.
    #[test]
    fn every_level_travels() {
        let levels = Levels::load();
        let (mut host, mut friend) = together(1);
        for (number, _) in levels.all() {
            start(&mut host, number);
            wire::run(&mut [&mut host, &mut friend], 45);
            assert_eq!(friend.world().resource::<Game>().level, number);
            let decor = wire::count::<With<Fixture>>(&mut host);
            let copy = wire::count::<With<Fixture>>(&mut friend);
            assert_eq!(copy, decor, "niveau {number}");
            let pulse = |app: &App| {
                let level = app.world().resource::<Level>();
                level.boss.as_ref().map(|boss| boss.pulse())
            };
            assert_eq!(pulse(&friend), pulse(&host), "niveau {number}");
            assert!(wire::count::<With<Hand>>(&mut friend) > 0);
        }
    }
}
