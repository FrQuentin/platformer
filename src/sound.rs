//! Musique et bruitages.

use bevy::{audio::Volume, prelude::*};

use crate::{
    menu::{Action, AppState},
    settings::Settings,
};

/// Bruitage demande par le jeu.
#[derive(Message, Clone, Copy)]
pub enum Sfx {
    Jump,
    Coin,
    Stomp,
    Hurt,
}

#[derive(Resource)]
struct Sounds {
    jump: Handle<AudioSource>,
    coin: Handle<AudioSource>,
    stomp: Handle<AudioSource>,
    hurt: Handle<AudioSource>,
    click: Handle<AudioSource>,
    win: Handle<AudioSource>,
    lose: Handle<AudioSource>,
}

#[derive(Component)]
struct Music;

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Sfx>()
            .add_systems(Startup, setup_sounds)
            .add_systems(OnEnter(AppState::Won), play_win)
            .add_systems(OnEnter(AppState::Transition), play_win)
            .add_systems(OnEnter(AppState::Lost), play_lose)
            .add_systems(Update, (play_sfx, play_clicks, update_music));
    }
}

fn setup_sounds(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Sounds {
        jump: assets.load("sounds/jump.ogg"),
        coin: assets.load("sounds/coin.ogg"),
        stomp: assets.load("sounds/stomp.ogg"),
        hurt: assets.load("sounds/hurt.ogg"),
        click: assets.load("sounds/click.ogg"),
        win: assets.load("sounds/win.ogg"),
        lose: assets.load("sounds/lose.ogg"),
    });

    commands.spawn((
        Music,
        AudioPlayer::new(assets.load("sounds/music.ogg")),
        // Muette au depart : update_music applique le volume des reglages.
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
    ));
}

/// Volume de 0 a 10 vers le volume de Bevy.
fn volume(level: u8) -> Volume {
    Volume::Linear(f32::from(level) / 10.0)
}

/// Joue un son une seule fois, puis supprime son entite.
fn play(commands: &mut Commands, sound: &Handle<AudioSource>, settings: &Settings) {
    commands.spawn((
        AudioPlayer::new(sound.clone()),
        PlaybackSettings::DESPAWN.with_volume(volume(settings.sfx)),
    ));
}

fn play_sfx(
    mut commands: Commands,
    sounds: Res<Sounds>,
    settings: Res<Settings>,
    mut requests: MessageReader<Sfx>,
) {
    for sfx in requests.read() {
        let sound = match sfx {
            Sfx::Jump => &sounds.jump,
            Sfx::Coin => &sounds.coin,
            Sfx::Stomp => &sounds.stomp,
            Sfx::Hurt => &sounds.hurt,
        };
        play(&mut commands, sound, &settings);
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
        play(&mut commands, &sounds.click, &settings);
    }
}

fn play_win(mut commands: Commands, sounds: Res<Sounds>, settings: Res<Settings>) {
    play(&mut commands, &sounds.win, &settings);
}

fn play_lose(mut commands: Commands, sounds: Res<Sounds>, settings: Res<Settings>) {
    play(&mut commands, &sounds.lose, &settings);
}

/// La musique tourne a l'accueil, en jeu et dans les reglages.
fn update_music(
    state: Res<State<AppState>>,
    settings: Res<Settings>,
    mut music: Query<&mut AudioSink, With<Music>>,
) {
    // L'AudioSink n'existe qu'une fois le fichier charge.
    for mut sink in &mut music {
        sink.set_volume(volume(settings.music));
        match state.get() {
            AppState::MainMenu
            | AppState::LevelSelect
            | AppState::Shop
            | AppState::Playing
            | AppState::Settings => sink.play(),
            _ => sink.pause(),
        }
    }
}
