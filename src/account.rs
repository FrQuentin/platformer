//! Chaque compte Steam a ses parties, ses niveaux crees et ses reglages : deux
//! personnes peuvent jouer sur le meme ordinateur. Dans le dossier du jeu :
//! - `steam/<compte>/`, ce que Steam copie en ligne (voir docs/steam.md) ;
//! - `steam/settings_<compte>.json`, les reglages, qui restent sur l'ordinateur ;
//! - `steam.json`, ce qu'on sait des comptes.
//!
//! Le premier compte reprend la partie d'avant Steam. Elle est copiee : la
//! version sans Steam garde la sienne.

use std::{fs, io, path::Path};

use serde::{Deserialize, Serialize};

use crate::{
    disk,
    players::ERASING,
    settings::{STEAM, account_folder, account_settings, has_played},
};

const ACCOUNTS: &str = "steam.json";

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Accounts {
    /// Le dernier qui a joue : si Steam n'est pas la, c'est encore lui.
    last: Option<u32>,
    /// Celui qui reprend la partie d'avant Steam.
    first: Option<u32>,
    /// Il l'a reprise en entier.
    copied: bool,
}

/// Le compte qui joue, dont le dossier est pret. `found` : celui que Steam donne.
/// Rien si on ne connait personne, ou si le disque refuse : le jeu garde alors
/// les fichiers d'avant Steam, et reessaie au prochain lancement.
pub fn settle(base: &Path, found: Option<u32>) -> io::Result<Option<u32>> {
    let path = base.join(ACCOUNTS);
    let mut known: Accounts = disk::read(&path).unwrap_or_default();
    let Some(account) = found.or(known.last) else {
        return Ok(None);
    };
    let mine = account_folder(base, account);
    if known.first.is_none() {
        known.first = Some(account);
        // Steam a deja rapporte sa partie d'un autre ordinateur : c'est la bonne.
        known.copied = has_played(&mine);
        // Note avant de copier : si le jeu s'arrete au milieu, il recommence.
        disk::write(&path, &known)?;
    }
    if known.first == Some(account) && !known.copied {
        copy_all(base, &mine)?;
        let settings = base.join("settings.json");
        if settings.exists() {
            fs::copy(settings, account_settings(base, account))?;
        }
        known.copied = true;
    }
    known.last = Some(account);
    disk::write(&path, &known)?;
    Ok(Some(account))
}

/// Copie les parties et leurs copies de secours, avec les dossiers des autres
/// joueurs et des niveaux crees.
fn copy_all(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    let files = match fs::read_dir(from) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        files => files?,
    };
    for file in files {
        let path = file?.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if path.is_dir() {
            if name != STEAM {
                copy_all(&path, &to.join(name))?;
            }
            continue;
        }
        let ours = ["steam.", "settings."]
            .iter()
            .any(|one| name.starts_with(one));
        let save = name.ends_with(".json") || name.ends_with(".bak") || name == ERASING;
        if save && !ours {
            fs::copy(&path, to.join(name))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Un dossier vide, efface a la fin.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("kitsu_{name}_{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn put(&self, file: &str, text: &str) {
            let path = self.0.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }

        fn get(&self, file: &str) -> Option<String> {
            fs::read_to_string(self.0.join(file)).ok()
        }

        /// Une partie d'avant Steam.
        fn old(name: &str) -> Self {
            let folder = Self::new(name);
            for file in [
                "save.json",
                "save.bak",
                "player_2/save.json",
                "levels/level_1.json",
            ] {
                folder.put(file, "1");
            }
            folder.put("settings.json", "2");
            folder.put("lock", "");
            folder
        }

        fn settle(&self, found: Option<u32>) -> Option<u32> {
            settle(&self.0, found).unwrap()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_first_account_takes_the_old_game() {
        let folder = Folder::old("account_first");
        assert_eq!(folder.settle(Some(7)), Some(7));
        for file in [
            "save.json",
            "save.bak",
            "player_2/save.json",
            "levels/level_1.json",
        ] {
            assert_eq!(
                folder.get(&format!("steam/7/{file}")).unwrap(),
                "1",
                "{file}"
            );
            assert_eq!(folder.get(file).unwrap(), "1", "{file}");
        }
        // Les reglages ne vont pas dans le dossier que Steam copie.
        assert_eq!(folder.get("steam/settings_7.json").unwrap(), "2");
        for file in ["settings.json", "steam.json", "lock", "steam"] {
            assert!(!folder.0.join("steam/7").join(file).exists(), "{file}");
        }
        // Une seule fois : ce qu'il a joue depuis reste.
        folder.put("steam/7/save.json", "3");
        assert_eq!(folder.settle(Some(7)), Some(7));
        assert_eq!(folder.get("steam/7/save.json").unwrap(), "3");
    }

    #[test]
    fn the_second_account_starts_from_nothing() {
        let folder = Folder::old("account_second");
        folder.settle(Some(7));
        assert_eq!(folder.settle(Some(8)), Some(8));
        assert!(!folder.0.join("steam/8/save.json").exists());
        assert!(!folder.0.join("steam/settings_8.json").exists());
        assert!(folder.0.join("steam/7/save.json").exists());
    }

    #[test]
    fn without_steam_the_last_account_plays() {
        let folder = Folder::old("account_last");
        assert_eq!(folder.settle(None), None);
        folder.settle(Some(7));
        folder.settle(Some(8));
        assert_eq!(folder.settle(None), Some(8));
    }

    /// Ce que Steam rapporte d'un autre ordinateur n'est jamais ecrase.
    #[test]
    fn the_cloud_wins() {
        let folder = Folder::old("account_cloud");
        folder.put("steam/7/save.json", "9");
        folder.settle(Some(7));
        assert_eq!(folder.get("steam/7/save.json").unwrap(), "9");
        assert!(!folder.0.join("steam/7/player_2").exists());
    }

    /// Le jeu s'est arrete au milieu de la copie.
    #[test]
    fn a_cut_copy_starts_again() {
        let folder = Folder::old("account_cut");
        folder.put("steam.json", r#"{"first": 7, "copied": false}"#);
        folder.put("steam/7/save.json", "");
        folder.settle(Some(7));
        assert_eq!(folder.get("steam/7/save.json").unwrap(), "1");
        assert!(folder.0.join("steam/7/player_2/save.json").exists());
    }

    #[test]
    fn a_new_player_has_nothing_to_copy() {
        let folder = Folder::new("account_new");
        assert_eq!(folder.settle(Some(7)), Some(7));
        assert!(!has_played(&account_folder(&folder.0, 7)));
    }
}
