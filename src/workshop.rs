//! "Mes niveaux" : la liste des niveaux du joueur, et ce qu'on en fait.

mod room;
mod thumbnail;

use std::{
    cmp::Reverse,
    path::{Path, PathBuf},
    time::SystemTime,
};

use bevy::{prelude::*, window::FileDragAndDrop};

use crate::{
    draft::{self, Entry},
    editor::{self, Desk},
    game::Game,
    lang::tr,
    level::{CUSTOM, LevelFile, Levels, spawn_level},
    menu::{Action, AppState, Selection},
    settings::Settings,
    share,
};

/// Les niveaux par ligne, et par page.
const ACROSS: usize = 3;
const PAGE: usize = 3 * ACROSS;

/// Un bouton de ces ecrans. Les nombres sont la place dans la liste.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shelf {
    /// La page de ce numero, dans la liste ou dans les niveaux du jeu.
    List(usize),
    Originals(usize),
    New,
    /// Les niveaux recus, dans le dossier Telechargements.
    Received(usize),
    Import(usize),
    /// Copie le niveau du jeu qui porte ce numero.
    Copy(usize),
    /// Ce qu'on peut faire d'un niveau.
    Open(usize),
    Edit(usize),
    Play(usize),
    Duplicate(usize),
    /// En fait un fichier a envoyer.
    Share(usize),
    AskDelete(usize),
    Delete(usize),
    /// Echap : l'ecran d'avant.
    Back,
    /// Quitte la partie, vers l'ecran d'ou elle a ete lancee.
    Leave,
}

#[derive(Resource)]
pub struct Workshop {
    entries: Vec<Entry>,
    /// Les fichiers recus, et leur niveau s'il est lisible.
    received: Vec<(PathBuf, Option<LevelFile>)>,
    page: Shelf,
    /// Le bouton a choisir en arrivant sur la page.
    focus: Option<Shelf>,
    /// Combien de boutons sur chaque ligne, pour s'y deplacer.
    rows: Vec<usize>,
    /// Ces boutons, dans l'ordre.
    buttons: Vec<Shelf>,
    /// Ce que montre la planche a dessin, si le bouton choisi n'en dit rien.
    first: Shelf,
    /// On change de page sans quitter l'atelier.
    inside: bool,
    /// La page montree, et leur nombre.
    leaf: (usize, usize),
    /// D'ou l'on a lance le niveau : l'editeur, ou cette liste.
    from: AppState,
    /// Une phrase a montrer en arrivant.
    pub news: Option<String>,
}

impl Default for Workshop {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            received: Vec::new(),
            page: Shelf::List(0),
            focus: None,
            rows: Vec::new(),
            buttons: Vec::new(),
            first: Shelf::New,
            inside: false,
            leaf: (0, 1),
            from: AppState::MyLevels,
            news: None,
        }
    }
}

impl Workshop {
    /// Lance le niveau de `Levels::custom`.
    pub fn play(
        &mut self,
        from: AppState,
        commands: &mut Commands,
        game: &mut Game,
        settings: &Settings,
        next: &mut NextState<AppState>,
    ) {
        self.from = from;
        *game = Game::at_level(CUSTOM, 0).on(settings.difficulty);
        commands.run_system_cached(spawn_level);
        next.set(AppState::Playing);
    }

    /// L'ecran ou revenir apres le niveau.
    pub fn origin(&self) -> AppState {
        self.from.clone()
    }

    pub fn is_testing(&self) -> bool {
        self.from == AppState::Editor
    }

    /// Range un nouveau niveau, et rend sa place.
    fn add(&mut self, file: String, level: LevelFile) -> Option<usize> {
        if let Err(error) = draft::store(&file, &level) {
            self.news = Some(save_error(&error));
            return None;
        }
        let saved = Some(SystemTime::now());
        self.entries.push(Entry { file, level, saved });
        Some(self.entries.len() - 1)
    }

    /// Ajoute un niveau recu, et ouvre sa page.
    fn import(&mut self, path: &Path) {
        match share::import(path) {
            Ok(level) => {
                let (_, file) = draft::new_file();
                if let Some(i) = self.add(file, level) {
                    self.page = Shelf::Open(i);
                    self.news = Some(tr("Niveau ajouté !", "Level added!").into());
                }
            }
            Err(reason) => self.news = Some(reason),
        }
    }

    /// Relit le dossier Telechargements.
    fn look_for_levels(&mut self) {
        let found = share::found().unwrap_or_else(|error| {
            let text = tr(
                "Le jeu ne peut pas lire le dossier Téléchargements :",
                "The game can't read the Downloads folder:",
            );
            self.news = Some(format!("{text} {error}"));
            Vec::new()
        });
        let read = |path: PathBuf| {
            let level = share::import(&path).ok();
            (path, level)
        };
        self.received = found.into_iter().map(read).collect();
    }

    /// Clavier et manette : le bouton d'a cote.
    pub fn step(&self, index: usize, right: i32, down: i32) -> usize {
        step(&self.rows, index, right, down)
    }

    /// L1 et R1 : la page d'a cote, s'il y en a une.
    pub fn turned(&self, turn: i32) -> Option<Shelf> {
        let (leaf, leaves) = self.leaf;
        let leaf = leaf
            .checked_add_signed(turn as isize)
            .filter(|leaf| *leaf < leaves)?;
        match self.page {
            Shelf::List(_) => Some(Shelf::List(leaf)),
            Shelf::Originals(_) => Some(Shelf::Originals(leaf)),
            Shelf::Received(_) => Some(Shelf::Received(leaf)),
            _ => None,
        }
    }

    /// La liste relue, les derniers enregistres d'abord. Le niveau montre a pu
    /// changer de place, ou disparaitre.
    fn replace(&mut self, mut entries: Vec<Entry>) {
        entries.sort_by_key(|entry| Reverse(entry.saved));
        let place = |i: usize| {
            let old = self.entries.get(i)?;
            entries.iter().position(|entry| entry.file == old.file)
        };
        let page = match self.page {
            Shelf::Open(i) => place(i).map(Shelf::Open),
            Shelf::AskDelete(i) => place(i).map(Shelf::AskDelete),
            page => Some(page),
        };
        let focus = match self.focus {
            Some(Shelf::Open(i)) => place(i).map(Shelf::Open),
            focus => focus,
        };
        self.page = page.unwrap_or(Shelf::List(0));
        self.focus = focus;
        self.entries = entries;
    }

    fn duplicate(&mut self, level: &LevelFile) -> Option<usize> {
        let (_, file) = draft::new_file();
        let name = format!("{} ({})", level.name(), tr("copie", "copy"));
        self.add(file, level.renamed(name))
    }
}

pub fn save_error(error: &std::io::Error) -> String {
    format!(
        "{} {error}",
        tr("Impossible d'enregistrer :", "Could not save:")
    )
}

pub struct WorkshopPlugin;

impl Plugin for WorkshopPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Workshop>()
            .add_plugins(room::RoomPlugin)
            .add_systems(
                OnEnter(AppState::MyLevels),
                (read_files, room::spawn_page).chain(),
            )
            .add_systems(Update, apply_shelf.run_if(not(in_state(AppState::Playing))))
            .add_systems(Update, drop_files.run_if(in_state(AppState::MyLevels)));
    }
}

/// Un fichier depose sur la fenetre.
fn drop_files(
    mut files: MessageReader<FileDragAndDrop>,
    mut workshop: ResMut<Workshop>,
    mut next: ResMut<NextState<AppState>>,
) {
    for file in files.read() {
        if let FileDragAndDrop::DroppedFile { path_buf, .. } = file {
            workshop.import(path_buf);
            workshop.inside = true;
            next.set(AppState::MyLevels);
        }
    }
}

fn read_files(mut workshop: ResMut<Workshop>) {
    let (entries, broken) = draft::load_all();
    if broken > 0 && workshop.news.is_none() {
        workshop.news = Some(tr(
            format!("Fichiers illisibles : {broken}"),
            format!("Unreadable files: {broken}"),
        ));
    }
    workshop.replace(entries);
}

/// Le nom, coupe s'il est trop long. `room` : sa place, en lettres etroites.
fn shorten(name: &str, room: usize) -> String {
    let mut left = 15 * room;
    let fits = |c: &char| {
        // Ces lettres sont bien plus larges que les autres.
        let width = if "WMwm".contains(*c) { 22 } else { 15 };
        let room = left >= width;
        left = left.saturating_sub(width);
        room
    };
    let short: String = name.chars().take_while(fits).collect();
    if short.len() == name.len() {
        short
    } else {
        format!("{}...", short.trim_end())
    }
}

/// Les places d'une page, son numero et le nombre de pages.
fn turn(page: usize, count: usize) -> (std::ops::Range<usize>, usize, usize) {
    let pages = count.div_ceil(PAGE).max(1);
    let page = page.min(pages - 1);
    let first = page * PAGE;
    (first..(first + PAGE).min(count), page, pages)
}

type Choice = (&'static str, Shelf);

/// Ce qu'il y a sur une page, de haut en bas.
#[derive(Default)]
struct Page {
    /// Au-dessus du tableau, sans boutons a cet endroit.
    hint: Option<String>,
    /// Au milieu du tableau.
    message: Option<String>,
    /// Cote a cote, en haut.
    top: Vec<Choice>,
    /// Les niveaux, chacun avec son image.
    cards: Vec<Shelf>,
    /// L'un sous l'autre : ce qu'on peut faire d'un niveau.
    side: Vec<Choice>,
    /// Cote a cote, en bas.
    bottom: Vec<Choice>,
    /// La page montree, et leur nombre.
    leaf: (usize, usize),
}

impl Page {
    /// Tous les boutons, dans l'ordre de la croix de la manette.
    fn rows(&self) -> Vec<Vec<Shelf>> {
        let row = |choices: &[Choice]| choices.iter().map(|choice| choice.1).collect::<Vec<_>>();
        let mut rows = vec![row(&self.top)];
        rows.extend(self.cards.chunks(ACROSS).map(<[Shelf]>::to_vec));
        rows.extend(self.side.iter().map(|choice| vec![choice.1]));
        rows.push(row(&self.bottom));
        rows.retain(|row| !row.is_empty());
        rows
    }

    /// "Retour", puis la page d'avant et celle d'apres.
    fn close(&mut self, leaf: usize, leaves: usize, page: fn(usize) -> Shelf) {
        self.leaf = (leaf, leaves);
        self.bottom.push((tr("Retour", "Back"), Shelf::Back));
        if leaf > 0 {
            let text = tr("Précédente", "Previous");
            self.bottom.push((text, page(leaf - 1)));
        }
        if leaf + 1 < leaves {
            self.bottom.push((tr("Suivante", "Next"), page(leaf + 1)));
        }
    }
}

fn content(workshop: &Workshop, levels: &Levels) -> Page {
    let mut page = Page {
        leaf: (0, 1),
        ..default()
    };
    match workshop.page {
        Shelf::Originals(leaf) => {
            page.hint = Some(tr("Quel niveau copier ?", "Which level to copy?").into());
            let numbers: Vec<_> = levels.names().map(|(number, _)| number).collect();
            let (places, leaf, leaves) = turn(leaf, numbers.len());
            page.cards = numbers[places].iter().map(|&n| Shelf::Copy(n)).collect();
            page.close(leaf, leaves, Shelf::Originals);
        }
        Shelf::Received(leaf) => {
            page.hint = Some(
                tr(
                    "Les fichiers .kitsu du dossier Téléchargements",
                    "The .kitsu files in your Downloads folder",
                )
                .into(),
            );
            if workshop.received.is_empty() {
                page.message = Some(
                    tr(
                        "Il n'y en a pas encore. Tu peux aussi en glisser un sur la fenêtre.",
                        "None yet. You can also drop one on the window.",
                    )
                    .into(),
                );
            }
            let (places, leaf, leaves) = turn(leaf, workshop.received.len());
            page.cards = places.map(Shelf::Import).collect();
            page.close(leaf, leaves, Shelf::Received);
        }
        Shelf::Open(i) => {
            page.side = vec![
                (tr("Modifier", "Edit"), Shelf::Edit(i)),
                (tr("Jouer", "Play"), Shelf::Play(i)),
                (tr("Partager", "Share"), Shelf::Share(i)),
                (tr("Dupliquer", "Duplicate"), Shelf::Duplicate(i)),
                (tr("Supprimer", "Delete"), Shelf::AskDelete(i)),
            ];
            page.bottom = vec![(tr("Retour", "Back"), Shelf::Back)];
        }
        Shelf::AskDelete(i) => {
            page.message = Some(
                tr(
                    "Supprimer ce niveau pour toujours ?",
                    "Delete this level forever?",
                )
                .into(),
            );
            page.side = vec![
                (tr("Non, le garder", "No, keep it"), Shelf::Open(i)),
                (tr("Oui, supprimer", "Yes, delete"), Shelf::Delete(i)),
            ];
        }
        list => {
            let leaf = if let Shelf::List(leaf) = list {
                leaf
            } else {
                0
            };
            page.top = vec![
                (tr("Nouveau", "New"), Shelf::New),
                (tr("Copier un niveau", "Copy a level"), Shelf::Originals(0)),
                (tr("Importer", "Import"), Shelf::Received(0)),
            ];
            if workshop.entries.is_empty() {
                page.message = Some(
                    tr(
                        "Aucun niveau pour l'instant : à toi de jouer !",
                        "No levels yet: your turn!",
                    )
                    .into(),
                );
            }
            let (places, leaf, leaves) = turn(leaf, workshop.entries.len());
            page.cards = places.map(Shelf::Open).collect();
            page.close(leaf, leaves, Shelf::List);
        }
    }
    page
}

/// Le bouton d'a cote. `rows` : combien il y en a sur chaque ligne.
fn step(rows: &[usize], index: usize, right: i32, down: i32) -> usize {
    let mut first = 0;
    let mut row = 0;
    while row + 1 < rows.len() && index >= first + rows[row] {
        first += rows[row];
        row += 1;
    }
    let Some(&count) = rows.get(row) else {
        return 0;
    };
    let column = (index - first).min(count - 1);
    if down == 0 {
        let column = column.saturating_add_signed(right as isize);
        return first + column.min(count - 1);
    }
    // Du bas, on revient en haut.
    let row = (row as i32 + down).rem_euclid(rows.len() as i32) as usize;
    let first: usize = rows[..row].iter().sum();
    first + column.min(rows[row] - 1)
}

/// L'icone d'un bouton, dans editor_icons.png, et s'il faut la retourner.
fn icon(shelf: Shelf, workshop: &Workshop) -> (usize, bool) {
    let index = match (shelf, workshop.page) {
        // De la liste a la liste : une autre page.
        (Shelf::List(to), Shelf::List(from))
        | (Shelf::Originals(to), Shelf::Originals(from))
        | (Shelf::Received(to), Shelf::Received(from)) => return (editor::NEXT, to < from),
        // Le garder, plutot que le supprimer.
        (Shelf::Open(_), Shelf::AskDelete(_)) => editor::CHECK,
        (Shelf::New, _) => editor::NEW,
        (Shelf::Received(_) | Shelf::Import(_), _) => editor::IMPORT,
        (Shelf::Edit(_) | Shelf::Open(_), _) => editor::PENCIL,
        (Shelf::Play(_), _) => editor::PLAY,
        (Shelf::Originals(_) | Shelf::Duplicate(_) | Shelf::Copy(_), _) => editor::COPY,
        (Shelf::Share(_), _) => editor::SHARE,
        (Shelf::AskDelete(_) | Shelf::Delete(_), _) => editor::BIN,
        (Shelf::List(_) | Shelf::Back | Shelf::Leave, _) => editor::BACK,
    };
    (index, false)
}

/// Le monde et la longueur.
fn summary(level: &LevelFile) -> String {
    let world = editor::world_name(level.theme);
    format!(
        "{world}, {} {}",
        level.part(false).end,
        tr("cases", "tiles")
    )
}

/// Tourne-t-on une page ? Alors, le bouton qui continue dans ce sens.
#[allow(clippy::option_option)]
fn page_turn(from: Shelf, to: Shelf) -> Option<Option<Shelf>> {
    let further = |from: usize, to: usize| {
        if to < from {
            to.checked_sub(1)
        } else {
            Some(to + 1)
        }
    };
    Some(match (from, to) {
        (Shelf::List(from), Shelf::List(to)) => further(from, to).map(Shelf::List),
        (Shelf::Originals(from), Shelf::Originals(to)) => further(from, to).map(Shelf::Originals),
        (Shelf::Received(from), Shelf::Received(to)) => further(from, to).map(Shelf::Received),
        _ => return None,
    })
}

#[allow(clippy::too_many_arguments)]
fn apply_shelf(
    mut commands: Commands,
    mut actions: MessageReader<Action>,
    mut workshop: ResMut<Workshop>,
    mut desk: ResMut<Desk>,
    mut levels: ResMut<Levels>,
    mut game: ResMut<Game>,
    settings: Res<Settings>,
    selection: Res<Selection>,
    mut next: ResMut<NextState<AppState>>,
) {
    let Some(&Action::Shelf(shelf)) = actions.read().last() else {
        return;
    };
    // Sauf exception, on reste ici, sur une autre page.
    let mut page = shelf;
    let mut edited = None;
    // En revenant, on retrouve le bouton d'ou l'on etait parti.
    let mut focus = match workshop.page {
        Shelf::Originals(_) => Some(Shelf::Originals(0)),
        Shelf::Received(_) => Some(Shelf::Received(0)),
        Shelf::Open(i) => Some(Shelf::Open(i)),
        Shelf::AskDelete(i) => Some(Shelf::AskDelete(i)),
        _ => None,
    };
    if let Some(leaf) = page_turn(workshop.page, shelf) {
        // Depuis le bouton du bas, on peut continuer a tourner.
        let above: usize = workshop.rows.iter().rev().skip(1).sum();
        focus = leaf.filter(|_| selection.index >= above);
    }
    match shelf {
        Shelf::List(_) | Shelf::Originals(_) => {}
        Shelf::Received(_) => workshop.look_for_levels(),
        Shelf::Import(i) => {
            if let Some((path, _)) = workshop.received.get(i).cloned() {
                workshop.import(&path);
            }
            page = workshop.page;
        }
        Shelf::New => {
            let (number, file) = draft::new_file();
            let name = format!("{} {number}", tr("Mon niveau", "My level"));
            edited = workshop.add(file, LevelFile::blank(name));
            page = Shelf::List(0);
        }
        Shelf::Copy(number) => {
            if let Some(level) = levels.get(number) {
                edited = workshop.duplicate(level);
            }
            page = Shelf::List(0);
        }
        Shelf::Back => match workshop.page {
            Shelf::List(_) => {
                next.set(AppState::MainMenu);
                return;
            }
            Shelf::AskDelete(i) => page = Shelf::Open(i),
            Shelf::Open(i) => page = Shelf::List(i / PAGE),
            _ => page = Shelf::List(0),
        },
        Shelf::Leave => {
            next.set(workshop.origin());
            return;
        }
        Shelf::Open(i)
        | Shelf::Edit(i)
        | Shelf::Play(i)
        | Shelf::Duplicate(i)
        | Shelf::Share(i)
        | Shelf::AskDelete(i)
        | Shelf::Delete(i) => {
            let Some(entry) = workshop.entries.get(i).cloned() else {
                return;
            };
            match shelf {
                Shelf::Edit(_) => edited = Some(i),
                Shelf::Play(_) => {
                    page = Shelf::Open(i);
                    focus = Some(shelf);
                    // Le probleme est deja ecrit sur la page.
                    if entry.level.problem().is_none() {
                        workshop.page = page;
                        workshop.focus = focus;
                        levels.custom = Some(entry.level);
                        levels.custom_start = None;
                        let from = AppState::MyLevels;
                        workshop.play(from, &mut commands, &mut game, &settings, &mut next);
                        return;
                    }
                }
                Shelf::Duplicate(_) => {
                    // La copie est la plus recente : en tete de la liste.
                    let copy = workshop.duplicate(&entry.level);
                    page = copy.map_or(Shelf::Open(i), |_| Shelf::List(0));
                    focus = copy.map(Shelf::Open);
                }
                Shelf::Share(_) => {
                    page = Shelf::Open(i);
                    focus = Some(shelf);
                    // Sinon, le probleme est deja ecrit sur la page.
                    if entry.level.problem().is_none() {
                        workshop.news = Some(match share::export(&entry.level) {
                            Ok(file) => {
                                let place = tr(
                                    "Prêt à envoyer ! Dans Téléchargements :",
                                    "Ready to send! In Downloads:",
                                );
                                format!("{place}\n{file}")
                            }
                            Err(error) => save_error(&error),
                        });
                    }
                }
                Shelf::Delete(_) => {
                    if let Err(error) = draft::delete(&entry.file) {
                        let text = tr("Impossible de supprimer :", "Could not delete:");
                        workshop.news = Some(format!("{text} {error}"));
                    }
                    page = Shelf::List(i / PAGE);
                }
                _ => {}
            }
        }
    }
    if let Some(i) = edited {
        workshop.page = Shelf::Open(i);
        let entry = workshop.entries[i].clone();
        levels.custom = Some(entry.level);
        desk.open(entry.file);
        next.set(AppState::Editor);
        return;
    }
    workshop.page = page;
    workshop.focus = focus;
    workshop.inside = true;
    // Le meme ecran, a nouveau : il change de page.
    next.set(AppState::MyLevels);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(file: &str, saved: u64) -> Entry {
        Entry {
            file: file.into(),
            level: LevelFile::blank(file.into()),
            saved: Some(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(saved)),
        }
    }

    #[test]
    fn long_lists_have_pages() {
        assert_eq!(turn(0, 0), (0..0, 0, 1));
        assert_eq!(turn(0, PAGE), (0..PAGE, 0, 1));
        assert_eq!(turn(0, PAGE + 1), (0..PAGE, 0, 2));
        assert_eq!(turn(1, PAGE + 1), (PAGE..PAGE + 1, 1, 2));
        // Le dernier de la page vient d'etre supprime.
        assert_eq!(turn(1, PAGE), (0..PAGE, 0, 1));
    }

    #[test]
    fn long_names_are_cut() {
        assert_eq!(shorten("Été", 27), "Été");
        assert!(shorten(&"é".repeat(80), 27).chars().count() <= 30);
        assert!(shorten(&"W".repeat(30), 27).chars().count() < 22);
        let usual = "Le grand château des nuages";
        assert_eq!(shorten(usual, 27), usual);
    }

    #[test]
    fn the_last_saved_comes_first_and_the_page_follows() {
        let mut workshop = Workshop::default();
        workshop.replace(vec![entry("a", 1), entry("b", 3), entry("c", 2)]);
        let files = |workshop: &Workshop| -> String {
            workshop.entries.iter().map(|e| e.file.as_str()).collect()
        };
        assert_eq!(files(&workshop), "bca");
        // On modifie "a" : il passe en tete, et sa page reste ouverte.
        workshop.page = Shelf::Open(2);
        workshop.focus = Some(Shelf::Open(1));
        workshop.replace(vec![entry("a", 9), entry("b", 3), entry("c", 2)]);
        assert_eq!(files(&workshop), "abc");
        assert_eq!(workshop.page, Shelf::Open(0));
        assert_eq!(workshop.focus, Some(Shelf::Open(2)));
        // Son fichier a disparu.
        workshop.replace(vec![entry("b", 3)]);
        assert_eq!(workshop.page, Shelf::List(0));
    }

    #[test]
    fn the_cross_moves_between_rows() {
        // Trois boutons, six niveaux, puis deux boutons.
        let rows = [3, 4, 2, 2];
        assert_eq!(step(&rows, 0, 1, 0), 1);
        assert_eq!(step(&rows, 2, 1, 0), 2);
        assert_eq!(step(&rows, 1, 0, 1), 4);
        assert_eq!(step(&rows, 6, 0, -1), 2);
        assert_eq!(step(&rows, 6, 0, 1), 8);
        assert_eq!(step(&rows, 8, 0, 1), 10);
        // En boucle.
        assert_eq!(step(&rows, 10, 0, 1), 1);
        assert_eq!(step(&rows, 0, 0, -1), 9);
        assert_eq!(step(&[], 0, 0, 1), 0);
    }

    #[test]
    fn pages_turn_both_ways() {
        let levels = Levels::load();
        let mut workshop = Workshop {
            page: Shelf::Originals(0),
            ..default()
        };
        workshop.leaf = content(&workshop, &levels).leaf;
        assert_eq!(workshop.turned(1), Some(Shelf::Originals(1)));
        assert_eq!(workshop.turned(-1), None);
        // La fleche se retourne pour la page d'avant.
        workshop.page = Shelf::Originals(1);
        assert_eq!(icon(Shelf::Originals(0), &workshop), (editor::NEXT, true));
        workshop.page = Shelf::List(0);
        assert_eq!(icon(Shelf::Originals(0), &workshop), (editor::COPY, false));
        workshop.page = Shelf::AskDelete(0);
        assert_eq!(icon(Shelf::Open(0), &workshop), (editor::CHECK, false));
        // Au bout, rien ne continue ; sinon, le meme sens.
        let turned = page_turn(Shelf::List(1), Shelf::List(0));
        assert_eq!(turned, Some(None));
        let turned = page_turn(Shelf::List(0), Shelf::List(1));
        assert_eq!(turned, Some(Some(Shelf::List(2))));
        assert_eq!(page_turn(Shelf::Open(0), Shelf::List(0)), None);
    }

    /// Chaque page a un bouton pour en sortir, et tient dans l'ecran.
    #[test]
    fn every_page_has_a_way_out() {
        let levels = Levels::load();
        let mut workshop = Workshop::default();
        for i in 0..20 {
            workshop.entries.push(entry("level_1.json", i));
            workshop.received.push(("Kitsu.kitsu".into(), None));
        }
        for page in [
            Shelf::List(0),
            Shelf::List(1),
            Shelf::Originals(1),
            Shelf::Received(1),
            Shelf::Open(0),
            Shelf::AskDelete(0),
        ] {
            workshop.page = page;
            let page = content(&workshop, &levels);
            let rows = page.rows();
            let mut buttons = rows.iter().flatten();
            assert!(buttons.any(|shelf| matches!(shelf, Shelf::Back | Shelf::Open(0))));
            assert!(rows.len() <= 6 && page.cards.len() <= PAGE);
            assert!(page.top.len().max(page.bottom.len()) <= 3);
        }
    }
}
