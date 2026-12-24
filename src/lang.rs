//! La langue du jeu. Chaque texte affiche est ecrit dans les deux langues,
//! cote a cote : `tr("Niveaux", "Levels")`.

use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    French,
    English,
}

/// Global, pour que `tr` marche partout sans transmettre les reglages.
static ENGLISH: AtomicBool = AtomicBool::new(false);

impl Language {
    pub fn current() -> Self {
        if ENGLISH.load(Ordering::Relaxed) {
            Self::English
        } else {
            Self::French
        }
    }

    pub fn activate(self) {
        ENGLISH.store(self == Self::English, Ordering::Relaxed);
    }

    pub fn other(self) -> Self {
        match self {
            Self::French => Self::English,
            Self::English => Self::French,
        }
    }
}

/// La version du texte dans la langue choisie.
pub fn tr<T>(french: T, english: T) -> T {
    match Language::current() {
        Language::French => french,
        Language::English => english,
    }
}
