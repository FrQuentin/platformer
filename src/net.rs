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

use crate::{
    mirror::{Cue, Film},
    second::Orders,
};

/// Change avec les messages : deux versions du jeu differentes ne se parlent pas.
pub const VERSION: &str = "4";
/// Steam peut annoncer l'arrivee d'un ami un peu apres sa connexion.
const PATIENCE: f32 = 5.0;

/// Les appuis que l'hote doit connaitre.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tap {
    Jump,
    Dash,
    /// La touche du bas, le bouton d'attaque et le stick vers le bas : voir
    /// `Orders`.
    Low,
    Pound,
    Down,
    Throw,
    Enter,
    Eat,
}

const TAPS: usize = 8;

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
    /// La derniere image qu'il a recue (voir mirror.rs).
    pub seen: u32,
    /// Le milieu de son ecran, et sa demi-largeur. 0 : il ne regarde pas.
    pub eye: i32,
    pub half: u16,
}

impl Controls {
    /// Ce que l'invite demande pendant cette image.
    pub fn follow(&mut self, orders: &Orders) {
        let part = |value: f32| (value * 100.0).round() as i8;
        (self.direction, self.climb) = (part(orders.direction), part(orders.climb));
        (self.jump_held, self.pound_held) = (orders.jump_held, orders.pound_held);
        for (pressed, tap) in [
            (orders.jump, Tap::Jump),
            (orders.dash, Tap::Dash),
            (orders.low, Tap::Low),
            (orders.pound, Tap::Pound),
            (orders.down, Tap::Down),
            (orders.throw, Tap::Throw),
            (orders.enter, Tap::Enter),
            (orders.eat, Tap::Eat),
        ] {
            if pressed {
                self.tap(tap);
            }
        }
    }

    fn tap(&mut self, tap: Tap) {
        let count = &mut self.counts[tap as usize];
        *count = count.wrapping_add(1);
    }

    /// Cette touche a-t-elle ete appuyee depuis `before` ?
    pub fn tapped(&self, before: &Self, tap: Tap) -> bool {
        self.counts[tap as usize] != before.counts[tap as usize]
    }
}

/// Seules les dernieres touches comptent.
pub struct Live;

/// Ce qui doit arriver, et dans l'ordre.
pub struct Told;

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
    pub fn just(&self, tap: Tap) -> bool {
        self.now.tapped(&self.before, tap)
    }

    /// Ce qu'il demande a son Kitsu.
    pub fn orders(&self) -> Orders {
        // Un message abime ne le fait pas courir plus vite.
        let part = |value: i8| (f32::from(value) / 100.0).clamp(-1.0, 1.0);
        Orders {
            direction: part(self.now.direction),
            climb: part(self.now.climb),
            jump_held: self.now.jump_held,
            pound_held: self.now.pound_held,
            jump: self.just(Tap::Jump),
            dash: self.just(Tap::Dash),
            low: self.just(Tap::Low),
            pound: self.just(Tap::Pound),
            down: self.just(Tap::Down),
            throw: self.just(Tap::Throw),
            enter: self.just(Tap::Enter),
            eat: self.just(Tap::Eat),
        }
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

/// Ce que porte l'invite. Il l'envoie en arrivant.
#[derive(Resource, Serialize, Deserialize, Clone, Debug, Default)]
pub struct Look(pub Vec<Option<String>>);

fn read_look(
    mut guests: Query<&mut MessageReceiver<Look>, (Guest, With<Welcomed>)>,
    mut look: ResMut<Look>,
) {
    for mut receiver in &mut guests {
        if let Some(latest) = receiver.receive().last() {
            *look = latest;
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
        app.add_channel::<Told>(ChannelSettings {
            mode: ChannelMode::OrderedReliable(default()),
            ..default()
        })
        .add_direction(NetworkDirection::Bidirectional);
        app.register_message::<Controls>()
            .add_direction(NetworkDirection::ClientToServer);
        app.register_message::<Look>()
            .add_direction(NetworkDirection::ClientToServer);
        app.register_message::<Film>()
            .add_direction(NetworkDirection::ServerToClient);
        app.register_message::<Cue>()
            .add_direction(NetworkDirection::ServerToClient);
        // Lightyear oublie les messages a la fin de chaque image.
        app.init_resource::<GuestKeys>()
            .init_resource::<Expected>()
            .init_resource::<Look>()
            .add_systems(
                PreUpdate,
                (check_guests, read_controls, read_look)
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
pub mod tests {
    use std::time::Duration;

    use bevy::{ecs::system::RunSystemOnce, state::app::StatesPlugin, time::TimeUpdateStrategy};
    use lightyear::{
        crossbeam::CrossbeamIo,
        prelude::{Link, LinkStart, client::RawClient, server::RawServer},
    };

    use super::*;

    fn app() -> App {
        ready(bare())
    }

    pub fn bare() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, NetPlugin));
        let frame = Duration::from_millis(16);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(frame));
        app
    }

    pub fn ready(mut app: App) -> App {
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
    pub fn joined(hosting: &mut App, id: u64) -> App {
        joined_as(hosting, id, app())
    }

    pub fn joined_as(hosting: &mut App, id: u64, mut app: App) -> App {
        let (here, there) = CrossbeamIo::new_pair();
        let world = hosting.world_mut();
        let mut servers = world.query_filtered::<Entity, With<Server>>();
        let endpoint = servers.single(world).unwrap();
        let remote = RemoteId(PeerId::Steam(id));
        let entity = world
            .spawn((LinkOf { endpoint }, Link::default(), there, remote))
            .id();
        world.trigger(LinkStart { entity });
        join(&mut app.world_mut().commands(), (RawClient, here));
        app.update();
        app
    }

    pub fn run(apps: &mut [&mut App], frames: usize) {
        for _ in 0..frames {
            for app in apps.iter_mut() {
                app.update();
            }
        }
    }

    pub fn send(app: &mut App, controls: Controls) {
        let send = move |mut sender: Single<&mut MessageSender<Controls>, With<Connected>>| {
            sender.send::<Live>(controls);
        };
        app.world_mut().run_system_once(send).unwrap();
    }

    pub fn quit(app: &mut App) {
        let quit = |mut commands: Commands,
                    sessions: Query<(Entity, Has<Server>), With<Session>>,
                    guests: Query<Entity, Guest>| {
            close(&mut commands, &sessions, &guests);
        };
        app.world_mut().run_system_once(quit).unwrap();
    }

    pub fn count<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> usize {
        let mut query = app.world_mut().query_filtered::<(), F>();
        query.iter(app.world()).count()
    }

    pub fn expect(app: &mut App, id: u64) {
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

    // --- Le deuxieme Kitsu ---

    use crate::{
        achievements::Feat,
        art::load_art,
        camera::Shake,
        debug::Debug,
        game::{Game, interactions},
        gamepad::Pad,
        hero::play_death,
        item::{Item, spawn_item},
        level::{Level, LevelFile},
        menu::AppState,
        physics::{TILE, Velocity},
        player::{Player, player_movement},
        second::{Second, SecondPlugin, take_orders},
        settings::Settings,
        shop::Wardrobe,
        smash::Knocked,
        sound::Sfx,
        times::{HitStop, LevelTime, tick_time},
    };

    const START: Vec2 = Vec2::new(10.5 * TILE, 3.0 * TILE);

    /// Un niveau plat, avec l'hote et son ami.
    fn playing() -> (App, App) {
        let mut host = bare();
        host.add_plugins((AssetPlugin::default(), SecondPlugin))
            .init_asset::<Image>()
            .init_asset::<TextureAtlasLayout>()
            .insert_state(AppState::Playing)
            .insert_resource(Level::new(&LevelFile::blank("Essai".into())))
            .init_resource::<Game>()
            .init_resource::<LevelTime>()
            .init_resource::<Settings>()
            .init_resource::<Pad>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Wardrobe>()
            .init_resource::<Debug>()
            .init_resource::<HitStop>()
            .init_resource::<Shake>()
            .add_message::<Sfx>()
            .add_message::<Feat>()
            .add_message::<Knocked>()
            .add_systems(Startup, load_art)
            .add_systems(
                Update,
                (
                    take_orders,
                    tick_time,
                    player_movement,
                    interactions,
                    play_death,
                )
                    .chain(),
            );
        let mut host = ready(host);
        super::host(&mut host.world_mut().commands(), RawServer);
        let place = Transform::from_translation(START.extend(3.0));
        host.world_mut()
            .spawn((Player::default(), place, Velocity::default()));
        run(&mut [&mut host], 30);
        expect(&mut host, 7);
        let mut friend = joined(&mut host, 7);
        run(&mut [&mut host, &mut friend], 5);
        (host, friend)
    }

    /// Le Kitsu de l'hote, ou celui de l'invite.
    fn hero(app: &mut App, second: bool) -> (Entity, Vec2) {
        let world = app.world_mut();
        let mut heroes = world.query::<(Entity, &Transform, &Player, Has<Second>)>();
        let hero = heroes.iter(world).find(|hero| hero.3 == second).unwrap();
        (hero.0, hero.1.translation.truncate())
    }

    fn put(app: &mut App, second: bool, place: Vec2) {
        let (entity, _) = hero(app, second);
        let mut transform = app.world_mut().get_mut::<Transform>(entity).unwrap();
        transform.translation = place.extend(3.0);
    }

    fn lives(app: &App) -> u32 {
        app.world().resource::<Game>().lives
    }

    #[test]
    fn the_guest_moves_only_his_kitsu() {
        let (mut host, mut friend) = playing();
        assert_eq!(count::<With<Second>>(&mut host), 1);
        let (_, still) = hero(&mut host, false);
        let (_, start) = hero(&mut host, true);
        let mut controls = Controls::default();
        for frame in 0..40 {
            let mut orders = Orders::default();
            (orders.direction, orders.jump) = (1.0, frame == 20);
            orders.jump_held = frame >= 20;
            controls.follow(&orders);
            send(&mut friend, controls);
            run(&mut [&mut friend, &mut host], 1);
        }
        let (_, place) = hero(&mut host, true);
        assert!(place.x > start.x + 2.0 * TILE, "{start} puis {place}");
        assert!(place.y > start.y + TILE, "il a saute : {place}");
        assert_eq!(hero(&mut host, false).1, still);

        // Le clavier de l'hote ne fait bouger que le sien.
        send(&mut friend, Controls::default());
        run(&mut [&mut friend, &mut host], 60);
        let (_, before) = hero(&mut host, true);
        let mut keys = host.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::ArrowLeft);
        run(&mut [&mut host, &mut friend], 20);
        assert!(hero(&mut host, false).1.x < still.x - TILE);
        assert!((hero(&mut host, true).1.x - before.x).abs() < 1.0);

        // Il part : son Kitsu aussi.
        quit(&mut friend);
        drop(friend);
        run(&mut [&mut host], 5);
        assert_eq!(count::<With<Second>>(&mut host), 0);
        assert_eq!(count::<With<Player>>(&mut host), 1);
    }

    /// Les vies sont communes, mais tant que l'un tient debout, le monde ne
    /// repart pas sous ses pieds.
    #[test]
    fn a_death_restarts_the_world_only_when_alone() {
        let (mut host, mut friend) = playing();
        let all = lives(&host);
        for second in [true, false] {
            let other = hero(&mut host, !second).1;
            put(&mut host, second, Vec2::new(START.x, -900.0));
            run(&mut [&mut host, &mut friend], 1);
            let spawn = host.world().resource::<Level>().spawn;
            assert!(hero(&mut host, second).1.distance(spawn) < TILE);
            assert!(!host.world().resource::<Level>().revive);
            assert!(hero(&mut host, !second).1.distance(other) < 2.0);
        }
        assert_eq!(lives(&host), all - 2);
        // Les deux ensemble.
        for second in [true, false] {
            put(&mut host, second, Vec2::new(START.x, -900.0));
        }
        host.world_mut().resource_mut::<Game>().lives = 3;
        run(&mut [&mut host, &mut friend], 1);
        assert_eq!(lives(&host), 1);
        // La derniere vie, perdue a deux : pas de compte negatif.
        for second in [true, false] {
            put(&mut host, second, Vec2::new(START.x, -900.0));
        }
        run(&mut [&mut host, &mut friend], 1);
        assert_eq!(lives(&host), 0);
        assert!(host.world().resource::<Game>().status == crate::game::Status::Lost);
    }

    #[test]
    fn they_share_a_coin_only_once() {
        let (mut host, mut friend) = playing();
        let place = hero(&mut host, false).1;
        put(&mut host, true, place);
        let spawn = move |mut commands: Commands, art: Res<crate::art::Art>| {
            spawn_item(&mut commands, &art, Item::Coin, place);
        };
        host.world_mut().run_system_once(spawn).unwrap();
        run(&mut [&mut host, &mut friend], 5);
        assert_eq!(host.world().resource::<Game>().coins, 1);
    }
}
