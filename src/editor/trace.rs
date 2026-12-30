//! La trace du dernier essai : par ou le heros est passe, et ou il est mort.

use super::*;
use crate::player::Player;
use crate::second::Second;

/// Il a bouge d'au moins ca entre deux points.
const STEP: f32 = 6.0;
/// Au-dela, on oublie le debut.
const POINTS: usize = 6000;
/// Les vies dont on garde le trajet.
const LIVES: usize = 12;

/// Une vie, de son depart a sa mort.
#[derive(Default)]
struct Life {
    path: Vec<Vec2>,
    died: bool,
}

#[derive(Default)]
pub struct Trace {
    lives: Vec<Life>,
    /// Il est en vie : la derniere continue.
    alive: bool,
}

impl Trace {
    pub fn is_empty(&self) -> bool {
        self.lives.is_empty()
    }

    /// Le heros est ici.
    fn follow(&mut self, place: Vec2, dead: bool) {
        if dead {
            // Son corps qui saute ne compte pas.
            if std::mem::take(&mut self.alive)
                && let Some(life) = self.lives.last_mut()
            {
                life.died = true;
            }
            return;
        }
        if !self.alive {
            self.alive = true;
            self.lives.push(Life::default());
            if self.lives.len() > LIVES {
                self.lives.remove(0);
            }
        }
        let Some(life) = self.lives.last_mut() else {
            return;
        };
        if life
            .path
            .last()
            .is_none_or(|last| last.distance(place) >= STEP)
        {
            life.path.push(place);
            if life.path.len() > POINTS {
                life.path.drain(..POINTS / 10);
            }
        }
    }

    /// La derniere vie en clair, les autres plus pales. Une croix a chaque mort.
    pub fn draw(&self, gizmos: &mut Gizmos, seen: std::ops::Range<f32>) {
        for (index, life) in self.lives.iter().enumerate() {
            let last = index + 1 == self.lives.len();
            let alpha = if last { 1.0 } else { 0.4 };
            let color = Color::srgba(1.0, 0.25, 0.65, alpha);
            // Un bord sombre : elle se voit sur tous les ciels.
            let edge = Color::srgba(0.1, 0.03, 0.15, 0.8 * alpha);
            // Seulement ce qui est a l'ecran.
            for steps in life.path.windows(2) {
                if seen.contains(&steps[0].x) {
                    for shift in [-1.0, 3.0] {
                        let shift = Vec2::splat(shift);
                        draw_path(gizmos, &[steps[0] + shift, steps[1] + shift], edge);
                    }
                    draw_path(gizmos, steps, color);
                }
            }
            let end = life.path.last().filter(|end| seen.contains(&end.x));
            let Some(&end) = end.filter(|_| life.died) else {
                continue;
            };
            // Tombe dans un trou, il est mort sous le niveau.
            let end = end.max(Vec2::new(end.x, -DEPTH as f32 * TILE));
            for (shift, color) in [(0.0, Color::BLACK), (1.0, Color::srgb(1.0, 0.2, 0.2))] {
                for wide in [0.0, 2.0, 4.0] {
                    for way in [Vec2::ONE, Vec2::new(1.0, -1.0)] {
                        let middle = end + Vec2::new(wide - 2.0, 3.0 * shift);
                        gizmos.line_2d(middle - 13.0 * way, middle + 13.0 * way, color);
                    }
                }
            }
        }
    }
}

/// Pendant un essai de l'editeur.
pub fn record(
    game: Res<Game>,
    workshop: Res<Workshop>,
    hero: Single<(&Transform, &Player), Without<Second>>,
    mut desk: ResMut<Desk>,
) {
    if game.level == CUSTOM && workshop.is_testing() {
        let (transform, player) = *hero;
        let place = transform.translation.truncate();
        desk.trace.follow(place, player.death.is_some());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_life_has_its_path() {
        let mut trace = Trace::default();
        assert!(trace.is_empty());
        let at = |x: f32| Vec2::new(x, 100.0);
        for x in [0.0, 1.0, 10.0, 20.0] {
            trace.follow(at(x), false);
        }
        // Sans bouger, rien de plus.
        assert_eq!(trace.lives[0].path, [at(0.0), at(10.0), at(20.0)]);
        // Mort, il ne laisse plus de trace.
        trace.follow(at(50.0), true);
        trace.follow(at(80.0), true);
        assert!(trace.lives[0].died && trace.lives[0].path.len() == 3);
        trace.follow(at(5.0), false);
        assert_eq!(trace.lives.len(), 2);
        assert!(!trace.lives[1].died);
        for _ in 0..3 * LIVES {
            trace.follow(at(5.0), true);
            trace.follow(at(5.0), false);
        }
        assert_eq!(trace.lives.len(), LIVES);
        for x in 0..2 * POINTS {
            trace.follow(at(10.0 * x as f32), false);
        }
        assert!(trace.lives[LIVES - 1].path.len() <= POINTS);
    }
}
