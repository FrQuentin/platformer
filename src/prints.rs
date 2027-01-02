//! Les traces de pas dans la neige et le sable, et du givre sur la glace. Kitsu,
//! son compagnon et les ennemis en laissent derriere eux, chacun les siennes, et
//! elles s'effacent doucement. Elles ne changent rien au jeu. Les images
//! viennent de generate_depth.py.

use bevy::prelude::*;

use crate::{
    art::Art,
    boss,
    enemy::{Enemy, Kind},
    level::{Level, LevelEntity, Theme},
    menu::AppState,
    pet::Pet,
    physics::{TILE, step},
    player::{PLAYER_SIZE, Player},
};

/// Une image de prints.png : une ligne par bete, une colonne par sol.
pub const SIZE: UVec2 = UVec2::new(10, 6);
pub const SOILS: usize = 5;
/// La glace lisse, dans n'importe quel monde.
const FROST: usize = 4;
pub const BEASTS: usize = Beast::Giant as usize + 1;

/// Devant le dessus du sol (voir tops.rs), derriere tout ce qui marche.
const DEPTH: f32 = -0.15;
/// Elle reste nette tout ce temps, puis palit.
const FRESH: f32 = 3.0;
const FADING: f32 = 3.0;
/// Plus loin que ca d'un coup, il a pris un tuyau ou un portail.
const LEAP: f32 = 2.0 * TILE;
/// Au-dela, on ne voit pas marcher les ennemis.
const SIGHT: f32 = 30.0 * TILE;
/// Une patte ne se pose pas a moitie dans le vide.
const HALF: f32 = 7.0;

/// La colonne de ce sol, s'il garde les traces.
fn soil(theme: Theme) -> Option<usize> {
    match theme {
        Theme::Desert => Some(0),
        Theme::Ice => Some(1),
        Theme::Ocean => Some(2),
        Theme::Island => Some(3),
        _ => None,
    }
}

/// Qui marche ? Dans l'ordre des lignes de prints.png.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Beast {
    Fox,
    Wolf,
    Tanuki,
    /// Un herisson, un chien...
    Small,
    /// Les insectes et les crabes.
    Claws,
    /// Il saute a pieds joints.
    Hopper,
    Bird,
    /// Il glisse sur le ventre.
    Belly,
    Giant,
}

impl Beast {
    /// Rien pour ceux qui volent, et pour les plantes. Les animaux de chaque
    /// monde sont dans generate_foes.py.
    fn of_enemy(enemy: &Enemy, theme: Theme) -> Option<Self> {
        let shore = matches!(theme, Theme::Ocean | Theme::Island);
        let sand = shore || theme == Theme::Desert;
        Some(match enemy.kind {
            Kind::Flyer
            | Kind::Bat
            | Kind::Shark
            | Kind::Spitter
            | Kind::Snowball
            | Kind::Treant => return None,
            Kind::Turtle if enemy.is_held() => return None,
            Kind::Mole if enemy.is_buried() => return None,
            Kind::Chameleon if enemy.is_camouflaged() => return None,
            Kind::Turtle if enemy.is_still() || enemy.is_spinning() => Self::Belly,
            Kind::Walker if sand => Self::Claws,
            // Le phoque.
            Kind::Walker if theme == Theme::Ice => Self::Belly,
            // L'oursin.
            Kind::Spiky if shore => Self::Claws,
            Kind::Hopper => Self::Hopper,
            Kind::Charger if theme == Theme::Ice && enemy.is_charging() => Self::Belly,
            Kind::Charger if theme == Theme::Ice => Self::Bird,
            // Sur l'ile, c'est un sanglier.
            Kind::Charger if sand && theme != Theme::Island => Self::Claws,
            Kind::Rover | Kind::Snake => Self::Belly,
            Kind::Golem => Self::Tanuki,
            Kind::Walker
            | Kind::Spiky
            | Kind::Charger
            | Kind::Stag
            | Kind::Turtle
            | Kind::Bomber
            | Kind::Mole
            | Kind::Chameleon
            | Kind::Beaver => Self::Small,
        })
    }

    /// Dans l'ordre des compagnons de la boutique.
    fn of_pet(kind: usize) -> Self {
        match kind {
            2 => Self::Hopper,
            4 => Self::Bird,
            _ => Self::Small,
        }
    }

    fn of(player: &Player) -> Self {
        if player.mount {
            Self::Tanuki
        } else if player.wolf {
            Self::Wolf
        } else {
            Self::Fox
        }
    }

    /// La distance entre deux traces.
    fn stride(self) -> f32 {
        match self {
            Self::Fox => 18.0,
            Self::Wolf => 30.0,
            Self::Tanuki => 24.0,
            Self::Small | Self::Claws => 14.0,
            Self::Hopper => 26.0,
            Self::Bird => 12.0,
            // Bout a bout : une seule trainee.
            Self::Belly => SIZE.x as f32 * 2.0,
            Self::Giant => 22.0,
        }
    }

    /// La hauteur des pattes du fond : elles ne depassent pas du dessus du sol.
    fn far(self) -> f32 {
        match self {
            Self::Fox => 4.0,
            Self::Wolf => 2.0,
            Self::Tanuki => 3.0,
            Self::Small | Self::Bird => 5.0,
            Self::Claws => 4.0,
            // Les deux pattes sont sur la meme image.
            Self::Hopper | Self::Belly | Self::Giant => 0.0,
        }
    }
}

/// Une trace, et son age.
#[derive(Component, Default)]
struct Print(f32);

impl Print {
    /// Sa force, de 1 a 0. Rien : elle a disparu.
    fn strength(&self) -> Option<f32> {
        let left = 1.0 - (self.0 - FRESH).max(0.0) / FADING;
        (left > 0.0).then_some(left)
    }
}

/// Le chemin de quelqu'un depuis sa derniere trace.
#[derive(Component, Default)]
pub struct Walk {
    last: Vec2,
    since: f32,
    /// La prochaine est pour une patte du fond.
    far: bool,
    was_down: bool,
    left: bool,
    /// Ce qu'il vient de parcourir.
    moved: Vec2,
}

/// Ce que fait ce pas.
#[derive(PartialEq, Debug)]
enum Mark {
    Nothing,
    /// Une patte, au fond ou devant.
    Paw(bool),
    /// Il retombe : les deux.
    Both,
}

impl Walk {
    /// Ou sont ses pattes, meme en l'air, et leur dernier pas.
    pub fn feet(&self) -> Vec2 {
        self.last
    }

    pub fn moved(&self) -> Vec2 {
        self.moved
    }

    /// Il est maintenant ici. `down` : ses pattes touchent un sol mou.
    fn advance(&mut self, feet: Vec2, down: bool, stride: f32) -> Mark {
        let moved = feet.distance(self.last);
        self.moved = if moved > LEAP {
            Vec2::ZERO
        } else {
            feet - self.last
        };
        if feet.x != self.last.x {
            self.left = feet.x < self.last.x;
        }
        self.last = feet;
        let landed = down && !self.was_down;
        self.was_down = down;
        if landed || moved > LEAP {
            self.since = 0.0;
            return if landed { Mark::Both } else { Mark::Nothing };
        }
        self.since += moved;
        if !down || self.since < stride {
            return Mark::Nothing;
        }
        self.since %= stride;
        self.far = !self.far;
        Mark::Paw(self.far)
    }
}

/// Un sol qui garde les traces : sa colonne, son haut, et sa pente en radians.
#[derive(PartialEq, Debug)]
struct Ground {
    soil: usize,
    place: Vec2,
    turn: f32,
}

/// Celui sous ces pieds. Rien sur un bloc, une plateforme, ou tout au bord d'un
/// trou.
fn soft_ground(level: &Level, feet: Vec2) -> Option<Ground> {
    if let Some(slope) = level.slope(feet) {
        let turn = -slope.downhill * std::f32::consts::FRAC_PI_4;
        let near = (feet.y - slope.top).abs() < 5.0;
        return soil(level.theme).filter(|_| near).map(|soil| Ground {
            soil,
            place: Vec2::new(feet.x, slope.top),
            turn,
        });
    }
    let top = (feet.y / TILE).round() * TILE;
    let under = |x: f32| {
        let cell = |y: f32| (Vec2::new(feet.x + x, y) / TILE).floor().as_ivec2();
        match level.solid(cell(top - 1.0)) {
            _ if level.is_solid(cell(top + 1.0)) => None,
            '#' => soil(level.theme),
            'I' => Some(FROST),
            _ => None,
        }
    };
    let soil = under(-HALF).filter(|&left| under(HALF) == Some(left))?;
    ((feet.y - top).abs() < 3.0).then_some(Ground {
        soil,
        place: Vec2::new(feet.x, top),
        turn: 0.0,
    })
}

/// Suit les pas de tous ceux qui marchent.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct PrintSystems;

pub struct PrintsPlugin;

impl Plugin for PrintsPlugin {
    fn build(&self, app: &mut App) {
        let playing = in_state(AppState::Playing);
        // L'une dans Update : Bevy prepare les images dans PostUpdate, et plante
        // si l'une d'elles disparait au meme moment.
        app.add_systems(Update, fade_prints.run_if(playing.clone()))
            .add_systems(
                PostUpdate,
                leave_prints.in_set(PrintSystems).run_if(playing),
            );
    }
}

#[allow(clippy::type_complexity)]
fn leave_prints(
    mut commands: Commands,
    art: Res<Art>,
    level: Res<Level>,
    mut heroes: Query<(&Transform, &Player, &mut Walk)>,
    mut enemies: Query<(&Enemy, &mut Walk), Without<Player>>,
    mut pets: Query<(&Pet, &mut Walk), (Without<Player>, Without<Enemy>)>,
    mut giant: Local<Walk>,
) {
    let Ok((transform, player, mut walk)) = heroes.single_mut() else {
        return;
    };
    let hero = transform.translation.truncate();
    let mut tread = |feet: Vec2, beast: Beast, walks: bool, walk: &mut Walk| {
        let ground = soft_ground(&level, feet).filter(|_| walks);
        let mark = walk.advance(feet, ground.is_some(), beast.stride());
        if let Some(ground) = ground {
            leave(&mut commands, &art, &ground, beast, mark, walk.left);
        }
    };
    // Couche sur le ventre, dans un tuyau ou touche, il ne marche pas.
    let walks = player.grounded
        && player.riding.is_none()
        && player.trip.is_none()
        && player.death.is_none()
        && !player.gliding;
    let feet = hero - Vec2::Y * PLAYER_SIZE.y / 2.0;
    tread(feet, Beast::of(player), walks, &mut walk);
    for (pet, mut walk) in &mut pets {
        if let Some((feet, kind)) = pet.feet() {
            tread(feet, Beast::of_pet(kind), true, &mut walk);
        }
    }
    for (enemy, mut walk) in &mut enemies {
        if (enemy.position.x - hero.x).abs() < SIGHT
            && let Some(beast) = Beast::of_enemy(enemy, level.theme)
        {
            let feet = enemy.position - Vec2::Y * enemy.size().y / 2.0;
            tread(feet, beast, true, &mut walk);
        } else {
            // Loin, en vol ou porte, il n'appuie plus nulle part.
            *walk = Walk::default();
        }
    }
    // Les autres boss volent, ou n'ont pas de sable chez eux.
    if let Some(boss) = &level.boss
        && boss.kind == boss::Kind::Scarab
    {
        tread(boss.feet(), Beast::Giant, true, &mut giant);
    }
}

/// Pose les traces de ce pas.
fn leave(
    commands: &mut Commands,
    art: &Art,
    &Ground { soil, place, turn }: &Ground,
    beast: Beast,
    mark: Mark,
    left: bool,
) {
    let mut press = |x: f32, up: f32| {
        let along = Vec2::from_angle(turn) * x;
        let center = place + along + Vec2::Y * (up + SIZE.y as f32 / 2.0);
        let sprite = Sprite {
            custom_size: Some(SIZE.as_vec2() * 2.0),
            flip_x: left,
            ..art.prints.sprite(beast as usize * SOILS + soil)
        };
        let transform = Transform::from_translation(center.extend(DEPTH))
            .with_rotation(Quat::from_rotation_z(turn));
        commands.spawn((LevelEntity, Print::default(), sprite, transform));
    };
    let far = beast.far();
    match mark {
        Mark::Nothing => {}
        Mark::Paw(true) => press(0.0, far),
        // Les deux sont deja sur l'image.
        Mark::Both if far == 0.0 => press(0.0, 0.0),
        Mark::Paw(false) => press(0.0, 0.0),
        Mark::Both => {
            press(-4.0, far);
            press(4.0, 0.0);
        }
    }
}

fn fade_prints(
    mut commands: Commands,
    time: Res<Time>,
    mut prints: Query<(Entity, &mut Print, &mut Sprite)>,
) {
    for (entity, mut print, mut sprite) in &mut prints {
        print.0 += step(&time);
        match print.strength() {
            Some(strength) if strength < 1.0 => sprite.color.set_alpha(strength),
            Some(_) => {}
            None => commands.entity(entity).despawn(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    #[test]
    fn the_image_matches() {
        let png = std::fs::read("assets/prints.png").unwrap();
        let size = [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()));
        let cells = UVec2::new(SOILS as u32, BEASTS as u32);
        assert_eq!(UVec2::from(size), (SIZE + 2) * cells);
    }

    #[test]
    fn paws_take_turns_and_a_landing_leaves_both() {
        let mut walk = Walk::default();
        let at = |x: f32| Vec2::new(x, 64.0);
        assert_eq!(walk.advance(at(10.0), true, 18.0), Mark::Both);
        assert_eq!(walk.advance(at(20.0), true, 18.0), Mark::Nothing);
        assert_eq!(walk.advance(at(29.0), true, 18.0), Mark::Paw(true));
        // Immobile, il n'en laisse pas d'autre.
        assert_eq!(walk.advance(at(29.0), true, 18.0), Mark::Nothing);
        assert_eq!(walk.advance(at(47.0), true, 18.0), Mark::Paw(false));
        // En l'air, rien ; un portail ne fait pas un pas de geant.
        assert_eq!(walk.advance(at(70.0), false, 18.0), Mark::Nothing);
        assert_eq!(walk.advance(at(75.0), true, 18.0), Mark::Both);
        assert_eq!(walk.advance(at(900.0), true, 18.0), Mark::Nothing);
    }

    #[test]
    fn prints_stay_a_while_then_fade_away() {
        assert_eq!(Print(FRESH).strength(), Some(1.0));
        assert_eq!(Print(FRESH + FADING / 2.0).strength(), Some(0.5));
        assert_eq!(Print(FRESH + FADING).strength(), None);
    }

    #[test]
    fn only_the_ground_keeps_them() {
        let level = Level::new(Levels::load().get(4).unwrap());
        assert!(soil(level.theme).is_some() && soil(Theme::Meadow).is_none());
        let start = level.spawn.x;
        let feet = Vec2::new(start, 2.0 * TILE);
        let ground = soft_ground(&level, feet).unwrap();
        assert_eq!((ground.soil, ground.place, ground.turn), (0, feet, 0.0));
        // Ni en l'air, ni a moitie au-dessus d'un trou.
        assert_eq!(soft_ground(&level, feet + Vec2::Y * 12.0), None);
        let is_hole = |x: &i32| level.solid(IVec2::new(*x, 1)) == '.';
        let hole = (0..level.width).find(is_hole).unwrap() as f32 * TILE;
        assert_eq!(soft_ground(&level, Vec2::new(hole - 3.0, feet.y)), None);
        // Au pic glace : du givre sur la glace, de la neige sur les pentes.
        let ice = Level::new(Levels::load().get(5).unwrap());
        let found = |x: f32, y: f32| {
            let ground = soft_ground(&ice, Vec2::new(x, y) * TILE);
            ground.map(|ground| ground.soil)
        };
        assert_eq!((found(4.5, 2.0), found(9.5, 2.5)), (Some(FROST), Some(1)));
    }

    #[test]
    fn each_beast_has_its_own_prints() {
        let of = |kind, theme| Beast::of_enemy(&Enemy::new(kind, Vec2::ZERO), theme);
        assert_eq!(of(Kind::Walker, Theme::Island), Some(Beast::Claws));
        assert_eq!(of(Kind::Walker, Theme::Ice), Some(Beast::Belly));
        assert_eq!(of(Kind::Charger, Theme::Ice), Some(Beast::Bird));
        assert_eq!(of(Kind::Charger, Theme::Island), Some(Beast::Small));
        for kind in [Kind::Flyer, Kind::Spitter] {
            assert_eq!(of(kind, Theme::Desert), None);
        }
        // Une trace tient sur le dessus du sol, meme au fond.
        let beasts = [Beast::Fox, Beast::Wolf, Beast::Small, Beast::Giant];
        assert!(beasts.iter().all(|beast| beast.far() <= 5.0));
    }

    /// Un vrai ennemi marche sur le sable : ses pieds touchent bien le sol.
    #[test]
    fn enemies_stand_on_soft_ground() {
        let level = Level::new(Levels::load().get(4).unwrap());
        let walkers = level
            .enemies
            .iter()
            .filter(|enemy| enemy.kind == Kind::Walker);
        let stands = |enemy: &Enemy| {
            // Pose, comme apres sa premiere image : son sol est sous sa case.
            let cell = (enemy.position.y / TILE).floor() * TILE;
            soft_ground(&level, Vec2::new(enemy.position.x, cell)).is_some()
        };
        assert!(walkers.filter(|enemy| stands(enemy)).count() >= 3);
        // Le Roi Scarabee aussi, dans son arene.
        let king = level.boss.as_ref().unwrap();
        assert!(king.kind == boss::Kind::Scarab && soft_ground(&level, king.feet()).is_some());
    }
}
