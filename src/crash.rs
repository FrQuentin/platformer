//! Le journal de plantage : si le jeu s'arrete sur une erreur, `crash.log`, dans
//! le dossier du jeu, dit laquelle, avec la version, l'ecran, le niveau et les
//! derniers messages. Sur Windows, le jeu fini n'a pas de console : sans lui, on
//! ne saurait rien. Il reste sur l'ordinateur, rien n'est envoye.
//!
//! Un arret brutal (le pilote graphique, le systeme) n'y laisse rien.

use std::{
    backtrace::Backtrace,
    env,
    fmt::{Debug, Write as _},
    fs::{self, File},
    io::{self, Write as _},
    panic::{self, PanicHookInfo},
    path::Path,
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicU32, Ordering},
    },
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

use bevy::{
    log::{
        BoxedLayer,
        tracing::{
            Event, Subscriber,
            field::{Field, Visit},
        },
        tracing_subscriber::{Layer, layer::Context},
    },
    prelude::*,
};

use crate::{
    game::Game,
    level::{CUSTOM, LESSON, SECRET},
    menu::AppState,
    physics::TILE,
    player::Player,
    settings::base_path,
};

const LOG: &str = "crash.log";
/// Au-dela, on repart d'un fichier vide.
const HEAVIEST: u64 = 300_000;
/// Une erreur peut en entrainer d'autres : les premieres suffisent.
const MOST: u32 = 5;
/// Les messages gardes. Les premiers le restent : ils disent la carte graphique.
const LINES: usize = 40;
const FIRST: usize = 15;
/// La version et le commit, donnes par build.rs.
const VERSION: &str = env!("KITSU_VERSION");

/// Ou en est le joueur. Hors de Bevy, qui n'est plus lisible pendant une erreur.
static PLACE: Mutex<String> = Mutex::new(String::new());
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());
static COUNT: AtomicU32 = AtomicU32::new(0);

/// A appeler avant tout le reste.
pub fn watch() {
    let usual = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        usual(info);
        if COUNT.fetch_add(1, Ordering::Relaxed) >= MOST {
            return;
        }
        let path = base_path(LOG);
        match add(&path, &report(info)) {
            Ok(()) => eprintln!("Journal de plantage : {}", path.display()),
            Err(error) => eprintln!("Pas de journal de plantage : {error}"),
        }
    }));
}

fn add(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let full = fs::metadata(path).is_ok_and(|file| file.len() > HEAVIEST);
    let mut file = if full {
        File::create(path)?
    } else {
        File::options().create(true).append(true).open(path)?
    };
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

/// Ne doit jamais attendre ni echouer : l'erreur a pu arriver n'importe ou.
fn report(info: &PanicHookInfo) -> String {
    let place = PLACE.try_lock().map(|place| place.clone());
    let place = place.unwrap_or_default();
    let messages = MESSAGES.try_lock().map(|all| all.join("\n"));
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH);
    let error = info.payload_as_str().unwrap_or("erreur sans message");
    let line = info.location().map(ToString::to_string);
    let text = format!(
        "=== Kitsu {VERSION}{steam}, {date}\n\
         Systeme : {} {}\n\
         Endroit : {}\n\
         Erreur : {error}\n\
         Code : {} (fil {})\n\
         \nDerniers messages :\n{}\n\
         \nAppels :\n{}\n\n",
        env::consts::OS,
        env::consts::ARCH,
        if place.is_empty() {
            "au lancement"
        } else {
            &place
        },
        line.unwrap_or_default(),
        thread::current().name().unwrap_or("sans nom"),
        messages.unwrap_or_default(),
        Backtrace::force_capture(),
        steam = if cfg!(feature = "steam") {
            " (Steam)"
        } else {
            ""
        },
        date = date(seconds.map_or(0, |time| time.as_secs())),
    );
    let home = env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" });
    hide_home(text, &home.unwrap_or_default())
}

/// Le dossier personnel contient souvent le nom du joueur, qui enverra ce
/// fichier. Dans un message, les `\` de Windows sont parfois doubles.
fn hide_home(text: String, home: &str) -> String {
    if home.len() < 4 {
        return text;
    }
    text.replace(home, "~")
        .replace(&home.replace('\\', "\\\\"), "~")
}

/// Le jour et l'heure, a Londres en hiver (UTC).
fn date(seconds: u64) -> String {
    let (mut days, time) = (seconds / 86_400, seconds % 86_400);
    let leap =
        |year: u64| year.is_multiple_of(4) && !year.is_multiple_of(100) || year.is_multiple_of(400);
    let mut year = 1970;
    while days >= 365 + u64::from(leap(year)) {
        days -= 365 + u64::from(leap(year));
        year += 1;
    }
    let february = 28 + u64::from(leap(year));
    let mut month = 1;
    for length in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] {
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    let (hour, minute) = (time / 3600, time / 60 % 60);
    format!(
        "{year}-{month:02}-{:02} {hour:02}:{minute:02} UTC",
        days + 1
    )
}

/// Retient les messages que le jeu et Bevy ecrivent dans la console.
struct Listener;

pub fn listener(_: &mut App) -> Option<BoxedLayer> {
    Some(Box::new(Listener))
}

impl<S: Subscriber> Layer<S> for Listener {
    fn on_event(&self, event: &Event, _: Context<S>) {
        let data = event.metadata();
        let mut line = Line(format!("{} {} :", data.level(), data.target()));
        event.record(&mut line);
        keep(
            &mut MESSAGES.lock().unwrap_or_else(PoisonError::into_inner),
            line.0,
        );
    }
}

fn keep(messages: &mut Vec<String>, line: String) {
    if messages.len() >= LINES {
        messages.remove(FIRST);
    }
    messages.push(line);
}

struct Line(String);

impl Visit for Line {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        let _ = match field.name() {
            "message" => write!(self.0, " {value:?}"),
            // D'ou vient un message de `log` : deja dit.
            name if name.starts_with("log.") => Ok(()),
            name => write!(self.0, " {name}={value:?}"),
        };
    }
}

pub struct CrashPlugin;

impl Plugin for CrashPlugin {
    fn build(&self, app: &mut App) {
        // Juste avant la logique du jeu, une fois l'ecran change.
        app.add_systems(PreUpdate, note_place);
    }
}

fn note_place(
    state: Res<State<AppState>>,
    game: Res<Game>,
    player: Query<&Transform, With<Player>>,
) {
    let mut place = PLACE.lock().unwrap_or_else(PoisonError::into_inner);
    place.clear();
    let _ = write!(
        place,
        "{:?}, {}, {:?}",
        state.get(),
        level_name(game.level),
        game.difficulty
    );
    if let Ok(at) = player.single() {
        let at = (at.translation.truncate() / TILE).floor();
        let _ = write!(place, ", case {} ; {}", at.x, at.y);
    }
}

fn level_name(level: usize) -> String {
    match level {
        LESSON => "la lecon".into(),
        CUSTOM => "un niveau cree".into(),
        _ if level > SECRET => format!("secret {}", level - SECRET),
        _ => format!("niveau {level}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_right() {
        assert_eq!(date(0), "1970-01-01 00:00 UTC");
        assert_eq!(date(951_782_400), "2000-02-29 00:00 UTC");
        assert_eq!(date(1_798_761_599), "2026-12-31 23:59 UTC");
        assert_eq!(date(1_798_761_600), "2027-01-01 00:00 UTC");
    }

    #[test]
    fn the_first_messages_stay() {
        let mut messages = Vec::new();
        (0..100).for_each(|i| keep(&mut messages, i.to_string()));
        assert_eq!(messages.len(), LINES);
        assert_eq!(messages[FIRST - 1], "14");
        assert_eq!(messages[LINES - 1], "99");
    }

    #[test]
    fn the_name_of_the_player_is_hidden() {
        let hide = |text: &str, home| hide_home(text.into(), home);
        assert_eq!(hide("/Users/lea/a.json", "/Users/lea"), "~/a.json");
        assert_eq!(hide(r"C:\Users\lea\a", r"C:\Users\lea"), r"~\a");
        assert_eq!(hide(r"C:\\Users\\lea\\a", r"C:\Users\lea"), r"~\\a");
        assert_eq!(hide("/a/b", "/"), "/a/b");
    }

    /// Un rapport s'ajoute aux autres, sans que le fichier grossisse sans fin.
    #[test]
    fn reports_add_up() {
        let folder = env::temp_dir().join(format!("kitsu_crash_{}", std::process::id()));
        let path = folder.join(LOG);
        add(&path, "un ").unwrap();
        add(&path, "deux").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "un deux");
        add(&path, &"x".repeat(HEAVIEST as usize)).unwrap();
        add(&path, "trois").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "trois");
        fs::remove_dir_all(&folder).unwrap();
    }
}
