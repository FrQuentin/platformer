//! Barnabe, l'escargot voyageur : le plus lent des animaux, et toujours arrive
//! avant Kitsu. Il campe pres du premier point de passage de quelques mondes, se
//! souvient de leurs rencontres, et parle des exploits du joueur.
//!
//! Il salue tout seul ; la touche des portes fait avancer la discussion. Le jeu
//! ne s'arrete jamais : partir y met fin, sans rien perdre. Personne ne peut le
//! blesser, et pres de sa lanterne, aucun coup ne touche Kitsu (voir game.rs). Ses images : generate_snail.py.

use bevy::{ecs::system::SystemParam, prelude::*, sprite::Anchor};

use super::{Bubble, Chatter, POP, TalkArt, Tone, lines::Words, open_bubble, random};
use crate::{
    achievements::Progress,
    camera::camera_follow,
    debug::time_flows,
    game::{Game, Status},
    gamepad::Pad,
    item::Item,
    lang::tr,
    level::{Level, LevelEntity, Levels},
    medal::Medals,
    memoir::Memoir,
    menu::AppState,
    physics::{TILE, step},
    player::Player,
    settings::{GameKey, Settings},
    sound::Sfx,
    stats::Stats,
    times::BestTimes,
};

/// Les niveaux ou on le croise, dans l'ordre des lignes de snail.png, et sa place,
/// en cases depuis le premier point de passage. Dans la prairie, une taupe rode
/// juste avant : il campe apres.
const HOMES: [(usize, f32); 3] = [(1, 3.0), (5, -3.0), (6, -3.0)];
/// Derriere le heros et les ennemis.
const DEPTH: f32 = 1.2;

/// De combien son tapis descend sous ses pieds.
const SAG: f32 = 8.0;

/// Une case de snail.png, affichee deux fois plus grande.
const CELL: Vec2 = Vec2::new(30.0, 28.0);

/// L'ordre de ses images.
mod image {
    pub const IDLE: usize = 0;
    pub const BLINK: usize = 4;
    pub const TALK: usize = 5;
    pub const HIDDEN: usize = 7;
    /// La ligne du signe au-dessus de sa tete.
    pub const SIGN: usize = super::HOMES.len();
    /// Sur la meme ligne, ses tapis : un par monde, larges de deux cases.
    pub const RUGS: usize = 2;
}

/// Il le salue, puis lui parle, d'aussi loin. Au-dela, la discussion est finie.
const GREETS: Vec2 = Vec2::new(4.0 * TILE, 2.5 * TILE);
const TALKS: Vec2 = Vec2::new(2.5 * TILE, 2.5 * TILE);
/// Le loup lui fait peur d'un peu plus loin.
const SCARY: f32 = 6.0 * TILE;
/// Ses phrases restent plus longtemps : on s'arrete pour les lire.
const PATIENCE: f32 = 1.5;
/// Un appui trop rapide apres le precedent ne saute pas une phrase.
const SHORT: f32 = 0.35;

/// A partir de tant de morts dans un monde, il en parle.
const STUBBORN: u32 = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Voice {
    Snail,
    Kitsu,
}

/// Une phrase, et le nom sous lequel il se souvient de l'avoir dite.
#[derive(Clone, PartialEq, Debug)]
struct Say {
    voice: Voice,
    text: String,
    key: Option<&'static str>,
}

#[derive(Component)]
pub struct Snail {
    /// Sa ligne dans snail.png, et son niveau.
    row: usize,
    /// Le milieu de ses pieds.
    home: Vec2,
    /// Ce qu'il reste a dire. Rien tant qu'il n'a pas salue.
    script: Vec<Say>,
    greeted: bool,
    /// Il a deja parle a un loup, du fond de sa coquille.
    squeaked: bool,
    near: bool,
    hidden: bool,
    left: bool,
    clock: f32,
    /// Il parle encore pendant ce temps.
    talking: f32,
    /// Depuis la derniere phrase.
    since: f32,
}

impl Snail {
    /// Attend-il que le joueur appuie ?
    pub fn listens(&self) -> bool {
        self.near && !self.hidden && !self.script.is_empty()
    }

    /// Pres de sa lanterne, on bavarde tranquille.
    pub fn shelters(&self, hero: Vec2) -> bool {
        (hero - self.home).abs().cmplt(TALKS).all()
    }

    fn image(&self) -> usize {
        if self.hidden {
            return image::HIDDEN;
        }
        if self.talking > 0.0 {
            return image::TALK + (self.clock * 7.0) as usize % 2;
        }
        if self.clock % 3.7 < 0.14 {
            return image::BLINK;
        }
        image::IDLE + (self.clock * 2.5) as usize % 4
    }
}

/// Le signe au-dessus de sa tete : il a quelque chose a dire.
#[derive(Component)]
struct Sign;

fn part(row: usize, column: usize) -> Rect {
    let corner = Vec2::new(column as f32, row as f32) * (CELL + 2.0) + 1.0;
    Rect::from_corners(corner, corner + CELL)
}

/// Le tapis de ce monde.
fn rug(row: usize) -> Rect {
    let first = part(image::SIGN, image::RUGS + 2 * row);
    first.union(part(image::SIGN, image::RUGS + 2 * row + 1))
}

/// Ou il campe dans ce niveau : le milieu de ses pieds.
fn camp(level: &Level, beside: f32) -> Option<Vec2> {
    let flags = level.items.iter();
    let flags = flags.filter(|(item, _)| *item == Item::Checkpoint);
    let first = flags
        .map(|(_, at)| *at)
        .min_by(|a, b| a.x.total_cmp(&b.x))?;
    let x = first.x + beside * TILE;
    // Le sol, en descendant depuis le point de passage.
    let row = (first.y / TILE).floor() as i32;
    let column = (x / TILE).floor() as i32;
    let ground = (0..row + 1).rev().find(|&y| {
        let middle = (IVec2::new(column, y).as_vec2() + 0.5) * TILE;
        level.is_ground(middle)
    })?;
    Some(Vec2::new(x, (ground + 1) as f32 * TILE))
}

pub fn spawn_snail(commands: &mut Commands, assets: &AssetServer, level: &Level, number: usize) {
    let Some(row) = HOMES.iter().position(|&(home, _)| home == number) else {
        return;
    };
    let Some(place) = camp(level, HOMES[row].1) else {
        return;
    };
    let sheet: Handle<Image> = assets.load("snail.png");
    let picture = |row, column| Sprite {
        image: sheet.clone(),
        rect: Some(part(row, column)),
        custom_size: Some(CELL * 2.0),
        ..default()
    };
    // Pose sur le sol : son bord de devant descend un peu plus bas que ses pieds.
    let cloth = rug(row);
    commands.spawn((
        LevelEntity,
        Sprite {
            rect: Some(cloth),
            custom_size: Some(cloth.size() * 2.0),
            ..picture(row, image::IDLE)
        },
        Anchor::BOTTOM_CENTER,
        Transform::from_translation((place - Vec2::Y * SAG).extend(DEPTH - 0.1)),
    ));
    commands.spawn((
        LevelEntity,
        Snail {
            row,
            home: place,
            script: Vec::new(),
            greeted: false,
            squeaked: false,
            near: false,
            hidden: false,
            left: true,
            clock: 0.0,
            talking: 0.0,
            since: 0.0,
        },
        picture(row, image::IDLE),
        Anchor::BOTTOM_CENTER,
        Transform::from_translation(place.extend(DEPTH)),
        children![(
            Sign,
            picture(image::SIGN, 0),
            Anchor::BOTTOM_CENTER,
            Transform::from_xyz(0.0, 34.0, 0.1),
            Visibility::Hidden,
        )],
    ));
}

/// Ce qu'il sait de la vie de Kitsu.
#[derive(Clone, Default)]
struct Past {
    /// Les niveaux ou ils se sont deja parle, et combien de fois dans celui-ci.
    met: usize,
    visits: u32,
    /// Le nombre de mondes finis.
    finished: usize,
    beat_kuro: bool,
    finished_all: bool,
    medals: usize,
    unhurt: usize,
    hard: usize,
    hidden: usize,
    coats: usize,
    beat_scarab: bool,
    deaths: u32,
    /// Le monde le plus difficile pour lui.
    worst: Option<(String, u32)>,
}

#[derive(SystemParam)]
pub struct Life<'w> {
    levels: Res<'w, Levels>,
    best: Res<'w, BestTimes>,
    medals: Res<'w, Medals>,
    memoir: Res<'w, Memoir>,
    progress: Res<'w, Progress>,
    stats: Res<'w, Stats>,
}

impl Life<'_> {
    fn past(&self, chatter: &Chatter, level: usize) -> Past {
        let worlds = || self.levels.names().map(|(number, _)| number);
        let deaths = |number| self.stats.deaths_in(number);
        let finished = worlds().filter(|&one| self.best.is_finished(one)).count();
        let worst = worlds().max_by_key(|&one| deaths(one));
        let worst = worst.filter(|&one| deaths(one) >= STUBBORN);
        let met = &chatter.memory.snail;
        Past {
            met: met.len(),
            visits: met.get(&level).copied().unwrap_or(0),
            finished,
            beat_kuro: self.best.is_finished(13),
            finished_all: finished == worlds().count(),
            medals: self.medals.total(),
            unhurt: self.memoir.unhurt_worlds(),
            hard: self.progress.hard.len(),
            hidden: self.progress.hidden.len(),
            coats: self.progress.coats.len(),
            beat_scarab: self.progress.bosses[0] > 0,
            deaths: worlds().map(deaths).sum(),
            worst: worst.and_then(|one| {
                let file = self.levels.get(one)?;
                let name = tr(&file.name, &file.name_en);
                Some((name.clone(), deaths(one)))
            }),
        }
    }
}

const fn snail(french: &'static str, english: &'static str) -> (Voice, Words) {
    (Voice::Snail, (french, english))
}

const fn kitsu(french: &'static str, english: &'static str) -> (Voice, Words) {
    (Voice::Kitsu, (french, english))
}

/// La toute premiere rencontre, dans la prairie.
const MEETING: &[(Voice, Words)] = &[
    snail(
        "Ah, te voilà. Je t'attendais un peu.",
        "Ah, there you are. I was half expecting you.",
    ),
    kitsu("On se connaît ?", "Do we know each other?"),
    snail(
        "Pas encore. Barnabé, escargot voyageur.",
        "Not yet. Barnaby, travelling snail.",
    ),
    snail(
        "Je fais le tour des quinze mondes. À mon rythme.",
        "I'm touring the fifteen worlds. At my own pace.",
    ),
    kitsu("Tu veux que je te porte ?", "Want me to carry you?"),
    snail(
        "Merci, petit. J'irai plus vite tout seul.",
        "Thanks, little one. I'll be faster on my own.",
    ),
];

/// Il a rate Barnabe dans la prairie.
const LATE: &[(Voice, Words)] = &[
    snail(
        "Un renard avec une écharpe ? On m'a parlé de toi.",
        "A fox with a scarf? I've heard about you.",
    ),
    kitsu("Et toi, tu es qui ?", "And who are you?"),
    snail(
        "Barnabé, escargot voyageur. Je prends mon temps.",
        "Barnaby, travelling snail. I take my time.",
    ),
];

const PEAK: &[(Voice, Words)] = &[
    snail(
        "Ah, te voilà enfin. Tu as fait une pause ?",
        "There you are at last. Did you take a break?",
    ),
    kitsu("Barnabé ?! Mais… comment ?", "Barnaby?! But… how?"),
    snail("Je suis parti tôt.", "I left early."),
];

const WOODS: &[(Voice, Words)] = &[
    snail(
        "Tu as mis le temps. Ma soupe a refroidi.",
        "You took your time. My soup went cold.",
    ),
    kitsu("Tu n'as pas peur, ici ?", "Aren't you scared here?"),
    snail(
        "J'ai ma maison sur le dos. Chez soi, on a moins peur.",
        "I carry my house. Home is never that scary.",
    ),
];

/// Un conseil pour la suite du niveau.
const ADVICE: [&[(Voice, Words)]; 3] = [
    &[snail(
        "Reste près de ma lanterne : ici, personne ne te fera de mal.",
        "Stay near my lantern: no one will hurt you here.",
    )],
    &[snail(
        "Là-haut dort une grosse boule de neige. Ne traîne pas devant !",
        "A big snowball sleeps up there. Don't linger in front of it!",
    )],
    &[snail(
        "Un arbre ronfle plus loin. Prépare tes pattes.",
        "A tree is snoring further on. Get your paws ready.",
    )],
];

/// Apres avoir battu Kuro, puis une fois l'aventure finie.
const KURO: &[(Voice, Words)] = &[
    snail(
        "Tu as battu Kuro. Et tu n'as même pas l'air fier.",
        "You beat Kuro. And you don't even look proud.",
    ),
    kitsu("Il avait l'air triste.", "He looked sad."),
    snail(
        "Tu l'as vu. C'est déjà beaucoup.",
        "You noticed. That's already a lot.",
    ),
];
const END: &[(Voice, Words)] = &[
    snail(
        "La Flamme est rentrée ! Je l'ai vue briller d'ici.",
        "The Flame is home! I saw it shine from here.",
    ),
    kitsu(
        "Et toi, ton tour des mondes ?",
        "And your tour of the worlds?",
    ),
    snail(
        "Fini. Alors je recommence. On voit mieux la deuxième fois.",
        "Done. So I'm starting over. You see more the second time.",
    ),
];

const AGAIN: [&[(Voice, Words)]; 4] = [
    &[snail(
        "Encore toi ? Je venais juste de m'installer.",
        "You again? I had just settled in.",
    )],
    &[snail(
        "Tiens, mon renard préféré.",
        "Well, if it isn't my favourite fox.",
    )],
    &[snail(
        "Tu repasses par ici ? Bonne idée. Moi aussi.",
        "Back this way? Good idea. Me too.",
    )],
    &[
        snail(
            "J'ai avancé de trois mètres depuis la dernière fois.",
            "I've moved three metres since last time.",
        ),
        kitsu("Bravo !", "Well done!"),
    ],
];

/// Ce qu'il souffle a un loup, du fond de sa coquille.
const NOBODY: Words = ("Il n'y a personne.", "Nobody's home.");

/// Ce qu'il pense des exploits de Kitsu : ceux qui sont vrais.
fn opinions(past: &Past) -> Vec<(&'static str, String)> {
    let mut all = Vec::new();
    let mut tell = |happens: bool, key, french: String, english: String| {
        if happens {
            all.push((key, tr(french, english)));
        }
    };
    let Past {
        unhurt,
        medals,
        deaths,
        ..
    } = *past;
    if let Some((name, count)) = &past.worst {
        tell(
            true,
            "snail_stubborn",
            format!("« {name} » : tombé {count} fois, relevé {count} fois."),
            format!("\"{name}\": fell {count} times, got up {count} times."),
        );
    }
    tell(
        unhurt == 1,
        "snail_unhurt",
        "Tout un monde sans perdre une vie ? On ne parle que de ça.".into(),
        "A whole world without losing a life? Everyone's talking.".into(),
    );
    tell(
        unhurt > 1,
        "snail_unhurt_more",
        format!("{unhurt} mondes sans perdre une vie. Et moi qui suis fier de mes virages."),
        format!("{unhurt} worlds without losing a life. And I'm proud of my turns."),
    );
    tell(
        past.finished >= 3 && deaths == 0,
        "snail_spotless",
        "Pas une seule vie perdue ? Même ma coquille est épatée.".into(),
        "Not one life lost? Even my shell is impressed.".into(),
    );
    tell(
        past.hard > 0,
        "snail_hard",
        "Tu prends les chemins difficiles. Moi, je prends les bords.".into(),
        "You take the hard roads. I take the edges.".into(),
    );
    tell(
        past.beat_scarab,
        "snail_scarab",
        "Le Roi Scarabée boude encore. Il dit que tu as triché.".into(),
        "The Scarab King is still sulking. He says you cheated.".into(),
    );
    tell(
        past.hidden > 0,
        "snail_hidden",
        "Tu as trouvé un niveau caché ? J'y fais la sieste, parfois.".into(),
        "You found a hidden level? I nap there sometimes.".into(),
    );
    tell(
        past.coats > 0,
        "snail_tanuki",
        "Un tanuki m'a parlé de toi. Il dit que tu es léger.".into(),
        "A tanuki told me about you. He says you're light.".into(),
    );
    tell(
        medals >= 45,
        "snail_every_medal",
        "Toutes les grosses pièces ! Il ne t'en manque aucune. Aucune.".into(),
        "Every big coin! You're not missing a single one.".into(),
    );
    tell(
        (6..45).contains(&medals),
        "snail_medals",
        format!("{medals} grosses pièces ? Tu regardes bien autour de toi."),
        format!("{medals} big coins? You keep your eyes open."),
    );
    tell(
        past.finished >= 3 && medals < past.finished,
        "snail_hurry",
        "Tu cours vite, petit. Tu oublies de grosses pièces derrière toi.".into(),
        "You run fast, little one. You leave big coins behind.".into(),
    );
    all
}

/// Toute une discussion. `heard` : combien de fois cette phrase a servi.
fn script(past: &Past, row: usize, heard: impl Fn(&str) -> u32, roll: f32) -> Vec<Say> {
    let mut all: Vec<Say> = Vec::new();
    let add = |all: &mut Vec<Say>, lines: &[(Voice, Words)]| {
        all.extend(lines.iter().map(|&(voice, words)| Say {
            voice,
            text: tr(words.0, words.1).into(),
            key: Some(words.0),
        }));
    };
    let new = |lines: &[(Voice, Words)]| heard(lines[0].1.0) == 0;
    let first = past.visits == 0;
    let big = [(past.finished_all, END), (past.beat_kuro, KURO)];
    // Une grande nouvelle passe avant tout, une seule fois. Apres la fin, celle
    // de Kuro est trop vieille.
    let big = big.into_iter().find(|(happens, _)| *happens);
    let big = big.map(|(_, lines)| lines).filter(|lines| new(lines));
    if past.met == 0 {
        add(&mut all, if row == 0 { MEETING } else { LATE });
    } else if let Some(lines) = big {
        add(&mut all, lines);
    } else if first && row > 0 {
        add(&mut all, [MEETING, PEAK, WOODS][row]);
    } else {
        let least = AGAIN.iter().map(|lines| heard(lines[0].1.0)).min();
        let pool = AGAIN
            .iter()
            .filter(|lines| Some(heard(lines[0].1.0)) == least);
        let pool: Vec<_> = pool.collect();
        let index = (roll * pool.len() as f32) as usize;
        add(&mut all, pool[index.min(pool.len() - 1)]);
    }
    // Puis les exploits dont il a le moins parle. Il en dit plus au bois hante.
    let mut thoughts = opinions(past);
    thoughts.sort_by_key(|(key, _)| heard(key));
    let count = if first && row == 2 { 2 } else { 1 };
    all.extend(thoughts.into_iter().take(count).map(|(key, text)| Say {
        voice: Voice::Snail,
        text,
        key: Some(key),
    }));
    if first {
        add(&mut all, ADVICE[row]);
    }
    all
}

/// Avant `listen` : pendant qu'il parle, les autres se taisent.
#[allow(clippy::too_many_arguments)]
pub(super) fn talk(
    mut commands: Commands,
    time: Res<Time>,
    (game, settings): (Res<Game>, Res<Settings>),
    (keys, pad): (Res<ButtonInput<KeyCode>>, Res<Pad>),
    life: Life,
    mut chatter: ResMut<Chatter>,
    hero: Single<(&Transform, &Player)>,
    mut snails: Query<(Entity, &mut Snail)>,
    mut bubbles: Query<&mut Bubble>,
    art: Res<TalkArt>,
    mut sfx: MessageWriter<Sfx>,
) {
    let (place, player) = *hero;
    let dt = step(&time);
    for (entity, mut snail) in &mut snails {
        let hero = place.translation.truncate();
        let gap = hero - snail.home;
        let far = gap.abs();
        snail.clock += dt;
        snail.talking -= dt;
        snail.since += dt;
        let scared = player.looks_wolf() && far.x < SCARY && far.y < SCARY;
        snail.hidden = scared;
        if far.x < 8.0 * TILE && far.x > 8.0 {
            snail.left = gap.x < 0.0;
        }
        let free = player.death.is_none() && player.trip.is_none() && !player.mount;
        let free = free && game.status == Status::Playing;
        snail.near = free && snail.shelters(hero);
        let greets = free && far.cmplt(GREETS).all();
        if !greets {
            continue;
        }
        let pressed = keys.any_just_pressed(settings.keys(GameKey::Enter)) || pad.enter_pressed;
        let asked = snail.near && pressed && snail.since > SHORT;
        let say = if scared {
            if snail.squeaked || !settings.chatter {
                continue;
            }
            snail.squeaked = true;
            Say {
                voice: Voice::Snail,
                text: tr(NOBODY.0, NOBODY.1).into(),
                key: None,
            }
        } else {
            let opens = !snail.greeted;
            if opens {
                let (level, _) = HOMES[snail.row];
                let past = life.past(&chatter, level);
                let heard = |key: &str| chatter.memory.heard.get(key).copied().unwrap_or(0);
                snail.script = script(&past, snail.row, heard, random());
                snail.greeted = true;
                *chatter.memory.snail.entry(level).or_default() += 1;
                chatter.changed = true;
            }
            // Sans les petites phrases, il attend qu'on lui parle.
            let starts = opens && settings.chatter;
            if snail.script.is_empty() || !(starts || asked) {
                continue;
            }
            snail.script.remove(0)
        };
        if let Some(key) = say.key {
            *chatter.memory.heard.entry(key.into()).or_default() += 1;
            chatter.changed = true;
        }
        // Une seule bulle a la fois.
        for mut bubble in &mut bubbles {
            bubble.life = bubble.life.min(bubble.age);
        }
        let (who, tone, voice) = match say.voice {
            Voice::Snail if scared => (Some(entity), Tone::Whisper, None),
            Voice::Snail => (Some(entity), Tone::Friend, Some(Sfx::Mumble)),
            Voice::Kitsu => (None, Tone::Fox, Some(Sfx::Chirp)),
        };
        let mut bubble = Bubble::of(who, &say.text);
        bubble.life *= PATIENCE;
        bubble.wanted = true;
        if say.voice == Voice::Snail {
            snail.talking = POP + say.text.chars().count() as f32 / super::WRITING;
        }
        snail.since = 0.0;
        chatter.answer = None;
        chatter.hold(bubble.life, random());
        if let Some(voice) = voice {
            sfx.write(voice);
        }
        open_bubble(&mut commands, &art, bubble, tone, settings.text_size.zoom());
    }
}

/// Ses images, et le signe au-dessus de sa tete quand il se tait.
#[allow(clippy::type_complexity)]
fn show(
    bubbles: Query<(), With<Bubble>>,
    mut snails: Query<(&Snail, &mut Sprite, &Children), Without<Sign>>,
    mut signs: Query<(&mut Sprite, &mut Visibility), With<Sign>>,
) {
    for (snail, mut sprite, children) in &mut snails {
        sprite.rect = Some(part(snail.row, snail.image()));
        sprite.flip_x = snail.left;
        for &child in children {
            let Ok((mut sign, mut shown)) = signs.get_mut(child) else {
                continue;
            };
            let waits = !snail.hidden && !snail.script.is_empty() && bubbles.is_empty();
            shown.set_if_neq(if waits {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            sign.rect = Some(part(image::SIGN, (snail.clock * 2.5) as usize % 2));
        }
    }
}

pub(super) struct SnailPlugin;

impl Plugin for SnailPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            show.after(talk)
                .after(camera_follow)
                .run_if(in_state(AppState::Playing))
                .run_if(time_flows),
        );
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{super::wrap, *};
    use crate::physics::overlaps;

    fn texts(all: &[Say]) -> Vec<&str> {
        all.iter().map(|say| say.text.as_str()).collect()
    }

    /// Un joueur qui a tout fait.
    fn legend() -> Past {
        Past {
            finished: 15,
            beat_kuro: true,
            medals: 44,
            unhurt: 12,
            hard: 15,
            hidden: 5,
            coats: 6,
            beat_scarab: true,
            deaths: 999,
            worst: Some(("La face cachée de la lune".into(), 128)),
            ..default()
        }
    }

    /// Il tient debout, sur le sol, avec la place de sa maison.
    #[test]
    fn he_has_room_to_camp() {
        let levels = Levels::load();
        for (home, beside) in HOMES {
            let level = Level::new(levels.get(home).unwrap());
            let feet = camp(&level, beside).unwrap_or_else(|| panic!("niveau {home}"));
            for side in [-20.0, 0.0, 20.0] {
                let at = |up: f32| feet + Vec2::new(side, up);
                assert!(level.is_ground(at(-8.0)), "niveau {home}");
                for up in [8.0, 40.0, 70.0] {
                    assert!(!level.is_ground(at(up)), "niveau {home}");
                }
            }
            let body = (feet + Vec2::Y * 28.0, CELL * 2.0);
            for plant in &level.plants {
                let area = plant.area();
                assert!(area.is_none_or(|(at, size)| !overlaps(body.0, body.1, at, size)));
            }
            assert!(level.door_at(feet + Vec2::Y * 16.0).is_none());
        }
    }

    #[test]
    fn every_line_fits_in_its_bubble() {
        let fixed = [MEETING, LATE, PEAK, WOODS, KURO, END];
        let fixed = fixed.iter().chain(&ADVICE).chain(&AGAIN);
        let fixed = fixed.flat_map(|lines| lines.iter());
        let mut all: Vec<String> = fixed
            .flat_map(|(_, words)| [words.0.to_string(), words.1.to_string()])
            .collect();
        let quick = Past {
            finished: 9,
            medals: 45,
            unhurt: 1,
            ..default()
        };
        let hasty = Past {
            finished: 9,
            ..default()
        };
        for past in [legend(), quick, hasty] {
            all.extend(opinions(&past).into_iter().map(|(_, text)| text));
        }
        assert!(all.len() > 50, "{}", all.len());
        for text in all {
            assert!(wrap(&text).lines().count() <= 3, "{text}");
        }
    }

    /// Il se presente une fois, puis le reconnait partout.
    #[test]
    fn he_remembers_their_meetings() {
        let say = |past: &Past, row| script(past, row, |_| 0, 0.0);
        let first = say(&Past::default(), 0);
        assert_eq!(texts(&first)[0], MEETING[0].1.0);
        // Il l'a rate dans la prairie.
        assert_eq!(texts(&say(&Past::default(), 1))[0], LATE[0].1.0);
        let known = Past {
            met: 1,
            ..default()
        };
        assert_eq!(texts(&say(&known, 1))[0], PEAK[0].1.0);
        assert_eq!(texts(&say(&known, 2))[0], WOODS[0].1.0);
        let back = Past {
            met: 1,
            visits: 1,
            ..default()
        };
        assert_eq!(texts(&say(&back, 0))[0], AGAIN[0][0].1.0);
        // Et rien ne se repete avant que le reste soit dit.
        let heard = |key: &str| u32::from(key == AGAIN[0][0].1.0);
        let next = script(&back, 0, heard, 0.0);
        assert_eq!(texts(&next)[0], AGAIN[1][0].1.0);
    }

    /// Chaque visite parle d'un autre exploit, et jamais d'un faux.
    #[test]
    fn he_talks_about_what_really_happened() {
        assert!(opinions(&Past::default()).is_empty());
        let past = Past {
            met: 3,
            visits: 4,
            finished_all: false,
            beat_kuro: false,
            ..legend()
        };
        let mut heard: BTreeMap<&str, u32> = BTreeMap::new();
        let count = opinions(&past).len();
        for _ in 0..count {
            let all = script(&past, 1, |key| heard.get(key).copied().unwrap_or(0), 0.5);
            for key in all.iter().filter_map(|say| say.key) {
                *heard.entry(key).or_default() += 1;
            }
        }
        for (key, _) in opinions(&past) {
            assert_eq!(heard.get(key), Some(&1), "{key}");
        }
    }

    /// Une grande nouvelle, une seule fois ; apres la fin, celle de Kuro est
    /// trop vieille.
    #[test]
    fn big_news_come_once() {
        let won = Past {
            met: 2,
            visits: 3,
            beat_kuro: true,
            ..default()
        };
        assert_eq!(texts(&script(&won, 0, |_| 0, 0.0))[0], KURO[0].1.0);
        let over = Past {
            finished_all: true,
            ..won
        };
        assert_eq!(texts(&script(&over, 0, |_| 0, 0.0))[0], END[0].1.0);
        let told = |key: &str| u32::from(key == END[0].1.0);
        assert_eq!(texts(&script(&over, 0, told, 0.0))[0], AGAIN[0][0].1.0);
    }

    #[test]
    fn the_image_has_every_pose() {
        let png = include_bytes!("../../assets/snail.png");
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        let rows = image::SIGN as u32 + 1;
        let wanted = [(CELL.x as u32 + 2) * 8, (CELL.y as u32 + 2) * rows];
        assert_eq!([side(16), side(20)], wanted);
    }
}
