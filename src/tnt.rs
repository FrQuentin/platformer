//! La TNT : une attaque vers le bas l'allume, puis elle saute. Elle casse les
//! briques autour, bat les ennemis et allume la TNT voisine. Le heros, lui, ne
//! risque rien.

use bevy::prelude::*;

use crate::{
    access::is_calm,
    access::{Notice, What},
    achievements::Feat,
    art::{Art, block},
    camera::{SHAKE_TIME, Shake},
    level::{Level, LevelEntity, brick_sprite, center},
    mine::{FLASH, FLASH_SIZE, FLASHES},
    pan::Heard,
    physics::{TILE, step},
    power::Prey,
    scorch::{Burn, scorch},
    smash::{Knocked, shatter},
    sound::Sfx,
};

/// Du coup a l'explosion : juste le temps de la voir clignoter.
const FUSE: f32 = 0.35;
/// La TNT voisine saute un peu apres.
const CHAIN_DELAY: f32 = 0.12;
/// Une image allumee, une image eteinte.
const BLINK: f32 = 0.06;
/// Les blocs dont le milieu est plus proche que ca : deux cases, sans les coins.
const REACH: f32 = 2.5;
/// Les ennemis que touche ce carre.
const CATCH: Vec2 = Vec2::splat(4.6 * TILE);

/// Une TNT allumee, et le temps qu'il lui reste.
pub struct Fuse {
    pub cell: IVec2,
    left: f32,
}

/// Allume cette case, si c'est de la TNT. Elle ne s'allume qu'une fois.
pub fn light(level: &mut Level, cell: IVec2) -> bool {
    light_for(level, cell, FUSE)
}

fn light_for(level: &mut Level, cell: IVec2, left: f32) -> bool {
    let new = level.solid(cell) == '\'' && level.fuses.iter().all(|fuse| fuse.cell != cell);
    if new {
        level.fuses.push(Fuse { cell, left });
    }
    new
}

/// Les cases autour, dans la portee de l'explosion.
fn around(cell: IVec2) -> impl Iterator<Item = IVec2> {
    let far = REACH as i32;
    (-far..=far)
        .flat_map(move |y| (-far..=far).map(move |x| IVec2::new(x, y)))
        .filter(|step| step.as_vec2().length() < REACH)
        .map(move |step| cell + step)
}

/// Un pas de temps pour toutes les meches. Donne les cases qui sautent.
fn burn(level: &mut Level, dt: f32) -> Vec<IVec2> {
    let mut blown = Vec::new();
    level.fuses.retain_mut(|fuse| {
        fuse.left -= dt;
        if fuse.left <= 0.0 {
            blown.push(fuse.cell);
        }
        fuse.left > 0.0
    });
    blown
}

/// L'image d'une explosion.
#[derive(Component)]
pub struct Flash(f32);

impl Flash {
    /// Ce qu'elle eclaire encore, de 1 a 0.
    pub fn light(&self) -> f32 {
        (1.0 - self.0).clamp(0.0, 1.0)
    }
}

/// L'image d'une explosion, a cette place.
pub fn flash(commands: &mut Commands, art: &Art, place: Vec2, size: Vec2) {
    commands.spawn((
        LevelEntity,
        Flash(0.0),
        Sprite {
            custom_size: Some(size),
            ..art.blast.sprite(FLASHES)
        },
        Transform::from_translation(place.extend(3.8)),
    ));
}

/// Autour de cette case, les briques cassent et la TNT s'allume.
pub fn burst(
    commands: &mut Commands,
    art: &Art,
    prey: &mut Prey,
    knocked: &mut MessageWriter<Knocked>,
    cell: IVec2,
) {
    for near in around(cell) {
        light_for(&mut prey.level, near, CHAIN_DELAY);
        if let Some(brick) = prey.level.break_brick(near) {
            commands.entity(brick).despawn();
            let look = brick_sprite(art, prey.level.theme);
            shatter(commands, center(near), &look);
            prey.feats.write(Feat::Brick);
            knocked.write(Knocked(near));
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn blow_tnt(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut prey: Prey,
    mut shake: ResMut<Shake>,
    mut sfx: MessageWriter<Heard>,
    mut knocked: MessageWriter<Knocked>,
    mut notices: MessageWriter<Notice>,
) {
    let blown = burn(&mut prey.level, step(&time));
    let mut zones = Vec::new();
    for cell in blown {
        let place = center(cell);
        zones.push((place, CATCH));
        if let Some(entity) = prey.level.remove_tnt(cell) {
            commands.entity(entity).despawn();
        }
        shatter(&mut commands, place, &art.blocks.sprite(block::TNT));
        knocked.write(Knocked(cell));
        notices.write(Notice::at(What::Explosion, place));
        burst(&mut commands, &art, &mut prey, &mut knocked, cell);
        flash(&mut commands, &art, place, FLASH_SIZE);
        scorch(&mut commands, place, Burn::Tnt);
    }
    if !zones.is_empty() {
        prey.strike(&zones, false);
        sfx.write(Heard(Sfx::Tnt, zones[0].0));
        shake.0 = shake.0.max(1.5 * SHAKE_TIME);
    }
}

/// La TNT allumee clignote, et les explosions s'effacent.
pub fn show_blasts(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    mut flashes: Query<(Entity, &mut Flash, &mut Sprite)>,
    mut blocks: Query<&mut Sprite, Without<Flash>>,
) {
    for fuse in &level.fuses {
        let entity = level.blocks.get(&fuse.cell);
        if let Some(mut sprite) = entity.and_then(|&entity| blocks.get_mut(entity).ok())
            && let Some(atlas) = &mut sprite.texture_atlas
        {
            let lit = is_calm() || (fuse.left / BLINK) as i32 % 2 == 0;
            atlas.index = if lit { block::TNT_LIT } else { block::TNT };
        }
    }
    for (entity, mut flash, mut sprite) in &mut flashes {
        flash.0 += step(&time) / FLASH;
        if flash.0 >= 1.0 {
            commands.entity(entity).despawn();
        } else if let Some(atlas) = &mut sprite.texture_atlas {
            // Apres celles des mines, sous l'eau.
            atlas.index = FLASHES + (flash.0 * FLASHES as f32) as usize;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::{Input, Player, advance};

    const DT: f32 = 1.0 / 60.0;

    /// Un sol, et ces lignes juste au-dessus.
    fn level(rows: [&str; 4]) -> Level {
        let wide = rows[0].len();
        let mut tiles = vec![".".repeat(wide); 9];
        tiles.extend(rows.map(String::from));
        tiles.extend(vec!["#".repeat(wide); 2]);
        let json = serde_json::json!({ "name": "test", "tiles": tiles }).to_string();
        Level::new(&serde_json::from_str(&json).unwrap())
    }

    /// Kitsu saute puis frappe vers le bas. Donne les cases frappees.
    fn pound(level: &Level) -> Vec<IVec2> {
        let mut player = Player::default();
        let (mut position, mut velocity) = (level.spawn, Vec2::ZERO);
        let mut touched = Vec::new();
        for frame in 0..180 {
            let input = Input {
                jump_pressed: frame == 10,
                jump_held: frame >= 10,
                pound_pressed: frame == 30,
                ..default()
            };
            let moved = advance(
                &mut player,
                &mut position,
                &mut velocity,
                input,
                level,
                &mut touched,
                0.0,
                DT,
            );
            if moved.landed {
                return moved.smashed;
            }
        }
        panic!("il n'a pas frappe");
    }

    #[test]
    fn only_a_pound_lights_tnt() {
        let mut tnt = level(["........", "..P.....", "..'.....", ".......F"]);
        let cells = pound(&tnt);
        assert_eq!(cells, [IVec2::new(2, 3)]);
        assert!(light(&mut tnt, cells[0]) && !light(&mut tnt, cells[0]));
        assert!(burn(&mut tnt, FUSE / 2.0).is_empty());
        assert_eq!(burn(&mut tnt, FUSE), cells);
        assert!(tnt.fuses.is_empty());
    }

    #[test]
    fn nothing_breaks_steel() {
        let mut steel = level(["........", "..P.....", "..__....", ".......F"]);
        assert!(pound(&steel).is_empty());
        let cell = IVec2::new(2, 3);
        assert!(steel.break_brick(cell).is_none() && !light(&mut steel, cell));
        assert!(steel.remove_tnt(cell).is_none() && !steel.open_block(cell));
        assert_eq!(steel.solid(cell), '_');
    }

    #[test]
    fn the_blast_reaches_two_tiles() {
        let cells: Vec<_> = around(IVec2::ZERO).collect();
        assert_eq!(cells.len(), 21);
        assert!(cells.contains(&IVec2::new(2, 1)) && !cells.contains(&IVec2::splat(2)));
    }

    /// Toute une file saute, et chaque case une seule fois.
    #[test]
    fn tnt_sets_off_its_neighbours() {
        let mut row = level(["........", "P.......", "........", ".'.'.'.F"]);
        light(&mut row, IVec2::new(1, 2));
        let mut blown = Vec::new();
        for _ in 0..120 {
            for cell in burn(&mut row, DT) {
                row.remove_tnt(cell);
                blown.push(cell.x);
                for near in around(cell) {
                    light_for(&mut row, near, CHAIN_DELAY);
                }
            }
        }
        assert_eq!(blown, [1, 3, 5]);
        assert_eq!(row.solid(IVec2::new(3, 2)), '.');
    }
}
