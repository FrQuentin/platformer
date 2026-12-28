//! Facile, moyen ou difficile : ce que cela change. L'ecran pour choisir est
//! dans difficulty/gates.rs.

mod gates;

use serde::{Deserialize, Serialize};

pub use gates::{GatesPlugin, ROWS};

use crate::lang::tr;

/// La place du premier de leurs trois visages dans editor_icons.png.
pub const FACES: usize = 63;

/// Le choix du joueur est dans les reglages ; il compte des le debut du niveau
/// suivant (voir `Game::on` et `Level::adapt`).
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    Easy,
    #[default]
    Medium,
    Hard,
}

impl Difficulty {
    pub const ALL: [Self; 3] = [Self::Easy, Self::Medium, Self::Hard];
    /// Le plus de vies possible.
    pub const MOST_LIVES: u32 = 5;

    pub fn name(self) -> &'static str {
        match self {
            Self::Easy => tr("Facile", "Easy"),
            Self::Medium => tr("Moyen", "Medium"),
            Self::Hard => tr("Difficile", "Hard"),
        }
    }

    fn details(self) -> &'static str {
        match self {
            Self::Easy => tr(
                "5 vies, et une bulle qui protège d'un coup à chaque vie.\nEnnemis et boss plus lents, boss moins résistants.",
                "5 lives, and a bubble that blocks one hit with each life.\nSlower enemies and bosses, and weaker bosses.",
            ),
            Self::Medium => tr(
                "3 vies.\nL'aventure telle qu'elle a été imaginée.",
                "3 lives.\nThe adventure as it was meant to be.",
            ),
            Self::Hard => tr(
                "2 vies, et moins de points de contrôle.\nEnnemis et boss plus rapides, boss plus résistants.",
                "2 lives, and fewer checkpoints.\nFaster enemies and bosses, and tougher bosses.",
            ),
        }
    }

    pub fn lives(self) -> u32 {
        match self {
            Self::Easy => Self::MOST_LIVES,
            Self::Medium => 3,
            Self::Hard => 2,
        }
    }

    /// La vitesse des ennemis et des boss.
    pub fn pace(self) -> f32 {
        match self {
            Self::Easy => 0.8,
            Self::Medium => 1.0,
            Self::Hard => 1.2,
        }
    }

    /// Les points de vie d'un boss qui en a `usual` d'habitude.
    pub fn boss_hp(self, usual: u32) -> u32 {
        match self {
            Self::Easy => usual - 1,
            Self::Medium => usual,
            Self::Hard => usual + 1,
        }
    }

    /// Une bulle a chaque vie.
    pub fn gives_bubble(self) -> bool {
        self == Self::Easy
    }

    /// Un point de controle sur deux.
    pub fn skips_checkpoints(self) -> bool {
        self == Self::Hard
    }

    fn index(self) -> usize {
        self as usize
    }

    /// Le precedent (-1) ou le suivant (1), en boucle.
    pub fn turned(self, step: i8) -> Self {
        let count = Self::ALL.len();
        Self::ALL[(self.index() + count).saturating_add_signed(step.into()) % count]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_loop() {
        use Difficulty::*;
        assert_eq!([1, 2, 0].map(|i| Difficulty::ALL[i]), [Medium, Hard, Easy]);
        assert_eq!(
            Difficulty::ALL.map(|one| one.turned(1)),
            [Medium, Hard, Easy]
        );
        assert_eq!(
            Difficulty::ALL.map(|one| one.turned(-1)),
            [Hard, Easy, Medium]
        );
        assert!(
            Difficulty::ALL
                .map(Difficulty::lives)
                .is_sorted_by(|a, b| a > b)
        );
    }
}
