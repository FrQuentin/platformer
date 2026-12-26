//! La langue du jeu. Chaque texte affiche est ecrit dans les deux langues,
//! cote a cote : `tr("Niveaux", "Levels")`.

use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    French,
    #[default]
    English,
}

/// Global, pour que `tr` marche partout sans transmettre les reglages.
static ENGLISH: AtomicBool = AtomicBool::new(false);

impl Language {
    /// Celle du systeme, au premier lancement.
    pub fn of_system() -> Self {
        sys_locale::get_locale().map_or(Self::default(), |locale| Self::from_locale(&locale))
    }

    /// "fr-FR", "fr_CA.UTF-8"... Tout le reste est en anglais.
    fn from_locale(locale: &str) -> Self {
        let language = locale.split(['-', '_', '.']).next().unwrap_or_default();
        if language.eq_ignore_ascii_case("fr") {
            Self::French
        } else {
            Self::English
        }
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_french_systems_start_in_french() {
        for locale in ["fr", "fr-FR", "fr_CA.UTF-8", "FR-be"] {
            assert_eq!(Language::from_locale(locale), Language::French, "{locale}");
        }
        for locale in ["en-US", "de-DE", "fy-NL", "fro", "C", ""] {
            assert_eq!(Language::from_locale(locale), Language::English, "{locale}");
        }
    }
}
