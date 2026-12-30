//! La ligne qui change avec ses choix : en refaisant un monde autrement, il
//! efface la sienne et en ecrit une autre.

use super::{pages::ECHOES, *};
use crate::second::Second;

/// Comment il traverse un niveau, depuis son debut.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Manner {
    /// Les ennemis battus, et ceux qu'il y avait.
    foes: u32,
    among: u32,
    /// Sur le dos d'un tanuki, en ce moment.
    pub mount: bool,
}

impl Manner {
    pub fn way(&self) -> Way {
        if self.foes == 0 {
            Way::Gentle
        } else if self.foes * 2 >= self.among {
            Way::Fierce
        } else {
            Way::Mixed
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Way {
    /// Sans battre un seul ennemi (les boss ne comptent pas).
    Gentle,
    /// Il en a battu au moins la moitie.
    Fierce,
    Mixed,
}

/// Regarde comment il joue, jusqu'a ce qu'il touche le drapeau.
pub fn follow(
    mut feats: MessageReader<Feat>,
    mut game: ResMut<Game>,
    level: Option<Res<Level>>,
    players: Query<&Player, Without<Second>>,
) {
    let foes = feats.read().filter(|feat| matches!(feat, Feat::Enemy));
    let mut manner = game.manner;
    manner.foes += foes.count() as u32;
    if game.status == Status::Playing
        && let (Some(level), Ok(player)) = (level, players.single())
    {
        manner.among = level.enemies.len() as u32;
        manner.mount = player.mount;
    }
    // Le compteur de l'ecran se redessine quand la partie change.
    if manner != game.manner {
        game.manner = manner;
    }
}

/// Sa monture.
const MOUNTS: [Words; 3] = [
    (
        "Je suis arrivé à dos de tanuki. La classe.",
        "I arrived riding a tanuki. Very classy.",
    ),
    (
        "Mon tanuki a fait la moitié du chemin.",
        "My tanuki did half of the walking.",
    ),
    (
        "Un tanuki, c'est mieux que des bottes.",
        "A tanuki beats a pair of boots.",
    ),
];

/// Son compagnon, avec {pet} : l'un de `PETS`.
const WALKS: [Words; 3] = [
    (
        "J'ai tout traversé avec {pet} !",
        "I did it all with {pet}!",
    ),
    (
        "Merci à {pet}, toujours là.",
        "Thanks to {pet}, always there.",
    ),
    (
        "Ce soir, je partage avec {pet}.",
        "Tonight I'm sharing with {pet}.",
    ),
];

/// Dans l'ordre des compagnons de la boutique.
pub const PETS: [Words; 8] = [
    ("mon chien", "my dog"),
    ("mon chat", "my cat"),
    ("mon lapin", "my rabbit"),
    ("mon renardeau", "my fox cub"),
    ("mon pingouin", "my penguin"),
    ("ma chouette", "my owl"),
    ("mon fantôme", "my ghost"),
    ("mon dragon", "my dragon"),
];

/// Ce qu'il a fait de plus marquant.
#[derive(PartialEq, Debug)]
enum Echo {
    Gentle,
    Fierce,
    Mount,
    Pet(usize),
}

fn echo(deeds: Deeds) -> Option<Echo> {
    match deeds.way? {
        Way::Gentle => Some(Echo::Gentle),
        _ if deeds.mount => Some(Echo::Mount),
        Way::Fierce => Some(Echo::Fierce),
        Way::Mixed => deeds.pet.filter(|&pet| pet < PETS.len()).map(Echo::Pet),
    }
}

/// Un numero par ligne possible dans un monde.
pub fn version(deeds: Deeds) -> usize {
    match echo(deeds) {
        None => 0,
        Some(Echo::Gentle) => 1,
        Some(Echo::Fierce) => 2,
        Some(Echo::Mount) => 3,
        Some(Echo::Pet(pet)) => 4 + pet,
    }
}

pub fn line(level: usize, deeds: Deeds) -> Option<String> {
    let [gentle, fierce] = *ECHOES.get(level.checked_sub(1)?)?;
    let say = |(french, english): Words| tr(french, english).to_string();
    Some(match echo(deeds)? {
        Echo::Gentle => say(gentle),
        Echo::Fierce => say(fierce),
        Echo::Mount => say(MOUNTS[level % MOUNTS.len()]),
        Echo::Pet(pet) => say(WALKS[level % WALKS.len()]).replace("{pet}", &say(PETS[pet])),
    })
}

/// Toutes les lignes possibles dans ce monde, dans les deux langues.
#[cfg(test)]
pub fn every_line(level: usize, english: bool) -> Vec<String> {
    let say = |words: Words| if english { words.1 } else { words.0 }.to_string();
    let walk = say(WALKS[level % WALKS.len()]);
    let mut lines = ECHOES[level - 1].map(say).to_vec();
    lines.push(say(MOUNTS[level % MOUNTS.len()]));
    lines.extend(PETS.map(|pet| walk.replace("{pet}", &say(pet))));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_follows_the_fights() {
        let way = |foes, among| {
            let manner = Manner {
                foes,
                among,
                mount: false,
            };
            manner.way()
        };
        assert_eq!(way(0, 20), Way::Gentle);
        assert_eq!(way(1, 20), Way::Mixed);
        assert_eq!(way(9, 20), Way::Mixed);
        assert_eq!(way(10, 20), Way::Fierce);
        // Chaque monde a assez d'ennemis pour que le choix compte.
        let levels = crate::level::Levels::load();
        for level in 1..=WORLDS {
            let among = Level::new(levels.get(level).unwrap()).enemies.len();
            assert!(among >= 10, "monde {level} : {among}");
        }
        assert_eq!(ECHOES.len(), WORLDS);
        assert_eq!(PETS.len(), crate::shop::pet_count());
    }

    #[test]
    fn the_line_follows_the_last_choice() {
        let mut memoir = Memoir::default();
        let play = |memoir: &mut Memoir, last: Deeds| {
            memoir.count(1, last);
            memoir.deeds[&1]
        };
        // Un monde fini avant ce carnet n'a rien a raconter.
        let old = play(&mut memoir, Deeds::default());
        assert_eq!((version(old), line(1, old)), (0, None));
        let choice = |way, mount, pet| Deeds {
            way: Some(way),
            mount,
            pet,
            ..default()
        };
        let first = Deeds {
            unhurt: true,
            complete: true,
            ..choice(Way::Gentle, true, Some(3))
        };
        assert_eq!(echo(play(&mut memoir, first)), Some(Echo::Gentle));
        // Il recommence : l'exploit reste, pas le choix.
        let after = play(&mut memoir, choice(Way::Fierce, false, Some(3)));
        assert_eq!(echo(after), Some(Echo::Fierce));
        assert!(after.unhurt && after.complete && !after.hard);
        let after = play(&mut memoir, choice(Way::Fierce, true, None));
        assert_eq!(echo(after), Some(Echo::Mount));
        let after = play(&mut memoir, choice(Way::Mixed, false, Some(3)));
        assert_eq!(echo(after), Some(Echo::Pet(3)));
        let told = line(1, after).unwrap();
        assert!(told.contains(tr("mon renardeau", "my fox cub")), "{told}");
        assert!(!told.contains('{'));
        // Un compagnon inconnu, ou aucun.
        for pet in [None, Some(99)] {
            assert_eq!(version(choice(Way::Mixed, false, pet)), 0);
        }
    }

    /// Une page relue redevient nouvelle quand sa ligne change.
    #[test]
    fn a_changed_line_is_news() {
        let mut memoir = Memoir::default();
        let page = &PAGES[0];
        memoir.write([page].into_iter());
        assert!(memoir.is_new(page, (0, 1)));
        memoir.keep_read(page, (0, 1));
        assert!(!memoir.is_new(page, (0, 1)) && memoir.is_new(page, (0, 2)));
        // Effacee : rien a lire.
        assert!(!memoir.is_new(page, (0, 0)));
        memoir.keep_read(page, (0, 0));
        assert!(memoir.is_new(page, (0, 1)));
    }
}
