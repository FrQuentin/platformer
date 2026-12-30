//! Les ecrans : accueil, pause, victoire et defaite.

use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*, window::Monitor};

use crate::{
    achievements::{self, Feat},
    difficulty::{self, Difficulty},
    display::screen_size,
    editor::{self, icon_image},
    fade,
    game::{Game, Status},
    gamepad::Pad,
    graphics::Choice as _,
    home,
    lang::tr,
    lesson::Lesson,
    level::{CUSTOM, LESSON, LevelFile, Levels, SECRET, SECRETS},
    medal::{self, Medals},
    memoir,
    options::{Field, Page},
    players,
    save::Save,
    select::{Journey, current_level},
    settings::{Rebinding, Settings, Target, capture_key},
    shop::{self, Wardrobe},
    sound::Sfx,
    stats,
    story::{self, Chapter, Story},
    times::{BestTimes, LevelTime, format_time},
    ui::{BIG, MenuButton, UiArt, button, label},
    victory,
    workshop::{self, Shelf, Workshop},
};

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum AppState {
    /// Le logo et la barre de chargement (voir splash.rs).
    #[default]
    Splash,
    MainMenu,
    /// Le premier ecran du jeu, et la fin de la lecon (voir lesson.rs).
    Welcome,
    /// Qui joue ? (voir players.rs)
    Players,
    /// Le choix avant une nouvelle partie (voir difficulty.rs).
    Difficulty,
    LevelSelect,
    /// Jouer avec un ami (voir duo.rs).
    #[cfg(any(feature = "steam", test))]
    Duo,
    Shop,
    Achievements,
    /// Son autre onglet : les coupes des niveaux caches (voir cups.rs).
    Podium,
    Stats,
    /// Les niveaux du joueur (voir workshop.rs), et l'editeur.
    MyLevels,
    Editor,
    Playing,
    /// L'invite regarde et joue le niveau de l'hote (voir mirror.rs).
    #[cfg(any(feature = "steam", test))]
    Visiting,
    /// Les images de l'histoire et le generique (voir story.rs).
    Story,
    /// Fondu vers la carte, le niveau fini (voir transition.rs).
    Transition,
    Paused,
    /// Le carnet de souvenirs, ouvert depuis l'accueil ou la pause (voir
    /// memoir.rs).
    Memoir,
    Won,
    Lost,
    Settings,
}

/// Est-ce l'ecran de l'invite ?
pub fn is_visiting(state: Res<State<AppState>>) -> bool {
    state.is_visiting()
}

impl AppState {
    pub fn is_visiting(&self) -> bool {
        #[cfg(any(feature = "steam", test))]
        return *self == Self::Visiting;
        #[cfg(not(any(feature = "steam", test)))]
        false
    }
}

/// La souris survole le bouton de ce numero.
#[derive(Message)]
pub struct Hovered(pub usize);

/// L'ecran d'ou l'on a ouvert les reglages.
#[derive(Resource, Default)]
struct ReturnTo(AppState);

/// Ce que declenche un bouton.
#[derive(Message, Clone, Copy)]
pub enum Action {
    /// Fait choisir la difficulte.
    NewGame,
    /// Commence la lecon (voir lesson.rs).
    Learn,
    /// Raconte le debut de l'histoire, puis ouvre la carte devant le niveau 1.
    Begin(Difficulty),
    /// Ouvre la carte, devant le niveau sauvegarde.
    Continue,
    /// Un bouton de "Qui joue ?" (voir players/village.rs).
    Players(players::Choice),
    /// Un bouton de "A deux" (voir duo.rs).
    #[cfg(feature = "steam")]
    Duo(crate::duo::Choice),
    OpenLevels,
    StartLevel(usize),
    OpenShop,
    OpenAchievements,
    OpenPodium,
    OpenStats,
    OpenEditor,
    /// Un bouton de "Mes niveaux" (voir workshop.rs).
    Shelf(Shelf),
    /// Achete, met ou enleve l'article de cette case (voir shop.rs).
    Article(usize),
    /// Passe a la page suivante du carnet (voir stats.rs).
    NextLeaf,
    /// Ouvre le carnet de souvenirs, et tourne ses pages, en arriere (-1) ou en
    /// avant (1).
    OpenMemoir,
    Leaf(i8),
    /// Regarde de pres le succes choisi (voir achievements.rs).
    Trophy,
    /// Ouvre un onglet de la boutique.
    ShopTab(usize),
    /// Ferme la pause.
    Resume,
    /// Recommence le niveau en cours.
    Restart,
    Home,
    Quit,
    OpenSettings,
    Back,
    OpenPage(Page),
    /// Change un reglage, vers le bas (-1) ou le haut (1).
    Adjust(Field, i8),
    Rebind(Target),
    ResetSettings,
}

/// Bouton selectionne, et court delai avant de pouvoir valider au clavier
/// (pour ne pas passer l'ecran de victoire en sautant).
#[derive(Resource)]
pub struct Selection {
    pub index: usize,
    delay: Timer,
}

impl Selection {
    /// Le premier bouton, sans pouvoir le valider avant ce temps.
    pub fn after(delay: f32) -> Self {
        Self {
            index: 0,
            delay: Timer::from_seconds(delay, TimerMode::Once),
        }
    }

    pub fn at(index: usize) -> Self {
        Self {
            index,
            delay: Timer::from_seconds(0.0, TimerMode::Once),
        }
    }
}

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .init_resource::<UiArt>()
            .insert_resource(Selection::at(0))
            .add_message::<Action>()
            .add_message::<Hovered>()
            .init_resource::<ReturnTo>()
            .add_systems(
                Update,
                (
                    open_pause.run_if(in_state(AppState::Playing)),
                    // Une seule fois : l'ecran met un instant a changer.
                    check_end
                        .run_if(in_state(AppState::Playing))
                        .run_if(not(fade::is_leaving)),
                    (capture_key, menu_navigation, highlight, apply_action)
                        .chain()
                        .run_if(not(in_state(AppState::Playing))),
                ),
            );
    }
}

pub const BUTTON: Vec2 = Vec2::new(320.0, 52.0);

/// Ajoute un bouton, cliquable et survolable a la souris.
pub fn add_sized_button<'a>(
    panel: &'a mut ChildSpawnerCommands,
    art: &UiArt,
    index: usize,
    text: &str,
    action: Action,
    size: Vec2,
) -> EntityCommands<'a> {
    let mut entity = add_bare_button(panel, art, index, action, size);
    entity.with_child(label(text, BIG, Color::srgb(0.14, 0.10, 0.16)));
    entity
}

/// Un bouton vide, cliquable et survolable : a remplir.
pub fn add_bare_button<'a>(
    panel: &'a mut ChildSpawnerCommands,
    art: &UiArt,
    index: usize,
    action: Action,
    size: Vec2,
) -> EntityCommands<'a> {
    let mut entity = panel.spawn(button(art, index, action, size));
    entity
        .observe(
            move |_: On<PointerOver>, mut hovered: MessageWriter<Hovered>| {
                hovered.write(Hovered(index));
            },
        )
        .observe(
            move |_: On<PointerClick>, mut actions: MessageWriter<Action>| {
                actions.write(action);
            },
        );
    entity
}

/// Le bouton qui ramene a l'accueil.
pub fn add_back(panel: &mut ChildSpawnerCommands, art: &UiArt, index: usize, size: Vec2) {
    let text = tr("Retour", "Back");
    let mut button = add_sized_button(panel, art, index, text, Action::Home, size);
    add_image(&mut button, icon_image(art, editor::BACK, 24.0));
}

/// Une image dans un bouton : a gauche, pour qu'elles soient toutes alignees.
pub fn add_image(button: &mut EntityCommands, image: impl Bundle) {
    let place = Node {
        position_type: PositionType::Absolute,
        left: Val::Px(16.0),
        ..default()
    };
    button.with_children(|button| {
        button.spawn(place).with_children(|place| {
            place.spawn(image);
        });
    });
}

/// Un bouton d'un menu de la partie : son texte, son action et son icone.
pub type Choice = (&'static str, Action, usize);

pub fn add_choices(panel: &mut ChildSpawnerCommands, art: &UiArt, choices: &[Choice]) {
    for (index, &(text, action, icon)) in choices.iter().enumerate() {
        let size = Vec2::new(360.0, 52.0);
        let mut button = add_sized_button(panel, art, index, text, action, size);
        add_image(&mut button, icon_image(art, icon, 24.0));
    }
}

pub fn retry_button() -> Choice {
    (
        tr("Réessayer", "Try again"),
        Action::Restart,
        editor::RESTART,
    )
}

pub fn home_button() -> Choice {
    (
        tr("Menu principal", "Main menu"),
        Action::Home,
        editor::HOUSE,
    )
}

/// Le bouton qui quitte la partie : un niveau du joueur ramene d'ou il a ete
/// lance.
pub fn exit_button(game: &Game, workshop: &Workshop) -> Choice {
    if game.level == LESSON {
        let text = tr("Passer la leçon", "Skip the lesson");
        return (text, Action::Home, editor::FAST);
    }
    if game.level != CUSTOM {
        return home_button();
    }
    let text = if workshop.is_testing() {
        tr("Retour à l'éditeur", "Back to editor")
    } else {
        tr("Mes niveaux", "My levels")
    };
    (text, Action::Shelf(Shelf::Leave), editor::BRUSH)
}

fn open_pause(
    keys: Res<ButtonInput<KeyCode>>,
    pad: Res<Pad>,
    game: Res<Game>,
    mut next: ResMut<NextState<AppState>>,
) {
    // Pas pendant la scene de fin : elle est courte, et le niveau est gagne.
    let playing = game.status == Status::Playing;
    if playing && (keys.just_pressed(KeyCode::Escape) || pad.pause) {
        next.set(AppState::Paused);
    }
}

#[allow(clippy::too_many_arguments)]
fn check_end(
    game: Res<Game>,
    levels: Res<Levels>,
    mut time: ResMut<LevelTime>,
    mut best: ResMut<BestTimes>,
    mut medals: ResMut<Medals>,
    mut wardrobe: ResMut<Wardrobe>,
    mut story: ResMut<Story>,
    mut feats: MessageWriter<Feat>,
    mut workshop: ResMut<Workshop>,
    mut next: ResMut<NextState<AppState>>,
) {
    // Sa fin est dans lesson.rs, et on n'y perd pas.
    if game.level == LESSON {
        return;
    }
    if game.level == CUSTOM {
        // Rien a gagner, rien a enregistrer.
        match game.status {
            Status::Won => {
                let time = format_time(time.tenths());
                let mut news = tr(
                    format!("Niveau fini en {time} !"),
                    format!("Level finished in {time}!"),
                );
                if !game.debugged {
                    for opened in workshop.finish(game.medals) {
                        news = format!("{news}\n{opened}");
                    }
                }
                workshop.news = Some(news);
                next.set(workshop.origin());
            }
            Status::Lost => next.set(AppState::Lost),
            Status::Playing | Status::Finale => {}
        }
        return;
    }
    if game.status == Status::Won {
        let last = levels.is_last(game.level);
        let mut found = false;
        let total = levels.get(game.level).map(LevelFile::total_coins);
        feats.write(Feat::Finish {
            level: game.level,
            hard: game.difficulty == Difficulty::Hard,
            coins: game.level_coins(),
            unhurt: game.unhurt,
            complete: total.is_some_and(|total| game.found_coins() >= total),
        });
        time.record = false;
        if !game.debugged {
            wardrobe.earn(game.level_coins());
            // Au ralenti, le niveau est fini mais le temps ne compte pas.
            time.record = if time.slowed {
                best.finish(game.level);
                false
            } else {
                best.improve(game.level, time.tenths())
            };
            if medals.keep(game.level, game.medals) {
                medals.store();
                found = game.level < SECRET;
            }
        }
        if time.record || time.slowed && !game.debugged {
            best.store();
        }
        // La fin secrete : des la derniere grosse piece trouvee, puis a chaque
        // fin du jeu.
        let king = medals.total() >= medal::ALL && (found || last);
        let boss = levels.get(game.level).and_then(LevelFile::boss);
        let then = if last {
            AppState::Won
        } else {
            AppState::LevelSelect
        };
        // Le monde secret a sa propre histoire, a la fin.
        let chapters = match game.level.checked_sub(SECRET) {
            Some(SECRETS) => vec![Chapter::Guardian],
            Some(_) => vec![],
            None => story::after_level(boss, last, king),
        };
        story.tell(chapters, then);
    }
    match game.status {
        Status::Won => {
            // Partie terminee : il n'y a plus rien a continuer.
            let last = levels.is_last(game.level);
            if last && !game.free && !game.debugged {
                Save::delete();
            }
            next.set(AppState::Transition);
        }
        Status::Lost => next.set(AppState::Lost),
        Status::Playing | Status::Finale => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn menu_navigation(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    rebinding: Res<Rebinding>,
    pad: Res<Pad>,
    buttons: Query<&MenuButton>,
    (tab, table): (Res<shop::Tab>, Res<players::Table>),
    page: Res<Page>,
    workshop: Res<Workshop>,
    (mut leaf, mut memoir): (ResMut<stats::Leaf>, ResMut<memoir::Open>),
    (mut hovered, motion): (MessageReader<Hovered>, Res<AccumulatedMouseMotion>),
    mut selection: ResMut<Selection>,
    mut actions: MessageWriter<Action>,
    mut sfx: MessageWriter<Sfx>,
) {
    selection.delay.tick(time.delta());
    let mut before = selection.index;
    if let Some(Hovered(index)) = hovered.read().last() {
        selection.index = *index;
        // Un bouton arrive tout seul sous la souris : pas de bruit.
        if motion.delta == Vec2::ZERO {
            before = *index;
        }
    }
    // En attente d'une nouvelle touche : le clavier ne pilote plus le menu.
    if rebinding.target.is_some() || rebinding.just_finished {
        return;
    }

    // La carte des niveaux a ses propres touches (voir select.rs). La souris n'y
    // survole qu'un bouton : Retour.
    if *state.get() == AppState::LevelSelect {
        if selection.index != before && selection.index == 0 {
            sfx.write(Sfx::Select);
        }
        return;
    }

    let count = buttons.iter().count();
    if count == 0 {
        return;
    }
    // KeyW = Z et KeyA = Q en AZERTY.
    // Le joueur ecrit son prenom : le clavier fait des lettres, pas des pas.
    let typing = *state.get() == AppState::Players && table.is_typing();
    let pressed = |pair: [KeyCode; 2]| i32::from(!typing && keys.any_just_pressed(pair));
    let down =
        pressed([KeyCode::ArrowDown, KeyCode::KeyS]) - pressed([KeyCode::ArrowUp, KeyCode::KeyW]);
    let right = pressed([KeyCode::ArrowRight, KeyCode::KeyD])
        - pressed([KeyCode::ArrowLeft, KeyCode::KeyA]);
    // Clavier et manette ensemble ne font qu'un pas.
    let down = (down + pad.step.y).signum();
    let right = (right + pad.step.x).signum();
    // Tab, Maj + Tab, ou L1 et R1 : l'onglet d'a cote.
    let back = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let next = i32::from(keys.just_pressed(KeyCode::Tab)) * if back { -1 } else { 1 };
    let turn = (next + pad.turn).signum();
    if *state.get() == AppState::Settings && turn != 0 {
        actions.write(Action::OpenPage(page.turned(turn as i8)));
        return;
    }
    if *state.get() == AppState::MyLevels
        && let Some(page) = workshop.turned(turn).filter(|_| turn != 0)
    {
        // Pas sur le bouton du bas : on arrive sur les niveaux.
        selection.index = 0;
        actions.write(Action::Shelf(page));
        return;
    }
    // Deux onglets : l'un mene toujours a l'autre.
    let other = match state.get() {
        AppState::Achievements => Some(Action::OpenPodium),
        AppState::Podium => Some(Action::OpenAchievements),
        _ => None,
    };
    if let Some(other) = other.filter(|_| turn != 0) {
        actions.write(other);
        return;
    }
    let pages = (leaf.0, *memoir);
    if *state.get() == AppState::Shop {
        let (index, open) = shop::navigate(selection.index, tab.0, right, down, turn);
        selection.index = index;
        if open != tab.0 {
            actions.write(Action::ShopTab(open));
            // Il a deja son clic.
            before = index;
        }
    } else if *state.get() == AppState::Stats {
        selection.index = stats::turn_pages(selection.index, &mut leaf, right, down, turn);
    } else if *state.get() == AppState::Memoir {
        selection.index = memoir::navigate(selection.index, &mut memoir, right, down, turn);
    } else if *state.get() == AppState::Paused && count == crate::pause::CHOICES {
        selection.index = workshop::step(&crate::pause::ROWS, selection.index, right, down);
    } else if *state.get() == AppState::Achievements {
        selection.index = achievements::step(selection.index, right, down);
    } else if *state.get() == AppState::MyLevels {
        selection.index = workshop.step(selection.index, right, down);
    } else if *state.get() == AppState::Difficulty {
        selection.index = workshop::step(&difficulty::ROWS, selection.index, right, down);
    } else if *state.get() == AppState::Players {
        selection.index = table.step(selection.index, right, down);
    } else if *state.get() == AppState::Won {
        selection.index = workshop::step(&victory::ROWS, selection.index, right, down);
    } else if *state.get() == AppState::MainMenu {
        selection.index = home::step(selection.index, count, right, down);
    } else if down != 0 {
        selection.index = (selection.index + count).saturating_add_signed(down as isize) % count;
    }
    // Une page qui tourne a deja son bruit.
    if selection.index != before && (leaf.0, *memoir) == pages {
        sfx.write(Sfx::Select);
    }
    let selected = buttons.iter().find(|b| b.index == selection.index);

    // Gauche / droite changent le reglage selectionne.
    if let Some(Action::Adjust(field, _)) = selected.map(|b| b.action)
        && right != 0
    {
        actions.write(Action::Adjust(field, right as i8));
    }

    // Start referme la pause qu'il a ouverte.
    // Si Start a ete remplace par le bouton qui valide, il valide.
    let unpause =
        pad.pause && !pad.confirm && pad.step == IVec2::ZERO && *state.get() == AppState::Paused;
    if keys.just_pressed(KeyCode::Escape) || pad.back || unpause {
        match state.get() {
            AppState::Paused => {
                actions.write(Action::Resume);
            }
            AppState::Settings | AppState::Memoir => {
                actions.write(Action::Back);
            }
            AppState::MyLevels => {
                actions.write(Action::Shelf(Shelf::Back));
            }
            AppState::Players => {
                actions.write(Action::Players(players::Choice::Back));
            }
            #[cfg(any(feature = "steam", test))]
            AppState::Duo => {
                actions.write(Action::Home);
            }
            AppState::Shop
            | AppState::Achievements
            | AppState::Podium
            | AppState::Stats
            | AppState::Difficulty
            | AppState::Welcome => {
                actions.write(Action::Home);
            }
            _ => {}
        }
    } else if selection.delay.is_finished()
        && (!typing && keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]) || pad.confirm)
    {
        if let Some(button) = selected {
            actions.write(button.action);
        }
    }
}

fn highlight(
    art: Res<UiArt>,
    selection: Res<Selection>,
    mut buttons: Query<(&MenuButton, &mut ImageNode)>,
) {
    for (button, mut image) in &mut buttons {
        image.image = if button.index == selection.index {
            art.button_selected.clone()
        } else {
            art.button.clone()
        };
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_action(
    mut commands: Commands,
    mut actions: MessageReader<Action>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
    mut return_to: ResMut<ReturnTo>,
    mut settings: ResMut<Settings>,
    mut rebinding: ResMut<Rebinding>,
    mut game: ResMut<Game>,
    (mut journey, mut story): (ResMut<Journey>, ResMut<Story>),
    mut exit: MessageWriter<AppExit>,
    (levels, best): (Res<Levels>, Res<BestTimes>),
    mut page: ResMut<Page>,
    monitors: Query<&Monitor>,
) {
    // Une seule action par image, meme si plusieurs arrivent.
    let Some(&action) = actions.read().last() else {
        return;
    };
    let starts_level = match action {
        Action::StartLevel(number) => {
            let new = if number == 1 && journey.fresh {
                journey.fresh = false;
                Game::default()
            } else {
                Game::from_map(number, Save::load(&levels).as_ref(), best.is_finished(1))
            };
            *game = new.on(settings.difficulty);
            true
        }
        Action::Learn => {
            *game = Game::at_level(LESSON, 0).on(settings.difficulty);
            commands.insert_resource(Lesson::default());
            true
        }
        Action::Restart => {
            commands.insert_resource(Lesson::default());
            game.restart_level(settings.difficulty);
            true
        }
        _ => false,
    };
    if starts_level {
        fade::start_level(&mut commands, &mut next);
    }
    match action {
        // Deja faites ci-dessus.
        Action::StartLevel(_) | Action::Restart | Action::Learn => {}
        // L'histoire commence, puis la carte, devant le premier niveau.
        Action::NewGame => next.set(AppState::Difficulty),
        Action::Begin(difficulty) => {
            settings.difficulty = difficulty;
            journey.fresh = true;
            journey.wait_at(1);
            story.tell([Chapter::Intro], AppState::LevelSelect);
            next.set(AppState::Story);
        }
        // Sur la carte, devant le niveau ou la partie en est.
        Action::Continue => {
            let save = Save::load(&levels);
            if let Some(level) = current_level(&levels, &best, save.as_ref()) {
                journey.wait_at(level);
            }
            journey.fresh = false;
            next.set(AppState::LevelSelect);
        }
        Action::Resume => next.set(AppState::Playing),
        Action::Players(players::Choice::Open) => next.set(AppState::Players),
        #[cfg(feature = "steam")]
        Action::Duo(crate::duo::Choice::Open) => next.set(AppState::Duo),
        #[cfg(feature = "steam")]
        Action::Duo(_) => {}
        // Voir shop.rs, workshop.rs et players/village.rs.
        Action::Article(_)
        | Action::Trophy
        | Action::NextLeaf
        | Action::Leaf(_)
        | Action::ShopTab(_)
        | Action::Shelf(_)
        | Action::Players(_) => {}
        Action::OpenEditor => next.set(AppState::MyLevels),
        Action::OpenAchievements => next.set(AppState::Achievements),
        Action::OpenPodium => next.set(AppState::Podium),
        Action::OpenStats => next.set(AppState::Stats),
        Action::OpenShop => next.set(AppState::Shop),
        Action::OpenLevels => {
            journey.fresh = false;
            next.set(AppState::LevelSelect);
        }
        // De la carte secrete, on revient d'abord sur la grande carte.
        Action::Home if *state.get() == AppState::LevelSelect && journey.leaves_secret() => {}
        Action::Home => next.set(AppState::MainMenu),
        Action::Quit => {
            exit.write(AppExit::Success);
        }
        Action::OpenSettings => {
            *page = Page::default();
            return_to.0 = state.get().clone();
            next.set(AppState::Settings);
        }
        Action::OpenMemoir => {
            return_to.0 = state.get().clone();
            next.set(AppState::Memoir);
        }
        Action::OpenPage(target) => {
            *page = target;
            rebinding.target = None;
        }
        Action::Back => next.set(return_to.0.clone()),
        Action::Adjust(field, step) => settings.adjust(field, step, screen_size(&monitors)),
        Action::Rebind(target) => rebinding.target = Some(target),
        Action::ResetSettings => {
            settings.reset();
            rebinding.target = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    /// Quatre boutons, en pause. Combien de bruits, et le bouton choisi.
    fn moves(prepare: impl Fn(&mut World)) -> (usize, usize) {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<ButtonInput<KeyCode>>();
        world.init_resource::<AccumulatedMouseMotion>();
        world.init_resource::<Rebinding>();
        world.init_resource::<Pad>();
        world.init_resource::<shop::Tab>();
        world.init_resource::<players::Table>();
        world.init_resource::<Page>();
        world.init_resource::<Workshop>();
        world.init_resource::<stats::Leaf>();
        world.init_resource::<memoir::Open>();
        world.init_resource::<Messages<Hovered>>();
        world.init_resource::<Messages<Action>>();
        world.init_resource::<Messages<Sfx>>();
        world.insert_resource(State::new(AppState::Paused));
        world.insert_resource(Selection::at(0));
        for index in 0..4 {
            let action = Action::Resume;
            world.spawn(MenuButton { index, action });
        }
        prepare(&mut world);
        world.run_system_once(menu_navigation).unwrap();
        let sounds = world.resource::<Messages<Sfx>>().len();
        (sounds, world.resource::<Selection>().index)
    }

    #[test]
    fn changing_buttons_makes_one_sound() {
        let hover = |world: &mut World, index: usize| {
            world.write_message(Hovered(index));
        };
        let push = |world: &mut World| {
            world.resource_mut::<AccumulatedMouseMotion>().delta = Vec2::X;
        };
        assert_eq!(moves(|_| {}), (0, 0));
        let down = |world: &mut World| {
            let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::ArrowDown);
        };
        assert_eq!(moves(down), (1, 1));
        let stick = |world: &mut World| world.resource_mut::<Pad>().step = IVec2::Y;
        assert_eq!(moves(stick), (1, 1));
        assert_eq!(moves(|world| (push(world), hover(world, 2)).1), (1, 2));
        // Deja choisi.
        assert_eq!(moves(|world| (push(world), hover(world, 0)).1), (0, 0));
        // La souris n'a pas bouge : c'est le bouton qui est venu.
        assert_eq!(moves(|world| hover(world, 2)), (0, 2));
    }
}
