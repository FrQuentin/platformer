//! Le menu de debug : Cmd + D sur Mac, Ctrl + Maj + D ailleurs. Ouvert, il
//! fige le jeu ; ferme, ce qu'il a allume continue. Un niveau ou il a triche
//! ne compte pas : voir `Game::debugged`.

use std::time::Duration;

use bevy::{
    camera::ScalingMode,
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    ecs::message::MessageCursor,
    input::{InputSystems, keyboard::KeyboardInput},
    prelude::*,
};

use crate::{
    bomb,
    camera::{GameCamera, camera_follow},
    enemy::{Enemy, Look, squash},
    fade,
    game::{Game, Status},
    gamepad::{Pad, read_pads},
    hazard::Platform,
    item::{Item, STAR_TIME},
    lang::tr,
    level::{BOTTOM, CUSTOM, Level, Levels},
    menu::AppState,
    physics::{TILE, Velocity, is_stuck, step},
    player::{PLAYER_SIZE, Player, player_movement},
    power::{RING_TIME, SHOTS},
    save::{Save, erase_progress, unlock_everything},
    settings::{GameKey, Rebinding, Settings},
    times::LevelTime,
    title::OnTitle,
    ui::{MEDIUM, SMALL, UiArt, framed, label},
};

/// En %.
const SPEEDS: [u16; 6] = [10, 25, 50, 100, 150, 200];
const ZOOMS: [u16; 4] = [100, 150, 200, 300];
/// Vitesse du vol, et avec Maj.
const FLIGHT: f32 = 400.0;
const FAST_FLIGHT: f32 = 1200.0;
/// Le temps d'une image, quand on avance pas a pas.
const FRAME: Duration = Duration::from_nanos(16_666_667);

const SUPER: [KeyCode; 2] = [KeyCode::SuperLeft, KeyCode::SuperRight];
const CONTROL: [KeyCode; 2] = [KeyCode::ControlLeft, KeyCode::ControlRight];
const SHIFT: [KeyCode; 2] = [KeyCode::ShiftLeft, KeyCode::ShiftRight];

const RED: Color = Color::srgb(0.75, 0.12, 0.18);
const CHOSEN: Color = Color::srgb(0.92, 0.49, 0.14);
const PLAIN: Color = Color::srgba(1.0, 1.0, 1.0, 0.05);
const GREEN: Color = Color::srgb(0.45, 0.95, 0.5);
const GREY: Color = Color::srgb(0.78, 0.75, 0.86);

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Tab {
    #[default]
    Hero,
    Level,
    Tools,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Row {
    Invincible,
    Fly,
    Dashes,
    Hearts,
    Wings,
    Bubble,
    Star,
    Fox,
    Ring,
    Thunder,
    Wolf,
    Start,
    GoTo,
    Restart,
    KillFoes,
    FreezeFoes,
    BeatBoss,
    OpenMap,
    Speed,
    Step,
    Hitboxes,
    Infos,
    Zoom,
    Reset,
    UnlockAll,
    EraseSave,
}

impl Tab {
    const ALL: [Self; 3] = [Self::Hero, Self::Level, Self::Tools];

    fn name(self) -> &'static str {
        match self {
            Self::Hero => "Kitsu",
            Self::Level => tr("Niveau", "Level"),
            Self::Tools => tr("Outils", "Tools"),
        }
    }

    fn rows(self) -> &'static [Row] {
        use Row::*;
        match self {
            Self::Hero => &[
                Invincible, Fly, Dashes, Hearts, Wings, Bubble, Star, Fox, Ring, Thunder, Wolf,
            ],
            Self::Level => &[
                Start, GoTo, Restart, KillFoes, FreezeFoes, BeatBoss, OpenMap,
            ],
            Self::Tools => &[
                Speed, Step, Hitboxes, Infos, Zoom, Reset, UnlockAll, EraseSave,
            ],
        }
    }

    fn turned(self, by: i32) -> Self {
        let index = (self as i32 + by).rem_euclid(Self::ALL.len() as i32);
        Self::ALL[index as usize]
    }
}

impl Row {
    fn name(self) -> &'static str {
        match self {
            Self::Invincible => tr("Invincible", "Invincible"),
            Self::Fly => tr("Voler à travers les murs", "Fly through walls"),
            Self::Dashes => tr("Dash à volonté", "Endless dashes"),
            Self::Hearts => tr("Rendre toutes les vies", "Refill all lives"),
            Self::Wings => tr("Ailes", "Wings"),
            Self::Bubble => tr("Bulle", "Bubble"),
            Self::Star => tr("Donner l'étoile", "Give the star"),
            Self::Fox => tr("Donner le feu de renard", "Give the fox fire"),
            Self::Ring => tr("Donner la ronde de flammes", "Give the flame ring"),
            Self::Thunder => tr("Lancer l'orage", "Call the storm"),
            Self::Wolf => tr("Loup", "Wolf"),
            Self::Start => tr("Lancer", "Start"),
            Self::GoTo => tr("Aller à", "Go to"),
            Self::Restart => tr("Recommencer le niveau", "Restart the level"),
            Self::KillFoes => tr("Battre tous les ennemis", "Beat all enemies"),
            Self::FreezeFoes => tr("Figer les ennemis", "Freeze enemies"),
            Self::BeatBoss => tr("Battre le boss", "Beat the boss"),
            Self::OpenMap => tr("Ouvrir toute la carte", "Open the whole map"),
            Self::Speed => tr("Vitesse du jeu", "Game speed"),
            Self::Step => tr("Avancer d'une image", "Advance one frame"),
            Self::Hitboxes => tr("Zones de contact", "Hitboxes"),
            Self::Infos => tr("Infos en direct", "Live info"),
            Self::Zoom => tr("Vue élargie", "Wider view"),
            Self::Reset => tr("Tout remettre à zéro", "Turn everything off"),
            Self::UnlockAll => tr("Tout débloquer", "Unlock everything"),
            Self::EraseSave => tr("Effacer la sauvegarde", "Erase the save"),
        }
    }

    /// Il agit sur la partie en cours.
    fn needs_play(self) -> bool {
        use Row::*;
        matches!(
            self,
            Hearts
                | Wings
                | Bubble
                | Star
                | Fox
                | Ring
                | Thunder
                | Wolf
                | GoTo
                | Restart
                | KillFoes
                | BeatBoss
                | Step
        )
    }
}

/// Ce qu'on demande a une ligne.
#[derive(Clone, Copy, PartialEq)]
enum Order {
    Press(Row),
    /// La valeur d'avant (-1) ou d'apres (1).
    Adjust(Row, i32),
}

#[derive(Resource)]
pub struct Debug {
    open: bool,
    tab: Tab,
    selected: usize,
    order: Option<Order>,
    /// Le panneau montre autre chose : il est a redessiner.
    stale: bool,
    /// Cette ligne change la sauvegarde : elle attend un deuxieme appui.
    asked: Option<Row>,

    invincible: bool,
    fly: bool,
    dashes: bool,
    freeze_foes: bool,
    open_map: bool,
    speed: u16,
    hitboxes: bool,
    infos: bool,
    zoom: u16,
    /// Le niveau a lancer, et l'endroit ou aller.
    level: usize,
    place: usize,
}

impl Default for Debug {
    fn default() -> Self {
        Self {
            open: false,
            tab: Tab::default(),
            selected: 0,
            order: None,
            stale: true,
            asked: None,
            invincible: false,
            fly: false,
            dashes: false,
            freeze_foes: false,
            open_map: false,
            speed: 100,
            hitboxes: false,
            infos: false,
            zoom: 100,
            level: 1,
            place: 0,
        }
    }
}

impl Debug {
    /// Rien ne le blesse, pas meme un trou.
    pub fn is_untouchable(&self) -> bool {
        self.invincible || self.fly
    }

    pub fn is_flying(&self) -> bool {
        self.fly
    }

    pub fn opens_map(&self) -> bool {
        self.open_map
    }

    /// Ce qui multiplie la vitesse du jeu.
    pub fn speed(&self) -> f32 {
        f32::from(self.speed) / 100.0
    }

    /// Ce qui est allume et fausse la partie, dans le bandeau.
    fn cheats(&self) -> Vec<String> {
        let mut list = Vec::new();
        let mut add = |on: bool, name: &str| {
            if on {
                list.push(name.to_string());
            }
        };
        add(self.invincible, tr("invincible", "invincible"));
        add(self.fly, tr("vol", "flying"));
        add(self.dashes, tr("dash à volonté", "endless dashes"));
        add(self.freeze_foes, tr("ennemis figés", "frozen enemies"));
        add(self.open_map, tr("carte ouverte", "open map"));
        let speed = format!("{} {} %", tr("vitesse", "speed"), self.speed);
        add(self.speed != 100, &speed);
        list
    }

    fn show_tab(&mut self, tab: Tab) {
        (self.tab, self.selected, self.stale) = (tab, 0, true);
    }

    fn switch(&mut self, row: Row) {
        let value = match row {
            Row::Invincible => &mut self.invincible,
            Row::Fly => &mut self.fly,
            Row::Dashes => &mut self.dashes,
            Row::FreezeFoes => &mut self.freeze_foes,
            Row::OpenMap => &mut self.open_map,
            Row::Hitboxes => &mut self.hitboxes,
            Row::Infos => &mut self.infos,
            _ => return,
        };
        *value = !*value;
    }

    /// Tout s'eteint, mais le panneau reste ou il est.
    fn reset(&mut self) {
        *self = Self {
            open: self.open,
            tab: self.tab,
            selected: self.selected,
            level: self.level,
            ..default()
        };
    }

    /// Ce que montre la droite d'une ligne, et si c'est allume.
    fn value(&self, row: Row, player: &Player, level: &Level, levels: &Levels) -> Option<Value> {
        let switch = |on| Some(Value::Switch(on));
        let choice = |text: String| Some(Value::Choice(text));
        match row {
            Row::Invincible => switch(self.invincible),
            Row::Fly => switch(self.fly),
            Row::Dashes => switch(self.dashes),
            Row::Wings => switch(player.wings),
            Row::Bubble => switch(player.bubble),
            Row::Wolf => switch(player.wolf),
            Row::FreezeFoes => switch(self.freeze_foes),
            Row::OpenMap => switch(self.open_map),
            Row::Hitboxes => switch(self.hitboxes),
            Row::Infos => switch(self.infos),
            _ if self.asked == Some(row) => Some(Value::Question),
            Row::Speed => choice(format!("{} %", self.speed)),
            Row::Zoom => choice(format!("{} %", self.zoom)),
            Row::Start => {
                let name = levels.get(self.level).map_or("", |level| level.name());
                choice(format!("{}. {name}", self.level))
            }
            Row::GoTo => {
                let places = destinations(level);
                choice(places[self.place.min(places.len() - 1)].0.clone())
            }
            _ => None,
        }
    }
}

enum Value {
    Switch(bool),
    Choice(String),
    /// L'action attend d'etre confirmee.
    Question,
}

/// La valeur voisine, sans depasser les bouts.
fn neighbor<T: Copy + PartialEq>(values: &[T], current: T, by: i32) -> T {
    let index = values.iter().position(|&value| value == current);
    let last = values.len() as i32 - 1;
    values[(index.unwrap_or(0) as i32 + by).clamp(0, last) as usize]
}

/// Les endroits d'un niveau ou l'on peut se rendre, du depart au drapeau.
fn destinations(level: &Level) -> Vec<(String, Vec2)> {
    let mut places = vec![(tr("Départ", "Start").to_string(), level.start)];
    let checkpoints = level.items.iter().filter(|i| i.0 == Item::Checkpoint);
    let mut checkpoints: Vec<Vec2> = checkpoints.map(|item| item.1).collect();
    checkpoints.sort_by(|a, b| a.x.total_cmp(&b.x));
    for (i, place) in checkpoints.into_iter().enumerate() {
        places.push((format!("{} {}", tr("Étape", "Checkpoint"), i + 1), place));
    }
    let secret = level.portals.iter().find(|(_, exit)| level.is_dark(exit.x));
    if let Some(&(_, exit)) = secret {
        places.push((tr("Salle sombre", "Dark room").to_string(), exit));
    }
    let mut pipes = level.pipes.iter();
    if let Some(&(_, inside)) = pipes.find(|(_, inside)| level.hidden_at(inside.x).is_some()) {
        places.push((tr("Niveau caché", "Hidden level").to_string(), inside));
    }
    if let Some(boss) = &level.boss {
        places.push(("Boss".to_string(), boss.doorstep()));
    }
    let flag = level.flag - Vec2::X * 3.0 * TILE;
    places.push((tr("Drapeau", "Flag").to_string(), flag));
    places
}

/// L'endroit libre le plus proche, au-dessus.
fn settle(level: &Level, place: Vec2) -> Vec2 {
    let top = level.height as f32 * TILE;
    let mut free = place;
    while is_stuck(free, PLAYER_SIZE, level) {
        free.y += TILE / 2.0;
        if free.y > top {
            return level.spawn;
        }
    }
    free
}

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Debug>()
            .add_systems(Startup, (spawn_tag, spawn_infos))
            .add_systems(
                PreUpdate,
                (read_input, apply_order)
                    .chain()
                    .after(InputSystems)
                    .after(read_pads),
            )
            .add_systems(
                Update,
                (
                    (draw_panel, light_rows).chain(),
                    update_tag,
                    update_infos,
                    widen_view
                        .after(camera_follow)
                        .before(crate::background::scroll_background)
                        .run_if(not(in_state(AppState::Editor))),
                    draw_hitboxes.after(camera_follow),
                    (mark_debugged, refill_dashes, fly)
                        .before(player_movement)
                        .run_if(in_state(AppState::Playing))
                        .run_if(time_flows),
                ),
            );
    }
}

/// Faux quand le panneau fige le jeu.
pub fn time_flows(time: Res<Time>) -> bool {
    !time.delta().is_zero()
}

pub fn is_on_foot(debug: Res<Debug>) -> bool {
    !debug.fly
}

pub fn foes_move(debug: Res<Debug>) -> bool {
    !debug.freeze_foes
}

/// Cmd sur Mac, Ctrl + Maj ailleurs : le debut des raccourcis de debug.
pub fn shortcut(keys: &ButtonInput<KeyCode>) -> bool {
    if cfg!(target_os = "macos") {
        keys.any_pressed(SUPER)
    } else {
        // Ctrl seul peut servir a sauter en courant vers la droite.
        keys.any_pressed(CONTROL) && keys.any_pressed(SHIFT)
    }
}

/// Ouvert, le panneau garde pour lui le clavier, la souris et la manette.
#[allow(clippy::too_many_arguments)]
pub fn read_input(
    mut messages: ResMut<Messages<KeyboardInput>>,
    mut cursor: Local<MessageCursor<KeyboardInput>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut pad: ResMut<Pad>,
    mut time: ResMut<Time<Virtual>>,
    rebinding: Res<Rebinding>,
    state: Res<State<AppState>>,
    game: Res<Game>,
    mut debug: ResMut<Debug>,
) {
    let pressed: Vec<(KeyCode, bool)> = cursor
        .read(&messages)
        .filter(|event| event.state.is_pressed())
        .map(|event| (event.key_code, event.repeat))
        .collect();
    let was_open = debug.open;
    if shortcut(&keys) && rebinding.target.is_none() {
        // Ce D ne doit ni deplacer le heros, ni changer un reglage.
        keys.reset(KeyCode::KeyD);
        if pressed.contains(&(KeyCode::KeyD, false)) && *state.get() != AppState::Splash {
            debug.open = !debug.open;
            debug.stale = true;
            if debug.open && game.level < CUSTOM {
                debug.level = game.level;
            }
        }
    }
    if was_open && debug.open {
        let count = debug.tab.rows().len();
        let row = debug.tab.rows()[debug.selected];
        let mut down = pad.step.y;
        let mut right = pad.step.x;
        let mut turn = pad.turn;
        let mut press = pad.confirm;
        let mut close = pad.back;
        for (key, repeat) in pressed {
            match key {
                KeyCode::ArrowDown => down = 1,
                KeyCode::ArrowUp => down = -1,
                KeyCode::ArrowRight => right = 1,
                KeyCode::ArrowLeft => right = -1,
                KeyCode::Tab => turn = if keys.any_pressed(SHIFT) { -1 } else { 1 },
                // Maintenue, elle fait defiler les images une a une.
                KeyCode::Enter | KeyCode::Space => press |= !repeat || row == Row::Step,
                KeyCode::Escape => close = true,
                _ => {}
            }
        }
        if close {
            debug.open = false;
            debug.stale = true;
        } else if turn != 0 {
            let tab = debug.tab.turned(turn);
            debug.show_tab(tab);
        } else if down != 0 {
            debug.selected = (debug.selected + count).saturating_add_signed(down as isize) % count;
        } else if right != 0 {
            debug.order = Some(Order::Adjust(row, right));
        } else if press {
            debug.order = Some(Order::Press(row));
        }
    }
    if was_open || debug.open {
        messages.clear();
        let used: Vec<KeyCode> = keys
            .get_pressed()
            .chain(keys.get_just_pressed())
            .copied()
            .filter(|key| !SUPER.contains(key) && !CONTROL.contains(key) && !SHIFT.contains(key))
            .collect();
        for key in used {
            keys.reset(key);
        }
        mouse.reset_all();
        pad.silence();
    }
    if debug.open && !time.is_paused() {
        time.pause();
    } else if !debug.open && time.is_paused() {
        time.unpause();
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn apply_order(
    mut commands: Commands,
    mut debug: ResMut<Debug>,
    (mut virtual_time, mut time): (ResMut<Time<Virtual>>, ResMut<Time>),
    (state, mut next): (Res<State<AppState>>, ResMut<NextState<AppState>>),
    (on_title, level_time): (Option<Res<OnTitle>>, Res<LevelTime>),
    settings: Res<Settings>,
    levels: Res<Levels>,
    mut game: ResMut<Game>,
    level: Option<ResMut<Level>>,
    hero: Option<Single<(&mut Transform, &mut Velocity, &mut Player), Without<Enemy>>>,
    mut foes: Query<(Entity, &Look, &mut Sprite), With<Enemy>>,
) {
    // Partir ailleurs, ou fermer le panneau, vaut un non.
    let selected = debug.tab.rows()[debug.selected];
    if debug
        .asked
        .is_some_and(|row| !debug.open || row != selected)
    {
        (debug.asked, debug.stale) = (None, true);
    }
    if debug.order.is_none() {
        return;
    }
    let Some(order) = debug.order.take() else {
        return;
    };
    debug.stale = true;
    let (Some(mut level), Some(hero)) = (level, hero) else {
        return;
    };
    let (mut transform, mut velocity, mut player) = hero.into_inner();
    let (row, by) = match order {
        Order::Press(row) => (row, 0),
        Order::Adjust(row, by) => (row, by),
    };
    let state = state.get().clone();
    let playing = matches!(state, AppState::Playing | AppState::Paused)
        && on_title.is_none_or(|title| !title.0)
        && game.status == Status::Playing
        && player.death.is_none();
    if by != 0 {
        match row {
            Row::Start => {
                let count = levels.names().count() as i32;
                debug.level = (debug.level as i32 + by - 1).rem_euclid(count) as usize + 1;
            }
            Row::GoTo => {
                let count = destinations(&level).len() as i32;
                debug.place = (debug.place as i32 + by).rem_euclid(count) as usize;
            }
            Row::Speed => debug.speed = neighbor(&SPEEDS, debug.speed, by),
            Row::Zoom => debug.zoom = neighbor(&ZOOMS, debug.zoom, by),
            _ => {}
        }
    }
    // Un interrupteur se bascule de toutes les facons, une action se valide.
    let is_switch = debug.value(row, &player, &level, &levels);
    let is_switch = matches!(is_switch, Some(Value::Switch(_)));
    if (by != 0 && !is_switch) || (row.needs_play() && !playing) {
        if playing && !debug.cheats().is_empty() {
            game.debugged = true;
        }
        return;
    }

    let cheats = row.needs_play();
    match row {
        Row::Fly => {
            debug.fly = !debug.fly;
            if !debug.fly && playing {
                let place = settle(&level, transform.translation.truncate());
                transform.translation = place.extend(transform.translation.z);
            }
        }
        Row::Invincible
        | Row::Dashes
        | Row::FreezeFoes
        | Row::OpenMap
        | Row::Hitboxes
        | Row::Infos => {
            debug.switch(row);
            // Les niveaux s'ouvrent ou se referment tout de suite.
            if row == Row::OpenMap && state == AppState::LevelSelect {
                next.set(AppState::LevelSelect);
            }
        }
        Row::Hearts => game.lives = game.difficulty.lives(),
        Row::Wings => player.wings = !player.wings,
        Row::Bubble => player.bubble = !player.bubble,
        Row::Star => player.star = STAR_TIME,
        Row::Fox => player.shots = SHOTS,
        Row::Ring => player.ring = RING_TIME,
        Row::Thunder => player.thunder = true,
        Row::Wolf if player.wolf => player.become_fox(),
        Row::Wolf => player.become_wolf(),
        Row::KillFoes => {
            for (entity, look, mut sprite) in &mut foes {
                squash(&mut commands, entity, look, &mut sprite);
            }
            for plant in &mut level.plants {
                plant.defeat();
            }
            for ghost in &mut level.ghosts {
                ghost.defeat();
            }
        }
        Row::BeatBoss => {
            if let Some(boss) = &mut level.boss {
                boss.give_up();
            }
        }
        Row::GoTo => {
            let places = destinations(&level);
            let place = settle(&level, places[debug.place.min(places.len() - 1)].1);
            transform.translation = place.extend(transform.translation.z);
            velocity.0 = Vec2::ZERO;
            (player.dash, player.pound, player.crushed) = (0.0, None, false);
            player.riding = None;
            if let Some(scroll) = &mut level.scroll {
                scroll.restart(place, level_time.seconds());
            }
        }
        Row::Step => {
            virtual_time.advance_by(FRAME);
            *time = virtual_time.as_generic();
        }
        Row::Restart => {
            game.restart_level(settings.difficulty);
            start(&mut commands, &mut next, &mut debug);
        }
        Row::Start => {
            // Ailleurs, un autre ecran attend la suite.
            let busy = matches!(
                state,
                AppState::Transition | AppState::Story | AppState::Editor
            );
            if !busy {
                let save = Save::load(&levels);
                *game = Game::from_map(debug.level, save.as_ref(), false).on(settings.difficulty);
                game.debugged = true;
                start(&mut commands, &mut next, &mut debug);
            }
        }
        Row::Reset => {
            let place = settle(&level, transform.translation.truncate());
            if debug.fly && playing {
                transform.translation = place.extend(transform.translation.z);
            }
            debug.reset();
        }
        Row::UnlockAll | Row::EraseSave if debug.asked != Some(row) => debug.asked = Some(row),
        Row::UnlockAll | Row::EraseSave => {
            if row == Row::UnlockAll {
                commands.run_system_cached(unlock_everything);
            } else {
                commands.run_system_cached(erase_progress);
            }
            // La partie en cours ne doit rien reecrire.
            game.debugged = true;
            (debug.asked, debug.open) = (None, false);
            // Ces ecrans-la menent deja ailleurs, sans la partie.
            if !matches!(
                state,
                AppState::Transition | AppState::Story | AppState::Editor
            ) {
                next.set(AppState::MainMenu);
            }
        }
        // Un clic passe a la valeur suivante, puis revient a la premiere.
        Row::Speed => {
            let next = neighbor(&SPEEDS, debug.speed, 1);
            debug.speed = if next == debug.speed { SPEEDS[0] } else { next };
        }
        Row::Zoom => {
            let next = neighbor(&ZOOMS, debug.zoom, 1);
            debug.zoom = if next == debug.zoom { ZOOMS[0] } else { next };
        }
    }
    if playing && (cheats || !debug.cheats().is_empty()) {
        game.debugged = true;
    }
}

/// Le niveau commence, et le panneau se ferme pour le montrer.
fn start(commands: &mut Commands, next: &mut NextState<AppState>, debug: &mut Debug) {
    fade::start_level(commands, next);
    (debug.open, debug.place) = (false, 0);
}

/// Eteindre une triche en cours de niveau ne suffit pas a l'effacer.
fn mark_debugged(debug: Res<Debug>, mut game: ResMut<Game>) {
    if !game.debugged && !debug.cheats().is_empty() {
        game.debugged = true;
    }
}

fn refill_dashes(debug: Res<Debug>, mut player: Single<&mut Player>) {
    if debug.dashes {
        player.refill_dashes();
    }
}

/// Remplace `player_movement` : il va partout, sans rien toucher.
#[allow(clippy::too_many_arguments)]
fn fly(
    time: Res<Time>,
    debug: Res<Debug>,
    game: Res<Game>,
    keys: Res<ButtonInput<KeyCode>>,
    pad: Res<Pad>,
    settings: Res<Settings>,
    level: Res<Level>,
    hero: Single<(&mut Transform, &mut Velocity, &mut Player)>,
) {
    let (mut transform, mut velocity, mut player) = hero.into_inner();
    if !debug.fly || game.status != Status::Playing || player.death.is_some() {
        return;
    }
    let held = |key: GameKey, arrow: KeyCode| {
        i32::from(keys.any_pressed(settings.keys(key)) || keys.pressed(arrow)) as f32
    };
    let direction = Vec2::new(
        held(GameKey::Right, KeyCode::ArrowRight) - held(GameKey::Left, KeyCode::ArrowLeft)
            + pad.direction,
        held(GameKey::Jump, KeyCode::ArrowUp)
            - held(GameKey::Pound, KeyCode::ArrowDown)
            - pad.held.y as f32,
    )
    .clamp(Vec2::NEG_ONE, Vec2::ONE);
    let speed = if keys.any_pressed(SHIFT) {
        FAST_FLIGHT
    } else {
        FLIGHT
    };
    let place = transform.translation.truncate() + direction * speed * step(&time);
    let half = PLAYER_SIZE / 2.0;
    let end = Vec2::new(level.width as f32, level.height as f32) * TILE - half;
    let place = place.clamp(Vec2::new(half.x, BOTTOM + TILE), end);
    transform.translation = place.extend(transform.translation.z);
    velocity.0 = Vec2::ZERO;
    if direction.x != 0.0 {
        player.facing_left = direction.x < 0.0;
    }
    player.float();
}

// --- Affichage ---

#[derive(Component)]
struct Panel;

/// Une ligne du panneau, par son ordre.
#[derive(Component)]
struct Line(usize);

#[allow(clippy::too_many_arguments)]
fn draw_panel(
    mut commands: Commands,
    mut debug: ResMut<Debug>,
    art: Res<UiArt>,
    old: Query<Entity, With<Panel>>,
    player: Option<Single<&Player>>,
    level: Option<Res<Level>>,
    levels: Res<Levels>,
    game: Res<Game>,
) {
    if !debug.stale {
        return;
    }
    debug.stale = false;
    for panel in &old {
        commands.entity(panel).despawn();
    }
    let (Some(player), Some(level)) = (player, level) else {
        return;
    };
    if !debug.open {
        return;
    }
    commands
        .spawn((
            Panel,
            // Devant tout. Il couvre l'ecran : rien d'autre n'est cliquable.
            GlobalZIndex(20),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::Center,
                padding: UiRect::right(Val::Px(16.0)),
                ..default()
            },
        ))
        .with_children(|screen| {
            screen
                .spawn((framed(art.panel.clone()), Node::default()))
                .with_children(|frame| {
                    frame
                        .spawn(Node {
                            width: Val::Px(500.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            padding: UiRect::all(Val::Px(24.0)),
                            ..default()
                        })
                        .with_children(|panel| {
                            spawn_tabs(panel, debug.tab);
                            for (index, &row) in debug.tab.rows().iter().enumerate() {
                                let value = debug.value(row, &player, &level, &levels);
                                spawn_row(panel, index, row, value);
                            }
                            let (text, color) = if game.debugged {
                                let text = tr(
                                    "Ce niveau ne sera pas enregistré",
                                    "This level will not be saved",
                                );
                                (text, Color::srgb(1.0, 0.45, 0.45))
                            } else {
                                let text = tr(
                                    "Flèches, Entrée, Tab ; Échap ferme",
                                    "Arrows, Enter, Tab; Esc closes",
                                );
                                (text, GREY)
                            };
                            let margin = Node {
                                margin: UiRect::top(Val::Px(8.0)),
                                ..default()
                            };
                            panel.spawn((label(text, SMALL, color), margin));
                        });
                });
        });
}

fn spawn_tabs(panel: &mut ChildSpawnerCommands, open: Tab) {
    panel
        .spawn(Node {
            column_gap: Val::Px(8.0),
            margin: UiRect::bottom(Val::Px(8.0)),
            ..default()
        })
        .with_children(|tabs| {
            for tab in Tab::ALL {
                let color = if tab == open { CHOSEN } else { PLAIN };
                tabs.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(color),
                    children![(label(tab.name(), MEDIUM, Color::WHITE), Pickable::IGNORE)],
                ))
                .observe(move |_: On<PointerPress>, mut debug: ResMut<Debug>| debug.show_tab(tab));
            }
        });
}

fn spawn_row(panel: &mut ChildSpawnerCommands, index: usize, row: Row, value: Option<Value>) {
    let mut line = panel.spawn((
        Line(index),
        Node {
            height: Val::Px(32.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::horizontal(Val::Px(10.0)),
            ..default()
        },
        BackgroundColor(PLAIN),
    ));
    // Seulement quand la souris bouge : posee la, elle laisse faire le clavier.
    line.observe(move |_: On<PointerMove>, mut debug: ResMut<Debug>| {
        if debug.selected != index {
            debug.selected = index;
        }
    })
    .observe(move |_: On<PointerPress>, mut debug: ResMut<Debug>| {
        debug.selected = index;
        debug.order = Some(Order::Press(row));
    })
    .with_children(|line| {
        line.spawn((label(row.name(), SMALL, Color::WHITE), Pickable::IGNORE));
        match value {
            Some(Value::Switch(on)) => {
                let (text, color) = if on {
                    (tr("OUI", "ON"), GREEN)
                } else {
                    (tr("non", "off"), GREY)
                };
                line.spawn((label(text, SMALL, color), Pickable::IGNORE));
            }
            Some(Value::Choice(text)) => {
                line.spawn((
                    Node {
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|choice| {
                    spawn_arrow(choice, row, -1);
                    choice.spawn((label(&text, SMALL, Color::WHITE), Pickable::IGNORE));
                    spawn_arrow(choice, row, 1);
                });
            }
            Some(Value::Question) => {
                let text = tr("Sûr ? Valider encore", "Sure? Press again");
                let color = Color::srgb(1.0, 0.45, 0.45);
                line.spawn((label(text, SMALL, color), Pickable::IGNORE));
            }
            None => {}
        }
    });
}

fn spawn_arrow(choice: &mut ChildSpawnerCommands, row: Row, by: i32) {
    let text = if by < 0 { "<" } else { ">" };
    choice
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                ..default()
            },
            children![(label(text, SMALL, Color::WHITE), Pickable::IGNORE)],
        ))
        .observe(
            move |mut press: On<PointerPress>, mut debug: ResMut<Debug>| {
                // Pas la ligne, qui lancerait le niveau.
                press.propagate(false);
                debug.order = Some(Order::Adjust(row, by));
            },
        );
}

fn light_rows(debug: Res<Debug>, mut lines: Query<(&Line, &mut BackgroundColor)>) {
    for (line, mut color) in &mut lines {
        let wanted = if line.0 == debug.selected {
            CHOSEN
        } else {
            PLAIN
        };
        color.set_if_neq(BackgroundColor(wanted));
    }
}

/// Le bandeau : sous la barre d'avancement pendant le jeu, dans un coin a
/// l'accueil.
#[derive(Component)]
struct Tag;

#[derive(Component)]
struct TagText;

fn spawn_tag(mut commands: Commands) {
    commands.spawn((
        Tag,
        GlobalZIndex(2),
        Node {
            // Montre par `update_tag`.
            display: Display::None,
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            ..default()
        },
        children![(
            Node {
                padding: UiRect::axes(Val::Px(16.0), Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(RED),
            children![(TagText, label("", SMALL, Color::WHITE), Pickable::IGNORE)],
            Pickable::IGNORE,
        )],
        Pickable::IGNORE,
    ));
}

/// Affiche ce qui est allume. Une fois tout eteint, la partie ne compte
/// toujours pas : le chrono reste rouge, et l'ecran de fin le dit.
fn update_tag(
    debug: Res<Debug>,
    on_title: Res<OnTitle>,
    mut tag: Single<&mut Node, With<Tag>>,
    mut text: Single<&mut Text, With<TagText>>,
) {
    let cheats = debug.cheats();
    let (top, bottom, justify_content) = if on_title.0 {
        (Val::Auto, Val::Px(12.0), JustifyContent::FlexStart)
    } else {
        (Val::Px(88.0), Val::Auto, JustifyContent::Center)
    };
    let node = Node {
        display: if cheats.is_empty() {
            Display::None
        } else {
            Display::Flex
        },
        top,
        bottom,
        justify_content,
        padding: UiRect::left(Val::Px(if on_title.0 { 12.0 } else { 0.0 })),
        ..tag.clone()
    };
    tag.set_if_neq(node);
    let wanted = format!("DEBUG : {}", cheats.join(", "));
    if text.0 != wanted {
        text.0 = wanted;
    }
}

#[derive(Component)]
struct Infos;

fn spawn_infos(mut commands: Commands) {
    commands.spawn((
        Infos,
        label("", SMALL, Color::WHITE),
        GlobalZIndex(3),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            left: Val::Px(16.0),
            // Sous le compteur de feux de renard.
            top: Val::Px(156.0),
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.04, 0.08, 0.75)),
        Pickable::IGNORE,
    ));
}

#[allow(clippy::too_many_arguments)]
fn update_infos(
    debug: Res<Debug>,
    on_title: Res<OnTitle>,
    diagnostics: Res<DiagnosticsStore>,
    game: Res<Game>,
    level: Option<Res<Level>>,
    level_time: Res<LevelTime>,
    hero: Option<Single<(&Transform, &Velocity, &Player)>>,
    foes: Query<(), With<Enemy>>,
    everything: Query<Entity>,
    infos: Single<(&mut Node, &mut Text), With<Infos>>,
) {
    let (mut node, mut text) = infos.into_inner();
    let shown = debug.infos && !on_title.0;
    let display = if shown { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
    let (true, Some(level), Some(hero)) = (shown, level, hero) else {
        return;
    };
    let (transform, velocity, player) = hero.into_inner();
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|fps| fps.smoothed())
        .unwrap_or(0.0);
    let place = transform.translation;
    let cell = (place.truncate() / TILE).floor();
    let mut lines = vec![
        format!("{fps:.0} FPS"),
        format!(
            "{} {}   {:.2} s",
            tr("Niveau", "Level"),
            game.level,
            level_time.seconds()
        ),
        format!("Position {:.1} ; {:.1}", place.x, place.y),
        format!("{} {} ; {}", tr("Case", "Cell"), cell.x, cell.y),
        format!(
            "{} {:.0} ; {:.0}",
            tr("Vitesse", "Speed"),
            velocity.0.x,
            velocity.0.y
        ),
        format!("{} {}", tr("État :", "State:"), posture(player)),
        format!(
            "{} {}   {} {}",
            tr("Ennemis", "Enemies"),
            foes.iter().count(),
            tr("Entités", "Entities"),
            everything.iter().count()
        ),
    ];
    if let Some(boss) = &level.boss {
        lines.push(format!("Boss {}", boss.status()));
    }
    let wanted = lines.join("\n");
    if text.0 != wanted {
        text.0 = wanted;
    }
}

fn posture(player: &Player) -> &'static str {
    if player.death.is_some() {
        tr("touché", "hit")
    } else if player.dash > 0.0 {
        "dash"
    } else if player.pound.is_some() {
        tr("attaque vers le bas", "ground pound")
    } else if player.gliding {
        tr("glissade", "slide")
    } else if player.is_hanging() {
        tr("à une corde", "on a rope")
    } else if player.sliding {
        tr("contre un mur", "on a wall")
    } else if player.grounded {
        tr("au sol", "on the ground")
    } else {
        tr("en l'air", "in the air")
    }
}

/// `camera_follow` remet la bonne taille a chaque image.
fn widen_view(
    debug: Res<Debug>,
    on_title: Res<OnTitle>,
    mut camera: Single<&mut Projection, With<GameCamera>>,
) {
    if debug.zoom == 100 || on_title.0 {
        return;
    }
    if let Projection::Orthographic(ortho) = &mut **camera
        && let ScalingMode::FixedVertical { viewport_height } = &mut ortho.scaling_mode
    {
        *viewport_height *= f32::from(debug.zoom) / 100.0;
    }
}

/// Vert : Kitsu. Rouge : ce qui blesse. Blanc : ce qui se prend. Bleu : les
/// plateformes.
#[allow(clippy::too_many_arguments)]
fn draw_hitboxes(
    debug: Res<Debug>,
    on_title: Res<OnTitle>,
    state: Res<State<AppState>>,
    level: Option<Res<Level>>,
    time: Res<LevelTime>,
    hero: Option<Single<&Transform, With<Player>>>,
    items: Query<(&Transform, &Item)>,
    foes: Query<&Enemy>,
    mut gizmos: Gizmos,
) {
    let game = matches!(state.get(), AppState::Playing | AppState::Paused);
    let (true, Some(level), Some(hero)) = (debug.hitboxes && !on_title.0 && game, level, hero)
    else {
        return;
    };
    let now = time.seconds();
    let hero = hero.translation.truncate();
    // Trois traits cote a cote : un seul se voit mal. Et un bord noir, pour le
    // rouge sur la lave.
    let mut draw = |(center, size): (Vec2, Vec2), color: Color| {
        for edge in [-1.8, -1.2, -0.6] {
            gizmos.rect_2d(center, size - 2.0 * edge, Color::BLACK);
        }
        for inset in [0.0, 0.6, 1.2] {
            gizmos.rect_2d(center, size - 2.0 * inset, color);
        }
    };
    let red = Color::srgb(1.0, 0.15, 0.2);
    for (place, item) in &items {
        let area = (place.translation.truncate(), item.size());
        draw(area, Color::WHITE);
    }
    for (index, platform) in level.platforms.iter().enumerate() {
        if level.platform_present(&level.touched, index, now) {
            let top = level.platform_top(&level.touched, index, now);
            draw(ledge(platform, top), Color::srgb(0.3, 0.75, 1.0));
        }
    }
    for hazard in &level.hazards {
        if let Some(area) = hazard
            .area(now)
            .filter(|_| !level.is_shattered(hazard, now))
        {
            draw(area, red);
        }
    }
    for foe in &foes {
        draw((foe.position, foe.size()), red);
        let stone = foe.boulder.as_ref().and_then(|boulder| boulder.area());
        let bomb = foe.bomb.as_ref().map(|bomb| (bomb.position, bomb::SIZE));
        for area in foe.seed_area().into_iter().chain(stone).chain(bomb) {
            draw(area, red);
        }
    }
    for area in level.icicles.iter().filter_map(|icicle| icicle.area()) {
        draw(area, red);
    }
    for area in level.ghosts.iter().filter_map(|ghost| ghost.area()) {
        draw(area, red);
    }
    for plant in &level.plants {
        for area in plant.area().into_iter().chain(plant.fire_area()) {
            draw(area, red);
        }
    }
    for area in level.boss.iter().flat_map(|boss| boss.areas()) {
        draw(area, red);
    }
    draw((hero, PLAYER_SIZE), Color::srgb(0.2, 1.0, 0.3));
    for (center, reach) in level.mines.iter().map(|mine| mine.blast()) {
        gizmos.circle_2d(center, reach, red);
    }
}

/// Seul le dessus d'une plateforme compte.
fn ledge(platform: &Platform, top: Vec2) -> (Vec2, Vec2) {
    let size = Vec2::new(platform.width, 4.0);
    (top - Vec2::Y * size.y / 2.0, size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_cheats_spoil_a_level() {
        let mut debug = Debug::default();
        debug.switch(Row::Hitboxes);
        debug.switch(Row::Infos);
        debug.zoom = 200;
        assert!(debug.cheats().is_empty());
        for row in [Row::Invincible, Row::Dashes, Row::FreezeFoes, Row::OpenMap] {
            debug.switch(row);
        }
        debug.speed = 50;
        assert_eq!(debug.cheats().len(), 5);
        debug.reset();
        assert!(debug.cheats().is_empty() && !debug.hitboxes && debug.zoom == 100);
    }

    #[test]
    fn choices_stop_at_both_ends() {
        assert_eq!(neighbor(&SPEEDS, 100, 1), 150);
        assert_eq!(neighbor(&SPEEDS, 200, 1), 200);
        assert_eq!(neighbor(&SPEEDS, 10, -1), 10);
        assert_eq!(Tab::Hero.turned(-1), Tab::Tools);
    }

    /// On arrive toujours a un endroit libre, dans tous les niveaux.
    #[test]
    fn every_destination_is_free() {
        let levels = Levels::load();
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            let places = destinations(&level);
            assert!(places.len() >= 2);
            for (name, wanted) in places {
                let place = settle(&level, wanted);
                assert!(!is_stuck(place, PLAYER_SIZE, &level), "{number} {name}");
                assert!(place.distance(wanted) < 4.0 * TILE, "{number} {name}");
                assert!(!level.is_won(place), "{number} {name}");
            }
        }
    }
}
