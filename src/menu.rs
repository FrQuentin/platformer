//! Les ecrans : accueil, pause, victoire et defaite.

use bevy::prelude::*;

use crate::{
    game::{Game, Status},
    level::{LEVEL, LevelEntity, spawn_level},
    settings::{Channel, GameKey, Rebinding, Settings, capture_key},
    ui::{MenuButton, UiArt, button, framed, label},
};

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    MainMenu,
    Playing,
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
    Play,
    Restart,
    Home,
    Quit,
    OpenSettings,
    Back,
    Volume(Channel, i8),
    Rebind(GameKey),
    ResetSettings,
}

/// Bouton selectionne, et court delai avant de pouvoir valider au clavier
/// (pour ne pas passer l'ecran de victoire en sautant).
#[derive(Resource)]
struct Selection {
    index: usize,
    delay: Timer,
}

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .init_resource::<UiArt>()
            .insert_resource(Selection {
                index: 0,
                delay: Timer::from_seconds(0.0, TimerMode::Once),
            })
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
                    (capture_key, keyboard_navigation, highlight, apply_action)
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
) {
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
            DespawnOnExit(state),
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
            screen
                .spawn((
                    framed(art.panel.clone()),
                    Node {
                        min_width: Val::Px(560.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(16.0),
                        padding: UiRect::all(Val::Px(32.0)),
                        ..default()
                    },
                ))
                .with_children(|panel| {
                    panel.spawn(ImageNode::new(title.clone()));
                    content(panel);
                });
        });
}

/// Ajoute un bouton, cliquable et survolable a la souris.
fn add_button(
    panel: &mut ChildSpawnerCommands,
    art: &UiArt,
    index: usize,
    text: &str,
    action: Action,
) {
    panel
        .spawn((
            button(art, index, action, Vec2::new(320.0, 52.0)),
            children![label(text, 24.0, Color::srgb(0.14, 0.10, 0.16))],
        ))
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
}

const HINT: Color = Color::srgb(0.75, 0.70, 0.85);

fn spawn_main_menu(mut commands: Commands, art: Res<UiArt>) {
    spawn_screen(
        &mut commands,
        &art,
        AppState::MainMenu,
        &art.title_main,
        |panel| {
            add_button(panel, &art, 0, "Jouer", Action::Play);
            add_button(panel, &art, 1, "Reglages", Action::OpenSettings);
            add_button(panel, &art, 2, "Quitter", Action::Quit);
            panel.spawn(label("Fleches puis Entree, ou souris", 18.0, HINT));
        },
    );
}

fn spawn_pause_menu(mut commands: Commands, art: Res<UiArt>) {
    spawn_screen(
        &mut commands,
        &art,
        AppState::Paused,
        &art.title_pause,
        |panel| {
            add_button(panel, &art, 0, "Reprendre", Action::Play);
            add_button(panel, &art, 1, "Recommencer", Action::Restart);
            add_button(panel, &art, 2, "Reglages", Action::OpenSettings);
            add_button(panel, &art, 3, "Menu principal", Action::Home);
        },
    );
}

fn spawn_won_menu(mut commands: Commands, art: Res<UiArt>, game: Res<Game>) {
    // Toutes les pieces du niveau, blocs "?" compris.
    let total = LEVEL
        .iter()
        .flat_map(|line| line.chars())
        .filter(|&c| c == 'o' || c == '?')
        .count() as u32;
    // 1 etoile pour avoir fini, 2 avec la moitie des pieces, 3 avec toutes.
    let stars = 1 + u32::from(game.coins * 2 >= total) + u32::from(game.coins >= total);

    spawn_screen(
        &mut commands,
        &art,
        AppState::Won,
        &art.title_won,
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
                "Pieces : {} / {}   Vies restantes : {}",
                game.coins, total, game.lives
            );
            panel.spawn(label(&score, 22.0, Color::WHITE));
            add_button(panel, &art, 0, "Rejouer", Action::Restart);
            add_button(panel, &art, 1, "Menu principal", Action::Home);
        },
    );
}

fn spawn_lost_menu(mut commands: Commands, art: Res<UiArt>) {
    spawn_screen(
        &mut commands,
        &art,
        AppState::Lost,
        &art.title_lost,
        |panel| {
            add_button(panel, &art, 0, "Reessayer", Action::Restart);
            add_button(panel, &art, 1, "Menu principal", Action::Home);
        },
    );
}

fn open_pause(keys: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<AppState>>) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(AppState::Paused);
    }
}

fn check_end(game: Res<Game>, mut next: ResMut<NextState<AppState>>) {
    match game.status {
        Status::Won => next.set(AppState::Won),
        Status::Lost => next.set(AppState::Lost),
        Status::Playing => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn keyboard_navigation(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    rebinding: Res<Rebinding>,
    buttons: Query<&MenuButton>,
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

    let count = buttons.iter().count();
    if count == 0 {
        return;
    }
    // KeyW = Z et KeyA = Q en AZERTY.
    if keys.any_just_pressed([KeyCode::ArrowUp, KeyCode::KeyW]) {
        selection.index = (selection.index + count - 1) % count;
    }
    if keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::KeyS]) {
        selection.index = (selection.index + 1) % count;
    }
    let selected = buttons.iter().find(|b| b.index == selection.index);

    // Gauche / droite reglent le volume selectionne.
    if let Some(Action::Volume(channel, _)) = selected.map(|b| b.action) {
        if keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]) {
            actions.write(Action::Volume(channel, -1));
        }
        if keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::KeyD]) {
            actions.write(Action::Volume(channel, 1));
        }
    }

    if keys.just_pressed(KeyCode::Escape) {
        match state.get() {
            AppState::Paused => {
                actions.write(Action::Play);
            }
            AppState::Settings => {
                actions.write(Action::Back);
            }
            _ => {}
        }
    } else if selection.delay.is_finished()
        && keys.any_just_pressed([KeyCode::Enter, KeyCode::Space])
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
    mut exit: MessageWriter<AppExit>,
    entities: Query<Entity, With<LevelEntity>>,
) {
    // Une seule action par image, meme si plusieurs arrivent.
    let Some(&action) = actions.read().last() else {
        return;
    };
    if matches!(action, Action::Restart | Action::Home) {
        // On remet le niveau a neuf.
        for entity in &entities {
            commands.entity(entity).despawn();
        }
        *game = Game::default();
        commands.run_system_cached(spawn_level);
    }
    match action {
        Action::Play | Action::Restart => next.set(AppState::Playing),
        Action::Home => next.set(AppState::MainMenu),
        Action::Quit => {
            exit.write(AppExit::Success);
        }
        Action::OpenSettings => {
            return_to.0 = state.get().clone();
            next.set(AppState::Settings);
        }
        Action::Back => next.set(return_to.0.clone()),
        Action::Volume(channel, step) => settings.change_volume(channel, step),
        Action::Rebind(key) => rebinding.target = Some(key),
        Action::ResetSettings => {
            *settings = Settings::default();
            rebinding.target = None;
        }
    }
}
