//! La peur des ennemis. Kitsu en bat plusieurs d'affilee : ceux qui le voient
//! reculent, ou tremblent sur place quand ils ne peuvent pas. Leur courage
//! revient des que la serie s'arrete. Leurs mouvements sont dans enemy.rs.

use bevy::prelude::*;

use crate::{
    achievements::Feat,
    bits::{Bit, Toss, throw},
    enemy::Enemy,
    game::{Game, Status},
    level::Level,
    physics::{TILE, step},
    player::Player,
};

/// A partir de combien d'ennemis battus, et le temps pour trouver le suivant.
const SCARY: u32 = 2;
const WINDOW: f32 = 4.0;
/// Ils ont peur a cette distance, s'ils le voient.
const REACH: Vec2 = Vec2::new(8.0 * TILE, 4.0 * TILE);
/// Le temps entre deux gouttes de sueur.
const DRIP: f32 = 0.7;

/// Sa serie : les ennemis battus coup sur coup. Contrairement a celle des
/// pieces (voir `Player::stomp`), retoucher le sol ne l'arrete pas.
#[derive(Component, Default)]
pub struct Streak {
    count: u32,
    left: f32,
}

impl Streak {
    /// Elle est assez longue pour faire peur, et la musique s'emballe (voir
    /// tension.rs).
    pub fn is_on(&self) -> bool {
        self.count >= SCARY
    }

    /// `beaten` : ceux qu'il vient de battre. Le temps qu'ils auront peur.
    fn advance(&mut self, beaten: u32, dt: f32) -> Option<f32> {
        self.left -= dt;
        if self.left <= 0.0 {
            *self = Self::default();
        }
        if beaten > 0 {
            self.count += beaten;
            self.left = WINDOW;
        }
        self.is_on().then_some(self.left)
    }
}

pub fn spread_fear(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    level: Res<Level>,
    mut feats: MessageReader<Feat>,
    hero: Single<(&Transform, &Player, &mut Streak)>,
    mut enemies: Query<&mut Enemy>,
) {
    let (place, player, mut streak) = hero.into_inner();
    let foes = feats.read().filter(|feat| matches!(feat, Feat::Enemy));
    let beaten = foes.count() as u32;
    // Il vient de perdre : il ne fait plus peur a personne.
    if player.death.is_some() || game.status != Status::Playing {
        *streak = Streak::default();
        return;
    }
    let dt = step(&time);
    let scary = streak.advance(beaten, dt);
    let hero = place.translation.truncate();
    for mut enemy in &mut enemies {
        let gap = (hero - enemy.position).abs();
        let near = gap.x < REACH.x && gap.y < REACH.y;
        let mut drips = enemy.is_afraid() && (enemy.fear / DRIP) % 1.0 < dt / DRIP;
        if let Some(left) = scary
            && near
            && enemy.can_fear()
            && enemy.notices(hero, &level)
        {
            drips |= !enemy.is_afraid();
            enemy.fear = left;
        }
        if drips {
            sweat(&mut commands, &enemy);
        }
    }
}

/// Une goutte, qui part derriere sa tete.
fn sweat(commands: &mut Commands, enemy: &Enemy) {
    let back = if enemy.faces_left() { 1.0 } else { -1.0 };
    let half = enemy.size() / 2.0;
    let place = enemy.position + Vec2::new(back * half.x * 0.6, half.y + 8.0);
    let toss = Toss {
        velocity: Vec2::new(back * 40.0, 70.0),
        gravity: 260.0,
        life: 0.55,
    };
    throw(commands, place, Bit::Sweat, Color::WHITE, toss);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        enemy::Kind,
        level::{LevelFile, Levels},
    };

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn only_a_streak_is_scary() {
        let mut streak = Streak::default();
        assert_eq!(streak.advance(1, DT), None);
        assert_eq!((0..60).find_map(|_| streak.advance(0, DT)), None);
        assert_eq!(streak.advance(1, DT), Some(WINDOW));
        // Elle finit seule, et tout est a refaire.
        assert!((0..60 * 5).any(|_| streak.advance(0, DT).is_none()));
        assert_eq!(streak.advance(1, DT), None);
        // Trop lent : ce n'est pas une serie.
        (0..60 * 5).for_each(|_| _ = streak.advance(0, DT));
        assert_eq!(streak.advance(1, DT), None);
        // Deux d'un coup en font une.
        assert_eq!(Streak::default().advance(2, DT), Some(WINDOW));
    }

    /// Un sol de 60 cases, et un ennemi colonne 20.
    fn meadow(symbol: char) -> (Level, Enemy) {
        let mut file = LevelFile::blank("Essai".into());
        file.paint(IVec2::new(20, 2), symbol).unwrap();
        let level = Level::new(&file);
        let mut enemy = level.enemies[0].clone();
        // Il se pose.
        let far = enemy.position + Vec2::X * 15.0 * TILE;
        (0..20).for_each(|_| enemy.act(far, &level, DT));
        (level, enemy)
    }

    #[test]
    fn they_step_back_or_stay_put() {
        for (symbol, moves) in [
            ('E', true),
            ('H', true),
            ('K', true),
            ('p', true),
            ('N', false),
            ('k', false),
            ('-', false),
        ] {
            for side in [-1.0, 1.0] {
                let (level, mut enemy) = meadow(symbol);
                let start = enemy.position;
                let hero = start + Vec2::X * side * 3.0 * TILE;
                assert!(enemy.can_fear(), "{symbol}");
                enemy.fear = 1.0;
                for _ in 0..50 {
                    enemy.act(hero, &level, DT);
                    assert!(!enemy.is_charging() || symbol == 'N', "{symbol}");
                    assert!(enemy.seed.is_none(), "{symbol}");
                }
                assert_eq!(enemy.faces_left(), side < 0.0, "{symbol} le regarde");
                let away = (start.x - enemy.position.x) * side;
                assert_eq!(away > 10.0, moves, "{symbol} : {away}");
                assert!(away > -0.1, "{symbol} : {away}");
                // Son courage revient.
                (0..20).for_each(|_| enemy.act(hero, &level, DT));
                assert!(!enemy.is_afraid());
            }
        }
    }

    #[test]
    fn the_tough_ones_are_not_afraid() {
        for kind in [Kind::Rover, Kind::Golem, Kind::Shark, Kind::Bat] {
            assert!(!Enemy::new(kind, Vec2::ZERO).can_fear(), "{kind:?}");
        }
        let mut turtle = Enemy::new(Kind::Turtle, Vec2::ZERO);
        turtle.drop_shell();
        assert!(!turtle.can_fear());
    }

    /// Dans tous les niveaux : ils ne reculent ni dans un trou, ni dans un mur.
    #[test]
    fn fear_never_pushes_them_into_a_hole() {
        let levels = Levels::load();
        for (number, name) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            for start in &level.enemies {
                for side in [-3.0, 3.0] {
                    let mut enemy = start.clone();
                    for _ in 0..60 * 12 {
                        if enemy.can_fear() {
                            enemy.fear = 1.0;
                        }
                        let hero = enemy.position + Vec2::X * side * TILE;
                        enemy.act(hero, &level, DT);
                        let bottom = TILE.min(start.position.y - TILE);
                        let what = format!("{name} : {:?} en {}", start.kind, start.position);
                        assert!(enemy.position.y > bottom, "{what} tombe");
                    }
                }
            }
        }
    }

    /// Avec le vrai systeme : le deuxieme ennemi battu effraie le troisieme.
    #[test]
    fn beating_two_scares_the_next() {
        let (level, enemy) = meadow('E');
        let hero = enemy.position - Vec2::X * 4.0 * TILE;
        let mut app = App::new();
        app.insert_resource(level)
            .init_resource::<Time>()
            .init_resource::<Game>()
            .add_message::<Feat>()
            .add_systems(Update, spread_fear);
        let place = Transform::from_translation(hero.extend(0.0));
        let hero = app.world_mut().spawn((Player::default(), place)).id();
        let foe = app.world_mut().spawn(enemy).id();
        let mut beat = || {
            app.world_mut().write_message(Feat::Enemy);
            app.update();
            app.world().get::<Enemy>(foe).unwrap().is_afraid()
        };
        assert_eq!([beat(), beat()], [false, true]);
        assert_eq!(app.world().get::<Streak>(hero).unwrap().count, 2);
    }
}
