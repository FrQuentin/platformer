//! Les petits drapeaux des points de passage : un par niveau, dessines par
//! generate_checkpoints.py. Ils pendent au mat, puis se hissent quand le heros
//! passe.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Art, checkpoint},
    level::Theme,
};

/// Son image, en unites du jeu. Le mat est a gauche, le pied sur le sol.
const SIZE: Vec2 = Vec2::new(52.0, 60.0);
/// Le milieu de sa case, dans l'image.
const ANCHOR: Anchor = Anchor(Vec2::new(-12.0 / SIZE.x, -14.0 / SIZE.y));

const RAISE_FPS: f32 = 12.0;
const WAVE_FPS: f32 = 9.0;

#[derive(Component)]
pub struct Banner {
    row: usize,
    /// Le temps depuis le passage du heros.
    raised: Option<f32>,
}

impl Banner {
    pub fn raise(&mut self) {
        self.raised.get_or_insert(0.0);
    }

    fn image(&self, time: f32) -> usize {
        let image = match self.raised {
            None => checkpoint::REST + (time * 1.5) as usize % checkpoint::RESTS,
            Some(age) => {
                let step = (age * RAISE_FPS) as usize;
                if step < checkpoint::RAISES {
                    checkpoint::RAISE + step
                } else {
                    let age = age - checkpoint::RAISES as f32 / RAISE_FPS;
                    checkpoint::WAVE + (age * WAVE_FPS) as usize % checkpoint::WAVES
                }
            }
        };
        self.row * checkpoint::COLUMNS + image
    }
}

/// Sa ligne dans checkpoints.png. Les collines sont le deuxieme niveau de la
/// prairie : elles ont le leur.
fn row(theme: Theme, number: usize) -> usize {
    match theme {
        Theme::Meadow => usize::from(number == 2),
        theme => theme.row() + 1,
    }
}

/// Pour l'editeur : hisse, on le reconnait mieux.
pub fn sprite(art: &Art, theme: Theme) -> Sprite {
    Sprite {
        custom_size: Some(SIZE),
        ..art
            .checkpoints
            .sprite(row(theme, 0) * checkpoint::COLUMNS + checkpoint::WAVE)
    }
}

/// Habille un point de passage de ce niveau.
pub fn dress(art: &Art, theme: Theme, number: usize) -> impl Bundle {
    let banner = Banner {
        row: row(theme, number),
        raised: None,
    };
    let sprite = Sprite {
        custom_size: Some(SIZE),
        ..art.checkpoints.sprite(banner.image(0.0))
    };
    (banner, sprite, ANCHOR)
}

pub fn wave(time: Res<Time>, mut banners: Query<(&mut Banner, &mut Sprite)>) {
    for (mut banner, mut sprite) in &mut banners {
        if let Some(age) = &mut banner.raised {
            *age += time.delta_secs();
        }
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = banner.image(time.elapsed_secs());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    #[test]
    fn every_level_has_its_own_banner() {
        let levels = Levels::load();
        let mut rows: Vec<_> = (1..)
            .map_while(|number| Some(row(levels.get(number)?.theme, number)))
            .collect();
        let count = rows.len();
        rows.sort();
        rows.dedup();
        assert_eq!(rows.len(), count);
        assert!(rows.iter().all(|&row| row < checkpoint::ROWS));
    }

    #[test]
    fn the_sheet_has_every_banner() {
        let png = std::fs::read("assets/checkpoints.png").unwrap();
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        let cell = checkpoint::SIZE + 2;
        assert_eq!(side(16), cell.x * checkpoint::COLUMNS as u32);
        assert_eq!(side(20), cell.y * checkpoint::ROWS as u32);
    }

    #[test]
    fn a_banner_rises_once() {
        let mut banner = Banner {
            row: 1,
            raised: None,
        };
        let first = checkpoint::COLUMNS;
        assert_eq!(banner.image(0.0), first + checkpoint::REST);
        banner.raise();
        assert_eq!(banner.image(0.0), first + checkpoint::RAISE);
        banner.raised = Some(5.0);
        assert!(banner.image(0.0) >= first + checkpoint::WAVE);
        banner.raise(); // deja en haut
        assert_eq!(banner.raised, Some(5.0));
    }
}
