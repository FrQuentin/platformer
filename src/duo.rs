//! "A deux" : ouvrir sa partie a un ami, ou rejoindre la sienne. Le salon et
//! les invitations sont dans steam.rs, les messages dans net.rs.

use bevy::prelude::*;
use lightyear::prelude::{
    Linked, Linking, PeerId, UnlinkReason, Unlinked, client::Connected, server::Server,
};
use steamworks::{LobbyId, SteamId};

use crate::{
    editor::{self, icon_image},
    fade,
    game::{Game, Status},
    gamepad::{Pad, spawn_menu_bar},
    hero::pose,
    lang::tr,
    menu::{Action, AppState, Selection, add_image, add_sized_button},
    mirror::Screen,
    net::{self, Expected, Guest, Session, Welcomed},
    physics::step,
    results::{CREAM, Clock, GOLD, How, SCREEN, add_ribbon, at, enter, play, sized},
    scene::open_decor,
    shop::{Doll, OutfitArt, spawn_doll},
    steam::{self, Lobby, News, Steam},
    ui::{MEDIUM, UiArt, framed, label},
};

/// Un bouton de cet ecran.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Choice {
    /// Ouvre l'ecran.
    Open,
    Host,
    Invite,
    /// L'ami est la : vers la carte, sans fermer la partie.
    Play,
    /// L'invite retourne dans le niveau de l'hote.
    Back,
    /// Le numero du salon d'un ami.
    Join(u64),
    /// Ferme la partie, ou n'attend plus.
    Leave,
}

/// Le temps laisse a l'invite pour atteindre l'hote, en plusieurs essais : Steam
/// abandonne chacun au bout de dix secondes.
const REACH: f32 = 45.0;
/// Entre deux essais.
const REST: f32 = 1.0;
/// Au-dela, un essai n'aboutira plus.
const STUCK: f32 = 13.0;
/// Le nombre d'essais de l'hote pour ouvrir sa porte.
const TRIES: u32 = 4;
/// Entre deux regards sur les parties des amis.
const LOOK: f32 = 2.0;
/// Les parties d'amis montrees.
const MOST: usize = 3;

const PIXEL: f32 = 4.0;
const ABOVE: f32 = 60.0;
const SKY: Color = Color::srgb_u8(42, 34, 82);
const FEET: f32 = 464.0;
const HOME: f32 = 200.0;
/// L'ami arrive par la droite.
const FRIEND: f32 = SCREEN.x - HOME;
const SPEED: f32 = 520.0;
const SHEET: Rect = Rect {
    min: Vec2::new(320.0, 176.0),
    max: Vec2::new(960.0, 290.0),
};
const BUTTONS: f32 = 306.0;
const BUTTON: Vec2 = Vec2::new(560.0, 52.0);
const GAP: f32 = 10.0;

/// Ou en est la partie a deux.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Stage {
    #[default]
    Alone,
    /// Steam prepare le salon.
    Opening,
    Hosting(LobbyId),
    Entering(LobbyId),
    /// Dans le salon de l'hote, depuis ce temps. `reached` : le lien est fait.
    Joining {
        lobby: LobbyId,
        host: SteamId,
        waited: f32,
        reached: bool,
    },
}

impl Stage {
    fn lobby(self) -> Option<LobbyId> {
        match self {
            Self::Hosting(lobby) | Self::Entering(lobby) | Self::Joining { lobby, .. } => {
                Some(lobby)
            }
            Self::Alone | Self::Opening => None,
        }
    }
}

#[derive(Resource, Default)]
struct Party {
    stage: Stage,
    /// L'ami est au bout du fil.
    friend: Option<String>,
    /// Pourquoi ca n'a pas marche.
    problem: Option<&'static str>,
    /// La raison donnee par Steam, a nous envoyer.
    detail: Option<String>,
    /// Une invitation acceptee, en attendant d'etre sur cet ecran.
    called: Option<LobbyId>,
    /// L'hote est dans un niveau : on peut y retourner.
    open: bool,
    /// Les parties ouvertes des amis.
    parties: Vec<(String, LobbyId)>,
}

impl Party {
    /// La partie continue-t-elle, en allant la ?
    fn goes_on(&self, state: &AppState) -> bool {
        match self.stage {
            Stage::Hosting(_) => self.friend.is_some() && *state == AppState::LevelSelect,
            Stage::Joining { reached, .. } => reached && *state == AppState::Visiting,
            _ => false,
        }
    }
}

#[derive(Component)]
struct Meeting;

/// Le texte et les boutons, refaits quand quelque chose change.
#[derive(Component)]
struct Board;

/// Le texte d'un bouton, ce qu'il fait (rien : il ramene a l'accueil), et son
/// icone.
type Line = (String, Option<Choice>, usize);

/// Ce que montre le panneau.
#[derive(Component, Clone, PartialEq, Debug)]
struct Shown {
    text: String,
    choices: Vec<Line>,
}

#[derive(Component)]
struct Walker {
    x: f32,
    friend: bool,
}

pub struct DuoPlugin;

impl Plugin for DuoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Party>()
            .add_systems(OnEnter(AppState::Duo), spawn_duo)
            .add_systems(
                Update,
                (
                    (
                        (read_news, answer_call),
                        press,
                        follow,
                        keep_journal,
                        look_for_parties.run_if(in_state(AppState::Duo)),
                    )
                        .chain()
                        .run_if(resource_exists::<Steam>),
                    (advance.before(play), walk, show)
                        .chain()
                        .run_if(in_state(AppState::Duo)),
                )
                    .chain(),
            )
            .add_systems(Update, come_back.run_if(in_state(AppState::Visiting)))
            .add_systems(
                OnExit(AppState::Duo),
                leave.run_if(resource_exists::<Steam>),
            );
    }
}

type Sessions<'w, 's> = Query<'w, 's, (Entity, Has<Server>), With<Session>>;
type Guests<'w, 's> = Query<'w, 's, Entity, Guest>;

/// Ferme tout ce qui est ouvert.
fn end(
    party: &mut Party,
    steam: &Steam,
    commands: &mut Commands,
    (sessions, guests): (&Sessions, &Guests),
) {
    net::close(commands, sessions, guests);
    if let Some(lobby) = party.stage.lobby() {
        steam.leave(lobby);
    }
    party.stage = Stage::Alone;
    party.friend = None;
}

/// L'hote emmene son ami sur la carte ; partir ailleurs ferme la partie.
fn leave(
    mut party: ResMut<Party>,
    state: Res<State<AppState>>,
    steam: Res<Steam>,
    mut commands: Commands,
    (sessions, guests): (Sessions, Guests),
) {
    if party.goes_on(state.get()) {
        return;
    }
    end(&mut party, &steam, &mut commands, (&sessions, &guests));
    party.problem = None;
    party.detail = None;
}

/// Il quitte le niveau de l'hote, ou l'hote le quitte : retour a cet ecran, d'ou
/// il peut revenir. Echap y mene aussi.
fn come_back(
    party: Res<Party>,
    screen: Res<Screen>,
    keys: Res<ButtonInput<KeyCode>>,
    pad: Res<Pad>,
    mut next: ResMut<NextState<AppState>>,
) {
    let leaves = keys.just_pressed(KeyCode::Escape) || pad.pause;
    let there = matches!(party.stage, Stage::Joining { reached: true, .. });
    if leaves || !there || !screen.is_open() {
        next.set(AppState::Duo);
    }
}

fn read_news(mut party: ResMut<Party>, steam: Res<Steam>, mut commands: Commands) {
    for news in steam.take_news() {
        match news {
            News::Called(lobby) => party.called = Some(lobby),
            News::Opened(lobby) if party.stage == Stage::Opening => match lobby {
                Some(lobby) => {
                    steam.label(lobby);
                    net::host(&mut commands, steam::door());
                    party.stage = Stage::Hosting(lobby);
                }
                None => {
                    party.stage = Stage::Alone;
                    party.problem = Some(tr(
                        "Steam n'a pas pu ouvrir la partie.\nEs-tu bien connecté ?",
                        "Steam could not open the game.\nAre you online?",
                    ));
                }
            },
            News::Entered(lobby, true) if party.stage == Stage::Entering(lobby) => {
                let problem = match steam.inspect(lobby) {
                    Lobby::Ready(host) => {
                        net::join(&mut commands, steam::link_to(host));
                        party.stage = Stage::Joining {
                            lobby,
                            host,
                            waited: 0.0,
                            reached: false,
                        };
                        continue;
                    }
                    Lobby::OtherGame => tr(
                        "Ce n'est pas une partie de Kitsu.",
                        "This is not a Kitsu game.",
                    ),
                    Lobby::OtherVersion => tr(
                        "Vous n'avez pas la même version du jeu.",
                        "You do not have the same version of the game.",
                    ),
                    Lobby::Empty => tr("Cette partie est finie.", "This game is over."),
                };
                steam.leave(lobby);
                party.stage = Stage::Alone;
                party.problem = Some(problem);
            }
            News::Entered(lobby, false) if party.stage == Stage::Entering(lobby) => {
                party.stage = Stage::Alone;
                party.problem = Some(tr(
                    "Impossible d'entrer : la partie est pleine ou finie.",
                    "Cannot join: the game is full or over.",
                ));
            }
            // Il a change d'avis entre-temps : on ne garde pas ce salon.
            News::Opened(Some(lobby)) | News::Entered(lobby, true)
                if party.stage.lobby() != Some(lobby) =>
            {
                steam.leave(lobby);
            }
            News::Opened(_) | News::Entered(..) => {}
        }
    }
}

/// D'ou l'on peut etre emmene chez un ami sans rien perdre.
fn way(state: &AppState, status: Status) -> Option<AppState> {
    match state {
        AppState::Splash
        | AppState::Welcome
        | AppState::Editor
        | AppState::Story
        | AppState::Transition
        | AppState::Duo => None,
        // Deja chez un ami.
        AppState::Visiting => Some(AppState::Duo),
        // Comme s'il avait mis en pause lui-meme.
        AppState::Playing => (status == Status::Playing).then_some(AppState::Paused),
        _ => Some(AppState::Duo),
    }
}

/// Il a accepte une invitation : on l'emmene sur cet ecran, puis chez son ami.
fn answer_call(
    mut party: ResMut<Party>,
    steam: Res<Steam>,
    state: Res<State<AppState>>,
    night: Res<fade::Night>,
    game: Res<Game>,
    mut next: ResMut<NextState<AppState>>,
    mut commands: Commands,
    (sessions, guests): (Sessions, Guests),
) {
    let Some(lobby) = party.called else {
        return;
    };
    if matches!(*night, fade::Night::Falling(..)) {
        return;
    }
    if *state.get() != AppState::Duo {
        if let Some(state) = way(state.get(), game.status) {
            next.set(state);
        }
        return;
    }
    party.called = None;
    // Deja la.
    if party.stage.lobby() != Some(lobby) {
        end(&mut party, &steam, &mut commands, (&sessions, &guests));
        go_to(&mut party, &steam, lobby);
    }
}

fn go_to(party: &mut Party, steam: &Steam, lobby: LobbyId) {
    party.problem = None;
    party.detail = None;
    party.stage = Stage::Entering(lobby);
    steam.enter(lobby);
}

fn press(
    mut actions: MessageReader<Action>,
    mut party: ResMut<Party>,
    steam: Res<Steam>,
    state: Res<State<AppState>>,
    screen: Res<Screen>,
    mut next: ResMut<NextState<AppState>>,
    mut commands: Commands,
    (sessions, guests): (Sessions, Guests),
) {
    for action in actions.read() {
        let Action::Duo(choice) = *action else {
            continue;
        };
        if *state.get() != AppState::Duo {
            continue;
        }
        match choice {
            Choice::Host if party.stage == Stage::Alone => {
                party.problem = None;
                party.detail = None;
                party.stage = Stage::Opening;
                steam.open();
            }
            Choice::Join(lobby) if party.stage == Stage::Alone => {
                go_to(&mut party, &steam, LobbyId::from_raw(lobby));
            }
            Choice::Invite => {
                if let Stage::Hosting(lobby) = party.stage {
                    steam.invite(lobby);
                }
            }
            Choice::Back if screen.is_open() => next.set(AppState::Visiting),
            Choice::Leave => {
                end(&mut party, &steam, &mut commands, (&sessions, &guests));
            }
            // `Play` : voir `show`.
            Choice::Open | Choice::Host | Choice::Play | Choice::Back | Choice::Join(_) => {}
        }
    }
}

/// Les essais pour se rejoindre.
#[derive(Default)]
struct Trial {
    /// Depuis le debut de celui-ci, et depuis son echec.
    age: f32,
    rest: f32,
    count: u32,
    /// La derniere raison donnee par Steam.
    why: String,
}

impl Trial {
    /// Faut-il recommencer ? `why` : la raison de son echec.
    fn fails(&mut self, why: Option<String>, dt: f32) -> bool {
        // Steam n'a rien dit, mais il devrait avoir fini depuis longtemps.
        let why = why.or_else(|| (self.age > STUCK).then(|| "sans reponse".into()));
        let Some(why) = why else {
            return false;
        };
        if self.rest == 0.0 {
            steam::note(&format!("essai rate : {why}"));
            self.why = why;
        }
        self.rest += dt.max(f32::EPSILON);
        if self.rest < REST {
            return false;
        }
        (self.age, self.rest) = (0.0, 0.0);
        self.count += 1;
        true
    }
}

fn failure(link: &Unlinked) -> Option<String> {
    let why = match &link.reason {
        UnlinkReason::Initial => return None,
        UnlinkReason::ByPeer(why) | UnlinkReason::TransportError(why) => why.trim().to_string(),
        other => format!("{other:?}"),
    };
    Some(why)
}

/// Note chaque changement dans le journal.
fn keep_journal(
    party: Res<Party>,
    steam: Res<Steam>,
    sessions: Query<(Has<Linked>, Has<Linking>), With<Session>>,
    guests: Query<Has<Welcomed>, Guest>,
    mut last: Local<String>,
) {
    let stage = match party.stage {
        Stage::Alone => "seul",
        Stage::Opening => "ouvre un salon",
        Stage::Hosting(_) => "hote",
        Stage::Entering(_) => "entre dans un salon",
        Stage::Joining { .. } => "invite",
    };
    let links: Vec<_> = sessions
        .iter()
        .map(|link| match link {
            (true, _) => "ouvert",
            (_, true) => "en cours",
            _ => "ferme",
        })
        .collect();
    let guests: Vec<_> = guests.iter().collect();
    let mut now = format!("{stage}, lien {links:?}, invites {guests:?}");
    if party.stage != Stage::Alone {
        now += &format!(", relais {}", steam.network());
    }
    if *last != now {
        steam::note(&now);
        *last = now;
    }
}

/// Le salon dit qui est la ; le lien, s'il est au bout du fil.
#[allow(clippy::too_many_arguments)]
fn follow(
    time: Res<Time<Real>>,
    mut party: ResMut<Party>,
    steam: Res<Steam>,
    mut expected: ResMut<Expected>,
    mut commands: Commands,
    (sessions, guests): (Sessions, Guests),
    welcomed: Query<(), (Guest, With<Welcomed>)>,
    linked: Query<(), (With<Session>, With<Connected>)>,
    broken: Query<(&Unlinked, Has<Server>), With<Session>>,
    mut trial: Local<Trial>,
    screen: Res<Screen>,
) {
    if party.open != screen.is_open() {
        party.open = screen.is_open();
    }
    match party.stage {
        Stage::Hosting(lobby) => {
            let me = steam.me();
            let friend = steam.members(lobby).into_iter().find(|&one| one != me);
            let id = friend.map(|friend| PeerId::Steam(friend.raw()));
            if expected.0 != id {
                expected.0 = id;
            }
            // Sa porte ne s'ouvre pas : personne ne pourrait entrer.
            let mut doors = broken.iter().filter(|(_, door)| *door);
            let why = doors.find_map(|(link, _)| failure(link));
            if why.is_some() && trial.fails(why, time.delta_secs()) {
                net::close(&mut commands, &sessions, &guests);
                if trial.count < TRIES {
                    net::host(&mut commands, steam::door());
                    return;
                }
                let detail = format!("({} / {})", steam.network(), trial.why);
                end(&mut party, &steam, &mut commands, (&sessions, &guests));
                party.problem = Some(tr(
                    "Ta partie ne s'ouvre pas.\nRelance le jeu et réessaie.",
                    "Your game cannot be opened.\nRestart Kitsu and try again.",
                ));
                party.detail = Some(detail);
                return;
            }
            let friend = friend.filter(|_| !welcomed.is_empty());
            let name = friend.map(|friend| steam.name_of(friend));
            if party.friend != name {
                party.friend = name;
            }
        }
        Stage::Joining {
            lobby,
            host,
            mut waited,
            mut reached,
        } => {
            let here = !linked.is_empty();
            waited += time.delta_secs();
            trial.age += time.delta_secs();
            let why = broken.iter().find_map(|(link, _)| failure(link));
            // Steam a abandonne cet essai, ou il n'avance plus.
            let trying = !here && !reached && waited < REACH;
            if trying && trial.fails(why, time.delta_secs()) {
                net::close(&mut commands, &sessions, &guests);
                net::join(&mut commands, steam::link_to(host));
            }
            let mut detail = None;
            let problem = if !steam.members(lobby).contains(&host) {
                tr("Ton ami a fermé la partie.", "Your friend closed the game.")
            } else if reached && !here {
                tr("La connexion est perdue.", "The connection was lost.")
            } else if !here && waited > REACH {
                let network = steam.network();
                detail = Some(format!("({network} / {})", trial.why));
                tr(
                    "Impossible de joindre ton ami.",
                    "Your friend cannot be reached.",
                )
            } else {
                if here && !reached {
                    reached = true;
                    party.friend = Some(steam.name_of(host));
                }
                party.stage = Stage::Joining {
                    lobby,
                    host,
                    waited,
                    reached,
                };
                return;
            };
            end(&mut party, &steam, &mut commands, (&sessions, &guests));
            party.problem = Some(problem);
            party.detail = detail;
        }
        Stage::Alone | Stage::Opening | Stage::Entering(_) => *trial = Trial::default(),
    }
}

fn look_for_parties(
    time: Res<Time<Real>>,
    mut wait: Local<f32>,
    mut party: ResMut<Party>,
    steam: Res<Steam>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 || party.stage != Stage::Alone {
        return;
    }
    *wait = LOOK;
    let mut parties = steam.parties();
    parties.truncate(MOST);
    party.parties = parties;
}

/// Ce que dit le panneau, et ses boutons. `can_invite` : rien sans Steam.
fn describe(party: &Party, can_invite: Option<bool>) -> Shown {
    let back = (tr("Retour", "Back").to_string(), None, editor::BACK);
    let leave = |text: &str| (text.to_string(), Some(Choice::Leave), editor::BACK);
    let Some(can_invite) = can_invite else {
        let text = tr(
            "Pour jouer à deux, ouvre Steam\npuis relance le jeu.",
            "To play together, open Steam\nthen restart the game.",
        );
        return Shown {
            text: text.into(),
            choices: vec![back],
        };
    };
    let close = leave(tr("Fermer la partie", "Close the game"));
    let (text, choices) = match (party.stage, &party.friend) {
        (Stage::Alone, _) => {
            let usual = tr(
                "Ouvre ta partie à un ami de Steam,\nou rejoins la sienne.",
                "Open your game to a Steam friend,\nor join theirs.",
            );
            let mut choices = vec![(
                tr("Créer une partie", "Host a game").to_string(),
                Some(Choice::Host),
                editor::NEW,
            )];
            choices.extend(party.parties.iter().map(|(name, lobby)| {
                let name = short(name);
                let text = tr(format!("Rejoindre {name}"), format!("Join {name}"));
                (text, Some(Choice::Join(lobby.raw())), editor::PLAY)
            }));
            choices.push(back);
            {
                let text = party.problem.unwrap_or(usual).to_string();
                let detail = party.detail.iter().filter(|_| party.problem.is_some());
                let text = detail.fold(text, |text, detail| format!("{text}\n{detail}"));
                (text, choices)
            }
        }
        (Stage::Opening, _) => {
            let text = tr("Ouverture de la partie...", "Opening the game...");
            (text.into(), vec![leave(tr("Annuler", "Cancel"))])
        }
        (Stage::Hosting(_), Some(name)) => {
            let name = short(name);
            let text = tr(format!("{name} est là !"), format!("{name} is here!"));
            let play = (
                tr("Jouer", "Play").to_string(),
                Some(Choice::Play),
                editor::PLAY,
            );
            (text, vec![play, close])
        }
        (Stage::Hosting(_), None) if can_invite => {
            let text = tr("Ta partie attend un ami.", "Your game awaits a friend.");
            let invite = (
                tr("Inviter un ami", "Invite a friend").to_string(),
                Some(Choice::Invite),
                editor::SHARE,
            );
            (text.into(), vec![invite, close])
        }
        (Stage::Hosting(_), None) => {
            let text = tr(
                "Ta partie attend un ami.\nIl la verra dans son jeu, sur l'écran À deux.",
                "Your game awaits a friend.\nThey will see it in their game, under Together.",
            );
            (text.into(), vec![close])
        }
        (Stage::Joining { .. }, Some(name)) => {
            let name = short(name);
            let text = tr(
                format!("Te voilà chez {name} !"),
                format!("You are in {name}'s game!"),
            );
            let quit = leave(tr("Quitter la partie", "Leave the game"));
            if !party.open {
                let wait = tr("Il choisit un niveau.", "They are choosing a level.");
                return Shown {
                    text: format!("{text}\n{wait}"),
                    choices: vec![quit],
                };
            }
            let play = (
                tr("Jouer", "Play").to_string(),
                Some(Choice::Back),
                editor::PLAY,
            );
            (text, vec![play, quit])
        }
        (Stage::Entering(_) | Stage::Joining { .. }, _) => {
            let text = tr("Connexion à ton ami...", "Reaching your friend...");
            (text.into(), vec![leave(tr("Annuler", "Cancel"))])
        }
    };
    Shown { text, choices }
}

/// Un nom Steam peut etre tres long.
fn short(name: &str) -> String {
    const LONGEST: usize = 16;
    if name.chars().count() <= LONGEST {
        return name.into();
    }
    let start: String = name.chars().take(LONGEST - 1).collect();
    format!("{}...", start.trim_end())
}

fn spawn_duo(
    mut commands: Commands,
    (ui, outfits): (Res<UiArt>, Res<OutfitArt>),
    assets: Res<AssetServer>,
) {
    commands.insert_resource(Selection::at(0));
    let image = |name: &str| ImageNode::new(assets.load(format!("ui/{name}.png")));
    open_decor(&mut commands, AppState::Duo, Meeting, SKY, |screen| {
        let size = Vec2::new(640.0, 180.0 + ABOVE) * PIXEL;
        let wall = sized((SCREEN.x - size.x) / 2.0, -ABOVE * PIXEL, size);
        screen.spawn((image("gates_wall"), wall));
        add_ribbon(screen, image("gates_sign"), tr("À deux", "Together"), 0.05);
        for (friend, x) in [(false, -80.0), (true, SCREEN.x + 80.0)] {
            screen
                .spawn((Walker { x, friend }, Doll::default(), at(x, FEET)))
                .with_children(|hero| spawn_doll(hero, &outfits, PIXEL));
        }
        screen.spawn((
            Board,
            sized(0.0, 0.0, SCREEN),
            enter(0.2, How::Slide(Vec2::Y * 500.0)),
        ));
        spawn_menu_bar(screen, &ui, true);
    });
}

/// Refait le panneau si ce qu'il montre a change.
fn show(
    party: Res<Party>,
    steam: Option<Res<Steam>>,
    ui: Res<UiArt>,
    mut selection: ResMut<Selection>,
    mut commands: Commands,
    board: Single<(Entity, Option<&Shown>), With<Board>>,
) {
    let (entity, before) = *board;
    let shown = describe(&party, steam.map(|steam| steam.can_invite()));
    if before == Some(&shown) {
        return;
    }
    // Une partie d'ami en plus ne deplace pas le choix du joueur.
    let action = before.and_then(|before| before.choices.get(selection.index));
    let same = action.and_then(|chosen| {
        let same = |choice: &Line| choice.0 == chosen.0;
        shown.choices.iter().position(same)
    });
    selection.index = same.unwrap_or(0);
    commands
        .entity(entity)
        .despawn_children()
        .with_children(|board| {
            let node = Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..sized(SHEET.min.x, SHEET.min.y, SHEET.size())
            };
            let color = if party.problem.is_some() { GOLD } else { CREAM };
            board.spawn((framed(ui.panel.clone()), node)).with_child((
                label(&shown.text, MEDIUM, color),
                TextLayout::justify(Justify::Center),
            ));
            let column = Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(GAP),
                ..at((SCREEN.x - BUTTON.x) / 2.0, BUTTONS)
            };
            board.spawn(column).with_children(|column| {
                for (index, (text, choice, icon)) in shown.choices.iter().enumerate() {
                    let action = match *choice {
                        None => Action::Home,
                        Some(Choice::Play) => Action::Continue,
                        Some(choice) => Action::Duo(choice),
                    };
                    let mut button = add_sized_button(column, &ui, index, text, action, BUTTON);
                    add_image(&mut button, icon_image(&ui, *icon, 24.0));
                }
            });
        })
        .insert(shown);
}

fn advance(time: Res<Time>, mut clock: Single<&mut Clock, With<Meeting>>) {
    clock.now += step(&time);
}

/// Kitsu attend a gauche ; l'ami accourt quand il est la, et repart avec lui.
fn walk(
    time: Res<Time>,
    party: Res<Party>,
    clock: Single<&Clock, With<Meeting>>,
    mut heroes: Query<(&mut Walker, &mut Doll, &mut Node)>,
) {
    let together = party.friend.is_some();
    let frame = |first: usize, count: usize, fps: f32| first + (clock.now * fps) as usize % count;
    for (mut walker, mut doll, mut node) in &mut heroes {
        let goal = match (walker.friend, together) {
            (false, _) => HOME,
            (true, true) => FRIEND,
            (true, false) => SCREEN.x + 80.0,
        };
        if walker.x != goal {
            let most = SPEED * step(&time);
            doll.left = goal < walker.x;
            doll.image = frame(pose::RUN, pose::RUN_FRAMES, 16.0);
            walker.x += (goal - walker.x).clamp(-most, most);
            node.left = Val::Px(walker.x);
        } else {
            doll.left = walker.friend;
            doll.image = if together {
                frame(pose::WIN, 4, 7.0)
            } else {
                frame(pose::IDLE, pose::IDLE_FRAMES, 6.0)
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un essai qui echoue, ou qui reste sans reponse, est recommence.
    #[test]
    fn a_stuck_trial_starts_again() {
        let mut trial = Trial::default();
        assert!(!trial.fails(None, 0.1));
        assert!(!trial.fails(Some("perdu".into()), 0.5));
        assert!(trial.fails(Some("perdu".into()), 0.6));
        assert_eq!((trial.count, trial.why.as_str()), (1, "perdu"));
        trial.age = STUCK + 1.0;
        assert!(trial.fails(None, REST));
        assert_eq!((trial.count, trial.why.as_str()), (2, "sans reponse"));
        assert!(!trial.fails(None, REST));
        assert_eq!(failure(&Unlinked::default()), None);
    }

    fn party(stage: Stage, friend: Option<&str>) -> Party {
        Party {
            stage,
            friend: friend.map(String::from),
            ..default()
        }
    }

    fn actions(shown: &Shown) -> Vec<Choice> {
        shown.choices.iter().filter_map(|line| line.1).collect()
    }

    #[test]
    fn every_stage_has_a_way_out() {
        let lobby = LobbyId::from_raw(5);
        let joining = Stage::Joining {
            lobby,
            host: SteamId::from_raw(2),
            waited: 0.0,
            reached: false,
        };
        let see = |stage, friend| actions(&describe(&party(stage, friend), Some(true)));
        assert_eq!(see(Stage::Alone, None), [Choice::Host]);
        assert_eq!(see(Stage::Opening, None), [Choice::Leave]);
        let hosting = Stage::Hosting(lobby);
        assert_eq!(see(hosting, None), [Choice::Invite, Choice::Leave]);
        // La partie est pleine.
        assert_eq!(see(hosting, Some("Ami")), [Choice::Play, Choice::Leave]);
        assert_eq!(see(Stage::Entering(lobby), None), [Choice::Leave]);
        assert_eq!(see(joining, None), [Choice::Leave]);
        assert_eq!(see(joining, Some("Ami")), [Choice::Leave]);
        let mut playing = party(joining, Some("Ami"));
        playing.open = true;
        let shown = describe(&playing, Some(true));
        assert_eq!(actions(&shown), [Choice::Back, Choice::Leave]);
        // Sans la fenetre de Steam, pas de bouton qui ne ferait rien.
        let shown = describe(&party(hosting, None), Some(false));
        assert_eq!(actions(&shown), [Choice::Leave]);
        // Sans Steam, seulement le retour.
        let shown = describe(&party(Stage::Alone, None), None);
        assert!(actions(&shown).is_empty() && shown.choices.len() == 1);
    }

    /// Meme avec toutes les parties d'amis, les boutons restent au-dessus de la
    /// barre du bas.
    #[test]
    fn everything_fits() {
        let mut party = party(Stage::Alone, None);
        party.parties = (1..=MOST as u64)
            .map(|id| (format!("Ami {id}"), LobbyId::from_raw(id)))
            .collect();
        let shown = describe(&party, Some(true));
        let count = shown.choices.len() as f32;
        assert_eq!(shown.choices.len(), MOST + 2);
        assert!(SHEET.max.y < BUTTONS);
        assert!(BUTTONS + count * (BUTTON.y + GAP) < SCREEN.y - 60.0);
    }

    #[test]
    fn an_invitation_never_loses_work() {
        assert_eq!(way(&AppState::Editor, Status::Playing), None);
        assert_eq!(way(&AppState::Splash, Status::Playing), None);
        assert_eq!(way(&AppState::Playing, Status::Won), None);
        let paused = Some(AppState::Paused);
        assert_eq!(way(&AppState::Playing, Status::Playing), paused);
        assert_eq!(way(&AppState::Paused, Status::Playing), Some(AppState::Duo));
        assert_eq!(
            way(&AppState::MainMenu, Status::Playing),
            Some(AppState::Duo)
        );
    }

    /// Aller sur la carte a deux garde la partie ; rentrer chez soi la ferme.
    #[test]
    fn the_party_goes_to_the_map() {
        let hosting = Stage::Hosting(LobbyId::from_raw(5));
        let both = party(hosting, Some("Ami"));
        assert!(both.goes_on(&AppState::LevelSelect) && !both.goes_on(&AppState::MainMenu));
        assert!(!party(hosting, None).goes_on(&AppState::LevelSelect));
        assert!(!party(Stage::Alone, None).goes_on(&AppState::LevelSelect));
    }

    #[test]
    fn long_names_are_cut() {
        assert_eq!(short("Kuro"), "Kuro");
        assert_eq!(short(&"é".repeat(16)), "é".repeat(16));
        assert_eq!(short(&"é".repeat(40)).chars().count(), 18);
    }
}
