//! Les petites phrases de Kitsu et des ennemis, dans une bulle au-dessus de leur
//! tete. Elles ne touchent a rien : le jeu continue, et n'en depend jamais.
//!
//! Elles restent rares. Un silence suit chaque bulle, chaque sujet se repose,
//! et une phrase ne revient pas avant que toutes les autres du meme sujet aient
//! ete dites, meme d'une partie a l'autre (talk.json). Les textes sont dans
//! chatter/lines.rs, et les bulles viennent de generate_talk.py.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use bevy::{
    prelude::*,
    sprite::Anchor,
    text::{LineHeight, TextLayoutInfo},
};
use serde::{Deserialize, Serialize};

use crate::{
    achievements::Feat,
    camera::{GameCamera, camera_follow, view_width},
    debug::time_flows,
    disk,
    enemy::{Dying, Enemy},
    game::{Game, Status},
    hero::Acting,
    lang::tr,
    level::{LESSON, Level, LevelEntity},
    menu::AppState,
    physics::{TILE, step},
    player::Player,
    players::player_path,
    poster::Poster,
    results::overshoot,
    save::write_json,
    scrap,
    settings::Settings,
    sound::Sfx,
    tanuki::Tanuki,
    times::LevelTime,
    treant::Mood,
    ui::LARGE,
};

mod lines;
mod snail;
use lines::{Animal, Event, Line, RARE_FOE, RARE_FOX, Tone, Words, lines};
pub use snail::{CELL as SNAIL, MEADOW, Portrait, SAG, Snail, portrait, rug_image, spawn_snail};

const FILE: &str = "talk.json";

/// Le silence apres une bulle, et ce que le hasard y ajoute.
const QUIET: f32 = 15.0;
const MORE_QUIET: f32 = 13.0;
/// Ce qui n'arrive qu'une fois attend moins.
const BREATH: f32 = 2.5;
/// Le hasard a dit non : ce sujet attend avant de retenter sa chance.
const MISSED: f32 = 8.0;
/// La chance qu'une perle remplace une phrase ordinaire.
const RARE: f32 = 1.0 / 25.0;

/// On se parle d'assez pres pour se voir.
const NEAR: Vec2 = Vec2::new(7.0 * TILE, 4.5 * TILE);
const HUSH_NEAR: f32 = 4.5 * TILE;
/// Il voit venir un tronc de cette distance.
const LOG_SEEN: f32 = 10.0 * TILE;
/// Il ne bouge plus depuis ce temps.
const BORED: f32 = 5.0;
/// Il baille, puis il dort (voir hero.rs).
const YAWNS: f32 = 9.0;
const ASLEEP: f32 = 13.0;
/// L'instant ou il regarde ou il est.
const ARRIVAL: f32 = 1.4;

/// Une seule personne ne dit pas deux choses.
#[derive(Component)]
struct Spoken;

/// Celui qui parle : un ennemi, le tanuki, ou `None` pour Kitsu.
type Who = Option<Entity>;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Subject {
    /// Kitsu decouvre cet animal, une seule fois dans toute la partie.
    Meet(Animal),
    /// L'animal voit Kitsu.
    Greet(Animal),
    Event(Event),
}

/// La chance d'en parler, puis le repos du sujet.
struct Habit {
    odds: f32,
    rest: f32,
}

impl Subject {
    fn lines(self) -> &'static [Line] {
        match self {
            Self::Meet(animal) => &animal.voice().meet,
            Self::Greet(animal) => &animal.voice().greet,
            Self::Event(event) => lines(event),
        }
    }

    fn habit(self) -> Habit {
        let (odds, rest) = match self {
            Self::Meet(_) => (1.0, 0.0),
            Self::Greet(_) => (0.35, 45.0),
            Self::Event(event) => match event {
                Event::World(_) => (0.5, 0.0),
                Event::LastLife => (1.0, 60.0),
                Event::Asleep => (1.0, 60.0),
                Event::Again => (0.45, 40.0),
                Event::LogComes
                | Event::Chased
                | Event::Hunted
                | Event::LavaRises
                | Event::Dragged => (1.0, 60.0),
                Event::Phew | Event::Escapes | Event::Cooler => (0.8, 60.0),
                Event::Uproots => (1.0, 20.0),
                Event::Timber | Event::Tumbles => (0.6, 45.0),
                Event::Bored | Event::Giant | Event::Hidden | Event::Dark => (0.8, 120.0),
                Event::Poster | Event::Torn => (0.6, 240.0),
                Event::Combo | Event::Wolf | Event::Star => (0.7, 60.0),
                Event::Hush | Event::Medal | Event::Ride => (0.5, 70.0),
                Event::Dazzled | Event::SeesWolf => (0.5, 60.0),
                Event::Charge | Event::Dream | Event::Gloat => (0.35, 45.0),
                Event::Witness | Event::Pity => (0.3, 50.0),
            },
        };
        Habit { odds, rest }
    }

    /// Une phrase de Kitsu.
    fn is_fox(self) -> bool {
        match self {
            Self::Meet(_) => true,
            Self::Greet(_) => false,
            Self::Event(event) => !matches!(
                event,
                Event::Charge
                    | Event::Timber
                    | Event::Tumbles
                    | Event::Uproots
                    | Event::Dream
                    | Event::Witness
                    | Event::Gloat
                    | Event::Dazzled
                    | Event::SeesWolf
                    | Event::Pity
            ),
        }
    }

    /// Les moments calmes ou une perle peut se glisser.
    fn may_be_rare(self) -> bool {
        let calm = [Event::Bored, Event::Again, Event::Medal, Event::Pity];
        matches!(self, Self::Greet(_)) || calm.iter().any(|&event| self == Self::Event(event))
    }
}

/// Ce qui a deja ete dit : talk.json.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Memory {
    /// Les animaux deja rencontres.
    met: BTreeSet<String>,
    /// Combien de fois chaque phrase a servi, par son texte francais.
    heard: BTreeMap<String, u32>,
    /// Combien de discussions avec l'escargot, par niveau (voir snail.rs).
    snail: BTreeMap<usize, u32>,
}

impl Memory {
    fn load() -> Self {
        disk::read(&player_path(FILE)).unwrap_or_default()
    }

    fn times(&self, line: &Line) -> u32 {
        self.heard.get(line.words.0).copied().unwrap_or(0)
    }

    fn has_met(&self, animal: Animal) -> bool {
        self.met.contains(&format!("{animal:?}"))
    }

    /// Au hasard parmi les moins entendues.
    fn draw(&mut self, pool: &'static [Line], roll: f32) -> &'static Line {
        let least = pool.iter().map(|line| self.times(line)).min().unwrap_or(0);
        let fresh: Vec<_> = pool
            .iter()
            .filter(|line| self.times(line) == least)
            .collect();
        let line = fresh[((roll * fresh.len() as f32) as usize).min(fresh.len() - 1)];
        *self.heard.entry(line.words.0.into()).or_default() += 1;
        line
    }
}

/// Une reponse qui attend la fin de la premiere bulle.
struct Answer {
    who: Who,
    words: Words,
}

#[derive(Resource, Default)]
pub struct Chatter {
    memory: Memory,
    changed: bool,
    clock: f32,
    /// Le silence dure jusque-la, et jusqu'ici pour ce qui n'arrive qu'une fois.
    quiet: f32,
    breath: f32,
    rests: HashMap<Subject, f32>,
    answer: Option<Answer>,
}

impl Chatter {
    /// Un autre joueur : ce qu'il a deja entendu.
    pub fn reload(&mut self) {
        *self = Self {
            memory: Memory::load(),
            ..default()
        };
    }

    /// Comme au premier lancement.
    pub fn erase(&mut self) {
        self.memory = Memory::default();
        self.store();
    }

    /// L'escargot s'est presente sur l'ecran de bienvenue.
    pub fn meet_snail(&mut self) {
        self.memory.snail.entry(LESSON).or_default();
        self.store();
    }

    fn store(&mut self) {
        self.changed = false;
        if let Err(error) = write_json(FILE, &self.memory) {
            warn!("Impossible d'enregistrer les repliques : {error}");
        }
    }

    /// Un sujet se presente : y a-t-il quelque chose a dire, maintenant ?
    /// `roll` donne des nombres de 0 a 1.
    fn pick(
        &mut self,
        subject: Subject,
        mut roll: impl FnMut() -> f32,
    ) -> Option<(&'static Line, Tone)> {
        let pool = subject.lines();
        let new = pool.iter().all(|line| self.memory.times(line) == 0);
        let once = match subject {
            Subject::Meet(animal) if self.memory.has_met(animal) => return None,
            Subject::Meet(_) | Subject::Event(Event::LastLife) => true,
            // Il vient souvent de parler de la boule : il n'attend pas.
            Subject::Event(Event::LogComes | Event::Chased | Event::Phew) => true,
            Subject::Event(Event::Hunted | Event::Escapes | Event::Uproots) => true,
            Subject::Event(Event::LavaRises | Event::Cooler | Event::Dragged) => true,
            // La premiere fois dans ce monde, ou devant une affiche.
            Subject::Event(Event::World(_) | Event::Poster | Event::Torn) => new,
            _ => false,
        };
        let wait = if once { self.breath } else { self.quiet };
        let rest = self.rests.get(&subject).copied().unwrap_or(0.0);
        if self.clock < wait.max(rest) {
            return None;
        }
        let Habit { odds, rest } = subject.habit();
        if !once && roll() >= odds {
            self.rests.insert(subject, self.clock + MISSED);
            return None;
        }
        self.rests.insert(subject, self.clock + rest);
        self.changed = true;
        if let Subject::Meet(animal) = subject {
            self.memory.met.insert(format!("{animal:?}"));
        }
        if subject.may_be_rare() && roll() < RARE {
            let pool: &'static [Line] = if subject.is_fox() {
                &RARE_FOX
            } else {
                &RARE_FOE
            };
            return Some((self.memory.draw(pool, roll()), Tone::Gold));
        }
        let line = self.memory.draw(pool, roll());
        let plain = if subject.is_fox() {
            Tone::Fox
        } else {
            Tone::Foe
        };
        Some((line, line.tone.unwrap_or(plain)))
    }

    /// Une bulle s'ouvre pour ce temps : ensuite, le silence.
    fn hold(&mut self, time: f32, luck: f32) {
        self.breath = self.clock + time + BREATH;
        self.quiet = self.clock + time + QUIET + MORE_QUIET * luck;
    }
}

/// Les memes tirages a chaque prise.
#[cfg(feature = "capture")]
pub use crate::capture::random;

/// Un nombre au hasard, de 0 a 1.
#[cfg(not(feature = "capture"))]
pub fn random() -> f32 {
    use std::hash::{BuildHasher, RandomState};
    // Chaque `RandomState` a sa propre graine.
    (RandomState::new().hash_one(0) % 10_000) as f32 / 10_000.0
}

/// Les six bulles de talk.png, puis leurs pointes.
#[derive(Resource)]
struct TalkArt(Handle<Image>);

pub struct ChatterPlugin;

impl Plugin for ChatterPlugin {
    fn build(&self, app: &mut App) {
        let image = app.world().resource::<AssetServer>().load("talk.png");
        app.insert_resource(TalkArt(image))
            .insert_resource(Chatter {
                memory: Memory::load(),
                ..default()
            })
            .add_systems(
                Update,
                (snail::talk, listen, move_bubble)
                    .chain()
                    .after(camera_follow)
                    .run_if(in_state(AppState::Playing))
                    .run_if(time_flows),
            )
            .add_plugins(snail::SnailPlugin)
            .add_systems(OnExit(AppState::Playing), |mut chatter: ResMut<Chatter>| {
                if chatter.changed {
                    chatter.store();
                }
            });
    }
}

/// L'image d'avant, pour remarquer ce qui change.
#[derive(Default)]
struct Before {
    level: usize,
    time: f32,
    lives: u32,
    dying: bool,
    /// Il vient de perdre une vie, et n'est pas encore releve.
    lost: bool,
    medals: usize,
    place: Vec2,
    still: f32,
    stomps: u32,
    wolf: bool,
    star: bool,
    hidden: bool,
    dark: bool,
    chased: bool,
    hunted: bool,
    /// La lave monte sous lui.
    melts: bool,
    /// Un tapis l'emporte vers un broyeur.
    dragged: bool,
}

/// Regarde ce qui se passe, et choisit peut-etre une phrase.
#[allow(clippy::too_many_arguments)]
fn listen(
    mut commands: Commands,
    (time, now): (Res<Time>, Res<LevelTime>),
    (game, level, settings): (Res<Game>, Res<Level>, Res<Settings>),
    mut chatter: ResMut<Chatter>,
    mut before: Local<Before>,
    mut feats: MessageReader<Feat>,
    hero: Single<(&Transform, &Player)>,
    foes: Query<(Entity, &Enemy, Has<Spoken>)>,
    fallen: Query<&Transform, Added<Dying>>,
    tanukis: Query<(Entity, &Tanuki)>,
    camera: Single<(&Transform, &Projection), With<GameCamera>>,
    (bubbles, posters): (Query<(), With<Bubble>>, Query<&Poster>),
    art: Res<TalkArt>,
    mut sfx: MessageWriter<Sfx>,
) {
    let (place, player) = *hero;
    let place = place.translation.truncate();
    let dt = step(&time);
    chatter.clock += dt;
    let last = std::mem::take(&mut *before);
    let started = last.level != game.level || now.seconds() < last.time;
    let died = !started && (last.lost || game.lives < last.lives);
    let alive = player.death.is_none();
    let still = place.distance(last.place) < 0.5 && alive;
    let feats: Vec<_> = feats.read().copied().collect();
    let stomped = feats
        .iter()
        .filter(|feat| matches!(feat, Feat::Enemy))
        .count() as u32;
    let stomps = if player.grounded {
        0
    } else {
        last.stomps + stomped
    };
    *before = Before {
        level: game.level,
        time: now.seconds(),
        lives: game.lives,
        dying: !alive,
        lost: died && !alive,
        medals: game.medals.iter().filter(|&&taken| taken).count(),
        place,
        still: if still { last.still + dt } else { 0.0 },
        stomps,
        wolf: player.wolf,
        star: player.star > 0.0,
        hidden: level.hidden_at(place.x).is_some(),
        dark: level.is_dark(place.x),
        chased: foes
            .iter()
            .any(|(_, foe, _)| foe.avalanches() && !foe.is_broken()),
        hunted: foes.iter().any(|(_, foe, _)| foe.hunts()),
        melts: level.tides.iter().any(|tide| tide.chases(place)),
        dragged: scrap::drags(&level, place),
    };
    if started {
        // Un nouveau niveau commence par une page blanche.
        chatter.quiet = chatter.quiet.min(chatter.clock);
        chatter.answer = None;
    }
    // La lecon explique deja assez de choses.
    if !settings.chatter || game.level == LESSON || game.status != Status::Playing {
        chatter.answer = None;
        return;
    }
    if !bubbles.is_empty() {
        return;
    }
    let mut speak = |chatter: &mut Chatter, who: Who, words: Words, tone: Tone| {
        if let Some(entity) = who {
            commands.entity(entity).try_insert(Spoken);
        }
        let bubble = Bubble::new(who, words);
        chatter.hold(bubble.life, random());
        // Un murmure ne fait pas de bruit.
        if tone != Tone::Whisper {
            sfx.write(if who.is_none() {
                Sfx::Chirp
            } else {
                Sfx::Mumble
            });
        }
        let zoom = settings.text_size.zoom();
        open_bubble(&mut commands, &art, bubble, tone, zoom);
    };
    if let Some(Answer { who, words }) = chatter.answer.take() {
        let there = who.is_none_or(|entity| foes.contains(entity) || tanukis.contains(entity));
        if alive && there {
            let tone = if who.is_none() { Tone::Fox } else { Tone::Foe };
            speak(&mut chatter, who, words, tone);
        }
        return;
    }

    let (view, projection) = *camera;
    let half = view_width(projection) / 2.0 - TILE;
    let seen = |at: Vec2| (at.x - view.translation.x).abs() < half;
    let near = |foe: &Enemy| {
        let gap = (foe.position - place).abs();
        gap.cmplt(NEAR).all() && seen(foe.position)
    };
    let mut around: Vec<_> = foes.iter().filter(|(_, foe, _)| near(foe)).collect();
    around.sort_by(|a, b| {
        let far = |foe: &Enemy| foe.position.distance(place);
        far(a.1).total_cmp(&far(b.1))
    });

    // Du plus important au plus banal.
    let mut subjects: Vec<(Subject, Who)> = Vec::new();
    let mut tell = |event: Event, who: Who| subjects.push((Subject::Event(event), who));
    if died && alive {
        let last = game.lives == 1;
        tell(if last { Event::LastLife } else { Event::Again }, None);
    }
    let fighting = level.boss.as_ref().is_some_and(|boss| boss.is_fighting());
    let animal = |foe: &Enemy| Animal::of(foe.kind, level.theme);
    if !fighting {
        if !started && last.time < ARRIVAL && now.seconds() >= ARRIVAL {
            tell(Event::World(level.theme), None);
        }
        let awake = around
            .iter()
            .filter(|(_, foe, spoken)| !spoken && !foe.is_dozing());
        let first = |wanted: &dyn Fn(&Enemy) -> bool| {
            let mut found = awake.clone().filter(|(_, foe, _)| wanted(foe));
            found.next().map(|&(entity, ..)| entity)
        };
        let watcher = first(&|foe| foe.notices(place, &level));
        for (event, happens) in [
            (Event::Wolf, player.wolf && !last.wolf),
            (Event::Star, player.star > 0.0 && !last.star),
            (Event::Medal, before.medals > last.medals),
            (Event::Hidden, before.hidden && !last.hidden),
            (Event::Dark, before.dark && !last.dark),
            (Event::Combo, stomps >= 3 && last.stomps < 3),
            (Event::Chased, before.chased && place.x != last.place.x),
            (Event::Phew, alive && last.chased && !before.chased),
            (Event::Hunted, before.hunted && place.x != last.place.x),
            (Event::Escapes, alive && last.hunted && !before.hunted),
            (Event::Dragged, alive && before.dragged),
            (Event::LavaRises, alive && before.melts),
            (Event::Cooler, alive && !died && last.melts && !before.melts),
        ] {
            if happens && !started {
                tell(event, None);
            }
        }
        if feats.iter().any(|feat| matches!(feat, Feat::Ride(_))) {
            let friend = tanukis.iter().find(|(_, tanuki)| tanuki.is_ridden());
            tell(Event::Ride, friend.map(|(entity, _)| entity));
        }
        let poster = posters.iter().find(|poster| poster.is_behind(place));
        if let Some(poster) = poster.filter(|_| alive && place.x > last.place.x) {
            tell(
                if poster.torn {
                    Event::Torn
                } else {
                    Event::Poster
                },
                None,
            );
        }
        // Ils viennent de plus loin que les autres.
        let hauler = |wanted: &dyn Fn(&Enemy) -> bool| {
            let mut found = foes.iter().filter(|(_, foe, _)| {
                let high = (foe.position.y - place.y).abs() < LOG_SEEN;
                wanted(foe) && high && seen(foe.position)
            });
            found.next().map(|(entity, ..)| entity)
        };
        let log = foes.iter().find_map(|(_, foe, _)| foe.rolling_log());
        if alive && log.is_some_and(|log| seen(log) && log.distance(place) < LOG_SEEN) {
            tell(Event::LogComes, None);
        }
        for (event, who) in [
            (Event::Gloat, watcher.filter(|_| !alive && !last.dying)),
            (Event::Charge, first(&Enemy::is_about_to_charge)),
            (Event::Timber, hauler(&Enemy::is_heaving)),
            (Event::Tumbles, hauler(&Enemy::avalanches)),
            (Event::Uproots, hauler(&|foe| foe.tree.mood == Mood::Wakes)),
            (Event::Dazzled, watcher.filter(|_| player.star > 1.0)),
            (Event::SeesWolf, watcher.filter(|_| player.wolf)),
            (Event::Witness, watcher.filter(|_| !fallen.is_empty())),
            (Event::Pity, watcher.filter(|_| alive && game.lives == 1)),
        ] {
            if who.is_some() {
                tell(event, who);
            }
        }
        let mut dozing = around.iter().filter(|(_, foe, _)| foe.is_dozing());
        if let Some(&(entity, foe, spoken)) = dozing.next() {
            if !spoken {
                tell(Event::Dream, Some(entity));
            }
            if foe.position.distance(place) < HUSH_NEAR && !foe.is_still() {
                tell(Event::Hush, None);
            }
        }
        let giant = level.boss.as_ref().filter(|boss| !boss.is_beaten());
        if giant.is_some_and(|boss| boss.doorstep().distance(place) < 3.0 * TILE) {
            tell(Event::Giant, None);
        }
        // Il s'ennuie, puis il reve tout haut.
        if before.still > ASLEEP {
            tell(Event::Asleep, None);
        } else if (BORED..YAWNS).contains(&before.still) {
            tell(Event::Bored, None);
        }
        // Endormi, il ne voit personne.
        if alive && before.still < YAWNS {
            for (entity, foe, spoken) in &around {
                if !foe.notices(place, &level) {
                    continue;
                }
                // L'arbre : ce n'est pas le moment de bavarder.
                if matches!(foe.tree.mood, Mood::Wakes | Mood::Hunts) {
                    continue;
                }
                // Il le remarque avant d'etre dessus : c'est le moment d'en rire.
                // L'arbre, lui, ne ronfle plus une fois reveille.
                if foe.tree.mood == Mood::Asleep {
                    subjects.insert(0, (Subject::Meet(animal(foe)), Some(*entity)));
                }
                if !spoken && !foe.is_dozing() {
                    subjects.push((Subject::Greet(animal(foe)), Some(*entity)));
                }
            }
        }
    }
    for (subject, other) in subjects {
        let Some((line, tone)) = chatter.pick(subject, random) else {
            continue;
        };
        let (who, listener) = if subject.is_fox() {
            (None, other)
        } else {
            (other, None)
        };
        speak(&mut chatter, who, line.words, tone);
        chatter.answer = line.reply.map(|words| Answer {
            who: listener,
            words,
        });
        return;
    }
}

/// Une grande police reduite : nette malgre le zoom de la camera.
const ZOOM: f32 = 10.0 / 27.0;
/// Devant tout, meme l'obscurite de la foret (voir dark.rs).
const FRONT: f32 = 7.6;
/// Lettres par seconde, puis le temps de lire.
const WRITING: f32 = 42.0;
const READING: f32 = 0.034;
const SHORTEST: f32 = 1.5;
const LONGEST: f32 = 3.8;
const POP: f32 = 0.24;
const CLOSE: f32 = 0.14;
const LINE: LineHeight = LineHeight::RelativeToFont(0.82);
/// Une ligne, en lettres.
const WIDTH: usize = 23;

/// Les images de talk.png, affichees deux fois plus grandes.
const CELL: f32 = 12.0;
const BORDER: f32 = 4.0;
const TAIL: Vec2 = Vec2::new(8.0, 7.0);
/// La pointe recouvre le bord de la bulle.
const OVERLAP: f32 = 4.0;
const PADDING: Vec2 = Vec2::new(8.0, 3.0);
const MARGIN: f32 = 8.0;
/// Sous le compteur, en haut de l'ecran.
const HUD: f32 = 64.0;
/// Le vide au-dessus des oreilles, dans les images.
const ABOVE: f32 = 2.0;

#[derive(Component)]
pub struct Bubble {
    who: Who,
    text: String,
    age: f32,
    life: f32,
    /// La ou etait sa tete, s'il disparait.
    from: Option<Vec2>,
    /// Dans une discussion que le joueur a voulue : elle s'ouvre meme sans les
    /// petites phrases.
    wanted: bool,
}
#[derive(Component)]
struct Paper;
#[derive(Component)]
struct Tail;
#[derive(Component)]
struct Written;
/// La suite, invisible : la bulle a tout de suite sa taille.
#[derive(Component)]
struct Unwritten;

impl Bubble {
    fn new(who: Who, words: Words) -> Self {
        Self::of(who, tr(words.0, words.1))
    }

    fn of(who: Who, text: &str) -> Self {
        let text = wrap(text);
        let letters = text.chars().count() as f32;
        let time = 0.7 + letters * (1.0 / WRITING + READING);
        Self {
            who,
            text,
            age: 0.0,
            life: time.clamp(SHORTEST, LONGEST),
            from: None,
            wanted: false,
        }
    }
}

/// Coupe en lignes a peu pres egales. " !" ne quitte jamais son mot.
fn wrap(text: &str) -> String {
    let mut words: Vec<String> = Vec::new();
    for word in text.split(' ') {
        let sticks = !word.chars().any(char::is_alphanumeric) && word != "«" && word != "…";
        match words.last_mut() {
            Some(last) if sticks || last.ends_with('«') => *last = format!("{last} {word}"),
            _ => words.push(word.into()),
        }
    }
    let count = text.chars().count();
    let rows = count.div_ceil(WIDTH);
    (count.div_ceil(rows.max(1))..)
        .map(|width| {
            let mut lines: Vec<String> = Vec::new();
            for word in &words {
                match lines.last_mut() {
                    Some(line) if line.chars().count() + word.chars().count() < width => {
                        *line = format!("{line} {word}");
                    }
                    _ => lines.push(word.clone()),
                }
            }
            lines
        })
        .find(|lines| lines.len() <= rows.max(1))
        .unwrap_or_default()
        .join("\n")
}

fn open_bubble(commands: &mut Commands, art: &TalkArt, bubble: Bubble, tone: Tone, zoom: f32) {
    let font = || TextFont {
        font_size: FontSize::Px(LARGE * zoom),
        ..default()
    };
    let column = tone as usize as f32;
    let part = |left: f32, top: f32, size: Vec2| {
        let corner = Vec2::new(left, top);
        Some(Rect::from_corners(corner, corner + size))
    };
    let ink = match tone {
        Tone::Shout => Color::srgb_u8(170, 28, 40),
        Tone::Whisper => Color::srgb_u8(70, 88, 150),
        Tone::Gold => Color::srgb_u8(140, 84, 8),
        Tone::Fox | Tone::Foe | Tone::Friend => Color::srgb_u8(50, 32, 52),
    };
    let rest = bubble.text.clone();
    commands.spawn((
        LevelEntity,
        bubble,
        Transform::from_scale(Vec3::ZERO),
        Visibility::Inherited,
        children![
            (
                Paper,
                Sprite {
                    image: art.0.clone(),
                    rect: part((CELL + 2.0) * column + 1.0, 1.0, Vec2::splat(CELL)),
                    image_mode: SpriteImageMode::Sliced(TextureSlicer {
                        border: BorderRect::all(BORDER),
                        max_corner_scale: 2.0,
                        ..default()
                    }),
                    ..default()
                },
            ),
            (
                Tail,
                Sprite {
                    image: art.0.clone(),
                    rect: part((CELL + 2.0) * column + 1.0, CELL + 3.0, TAIL),
                    custom_size: Some(TAIL * 2.0),
                    ..default()
                },
                Transform::from_xyz(0.0, TAIL.y, 0.05),
            ),
            (
                Written,
                Text2d::default(),
                font(),
                LINE,
                TextColor(ink),
                TextLayout::justify(Justify::Center),
                Transform::from_xyz(0.0, 0.0, 0.1).with_scale(Vec3::new(ZOOM, ZOOM, 1.0)),
                children![(
                    Unwritten,
                    TextSpan::new(rest),
                    font(),
                    LINE,
                    TextColor(Color::NONE)
                )],
            ),
        ],
    ));
}

/// Sa taille a cet instant : elle surgit, puis se referme.
fn swell(age: f32, life: f32) -> f32 {
    if age < life {
        overshoot(age / POP).max(0.0)
    } else {
        (1.0 - (age - life) / CLOSE).max(0.0)
    }
}

/// Suit celui qui parle, ecrit, et se referme. Trop loin, ou ecrase : elle se
/// tait aussitot.
#[allow(clippy::type_complexity)]
fn move_bubble(
    mut commands: Commands,
    time: Res<Time>,
    (game, settings): (Res<Game>, Res<Settings>),
    mut bubbles: Query<(Entity, &mut Bubble, &mut Transform, &Children)>,
    speakers: Query<
        (&Transform, &Sprite, &Anchor),
        (
            Or<(With<Enemy>, With<Tanuki>, With<Snail>)>,
            Without<Bubble>,
        ),
    >,
    hero: Single<(&Transform, &Player, &Acting), Without<Bubble>>,
    camera: Single<(&Transform, &Projection), (With<GameCamera>, Without<Bubble>)>,
    mut parts: Query<
        (&mut Sprite, &mut Transform, Has<Paper>),
        (
            Or<(With<Paper>, With<Tail>)>,
            Without<Bubble>,
            Without<Enemy>,
            Without<Tanuki>,
            Without<Snail>,
            Without<Player>,
            Without<GameCamera>,
        ),
    >,
    mut texts: Query<
        (&mut Text2d, &TextLayoutInfo, &mut Transform, &Children),
        (
            With<Written>,
            Without<Bubble>,
            Without<Paper>,
            Without<Tail>,
            Without<Enemy>,
            Without<Tanuki>,
            Without<Snail>,
            Without<Player>,
            Without<GameCamera>,
        ),
    >,
    mut rests: Query<&mut TextSpan, With<Unwritten>>,
) {
    let (view, projection) = *camera;
    let view = view.translation.truncate();
    let half = Vec2::new(view_width(projection), crate::level::HEIGHT as f32 * TILE) / 2.0;
    for (entity, mut bubble, mut transform, children) in &mut bubbles {
        bubble.age += step(&time);
        let head = match bubble.who {
            None => {
                let (place, player, acting) = *hero;
                let tall = match (player.wolf, player.mount) {
                    (false, false) => 36.0,
                    (true, false) => 46.0,
                    (_, true) => 58.0,
                };
                Some(place.translation.truncate() + Vec2::new(acting.shift, tall))
            }
            Some(speaker) => speakers.get(speaker).ok().map(|(place, sprite, anchor)| {
                let tall = sprite.custom_size.map_or(TILE, |size| size.y);
                let top = (0.5 - anchor.0.y) * tall;
                place.translation.truncate() + Vec2::Y * (top + ABOVE)
            }),
        };
        let gone = head.is_none_or(|head| (head.x - view.x).abs() > half.x);
        // Touche, il a autre chose a dire.
        let hurt = bubble.who.is_none() && hero.1.death.is_some();
        let silenced = !settings.chatter && !bubble.wanted;
        if gone || hurt || silenced || game.status != Status::Playing {
            bubble.life = bubble.life.min(bubble.age);
        }
        bubble.from = head.or(bubble.from);
        if bubble.age > bubble.life + CLOSE {
            commands.entity(entity).despawn();
            continue;
        }
        let Some(head) = bubble.from else {
            continue;
        };

        let count = (bubble.age - POP / 2.0).max(0.0) * WRITING;
        let at = bubble.text.char_indices().nth(count as usize);
        let (done, rest) = bubble
            .text
            .split_at(at.map_or(bubble.text.len(), |(at, _)| at));
        let mut paper = Vec2::ZERO;
        for &child in children {
            if let Ok((mut text, layout, _, spans)) = texts.get_mut(child) {
                if text.0 != done {
                    text.0 = done.into();
                }
                for &span in spans {
                    if let Ok(mut span) = rests.get_mut(span)
                        && span.0 != rest
                    {
                        span.0 = rest.into();
                    }
                }
                let size = layout.size / layout.scale_factor.max(0.1) * ZOOM + 2.0 * PADDING;
                // Sur la grille du pixel art.
                paper = (size / 4.0).ceil() * 4.0;
            }
        }
        let size = swell(bubble.age, bubble.life);
        // Elle respire un peu, pour rester vivante.
        let float = (2.0 * (bubble.age * 3.5).sin()).round();
        let tall = paper.y + 2.0 * TAIL.y;
        let top = view.y + half.y - HUD;
        let place = Vec2::new(head.x, (head.y + float).min(top - tall));
        transform.translation = place.extend(FRONT);
        transform.scale = Vec3::new(size, size, 1.0);
        // Elle reste dans l'ecran ; sa pointe, elle, reste sur lui.
        let room = (half.x - MARGIN - paper.x / 2.0).max(0.0);
        let slide = (view.x + (head.x - view.x).clamp(-room, room) - head.x).round();
        let edge = (paper.x / 2.0 - 2.0 * BORDER - TAIL.x).max(0.0);
        let center = Vec2::new(
            slide.clamp(-edge.max(1.0), edge.max(1.0)),
            2.0 * TAIL.y - OVERLAP + paper.y / 2.0,
        );
        for &child in children {
            if let Ok((mut sprite, mut part, is_paper)) = parts.get_mut(child)
                && is_paper
            {
                sprite.custom_size = Some(paper.max(Vec2::splat(2.0 * CELL)));
                part.translation = center.extend(0.0);
            }
            if let Ok((_, _, mut words, _)) = texts.get_mut(child) {
                words.translation = center.extend(0.1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{lines::VOICES, *};
    use crate::level::Levels;

    fn events() -> Vec<Event> {
        let mut events = vec![
            Event::LastLife,
            Event::Again,
            Event::Bored,
            Event::Asleep,
            Event::Combo,
            Event::Hush,
            Event::Giant,
            Event::Medal,
            Event::Wolf,
            Event::Star,
            Event::Ride,
            Event::Hidden,
            Event::Dark,
            Event::Poster,
            Event::Torn,
            Event::LogComes,
            Event::Chased,
            Event::Phew,
            Event::Hunted,
            Event::Escapes,
            Event::LavaRises,
            Event::Dragged,
            Event::Cooler,
            Event::Uproots,
            Event::Charge,
            Event::Timber,
            Event::Tumbles,
            Event::Dream,
            Event::Witness,
            Event::Gloat,
            Event::Dazzled,
            Event::SeesWolf,
            Event::Pity,
        ];
        let levels = Levels::load();
        let themes = levels
            .all()
            .map(|(number, _)| levels.get(number).unwrap().theme);
        events.extend(
            themes
                .collect::<std::collections::HashSet<_>>()
                .into_iter()
                .map(Event::World),
        );
        events
    }

    /// Un faux hasard, toujours le meme.
    fn dice() -> impl FnMut() -> f32 {
        let mut seed = 7_u32;
        move || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / (1 << 24) as f32
        }
    }

    #[test]
    fn every_line_is_short() {
        let voices = VOICES
            .iter()
            .flat_map(|voice| voice.meet.iter().chain(&voice.greet));
        let told = events().into_iter().flat_map(|event| lines(event).iter());
        let all: Vec<_> = voices
            .chain(told)
            .chain(&RARE_FOX)
            .chain(&RARE_FOE)
            .collect();
        for line in &all {
            for words in [Some(line.words), line.reply].into_iter().flatten() {
                for text in [words.0, words.1] {
                    assert!(!text.is_empty());
                    let rows = wrap(text);
                    assert!(rows.lines().count() <= 3, "{rows}");
                    let widest = rows.lines().map(|row| row.chars().count()).max();
                    assert!(widest <= Some(WIDTH + 6), "{rows}");
                    // On a le temps de lire apres la derniere lettre.
                    let life = Bubble::new(None, (text, text)).life;
                    let written = POP / 2.0 + text.chars().count() as f32 / WRITING;
                    assert!(life - written > 0.7, "{text} : {life}");
                }
            }
        }
        // La memoire les reconnait a leur texte.
        let known = all.iter().filter(|line| line.words.0 != "…");
        let different: BTreeSet<_> = known.clone().map(|line| line.words.0).collect();
        assert_eq!(different.len(), known.count());
        assert!(all.len() > 200, "{}", all.len());
    }

    #[test]
    fn lines_break_well() {
        assert_eq!(wrap("Côa ?"), "Côa ?");
        assert_eq!(wrap("Tu veux être mon ami ?"), "Tu veux être mon ami ?");
        for row in wrap("Une corde qui fait « sss ». Pas une corde.").lines() {
            assert!(!row.starts_with('»') && !row.ends_with('«'), "{row}");
        }
    }

    /// Chaque ennemi des niveaux a sa famille, et sa voix est la sienne.
    #[test]
    fn everyone_has_a_voice() {
        for (rank, voice) in VOICES.iter().enumerate() {
            assert_eq!(voice.animal as usize, rank);
        }
        let levels = Levels::load();
        let mut seen = BTreeSet::new();
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            seen.extend(
                level
                    .enemies
                    .iter()
                    .map(|foe| Animal::of(foe.kind, level.theme) as usize),
            );
        }
        assert!(seen.len() > 30, "{} familles", seen.len());
    }

    #[test]
    fn nothing_repeats_before_the_rest_is_said() {
        let mut roll = dice();
        let mut memory = Memory::default();
        let pool = lines(Event::Again);
        for _ in 0..3 {
            let said: BTreeSet<_> = pool
                .iter()
                .map(|_| memory.draw(pool, roll()).words.0)
                .collect();
            assert_eq!(said.len(), pool.len());
        }
    }

    #[test]
    fn a_first_meeting_happens_once() {
        let mut chatter = Chatter::default();
        let meet = Subject::Meet(Animal::Frog);
        assert!(chatter.pick(meet, || 0.99).is_some());
        chatter.clock = 1000.0;
        assert!(chatter.pick(meet, || 0.0).is_none());
        // Ni apres avoir quitte le jeu.
        let text = serde_json::to_string(&chatter.memory).unwrap();
        let memory: Memory = serde_json::from_str(&text).unwrap();
        assert!(memory.has_met(Animal::Frog) && !memory.has_met(Animal::Hare));
        assert_eq!(memory.times(&Animal::Frog.voice().meet[0]), 1);
    }

    /// Tout se presente tout le temps pendant dix minutes : cela reste rare.
    #[test]
    fn they_stay_quiet_most_of_the_time() {
        let mut roll = dice();
        let mut chatter = Chatter::default();
        let mut said = 0;
        for _ in 0..600 * 60 {
            chatter.clock += 1.0 / 60.0;
            for subject in [
                Subject::Greet(Animal::Frog),
                Subject::Greet(Animal::Bee),
                Subject::Event(Event::Charge),
                Subject::Event(Event::Pity),
            ] {
                if chatter.pick(subject, &mut roll).is_some() {
                    said += 1;
                    let luck = roll();
                    chatter.hold(2.0, luck);
                }
            }
        }
        assert!((12..=36).contains(&said), "{said} bulles en dix minutes");
    }

    /// Une surprise passe avant la fin du silence, mais pas sur une autre bulle.
    #[test]
    fn a_surprise_does_not_wait_long() {
        let mut chatter = Chatter::default();
        chatter.hold(2.0, 1.0);
        let meet = Subject::Meet(Animal::Owl);
        chatter.clock = 2.0;
        assert!(chatter.pick(meet, || 0.0).is_none());
        chatter.clock = 2.0 + BREATH;
        let greet = Subject::Greet(Animal::Owl);
        assert!(chatter.pick(greet, || 0.0).is_none());
        assert!(chatter.pick(meet, || 0.0).is_some());
    }

    #[test]
    fn a_bubble_opens_and_closes() {
        assert_eq!(swell(0.0, 2.0), 0.0);
        assert!((swell(1.0, 2.0) - 1.0).abs() < 1e-5);
        assert_eq!(swell(2.0 + CLOSE, 2.0), 0.0);
        let png = include_bytes!("../assets/talk.png");
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        let wanted = [(CELL as u32 + 2) * 6, (CELL + TAIL.y) as u32 + 4];
        assert_eq!([side(16), side(20)], wanted);
    }
}
