//! Mini jeu de plateforme type Mario (Bevy 0.20).
//! Les images sont dans assets/ (voir generate_sprites.py).

// Sur Windows, pas de console derriere le jeu fini.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod access;
#[cfg(any(feature = "steam", test))]
mod account;
mod achievements;
mod ambience;
mod areas;
mod art;
mod backdrop;
mod background;
mod beaver;
mod bits;
mod bomb;
mod boost;
mod boss;
mod boxes;
mod breath;
mod butterfly;
mod camera;
#[cfg(feature = "capture")]
mod capture;
mod chain;
mod chameleon;
mod chatter;
mod checkpoint;
mod climber;
mod clip;
mod coral;
mod crash;
mod critter;
mod cuddle;
mod cups;
mod current;
mod dark;
mod debug;
mod defeat;
mod den;
mod diagnostic;
mod difficulty;
mod dirt;
mod disk;
mod display;
mod draft;
#[cfg(any(windows, test))]
mod dualsense;
mod echo;
mod editor;
mod enemy;
mod fade;
mod fanfare;
mod fear;
mod finish;
mod flower;
mod flurry;
mod gallery;
mod game;
mod gamepad;
mod gaze;
mod geyser;
mod ghost;
mod gift;
mod gleam;
mod golem;
mod graphics;
mod grass;
#[cfg(target_os = "macos")]
mod haptics;
mod hazard;
mod hero;
mod home;
mod hud;
mod hum;
mod icicle;
mod item;
mod keycap;
mod lang;
mod lesson;
mod lettering;
mod level;
#[cfg(any(target_os = "macos", windows, test))]
mod lightbar;
mod lighting;
mod medal;
mod memoir;
mod menu;
mod mine;
mod mole;
mod muffle;
mod note;
mod options;
mod pan;
mod particles;
mod pastime;
mod pause;
mod pet;
mod physics;
mod pipe;
mod plant;
mod player;
mod players;
mod poster;
mod power;
mod prints;
mod puddle;
mod pulley;
mod race;
mod results;
mod rope;
mod save;
mod scene;
mod scorch;
mod scrap;
mod scroll;
mod secret;
mod select;
mod settings;
mod share;
mod shell;
mod shock;
mod shop;
mod single;
mod smash;
mod snowball;
mod solver;
mod sound;
mod splash;
mod spots;
mod stats;
#[cfg(feature = "steam")]
mod steam;
mod steps;
mod story;
mod switch;
mod tanuki;
mod tension;
mod tide;
mod times;
mod title;
mod tnt;
mod tops;
mod transition;
mod treant;
mod ui;
mod veil;
mod victory;
mod water;
mod weather;
mod winded;
mod wolf;
mod workshop;
mod wreck;

use bevy::{log::LogPlugin, prelude::*};

use crate::{
    access::AccessPlugin,
    achievements::AchievementsPlugin,
    ambience::{AmbiencePlugin, cannon_shots, crusher_impacts, scrap_crunches},
    art::{animate, load_art, sway},
    backdrop::BackdropPlugin,
    background::{Stroll, breathe, scroll_background, spawn_background},
    bomb::{Boom, blow_bombs, hit_with_bombs, show_bombs},
    boost::{is_boosted, play_boost},
    boss::{BossPlugin, boss_fight},
    boxes::{drop_box, show_boxes},
    breath::BreathPlugin,
    butterfly::ButterflyPlugin,
    camera::{Shake, camera_follow, spawn_camera},
    chain::ChainPlugin,
    chameleon::{return_loot, show_loot, show_tongues},
    climber::climber_movement,
    crash::CrashPlugin,
    critter::CritterPlugin,
    cuddle::cuddle,
    cups::CupsPlugin,
    current::{CurrentPlugin, current_movement},
    dark::{fade_glows, spawn_darkness, swing_doors, twinkle, update_darkness, update_eyes},
    debug::{DebugPlugin, foes_move, is_on_foot, time_flows},
    defeat::DefeatPlugin,
    diagnostic::DiagnosticPlugin,
    difficulty::GatesPlugin,
    dirt::DirtPlugin,
    display::DisplayPlugin,
    echo::EchoPlugin,
    editor::EditorPlugin,
    enemy::{enemy_look, enemy_movement, knock_off, remove_dying, revive},
    fade::FadePlugin,
    fanfare::FanfarePlugin,
    fear::spread_fear,
    finish::play_finale,
    flurry::{drop_flake, feel_weather},
    gallery::GalleryPlugin,
    game::{Game, interactions, restart},
    gamepad::GamepadPlugin,
    gaze::GazePlugin,
    geyser::{geyser_eruptions, load_roar},
    ghost::ghost_movement,
    gift::{drop_gifts, raise_gifts},
    gleam::GleamPlugin,
    golem::roll_boulders,
    graphics::GraphicsPlugin,
    grass::GrassPlugin,
    hazard::{
        animate_springs, cloud_movement, gun_movement, hazard_movement, laser_movement,
        platform_movement, press_movement, trap_alarms, whale_movement,
    },
    hero::{animate_hero, dash_trail, play_death},
    home::HomePlugin,
    hud::{
        beat_last_heart, choose_hud, spawn_help_tag, spawn_hud, spawn_progress, spawn_timer,
        update_dashes, update_help_tag, update_hud, update_progress, update_timer,
    },
    hum::hum as sing,
    icicle::{icicle_movement, load_cracks},
    item::update_auras,
    keycap::KeycapPlugin,
    lesson::LessonPlugin,
    lettering::LetteringPlugin,
    level::{Levels, spawn_level},
    lighting::LightingPlugin,
    medal::{Medals, show_rescued, update_medals},
    menu::{AppState, MenuPlugin},
    mine::{load_alarms, mine_movement},
    mole::throw_soil,
    note::{Dip, dip_hero, lift_hero, play_notes},
    options::OptionsPlugin,
    pan::PanPlugin,
    pastime::{have_fun, start_pastimes},
    pause::PausePlugin,
    pet::{pet_movement, update_title_pet},
    pipe::{draw_veil, draw_welcome, glint_pipes, spawn_veil, spawn_welcome},
    plant::{load_growls, plant_movement},
    player::player_movement,
    players::PlayersPlugin,
    power::{spawn_power_tag, update_glows, update_power_tag, use_powers},
    prints::PrintsPlugin,
    puddle::PuddlePlugin,
    pulley::pulley_movement,
    race::{RacePlugin, run_race},
    rope::rope_movement,
    scene::ScenePlugin,
    scorch::ScorchPlugin,
    scroll::measure_view,
    select::SelectPlugin,
    settings::{Settings, SettingsPlugin},
    shell::{grab_shell, hold_shell, ram_with_shell, roll_shells},
    shock::ShockPlugin,
    shop::{ShopPlugin, update_head},
    single::SinglePlugin,
    smash::{Knocked, adjust_debris, bump_blocks, move_debris},
    snowball::roll_snowballs,
    sound::SoundPlugin,
    splash::SplashPlugin,
    stats::StatsPlugin,
    steps::StepsPlugin,
    story::StoryPlugin,
    switch::show_plates,
    tanuki::{mount, tanuki_look, tanuki_movement},
    tension::TensionPlugin,
    times::{BestTimes, HitStop, LevelTime, set_speed, tick_hit_stop, tick_time},
    title::TitlePlugin,
    tnt::{blow_tnt, show_blasts},
    tops::TopsPlugin,
    transition::TransitionPlugin,
    ui::FontPlugin,
    veil::lift_veils,
    water::WaterPlugin,
    weather::{WeatherPlugin, drift, roll_mist},
    winded::catch_breath,
    wolf::{bite, is_morphing, play_morph, swallow},
    workshop::WorkshopPlugin,
};

/// Ce que Bevy ne fait pas sur Mac, ou pas bien sous Windows.
struct SystemPlugins;

impl Plugin for SystemPlugins {
    fn build(&self, _app: &mut App) {
        #[cfg(any(target_os = "macos", windows))]
        _app.add_plugins(lightbar::LightbarPlugin);
        #[cfg(target_os = "macos")]
        _app.add_plugins(haptics::HapticsPlugin);
        #[cfg(windows)]
        _app.add_plugins(dualsense::DualsensePlugin);
        #[cfg(feature = "steam")]
        _app.add_plugins(steam::SteamPlugin);
        #[cfg(feature = "capture")]
        _app.add_plugins(capture::CapturePlugin);
    }
}

fn main() {
    crash::watch();
    #[cfg(feature = "steam")]
    if steam::relaunches() {
        return;
    }
    let Some(door) = single::enter() else {
        return;
    };
    // Avant de lire les sauvegardes : chaque compte a les siennes.
    #[cfg(feature = "steam")]
    steam::enter();
    // Lus en premier : ils decident de la fenetre.
    let settings = Settings::load();
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(display::window(&settings)),
                    ..default()
                })
                // Pas de lissage : le pixel art reste net.
                .set(ImagePlugin::default_nearest())
                .set(LogPlugin {
                    custom_layer: diagnostic::listeners,
                    ..default()
                }),
        )
        .insert_resource(door)
        .insert_resource(settings)
        .insert_resource(Levels::load())
        .insert_resource(BestTimes::load())
        .insert_resource(Medals::load())
        .add_message::<Knocked>()
        .add_message::<Boom>()
        .init_resource::<LevelTime>()
        .init_resource::<HitStop>()
        .init_resource::<Dip>()
        .init_resource::<Game>()
        .init_resource::<Stroll>()
        .init_resource::<Shake>()
        .add_systems(
            Startup,
            (
                (load_art, spawn_level, spawn_power_tag).chain(),
                spawn_camera,
                spawn_background,
                spawn_hud,
                spawn_timer,
                (spawn_progress, spawn_help_tag, spawn_veil, spawn_welcome),
                spawn_darkness.after(load_art),
                load_roar,
                load_cracks,
                load_growls,
                load_alarms,
            ),
        )
        .add_plugins((
            SystemPlugins,
            FadePlugin,
            GalleryPlugin,
            SinglePlugin,
            CrashPlugin,
        ))
        // Apres DefaultPlugins, dont les etats ont besoin.
        .add_plugins((
            FontPlugin,
            BossPlugin,
            MenuPlugin,
            DisplayPlugin,
            (GamepadPlugin, KeycapPlugin),
            SelectPlugin,
            (ShopPlugin, AchievementsPlugin, StatsPlugin, CupsPlugin),
            (
                SettingsPlugin,
                OptionsPlugin,
                GraphicsPlugin,
                (GleamPlugin, LightingPlugin),
                WeatherPlugin,
                (WaterPlugin, CurrentPlugin, ShockPlugin),
            ),
            (
                SoundPlugin,
                PanPlugin,
                TensionPlugin,
                FanfarePlugin,
                EchoPlugin,
                StepsPlugin,
                AmbiencePlugin,
                BackdropPlugin,
                AccessPlugin,
                LetteringPlugin,
            ),
            (SplashPlugin, TitlePlugin, LessonPlugin),
            (
                TransitionPlugin,
                (
                    DefeatPlugin,
                    HomePlugin,
                    PausePlugin,
                    PlayersPlugin,
                    ScenePlugin,
                    GrassPlugin,
                    (ButterflyPlugin, CritterPlugin, ChainPlugin),
                    BreathPlugin,
                    GazePlugin,
                    DirtPlugin,
                    PrintsPlugin,
                    (ScorchPlugin, PuddlePlugin),
                    flower::FlowerPlugin,
                    TopsPlugin,
                    RacePlugin,
                ),
                StoryPlugin,
                (
                    GatesPlugin,
                    den::DenPlugin,
                    poster::PosterPlugin,
                    memoir::MemoirPlugin,
                    chatter::ChatterPlugin,
                ),
                victory::VictoryPlugin,
            ),
            (WorkshopPlugin, EditorPlugin, DebugPlugin, DiagnosticPlugin),
        ))
        .add_systems(PreUpdate, tick_hit_stop)
        .add_systems(
            PostUpdate,
            (
                dip_hero.before(TransformSystems::Propagate),
                lift_hero.after(TransformSystems::Propagate),
            ),
        )
        .add_systems(
            Update,
            (
                // La logique du jeu s'arrete dans les menus.
                (
                    restart,
                    tick_time,
                    measure_view,
                    (
                        grab_shell,
                        mount,
                        player_movement.run_if(is_on_foot),
                        knock_off,
                    )
                        .chain(),
                    (
                        start_pastimes,
                        have_fun,
                        enemy_movement,
                        roll_shells,
                        roll_boulders,
                        roll_snowballs,
                        treant::run_treants,
                        hit_with_bombs,
                        throw_soil,
                    )
                        .chain()
                        .run_if(foes_move),
                    (hold_shell, ram_with_shell, show_bombs).chain(),
                    (boss_fight, tanuki_movement).chain(),
                    (
                        (
                            (hazard_movement, press_movement).chain(),
                            gun_movement,
                            laser_movement,
                            trap_alarms,
                        ),
                        (crusher_impacts, scrap_crunches, scrap::run_grinders),
                        cannon_shots,
                        geyser_eruptions,
                        icicle_movement,
                        plant_movement,
                        ghost_movement.run_if(foes_move),
                        mine_movement,
                        tide::tide_movement,
                    ),
                    (
                        platform_movement,
                        cloud_movement,
                        whale_movement,
                        rope_movement,
                        climber_movement,
                        current_movement,
                        show_plates,
                        lift_veils,
                        pulley_movement,
                        (drop_box, show_boxes).chain(),
                    ),
                    (
                        raise_gifts,
                        drop_gifts,
                        bite,
                        swallow,
                        interactions,
                        use_powers,
                    )
                        .chain(),
                    (blow_tnt, blow_bombs, show_blasts, play_notes).chain(),
                    (return_loot, show_loot, show_tongues).chain(),
                    (spread_fear, enemy_look).chain(),
                    (play_death, play_finale),
                    (revive, remove_dying),
                )
                    .chain()
                    .run_if(in_state(AppState::Playing))
                    // Le menu de debug fige le jeu, et les pouvoirs pris aussi.
                    .run_if(time_flows)
                    .run_if(not(is_morphing))
                    .run_if(not(is_boosted)),
                // Il fete sa victoire pendant le fondu.
                (
                    // La touche du bas sert d'abord aux tuyaux et aux caisses.
                    cuddle.after(player_movement),
                    (
                        play_morph,
                        play_boost,
                        catch_breath,
                        feel_weather,
                        sing,
                        animate_hero,
                        drop_flake,
                        tanuki_look,
                        update_auras,
                        update_glows,
                    )
                        .chain(),
                    (pet_movement, run_race).chain(),
                    dash_trail,
                    (
                        (adjust_debris, move_debris).chain(),
                        particles::move_gains,
                        show_rescued,
                    ),
                    (animate_springs, bump_blocks),
                    (animate, sway, swing_doors, checkpoint::wave, glint_pipes),
                )
                    .chain()
                    .run_if(
                        in_state(AppState::Playing)
                            .or_else(in_state(AppState::Transition))
                            .or_else(in_state(AppState::Won)),
                    ),
                // Ceux-ci tournent tout le temps.
                camera_follow.run_if(not(in_state(AppState::Editor))),
                (update_darkness, update_eyes, twinkle, fade_glows),
                (drift, roll_mist).run_if(not(in_state(AppState::Paused))),
                update_title_pet,
                (scroll_background, breathe, set_speed),
                (update_hud, beat_last_heart, draw_veil, draw_welcome),
                update_dashes,
                update_timer,
                (
                    update_progress,
                    update_head,
                    update_power_tag,
                    update_help_tag,
                    update_medals,
                    choose_hud,
                ),
            )
                .chain(),
        )
        .run();
}
