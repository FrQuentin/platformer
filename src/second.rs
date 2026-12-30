//! Le deuxieme Kitsu, celui de l'invite (voir net.rs). Ce qui ne regarde que
//! l'ecran de l'hote (camera, sons, barres...) l'ignore : `Without<Second>`.

use bevy::prelude::*;

use crate::{
    achievements::Feat,
    gamepad::Pad,
    player::Player,
    settings::{GameKey, Settings},
};
#[cfg(any(feature = "steam", test))]
use crate::{
    art::Art,
    game::{Game, Status},
    hero,
    level::Level,
    menu::AppState,
    net::{Guest, GuestKeys, Look, Welcomed},
    particles::puff,
    player::spawn_player,
    shop::{Outfit, Wardrobe},
    times::{LevelTime, tick_time},
};

/// Le Kitsu de l'invite. Celui de l'hote n'a pas d'etiquette.
#[derive(Component)]
pub struct Second;

/// Ce que demande un joueur pendant cette image, d'ou que viennent ses touches.
#[derive(Component, Clone, Copy, Default, PartialEq, Debug)]
pub struct Orders {
    /// De -1 (gauche) a 1 (droite).
    pub direction: f32,
    /// A une corde : de -1 (descendre) a 1 (monter).
    pub climb: f32,
    pub jump_held: bool,
    pub jump: bool,
    pub dash: bool,
    /// La touche du bas, au clavier : a une corde, elle fait descendre.
    pub low: bool,
    /// Le bouton d'attaque d'une manette.
    pub pound: bool,
    /// L'un ou l'autre est garde.
    pub pound_held: bool,
    /// Le stick vient d'etre pousse vers le bas.
    pub down: bool,
    pub throw: bool,
    pub enter: bool,
    pub eat: bool,
}

impl Orders {
    /// Les touches choisies dans les reglages. Clavier et manette marchent en
    /// meme temps.
    pub fn read(keys: &ButtonInput<KeyCode>, settings: &Settings, pad: &Pad) -> Self {
        let held = |key| keys.any_pressed(settings.keys(key));
        let pressed = |key| keys.any_just_pressed(settings.keys(key));
        let side = |more, less| f32::from(held(more)) - f32::from(held(less));
        Self {
            direction: (side(GameKey::Right, GameKey::Left) + pad.direction).clamp(-1.0, 1.0),
            climb: (side(GameKey::Enter, GameKey::Pound) + pad.climb).clamp(-1.0, 1.0),
            jump_held: held(GameKey::Jump) || pad.jump_held,
            jump: pressed(GameKey::Jump) || pad.jump_pressed,
            dash: pressed(GameKey::Dash) || pad.dash_pressed,
            low: pressed(GameKey::Pound),
            pound: pad.pound_pressed,
            pound_held: held(GameKey::Pound) || pad.pound_held,
            down: pad.down,
            throw: pressed(GameKey::Throw) || pad.throw_pressed,
            enter: pressed(GameKey::Enter) || pad.enter_pressed,
            eat: pressed(GameKey::Eat) || pad.eat_pressed,
        }
    }
}

/// Au debut de chaque image, pour l'hote.
pub fn take_orders(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    pad: Res<Pad>,
    mut heroes: Query<&mut Orders, Without<Second>>,
) {
    for mut orders in &mut heroes {
        *orders = Orders::read(&keys, &settings, &pad);
    }
}

/// Un heros qu'un autre peut rejoindre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Friend {
    pub place: Vec2,
    /// Il est pose, ou il nage : on ne tombe pas en arrivant pres de lui.
    pub steady: bool,
}

/// Ou sont les heros, pour ce qui les vise ou les entend.
pub struct Cast {
    /// Celui de l'hote : c'est lui qui entend.
    pub main: Vec2,
    /// Leur place, et s'ils sont encore debout.
    spots: Vec<(Vec2, bool)>,
}

/// A demander pour `Cast::of`.
pub type Spot = (&'static Transform, &'static Player, Has<Second>);

impl Cast {
    /// Rien sans l'hote : il n'y a pas de niveau.
    pub fn of<'a>(
        heroes: impl IntoIterator<Item = (&'a Transform, &'a Player, bool)>,
    ) -> Option<Self> {
        let mut main = None;
        let mut spots = Vec::new();
        for (transform, player, second) in heroes {
            let place = transform.translation.truncate();
            spots.push((place, player.death.is_none()));
            if !second {
                main = Some(place);
            }
        }
        main.map(|main| Self { main, spots })
    }

    /// Le plus proche. Celui qui vient de perdre n'interesse plus personne,
    /// sauf s'il est seul.
    pub fn near(&self, from: Vec2) -> Vec2 {
        let closest = |standing: bool| {
            let spots = self.spots.iter().filter(|spot| spot.1 || !standing);
            let gap = |spot: &(Vec2, bool)| spot.0.distance_squared(from);
            spots
                .min_by(|a, b| gap(a).total_cmp(&gap(b)))
                .map(|spot| spot.0)
        };
        closest(true).or(closest(false)).unwrap_or(self.main)
    }
}

/// Les succes et les records sont ceux de l'hote. L'invite n'y ajoute que les
/// ennemis battus : ils comptent pour le niveau.
pub struct Feats<'a, 'w> {
    pub out: &'a mut MessageWriter<'w, Feat>,
    pub second: bool,
}

impl Feats<'_, '_> {
    pub fn write(&mut self, feat: Feat) {
        self.write_batch([feat]);
    }

    pub fn write_batch(&mut self, feats: impl IntoIterator<Item = Feat>) {
        let second = self.second;
        let kept = |feat: &Feat| !second || matches!(feat, Feat::Enemy);
        self.out.write_batch(feats.into_iter().filter(kept));
    }
}

/// Fait entrer et sortir le Kitsu de l'invite.
#[cfg(any(feature = "steam", test))]
pub struct SecondPlugin;

#[cfg(any(feature = "steam", test))]
impl Plugin for SecondPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (come_and_go, guest_orders)
                .chain()
                .after(take_orders)
                .before(tick_time)
                .run_if(in_state(AppState::Playing)),
        );
    }
}

/// Il est la tant que son joueur est connecte. Le niveau change ou recommence :
/// il revient avec lui.
#[cfg(any(feature = "steam", test))]
#[allow(clippy::type_complexity)]
fn come_and_go(
    mut commands: Commands,
    art: Res<Art>,
    level: Res<Level>,
    wardrobe: Res<Wardrobe>,
    game: Res<Game>,
    mut time: ResMut<LevelTime>,
    look: Res<Look>,
    guests: Query<(), (Guest, With<Welcomed>)>,
    host: Option<Single<(&Transform, &Player), Without<Second>>>,
    seconds: Query<(Entity, &Transform), With<Second>>,
) {
    if guests.is_empty() {
        for (entity, place) in &seconds {
            puff(
                &mut commands,
                place.translation.truncate(),
                level.theme,
                true,
            );
            commands.entity(entity).despawn();
        }
        return;
    }
    let Some(host) = host.filter(|_| seconds.is_empty() && game.status == Status::Playing) else {
        return;
    };
    // Il attend que l'hote soit pose, pour arriver pres de lui.
    let (place, player) = *host;
    let Some(friend) = hero::friend(&level, place, player).filter(|friend| friend.steady) else {
        return;
    };
    let bubble = game.difficulty.gives_bubble();
    let entity = spawn_player(&mut commands, &art, friend.place, bubble);
    let outfit = Outfit(wardrobe.of_a_friend_in(&look.0));
    commands.entity(entity).insert((Second, outfit));
    puff(&mut commands, friend.place, level.theme, true);
    // A deux, le niveau compte, mais pas son temps.
    time.slowed = true;
}

#[cfg(any(feature = "steam", test))]
fn guest_orders(keys: Res<GuestKeys>, mut heroes: Query<&mut Orders, With<Second>>) {
    for mut orders in &mut heroes {
        *orders = keys.orders();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{hero::Death, level::LevelFile, scroll::Scroll};

    /// Les ennemis visent le plus proche, mais pas celui qui vient de perdre ;
    /// seul, il les interesse toujours, comme avant.
    #[test]
    fn foes_look_at_the_closest_standing_hero() {
        let at = |x: f32| Transform::from_xyz(x, 0.0, 3.0);
        let (near, far) = (at(100.0), at(500.0));
        let standing = Player::default();
        let mut lost = Player::default();
        lost.death = Some(Death::new(false));
        let aim = |heroes: Vec<(&Transform, &Player, bool)>| {
            let cast = Cast::of(heroes).unwrap();
            (cast.main.x, cast.near(Vec2::ZERO).x)
        };
        let both = |player| vec![(&far, &standing, false), (&near, player, true)];
        assert_eq!(aim(both(&standing)), (500.0, 100.0));
        assert_eq!(aim(both(&lost)), (500.0, 500.0));
        assert_eq!(aim(vec![(&near, &lost, false)]), (100.0, 100.0));
        assert!(Cast::of(vec![(&near, &standing, true)]).is_none());
    }

    /// Au point de passage ; mais pres de l'autre quand l'ecran avance seul, et
    /// seulement une fois qu'il est pose.
    #[test]
    fn he_comes_back_where_he_can_play() {
        let mut level = Level::new(&LevelFile::blank("Essai".into()));
        let place = Vec2::new(900.0, 80.0);
        let friend = |steady| Some(Friend { place, steady });
        let spawn = Some(level.spawn);
        assert_eq!(hero::way_back(&level, friend(true)), spawn);
        assert_eq!(hero::way_back(&level, None), spawn);
        level.scroll = Some(Scroll::new(40.0, level.spawn, level.flag, None));
        assert_eq!(hero::way_back(&level, friend(true)), Some(place));
        assert_eq!(hero::way_back(&level, friend(false)), None);
        assert_eq!(hero::way_back(&level, None), spawn);
    }
}
