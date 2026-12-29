//! Le carnet de souvenirs de Kitsu, ouvert depuis la pause : une page par monde
//! fini, et des pages secretes. Les textes sont dans memoir/pages.rs, l'ecran
//! dans memoir/book.rs, et ses images viennent de generate_memoir.py.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    achievements::{Announced, Feat, Progress},
    cups::{Cup, Cups, hiding},
    game::Game,
    lang::tr,
    level::Levels,
    medal::{Medals, PER_LEVEL},
    menu::AppState,
    players::player_path,
    save::write_json,
    shop::Wardrobe,
    stats::Stats,
    times::BestTimes,
};

mod book;
mod pages;
pub use book::{Open, navigate};
use pages::{ARTS, About, Date, PAGES, Page, Scrawl, Scribble};

const FILE: &str = "memoir.json";
/// A partir de tant de morts dans un monde, il en parle.
const STUBBORN: u32 = 10;
/// Beaucoup de pages d'un coup : rien ne s'annonce, le carnet les montre.
const FLOOD: usize = 3;

/// En francais, puis en anglais.
type Words = (&'static str, &'static str);

/// Ce qu'il a reussi dans un monde, et qu'aucun autre fichier ne garde.
#[derive(Serialize, Deserialize, Clone, Copy, Default, PartialEq)]
#[serde(default)]
struct Deeds {
    /// Fini sans perdre une vie.
    unhurt: bool,
    /// Fini en difficile.
    hard: bool,
}

/// Le carnet : memoir.json.
#[derive(Resource, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Memoir {
    /// Les pages ecrites.
    pages: BTreeSet<String>,
    /// Celles qu'on a lues, avec combien d'ajouts.
    read: BTreeMap<String, usize>,
    deeds: BTreeMap<usize, Deeds>,
    /// La derniere page ouverte.
    last: String,
    /// Le premier lancement avec ce carnet est passe.
    started: bool,
}

impl Memoir {
    pub fn load() -> Self {
        let Ok(text) = fs::read_to_string(player_path(FILE)) else {
            return Self::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            warn!("Carnet illisible : {error}");
            // Mis de cote, pour ne pas l'ecraser.
            let _ = fs::rename(player_path(FILE), player_path("memoir.bad.json"));
            Self::default()
        })
    }

    pub fn store(&self) {
        if let Err(error) = write_json(FILE, self) {
            warn!("Impossible d'enregistrer le carnet : {error}");
        }
    }

    /// Comme neuf : la prochaine page sera annoncee.
    pub fn erase(&mut self) {
        *self = Self {
            started: true,
            ..default()
        };
    }

    /// Toutes les pages, meme secretes.
    pub fn open_all(&mut self) {
        self.pages = PAGES.iter().map(|page| page.id.into()).collect();
        self.started = true;
    }

    fn has(&self, page: &Page) -> bool {
        self.pages.contains(page.id)
    }

    /// Une page pas encore lue, ou qui a un ajout depuis.
    fn is_new(&self, page: &Page, notes: usize) -> bool {
        self.has(page) && self.read.get(page.id).is_none_or(|&read| read < notes)
    }

    /// Ecrit les pages meritees. Rend celles a annoncer.
    fn write(&mut self, earned: impl Iterator<Item = &'static Page>) -> Vec<&'static Page> {
        let new: Vec<_> = earned.filter(|page| !self.has(page)).collect();
        self.pages.extend(new.iter().map(|page| page.id.into()));
        let quiet = !std::mem::replace(&mut self.started, true) || new.len() > FLOOD;
        if quiet { Vec::new() } else { new }
    }

    fn count(&mut self, level: usize, unhurt: bool, hard: bool) {
        let before = self.deeds.get(&level).copied().unwrap_or_default();
        let after = Deeds {
            unhurt: before.unhurt || unhurt,
            hard: before.hard || hard,
        };
        if after != before {
            self.deeds.insert(level, after);
        }
    }
}

/// Tout ce que Kitsu a vecu, vu d'une page.
pub struct Life<'a> {
    /// Le monde de cette page, ou 0.
    level: usize,
    memoir: &'a Memoir,
    best: &'a BestTimes,
    medals: &'a Medals,
    progress: &'a Progress,
    stats: &'a Stats,
    cups: &'a Cups,
    /// Les niveaux qui en cachent un autre.
    hiding: &'a [usize],
    pets: usize,
}

impl Life<'_> {
    fn has_finished(&self, level: usize) -> bool {
        self.best.is_finished(level)
    }

    fn has_medals(&self) -> bool {
        self.medals.get(self.level) == [true; PER_LEVEL]
    }

    fn found_hidden(&self) -> bool {
        self.progress.hidden.contains(&self.level)
    }

    fn found_every_hidden(&self) -> bool {
        let mut levels = self.hiding.iter();
        !self.hiding.is_empty() && levels.all(|level| self.progress.hidden.contains(level))
    }

    fn has_gold_cups(&self) -> bool {
        self.cups.count(Cup::Gold, self.hiding) == self.hiding.len()
    }

    fn coats(&self) -> usize {
        self.progress.coats.len()
    }

    fn is_legend(&self) -> bool {
        let (done, all) = self.progress.unlocked();
        done == all
    }

    fn deeds(&self) -> Deeds {
        let deeds = self.memoir.deeds.get(&self.level);
        deeds.copied().unwrap_or_default()
    }

    /// Les succes le savaient deja, avant ce carnet.
    fn hard(&self) -> bool {
        self.deeds().hard || self.progress.hard.contains(&self.level)
    }

    fn deaths(&self) -> u32 {
        self.stats.deaths_in(self.level)
    }
}

impl Page {
    /// Vue depuis cette page.
    fn view<'a>(&self, life: &Life<'a>) -> Life<'a> {
        let level = match self.about {
            About::World(level) => level,
            About::Secret(..) => 0,
        };
        Life { level, ..*life }
    }

    fn is_secret(&self) -> bool {
        matches!(self.about, About::Secret(..))
    }

    /// Merite-t-il de l'ecrire ?
    fn is_earned(&self, life: &Life) -> bool {
        match self.about {
            About::World(level) => life.has_finished(level),
            About::Secret(_, found) => found(&self.view(life)),
        }
    }

    fn title(&self, levels: &Levels) -> String {
        match self.about {
            About::World(level) => levels.get(level).map_or("", |file| file.name()).into(),
            About::Secret((french, english), _) => tr(french, english).into(),
        }
    }

    fn date(&self) -> String {
        match self.date {
            Date::Day(day) => tr(
                format!("Jour {day} de mon aventure"),
                format!("Day {day} of my adventure"),
            ),
            Date::Vague((french, english)) => tr(french, english).into(),
        }
    }

    /// Comment il commence, puis ce qu'il raconte.
    fn story(&self, life: &Life) -> String {
        let life = self.view(life);
        let mood = if life.deeds().unhurt {
            1
        } else if life.deaths() >= STUBBORN {
            2
        } else {
            0
        };
        let (french, english) = self.moods.get(mood).unwrap_or(&self.moods[0]);
        let opening = tr(*french, *english).replace("{n}", &life.deaths().to_string());
        format!("{opening} {}", tr(self.body.0, self.body.1))
    }

    /// Ses ajouts : l'image collee, et le texte.
    fn notes(&self, life: &Life) -> Vec<(&'static str, &'static str)> {
        let life = self.view(life);
        let notes = self.notes.iter().filter(|note| (note.when)(&life));
        notes
            .map(|note| (note.icon, tr(note.text.0, note.text.1)))
            .collect()
    }
}

/// Ce qu'il faut pour savoir ce que Kitsu a vecu.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Past<'w> {
    best: Res<'w, BestTimes>,
    medals: Res<'w, Medals>,
    progress: Res<'w, Progress>,
    stats: Res<'w, Stats>,
    cups: Res<'w, Cups>,
    wardrobe: Res<'w, Wardrobe>,
    levels: Res<'w, Levels>,
}

impl Past<'_> {
    fn look<T>(&self, memoir: &Memoir, see: impl FnOnce(&Life) -> T) -> T {
        see(&Life {
            level: 0,
            memoir,
            best: &self.best,
            medals: &self.medals,
            progress: &self.progress,
            stats: &self.stats,
            cups: &self.cups,
            hiding: &hiding(&self.levels),
            pets: self.wardrobe.pets(),
        })
    }

    /// Combien de pages ont du nouveau.
    pub fn news(&self, memoir: &Memoir) -> usize {
        self.look(memoir, |life| {
            let pages = PAGES.iter();
            pages
                .filter(|page| memoir.is_new(page, page.notes(life).len()))
                .count()
        })
    }
}

pub struct MemoirPlugin;

impl Plugin for MemoirPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Memoir::load())
            .add_plugins(book::BookPlugin)
            .add_systems(
                Update,
                (
                    count_feats,
                    write_pages.run_if(
                        resource_changed::<BestTimes>
                            .or_else(resource_changed::<Medals>)
                            .or_else(resource_changed::<Progress>),
                    ),
                )
                    .chain(),
            )
            .add_systems(OnExit(AppState::Memoir), store);
    }
}

fn store(memoir: Res<Memoir>) {
    memoir.store();
}

fn count_feats(mut feats: MessageReader<Feat>, game: Res<Game>, mut memoir: ResMut<Memoir>) {
    for &feat in feats.read() {
        if let Feat::Finish {
            level,
            hard,
            unhurt,
            ..
        } = feat
            && game.counts()
        {
            memoir.count(level, unhurt, hard);
            memoir.store();
        }
    }
}

/// Un monde vient d'etre fini, ou un secret trouve : une page de plus.
fn write_pages(mut memoir: ResMut<Memoir>, past: Past, mut announced: ResMut<Announced>) {
    let earned: Vec<_> = past.look(&memoir, |life| {
        PAGES.iter().filter(|page| page.is_earned(life)).collect()
    });
    if memoir.started && earned.iter().all(|page| memoir.has(page)) {
        return;
    }
    for page in memoir.write(earned.into_iter()) {
        announced.add_page(page.title(&past.levels));
    }
    memoir.store();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        achievements,
        level::{SECRET, SECRETS},
    };

    /// Une vie a remplir pour les essais.
    #[derive(Default)]
    struct Past {
        memoir: Memoir,
        best: BestTimes,
        medals: Medals,
        progress: Progress,
        stats: Stats,
        cups: Cups,
        pets: usize,
    }

    impl Past {
        fn see<T>(&self, see: impl FnOnce(&Life) -> T) -> T {
            see(&Life {
                level: 0,
                memoir: &self.memoir,
                best: &self.best,
                medals: &self.medals,
                progress: &self.progress,
                stats: &self.stats,
                cups: &self.cups,
                hiding: &hiding(&Levels::load()),
                pets: self.pets,
            })
        }

        fn earned(&self) -> Vec<&'static str> {
            self.see(|life| {
                let pages = PAGES.iter().filter(|page| page.is_earned(life));
                pages.map(|page| page.id).collect()
            })
        }

        /// Tout fini, tout trouve.
        fn full() -> Self {
            let mut past = Self {
                pets: 1,
                ..default()
            };
            for level in (1..=15).chain(SECRET + 1..=SECRET + SECRETS) {
                past.best.finish(level);
                past.medals.keep(level, [true; PER_LEVEL]);
                past.memoir.count(level, false, true);
            }
            let progress = &mut past.progress;
            progress.unlock_all();
            progress.hidden = hiding(&Levels::load()).into_iter().collect();
            progress.coats = (0..crate::tanuki::COATS).collect();
            progress.den = true;
            for count in [
                &mut progress.secrets,
                &mut progress.burns,
                &mut progress.icicles,
                &mut progress.nights,
                &mut progress.rovers,
                &mut progress.blasts,
                &mut progress.holds,
                &mut progress.crushed,
            ] {
                *count = 100;
            }
            for level in hiding(&Levels::load()) {
                past.cups.keep(level, Cup::Gold);
            }
            past
        }
    }

    #[test]
    fn each_world_and_secret_has_its_page() {
        let worlds: Vec<_> = PAGES
            .iter()
            .filter_map(|page| match page.about {
                About::World(level) => Some(level),
                About::Secret(..) => None,
            })
            .collect();
        let numbers: Vec<_> = Levels::load().names().map(|(number, _)| number).collect();
        // Dans l'ordre, puis les secretes.
        assert_eq!(worlds, numbers);
        assert!(PAGES[worlds.len()..].iter().all(Page::is_secret));
        // Le temps passe d'un monde a l'autre.
        let days: Vec<_> = PAGES[..worlds.len()]
            .iter()
            .map(|page| match page.date {
                Date::Day(day) => day,
                Date::Vague(_) => panic!("{} sans jour", page.id),
            })
            .collect();
        assert!(days.is_sorted_by(|a, b| a < b), "{days:?}");
        let ids: BTreeSet<_> = PAGES.iter().map(|page| page.id).collect();
        assert_eq!(ids.len(), PAGES.len());
        for page in &PAGES {
            assert!(matches!(page.moods.len(), 1 | 3), "{}", page.id);
            assert_eq!(page.moods.len() == 1, page.is_secret(), "{}", page.id);
            for note in page.notes {
                assert!(achievements::rank(note.icon).is_some(), "{}", note.icon);
            }
            // Le nombre de morts, seulement quand il en parle.
            for (index, (french, english)) in page.moods.iter().enumerate() {
                assert_eq!(french.contains("{n}"), index == 2, "{french}");
                assert_eq!(english.contains("{n}"), index == 2, "{english}");
            }
        }
    }

    #[test]
    fn pages_come_one_world_at_a_time() {
        let mut past = Past::default();
        assert!(past.earned().is_empty());
        past.best.finish(1);
        past.best.finish(4);
        assert_eq!(past.earned(), ["meadow", "desert"]);
        past.progress.den = true;
        assert_eq!(past.earned(), ["meadow", "desert", "den"]);
        let full = Past::full();
        assert_eq!(full.earned().len(), PAGES.len());
        // Et tous les ajouts sont possibles.
        full.see(|life| {
            for page in &PAGES {
                assert_eq!(page.notes(life).len(), page.notes.len(), "{}", page.id);
            }
        });
    }

    /// Les anciennes sauvegardes ont leurs pages sans une pluie d'annonces ;
    /// ensuite, chacune s'annonce une fois, et revient avec un ajout.
    #[test]
    fn new_pages_are_announced_once() {
        let mut memoir = Memoir::default();
        assert!(memoir.write(PAGES[..2].iter()).is_empty());
        assert!(memoir.has(&PAGES[1]) && memoir.is_new(&PAGES[1], 0));
        let new = memoir.write(PAGES[..3].iter());
        assert_eq!(new.iter().map(|page| page.id).collect::<Vec<_>>(), ["cave"]);
        assert!(memoir.write(PAGES[..3].iter()).is_empty());
        assert!(memoir.write(PAGES.iter()).is_empty());
        let mut all = Memoir::default();
        all.open_all();
        assert!(PAGES.iter().all(|page| all.has(page)));
        // Tout effacer, puis recommencer : la premiere page s'annonce.
        memoir.erase();
        assert_eq!(memoir.write(PAGES[..1].iter()).len(), 1);

        memoir.read.insert("meadow".into(), 1);
        assert!(!memoir.is_new(&PAGES[0], 1) && memoir.is_new(&PAGES[0], 2));
        assert!(!memoir.is_new(&PAGES[5], 2));
        // La sauvegarde garde tout, et une ancienne peut avoir moins de champs.
        memoir.count(3, true, false);
        memoir.count(3, false, true);
        let text = serde_json::to_string(&memoir).unwrap();
        let read: Memoir = serde_json::from_str(&text).unwrap();
        assert!(read.has(&PAGES[0]) && read.started && !read.is_new(&PAGES[0], 1));
        assert!(read.deeds[&3].unhurt && read.deeds[&3].hard);
        let old: Memoir = serde_json::from_str(r#"{"pages": ["ice"]}"#).unwrap();
        assert!(old.has(&PAGES[4]) && !old.started);
    }

    #[test]
    fn the_first_words_follow_what_happened() {
        let mut past = Past::default();
        let page = &PAGES[0];
        let first = |past: &Past| past.see(|life| page.story(life));
        let [calm, unhurt, stubborn] = page.moods else {
            panic!();
        };
        let begins = |story: String, words: Words| {
            let words = tr(words.0, words.1).replace("{n}", "12");
            assert!(story.starts_with(&words), "{story}");
        };
        begins(first(&past), *calm);
        past.stats.die_in(1, 12);
        begins(first(&past), *stubborn);
        past.memoir.count(1, true, false);
        begins(first(&past), *unhurt);
    }
}
