//! Musique et bruitages.

use bevy::{
    asset::io::file::FileAssetReader,
    audio::{PlaybackMode, Volume},
    platform::collections::HashMap,
    prelude::*,
};

use crate::{
    game::{Game, Status},
    level::{Level, Levels},
    menu::{Action, AppState},
    settings::Settings,
    title::OnTitle,
};

/// Bruitage demande par le jeu.
#[derive(Message, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sfx {
    Jump,
    Dash,
    /// Il tombe dans la mer.
    Splash,
    Smash,
    Boing,
    Coin,
    Stomp,
    Hurt,
    Portal,
    Gem,
    Heart,
    Star,
    Wings,
    Bubble,
    /// La bulle eclate en encaissant un coup.
    Pop,
    Flame,
    Checkpoint,
    Achievement,
    /// Le long du mat du drapeau.
    Slide,
    Win,
}

impl Sfx {
    /// Chacun et son fichier dans assets/sounds/.
    const ALL: [(Self, &str); 20] = [
        (Self::Jump, "jump"),
        (Self::Dash, "dash"),
        (Self::Splash, "splash"),
        (Self::Smash, "smash"),
        (Self::Boing, "boing"),
        (Self::Coin, "coin"),
        (Self::Stomp, "stomp"),
        (Self::Hurt, "hurt"),
        (Self::Portal, "portal"),
        (Self::Gem, "gem"),
        (Self::Heart, "heart"),
        (Self::Star, "star"),
        (Self::Wings, "wings"),
        (Self::Bubble, "bubble"),
        (Self::Pop, "pop"),
        (Self::Flame, "flame"),
        (Self::Checkpoint, "checkpoint"),
        (Self::Achievement, "achievement"),
        (Self::Slide, "slide"),
        (Self::Win, "win"),
    ];
}

#[derive(Resource)]
struct Sounds {
    sfx: HashMap<Sfx, Handle<AudioSource>>,
    click: Handle<AudioSource>,
    lose: Handle<AudioSource>,
}

/// La musique en cours : 0 a l'accueil, sinon le numero du niveau.
#[derive(Component, PartialEq)]
struct Music(usize);

/// La musique de l'accueil, puis celle de chaque niveau, puis celle des boss.
#[derive(Resource)]
struct Playlist(Vec<Handle<AudioSource>>);

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Sfx>()
            .add_systems(Startup, setup_sounds)
            .add_systems(OnEnter(AppState::Lost), play_lose)
            .add_systems(
                Update,
                (play_sfx, play_clicks, (choose_music, update_music).chain()),
            );
    }
}

fn setup_sounds(mut commands: Commands, assets: Res<AssetServer>, levels: Res<Levels>) {
    commands.insert_resource(Sounds {
        sfx: Sfx::ALL
            .map(|(sfx, name)| (sfx, assets.load(format!("sounds/{name}.ogg"))))
            .into(),
        click: assets.load("sounds/click.ogg"),
        lose: assets.load("sounds/lose.ogg"),
    });

    let title = "sounds/music.ogg".to_string();
    let songs = levels.names().map(|(number, _)| level_song(number));
    // Un niveau sans musique garde celle de l'accueil.
    let songs = songs.map(|song| song.unwrap_or(title.clone()));
    // La derniere : les combats de boss.
    let songs = std::iter::once(title.clone())
        .chain(songs)
        .chain(["sounds/levels/boss.ogg".to_string()]);
    commands.insert_resource(Playlist(songs.map(|song| assets.load(song)).collect()));
}

/// Le fichier N.ogg du niveau N, s'il existe.
fn level_song(number: usize) -> Option<String> {
    let song = format!("sounds/levels/{number}.ogg");
    let file = FileAssetReader::get_base_path().join("assets").join(&song);
    file.exists().then_some(song)
}

/// Change de musique en arrivant dans un niveau ou a l'accueil. Une mort ou
/// une pause ne la font pas repartir du debut.
fn choose_music(
    mut commands: Commands,
    playlist: Res<Playlist>,
    on_title: Res<OnTitle>,
    game: Res<Game>,
    level: Option<Res<Level>>,
    playing: Query<(Entity, &Music)>,
) {
    let fighting = level.is_some_and(|level| {
        let boss = level.boss.as_ref();
        boss.is_some_and(|boss| boss.is_fighting())
    });
    let wanted = Music(match (on_title.0, fighting) {
        (true, _) => 0,
        (_, true) => playlist.0.len() - 1,
        _ => game.level,
    });
    if playing.iter().any(|(_, music)| *music == wanted) {
        return;
    }
    for (entity, _) in &playing {
        commands.entity(entity).despawn();
    }
    let Some(song) = playlist.0.get(wanted.0) else {
        return;
    };
    commands.spawn((
        wanted,
        AudioPlayer::new(song.clone()),
        PlaybackSettings {
            mode: PlaybackMode::Loop,
            // update_music la lance, au volume des reglages.
            paused: true,
            ..default()
        },
    ));
}

/// Un volume des reglages (en %) vers celui de Bevy, volume general compris.
pub fn volume(settings: &Settings, level: u8) -> Volume {
    Volume::Linear(f32::from(settings.general) / 100.0 * f32::from(level) / 100.0)
}

/// Joue un son une seule fois, puis supprime son entite.
fn play(commands: &mut Commands, sound: &Handle<AudioSource>, settings: &Settings) {
    commands.spawn((
        AudioPlayer::new(sound.clone()),
        PlaybackSettings::DESPAWN.with_volume(volume(settings, settings.sfx)),
    ));
}

fn play_sfx(
    mut commands: Commands,
    sounds: Res<Sounds>,
    settings: Res<Settings>,
    mut requests: MessageReader<Sfx>,
) {
    for sfx in requests.read() {
        if let Some(sound) = sounds.sfx.get(sfx) {
            play(&mut commands, sound, &settings);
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
        play(&mut commands, &sounds.click, &settings);
    }
}

fn play_lose(mut commands: Commands, sounds: Res<Sounds>, settings: Res<Settings>) {
    play(&mut commands, &sounds.lose, &settings);
}

/// La musique tourne a l'accueil, en jeu et dans les reglages. Elle se tait
/// quand il attrape le drapeau.
fn update_music(
    state: Res<State<AppState>>,
    settings: Res<Settings>,
    game: Res<Game>,
    mut music: Query<&mut AudioSink, With<Music>>,
) {
    // L'AudioSink n'existe qu'une fois le fichier charge.
    for mut sink in &mut music {
        sink.set_volume(volume(&settings, settings.music));
        match state.get() {
            AppState::Playing if game.status == Status::Finale => sink.pause(),
            AppState::MainMenu
            | AppState::LevelSelect
            | AppState::Shop
            | AppState::Achievements
            | AppState::Playing
            | AppState::Settings => sink.play(),
            _ => sink.pause(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un nouveau niveau sans musique : l'ajouter dans generate_music.py.
    #[test]
    fn every_level_has_its_own_music() {
        for (number, name) in Levels::load().names() {
            assert!(level_song(number).is_some(), "{number}. {name}");
        }
    }

    /// Un son qui manque ne se remarquerait qu'en jouant.
    #[test]
    fn every_sound_has_its_file() {
        let folder = FileAssetReader::get_base_path().join("assets/sounds");
        for (_, name) in Sfx::ALL {
            assert!(folder.join(format!("{name}.ogg")).exists(), "{name}");
        }
        for name in ["crusher", "geyser", "cannon"] {
            assert!(folder.join(format!("{name}.ogg")).exists(), "{name}");
        }
        for name in ["portal", "laser", "bonus", "star"] {
            let file = folder.join(format!("ambience/{name}.ogg"));
            assert!(file.exists(), "ambience/{name}");
        }
    }
}
