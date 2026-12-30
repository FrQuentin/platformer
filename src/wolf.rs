//! La pleine lune change Kitsu en loup. Il est bien plus grand, mais garde le
//! corps du renard contre les murs et les plafonds : tous les niveaux restent
//! faisables. Son image, elle, s'abaisse et recule pour ne pas y entrer.

use bevy::prelude::*;

use crate::{
    art::Art,
    camera::{SHAKE_TIME, Shake},
    game::{Game, Status},
    hero::{Acting, pose},
    level::Level,
    particles::puff,
    physics::{TILE, step},
    pipe,
    player::{PLAYER_SIZE, Player},
    power::Prey,
    second::Orders,
    sound::Sfx,
    tanuki,
};

/// Une image de wolf.png, affichee deux fois plus grande.
pub const SIZE: UVec2 = UVec2::new(80, 68);
/// Les poses du renard, puis celles sous un plafond bas (voir LOW dans
/// generate_wolf.py).
pub const POSES: usize = pose::COUNT + 6 + 9;
/// Le nombre d'images par ligne dans wolf.png, comme dans
/// generate_wolf.py.
pub const COLUMNS: usize = 51;
pub const CREEP: (usize, usize, f32) = (pose::COUNT, 4, 10.0);
pub const CROUCH: (usize, usize, f32) = (pose::COUNT + 4, 2, 1.5);

/// Il gobe : trois images debout, en courant, puis sous un plafond bas.
const BITES: usize = pose::COUNT + 6;

/// Debout ou en boule, la hauteur qu'il lui faut ; et ventre a terre.
pub const TALL: f32 = 88.0;
pub const FLAT: f32 = 56.0;
/// Du milieu de son corps au bout de son museau, et dresse contre un mur.
pub const MUZZLE: f32 = 66.0;
pub const CLAWS: f32 = 32.0;

/// Pour entrer dans un tuyau, de la queue au museau, ou avec ses neuf queues.
pub fn thin(wide: bool) -> Vec2 {
    let half = if wide { 80.0 } else { 64.0 };
    Vec2::new(pipe::INSIDE / half, 0.7)
}

/// Il renverse tout au-dela de cette part de sa vitesse.
pub const RAMPAGE: f32 = 0.6;
/// Ses sauts sont un peu plus hauts : cette part de plus en vitesse.
pub const LEAP: f32 = 1.08;

/// Ce que touchent les ennemis et les bonus, et de combien il frappe devant
/// lui en courant.
const BODY: Vec2 = Vec2::new(44.0, 56.0);
const REACH: f32 = 38.0;

/// Il change de forme en clignotant, puis hurle.
const FLICKER: f32 = 0.45;
const HOWL: f32 = 0.85;
/// En redevenant renard, il clignote le temps de la melodie (unshield.ogg).
const FADE: f32 = 0.56;

/// Il gobe : la gueule reste ouverte, claque, puis il avale.
const JAWS_OPEN: f32 = 0.16;
const JAWS_SHUT: f32 = 0.24;
const BITE: f32 = 0.42;
/// Ce qu'il attrape devant lui, de ses pattes a ses oreilles.
const GRASP: Vec2 = Vec2::new(112.0, 92.0);
/// Sa gueule, par rapport au milieu du renard.
const MOUTH: Vec2 = Vec2::new(46.0, 26.0);
/// Le temps d'etre aspire, et ce que rapporte chaque monstre.
const SUCKED: f32 = 0.16;
const TASTY: u32 = 2;

/// La forme de son corps pendant qu'il gobe.
#[derive(Clone, Copy)]
pub enum Stance {
    Standing,
    Running,
    Flat,
}

#[derive(Clone, Copy, Default)]
pub struct Bite {
    elapsed: f32,
    /// Les monstres deja pris.
    caught: u32,
}

impl Bite {
    pub fn image(&self, stance: Stance) -> usize {
        let step = match self.elapsed {
            ..JAWS_OPEN => 0,
            ..JAWS_SHUT => 1,
            // Il n'a rien attrape : rien a avaler.
            _ if self.caught == 0 => 1,
            _ => 2,
        };
        BITES + 3 * stance as usize + step
    }
}

/// Un monstre aspire par la gueule du loup.
#[derive(Component)]
pub struct Swallowed {
    from: Vec2,
    age: f32,
}

impl Swallowed {
    pub fn new(from: Vec2) -> Self {
        Self { from, age: 0.0 }
    }
}

fn mouth(player: &Player, level: &Level, position: Vec2) -> Vec2 {
    let side = if player.facing_left { -1.0 } else { 1.0 };
    // Sous un plafond bas, il a la tete contre le sol.
    let height = if headroom(level, position, SIDES) < TALL {
        6.0
    } else {
        MOUTH.y
    };
    position + Vec2::new(side * MOUTH.x, height)
}

/// Voit-il cet endroit, sans mur entre eux ? Du sol, ou de la hauteur de sa
/// tete : une plante est au-dessus de son tuyau.
fn sees(level: &Level, position: Vec2, place: Vec2) -> bool {
    [0.0, 40.0].into_iter().any(|height| {
        let eye = position + Vec2::Y * height;
        (0..=12).all(|i| !level.is_solid(cell(eye.lerp(place, i as f32 / 12.0))))
    })
}

/// La zone que balaie sa gueule. Elle part de son dos : un monstre colle a lui
/// ne lui echappe pas.
fn grasp(player: &Player, position: Vec2) -> (Vec2, Vec2) {
    let side = if player.facing_left { -1.0 } else { 1.0 };
    let up = (GRASP.y - PLAYER_SIZE.y) / 2.0;
    (
        position + Vec2::new(side * (GRASP.x / 2.0 - 16.0), up),
        GRASP,
    )
}

/// La touche pour gober. Les boss sont trop gros : ils ne sont pas dans `Prey`.
#[allow(clippy::too_many_arguments)]
pub fn bite(
    time: Res<Time>,
    art: Res<Art>,
    mut game: ResMut<Game>,
    mut prey: Prey,
    mut heroes: Query<(&Transform, &mut Player, &Orders)>,
    mut sfx: MessageWriter<Sfx>,
) {
    for (transform, mut player, orders) in &mut heroes {
        if game.status != Status::Playing || player.death.is_some() || !player.wolf {
            player.bite = None;
            continue;
        }
        if orders.eat && player.bite.is_none() {
            player.bite = Some(Bite::default());
        }
        let Some(mut bite) = player.bite else {
            continue;
        };
        let position = transform.translation.truncate();
        if bite.elapsed < JAWS_OPEN {
            let zone = grasp(&player, position);
            let caught = prey.swallow(&art, zone, |level, place| sees(level, position, place));
            if caught > 0 {
                bite.caught += caught;
                game.add_bonus(TASTY * caught);
                prey.show_gain(position + Vec2::Y * 30.0, TASTY * caught);
            }
        }
        let before = bite.elapsed;
        bite.elapsed += step(&time);
        let passes = |moment: f32| before < moment && bite.elapsed >= moment;
        if passes(JAWS_OPEN) {
            sfx.write(Sfx::Bite);
        }
        if passes(JAWS_SHUT) && bite.caught > 0 {
            sfx.write(Sfx::Gulp);
        }
        let end = if bite.caught > 0 { BITE } else { JAWS_SHUT };
        player.bite = (bite.elapsed < end).then_some(bite);
    }
}

/// Ils filent vers sa gueule en rapetissant.
pub fn swallow(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    heroes: Query<(&Transform, &Player), Without<Swallowed>>,
    mut victims: Query<(Entity, &mut Swallowed, &mut Transform)>,
) {
    // Vers le loup le plus proche ; il a pu redevenir renard entre-temps.
    let mouths: Vec<_> = heroes
        .iter()
        .map(|(hero, player)| {
            (
                !player.wolf,
                mouth(player, &level, hero.translation.truncate()),
            )
        })
        .collect();
    for (entity, mut victim, mut transform) in &mut victims {
        victim.age += step(&time);
        let part = victim.age / SUCKED;
        if part >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let gap = |mouth: &(bool, Vec2)| mouth.1.distance_squared(victim.from);
        let mouth = mouths
            .iter()
            .min_by(|a, b| a.0.cmp(&b.0).then(gap(a).total_cmp(&gap(b))));
        let Some(&(_, mouth)) = mouth else {
            continue;
        };
        let place = victim.from.lerp(mouth, part * part);
        // Devant le loup, jusque dans sa gueule.
        transform.translation = place.extend(3.7);
        transform.scale = Vec3::splat(1.0 - 0.75 * part);
        transform.rotation = Quat::from_rotation_z(part * 2.5);
    }
}

/// La transformation en cours. Le jeu l'attend.
#[derive(Clone, Copy)]
pub struct Morph {
    /// Faux : il redevient renard.
    pub grows: bool,
    elapsed: f32,
}

impl Morph {
    fn new(grows: bool) -> Self {
        Self {
            grows,
            elapsed: 0.0,
        }
    }

    fn length(&self) -> f32 {
        if self.grows { FLICKER + HOWL } else { FADE }
    }

    /// Jusque-la, il clignote d'une forme a l'autre.
    fn flicker(&self) -> f32 {
        if self.grows { FLICKER } else { FADE }
    }

    /// Montre-t-il encore l'ancienne forme ?
    fn shows_old(&self) -> bool {
        self.elapsed < self.flicker() && (self.elapsed * 18.0) as u32 % 2 == 0
    }

    /// La clarte de la lune derriere lui, de 0 a 1.
    fn moonlight(&self) -> f32 {
        if !self.grows {
            return 0.0;
        }
        let rise = (self.elapsed - 0.5 * FLICKER) / 0.25;
        let set = (self.length() - self.elapsed) / 0.2;
        rise.min(set).clamp(0.0, 1.0)
    }
}

impl Player {
    pub fn become_wolf(&mut self) {
        self.wolf = true;
        self.morph = Some(Morph::new(true));
    }

    pub fn become_fox(&mut self) {
        (self.wolf, self.rampage, self.bite) = (false, false, None);
        self.morph = Some(Morph::new(false));
    }

    /// La forme a montrer : elle alterne pendant la transformation.
    pub fn looks_wolf(&self) -> bool {
        self.wolf != self.morph.is_some_and(|morph| morph.shows_old())
    }
}

/// Pour figer le niveau pendant la transformation.
pub fn is_morphing(players: Query<&Player>) -> bool {
    players.iter().any(|player| player.morph.is_some())
}

/// La pleine lune derriere le loup qui hurle, enfant du heros.
#[derive(Component)]
pub struct Moon;

pub fn spawn_moon(hero: &mut ChildSpawnerCommands, art: &Art) {
    hero.spawn((
        Moon,
        Sprite {
            custom_size: Some(Vec2::splat(144.0)),
            color: Color::NONE,
            ..Sprite::from_image(art.moon.clone())
        },
        Transform::from_xyz(0.0, 44.0, -0.6),
        Visibility::Hidden,
    ));
}

pub fn play_morph(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    mut heroes: Query<(Entity, &Transform, &mut Player, &Acting), Without<Moon>>,
    mut moons: Query<(&ChildOf, &mut Sprite, &mut Transform, &mut Visibility), With<Moon>>,
    mut shake: ResMut<Shake>,
) {
    for (hero, transform, mut player, acting) in &mut heroes {
        let own = moons.iter_mut().find(|moon| moon.0.parent() == hero);
        let Some((_, mut sprite, mut place, mut visibility)) = own else {
            continue;
        };
        place.translation.x = acting.shift;
        let Some(morph) = &mut player.morph else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let before = morph.elapsed;
        morph.elapsed += step(&time);
        sprite.color = Color::WHITE.with_alpha(morph.moonlight());
        visibility.set_if_neq(Visibility::Inherited);
        if before < morph.flicker() && morph.elapsed >= morph.flicker() {
            let feet = transform.translation.truncate() - Vec2::Y * PLAYER_SIZE.y / 2.0;
            puff(&mut commands, feet, level.theme, true);
            if morph.grows {
                shake.0 = shake.0.max(SHAKE_TIME);
            }
        }
        if morph.elapsed >= morph.length() {
            player.morph = None;
        }
    }
}

fn cell(position: Vec2) -> IVec2 {
    (position / TILE).floor().as_ivec2()
}

/// Il a besoin de place au-dessus de lui jusqu'a cette distance de son milieu.
pub const SIDES: f32 = 28.0;

/// La hauteur libre au-dessus de ses pieds, jusqu'a trois cases.
pub fn headroom(level: &Level, position: Vec2, sides: f32) -> f32 {
    let feet = position.y - PLAYER_SIZE.y / 2.0;
    let mut free = f32::INFINITY;
    for x in [-sides, -10.0, 10.0, sides] {
        let base = cell(position + Vec2::X * x);
        if level.is_solid(base) {
            continue; // un mur, pas un plafond
        }
        let low = (1..=3).find(|&up| level.is_solid(base + IVec2::Y * up));
        if let Some(up) = low {
            free = free.min((base.y + up) as f32 * TILE - feet);
        }
    }
    free
}

/// La distance de son milieu au mur devant lui. Une pente n'en est pas un, ni
/// une brique qu'il va casser.
pub fn wall_ahead(level: &Level, position: Vec2, side: f32, smashing: bool) -> f32 {
    let base = cell(position);
    let ahead = side as i32;
    for column in 1..=3 {
        for up in 0..=1 {
            let cell = base + IVec2::new(ahead * column, up);
            let before = (cell - IVec2::X * ahead).as_vec2() + 0.5;
            if level.slope(before * TILE).is_some() {
                return f32::INFINITY;
            }
            if level.is_solid(cell) && !(smashing && level.solid(cell) == 'B') {
                let face = cell.x + i32::from(ahead < 0);
                return (face as f32 * TILE - position.x).abs();
            }
        }
    }
    f32::INFINITY
}

/// Ce que touchent les ennemis et les bonus : le milieu et la taille.
pub fn body(player: &Player, level: &Level, position: Vec2) -> (Vec2, Vec2) {
    if player.mount && !player.wolf {
        let sides = PLAYER_SIZE.x / 2.0 - 1.0;
        let height = headroom(level, position, sides).clamp(PLAYER_SIZE.y, tanuki::BODY.y);
        let center = position + Vec2::Y * (height - PLAYER_SIZE.y) / 2.0;
        return (center, Vec2::new(tanuki::BODY.x, height));
    }
    if !player.wolf {
        return (position, PLAYER_SIZE);
    }
    // Il ne touche rien a travers un plafond.
    let height = headroom(level, position, SIDES).clamp(PLAYER_SIZE.y, BODY.y);
    let back = BODY.x / 2.0;
    let front = if player.is_charging() { REACH } else { back };
    let side = if player.facing_left { -1.0 } else { 1.0 };
    let center = Vec2::new(side * (front - back), height - PLAYER_SIZE.y) / 2.0;
    (position + center, Vec2::new(front + back, height))
}

/// Les briques juste devant lui, jusqu'a une case au-dessus de sa tete ; et
/// s'il n'y a qu'elles pour l'arreter.
pub fn bricks_ahead(level: &Level, position: Vec2, side: f32) -> (Vec<IVec2>, bool) {
    let half = PLAYER_SIZE / 2.0;
    let at = |y: f32| cell(position + Vec2::new(side * (half.x + 3.0), y));
    let (low, high) = (at(1.0 - half.y), at(half.y - 1.0));
    let is_brick = |cell: &IVec2| level.solid(*cell) == 'B';
    let column = |top: i32| (low.y..=top).map(move |y| IVec2::new(low.x, y));
    let clear = column(high.y).all(|cell| !level.is_solid(cell) || is_brick(&cell));
    (column(high.y + 1).filter(is_brick).collect(), clear)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        physics::overlaps,
        player::{Input, advance},
    };

    /// Un sol, et ces lignes juste au-dessus.
    fn level(rows: [&str; 4]) -> Level {
        let wide = rows[0].len();
        let mut tiles = vec![".".repeat(wide); 9];
        tiles.extend(rows.map(String::from));
        tiles.extend(vec!["#".repeat(wide); 2]);
        let json = serde_json::json!({ "name": "test", "tiles": tiles }).to_string();
        Level::new(&serde_json::from_str(&json).unwrap())
    }

    /// Il court vers la droite. Donne sa place, et les briques cassees.
    fn run(level: &mut Level, player: &mut Player, frames: usize) -> (Vec2, Vec<IVec2>) {
        let (mut position, mut velocity) = (level.spawn, Vec2::ZERO);
        let mut broken = Vec::new();
        for _ in 0..frames {
            let input = Input {
                direction: 1.0,
                ..default()
            };
            let mut touched = level.touched.clone();
            let dt = 1.0 / 60.0;
            let moved = advance(
                player,
                &mut position,
                &mut velocity,
                input,
                level,
                &mut touched,
                0.0,
                dt,
            );
            for cell in moved.smashed {
                level.break_brick(cell);
                broken.push(cell);
            }
        }
        (position, broken)
    }

    fn full_grown() -> Player {
        let mut player = Player::default();
        player.become_wolf();
        player.morph = None;
        player
    }

    const WALL: [&str; 4] = [
        "........B.......",
        "........B.......",
        "........B.......",
        "P.......B......F",
    ];

    #[test]
    fn a_running_wolf_goes_through_bricks() {
        let mut fox = Player::default();
        let (place, broken) = run(&mut level(WALL), &mut fox, 90);
        assert!(broken.is_empty() && place.x < 8.0 * TILE);
        let mut wolf = full_grown();
        let mut wall = level(WALL);
        let (place, broken) = run(&mut wall, &mut wolf, 90);
        // Celles a sa hauteur, et il file sans s'arreter.
        assert_eq!(broken, [IVec2::new(8, 2), IVec2::new(8, 3)]);
        assert!(place.x > 11.0 * TILE && wolf.rampage && wolf.is_charging());
    }

    /// Arrete contre un vrai mur, il n'assomme plus personne.
    #[test]
    fn walls_stop_a_wolf() {
        let rows = WALL.map(|row| row.replace('B', "#"));
        let mut walled = level([&rows[0], &rows[1], &rows[2], &rows[3]]);
        let mut wolf = full_grown();
        let (place, broken) = run(&mut walled, &mut wolf, 90);
        assert!(broken.is_empty() && place.x < 8.0 * TILE);
        assert!(!wolf.is_charging());
        // Son museau recule d'autant.
        let gap = wall_ahead(&walled, place, 1.0, true);
        assert!((gap - PLAYER_SIZE.x / 2.0).abs() < 1.0, "{gap}");
        assert_eq!(wall_ahead(&walled, place, -1.0, true), f32::INFINITY);
    }

    #[test]
    fn a_wolf_is_big_but_not_through_ceilings() {
        let low = level([
            "................",
            "################",
            "................",
            "P..............F",
        ]);
        let open = level([
            "................",
            "................",
            "................",
            "P..............F",
        ]);
        let mut player = Player::default();
        assert_eq!(body(&player, &open, open.spawn), (open.spawn, PLAYER_SIZE));
        player.wolf = true;
        let (center, size) = body(&player, &open, open.spawn);
        assert_eq!(size, BODY);
        // Les pieds restent au sol.
        let feet = |center: Vec2, size: Vec2| center.y - size.y / 2.0;
        assert_eq!(feet(center, size), feet(open.spawn, PLAYER_SIZE));
        let place = low.spawn + Vec2::X * 5.0 * TILE;
        let free = headroom(&low, place, SIDES);
        assert!(free > FLAT && free < TALL, "{free}");
        assert_eq!(headroom(&open, place, SIDES), f32::INFINITY);
    }

    #[test]
    fn morphing_ends_in_the_right_shape() {
        let mut player = Player::default();
        player.become_wolf();
        assert!(!player.looks_wolf(), "il part du renard");
        let morph = player.morph.as_mut().unwrap();
        morph.elapsed = FLICKER + 0.2;
        assert!(morph.moonlight() > 0.9 && player.looks_wolf());
        player.become_fox();
        assert!(player.looks_wolf() && !player.wolf);
        player.morph = None;
        assert!(!player.looks_wolf());
    }

    /// Il gobe ce qui est devant lui, pas ce qui est derriere lui ou un mur.
    #[test]
    fn he_only_eats_what_he_sees() {
        let level = level([
            "........#.......",
            "........#.......",
            "........#.......",
            "P.......#......F",
        ]);
        let mut wolf = full_grown();
        let place = level.spawn + Vec2::X * 6.0 * TILE;
        let zone = grasp(&wolf, place);
        let near = |x: f32| overlaps(zone.0, zone.1, place + Vec2::X * x, Vec2::splat(24.0));
        assert!(near(90.0) && near(0.0) && !near(-60.0) && !near(130.0));
        assert!(sees(&level, place, place + Vec2::X * 40.0));
        assert!(!sees(&level, place, place + Vec2::X * 90.0));
        wolf.facing_left = true;
        let (center, _) = grasp(&wolf, place);
        assert!(center.x < place.x);
    }

    /// La gueule s'ouvre, claque, et il n'avale que s'il a pris quelque chose.
    #[test]
    fn bites_have_their_own_images() {
        let at = |elapsed, caught| Bite { elapsed, caught }.image(Stance::Flat) - BITES;
        assert_eq!(
            [at(0.0, 0), at(0.2, 1), at(0.3, 1), at(0.3, 0)],
            [6, 7, 8, 7]
        );
        assert!(BITES + 8 < POSES);
    }
}
