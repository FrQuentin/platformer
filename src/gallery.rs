//! Les images en memoire. Une fois decompressees, elles pesent cent fois leur
//! fichier : on n'en garde qu'un exemplaire, celui de la carte graphique, et
//! les plus grandes n'y sont que le temps de l'ecran qui les montre.

use std::path::Path;

use bevy::{
    asset::{RenderAssetUsages, io::file::FileAssetReader},
    prelude::*,
};

use crate::{menu::AppState, splash::files, story::Story};

/// En octets. Les petites gardent leurs pixels dans le jeu : ils pesent peu, et
/// les miettes d'un bloc en prennent les couleurs (voir particles.rs).
const SMALL: usize = 500_000;
/// Celle-la aussi, pour les miettes du sol.
const GROUNDS: &str = "grounds.png";

/// Un dossier de grandes images, montrees par un seul ecran.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Room {
    Map,
    Story,
    Memoir,
}

impl Room {
    const ALL: [Self; 3] = [Self::Map, Self::Story, Self::Memoir];

    fn folder(self) -> &'static str {
        match self {
            Self::Map => "map",
            Self::Story => "story",
            Self::Memoir => "memoir",
        }
    }

    fn of(state: &AppState) -> Option<Self> {
        match state {
            // Le fondu de fin de niveau mene a la carte.
            AppState::LevelSelect | AppState::Transition => Some(Self::Map),
            AppState::Story => Some(Self::Story),
            AppState::Memoir => Some(Self::Memoir),
            _ => None,
        }
    }
}

/// D'autres ecrans se servent aussi de celles-ci, toutes petites.
const SHARED: [&str; 2] = ["story/kuro.png", "map/birds.png"];

/// Cette image n'est chargee que pour son ecran.
pub fn is_borrowed(path: &str) -> bool {
    let folder = path.split_once('/').map_or("", |(folder, _)| folder);
    Room::ALL.iter().any(|room| room.folder() == folder) && !SHARED.contains(&path)
}

/// Les images de l'ecran en cours, ou de celui ou l'on va.
#[derive(Resource, Default)]
pub struct Gallery {
    room: Option<Room>,
    images: Vec<Handle<Image>>,
}

impl Gallery {
    /// On va sur cet ecran. Celles d'avant s'en vont avec le leur : ses noeuds
    /// les tiennent encore.
    pub fn open(&mut self, state: &AppState, assets: &AssetServer) {
        let room = Room::of(state);
        if room == self.room {
            return;
        }
        let root = FileAssetReader::get_base_path().join("assets");
        self.images = room.map_or(Vec::new(), |room| {
            let paths = borrowed(&root, room).into_iter();
            paths.map(|path| assets.load(path)).collect()
        });
        self.room = room;
    }

    /// Une image abimee compte aussi : elle ne doit pas bloquer le jeu.
    pub fn is_ready(&self, assets: &AssetServer) -> bool {
        self.images.iter().all(|image| {
            let state = assets.load_state(image);
            state.is_loaded() || state.is_failed()
        })
    }
}

fn borrowed(root: &Path, room: Room) -> Vec<String> {
    let mut paths = files(root, room.folder());
    paths.retain(|path| path.ends_with(".png") && is_borrowed(path));
    paths
}

pub struct GalleryPlugin;

impl Plugin for GalleryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Gallery>()
            .add_systems(Update, enter.run_if(state_changed::<AppState>))
            // Apres l'annonce des images chargees, avant leur depart.
            .add_systems(Last, free_pixels);
    }
}

/// Les ecrans ou l'on arrive sans le fondu de fade.rs.
fn enter(
    state: Res<State<AppState>>,
    story: Res<Story>,
    assets: Res<AssetServer>,
    mut gallery: ResMut<Gallery>,
) {
    // Le niveau fini, l'histoire passe parfois avant la carte.
    let tells = *state.get() == AppState::Transition && story.is_waiting();
    let to = if tells { &AppState::Story } else { state.get() };
    gallery.open(to, &assets);
}

/// Les grandes images ne laissent rien dans la memoire du jeu une fois parties
/// vers la carte graphique.
fn free_pixels(
    mut events: MessageReader<AssetEvent<Image>>,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    for event in events.read() {
        let AssetEvent::Added { id } = *event else {
            continue;
        };
        // Sans fichier, c'est le jeu qui la dessine, et il peut la changer.
        let Some(path) = assets.get_path(id) else {
            continue;
        };
        if path.path() == Path::new(GROUNDS) {
            continue;
        }
        if let Some(image) = images.get_mut_untracked(id)
            && image.data.as_ref().is_some_and(|data| data.len() > SMALL)
        {
            image.asset_usage = RenderAssetUsages::RENDER_WORLD;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rooms_have_their_images() {
        for (room, image) in [
            (Room::Map, "map/life.png"),
            (Room::Story, "story/king.png"),
            (Room::Memoir, "memoir/king.png"),
        ] {
            let paths = borrowed(Path::new("assets"), room);
            assert!(paths.iter().any(|path| path == image), "{image}");
        }
        for path in SHARED {
            assert!(!is_borrowed(path));
            assert!(Path::new("assets").join(path).exists(), "{path}");
        }
        assert!(!is_borrowed("hero.png") && !is_borrowed("ui/panel.png"));
    }
}
