//! Les pieges. Leur position ne depend que du temps passe dans le niveau :
//! ils sont donc previsibles, pour le joueur comme pour le solveur.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::{
    access::{Notice, What},
    art::{Art, LOOP, gadget, platform},
    ghost,
    level::{SEA_LEVEL, Theme},
    physics::TILE,
    scrap::Ride,
    switch::is_summoned,
    times::LevelTime,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Trap {
    Lava,
    FloorSpikes,
    /// Les piques du desert, hautes de deux cases.
    Cactus,
    CeilingSpikes,
    /// Un oursin, pose au fond de l'eau.
    Urchin,
    /// Saute hors de la lave.
    Fireball,
    /// Va et vient a l'horizontale.
    Saw,
    /// S'ecrase au sol, `drop` plus bas, puis remonte.
    Crusher {
        drop: f32,
    },
    /// Tombe du ciel jusqu'a `drop` plus bas.
    Meteor {
        drop: f32,
    },
    /// Monte et descend.
    Jelly,
    /// Nage sous la surface, puis bondit hors de la mer, `reach` de chaque
    /// cote ; il repart dans l'autre sens. On l'ecrase en sautant dessus.
    Piranha {
        reach: f32,
    },
    /// Un canon : son boulet part vers la gauche (-1) ou la droite (1), et
    /// disparait `range` plus loin.
    /// Celui du pic gele tire un bloc de glace, qu'on casse en sautant dessus.
    Cannon {
        side: f32,
        range: f32,
        ice: bool,
    },
    /// Les rouleaux du broyeur : voir scrap.rs.
    Grinder,
    /// La ferraille qu'un tapis lui apporte.
    Scrap(Ride),
    /// S'allume par intermittence, sur `length` vers le bas.
    Laser {
        length: f32,
    },
}

/// Tue le heros au contact.
#[derive(Component, Clone, Copy)]
pub struct Hazard {
    pub trap: Trap,
    /// Centre de sa case dans le niveau.
    pub home: Vec2,
}

/// Duree du cycle d'une presse, et les instants ou elle tombe, touche le sol,
/// puis remonte.
const CRUSH_CYCLE: f32 = 3.0;
const CRUSH_FALL: f32 = 1.3;
const CRUSH_IMPACT: f32 = 1.55;
const CRUSH_RISE: f32 = 2.0;

/// Un piranha nage, puis bondit : la duree du tout, et du bond.
const FISH_CYCLE: f32 = 3.6;
const FISH_LEAP: f32 = 1.3;
/// Il se ramasse un instant avant : on le voit venir.
const FISH_CROUCH: f32 = 0.5;
const FISH_HEIGHT: f32 = 5.4 * TILE;
/// Sa plus longue traversee, de chaque cote de sa case, en cases.
pub const FISH_REACH: f32 = 2.5;

/// Un canon tire toutes les `SHOT_CYCLE` secondes.
const SHOT_CYCLE: f32 = 3.0;
const SHOT_SPEED: f32 = 190.0;
const ICE_SPEED: f32 = 165.0;
/// Le boulet n'est visible qu'une fois sorti du canon.
const MUZZLE: f32 = 18.0;
/// La plus longue portee, en cases : le boulet disparait avant le suivant.
pub const SHOT_REACH: i32 = 15;

/// Une boule de feu saute, puis attend sous la lave.
const FIREBALL_CYCLE: f32 = 2.5;
const METEOR_SPEED: f32 = 330.0;
/// Un laser, et le moment ou son rayon pale previent.
const LASER_CYCLE: f32 = 2.8;
const LASER_WARNS: f32 = 1.1;

/// Le temps entre deux meteorites.
fn meteor_cycle(drop: f32) -> f32 {
    drop / METEOR_SPEED + 1.3
}

/// Ou est un piege a un instant donne.
pub struct Pose {
    pub center: Vec2,
    pub alpha: f32,
    pub deadly: bool,
}

impl Hazard {
    /// Tue aussi pendant l'invincibilite. Seule l'etoile en protege.
    pub fn always(&self) -> bool {
        matches!(self.trap, Trap::Lava | Trap::Grinder)
    }

    /// Le renard prend feu, au lieu d'etre assomme.
    pub fn burns(&self) -> bool {
        matches!(
            self.trap,
            Trap::Lava | Trap::Fireball | Trap::Meteor { .. } | Trap::Laser { .. }
        )
    }

    /// Decalage selon la colonne : les pieges voisins alternent.
    pub fn clock(&self, time: f32) -> f32 {
        time + self.home.x / TILE * 0.37
    }

    /// La case du sol ou une presse vient de s'ecraser, entre ces deux instants.
    pub fn impact(&self, before: f32, now: f32) -> Option<Vec2> {
        let Trap::Crusher { drop } = self.trap else {
            return None;
        };
        let falls = |time| ((self.clock(time) - CRUSH_IMPACT) / CRUSH_CYCLE).floor();
        (falls(now) > falls(before)).then_some(self.home - Vec2::Y * (drop + TILE))
    }

    /// Ou ce morceau de ferraille vient d'etre broye, entre ces deux instants.
    pub fn crunch(&self, before: f32, now: f32) -> Option<Vec2> {
        let Trap::Scrap(ride) = self.trap else {
            return None;
        };
        let place = ride.crunch(self.clock(before), self.clock(now))?;
        Some(self.home + place)
    }

    /// La bouche d'un canon qui vient de tirer, entre ces deux instants.
    pub fn shot(&self, before: f32, now: f32) -> Option<Vec2> {
        let Trap::Cannon { side, .. } = self.trap else {
            return None;
        };
        let shots = |time| (self.clock(time) / SHOT_CYCLE).floor();
        (shots(now) > shots(before)).then_some(self.home + Vec2::X * side * MUZZLE)
    }

    /// Peut-on casser son tir, ou ecraser ce poisson ?
    pub fn breakable(&self) -> bool {
        self.is_piranha() || matches!(self.trap, Trap::Cannon { ice: true, .. })
    }

    pub fn is_piranha(&self) -> bool {
        matches!(self.trap, Trap::Piranha { .. })
    }

    /// Le sens de ce bond : 1 vers la droite, et ou il en est (en secondes).
    fn swim(&self, time: f32) -> (f32, f32) {
        let clock = self.clock(time);
        let side = if (clock / FISH_CYCLE).floor() as i32 % 2 == 0 {
            1.0
        } else {
            -1.0
        };
        (side, clock.rem_euclid(FISH_CYCLE))
    }

    /// L'inclinaison d'un piranha, et s'il regarde a gauche.
    fn heading(&self, time: f32) -> Option<(f32, bool)> {
        if !self.is_piranha() {
            return None;
        }
        let (side, _) = self.swim(time);
        let way = self.pose(time + 0.005).center - self.pose(time - 0.005).center;
        let steep = way.y.atan2(way.x.abs() + 0.3);
        Some((side * steep, side < 0.0))
    }

    /// L'endroit ou un piranha vient de traverser la surface.
    pub fn surfaces(&self, before: f32, now: f32) -> Option<Vec2> {
        if !self.is_piranha() || now <= before {
            return None;
        }
        let (old, new) = (self.pose(before).center, self.pose(now).center);
        let crossed = (old.y > SEA_LEVEL) != (new.y > SEA_LEVEL);
        crossed.then_some(Vec2::new(new.x, SEA_LEVEL))
    }

    /// Ces deux instants sont-ils ceux du meme tir ?
    pub fn same_shot(&self, a: f32, b: f32) -> bool {
        if self.is_piranha() {
            // Ecrase, il manque aussi le bond suivant.
            let leap = |time| (self.clock(time) / FISH_CYCLE).floor();
            return (0.0..=1.0).contains(&(leap(b) - leap(a)));
        }
        let shot = |time| (self.clock(time) / SHOT_CYCLE).floor();
        shot(a) == shot(b)
    }

    /// L'endroit ou un bloc de glace vient de finir sa course, entre ces deux
    /// instants.
    pub fn crash(&self, before: f32, now: f32) -> Option<Vec2> {
        let Trap::Cannon {
            side,
            range,
            ice: true,
        } = self.trap
        else {
            return None;
        };
        let ends = |time| ((self.clock(time) - range / ICE_SPEED) / SHOT_CYCLE).floor();
        (ends(now) > ends(before)).then_some(self.home + Vec2::X * side * range)
    }

    /// Ce piege vient-il de se declencher, entre ces deux instants ? Pour ceux
    /// qui ne font pas de bruit. Le rayon pale d'un laser previent deja.
    fn alarm(&self, before: f32, now: f32) -> Option<Notice> {
        let (what, place, start, cycle) = match self.trap {
            Trap::Fireball => (What::Fireball, self.home, 0.0, FIREBALL_CYCLE),
            Trap::Meteor { drop } => (What::Meteor, self.home, 0.0, meteor_cycle(drop)),
            Trap::Laser { .. } => {
                let place = self.pose(now).center;
                (What::Laser, place, LASER_WARNS, LASER_CYCLE)
            }
            _ => return None,
        };
        let turns = |time| ((self.clock(time) - start) / cycle).floor();
        (turns(now) > turns(before)).then_some(Notice::at(what, place))
    }

    /// Plus loin que ca sur les cotes, il ne peut toucher personne. Pour le
    /// solveur.
    pub fn reach(&self) -> f32 {
        match self.trap {
            Trap::Cannon { range, .. } => range + 2.0 * TILE,
            Trap::Scrap(ride) => ride.length + 2.0 * TILE,
            _ => 5.0 * TILE,
        }
    }

    pub fn pose(&self, time: f32) -> Pose {
        let clock = self.clock(time);
        let mut pose = Pose {
            center: self.home,
            alpha: 1.0,
            deadly: true,
        };
        match self.trap {
            Trap::Lava
            | Trap::FloorSpikes
            | Trap::Cactus
            | Trap::CeilingSpikes
            | Trap::Urchin
            | Trap::Grinder => {}
            Trap::Scrap(ride) => {
                let place = ride.place(clock);
                pose.center += place.unwrap_or(Vec2::ZERO);
                pose.deadly = ride.is_deadly(clock);
                pose.alpha = if place.is_some() { 1.0 } else { 0.0 };
            }
            Trap::Fireball => {
                // Une parabole, puis un repos sous la lave.
                let t = (clock % FIREBALL_CYCLE / 1.3).min(1.0);
                pose.center.y += TILE * (20.0 * t * (1.0 - t) - 0.5);
            }
            Trap::Saw => pose.center.x += SWAY * (clock * 2.0).sin(),
            Trap::Jelly => pose.center.y += SWAY * (clock * 1.3).sin(),
            Trap::Piranha { reach } => {
                let (side, t) = self.swim(time);
                let swims = FISH_CYCLE - FISH_LEAP;
                if t < swims {
                    pose.center.x -= side * reach;
                    pose.center.y += 2.0 * (t * TAU / swims).sin();
                    let ready = ((t - swims + FISH_CROUCH) / FISH_CROUCH).max(0.0);
                    pose.center.x += 2.0 * (t * 40.0).sin() * ready;
                } else {
                    let way = (t - swims) / FISH_LEAP;
                    pose.center.x += side * reach * (2.0 * way - 1.0);
                    pose.center.y += FISH_HEIGHT * 4.0 * way * (1.0 - way);
                }
            }
            Trap::Crusher { drop } => {
                let fall = match clock % CRUSH_CYCLE {
                    t if t < CRUSH_FALL => 0.0,
                    t if t < CRUSH_IMPACT => {
                        ((t - CRUSH_FALL) / (CRUSH_IMPACT - CRUSH_FALL)).powi(2)
                    }
                    t if t < CRUSH_RISE => 1.0,
                    t => CRUSH_CYCLE - t,
                };
                pose.center.y -= PRESS_HANG + drop * fall;
            }
            Trap::Meteor { drop } => {
                let fallen = clock % meteor_cycle(drop) * METEOR_SPEED;
                pose.center.y -= fallen;
                pose.deadly = fallen < drop;
                pose.alpha = if pose.deadly { 1.0 } else { 0.0 };
            }
            Trap::Cannon { side, range, ice } => {
                let (speed, height) = if ice {
                    (ICE_SPEED, 0.0)
                } else {
                    (SHOT_SPEED, 4.0)
                };
                let flown = clock % SHOT_CYCLE * speed;
                pose.center += Vec2::new(side * flown.min(range), height);
                pose.deadly = (MUZZLE..range).contains(&flown);
                pose.alpha = if pose.deadly { 1.0 } else { 0.0 };
            }
            Trap::Laser { length } => {
                pose.center.y -= (TILE + length) / 2.0;
                let t = clock % LASER_CYCLE;
                pose.deadly = t > 1.6;
                // Un rayon pale previent avant l'allumage.
                pose.alpha = match t {
                    t if t > 1.6 => 1.0,
                    t if t > LASER_WARNS => 0.25,
                    _ => 0.0,
                };
            }
        }
        pose
    }

    /// Zone mortelle (centre, taille), plus petite que l'image pour rester juste.
    pub fn area(&self, time: f32) -> Option<(Vec2, Vec2)> {
        let pose = self.pose(time);
        let (offset, size) = match self.trap {
            Trap::Lava => (-6.0, Vec2::new(TILE, 20.0)),
            Trap::FloorSpikes => (-8.0, Vec2::new(22.0, 16.0)),
            Trap::Cactus => (10.0, Vec2::new(22.0, 52.0)),
            Trap::CeilingSpikes => (8.0, Vec2::new(22.0, 16.0)),
            Trap::Urchin => (-5.0, Vec2::new(26.0, 22.0)),
            Trap::Fireball => (0.0, Vec2::splat(18.0)),
            Trap::Saw => (0.0, Vec2::splat(22.0)),
            Trap::Crusher { .. } => (0.0, PRESS - Vec2::new(6.0, 2.0)),
            Trap::Meteor { .. } => (-3.0, Vec2::splat(18.0)),
            Trap::Cannon { ice: true, .. } => (-3.0, Vec2::new(22.0, 24.0)),
            Trap::Cannon { .. } => (0.0, Vec2::splat(14.0)),
            Trap::Jelly => (0.0, Vec2::new(20.0, 22.0)),
            Trap::Piranha { .. } => (0.0, Vec2::new(24.0, 22.0)),
            Trap::Laser { length } => (0.0, Vec2::new(8.0, length)),
            Trap::Grinder => (-2.0, Vec2::new(TILE, 24.0)),
            Trap::Scrap(_) => (-3.0, Vec2::new(20.0, 22.0)),
        };
        pose.deadly
            .then_some((pose.center + Vec2::Y * offset, size))
    }
}

/// Annonce les pieges silencieux qui se declenchent.
pub fn trap_alarms(
    time: Res<LevelTime>,
    level: Res<crate::level::Level>,
    mut before: Local<f32>,
    mut notices: MessageWriter<Notice>,
) {
    let now = time.seconds();
    let alarms = level.hazards.iter();
    notices.write_batch(alarms.filter_map(|hazard| hazard.alarm(*before, now)));
    *before = now;
}

pub fn hazard_movement(
    time: Res<LevelTime>,
    level: Res<crate::level::Level>,
    mut hazards: Query<(&Hazard, &mut Transform, &mut Sprite)>,
) {
    for (hazard, mut transform, mut sprite) in &mut hazards {
        let pose = hazard.pose(time.seconds());
        // La queue de flamme est toujours a l'arriere.
        if hazard.trap == Trap::Fireball {
            sprite.flip_y = pose.center.y < transform.translation.y;
        }
        transform.translation.x = pose.center.x;
        transform.translation.y = pose.center.y;
        if let Some((tilt, left)) = hazard.heading(time.seconds()) {
            transform.rotation = Quat::from_rotation_z(tilt);
            sprite.flip_x = left;
        }
        let broken = level.is_shattered(hazard, time.seconds());
        sprite
            .color
            .set_alpha(if broken { 0.0 } else { pose.alpha });
    }
}

/// Dans l'editeur, rien ne bouge : chaque piege est dans sa case.
pub fn settle_hazards(
    mut hazards: Query<(&Hazard, &mut Transform, &mut Sprite), Without<Rod>>,
    mut rods: Query<(&Rod, &mut Transform, &mut Sprite)>,
) {
    for (hazard, mut transform, mut sprite) in &mut hazards {
        let (shift, alpha) = match hazard.trap {
            // Juste au-dessus de sa lave.
            Trap::Fireball => (0.8 * TILE, 1.0),
            Trap::Laser { length } => (-(TILE + length) / 2.0, 0.3),
            // On voit deja le canon.
            Trap::Cannon { .. } | Trap::Scrap(_) => (0.0, 0.0),
            // Un peu sortie, pour qu'on voie son verin.
            Trap::Crusher { drop } => (-PRESS_HANG - still_drop(drop), 1.0),
            _ => (0.0, 1.0),
        };
        transform.translation.x = hazard.home.x;
        transform.translation.y = hazard.home.y + shift;
        sprite.color.set_alpha(alpha);
    }
    for (Rod(hazard), mut transform, mut sprite) in &mut rods {
        let Trap::Crusher { drop } = hazard.trap else {
            continue;
        };
        let (size, middle) = rod(hazard.home, PRESS_HANG + still_drop(drop));
        transform.translation.y = middle;
        sprite.custom_size = Some(size);
    }
}

/// De combien une presse est descendue, dans l'editeur.
fn still_drop(drop: f32) -> f32 {
    drop.min(TILE)
}

/// La taille du verin et la hauteur de son milieu : du plafond au milieu de la
/// presse, qui cache le bout. Elle est `down` plus bas que sa case.
fn rod(home: Vec2, down: f32) -> (Vec2, f32) {
    let length = down + TILE / 2.0;
    let size = Vec2::new(PRESS.x, length);
    (size, home.y + (TILE - length) / 2.0)
}

/// La presse et son verin, pour l'editeur, si elle etait ici.
pub fn press_preview(art: &Art, theme: Theme, home: Vec2, drop: f32) -> [(Sprite, Vec3); 2] {
    let down = PRESS_HANG + still_drop(drop);
    let (size, middle) = rod(home, down);
    let rod = Sprite {
        custom_size: Some(size),
        ..art.crusher.sprite(press_first(theme) + PRESS_FRAMES)
    };
    [
        (rod, Vec3::new(home.x, middle, 0.0)),
        (
            press_sprite(art, theme),
            Vec3::new(home.x, home.y - down, 0.1),
        ),
    ]
}

pub fn settle_platforms(
    level: Res<crate::level::Level>,
    mut tiles: Query<(&PlatformTile, &mut Transform, &mut Sprite)>,
) {
    for (tile, mut transform, mut sprite) in &mut tiles {
        let platform = &level.platforms[tile.index];
        let image = (still_row(platform.kind) + tile.part) * LOOP;
        if let Some(atlas) = &mut sprite.texture_atlas
            && atlas.index != image
        {
            atlas.index = image;
        }
        transform.translation.x = platform.home.x + tile.offset;
        transform.translation.y = platform.home.y - TILE / 2.0;
    }
}

/// Dans l'editeur, chaque plateforme se reconnait : les deux clignotantes sont
/// allumees.
fn still_row(kind: Kind) -> usize {
    let time = if kind == Kind::Blink(false) {
        BLINK
    } else {
        0.0
    };
    platform_look(kind, time, INTACT).row
}

/// Le trajet de ce qui bouge, pour l'editeur : son milieu, et jusqu'ou il va de
/// chaque cote.
pub fn paths(level: &crate::level::Level) -> impl Iterator<Item = (Vec2, Vec2)> {
    let hazards = level.hazards.iter().filter_map(|hazard| {
        let reach = match hazard.trap {
            Trap::Saw => Vec2::X * SWAY,
            Trap::Jelly => Vec2::Y * SWAY,
            Trap::Piranha { reach } => Vec2::X * reach,
            Trap::Scrap(ride) if ride.turn == 0 && ride.way != 0.0 => {
                let middle = Vec2::new(ride.way * ride.length / 2.0, -ride.drop);
                return Some((hazard.home + middle, Vec2::X * ride.length / 2.0));
            }
            // Du plafond jusqu'ou ses dents tapent.
            Trap::Crusher { drop } => {
                let reach = Vec2::Y * (PRESS.y + drop) / 2.0;
                return Some((hazard.home + Vec2::Y * TILE / 2.0 - reach, reach));
            }
            _ => return None,
        };
        Some((hazard.home, reach))
    });
    let platforms = level.platforms.iter().enumerate();
    let platforms = platforms.filter_map(|(index, platform)| {
        let reach = match platform.kind {
            Kind::Pulley(_) => {
                let (low, high) = crate::pulley::reach(level, index)?;
                let middle = platform.home + Vec2::Y * (low + high - TILE) / 2.0;
                return Some((middle, Vec2::Y * (high - low) / 2.0));
            }
            Kind::Slide => Vec2::X * SWAY,
            Kind::Lift => Vec2::Y * LIFT,
            _ => return None,
        };
        Some((platform.home - Vec2::Y * TILE / 2.0, reach))
    });
    let ghosts = level.ghosts.iter();
    let ghosts = ghosts.map(|ghost| (ghost.home, Vec2::X * ghost::SWAY.x));
    hazards.chain(ghosts).chain(platforms)
}

/// Jusqu'ou va, de chaque cote, ce qui se balance ; et une plateforme qui monte.
const SWAY: f32 = 2.5 * TILE;
const LIFT: f32 = 2.0 * TILE;

/// Les plateformes qu'on traverse par dessous.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Slide,
    Lift,
    /// Le dos d'une baleine : il monte et descend a peine.
    Whale,
    /// S'effondre apres le premier pas, puis revient.
    Crumble,
    /// On s'y enfonce doucement, puis on passe a travers (voir player.rs).
    Cloud,
    /// Presente une fois sur deux ; `true` et `false` alternent.
    Blink(bool),
    /// Pendue a une poulie : son numero, si elle a trouve l'autre plateforme.
    /// `Level::platform_top` dit ou elle est (voir pulley.rs).
    Pulley(Option<usize>),
    /// Appelee par une dalle : son numero (voir switch.rs).
    Summoned(Option<usize>),
}

/// Valeur de `touched` pour une plateforme intacte.
pub const INTACT: f32 = -100.0;
const CRUMBLE_DELAY: f32 = 0.5;
const CRUMBLE_BACK: f32 = 3.0;
const BLINK: f32 = 1.8;

#[derive(Clone, Copy)]
pub struct Platform {
    pub kind: Kind,
    /// Milieu du bord superieur, au repos.
    pub home: Vec2,
    pub width: f32,
}

impl Platform {
    /// Milieu du bord superieur a cet instant, meme si elle est absente.
    pub fn top(&self, time: f32) -> Vec2 {
        let shift = self.home.x / TILE * 0.4;
        match self.kind {
            Kind::Slide => self.home + Vec2::X * SWAY * (time * TAU / 5.0 + shift).sin(),
            Kind::Lift => self.home + Vec2::Y * LIFT * (time * TAU / 4.5 + shift).sin(),
            Kind::Whale => self.home + Vec2::Y * 4.0 * (time * 1.6 + shift).sin(),
            Kind::Crumble | Kind::Cloud | Kind::Blink(_) | Kind::Pulley(_) | Kind::Summoned(_) => {
                self.home
            }
        }
    }

    /// `touched` : quand on a marche dessus pour la derniere fois.
    pub fn present(&self, time: f32, touched: f32) -> bool {
        match self.kind {
            Kind::Slide | Kind::Lift | Kind::Whale | Kind::Cloud | Kind::Pulley(_) => true,
            Kind::Crumble => !(CRUMBLE_DELAY..CRUMBLE_BACK).contains(&(time - touched)),
            Kind::Blink(first) => kind_present(first, time),
            Kind::Summoned(_) => is_summoned(touched),
        }
    }

    /// Un pas fait trembler une plateforme fragile, sauf si elle tremble deja.
    pub fn step_on(&self, time: f32, touched: &mut f32) {
        if self.kind == Kind::Crumble && time - *touched >= CRUMBLE_BACK {
            *touched = time;
        }
    }
}

/// Un ressort qui vient de lancer le heros, et depuis combien de temps.
#[derive(Component, Default)]
pub struct Spring(f32);

/// Duree de chaque etape de son rebond.
const SPRING_STEP: f32 = 0.08;
/// Etire, ecrase, etire un peu, ecrase un peu, puis au repos.
const SPRING_STEPS: [usize; 5] = [1, 2, 3, 4, 0];

pub fn animate_springs(
    mut commands: Commands,
    time: Res<Time>,
    mut springs: Query<(Entity, &mut Spring, &mut Sprite)>,
) {
    for (entity, mut spring, mut sprite) in &mut springs {
        let step = (spring.0 / SPRING_STEP) as usize;
        let last = SPRING_STEPS.len() - 1;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = SPRING_STEPS[step.min(last)];
        }
        if step >= last {
            commands.entity(entity).remove::<Spring>();
        }
        spring.0 += time.delta_secs();
    }
}

/// L'image d'une case de plateforme : son numero, et son decalage horizontal.
#[derive(Component)]
pub struct PlatformTile {
    pub index: usize,
    pub offset: f32,
    /// Voir `platform_part`.
    pub part: usize,
}

/// Le bout gauche, le milieu ou le bout droit d'une plateforme de `count`
/// cases ; ou les deux bouts a la fois.
pub fn platform_part(i: usize, count: usize) -> usize {
    match i {
        _ if count == 1 => platform::ALONE,
        0 => 0,
        i if i + 1 == count => 2,
        _ => 1,
    }
}

/// Une plateforme clignotante ne fait qu'une case : elle se colle a ses
/// voisines de la meme couleur. Une dalle, elle, tombe toute seule.
pub fn blink_part(platforms: &[Platform], one: &Platform) -> usize {
    let near = |side: f32| {
        let place = one.home + Vec2::X * side * TILE;
        let mut others = platforms.iter();
        others.any(|other| other.kind == one.kind && other.home.distance(place) < 1.0)
    };
    match (near(-1.0), near(1.0)) {
        (false, true) => 0,
        (true, true) => 1,
        (true, false) => 2,
        (false, false) => platform::ALONE,
    }
}

/// Le temps que met une dalle a tomber, puis a revenir.
const FALL_TIME: f32 = 0.6;
const RETURN_TIME: f32 = 0.35;

/// L'aspect d'une plateforme a cet instant.
#[derive(Debug, PartialEq)]
struct PlatformLook {
    /// Sa premiere ligne dans platforms.png, et sa colonne.
    row: usize,
    frame: usize,
    alpha: f32,
    /// De combien elle est decalee.
    shift: Vec2,
}

fn platform_look(kind: Kind, time: f32, touched: f32) -> PlatformLook {
    let turn = |fps: f32| (time * fps) as usize % LOOP;
    let look = |row, frame| PlatformLook {
        row,
        frame,
        alpha: 1.0,
        shift: Vec2::ZERO,
    };
    match kind {
        Kind::Slide | Kind::Whale | Kind::Cloud | Kind::Pulley(_) | Kind::Summoned(_) => {
            look(platform::SLIDE, turn(12.0))
        }
        Kind::Lift => look(platform::LIFT, turn(14.0)),
        Kind::Crumble => {
            let since = time - touched;
            let back = since - CRUMBLE_BACK;
            let last = platform::CRACKS - 1;
            if (0.0..CRUMBLE_DELAY).contains(&since) {
                // Elle tremble et se fend de plus en plus.
                let crack = 1 + (since / CRUMBLE_DELAY * last as f32) as usize;
                PlatformLook {
                    shift: Vec2::X * (time * 70.0).sin() * 2.0,
                    ..look(platform::CRUMBLE, crack.min(last))
                }
            } else if (CRUMBLE_DELAY..CRUMBLE_BACK).contains(&since) {
                let fall = since - CRUMBLE_DELAY;
                PlatformLook {
                    alpha: (2.0 * (1.0 - fall / FALL_TIME)).clamp(0.0, 1.0),
                    shift: Vec2::NEG_Y * 450.0 * fall.min(FALL_TIME).powi(2),
                    ..look(platform::CRUMBLE, last)
                }
            } else {
                PlatformLook {
                    alpha: (0.4 + 0.6 * back / RETURN_TIME).clamp(0.4, 1.0),
                    ..look(platform::CRUMBLE, 0)
                }
            }
        }
        Kind::Blink(first) => {
            // Elle vacille juste avant de s'eteindre ; ses bornes restent.
            let ends = time % BLINK > BLINK - 0.5 && time % 0.16 < 0.08;
            if kind_present(first, time) && !ends {
                let color = usize::from(!first) * platform::PARTS;
                look(platform::BLINK + color, turn(12.0))
            } else {
                look(platform::CRUMBLE, platform::GHOST + usize::from(!first))
            }
        }
    }
}

/// Est-ce le tour de cette moitie des plateformes clignotantes ?
fn kind_present(first: bool, time: f32) -> bool {
    ((time / BLINK) as u32).is_multiple_of(2) == first
}

/// L'image d'un canon, avec son piege.
#[derive(Component)]
pub struct Gun(pub Hazard);

/// Les images de cannon.png et ice_cannon.png : repos, meche (deux), eclair (deux), recul,
/// retour. Elles debordent de la case, vers l'avant pour l'eclair.
pub const GUN_FRAMES: usize = 7;
pub const GUN: Vec2 = Vec2::new(80.0, 32.0);
/// Du milieu de l'image a celui de la case.
const GUN_SHIFT: f32 = 16.0;
/// La meche brule un peu avant le tir.
const FUSE: f32 = 0.7;

/// Son image, `clock` secondes apres le tir, et son recul.
fn gun_look(clock: f32) -> (usize, f32) {
    let image = match clock {
        c if c < 0.06 => 3,
        c if c < 0.14 => 4,
        c if c < 0.32 => 5,
        c if c < 0.45 => 6,
        c if c > SHOT_CYCLE - FUSE => 1 + (c * 12.0) as usize % 2,
        _ => 0,
    };
    // Il part d'un coup en arriere, puis revient doucement.
    let back = if clock < 0.6 {
        7.0 * (clock / 0.04).min(1.0) * (1.0 - clock / 0.6).powi(2)
    } else if clock > SHOT_CYCLE - FUSE {
        (clock * 70.0).sin() * 0.8
    } else {
        0.0
    };
    (image, back)
}

pub fn gun_movement(time: Res<LevelTime>, mut guns: Query<(&Gun, &mut Transform, &mut Sprite)>) {
    for (Gun(hazard), mut transform, mut sprite) in &mut guns {
        let Trap::Cannon { side, .. } = hazard.trap else {
            continue;
        };
        let (image, back) = gun_look(hazard.clock(time.seconds()) % SHOT_CYCLE);
        transform.translation.x = hazard.home.x + side * (GUN_SHIFT - back);
        if let Some(atlas) = &mut sprite.texture_atlas
            && atlas.index != image
        {
            atlas.index = image;
        }
    }
}

/// Une image d'un laser, avec son piege : ce qui l'accroche au plafond, ou la
/// ou il touche le sol.
#[derive(Component)]
pub struct LaserPart {
    pub hazard: Hazard,
    pub impact: bool,
}

/// Il s'eteint, charge, puis s'allume avec son rayon.
pub fn laser_movement(time: Res<LevelTime>, mut parts: Query<(&LaserPart, &mut Sprite)>) {
    let now = time.seconds();
    for (part, mut sprite) in &mut parts {
        let pose = part.hazard.pose(now);
        let row = if part.impact {
            sprite.color.set_alpha(if pose.deadly { 1.0 } else { 0.0 });
            gadget::IMPACT
        } else {
            let state = usize::from(pose.alpha > 0.0) + usize::from(pose.deadly);
            gadget::EMITTER + state
        };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = row * LOOP + (now * 14.0) as usize % LOOP;
        }
    }
}

/// Le verin d'une presse, avec son piege.
#[derive(Component)]
pub struct Rod(pub Hazard);

/// Taille d'une presse : deux cases de cote. Elle pend sous le haut de sa case.
pub const PRESS: Vec2 = Vec2::splat(2.0 * TILE);
/// Son milieu, sous celui de sa case.
const PRESS_HANG: f32 = (PRESS.y - TILE) / 2.0;
/// Les images de crusher.png : repos, alerte (deux), chute, choc, remontee.
/// Le verin vient apres.
pub const PRESS_FRAMES: usize = 6;
/// En acier, puis en pierre pour le chateau : ses images, et son verin.
pub const PRESS_LOOK: usize = PRESS_FRAMES + 1;
/// Elle tremble un peu avant de tomber.
const PRESS_ALERT: f32 = 0.55;

/// Sa premiere image dans ce monde.
pub fn press_first(theme: Theme) -> usize {
    if theme == Theme::Castle {
        PRESS_LOOK
    } else {
        0
    }
}

/// Une presse au repos.
pub fn press_sprite(art: &Art, theme: Theme) -> Sprite {
    Sprite {
        custom_size: Some(PRESS),
        ..art.crusher.sprite(press_first(theme))
    }
}

/// Son image a cet instant de son cycle, son tremblement, et combien elle est
/// etiree (positif) ou ecrasee (negatif).
fn press_look(clock: f32) -> (usize, f32, f32) {
    let alert = CRUSH_FALL - PRESS_ALERT;
    let since = clock - CRUSH_IMPACT;
    match clock {
        c if c < alert => (if c < 0.3 { 5 } else { 0 }, 0.0, 0.0),
        c if c < CRUSH_FALL => {
            // De plus en plus fort.
            let force = (c - alert) / PRESS_ALERT;
            (
                1 + (c * 14.0) as usize % 2,
                (c * 75.0).sin() * 1.6 * force,
                0.0,
            )
        }
        c if c < CRUSH_IMPACT => (3, 0.0, 0.1 * (c - CRUSH_FALL) / (CRUSH_IMPACT - CRUSH_FALL)),
        c if c < CRUSH_RISE => (4, 0.0, -0.22 * (-since * 9.0).exp() * (since * 22.0).cos()),
        // Le verin peine a la remonter.
        c => (5, (c * 40.0).sin() * 0.5, 0.0),
    }
}

pub fn press_movement(
    time: Res<LevelTime>,
    level: Res<crate::level::Level>,
    mut presses: Query<(&Hazard, &mut Transform, &mut Sprite), Without<Rod>>,
    mut rods: Query<(&Rod, &mut Transform, &mut Sprite)>,
) {
    let now = time.seconds();
    for (hazard, mut transform, mut sprite) in &mut presses {
        if !matches!(hazard.trap, Trap::Crusher { .. }) {
            continue;
        }
        let (image, shake, stretch) = press_look(hazard.clock(now) % CRUSH_CYCLE);
        let size = Vec2::new(1.0 - 0.7 * stretch, 1.0 + stretch) * PRESS;
        // Ses dents restent ou est le piege.
        let center = hazard.pose(now).center;
        transform.translation.x = center.x + shake;
        transform.translation.y = center.y + (size.y - PRESS.y) / 2.0;
        sprite.custom_size = Some(size);
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = press_first(level.theme) + image;
        }
    }
    // Du plafond au milieu de la presse, qui cache le bout.
    for (Rod(hazard), mut transform, mut sprite) in &mut rods {
        let (size, middle) = rod(hazard.home, hazard.home.y - hazard.pose(now).center.y);
        transform.translation.y = middle;
        sprite.custom_size = Some(size);
    }
}

/// L'image d'une baleine : le numero de sa plateforme.
#[derive(Component)]
pub struct Whale(pub usize);

/// Taille affichee ; son dos est le haut de l'image.
pub const WHALE: Vec2 = Vec2::new(112.0, 52.0);
/// La queue (trois), un clin d'oeil, et les joues gonflees avant le jet.
pub const WHALE_FRAMES: usize = 5;

pub fn whale_movement(
    time: Res<LevelTime>,
    level: Res<crate::level::Level>,
    mut whales: Query<(&Whale, &mut Transform, &mut Sprite)>,
) {
    let now = time.seconds();
    for (whale, mut transform, mut sprite) in &mut whales {
        let platform = level.platforms[whale.0];
        let top = platform.top(now);
        let mut geysers = level.geysers.iter();
        let rumbles = geysers.any(|geyser| geyser.0.x == platform.home.x && geyser.rumbles(now));
        let clock = now + platform.home.x / TILE * 0.7;
        let image = if rumbles {
            4
        } else if clock % 3.7 < 0.15 {
            3
        } else {
            [1, 0, 1, 2][(clock * 4.0) as usize % 4]
        };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = image;
        }
        // La queue depasse a droite : le dos est un peu a gauche du milieu.
        transform.translation.x = top.x + 8.0;
        transform.translation.y = top.y - WHALE.y / 2.0;
    }
}

pub fn platform_movement(
    time: Res<LevelTime>,
    level: Res<crate::level::Level>,
    mut tiles: Query<(&PlatformTile, &mut Transform, &mut Sprite)>,
) {
    let time = time.seconds();
    for (tile, mut transform, mut sprite) in &mut tiles {
        let platform = &level.platforms[tile.index];
        if platform.kind == Kind::Cloud {
            continue; // voir cloud_movement
        }
        let touched = level.touched[tile.index];
        let look = platform_look(platform.kind, time, touched);
        let top = platform.top(time) + look.shift;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = (look.row + tile.part) * LOOP + look.frame;
        }
        transform.translation.x = top.x + tile.offset;
        transform.translation.y = top.y - TILE / 2.0;
        sprite.color.set_alpha(look.alpha);
    }
}

/// Un morceau de nuage, a l'image d'une case ; ou son visage.
#[derive(Component)]
pub struct CloudPuff {
    pub index: usize,
    pub offset: f32,
    pub face: bool,
}

/// Les images de cloud.png : bout gauche, milieux (deux), bout droit, puis le
/// visage calme, les yeux fermes, ravi d'etre monte, et inquiet.
pub const CLOUD_FRAMES: usize = 8;
pub const CLOUD_FACE: usize = 4;
pub const CLOUD: Vec2 = Vec2::new(TILE, 48.0);
/// Du haut ou l'on se pose au milieu de l'image : ses bosses depassent.
const CLOUD_SHIFT: f32 = -14.0;

/// L'image de la case `i` d'un nuage large de `count` cases.
pub fn cloud_image(i: usize, count: usize) -> usize {
    match i {
        0 => 0,
        i if i + 1 == count => 3,
        i => 1 + (i + 1) % 2,
    }
}

/// Les nuages flottent, et se creusent sous les pieds du heros.
pub fn cloud_movement(
    time: Res<LevelTime>,
    clock: Res<Time>,
    level: Res<crate::level::Level>,
    hero: Single<(&Transform, &crate::player::Player), Without<CloudPuff>>,
    mut puffs: Query<(&CloudPuff, &mut Transform, &mut Sprite)>,
) {
    let (hero, player) = hero.into_inner();
    let now = time.seconds();
    for (puff, mut transform, mut sprite) in &mut puffs {
        let top = level.platforms[puff.index].top(now);
        let ridden = player.riding == Some(puff.index);
        let x = top.x + puff.offset;
        let mut dent = (now * 1.8 + top.x / TILE).sin() * 1.5;
        if ridden {
            let near = (-((x - hero.translation.x) / 46.0).powi(2)).exp();
            dent += near * (5.0 + 0.3 * player.sunk);
        }
        let wanted = top.y + CLOUD_SHIFT - dent;
        let gap = wanted - transform.translation.y;
        // Tout de suite a sa place la premiere fois.
        let part = if gap.abs() > TILE {
            1.0
        } else {
            (clock.delta_secs() * 14.0).min(1.0)
        };
        transform.translation.x = x;
        transform.translation.y += gap * part;
        if puff.face
            && let Some(atlas) = &mut sprite.texture_atlas
        {
            // Ils ne clignent pas tous des yeux en meme temps.
            let blinks = (now + top.x / TILE * 0.7) % 3.3 < 0.13;
            let mood = match ridden {
                true if player.sunk > 9.0 => 3,
                true => 2,
                false => usize::from(blinks),
            };
            atlas.index = CLOUD_FACE + mood;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque piege silencieux s'annonce une fois par cycle, pendant qu'il bouge
    /// vraiment, et pas quand le chrono repart de zero.
    #[test]
    fn silent_traps_announce_themselves_once_per_cycle() {
        let frame = |i: i32| i as f32 / 60.0;
        for (trap, what, cycle) in [
            (Trap::Fireball, What::Fireball, FIREBALL_CYCLE),
            (Trap::Meteor { drop: 330.0 }, What::Meteor, 2.3),
            (Trap::Laser { length: 96.0 }, What::Laser, LASER_CYCLE),
        ] {
            let home = Vec2::new(3.5, 9.5) * TILE;
            let hazard = Hazard { trap, home };
            let mut count = 0;
            for i in 0..6000 {
                let Some(notice) = hazard.alarm(frame(i), frame(i + 1)) else {
                    continue;
                };
                assert!(notice.tells(what));
                count += 1;
                // Bientot dangereux, et a l'ecran.
                assert!(hazard.pose(frame(i + 1)).alpha > 0.0);
                assert!((0..60).any(|later| hazard.pose(frame(i + later)).deadly));
            }
            let wanted = 100.0 / cycle;
            assert!(
                (count as f32 - wanted).abs() <= 1.0,
                "{count} pour {wanted}"
            );
            assert!(hazard.alarm(50.0, 0.0).is_none());
        }
        let quiet = Hazard {
            trap: Trap::Lava,
            home: Vec2::ZERO,
        };
        assert!((0..600).all(|i| quiet.alarm(frame(i), frame(i + 1)).is_none()));
    }

    /// Une presse est plus large que sa case : elle s'arrete sur une marche a
    /// cote, mais un mur contre elle ne la retient pas.
    #[test]
    fn a_crusher_stops_on_the_highest_floor() {
        let drop = |rows: [&str; 5]| {
            let json = serde_json::json!({ "name": "test", "tiles": rows }).to_string();
            let level = crate::level::Level::new(&serde_json::from_str(&json).unwrap());
            match level.hazards[0].trap {
                Trap::Crusher { drop } => drop / TILE,
                _ => unreachable!(),
            }
        };
        assert_eq!(drop(["..C..", ".....", ".....", ".....", "#####"]), 2.0);
        assert_eq!(drop(["..C..", ".....", ".....", "...##", "#####"]), 1.0);
        assert_eq!(drop(["..C#.", "...#.", "...#.", "...#.", "#####"]), 2.0);
        // Trop bas pour elle : elle ne tombe pas.
        assert_eq!(drop(["..C..", "#####", "#####", "#####", "#####"]), 0.0);
    }

    /// Une presse descend jusqu'au sol : aucun bloc surprise ni brique ne la
    /// retient en chemin.
    #[test]
    fn no_block_holds_a_crusher() {
        let levels = crate::level::Levels::load();
        let mut held = Vec::new();
        let numbers = 1..=crate::level::SECRET + 4;
        for number in numbers.filter(|&number| levels.get(number).is_some()) {
            let level = crate::level::Level::new(levels.get(number).unwrap());
            for hazard in &level.hazards {
                if !matches!(hazard.trap, Trap::Crusher { .. }) {
                    continue;
                }
                let cell = (hazard.home / TILE).floor().as_ivec2();
                for x in [-1, 0, 1] {
                    let mut below = (1..20).map(|y| level.solid(cell + IVec2::new(x, -y)));
                    let floor = below.find(|&symbol| symbol != '.');
                    if !matches!(floor, Some('#' | '>' | '<')) {
                        held.push(format!("niveau {number} : {cell}, {floor:?}"));
                    }
                }
            }
        }
        assert!(held.is_empty(), "{held:#?}");
    }

    /// Son verin sort d'un bloc, jamais du vide.
    #[test]
    fn every_crusher_hangs_from_a_block() {
        let levels = crate::level::Levels::load();
        let mut count = 0;
        let numbers = 1..=crate::level::SECRET + 4;
        for number in numbers.filter(|&number| levels.get(number).is_some()) {
            let level = crate::level::Level::new(levels.get(number).unwrap());
            for hazard in &level.hazards {
                if matches!(hazard.trap, Trap::Crusher { .. }) {
                    count += 1;
                    let above = (hazard.home / TILE).floor().as_ivec2() + IVec2::Y;
                    let held = level.is_solid(above);
                    assert!(held, "niveau {number}, colonne {}", above.x);
                    // Au milieu : un pilier de deux blocs la montrerait de travers.
                    let [left, right] = [-1, 1].map(|side| {
                        let blocks = (1..).map(|i| above + IVec2::X * side * i);
                        blocks.take(2).take_while(|&at| level.is_solid(at)).count()
                    });
                    assert_eq!(left, right, "niveau {number}, colonne {}", above.x);
                }
            }
        }
        assert!(count > 12, "{count}");
    }

    /// Une dalle se fend, tombe, puis revient entiere ; intacte, elle ne bouge
    /// pas.
    #[test]
    fn a_slab_cracks_then_falls_then_returns() {
        let look = |since: f32| platform_look(Kind::Crumble, 10.0 + since, 10.0);
        let cracks: Vec<usize> = [0.01, 0.2, 0.4].map(|t| look(t).frame).into();
        assert_eq!(cracks, [1, 2, 3]);
        assert!(look(0.8).shift.y < -20.0);
        assert_eq!(look(2.0).alpha, 0.0);
        assert_eq!((look(3.5).frame, look(3.5).alpha), (0, 1.0));
        let intact = platform_look(Kind::Crumble, 0.0, INTACT);
        assert_eq!(
            (intact.frame, intact.alpha, intact.shift),
            (0, 1.0, Vec2::ZERO)
        );
    }

    /// Eteinte, on ne voit que ses bornes ; et on ne la voit allumee que
    /// quand elle porte.
    #[test]
    fn a_blinking_platform_looks_solid_only_when_it_is() {
        for step in 0..400 {
            let time = step as f32 * 0.013;
            for first in [true, false] {
                let lit = platform_look(Kind::Blink(first), time, INTACT).row != platform::CRUMBLE;
                assert!(!lit || kind_present(first, time));
            }
        }
    }

    /// A l'arret, dans l'editeur, aucune ne ressemble a une autre.
    #[test]
    fn still_platforms_look_different() {
        let kinds = [
            Kind::Slide,
            Kind::Lift,
            Kind::Crumble,
            Kind::Blink(true),
            Kind::Blink(false),
        ];
        let rows = kinds.map(still_row);
        for (i, row) in rows.iter().enumerate() {
            assert!(!rows[..i].contains(row), "{rows:?}");
        }
    }

    #[test]
    fn a_platform_has_two_ends() {
        let parts = |count| -> Vec<usize> { (0..count).map(|i| platform_part(i, count)).collect() };
        assert_eq!(
            (parts(1), parts(2), parts(4)),
            (vec![3], vec![0, 2], vec![0, 1, 1, 2])
        );
    }

    #[test]
    fn blinking_neighbors_join_up() {
        let at = |x: f32, first| Platform {
            kind: Kind::Blink(first),
            home: Vec2::new(x * TILE, 0.0),
            width: TILE,
        };
        let all = [at(0.0, true), at(1.0, true), at(2.0, true), at(3.0, false)];
        let parts = all.map(|one| blink_part(&all, &one));
        assert_eq!(parts, [0, 1, 2, platform::ALONE]);
    }

    /// Il recule au moment exact ou le boulet part, puis revient a sa place.
    #[test]
    fn a_cannon_kicks_back_when_it_fires() {
        assert!(gun_look(0.05).1 > 5.0);
        assert_eq!(gun_look(1.5), (0, 0.0));
        assert!((0..300).all(|i| gun_look(i as f32 / 100.0).0 < GUN_FRAMES));
        assert_eq!(gun_look(0.0).0, 3);
    }

    /// Le bloc glisse a hauteur du heros, et se brise avant le tir suivant.
    #[test]
    fn an_ice_block_slides_then_crashes() {
        let hazard = Hazard {
            trap: Trap::Cannon {
                side: -1.0,
                range: (SHOT_REACH as f32 + 0.3) * TILE,
                ice: true,
            },
            home: Vec2::ZERO,
        };
        let (center, _) = hazard.area(1.0).unwrap();
        assert!(center.x < -4.0 * TILE);
        let times = (0..600).map(|i| i as f32 / 100.0);
        let crashes = times.filter(|&t| hazard.crash(t, t + 0.01).is_some());
        assert_eq!(crashes.count(), 2);
        assert!(hazard.area(SHOT_CYCLE - 0.01).is_none());
        assert!(hazard.same_shot(0.1, 2.9) && !hazard.same_shot(2.9, 3.1));
    }

    /// Elle previent, s'ecrase au moment du choc, puis reprend sa forme.
    #[test]
    fn a_press_warns_then_flattens() {
        assert_eq!(press_look(0.5), (0, 0.0, 0.0));
        assert!((1..=2).contains(&press_look(CRUSH_FALL - 0.1).0));
        assert!(press_look(CRUSH_IMPACT).2 < -0.2);
        assert!(press_look(CRUSH_RISE - 0.01).2.abs() < 0.02);
        assert!((0..300).all(|i| press_look(i as f32 / 100.0).0 < PRESS_FRAMES));
    }

    /// Il bondit bien au-dessus de l'eau, retombe de l'autre cote, et repart.
    #[test]
    fn a_piranha_leaps_back_and_forth() {
        let reach = 2.0 * TILE;
        let hazard = Hazard {
            trap: Trap::Piranha { reach },
            home: Vec2::new(0.0, 0.5) * TILE,
        };
        let mut before = hazard.pose(0.0).center;
        assert_eq!(before.x, -reach);
        let (mut high, mut splashes) = (0.0_f32, 0);
        for i in 1..=(2.0 * FISH_CYCLE * 240.0) as i32 {
            let (old, now) = ((i - 1) as f32 / 240.0, i as f32 / 240.0);
            let place = hazard.pose(now).center;
            assert!(place.distance(before) < 6.0, "saut a {now}");
            assert!(place.x.abs() <= reach + 3.0);
            splashes += usize::from(hazard.surfaces(old, now).is_some());
            high = high.max(place.y);
            before = place;
        }
        assert!(high > SEA_LEVEL + 4.0 * TILE, "{high}");
        assert_eq!(splashes, 4);
        // Ecrase en plein vol, il ne revient pas tout de suite.
        let hit = FISH_CYCLE - 0.4;
        assert!(hazard.same_shot(hit, hit + FISH_CYCLE));
        assert!(!hazard.same_shot(hit, hit + 0.5 + FISH_CYCLE));
    }
}
