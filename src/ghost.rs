//! Les fantomes. Tant que le heros en regarde un, il ferme fort les yeux et ne
//! fait plus rien ; des qu'on lui tourne le dos, il fonce.

use bevy::prelude::*;

use crate::{
    ambience::nearness,
    art::{Art, LOOP, drifter},
    level::{Level, LevelEntity},
    physics::{TILE, step},
    player::Player,
    second::{Cast, Spot},
    sound::Sfx,
};

/// Il voit le heros d'aussi loin, sans mur entre eux.
const SIGHT: f32 = 9.0 * TILE;
/// Il ne s'eloigne pas plus de chez lui.
const LEASH: f32 = 10.0 * TILE;
/// Il reste cache ce temps-la apres le dernier regard, et guette juste avant
/// d'en sortir.
const HIDE: f32 = 1.0;
const PEEK: f32 = 0.4;
/// Le heros court a 260 : il le seme toujours.
const CHASE: f32 = 125.0;
/// Le temps de prendre son elan.
const RUSH: f32 = 0.5;
const STROLL: f32 = 80.0;
/// Sa promenade, de chaque cote de chez lui.
pub const SWAY: Vec2 = Vec2::new(2.5 * TILE, 0.9 * TILE);
/// Plus pres que ca, le heros est devant lui ou derriere lui : on ne sait pas.
const BESIDE: f32 = 6.0;
const SIZE: Vec2 = Vec2::new(18.0, 20.0);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Calm,
    Shy,
    Peek,
    Chase,
}

#[derive(Clone, Copy)]
pub struct Ghost {
    pub home: Vec2,
    position: Vec2,
    clock: f32,
    /// Le temps qu'il restera cache, si on ne le regarde plus.
    shy: f32,
    /// Depuis combien de temps il fonce.
    chase: Option<f32>,
    /// Il regarde a gauche.
    left: bool,
    caught: bool,
}

/// Ce qu'il voit du heros : sa place, et s'il regarde a gauche.
#[derive(Clone, Copy)]
pub struct Gaze {
    pub place: Vec2,
    pub left: bool,
}

impl Gaze {
    /// Rien quand il est perdu, ou dans un tuyau.
    pub fn of(player: &Player, place: Vec2) -> Option<Self> {
        (player.death.is_none() && player.trip.is_none()).then_some(Self {
            place,
            left: player.facing_left,
        })
    }
}

impl Ghost {
    pub fn new(home: Vec2) -> Self {
        Self {
            home,
            position: home,
            // Les voisins ne se promenent pas ensemble.
            clock: home.x / TILE * 0.37,
            shy: 0.0,
            chase: None,
            left: true,
            caught: false,
        }
    }

    /// Celui dont il s'occupe : un heros qui le regarde le fait se cacher, meme
    /// si l'autre lui tourne le dos plus pres.
    fn minds(&self, gazes: &[Gaze], level: &Level) -> Option<Gaze> {
        let stares = |gaze: &Gaze| {
            let gap = gaze.place - self.position;
            gap.length() < SIGHT
                && gap.x.abs() > BESIDE
                && gaze.left != (gap.x < 0.0)
                && level.is_clear(self.position, gaze.place)
        };
        let gap = |gaze: &Gaze| gaze.place.distance_squared(self.position);
        gazes
            .iter()
            .min_by(|a, b| {
                let calm = stares(b).cmp(&stares(a));
                calm.then(gap(a).total_cmp(&gap(b)))
            })
            .copied()
    }

    /// Un pas de temps. Ne depend que de ses arguments, pour le solveur. Vrai
    /// s'il se met a foncer.
    pub fn act(&mut self, hero: Option<Gaze>, level: &Level, dt: f32) -> bool {
        if self.caught {
            return false;
        }
        self.clock += dt;
        let Some(hero) = hero else {
            // Le heros repart : on lui laisse le temps de le voir.
            (self.shy, self.chase) = (HIDE, None);
            self.stroll(level, dt);
            return false;
        };
        let gap = hero.place - self.position;
        let sees = gap.length() < SIGHT && level.is_clear(self.position, hero.place);
        if sees && gap.x.abs() > BESIDE {
            self.left = gap.x < 0.0;
            // Il est du cote ou le heros regarde.
            if hero.left != self.left {
                (self.shy, self.chase) = (HIDE, None);
                return false;
            }
        }
        self.shy = (self.shy - dt).max(0.0);
        if self.shy > 0.0 {
            return false;
        }
        if !sees {
            self.chase = None;
            self.stroll(level, dt);
            return false;
        }
        let starts = self.chase.is_none();
        let since = self.chase.unwrap_or(0.0) + dt;
        self.chase = Some(since);
        let speed = CHASE * level.pace * (since / RUSH).min(1.0);
        self.go(hero.place, speed * dt, level);
        starts
    }

    /// Il flane autour de chez lui.
    fn stroll(&mut self, level: &Level, dt: f32) {
        let turn = Vec2::new((self.clock * 1.1).sin(), (self.clock * 2.2).sin());
        let goal = self.home + SWAY * turn;
        if (goal.x - self.position.x).abs() > 1.0 {
            self.left = goal.x < self.position.x;
        }
        self.go(goal, STROLL * dt, level);
    }

    /// Un pas vers cet endroit. Les murs et sa laisse l'arretent.
    fn go(&mut self, goal: Vec2, reach: f32, level: &Level) {
        let step = (goal - self.position).clamp_length_max(reach);
        for step in [Vec2::X * step.x, Vec2::Y * step.y] {
            let next = self.position + step;
            let nose = next + step.signum() * SIZE / 2.0 * step.abs().normalize_or_zero();
            let inside = next.distance(self.home) < LEASH;
            if inside && !level.is_ground(nose) {
                self.position = next;
            }
        }
    }

    pub fn mood(&self) -> Mood {
        match self.shy {
            0.0 if self.chase.is_some() => Mood::Chase,
            0.0 => Mood::Calm,
            shy if shy <= PEEK => Mood::Peek,
            _ => Mood::Shy,
        }
    }

    /// La ou il flotte : un petit bouchon sur l'eau.
    fn place(&self) -> Vec2 {
        self.position + Vec2::Y * 3.0 * (self.clock * 3.0).sin()
    }

    /// Zone mortelle (centre, taille) : cache, il ne fait rien.
    pub fn area(&self) -> Option<(Vec2, Vec2)> {
        self.body().filter(|_| self.shy == 0.0)
    }

    /// Ce que touchent les pouvoirs du heros, meme quand il se cache.
    pub fn body(&self) -> Option<(Vec2, Vec2)> {
        (!self.caught).then_some((self.place(), SIZE))
    }

    /// Le heros l'a battu : il ne revient plus. Donne sa place.
    pub fn defeat(&mut self) -> Vec2 {
        self.caught = true;
        self.place()
    }

    fn row(&self) -> usize {
        match self.mood() {
            Mood::Calm => drifter::GHOST,
            Mood::Shy => drifter::GHOST_SHY,
            Mood::Peek => drifter::GHOST_PEEK,
            Mood::Chase => drifter::GHOST_CHASE,
        }
    }

    /// Transparent, il est inoffensif.
    fn alpha(&self) -> f32 {
        match self.mood() {
            Mood::Calm | Mood::Chase => 0.95,
            Mood::Shy => 0.55,
            Mood::Peek => 0.75,
        }
    }

    /// Son image quand le loup l'avale.
    pub fn sprite(&self, art: &Art) -> Sprite {
        Sprite {
            flip_x: self.left,
            ..art.drifters.looped(self.row())
        }
    }
}

/// Un fantome touche par l'une de ces zones, et laquelle.
pub fn touched_by(
    ghosts: &mut [Ghost],
    zone: impl Fn((Vec2, Vec2)) -> Option<usize>,
) -> Vec<(usize, Vec2)> {
    let hit = |ghost: &mut Ghost| Some((zone(ghost.body()?)?, ghost.defeat()));
    ghosts.iter_mut().filter_map(hit).collect()
}

/// L'image d'un fantome : son numero dans le niveau.
#[derive(Component)]
pub struct Sheeted(usize);

pub fn spawn_ghosts(commands: &mut Commands, art: &Art, level: &Level) {
    for (index, ghost) in level.ghosts.iter().enumerate() {
        commands.spawn((
            LevelEntity,
            Sheeted(index),
            ghost.sprite(art),
            Transform::from_translation(ghost.home.extend(2.5)),
        ));
    }
}

/// Dans l'editeur, chacun reste chez lui.
pub fn settle_ghosts(level: Res<Level>, mut images: Query<(&Sheeted, &mut Transform)>) {
    for (&Sheeted(index), mut transform) in &mut images {
        if let Some(ghost) = level.ghosts.get(index) {
            transform.translation = ghost.home.extend(transform.translation.z);
        }
    }
}

pub fn ghost_movement(
    time: Res<Time>,
    mut level: ResMut<Level>,
    heroes: Query<Spot, Without<Sheeted>>,
    mut images: Query<(&Sheeted, &mut Transform, &mut Sprite)>,
    mut sfx: MessageWriter<Sfx>,
) {
    if level.ghosts.is_empty() {
        return;
    }
    let Some(cast) = Cast::of(&heroes) else {
        return;
    };
    let place = cast.main;
    let gazes: Vec<_> = heroes
        .iter()
        .filter_map(|(at, player, _)| Gaze::of(player, at.translation.truncate()))
        .collect();
    let mut ghosts = std::mem::take(&mut level.ghosts);
    let mut wakes = false;
    for ghost in &mut ghosts {
        let gaze = ghost.minds(&gazes, &level);
        wakes |= ghost.act(gaze, &level, step(&time))
            && nearness(place.distance(ghost.position), 14.0) > 0.0;
    }
    sfx.write_batch(wakes.then_some(Sfx::Boo));
    for (&Sheeted(index), mut transform, mut sprite) in &mut images {
        let ghost = &ghosts[index];
        let place = ghost.place();
        transform.translation.x = place.x;
        transform.translation.y = place.y;
        let alpha = if ghost.caught { 0.0 } else { ghost.alpha() };
        sprite.color.set_alpha(alpha);
        sprite.flip_x = ghost.left;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = ghost.row() * LOOP + (ghost.clock * 9.0) as usize % LOOP;
        }
    }
    level.ghosts = ghosts;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        level::Levels,
        physics::overlaps,
        player::{PLAYER_SIZE, RUN_SPEED},
    };

    const DT: f32 = 1.0 / 60.0;

    fn haunted() -> (Level, Ghost) {
        let level = Level::new(Levels::load().get(6).unwrap());
        let ghost = *level
            .ghosts
            .iter()
            .max_by(|a, b| a.home.x.total_cmp(&b.home.x))
            .unwrap();
        (level, ghost)
    }

    /// Le fantome pendant ce temps, avec un heros immobile a cette distance.
    fn wait(ghost: &mut Ghost, level: &Level, hero: Vec2, left: bool, seconds: f32) -> u32 {
        let gaze = Some(Gaze { place: hero, left });
        let frames = (seconds / DT) as usize;
        (0..frames)
            .map(|_| u32::from(ghost.act(gaze, level, DT)))
            .sum()
    }

    #[test]
    fn he_hides_while_the_hero_looks_and_rushes_behind_his_back() {
        let (level, ghost) = haunted();
        for side in [-1.0, 1.0] {
            let mut ghost = ghost;
            let hero = ghost.home + Vec2::X * side * 4.0 * TILE;
            let toward = side > 0.0;
            assert_eq!(wait(&mut ghost, &level, hero, toward, 3.0), 0);
            assert_eq!((ghost.mood(), ghost.position), (Mood::Shy, ghost.home));
            assert!(ghost.area().is_none() && ghost.body().is_some());
            // Il se retourne : le fantome guette, puis fonce.
            wait(&mut ghost, &level, hero, !toward, HIDE - PEEK / 2.0);
            assert!(ghost.mood() == Mood::Peek && ghost.area().is_none());
            assert_eq!(wait(&mut ghost, &level, hero, !toward, 1.0), 1);
            assert!(ghost.mood() == Mood::Chase && ghost.area().is_some());
            assert!(ghost.position.distance(hero) < ghost.home.distance(hero) - TILE);
            // Un regard l'arrete net.
            wait(&mut ghost, &level, hero, toward, DT * 1.5);
            assert_eq!(ghost.mood(), Mood::Shy);
        }
    }

    /// Celui qui court tout droit passe a travers, et le seme.
    #[test]
    fn a_running_hero_is_never_caught() {
        let (level, ghost) = haunted();
        for way in [-1.0, 1.0] {
            let mut ghost = ghost;
            let mut hero = ghost.home - Vec2::X * way * 8.0 * TILE;
            for _ in 0..240 {
                hero.x += way * RUN_SPEED * DT;
                let gaze = Gaze {
                    place: hero,
                    left: way < 0.0,
                };
                ghost.act(Some(gaze), &level, DT);
                let hit = |(center, size)| overlaps(hero, PLAYER_SIZE, center, size);
                assert!(!ghost.area().is_some_and(hit));
            }
        }
    }

    /// Jamais dans un mur, ni trop loin de chez lui, ou que soit le heros.
    #[test]
    fn walls_and_his_leash_hold_him() {
        let levels = Levels::load();
        for number in [6, 13] {
            let level = Level::new(levels.get(number).unwrap());
            assert!(!level.ghosts.is_empty());
            for ghost in &level.ghosts {
                for x in -9..=9 {
                    let mut ghost = *ghost;
                    let hero = ghost.home + Vec2::new(x as f32 * TILE, -2.0 * TILE);
                    for _ in 0..600 {
                        ghost.act(
                            Some(Gaze {
                                place: hero,
                                left: x < 0,
                            }),
                            &level,
                            DT,
                        );
                        assert!(!level.is_ground(ghost.position), "{number}");
                        assert!(ghost.position.distance(ghost.home) < LEASH);
                    }
                }
            }
        }
    }

    #[test]
    fn a_caught_ghost_is_gone() {
        let (level, ghost) = haunted();
        let mut ghosts = [ghost];
        assert!(touched_by(&mut ghosts, |_| None).is_empty());
        assert_eq!(touched_by(&mut ghosts, |_| Some(2))[0].0, 2);
        assert!(touched_by(&mut ghosts, |_| Some(2)).is_empty());
        let hero = ghost.home + Vec2::X * 2.0 * TILE;
        assert_eq!(wait(&mut ghosts[0], &level, hero, false, 3.0), 0);
        assert!(ghosts[0].area().is_none());
    }
}
