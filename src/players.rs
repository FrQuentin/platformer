//! Trois joueurs, chacun avec sa partie. Le premier garde les fichiers d'avant
//! les joueurs, les autres ont leur dossier. Les reglages et les niveaux crees
//! sont a tout le monde ; seule la difficulte change avec le joueur.

use std::{
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

use bevy::prelude::*;

use crate::{
    achievements::Progress,
    chatter::Chatter,
    cups::Cups,
    disk,
    flower::Flowers,
    lang::tr,
    medal::Medals,
    memoir::Memoir,
    race::Races,
    select::Journey,
    settings::{Settings, data_path},
    shop::Wardrobe,
    stats::Stats,
    times::BestTimes,
    workshop::Workshop,
};

mod village;
pub use village::{Choice, PlayersPlugin, Table};

pub const COUNT: usize = 3;
/// Un prenom tient sur la planche de l'accueil.
const NAME_LENGTH: usize = 12;

/// Tout ce qui est a un joueur. times.json : voir times.rs.
const FILES: [&str; 14] = [
    "save.json",
    "records.json",
    "times.json",
    "races.json",
    "medals.json",
    "shop.json",
    "achievements.json",
    "cups.json",
    "stats.json",
    "memoir.json",
    "talk.json",
    "flowers.json",
    "map.json",
    "my_medals.json",
];

/// Celui qui joue. Hors de Bevy : ses fichiers sont lus avant le premier ecran.
static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn current() -> usize {
    CURRENT.load(Ordering::Relaxed)
}

/// Au lancement : le joueur de la derniere fois.
pub fn choose(player: usize) {
    CURRENT.store(player.min(COUNT - 1), Ordering::Relaxed);
}

/// Son prenom, ou "Joueur 1" s'il ne l'a pas ecrit.
pub fn name(settings: &Settings, player: usize) -> String {
    match settings.names[player].as_str() {
        "" => format!("{} {}", tr("Joueur", "Player"), player + 1),
        name => name.into(),
    }
}

/// Un prenom sans espaces autour, et pas trop long.
pub fn tidy(name: &str) -> String {
    let short: String = name.trim().chars().take(NAME_LENGTH).collect();
    short.trim_end().into()
}

/// A peu pres la largeur d'un prenom ecrit en `MEDIUM`.
pub fn width(name: &str) -> f32 {
    let wide = |c: char| if "MWmw".contains(c) { 16.5 } else { 12.0 };
    name.chars().map(wide).sum()
}

/// Ou est ce fichier de celui qui joue.
pub fn player_path(file: &str) -> PathBuf {
    path_of(current(), file)
}

pub fn path_of(player: usize, file: &str) -> PathBuf {
    data_path(&place(player, file))
}

fn place(player: usize, file: &str) -> String {
    match player {
        0 => file.into(),
        _ => format!("player_{}/{file}", player + 1),
    }
}

/// Un autre joueur prend la manette.
fn switch(world: &mut World, player: usize) {
    if player == current() {
        return;
    }
    // Ce qui ne s'enregistre d'habitude qu'en sortant d'un niveau.
    world.resource::<Stats>().store();
    world.resource::<Progress>().store();
    world.resource::<Memoir>().store();
    let mut settings = world.resource_mut::<Settings>();
    settings.hand_over(player);
    // Tout de suite : le jeu peut se fermer juste apres.
    settings.store();
    choose(player);
    reload(world);
}

/// Relit tout ce qui est a celui qui joue.
fn reload(world: &mut World) {
    *world.resource_mut::<BestTimes>() = BestTimes::load();
    *world.resource_mut::<Races>() = Races::load();
    *world.resource_mut::<Medals>() = Medals::load();
    *world.resource_mut::<Wardrobe>() = Wardrobe::load();
    *world.resource_mut::<Progress>() = Progress::load();
    *world.resource_mut::<Cups>() = Cups::load();
    *world.resource_mut::<Stats>() = Stats::load();
    *world.resource_mut::<Memoir>() = Memoir::load();
    *world.resource_mut::<Flowers>() = Flowers::load();
    *world.resource_mut::<Journey>() = Journey::default();
    world.resource_mut::<Chatter>().reload();
    world.resource_mut::<Workshop>().reload();
}

/// Le joueur qu'on est en train d'effacer. Si le jeu se ferme au milieu, il
/// finit au prochain lancement, au lieu de laisser une moitie de partie.
pub const ERASING: &str = "erasing";

/// Efface la partie d'un joueur, et rien d'autre.
fn erase(world: &mut World, player: usize) {
    if let Err(error) = disk::write(&data_path(ERASING), &player) {
        warn!("Impossible de noter qui on efface : {error}");
    }
    wipe(&mut world.resource_mut::<Settings>(), player);
    if player == current() {
        reload(world);
    }
}

/// Au lancement : finit d'effacer le joueur note dans `ERASING`.
pub fn finish_erasing(settings: &mut Settings) {
    if let Some(player) = disk::read::<usize>(&data_path(ERASING)).filter(|&one| one < COUNT) {
        wipe(settings, player);
    }
}

fn wipe(settings: &mut Settings, player: usize) {
    for file in FILES {
        if let Err(error) = disk::remove(&path_of(player, file)) {
            warn!("Impossible d'effacer {file} : {error}");
        }
    }
    settings.names[player].clear();
    settings.store();
    disk::finish();
    // En dernier. Meme si un fichier resiste : sinon, la prochaine partie de ce
    // joueur s'effacerait toute seule.
    if let Err(error) = disk::remove(&data_path(ERASING)) {
        warn!("Impossible d'oublier qui on efface : {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::BTreeSet, fs};

    /// La partie d'avant les joueurs est celle du premier.
    #[test]
    fn the_first_player_keeps_the_old_save() {
        assert_eq!(place(0, "save.json"), "save.json");
    }

    #[test]
    fn names_are_short_and_never_empty() {
        let mut settings = Settings::default();
        assert_ne!(name(&settings, 0), name(&settings, 1));
        settings.names[1] = tidy("  Zoë ");
        assert_eq!(name(&settings, 1), "Zoë");
        assert_eq!(tidy("   "), "");
        assert_eq!(tidy("Jean-Baptiste Paul"), "Jean-Baptist");
    }

    #[test]
    fn players_never_share_a_file() {
        let all: BTreeSet<_> = (0..COUNT)
            .flat_map(|player| FILES.map(|file| place(player, file)))
            .collect();
        assert_eq!(all.len(), COUNT * FILES.len());
        // Effacer un joueur ne touche ni aux reglages, ni aux niveaux crees.
        assert!(!FILES.contains(&"settings.json"));
        assert!(all.iter().all(|file| !file.starts_with("levels")));
    }

    /// Un fichier oublie dans le guide ne suivrait pas le joueur sur Steam.
    #[test]
    fn the_steam_guide_knows_every_file() {
        let guide = fs::read_to_string("docs/steam.md").unwrap();
        for file in FILES {
            assert!(file.ends_with(".json"), "{file}");
        }
        assert!(guide.contains("| `*.json` |"));
    }

    /// Un fichier oublie ici resterait apres "Effacer".
    #[test]
    fn every_file_is_known() {
        let sources = ["src", "src/workshop"].into_iter().flat_map(|folder| {
            fs::read_dir(folder)
                .unwrap()
                .map(|file| file.unwrap().path())
        });
        let mut found = BTreeSet::new();
        for path in sources.filter(|path| path.is_file()) {
            for line in fs::read_to_string(path).unwrap().lines() {
                let line = line.trim_start_matches("pub ");
                let names = line.starts_with("const FILE:") || line.starts_with("const OLD_FILE:");
                if let Some(name) = line.split('"').nth(1).filter(|_| names) {
                    found.insert(name.to_string());
                }
            }
        }
        assert_eq!(found, FILES.map(String::from).into());
    }
}
