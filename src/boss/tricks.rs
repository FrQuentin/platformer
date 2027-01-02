//! Les ruses des boss : deux attaques speciales chacun, l'une apres l'autre, en
//! plus de leur attaque habituelle. Et leur colere, a la moitie de leur vie.
//!
//! Une ruse ne sonne jamais le boss : il faut seulement l'esquiver.

use std::f32::consts::TAU;

use super::*;

/// Dans l'ordre des medaillons d'omens.png (voir generate_omens.py).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Trick {
    /// Le scarabee s'enfouit, suit le heros, et jaillit du sol.
    Burrow,
    /// Il pousse une boule qui rebondit contre le mur.
    Dung,
    /// La reine appelle ses abeilles, qui traversent l'arene.
    Swarm,
    /// Elle tourne sur elle-meme : des dards partent tout autour.
    Ring,
    /// Le geant sautille, et il pleut des bonbons.
    Candy,
    /// Il crache des petites gelees qui rebondissent.
    Blobs,
    /// Kuro disparait, et reapparait de l'autre cote, avec un double.
    Blink,
    /// Ses cinq queues s'enflamment, puis lancent leurs flammes.
    Tails,
    /// Le capitaine lance son crochet au bout d'une chaine : il revient.
    Hook,
    /// Des barils de poudre, qui explosent.
    Kegs,
    /// Le calmar crache de l'encre tout autour.
    Spiral,
    /// Ses tentacules jaillissent l'un apres l'autre, d'un bord a l'autre.
    Wave,
}

/// Combien il y en a : une colonne chacune dans omens.png.
pub(super) const TRICKS: usize = Trick::Wave as usize + 1;

/// Il l'annonce, puis il la fait. Le temps d'entendre son bruit en entier.
const READY: f32 = 0.9;
/// Le medaillon arrive, puis s'envole quand l'attaque part.
const OMEN_IN: f32 = 0.16;
const OMEN_OUT: f32 = 0.22;
/// Sa colere.
pub(super) const RAGE: f32 = 1.2;

/// Le scarabee s'enfonce, suit le heros, s'arrete, puis jaillit.
const SINK: f32 = 0.4;
const TRACK: f32 = 1.7;
const BURST: f32 = 2.35;
const DEEP: f32 = 78.0;

/// Une disparition de Kuro : ou il n'est pas la, puis quand il tire.
const BLINK: f32 = 0.95;
const AWAY: f32 = 0.3;
const APPEARED: f32 = 0.5;
const BLINKS: usize = 3;
/// Il ne revient jamais plus pres.
const DISTANCE: f32 = 230.0;

/// Le crochet s'eloigne, puis revient.
const HOOK_OUT: f32 = 0.95;
const HOOK_SPEED: f32 = 480.0;

/// Un baril vole, puis sa meche brule.
const KEG_FLIGHT: f32 = 1.0;
const KEG_FUSE: f32 = 0.85;
const BLAST: f32 = 0.32;

/// Entre deux tentacules de la vague, et le temps de chacun.
const WAVE_STEP: f32 = 0.42;
const WAVE_UP: f32 = 0.75;

/// Les flammes de Kuro tournent autour de lui avant de partir.
const ORBIT: f32 = 66.0;

impl Trick {
    /// Celle de son medaillon : le boss clignote de la meme.
    pub(super) fn color(self) -> Color {
        let [red, green, blue] = match self {
            Self::Burrow => [240, 190, 90],
            Self::Dung => [180, 120, 70],
            Self::Swarm => [255, 220, 50],
            Self::Ring => [255, 140, 40],
            Self::Candy => [90, 200, 255],
            Self::Blobs => [255, 120, 180],
            Self::Blink => [170, 140, 255],
            Self::Tails => [200, 60, 255],
            Self::Hook => [180, 210, 240],
            Self::Kegs => [255, 90, 50],
            Self::Spiral => [130, 120, 230],
            Self::Wave => [255, 120, 150],
        };
        Color::srgb_u8(red, green, blue)
    }
}

/// Le medaillon d'une ruse, a cet instant.
pub(super) struct Omen {
    pub trick: Trick,
    pub place: Vec2,
    pub scale: f32,
    pub alpha: f32,
}

impl Boss {
    /// Ce qui annonce sa ruse, au-dessus de lui. Le scarabee enfoui previent une
    /// deuxieme fois, la ou il va jaillir.
    pub(super) fn omen(&self) -> Option<Omen> {
        let trick = self.trick();
        // Depuis quand il est la, et dans combien de temps l'attaque part.
        let (since, left) = match self.state {
            Mood::Ready => (self.clock, READY - self.clock),
            Mood::Trick if trick == Trick::Burrow && self.clock > TRACK => {
                (self.clock - TRACK, BURST - self.clock)
            }
            Mood::Trick => (READY, -self.clock),
            _ => return None,
        };
        let gone = (-left / OMEN_OUT).max(0.0);
        if gone >= 1.0 {
            return None;
        }
        let mut place = self.position;
        if self.kind == Kind::Kraken {
            // Il flotte tout en haut : a cote de lui, du cote du heros.
            place += Vec2::new(if self.facing_left { -112.0 } else { 112.0 }, 30.0);
        } else if self.is_low() {
            place.y = self.floor + 62.0;
        } else {
            place.y += image_size(self.kind) - size(self.kind).y / 2.0 + 24.0;
        }
        // Il depasse un peu sa taille en arrivant, puis bat de plus en plus vite.
        let t = (since / OMEN_IN).min(1.0);
        let pop = t * (1.0 + 0.9 * (1.0 - t));
        let beat = 0.07 * (since * (10.0 + 14.0 * since)).sin();
        Some(Omen {
            trick,
            place,
            scale: pop * (1.0 + beat) + 0.7 * gone,
            alpha: 1.0 - gone,
        })
    }

    /// Comment il prepare chaque ruse : a chacune son geste. `ready` va de 0 a 1.
    pub(super) fn gesture(&self, time: f32, ready: f32) -> Shape {
        let wave = |speed: f32| (time * speed).sin();
        // Voir `shape` : etire si c'est positif, tasse sinon.
        let (tall, lean, back) = match self.trick() {
            // Il gratte le sol, et s'y enfonce deja.
            Trick::Burrow => (-0.24 + 0.04 * wave(45.0), 0.08 * wave(30.0), 0.0),
            // Il recule, arc-boute contre sa boule.
            Trick::Dung => (-0.06, 0.16, 14.0),
            // Elle danse, comme une abeille qui montre le chemin.
            Trick::Swarm => (0.04, 0.26 * wave(16.0), 10.0 * wave(16.0)),
            // Elle se ramasse, et vibre.
            Trick::Ring => (-0.18 + 0.08 * wave(50.0), 0.0, 0.0),
            // Il sautille sur place.
            Trick::Candy => (0.18 * wave(20.0), 0.0, 0.0),
            // Il se gonfle, la tete en arriere.
            Trick::Blobs => (0.2 + 0.03 * wave(30.0), -0.18, 6.0),
            // Il s'amincit : il n'est deja plus tout a fait la.
            Trick::Blink => (0.3 + 0.03 * wave(60.0), 0.0, 0.0),
            // Il se dresse, tout droit.
            Trick::Tails => (0.14 + 0.03 * wave(12.0), 0.0, 0.0),
            // Le bras loin derriere.
            Trick::Hook => (-0.04, -0.28, 16.0),
            // Il souleve son baril : d'un pied sur l'autre.
            Trick::Kegs => (-0.1, 0.14 * wave(13.0), 0.0),
            // Il se dresse et ondule.
            Trick::Wave => (0.1 + 0.05 * wave(9.0), 0.14 * wave(9.0), 0.0),
            // Il aspire l'eau, de plus en plus gros.
            Trick::Spiral => (0.16 * ready + 0.03 * wave(34.0), 0.0, 0.0),
        };
        let swells = matches!(self.trick(), Trick::Blobs | Trick::Spiral);
        let wide = if swells { tall } else { -0.8 * tall };
        Shape {
            scale: Vec2::new(1.0 + wide * ready, 1.0 + tall * ready),
            lean: lean * ready,
            back: back * ready,
        }
    }

    pub(super) fn trick(&self) -> Trick {
        let pair = match self.kind {
            Kind::Scarab => [Trick::Burrow, Trick::Dung],
            Kind::Queen => [Trick::Swarm, Trick::Ring],
            Kind::Jelly => [Trick::Blobs, Trick::Candy],
            Kind::Kuro => [Trick::Blink, Trick::Tails],
            Kind::Captain => [Trick::Hook, Trick::Kegs],
            Kind::Kraken => [Trick::Wave, Trick::Spiral],
        };
        pair[self.tricks as usize % 2]
    }

    /// Sa prochaine attaque : une ruse, une fois par tour, mais pas au premier.
    pub(super) fn next_attack(&self) -> Mood {
        if self.mess > 0 && !self.tricked {
            Mood::Ready
        } else {
            Mood::Warn
        }
    }

    /// Fait-il cette ruse maintenant ? Avec son avancement.
    fn doing(&self, trick: Trick) -> Option<f32> {
        (self.state == Mood::Trick && self.trick() == trick).then_some(self.clock)
    }

    /// Ou en est Kuro dans sa disparition.
    fn blink(&self) -> Option<f32> {
        let clock = self.doing(Trick::Blink)?;
        (clock < BLINKS as f32 * BLINK).then_some(clock % BLINK)
    }

    /// Sous le sable, ou dans la fumee : on ne peut pas le toucher.
    pub(super) fn is_away(&self) -> bool {
        let buried = self.doing(Trick::Burrow).is_some_and(|t| t < BURST);
        // Il laisse le temps de le voir revenir.
        buried || self.blink().is_some_and(|t| t < APPEARED)
    }

    /// Il est derriere le sol.
    pub(super) fn is_low(&self) -> bool {
        let ground = self.floor + size(self.kind).y / 2.0;
        self.doing(Trick::Burrow).is_some() && self.position.y < ground - 2.0
    }

    /// Son opacite.
    pub(super) fn alpha(&self) -> f32 {
        match self.blink() {
            Some(t) if t < AWAY => 0.0,
            Some(t) => ((t - AWAY) / (APPEARED - AWAY)).min(1.0),
            None => 1.0,
        }
    }

    /// La place du double de Kuro, de l'autre cote du heros. Il ne fait rien.
    pub(super) fn double(&self) -> Option<Vec2> {
        let shown = self.blink().is_some_and(|t| t > AWAY);
        let x = 2.0 * self.prey.x - self.position.x;
        let inside = (self.left + 24.0..self.right - 24.0).contains(&x);
        (shown && inside).then_some(self.position.with_x(x))
    }

    /// Image de ses ruses, dans sa ligne. Le calmar garde les siennes.
    pub(super) fn trick_image(&self, time: f32) -> usize {
        let step = |fps: f32, count: usize| (time * fps) as usize % count;
        if self.kind == Kind::Kraken {
            return match self.trick() {
                // Il gonfle, puis il crache.
                Trick::Spiral if self.state == Mood::Trick && self.fired.0 < 0.35 => {
                    pose::SPIT + 2 + step(12.0, 2)
                }
                Trick::Spiral => pose::SPIT + step(9.0, 2),
                _ => pose::LEAD + step(7.0, 4),
            };
        }
        let first = pose::TRICK + 4 * (self.tricks as usize % 2);
        let trick = self.state == Mood::Trick;
        first
            + match self.trick() {
                // Il se dissout.
                Trick::Blink if !trick => (4.0 * self.clock / READY).min(3.0) as usize,
                Trick::Blink => match self.blink() {
                    Some(t) if t < APPEARED => 2,
                    Some(t) if t > BLINK - 0.2 => 2,
                    Some(_) => return pose::ROAR + step(10.0, 2),
                    None => 0,
                },
                // Il prend son elan, puis il jette.
                Trick::Kegs | Trick::Blobs if !trick => step(10.0, 2),
                Trick::Kegs | Trick::Blobs => {
                    let throws = self.fired.0 < 0.25;
                    if throws {
                        2 + step(10.0, 2)
                    } else {
                        step(8.0, 2)
                    }
                }
                Trick::Swarm | Trick::Ring => step(20.0, 4),
                _ => step(14.0, 4),
            }
    }

    /// Une ruse qui s'annonce, ou en cours, et sa colere.
    pub(super) fn perform(&mut self, hero: Vec2, old_clock: f32, dt: f32, cue: &mut Cue) {
        let crossed = |moment: f32| (old_clock..old_clock + dt).contains(&moment);
        let trick = self.trick();
        if self.kind == Kind::Kraken {
            let center = self.center();
            self.float(center, dt);
        }
        match self.state {
            Mood::Rage => {
                if crossed(0.25) {
                    cue.roar = true;
                }
                if self.clock > RAGE {
                    self.enter(Mood::Idle);
                }
            }
            Mood::Ready => {
                if old_clock == 0.0 {
                    cue.omen = Some(trick);
                }
                self.facing_left = hero.x < self.position.x;
                if self.kind == Kind::Queen {
                    let middle = Vec2::new(self.center(), self.floor + FLIGHT);
                    self.position += (middle - self.position) * (4.0 * dt).min(1.0);
                }
                if trick == Trick::Wave && old_clock == 0.0 {
                    self.line_up_arms(hero);
                }
                if trick == Trick::Burrow && (crossed(0.1) || crossed(0.45)) {
                    cue.puffs.push(self.feet());
                }
                if trick == Trick::Tails && crossed(0.05) {
                    self.light_tails();
                }
                if self.clock > READY {
                    self.enter(Mood::Trick);
                }
            }
            Mood::Trick => {
                if self.play(trick, hero, old_clock, dt, cue) {
                    self.finish_trick();
                }
            }
            _ => {}
        }
    }

    fn finish_trick(&mut self) {
        self.arms.clear();
        self.velocity = Vec2::ZERO;
        self.tricked = true;
        self.tricks += 1;
        self.enter(Mood::Idle);
        if self.style() == Style::Fly {
            // Elle a deja tire : elle pique bientot.
            self.clock = 1.95;
        }
    }

    /// Un pas de cette ruse. Vrai quand elle est finie.
    fn play(&mut self, trick: Trick, hero: Vec2, old: f32, dt: f32, cue: &mut Cue) -> bool {
        let crossed = |moment: f32| (old..old + dt).contains(&moment);
        let side = if self.facing_left { -1.0 } else { 1.0 };
        let half = size(self.kind) / 2.0;
        let ground = self.floor + half.y;
        let angry = self.furious;
        let center = self.position;
        match trick {
            Trick::Burrow => {
                if self.clock < BURST {
                    if crossed(TRACK) {
                        cue.omen = Some(trick);
                    }
                    let deep = (self.clock / SINK).min(1.0);
                    self.position.y = ground - DEEP * deep;
                    if (SINK..TRACK).contains(&self.clock) {
                        let gap = hero.x - self.position.x;
                        self.position.x += gap.clamp(-250.0 * dt, 250.0 * dt);
                    }
                    // La trainee de sable.
                    if [0.2, 0.8, 1.4].into_iter().any(&crossed) {
                        cue.puffs.push(self.position.with_y(self.floor));
                    }
                    return false;
                }
                if old < BURST {
                    self.velocity.y = 700.0;
                    cue.slam = true;
                    let sand: &[f32] = if angry {
                        &[-210.0, -110.0, 110.0, 210.0]
                    } else {
                        &[-150.0, 150.0]
                    };
                    for &x in sand {
                        let from = Vec2::new(self.position.x, self.floor + 14.0);
                        self.throw(ShotKind::Rock, from, Vec2::new(x, 330.0));
                    }
                }
                self.velocity.y -= LEAP_GRAVITY * dt;
                self.position.y += self.velocity.y * dt;
                if self.velocity.y < 0.0 && self.position.y <= ground {
                    self.position.y = ground;
                    cue.slam = true;
                    return true;
                }
                false
            }
            Trick::Dung => {
                if crossed(0.1) {
                    let from = Vec2::new(center.x + side * 44.0, self.floor + 15.0);
                    self.throw(ShotKind::Dung, from, Vec2::X * side * 270.0);
                    self.fired = (0.0, from);
                    cue.shoot = true;
                }
                self.clock > 2.4
            }
            Trick::Swarm => {
                // Du mur le plus loin : on les voit venir.
                let count = if angry { 7 } else { 5 };
                for i in 0..count {
                    if crossed(0.1 + 0.5 * i as f32) {
                        let left = hero.x > self.center();
                        let x = if left {
                            self.left + 3.0
                        } else {
                            self.right - 3.0
                        };
                        // Une haute de temps en temps : la, il ne faut pas sauter.
                        let y = if i % 3 == 2 { 82.0 } else { 18.0 };
                        let way = if left { 1.0 } else { -1.0 };
                        let from = Vec2::new(x, self.floor + y);
                        self.throw(ShotKind::Bee, from, Vec2::X * way * 215.0);
                        cue.shoot = true;
                    }
                }
                let wave = 12.0 * (self.clock * 5.0).sin();
                self.position.y = self.floor + FLIGHT + wave;
                self.clock > 0.5 * count as f32 + 1.2
            }
            Trick::Ring | Trick::Spiral => {
                let wet = trick == Trick::Spiral;
                let rounds = if angry { 3 } else { 2 };
                let (kind, count, speed) = if wet {
                    (ShotKind::Ink, 9, 130.0)
                } else {
                    (ShotKind::Sting, 12, 175.0)
                };
                for round in 0..rounds {
                    if crossed(0.15 + 0.75 * round as f32) {
                        let gap = TAU / count as f32;
                        for i in 0..count {
                            // Chaque cercle passe entre les tirs du precedent.
                            let angle = gap * (i as f32 + 0.5 * (round % 2) as f32);
                            self.throw(kind, center, Vec2::from_angle(angle) * speed);
                        }
                        self.fired = (0.0, center);
                        cue.shoot = true;
                        if wet {
                            cue.ink.push(center);
                        }
                    }
                }
                self.clock > 0.75 * rounds as f32 + 0.6
            }
            Trick::Candy => {
                // Trois petits bonds, et des bonbons a chaque fois.
                const HOP: f32 = 0.62;
                let t = (self.clock / HOP).fract();
                let hops = 3;
                self.position.y = ground + 4.0 * 34.0 * t * (1.0 - t);
                for hop in 0..hops {
                    if crossed(HOP * (hop + 1) as f32) {
                        cue.slam = true;
                        let step = if angry { 105.0 } else { 135.0 };
                        for i in -2..=2 {
                            let x = hero.x + step * (i as f32 + 0.5 * (hop % 2) as f32);
                            self.drop(ShotKind::Candy, x);
                        }
                    }
                }
                let over = self.clock > HOP * hops as f32;
                if over {
                    self.position.y = ground;
                }
                over
            }
            Trick::Blobs => {
                let count = if angry { 4 } else { 3 };
                for i in 0..count {
                    if crossed(0.15 + 0.65 * i as f32) {
                        let from = center + Vec2::new(side * 38.0, 4.0);
                        self.throw(ShotKind::Blob, from, Vec2::new(side * 165.0, 240.0));
                        self.fired = (0.0, from);
                        cue.shoot = true;
                    }
                }
                self.clock > 0.65 * count as f32 + 0.6
            }
            Trick::Blink => {
                for i in 0..BLINKS {
                    let start = i as f32 * BLINK;
                    if crossed(start) {
                        cue.smoke.push(center);
                        // Du cote ou il y a le plus de place, ou de l'autre.
                        let room = |way: f32| {
                            let x = hero.x + way * DISTANCE;
                            (self.left + half.x..self.right - half.x).contains(&x)
                        };
                        let way = if hero.x < center.x { -1.0 } else { 1.0 };
                        let way = if room(way) { way } else { -way };
                        self.position = Vec2::new(hero.x + way * DISTANCE, ground);
                    }
                    if crossed(start + AWAY) {
                        cue.puffs.push(self.feet());
                    }
                    if self.clock >= start {
                        self.facing_left = hero.x < self.position.x;
                    }
                    if crossed(start + APPEARED + 0.12) {
                        self.shoot_at(hero, if angry { 3 } else { 1 }, ShotKind::Fire, 240.0);
                        cue.shoot = true;
                    }
                }
                self.clock > BLINKS as f32 * BLINK
            }
            Trick::Tails => {
                for i in 0..5 {
                    if crossed(tail_leaves(i) - READY) {
                        cue.shoot = true;
                        self.fired = (0.0, center);
                    }
                }
                self.clock > tail_leaves(4) - READY + 0.5
            }
            Trick::Hook => {
                let throws = if angry { 2 } else { 1 };
                for i in 0..throws {
                    if crossed(0.1 + 2.15 * i as f32) {
                        let from = Vec2::new(center.x + side * 40.0, self.floor + 17.0);
                        self.throw(ShotKind::Hook, from, Vec2::X * side * HOOK_SPEED);
                        cue.shoot = true;
                    }
                }
                self.clock > 2.15 * throws as f32
            }
            Trick::Kegs => {
                let count = if angry { 4 } else { 3 };
                for i in 0..count {
                    if crossed(0.15 + 0.5 * i as f32) {
                        let from = center + Vec2::new(side * 30.0, 14.0);
                        let shift = [0.0, 130.0, -130.0, 0.0][i];
                        let edge = 30.0;
                        let x = (hero.x + shift).clamp(self.left + edge, self.right - edge);
                        let rise = self.floor + 13.0 - from.y;
                        let up = rise / KEG_FLIGHT + SHOT_GRAVITY / 2.0 * KEG_FLIGHT;
                        let velocity = Vec2::new((x - from.x) / KEG_FLIGHT, up);
                        self.throw(ShotKind::Keg, from, velocity);
                        self.fired = (0.0, from);
                        cue.shoot = true;
                    }
                }
                self.clock > 0.5 * count as f32 + KEG_FLIGHT + 0.5
            }
            Trick::Wave => {
                for i in 0..self.arms.len() {
                    if crossed(WAVE_STEP * i as f32) {
                        cue.bursts.push(Vec2::new(self.arms[i].x, self.floor));
                    }
                }
                self.clock > WAVE_STEP * (self.arms.len() - 1) as f32 + WAVE_UP
            }
        }
    }

    fn throw(&mut self, kind: ShotKind, from: Vec2, velocity: Vec2) {
        let mut shot = Shot::new(kind, from, velocity);
        shot.seed = self.shots.len();
        self.shots.push(shot);
    }

    /// Les bouts de ses tentacules sortent, du plus loin du heros au plus pres.
    fn line_up_arms(&mut self, hero: Vec2) {
        let gap = self.width() / ARMS as f32;
        let from_left = hero.x > self.center();
        self.arms = (0..ARMS)
            .map(|i| if from_left { i } else { ARMS - 1 - i })
            .map(|i| Arm {
                x: self.left + (i as f32 + 0.5) * gap,
                down: false,
            })
            .collect();
        // Aucun ne reste coince.
        self.stuck = usize::MAX;
    }

    /// La longueur d'un tentacule de la vague.
    pub(super) fn wave_length(&self, i: usize, long: f32) -> f32 {
        let tip = match self.state {
            Mood::Ready => return ARM_TIP * (self.clock / 0.3).min(1.0),
            _ => ARM_TIP,
        };
        let clock = self.clock - WAVE_STEP * i as f32;
        if clock < 0.0 {
            tip
        } else if clock < ARM_OUT {
            tip + (long - tip) * clock / ARM_OUT
        } else {
            let back = (clock - 0.45) / (WAVE_UP - 0.45);
            long * (1.0 - back.clamp(0.0, 1.0))
        }
    }

    fn light_tails(&mut self) {
        for i in 0..5 {
            let mut shot = Shot::new(ShotKind::Fire, self.position, Vec2::ZERO);
            shot.seed = i;
            shot.wait = tail_leaves(i) - 0.05;
            self.shots.push(shot);
        }
    }

    pub(super) fn move_shots(&mut self, dt: f32, cue: &mut Cue) {
        let (left, right, floor) = (self.left, self.right, self.floor);
        let (center, prey) = (self.position, self.prey);
        for shot in &mut self.shots {
            shot.age += dt;
            if shot.wait > 0.0 {
                // Une flamme tourne autour de Kuro, puis file vers le heros.
                shot.wait -= dt;
                let angle = 3.4 * shot.age + shot.seed as f32 * TAU / 5.0;
                let far = ORBIT * (shot.age / 0.3).min(1.0);
                shot.position = center + Vec2::from_angle(angle) * far;
                if shot.wait <= 0.0 {
                    let way = (prey - shot.position).normalize_or(Vec2::NEG_Y);
                    shot.velocity = way * 255.0;
                }
                continue;
            }
            if shot.falls() {
                shot.velocity.y -= SHOT_GRAVITY * dt;
            }
            shot.position += shot.velocity * dt;
            let rest = floor + shot.size().y / 2.0;
            let lands = shot.falls() && shot.velocity.y < 0.0 && shot.position.y <= rest;
            match shot.kind {
                ShotKind::Bee => {
                    let wave = 7.0 * (shot.age * 6.0 + shot.seed as f32).sin();
                    shot.position.y = shot.from.y + wave;
                }
                ShotKind::Blob if lands => {
                    shot.position.y = rest;
                    shot.velocity.y = 250.0;
                }
                // Il rebondit une fois.
                ShotKind::Candy if lands && shot.hops == 0 => {
                    shot.hops = 1;
                    let side = if shot.seed.is_multiple_of(2) {
                        1.0
                    } else {
                        -1.0
                    };
                    shot.velocity = Vec2::new(45.0 * side, 130.0);
                }
                ShotKind::Dung => {
                    let edge = shot.size().x / 2.0;
                    let inside = shot.position.x.clamp(left + edge, right - edge);
                    if inside != shot.position.x && shot.hops == 0 {
                        shot.hops = 1;
                        shot.position.x = inside;
                        shot.velocity.x *= -0.9;
                        cue.puffs.push(shot.position.with_y(floor));
                    }
                }
                ShotKind::Keg if shot.age > KEG_FLIGHT + KEG_FUSE => {
                    shot.kind = ShotKind::Blast;
                    shot.velocity = Vec2::ZERO;
                    shot.age = 0.0;
                    shot.position.y = floor + shot.size().y / 2.0;
                    cue.blasts.push(shot.position);
                }
                ShotKind::Keg if lands => {
                    shot.position.y = rest;
                    shot.velocity = Vec2::ZERO;
                }
                ShotKind::Hook => {
                    let edge = 10.0;
                    shot.position.x = shot.position.x.clamp(left + edge, right - edge);
                    if shot.hops == 0 && shot.age > HOOK_OUT {
                        shot.hops = 1;
                        shot.velocity.x = -shot.velocity.x;
                    }
                }
                _ => {}
            }
        }
        for shot in &self.shots {
            let burn = match shot.kind {
                ShotKind::Fire => Burn::Flame,
                ShotKind::Shell => Burn::Bomb,
                _ => continue,
            };
            let place = shot.position;
            if shot.wait <= 0.0 && place.y <= floor + 4.0 && (left..right).contains(&place.x) {
                cue.burns.push((place.with_y(floor), burn));
            }
        }
        self.shots.retain(|shot| match shot.kind {
            _ if shot.wait > 0.0 => true,
            ShotKind::Blast => shot.age < BLAST,
            // Revenu dans la main du capitaine.
            ShotKind::Hook if shot.hops > 0 => {
                (shot.position.x - shot.from.x) * shot.velocity.x < 0.0
            }
            _ => (left..right).contains(&shot.position.x) && shot.position.y > floor + 4.0,
        });
    }

    /// Le reste, dessine avec ses tirs : la chaine du crochet, et le sable au-dessus
    /// du scarabee. Son image, sa place et sa taille.
    pub(super) fn extras(&self, time: f32) -> Vec<(usize, Vec2, f32)> {
        let mut extras = Vec::new();
        if let Some(t) = self.doing(Trick::Burrow)
            && (0.25..BURST).contains(&t)
        {
            // Il tremble juste avant de jaillir.
            let still = t > TRACK;
            let shake = if still {
                3.0 * (time * 70.0).sin()
            } else {
                0.0
            };
            let place = Vec2::new(self.position.x + shake, self.floor + 14.0);
            let size = if still { 1.9 } else { 1.5 };
            extras.push((MOUND + (time * 12.0) as usize % 2, place, size));
        }
        for hook in self.shots.iter().filter(|s| s.kind == ShotKind::Hook) {
            // Du crochet jusqu'a sa main.
            let gap = hook.from.x - hook.position.x;
            let links = ((gap.abs() + 4.0) / 22.0) as usize;
            for i in 0..links.min(LINKS) {
                let x = hook.position.x + gap.signum() * (20.0 + 22.0 * i as f32);
                extras.push((LINK, hook.position.with_x(x), 0.7));
            }
        }
        extras
    }
}

/// Quand part la flamme de cette queue, depuis qu'elles sont allumees.
fn tail_leaves(i: usize) -> f32 {
    READY + 0.25 + 0.42 * i as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;
    const KINDS: [Kind; 6] = [
        Kind::Scarab,
        Kind::Queen,
        Kind::Jelly,
        Kind::Kuro,
        Kind::Captain,
        Kind::Kraken,
    ];

    /// Au deuxieme tour, puis a chaque tour, chacun fait une ruse, toujours
    /// l'autre. Elles finissent toutes, et il reste dans son arene.
    #[test]
    fn every_boss_takes_turns_with_its_tricks() {
        for kind in KINDS {
            let mut boss = Boss::new(kind, 0.0, 768.0, 64.0, 400.0);
            let hero = Vec2::new(150.0, 80.0);
            let (mut seen, mut last, mut most) = (Vec::new(), Mood::Asleep, 0);
            for _ in 0..(60.0 / DT) as usize {
                boss.act(hero, DT);
                if boss.state == Mood::Trick && last != Mood::Trick {
                    assert!(boss.attacks > 0, "{kind:?}");
                    seen.push(boss.trick());
                }
                last = boss.state;
                most = most.max(boss.shots.len() + boss.extras(0.0).len());
                assert!((0.0..768.0).contains(&boss.position.x));
                let image = boss.image(boss.clock);
                assert!(
                    image
                        < if kind == Kind::Kraken {
                            KRAKEN_POSES
                        } else {
                            POSES
                        }
                );
            }
            assert!(seen.len() >= 3, "{kind:?} {seen:?}");
            assert!(seen.windows(2).all(|pair| pair[0] != pair[1]), "{seen:?}");
            assert!(most <= SHOTS, "{kind:?} {most}");
        }
    }

    /// Chaque ruse s'annonce : son bruit une fois, au debut, et son medaillon
    /// tout du long, dans l'arene. Le scarabee previent encore avant de jaillir.
    #[test]
    fn every_trick_gives_a_warning() {
        let mut seen = std::collections::HashSet::new();
        for kind in KINDS {
            for tricks in 0..2 {
                let mut boss = Boss::new(kind, 0.0, 768.0, 64.0, 400.0);
                (boss.tricks, boss.mess) = (tricks, 1);
                boss.enter(Mood::Ready);
                let trick = boss.trick();
                assert!(seen.insert(trick));
                let (mut calls, mut shown) = (Vec::new(), 0.0);
                while matches!(boss.state, Mood::Ready | Mood::Trick) {
                    let ready = boss.state == Mood::Ready;
                    let cue = boss.act(Vec2::new(150.0, 80.0), DT);
                    if let Some(omen) = cue.omen {
                        assert_eq!(omen, trick);
                        calls.push(ready);
                    }
                    if ready && boss.state == Mood::Ready {
                        shown += DT;
                        let omen = boss.omen().unwrap();
                        assert_eq!((omen.trick, omen.alpha), (trick, 1.0));
                        assert!((boss.floor..boss.roof).contains(&omen.place.y));
                    }
                }
                let burrows = trick == Trick::Burrow;
                let wanted: &[bool] = if burrows { &[true, false] } else { &[true] };
                assert_eq!(calls, wanted, "{trick:?}");
                assert!(shown > 0.8, "{trick:?} {shown}");
                assert!(boss.omen().is_none());
            }
        }
        assert_eq!(seen.len(), TRICKS);
    }

    /// Un medaillon par ruse, en deux images.
    #[test]
    fn every_trick_has_its_badge() {
        let png = std::fs::read("assets/omens.png").unwrap();
        let size = [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()));
        assert_eq!(size, [(OMEN + 2) * TRICKS as u32, 2 * (OMEN + 2)]);
    }

    /// Enfoui, ou dans la fumee, il ne touche personne ; et Kuro ne revient pas
    /// sur le heros.
    #[test]
    fn nobody_is_hurt_by_a_hidden_boss() {
        for (kind, trick) in [(Kind::Scarab, Trick::Burrow), (Kind::Kuro, Trick::Blink)] {
            for x in [60.0, 384.0, 700.0] {
                let mut boss = Boss::new(kind, 0.0, 768.0, 64.0, 400.0);
                boss.enter(Mood::Trick);
                assert_eq!(boss.trick(), trick);
                let hero = Vec2::new(x, 80.0);
                let mut away = 0;
                while boss.state == Mood::Trick {
                    boss.act(hero, DT);
                    if boss.is_away() {
                        away += 1;
                        boss.shots.clear();
                        assert_eq!(boss.touch(boss.position, Vec2::X, Blow::default()), None);
                    } else if kind == Kind::Kuro && boss.state == Mood::Trick {
                        assert!((boss.position.x - x).abs() > 150.0, "{x}");
                    }
                }
                assert!(away > 60, "{kind:?}");
            }
        }
    }

    /// Un baril ne fait rien tant qu'il n'explose pas ; le crochet revient.
    #[test]
    fn kegs_blow_up_and_the_hook_comes_back() {
        let mut boss = Boss::new(Kind::Captain, 0.0, 768.0, 64.0, 700.0);
        for kind in [ShotKind::Keg, ShotKind::Hook] {
            boss.shots.clear();
            boss.throw(kind, Vec2::new(660.0, 81.0), Vec2::new(-300.0, 0.0));
            let (mut blasts, mut reach) = (0, 660.0_f32);
            for _ in 0..240 {
                let mut cue = Cue::default();
                boss.move_shots(DT, &mut cue);
                blasts += cue.blasts.len();
                for shot in &boss.shots {
                    reach = reach.min(shot.position.x);
                    assert_eq!(shot.harms(), shot.kind != ShotKind::Keg);
                }
            }
            assert_eq!(blasts, usize::from(kind == ShotKind::Keg));
            assert!(boss.shots.is_empty());
            assert!(kind == ShotKind::Keg || reach < 400.0);
        }
    }

    /// A la moitie de sa vie, il se met en colere, une seule fois.
    #[test]
    fn every_boss_gets_angry_once() {
        for kind in KINDS {
            let mut boss = Boss::new(kind, 0.0, 768.0, 64.0, 400.0);
            let mut angry = 0;
            while boss.hp > 1 {
                let before = boss.furious;
                boss.wound();
                while boss.state == Mood::Hurt {
                    boss.act(Vec2::new(100.0, 80.0), DT);
                }
                assert_eq!(boss.state == Mood::Rage, boss.furious && !before);
                angry += usize::from(boss.state == Mood::Rage);
            }
            assert_eq!(angry, 1, "{kind:?}");
        }
    }
}
