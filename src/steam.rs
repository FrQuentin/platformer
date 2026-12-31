//! Steam : les succes du jeu y sont donnes aussi. Seulement dans la version
//! faite avec `--features steam` ; et si Steam n'est pas la, le jeu marche sans.
//!
//! Steam n'a qu'un compte pour tous les joueurs du jeu : chacun lui donne ses
//! succes. Un succes donne le reste, meme si la partie est effacee.
//!
//! Ce qu'il faut regler sur le site de Steam est dans docs/steam.md.

use std::collections::BTreeSet;

use bevy::prelude::*;
use steamworks::{AppId, Client, restart_app_if_necessary};

use crate::achievements::Progress;

/// Spacewar, le jeu d'exemple de Valve, que tout le monde peut utiliser.
const SPACEWAR: u32 = 480;
/// Le numero du jeu sur Steam. A remplacer par le notre quand on l'aura.
const APP_ID: u32 = SPACEWAR;

/// Lance sans passer par Steam, le jeu fini demande a Steam de le relancer : il
/// faut alors s'arreter la. Pas avec Spacewar : c'est lui que Steam lancerait.
pub fn relaunches() -> bool {
    !cfg!(debug_assertions) && APP_ID != SPACEWAR && restart_app_if_necessary(AppId(APP_ID))
}

#[derive(Resource)]
struct Steam {
    client: Client,
    /// Ceux qu'on a deja envoyes, ou que Steam ne connait pas.
    seen: BTreeSet<&'static str>,
    /// Il reste a lui dire de tout garder.
    unsaved: bool,
}

pub struct SteamPlugin;

impl Plugin for SteamPlugin {
    fn build(&self, app: &mut App) {
        let client = match Client::init_app(APP_ID) {
            Ok(client) => client,
            Err(error) => {
                warn!("Le jeu continue sans Steam : {error:?}");
                return;
            }
        };
        info!("Steam est la, avec le jeu numero {APP_ID}");
        app.insert_resource(Steam {
            client,
            seen: BTreeSet::new(),
            unsaved: false,
        })
        .add_systems(
            Update,
            (
                listen,
                // Au lancement et quand le joueur change aussi : ceux gagnes
                // sans Steam sont rattrapes.
                give.run_if(resource_exists_and_changed::<Progress>),
            ),
        );
    }
}

/// Steam a besoin qu'on l'ecoute souvent.
fn listen(steam: Res<Steam>) {
    steam.client.run_callbacks();
}

fn give(mut steam: ResMut<Steam>, progress: Res<Progress>) {
    let steam = &mut *steam;
    let stats = steam.client.user_stats();
    for id in progress.earned() {
        if !steam.seen.insert(id) {
            continue;
        }
        let achievement = stats.achievement(id);
        match achievement.get() {
            Ok(true) => {}
            Ok(false) if achievement.set().is_ok() => {
                info!("Succes donne sur Steam : {id}");
                steam.unsaved = true;
            }
            _ => warn!("Steam ne connait pas le succes {id}"),
        }
    }
    // Si ca rate, il reessaie au prochain changement.
    if steam.unsaved && stats.store_stats().is_ok() {
        steam.unsaved = false;
    }
}
