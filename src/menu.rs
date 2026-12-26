//! Les ecrans : accueil, pause, victoire et defaite.

use bevy::{
    prelude::*,
    ui_widgets::{ControlOrientation, ScrollArea, Scrollbar, ScrollbarThumb},
    window::Monitor,
};

use crate::{
    achievements::Feat,
    difficulty::Difficulty,
    display::screen_size,
    editor::{self, icon_image},
    game::{Game, Status},
    gamepad::{Pad, ShownWithPad, spawn_pad_bar},
    graphics::Choice as _,
    hud::spawn_time,
    lang::tr,
    level::{CUSTOM, LevelFile, Levels, spawn_level},
    medal::{self, Medals, PER_LEVEL},
    options::{Field, Page},
    save::Save,
    select::Journey,
    settings::{Rebinding, Settings, Target, capture_key},
    shop::{self, Wardrobe},
    story::{self, Chapter, Story},
    times::{BestTimes, LevelTime, format_time},
    title::Floating,
    ui::{BIG, MEDIUM, MenuButton, SMALL, UiArt, button, framed, label},
    workshop::{Shelf, Workshop},
};

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum AppState {
    /// Le logo et la barre de chargement (voir splash.rs).
    #[default]
    Splash,
    MainMenu,
    /// Le choix avant une nouvelle partie (voir difficulty.rs).
    Difficulty,
    LevelSelect,
    Shop,
    Achievements,
    Stats,
    /// Les niveaux du joueur (voir workshop.rs), et l'editeur.
    MyLevels,
    Editor,
    Playing,
    /// Les images de l'histoire et le generique (voir story.rs).
    Story,
    /// Fondu vers la carte, le niveau fini (voir transition.rs).
    Transition,
    Paused,
    Won,
    Lost,
    Settings,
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
    /// Raconte le debut de l'histoire, puis ouvre la carte devant le niveau 1.
    Begin(Difficulty),
    /// Ouvre la carte, devant le niveau sauvegarde.
    Continue,
    OpenLevels,
    StartLevel(usize),
    OpenShop,
    OpenAchievements,
    OpenStats,
    OpenEditor,
    /// Un bouton de "Mes niveaux" (voir workshop.rs).
    Shelf(Shelf),
    /// Achete, met ou enleve l'article de cette case (voir shop.rs).
    Article(usize),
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
            .add_systems(OnEnter(AppState::MainMenu), spawn_main_menu)
            .add_systems(OnEnter(AppState::Paused), spawn_pause_menu)
            .add_systems(OnEnter(AppState::Won), spawn_won_menu)
            .add_systems(OnEnter(AppState::Lost), spawn_lost_menu)
            .add_systems(
                Update,
                (
                    open_pause.run_if(in_state(AppState::Playing)),
                    check_end.run_if(in_state(AppState::Playing)),
                    (capture_key, menu_navigation, highlight, apply_action)
                        .chain()
                        .run_if(not(in_state(AppState::Playing))),
                ),
            );
    }
}

/// Fond assombri + panneau central, detruits en quittant `state`.
/// `content` ajoute le contenu du panneau.
pub fn spawn_screen(
    commands: &mut Commands,
    art: &UiArt,
    state: AppState,
    title: &Handle<Image>,
    content: impl FnOnce(&mut ChildSpawnerCommands),
) -> Entity {
    // Apres une victoire ou une defaite, on attend un instant.
    let delay = match state {
        AppState::Won | AppState::Lost => 0.6,
        _ => 0.0,
    };
    commands.insert_resource(Selection {
        index: 0,
        delay: Timer::from_seconds(delay, TimerMode::Once),
    });

    commands
        .spawn((
            DespawnOnExit(state.clone()),
            GlobalZIndex(1),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.05, 0.12, 0.6)),
        ))
        .with_children(|screen| {
            // Bevy dessine l'image a l'interieur du padding : le cadre et le
            // padding doivent donc etre sur deux noeuds differents.
            screen
                .spawn((
                    framed(art.panel.clone()),
                    Node {
                        min_width: Val::Px(560.0),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                ))
                .with_children(|frame| {
                    frame
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(20.0),
                            // En bas, la place du rappel des boutons.
                            padding: UiRect::new(
                                Val::Px(64.0),
                                Val::Px(64.0),
                                Val::Px(40.0),
                                Val::Px(56.0),
                            ),
                            ..default()
                        })
                        .with_children(|panel| {
                            panel.spawn(ImageNode::new(title.clone()));
                            content(panel);
                        });
                    // Apres une victoire ou une defaite, on ne peut pas revenir.
                    let back = !matches!(state, AppState::Won | AppState::Lost);
                    spawn_pad_bar(frame, art, back, Color::NONE);
                });
        })
        .id()
}

/// Ajoute un bouton, cliquable et survolable a la souris.
pub fn add_button<'a>(
    panel: &'a mut ChildSpawnerCommands,
    art: &UiArt,
    index: usize,
    text: &str,
    action: Action,
) -> EntityCommands<'a> {
    add_sized_button(panel, art, index, text, action, BUTTON)
}

pub const BUTTON: Vec2 = Vec2::new(320.0, 52.0);
/// Plus bas que les autres : il y en a neuf a l'accueil.
const HOME_BUTTON: Vec2 = Vec2::new(380.0, 42.0);

pub fn add_sized_button<'a>(
    panel: &'a mut ChildSpawnerCommands,
    art: &UiArt,
    index: usize,
    text: &str,
    action: Action,
    size: Vec2,
) -> EntityCommands<'a> {
    let mut entity = panel.spawn((
        button(art, index, action, size),
        children![label(text, BIG, Color::srgb(0.14, 0.10, 0.16))],
    ));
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

/// Taille du titre de l'accueil : 32 x 12 pixels, agrandis 12 fois.
const TITLE_SIZE: Vec2 = Vec2::new(384.0, 144.0);

/// Le sous-titre, accroche sous le titre pour flotter avec lui.
fn subtitle(worlds: usize) -> impl Bundle {
    let text = tr(
        format!("et les {worlds} mondes"),
        format!("and the {worlds} Worlds"),
    );
    (
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(100.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(2.0)),
            ..default()
        },
        // La couleur du contour du titre : lisible meme devant un nuage.
        BackgroundColor(Color::srgb_u8(35, 25, 40)),
        children![label(&text, MEDIUM, Color::srgb_u8(255, 245, 170))],
    )
}

/// L'accueil : pas de panneau, le titre et les boutons sont poses sur le decor.
fn spawn_main_menu(
    mut commands: Commands,
    art: Res<UiArt>,
    levels: Res<Levels>,
    best: Res<BestTimes>,
) {
    let save = Save::load(&levels);
    commands.insert_resource(Selection::at(0));
    commands
        .spawn((
            DespawnOnExit(AppState::MainMenu),
            GlobalZIndex(1),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(8.0),
                // La place du sol, en bas.
                padding: UiRect::bottom(Val::Percent(8.0)),
                ..default()
            },
        ))
        .with_children(|screen| {
            screen.spawn((
                Floating,
                ImageNode::new(art.title_main.clone()),
                Node {
                    width: Val::Px(TITLE_SIZE.x),
                    // Une image qui a des enfants n'a plus de hauteur automatique.
                    height: Val::Px(TITLE_SIZE.y),
                    flex_shrink: 0.0,
                    margin: UiRect::bottom(Val::Px(36.0)),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![subtitle(levels.names().count())],
            ));
            let mut buttons = Vec::new();
            if let Some(save) = save {
                let text = format!(
                    "{} {})",
                    tr("Continuer (niveau", "Continue (level"),
                    save.level
                );
                buttons.push((text, Action::Continue, editor::PLAY));
                let new = tr("Nouvelle partie", "New game");
                buttons.push((new.into(), Action::NewGame, editor::NEW));
            } else {
                buttons.push((tr("Jouer", "Play").into(), Action::NewGame, editor::PLAY));
            }
            buttons.extend(
                [
                    ("Niveaux", "Levels", Action::OpenLevels, editor::PLANET),
                    (
                        "Éditeur de niveaux",
                        "Level editor",
                        Action::OpenEditor,
                        editor::BRUSH,
                    ),
                    ("Boutique", "Shop", Action::OpenShop, editor::BAG),
                    (
                        "Succès",
                        "Achievements",
                        Action::OpenAchievements,
                        editor::TROPHY,
                    ),
                    (
                        "Statistiques",
                        "Statistics",
                        Action::OpenStats,
                        editor::CHART,
                    ),
                    ("Réglages", "Settings", Action::OpenSettings, editor::GEAR),
                    ("Quitter", "Quit", Action::Quit, editor::EXIT),
                ]
                .map(|(french, english, action, icon)| (tr(french, english).into(), action, icon)),
            );
            for (index, (text, action, icon)) in buttons.iter().enumerate() {
                let mut button = add_sized_button(screen, &art, index, text, *action, HOME_BUTTON);
                add_image(&mut button, icon_image(&art, *icon, 24.0));
            }
            add_best_times(screen, &art, &levels, &best);
            spawn_pad_bar(screen, &art, false, Color::srgba_u8(35, 25, 40, 215));
            let hint = tr(
                "Flèches puis Entrée, ou souris",
                "Arrows then Enter, or mouse",
            );
            screen.spawn((
                label(hint, MEDIUM, Color::WHITE),
                ShownWithPad(false),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(24.0),
                    ..default()
                },
            ));
        });
}

/// Le tableau des meilleurs temps, a droite des boutons.
fn add_best_times(
    screen: &mut ChildSpawnerCommands,
    art: &UiArt,
    levels: &Levels,
    best: &BestTimes,
) {
    screen
        .spawn((
            framed(art.panel.clone()),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(32.0),
                top: Val::Px(262.0),
                ..default()
            },
        ))
        .with_children(|frame| {
            frame
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    padding: UiRect::axes(Val::Px(24.0), Val::Px(20.0)),
                    ..default()
                })
                .with_children(|panel| {
                    panel.spawn(label(
                        tr("Meilleurs temps", "Best times"),
                        MEDIUM,
                        Color::srgb(1.0, 0.80, 0.16),
                    ));
                    panel
                        .spawn(Node {
                            column_gap: Val::Px(14.0),
                            ..default()
                        })
                        .with_children(|row| {
                            // Molette et barre deplacent cette liste.
                            let list = row
                                .spawn((
                                    ScrollArea,
                                    ScrollPosition::default(),
                                    Node {
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(4.0),
                                        max_height: Val::Px(TIMES_HEIGHT),
                                        overflow: Overflow::scroll_y(),
                                        ..default()
                                    },
                                ))
                                .with_children(|list| add_time_rows(list, art, levels, best))
                                .id();
                            add_scrollbar(row, list);
                        });
                });
        });
}

/// Hauteur visible de la liste : 8 niveaux.
const TIMES_HEIGHT: f32 = 8.0 * 25.0 - 4.0;

fn add_time_rows(list: &mut ChildSpawnerCommands, art: &UiArt, levels: &Levels, best: &BestTimes) {
    for (number, name) in levels.names() {
        list.spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: Val::Px(24.0),
            height: Val::Px(21.0),
            // Sinon les lignes s'ecrasent au lieu de defiler.
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|row| {
            let text = format!("{number}. {name}");
            row.spawn(label(&text, SMALL, Color::WHITE));
            match best.get(number) {
                Some(tenths) => spawn_time(row, art, tenths),
                None => {
                    let gray = Color::srgb(0.6, 0.55, 0.7);
                    row.spawn(label("-:--.-", SMALL, gray));
                }
            }
        });
    }
}

/// Une barre verticale, a faire glisser a la souris.
pub fn add_scrollbar(parent: &mut ChildSpawnerCommands, list: Entity) {
    parent.spawn((
        Scrollbar::new(list, ControlOrientation::Vertical, 24.0),
        Node {
            width: Val::Px(12.0),
            ..default()
        },
        BackgroundColor(Color::srgb(0.14, 0.10, 0.20)),
        children![(
            ScrollbarThumb::default(),
            BackgroundColor(Color::srgb(0.92, 0.49, 0.14)),
        )],
    ));
}

/// Un bouton d'un menu de la partie : son texte, son action et son icone.
type Choice = (&'static str, Action, usize);

fn add_choices(panel: &mut ChildSpawnerCommands, art: &UiArt, choices: &[Choice]) {
    for (index, &(text, action, icon)) in choices.iter().enumerate() {
        let size = Vec2::new(360.0, 52.0);
        let mut button = add_sized_button(panel, art, index, text, action, size);
        add_image(&mut button, icon_image(art, icon, 24.0));
    }
}

fn home_button() -> Choice {
    (
        tr("Menu principal", "Main menu"),
        Action::Home,
        editor::HOUSE,
    )
}

/// Le bouton qui quitte la partie : un niveau du joueur ramene d'ou il a ete
/// lance.
fn exit_button(game: &Game, workshop: &Workshop) -> Choice {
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

fn spawn_pause_menu(
    mut commands: Commands,
    art: Res<UiArt>,
    game: Res<Game>,
    workshop: Res<Workshop>,
) {
    let exit = exit_button(&game, &workshop);
    spawn_screen(
        &mut commands,
        &art,
        AppState::Paused,
        &art.title_pause,
        |panel| {
            let choices = [
                (tr("Reprendre", "Resume"), Action::Resume, editor::PLAY),
                (
                    tr("Recommencer", "Restart"),
                    Action::Restart,
                    editor::RESTART,
                ),
                (
                    tr("Réglages", "Settings"),
                    Action::OpenSettings,
                    editor::GEAR,
                ),
                exit,
            ];
            add_choices(panel, &art, &choices);
        },
    );
}

fn spawn_won_menu(
    mut commands: Commands,
    art: Res<UiArt>,
    game: Res<Game>,
    levels: Res<Levels>,
    time: Res<LevelTime>,
    medals: Res<Medals>,
) {
    let total = levels.total_coins();
    // 1 etoile pour avoir fini, 2 avec la moitie des pieces, 3 avec toutes.
    let stars = 1 + u32::from(game.coins * 2 >= total) + u32::from(game.coins >= total);

    spawn_screen(
        &mut commands,
        &art,
        AppState::Won,
        art.title_won.image(),
        |panel| {
            panel.spawn(ImageNode::new(art.trophy.clone()));
            panel
                .spawn(Node {
                    column_gap: Val::Px(12.0),
                    ..default()
                })
                .with_children(|row| {
                    for i in 0..3 {
                        let image = if i < stars {
                            art.star_full.clone()
                        } else {
                            art.star_empty.clone()
                        };
                        row.spawn(ImageNode::new(image));
                    }
                });
            let score = format!(
                "{} {} / {total}   {} {}",
                tr("Pièces :", "Coins:"),
                game.coins,
                tr("Vies restantes :", "Lives left:"),
                game.lives
            );
            panel.spawn(label(&score, MEDIUM, Color::WHITE));
            let big = Medals::summary(medals.total(), PER_LEVEL * levels.names().count());
            panel.spawn(label(&big, MEDIUM, Color::WHITE));
            // Le panneau cache le bandeau du menu de debug.
            let mode = if game.debugged {
                tr("   (debug)", "   (debug)")
            } else {
                ""
            };
            let level = tr("Difficulté :", "Difficulty:");
            let summary = format!(
                "{}   {level} {}{mode}",
                time.summary(),
                game.difficulty.name()
            );
            panel.spawn(label(&summary, MEDIUM, Color::WHITE));
            let again = tr("Rejouer", "Play again");
            let choices = [(again, Action::NewGame, editor::RESTART), home_button()];
            add_choices(panel, &art, &choices);
        },
    );
}

fn spawn_lost_menu(
    mut commands: Commands,
    art: Res<UiArt>,
    game: Res<Game>,
    workshop: Res<Workshop>,
) {
    let exit = exit_button(&game, &workshop);
    spawn_screen(
        &mut commands,
        &art,
        AppState::Lost,
        art.title_lost.image(),
        |panel| {
            let retry = tr("Réessayer", "Try again");
            add_choices(
                panel,
                &art,
                &[(retry, Action::Restart, editor::RESTART), exit],
            );
        },
    );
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
    if game.level == CUSTOM {
        // Rien a gagner, rien a enregistrer.
        match game.status {
            Status::Won => {
                let time = format_time(time.tenths());
                workshop.news = Some(tr(
                    format!("Niveau fini en {time} !"),
                    format!("Level finished in {time}!"),
                ));
                next.set(workshop.origin());
            }
            Status::Lost => next.set(AppState::Lost),
            Status::Playing | Status::Finale => {}
        }
        return;
    }
    if game.status == Status::Won {
        let last = levels.get(game.level + 1).is_none();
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
                found = true;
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
        story.tell(story::after_level(boss, last, king), then);
    }
    match game.status {
        Status::Won if levels.get(game.level + 1).is_some() => next.set(AppState::Transition),
        Status::Won => {
            // Partie terminee : il n'y a plus rien a continuer.
            if !game.free && !game.debugged {
                Save::delete();
            }
            next.set(AppState::Story);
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
    tab: Res<shop::Tab>,
    page: Res<Page>,
    mut hovered: MessageReader<Hovered>,
    mut selection: ResMut<Selection>,
    mut actions: MessageWriter<Action>,
) {
    selection.delay.tick(time.delta());
    if let Some(Hovered(index)) = hovered.read().last() {
        selection.index = *index;
    }
    // En attente d'une nouvelle touche : le clavier ne pilote plus le menu.
    if rebinding.target.is_some() || rebinding.just_finished {
        return;
    }

    // La carte des niveaux a ses propres touches (voir select.rs).
    if *state.get() == AppState::LevelSelect {
        return;
    }

    let count = buttons.iter().count();
    if count == 0 {
        return;
    }
    // KeyW = Z et KeyA = Q en AZERTY.
    let pressed = |pair: [KeyCode; 2]| i32::from(keys.any_just_pressed(pair));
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
    if *state.get() == AppState::Shop {
        let (index, open) = shop::navigate(selection.index, tab.0, right, down, turn);
        selection.index = index;
        if open != tab.0 {
            actions.write(Action::ShopTab(open));
        }
    } else if down != 0 {
        selection.index = (selection.index + count).saturating_add_signed(down as isize) % count;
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
            AppState::Settings => {
                actions.write(Action::Back);
            }
            AppState::MyLevels => {
                actions.write(Action::Shelf(Shelf::Back));
            }
            AppState::Shop | AppState::Achievements | AppState::Stats | AppState::Difficulty => {
                actions.write(Action::Home);
            }
            _ => {}
        }
    } else if selection.delay.is_finished()
        && (keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]) || pad.confirm)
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
    levels: Res<Levels>,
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
                Game::from_map(number, Save::load(&levels).as_ref())
            };
            *game = new.on(settings.difficulty);
            true
        }
        Action::Restart => {
            game.restart_level(settings.difficulty);
            true
        }
        _ => false,
    };
    if starts_level {
        commands.run_system_cached(spawn_level);
        next.set(AppState::Playing);
    }
    match action {
        // Deja faites ci-dessus.
        Action::StartLevel(_) | Action::Restart => {}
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
            if let Some(save) = Save::load(&levels) {
                journey.wait_at(save.level);
            }
            journey.fresh = false;
            next.set(AppState::LevelSelect);
        }
        Action::Resume => next.set(AppState::Playing),
        // Voir shop.rs et workshop.rs.
        Action::Article(_) | Action::ShopTab(_) | Action::Shelf(_) => {}
        Action::OpenEditor => next.set(AppState::MyLevels),
        Action::OpenAchievements => next.set(AppState::Achievements),
        Action::OpenStats => next.set(AppState::Stats),
        Action::OpenShop => next.set(AppState::Shop),
        Action::OpenLevels => {
            journey.fresh = false;
            next.set(AppState::LevelSelect);
        }
        Action::Home => next.set(AppState::MainMenu),
        Action::Quit => {
            exit.write(AppExit::Success);
        }
        Action::OpenSettings => {
            *page = Page::default();
            return_to.0 = state.get().clone();
            next.set(AppState::Settings);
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
