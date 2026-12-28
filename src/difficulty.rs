//! Facile, moyen ou difficile : ce que cela change, et l'ecran pour choisir.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    editor::icon_image,
    lang::tr,
    menu::{Action, AppState, BUTTON, Selection, add_back, add_button, add_image, spawn_screen},
    settings::Settings,
    ui::{MEDIUM, UiArt, label},
};

/// La place du premier de leurs trois visages dans editor_icons.png.
pub const FACES: usize = 63;
/// Et celle de Kitsu.
const FOX: usize = 70;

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

pub struct DifficultyPlugin;

impl Plugin for DifficultyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Difficulty), spawn_choice)
            .add_systems(
                Update,
                describe_choice.run_if(in_state(AppState::Difficulty)),
            );
    }
}

/// Explique le choix selectionne.
#[derive(Component)]
struct Details;

/// Au debut d'une nouvelle partie.
fn spawn_choice(mut commands: Commands, art: Res<UiArt>, settings: Res<Settings>) {
    let state = AppState::Difficulty;
    let title = art.title_difficulty.image();
    spawn_screen(&mut commands, &art, state, title, |panel| {
        for (index, difficulty) in Difficulty::ALL.into_iter().enumerate() {
            let action = Action::Begin(difficulty);
            let mut button = add_button(panel, &art, index, difficulty.name(), action);
            add_image(&mut button, icon_image(&art, FACES + index, 24.0));
        }
        panel
            .spawn(Node {
                width: Val::Px(660.0),
                height: Val::Px(72.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|area| {
                area.spawn((
                    Details,
                    label("", MEDIUM, Color::srgb(1.0, 0.80, 0.25)),
                    TextLayout::justify(Justify::Center),
                ));
            });
        let last = Difficulty::ALL.len();
        let text = tr("Apprendre à jouer", "Learn to play");
        let mut button = add_button(panel, &art, last, text, Action::Learn);
        add_image(&mut button, icon_image(&art, FOX, 24.0));
        add_back(panel, &art, last + 1, BUTTON);
        let note = tr(
            "Tu peux en changer à tout moment dans les réglages.",
            "You can change it at any time in the settings.",
        );
        panel.spawn(label(note, MEDIUM, Color::srgb(0.75, 0.70, 0.85)));
    });
    commands.insert_resource(Selection::at(settings.difficulty.index()));
}

fn describe_choice(selection: Res<Selection>, mut text: Single<&mut Text, With<Details>>) {
    let chosen = Difficulty::ALL.get(selection.index);
    let lesson = tr(
        "Une petite leçon avec Kitsu. Ta partie n'est pas effacée.",
        "A short lesson with Kitsu. Your game is not erased.",
    );
    let details = match chosen {
        Some(difficulty) => difficulty.details(),
        None if selection.index == Difficulty::ALL.len() => lesson,
        None => "",
    };
    if text.0 != details {
        text.0 = details.into();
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
