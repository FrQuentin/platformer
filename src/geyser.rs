//! Les geysers de sable du desert : le sol fremit, puis le sable jaillit et
//! emporte le heros, sans le blesser. Le jet d'une baleine marche pareil.

use bevy::{audio::Volume, prelude::*};

use crate::{
    access::{Notice, What},
    ambience::nearness,
    art::Art,
    bits::{Bit, Toss, throw},
    camera::{SHAKE_TIME, Shake},
    level::{Level, LevelEntity, Theme},
    physics::{TILE, step},
    player::{PLAYER_SIZE, Player},
    settings::Settings,
    sound::volume,
    times::LevelTime,
};

/// Repos, puis avertissement, puis jet.
const RUMBLE: f32 = 1.4;
const ERUPT: f32 = 2.1;
const CYCLE: f32 = 3.6;
/// Duree de sa montee, puis de sa retombee.
const RISE: f32 = 0.18;
const DROP: f32 = 0.35;

const HEIGHT: f32 = 4.5 * TILE;
/// Demi-largeur du jet, et vitesse a laquelle il emporte le heros.
const REACH: f32 = 18.0;
pub const LIFT: f32 = 560.0;
/// Retomber dans le meme jet ne compte pas comme un nouvel envol.
pub const FLIGHT: f32 = CYCLE - ERUPT + 0.1;

/// Images par ligne de geyser.png : le sable, puis l'eau.
pub const COLUMNS: usize = 9;

/// Les cases de geyser.png (voir generate_worlds.py).
mod image {
    pub const JET: usize = 0; // quatre images
    pub const TOP: usize = 4; // quatre images
    pub const VENT: usize = 8;
}
const SIZE: Vec2 = Vec2::new(1.5 * TILE, TILE);
const PARTS: usize = 6;
/// La hauteur ou l'on range un jet eteint.
const AWAY: f32 = -1000.0;

/// Un geyser, designe par le milieu de sa case au ras du sol.
#[derive(Clone, Copy)]
pub struct Geyser(pub Vec2);

impl Geyser {
    fn ground(&self) -> f32 {
        self.0.y - TILE / 2.0
    }

    /// Decale selon la colonne : les voisins ne jaillissent pas ensemble.
    fn clock(&self, time: f32) -> f32 {
        time + self.0.x / TILE * 0.37
    }

    pub fn rumbles(&self, time: f32) -> bool {
        (RUMBLE..ERUPT).contains(&(self.clock(time) % CYCLE))
    }

    /// La hauteur du jet, 0 au repos.
    fn height(&self, time: f32) -> f32 {
        let clock = self.clock(time) % CYCLE;
        let rising = (clock - ERUPT) / RISE;
        let falling = (CYCLE - clock) / DROP;
        HEIGHT * rising.min(falling).clamp(0.0, 1.0)
    }

    /// Ou dessiner un morceau du jet. Rien sous la premiere case du sol : il
    /// se verrait dans les salles secretes, ou sous une baleine.
    fn part_place(&self, part: usize, time: f32) -> Option<f32> {
        let height = self.height(time);
        let y = self.ground() + height - (part as f32 + 0.5) * TILE;
        (height > 0.0 && y >= self.ground() - TILE / 2.0).then_some(y)
    }

    /// Vient-il de jaillir, entre ces deux instants ?
    fn bursts(&self, before: f32, now: f32) -> bool {
        let count = |time| ((self.clock(time) - ERUPT) / CYCLE).floor();
        count(now) > count(before)
    }

    /// Le jet touche-t-il les pieds du heros ?
    pub fn lifts(&self, hero: Vec2, time: f32) -> bool {
        let feet = hero.y - PLAYER_SIZE.y / 2.0 - self.ground();
        (hero.x - self.0.x).abs() < REACH && feet > -2.0 && feet < self.height(time)
    }
}

/// Un morceau du jet : 0 = le sommet, puis de haut en bas.
#[derive(Component)]
pub struct Jet {
    geyser: usize,
    part: usize,
}

/// Le petit tas de sable qui montre ou il est.
#[derive(Component)]
pub struct Vent(usize);

/// Le bruit du jet.
#[derive(Resource)]
pub struct Roar(Handle<AudioSource>);

pub fn load_roar(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Roar(assets.load("sounds/geyser.ogg")));
}

/// Le haut du jet, pour l'editeur.
pub fn sprite(art: &Art, theme: Theme) -> Sprite {
    let row = if theme.has_sea() { COLUMNS } else { 0 };
    Sprite {
        custom_size: Some(SIZE),
        ..art.geyser.sprite(row + image::TOP)
    }
}

pub fn spawn_geysers(commands: &mut Commands, art: &Art, level: &Level) {
    let row = if level.theme.has_sea() { COLUMNS } else { 0 };
    let sprite = |index| Sprite {
        custom_size: Some(SIZE),
        ..art.geyser.sprite(row + index)
    };
    for (index, geyser) in level.geysers.iter().enumerate() {
        commands.spawn((
            LevelEntity,
            Vent(index),
            sprite(image::VENT),
            Transform::from_translation(geyser.0.extend(0.1)),
        ));
        for part in 0..PARTS {
            commands.spawn((
                LevelEntity,
                Jet {
                    geyser: index,
                    part,
                },
                sprite(image::JET),
                // Derriere le sol : il en sort. geyser_eruptions le place.
                Transform::from_xyz(geyser.0.x, AWAY, -0.5),
            ));
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn geyser_eruptions(
    mut commands: Commands,
    clock: Res<Time>,
    time: Res<LevelTime>,
    roar: Res<Roar>,
    settings: Res<Settings>,
    level: Res<Level>,
    hero: Single<&Transform, (With<Player>, Without<Jet>, Without<Vent>)>,
    mut jets: Query<(&Jet, &mut Transform, &mut Sprite), Without<Vent>>,
    mut vents: Query<(&Vent, &mut Transform), Without<Jet>>,
    mut shake: ResMut<Shake>,
    mut before: Local<f32>,
    mut grains: Local<f32>,
    mut seed: Local<u32>,
    mut notices: MessageWriter<Notice>,
) {
    let now = time.seconds();
    for (jet, mut transform, mut sprite) in &mut jets {
        let geyser = level.geysers[jet.geyser];
        // Range loin du niveau : title.rs decide deja de sa visibilite.
        transform.translation.y = geyser.part_place(jet.part, now).unwrap_or(AWAY);
        let first = if jet.part == 0 {
            image::TOP
        } else {
            image::JET
        } + if level.theme.has_sea() { COLUMNS } else { 0 };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = first + (now * 18.0) as usize % 4;
        }
    }
    for (vent, mut transform) in &mut vents {
        let geyser = level.geysers[vent.0];
        let shift = if geyser.rumbles(now) {
            (now * 80.0).sin() * 2.0
        } else {
            0.0
        };
        transform.translation.x = geyser.0.x + shift;
    }

    // Les grains qui volent, seulement pres du heros.
    let place = hero.translation.truncate();
    *grains -= step(&clock);
    if *grains <= 0.0 {
        *grains = 0.05;
        for geyser in &level.geysers {
            if (geyser.0.x - place.x).abs() < 20.0 * TILE {
                *seed = seed.wrapping_add(1);
                let chance = (*seed as f32 * 0.618_034).fract();
                throw_grain(&mut commands, geyser, now, chance, level.theme.has_sea());
            }
        }
    }

    // Si plusieurs jaillissent ensemble, seul le plus proche s'entend.
    let near = level
        .geysers
        .iter()
        .filter(|geyser| geyser.bursts(*before, now))
        .map(|geyser| {
            let near = nearness(place.distance(geyser.0), 14.0);
            notices.write_batch((near > 0.0).then_some(Notice::at(What::Geyser, geyser.0)));
            near
        })
        .fold(0.0, f32::max);
    *before = now;
    if near > 0.0 {
        let volume = volume(&settings, settings.sfx) * Volume::Linear(near);
        commands.spawn((
            AudioPlayer::new(roar.0.clone()),
            PlaybackSettings::DESPAWN.with_volume(volume),
        ));
        shake.0 = shake.0.max(0.5 * near * SHAKE_TIME);
    }
}

/// `chance` : de 0 a 1.
fn throw_grain(commands: &mut Commands, geyser: &Geyser, now: f32, chance: f32, water: bool) {
    let height = geyser.height(now);
    let side = chance * 2.0 - 1.0;
    let velocity = if height > 0.5 * HEIGHT {
        Vec2::new(side * 130.0, 150.0 + 90.0 * chance)
    } else if geyser.rumbles(now) {
        Vec2::new(side * 60.0, 70.0 + 70.0 * chance)
    } else {
        return;
    };
    let toss = Toss {
        velocity,
        gravity: 520.0,
        life: 0.7,
    };
    let color = match (water, chance < 0.5) {
        (false, true) => Color::srgb_u8(255, 236, 180),
        (false, false) => Color::srgb_u8(196, 140, 74),
        (true, true) => Color::srgb_u8(232, 250, 255),
        (true, false) => Color::srgb_u8(98, 186, 232),
    };
    let from = Vec2::new(geyser.0.x + side * 14.0, geyser.ground() + height);
    let bit = if water { Bit::Goo } else { Bit::Dust };
    throw(commands, from, bit, color, toss);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_jet_never_shows_underground() {
        let geyser = Geyser(Vec2::new(0.0, 80.0));
        for step in 0..360 {
            let time = step as f32 * 0.01;
            let places: Vec<f32> = (0..PARTS)
                .filter_map(|part| geyser.part_place(part, time))
                .collect();
            // Il reste dans la premiere case du sol, et part bien du sol.
            let bottom = places
                .iter()
                .fold(f32::MAX, |low, y| low.min(y - TILE / 2.0));
            assert!(bottom >= geyser.ground() - TILE);
            assert!(places.is_empty() || bottom <= geyser.ground());
        }
    }

    #[test]
    fn a_geyser_warns_then_lifts() {
        let geyser = Geyser(Vec2::new(0.0, 80.0));
        let standing = Vec2::new(0.0, 64.0 + PLAYER_SIZE.y / 2.0);
        assert!(!geyser.lifts(standing, 0.5));
        assert!(geyser.rumbles(1.8) && !geyser.lifts(standing, 1.8));
        assert!(geyser.bursts(2.0, 2.2) && !geyser.bursts(2.2, 2.4));
        assert!(geyser.lifts(standing, 2.5));
        assert!(!geyser.lifts(standing + Vec2::X * 40.0, 2.5));
        assert!(!geyser.lifts(standing + Vec2::Y * (HEIGHT + 1.0), 2.5));
    }
}
