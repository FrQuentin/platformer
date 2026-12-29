//! Les niveaux a debloquer du joueur : S1, S2... Chacun s'ouvre quand on finit
//! un autre de ses niveaux avec toutes ses grosses pieces, comme le monde
//! secret de l'aventure.

use std::{collections::BTreeMap, fs};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    draft::{Entry, rank},
    lang::tr,
    level::LevelFile,
    medal::{PER_LEVEL, Taken, count},
    players::{self, path_of},
    save::{write_json, write_to},
};

const FILE: &str = "my_medals.json";

/// Les niveaux du joueur deja finis, et leurs grosses pieces prises. Le format
/// du fichier : {"level_1.json": [true, false, true]}
#[derive(Default, Serialize, Deserialize)]
pub struct Found(BTreeMap<String, Taken>);

impl Found {
    pub fn load() -> Self {
        Self::load_of(players::current())
    }

    pub fn load_of(player: usize) -> Self {
        let Ok(text) = fs::read_to_string(path_of(player, FILE)) else {
            return Self::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            warn!("Pieces des niveaux du joueur illisibles : {error}");
            Self::default()
        })
    }

    pub fn store(&self) {
        if let Err(error) = write_json(FILE, self) {
            warn!("Impossible d'enregistrer les pieces des niveaux du joueur : {error}");
        }
    }

    pub fn get(&self, file: &str) -> Taken {
        self.0.get(file).copied().unwrap_or_default()
    }

    /// Ce niveau est fini, avec ces pieces en plus.
    pub fn keep(&mut self, file: &str, taken: Taken) {
        let owned = self.0.entry(file.into()).or_default();
        for (owned, taken) in owned.iter_mut().zip(taken) {
            *owned |= taken;
        }
    }

    pub fn forget(&mut self, file: &str) {
        self.0.remove(file);
    }

    /// Ce niveau est supprime : les autres joueurs l'oublient aussi.
    pub fn forget_for_others(file: &str) {
        for player in (0..players::COUNT).filter(|&player| player != players::current()) {
            let mut found = Self::load_of(player);
            if found.0.remove(file).is_some()
                && let Err(error) = write_to(&path_of(player, FILE), &found)
            {
                warn!("Impossible d'enregistrer les pieces des niveaux du joueur : {error}");
            }
        }
    }

    /// Fini, avec toutes ses grosses pieces ?
    fn is_complete(&self, entry: &Entry) -> bool {
        let taken = self.0.get(&entry.file);
        taken.is_some_and(|&taken| count(taken) >= big_coins(&entry.level))
    }
}

fn big_coins(level: &LevelFile) -> usize {
    level.count(&['U']).min(PER_LEVEL)
}

/// Le niveau qui ouvre celui-ci. S'il n'existe plus, rien ne le ferme.
pub fn opener(entries: &[Entry], i: usize) -> Option<usize> {
    let file = entries.get(i)?.level.opened_by.as_ref()?;
    entries.iter().position(|entry| entry.file == *file)
}

pub fn is_open(entries: &[Entry], found: &Found, i: usize) -> bool {
    opener(entries, i).is_none_or(|key| found.is_complete(&entries[key]))
}

/// "S1", "S2"... dans l'ordre ou ils ont ete crees.
pub fn tag(entries: &[Entry], i: usize) -> Option<String> {
    opener(entries, i)?;
    let mine = rank(&entries[i].file);
    let before = (0..entries.len())
        .filter(|&other| opener(entries, other).is_some() && rank(&entries[other].file) < mine);
    Some(format!("S{}", before.count() + 1))
}

/// Ceux qui peuvent l'ouvrir : ni lui, ni un niveau qui attend deja apres lui.
pub fn openers(entries: &[Entry], i: usize) -> Vec<usize> {
    let waits = |mut other: usize| {
        // Pas plus de pas que de niveaux : un fichier peut tourner en rond.
        for _ in 0..entries.len() {
            if other == i {
                return true;
            }
            match opener(entries, other) {
                Some(next) => other = next,
                None => return false,
            }
        }
        true
    };
    (0..entries.len()).filter(|&other| !waits(other)).collect()
}

/// Ce qu'il faut faire pour l'ouvrir, et ou l'on en est.
pub fn condition(entries: &[Entry], found: &Found, i: usize) -> Option<String> {
    let key = &entries[opener(entries, i)?];
    let name = super::shorten(key.level.name(), 20);
    let tag = tag(entries, i)?;
    let all = big_coins(&key.level);
    if found.is_complete(key) {
        return Some(tr(
            format!("{tag} est ouvert, grâce à « {name} »"),
            format!("{tag} is open, thanks to \"{name}\""),
        ));
    }
    Some(match all {
        0 => tr(
            format!("Pour ouvrir {tag} : finis « {name} »"),
            format!("To open {tag}: finish \"{name}\""),
        ),
        _ => {
            let taken = count(found.get(&key.file)).min(all);
            tr(
                format!("Pour ouvrir {tag} : grosses pièces de « {name} », {taken} / {all}"),
                format!("To open {tag}: big coins of \"{name}\", {taken} / {all}"),
            )
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(file: &str, key: Option<&str>, coins: i32) -> Entry {
        let mut level = LevelFile::blank(file.into());
        for x in 0..coins {
            let _ = level.paint(IVec2::new(10 + 3 * x, 6), 'U');
        }
        assert_eq!(big_coins(&level), coins as usize);
        level.opened_by = key.map(Into::into);
        Entry {
            file: file.into(),
            level,
            saved: None,
        }
    }

    #[test]
    fn it_opens_with_every_big_coin() {
        let entries = [entry("a", None, 2), entry("b", Some("a"), 0)];
        let mut found = Found::default();
        assert!(is_open(&entries, &found, 0) && !is_open(&entries, &found, 1));
        found.keep("a", [true, false, false]);
        assert!(!is_open(&entries, &found, 1));
        assert!(condition(&entries, &found, 1).unwrap().contains("1 / 2"));
        // En plusieurs fois, comme dans l'aventure.
        found.keep("a", [false, true, false]);
        assert!(is_open(&entries, &found, 1));
        let text = serde_json::to_string(&found).unwrap();
        let read: Found = serde_json::from_str(&text).unwrap();
        assert!(is_open(&entries, &read, 1));
        found.forget("a");
        assert!(!is_open(&entries, &found, 1));
    }

    /// Sans grosse piece, il suffit de finir. Sans niveau, il est ouvert.
    #[test]
    fn it_is_never_stuck() {
        let entries = [
            entry("a", None, 0),
            entry("b", Some("a"), 0),
            entry("c", Some("perdu"), 0),
        ];
        let mut found = Found::default();
        assert!(!is_open(&entries, &found, 1) && is_open(&entries, &found, 2));
        assert_eq!(tag(&entries, 2), None);
        found.keep("a", [false; PER_LEVEL]);
        assert!(is_open(&entries, &found, 1));
    }

    #[test]
    fn they_are_numbered_and_never_wait_for_each_other() {
        // La liste commence par le dernier enregistre.
        let entries = [
            entry("level_10.json", Some("level_2.json"), 0),
            entry("level_2.json", Some("level_1.json"), 0),
            entry("level_1.json", None, 0),
        ];
        let tags = [0, 1, 2].map(|i| tag(&entries, i));
        assert_eq!(tags, [Some("S2".into()), Some("S1".into()), None]);
        assert_eq!(openers(&entries, 0), [1, 2]);
        assert_eq!(openers(&entries, 1), [2]);
        assert!(openers(&entries, 2).is_empty());
        // Un fichier trafique : chacun attend l'autre.
        let ring = [entry("a", Some("b"), 0), entry("b", Some("a"), 0)];
        assert!(openers(&ring, 0).is_empty());
    }
}
