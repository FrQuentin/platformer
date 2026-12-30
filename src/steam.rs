//! Steam, pour jouer a deux par Internet : le salon ou l'on se retrouve, les
//! invitations, et le lien entre les deux joueurs. Il est facultatif : sans
//! lui, le jeu demarre quand meme, seulement en solo.

use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

use aeronet_steam::{server::SteamNetServerClient, session::SteamNetIo};
use bevy::prelude::*;
use lightyear::prelude::{
    SessionConfig, SteamworksSockets,
    client::{ConnectTarget, SteamClientIo},
    server::{ListenTarget, SteamEndpoint},
};
use steamworks::{
    CallbackHandle, Client, FriendFlags, GameLobbyJoinRequested, LobbyId, LobbyType, SteamId,
};

use crate::{
    mirror::MirrorPlugin,
    net::{NetPlugin, VERSION},
    second::SecondPlugin,
    settings::data_path,
};

/// Le jeu d'exemple de Valve, en attendant le numero de Kitsu. Une version avec
/// celui-ci n'est pas a mettre en ligne : Steam y voit un autre jeu.
const APP_ID: u32 = 480;
/// L'hote compris.
const PLAYERS: u32 = 2;
/// Ce que l'hote ecrit sur son salon. Avec le numero d'exemple, il y a aussi
/// ceux des autres jeux.
const GAME: (&str, &str) = ("game", "kitsu");
const VERSION_KEY: &str = "version";
/// La meme porte des deux cotes.
const PORT: i32 = 0;

/// Ce que Steam annonce.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum News {
    /// Le salon demande est ouvert, ou n'a pas pu l'etre.
    Opened(Option<LobbyId>),
    /// Le joueur est entre dans ce salon, ou n'a pas pu.
    Entered(LobbyId, bool),
    /// Il a accepte une invitation, ou choisi "Rejoindre la partie" dans Steam.
    Called(LobbyId),
}

/// Ce que vaut un salon ou l'on vient d'entrer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lobby {
    /// Le numero de son hote.
    Ready(SteamId),
    OtherGame,
    OtherVersion,
    /// L'hote est parti.
    Empty,
}

/// N'existe que si Steam est ouvert. Il n'y en a qu'un par programme : Lightyear
/// se sert du meme.
#[derive(Resource)]
pub struct Steam {
    client: Client,
    /// Steam appelle depuis `run_callbacks`, ou il ne faut rien lui demander :
    /// tout est note ici, et lu apres.
    news: Arc<Mutex<Vec<News>>>,
    _calls: CallbackHandle,
}

pub struct SteamPlugin;

impl Plugin for SteamPlugin {
    fn build(&self, app: &mut App) {
        match Client::init_app(APP_ID) {
            Ok(client) => {
                start_journal();
                note("Steam est ouvert");
                // Trouver ses relais prend quelques secondes, et un essai de
                // connexion n'en dure que dix : on n'attend pas le premier.
                client.networking_utils().init_relay_network_access();
                if let Err(error) = client.networking_sockets().init_authentication() {
                    warn!("Steam ne prepare pas la connexion : {error}");
                }
                app.insert_resource(SteamworksSockets::Client(client.clone()))
                    .insert_resource(Steam::new(client))
                    .add_plugins((NetPlugin, SecondPlugin, MirrorPlugin))
                    .add_systems(First, listen)
                    .add_systems(Update, forget_lost_callers);
            }
            Err(error) => info!("Sans Steam, le jeu est en solo : {error}"),
        }
    }
}

/// Steam ne donne ses nouvelles que si on les lui demande.
fn listen(steam: Res<Steam>) {
    steam.client.run_callbacks();
}

/// Ce qui se passe entre les deux joueurs, a cote des sauvegardes : quand ils
/// n'arrivent pas a se rejoindre, c'est a nous envoyer. Aucun nom dedans.
fn journal() -> PathBuf {
    data_path("a_deux.txt")
}

fn start_journal() {
    let path = journal();
    if let Some(folder) = path.parent() {
        let _ = fs::create_dir_all(folder);
    }
    let _ = fs::write(path, format!("Version {VERSION}\n"));
}

pub fn note(line: &str) {
    info!("{line}");
    if let Ok(mut file) = OpenOptions::new().append(true).open(journal()) {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let seconds = now.map_or(0, |now| now.as_secs() % 86_400);
        let (hours, minutes) = (seconds / 3600, seconds / 60 % 60);
        let _ = writeln!(file, "{hours:02}:{minutes:02}:{:02} {line}", seconds % 60);
    }
}

/// Il a frappe a la porte, mais n'est pas encore entre.
#[derive(Component)]
struct Knocking(f32);

/// Entre les deux, il se passe moins d'une seconde.
const KNOCK: f32 = 5.0;

/// Celui dont l'essai a echoue en route reste sur la liste de l'hote, qui
/// refuserait alors tous ses essais suivants.
fn forget_lost_callers(
    time: Res<Time<Real>>,
    mut commands: Commands,
    mut callers: Query<
        (Entity, Option<&mut Knocking>),
        (With<SteamNetServerClient>, Without<SteamNetIo>),
    >,
) {
    for (entity, knocking) in &mut callers {
        let Some(mut knocking) = knocking else {
            note("quelqu'un frappe a la porte");
            commands.entity(entity).insert(Knocking(0.0));
            continue;
        };
        knocking.0 += time.delta_secs();
        if knocking.0 > KNOCK {
            note("il n'est jamais entre : on l'oublie");
            commands.entity(entity).despawn();
        }
    }
}

impl Steam {
    /// Le reseau de Steam est-il pret ? En anglais : c'est pour nous.
    pub fn network(&self) -> String {
        let status = self.client.networking_utils().relay_network_status();
        match status {
            Ok(status) => format!("{status:?}"),
            Err(error) => format!("{error:?}"),
        }
    }

    fn new(client: Client) -> Self {
        let news = Arc::new(Mutex::new(Vec::new()));
        // Le jeu etait ferme : Steam l'a lance pour rejoindre un ami.
        if let Some(lobby) = invitation(std::env::args()) {
            tell(&news, News::Called(lobby));
        }
        let calls = {
            let news = news.clone();
            client.register_callback(move |call: GameLobbyJoinRequested| {
                tell(&news, News::Called(call.lobby_steam_id));
            })
        };
        Self {
            client,
            news,
            _calls: calls,
        }
    }

    pub fn take_news(&self) -> Vec<News> {
        self.news
            .lock()
            .map_or_else(|_| Vec::new(), |mut news| std::mem::take(&mut *news))
    }

    pub fn me(&self) -> SteamId {
        self.client.user().steam_id()
    }

    pub fn name_of(&self, player: SteamId) -> String {
        self.client.friends().get_friend(player).name()
    }

    /// Reponse : `News::Opened`.
    pub fn open(&self) {
        // Pour etre pret quand l'ami arrivera.
        self.client.networking_utils().init_relay_network_access();
        let news = self.news.clone();
        self.client
            .matchmaking()
            .create_lobby(LobbyType::FriendsOnly, PLAYERS, move |lobby| {
                tell(&news, News::Opened(lobby.ok()));
            });
    }

    /// Dit que c'est une partie de Kitsu, et de quelle version.
    pub fn label(&self, lobby: LobbyId) {
        let lobbies = self.client.matchmaking();
        lobbies.set_lobby_data(lobby, GAME.0, GAME.1);
        lobbies.set_lobby_data(lobby, VERSION_KEY, VERSION);
    }

    /// Reponse : `News::Entered`.
    pub fn enter(&self, lobby: LobbyId) {
        self.client.networking_utils().init_relay_network_access();
        let news = self.news.clone();
        self.client.matchmaking().join_lobby(lobby, move |entered| {
            tell(&news, News::Entered(lobby, entered.is_ok()));
        });
    }

    pub fn leave(&self, lobby: LobbyId) {
        self.client.matchmaking().leave_lobby(lobby);
    }

    pub fn members(&self, lobby: LobbyId) -> Vec<SteamId> {
        self.client.matchmaking().lobby_members(lobby)
    }

    pub fn inspect(&self, lobby: LobbyId) -> Lobby {
        let lobbies = self.client.matchmaking();
        let owner = lobbies.lobby_owner(lobby);
        let read = |key| lobbies.lobby_data(lobby, key);
        judge(read(GAME.0), read(VERSION_KEY), owner, self.me())
    }

    /// Steam sait-il montrer sa fenetre par-dessus le jeu ? Souvent non, s'il ne
    /// l'a pas lance lui-meme.
    pub fn can_invite(&self) -> bool {
        self.client.utils().is_overlay_enabled()
    }

    pub fn invite(&self, lobby: LobbyId) {
        self.client.friends().activate_invite_dialog(lobby);
    }

    /// Les amis qui ont un salon ouvert dans ce jeu : leur nom et leur salon.
    pub fn parties(&self) -> Vec<(String, LobbyId)> {
        let friends = self.client.friends().get_friends(FriendFlags::IMMEDIATE);
        let parties = friends.iter().filter_map(|friend| {
            let played = friend.game_played()?;
            let open = played.game.app_id().0 == APP_ID && played.lobby.raw() != 0;
            open.then(|| (friend.name(), played.lobby))
        });
        parties.collect()
    }
}

fn tell(news: &Mutex<Vec<News>>, new: News) {
    if let Ok(mut news) = news.lock() {
        news.push(new);
    }
}

/// Par ou l'invite arrive.
pub fn door() -> impl Bundle {
    SteamEndpoint {
        target: ListenTarget::Peer { virtual_port: PORT },
        config: SessionConfig::default(),
    }
}

pub fn link_to(host: SteamId) -> impl Bundle {
    SteamClientIo {
        target: ConnectTarget::Peer {
            steam_id: host,
            virtual_port: PORT,
        },
        config: SessionConfig::default(),
    }
}

/// Steam lance le jeu avec "+connect_lobby 1097...".
fn invitation(args: impl Iterator<Item = String>) -> Option<LobbyId> {
    let mut args = args.skip_while(|arg| arg != "+connect_lobby").skip(1);
    let id = args.next()?.parse().ok().filter(|&id| id != 0)?;
    Some(LobbyId::from_raw(id))
}

fn judge(game: Option<String>, version: Option<String>, owner: SteamId, me: SteamId) -> Lobby {
    // Il ne reste que nous : Steam nous a donne le salon.
    if owner == me {
        Lobby::Empty
    } else if game.as_deref() != Some(GAME.1) {
        Lobby::OtherGame
    } else if version.as_deref() != Some(VERSION) {
        Lobby::OtherVersion
    } else {
        Lobby::Ready(owner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steam_can_start_the_game_for_a_friend() {
        let read = |line: &str| {
            let lobby = invitation(line.split(' ').map(String::from));
            lobby.map(|lobby| lobby.raw())
        };
        assert_eq!(read("kitsu +connect_lobby 109775"), Some(109_775));
        assert_eq!(read("kitsu -x +connect_lobby 5 -y"), Some(5));
        for line in [
            "kitsu",
            "kitsu 109775",
            "kitsu +connect_lobby",
            "kitsu +connect_lobby ami",
            "kitsu +connect_lobby 0",
        ] {
            assert_eq!(read(line), None, "{line}");
        }
    }

    #[test]
    fn only_a_game_like_ours_is_joined() {
        let [me, host] = [1, 2].map(SteamId::from_raw);
        let text = |text: &str| Some(text.to_string());
        let kitsu = || text(GAME.1);
        assert_eq!(judge(kitsu(), text(VERSION), host, me), Lobby::Ready(host));
        assert_eq!(judge(None, None, host, me), Lobby::OtherGame);
        assert_eq!(judge(text("x"), text(VERSION), host, me), Lobby::OtherGame);
        assert_eq!(judge(kitsu(), text("0"), host, me), Lobby::OtherVersion);
        assert_eq!(judge(kitsu(), None, host, me), Lobby::OtherVersion);
        assert_eq!(judge(kitsu(), text(VERSION), me, me), Lobby::Empty);
    }
}
