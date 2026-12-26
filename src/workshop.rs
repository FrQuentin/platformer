//! "Mes niveaux" : la liste des niveaux du joueur, et ce qu'on en fait.

use std::path::{Path, PathBuf};

use bevy::{prelude::*, window::FileDragAndDrop};

use crate::{
    draft::{self, Entry},
    editor::Desk,
    game::Game,
    lang::tr,
    level::{CUSTOM, LevelFile, Levels, spawn_level},
    menu::{Action, AppState, add_sized_button, spawn_screen},
    settings::Settings,
    share,
    ui::{MEDIUM, UiArt, label},
};

/// Les niveaux par page.
const PAGE: usize = 4;
const ROW: Vec2 = Vec2::new(600.0, 44.0);
/// Les noms plus longs sont coupes.
const LONGEST: usize = 34;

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
    /// Les fichiers recus.
    received: Vec<PathBuf>,
    page: Shelf,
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
        self.entries.push(Entry { file, level });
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
        self.received = share::found().unwrap_or_else(|error| {
            let text = tr(
                "Le jeu ne peut pas lire le dossier Téléchargements :",
                "The game can't read the Downloads folder:",
            );
            self.news = Some(format!("{text} {error}"));
            Vec::new()
        });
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
            .add_systems(
                OnEnter(AppState::MyLevels),
                (read_files, spawn_page).chain(),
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
    workshop.entries = entries;
    // Un fichier a pu disparaitre entre-temps.
    let count = workshop.entries.len();
    if let Shelf::Open(i) | Shelf::AskDelete(i) = workshop.page
        && i >= count
    {
        workshop.page = Shelf::List(0);
    }
}

fn shorten(name: &str) -> String {
    if name.chars().count() <= LONGEST {
        return name.into();
    }
    let start: String = name.chars().take(LONGEST - 1).collect();
    format!("{}...", start.trim_end())
}

/// Les places d'une page, et la page suivante s'il y en a plusieurs.
fn turn(page: usize, count: usize) -> (std::ops::Range<usize>, Option<(usize, usize)>) {
    let pages = count.div_ceil(PAGE).max(1);
    let page = page.min(pages - 1);
    let first = page * PAGE;
    let places = first..(first + PAGE).min(count);
    (places, (pages > 1).then_some(((page + 1) % pages, pages)))
}

/// Les phrases et les boutons de la page.
fn content(workshop: &Workshop, levels: &Levels) -> (Vec<String>, Vec<(String, Shelf)>) {
    let mut lines = Vec::new();
    let mut buttons = Vec::new();
    let button = |french: &str, english: &str, shelf| (tr(french, english).to_string(), shelf);
    let following = |next: Option<(usize, usize)>, page: fn(usize) -> Shelf| {
        next.map(|(next, pages)| {
            let shown = (next + pages - 1) % pages + 1;
            let text = tr("Page suivante", "Next page");
            (format!("{text} ({shown} / {pages})"), page(next))
        })
    };
    match workshop.page {
        Shelf::Originals(page) => {
            lines.push(tr("Quel niveau copier ?", "Which level to copy?").into());
            let names: Vec<_> = levels.names().collect();
            let (places, next) = turn(page, names.len());
            for &(number, name) in &names[places] {
                buttons.push((shorten(&format!("{number}. {name}")), Shelf::Copy(number)));
            }
            buttons.extend(following(next, Shelf::Originals));
        }
        Shelf::Received(page) => {
            lines.push(tr(
                "Les fichiers .kitsu du dossier Téléchargements".into(),
                "The .kitsu files in your Downloads folder".into(),
            ));
            if workshop.received.is_empty() {
                lines.push(tr("Il n'y en a pas encore".into(), "None yet".into()));
            }
            let (places, next) = turn(page, workshop.received.len());
            for i in places {
                let name = workshop.received[i].file_stem().unwrap_or_default();
                buttons.push((shorten(&name.to_string_lossy()), Shelf::Import(i)));
            }
            buttons.extend(following(next, Shelf::Received));
        }
        Shelf::Open(i) => {
            let level = &workshop.entries[i].level;
            lines.push(shorten(level.name()));
            // On peut toujours le modifier, mais pas le jouer.
            lines.extend(level.problem());
            buttons.push(button("Modifier", "Edit", Shelf::Edit(i)));
            buttons.push(button("Jouer", "Play", Shelf::Play(i)));
            buttons.push(button("Partager", "Share", Shelf::Share(i)));
            buttons.push(button("Dupliquer", "Duplicate", Shelf::Duplicate(i)));
            buttons.push(button("Supprimer", "Delete", Shelf::AskDelete(i)));
        }
        Shelf::AskDelete(i) => {
            let name = shorten(workshop.entries[i].level.name());
            lines.push(tr(
                format!("Supprimer « {name} » pour toujours ?"),
                format!("Delete \"{name}\" forever?"),
            ));
            buttons.push(button("Non, le garder", "No, keep it", Shelf::Open(i)));
            buttons.push(button("Oui, supprimer", "Yes, delete", Shelf::Delete(i)));
            return (lines, buttons);
        }
        page => {
            let page = if let Shelf::List(page) = page {
                page
            } else {
                0
            };
            buttons.push(button("Nouveau niveau", "New level", Shelf::New));
            let copy = Shelf::Originals(0);
            buttons.push(button("Copier un niveau du jeu", "Copy a game level", copy));
            let import = Shelf::Received(0);
            buttons.push(button("Importer un niveau", "Import a level", import));
            let (places, next) = turn(page, workshop.entries.len());
            for i in places {
                let name = shorten(workshop.entries[i].level.name());
                buttons.push((name, Shelf::Open(i)));
            }
            buttons.extend(following(next, Shelf::List));
        }
    }
    buttons.push(button("Retour", "Back", Shelf::Back));
    (lines, buttons)
}

fn spawn_page(
    mut commands: Commands,
    art: Res<UiArt>,
    levels: Res<Levels>,
    mut workshop: ResMut<Workshop>,
) {
    let (lines, buttons) = content(&workshop, &levels);
    let news = workshop.news.take();
    let title = art.title_editor.image();
    spawn_screen(&mut commands, &art, AppState::MyLevels, title, |panel| {
        for line in lines {
            panel.spawn(label(&line, MEDIUM, Color::WHITE));
        }
        if let Some(news) = news {
            panel.spawn(label(&news, MEDIUM, Color::srgb(1.0, 0.80, 0.16)));
        }
        panel
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|list| {
                for (index, (text, shelf)) in buttons.iter().enumerate() {
                    add_sized_button(list, &art, index, text, Action::Shelf(*shelf), ROW);
                }
            });
    });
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
    mut next: ResMut<NextState<AppState>>,
) {
    let Some(&Action::Shelf(shelf)) = actions.read().last() else {
        return;
    };
    // Sauf exception, on reste ici, sur une autre page.
    let mut page = shelf;
    let mut edited = None;
    match shelf {
        Shelf::List(_) | Shelf::Originals(_) => {}
        Shelf::Received(_) => workshop.look_for_levels(),
        Shelf::Import(i) => {
            if let Some(path) = workshop.received.get(i).cloned() {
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
                    // Le probleme est deja ecrit sur la page.
                    if entry.level.problem().is_none() {
                        workshop.page = page;
                        levels.custom = Some(entry.level);
                        levels.custom_start = None;
                        let from = AppState::MyLevels;
                        workshop.play(from, &mut commands, &mut game, &settings, &mut next);
                        return;
                    }
                }
                Shelf::Duplicate(_) => {
                    page = workshop
                        .duplicate(&entry.level)
                        .map_or(Shelf::Open(i), |_| {
                            Shelf::List((workshop.entries.len() - 1) / PAGE)
                        });
                }
                Shelf::Share(_) => {
                    page = Shelf::Open(i);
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
    // Le meme ecran, a nouveau : il change de page.
    next.set(AppState::MyLevels);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lists_have_pages() {
        assert_eq!(turn(0, 0), (0..0, None));
        assert_eq!(turn(0, PAGE), (0..PAGE, None));
        assert_eq!(turn(0, PAGE + 1), (0..PAGE, Some((1, 2))));
        assert_eq!(turn(1, PAGE + 1), (PAGE..PAGE + 1, Some((0, 2))));
        // Le dernier de la page vient d'etre supprime.
        assert_eq!(turn(1, PAGE), (0..PAGE, None));
    }

    #[test]
    fn long_names_are_cut() {
        assert_eq!(shorten("Été"), "Été");
        assert!(shorten(&"é".repeat(80)).chars().count() < 40);
    }

    /// Chaque page a un bouton pour en sortir.
    #[test]
    fn every_page_has_a_way_out() {
        let levels = Levels::load();
        let mut workshop = Workshop::default();
        let level = LevelFile::blank("Essai".into());
        let file = "level_1.json".to_string();
        for _ in 0..9 {
            workshop.entries.push(Entry {
                file: file.clone(),
                level: level.clone(),
            });
            workshop.received.push("Kitsu.kitsu".into());
        }
        for page in [
            Shelf::List(0),
            Shelf::Originals(2),
            Shelf::Received(1),
            Shelf::Open(0),
            Shelf::AskDelete(0),
        ] {
            workshop.page = page;
            let (_, buttons) = content(&workshop, &levels);
            assert!(
                buttons
                    .iter()
                    .any(|(_, shelf)| matches!(shelf, Shelf::Back | Shelf::Open(0))),
                "{page:?}"
            );
            // Tout tient dans l'ecran.
            assert!(buttons.len() <= 9, "{page:?}");
        }
    }
}
