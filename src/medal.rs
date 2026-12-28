//! Les grosses pieces : trois par niveau, gardees pour toujours une fois le
//! niveau fini.

use std::{collections::BTreeMap, fs};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    game::Game,
    lang::tr,
    level::{CUSTOM, SECRET},
    save::write_json,
    settings::data_path,
    ui::UiArt,
};

const FILE: &str = "medals.json";
pub const PER_LEVEL: usize = 3;
/// Dans tout le jeu.
pub const ALL: usize = 45;

/// Celles deja prises dans un niveau, de gauche a droite.
pub type Taken = [bool; PER_LEVEL];

pub fn count(taken: Taken) -> usize {
    taken.into_iter().filter(|&one| one).count()
}

/// Celles de chaque niveau. Le format du fichier : {"1": [true, false, true]}
#[derive(Resource, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Medals(
    BTreeMap<usize, Taken>,
    /// Celles du niveau du joueur en cours, gardees par workshop/unlock.rs.
    #[serde(skip)]
    Taken,
);

impl Medals {
    pub fn load() -> Self {
        let Ok(text) = fs::read_to_string(data_path(FILE)) else {
            return Self::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            warn!("Grosses pieces illisibles : {error}");
            Self::default()
        })
    }

    pub fn get(&self, level: usize) -> Taken {
        if level == CUSTOM {
            return self.1;
        }
        self.0.get(&level).copied().unwrap_or_default()
    }

    /// On joue un niveau du joueur : celles qu'il y a deja prises.
    pub fn lend(&mut self, taken: Taken) {
        self.1 = taken;
    }

    /// Ajoute celles d'un niveau fini. Vrai s'il y en a de nouvelles.
    pub fn keep(&mut self, level: usize, taken: Taken) -> bool {
        let before = self.get(level);
        let after = std::array::from_fn(|i| before[i] || taken[i]);
        if after != before {
            self.0.insert(level, after);
        }
        after != before
    }

    /// Celles de l'aventure, sans le monde secret.
    pub fn total(&self) -> usize {
        let adventure = self.0.range(..SECRET);
        adventure.map(|(_, &taken)| count(taken)).sum()
    }

    /// Celles du monde secret, comptees a part.
    pub fn secret_total(&self) -> usize {
        let secret = self.0.range(SECRET..);
        secret.map(|(_, &taken)| count(taken)).sum()
    }

    /// Toutes trouvees : le portail de la carte est ouvert.
    pub fn open_portal(&self) -> bool {
        self.total() >= ALL
    }

    pub fn store(&self) {
        if let Err(error) = write_json(FILE, self) {
            warn!("Impossible d'enregistrer les grosses pieces : {error}");
        }
    }

    /// "Grosses pièces : 2 / 3"
    pub fn summary(taken: usize, among: usize) -> String {
        format!("{} {taken} / {among}", tr("Grosses pièces :", "Big coins:"))
    }
}

/// Une grosse piece sur l'interface, pleine ou vide.
#[derive(Component)]
pub struct Slot(usize);

pub fn spawn_slots(parent: &mut ChildSpawnerCommands, art: &UiArt) {
    for i in 0..PER_LEVEL {
        parent.spawn((
            Slot(i),
            ImageNode::new(art.medal_empty.clone()),
            Node {
                width: Val::Px(30.0),
                height: Val::Px(30.0),
                ..default()
            },
        ));
    }
}

pub fn fill_slot(slot: &Slot, taken: Taken, image: &mut Mut<ImageNode>, art: &UiArt) {
    let wanted = if taken[slot.0] {
        &art.medal_full
    } else {
        &art.medal_empty
    };
    if image.image != *wanted {
        image.image = wanted.clone();
    }
}

/// Celles du compteur en jeu.
#[derive(Component)]
pub struct InGame;

pub fn update_medals(
    game: Res<Game>,
    medals: Res<Medals>,
    art: Res<UiArt>,
    row: Single<&Children, With<InGame>>,
    mut slots: Query<(&Slot, &mut ImageNode)>,
) {
    let before = medals.get(game.level);
    let taken = std::array::from_fn(|i| before[i] || game.medals[i]);
    for &child in *row {
        if let Ok((slot, mut image)) = slots.get_mut(child) {
            fill_slot(slot, taken, &mut image, &art);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        item::Item,
        level::{Level, Levels},
    };

    #[test]
    fn medals_are_kept_forever() {
        let mut medals = Medals::default();
        assert!(medals.keep(2, [true, false, false]));
        assert!(!medals.keep(2, [true, false, false]));
        assert!(!medals.keep(2, [false; 3]));
        assert!(medals.keep(2, [false, false, true]));
        assert!(!medals.keep(3, [false; 3]));
        assert_eq!(medals.get(2), [true, false, true]);
        assert_eq!(medals.total(), 2);
        medals.keep(SECRET + 1, [true; PER_LEVEL]);
        assert_eq!((medals.total(), medals.secret_total()), (2, 3));
        // Celles du joueur ne sont ni comptees ni ecrites.
        medals.lend([true; PER_LEVEL]);
        assert_eq!(medals.get(CUSTOM), [true; PER_LEVEL]);
        assert_eq!((medals.total(), medals.secret_total()), (2, 3));
        let text = serde_json::to_string(&medals).unwrap();
        assert!(text.starts_with('{') && !text.contains("1000000"));
        let read: Medals = serde_json::from_str(&text).unwrap();
        assert_eq!(read.get(2), [true, false, true]);
    }

    /// Trois par niveau, numerotees de gauche a droite.
    #[test]
    fn every_level_has_three_medals() {
        let levels = Levels::load();
        assert_eq!(levels.names().count() * PER_LEVEL, ALL);
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            let mut found: Vec<_> = level
                .items
                .iter()
                .filter_map(|(item, place)| match item {
                    Item::Medal(index) => Some((*index, place.x)),
                    _ => None,
                })
                .collect();
            found.sort_by(|a, b| a.1.total_cmp(&b.1));
            let order: Vec<_> = found.iter().map(|medal| medal.0).collect();
            assert_eq!(order, [0, 1, 2], "niveau {number}");
        }
    }
}
