//! Le mode capture, pour les images et la video de la page Steam : seulement
//! avec `--features capture` (voir generate_screenshots.py). Le jeu suit une
//! fiche, appuie sur de vraies touches, et avance d'un soixantieme de seconde
//! par image, meme si le rendu est plus lent.
//!
//! Ses sauvegardes sont a part, a cote de la fiche : jamais celles du joueur.

use std::{
    env, fs,
    io::Write,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        OnceLock,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

use bevy::{
    camera::NormalizedRenderTarget,
    input::{
        ButtonState, InputSystems,
        keyboard::{Key, KeyboardInput},
        mouse::AccumulatedMouseMotion,
    },
    picking::{
        PickingSystems,
        pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput},
    },
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
    time::TimeUpdateStrategy,
    window::{PrimaryWindow, WindowRef, WindowResolution},
};
use serde::Deserialize;

use crate::{
    art::Art,
    boss::duel::Fighter,
    enemy::Enemy,
    fade,
    game::Game,
    gamepad::{Pad, read_pads},
    item::STAR_TIME,
    level::Level,
    menu::{Action, AppState},
    pan::plain_volume,
    physics::{TILE, Velocity},
    player::Player,
    power::{RING_TIME, SHOTS},
    save,
    select::Journey,
    tanuki,
    times::LevelTime,
    workshop::Shelf,
};

/// Les fiches ne vivent que dans ce dossier, et leurs sauvegardes avec elles.
const HOME: &str = "target/steam/capture";
/// La fiche a jouer.
const SHEET: &str = "KITSU_CAPTURE";
/// Combien de fenetres sont deja ouvertes.
const SLOT: &str = "KITSU_CAPTURE_SLOT";
const DASH: KeyCode = KeyCode::KeyE;
/// La taille de l'image : celle des reglages de la fiche. En hauteur pour TikTok.
static SIZE: OnceLock<[u32; 2]> = OnceLock::new();
const RATE: u32 = 60;
/// Le temps que les images du jeu soient chargees.
const WAIT: u32 = 200;
/// Et celui que la liste des niveaux s'affiche.
const OPENS: u32 = 30;

/// Par-dessus les autres, et decalees : toujours visibles, meme a plusieurs.
pub fn place() -> WindowPosition {
    let slot = env::var(SLOT).ok().and_then(|slot| slot.parse().ok());
    WindowPosition::At(IVec2::splat(60 + 240 * slot.unwrap_or(0)))
}

fn sheet_path() -> PathBuf {
    let path = env::var(SHEET).expect("il manque la fiche, dans KITSU_CAPTURE");
    let path = PathBuf::from(path);
    assert!(path.starts_with(HOME), "la fiche doit etre dans {HOME}");
    path
}

/// Le dossier des sauvegardes : il porte le nom de la fiche.
pub fn saves() -> PathBuf {
    sheet_path().with_extension("save")
}

/// Toujours la meme suite, de 0 a 1.
pub fn random() -> f32 {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let count = COUNT.fetch_add(1, Ordering::Relaxed) + 1;
    (count as f32 * 0.618_034).fract()
}

/// Exactement cette taille en vrais pixels, meme sur un ecran Retina.
pub fn resolution(wanted: [u32; 2]) -> WindowResolution {
    let [width, height] = *SIZE.get_or_init(|| wanted);
    WindowResolution::new(width, height).with_scale_factor_override(1.0)
}

/// Les temps sont en secondes depuis le debut du niveau, les places en cases.
#[derive(Resource, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Sheet {
    level: usize,
    /// "map", "shop", "achievements", "podium", "stats", "memoir", "levels" ou
    /// "editor" ; sinon, on joue.
    screen: String,
    at: Option<[f32; 2]>,
    gifts: Vec<String>,
    /// Il court et saute tout seul ce qui le gene, jusqu'a cette colonne.
    robot: Option<f32>,
    /// Ou il passe ensuite, d'un point a l'autre.
    path: Vec<[f32; 2]>,
    /// Il attend, avant de suivre cette route.
    wait: f32,
    /// Il se bat tout seul contre le boss (voir boss/duel.rs) : la graine.
    fight: Option<u64>,
    /// De quand a quand, et la touche.
    keys: Vec<(f32, f32, KeyCode)>,
    /// La souris : quand, ou dans l'image, et si elle appuie.
    mouse: Vec<(f32, f32, f32, bool)>,
    stills: Vec<(f32, String)>,
    film: Option<Film>,
    end: f32,
}

#[derive(Deserialize, Clone)]
struct Film {
    from: f32,
    to: f32,
    path: String,
}

#[derive(Resource, Default)]
struct Reel {
    boot: u32,
    step: u32,
    started: bool,
    placed: bool,
    /// Combien d'images demandees ne sont pas encore arrivees.
    waiting: u32,
    camera: Option<Child>,
    /// Les touches que la fiche garde appuyees.
    held: Vec<KeyCode>,
    fighter: Option<Fighter>,
    /// Combien de points de la route sont deja passes.
    passed: usize,
    /// Un saut du robot, tant qu'il monte.
    leaps: bool,
}

impl Reel {
    fn clock(&self) -> f32 {
        self.step as f32 / RATE as f32
    }
}

pub struct CapturePlugin;

impl Plugin for CapturePlugin {
    fn build(&self, app: &mut App) {
        let text = fs::read_to_string(sheet_path()).expect("fiche illisible");
        let sheet: Sheet = serde_json::from_str(&text).expect("fiche mal ecrite");
        let step = Duration::from_secs_f64(1.0 / f64::from(RATE));
        app.insert_resource(sheet)
            .init_resource::<Reel>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(step))
            .add_systems(
                PreUpdate,
                (begin, play, touch)
                    .chain()
                    .after(InputSystems)
                    .after(read_pads)
                    .before(PickingSystems::ProcessInput),
            )
            .add_systems(Update, shoot)
            .add_systems(
                PostUpdate,
                // Bevy lance les sons juste apres.
                (note_sounds.before(TransformSystems::Propagate), hush).chain(),
            );
    }
}

/// Va au niveau, ou a l'ecran demande.
#[allow(clippy::too_many_arguments)]
fn begin(
    mut commands: Commands,
    sheet: Res<Sheet>,
    mut reel: ResMut<Reel>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
    mut game: ResMut<Game>,
    mut journey: ResMut<Journey>,
) {
    reel.boot += 1;
    if reel.boot < WAIT || reel.started || *state.get() == AppState::Splash {
        return;
    }
    reel.started = true;
    match sheet.screen.as_str() {
        "map" => {
            commands.run_system_cached(save::unlock_everything);
            journey.wait_at(sheet.level);
            next.set(AppState::LevelSelect);
        }
        "shop" => next.set(AppState::Shop),
        screen @ ("achievements" | "podium" | "stats" | "memoir") => {
            commands.run_system_cached(save::unlock_everything);
            next.set(match screen {
                "podium" => AppState::Podium,
                "stats" => AppState::Stats,
                "memoir" => AppState::Memoir,
                _ => AppState::Achievements,
            });
        }
        "editor" | "levels" => next.set(AppState::MyLevels),
        _ => {
            *game = Game::at_level(sheet.level, 0);
            fade::start_level(&mut commands, &mut next);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn play(
    mut commands: Commands,
    sheet: Res<Sheet>,
    mut reel: ResMut<Reel>,
    state: Res<State<AppState>>,
    (art, mut level, time, game): (Res<Art>, ResMut<Level>, Res<LevelTime>, Res<Game>),
    (mut pad, mut actions, mut typed): (
        ResMut<Pad>,
        MessageWriter<Action>,
        MessageWriter<KeyboardInput>,
    ),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut motion: ResMut<AccumulatedMouseMotion>,
    mut window: Single<(Entity, &mut Window), With<PrimaryWindow>>,
    hero: Single<(&mut Transform, &mut Velocity, &mut Player), Without<Enemy>>,
    foes: Query<&Enemy>,
) {
    let ready = match sheet.screen.as_str() {
        "map" => *state.get() == AppState::LevelSelect,
        "editor" => *state.get() != AppState::MainMenu,
        _ => *state.get() != AppState::MainMenu && *state.get() != AppState::Splash,
    };
    // Une vraie manette changerait les touches montrees, ou jouerait.
    *pad = Pad::default();
    if !reel.started || !ready {
        return;
    }
    reel.step += 1;
    let now = reel.clock();
    // Le seul niveau de l'atelier : celui de la fiche.
    if sheet.screen == "editor" && reel.step == OPENS {
        actions.write(Action::Shelf(Shelf::Edit(0)));
    }
    let (mut transform, mut velocity, mut player) = hero.into_inner();
    if !reel.placed && reel.step > 2 && sheet.screen.is_empty() {
        reel.placed = true;
        if let Some([x, y]) = sheet.at {
            transform.translation.x = x * TILE;
            transform.translation.y = y * TILE;
            velocity.0 = Vec2::ZERO;
            let place = transform.translation.truncate();
            // L'ecran qui avance repart d'ici.
            if let Some(scroll) = &mut level.scroll {
                scroll.restart(place, time.seconds());
            }
        }
        let place = transform.translation.truncate();
        for gift in &sheet.gifts {
            match gift.as_str() {
                "wings" => player.wings = true,
                "bubble" => player.bubble = true,
                "star" => player.star = STAR_TIME,
                "fox" => player.shots = SHOTS,
                "ring" => player.ring = RING_TIME,
                "wolf" => player.become_wolf(),
                "tanuki" => tanuki::hatch(&mut commands, &art, place + Vec2::X * 1.5 * TILE),
                other => panic!("cadeau inconnu : {other}"),
            }
        }
    }
    let mut wanted: Vec<KeyCode> = sheet
        .keys
        .iter()
        .filter(|(from, to, _)| (*from..*to).contains(&now))
        .map(|(_, _, key)| *key)
        .collect();
    let place = transform.translation.truncate();
    let plays = *state.get() == AppState::Playing;
    if let Some(goal) = sheet.robot
        && now > 0.6
        && plays
        && place.x < goal * TILE
    {
        wanted.push(KeyCode::ArrowRight);
        if player.grounded {
            // L'arbre est loin derriere, mais pas ses racines.
            let roots = foes.iter().flat_map(|foe| &foe.tree.sprouts);
            let roots = roots.map(|root| root.foot + Vec2::Y * TILE / 2.0);
            let foes = foes.iter().map(|foe| foe.position).chain(roots);
            reel.leaps = is_blocked(&level, place, time.seconds(), foes);
        } else if velocity.0.y <= 0.0 {
            // Un battement d'ailes, au plus tard.
            reel.leaps = player.wings && velocity.0.y < -260.0;
        }
        if reel.leaps {
            wanted.push(KeyCode::Space);
        }
    }
    if let Some(&[x, y]) = sheet.path.get(reel.passed)
        && now > 0.6 + sheet.wait
        && plays
    {
        let gap = Vec2::new(x, y) - place / TILE;
        let bathes = level.swims(place);
        let lands = player.grounded || bathes;
        if gap.x.abs() < 0.4 && gap.y.abs() < 1.2 && lands {
            reel.passed += 1;
        }
        let side = if gap.x < 0.0 { -1 } else { 1 };
        if gap.x.abs() > 0.15 {
            let keys = [KeyCode::ArrowLeft, KeyCode::ArrowRight];
            wanted.push(keys[usize::from(side > 0)]);
        }
        if bathes {
            reel.leaps = gap.y > 0.0 && reel.step % 14 < 5;
        } else if player.grounded {
            let ahead = (place / TILE + Vec2::X * 0.9 * side as f32)
                .floor()
                .as_ivec2();
            let hole = (1..=5).all(|down| !level.is_solid(ahead - IVec2::Y * down));
            reel.leaps = gap.y > 0.8 || hole;
        } else if velocity.0.y <= 0.0 {
            reel.leaps = false;
        }
        if reel.leaps {
            wanted.push(KeyCode::Space);
        }
    }
    if let Some(seed) = sheet.fight {
        let fighter = reel.fighter.get_or_insert_with(|| Fighter::new(seed));
        let choice = fighter.play(&level, &player, place, velocity.0, time.seconds());
        if let Some((direction, jump, dash, pound)) = choice {
            wanted = [
                (direction < 0.0, KeyCode::ArrowLeft),
                (direction > 0.0, KeyCode::ArrowRight),
                (jump, KeyCode::Space),
                (dash, DASH),
                (pound, KeyCode::ArrowDown),
            ]
            .into_iter()
            .filter_map(|(held, key)| held.then_some(key))
            .collect();
        }
    }
    // Le vrai clavier ne compte pas, meme si la fenetre passe devant.
    keys.reset_all();
    for key in &reel.held {
        keys.press(*key);
    }
    keys.clear();
    for key in &reel.held {
        if !wanted.contains(key) {
            keys.release(*key);
        }
    }
    for key in &wanted {
        keys.press(*key);
    }
    // L'editeur, lui, lit les messages du clavier : l'essai, et l'outil ennemi.
    // Le tableau de diagnostic aussi : Cmd + T.
    let letter = |letter: &str| Key::Character(letter.into());
    let heard = [
        (KeyCode::Tab, Key::Tab),
        (KeyCode::Digit5, letter("5")),
        (KeyCode::KeyT, letter("t")),
    ];
    for (key_code, logical_key) in heard {
        if keys.just_pressed(key_code) {
            typed.write(KeyboardInput {
                key_code,
                logical_key,
                state: ButtonState::Pressed,
                text: None,
                repeat: false,
                window: window.0,
            });
        }
    }
    reel.held = wanted;
    point(&sheet, now, &mut mouse, &mut motion, &mut window.1);
    if reel.step.is_multiple_of(15) {
        println!(
            "{now:.2} s : x {:.1} y {:.1}, vies {}, pieces {}{}",
            place.x / TILE,
            place.y / TILE,
            game.lives,
            game.coins,
            if player.death.is_some() { ", mort" } else { "" },
        );
        if let Some(boss) = level.boss.as_ref().filter(|boss| boss.is_fighting()) {
            println!("  boss : {}", boss.status());
        }
    }
}

/// La souris glisse d'un point a l'autre. Seulement dans le jeu : la vraie ne
/// bouge pas, d'ou `bypass_change_detection`.
fn point(
    sheet: &Sheet,
    now: f32,
    mouse: &mut ButtonInput<MouseButton>,
    motion: &mut AccumulatedMouseMotion,
    window: &mut Mut<Window>,
) {
    let Some(last) = sheet.mouse.iter().rposition(|point| point.0 <= now) else {
        return;
    };
    let (start, x, y, pressed) = sheet.mouse[last];
    let mut place = Vec2::new(x, y);
    if let Some(&(end, x, y, _)) = sheet.mouse.get(last + 1) {
        place = place.lerp(Vec2::new(x, y), ((now - start) / (end - start)).min(1.0));
    }
    let window = window.bypass_change_detection();
    let old = window.physical_cursor_position().unwrap_or(place);
    window.set_physical_cursor_position(Some(place.as_dvec2()));
    motion.delta = place - old;
    if pressed {
        mouse.press(MouseButton::Left);
    } else {
        mouse.release(MouseButton::Left);
    }
}

/// Les boutons n'ecoutent pas la souris, mais ce qu'en dit Bevy.
fn touch(
    sheet: Res<Sheet>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<(Entity, &Window), With<PrimaryWindow>>,
    mut pointer: MessageWriter<PointerInput>,
) {
    let (entity, window) = *window;
    let Some(position) = window.cursor_position().filter(|_| !sheet.mouse.is_empty()) else {
        return;
    };
    let Some(target) = WindowRef::Primary.normalize(Some(entity)) else {
        return;
    };
    let mut send = |action| {
        let target = NormalizedRenderTarget::Window(target);
        pointer.write(PointerInput::new(
            PointerId::Mouse,
            Location { target, position },
            action,
        ));
    };
    send(PointerAction::Move { delta: Vec2::ZERO });
    if mouse.just_pressed(MouseButton::Left) {
        send(PointerAction::Press(PointerButton::Primary));
    }
    if mouse.just_released(MouseButton::Left) {
        send(PointerAction::Release(PointerButton::Primary));
    }
}

/// Faut-il sauter : un mur, un trou, un piege ou un ennemi juste devant ?
fn is_blocked(level: &Level, hero: Vec2, now: f32, mut foes: impl Iterator<Item = Vec2>) -> bool {
    let cell = (hero / TILE).floor().as_ivec2();
    let wall = level.is_solid(cell + IVec2::X) || level.is_solid(cell + IVec2::new(1, 1));
    let ahead = ((hero + Vec2::X * 0.9 * TILE) / TILE).floor().as_ivec2();
    let hole = (1..=5).all(|down| !level.is_solid(ahead - IVec2::Y * down));
    let close = |at: Vec2, reach: f32| {
        let gap = (at - hero) / TILE;
        (0.0..reach).contains(&gap.x) && gap.y.abs() < 1.3
    };
    let trap = level.hazards.iter().any(|hazard| {
        let area = hazard.area(now + 0.15);
        area.is_some_and(|(center, size)| close(center, 1.6 + size.x / 2.0 / TILE))
    });
    wall || hole || trap || foes.any(|foe| close(foe, 2.8))
}

/// Demande les images de cet instant, puis s'arrete quand tout est arrive.
fn shoot(mut commands: Commands, sheet: Res<Sheet>, mut reel: ResMut<Reel>) {
    if reel.step == 0 {
        return;
    }
    let step = reel.step;
    let frame = |time: f32| (time * RATE as f32).round() as u32;
    for (time, path) in &sheet.stills {
        if step == frame(*time) {
            let path = path.clone();
            reel.waiting += 1;
            commands.spawn(Screenshot::primary_window()).observe(
                move |shot: On<ScreenshotCaptured>, mut reel: ResMut<Reel>| {
                    picture(&shot.image).save(&path).expect("image perdue");
                    reel.waiting -= 1;
                },
            );
        }
    }
    if let Some(film) = &sheet.film
        && (frame(film.from)..frame(film.to)).contains(&step)
    {
        if reel.camera.is_none() {
            reel.camera = Some(camera(&film.path));
        }
        reel.waiting += 1;
        commands.spawn(Screenshot::primary_window()).observe(
            |shot: On<ScreenshotCaptured>, mut reel: ResMut<Reel>| {
                let picture = picture(&shot.image);
                let camera = reel
                    .camera
                    .as_mut()
                    .and_then(|camera| camera.stdin.as_mut());
                let camera = camera.expect("la video est fermee");
                camera.write_all(picture.as_raw()).expect("image perdue");
                reel.waiting -= 1;
            },
        );
    }
    if step > frame(sheet.end) && reel.waiting == 0 {
        if let Some(mut camera) = reel.camera.take() {
            drop(camera.stdin.take());
            assert!(camera.wait().expect("ffmpeg").success(), "ffmpeg a echoue");
        }
        // Tout est ecrit. Une fermeture normale reste parfois bloquee.
        std::process::exit(0);
    }
}

fn picture(image: &Image) -> image::RgbImage {
    let picture = image.clone().try_into_dynamic().expect("format inconnu");
    let picture = picture.to_rgb8();
    assert_eq!(
        Some(&[picture.width(), picture.height()]),
        SIZE.get(),
        "mauvaise taille"
    );
    // macOS ne dessine plus une fenetre entierement cachee.
    assert!(picture.iter().any(|light| *light > 0), "image noire");
    picture
}

/// Une video sans aucune perte : le montage la compressera.
fn camera(path: &str) -> Child {
    let [width, height] = SIZE.get().expect("fenetre pas encore ouverte");
    let size = format!("{width}x{height}");
    let rate = RATE.to_string();
    Command::new("ffmpeg")
        .args([
            "-y",
            "-loglevel",
            "error",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
        ])
        .args(["-s", &size, "-r", &rate, "-i", "-"])
        .args([
            "-c:v",
            "libx264rgb",
            "-qp",
            "0",
            "-preset",
            "ultrafast",
            path,
        ])
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg manque")
}

/// A ce rythme, le vrai son serait faux : on note chaque bruit, et le montage le
/// remet au bon instant.
fn note_sounds(
    reel: Res<Reel>,
    assets: Res<AssetServer>,
    mut sounds: Query<
        (&AudioPlayer, &mut PlaybackSettings, Option<&Transform>),
        Added<AudioPlayer>,
    >,
) {
    for (AudioPlayer(sound), mut settings, side) in &mut sounds {
        let once = matches!(settings.mode, bevy::audio::PlaybackMode::Despawn);
        if let Some(path) = assets.get_path(sound).filter(|_| once && reel.step > 0) {
            println!(
                "SON {:.4} {path} {:.4} {:.4} {:.3}",
                reel.clock(),
                plain_volume(&settings).to_linear(),
                settings.speed,
                side.map_or(0.0, |side| side.translation.x),
            );
        }
        settings.volume = bevy::audio::Volume::Linear(0.0);
    }
}

/// Le jeu se tait pendant qu'on filme.
fn hush(mut plain: Query<&mut AudioSink>, mut placed: Query<&mut SpatialAudioSink>) {
    for mut sink in &mut plain {
        sink.mute();
    }
    for mut sink in &mut placed {
        sink.mute();
    }
}
