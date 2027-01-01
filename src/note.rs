//! Les blocs de note : ils s'enfoncent un peu sous les pas du heros, et jouent
//! une note. De gauche a droite, ceux d'un niveau jouent une chanson. Sauter
//! juste en retombant dessus lance bien plus haut (voir `advance`, player.rs).

use bevy::prelude::*;

use crate::{
    art::{Art, block},
    beaver::BEAVER,
    bomb::BOMBER,
    boxes::BOX,
    chameleon::CHAMELEON,
    climber::CLIMBER,
    current,
    level::{Level, center},
    mole::MOLE,
    physics::{TILE, step},
    pipe::WAYS,
    player::{PLAYER_SIZE, Player},
    pulley::PULLEY,
    scrap::{CHUTE, GRINDER},
    smash::{Debris, spawn},
    snowball::SNOWBALL,
    sound::Sfx,
    switch::{PLATE, SUMMONED},
    tide::TIDE,
    treant::TREANT,
    veil::VEIL,
};

/// Son symbole en memoire. Dans les fichiers, c'est `WRITTEN` : une case y est
/// un seul octet, et tous les autres sont pris.
pub const NOTE: char = ' ';
/// L'oeuf du tanuki (voir tanuki.rs), ecrit 'œ', pour la meme raison.
pub const EGG: char = '\t';
/// Le bloc surprise qui cache cet oeuf, ecrit 'Œ'.
pub const EGG_BLOCK: char = '\u{1}';
const WRITTEN: [(char, char); 24] = [
    (NOTE, '♪'),
    (EGG, 'œ'),
    (EGG_BLOCK, 'Œ'),
    (WAYS.0, '»'),
    (WAYS.1, '«'),
    (PULLEY, '±'),
    (BOX, '¤'),
    (CLIMBER, '¥'),
    (PLATE, 'µ'),
    (SUMMONED, '¬'),
    (VEIL, '¦'),
    (current::LEFT, '←'),
    (current::RIGHT, '→'),
    (current::UP, '↑'),
    (current::DOWN, '↓'),
    (BOMBER, '¢'),
    (MOLE, '£'),
    (CHAMELEON, '¶'),
    (BEAVER, '¡'),
    (SNOWBALL, '®'),
    (TREANT, '¿'),
    (TIDE, '÷'),
    (GRINDER, '×'),
    (CHUTE, 'ø'),
];

/// De combien il s'enfonce, et a quelle vitesse.
const SINK: f32 = 5.0;
const SPEED: f32 = 110.0;
/// Enfonce, il passe derriere le bloc du dessous.
const BEHIND: f32 = -0.05;

/// Au clair de la lune, en demi-tons a partir du do.
const VERSE: [i8; 11] = [0, 0, 0, 2, 4, 2, 0, 4, 2, 2, 0];
const BRIDGE: [i8; 11] = [2, 2, 2, 2, -3, -3, 2, 0, -1, -3, -5];
const SONG: [[i8; 11]; 4] = [VERSE, VERSE, BRIDGE, VERSE];

/// La note du bloc de ce rang.
fn tune(rank: usize) -> i8 {
    let notes = SONG.as_flattened();
    notes[rank % notes.len()]
}

/// Les lignes d'un niveau, dans son fichier et en memoire.
pub mod score {
    use super::WRITTEN;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(lines: &[String], to: S) -> Result<S::Ok, S::Error> {
        let write = |line: &String| {
            WRITTEN
                .iter()
                .fold(line.clone(), |line, (symbol, written)| {
                    line.replace(*symbol, written.encode_utf8(&mut [0; 4]))
                })
        };
        lines.iter().map(write).collect::<Vec<_>>().serialize(to)
    }

    pub fn deserialize<'a, D: Deserializer<'a>>(from: D) -> Result<Vec<String>, D::Error> {
        let mut lines = Vec::<String>::deserialize(from)?;
        for line in &mut lines {
            for (symbol, written) in WRITTEN {
                if line.contains(written) {
                    *line = line.replace(written, symbol.encode_utf8(&mut [0; 4]));
                }
            }
        }
        Ok(lines)
    }
}

/// Un bloc de note, et de combien il est enfonce.
#[derive(Component)]
pub struct Key {
    cell: IVec2,
    note: i8,
    sunk: f32,
}

/// `cells` : toutes les cases de note du niveau.
pub fn keys(cells: impl Iterator<Item = IVec2>) -> Vec<Key> {
    let mut cells: Vec<_> = cells.collect();
    cells.sort_by_key(|cell| (cell.x, cell.y));
    let key = |(rank, cell)| Key {
        cell,
        note: tune(rank),
        sunk: 0.0,
    };
    cells.into_iter().enumerate().map(key).collect()
}

impl Key {
    pub fn cell(&self) -> IVec2 {
        self.cell
    }
}

/// De combien l'image du heros descend avec son bloc.
#[derive(Resource, Default)]
pub struct Dip {
    depth: f32,
    /// Sur le tanuki, il est assis plus haut (voir tanuki.rs).
    pub seat: f32,
    /// Sa vraie hauteur, le temps de l'afficher plus bas.
    real: f32,
}

impl Dip {
    pub fn depth(&self) -> f32 {
        self.depth
    }
}

/// Le bloc de note sous ses pieds : celui du milieu, sinon celui d'un bord.
fn under(level: &Level, player: &Player, place: Vec2) -> Option<IVec2> {
    let away = player.riding.is_some() || player.trip.is_some() || player.death.is_some();
    if !player.grounded || away {
        return None;
    }
    below(level, place)
}

/// Celui que touchent ses pieds, s'il est pose ici.
pub fn below(level: &Level, place: Vec2) -> Option<IVec2> {
    let side = PLAYER_SIZE.x / 2.0 - 1.0;
    let below = |x: f32| {
        let point = place + Vec2::new(x, -PLAYER_SIZE.y / 2.0 - 2.0);
        (point / TILE).floor().as_ivec2()
    };
    [0.0, -side, side]
        .map(below)
        .into_iter()
        .find(|&cell| level.is_solid(cell))
        .filter(|&cell| level.solid(cell) == NOTE)
}

fn approach(value: f32, goal: f32, dt: f32) -> f32 {
    value + (goal - value).clamp(-SPEED * dt, SPEED * dt)
}

#[allow(clippy::too_many_arguments)]
pub fn play_notes(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    level: Res<Level>,
    hero: Single<(&Transform, &Player), Without<Key>>,
    mut keys: Query<(&mut Key, &mut Transform, &mut Sprite)>,
    mut pressed: Local<Option<IVec2>>,
    mut dip: ResMut<Dip>,
    mut sfx: MessageWriter<Sfx>,
) {
    let (place, player) = hero.into_inner();
    let dt = step(&time);
    let before = *pressed;
    *pressed = under(&level, player, place.translation.truncate());
    let goal = |down: bool| if down { SINK } else { 0.0 };
    dip.depth = approach(dip.depth, goal(pressed.is_some()), dt);
    for (mut key, mut transform, mut sprite) in &mut keys {
        let down = *pressed == Some(key.cell);
        if down && before != *pressed {
            sfx.write(Sfx::Note(key.note));
            float_note(&mut commands, &art, key.cell, key.note);
        }
        if !down && key.sunk == 0.0 {
            continue;
        }
        key.sunk = approach(key.sunk, goal(down), dt);
        transform.translation.y = center(key.cell).y - key.sunk;
        transform.translation.z = if key.sunk > 0.0 { BEHIND } else { 0.0 };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = if down { block::NOTE_LIT } else { block::NOTE };
        }
    }
}

/// Une petite note s'envole, de la couleur de sa hauteur.
fn float_note(commands: &mut Commands, art: &Art, cell: IVec2, note: i8) {
    let side = if cell.x % 2 == 0 { 1.0 } else { -1.0 };
    let sprite = Sprite {
        color: Color::hsl(200.0 + 24.0 * f32::from(note), 0.95, 0.72),
        ..art.blocks.sprite(block::NOTE_BIT)
    };
    let debris = Debris {
        velocity: Vec2::new(side * 26.0, 95.0),
        gravity: 40.0,
        spin: 0.0,
        life: 0.9,
        age: 0.0,
    };
    let from = center(cell) + Vec2::new(side * 14.0, 0.9 * TILE);
    spawn(commands, from, sprite, debris);
}

/// Juste avant l'affichage, le heros descend avec son bloc, et tout ce qu'il
/// porte aussi. Sa vraie place ne change pas : la physique n'en sait rien.
pub fn dip_hero(mut dip: ResMut<Dip>, mut hero: Single<&mut Transform, With<Player>>) {
    dip.real = hero.translation.y;
    hero.translation.y += dip.seat - dip.depth;
}

pub fn lift_hero(dip: Res<Dip>, mut hero: Single<&mut Transform, With<Player>>) {
    hero.translation.y = dip.real;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        level::{LevelFile, Levels},
        player::{Input, advance},
    };

    fn file(rows: [&str; 3]) -> LevelFile {
        let wide = rows[0].chars().count();
        let mut tiles = vec![".".repeat(wide); 12];
        tiles.extend(rows.map(String::from));
        let json = serde_json::json!({ "name": "test", "tiles": tiles }).to_string();
        LevelFile::read(&json).unwrap()
    }

    /// Le fichier garde le signe lisible.
    #[test]
    fn notes_are_written_as_notes() {
        let file = file(["P...F", "#♪♪##", "#####"]);
        assert_eq!(file.count(&[NOTE]), 2);
        assert_eq!(file.at(IVec2::new(2, 1)), NOTE);
        let text = serde_json::to_string(&file).unwrap();
        assert!(text.contains("#♪♪##"), "{text}");
        assert_eq!(LevelFile::read(&text).unwrap().count(&[NOTE]), 2);
    }

    #[test]
    fn only_the_block_under_him_plays() {
        let level = Level::new(&file(["P...F", "#♪♪##", "#####"]));
        let mut player = Player::default();
        player.grounded = true;
        let feet = 2.0 * TILE + PLAYER_SIZE.y / 2.0;
        let at = |x: f32| under(&level, &player, Vec2::new(x * TILE, feet));
        assert_eq!(at(0.9), None);
        assert_eq!(at(1.1), Some(IVec2::new(1, 1)));
        assert_eq!(at(2.1), Some(IVec2::new(2, 1)));
        assert_eq!(at(3.1), None);
        let high = Vec2::new(1.5 * TILE, feet + 20.0);
        assert_eq!(under(&level, &player, high), None);
        let place = Vec2::new(1.5 * TILE, feet);
        assert_eq!(under(&level, &Player::default(), place), None);
    }

    /// De gauche a droite, meme si on les donne dans le desordre.
    #[test]
    fn a_row_plays_the_song() {
        let keys = keys((0..44).rev().map(|x| IVec2::new(x, 1)));
        assert!(
            keys.iter()
                .enumerate()
                .all(|(x, key)| key.cell.x == x as i32)
        );
        let notes: Vec<_> = keys.iter().map(|key| key.note).collect();
        assert_eq!(notes, SONG.concat());
        assert_eq!(tune(44), tune(0));
    }

    /// Hauteur atteinte en retombant sur ce sol, si on appuie a cet instant.
    fn leap(ground: &str, press: f32) -> f32 {
        let level = Level::new(&file(["P...F", ground, "#####"]));
        let mut player = Player::default();
        let floor = 2.0 * TILE + PLAYER_SIZE.y / 2.0;
        let (mut place, mut velocity) = (Vec2::new(2.5 * TILE, floor + 60.0), Vec2::ZERO);
        let (mut landed, mut highest, mut held) = (None, 0.0_f32, false);
        // Il tombe en 0,27 s a peu pres.
        for frame in 0..120 {
            let since = landed.map_or(-1.0, |at| (frame - at) as f32 / 60.0);
            // Il garde la touche appuyee.
            let now = if held {
                true
            } else if press < 0.0 {
                place.y - floor < -press * 400.0
            } else {
                since >= press
            };
            let input = Input {
                jump_pressed: now && !held,
                jump_held: now,
                ..default()
            };
            held = now;
            advance(
                &mut player,
                &mut place,
                &mut velocity,
                input,
                &level,
                &mut Vec::new(),
                0.0,
                1.0 / 60.0,
            );
            if player.grounded && landed.is_none() {
                landed = Some(frame);
            }
            if landed.is_some() {
                highest = highest.max(place.y - floor);
            }
        }
        highest / TILE
    }

    /// Juste avant ou juste apres avoir touche le bloc : le grand saut. Trop
    /// tard, ou sur un autre bloc : un saut normal.
    #[test]
    fn a_timed_jump_goes_higher() {
        for press in [-0.05, 0.0, 0.1] {
            let high = leap("♪♪♪♪♪", press);
            assert!((7.0..8.0).contains(&high), "{press} : {high}");
            assert!(leap("#####", press) < 5.0);
        }
        assert!(leap("♪♪♪♪♪", 0.4) < 5.0);
    }

    /// Les niveaux du jeu jouent des phrases entieres.
    #[test]
    fn levels_play_whole_phrases() {
        let levels = Levels::load();
        let mut total = 0;
        for (number, _) in levels.all() {
            let file = levels.get(number).unwrap();
            let count = file.count(&[NOTE]);
            assert_eq!(count % VERSE.len(), 0, "niveau {number}");
            total += count;
        }
        assert!(total > 0);
    }
}
