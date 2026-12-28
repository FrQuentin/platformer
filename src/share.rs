//! Echanger ses niveaux : un fichier `.kitsu` dans le dossier Telechargements,
//! la ou arrivent aussi ceux des amis.

use std::{
    env,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use crate::{draft::stored, lang::tr, level::LevelFile};

const EXTENSION: &str = "kitsu";
/// Bien plus que le plus grand niveau possible.
const HEAVIEST: u64 = 2_000_000;
/// Un nom de fichier plus long ne servirait a rien.
const LONGEST: usize = 40;

fn downloads() -> io::Result<PathBuf> {
    let home = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    let home = env::var_os(home).ok_or(io::ErrorKind::NotFound)?;
    Ok(PathBuf::from(home).join("Downloads"))
}

/// Le nom du niveau, sans ce qu'un systeme refuse dans un nom de fichier.
fn file_stem(name: &str) -> String {
    let allowed = |c: char| c.is_alphanumeric() || " -_'!()".contains(c);
    let clean: String = name.chars().filter(|&c| allowed(c)).take(LONGEST).collect();
    format!("Kitsu - {}", clean.trim())
        .trim_end_matches([' ', '-'])
        .into()
}

/// Ecrit le niveau dans ce dossier, sans jamais remplacer un fichier.
fn export_to(folder: &Path, level: &LevelFile) -> io::Result<String> {
    let mut level = stored(level);
    // Chez un ami, le niveau qui l'ouvre n'existe pas.
    level.opened_by = None;
    let text = serde_json::to_string_pretty(&level)?;
    let stem = file_stem(level.name());
    for number in 1..1000 {
        let name = match number {
            1 => format!("{stem}.{EXTENSION}"),
            _ => format!("{stem} ({number}).{EXTENSION}"),
        };
        match File::create_new(folder.join(&name)) {
            Ok(mut file) => {
                file.write_all(text.as_bytes())?;
                return Ok(name);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

/// Le nom du fichier cree.
pub fn export(level: &LevelFile) -> io::Result<String> {
    export_to(&downloads()?, level)
}

pub fn is_level(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION))
}

fn found_in(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found: Vec<_> = fs::read_dir(folder)?
        .flatten()
        .filter(|file| is_level(&file.path()))
        .map(|file| {
            let date = file.metadata().and_then(|data| data.modified()).ok();
            (date, file.path())
        })
        .collect();
    found.sort_by(|a, b| b.cmp(a));
    Ok(found.into_iter().map(|(_, path)| path).collect())
}

/// Les niveaux du dossier Telechargements, les plus recents d'abord.
pub fn found() -> io::Result<Vec<PathBuf>> {
    found_in(&downloads()?)
}

/// Lit un niveau recu. Il peut venir de n'importe qui : il doit suivre toutes
/// les regles, ou on n'en veut pas.
pub fn import(path: &Path) -> Result<LevelFile, String> {
    let mut text = String::new();
    let refused = |reason: &str| {
        bevy::log::warn!("Niveau refuse, {} : {reason}", path.display());
        tr(
            "Ce fichier n'est pas un niveau de Kitsu valide",
            "This file is not a valid Kitsu level",
        )
        .to_string()
    };
    File::open(path)
        .and_then(|file| file.take(HEAVIEST + 1).read_to_string(&mut text))
        .map_err(|error| refused(&error.to_string()))?;
    if text.len() as u64 > HEAVIEST {
        return Err(refused("trop lourd"));
    }
    let mut level = LevelFile::read(&text).map_err(|error| refused(&error))?;
    level.tidy();
    match level.problem() {
        Some(problem) => Err(refused(&problem)),
        None => Ok(level),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    fn folder(name: &str) -> PathBuf {
        let folder = env::temp_dir().join(format!("kitsu_{name}_{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn shared_levels_come_back_the_same() {
        let folder = folder("share");
        let levels = Levels::load();
        for (number, _) in levels.all() {
            let level = levels.get(number).unwrap().renamed("Été / n° 1".into());
            let name = export_to(&folder, &level).unwrap();
            let back = import(&folder.join(&name)).unwrap();
            assert_eq!(back.name(), level.name());
            assert!(back.cells().eq(level.cells()), "{name}");
            assert_eq!(back.scroll, level.scroll);
            assert_eq!(back.dark, level.dark);
        }
        // Toujours le meme nom : aucun n'est remplace.
        assert_eq!(found_in(&folder).unwrap().len(), levels.all().count());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn file_names_are_safe() {
        assert_eq!(file_stem("../../a:b*?\"<>|"), "Kitsu - ab");
        assert_eq!(file_stem("  "), "Kitsu");
        assert_eq!(file_stem("🦊"), "Kitsu");
        assert!(file_stem(&"é".repeat(500)).chars().count() < 60);
        assert!(is_level(Path::new("a.KITSU")) && !is_level(Path::new("a.json")));
    }

    #[test]
    fn bad_files_are_refused() {
        let folder = folder("bad");
        let path = folder.join("bad.kitsu");
        let good = serde_json::to_value(LevelFile::blank("Essai".into())).unwrap();
        let refused = |key: &str, value: serde_json::Value| {
            let mut level = good.clone();
            level[key] = value;
            fs::write(&path, level.to_string()).unwrap();
            import(&path).is_err()
        };
        assert!(!refused("name", "Essai".into()));
        let rows = |line: String| serde_json::json!(vec![line; 15]);
        assert!(refused("tiles", rows("#".repeat(100_000))));
        assert!(refused("tiles", rows("é".repeat(60))));
        assert!(refused("tiles", serde_json::json!([])));
        assert!(refused("dark", 1_000_000.into()));
        assert!(refused("scroll", 1e30.into()));
        assert!(refused("boss", "kuro".into()));
        let tower = |x: u64, height: usize| {
            let tiles = vec![".".repeat(29); height];
            serde_json::json!([{ "x": x, "tiles": tiles }])
        };
        assert!(!refused("towers", tower(20, 15)));
        assert!(refused("towers", tower(20, 5000)));
        assert!(refused("towers", tower(u64::MAX, 15)));
        assert!(refused("towers", tower(20, 0)));
        for bytes in [&b"{"[..], b"", &[0xff, 0xfe, 0x00]] {
            fs::write(&path, bytes).unwrap();
            assert!(import(&path).is_err());
        }
        assert!(import(&folder).is_err());
        assert!(import(&folder.join("absent.kitsu")).is_err());
        // Les textes trop longs sont coupes.
        let mut level = good.clone();
        level["name"] = "a\nb\u{202e}".repeat(500).into();
        level["name_en"] = "x".repeat(500).into();
        fs::write(&path, level.to_string()).unwrap();
        let level = import(&path).unwrap();
        assert!(level.name.len() <= 40 && level.name_en.len() <= 40);
        assert!(!level.name.contains('\n'));
        fs::remove_dir_all(&folder).unwrap();
    }
}
