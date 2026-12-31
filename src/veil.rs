//! Les faux murs : ils ont l'air pleins, mais on passe a travers. Tout ce qui se
//! touche s'efface d'un coup quand le heros y entre. Une etincelle, de temps en
//! temps, les trahit a qui regarde bien.

use bevy::{platform::collections::HashSet, prelude::*};

use crate::{
    access::{Notice, What},
    art::Art,
    bits::{Bit, Toss, throw},
    level::{Level, LevelEntity, LevelFile, SLOPES, SOLID, center, veil_sprite},
    physics::{TILE, step},
    player::Player,
    sound::Sfx,
};

/// Son symbole en memoire, ecrit '¦' dans les fichiers (voir note.rs).
pub const VEIL: char = '\u{e}';

/// Devant tout ce qui bouge.
pub const FRONT: f32 = 3.9;
const FADE: f32 = 0.3;
const SPARK_EVERY: f32 = 3.4;
const SPARK_REACH: f32 = 6.0 * TILE;

const SIDES: [IVec2; 4] = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];

/// Cette case est-elle cachee ? Un faux mur, ou un tresor au milieu.
pub fn covers(file: &LevelFile, cell: IVec2) -> bool {
    let symbol = file.at(cell);
    if symbol == VEIL {
        return true;
    }
    if symbol == '.' || SOLID.contains(symbol) || SLOPES.contains(symbol) {
        return false;
    }
    let around = SIDES.iter().filter(|side| file.at(cell + **side) == VEIL);
    around.count() >= 2
}

/// Les faux murs d'un niveau : les cases de chacun.
pub fn find(file: &LevelFile) -> Vec<HashSet<IVec2>> {
    let hidden = |symbol: char| symbol == VEIL;
    let mut left: Vec<_> = file.cells().filter(|(_, c)| hidden(*c)).collect();
    let mut veils: Vec<HashSet<IVec2>> = Vec::new();
    while let Some((first, _)) = left.pop() {
        if veils.iter().any(|veil| veil.contains(&first)) {
            continue;
        }
        let (mut veil, mut next) = (HashSet::from_iter([first]), vec![first]);
        while let Some(cell) = next.pop() {
            for side in SIDES {
                if covers(file, cell + side) && veil.insert(cell + side) {
                    next.push(cell + side);
                }
            }
        }
        veils.push(veil);
    }
    veils
}

/// Une case de faux mur, et le sien.
#[derive(Component)]
pub struct Curtain(pub usize);

pub fn spawn_veils(commands: &mut Commands, art: &Art, file: &LevelFile, level: &Level) {
    for (index, veil) in level.veils.iter().enumerate() {
        for &cell in veil {
            let (look, top) = veil_sprite(art, file, cell);
            let place = center(cell);
            // Le fond, plus sombre, quand le mur s'efface.
            commands.spawn((
                LevelEntity,
                Sprite {
                    color: Color::srgb(0.42, 0.38, 0.52),
                    ..look.clone()
                },
                Transform::from_translation(place.extend(-1.6)),
            ));
            commands.spawn((
                LevelEntity,
                Curtain(index),
                look,
                Transform::from_translation(place.extend(FRONT)),
            ));
            if let Some((sprite, mut shift)) = top {
                shift.translation += place.extend(FRONT);
                commands.spawn((LevelEntity, Curtain(index), sprite, shift));
            }
        }
    }
}

/// Dans l'editeur, on voit a travers.
pub fn thin_veils(mut curtains: Query<&mut Sprite, Added<Curtain>>) {
    for mut sprite in &mut curtains {
        sprite.color.set_alpha(0.55);
    }
}

pub fn lift_veils(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    hero: Single<&Transform, With<Player>>,
    mut inside: Local<Option<usize>>,
    mut clock: Local<f32>,
    mut curtains: Query<(&Curtain, &mut Sprite)>,
    mut sfx: MessageWriter<Sfx>,
    mut notices: MessageWriter<Notice>,
) {
    let hero = hero.translation.truncate();
    let cell = (hero / TILE).floor().as_ivec2();
    let now = level.veils.iter().position(|veil| veil.contains(&cell));
    if now.is_some() && now != *inside {
        sfx.write(Sfx::Door);
        notices.write(Notice::new(What::Secret));
    }
    *inside = now;
    let change = step(&time) / FADE;
    for (curtain, mut sprite) in &mut curtains {
        let alpha = sprite.color.alpha();
        let gone = now == Some(curtain.0);
        let wanted = (alpha + if gone { -change } else { change }).clamp(0.0, 1.0);
        if alpha != wanted {
            sprite.color.set_alpha(wanted);
        }
    }
    *clock += step(&time);
    if *clock < SPARK_EVERY || now.is_some() {
        return;
    }
    // Au bord le plus proche de lui.
    let cells = level.veils.iter().flatten().map(|cell| center(*cell));
    let near = cells.min_by(|a, b| a.distance(hero).total_cmp(&b.distance(hero)));
    if let Some(place) = near.filter(|place| place.distance(hero) < SPARK_REACH) {
        *clock = 0.0;
        let toss = Toss {
            velocity: Vec2::new((hero.x - place.x).signum() * 16.0, 24.0),
            gravity: -20.0,
            life: 0.7,
        };
        let side = Vec2::X * (hero.x - place.x).signum() * TILE / 2.0;
        let gold = Color::srgb_u8(255, 220, 120);
        throw(&mut commands, place + side, Bit::Flame, gold, toss);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un tresor au milieu est cache avec le reste, et on passe a travers.
    #[test]
    fn a_veil_hides_its_treasure() {
        let mut file = LevelFile::blank("Essai".into());
        for (x, symbol) in [(40, VEIL), (41, VEIL), (42, '$'), (43, VEIL), (50, VEIL)] {
            file.paint(IVec2::new(x, 2), symbol).unwrap();
        }
        let level = Level::new(&file);
        let mut sizes: Vec<_> = level.veils.iter().map(|veil| veil.len()).collect();
        sizes.sort();
        assert_eq!(sizes, [1, 4]);
        assert!(!level.is_solid(IVec2::new(41, 2)));
        assert!(!covers(&file, IVec2::new(39, 2)));
    }
}
