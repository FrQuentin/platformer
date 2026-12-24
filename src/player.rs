//! Le heros : apparition, deplacement et animation.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Animated, Art},
    game::{Game, Status},
    gamepad::Pad,
    item::spawn_auras,
    level::{Level, LevelEntity},
    physics::{GRAVITY, MAX_FALL, TILE, Velocity, move_and_collide, overlaps, step},
    settings::{GameKey, Settings},
    sound::Sfx,
    times::LevelTime,
};

pub const RUN_SPEED: f32 = 260.0;
pub const ACCEL: f32 = 1800.0;
pub const JUMP_SPEED: f32 = 680.0;
pub const COYOTE_TIME: f32 = 0.10; // on peut encore sauter juste apres un rebord
pub const JUMP_BUFFER: f32 = 0.12; // saut memorise juste avant d'atterrir
/// Duree sans danger apres une mort, en secondes.
pub const INVINCIBLE_TIME: f32 = 1.5;
pub const PLAYER_SIZE: Vec2 = Vec2::new(22.0, 30.0);

/// Dans l'eau, on nage : chaque appui donne une impulsion.
const SWIM_SPEED: f32 = 190.0;
const SWIM_STROKE: f32 = 270.0;
const SWIM_GRAVITY: f32 = 560.0;
const SWIM_FALL: f32 = 160.0;
/// Sur la glace, on accelere et on freine mal.
const ICE_ACCEL: f32 = 420.0;
const SPRING_SPEED: f32 = 1020.0;
const BELT_SPEED: f32 = 130.0;

#[derive(Component, Default, Clone)]
pub struct Player {
    pub grounded: bool,
    coyote: f32,
    jump_buffer: f32,
    /// Lance par un ressort : relacher le saut ne freine pas.
    launched: bool,
    /// Le second saut des ailes est disponible.
    air_jump: bool,
    /// La plateforme sur laquelle il est.
    riding: Option<usize>,
    /// Temps d'invincibilite restant : les ennemis ne blessent pas.
    pub invincible: f32,
    /// Temps restant de l'etoile.
    pub star: f32,
    pub wings: bool,
    pub bubble: bool,
}

impl Player {
    /// Les ennemis et les pieges (sauf la lave) ne peuvent rien contre lui.
    pub fn is_safe(&self) -> bool {
        self.invincible > 0.0 || self.star > 0.0
    }
}

pub fn spawn_player(commands: &mut Commands, art: &Art, position: Vec2) {
    commands
        .spawn((
            LevelEntity,
            Player::default(),
            Velocity::default(),
            art.hero.sprite(0),
            Anchor(Vec2::new(0.0, -1.0 / TILE)),
            Animated {
                first: 0,
                frames: 1,
                fps: 1.0,
            },
            Transform::from_translation(position.extend(3.0)),
        ))
        .with_children(|player| spawn_auras(player, art));
}

/// Ce que demande le joueur pendant une image.
#[derive(Clone, Copy, Default)]
pub struct Input {
    /// De -1 (gauche) a 1 (droite).
    pub direction: f32,
    pub jump_held: bool,
    pub jump_pressed: bool,
}

/// Ce qui vient de se passer, pour les sons et les blocs.
#[derive(Default)]
pub struct Moved {
    pub jumped: bool,
    pub bounced: bool,
    pub ceiling: Option<IVec2>,
}

/// Toute la physique du heros pour une image. Ne depend que de ses arguments :
/// le jeu et le solveur (solver.rs) ont donc exactement les memes regles.
#[allow(clippy::too_many_arguments)]
pub fn advance(
    player: &mut Player,
    position: &mut Vec2,
    velocity: &mut Vec2,
    input: Input,
    level: &Level,
    touched: &mut [f32],
    time: f32,
    dt: f32,
) -> Moved {
    let mut moved = Moved::default();
    let feet = PLAYER_SIZE.y / 2.0;
    let under = |position: Vec2| {
        let below = position - Vec2::Y * (feet + 2.0);
        level.solid((below / TILE).floor().as_ivec2())
    };
    let floor = if player.grounded {
        under(*position)
    } else {
        '.'
    };

    let speed = if level.water { SWIM_SPEED } else { RUN_SPEED };
    let accel = if floor == 'I' { ICE_ACCEL } else { ACCEL };
    let change = input.direction * speed - velocity.x;
    velocity.x += change.clamp(-accel * dt, accel * dt);

    if player.grounded {
        player.coyote = COYOTE_TIME;
        player.air_jump = true;
    } else {
        player.coyote -= dt;
    }
    if input.jump_pressed {
        player.jump_buffer = JUMP_BUFFER;
    } else {
        player.jump_buffer -= dt;
    }

    let on_ground = player.coyote > 0.0;
    let in_air = input.jump_pressed && player.wings && player.air_jump;
    if player.jump_buffer > 0.0 && (level.water || on_ground || in_air) {
        velocity.y = if level.water { SWIM_STROKE } else { JUMP_SPEED };
        if !on_ground {
            player.air_jump = false;
        }
        player.jump_buffer = 0.0;
        player.coyote = 0.0;
        player.launched = false;
        player.riding = None;
        moved.jumped = true;
    }

    if velocity.y <= 0.0 {
        player.launched = false;
    }
    let (gravity, max_fall) = if level.water {
        (SWIM_GRAVITY, SWIM_FALL)
    } else if velocity.y > 0.0 && !input.jump_held && !player.launched {
        (GRAVITY * 2.2, MAX_FALL) // relacher la touche tot = petit saut
    } else {
        (GRAVITY, MAX_FALL)
    };
    velocity.y = (velocity.y - gravity * level.gravity * dt).max(-max_fall);

    // Ce qui l'emporte : un tapis roulant ou sa plateforme.
    let mut carry = match floor {
        '>' => BELT_SPEED,
        '<' => -BELT_SPEED,
        _ => 0.0,
    };
    if let Some(index) = player.riding {
        let platform = &level.platforms[index];
        let shift = platform.top(time) - platform.top(time - dt);
        carry += shift.x / dt;
        position.y += shift.y;
    }

    let falling = velocity.y <= 0.0;
    let old_feet = position.y - feet;
    let mut motion = Vec2::new(velocity.x + carry, velocity.y);
    let hits = move_and_collide(position, &mut motion, PLAYER_SIZE, level, dt);
    velocity.y = motion.y;
    if hits.wall {
        velocity.x = 0.0;
    }
    player.grounded = hits.ground;
    player.riding = None;
    moved.ceiling = hits.ceiling;

    // Les plateformes n'arretent que les pieds, et seulement en descendant.
    if falling {
        for (index, platform) in level.platforms.iter().enumerate() {
            let top = platform.top(time);
            let old_top = platform.top(time - dt).y.min(top.y);
            let reach = (platform.width + PLAYER_SIZE.x) / 2.0;
            if (position.x - top.x).abs() < reach
                && old_feet >= old_top - 1.0
                && position.y - feet <= top.y
                && platform.present(time, touched[index])
            {
                position.y = top.y + feet;
                velocity.y = 0.0;
                player.grounded = true;
                player.riding = Some(index);
                platform.step_on(time, &mut touched[index]);
            }
        }
    }

    if hits.ground && under(*position) == 'S' {
        velocity.y = SPRING_SPEED;
        player.launched = true;
        player.grounded = false;
        player.coyote = 0.0;
        moved.bounced = true;
    }

    for (entrance, exit) in &level.portals {
        if overlaps(*position, PLAYER_SIZE, *entrance, Vec2::new(12.0, 28.0)) {
            *position = *exit;
            player.riding = None;
        }
    }
    moved
}

#[allow(clippy::too_many_arguments)]
pub fn player_movement(
    mut commands: Commands,
    time: Res<Time>,
    level_time: Res<LevelTime>,
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    pad: Res<Pad>,
    mut game: ResMut<Game>,
    mut level: ResMut<Level>,
    player: Single<(&mut Transform, &mut Velocity, &mut Player)>,
    mut sprites: Query<&mut Sprite>,
    mut sfx: MessageWriter<Sfx>,
) {
    if game.status != Status::Playing {
        return;
    }
    let dt = step(&time);
    if dt == 0.0 {
        return;
    }
    let (mut transform, mut velocity, mut player) = player.into_inner();

    player.invincible = (player.invincible - dt).max(0.0);
    player.star = (player.star - dt).max(0.0);

    // Les touches choisies dans les reglages.
    let left = keys.any_pressed(settings.keys(GameKey::Left));
    let right = keys.any_pressed(settings.keys(GameKey::Right));
    let input = Input {
        // Clavier et manette marchent en meme temps.
        direction: ((right as i32 - left as i32) as f32 + pad.direction).clamp(-1.0, 1.0),
        jump_held: keys.any_pressed(settings.keys(GameKey::Jump)) || pad.jump_held,
        jump_pressed: keys.any_just_pressed(settings.keys(GameKey::Jump)) || pad.jump_pressed,
    };

    let mut position = transform.translation.truncate();
    let mut touched = std::mem::take(&mut level.touched);
    let moved = advance(
        &mut player,
        &mut position,
        &mut velocity.0,
        input,
        &level,
        &mut touched,
        level_time.seconds(),
        dt,
    );
    level.touched = touched;
    transform.translation.x = position.x;
    transform.translation.y = position.y;

    if moved.jumped || moved.bounced {
        sfx.write(Sfx::Jump);
    }
    // Coup de tete dans un bloc "?"
    if let Some(cell) = moved.ceiling
        && level.open_block(cell)
    {
        game.coins += 1;
        sfx.write(Sfx::Coin);
        if let Some(&block) = level.blocks.get(&cell) {
            if let Ok(mut sprite) = sprites.get_mut(block)
                && let Some(atlas) = &mut sprite.texture_atlas
            {
                atlas.index = 5;
            }
            commands.entity(block).remove::<Animated>();
        }
    }
}

/// Choisit l'animation du heros selon ce qu'il fait.
pub fn animate_player(
    time: Res<Time>,
    game: Res<Game>,
    player: Single<(&Player, &Velocity, &mut Animated, &mut Sprite)>,
) {
    let (player, velocity, mut animation, mut sprite) = player.into_inner();
    let playing = game.status == Status::Playing;

    if playing && velocity.0.x.abs() > 1.0 {
        sprite.flip_x = velocity.0.x < 0.0;
    }

    // Clignote tant qu'il est invincible.
    let faded = player.invincible % 0.2 > 0.1;
    // L'etoile le fait changer de couleur, puis clignoter vers la fin.
    let shining = player.star > 1.5 || player.star % 0.2 > 0.1;
    let color = if shining {
        Color::hsl(time.elapsed_secs() * 500.0 % 360.0, 1.0, 0.7)
    } else {
        Color::WHITE
    };
    sprite.color = color.with_alpha(if faded { 0.3 } else { 1.0 });

    let (first, frames, fps) = if playing && !player.grounded {
        (6, 1, 1.0) // saut
    } else if playing && velocity.0.x.abs() > 10.0 {
        (2, 4, 12.0) // course
    } else if time.elapsed_secs() % 3.0 < 0.15 {
        (1, 1, 1.0) // clignement des yeux
    } else {
        (0, 1, 1.0) // repos
    };
    animation.first = first;
    animation.frames = frames;
    animation.fps = fps;
}
