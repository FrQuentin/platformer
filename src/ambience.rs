//! Les sons du decor, plus forts quand on approche : les ambiances en boucle
//! et le choc des presses.

use bevy::{
    audio::{PlaybackMode, Volume},
    prelude::*,
};

use crate::{
    access::{Notice, What},
    camera::{SHAKE_TIME, Shake},
    hazard::Trap,
    item::Item,
    level::Level,
    menu::AppState,
    pan::{Loudest, placed, placed_volume, spot},
    particles::{ice_shards, puff, scrap_bits, smoke},
    physics::TILE,
    player::Player,
    settings::Settings,
    sound::volume,
    times::LevelTime,
    water::splash,
};

#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Ambience {
    /// Le souffle des portails.
    Portal,
    /// Le bourdonnement des lasers allumes.
    Laser,
    /// Le tintement d'un bonus a ramasser.
    Bonus,
    /// La petite melodie de l'etoile, tant qu'elle protege.
    Star,
}

impl Ambience {
    const ALL: [(Self, &str); 4] = [
        (Self::Portal, "sounds/ambience/portal.ogg"),
        (Self::Laser, "sounds/ambience/laser.ogg"),
        (Self::Bonus, "sounds/ambience/bonus.ogg"),
        (Self::Star, "sounds/ambience/star.ogg"),
    ];
}

/// Son volume actuel, de 0 a 1 : il glisse vers celui voulu.
#[derive(Component, Default)]
struct Loudness(f32);

/// Changement de volume par seconde.
const FADE: f32 = 6.0;
/// La vitesse a laquelle il change de cote.
const TURN: f32 = 8.0;

pub struct AmbiencePlugin;

impl Plugin for AmbiencePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_ambience)
            .add_systems(Update, update_ambience);
    }
}

/// Le choc d'une presse contre le sol.
#[derive(Resource)]
pub struct Thud(Handle<AudioSource>);

/// Le broyeur qui mache.
#[derive(Resource)]
pub struct Crunch(Handle<AudioSource>);

/// Un coup de canon, celui d'un canon a glace, son bloc qui se brise, et un
/// piranha qui bondit.
#[derive(Resource)]
pub struct Blast([Handle<AudioSource>; 4]);

fn spawn_ambience(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Thud(assets.load("sounds/crusher.ogg")));
    commands.insert_resource(Crunch(assets.load("sounds/grinder.ogg")));
    let shots = ["cannon", "ice_shot", "shatter", "splash"];
    commands.insert_resource(Blast(
        shots.map(|name| assets.load(format!("sounds/{name}.ogg"))),
    ));
    for (ambience, path) in Ambience::ALL {
        commands.spawn((
            ambience,
            Loudness::default(),
            AudioPlayer::new(assets.load::<AudioSource>(path)),
            PlaybackSettings {
                mode: PlaybackMode::Loop,
                // update_ambience le lance quand il faut.
                paused: true,
                spatial: true,
                ..default()
            },
            spot(0.0),
        ));
    }
}

/// 1 tout pres, 0 a `reach` cases ou plus.
pub fn nearness(distance: f32, reach: f32) -> f32 {
    (1.0 - distance / (reach * TILE)).clamp(0.0, 1.0).powi(2)
}

/// Le volume voulu et son cote : ceux de la source la plus forte.
fn wanted<'a>(
    ambience: Ambience,
    place: Vec2,
    star: f32,
    level: &Level,
    time: f32,
    items: impl Iterator<Item = (&'a Transform, &'a Item)>,
) -> Loudest {
    match ambience {
        // Une porte ne bourdonne pas.
        Ambience::Portal => level
            .portals
            .iter()
            .filter(|_| !level.has_doors())
            .flat_map(|(entrance, exit)| [entrance, exit])
            .map(|portal| {
                let loud = nearness(place.distance(*portal), 9.0);
                (loud, portal.x - place.x)
            })
            .collect(),
        Ambience::Laser => level
            .hazards
            .iter()
            .filter_map(|hazard| {
                let Trap::Laser { length } = hazard.trap else {
                    return None;
                };
                let pose = hazard.pose(time);
                // Jusqu'au point du rayon le plus proche.
                let gap = (place - pose.center).abs() - Vec2::new(0.0, length / 2.0);
                // Le rayon pale qui previent s'entend deja un peu.
                let loud = nearness(gap.max(Vec2::ZERO).length(), 8.0) * pose.alpha;
                Some((loud, pose.center.x - place.x))
            })
            .collect(),
        Ambience::Bonus => items
            .filter(|(_, item)| {
                !matches!(
                    item,
                    Item::Coin | Item::Gem | Item::Flame | Item::Checkpoint
                )
            })
            .map(|(transform, _)| {
                let bonus = transform.translation.truncate();
                (nearness(place.distance(bonus), 7.0), bonus.x - place.x)
            })
            .collect(),
        // Elle s'eteint pendant la derniere seconde.
        Ambience::Star => Loudest {
            loud: star.clamp(0.0, 1.0),
            gap: 0.0,
        },
    }
}

/// Une presse qui s'ecrase s'entend, et fait trembler un peu la camera.
pub fn crusher_impacts(
    mut commands: Commands,
    mut before: Local<f32>,
    time: Res<LevelTime>,
    thud: Res<Thud>,
    settings: Res<Settings>,
    level: Res<Level>,
    player: Single<&Transform, With<Player>>,
    mut shake: ResMut<Shake>,
    mut notices: MessageWriter<Notice>,
) {
    let now = time.seconds();
    let place = player.translation.truncate();
    // Si plusieurs tombent ensemble, seule la plus proche compte.
    let near: Loudest = level
        .hazards
        .iter()
        .filter_map(|hazard| hazard.impact(*before, now))
        .map(|impact| {
            let near = nearness(place.distance(impact), 12.0);
            if near > 0.0 {
                for side in [-0.5, 0.5] {
                    let foot = impact + Vec2::new(side, -0.5) * TILE;
                    puff(&mut commands, foot, level.theme, true);
                }
                notices.write(Notice::at(What::Crusher, impact));
            }
            (near, impact.x - place.x)
        })
        .collect();
    *before = now;
    if near.loud == 0.0 {
        return;
    }
    let volume = volume(&settings, settings.sfx) * Volume::Linear(near.loud);
    commands.spawn(placed(&thud.0, volume, 1.0, near.gap));
    // Plus leger que l'attaque vers le bas.
    shake.0 = shake.0.max(0.8 * near.loud * SHAKE_TIME);
}

/// La ferraille broyee s'entend, et il en saute des morceaux.
pub fn scrap_crunches(
    mut commands: Commands,
    mut before: Local<f32>,
    time: Res<LevelTime>,
    crunch: Res<Crunch>,
    settings: Res<Settings>,
    level: Res<Level>,
    player: Single<&Transform, With<Player>>,
    mut notices: MessageWriter<Notice>,
) {
    let now = time.seconds();
    let place = player.translation.truncate();
    let crunched = level.hazards.iter();
    let near: Loudest = crunched
        .filter_map(|hazard| hazard.crunch(*before, now))
        .map(|teeth| {
            let near = nearness(place.distance(teeth), 16.0);
            if near > 0.0 {
                scrap_bits(&mut commands, teeth);
                notices.write(Notice::at(What::Grinder, teeth));
            }
            (near, teeth.x - place.x)
        })
        .collect();
    *before = now;
    if near.loud > 0.0 {
        let volume = volume(&settings, settings.sfx) * Volume::Linear(near.loud);
        commands.spawn(placed(&crunch.0, volume, 1.0, near.gap));
    }
}

/// Un canon qui tire fume, et s'entend quand on est pres.
#[allow(clippy::too_many_arguments)]
pub fn cannon_shots(
    mut commands: Commands,
    mut before: Local<f32>,
    time: Res<LevelTime>,
    blast: Res<Blast>,
    settings: Res<Settings>,
    level: Res<Level>,
    player: Single<&Transform, With<Player>>,
    mut notices: MessageWriter<Notice>,
) {
    let now = time.seconds();
    let place = player.translation.truncate();
    let mut near = [Loudest::default(); 4];
    for hazard in &level.hazards {
        let ice = usize::from(hazard.breakable());
        if let Some(muzzle) = hazard.shot(*before, now) {
            let loud = nearness(place.distance(muzzle), 18.0);
            if loud > 0.0 {
                smoke(&mut commands, muzzle);
                let what = if hazard.breakable() {
                    What::IceCannon
                } else {
                    What::Cannon
                };
                notices.write(Notice::at(what, muzzle));
            }
            near[ice].hear(loud, muzzle.x - place.x);
        }
        if let Some(place_of_crash) = hazard.crash(*before, now)
            && !level.is_shattered(hazard, *before)
        {
            let loud = nearness(place.distance(place_of_crash), 14.0);
            if loud > 0.0 {
                ice_shards(&mut commands, place_of_crash);
            }
            near[2].hear(0.7 * loud, place_of_crash.x - place.x);
        }
        if let Some(place_of_leap) = hazard.surfaces(*before, now)
            && !level.water
            && !level.is_shattered(hazard, now)
        {
            let loud = nearness(place.distance(place_of_leap), 14.0);
            if loud > 0.0 {
                splash(&mut commands, place_of_leap, 0.5);
                // Pas quand il replonge.
                if hazard.pose(now).center.y > place_of_leap.y {
                    notices.write(Notice::at(What::Piranha, place_of_leap));
                }
            }
            near[3].hear(0.6 * loud, place_of_leap.x - place.x);
        }
    }
    *before = now;
    for (near, sound) in near.into_iter().zip(&blast.0) {
        if near.loud > 0.0 {
            let volume = volume(&settings, settings.sfx) * Volume::Linear(near.loud);
            commands.spawn(placed(sound, volume, 1.0, near.gap));
        }
    }
}

fn update_ambience(
    time: Res<Time>,
    level_time: Res<LevelTime>,
    state: Res<State<AppState>>,
    settings: Res<Settings>,
    level: Res<Level>,
    player: Single<(&Transform, &Player)>,
    items: Query<(&Transform, &Item)>,
    mut sounds: Query<
        (
            &Ambience,
            &mut Loudness,
            &mut SpatialAudioSink,
            &mut Transform,
        ),
        (Without<Player>, Without<Item>),
    >,
) {
    let (transform, player) = player.into_inner();
    let place = transform.translation.truncate();
    for (ambience, mut loudness, mut sink, mut ear) in &mut sounds {
        // Silence dans les menus et pendant l'animation de la mort.
        let target = if *state.get() == AppState::Playing && player.death.is_none() {
            let time = level_time.seconds();
            wanted(*ambience, place, player.star, &level, time, items.iter())
        } else {
            Loudest::default()
        };
        let change = FADE * time.delta_secs();
        loudness.0 += (target.loud - loudness.0).clamp(-change, change);
        // Un autre portail devient le plus proche : le son traverse, sans sauter.
        if target.loud > 0.0 {
            let turn = (TURN * time.delta_secs()).min(1.0);
            let goal = spot(target.gap).translation;
            ear.translation = ear.translation.lerp(goal, turn);
        }
        if loudness.0 > 0.0 {
            let volume = volume(&settings, settings.sfx) * Volume::Linear(loudness.0);
            sink.set_volume(placed_volume(volume));
            sink.play();
        } else {
            sink.pause();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    #[test]
    fn a_crusher_lands_once_per_cycle_on_the_ground() {
        let level = Level::new(Levels::load().get(8).unwrap());
        let crusher = level
            .hazards
            .iter()
            .find(|hazard| matches!(hazard.trap, Trap::Crusher { .. }))
            .unwrap();
        // Dix cycles de trois secondes, a 60 images par seconde.
        let frame = |i: i32| i as f32 / 60.0;
        let mut count = 0;
        for i in 0..1800 {
            if let Some(place) = crusher.impact(frame(i), frame(i + 1)) {
                count += 1;
                let center = crusher.pose(frame(i + 1)).center;
                assert!(center.distance(place + Vec2::Y * TILE / 2.0) < 0.1);
            }
        }
        assert_eq!(count, 10);
        // Le chrono repart a zero avec le niveau : pas de faux choc.
        assert!(crusher.impact(50.0, 0.0).is_none());
    }

    fn hear(ambience: Ambience, level: &Level, place: Vec2, time: f32) -> f32 {
        wanted(ambience, place, 0.0, level, time, std::iter::empty()).loud
    }

    #[test]
    fn portals_and_lasers_are_heard_only_nearby() {
        let level = Level::new(Levels::load().get(12).unwrap());
        let far = Vec2::new(-2000.0, 0.0);
        let (entrance, exit) = level.portals[0];
        assert_eq!(hear(Ambience::Portal, &level, entrance, 0.0), 1.0);
        assert_eq!(hear(Ambience::Portal, &level, exit, 0.0), 1.0);
        assert_eq!(hear(Ambience::Portal, &level, far, 0.0), 0.0);

        let laser = level
            .hazards
            .iter()
            .find(|hazard| matches!(hazard.trap, Trap::Laser { .. }))
            .unwrap();
        let beam = laser.pose(0.0).center;
        // Sur un cycle, il s'eteint puis se rallume.
        let heard: Vec<f32> = (0..28)
            .map(|i| hear(Ambience::Laser, &level, beam, i as f32 * 0.1))
            .collect();
        assert!(heard.contains(&1.0) && heard.iter().any(|&volume| volume < 0.1));
        assert_eq!(hear(Ambience::Laser, &level, far, 2.0), 0.0);
    }
}
