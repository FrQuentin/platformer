//! Un seul jeu ouvert a la fois : deux s'ecraseraient les sauvegardes. Le
//! deuxieme fait passer la fenetre du premier devant, et s'arrete.

use std::{
    fs::{self, File, TryLockError},
    io,
    path::{Path, PathBuf},
    thread::sleep,
    time::Duration,
};

use bevy::{prelude::*, window::PrimaryWindow};

use crate::{disk, settings::data_path};

/// Le systeme enleve ce verrou quand le jeu s'arrete, meme d'un coup : le
/// fichier reste, mais n'empeche rien.
const LOCK: &str = "lock";
/// Le deuxieme jeu pose ce fichier : le premier vient devant.
const KNOCK: &str = "knock";

/// A garder tant que le jeu est ouvert. Rien si le verrou n'a pas marche.
#[derive(Resource)]
pub struct Door(#[allow(dead_code)] Option<File>);

/// Le jeu se ferme : tout est ecrit avant de laisser la place a un autre.
impl Drop for Door {
    fn drop(&mut self) {
        disk::finish();
    }
}

/// Rien si le jeu est deja ouvert. A appeler avant de lire les sauvegardes.
pub fn enter() -> Option<Door> {
    let door = enter_in(&data_path(""));
    if door.is_none() {
        eprintln!("Kitsu est deja ouvert.");
    }
    door
}

fn enter_in(folder: &Path) -> Option<Door> {
    let knock = folder.join(KNOCK);
    // Celui d'avant est peut-etre en train de se fermer : on insiste un peu.
    for _ in 0..10 {
        match try_lock(folder) {
            Ok(file) => {
                let _ = fs::remove_file(knock);
                return Some(Door(Some(file)));
            }
            Err(TryLockError::WouldBlock) => sleep(Duration::from_millis(100)),
            // Un disque sans verrous : mieux vaut jouer quand meme.
            Err(TryLockError::Error(error)) => {
                eprintln!("Pas de verrou : {error}");
                return Some(Door(None));
            }
        }
    }
    let _ = fs::write(knock, "");
    None
}

fn try_lock(folder: &Path) -> Result<File, TryLockError> {
    let open = || -> io::Result<File> {
        fs::create_dir_all(folder)?;
        File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(folder.join(LOCK))
    };
    let file = open().map_err(TryLockError::Error)?;
    file.try_lock()?;
    Ok(file)
}

pub struct SinglePlugin;

impl Plugin for SinglePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, answer);
    }
}

/// On a rouvert le jeu : sa fenetre revient devant.
fn answer(
    time: Res<Time<Real>>,
    mut wait: Local<f32>,
    mut knock: Local<Option<PathBuf>>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 0.3;
    let knock = knock.get_or_insert_with(|| data_path(KNOCK));
    if fs::remove_file(knock).is_ok() {
        info!("Le jeu etait deja ouvert : il passe devant");
        window.set_minimized(false);
        window.focused = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_game_at_a_time() {
        let folder = std::env::temp_dir().join(format!("kitsu_single_{}", std::process::id()));
        let first = enter_in(&folder);
        assert!(first.as_ref().is_some_and(|door| door.0.is_some()));
        // Le deuxieme frappe a la porte, et s'en va.
        assert!(enter_in(&folder).is_none());
        assert!(folder.join(KNOCK).exists());
        // Le premier ferme : on peut rouvrir, et plus personne ne frappe.
        drop(first);
        assert!(enter_in(&folder).is_some());
        assert!(!folder.join(KNOCK).exists());
        fs::remove_dir_all(&folder).unwrap();
    }
}
