//! Le heros : apparition, deplacement et animation.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    access::{Notice, What},
    achievements::Feat,
    art::{Animated, Art, LOOP, block},
    boost::{Boost, spawn_shows},
    breath::Lungs,
    camera::{SHAKE_TIME, Shake},
    cuddle::Cuddle,
    current,
    dirt::Dirt,
    fear::Streak,
    finish::Finale,
    flurry::Flurry,
    game::{Game, Status},
    gamepad::Pad,
    gaze::Watch,
    geyser::{FLIGHT, LIFT},
    gift::{self, spawn_gift},
    hazard::{Kind, Spring},
    hero::{self, Acting, Death, spawn_effect},
    hum::Hum,
    item::Item,
    item::spawn_auras,
    level::{Level, LevelEntity, SEA_LEVEL, Theme, brick_sprite},
    note,
    particles::{puff, sparkle},
    physics::{
        GRAVITY, MAX_FALL, TILE, Velocity, corner_shift, is_stuck, move_and_collide, overlaps, step,
    },
    pipe::{self, Trip},
    power::spawn_glows,
    prints::Walk,
    pulley::Strain,
    rope::Swing,
    settings::{GameKey, Settings},
    shop::Dressed,
    smash::{Bump, Knocked, raise_dust, shatter},
    sound::Sfx,
    times::LevelTime,
    tnt,
    water::{blow_bubbles, splash},
    winded::Winded,
    wolf::{self, Bite, Morph, spawn_moon},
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
pub const SWIM_SPEED: f32 = 190.0;
const SWIM_STROKE: f32 = 270.0;
const SWIM_GRAVITY: f32 = 560.0;
const SWIM_FALL: f32 = 160.0;
/// Pour sortir de la mer : assez pour la plage, pas pour une falaise.
const SURFACE_JUMP: f32 = 500.0;
const SURFACE: f32 = 20.0;
/// En dessous de cette vitesse, on entre dans l'eau sans eclabousser.
const PLUNGE: f32 = 250.0;
/// Sur la glace, on accelere et on freine mal.
const ICE_ACCEL: f32 = 420.0;
pub const SPRING_SPEED: f32 = 1020.0;
pub const BELT_SPEED: f32 = 130.0;

/// L'attaque vers le bas : un tour sur lui-meme, puis il fonce.
pub const POUND_SPIN: f32 = 0.16;
/// Le salto du double saut, avec les ailes.
pub const FLIP_TIME: f32 = 0.5;
const POUND_SPEED: f32 = 880.0;
/// Juste apres l'impact, les ennemis touches sont encore assommes.
const POUND_IMPACT: f32 = 0.1;

/// Sur les fesses dans une pente : l'elan, la vitesse gagnee et perdue par
/// seconde, et celle ou il se releve.
const GLIDE_START: f32 = 160.0;
const GLIDE_ACCEL: f32 = 800.0;
const GLIDE_BRAKE: f32 = 420.0;
const GLIDE_SPEED: f32 = 440.0;
const GLIDE_END: f32 = 110.0;

/// Contre un mur, il glisse lentement...
const SLIDE_FALL: f32 = 110.0;
/// ... et sauter l'en ecarte a cette vitesse, sans controle un court instant.
const WALL_PUSH: f32 = 290.0;
const WALL_LOCK: f32 = 0.14;

/// Le dash : trois cases en ligne droite, sans tomber.
/// Le rebond sur un ennemi : bien plus haut s'il garde la touche de saut.
pub const STOMP_BOUNCE: f32 = 430.0;
const HIGH_BOUNCE: f32 = 620.0;
/// Il peut encore appuyer juste apres l'impact.
const REBOUND: f32 = 0.12;

const DASH_SPEED: f32 = 620.0;
const DASH_TIME: f32 = 0.16;
/// Charges de dash : au depart d'un niveau (et au moins apres une mort), au plus.
pub const START_DASHES: u32 = 1;
pub const MAX_DASHES: u32 = 3;
/// Temps entre la fin d'un dash et le suivant.
const DASH_REST: f32 = 0.35;

/// D'un bloc de note : s'il saute en retombant dessus, ou juste apres.
const NOTE_JUMP: f32 = 880.0;
const NOTE_TIME: f32 = 0.15;

/// Sur le tanuki, en gardant la touche de saut, il plane ; et de son dos, il
/// saute un peu plus haut que du sol.
const FLOAT_FALL: f32 = 95.0;
const HOP_OFF: f32 = 720.0;

/// Un nuage : jusqu'ou on s'y enfonce avant de passer a travers, et a quelle
/// vitesse. En courant, on s'enfonce bien moins vite.
const CLOUD_DEPTH: f32 = 24.0;
const CLOUD_SINK: f32 = 15.0;

/// De la corde, il saute un peu moins haut ; plus s'il remontait.
const ROPE_JUMP: f32 = 490.0;
const ROPE_LIFT: f32 = 0.3;

/// Un mur : son cote (-1 gauche, 1 droite) et sa colonne.
#[derive(Clone, Copy, PartialEq)]
struct Wall {
    side: i32,
    column: i32,
}

/// Le mur que touche le heros, d'abord du cote ou il pousse. Il faut qu'il
/// soit aussi haut que lui : pas de prise sur le bord d'une plateforme.
fn wall_beside(position: Vec2, direction: f32, level: &Level) -> Option<Wall> {
    let first = if direction < 0.0 { -1 } else { 1 };
    [first, -first].into_iter().find_map(|side| {
        let x = position.x + side as f32 * (PLAYER_SIZE.x / 2.0 + 3.0);
        let cell = |y: f32| (Vec2::new(x, position.y + y) / TILE).floor().as_ivec2();
        let solid = [-12.0, 12.0].iter().all(|&y| level.solid(cell(y)) != '.');
        solid.then_some(Wall {
            side,
            column: cell(0.0).x,
        })
    })
}

#[derive(Component, Clone)]
#[require(Walk, Lungs, Watch, Dirt, Cuddle, Flurry, Winded, Hum, Streak)]
pub struct Player {
    pub grounded: bool,
    coyote: f32,
    jump_buffer: f32,
    /// Ce qui multiplie ces deux delais (voir l'onglet Aides).
    grace: f32,
    /// La course automatique : de quel cote, et la direction tenue avant.
    cruise: f32,
    steer: f32,
    /// Il vient de retomber sur un bloc de note : le temps pour en profiter.
    note: f32,
    /// Lance par un ressort : relacher le saut ne freine pas.
    pub launched: bool,
    /// Garde-t-il la touche de saut ?
    jump_held: bool,
    /// Le temps qu'il lui reste pour changer son rebond en grand saut.
    rebound: f32,
    /// L'instant de son dernier envol sur un geyser.
    pub flown: f32,
    /// Ecrase contre un mur par l'ecran qui avance (voir scroll.rs).
    pub crushed: bool,
    /// Le second saut des ailes est disponible.
    air_jump: bool,
    /// Charges de dash restantes : les flammes en redonnent.
    pub dashes: u32,
    /// Temps restant du dash en cours.
    pub dash: f32,
    /// Temps avant de pouvoir recommencer.
    dash_wait: f32,
    /// Un seul dash en l'air : il faut retoucher le sol.
    air_dash: bool,
    /// Il regarde (et part) vers la gauche.
    pub facing_left: bool,
    /// Il glisse contre un mur.
    pub sliding: bool,
    /// Il glisse sur une pente, et renverse les ennemis.
    pub gliding: bool,
    /// Les ennemis renverses dans cette glissade.
    combo: u32,
    /// Les ennemis ecrases depuis qu'il a quitte le sol.
    chain: u32,
    /// Le cote ou descend la pente sous ses pieds : -1, 1, ou 0 sur du plat.
    pub downhill: f32,
    /// Le dernier mur touche, et le temps pour encore sauter dessus.
    wall: Option<Wall>,
    wall_coyote: f32,
    /// Le mur du dernier saut : il faut en changer, ou retoucher le sol.
    used_wall: Option<Wall>,
    /// Sorti de l'eau sans avoir touche le sol : il glisse contre les murs.
    wet: bool,
    /// Temps restant sans controle apres un saut contre un mur.
    wall_lock: f32,
    /// Attaque vers le bas en cours : depuis combien de temps.
    pub pound: Option<f32>,
    impact: f32,
    /// La derniere corde ou il s'est balance.
    pub swing: Option<Swing>,
    /// Le courant qui l'emporte (voir current.rs).
    pub drift: Vec2,
    /// Lance par elle : il garde son elan jusqu'au sol.
    flung: bool,
    /// Faux pour verifier que les niveaux sont faisables sans (solver.rs).
    pub wall_jumps: bool,
    /// La plateforme sur laquelle il est.
    pub riding: Option<usize>,
    /// De combien il est enfonce dans un nuage.
    pub sunk: f32,
    /// Temps d'invincibilite restant : les ennemis ne blessent pas.
    pub invincible: f32,
    /// Temps restant de l'etoile.
    pub star: f32,
    pub wings: bool,
    /// Son salto en cours. Il ne change rien a ses mouvements.
    pub flip: Option<Flip>,
    pub bubble: bool,
    /// Feux de renard qu'il peut encore lancer (voir power.rs).
    pub shots: u32,
    /// Temps restant de la ronde de flammes.
    pub ring: f32,
    /// Il vient de prendre l'eclair.
    pub thunder: bool,
    /// La pleine lune l'a change en loup (voir wolf.rs).
    pub wolf: bool,
    pub morph: Option<Morph>,
    /// Il vient de prendre un pouvoir (voir boost.rs).
    pub boost: Option<Boost>,
    /// Loup lance a pleine vitesse : il renverse ennemis et briques.
    pub rampage: bool,
    /// Il est en train de gober un monstre.
    pub bite: Option<Bite>,
    /// Il porte une carapace, ou il y en a une a ramasser pres de lui ; et sa
    /// touche vient de servir a ca (voir shell.rs).
    pub carries: bool,
    pub near_shell: bool,
    /// Dans les deux cas, ce n'est pas une carapace mais une bombe (voir bomb.rs).
    pub bomb: bool,
    pub busy: bool,
    /// La caisse qu'il porte, et celle sur laquelle il est (voir boxes.rs).
    pub lifts: Option<usize>,
    pub stands: Option<usize>,
    /// Il est sur le dos du tanuki, qui gonfle son ventre (voir tanuki.rs).
    pub mount: bool,
    pub floating: bool,
    /// Il passe dans un tuyau secret, ou par une porte (voir pipe.rs).
    pub trip: Option<Trip>,
    /// Il vient d'etre touche (voir hero.rs).
    pub death: Option<Death>,
    /// Il a touche le drapeau (voir finish.rs).
    pub finale: Option<Finale>,
}

/// Un salto : depuis quand, et vers ou il tourne (-1 ou 1).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Flip {
    pub age: f32,
    pub side: f32,
}

impl Flip {
    pub fn part(self) -> f32 {
        (self.age / FLIP_TIME).clamp(0.0, 1.0)
    }
}

impl Default for Player {
    fn default() -> Self {
        Self {
            grounded: false,
            coyote: 0.0,
            jump_buffer: 0.0,
            grace: 1.0,
            cruise: 0.0,
            steer: 0.0,
            note: 0.0,
            launched: false,
            jump_held: false,
            rebound: 0.0,
            flown: f32::NEG_INFINITY,
            crushed: false,
            air_jump: false,
            dashes: START_DASHES,
            dash: 0.0,
            dash_wait: 0.0,
            air_dash: false,
            facing_left: false,
            sliding: false,
            gliding: false,
            combo: 0,
            chain: 0,
            downhill: 0.0,
            wall: None,
            wall_coyote: 0.0,
            used_wall: None,
            wet: false,
            wall_lock: 0.0,
            pound: None,
            impact: 0.0,
            swing: None,
            drift: Vec2::ZERO,
            flung: false,
            wall_jumps: true,
            riding: None,
            sunk: 0.0,
            invincible: 0.0,
            star: 0.0,
            wings: false,
            flip: None,
            bubble: false,
            shots: 0,
            ring: 0.0,
            thunder: false,
            wolf: false,
            morph: None,
            boost: None,
            rampage: false,
            bite: None,
            carries: false,
            near_shell: false,
            bomb: false,
            busy: false,
            lifts: None,
            stands: None,
            mount: false,
            floating: false,
            trip: None,
            death: None,
            finale: None,
        }
    }
}

impl Player {
    /// Un saut demande pendant que le jeu etait fige.
    pub fn remember_jump(&mut self) {
        self.jump_buffer = JUMP_BUFFER * self.grace;
    }

    /// Le salto avance, et s'arrete des qu'il fait autre chose que voler.
    fn turn_over(&mut self, water: bool, dt: f32) {
        let busy = self.grounded
            || water
            || self.mount
            || self.sliding
            || self.carries
            || self.lifts.is_some()
            || self.trip.is_some()
            || self.pound.is_some()
            || self.is_dashing()
            || self.is_hanging();
        self.flip = self
            .flip
            .map(|flip| Flip {
                age: flip.age + dt,
                ..flip
            })
            .filter(|flip| !busy && flip.age < FLIP_TIME);
    }

    /// Un appui le fait courir, un autre l'arrete ; de l'autre cote, il se
    /// retourne.
    fn cruise(&mut self, wanted: f32) -> f32 {
        let side = if wanted.abs() > 0.3 {
            wanted.signum()
        } else {
            0.0
        };
        // A une corde, il se balance comme d'habitude.
        if self.is_hanging() {
            self.steer = side;
            return wanted;
        }
        if side != 0.0 && side != self.steer {
            self.cruise = if self.cruise == side { 0.0 } else { side };
        }
        self.steer = side;
        self.cruise
    }

    /// Les aides choisies dans les reglages.
    fn assist(&mut self, settings: &Settings, input: &mut Input, rise: f32) {
        self.grace = if settings.gentle { 2.0 } else { 1.0 };
        if settings.auto_run {
            input.direction = self.cruise(input.direction);
        } else {
            (self.cruise, self.steer) = (0.0, 0.0);
        }
        if settings.full_jump {
            input.jump_held |= rise > 0.0 || self.jump_buffer > 0.0;
        }
    }

    /// Les ennemis et les pieges ne peuvent rien contre lui. Mais seule l'etoile
    /// protege de la lave (voir game.rs).
    pub fn is_safe(&self) -> bool {
        self.invincible > 0.0 || self.star > 0.0 || self.trip.is_some()
    }

    /// Toutes les charges, et de quoi repartir meme en l'air (voir debug.rs).
    pub fn refill_dashes(&mut self) {
        (self.dashes, self.air_dash) = (MAX_DASHES, true);
    }

    /// Il vole dans le menu de debug : ni sol, ni mur, ni attaque.
    pub fn float(&mut self) {
        (self.grounded, self.sliding, self.gliding) = (false, false, false);
        (self.dash, self.pound, self.riding) = (0.0, None, None);
        (self.crushed, self.launched) = (false, false);
        self.trip = None;
        self.let_go();
    }

    /// Il se balance a une corde (voir rope.rs).
    pub fn is_hanging(&self) -> bool {
        self.death.is_none() && self.swing.is_some_and(|swing| swing.held)
    }

    fn let_go(&mut self) {
        if let Some(swing) = &mut self.swing {
            swing.held = false;
        }
    }

    /// Sa vitesse apres avoir ecrase un ennemi. Sans la touche de saut, il fait
    /// quand meme tout le petit rebond.
    pub fn bounce(&mut self) -> f32 {
        self.launched = !self.jump_held;
        self.rebound = if self.jump_held { 0.0 } else { REBOUND };
        self.jump_buffer = 0.0;
        if self.jump_held {
            HIGH_BOUNCE
        } else {
            STOMP_BOUNCE
        }
    }

    /// Il s'assoit sur le tanuki : ce qu'il faisait s'arrete.
    pub fn climb_on(&mut self) {
        self.mount = true;
        (self.dash, self.pound, self.impact) = (0.0, None, 0.0);
        (self.gliding, self.launched) = (false, false);
    }

    /// Il descend du tanuki : un petit bond au sol, un grand saut en l'air.
    pub fn hop_off(&mut self) -> f32 {
        let speed = if self.grounded { 300.0 } else { HOP_OFF };
        (self.mount, self.floating, self.launched) = (false, false, true);
        (self.dash, self.pound, self.gliding) = (0.0, None, false);
        (self.coyote, self.jump_buffer) = (0.0, 0.0);
        self.riding = None;
        speed
    }

    /// Il fonce : les ennemis qu'il touche sont assommes.
    pub fn is_dashing(&self) -> bool {
        self.dash > 0.0
    }

    /// Il s'ecrase vers le bas : meme effet sur les ennemis.
    pub fn is_pounding(&self) -> bool {
        self.pound.is_some() || self.impact > 0.0
    }

    /// Il assomme tout ce qu'il touche.
    pub fn is_charging(&self) -> bool {
        let runs_over = self.gliding || self.rampage;
        self.star > 0.0 || self.is_dashing() || self.is_pounding() || runs_over
    }

    /// Un ennemi renverse en glissant : 1 piece, puis 2, puis 3...
    pub fn strike(&mut self) -> u32 {
        self.combo += 1;
        self.combo
    }

    /// Un ennemi ecrase sans retoucher le sol : 1 piece, puis 2, 4, et 8 au
    /// plus. Donne son rang dans la serie, et les pieces.
    pub fn stomp(&mut self) -> (u32, u32) {
        self.chain += 1;
        (self.chain, 1 << (self.chain - 1).min(3))
    }

    /// Pose, accroche a une corde ou dans l'eau, il finit sa serie.
    pub fn end_chain(&mut self, swims: bool) {
        if self.grounded || self.is_hanging() || swims {
            self.chain = 0;
        }
    }

    /// Il se laisse glisser dans la pente.
    fn glide(&mut self, velocity: &mut Vec2) {
        self.gliding = true;
        self.combo = 0;
        self.dash = 0.0;
        velocity.x = self.downhill * GLIDE_START.max(velocity.x * self.downhill);
    }
}

/// Devant le decor et les ennemis.
const DEPTH: f32 = 3.0;

pub fn spawn_player(commands: &mut Commands, art: &Art, position: Vec2, bubble: bool) {
    commands
        .spawn((
            LevelEntity,
            Player {
                bubble,
                ..default()
            },
            Dressed,
            Acting::default(),
            Velocity::default(),
            hero::sprite(art, 0),
            Anchor(Vec2::new(0.0, -1.0 / TILE)),
            Animated {
                first: 0,
                frames: 1,
                fps: 1.0,
            },
            Transform::from_translation(position.extend(DEPTH)),
        ))
        .with_children(|player| {
            spawn_auras(player, art);
            spawn_glows(player, art);
            spawn_effect(player, art);
            spawn_moon(player, art);
            spawn_shows(player, art);
        });
}

/// Ce que demande le joueur pendant une image.
#[derive(Clone, Copy, Default)]
pub struct Input {
    /// De -1 (gauche) a 1 (droite).
    pub direction: f32,
    pub jump_held: bool,
    pub jump_pressed: bool,
    pub dash_pressed: bool,
    pub pound_pressed: bool,
    /// Ramasser, poser ou lancer une caisse : la meme touche.
    pub grab_pressed: bool,
    /// Prendre la porte devant laquelle il est.
    pub enter_pressed: bool,
    /// Se glisser dans le tuyau sous ses pieds.
    pub down: bool,
    /// A une corde : de -1 (descendre) a 1 (monter).
    pub climb: f32,
}

/// Ce qui vient de se passer, pour les sons et les blocs.
#[derive(Default)]
pub struct Moved {
    pub jumped: bool,
    /// Ce saut est parti d'un mur.
    pub off_wall: bool,
    /// Un bloc de note l'a lance bien plus haut.
    pub boosted: bool,
    /// Le ressort qui vient de le lancer.
    pub bounced: Option<IVec2>,
    /// Un geyser vient de l'emporter.
    pub blown: bool,
    /// Il vient d'attraper une corde.
    pub grabbed: bool,
    /// Il vient de se poser sur une plateforme a poulie.
    pub pulled: bool,
    /// Il reste trop longtemps en bas : sa corde grince, ou casse.
    pub strained: Option<Strain>,
    /// Il vient de ramasser une caisse, ou de la lacher.
    pub lifted: bool,
    /// Une dalle vient de s'enfoncer (voir switch.rs).
    pub clicked: bool,
    pub dropped: bool,
    /// Ou des caisses tombent de haut, et ou elles reviennent.
    pub thuds: Vec<Vec2>,
    pub returned: Vec<Vec2>,
    /// Il y grimpe, et une patte vient d'avancer : laquelle.
    pub climbed: Option<bool>,
    pub dashed: bool,
    /// Il commence a glisser dans une pente.
    pub glided: bool,
    /// Il vient de passer un portail, un tuyau ou une porte.
    pub teleported: bool,
    /// Il ouvre une porte : il passera de l'autre cote un peu apres.
    pub opened: bool,
    /// Il entre dans un tuyau, ou passe de l'autre cote.
    pub piped: bool,
    pub ceiling: Option<IVec2>,
    /// L'attaque vers le bas s'est arretee sur quelque chose.
    pub landed: bool,
    /// Les briques et blocs "?" qu'elle a frappes, ou la brique cassee d'un
    /// coup de tete.
    pub smashed: Vec<IVec2>,
}

pub fn on_cloud(player: &Player, level: &Level) -> bool {
    let riding = player.riding;
    riding.is_some_and(|index| level.platforms[index].kind == Kind::Cloud)
}

/// Toute la physique du heros pour une image. Ne depend que de ses arguments :
/// le jeu et le solveur (solver.rs) ont donc exactement les memes regles.
#[allow(clippy::too_many_arguments)]
pub fn advance(
    player: &mut Player,
    position: &mut Vec2,
    velocity: &mut Vec2,
    mut input: Input,
    level: &Level,
    touched: &mut [f32],
    time: f32,
    dt: f32,
) -> Moved {
    let mut moved = Moved::default();
    let shifts = if level.crates.is_empty() {
        Vec::new()
    } else {
        let hero = (*position, *velocity);
        if level.handle_box(touched, player, hero, &input, &mut moved) {
            // La touche ne sert qu'a ca.
            (input.pound_pressed, input.down) = (false, false);
        }
        let hero = (*position, player.lifts);
        level.move_boxes(touched, hero, (time, dt), &mut moved)
    };
    let ridden = level.ridden(touched, player);
    for pulley in &level.pulleys {
        let weights = pulley.ends().map(|end| level.weight(touched, player, end));
        let strained = pulley.advance(touched, weights, ridden, dt);
        moved.strained = strained.or(moved.strained);
    }
    let hero = player.grounded.then_some(*position);
    moved.clicked = level.press_plates(touched, hero, dt);
    let moved = go(
        player, position, velocity, input, level, touched, time, dt, &shifts, moved,
    );
    level.hold_box(touched, player, *position);
    moved
}

/// La suite de `advance` : le heros lui-meme. `shifts` : de combien chaque
/// caisse vient de bouger.
#[allow(clippy::too_many_arguments)]
fn go(
    player: &mut Player,
    position: &mut Vec2,
    velocity: &mut Vec2,
    input: Input,
    level: &Level,
    touched: &mut [f32],
    time: f32,
    dt: f32,
    shifts: &[Vec2],
    mut moved: Moved,
) -> Moved {
    let feet = PLAYER_SIZE.y / 2.0;
    player.turn_over(level.swims(*position), dt);
    if input.down
        && player.trip.is_none()
        && player.grounded
        && !player.carries
        && player.lifts.is_none()
        && let Some((from, to)) = pipe::under(level, *position)
    {
        player.trip = Some(Trip::new(from, to));
        (player.dash, player.impact, player.jump_buffer) = (0.0, 0.0, 0.0);
        (player.riding, player.gliding) = (None, false);
        moved.piped = true;
    }
    if let Some(trip) = &mut player.trip {
        let (place, crossed) = trip.advance(dt);
        *velocity = Vec2::ZERO;
        *position = place;
        moved.teleported = crossed;
        moved.piped |= crossed && !trip.is_door();
        if trip.is_over() {
            player.trip = None;
        }
        return moved;
    }
    if let Some(swing) = &mut player.swing {
        let paw = swing.paw();
        swing.advance(level, input.direction, input.climb, dt);
        // Se laisser glisser ne compte pas.
        let climbs = swing.held && input.climb != 0.0 && swing.paw() != paw;
        moved.climbed = climbs.then_some(swing.paw() % 2 == 0);
    }
    player.floating = false;
    if player.is_hanging()
        && hang(
            player, position, velocity, input, level, time, dt, &mut moved,
        )
    {
        return moved;
    }
    let was_grounded = player.grounded;
    player.note -= dt;
    let under = |position: Vec2| {
        let below = position - Vec2::Y * (feet + 2.0);
        level.solid((below / TILE).floor().as_ivec2())
    };
    let floor = if player.grounded {
        under(*position)
    } else {
        '.'
    };

    let water = level.swims(*position);
    let speed = if water { SWIM_SPEED } else { RUN_SPEED };
    let accel = if floor == 'I' { ICE_ACCEL } else { ACCEL };
    player.impact -= dt;
    if input.pound_pressed && player.pound.is_none() && !player.grounded {
        player.pound = Some(0.0);
        player.dash = 0.0;
        player.launched = false;
    }
    let pounding = player.pound.is_some();
    if input.pound_pressed && player.grounded && player.downhill != 0.0 && !player.gliding {
        player.glide(velocity);
        moved.glided = true;
    }
    if water || pounding || player.riding.is_some() {
        player.gliding = false;
    }
    player.wall_lock -= dt;
    if player.gliding {
        if player.downhill != 0.0 {
            velocity.x += player.downhill * GLIDE_ACCEL * dt;
            velocity.x = velocity.x.clamp(-GLIDE_SPEED, GLIDE_SPEED);
        } else if player.grounded {
            velocity.x -= velocity.x.signum() * GLIDE_BRAKE * dt;
            // Pousser dans l'autre sens le releve aussi.
            let against = input.direction * velocity.x < 0.0;
            player.gliding = velocity.x.abs() > GLIDE_END && !against;
        }
        player.facing_left = velocity.x < 0.0;
    } else if player.wall_lock <= 0.0 {
        let change = input.direction * speed - velocity.x;
        if !player.flung || input.direction * velocity.x <= speed {
            velocity.x += change.clamp(-accel * dt, accel * dt);
        }
    }

    if player.grounded {
        player.wet = false;
    }
    player.wet |= water;
    if water {
        player.air_jump = true;
        player.air_dash = true;
    }
    if player.grounded {
        player.coyote = COYOTE_TIME * player.grace;
        player.air_jump = true;
        player.air_dash = true;
    } else {
        player.coyote -= dt;
    }
    if input.jump_pressed {
        player.jump_buffer = JUMP_BUFFER * player.grace;
    } else {
        player.jump_buffer -= dt;
    }

    let mut beside = None;
    if player.grounded || player.wet {
        player.used_wall = None;
        player.wall_coyote = 0.0;
    } else if player.wall_jumps && !pounding {
        beside = wall_beside(*position, input.direction, level);
    }
    if beside.is_some() {
        player.wall = beside;
        player.wall_coyote = COYOTE_TIME * player.grace;
    } else {
        player.wall_coyote -= dt;
    }

    let on_ground = player.coyote > 0.0 && !pounding;
    player.jump_held = input.jump_held;
    player.rebound -= dt;
    let higher = input.jump_pressed && player.rebound > 0.0 && !pounding;
    if higher {
        velocity.y = HIGH_BOUNCE;
        player.launched = false;
        (player.jump_buffer, player.rebound) = (0.0, 0.0);
    }
    // Tout pres du sol, l'appui est garde pour un saut normal.
    let landing = velocity.y <= 0.0 && under(*position - Vec2::Y * 20.0) != '.';
    if player.jump_buffer > 0.0
        && player.wall_coyote > 0.0
        && !on_ground
        && !landing
        && !pounding
        && player.wall != player.used_wall
        && let Some(wall) = player.wall
    {
        *velocity = Vec2::new(-wall.side as f32 * WALL_PUSH, JUMP_SPEED);
        player.facing_left = wall.side > 0;
        player.used_wall = player.wall;
        player.wall_lock = WALL_LOCK;
        player.wall_coyote = 0.0;
        player.jump_buffer = 0.0;
        player.dash = 0.0;
        player.launched = false;
        beside = None;
        moved.jumped = true;
        moved.off_wall = true;
    }
    let in_air = input.jump_pressed
        && !higher
        && !moved.jumped
        && !pounding
        && player.wings
        && player.air_jump;
    if player.jump_buffer > 0.0 && (water || on_ground || in_air) {
        velocity.y = if !water {
            moved.boosted = on_ground && player.note > 0.0;
            let speed = if moved.boosted { NOTE_JUMP } else { JUMP_SPEED };
            speed * if player.wolf { wolf::LEAP } else { 1.0 }
        } else if !level.water && position.y > SEA_LEVEL - SURFACE {
            SURFACE_JUMP
        } else {
            SWIM_STROKE
        };
        if !on_ground {
            player.air_jump = false;
        }
        let empty = !player.mount && !player.carries && player.lifts.is_none();
        if in_air && !on_ground && !water && empty {
            let ahead = if player.facing_left { -1.0 } else { 1.0 };
            let side = match input.direction {
                0.0 => ahead,
                direction => direction.signum(),
            };
            player.flip = Some(Flip { age: 0.0, side });
        }
        player.jump_buffer = 0.0;
        player.coyote = 0.0;
        player.note = 0.0;
        player.launched = false;
        player.riding = None;
        moved.jumped = true;
    }

    if moved.jumped {
        player.gliding = false;
    }

    let free = !player.is_dashing() && !player.gliding && player.wall_lock <= 0.0;
    if input.direction != 0.0 && free {
        player.facing_left = input.direction < 0.0;
    }
    player.dash_wait -= dt;
    let ready = player.dashes > 0 && player.dash_wait <= 0.0 && !pounding;
    if input.dash_pressed && ready && (player.air_dash || water) {
        player.dashes -= 1;
        player.dash = DASH_TIME;
        player.dash_wait = DASH_TIME + DASH_REST;
        player.air_dash = false;
        if player.sliding {
            player.facing_left = !player.facing_left; // pas dans le mur
        }
        moved.dashed = true;
        player.gliding = false;
    }
    let forward = if player.facing_left { -1.0 } else { 1.0 };
    if moved.jumped && !moved.dashed && player.is_dashing() {
        // Sauter coupe le dash.
        player.dash = 0.0;
        velocity.x = forward * speed;
    }

    if velocity.y <= 0.0 {
        player.launched = false;
    }
    let (gravity, max_fall) = if water {
        (SWIM_GRAVITY, SWIM_FALL)
    } else if velocity.y > 0.0 && !input.jump_held && !player.launched {
        (GRAVITY * 2.2, MAX_FALL) // relacher la touche tot = petit saut
    } else {
        (GRAVITY, MAX_FALL)
    };
    let pushing = beside.is_some_and(|wall| wall.side as f32 * input.direction > 0.0);
    player.sliding = pushing && velocity.y < 0.0 && !player.is_dashing();
    // Le tanuki gonfle son ventre.
    let calm = !player.is_dashing() && !pounding && !player.sliding && !water;
    player.floating =
        player.mount && input.jump_held && calm && !player.grounded && velocity.y < 0.0;
    let max_fall = if player.sliding {
        SLIDE_FALL
    } else if player.floating {
        FLOAT_FALL
    } else {
        max_fall
    };
    velocity.y = (velocity.y - gravity * level.gravity * dt).max(-max_fall);
    if level
        .geysers
        .iter()
        .any(|geyser| geyser.lifts(*position, time))
    {
        velocity.y = velocity.y.max(LIFT);
        // Un dash ou une attaque ne font que traverser le jet.
        if time - player.flown > FLIGHT && !player.is_dashing() && player.pound.is_none() {
            player.flown = time;
            moved.blown = true;
        }
        player.launched = true;
        player.sliding = false;
    }
    if player.is_dashing() {
        // Au sol, on appuie un peu vers le bas pour y rester colle.
        let down = if player.grounded { -60.0 } else { 0.0 };
        *velocity = Vec2::new(forward * DASH_SPEED, down);
        player.launched = false;
    }
    if let Some(elapsed) = &mut player.pound {
        *elapsed += dt;
        let down = if *elapsed < POUND_SPIN {
            0.0
        } else {
            -POUND_SPEED
        };
        *velocity = Vec2::new(0.0, down);
    }

    player.drift = current::carry(player.drift, current::at(level, *position), dt);
    // Ce qui l'emporte : un tapis roulant ou sa plateforme.
    let mut carry = match floor {
        '>' => BELT_SPEED,
        '<' => -BELT_SPEED,
        _ => 0.0,
    };
    if let Some(index) = player.riding {
        let shift = level.platform_shift(touched, index, time, dt);
        carry += shift.x / dt;
        position.y += shift.y;
    }
    if let Some(index) = player.stands.take().filter(|_| !moved.jumped)
        && player.lifts != Some(index)
    {
        carry += shifts[index].x / dt;
        position.y += shifts[index].y;
    }

    let mut motion = Vec2::new(velocity.x + carry, velocity.y) + player.drift;
    let falling = motion.y <= 0.0;
    // Du nuage ou il s'enfonce, il remonte sur le sol d'a cote en marchant.
    if player.riding.is_some() && player.sunk > 0.0 {
        let ahead = *position + Vec2::X * motion.x * dt;
        let raised = ahead + Vec2::Y * player.sunk;
        if is_stuck(ahead, PLAYER_SIZE, level) && !is_stuck(raised, PLAYER_SIZE, level) {
            position.y += player.sunk;
            player.sunk = 0.0;
        }
    }
    let old_feet = position.y - feet;
    position.x += corner_shift(*position, motion, PLAYER_SIZE, level, dt);
    let hits = move_and_collide(position, &mut motion, PLAYER_SIZE, level, dt);
    // Le courant n'est pas son elan ; mais le sol ou un plafond l'arrete.
    velocity.y = if motion.y == 0.0 {
        0.0
    } else {
        motion.y - player.drift.y
    };
    player.rampage = player.wolf && !pounding && velocity.x.abs() > wolf::RAMPAGE * speed;
    let mut cleared = false;
    if player.rampage {
        // Les briques cedent sans le ralentir.
        let (bricks, clear) = wolf::bricks_ahead(level, *position, velocity.x.signum());
        cleared = clear && !bricks.is_empty();
        moved.smashed = bricks;
    }
    if hits.wall && !cleared {
        player.rampage = false;
        player.gliding = false;
        velocity.x = 0.0;
        player.dash = 0.0;
    } else if player.is_dashing() {
        player.dash -= dt;
        if !player.is_dashing() {
            velocity.x = forward * speed;
        }
    }
    player.grounded = hits.ground;
    if hits.ground && !was_grounded && note::below(level, *position).is_some() {
        player.note = NOTE_TIME;
    }
    let slope = level.slope(*position - Vec2::Y * feet);
    player.downhill = match slope {
        Some(slope) if hits.ground => slope.downhill,
        _ => 0.0,
    };
    player.sliding &= !hits.ground;
    let before = player.riding.take();
    moved.ceiling = hits.ceiling;
    let brick = hits.ceiling.filter(|&cell| level.solid(cell) == 'B');
    moved.smashed.extend(brick);

    // Les plateformes n'arretent que les pieds, et seulement en descendant.
    let mut sunk = 0.0;
    if falling {
        for (index, platform) in level.platforms.iter().enumerate() {
            let mut top = level.platform_top(touched, index, time);
            let shift = level.platform_shift(touched, index, time, dt);
            let old_top = top.y - shift.y;
            // Un nuage cede peu a peu sous ses pieds.
            let mut depth = 0.0;
            let mut grip = 0.0;
            // Pas tant qu'il a encore un pied sur le sol : il y serait coince.
            if platform.kind == Kind::Cloud && before == Some(index) && !hits.ground {
                let running = (velocity.x.abs() / RUN_SPEED).min(1.0);
                depth = player.sunk + CLOUD_SINK * (1.0 - 0.65 * running) * dt;
                if depth > CLOUD_DEPTH {
                    continue;
                }
                top.y -= depth;
                // Sur un ecran rapide, il cede plus vite que le heros ne tombe.
                grip = 1.0;
            }
            let old_top = old_top.min(top.y);
            let reach = (platform.width + PLAYER_SIZE.x) / 2.0;
            if (position.x - top.x).abs() < reach
                && old_feet >= old_top - 1.0
                && position.y - feet <= top.y + grip
                && level.platform_present(touched, index, time)
            {
                if before != Some(index)
                    && let Some(pulley) = level.pulley(index)
                {
                    pulley.land(touched, index, -velocity.y);
                    moved.pulled = true;
                }
                position.y = top.y + feet;
                velocity.y = 0.0;
                player.grounded = true;
                player.riding = Some(index);
                sunk = depth;
                platform.step_on(time, &mut touched[index]);
            }
        }
        let place = (*position - Vec2::Y * feet, old_feet);
        if let Some((index, top)) = level.box_under(touched, player.lifts, place, shifts) {
            position.y = top + feet;
            velocity.y = 0.0;
            player.grounded = true;
            (player.riding, player.stands) = (None, Some(index));
        }
    }

    player.sunk = sunk;
    player.floating &= !player.grounded;
    player.flung &= !player.grounded && !hits.wall && !water;

    // Une corde ou une plante a portee : il s'y accroche tout seul. Du sol, il
    // faut appuyer pour monter a une plante.
    let full = player.carries || player.lifts.is_some();
    let caught = if player.grounded {
        let climbs = input.climb > 0.0 && !player.mount && level.door_at(*position).is_none();
        Swing::reach(level, *position).filter(|_| climbs && !full)
    } else {
        Swing::grab(level, player.swing, *position, *velocity)
            .filter(|swing| !full || !swing.is_plant(level))
    };
    if !water
        && !pounding
        && !moved.dashed
        && let Some(swing) = caught
    {
        (player.grounded, player.riding, player.stands) = (false, None, None);
        *position = swing.place(level);
        *velocity = swing.velocity();
        player.swing = Some(swing);
        (player.dash, player.wall_lock, player.jump_buffer) = (0.0, 0.0, 0.0);
        (player.coyote, player.wall_coyote) = (0.0, 0.0);
        (player.air_jump, player.air_dash) = (true, true);
        (player.launched, player.sliding, player.flung) = (false, false, false);
        (player.rampage, player.used_wall) = (false, None);
        player.gliding = false;
        moved.grabbed = true;
    }

    if pounding && player.grounded {
        // Ce qu'il y a sous ses deux pieds.
        let cell = |side: f32| {
            let point = *position + Vec2::new(side * (PLAYER_SIZE.x / 2.0 - 1.0), -feet - 2.0);
            (point / TILE).floor().as_ivec2()
        };
        let mut cells = vec![cell(-1.0), cell(1.0)];
        cells.dedup();
        cells.retain(|&cell| hits.ground && level.solid(cell) != '.');
        let through = !cells.is_empty() && cells.iter().all(|&cell| level.solid(cell) == 'B');
        cells.retain(|&cell| matches!(level.solid(cell), 'B' | '?' | '\''));
        moved.smashed = cells;
        if through && player.riding.is_none() {
            player.grounded = false; // les briques cedent, il continue
        } else {
            player.pound = None;
            player.impact = POUND_IMPACT;
            moved.landed = true;
            if player.downhill != 0.0 {
                player.glide(velocity);
                moved.glided = true;
            }
        }
    }

    if hits.ground && under(*position) == 'S' {
        velocity.y = SPRING_SPEED;
        player.launched = true;
        player.dash = 0.0;
        player.grounded = false;
        player.coyote = 0.0;
        let below = *position - Vec2::Y * (feet + 2.0);
        moved.bounced = Some((below / TILE).floor().as_ivec2());
    }

    let door = level.door_ends(*position).filter(|_| input.enter_pressed);
    if let Some((from, to)) = door {
        player.trip = Some(Trip::door(*position, from, to));
        (player.dash, player.impact, player.jump_buffer) = (0.0, 0.0, 0.0);
        (player.riding, player.gliding, player.pound) = (None, false, None);
        // Meme ouverte en plein saut, il y entre en marchant.
        (player.sliding, player.grounded) = (false, true);
        *velocity = Vec2::ZERO;
        moved.opened = true;
        return moved;
    }
    // Les portails, eux, l'emportent des qu'il les touche.
    for (entrance, exit) in level.portals.iter().filter(|_| !level.has_doors()) {
        if overlaps(*position, PLAYER_SIZE, *entrance, Vec2::new(12.0, 28.0)) {
            *position = *exit;
            player.riding = None;
            moved.teleported = true;
        }
    }
    // En sortant de la cale, l'ecran repart de la porte (voir player_movement).
    if let Some(scroll) = &level.scroll
        && !moved.teleported
    {
        player.crushed = scroll.hold(position, velocity, level, time);
    }
    moved
}

/// Accroche a une corde. Faux s'il la lache pour un dash : la suite est celle
/// de n'importe quel vol.
#[allow(clippy::too_many_arguments)]
fn hang(
    player: &mut Player,
    position: &mut Vec2,
    velocity: &mut Vec2,
    input: Input,
    level: &Level,
    time: f32,
    dt: f32,
    moved: &mut Moved,
) -> bool {
    let Some(swing) = player.swing else {
        return false;
    };
    *position = swing.place(level);
    *velocity = swing.velocity();
    player.dash_wait -= dt;
    player.impact -= dt;
    if input.direction != 0.0 {
        player.facing_left = input.direction < 0.0;
    }
    if input.jump_pressed {
        player.let_go();
        velocity.y = ROPE_JUMP + ROPE_LIFT * velocity.y.max(0.0);
        player.flung = true;
        moved.jumped = true;
    } else if input.pound_pressed {
        player.let_go();
        player.flung = true;
    } else if input.dash_pressed && player.dashes > 0 && player.dash_wait <= 0.0 {
        player.let_go();
        return false;
    }
    if let Some(scroll) = &level.scroll {
        let place = position.x;
        player.crushed = scroll.hold(position, velocity, level, time);
        if position.x > place {
            player.let_go(); // le bord gauche de l'ecran l'en arrache
        } else if position.x < place
            && let Some(swing) = &mut player.swing
        {
            swing.stop_at(level, position.x);
        }
    }
    true
}

/// Les touches choisies dans les reglages. Clavier et manette marchent en meme
/// temps.
fn read_input(
    keys: &ButtonInput<KeyCode>,
    settings: &Settings,
    pad: &Pad,
    player: &Player,
) -> Input {
    let held = |key| keys.any_pressed(settings.keys(key));
    let pressed = |key| keys.any_just_pressed(settings.keys(key));
    let side = |more, less| f32::from(held(more)) - f32::from(held(less));
    let low = pressed(GameKey::Pound);
    Input {
        direction: (side(GameKey::Right, GameKey::Left) + pad.direction).clamp(-1.0, 1.0),
        jump_held: held(GameKey::Jump) || pad.jump_held,
        jump_pressed: pressed(GameKey::Jump) || pad.jump_pressed,
        dash_pressed: pressed(GameKey::Dash) || pad.dash_pressed,
        // A une corde, la touche du bas fait descendre : il saute pour lacher.
        pound_pressed: !player.busy && (low && !player.is_hanging() || pad.pound_pressed),
        grab_pressed: !player.busy && (low || pad.pound_pressed),
        enter_pressed: pressed(GameKey::Enter) || pad.enter_pressed,
        down: !player.busy && (low || pad.pound_pressed || pad.down),
        climb: (side(GameKey::Enter, GameKey::Pound) + pad.climb).clamp(-1.0, 1.0),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn player_movement(
    mut commands: Commands,
    time: Res<Time>,
    level_time: Res<LevelTime>,
    art: Res<Art>,
    mut breath: Local<f32>,
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    pad: Res<Pad>,
    mut game: ResMut<Game>,
    mut level: ResMut<Level>,
    player: Single<(&mut Transform, &mut Velocity, &mut Player)>,
    mut sprites: Query<&mut Sprite>,
    mut shake: ResMut<Shake>,
    mut sfx: MessageWriter<Sfx>,
    mut feats: MessageWriter<Feat>,
    (mut knocked, mut notices): (MessageWriter<Knocked>, MessageWriter<Notice>),
) {
    if game.status != Status::Playing {
        return;
    }
    let dt = step(&time);
    if dt == 0.0 {
        return;
    }
    let (mut transform, mut velocity, mut player) = player.into_inner();
    if player.death.is_some() {
        return;
    }

    player.invincible = (player.invincible - dt).max(0.0);
    player.star = (player.star - dt).max(0.0);

    let mut input = read_input(&keys, &settings, &pad, &player);
    player.assist(&settings, &mut input, velocity.0.y);
    let mut position = transform.translation.truncate();
    let (was_grounded, fall) = (player.grounded, -velocity.0.y);
    let pounding = player.is_pounding();
    let was_on_cloud = on_cloud(&player, &level);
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
    // Une plateforme fragile retient l'instant ou elle commence a trembler.
    let now = level_time.seconds();
    let mut fragile = level.platforms.iter().zip(&level.touched);
    if fragile.any(|(platform, at)| platform.kind == Kind::Crumble && *at == now) {
        notices.write(Notice::new(What::Crumbles));
    }
    // Un plongeon.
    let before = transform.translation.truncate();
    let crossed = (before.y > SEA_LEVEL) != (position.y > SEA_LEVEL);
    let gentle = level.is_bathing(position.x) && fall.abs() < PLUNGE;
    if crossed && !gentle && level.is_sea(position.x) {
        // De plus haut, il eclabousse plus.
        let force = (fall.abs() / 850.0).clamp(0.35, 1.0);
        splash(&mut commands, Vec2::new(position.x, SEA_LEVEL), force);
        sfx.write(Sfx::Splash);
    }
    transform.translation.x = position.x;
    transform.translation.y = position.y;
    transform.translation.z = if player.trip.is_some_and(|trip| !trip.is_door()) {
        pipe::BEHIND
    } else {
        DEPTH
    };
    if moved.piped {
        sfx.write(Sfx::Pipe);
    }

    let feet = position - Vec2::Y * PLAYER_SIZE.y / 2.0;
    if level.swims(before) || level.swims(position) {
        // Une bulle de temps en temps, trois a chaque brasse.
        *breath += dt;
        let count = if moved.jumped { 3 } else { 1 };
        feats.write_batch(moved.jumped.then_some(Feat::Stroke));
        if moved.jumped || *breath > 0.9 {
            *breath = 0.0;
            let side = if player.facing_left { -1.0 } else { 1.0 };
            let mouth = position + Vec2::new(side * 18.0, 9.0);
            blow_bubbles(&mut commands, mouth, count);
        }
    } else {
        feats.write_batch(moved.jumped.then_some(Feat::Jump));
        let landing = player.grounded && !was_grounded && fall > 250.0;
        if moved.jumped || (landing && !moved.landed) {
            // Un petit bout de nuage, plutot que la poussiere du sol.
            let theme = if was_on_cloud || on_cloud(&player, &level) {
                Theme::Ice
            } else {
                level.theme
            };
            puff(&mut commands, feet, theme, landing);
        }
    }
    // Il passe a travers.
    if was_on_cloud && !player.grounded && !moved.jumped {
        puff(&mut commands, feet, Theme::Ice, true);
    }
    if moved.off_wall {
        feats.write(Feat::WallJump);
    }
    if moved.blown {
        feats.write(Feat::Geyser);
    }
    if moved.bounced.is_some() {
        feats.write(Feat::Spring);
        sfx.write(Sfx::Boing);
    } else if moved.boosted {
        sfx.write(Sfx::Boing);
    } else if moved.jumped {
        sfx.write(Sfx::Jump);
    }
    if let Some(&spring) = moved.bounced.and_then(|cell| level.blocks.get(&cell)) {
        commands.entity(spring).insert(Spring::default());
    }
    if moved.opened {
        sfx.write(if level.theme.has_airlocks() {
            Sfx::Airlock
        } else {
            Sfx::Door
        });
        notices.write(Notice::new(What::Door));
    }
    if moved.teleported {
        // Un tuyau et une porte ont deja fait leur bruit.
        sfx.write_batch(player.trip.is_none().then_some(Sfx::Portal));
        if level.has_doors() && !level.is_dark(position.x) {
            // Le succes est pour la porte du fond, pas pour un demi-tour.
            let crossed = level.portals.iter().any(|(_, exit)| *exit == position);
            feats.write_batch(crossed.then_some(match level.theme {
                Theme::Pirate => Feat::Hold,
                _ => Feat::Night,
            }));
        }
        // L'ecran qui avance tout seul le suit.
        if !level.is_dark(position.x)
            && let Some(scroll) = &mut level.scroll
        {
            scroll.restart(position, level_time.seconds());
        }
    }
    // Des feuilles, ou du chanvre.
    let leafy = player.swing.is_some_and(|swing| swing.is_plant(&level));
    if moved.grabbed {
        sfx.write(if leafy { Sfx::Leaves } else { Sfx::Rope });
    }
    if moved.pulled {
        sfx.write(Sfx::Pulley);
    }
    sfx.write_batch(moved.strained.map(|strain| match strain {
        Strain::Creaks => Sfx::Pulley,
        Strain::Snaps => Sfx::Snap,
    }));
    if moved.lifted {
        sfx.write(Sfx::Rope);
    }
    if moved.clicked {
        sfx.write(Sfx::Plate);
        notices.write(Notice::new(What::Plate));
    }
    if moved.dropped || !moved.thuds.is_empty() {
        sfx.write(Sfx::Crate);
    }
    for &place in &moved.thuds {
        puff(&mut commands, place, level.theme, true);
    }
    for &place in &moved.returned {
        puff(&mut commands, place, Theme::Ice, true);
        sfx.write(Sfx::Bubble);
    }
    sfx.write_batch(
        moved
            .climbed
            .map(if leafy { Sfx::Stem } else { Sfx::Climb }),
    );
    if moved.dashed {
        feats.write(Feat::Dash);
        sfx.write(Sfx::Dash);
    }
    if moved.glided {
        feats.write(Feat::Slide);
        sfx.write(Sfx::Slide);
    }
    if moved.landed {
        feats.write(Feat::Pound);
        sfx.write(Sfx::Stomp);
        shake.0 = SHAKE_TIME;
        raise_dust(&mut commands, feet);
    }
    for &cell in &moved.smashed {
        tnt::light(&mut level, cell);
        if let Some(brick) = level.break_brick(cell) {
            commands.entity(brick).despawn();
            let look = brick_sprite(&art, level.theme);
            shatter(&mut commands, (cell.as_vec2() + 0.5) * TILE, &look);
            sfx.write(Sfx::Smash);
            feats.write(Feat::Brick);
            knocked.write(Knocked(cell));
            // L'attaque vers le bas secoue plus qu'un coup de tete ou que le loup.
            shake.0 = shake.0.max(if pounding { 1.0 } else { 0.4 } * SHAKE_TIME);
        }
    }
    // Un bloc "?" s'ouvre d'un coup de tete, ou frappe par dessus.
    for cell in moved.ceiling.into_iter().chain(moved.smashed) {
        if !level.open_block(cell) {
            continue;
        }
        knocked.write(Knocked(cell));
        let item = level.gifts.remove(&cell).unwrap_or(Item::Coin);
        let path = gift::fall(&level, item, cell, player.facing_left);
        // Une piece qui tomberait mal est gagnee tout de suite.
        if item != Item::Coin || !path.is_empty() {
            let block = (cell.as_vec2() + 0.5) * TILE;
            spawn_gift(&mut commands, &art, item, block, path);
            if item != Item::Coin {
                notices.write(Notice::at(What::Gift, block));
            }
            if item == Item::Egg {
                // Apres une mort, il l'attend encore sur son bloc (voir `revive`).
                level.items.push((item, block + Vec2::Y * TILE));
            }
            sfx.write(Sfx::Bubble);
        } else {
            game.coins += 1;
            let above = (cell.as_vec2() + Vec2::new(0.5, 1.4)) * TILE;
            sparkle(&mut commands, above, Item::Coin);
            sfx.write(Sfx::Coin);
        }
        if let Some(&bumped) = level.blocks.get(&cell) {
            if let Ok(mut sprite) = sprites.get_mut(bumped)
                && let Some(atlas) = &mut sprite.texture_atlas
            {
                atlas.index = match atlas.index / LOOP * LOOP {
                    block::MYSTERY => block::USED_MYSTERY,
                    _ => block::USED,
                };
            }
            let home = (cell.y as f32 + 0.5) * TILE;
            commands
                .entity(bumped)
                .remove::<Animated>()
                .insert(Bump::new(home));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{LevelFile, Levels, Theme};

    /// Au clavier, a une corde : la touche des portes monte, celle du bas
    /// descend sans lacher. En l'air, elle attaque toujours ; a la manette, son
    /// bouton lache toujours.
    #[test]
    fn keys_climb_the_rope() {
        let mut file = LevelFile::blank("Essai".into());
        file.paint(IVec2::new(45, 12), ';').unwrap();
        let level = Level::new(&file);
        let settings = Settings::default();
        let mut hanging = Player::default();
        let place = level.ropes[0].top - Vec2::Y * 2.5 * TILE;
        hanging.swing = Swing::grab(&level, None, place, Vec2::ZERO);
        assert!(hanging.is_hanging());
        let read = |key, pad: &Pad, player: &Player| {
            let mut keys = ButtonInput::default();
            keys.press(key);
            read_input(&keys, &settings, pad, player)
        };
        let pad = Pad::default();
        assert_eq!(read(KeyCode::KeyW, &pad, &hanging).climb, 1.0);
        for key in [KeyCode::KeyS, KeyCode::ArrowDown] {
            let input = read(key, &pad, &hanging);
            assert!(input.climb == -1.0 && !input.pound_pressed);
            assert!(read(key, &pad, &Player::default()).pound_pressed);
        }
        assert!(read(KeyCode::ArrowUp, &pad, &hanging).jump_pressed);
        let mut button = Pad::default();
        button.pound_pressed = true;
        assert!(read(KeyCode::KeyA, &button, &hanging).pound_pressed);
    }

    /// Le rebond sur un ennemi, en cases : la touche relachee, gardee, ou
    /// appuyee juste apres.
    #[test]
    fn holding_jump_bounces_higher() {
        let level = Level::new(Levels::load().get(1).unwrap());
        let height = |held: bool, press: Option<usize>| {
            let mut player = Player::default();
            player.jump_held = held;
            let start = Vec2::new(level.spawn.x, 250.0);
            let (mut position, mut velocity) = (start, Vec2::new(0.0, player.bounce()));
            let mut top = 0.0_f32;
            for frame in 0..60 {
                let pressed = press == Some(frame);
                let input = Input {
                    jump_held: held || press.is_some_and(|press| frame >= press),
                    jump_pressed: pressed,
                    ..default()
                };
                let mut touched = level.touched.clone();
                advance(
                    &mut player,
                    &mut position,
                    &mut velocity,
                    input,
                    &level,
                    &mut touched,
                    0.0,
                    1.0 / 60.0,
                );
                top = top.max(position.y - start.y);
            }
            top / TILE
        };
        assert!((1.6..2.2).contains(&height(false, None)));
        assert!(height(true, None) > 3.4);
        assert!(height(false, Some(4)) > 3.4);
        assert!(height(false, Some(20)) < 2.2);
    }

    /// Course automatique : un appui part, un autre arrete, l'autre cote le
    /// retourne. Garder la touche ne change rien.
    #[test]
    fn one_press_is_enough_to_run() {
        let mut settings = Settings::default();
        settings.auto_run = true;
        let mut player = Player::default();
        let mut hold = |direction: f32| {
            let mut input = Input {
                direction,
                ..default()
            };
            player.assist(&settings, &mut input, 0.0);
            input.direction
        };
        let shown = [1.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0].map(&mut hold);
        assert_eq!(shown, [1.0, 1.0, 1.0, 0.0, 0.0, -1.0, -1.0, 1.0, 1.0]);
    }

    /// Un seul appui bref, avec et sans l'aide ; et un saut demande `late`
    /// images apres le bord, trop haut pour toucher le sol ensuite.
    #[test]
    fn jumps_can_be_easier() {
        let level = Level::new(Levels::load().get(1).unwrap());
        let jump = |settings: Settings, late: usize| {
            let mut player = Player::default();
            player.grounded = true;
            let start = Vec2::new(level.spawn.x, 380.0);
            let (mut position, mut velocity) = (start, Vec2::ZERO);
            let mut jumped = None;
            let mut top = 0.0_f32;
            for frame in 0..90 {
                let mut input = Input {
                    jump_held: frame == late,
                    jump_pressed: frame == late,
                    ..default()
                };
                player.assist(&settings, &mut input, velocity.y);
                if frame == 0 {
                    player.coyote = COYOTE_TIME * player.grace;
                    player.grounded = false;
                }
                let mut touched = level.touched.clone();
                let moved = advance(
                    &mut player,
                    &mut position,
                    &mut velocity,
                    input,
                    &level,
                    &mut touched,
                    0.0,
                    1.0 / 60.0,
                );
                if moved.jumped {
                    jumped = Some(position.y);
                }
                if let Some(from) = jumped {
                    top = top.max(position.y - from);
                }
            }
            jumped.map(|_| top / TILE)
        };
        let with = |full, gentle| {
            let mut settings = Settings::default();
            (settings.full_jump, settings.gentle) = (full, gentle);
            settings
        };
        let small = jump(default(), 1).unwrap();
        assert!(jump(with(true, false), 1).unwrap() > 1.5 * small);
        // 9 images : 0,15 s apres le bord.
        assert!(jump(default(), 9).is_none());
        assert!(jump(with(false, true), 9).is_some());
        assert!(jump(with(false, true), 14).is_none());
    }

    #[test]
    fn a_chain_of_stomps_pays_more_and_more() {
        let mut player = Player::default();
        let gains: Vec<_> = (0..5)
            .map(|_| {
                player.end_chain(false); // en l'air, elle continue
                player.stomp()
            })
            .collect();
        assert_eq!(gains, [(1, 1), (2, 2), (3, 4), (4, 8), (5, 8)]);
        player.end_chain(true);
        assert_eq!(player.stomp(), (1, 1));
        player.grounded = true;
        player.end_chain(false);
        assert_eq!(player.stomp(), (1, 1));
    }

    /// Le double saut fait un salto, mais il faut les ailes ; le premier saut
    /// n'en fait pas, et une attaque vers le bas l'arrete.
    #[test]
    fn only_the_winged_jump_is_a_somersault() {
        let mut tiles = vec![".".repeat(12); 9];
        tiles.push("P..........F".into());
        tiles.extend(vec!["#".repeat(12); 2]);
        let json = serde_json::json!({ "name": "test", "tiles": tiles }).to_string();
        let level = Level::new(&serde_json::from_str(&json).unwrap());
        let flips = |wings: bool, pound: Option<usize>| {
            let mut player = Player { wings, ..default() };
            let (mut position, mut velocity) = (level.spawn, Vec2::ZERO);
            let frames = (0..120).map(|frame| {
                let input = Input {
                    direction: 1.0,
                    jump_pressed: frame == 10 || frame == 30,
                    jump_held: frame >= 10,
                    pound_pressed: pound == Some(frame),
                    ..default()
                };
                advance(
                    &mut player,
                    &mut position,
                    &mut velocity,
                    input,
                    &level,
                    &mut level.touched.clone(),
                    0.0,
                    1.0 / 60.0,
                );
                player.flip.map(|flip| flip.side)
            });
            frames.collect::<Vec<_>>()
        };
        assert!(flips(false, None).iter().all(Option::is_none));
        let seen = flips(true, None);
        assert!(seen[..30].iter().all(Option::is_none));
        assert!(seen[30..58].iter().all(|&side| side == Some(1.0)));
        assert!(seen[62..].iter().all(Option::is_none));
        assert!(flips(true, Some(40))[42..].iter().all(Option::is_none));
    }

    /// Devant une porte, il ne se passe rien tant qu'on n'appuie pas ; un
    /// portail, lui, n'attend pas.
    #[test]
    fn doors_wait_for_a_key() {
        let levels = Levels::load();
        for (number, waits) in [(6, true), (15, true), (12, false)] {
            let level = Level::new(levels.get(number).unwrap());
            for &(entrance, exit) in &level.portals {
                let enter = |from: Vec2, enter_pressed| {
                    let mut player = Player::default();
                    let mut position = from;
                    let mut velocity = Vec2::ZERO;
                    let mut input = Input {
                        enter_pressed,
                        ..default()
                    };
                    let mut teleported = false;
                    // Une porte met un moment a s'ouvrir.
                    for frame in 0.. {
                        assert!(frame < 60, "niveau {number}");
                        let moved = advance(
                            &mut player,
                            &mut position,
                            &mut velocity,
                            input,
                            &level,
                            &mut level.touched.clone(),
                            0.0,
                            1.0 / 60.0,
                        );
                        teleported |= moved.teleported;
                        if moved.opened {
                            assert!(!moved.teleported && waits, "niveau {number}");
                        }
                        input.enter_pressed = false;
                        if player.trip.is_none() {
                            break;
                        }
                    }
                    teleported
                };
                assert_eq!(enter(entrance, false), !waits, "niveau {number}");
                assert!(enter(entrance, true), "niveau {number}");
                assert_eq!(level.door_at(entrance), waits.then_some(exit));
                assert!(!enter(entrance - Vec2::X * 2.0 * TILE, true));
                // Du noir, on peut faire demi-tour ; dehors, rien a rouvrir.
                let back = (waits && level.is_dark(exit.x)).then_some(entrance);
                assert_eq!(level.door_at(exit), back, "niveau {number}");
                assert!(!enter(exit, false), "niveau {number}");
            }
        }
    }

    /// On traverse un nuage par en dessous, on s'y pose, on s'y enfonce, puis
    /// on tombe ; en sautant a temps, on repart.
    #[test]
    fn clouds_are_soft() {
        let level = Level::new(Levels::load().get(7).unwrap());
        let mut platforms = level.platforms.iter().enumerate();
        let (index, cloud) = platforms.find(|(_, p)| p.kind == Kind::Cloud).unwrap();
        let surface = cloud.home.y + PLAYER_SIZE.y / 2.0;
        let mut position = Vec2::new(cloud.home.x, surface - 50.0);
        let mut velocity = Vec2::new(0.0, 560.0);
        let mut player = Player::default();
        let run = |player: &mut Player, position: &mut Vec2, velocity: &mut Vec2, jump, frames| {
            for frame in 0..frames {
                let input = Input {
                    jump_pressed: jump && frame == 0,
                    jump_held: true,
                    ..default()
                };
                let time = frame as f32 / 60.0;
                advance(
                    player,
                    position,
                    velocity,
                    input,
                    &level,
                    &mut level.touched.clone(),
                    time,
                    1.0 / 60.0,
                );
            }
        };
        let mut wait = |player: &mut Player, jump, frames| {
            run(player, &mut position, &mut velocity, jump, frames);
            position.y - surface
        };
        assert!(wait(&mut player, false, 8) > 0.0, "il passe a travers");
        while !player.grounded {
            wait(&mut player, false, 1);
        }
        assert_eq!(player.riding, Some(index));
        assert!((-20.0..-10.0).contains(&wait(&mut player, false, 60)));
        // Il ressort d'un bond, et retombe dessus.
        assert!(wait(&mut player, true, 15) > 30.0);
        while !player.grounded {
            wait(&mut player, false, 1);
        }
        assert!(wait(&mut player, false, 80) > -CLOUD_DEPTH - 1.0);
        assert!(wait(&mut player, false, 60) < -60.0, "il aurait du tomber");
    }

    /// Du sol, on marche tout droit sur un nuage pose au meme niveau ; et on
    /// en revient en marchant, meme enfonce.
    #[test]
    fn clouds_beside_the_ground_need_no_jump() {
        let mut file = LevelFile::blank("Essai".into());
        for x in 20..24 {
            for y in 0..2 {
                file.paint(IVec2::new(x, y), '.').unwrap();
            }
            file.paint(IVec2::new(x, 1), '%').unwrap();
        }
        let level = Level::new(&file);
        for rate in [30, 60, 144] {
            let beside = |p: &&crate::hazard::Platform| {
                let left = p.home - Vec2::new(p.width / 2.0 + 16.0, 16.0);
                p.kind == Kind::Cloud && level.is_solid((left / TILE).floor().as_ivec2())
            };
            let cloud = level.platforms.iter().find(beside).unwrap();
            let edge = cloud.home.x - cloud.width / 2.0;
            let mut position = Vec2::new(edge - 40.0, cloud.home.y + PLAYER_SIZE.y / 2.0);
            let mut velocity = Vec2::ZERO;
            let mut player = Player::default();
            let mut walk = |direction, seconds: f32| {
                for _ in 0..(seconds * rate as f32) as usize {
                    let input = Input {
                        direction,
                        ..default()
                    };
                    let touched = &mut level.touched.clone();
                    let dt = 1.0 / rate as f32;
                    advance(
                        &mut player,
                        &mut position,
                        &mut velocity,
                        input,
                        &level,
                        touched,
                        0.0,
                        dt,
                    );
                }
                (position.x - edge, player.sunk)
            };
            let (x, _) = walk(1.0, 0.6);
            assert!(x > 40.0, "{rate} Hz : bloque a {x}");
            let (_, sunk) = walk(0.0, 0.5);
            assert!(sunk > 5.0, "{rate} Hz : {sunk}");
            let (x, sunk) = walk(-1.0, 0.8);
            assert!(x < -20.0 && sunk == 0.0, "{rate} Hz : retour a {x}");
        }
    }

    /// Il porte aussi longtemps, que l'ecran soit lent ou rapide.
    #[test]
    fn clouds_hold_at_any_frame_rate() {
        let level = Level::new(Levels::load().get(7).unwrap());
        // Au-dessus du vide : il ne doit pas retomber sur le sol.
        let over_void = |place: Vec2| {
            let cell = (place / TILE).floor().as_ivec2();
            (-crate::level::DEPTH..cell.y).all(|y| !level.is_solid(IVec2::new(cell.x, y)))
        };
        let mut platforms = level.platforms.iter();
        let cloud = platforms
            .find(|p| p.kind == Kind::Cloud && over_void(p.home))
            .unwrap();
        for rate in [30, 60, 75, 120, 144, 240, 500] {
            let mut position = cloud.home + Vec2::Y * (PLAYER_SIZE.y / 2.0 + 0.5);
            let mut velocity = Vec2::ZERO;
            let mut player = Player::default();
            let mut held = 0;
            for frame in 0..rate * 3 {
                let (time, dt) = (frame as f32 / rate as f32, 1.0 / rate as f32);
                let input = Input::default();
                advance(
                    &mut player,
                    &mut position,
                    &mut velocity,
                    input,
                    &level,
                    &mut level.touched.clone(),
                    time,
                    dt,
                );
                held += i32::from(player.grounded);
            }
            let held = held as f32 / rate as f32;
            assert!(
                (held - CLOUD_DEPTH / CLOUD_SINK).abs() < 0.1,
                "{rate} Hz : {held}"
            );
        }
    }

    /// Avance dans le vide pendant `frames` images, le dash appuye a la premiere.
    fn dash(player: &mut Player, position: &mut Vec2, frames: usize) -> bool {
        let level = Level::new(Levels::load().get(1).unwrap());
        let mut velocity = Vec2::ZERO;
        let mut dashed = false;
        for frame in 0..frames {
            let input = Input {
                dash_pressed: frame == 0,
                ..default()
            };
            let moved = advance(
                player,
                position,
                &mut velocity,
                input,
                &level,
                &mut level.touched.clone(),
                0.0,
                1.0 / 60.0,
            );
            dashed |= moved.dashed;
        }
        dashed
    }

    /// Immobile sur un geyser : un seul envol par jet.
    #[test]
    fn each_eruption_is_one_flight() {
        let level = Level::new(Levels::load().get(4).unwrap());
        let mut player = Player::default();
        let mut position = level.geysers[0].0;
        let mut velocity = Vec2::ZERO;
        let mut flights = 0;
        // Trois cycles de 3,6 secondes, a partir d'un moment calme : chaque
        // geyser est decale selon sa colonne.
        let calm = (0.5 - position.x / TILE * 0.37).rem_euclid(3.6);
        for frame in 0..648 {
            let moved = advance(
                &mut player,
                &mut position,
                &mut velocity,
                Input::default(),
                &level,
                &mut level.touched.clone(),
                calm + frame as f32 / 60.0,
                1.0 / 60.0,
            );
            flights += u32::from(moved.blown);
        }
        assert_eq!(flights, 3);
    }

    #[test]
    fn one_straight_dash_in_the_air() {
        let mut player = Player {
            air_dash: true,
            dashes: 2,
            ..default()
        };
        let start = Vec2::new(5.0 * TILE, 12.5 * TILE);
        let mut position = start;
        assert!(dash(&mut player, &mut position, 9));
        assert_eq!(position.y, start.y);
        let tiles = (position.x - start.x) / TILE;
        assert!((2.5..3.5).contains(&tiles), "{tiles} cases");
        // Il attend assez, mais n'a pas retouche le sol.
        dash(&mut player, &mut position, 40);
        assert!(!dash(&mut player, &mut position, 1));
        player.grounded = true;
        assert!(dash(&mut player, &mut position, 1));
        // Plus de charge : meme au sol, il faut trouver une flamme.
        dash(&mut player, &mut position, 40);
        player.grounded = true;
        assert!(!dash(&mut player, &mut position, 1));
        player.dashes += 1;
        player.grounded = true;
        assert!(dash(&mut player, &mut position, 1));
    }

    /// Un mur a gauche, et un autre deux cases plus loin si `right` est '#'.
    fn shaft(right: char) -> Level {
        let mut tiles = vec![format!("#..{right}...."); 13];
        tiles.push(format!("#P.{right}...F"));
        tiles.push("########".into());
        let json = serde_json::json!({ "name": "test", "tiles": tiles }).to_string();
        Level::new(&serde_json::from_str(&json).unwrap())
    }

    /// Pousse vers `side(image)` et appuie sur saut quand il touche un mur.
    fn climb(level: &Level, side: impl Fn(&Player) -> f32) -> f32 {
        let mut player = Player::default();
        let (mut position, mut velocity) = (level.spawn, Vec2::ZERO);
        let mut highest = position.y;
        for frame in 0..240 {
            let input = Input {
                direction: side(&player),
                jump_held: true,
                jump_pressed: frame == 5 || (frame > 20 && velocity.y < 60.0 && frame % 4 == 0),
                ..default()
            };
            advance(
                &mut player,
                &mut position,
                &mut velocity,
                input,
                level,
                &mut level.touched.clone(),
                0.0,
                1.0 / 60.0,
            );
            highest = highest.max(position.y);
        }
        (highest - level.spawn.y) / TILE
    }

    #[test]
    fn two_walls_are_climbed_but_not_one() {
        // D'un mur a l'autre : jusqu'en haut du puits.
        let zigzag = climb(
            &shaft('#'),
            |player| if player.facing_left { -1.0 } else { 1.0 },
        );
        assert!(zigzag > 9.0, "{zigzag} cases");
        // Toujours contre le meme mur : un seul saut de plus.
        let single = climb(&shaft('.'), |_| -1.0);
        assert!(single < 9.0, "{single} cases");
        println!("deux murs : {zigzag:.1} cases, un seul : {single:.1}");
    }

    /// Marche ou glisse, image par image. Donne ses places et ses vitesses.
    fn cross(level: &Level, x: f32, direction: f32, glide: bool, dt: f32) -> Vec<(Vec2, Player)> {
        let mut player = Player::default();
        let mut position = Vec2::new(x * TILE, 2.0 * TILE + PLAYER_SIZE.y / 2.0);
        let mut heights = (3..level.height).rev();
        let slope = |y| level.slope(Vec2::new(position.x, y as f32 * TILE));
        if let Some(slope) = heights.find_map(slope) {
            position.y = slope.top + PLAYER_SIZE.y / 2.0;
        }
        let mut velocity = Vec2::ZERO;
        let mut path = Vec::new();
        for frame in 0..(4.0 / dt) as usize {
            let input = Input {
                direction: if glide { 0.0 } else { direction },
                pound_pressed: glide && frame == 2,
                ..default()
            };
            let mut touched = level.touched.clone();
            let time = frame as f32 * dt;
            advance(
                &mut player,
                &mut position,
                &mut velocity,
                input,
                level,
                &mut touched,
                time,
                dt,
            );
            path.push((position, player.clone()));
            if (position.x / TILE - x).abs() > 12.0 {
                break; // un trou attend plus loin
            }
        }
        path
    }

    /// On monte et on descend les collines sans a-coups ni petits sauts.
    #[test]
    fn hills_are_smooth() {
        let level = Level::new(Levels::load().get(2).unwrap());
        for dt in [1.0 / 30.0, 1.0 / 60.0, 1.0 / 144.0] {
            for (start, direction) in [(27.0, 1.0), (41.0, -1.0), (354.0, 1.0), (390.0, -1.0)] {
                let path = cross(&level, start, direction, false, dt);
                let mut high = 0.0_f32;
                for pair in path[2..].windows(2) {
                    let (before, (now, player)) = (pair[0].0, &pair[1]);
                    let step = *now - before;
                    assert!(player.grounded, "{start} {direction} {dt} : {now}");
                    assert!(step.y.abs() <= step.x.abs() + 0.1, "{now} : {step}");
                    assert!(step.x * direction >= 0.0);
                    high = high.max(now.y);
                }
                let wanted = if start > 200.0 { 10.0 } else { 5.0 } * TILE;
                assert!(high > wanted + PLAYER_SIZE.y / 2.0 - 10.0, "{high}");
                let end = path.last().unwrap().0;
                assert!((end.x / TILE - start).abs() > 9.0, "{end}");
            }
        }
    }

    /// Glisser vers la droite sans rien toucher : aucune pente ne mene droit
    /// dans un trou ou sur des piques.
    #[test]
    fn slopes_are_safe_to_slide() {
        let levels = Levels::load();
        let mut count = 0;
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            for x in level.slopes_to_the_right() {
                count += 1;
                let path = cross(&level, x as f32 + 0.1, 0.0, true, 1.0 / 60.0);
                assert!(path[5].1.gliding, "niveau {number}, colonne {x}");
                for (place, _) in path.iter().take_while(|(_, player)| player.gliding) {
                    let hurt = level.hazards.iter().any(|hazard| {
                        let area = hazard.area(0.0);
                        area.is_some_and(|(center, size)| {
                            overlaps(*place, PLAYER_SIZE, center, size)
                        })
                    });
                    assert!(
                        place.y > 2.0 * TILE && !hurt,
                        "niveau {number}, colonne {x} : {place}"
                    );
                }
            }
        }
        assert!(count > 0);
    }

    /// Dans tous les mondes, meme ceux dont les niveaux n'ont pas de pentes : le
    /// joueur peut en poser dans l'editeur.
    #[test]
    fn he_slides_in_every_world() {
        let themes = Theme::DIMENSIONS.map(|(theme, _)| theme);
        for theme in [Theme::Meadow, Theme::Cave].into_iter().chain(themes) {
            let mut file = LevelFile::blank("Essai".into());
            file.set_theme(theme);
            for x in 36..=41 {
                for y in 2..=3 {
                    let symbol = match x + y {
                        ..43 => '#',
                        43 => '|',
                        _ => '.',
                    };
                    file.paint(IVec2::new(x, y), symbol).unwrap();
                }
            }
            assert_eq!(file.problem(), None, "{theme:?}");
            let path = cross(&Level::new(&file), 40.1, 0.0, true, 1.0 / 60.0);
            let slides = path.iter().any(|(_, player)| player.gliding);
            // Sous l'eau, il nage.
            assert_eq!(slides, theme != Theme::Ocean, "{theme:?}");
        }
    }

    #[test]
    fn strikes_pay_more_and_more() {
        let mut player = Player {
            downhill: 1.0,
            ..default()
        };
        for _ in 0..2 {
            player.glide(&mut Vec2::default());
            assert_eq!([(); 3].map(|()| player.strike()), [1, 2, 3]);
        }
    }

    #[test]
    fn he_slides_down_then_gets_up() {
        let level = Level::new(Levels::load().get(2).unwrap());
        for (start, side) in [(384.6, 1.0), (361.3, -1.0)] {
            for dt in [1.0 / 30.0, 1.0 / 144.0] {
                let path = cross(&level, start, 0.0, true, dt);
                assert!(path.iter().all(|(_, player)| player.grounded));
                let mut gliding = path.iter().filter(|(_, player)| player.gliding);
                assert!(gliding.clone().all(|(_, player)| player.is_charging()));
                assert_eq!(gliding.next().unwrap().1.facing_left, side < 0.0);
                let fastest = path
                    .windows(2)
                    .map(|pair| (pair[1].0.x - pair[0].0.x) * side / dt)
                    .fold(0.0, f32::max);
                assert!(fastest > RUN_SPEED * 1.2, "{fastest}");
                let (end, player) = path.last().unwrap();
                assert!(
                    !player.gliding && (end.x / TILE - start) * side > 5.0,
                    "{end}"
                );
            }
        }
        // Sur du plat, rien ne se passe.
        let path = cross(&level, 42.0, 0.0, true, 1.0 / 60.0);
        assert!(path.iter().all(|(_, player)| !player.gliding));
    }

    #[test]
    fn a_head_bump_breaks_one_brick() {
        let mut tiles = vec!["........".to_string(); 9];
        tiles.extend(["BB......", "BB......", "........", "P......F"].map(String::from));
        tiles.extend(vec!["########".to_string(); 2]);
        let json = serde_json::json!({ "name": "test", "tiles": tiles }).to_string();
        let mut level = Level::new(&serde_json::from_str(&json).unwrap());
        let mut player = Player::default();
        let mut position = level.spawn;
        let mut velocity = Vec2::ZERO;
        let mut broken = Vec::new();
        for frame in 0..90 {
            let input = Input {
                jump_pressed: frame == 10,
                jump_held: true,
                ..default()
            };
            let moved = advance(
                &mut player,
                &mut position,
                &mut velocity,
                input,
                &level,
                &mut level.touched.clone(),
                0.0,
                1.0 / 60.0,
            );
            for cell in moved.smashed {
                assert!(level.solid(cell) == 'B' && velocity.y <= 0.0);
                level.break_brick(cell);
                broken.push(cell);
            }
        }
        // Celle du bas seulement : elle arrete le saut.
        assert_eq!(broken, [IVec2::new(0, 4)]);
        assert!(player.grounded);
    }

    #[test]
    fn pound_breaks_bricks_until_the_ground() {
        let mut tiles = vec!["........".to_string(); 9];
        tiles.extend(["P......F", "BB......", "BB......", "........"].map(String::from));
        tiles.extend(vec!["########".to_string(); 2]);
        let json = serde_json::json!({ "name": "test", "tiles": tiles }).to_string();
        let mut level = Level::new(&serde_json::from_str(&json).unwrap());
        let mut player = Player::default();
        // A cheval sur les deux colonnes de briques.
        let mut position = Vec2::new(TILE, level.spawn.y + 2.0 * TILE);
        let mut velocity = Vec2::ZERO;
        let (mut broken, mut landed) = (0, false);
        for frame in 0..60 {
            let input = Input {
                pound_pressed: frame == 0,
                ..default()
            };
            let moved = advance(
                &mut player,
                &mut position,
                &mut velocity,
                input,
                &level,
                &mut level.touched.clone(),
                0.0,
                1.0 / 60.0,
            );
            for cell in moved.smashed {
                level.break_brick(cell);
                broken += 1;
            }
            landed |= moved.landed;
        }
        assert_eq!((broken, landed), (4, true));
        assert!(position.y < 3.0 * TILE && player.grounded);
    }
}
