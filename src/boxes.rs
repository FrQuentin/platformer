//! Les caisses : le heros les ramasse, les pose ou les lance, avec la touche de
//! l'attaque vers le bas. Elles sont lourdes : posee sur une plateforme a
//! poulie, une caisse la fait descendre et tient l'autre en l'air. Il peut aussi
//! monter dessus.

use bevy::prelude::*;

use crate::{
    art::Art,
    hazard::Trap,
    level::{BOTTOM, Level, LevelEntity},
    physics::{GRAVITY, MAX_FALL, TILE, move_and_collide, overlaps, step},
    player::{BELT_SPEED, Input, Moved, PLAYER_SIZE, Player},
    shell::in_paws,
};

/// Son symbole en memoire, ecrit '¤' dans les fichiers (voir note.rs).
pub const BOX: char = '\u{5}';

pub const SIZE: Vec2 = Vec2::new(28.0, 28.0);
/// Son poids, quand le heros en a un de 1.
pub const WEIGHT: f32 = 2.0;
/// Il la ramasse d'aussi loin.
const REACH: f32 = 22.0;
/// Lancee en courant ; a l'arret, il la pose devant lui.
const THROW: Vec2 = Vec2::new(310.0, 280.0);
/// Ce qui la freine au sol.
const DRAG: f32 = 1500.0;
/// Plus loin que cela du heros, elle retourne a sa place.
const FORGOTTEN: f32 = 45.0 * TILE;
/// De combien elle doit mordre sur une plateforme pour y tenir.
const BITE: f32 = 6.0;
/// Une chute plus lente ne fait pas de bruit.
const THUD: f32 = 120.0;

/// Une caisse. Son etat est dans `Level::touched`, apres celui des plateformes,
/// pour que le solveur puisse essayer plusieurs suites.
pub struct Crate {
    pub home: Vec2,
    /// Ou commence son etat.
    at: usize,
}

/// Les valeurs qu'elle garde dans `touched`.
const SLOTS: usize = 7;

#[derive(Clone, Copy)]
struct State {
    place: Vec2,
    speed: Vec2,
    ground: bool,
    /// La plateforme qui la porte, meme a travers une autre caisse.
    rest: Option<usize>,
    /// La caisse sur laquelle elle est posee.
    on: Option<usize>,
}

impl State {
    fn new(place: Vec2) -> Self {
        Self {
            place,
            speed: Vec2::ZERO,
            ground: false,
            rest: None,
            on: None,
        }
    }

    fn read(slots: &[f32]) -> Self {
        let index = |value: f32| (value >= 0.0).then_some(value as usize);
        Self {
            place: Vec2::new(slots[0], slots[1]),
            speed: Vec2::new(slots[2], slots[3]),
            ground: slots[4] > 0.0,
            rest: index(slots[5]),
            on: index(slots[6]),
        }
    }

    fn write(self, slots: &mut [f32]) {
        let index = |value: Option<usize>| value.map_or(-1.0, |index| index as f32);
        slots[..SLOTS].copy_from_slice(&[
            self.place.x,
            self.place.y,
            self.speed.x,
            self.speed.y,
            f32::from(self.ground),
            index(self.rest),
            index(self.on),
        ]);
    }

    fn top(&self) -> f32 {
        self.place.y + SIZE.y / 2.0
    }
}

impl Crate {
    fn state(&self, touched: &[f32]) -> State {
        State::read(&touched[self.at..])
    }
}

impl Level {
    /// Une caisse de plus, posee au fond de cette case.
    pub fn add_box(&mut self, home: Vec2) {
        let home = home - Vec2::Y * (TILE - SIZE.y) / 2.0;
        self.crates.push(Crate { home, at: 0 });
    }

    /// Leur etat, une fois toutes les plateformes connues.
    pub fn ready_boxes(&mut self) {
        for one in &mut self.crates {
            one.at = self.touched.len();
            self.touched.extend([0.0; SLOTS]);
        }
        self.return_boxes();
    }

    /// Chacune a sa place de depart.
    pub fn return_boxes(&mut self) {
        for one in &self.crates {
            State::new(one.home).write(&mut self.touched[one.at..]);
        }
    }

    /// Ou est une caisse, et la plateforme qui la porte.
    pub fn box_place(&self, touched: &[f32], index: usize) -> (Vec2, Option<usize>) {
        let state = self.crates[index].state(touched);
        (state.place, state.rest)
    }

    /// La plateforme qui porte le heros, meme a travers une caisse.
    pub fn ridden(&self, touched: &[f32], player: &Player) -> Option<usize> {
        let through = |index: usize| self.crates[index].state(touched).rest;
        player.riding.or_else(|| player.stands.and_then(through))
    }

    /// Le poids de tout ce qui est sur cette plateforme.
    pub fn weight(&self, touched: &[f32], players: &[&Player], platform: usize) -> f32 {
        let boxes = self.crates.iter().enumerate();
        let boxes = boxes.filter(|(index, one)| {
            let lifted = players.iter().any(|player| player.lifts == Some(*index));
            !lifted && one.state(touched).rest == Some(platform)
        });
        let riders = players
            .iter()
            .filter(|player| self.ridden(touched, player) == Some(platform));
        let heroes: f32 = riders
            .map(|player| 1.0 + player.lifts.map_or(0.0, |_| WEIGHT))
            .sum();
        boxes.count() as f32 * WEIGHT + heroes
    }

    /// De quoi distinguer deux moments ou les caisses ne sont pas pareilles.
    pub fn box_key(&self, touched: &[f32], lifted: Option<usize>) -> i32 {
        let boxes = self.crates.iter().enumerate();
        boxes.fold(0, |key: i32, (index, one)| {
            let cell = (one.state(touched).place / 16.0).round().as_ivec2();
            let here = if lifted == Some(index) {
                -1
            } else {
                cell.x * 256 + cell.y
            };
            key.wrapping_mul(31).wrapping_add(here)
        })
    }

    /// Une image de plus pour toutes les caisses. Donne de combien chacune a
    /// bouge, pour ce qui est pose dessus.
    pub fn move_boxes(
        &self,
        touched: &mut [f32],
        heroes: &[(Vec2, Option<usize>)],
        (time, dt): (f32, f32),
        moved: &mut Moved,
    ) -> Vec<Vec2> {
        let mut shifts = vec![Vec2::ZERO; self.crates.len()];
        // De bas en haut : celle du dessous emmene les autres.
        let mut order: Vec<_> = (0..self.crates.len())
            .filter(|&index| heroes.iter().all(|(_, lifted)| *lifted != Some(index)))
            .collect();
        let height = |index: usize| touched[self.crates[index].at + 1];
        order.sort_by(|&a, &b| height(a).total_cmp(&height(b)));
        for (rank, &index) in order.iter().enumerate() {
            let one = &self.crates[index];
            let mut state = one.state(touched);
            let before = state.place;
            self.move_box(&mut state, &shifts, touched, (time, dt), moved);
            let mut feet = state.place - Vec2::Y * SIZE.y / 2.0;
            if state.speed.y <= 0.0 {
                // Sur une autre caisse.
                let old = before.y + state.on.map_or(0.0, |on| shifts[on].y) - SIZE.y / 2.0;
                state.on = None;
                for &under in &order[..rank] {
                    let below = self.crates[under].state(touched);
                    let top = below.top();
                    if (below.place.x - feet.x).abs() < SIZE.x - BITE
                        && old >= top - shifts[under].y.max(0.0) - 1.0
                        && feet.y <= top
                    {
                        thud(&mut state, feet, moved);
                        feet.y = top;
                        state.place.y = top + SIZE.y / 2.0;
                        state.speed.y = 0.0;
                        (state.ground, state.rest) = (true, below.rest);
                        state.on = Some(under);
                    }
                }
            } else {
                state.on = None;
            }
            shifts[index] = state.place - before;
            let burnt = || {
                let mut lava = self.hazards.iter().filter(|h| h.trap == Trap::Lava);
                lava.any(|lava| overlaps(state.place, SIZE, lava.home, Vec2::splat(TILE - 8.0)))
            };
            let far = |hero: &(Vec2, _)| (state.place.x - hero.0.x).abs() > FORGOTTEN;
            let away = heroes.iter().all(far) && state.place != one.home;
            if state.place.y < BOTTOM || away || burnt() {
                state = State::new(one.home);
                shifts[index] = Vec2::ZERO;
                if !away {
                    moved.returned.push(one.home);
                }
            }
            state.write(&mut touched[one.at..]);
        }
        shifts
    }

    /// Sa chute, le sol et les plateformes.
    fn move_box(
        &self,
        state: &mut State,
        shifts: &[Vec2],
        touched: &mut [f32],
        (time, dt): (f32, f32),
        moved: &mut Moved,
    ) {
        let half = Vec2::Y * SIZE.y / 2.0;
        let mut carry = match (state.on, state.rest) {
            (Some(on), _) => shifts[on],
            (None, Some(rest)) => self.platform_shift(touched, rest, time, dt),
            _ => Vec2::ZERO,
        };
        if state.ground && state.rest.is_none() && state.on.is_none() {
            let below = state.place - half - Vec2::Y * 2.0;
            carry.x += match self.solid((below / TILE).floor().as_ivec2()) {
                '>' => BELT_SPEED * dt,
                '<' => -BELT_SPEED * dt,
                _ => 0.0,
            };
        }
        if state.ground {
            state.speed.x -= state.speed.x.clamp(-DRAG * dt, DRAG * dt);
        }
        state.speed.y = (state.speed.y - GRAVITY * self.gravity * dt).max(-MAX_FALL);
        state.place.y += carry.y;
        let old = state.place.y - half.y;
        let mut motion = state.speed + Vec2::X * carry.x / dt;
        let hits = move_and_collide(&mut state.place, &mut motion, SIZE, self, dt);
        if hits.wall {
            state.speed.x = 0.0;
        }
        if hits.ground {
            thud(state, state.place - half, moved);
        }
        state.speed.y = motion.y;
        let before = state.rest.take();
        state.ground = hits.ground;
        if state.speed.y > 0.0 {
            return;
        }
        for (index, platform) in self.platforms.iter().enumerate() {
            let top = self.platform_top(touched, index, time);
            let shift = self.platform_shift(touched, index, time, dt);
            let feet = state.place - half;
            if (feet.x - top.x).abs() < (platform.width + SIZE.x) / 2.0 - BITE
                && old >= top.y - shift.y.max(0.0) - 1.0
                && feet.y <= top.y
                && self.platform_present(touched, index, time)
            {
                if before != Some(index) {
                    if let Some(pulley) = self.pulley(index) {
                        pulley.land(touched, index, -state.speed.y);
                    }
                    thud(state, Vec2::new(feet.x, top.y), moved);
                }
                state.place.y = top.y + half.y;
                state.speed.y = 0.0;
                (state.ground, state.rest) = (true, Some(index));
                platform.step_on(time, &mut touched[index]);
            }
        }
    }

    /// La caisse qu'il peut ramasser d'ici.
    pub fn box_near(&self, touched: &[f32], player: &Player, hero: Vec2) -> Option<usize> {
        let free = player.grounded && player.pound.is_none() && player.lifts.is_none();
        if !free || player.carries || player.wolf || player.mount || player.is_hanging() {
            return None;
        }
        let boxes = self.crates.iter().enumerate();
        boxes
            .filter_map(|(index, one)| {
                let place = one.state(touched).place;
                let gap = (place - hero).abs() - (SIZE + PLAYER_SIZE) / 2.0;
                // Rien de solide entre eux deux.
                let clear = self.is_clear(hero, place);
                (gap.y < 0.0 && gap.x < REACH && clear).then_some((gap.x, index))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, index)| index)
    }

    /// Il la ramasse, la pose ou la lance. Vrai si la touche a servi a ca.
    /// `taken` : celles que portent les autres.
    pub fn handle_box(
        &self,
        touched: &mut [f32],
        player: &mut Player,
        (hero, velocity): (Vec2, Vec2),
        input: &Input,
        taken: &[usize],
        moved: &mut Moved,
    ) -> bool {
        // Il a besoin de ses pattes, ou n'en a plus.
        if player.wolf || player.mount || player.is_hanging() {
            player.lifts = None;
        }
        if !input.grab_pressed {
            return false;
        }
        if let Some(index) = player.lifts.take() {
            let one = &self.crates[index];
            let mut state = State::new(one.state(touched).place);
            state.speed = if input.direction == 0.0 {
                Vec2::new(velocity.x * 0.3, 0.0)
            } else {
                THROW * Vec2::new(input.direction.signum(), 1.0)
            };
            state.write(&mut touched[one.at..]);
            moved.dropped = true;
            return true;
        }
        let near = self.box_near(touched, player, hero);
        player.lifts = near.filter(|index| !taken.contains(index));
        moved.lifted = player.lifts.is_some();
        moved.lifted
    }

    /// Celle qu'il porte suit ses pattes.
    pub fn hold_box(&self, touched: &mut [f32], player: &Player, hero: Vec2) {
        let Some(index) = player.lifts else {
            return;
        };
        let side = if player.facing_left { -1.0 } else { 1.0 };
        State::new(in_paws(self, hero, SIZE, side)).write(&mut touched[self.crates[index].at..]);
    }

    /// La caisse sous ses pieds, et la hauteur de son dessus.
    pub fn box_under(
        &self,
        touched: &[f32],
        lifted: Option<usize>,
        (feet, old): (Vec2, f32),
        shifts: &[Vec2],
    ) -> Option<(usize, f32)> {
        let boxes = self.crates.iter().enumerate();
        boxes
            .filter(|(index, _)| lifted != Some(*index))
            .map(|(index, one)| (index, one.state(touched)))
            .filter(|(index, state)| {
                let near = (SIZE.x + PLAYER_SIZE.x) / 2.0 - 3.0;
                (state.place.x - feet.x).abs() < near
                    && old >= state.top() - shifts[*index].y.max(0.0) - 1.0
                    && feet.y <= state.top()
            })
            .map(|(index, state)| (index, state.top()))
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }
}

/// Elle tombe de haut : un bruit et de la poussiere.
fn thud(state: &mut State, feet: Vec2, moved: &mut Moved) {
    if state.speed.y < -THUD {
        moved.thuds.push(feet);
    }
}

/// L'image d'une caisse.
#[derive(Component)]
pub struct CrateLook(usize);

pub fn sprite(art: &Art) -> Sprite {
    Sprite::from_image(art.crates.clone())
}

pub fn spawn_boxes(commands: &mut Commands, art: &Art, level: &Level) {
    for (index, one) in level.crates.iter().enumerate() {
        commands.spawn((
            LevelEntity,
            CrateLook(index),
            sprite(art),
            Transform::from_translation(one.home.extend(1.9)),
        ));
    }
}

/// Dans le jeu, et dans l'editeur ou rien ne bouge.
pub fn show_boxes(
    level: Res<Level>,
    players: Query<&Player>,
    mut looks: Query<(&CrateLook, &mut Transform)>,
) {
    for (look, mut place) in &mut looks {
        if look.0 < level.crates.len() {
            let (center, _) = level.box_place(&level.touched, look.0);
            // Devant le heros tant qu'il la porte.
            let lifted = players.iter().any(|player| player.lifts == Some(look.0));
            let depth = if lifted { 3.4 } else { 1.9 };
            place.translation = center.extend(depth);
        }
    }
}

/// Touche, ou arrive au drapeau, il la lache : elle tombe sans lui.
pub fn drop_box(
    time: Res<Time>,
    clock: Res<crate::times::LevelTime>,
    mut level: ResMut<Level>,
    mut heroes: Query<(&Transform, &mut Player)>,
) {
    let dt = step(&time);
    if dt == 0.0 || level.crates.is_empty() {
        return;
    }
    // Le drapeau touche, plus personne ne bouge.
    let over = heroes.iter().any(|(_, player)| player.finale.is_some());
    let mut stopped = Vec::new();
    let mut plays = false;
    for (place, mut player) in &mut heroes {
        if over || player.death.is_some() {
            player.lifts = None;
            stopped.push((place.translation.truncate(), None));
        } else {
            plays = true;
        }
    }
    // Tant que l'un d'eux joue encore, `advance_all` fait deja bouger les caisses.
    if !plays && !stopped.is_empty() {
        let mut touched = std::mem::take(&mut level.touched);
        let clock = (clock.seconds(), dt);
        level.move_boxes(&mut touched, &stopped, clock, &mut Moved::default());
        level.touched = touched;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{level::LevelFile, player::advance, pulley::PULLEY};

    const DT: f32 = 1.0 / 60.0;

    struct Game {
        level: Level,
        touched: Vec<f32>,
        player: Player,
        place: Vec2,
        velocity: Vec2,
        time: f32,
        snapped: bool,
    }

    impl Game {
        /// Un sol plat avec ces cases en plus, et le heros dans cette case.
        fn new(cells: &[(i32, i32, char)], hero: (i32, i32)) -> Self {
            let mut file = LevelFile::blank("Essai".into());
            for &(x, y, symbol) in cells {
                file.paint(IVec2::new(x, y), symbol).unwrap();
            }
            let level = Level::new(&file);
            Self {
                touched: level.touched.clone(),
                level,
                player: Player::default(),
                place: (Vec2::new(hero.0 as f32, hero.1 as f32) + 0.5) * TILE,
                velocity: Vec2::ZERO,
                time: 0.0,
                snapped: false,
            }
        }

        fn step(&mut self, input: Input) -> Moved {
            self.time += DT;
            let moved = advance(
                &mut self.player,
                &mut self.place,
                &mut self.velocity,
                input,
                &self.level,
                &mut self.touched,
                self.time,
                DT,
            );
            self.snapped |= matches!(moved.strained, Some(crate::pulley::Strain::Snaps));
            moved
        }

        fn run(&mut self, direction: f32, seconds: f32) {
            for _ in 0..(seconds / DT) as i32 {
                self.step(Input {
                    direction,
                    ..default()
                });
            }
        }

        /// Il appuie sur la touche.
        fn grab(&mut self, direction: f32) -> Moved {
            self.step(Input {
                direction,
                grab_pressed: true,
                pound_pressed: true,
                down: true,
                ..default()
            })
        }

        fn crate_at(&self, index: usize) -> Vec2 {
            self.level.box_place(&self.touched, index).0
        }

        fn lift(&self, platform: usize) -> f32 {
            let top = self.level.platform_top(&self.touched, platform, 0.0);
            top.y - self.level.platforms[platform].home.y
        }
    }

    fn pulley(x: i32, y: i32) -> Vec<(i32, i32, char)> {
        let cells = [0, 1, 2, 7, 8, 9];
        cells.map(|i| (x + i, y, PULLEY)).to_vec()
    }

    /// Il la ramasse, elle le suit, et il la pose ou la lance.
    #[test]
    fn he_carries_and_throws_a_crate() {
        let mut game = Game::new(&[(31, 2, BOX)], (30, 2));
        game.run(0.0, 0.3);
        assert_eq!(game.crate_at(0), game.level.crates[0].home);
        assert!(game.grab(0.0).lifted);
        game.run(1.0, 0.5);
        assert_eq!(game.player.lifts, Some(0));
        assert!((20.0..45.0).contains(&(game.crate_at(0).x - game.place.x)));
        // A l'arret, juste devant lui ; en courant, bien plus loin.
        game.run(0.0, 0.5);
        assert!(game.grab(0.0).dropped);
        game.run(0.0, 0.5);
        let near = game.crate_at(0) - game.place;
        assert!(
            (20.0..45.0).contains(&near.x) && near.y.abs() < 2.0,
            "{near}"
        );
        assert!(game.grab(0.0).lifted);
        let from = game.place.x;
        assert!(game.grab(1.0).dropped);
        game.run(0.0, 1.5);
        let far = game.crate_at(0).x - from;
        assert!((110.0..220.0).contains(&far), "{far}");
        assert!(game.player.pound.is_none());
    }

    /// Le cote le plus lourd descend, et une caisse seule n'use pas la corde.
    #[test]
    fn a_crate_outweighs_him() {
        let mut cells = pulley(44, 5);
        cells.push((45, 6, BOX));
        // Il est sur l'autre plateforme : elle monte quand meme.
        let mut game = Game::new(&cells, (52, 6));
        game.run(0.0, 6.0);
        assert!(!game.snapped);
        assert_eq!(game.player.riding, Some(1));
        assert!(game.lift(1) > 2.9 * TILE && game.lift(0) < -2.9 * TILE);
        let top = game.level.platform_top(&game.touched, 0, 0.0).y;
        assert!((game.crate_at(0).y - SIZE.y / 2.0 - top).abs() < 0.1);
        // Une caisse de chaque cote : l'equilibre.
        cells.push((52, 6, BOX));
        let mut even = Game::new(&cells, (30, 2));
        even.run(0.0, 4.0);
        assert!(even.lift(0).abs() < 0.5, "{}", even.lift(0));
    }

    /// Il monte sur une caisse, et la plateforme le sent quand meme.
    #[test]
    fn he_stands_on_crates() {
        let mut cells = pulley(44, 5);
        cells.extend([(45, 6, BOX), (45, 7, BOX)]);
        let mut game = Game::new(&cells, (45, 8));
        game.run(0.0, 1.0);
        // Les cases se lisent de haut en bas : la premiere caisse est au-dessus.
        assert_eq!(game.player.stands, Some(0));
        assert_eq!(game.level.weight(&game.touched, &[&game.player], 0), 5.0);
        let gap = game.place.y - game.crate_at(0).y;
        assert!((gap - (SIZE.y + PLAYER_SIZE.y) / 2.0).abs() < 0.1, "{gap}");
        assert!(game.player.grounded && game.lift(0) < -TILE);
        // S'il reste, la corde casse, et tout tombe.
        game.run(0.0, 3.0);
        assert!(game.snapped && game.crate_at(1).y < 3.0 * TILE);
    }

    /// Tombee dans un trou ou oubliee trop loin, elle revient a sa place.
    #[test]
    fn a_lost_crate_comes_back() {
        let mut cells = vec![(35, 2, BOX)];
        cells.extend((34..37).flat_map(|x| [(x, 0, '.'), (x, 1, '.')]));
        let mut game = Game::new(&cells, (30, 2));
        let mut back = 0;
        for _ in 0..120 {
            back += game.step(Input::default()).returned.len();
        }
        assert!(back > 0);
        let mut game = Game::new(&[(31, 2, BOX)], (30, 2));
        game.run(0.0, 0.3);
        game.grab(0.0);
        game.run(1.0, 0.5);
        game.grab(0.0);
        game.run(0.0, 0.5);
        game.place.x += 50.0 * TILE;
        game.run(0.0, 0.1);
        assert_eq!(game.crate_at(0), game.level.crates[0].home);
    }
}
