//! Kitsu caresse son compagnon : la touche du bas, a l'arret, juste a cote de
//! lui. Le petit s'approche et ferme les yeux, et un coeur s'envole. Le loup, trop
//! grand, se frotte a lui du museau. Bouger ou sauter y met fin : ca ne gene
//! jamais.

use bevy::prelude::*;

use crate::{
    bits::{Bit, Toss, throw},
    gamepad::Pad,
    level::Level,
    pet::Pet,
    physics::{Velocity, step},
    player::Player,
    second::Second,
    settings::{GameKey, Settings},
    sound::Sfx,
};

/// Le temps d'une caresse, et quand le coeur s'envole.
const LENGTH: f32 = 1.8;
const HEART: f32 = 0.6;
/// Plus vite que ca, il ne s'arrete pas pour lui.
const SLOW: f32 = 30.0;
/// Du milieu de Kitsu a celui de son compagnon : a portee de main, ou de museau.
const REACH: f32 = 28.0;
const WOLF_REACH: f32 = 78.0;

/// Sa caresse en cours.
#[derive(Component, Default)]
pub struct Cuddle {
    /// Temps restant.
    left: f32,
    /// Rien ne l'occupait a l'image d'avant : la touche qui pose une caisse ne
    /// lance pas aussi une caresse.
    ready: bool,
}

impl Cuddle {
    pub fn is_on(&self) -> bool {
        self.left > 0.0
    }

    /// Ou le compagnon vient se mettre.
    pub fn gap(&self, player: &Player) -> Option<f32> {
        let reach = if player.looks_wolf() {
            WOLF_REACH
        } else {
            REACH
        };
        self.is_on().then_some(reach)
    }

    /// `asked` : il vient d'appuyer vers le bas, a cote de lui. `free` : rien
    /// d'autre ne l'occupe. Vrai quand le coeur s'envole.
    fn advance(&mut self, asked: bool, free: bool, dt: f32) -> bool {
        let ready = std::mem::replace(&mut self.ready, free);
        if !free {
            self.left = 0.0;
        } else if self.is_on() {
            let heart = LENGTH - HEART;
            let before = self.left;
            self.left -= dt;
            return before > heart && self.left <= heart;
        } else if asked && ready {
            self.left = LENGTH;
        }
        false
    }
}

/// Rien d'autre a faire : pose a plat, arrete, et les mains libres.
fn is_free(player: &Player, speed: f32, level: &Level) -> bool {
    player.grounded
        && speed.abs() < SLOW
        && player.downhill == 0.0
        && !level.water
        && !(player.mount || player.carries || player.busy || player.gliding)
        && !player.is_dashing()
        && player.lifts.is_none()
        && player.pound.is_none()
        && player.bite.is_none()
        && player.trip.is_none()
        && player.death.is_none()
        && player.finale.is_none()
        && player.morph.is_none()
        && player.boost.is_none()
}

#[allow(clippy::too_many_arguments)]
pub fn cuddle(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    pad: Res<Pad>,
    hero: Option<Single<(&Transform, &Velocity, &mut Player, &mut Cuddle), Without<Second>>>,
    pets: Query<(&Pet, &Transform), Without<Player>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let (Some(hero), Ok((pet, place))) = (hero, pets.single()) else {
        return;
    };
    let (transform, velocity, mut player, mut cuddle) = hero.into_inner();
    let low = keys.any_just_pressed(settings.keys(GameKey::Pound));
    let asked =
        (low || pad.pound_pressed || pad.down) && pet.is_beside(transform.translation.truncate());
    let free = is_free(&player, velocity.0.x, &level);
    if cuddle.advance(asked, free, step(&time)) {
        let toss = Toss {
            velocity: Vec2::Y * 34.0,
            gravity: 0.0,
            life: 1.2,
        };
        let above = place.translation.truncate() + Vec2::Y * 26.0;
        throw(&mut commands, above, Bit::Heart, Color::WHITE, toss);
        sfx.write(Sfx::Cuddle);
    }
    if cuddle.is_on() {
        player.facing_left = place.translation.x < transform.translation.x;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        enemy::{Enemy, Kind},
        game::Game,
        level::Levels,
        physics::TILE,
        second::take_orders,
        shell::{grab_shell, hold_shell},
    };

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn one_cuddle_gives_one_heart() {
        let mut cuddle = Cuddle::default();
        assert!(!cuddle.advance(false, true, DT) && !cuddle.is_on());
        cuddle.advance(true, true, DT);
        // Insister ne le fait pas recommencer.
        let hearts = (0..200).filter(|&i| cuddle.advance(i < 60, true, DT));
        assert_eq!(hearts.count(), 1);
        assert!(!cuddle.is_on());
    }

    #[test]
    fn moving_stops_it_at_once() {
        let level = Level::new(Levels::load().get(1).unwrap());
        let mut player = Player::default();
        player.grounded = true;
        assert!(is_free(&player, 0.0, &level) && !is_free(&player, 200.0, &level));
        player.carries = true;
        assert!(!is_free(&player, 0.0, &level));
        player.carries = false;
        player.grounded = false;
        assert!(!is_free(&player, 0.0, &level));
        let mut cuddle = Cuddle::default();
        cuddle.advance(false, true, DT);
        cuddle.advance(true, true, DT);
        assert!(cuddle.is_on());
        assert!(!cuddle.advance(false, false, DT) && !cuddle.is_on());
    }

    #[test]
    fn putting_a_box_down_is_not_a_cuddle() {
        let mut cuddle = Cuddle::default();
        cuddle.advance(false, false, DT); // il la porte
        cuddle.advance(true, true, DT); // il vient de la poser
        assert!(!cuddle.is_on());
        cuddle.advance(true, true, DT); // il appuie encore une fois
        assert!(cuddle.is_on());
    }

    /// Avec les vrais systemes, au clavier puis a la manette : il ramasse la
    /// carapace, la lance, et seulement ensuite caresse son compagnon.
    #[test]
    fn a_shell_comes_before_a_cuddle() {
        for with_pad in [false, true] {
            let level = Level::new(Levels::load().get(1).unwrap());
            let hero = level.spawn;
            let pet = Pet::resting(0, hero, &level);
            assert!(pet.is_beside(hero));
            let mut shell = Enemy::new(Kind::Turtle, hero + Vec2::X * 1.5 * TILE);
            shell.drop_shell();
            let mut player = Player::default();
            player.grounded = true;

            let mut app = App::new();
            app.insert_resource(level)
                .init_resource::<Time>()
                .init_resource::<Game>()
                .init_resource::<Pad>()
                .init_resource::<Settings>()
                .init_resource::<ButtonInput<KeyCode>>()
                .add_message::<Sfx>()
                .add_systems(
                    Update,
                    (take_orders, grab_shell, hold_shell, cuddle).chain(),
                );
            let place = Transform::from_translation(hero.extend(0.0));
            let hero = app.world_mut().spawn((player, place, Velocity(Vec2::ZERO)));
            let hero = hero.id();
            app.world_mut().spawn((pet, place));
            app.world_mut().spawn((shell, place));

            // Une pression, puis la touche relachee. Il porte, il caresse ?
            let mut press = || {
                for down in [true, false] {
                    let world = app.world_mut();
                    if with_pad {
                        world.resource_mut::<Pad>().pound_pressed = down;
                    } else {
                        let key = world.resource::<Settings>().keys(GameKey::Pound)[0];
                        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
                        keys.clear();
                        if down {
                            keys.press(key);
                        } else {
                            keys.release(key);
                        }
                    }
                    app.update();
                }
                let hero = app.world().entity(hero);
                let carries = hero.get::<Player>().unwrap().carries;
                (carries, hero.get::<Cuddle>().unwrap().is_on())
            };
            assert_eq!(press(), (true, false), "il la ramasse");
            assert_eq!(press(), (false, false), "il la lance");
            assert_eq!(press(), (false, true), "il le caresse");
        }
    }

    /// Le stick vers le bas ne ramasse rien : devant une carapace, il caresse
    /// son compagnon, et la carapace reste la pour la touche. Les pattes pleines,
    /// il ne fait rien.
    #[test]
    fn the_stick_cuddles_even_beside_a_shell() {
        let level = Level::new(Levels::load().get(1).unwrap());
        let spot = level.spawn;
        let pet = Pet::resting(0, spot, &level);
        let mut shell = Enemy::new(Kind::Turtle, spot + Vec2::X * 1.5 * TILE);
        shell.drop_shell();
        let mut player = Player::default();
        player.grounded = true;

        let mut app = App::new();
        app.insert_resource(level)
            .init_resource::<Time>()
            .init_resource::<Game>()
            .init_resource::<Pad>()
            .init_resource::<Settings>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_message::<Sfx>()
            .add_systems(
                Update,
                (take_orders, grab_shell, hold_shell, cuddle).chain(),
            );
        let place = Transform::from_translation(spot.extend(0.0));
        let hero = app.world_mut().spawn((player, place, Velocity(Vec2::ZERO)));
        let hero = hero.id();
        app.world_mut().spawn((pet, place));
        app.world_mut().spawn((shell, place));
        app.update(); // rien ne l'occupe

        // Il est devant la carapace, il porte, il caresse ?
        let mut push = |stick: bool, button: bool| {
            let mut pad = app.world_mut().resource_mut::<Pad>();
            (pad.down, pad.pound_pressed) = (stick, button);
            app.update();
            let mut pad = app.world_mut().resource_mut::<Pad>();
            (pad.down, pad.pound_pressed) = (false, false);
            app.update();
            let hero = app.world().entity(hero);
            let player = hero.get::<Player>().unwrap();
            let cuddles = hero.get::<Cuddle>().unwrap().is_on();
            (player.near_shell, player.carries, cuddles)
        };
        assert_eq!(push(true, false), (true, false, true), "il le caresse");
        assert_eq!(push(false, true), (false, true, false), "il la ramasse");
        assert_eq!(push(true, false), (false, true, false), "il la garde");
    }
}
