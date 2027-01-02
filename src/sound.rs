//! Musique et bruitages.

use std::sync::atomic::{AtomicBool, Ordering};

use bevy::{
    asset::io::file::FileAssetReader,
    audio::{PlaybackMode, Volume},
    platform::collections::HashMap,
    prelude::*,
    window::WindowFocused,
};

use crate::{
    boss::{Kind, Trick},
    chatter::random,
    fanfare::{Hush, hold_still},
    game::{Game, Status},
    hum::HumPlugin,
    item::Item,
    level::{Level, Levels, Theme},
    menu::{Action, AppState},
    muffle::{MufflePlugin, Song, set_muffled},
    pan::{Heard, placed},
    player::Player,
    select::Journey,
    settings::Settings,
    steps::Floor,
    story::Story,
    title::OnTitle,
};

/// Bruitage demande par le jeu.
#[derive(Message, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sfx {
    Jump,
    /// Un pas sur ce sol ; plus lourd en loup, ou sur le tanuki (voir steps.rs).
    Step(Floor, bool),
    Dash,
    /// Il tombe dans la mer.
    Splash,
    /// Un courant l'emporte (voir current.rs).
    Current,
    /// Le canon d'un boss.
    Cannon,
    /// Un bloc de glace casse.
    Shatter,
    Smash,
    Tnt,
    /// Un bloc de note, a tant de demi-tons du do (voir note.rs).
    Note(i8),
    Pipe,
    Boing,
    Coin,
    /// Celui de la piece, plus aigu a chaque ennemi d'une serie.
    Combo(u32),
    Stomp,
    Hurt,
    Portal,
    Gem,
    Medal,
    Heart,
    Star,
    Wings,
    Bubble,
    /// La bulle eclate, apres avoir encaisse un coup (voir boost.rs).
    Pop,
    /// Il perd sa bulle, ou sa forme de loup.
    Unshield,
    Flame,
    /// Un pouvoir ramasse, un feu lance, la foudre (voir power.rs).
    Power,
    Fire,
    Thunder,
    /// Il devient loup (voir wolf.rs).
    Howl,
    /// Il ferme la gueule, puis il avale.
    Bite,
    Gulp,
    /// Le rover vise, puis tire.
    Beep,
    Laser,
    Checkpoint,
    Achievement,
    /// Le long du mat du drapeau.
    Slide,
    /// Il attrape une corde (voir rope.rs).
    Rope,
    /// Il se pose sur une plateforme a poulie, qui grince (voir pulley.rs).
    Pulley,
    /// Il y reste trop longtemps : sa corde casse.
    Snap,
    /// Une caisse se pose (voir boxes.rs).
    Crate,
    /// Une dalle s'enfonce ; puis le temps qui reste (voir switch.rs).
    Plate,
    Tick,
    /// Il y grimpe : une patte, ou l'autre.
    Climb(bool),
    /// Il attrape une plante (voir climber.rs), puis y grimpe.
    Leaves,
    Stem(bool),
    /// Une carapace part, ou cogne un mur (voir shell.rs).
    Shell,
    /// Le golem arrache sa pierre, puis elle tombe ou se brise.
    Golem,
    Boulder,
    /// Le castor pousse son tronc (voir beaver.rs).
    Log,
    /// La boule de neige geante s'ebranle (voir snowball.rs).
    Snowball,
    /// L'arbre geant se reveille, puis chacun de ses pas (voir treant.rs).
    Treant,
    Stride,
    /// La lave monte (voir tide.rs).
    Lava,
    /// Le blaireau allume une bombe (voir bomb.rs).
    Fuse,
    /// Une taupe creuse, puis jaillit (voir mole.rs).
    Dig,
    /// La langue du cameleon (voir chameleon.rs).
    Slurp,
    /// Des cailloux tombent du bord (voir hero.rs).
    Pebbles,
    /// Une petite bete detale, sur le sable ou sur la pierre (voir critter.rs).
    Scurry(bool),
    /// Une chaine se balance (voir chain.rs).
    Clink,
    /// Il caresse son compagnon (voir cuddle.rs).
    Cuddle,
    /// Un fantome ouvre les yeux (voir ghost.rs).
    Boo,
    /// L'oeuf eclot ; il monte sur le tanuki, qui gonfle son ventre, ou qui
    /// s'enfuit (voir tanuki.rs).
    Hatch,
    Tanuki,
    Inflate,
    Yelp,
    /// Les portes, puis les animaux du bois hante.
    Door,
    /// Les portes en metal.
    Airlock,
    Squeak,
    Hiss,
    Bellow,
    /// Un boss prepare une ruse : a chacune son bruit (voir boss/tricks.rs).
    Omen(Trick),
    Win,
    /// Dans l'editeur de niveaux (voir editor.rs).
    Place,
    Erase,
    Undo,
    Redo,
    /// On passe d'un bouton a un autre, dans tous les menus.
    Select,
    /// Une page du carnet de souvenirs (voir memoir.rs).
    Page,
    /// Il s'ouvre.
    Memories,
    /// Une petite phrase de Kitsu, et d'un ennemi (voir chatter.rs).
    Chirp,
    Mumble,
    /// Le logo de l'ecran de chargement.
    Studio,
}

impl Sfx {
    /// Chacun et son fichier dans assets/sounds/.
    const ALL: [(Self, &str); 102] = [
        (Self::Jump, "jump"),
        (Self::Step(Floor::Grass, false), "step_grass"),
        (Self::Step(Floor::Stone, false), "step_stone"),
        (Self::Step(Floor::Sand, false), "step_sand"),
        (Self::Step(Floor::Snow, false), "step_snow"),
        (Self::Step(Floor::Ice, false), "step_ice"),
        (Self::Step(Floor::Metal, false), "step_metal"),
        (Self::Step(Floor::Wood, false), "step_wood"),
        (Self::Step(Floor::Soft, false), "step_soft"),
        (Self::Step(Floor::Puddle, false), "step_puddle"),
        (Self::Dash, "dash"),
        (Self::Current, "current"),
        (Self::Cannon, "cannon"),
        (Self::Shatter, "shatter"),
        (Self::Splash, "splash"),
        (Self::Smash, "smash"),
        (Self::Tnt, "tnt"),
        (Self::Note(0), "note"),
        (Self::Pipe, "pipe"),
        (Self::Boing, "boing"),
        (Self::Coin, "coin"),
        (Self::Stomp, "stomp"),
        (Self::Hurt, "hurt"),
        (Self::Portal, "portal"),
        (Self::Gem, "gem"),
        (Self::Medal, "medal"),
        (Self::Heart, "heart"),
        (Self::Star, "star"),
        (Self::Wings, "wings"),
        (Self::Bubble, "bubble"),
        (Self::Pop, "pop"),
        (Self::Unshield, "unshield"),
        (Self::Flame, "flame"),
        (Self::Power, "power"),
        (Self::Fire, "fire"),
        (Self::Thunder, "thunder"),
        (Self::Howl, "howl"),
        (Self::Bite, "bite"),
        (Self::Gulp, "gulp"),
        (Self::Beep, "beep"),
        (Self::Laser, "laser"),
        (Self::Checkpoint, "checkpoint"),
        (Self::Achievement, "achievement"),
        (Self::Slide, "slide"),
        (Self::Rope, "rope"),
        (Self::Pulley, "pulley"),
        (Self::Snap, "snap"),
        (Self::Crate, "crate"),
        (Self::Plate, "plate"),
        (Self::Tick, "tick"),
        (Self::Climb(false), "climb"),
        (Self::Leaves, "leaves"),
        (Self::Stem(false), "stem"),
        (Self::Shell, "shell"),
        (Self::Golem, "golem"),
        (Self::Boulder, "boulder"),
        (Self::Log, "log"),
        (Self::Snowball, "snowball"),
        (Self::Treant, "treant"),
        (Self::Stride, "stride"),
        (Self::Lava, "lava"),
        (Self::Fuse, "fuse"),
        (Self::Dig, "dig"),
        (Self::Slurp, "slurp"),
        (Self::Pebbles, "pebbles"),
        (Self::Scurry(false), "scurry"),
        (Self::Scurry(true), "scamper"),
        (Self::Clink, "clink"),
        (Self::Cuddle, "cuddle"),
        (Self::Boo, "boo"),
        (Self::Hatch, "hatch"),
        (Self::Tanuki, "tanuki"),
        (Self::Inflate, "inflate"),
        (Self::Yelp, "yelp"),
        (Self::Door, "door"),
        (Self::Airlock, "airlock"),
        (Self::Squeak, "squeak"),
        (Self::Hiss, "hiss"),
        (Self::Bellow, "bellow"),
        (Self::Omen(Trick::Burrow), "omen_burrow"),
        (Self::Omen(Trick::Dung), "omen_dung"),
        (Self::Omen(Trick::Swarm), "omen_swarm"),
        (Self::Omen(Trick::Ring), "omen_ring"),
        (Self::Omen(Trick::Candy), "omen_candy"),
        (Self::Omen(Trick::Blobs), "omen_blobs"),
        (Self::Omen(Trick::Blink), "omen_blink"),
        (Self::Omen(Trick::Tails), "omen_tails"),
        (Self::Omen(Trick::Hook), "omen_hook"),
        (Self::Omen(Trick::Kegs), "omen_kegs"),
        (Self::Omen(Trick::Spiral), "omen_spiral"),
        (Self::Omen(Trick::Wave), "omen_wave"),
        (Self::Win, "win"),
        (Self::Place, "place"),
        (Self::Erase, "erase"),
        (Self::Undo, "undo"),
        (Self::Redo, "redo"),
        (Self::Select, "select"),
        (Self::Page, "page"),
        (Self::Memories, "memories"),
        (Self::Chirp, "chirp"),
        (Self::Mumble, "mumble"),
        (Self::Studio, "studio"),
    ];

    /// A-t-il plusieurs versions ? Ce sont ceux qui reviennent sans arret.
    fn has_versions(self) -> bool {
        matches!(
            self,
            Self::Jump
                | Self::Dash
                | Self::Stomp
                | Self::Smash
                | Self::Shatter
                | Self::Splash
                | Self::Step(..)
        )
    }

    /// Les noms de ses fichiers : stomp, stomp_b, stomp_c et stomp_d.
    fn files(self, name: &str) -> Vec<String> {
        let others = VERSIONS.iter().filter(|_| self.has_versions());
        let others = others.map(|letter| format!("{name}{letter}"));
        std::iter::once(name.to_string()).chain(others).collect()
    }

    /// De combien sa hauteur change d'une fois a l'autre : il revient sans arret,
    /// et toujours pareil, il lasserait. Rien pour les notes et les petits airs,
    /// qui sonneraient faux, ni pour les signaux, qu'on doit reconnaitre.
    fn spread(self) -> f32 {
        match self {
            Self::Step(..) | Self::Scurry(_) | Self::Clink => 0.12,
            Self::Climb(_) | Self::Stem(_) | Self::Pebbles | Self::Leaves => 0.08,
            Self::Jump
            | Self::Dash
            | Self::Stomp
            | Self::Smash
            | Self::Shatter
            | Self::Splash
            | Self::Cannon
            | Self::Tnt
            | Self::Boing
            | Self::Fire
            | Self::Bite
            | Self::Gulp
            | Self::Rope
            | Self::Crate
            | Self::Shell
            | Self::Boulder
            | Self::Log
            | Self::Dig
            | Self::Slurp
            | Self::Laser
            | Self::Hurt
            | Self::Squeak => 0.06,
            _ => 0.0,
        }
    }

    /// Le bruit a jouer, et sa vitesse : plus vite, il est plus aigu.
    fn pitched(self) -> (Self, f32) {
        /// La gamme majeure, en demi-tons. Il reste sur la derniere note.
        const SCALE: [f32; 8] = [0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0, 12.0];
        if let Self::Note(steps) = self {
            return (Self::Note(0), (f32::from(steps) / 12.0).exp2());
        }
        if let Self::Step(floor, heavy) = self {
            return (Self::Step(floor, false), if heavy { 0.78 } else { 1.0 });
        }
        if let Self::Climb(other) = self {
            return (Self::Climb(false), if other { 1.12 } else { 1.0 });
        }
        if let Self::Stem(other) = self {
            return (Self::Stem(false), if other { 1.12 } else { 1.0 });
        }
        let Self::Combo(rank) = self else {
            return (self, 1.0);
        };
        let note = (rank.max(1) as usize - 1).min(SCALE.len() - 1);
        (Self::Coin, (SCALE[note] / 12.0).exp2())
    }
}

/// La fin du nom des autres versions d'un bruit.
const VERSIONS: [&str; 3] = ["_b", "_c", "_d"];

/// Le nom d'un bruit, quelle que soit sa version : stomp_c donne stomp.
pub fn family(file: &str) -> &str {
    let ending = VERSIONS.iter().find_map(|letter| file.strip_suffix(letter));
    ending.unwrap_or(file)
}

/// La version a jouer apres `last`, parmi `count` : jamais deux fois la meme de
/// suite. `luck` : de -1 a 1.
fn next_version(last: Option<usize>, count: usize, luck: f32) -> usize {
    let among = |choices: usize| {
        let place = (luck + 1.0) / 2.0 * choices as f32;
        (place as usize).min(choices - 1)
    };
    match last {
        Some(last) if count > 1 => (last + 1 + among(count - 1)) % count,
        _ => among(count),
    }
}

/// Un nombre de -1 a 1 pour le `count`-ieme bruit. Avec le nombre d'or, deux de
/// suite sont toujours loin l'un de l'autre : le hasard, lui, se repete.
fn wander(count: u32) -> f32 {
    const GOLDEN: f64 = 0.618_033_988_749_895;
    ((f64::from(count) * GOLDEN).fract() * 2.0 - 1.0) as f32
}

#[derive(Resource)]
struct Sounds {
    /// Toutes les versions de chaque bruit.
    sfx: HashMap<Sfx, Vec<Handle<AudioSource>>>,
    click: Handle<AudioSource>,
    lose: Handle<AudioSource>,
}

/// La musique en cours : 0 a l'accueil, sinon le numero du niveau.
#[derive(Component, PartialEq)]
struct Music(usize);

/// La musique du niveau attend, pendant qu'il est dans un souterrain ou dans son
/// carnet.
#[derive(Component)]
struct Waiting;

/// La musique de l'accueil, puis celle de chaque niveau, puis celles de
/// `SPECIAL`.
#[derive(Resource)]
struct Playlist(Vec<Handle<Song>>);

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((MufflePlugin, HumPlugin))
            .add_message::<Sfx>()
            .add_systems(Startup, setup_sounds)
            .add_systems(OnEnter(AppState::Lost), play_lose)
            .add_systems(
                Update,
                (
                    watch_focus,
                    play_sfx,
                    play_clicks,
                    // Le silence devant un boss finit une image apres l'arrivee
                    // de sa musique : celle du niveau ne repart pas entre les deux.
                    (hold_still, choose_music, update_music, muffle_music).chain(),
                ),
            );
    }
}

fn setup_sounds(mut commands: Commands, assets: Res<AssetServer>, levels: Res<Levels>) {
    commands.insert_resource(Sounds {
        sfx: Sfx::ALL
            .map(|(sfx, name)| {
                let files = sfx.files(name).into_iter();
                let versions = files.map(|file| assets.load(format!("sounds/{file}.ogg")));
                (sfx, versions.collect())
            })
            .into(),
        click: assets.load("sounds/click.ogg"),
        lose: assets.load("sounds/lose.ogg"),
    });

    let title = TITLE.to_string();
    let songs = levels.names().map(|(number, _)| level_song(number));
    // Un niveau sans musique garde celle de l'accueil.
    let songs = songs.map(|song| song.unwrap_or(title.clone()));
    // Les dernieres : voir `special_song`.
    let songs = std::iter::once(title.clone())
        .chain(songs)
        .chain(SPECIAL.map(|name| format!("sounds/levels/{name}.ogg")));
    commands.insert_resource(Playlist(songs.map(|song| assets.load(song)).collect()));
}

/// La musique de l'accueil ; les autres ont leur dossier.
const TITLE: &str = "sounds/music.ogg";
const SONGS: &str = "sounds/levels/";

/// Ce son est une musique, qui se charge comme une `Song`.
pub fn is_song(path: &str) -> bool {
    path == TITLE || path.starts_with(SONGS)
}

/// Les musiques qui ne sont pas celles d'un niveau.
const SPECIAL: [&str; 12] = [
    "map", "boss", "captain", "story", "credits", "dark", "cellar", "stars", "101", "102", "103",
    "104",
];

/// La place d'une de ces musiques, dans une liste de `count` musiques.
fn special_song(name: &str, count: usize) -> usize {
    let index = SPECIAL.iter().position(|&song| song == name);
    count - SPECIAL.len() + index.expect("la musique est dans SPECIAL")
}

/// Le fichier N.ogg du niveau N, s'il existe.
fn level_song(number: usize) -> Option<String> {
    let song = format!("sounds/levels/{number}.ogg");
    let file = FileAssetReader::get_base_path().join("assets").join(&song);
    file.exists().then_some(song)
}

/// Change de musique en arrivant dans un niveau, sur la carte, dans l'histoire ou a
/// l'accueil. Une mort, une pause ou un souterrain ne la font pas repartir du debut.
#[allow(clippy::too_many_arguments)]
fn choose_music(
    mut commands: Commands,
    playlist: Res<Playlist>,
    state: Res<State<AppState>>,
    on_title: Res<OnTitle>,
    game: Res<Game>,
    story: Res<Story>,
    (levels, journey): (Res<Levels>, Res<Journey>),
    level: Option<Res<Level>>,
    hero: Option<Single<(&Transform, &Player)>>,
    playing: Query<(Entity, &Music, Has<Waiting>)>,
    mut below: Local<bool>,
) {
    // Elle commence avec l'accueil.
    if *state.get() == AppState::Splash {
        return;
    }
    let special = |name| special_song(name, playlist.0.len());
    // Touche, il traverse le sol en tombant : ca ne compte pas.
    let hero = hero.as_deref().copied();
    if let (Some(level), Some((place, player))) = (&level, hero)
        && player.death.is_none()
    {
        *below = level.in_cellar(place.translation.truncate(), *below);
    }
    // Un combat de boss, un souterrain, ou la foret sans lumiere. La cale garde la musique du
    // bateau.
    let moment = level.and_then(|level| {
        let haunted = level.theme == Theme::Haunted;
        if haunted && hero.is_some_and(|(place, _)| level.is_dark(place.translation.x)) {
            return Some(special("dark"));
        }
        let in_den = hero.is_some_and(|(place, _)| level.in_den(place.translation.x));
        if *below || in_den {
            return Some(special("cellar"));
        }
        let boss = level.boss.as_ref().filter(|boss| boss.is_fighting())?;
        let captain = boss.kind == Kind::Captain;
        Some(special(if captain { "captain" } else { "boss" }))
    });
    let wanted = Music(match (state.get(), moment) {
        // Le carnet de souvenirs a la musique de l'histoire.
        (AppState::Memoir, _) => special("story"),
        (AppState::LevelSelect, _) if journey.in_secret() => special("stars"),
        (AppState::LevelSelect, _) => special("map"),
        (AppState::Story, _) if story.in_credits() => special("credits"),
        (AppState::Won, _) => special("credits"),
        (AppState::Story, _) => special("story"),
        // `OnTitle` a une image de retard en quittant la carte.
        (state, _) if on_title.0 && *state != AppState::Playing => 0,
        (_, Some(song)) => song,
        _ => match SPECIAL.iter().find(|name| **name == game.level.to_string()) {
            Some(secret) => special(secret),
            None => levels.song(game.level),
        },
    });
    let mut ready = false;
    for (entity, music, waits) in &playing {
        if *music == wanted {
            ready = true;
            if waits {
                commands.entity(entity).remove::<Waiting>();
            }
        } else if wanted.0 != special("cellar") && *state.get() != AppState::Memoir {
            commands.entity(entity).despawn();
        } else if !waits {
            commands.entity(entity).insert(Waiting);
        }
    }
    if ready {
        return;
    }
    let Some(song) = playlist.0.get(wanted.0) else {
        return;
    };
    commands.spawn((
        wanted,
        AudioPlayer(song.clone()),
        PlaybackSettings {
            // Elle tourne deja en boucle (voir muffle.rs).
            mode: PlaybackMode::Once,
            // update_music la lance, au volume des reglages.
            paused: true,
            ..default()
        },
    ));
}

/// Une autre fenetre est devant celle du jeu.
static AWAY: AtomicBool = AtomicBool::new(false);

/// Coupe le son, ou met en pause, quand on quitte la fenetre.
fn watch_focus(
    settings: Res<Settings>,
    state: Res<State<AppState>>,
    game: Res<Game>,
    mut events: MessageReader<WindowFocused>,
    mut next: ResMut<NextState<AppState>>,
) {
    let Some(event) = events.read().last() else {
        return;
    };
    AWAY.store(!event.focused, Ordering::Relaxed);
    // Comme avec Echap : pas pendant la scene de fin.
    let playing = *state.get() == AppState::Playing && game.status == Status::Playing;
    if !event.focused && playing && settings.pause_away {
        next.set(AppState::Paused);
    }
}

/// Un volume des reglages (en %) vers celui de Bevy, volume general compris.
pub fn volume(settings: &Settings, level: u8) -> Volume {
    if AWAY.load(Ordering::Relaxed) && settings.mute_away {
        return Volume::Linear(0.0);
    }
    Volume::Linear(f32::from(settings.general) / 100.0 * f32::from(level) / 100.0)
}

/// Joue un son une seule fois, puis supprime son entite.
fn play(commands: &mut Commands, sound: &Handle<AudioSource>, speed: f32, settings: &Settings) {
    commands.spawn((
        AudioPlayer::new(sound.clone()),
        PlaybackSettings::DESPAWN
            .with_volume(volume(settings, settings.sfx))
            .with_speed(speed),
    ));
}

fn play_sfx(
    mut commands: Commands,
    sounds: Res<Sounds>,
    settings: Res<Settings>,
    hero: Option<Single<&Transform, With<Player>>>,
    mut requests: MessageReader<Sfx>,
    mut heard: MessageReader<Heard>,
    mut count: Local<u32>,
    mut last: Local<HashMap<Sfx, usize>>,
) {
    let hero = hero.map_or(Vec2::ZERO, |hero| hero.translation.truncate());
    let placed_ones = heard
        .read()
        .map(|Heard(sfx, place)| (sfx, Some(place.x - hero.x)));
    for (sfx, gap) in requests.read().map(|sfx| (sfx, None)).chain(placed_ones) {
        *count = count.wrapping_add(1);
        let luck = wander(*count);
        let varied = 1.0 + sfx.spread() * luck;
        let (sfx, speed) = sfx.pitched();
        let speed = speed * varied;
        if let Some(versions) = sounds.sfx.get(&sfx) {
            // Un autre tirage : sinon, chaque version aurait toujours la meme hauteur.
            let luck = random() * 2.0 - 1.0;
            let version = next_version(last.get(&sfx).copied(), versions.len(), luck);
            last.insert(sfx, version);
            let sound = &versions[version];
            match gap {
                Some(gap) => {
                    let volume = volume(&settings, settings.sfx);
                    commands.spawn(placed(sound, volume, speed, gap));
                }
                None => play(&mut commands, sound, speed, &settings),
            }
        }
    }
}

/// Un "clic" quand on valide un bouton de menu.
fn play_clicks(
    mut commands: Commands,
    sounds: Res<Sounds>,
    settings: Res<Settings>,
    mut actions: MessageReader<Action>,
) {
    if actions.read().count() > 0 {
        play(&mut commands, &sounds.click, 1.0, &settings);
    }
}

fn play_lose(mut commands: Commands, sounds: Res<Sounds>, settings: Res<Settings>) {
    play(&mut commands, &sounds.lose, 1.0, &settings);
}

/// L'etoile presse la musique, qui monte aussi de quatre demi-tons ; elle
/// ralentit doucement a la fin, pour prevenir.
const RUSH: f32 = 1.26;
const CALM_DOWN: f32 = 0.7;

/// La vitesse de la musique : seule l'etoile la change, une fois sa mise en
/// scene finie (voir boost.rs).
fn music_speed(player: Option<&Player>) -> f32 {
    let star = player
        .filter(|player| player.death.is_none() && !player.awaits(Item::Star))
        .map_or(0.0, |player| player.star);
    1.0 + (RUSH - 1.0) * (star / CALM_DOWN).min(1.0)
}

/// Le heros a-t-il plonge dans la mer ? `was` : il y etait deja. A la surface,
/// la musique n'hesite pas. Un niveau tout sous l'eau garde sa musique : elle
/// est faite pour.
fn is_under(level: &Level, place: Vec2, was: bool) -> bool {
    let height = if was { 0.0 } else { 14.0 };
    !level.water && level.swims(place + Vec2::Y * height)
}

/// Etouffe la musique tant qu'il nage sous la surface.
fn muffle_music(
    state: Res<State<AppState>>,
    level: Option<Res<Level>>,
    hero: Option<Single<(&Transform, &Player)>>,
    mut under: Local<bool>,
) {
    let in_level = matches!(state.get(), AppState::Playing | AppState::Paused);
    *under = in_level
        && level.zip(hero).is_some_and(|(level, hero)| {
            let (place, player) = *hero;
            player.death.is_none() && is_under(&level, place.translation.truncate(), *under)
        });
    set_muffled(*under);
}

/// La musique tourne a l'accueil, en jeu, dans l'histoire et dans les reglages. Elle se tait
/// quand il attrape le drapeau.
fn update_music(
    state: Res<State<AppState>>,
    settings: Res<Settings>,
    game: Res<Game>,
    hush: Res<Hush>,
    hero: Option<Single<&Player>>,
    mut music: Query<(&mut AudioSink, Has<Waiting>), With<Music>>,
) {
    let in_level = matches!(state.get(), AppState::Playing | AppState::Paused);
    let hero = hero.as_deref().copied().filter(|_| in_level);
    let speed = music_speed(hero);
    // L'AudioSink n'existe qu'une fois le fichier charge.
    for (mut sink, waits) in &mut music {
        // Elle laisse la place a une fanfare, ou a un grand moment (voir fanfare.rs).
        sink.set_volume(volume(&settings, settings.music) * Volume::Linear(hush.level()));
        if sink.speed() != speed {
            sink.set_speed(speed);
        }
        match state.get() {
            _ if waits || hush.level() == 0.0 => sink.pause(),
            AppState::Playing if game.status == Status::Finale => sink.pause(),
            AppState::MainMenu
            | AppState::Welcome
            | AppState::Players
            | AppState::Difficulty
            | AppState::LevelSelect
            | AppState::Story
            | AppState::Won
            | AppState::Shop
            | AppState::Achievements
            | AppState::Podium
            | AppState::Stats
            | AppState::Memoir
            | AppState::MyLevels
            | AppState::Playing
            | AppState::Settings => sink.play(),
            _ => sink.pause(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{hero::Death, item::STAR_TIME, muffle::Layer, physics::TILE};
    use bevy::ecs::system::RunSystemOnce;

    /// Un nouveau niveau sans musique : l'ajouter dans generate_music.py.
    #[test]
    fn every_level_has_its_own_music() {
        let levels = Levels::load();
        for (number, name) in levels.all() {
            assert!(level_song(number).is_some(), "{number}. {name}");
        }
        for number in levels.secrets() {
            assert!(SPECIAL.contains(&number.to_string().as_str()));
        }
    }

    /// Sans ses couches, une musique ne reagirait a rien (voir tension.rs).
    #[test]
    fn every_level_song_has_its_layers() {
        let levels = Levels::load();
        let songs = levels.all().map(|(number, _)| level_song(number).unwrap());
        let calm = ["map", "story", "credits", "stars"];
        let special = SPECIAL.iter().filter(|name| !calm.contains(name));
        let special = special.map(|name| format!("sounds/levels/{name}.ogg"));
        let assets = FileAssetReader::get_base_path().join("assets");
        for song in songs.chain(special) {
            for layer in Layer::ALL {
                let file = layer.file(&song);
                assert!(assets.join(&file).exists(), "{file}");
            }
        }
    }

    /// Le combo : la note monte a chaque ennemi, d'une octave au plus.
    #[test]
    fn the_combo_climbs_the_scale() {
        let mut world = World::new();
        world.init_resource::<Messages<Sfx>>();
        world.init_resource::<Messages<Heard>>();
        world.init_resource::<Settings>();
        world.insert_resource(Sounds {
            sfx: [(Sfx::Coin, vec![Handle::default()])].into(),
            click: Handle::default(),
            lose: Handle::default(),
        });
        for rank in 1..=10 {
            world.write_message(Sfx::Combo(rank));
        }
        world.run_system_once(play_sfx).unwrap();
        let mut played = world.query::<&PlaybackSettings>();
        let mut speeds: Vec<_> = played.iter(&world).map(|sound| sound.speed).collect();
        speeds.sort_by(f32::total_cmp);
        assert_eq!(speeds.len(), 10);
        assert!(speeds[..8].windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!((speeds[0], speeds[7], speeds[9]), (1.0, 2.0, 2.0));
    }

    /// Toutes les versions s'entendent, et jamais la meme deux fois de suite.
    #[test]
    fn versions_take_turns() {
        assert_eq!(Sfx::Stomp.files("stomp").len(), 4);
        assert_eq!(Sfx::Coin.files("coin"), ["coin"]);
        let mut last = None;
        let mut heard = [0; 4];
        for _ in 0..4000 {
            let version = next_version(last, 4, random() * 2.0 - 1.0);
            assert_ne!(last, Some(version));
            heard[version] += 1;
            last = Some(version);
        }
        assert!(heard.iter().all(|&times| times > 800), "{heard:?}");
        for luck in [-1.0, 0.0, 1.0] {
            assert_eq!(next_version(Some(0), 1, luck), 0);
        }
    }

    /// Un bruit qui revient change un peu a chaque fois ; un air, jamais.
    #[test]
    fn repeated_sounds_never_sound_twice_the_same() {
        for count in 0..10_000 {
            let (one, next) = (wander(count), wander(count + 1));
            assert!((-1.0..=1.0).contains(&one));
            assert!((one - next).abs() > 0.5, "{count}");
        }
        for (sfx, name) in Sfx::ALL {
            assert!((0.0..0.15).contains(&sfx.spread()), "{name}");
        }
        for tune in [Sfx::Coin, Sfx::Combo(3), Sfx::Note(4), Sfx::Medal, Sfx::Win] {
            assert_eq!(tune.spread(), 0.0);
        }
    }

    /// La mer de l'ile etouffe la musique, pas les abysses ni la terre ferme.
    #[test]
    fn only_a_dive_muffles_the_music() {
        let levels = Levels::load();
        let level = |number| Level::new(levels.get(number).unwrap());
        let at = |x: f32, y: f32| Vec2::new(x, y) * TILE;
        let island = level(14);
        assert!(is_under(&island, at(120.0, -1.0), false));
        assert!(!is_under(&island, at(120.0, 3.0), true));
        assert!(!is_under(&island, at(105.0, -1.0), false));
        // A la surface, il garde le son qu'il avait.
        let surface = at(120.0, 1.6);
        assert!(!is_under(&island, surface, false) && is_under(&island, surface, true));
        let abyss = level(11);
        assert!(abyss.swims(abyss.spawn) && !is_under(&abyss, abyss.spawn, true));
    }

    /// La musique ne se presse que pour l'etoile, et finit a sa vitesse.
    #[test]
    fn only_the_star_rushes_the_music() {
        let mut player = Player::default();
        (player.wings, player.ring) = (true, 5.0);
        assert_eq!(music_speed(None), 1.0);
        assert_eq!(music_speed(Some(&player)), 1.0);
        player.star = STAR_TIME;
        assert_eq!(music_speed(Some(&player)), RUSH);
        player.star = CALM_DOWN / 2.0;
        let slower = music_speed(Some(&player));
        assert!(slower > 1.0 && slower < RUSH);
        // Il brandit encore l'etoile, ou il vient d'etre touche.
        player.star = STAR_TIME;
        player.start_boost(Item::Star);
        assert_eq!(music_speed(Some(&player)), 1.0);
        player.boost = None;
        player.death = Some(Death::new(true));
        assert_eq!(music_speed(Some(&player)), 1.0);
    }

    /// Un son qui manque ne se remarquerait qu'en jouant.
    #[test]
    fn every_sound_has_its_file() {
        let folder = FileAssetReader::get_base_path().join("assets/sounds");
        for (sfx, name) in Sfx::ALL {
            for file in sfx.files(name) {
                assert!(folder.join(format!("{file}.ogg")).exists(), "{file}");
                assert_eq!(family(&file), name);
            }
        }
        for name in SPECIAL {
            assert!(folder.join(format!("levels/{name}.ogg")).exists(), "{name}");
        }
        for name in [
            "crusher",
            "geyser",
            "cannon",
            "ice_shot",
            "crack",
            "rubble",
            "chomp",
            "spit",
            "beep",
            "explosion",
        ] {
            assert!(folder.join(format!("{name}.ogg")).exists(), "{name}");
        }
        for name in ["portal", "laser", "bonus", "star"] {
            let file = folder.join(format!("ambience/{name}.ogg"));
            assert!(file.exists(), "ambience/{name}");
        }
    }
}
