//! Le jeu a deux : l'hote fait tourner le monde, l'invite envoie ses touches
//! (voir `Controls`). Lightyear porte les messages ; le lien entre les deux
//! joueurs vient de Steam (voir steam.rs), et de la memoire dans les tests.

use bevy::prelude::*;
use lightyear::prelude::{
    AppChannelExt, AppMessageExt, ChannelMode, ChannelSettings, LinkOf, MessageReceiver,
    MessageSender, MessageSystems, NetworkDirection, PeerId, RemoteId, Unlink, UnlinkReason,
    client::{Client, ClientPlugins, Connect, Connected, Disconnect},
    server::{Server, ServerPlugins, Start, Stop},
};
use serde::{Deserialize, Serialize};

/// Change avec les messages : deux versions du jeu differentes ne se parlent pas.
pub const VERSION: &str = "1";
/// Steam peut annoncer l'arrivee d'un ami un peu apres sa connexion.
const PATIENCE: f32 = 5.0;

/// Les appuis que l'hote doit connaitre.
// Ils serviront au deuxieme Kitsu, a venir.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tap {
    Jump,
    Dash,
    /// Attaquer, ramasser ou se glisser dans un tuyau.
    Pound,
    Throw,
    Enter,
    Eat,
}

const TAPS: usize = 6;

/// Ce que tient l'invite, et combien de fois il a appuye sur chaque touche. Un
/// paquet perdu ne perd donc aucun appui : le suivant le contient aussi.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub struct Controls {
    /// De -100 a 100.
    pub direction: i8,
    pub climb: i8,
    pub jump_held: bool,
    pub pound_held: bool,
    counts: [u8; TAPS],
}

impl Controls {
    // Pour les touches de l'invite, a venir.
    #[allow(dead_code)]
    pub fn tap(&mut self, tap: Tap) {
        let count = &mut self.counts[tap as usize];
        *count = count.wrapping_add(1);
    }

    /// Cette touche a-t-elle ete appuyee depuis `before` ?
    pub fn tapped(&self, before: &Self, tap: Tap) -> bool {
        self.counts[tap as usize] != before.counts[tap as usize]
    }
}

/// Seules les dernieres touches comptent.
struct Live;

/// Notre bout de la partie : ce qui ecoute chez l'hote, le lien chez l'invite.
#[derive(Component)]
pub struct Session;

/// Celui que l'hote attend. Steam laisse n'importe qui se connecter : les
/// autres sont renvoyes sans que rien leur soit envoye.
#[derive(Resource, Default)]
pub struct Expected(pub Option<PeerId>);

/// L'hote l'a reconnu.
#[derive(Component)]
pub struct Welcomed;

/// Pas encore reconnu, depuis ce temps.
#[derive(Component)]
struct Stranger(f32);

/// Les touches de l'invite, pour le jeu de l'hote. Personne : aucune touche.
#[derive(Resource, Default)]
pub struct GuestKeys {
    pub now: Controls,
    before: Controls,
    /// Son premier message dit d'ou partent ses compteurs.
    known: bool,
}

impl GuestKeys {
    /// Vient-il d'appuyer, pendant cette image ?
    // Pour le deuxieme Kitsu, a venir.
    #[allow(dead_code)]
    pub fn just(&self, tap: Tap) -> bool {
        self.now.tapped(&self.before, tap)
    }

    fn take(&mut self, latest: Option<Controls>) {
        self.before = self.now;
        if let Some(latest) = latest {
            self.now = latest;
            if !self.known {
                (self.before, self.known) = (latest, true);
            }
        }
    }
}

pub struct NetPlugin;

impl Plugin for NetPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((ClientPlugins::default(), ServerPlugins::default()));
        app.add_channel::<Live>(ChannelSettings {
            mode: ChannelMode::SequencedUnreliable,
            ..default()
        })
        .add_direction(NetworkDirection::Bidirectional);
        app.register_message::<Controls>()
            .add_direction(NetworkDirection::ClientToServer);
        // Lightyear oublie les messages a la fin de chaque image.
        app.init_resource::<GuestKeys>()
            .init_resource::<Expected>()
            .add_systems(
                PreUpdate,
                (check_guests, read_controls)
                    .chain()
                    .after(MessageSystems::Receive),
            );
    }
}

/// `door` : par ou l'invite arrive.
pub fn host(commands: &mut Commands, door: impl Bundle) {
    let entity = commands.spawn((Session, Server::default(), door)).id();
    commands.trigger(Start { entity });
}

/// `link` : le chemin vers l'hote.
pub fn join(commands: &mut Commands, link: impl Bundle) {
    let sender = MessageSender::<Controls>::default();
    let entity = commands
        .spawn((Session, Client::default(), sender, link))
        .id();
    commands.trigger(Connect { entity });
}

/// Previent l'autre joueur, puis oublie tout.
pub fn close(
    commands: &mut Commands,
    sessions: &Query<(Entity, Has<Server>), With<Session>>,
    guests: &Query<Entity, Guest>,
) {
    commands.insert_resource(Expected(None));
    for entity in guests {
        dismiss(commands, entity);
    }
    for (entity, hosting) in sessions {
        if hosting {
            commands.trigger(Stop { entity });
        } else {
            commands.trigger(Disconnect { entity });
        }
        commands.entity(entity).try_despawn();
    }
}

fn dismiss(commands: &mut Commands, entity: Entity) {
    commands.trigger(Unlink {
        entity,
        reason: UnlinkReason::UserRequested(None),
    });
    commands.entity(entity).try_despawn();
}

/// Quelqu'un est-il au bout du fil, chez l'hote ?
pub type Guest = (With<LinkOf>, With<Connected>);

/// Une seule place, pour celui qu'on attend.
#[allow(clippy::type_complexity)]
fn check_guests(
    time: Res<Time<Real>>,
    expected: Res<Expected>,
    mut commands: Commands,
    mut guests: Query<(Entity, &RemoteId, Has<Welcomed>, Option<&mut Stranger>), Guest>,
) {
    let mut taken = guests
        .iter()
        .any(|(_, id, welcomed, _)| welcomed && Some(id.0) == expected.0);
    for (entity, id, welcomed, stranger) in &mut guests {
        let friend = Some(id.0) == expected.0;
        if welcomed {
            // Il a quitte la partie.
            if !friend {
                dismiss(&mut commands, entity);
            }
        } else if friend && !taken {
            taken = true;
            commands.entity(entity).insert(Welcomed);
        } else if let Some(mut stranger) = stranger {
            stranger.0 += time.delta_secs();
            if stranger.0 > PATIENCE {
                dismiss(&mut commands, entity);
            }
        } else {
            commands.entity(entity).insert(Stranger(0.0));
        }
    }
}

/// L'invite envoie ses touches a chaque image.
// Pour l'ecran de l'invite, a venir.
#[allow(dead_code)]
pub fn send_controls(sender: &mut MessageSender<Controls>, controls: Controls) {
    sender.send::<Live>(controls);
}

fn read_controls(
    mut guests: Query<&mut MessageReceiver<Controls>, (Guest, With<Welcomed>)>,
    mut keys: ResMut<GuestKeys>,
) {
    let Ok(mut receiver) = guests.single_mut() else {
        // Il est parti : il ne court pas tout seul.
        if keys.known {
            *keys = GuestKeys::default();
        }
        return;
    };
    keys.take(receiver.receive().last());
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::{ecs::system::RunSystemOnce, state::app::StatesPlugin, time::TimeUpdateStrategy};
    use lightyear::{
        crossbeam::CrossbeamIo,
        prelude::{Link, LinkStart, client::RawClient, server::RawServer},
    };

    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, NetPlugin));
        let frame = Duration::from_millis(16);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(frame));
        app.finish();
        app.cleanup();
        app
    }

    fn hosting() -> App {
        let mut app = app();
        host(&mut app.world_mut().commands(), RawServer);
        app.update();
        app
    }

    /// Quelqu'un se connecte, comme par Steam : l'hote ne sait que son numero.
    fn joined(hosting: &mut App, id: u64) -> App {
        let (here, there) = CrossbeamIo::new_pair();
        let world = hosting.world_mut();
        let mut servers = world.query_filtered::<Entity, With<Server>>();
        let endpoint = servers.single(world).unwrap();
        let remote = RemoteId(PeerId::Steam(id));
        let entity = world
            .spawn((LinkOf { endpoint }, Link::default(), there, remote))
            .id();
        world.trigger(LinkStart { entity });
        let mut app = app();
        join(&mut app.world_mut().commands(), (RawClient, here));
        app.update();
        app
    }

    fn run(apps: &mut [&mut App], frames: usize) {
        for _ in 0..frames {
            for app in apps.iter_mut() {
                app.update();
            }
        }
    }

    fn send(app: &mut App, controls: Controls) {
        let send = move |mut sender: Single<&mut MessageSender<Controls>, With<Connected>>| {
            send_controls(&mut sender, controls);
        };
        app.world_mut().run_system_once(send).unwrap();
    }

    fn quit(app: &mut App) {
        let quit = |mut commands: Commands,
                    sessions: Query<(Entity, Has<Server>), With<Session>>,
                    guests: Query<Entity, Guest>| {
            close(&mut commands, &sessions, &guests);
        };
        app.world_mut().run_system_once(quit).unwrap();
    }

    fn count<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> usize {
        let mut query = app.world_mut().query_filtered::<(), F>();
        query.iter(app.world()).count()
    }

    fn expect(app: &mut App, id: u64) {
        app.insert_resource(Expected(Some(PeerId::Steam(id))));
    }

    fn keys(app: &App) -> &GuestKeys {
        app.world().resource::<GuestKeys>()
    }

    /// Meme si le paquet de l'appui se perd, et apres 256 appuis.
    #[test]
    fn a_lost_packet_loses_no_tap() {
        let mut now = Controls::default();
        let seen = now;
        now.tap(Tap::Jump);
        now.direction = 100; // celui-la s'est perdu
        now.direction = 0;
        assert!(now.tapped(&seen, Tap::Jump) && !now.tapped(&seen, Tap::Dash));
        now.counts[Tap::Dash as usize] = u8::MAX;
        let seen = now;
        now.tap(Tap::Dash);
        assert!(now.tapped(&seen, Tap::Dash));
    }

    #[test]
    fn the_keys_of_a_friend_arrive() {
        let mut host = hosting();
        expect(&mut host, 7);
        let mut friend = joined(&mut host, 7);
        run(&mut [&mut host, &mut friend], 5);
        assert_eq!(count::<(Guest, With<Welcomed>)>(&mut host), 1);

        // Son premier message ne compte pas comme un appui.
        let mut controls = Controls::default();
        controls.tap(Tap::Jump);
        let mut jumps = 0;
        for held in [false, true] {
            if held {
                controls.tap(Tap::Jump);
                (controls.direction, controls.jump_held) = (-100, true);
            }
            // Garder la touche n'est pas appuyer encore.
            for _ in 0..10 {
                send(&mut friend, controls);
                run(&mut [&mut friend, &mut host], 1);
                jumps += usize::from(keys(&host).just(Tap::Jump));
            }
            assert_eq!(keys(&host).now, controls);
        }
        assert_eq!(jumps, 1);

        // Il part : ses touches aussi, et sa place se libere pour son retour.
        quit(&mut friend);
        drop(friend);
        run(&mut [&mut host], 5);
        assert_eq!(count::<Guest>(&mut host), 0);
        assert_eq!(keys(&host).now, Controls::default());
        let mut friend = joined(&mut host, 7);
        run(&mut [&mut host, &mut friend], 5);
        assert_eq!(count::<(Guest, With<Welcomed>)>(&mut host), 1);
    }

    #[test]
    fn a_stranger_is_sent_away() {
        let mut host = hosting();
        expect(&mut host, 7);
        let mut stranger = joined(&mut host, 8);
        let mut friend = joined(&mut host, 7);
        let mut controls = Controls::default();
        controls.direction = 100;
        for _ in 0..10 {
            run(&mut [&mut host, &mut stranger, &mut friend], 1);
            send(&mut stranger, controls);
        }
        assert_eq!(count::<Guest>(&mut host), 2);
        assert_eq!(count::<(Guest, With<Welcomed>)>(&mut host), 1);
        assert_eq!(keys(&host).now, Controls::default());
        let frames = (PATIENCE / 0.016) as usize + 10;
        run(&mut [&mut host, &mut stranger, &mut friend], frames);
        assert_eq!(count::<Guest>(&mut host), 1);
        assert_eq!(count::<(Guest, With<Welcomed>)>(&mut host), 1);
        // L'inconnu, lui, n'est plus connecte.
        assert_eq!(count::<With<Connected>>(&mut stranger), 0);
        assert_eq!(count::<With<Connected>>(&mut friend), 1);
    }

    #[test]
    fn closing_the_game_sends_everyone_home() {
        let mut host = hosting();
        expect(&mut host, 7);
        let mut friend = joined(&mut host, 7);
        run(&mut [&mut host, &mut friend], 5);
        quit(&mut host);
        run(&mut [&mut host, &mut friend], 5);
        assert_eq!(count::<Guest>(&mut host), 0);
        assert_eq!(count::<With<Session>>(&mut host), 0);
        assert_eq!(count::<With<Connected>>(&mut friend), 0);
        // On peut en rouvrir une.
        super::host(&mut host.world_mut().commands(), RawServer);
        run(&mut [&mut host], 3);
        assert_eq!(count::<With<Session>>(&mut host), 1);
    }
}
