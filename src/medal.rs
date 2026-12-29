//! Les grosses pieces : trois par niveau, gardees pour toujours une fois le
//! niveau fini.

use std::{collections::BTreeMap, fs};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    art::{Animated, Art, MEDAL_FRAMES},
    game::Game,
    item::Item,
    lang::tr,
    level::{CUSTOM, LevelEntity, SECRET},
    particles::sparkle,
    physics::{TILE, step},
    players::{self, path_of},
    save::write_json,
    ui::UiArt,
};

const FILE: &str = "medals.json";
pub const PER_LEVEL: usize = 3;
/// Dans tout le jeu.
pub const ALL: usize = 45;

/// Celles deja prises dans un niveau, de gauche a droite.
pub type Taken = [bool; PER_LEVEL];

pub fn count(taken: Taken) -> usize {
    taken.into_iter().filter(|&one| one).count()
}

/// Celles de chaque niveau. Le format du fichier : {"1": [true, false, true]}
#[derive(Resource, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Medals(
    BTreeMap<usize, Taken>,
    /// Celles du niveau du joueur en cours, gardees par workshop/unlock.rs.
    #[serde(skip)]
    Taken,
);

impl Medals {
    pub fn load() -> Self {
        Self::load_of(players::current())
    }

    pub fn load_of(player: usize) -> Self {
        let Ok(text) = fs::read_to_string(path_of(player, FILE)) else {
            return Self::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            warn!("Grosses pieces illisibles : {error}");
            Self::default()
        })
    }

    pub fn get(&self, level: usize) -> Taken {
        if level == CUSTOM {
            return self.1;
        }
        self.0.get(&level).copied().unwrap_or_default()
    }

    /// On joue un niveau du joueur : celles qu'il y a deja prises.
    pub fn lend(&mut self, taken: Taken) {
        self.1 = taken;
    }

    /// Ajoute celles d'un niveau fini. Vrai s'il y en a de nouvelles.
    pub fn keep(&mut self, level: usize, taken: Taken) -> bool {
        let before = self.get(level);
        let after = std::array::from_fn(|i| before[i] || taken[i]);
        if after != before {
            self.0.insert(level, after);
        }
        after != before
    }

    /// Celles de l'aventure, sans le monde secret.
    pub fn total(&self) -> usize {
        let adventure = self.0.range(..SECRET);
        adventure.map(|(_, &taken)| count(taken)).sum()
    }

    /// Celles du monde secret, comptees a part.
    pub fn secret_total(&self) -> usize {
        let secret = self.0.range(SECRET..);
        secret.map(|(_, &taken)| count(taken)).sum()
    }

    /// Toutes trouvees : le portail de la carte est ouvert.
    pub fn open_portal(&self) -> bool {
        self.total() >= ALL
    }

    pub fn store(&self) {
        if let Err(error) = write_json(FILE, self) {
            warn!("Impossible d'enregistrer les grosses pieces : {error}");
        }
    }

    /// "Grosses pièces : 2 / 3"
    pub fn summary(taken: usize, among: usize) -> String {
        format!("{} {taken} / {among}", tr("Grosses pièces :", "Big coins:"))
    }
}

/// Une grosse piece sur l'interface, pleine ou vide.
#[derive(Component)]
pub struct Slot(usize);

pub fn spawn_slots(parent: &mut ChildSpawnerCommands, art: &UiArt) {
    for i in 0..PER_LEVEL {
        parent.spawn((
            Slot(i),
            ImageNode::new(art.medal_empty.clone()),
            Node {
                width: Val::Px(30.0),
                height: Val::Px(30.0),
                ..default()
            },
        ));
    }
}

pub fn fill_slot(slot: &Slot, taken: Taken, image: &mut Mut<ImageNode>, art: &UiArt) {
    let wanted = if taken[slot.0] {
        &art.medal_full
    } else {
        &art.medal_empty
    };
    if image.image != *wanted {
        image.image = wanted.clone();
    }
}

/// Celles du compteur en jeu.
#[derive(Component)]
pub struct InGame;

pub fn update_medals(
    game: Res<Game>,
    medals: Res<Medals>,
    art: Res<UiArt>,
    row: Single<&Children, With<InGame>>,
    mut slots: Query<(&Slot, &mut ImageNode)>,
) {
    let before = medals.get(game.level);
    let taken = std::array::from_fn(|i| before[i] || game.medals[i]);
    for &child in *row {
        if let Ok((slot, mut image)) = slots.get_mut(child) {
            fill_slot(slot, taken, &mut image, &art);
        }
    }
}

/// Celle qu'il vient de prendre : s'il meurt aussitot, on montre qu'elle est
/// sauvee.
#[derive(Clone, Copy)]
pub struct Fresh {
    pub index: usize,
    pub place: Vec2,
    at: f32,
}

/// "Aussitot", en secondes.
const RECENT: f32 = 2.5;

impl Fresh {
    pub fn new(index: usize, place: Vec2, at: f32) -> Self {
        Self { index, place, at }
    }

    pub fn is_recent(&self, now: f32) -> bool {
        now - self.at < RECENT
    }
}

/// Elle reapparait, brille et s'envole ; puis sa case bondit dans le compteur.
#[derive(Component)]
pub struct Rescued {
    index: usize,
    from: Vec2,
    age: f32,
}

const SHINE: f32 = 1.0;
const HOP: f32 = 0.45;
const RISE: f32 = 40.0;

impl Rescued {
    /// Sa taille : elle surgit, un peu trop grande, et se referme a la fin.
    fn size(&self) -> f32 {
        let t = (self.age / SHINE).min(1.0);
        match t {
            ..0.15 => 1.3 * t / 0.15,
            ..0.3 => 1.3 - 0.3 * (t - 0.15) / 0.15,
            ..0.75 => 1.0,
            _ => 1.0 - (t - 0.75) / 0.25,
        }
    }

    /// La taille de sa case.
    fn slot_size(&self) -> f32 {
        let t = ((self.age - SHINE) / HOP).clamp(0.0, 1.0);
        1.0 + 0.6 * (t * std::f32::consts::PI).sin()
    }
}

pub fn rescue(commands: &mut Commands, art: &Art, index: usize, place: Vec2) {
    sparkle(commands, place, Item::Medal(index));
    commands.spawn((
        LevelEntity,
        Rescued {
            index,
            from: place,
            age: 0.0,
        },
        Sprite {
            custom_size: Some(Vec2::splat(1.5 * TILE)),
            ..art.medal.sprite(0)
        },
        // Elle tourne bien plus vite que d'habitude.
        Animated {
            first: 0,
            frames: MEDAL_FRAMES,
            fps: 26.0,
        },
        Transform::from_translation(place.extend(4.0)).with_scale(Vec3::ZERO),
    ));
}

pub fn show_rescued(
    mut commands: Commands,
    time: Res<Time>,
    mut rescued: Query<(Entity, &mut Rescued, &mut Transform, &mut Sprite)>,
    rows: Query<&Children, With<InGame>>,
    mut slots: Query<(&Slot, &mut UiTransform)>,
) {
    for (entity, mut medal, mut transform, mut sprite) in &mut rescued {
        let before = medal.age;
        medal.age += step(&time);
        let t = (medal.age / SHINE).min(1.0);
        let place = medal.from + Vec2::Y * RISE * (1.0 - (1.0 - t).powi(2));
        transform.translation = place.extend(4.0);
        transform.scale = Vec3::splat(medal.size());
        // Eblouissante, puis de sa vraie couleur.
        let light = 1.0 + 1.5 * (1.0 - t);
        sprite.color = Color::linear_rgb(light, light, light);
        if before < SHINE && medal.age >= SHINE {
            sparkle(&mut commands, place, Item::Medal(medal.index));
        }
        if medal.age >= SHINE + HOP {
            commands.entity(entity).despawn();
        }
    }
    for &child in rows.iter().flatten() {
        if let Ok((slot, mut transform)) = slots.get_mut(child) {
            let mut medals = rescued.iter().map(|(_, medal, ..)| medal);
            let medal = medals.find(|medal| medal.index == slot.0);
            let scale = Vec2::splat(medal.map_or(1.0, Rescued::slot_size));
            if transform.scale != scale {
                transform.scale = scale;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        item::Item,
        level::{Level, Levels},
    };

    #[test]
    fn medals_are_kept_forever() {
        let mut medals = Medals::default();
        assert!(medals.keep(2, [true, false, false]));
        assert!(!medals.keep(2, [true, false, false]));
        assert!(!medals.keep(2, [false; 3]));
        assert!(medals.keep(2, [false, false, true]));
        assert!(!medals.keep(3, [false; 3]));
        assert_eq!(medals.get(2), [true, false, true]);
        assert_eq!(medals.total(), 2);
        medals.keep(SECRET + 1, [true; PER_LEVEL]);
        assert_eq!((medals.total(), medals.secret_total()), (2, 3));
        // Celles du joueur ne sont ni comptees ni ecrites.
        medals.lend([true; PER_LEVEL]);
        assert_eq!(medals.get(CUSTOM), [true; PER_LEVEL]);
        assert_eq!((medals.total(), medals.secret_total()), (2, 3));
        let text = serde_json::to_string(&medals).unwrap();
        assert!(text.starts_with('{') && !text.contains("1000000"));
        let read: Medals = serde_json::from_str(&text).unwrap();
        assert_eq!(read.get(2), [true, false, true]);
    }

    /// Seulement juste apres l'avoir prise ; et tout finit a sa taille.
    #[test]
    fn a_fresh_medal_shines_then_hops() {
        let fresh = Fresh::new(1, Vec2::ZERO, 10.0);
        assert!(fresh.is_recent(10.5) && !fresh.is_recent(10.0 + RECENT));
        let at = |age| Rescued {
            index: 1,
            from: Vec2::ZERO,
            age,
        };
        assert_eq!((at(0.0).size(), at(0.0).slot_size()), (0.0, 1.0));
        assert!(at(0.5).size() == 1.0 && at(SHINE).size() == 0.0);
        assert!(at(SHINE + HOP / 2.0).slot_size() > 1.5);
        assert!((at(SHINE + HOP).slot_size() - 1.0).abs() < 0.001);
    }

    /// Un vrai systeme : la piece disparait, et sa case reprend sa taille.
    #[test]
    fn the_right_slot_hops_and_settles() {
        let mut world = World::new();
        world.init_resource::<Time>();
        let slots = [0, 1, 2].map(|i| world.spawn((Slot(i), UiTransform::default())).id());
        world.spawn(InGame).add_children(&slots);
        let medal = Rescued {
            index: 1,
            from: Vec2::ZERO,
            age: 0.0,
        };
        let medal = world
            .spawn((medal, Transform::default(), Sprite::default()))
            .id();
        let mut highest = [1.0_f32; PER_LEVEL];
        for _ in 0..120 {
            let mut time = world.resource_mut::<Time>();
            time.advance_by(std::time::Duration::from_millis(16));
            world.run_system_cached(show_rescued).unwrap();
            for (high, &slot) in highest.iter_mut().zip(&slots) {
                *high = high.max(world.get::<UiTransform>(slot).unwrap().scale.x);
            }
        }
        assert!(world.get_entity(medal).is_err());
        assert!(highest[1] > 1.5 && highest[0] == 1.0 && highest[2] == 1.0);
        for slot in slots {
            assert_eq!(world.get::<UiTransform>(slot).unwrap().scale, Vec2::ONE);
        }
    }

    /// Trois par niveau, numerotees de gauche a droite.
    #[test]
    fn every_level_has_three_medals() {
        let levels = Levels::load();
        assert_eq!(levels.names().count() * PER_LEVEL, ALL);
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            let mut found: Vec<_> = level
                .items
                .iter()
                .filter_map(|(item, place)| match item {
                    Item::Medal(index) => Some((*index, place.x)),
                    _ => None,
                })
                .collect();
            found.sort_by(|a, b| a.1.total_cmp(&b.1));
            let order: Vec<_> = found.iter().map(|medal| medal.0).collect();
            assert_eq!(order, [0, 1, 2], "niveau {number}");
        }
    }
}
