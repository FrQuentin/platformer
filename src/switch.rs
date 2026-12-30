//! Les dalles a rune : quand on marche dessus, des plateformes apparaissent un
//! moment. Une caisse posee dessus les garde. Chaque plateforme obeit a la dalle
//! la plus proche. Rien ne se ferme : on ne peut pas rester coince.

use bevy::prelude::*;

use crate::{
    art::{Art, switches as image},
    hazard::{INTACT, Kind, platform_part},
    level::{Level, LevelEntity},
    physics::TILE,
    player::{PLAYER_SIZE, Player},
    sound::Sfx,
    times::LevelTime,
};

/// Leurs symboles en memoire, ecrits 'µ' et '¬' dans les fichiers (voir note.rs).
pub const PLATE: char = '\u{7}';
pub const SUMMONED: char = '\u{8}';

/// Le temps qu'elles restent quand on quitte la dalle.
pub const STAYS: f32 = 7.0;
/// Elles clignotent avant de partir.
const WARNING: f32 = 2.0;
/// A quelle distance du milieu de la dalle on appuie dessus.
const HALF: f32 = 20.0;

/// La plateforme est la tant qu'il lui reste du temps. Ce temps est a sa place
/// dans `Level::touched`, pour que le solveur puisse essayer plusieurs suites.
pub fn is_summoned(left: f32) -> bool {
    left > 0.0
}

impl Level {
    /// Donne sa dalle a chaque plateforme.
    pub fn link_plates(&mut self) {
        for platform in &mut self.platforms {
            if let Kind::Summoned(plate) = &mut platform.kind {
                let far = |place: &Vec2| place.distance_squared(platform.home);
                let near = |a: &(usize, &Vec2), b: &(usize, &Vec2)| far(a.1).total_cmp(&far(b.1));
                *plate = self.plates.iter().enumerate().min_by(near).map(|one| one.0);
            }
        }
    }

    /// Ces pieds, ou ce fond de caisse, sont-ils sur cette dalle ?
    fn weighs_on(&self, plate: usize, feet: Vec2) -> bool {
        let floor = self.plates[plate] - Vec2::Y * TILE / 2.0;
        (feet.x - floor.x).abs() < HALF && (feet.y - floor.y).abs() < 4.0
    }

    /// Le heros, pose a cette place, est-il sur cette dalle ?
    pub fn is_on_plate(&self, plate: usize, hero: Vec2) -> bool {
        self.weighs_on(plate, hero - Vec2::Y * PLAYER_SIZE.y / 2.0)
    }

    /// Et cette caisse ?
    pub fn box_on_plate(&self, touched: &[f32], index: usize, plate: usize) -> bool {
        let place = self.box_place(touched, index).0;
        self.weighs_on(plate, place - Vec2::Y * crate::boxes::SIZE.y / 2.0)
    }

    /// Le heros ou une caisse appuie-t-il sur cette dalle ?
    fn is_pressed(&self, touched: &[f32], plate: usize, heroes: &[Vec2]) -> bool {
        heroes.iter().any(|&hero| self.is_on_plate(plate, hero))
            || (0..self.crates.len()).any(|index| self.box_on_plate(touched, index, plate))
    }

    /// Une image de plus. `heroes` : la place de ceux qui sont poses. Vrai si une
    /// dalle vient de s'enfoncer.
    pub fn press_plates(
        &self,
        touched: &mut [f32],
        heroes: impl IntoIterator<Item = Vec2>,
        dt: f32,
    ) -> bool {
        if self.plates.is_empty() {
            return false;
        }
        let heroes: Vec<_> = heroes.into_iter().collect();
        let pressed: Vec<_> = (0..self.plates.len())
            .map(|plate| self.is_pressed(touched, plate, &heroes))
            .collect();
        let mut clicked = false;
        for (index, platform) in self.platforms.iter().enumerate() {
            let Kind::Summoned(Some(plate)) = platform.kind else {
                continue;
            };
            if pressed[plate] {
                clicked |= touched[index] < STAYS - 0.5;
                touched[index] = STAYS;
            } else if touched[index] > 0.0 {
                touched[index] = (touched[index] - dt).max(0.0);
            }
        }
        clicked
    }

    /// Toutes eteintes, comme au debut.
    pub fn rest_plates(&mut self) {
        for (platform, left) in self.platforms.iter().zip(&mut self.touched) {
            if matches!(platform.kind, Kind::Summoned(_)) {
                *left = INTACT;
            }
        }
    }

    /// De quoi distinguer deux moments ou elles ne sont pas pareilles.
    pub fn plate_key(&self, touched: &[f32]) -> i32 {
        let platforms = self.platforms.iter().zip(touched).zip(1..);
        platforms
            .filter(|((platform, _), _)| matches!(platform.kind, Kind::Summoned(_)))
            .map(|((_, left), rank)| rank * left.max(0.0).ceil() as i32)
            .sum()
    }
}

#[derive(Component)]
pub struct PlateLook(usize);

/// Une case de plateforme : son numero, et son image.
#[derive(Component)]
pub struct Slab(usize, usize);

/// L'image d'un outil de l'editeur.
pub fn sprite(art: &Art, symbol: char) -> Sprite {
    art.switches.sprite(if symbol == PLATE {
        image::PLATE
    } else {
        image::LIT + platform_part(0, 1)
    })
}

pub fn spawn_plates(commands: &mut Commands, art: &Art, level: &Level) {
    for (index, place) in level.plates.iter().enumerate() {
        commands.spawn((
            LevelEntity,
            PlateLook(index),
            art.switches.sprite(image::PLATE),
            Transform::from_translation(place.extend(0.6)),
        ));
    }
    for (index, platform) in level.platforms.iter().enumerate() {
        if !matches!(platform.kind, Kind::Summoned(_)) {
            continue;
        }
        let count = (platform.width / TILE) as usize;
        for i in 0..count {
            let x = (i as f32 - (count as f32 - 1.0) / 2.0) * TILE;
            let place = platform.home + Vec2::new(x, -TILE / 2.0);
            let part = platform_part(i, count);
            commands.spawn((
                LevelEntity,
                Slab(index, part),
                art.switches.sprite(image::GHOST + part),
                Transform::from_translation(place.extend(0.5)),
            ));
        }
    }
}

/// Elles s'allument, clignotent, puis s'eteignent ; un tic-tac le fait entendre.
pub fn show_plates(
    level: Res<Level>,
    clock: Res<LevelTime>,
    players: Query<(&Transform, &Player)>,
    mut plates: Query<(&PlateLook, &mut Sprite), Without<Slab>>,
    mut slabs: Query<(&Slab, &mut Sprite), Without<PlateLook>>,
    mut last: Local<f32>,
    mut sfx: MessageWriter<Sfx>,
) {
    if level.plates.is_empty() {
        return;
    }
    let place = |at: &Transform| at.translation.truncate();
    let heroes: Vec<_> = players.iter().map(|(at, _)| place(at)).collect();
    let standing: Vec<_> = players
        .iter()
        .filter(|(_, player)| player.grounded)
        .map(|(at, _)| place(at))
        .collect();
    let show = |sprite: &mut Sprite, index: usize| {
        if let Some(atlas) = &mut sprite.texture_atlas
            && atlas.index != index
        {
            atlas.index = index;
        }
    };
    for (look, mut sprite) in &mut plates {
        let down = level.is_pressed(&level.touched, look.0, &standing);
        show(&mut sprite, image::PLATE + usize::from(down));
    }
    for (slab, mut sprite) in &mut slabs {
        let left = level.touched[slab.0];
        let blinks = left < WARNING && clock.seconds() % 0.24 < 0.1;
        let lit = is_summoned(left) && !blinks;
        show(
            &mut sprite,
            if lit { image::LIT } else { image::GHOST } + slab.1,
        );
    }
    // La plus pressee de celles qui sont pres d'un heros.
    let near = level.platforms.iter().zip(&level.touched);
    let near = near.filter(|(platform, left)| {
        let mine = matches!(platform.kind, Kind::Summoned(_)) && is_summoned(**left);
        let close = |hero: &Vec2| platform.home.distance(*hero) < 16.0 * TILE;
        mine && heroes.iter().any(close)
    });
    let left = near.map(|(_, left)| *left).fold(STAYS, f32::min);
    let beat = if left < WARNING { 0.25 } else { 0.5 };
    if left < STAYS && (left / beat).floor() < (*last / beat).floor() {
        sfx.write(Sfx::Tick);
    }
    *last = left;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{boxes::BOX, level::LevelFile};

    const DT: f32 = 1.0 / 60.0;

    fn level(cells: &[(i32, i32, char)]) -> Level {
        let mut file = LevelFile::blank("Essai".into());
        for &(x, y, symbol) in cells {
            file.paint(IVec2::new(x, y), symbol).unwrap();
        }
        Level::new(&file)
    }

    fn on(level: &Level, plate: usize) -> Vec2 {
        level.plates[plate] + Vec2::Y * (PLAYER_SIZE.y - TILE) / 2.0
    }

    /// Un pas l'allume, elle reste un moment, puis s'en va.
    #[test]
    fn a_step_summons_the_platform_for_a_while() {
        let row = [1, 2, 3].map(|x| (40 + x, 5, SUMMONED));
        let level = level(&[&row[..], &[(35, 2, PLATE)]].concat());
        assert_eq!(level.platforms.len(), 1);
        let mut touched = level.touched.clone();
        let there = |touched: &[f32]| level.platform_present(touched, 0, 0.0);
        assert!(!there(&touched));
        let hero = Some(on(&level, 0));
        assert!(level.press_plates(&mut touched, hero, DT) && there(&touched));
        assert!(!level.press_plates(&mut touched, hero, DT));
        let mut lasted = 0.0;
        while there(&touched) {
            level.press_plates(&mut touched, None, DT);
            lasted += DT;
        }
        assert!((lasted - STAYS).abs() < 0.1, "{lasted}");
    }

    /// Une caisse la garde enfoncee.
    #[test]
    fn a_crate_holds_the_plate() {
        let level = level(&[(35, 2, BOX), (41, 5, SUMMONED)]);
        let mut level = level;
        level.plates.push(Vec2::new(35.5, 2.5) * TILE);
        level.link_plates();
        let mut touched = level.touched.clone();
        for _ in 0..1200 {
            level.press_plates(&mut touched, None, DT);
        }
        assert!(level.platform_present(&touched, 0, 0.0));
    }

    /// Chacune obeit a la dalle la plus proche.
    #[test]
    fn platforms_obey_the_nearest_plate() {
        let level = level(&[
            (30, 2, PLATE),
            (50, 2, PLATE),
            (33, 5, SUMMONED),
            (47, 5, SUMMONED),
        ]);
        let mut touched = level.touched.clone();
        level.press_plates(&mut touched, Some(on(&level, 0)), DT);
        for (index, platform) in level.platforms.iter().enumerate() {
            let left = platform.home.x < 40.0 * TILE;
            assert_eq!(level.platform_present(&touched, index, 0.0), left);
        }
    }
}
