//! Sauvegarde de la partie : le niveau atteint et les pieces.

use std::io;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    achievements::Progress,
    chatter::Chatter,
    cups::{Cup, Cups, hiding},
    disk,
    level::Levels,
    medal::{Medals, PER_LEVEL},
    memoir::Memoir,
    players::{self, player_path},
    race::Races,
    select::Journey,
    settings::Settings,
    shop::Wardrobe,
    stats::Stats,
    times::BestTimes,
    workshop::Workshop,
};

const FILE: &str = "save.json";

/// Enregistre un fichier de celui qui joue, sans faire attendre le jeu.
pub fn write_json(file: &str, value: &impl Serialize) -> io::Result<()> {
    disk::write_later(&player_path(file), value)
}

#[derive(Serialize, Deserialize)]
pub struct Save {
    /// Numero du niveau (1 = 1.json).
    pub level: usize,
    /// Pieces en arrivant dans ce niveau.
    pub coins: u32,
}

impl Save {
    /// Rien s'il n'y a pas de sauvegarde, ou si elle est inutilisable.
    pub fn load(levels: &Levels) -> Option<Self> {
        Self::load_of(players::current(), levels)
    }

    pub fn load_of(player: usize, levels: &Levels) -> Option<Self> {
        let save: Self = disk::read(&players::path_of(player, FILE))?;
        if levels.get(save.level).is_none() {
            warn!("Sauvegarde ignoree : le niveau {} n'existe pas", save.level);
            return None;
        }
        Some(save)
    }

    pub fn store(&self) {
        if let Err(error) = write_json(FILE, self) {
            warn!("Impossible de sauvegarder la partie : {error}");
        }
    }

    pub fn delete() {
        if let Err(error) = disk::remove(&player_path(FILE)) {
            warn!("Impossible d'effacer la sauvegarde : {error}");
        }
    }
}

/// Comme au premier lancement : partie, records, grosses pieces, boutique,
/// succes, coupes, statistiques et carnet de souvenirs, et l'ecran de bienvenue
/// au prochain lancement. Les reglages et les niveaux du joueur restent.
pub fn erase_progress(
    mut best: ResMut<BestTimes>,
    mut medals: ResMut<Medals>,
    mut wardrobe: ResMut<Wardrobe>,
    mut progress: ResMut<Progress>,
    mut stats: ResMut<Stats>,
    mut chatter: ResMut<Chatter>,
    mut memoir: ResMut<Memoir>,
    mut journey: ResMut<Journey>,
    mut cups: ResMut<Cups>,
    mut workshop: ResMut<Workshop>,
    mut settings: ResMut<Settings>,
    mut races: ResMut<Races>,
) {
    Save::delete();
    // Des fichiers vides plutot qu'effaces : sans eux, on relirait les anciens
    // temps (voir times.rs).
    *best = BestTimes::default();
    best.store();
    *races = Races::default();
    races.store();
    *medals = Medals::default();
    medals.store();
    *wardrobe = Wardrobe::default();
    wardrobe.store();
    *progress = Progress::default();
    progress.store();
    *stats = Stats::default();
    stats.store();
    chatter.erase();
    memoir.erase();
    memoir.store();
    *cups = Cups::default();
    cups.store();
    workshop.close_all();
    settings.welcomed = false;
    journey.erase();
}

/// L'inverse : tous les niveaux finis (les records restent), toutes les grosses
/// pieces, toute la boutique, tous les succes, les coupes d'or et tout le carnet
/// de souvenirs. Les statistiques ne bougent pas.
pub fn unlock_everything(
    levels: Res<Levels>,
    mut best: ResMut<BestTimes>,
    mut medals: ResMut<Medals>,
    mut wardrobe: ResMut<Wardrobe>,
    mut progress: ResMut<Progress>,
    mut cups: ResMut<Cups>,
    mut memoir: ResMut<Memoir>,
    mut workshop: ResMut<Workshop>,
) {
    for level in levels
        .names()
        .map(|(number, _)| number)
        .chain(levels.secrets())
    {
        best.finish(level);
        medals.keep(level, [true; PER_LEVEL]);
    }
    best.store();
    medals.store();
    wardrobe.own_all();
    wardrobe.store();
    progress.unlock_all();
    progress.store();
    for level in hiding(&levels) {
        cups.keep(level, Cup::Gold);
    }
    cups.store();
    memoir.open_all();
    memoir.store();
    workshop.open_all();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::medal;

    /// Un fichier modifie a la main ne mene pas a un niveau qui n'existe pas.
    #[test]
    fn odd_levels_do_not_exist() {
        let levels = Levels::load();
        for level in [0, 17, 50, usize::MAX] {
            assert!(levels.get(level).is_none(), "{level}");
        }
    }

    /// Il ne manque rien pour la fin secrete.
    #[test]
    fn every_level_has_its_big_coins() {
        assert_eq!(Levels::load().names().count() * PER_LEVEL, medal::ALL);
    }
}
