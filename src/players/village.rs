//! "Qui joue ?" : sur la place du village, un Kitsu par joueur, dans sa tenue.
//! On y ecrit aussi son prenom, au clavier ou avec celui de l'ecran.
//! Le decor est celui de victory.rs.

use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
};

use super::{COUNT, NAME_LENGTH, current, erase, name, switch, tidy};
use crate::{
    editor::{self, COMMAND, KEYS, add_key, icon_image, type_name},
    gamepad::{Pad, spawn_menu_bar, spawn_name_bar},
    hero::pose,
    lang::tr,
    level::Levels,
    medal::{Medals, PER_LEVEL},
    menu::{Action, AppState, Selection, add_bare_button, add_image},
    physics::step,
    results::{CREAM, Clock, FAINT, GOLD, How, SCREEN, add_ribbon, at, enter, play, sized},
    save::Save,
    scene::open_decor,
    select::unlocked,
    settings::Settings,
    shop::{Doll, Outfit, OutfitArt, Wardrobe, spawn_doll},
    stats::{Stats, duration},
    times::BestTimes,
    ui::{BIG, MEDIUM, MenuButton, SMALL, UiArt, framed, label},
    workshop,
};

const INK: Color = Color::srgb(0.14, 0.10, 0.16);
/// Le ciel, plus haut que l'image.
const SKY: Color = Color::srgb_u8(13, 12, 38);
/// Ceux qu'on ne choisit pas sont dans l'ombre ; une partie vide, dans le noir.
const SHADE: Color = Color::srgb(0.50, 0.48, 0.70);
const NOBODY: Color = Color::srgb(0.10, 0.10, 0.22);

const PIXEL: f32 = 4.0;
const ABOVE: f32 = 60.0;
/// Kitsu est dessine plus gros que le decor : on voit bien sa tenue.
const ZOOM: f32 = 7.0;
/// Le milieu de chaque joueur, et ou sont leurs pieds.
const PLACES: [f32; COUNT] = [230.0, 640.0, 1050.0];
const FEET: f32 = 440.0;

const NAME: Vec2 = Vec2::new(300.0, 48.0);
const NAMES: f32 = 456.0;
const SHEET: Vec2 = Vec2::new(380.0, 100.0);
const SHEETS: f32 = 512.0;
const SMALL_BUTTON: Vec2 = Vec2::new(186.0, 40.0);
const ERASES: f32 = 620.0;
const BACK: Vec2 = Vec2::new(180.0, 44.0);

/// Pour ecrire son prenom : le panneau, sur lequel Kitsu est debout, la ligne
/// ou on ecrit, puis les touches.
const DESK: Rect = Rect {
    min: Vec2::new(200.0, 256.0),
    max: Vec2::new(1080.0, 654.0),
};
const LINE: Vec2 = Vec2::new(420.0, 52.0);
const LINE_TOP: f32 = 276.0;
const KEY: Vec2 = Vec2::new(58.0, 50.0);
const KEY_GAP: f32 = 6.0;
const KEYS_TOP: f32 = 344.0;
const WIDE_KEY: Vec2 = Vec2::new(200.0, 50.0);
const HERO: Vec2 = Vec2::new(300.0, DESK.min.y + 4.0);

/// Ce que declenche un bouton de cet ecran.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Choice {
    /// Depuis l'accueil.
    Open,
    Play(usize),
    AskErase(usize),
    /// Finalement, non.
    Keep(usize),
    Erase(usize),
    Rename(usize),
    /// Une touche du clavier a l'ecran, et celle qui efface une lettre.
    Letter(char),
    Rub,
    /// Le prenom est ecrit.
    Done,
    Back,
}

impl Choice {
    fn player(self) -> Option<usize> {
        match self {
            Self::Play(player)
            | Self::AskErase(player)
            | Self::Keep(player)
            | Self::Rename(player)
            | Self::Erase(player) => Some(player),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Page {
    #[default]
    Players,
    /// Faut-il vraiment effacer celui-ci ?
    Ask(usize),
    /// Il ecrit son prenom. `starts` : c'est un nouveau, il joue juste apres.
    Name { player: usize, starts: bool },
}

#[derive(Resource, Default)]
pub struct Table {
    page: Page,
    /// Les boutons, ligne par ligne, pour s'y deplacer.
    rows: Vec<Vec<Choice>>,
    /// Le bouton a choisir en revenant : l'ecran se refait, sans son entree.
    focus: Option<Choice>,
    empty: [bool; COUNT],
    /// Le prenom en train d'etre ecrit.
    typed: String,
}

impl Table {
    pub fn is_typing(&self) -> bool {
        matches!(self.page, Page::Name { .. })
    }

    /// Clavier et manette : le bouton d'a cote. De haut en bas, on reste chez
    /// le meme joueur.
    pub fn step(&self, index: usize, right: i32, down: i32) -> usize {
        let sizes: Vec<_> = self.rows.iter().map(Vec::len).collect();
        let next = workshop::step(&sizes, index, right, down);
        let all = self.rows.concat();
        let player = all.get(index).and_then(|choice| choice.player());
        if down == 0 || player.is_none() {
            return next;
        }
        let mut first = 0;
        for row in &self.rows {
            if (first..first + row.len()).contains(&next) {
                let same = row.iter().position(|choice| choice.player() == player);
                return same.map_or(next, |column| first + column);
            }
            first += row.len();
        }
        next
    }
}

/// Les boutons, ligne par ligne. "Non" est toujours le premier.
fn buttons(page: Page, empty: [bool; COUNT]) -> Vec<Vec<Choice>> {
    match page {
        Page::Ask(player) => vec![vec![Choice::Keep(player)], vec![Choice::Erase(player)]],
        Page::Name { .. } => {
            let letters = KEYS.map(|row| row.chars().map(Choice::Letter).collect());
            let last = [Choice::Letter(' '), Choice::Rub, Choice::Back, Choice::Done];
            letters.into_iter().chain([last.into()]).collect()
        }
        Page::Players => {
            let below = (0..COUNT).flat_map(|player| {
                let erase = (!empty[player]).then_some(Choice::AskErase(player));
                [Some(Choice::Rename(player)), erase]
            });
            vec![
                (0..COUNT).map(Choice::Play).collect(),
                below.flatten().collect(),
                vec![Choice::Back],
            ]
        }
    }
}

/// Ou en est un joueur.
struct Summary {
    level: usize,
    finished: usize,
    medals: usize,
    seconds: f64,
    saved: bool,
}

impl Summary {
    fn of(player: usize, levels: &Levels) -> Self {
        let best = BestTimes::load_of(player);
        let save = Save::load_of(player, levels);
        let done = levels.names().filter(|&(level, _)| best.is_finished(level));
        Self {
            finished: done.count(),
            level: unlocked(levels, &best, save.as_ref()),
            medals: Medals::load_of(player).total(),
            seconds: Stats::load_of(player).total_seconds(),
            saved: save.is_some(),
        }
    }

    fn is_empty(&self) -> bool {
        !self.saved && self.finished == 0 && self.medals == 0 && self.seconds < 1.0
    }
}

#[derive(Component)]
struct Village;

#[derive(Component)]
struct Figure {
    player: usize,
    empty: bool,
}

pub struct PlayersPlugin;

impl Plugin for PlayersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Table>()
            .add_systems(OnEnter(AppState::Players), spawn_village)
            .add_systems(
                Update,
                (
                    advance.before(play),
                    pose_players,
                    write_name,
                    choose_player,
                    show_name,
                )
                    .chain()
                    .run_if(in_state(AppState::Players)),
            );
    }
}

fn spawn_village(
    mut commands: Commands,
    (ui, outfits): (Res<UiArt>, Res<OutfitArt>),
    assets: Res<AssetServer>,
    levels: Res<Levels>,
    settings: Res<Settings>,
    mut table: ResMut<Table>,
) {
    let players: [Summary; COUNT] = std::array::from_fn(|player| Summary::of(player, &levels));
    table.empty = std::array::from_fn(|player| players[player].is_empty());
    table.rows = buttons(table.page, table.empty);
    let all = table.rows.concat();
    let page = table.page;
    let focus = table.focus.take();
    let first = focus.unwrap_or(Choice::Play(current()));
    let first = all.iter().position(|&one| one == first).unwrap_or(0);
    commands.insert_resource(Selection::at(first));
    let image = |name: &str| ImageNode::new(assets.load(format!("ui/{name}.png")));
    open_decor(&mut commands, AppState::Players, Village, SKY, |screen| {
        let size = Vec2::new(640.0, 180.0 + ABOVE) * PIXEL;
        let wall = sized((SCREEN.x - size.x) / 2.0, -ABOVE * PIXEL, size);
        screen.spawn((image("feast_wall"), wall));
        if let Page::Name { player, .. } = page {
            let title = tr("Ton prénom ?", "Your name?");
            add_ribbon(screen, image("ribbon"), title, 0.05);
            add_figure(screen, &outfits, player, table.empty[player], true);
            add_keyboard(screen, &ui, &table.rows);
            spawn_name_bar(screen, &ui);
            return;
        }
        let title = tr("Qui joue ?", "Who's playing?");
        add_ribbon(screen, image("ribbon"), title, 0.05);
        for (player, summary) in players.iter().enumerate() {
            add_figure(screen, &outfits, player, table.empty[player], false);
            let asked = page == Page::Ask(player);
            add_sheet(screen, &ui, player, summary, asked, &levels);
            // Pendant la question, les autres n'ont plus que leur nom.
            if page != Page::Players && !asked {
                let node = Node {
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..sized(PLACES[player] - NAME.x / 2.0, NAMES, NAME)
                };
                let name = name(&settings, player);
                screen.spawn(node).with_child(label(&name, MEDIUM, CREAM));
            }
        }
        for (index, &choice) in all.iter().enumerate() {
            add_choice(screen, &ui, &settings, index, choice, &table.empty);
        }
        spawn_menu_bar(screen, &ui, true);
    });
    // Une autre page du meme ecran : tout est deja en place.
    if focus.is_some() {
        commands.queue(|world: &mut World| {
            let mut clocks = world.query_filtered::<&mut Clock, With<Village>>();
            clocks.iter_mut(world).for_each(|mut clock| {
                clock.now = 10.0;
                clock.hurried = true;
            });
        });
    }
}

/// Son Kitsu. `writes` : debout sur le panneau ou il ecrit son prenom.
fn add_figure(
    screen: &mut ChildSpawnerCommands,
    outfits: &OutfitArt,
    player: usize,
    empty: bool,
    writes: bool,
) {
    let wardrobe = if empty {
        Wardrobe::default()
    } else {
        Wardrobe::load_of(player)
    };
    let (place, zoom) = if writes {
        (HERO, 5.0)
    } else {
        (Vec2::new(PLACES[player], FEET), ZOOM)
    };
    screen
        .spawn((
            Figure {
                player,
                empty: empty && !writes,
            },
            Doll::default(),
            Outfit(wardrobe),
            at(place.x, place.y),
            enter(0.15 + 0.1 * player as f32, How::Pop),
        ))
        .with_children(|hero| spawn_doll(hero, outfits, zoom));
}

/// La ligne ou s'ecrit le prenom.
#[derive(Component)]
struct Typed;

fn add_keyboard(screen: &mut ChildSpawnerCommands, ui: &UiArt, rows: &[Vec<Choice>]) {
    screen.spawn((
        framed(ui.panel.clone()),
        sized(DESK.min.x, DESK.min.y, DESK.size()),
    ));
    screen
        .spawn((
            Node {
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(Val::Px(18.0)),
                ..sized((SCREEN.x - LINE.x) / 2.0, LINE_TOP, LINE)
            },
            BackgroundColor(INK),
        ))
        .with_child((Typed, label("", BIG, CREAM)));
    let mut index = 0;
    for (line, row) in rows.iter().enumerate() {
        let wide = line == KEYS.len();
        let size = if wide { WIDE_KEY } else { KEY };
        let count = row.len() as f32;
        let left = (SCREEN.x - count * size.x - (count - 1.0) * KEY_GAP) / 2.0;
        for (column, &choice) in row.iter().enumerate() {
            let x = left + column as f32 * (size.x + KEY_GAP);
            let y = KEYS_TOP + line as f32 * (KEY.y + KEY_GAP);
            let (text, icon) = match choice {
                Choice::Letter(' ') => (tr("Espace", "Space").into(), None),
                Choice::Letter(letter) => (letter.to_string(), None),
                Choice::Rub => (tr("Effacer", "Erase").into(), Some(editor::BIN)),
                Choice::Back => (tr("Annuler", "Cancel").into(), Some(editor::BACK)),
                _ => ("OK".into(), Some(editor::CHECK)),
            };
            screen.spawn(sized(x, y, size)).with_children(|place| {
                let mut button = add_bare_button(place, ui, index, Action::Players(choice), size);
                button.with_child(label(&text, MEDIUM, INK));
                if let Some(icon) = icon {
                    add_image(&mut button, icon_image(ui, icon, 24.0));
                }
            });
            index += 1;
        }
    }
}

fn add_sheet(
    screen: &mut ChildSpawnerCommands,
    ui: &UiArt,
    player: usize,
    summary: &Summary,
    asked: bool,
    levels: &Levels,
) {
    let node = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: Val::Px(4.0),
        ..sized(PLACES[player] - SHEET.x / 2.0, SHEETS, SHEET)
    };
    let slide = enter(0.4 + 0.1 * player as f32, How::Slide(Vec2::Y * 260.0));
    let mut sheet = screen.spawn((framed(ui.panel.clone()), node, slide));
    let count = levels.names().count();
    sheet.with_children(|sheet| {
        if asked {
            let text = tr("Effacer toute sa partie ?", "Erase their whole game?");
            sheet.spawn(label(text, SMALL, GOLD));
            let text = tr(
                "On ne pourra pas revenir en arrière.",
                "This can't be undone.",
            );
            sheet.spawn(label(text, SMALL, CREAM));
            return;
        }
        if summary.is_empty() {
            let text = tr("Nouvelle partie", "New game");
            sheet.spawn(label(text, SMALL, GOLD));
            return;
        }
        let title = if summary.finished == count {
            tr("Aventure terminée !", "Adventure complete!").into()
        } else {
            let number = summary.level;
            let level = levels.get(number).map_or("", |file| file.name());
            format!("{number}. {level}")
        };
        sheet.spawn(label(&title, SMALL, GOLD));
        sheet
            .spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|line| {
                let scores = [
                    (&ui.progress_flag, summary.finished, count),
                    (&ui.medal_full, summary.medals, count * PER_LEVEL),
                ];
                for (image, done, among) in scores {
                    let node = Node {
                        width: Val::Px(24.0),
                        height: Val::Px(24.0),
                        ..default()
                    };
                    line.spawn((ImageNode::new(image.clone()), node));
                    line.spawn(label(&format!("{done} / {among}"), SMALL, CREAM));
                }
            });
        sheet.spawn(label(&duration(summary.seconds), SMALL, CREAM));
    });
}

fn add_choice(
    screen: &mut ChildSpawnerCommands,
    ui: &UiArt,
    settings: &Settings,
    index: usize,
    choice: Choice,
    empty: &[bool; COUNT],
) {
    let (corner, size, text, icon) = match choice {
        Choice::Play(player) => {
            // La coche : c'est lui qui joue en ce moment.
            let icon = (player == current()).then_some(editor::CHECK);
            (NAMES, NAME, name(settings, player), icon)
        }
        Choice::Keep(_) => {
            let text = tr("Non, on garde", "No, keep it").into();
            (NAMES, NAME, text, Some(editor::CHECK))
        }
        Choice::AskErase(_) => {
            let text = tr("Effacer", "Erase").into();
            (ERASES, SMALL_BUTTON, text, Some(editor::BIN))
        }
        Choice::Rename(_) => {
            let text = tr("Prénom", "Name").into();
            (ERASES, SMALL_BUTTON, text, Some(editor::PENCIL))
        }
        Choice::Erase(_) => {
            let text = tr("Oui, effacer", "Yes, erase").into();
            (ERASES, NAME, text, Some(editor::BIN))
        }
        _ => {
            let text = tr("Retour", "Back").into();
            (24.0, BACK, text, Some(editor::BACK))
        }
    };
    let left = match choice.player() {
        Some(player) => {
            // Cote a cote, s'il y a les deux.
            let shift = match choice {
                Choice::Rename(_) if !empty[player] => -(size.x + 8.0) / 2.0,
                Choice::AskErase(_) => (size.x + 8.0) / 2.0,
                _ => 0.0,
            };
            PLACES[player] - size.x / 2.0 + shift
        }
        None => 24.0,
    };
    let start = 0.3 + 0.05 * index as f32;
    screen
        .spawn((
            sized(left, corner, size),
            enter(start, How::Slide(Vec2::Y * 300.0)),
        ))
        .with_children(|place| {
            let mut button = add_bare_button(place, ui, index, Action::Players(choice), size);
            button.with_child(label(&text, MEDIUM, INK));
            if let Some(icon) = icon {
                add_image(&mut button, icon_image(ui, icon, 24.0));
            }
        });
}

fn advance(time: Res<Time>, mut clock: Single<&mut Clock, With<Village>>) {
    clock.now += step(&time);
}

/// Celui qu'on choisit s'eclaire et saute de joie.
fn pose_players(
    time: Res<Time>,
    (selection, table): (Res<Selection>, Res<Table>),
    buttons: Query<&MenuButton>,
    clock: Single<&Clock, With<Village>>,
    mut figures: Query<(&Figure, &mut Doll, &Children)>,
    mut images: Query<&mut ImageNode>,
    mut fresh: Local<Option<f32>>,
) {
    let chosen = buttons
        .iter()
        .find(|button| button.index == selection.index)
        .and_then(|button| match button.action {
            Action::Players(choice) => choice.player(),
            _ => None,
        });
    // L'ecran vient de s'ouvrir : ils sont tout de suite de la bonne couleur.
    let opened = fresh.is_none_or(|before| clock.now < before);
    *fresh = Some(clock.now);
    let quick = if opened {
        1.0
    } else {
        1.0 - (-12.0 * step(&time)).exp()
    };
    for (figure, mut doll, layers) in &mut figures {
        let here = table.is_typing() || chosen == Some(figure.player);
        let frame = |first: usize, count: usize, fps: f32| {
            let late = 0.37 * figure.player as f32;
            first + ((clock.now + late) * fps) as usize % count
        };
        doll.image = if here && !figure.empty {
            frame(pose::WIN, 4, 7.0)
        } else {
            frame(pose::IDLE, pose::IDLE_FRAMES, 6.0)
        };
        let wanted = match (figure.empty, here) {
            (true, _) => NOBODY,
            (false, true) => Color::WHITE,
            (false, false) => SHADE,
        };
        for layer in layers.iter() {
            if let Ok(mut image) = images.get_mut(layer)
                && image.color != wanted
            {
                image.color = image.color.mix(&wanted, quick);
            }
        }
    }
}

/// Le clavier ecrit directement. A la manette, un bouton efface une lettre.
fn write_name(
    mut events: MessageReader<KeyboardInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    pad: Res<Pad>,
    mut table: ResMut<Table>,
    mut actions: MessageWriter<Action>,
) {
    if !table.is_typing() {
        // On oublie ce qui a ete tape avant.
        events.clear();
        return;
    }
    if pad.pressed == Some(GamepadButton::West) && !pad.confirm && !pad.back {
        table.typed.pop();
    }
    for event in events.read().filter(|event| event.state.is_pressed()) {
        if event.logical_key == Key::Enter {
            if !event.repeat {
                actions.write(Action::Players(Choice::Done));
                // Sinon elle validerait aussi un bouton de la page d'apres.
                keys.reset(event.key_code);
                return;
            }
        } else if event.logical_key != Key::Escape && !keys.any_pressed(COMMAND) {
            type_name(&mut table.typed, event, NAME_LENGTH);
        }
    }
}

/// Le prenom ecrit, et le trait qui clignote. Vide, il montre "Joueur 1".
fn show_name(
    clock: Single<&Clock, With<Village>>,
    table: Res<Table>,
    line: Option<Single<(&mut Text, &mut TextColor), With<Typed>>>,
) {
    let (Some(line), Page::Name { player, .. }) = (line, table.page) else {
        return;
    };
    let (mut text, mut color) = line.into_inner();
    let (shown, wanted) = if table.typed.is_empty() {
        (name(&Settings::default(), player), FAINT)
    } else {
        let bar = if clock.now % 1.0 < 0.5 { "_" } else { "" };
        (format!("{}{bar}", table.typed), CREAM)
    };
    text.set_if_neq(Text(shown));
    color.set_if_neq(TextColor(wanted));
}

fn choose_player(
    mut commands: Commands,
    mut actions: MessageReader<Action>,
    mut table: ResMut<Table>,
    mut settings: ResMut<Settings>,
    mut next: ResMut<NextState<AppState>>,
) {
    let mut last = None;
    for &action in actions.read() {
        last = Some(action);
        // Aucune lettre ne se perd, meme si deux arrivent ensemble.
        if table.is_typing() {
            match action {
                Action::Players(Choice::Letter(letter)) => {
                    add_key(&mut table.typed, letter, NAME_LENGTH);
                }
                Action::Players(Choice::Rub) => _ = table.typed.pop(),
                _ => {}
            }
        }
    }
    let Some(Action::Players(choice)) = last else {
        return;
    };
    let (page, focus) = match (table.page, choice) {
        (Page::Name { player, starts }, Choice::Done) => {
            settings.names[player] = tidy(&table.typed);
            if starts {
                table.page = Page::Players;
                commands.queue(move |world: &mut World| switch(world, player));
                next.set(AppState::MainMenu);
                return;
            }
            (Page::Players, Choice::Rename(player))
        }
        (Page::Name { player, starts }, Choice::Back) => {
            let from = if starts {
                Choice::Play(player)
            } else {
                Choice::Rename(player)
            };
            (Page::Players, from)
        }
        // Un nouveau : il ecrit d'abord son prenom.
        (Page::Players, Choice::Play(player))
            if table.empty[player] && settings.names[player].is_empty() =>
        {
            table.typed.clear();
            let starts = true;
            (Page::Name { player, starts }, Choice::Letter('A'))
        }
        (Page::Players, Choice::Play(player)) => {
            commands.queue(move |world: &mut World| switch(world, player));
            next.set(AppState::MainMenu);
            return;
        }
        (Page::Players, Choice::Rename(player)) => {
            table.typed = settings.names[player].clone();
            let starts = false;
            (Page::Name { player, starts }, Choice::Letter('A'))
        }
        (Page::Players, Choice::AskErase(player)) => (Page::Ask(player), Choice::Keep(player)),
        (Page::Players, Choice::Back) => {
            next.set(AppState::MainMenu);
            return;
        }
        // Echap pendant la question veut dire non.
        (Page::Ask(player), Choice::Keep(_) | Choice::Back) => {
            (Page::Players, Choice::AskErase(player))
        }
        (Page::Ask(player), Choice::Erase(_)) => {
            commands.queue(move |world: &mut World| erase(world, player));
            (Page::Players, Choice::Play(player))
        }
        // Une lettre, deja ecrite, ou un bouton de la page d'avant.
        _ => return,
    };
    table.page = page;
    table.focus = Some(focus);
    // Le meme ecran, a nouveau.
    next.set(AppState::Players);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On n'efface qu'apres avoir dit oui, et le bouton choisi d'abord est non.
    #[test]
    fn erasing_asks_first() {
        let rows = buttons(Page::Players, [false, true, false]).concat();
        assert!(!rows.iter().any(|one| matches!(one, Choice::Erase(_))));
        // Rien a effacer chez celui qui n'a pas joue.
        assert!(!rows.contains(&Choice::AskErase(1)));
        assert!(rows.contains(&Choice::AskErase(2)));
        let asked = buttons(Page::Ask(2), [false; COUNT]).concat();
        assert_eq!(asked, [Choice::Keep(2), Choice::Erase(2)]);
    }

    #[test]
    fn there_is_always_a_way_out() {
        let writing = Page::Name {
            player: 0,
            starts: true,
        };
        for page in [Page::Players, writing] {
            assert!(
                buttons(page, [true; COUNT])
                    .concat()
                    .contains(&Choice::Back)
            );
        }
    }

    /// De son nom, on descend sur ses boutons, pas sur ceux du voisin.
    #[test]
    fn going_down_stays_with_the_same_player() {
        for empty in [[false; COUNT], [true; COUNT], [false, true, false]] {
            let table = Table {
                rows: buttons(Page::Players, empty),
                ..default()
            };
            let all = table.rows.concat();
            for player in 0..COUNT {
                let below = table.step(player, 0, 1);
                assert_eq!(all[below], Choice::Rename(player));
                assert_eq!(table.step(below, 0, -1), player);
                assert_eq!(all[table.step(below, 0, 1)], Choice::Back);
            }
        }
    }

    /// Avec la croix, toutes les touches s'atteignent.
    #[test]
    fn every_key_is_reachable() {
        let page = Page::Name {
            player: 0,
            starts: false,
        };
        let table = Table {
            rows: buttons(page, [false; COUNT]),
            ..default()
        };
        let mut seen = vec![false; table.rows.concat().len()];
        let mut todo = vec![0];
        while let Some(index) = todo.pop() {
            if !std::mem::replace(&mut seen[index], true) {
                let ways = [(1, 0), (-1, 0), (0, 1), (0, -1)];
                todo.extend(ways.map(|(right, down)| table.step(index, right, down)));
            }
        }
        assert!(seen.iter().all(|&seen| seen));
    }

    #[test]
    fn the_keyboard_fits_its_panel() {
        let across = |count: f32, key: f32| count * key + (count - 1.0) * KEY_GAP;
        for row in KEYS {
            assert!(across(row.chars().count() as f32, KEY.x) < DESK.width() - 30.0);
        }
        assert!(across(4.0, WIDE_KEY.x) < DESK.width() - 30.0);
        assert!(LINE_TOP + LINE.y <= KEYS_TOP);
        assert!(KEYS_TOP + across(5.0, KEY.y) < DESK.max.y - 10.0);
        // Le plus large des prenoms tient sur son bouton, avec la coche.
        let widest = "W".repeat(NAME_LENGTH);
        assert!(crate::players::width(&widest) + 2.0 * 44.0 <= NAME.x);
    }

    /// Les morceaux tiennent dans l'ecran sans se couvrir.
    #[test]
    fn everything_has_its_place() {
        assert!(FEET <= NAMES && NAMES + NAME.y <= SHEETS);
        assert!(SHEETS + SHEET.y <= ERASES && ERASES + NAME.y <= 672.0);
        assert!(2.0 * SMALL_BUTTON.x + 8.0 <= SHEET.x);
        assert!(PLACES[0] - SHEET.x / 2.0 >= 0.0);
        assert!(PLACES[0] + SHEET.x <= PLACES[1] && PLACES[1] + SHEET.x <= PLACES[2]);
        assert!(PLACES[2] + SHEET.x / 2.0 <= SCREEN.x);
    }
}
