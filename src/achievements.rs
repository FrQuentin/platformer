//! Les succes : ce qu'on compte, quand ils se debloquent, leur ecran et le
//! petit panneau qui les annonce.

use std::collections::{BTreeSet, VecDeque};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    boss::Kind,
    disk,
    game::Game,
    lang::tr,
    level::{Level, Levels, SECRET, SECRETS},
    medal::{self, Medals},
    menu::AppState,
    physics::TILE,
    player::Player,
    players::player_path,
    save::write_json,
    shop::Wardrobe,
    sound::Sfx,
    tanuki::COATS,
    times::BestTimes,
    ui::{MEDIUM, SMALL, UiArt, framed, label},
};

mod hall;
mod podium;
pub use hall::step;

const FILE: &str = "achievements.json";

/// Un exploit du joueur, annonce par le jeu.
#[derive(Message, Clone, Copy)]
pub enum Feat {
    Enemy,
    Brick,
    WallJump,
    Spring,
    Geyser,
    Burn,
    /// Un animal pris dans l'explosion d'une mine.
    Blast,
    /// Un ennemi battu avec un pouvoir (voir power.rs).
    Power,
    /// Un rover detruit, d'une facon ou d'une autre.
    Rover,
    /// Un ennemi ecrase par une stalactite.
    Icicle,
    /// Un ennemi renverse en glissant dans une pente.
    /// Son rang dans cette glissade : 1, 2, 3...
    Strike(u32),
    /// Un herisson ecrase, sur le dos du tanuki (voir tanuki.rs).
    Crush,
    /// Monte sur un tanuki de cette couleur.
    Ride(usize),
    /// La foret sans lumiere traversee, jusqu'a la porte du fond.
    Night,
    /// La cale du galion traversee, jusqu'a la porte du fond.
    Hold,
    Boss(Kind),
    /// Ceux-ci ne servent qu'aux statistiques (voir stats.rs).
    Jump,
    Stroke,
    Dash,
    Slide,
    Pound,
    Death {
        fell: bool,
    },
    /// Un niveau fini.
    Finish {
        level: usize,
        /// En difficile, du debut a la fin.
        hard: bool,
        coins: u32,
        /// Sans perdre une vie.
        unhurt: bool,
        /// Avec toutes les pieces.
        complete: bool,
    },
}

/// Tout ce qui est compte, et les succes obtenus : achievements.json.
#[derive(Resource, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Progress {
    unlocked: BTreeSet<String>,
    pub enemies: u32,
    pub bricks: u32,
    pub wall_jumps: u32,
    pub springs: u32,
    pub geysers: u32,
    pub burns: u32,
    pub blasts: u32,
    pub powers: u32,
    pub rovers: u32,
    pub icicles: u32,
    pub strikes: u32,
    pub crushed: u32,
    /// Les couleurs de tanuki deja montees.
    pub coats: BTreeSet<usize>,
    pub nights: u32,
    pub holds: u32,
    pub secrets: u32,
    pub coins: u32,
    unhurt: u32,
    complete: u32,
    /// Victoires contre chaque boss, dans l'ordre de `Kind`.
    pub bosses: [u32; 4],
    /// Arrive apres : a part, pour lire les anciennes sauvegardes.
    pub captain: u32,
    pub kraken: u32,
    /// Les niveaux finis en difficile.
    pub hard: BTreeSet<usize>,
    /// Dans le monde secret : pareil, et ceux finis sans perdre une vie.
    secret_hard: BTreeSet<usize>,
    secret_unhurt: u32,
    /// Les niveaux dont on a trouve le niveau cache (voir pipe.rs).
    pub hidden: BTreeSet<usize>,
    /// La taniere de Kuro a ete trouvee (voir den.rs).
    pub den: bool,
    /// Tout debloque par le menu de debug : rien ne part sur Steam.
    given: bool,
}

impl Progress {
    pub fn load() -> Self {
        disk::read(&player_path(FILE)).unwrap_or_default()
    }

    pub fn store(&self) {
        if let Err(error) = write_json(FILE, self) {
            warn!("Impossible d'enregistrer les succes : {error}");
        }
    }

    /// Tous obtenus, sans annonce. Les compteurs ne bougent pas.
    pub fn unlock_all(&mut self) {
        self.unlocked = ACHIEVEMENTS.iter().map(|one| one.id.into()).collect();
        self.given = true;
    }

    /// Les succes a donner aussi sur Steam (voir steam.rs), par leur nom.
    #[cfg(any(feature = "steam", test))]
    pub fn earned(&self) -> impl Iterator<Item = &'static str> {
        let earned = ACHIEVEMENTS
            .iter()
            .filter(|one| !self.given && self.has(one));
        earned.map(|one| one.id)
    }

    fn count(&mut self, feat: Feat) {
        match feat {
            Feat::Enemy => self.enemies += 1,
            Feat::Brick => self.bricks += 1,
            Feat::WallJump => self.wall_jumps += 1,
            Feat::Spring => self.springs += 1,
            Feat::Geyser => self.geysers += 1,
            Feat::Burn => self.burns += 1,
            Feat::Blast => self.blasts += 1,
            Feat::Power => self.powers += 1,
            Feat::Rover => self.rovers += 1,
            Feat::Icicle => self.icicles += 1,
            Feat::Strike(_) => self.strikes += 1,
            Feat::Crush => self.crushed += 1,
            Feat::Ride(coat) => {
                self.coats.insert(coat);
            }
            Feat::Night => self.nights += 1,
            Feat::Hold => self.holds += 1,
            Feat::Boss(Kind::Captain) => self.captain += 1,
            Feat::Boss(Kind::Kraken) => self.kraken += 1,
            Feat::Boss(kind) => self.bosses[kind as usize] += 1,
            Feat::Finish {
                level,
                hard,
                coins,
                unhurt,
                complete,
            } => {
                let secret = level > SECRET;
                if hard && secret {
                    self.secret_hard.insert(level);
                } else if hard {
                    self.hard.insert(level);
                }
                self.secret_unhurt += u32::from(unhurt && secret);
                self.coins += coins;
                self.unhurt += u32::from(unhurt);
                self.complete += u32::from(complete);
            }
            Feat::Jump
            | Feat::Stroke
            | Feat::Dash
            | Feat::Slide
            | Feat::Pound
            | Feat::Death { .. } => {}
        }
    }

    /// Les succes obtenus, et leur nombre total.
    pub fn unlocked(&self) -> (usize, usize) {
        let done = ACHIEVEMENTS.iter().filter(|a| self.has(a)).count();
        (done, COUNT)
    }

    fn has(&self, achievement: &Achievement) -> bool {
        self.unlocked.contains(achievement.id)
    }
}

/// Ce que regardent les conditions.
struct Facts<'a> {
    progress: &'a Progress,
    best: &'a BestTimes,
    /// Nombre de niveaux du jeu.
    levels: usize,
    /// Nombre de vetements portes en meme temps.
    outfit: usize,
    /// Nombre de compagnons achetes.
    pets: usize,
    /// Nombre de grosses pieces gardees, puis celles du monde secret.
    medals: usize,
    secret_medals: usize,
}

impl Facts<'_> {
    fn finished(&self) -> u32 {
        (1..=self.levels)
            .filter(|&level| self.best.is_finished(level))
            .count() as u32
    }

    /// Le niveau S1, S2... est-il fini ? 1 ou 0.
    fn finished_secret(&self, rank: usize) -> u32 {
        u32::from(self.best.is_finished(SECRET + rank))
    }
}

struct Achievement {
    /// Ecrit dans la sauvegarde : ne pas le changer.
    id: &'static str,
    /// En francais, puis en anglais.
    names: (&'static str, &'static str),
    texts: (&'static str, &'static str),
    /// Il faut que `value` atteigne ce nombre.
    goal: u32,
    value: fn(&Facts) -> u32,
}

/// Temps a battre au niveau 1, en dixiemes de seconde.
const FAST: u32 = 650;
const COUNT: usize = 44;
/// Combien de niveaux en cachent un autre.
const HIDDEN: u32 = 5;

/// Le succes secret : l'ecran ne dit pas ce que c'est tant qu'on ne l'a pas.
const DEN: &str = "den";
const MYSTERY: (&str, &str) = ("???", "???");
const MYSTERY_TEXT: (&str, &str) = ("C'est un secret...", "It's a secret...");

/// Meme ordre que les images de generate_achievements.py. Apres elles, le point
/// d'interrogation du succes secret.
const ACHIEVEMENTS: [Achievement; COUNT] = [
    Achievement {
        id: "first_level",
        names: ("Premiers pas", "First steps"),
        texts: ("Finir un niveau", "Finish a level"),
        goal: 1,
        value: |facts| facts.finished(),
    },
    Achievement {
        id: "scarab",
        names: ("Chasse au scarabée", "Bug hunt"),
        texts: ("Battre le Roi Scarabée", "Beat the Scarab King"),
        goal: 1,
        value: |facts| facts.progress.bosses[Kind::Scarab as usize],
    },
    Achievement {
        id: "queen",
        names: ("Même pas piqué", "Not even stung"),
        texts: ("Battre la Reine des abeilles", "Beat the Queen Bee"),
        goal: 1,
        value: |facts| facts.progress.bosses[Kind::Queen as usize],
    },
    Achievement {
        id: "jelly",
        names: ("Dessert géant", "Giant dessert"),
        texts: ("Battre le Géant de gelée", "Beat the Jelly Giant"),
        goal: 1,
        value: |facts| facts.progress.bosses[Kind::Jelly as usize],
    },
    Achievement {
        id: "kuro",
        names: ("Le plus rusé des deux", "The slyer fox"),
        texts: ("Battre Kuro, le renard noir", "Beat Kuro, the Black Fox"),
        goal: 1,
        value: |facts| facts.progress.bosses[Kind::Kuro as usize],
    },
    Achievement {
        id: "captain",
        names: ("À l'abordage !", "Boarding party"),
        texts: ("Battre le capitaine Croc-Salé", "Beat Captain Saltfang"),
        goal: 1,
        value: |facts| facts.progress.captain,
    },
    Achievement {
        id: "kraken",
        names: ("Fruits de mer", "Seafood platter"),
        texts: (
            "Battre Tentaclor, le calmar géant",
            "Beat Tentaclor, the Giant Squid",
        ),
        goal: 1,
        value: |facts| facts.progress.kraken,
    },
    Achievement {
        id: "all_levels",
        names: ("Le tour des mondes", "Around the worlds"),
        texts: ("Finir les 15 niveaux", "Finish all 15 levels"),
        goal: 15,
        value: |facts| facts.finished(),
    },
    Achievement {
        id: "hard",
        names: ("Dur à cuire", "Tough as nails"),
        texts: (
            "Finir les 15 niveaux en difficile",
            "Finish all 15 levels on Hard",
        ),
        goal: 15,
        value: |facts| facts.progress.hard.len() as u32,
    },
    Achievement {
        id: "unhurt",
        names: ("Sans une égratignure", "Not a scratch"),
        texts: (
            "Finir un niveau sans perdre de vie",
            "Finish a level without losing a life",
        ),
        goal: 1,
        value: |facts| facts.progress.unhurt,
    },
    Achievement {
        id: "complete",
        names: ("Rien ne m'échappe", "Nothing left behind"),
        texts: (
            "Prendre toutes les pièces d'un niveau",
            "Take every coin in a level",
        ),
        goal: 1,
        value: |facts| facts.progress.complete,
    },
    Achievement {
        id: "fast",
        names: ("Éclair bleu", "Blue lightning"),
        texts: (
            "Finir le niveau 1 en 1:05 ou moins",
            "Finish level 1 in 1:05 or less",
        ),
        goal: 1,
        value: |facts| u32::from(facts.best.get(1).is_some_and(|time| time <= FAST)),
    },
    Achievement {
        id: "enemies",
        names: ("Saute-mouton", "Leapfrog"),
        texts: ("Assommer 100 ennemis", "Knock out 100 enemies"),
        goal: 100,
        value: |facts| facts.progress.enemies,
    },
    Achievement {
        id: "bricks",
        names: ("Casse-briques", "Brick breaker"),
        texts: ("Casser 50 briques", "Break 50 bricks"),
        goal: 50,
        value: |facts| facts.progress.bricks,
    },
    Achievement {
        id: "wall_jumps",
        names: ("Renard ninja", "Ninja fox"),
        texts: ("Sauter 50 fois contre un mur", "Jump off walls 50 times"),
        goal: 50,
        value: |facts| facts.progress.wall_jumps,
    },
    Achievement {
        id: "springs",
        names: ("Boing !", "Boing!"),
        texts: (
            "Rebondir 30 fois sur un ressort",
            "Bounce on springs 30 times",
        ),
        goal: 30,
        value: |facts| facts.progress.springs,
    },
    Achievement {
        id: "secret",
        names: ("Petit curieux", "Curious fox"),
        texts: ("Trouver une salle secrète", "Find a secret room"),
        goal: 1,
        value: |facts| facts.progress.secrets,
    },
    Achievement {
        id: "burn",
        names: ("Renard grillé", "Roasted fox"),
        texts: ("Prendre feu", "Catch fire"),
        goal: 1,
        value: |facts| facts.progress.burns,
    },
    Achievement {
        id: "coins",
        names: ("Riche comme un renard", "Filthy rich"),
        texts: ("Gagner 1000 pièces", "Earn 1000 coins"),
        goal: 1000,
        value: |facts| facts.progress.coins,
    },
    Achievement {
        id: "outfit",
        names: ("Sur son 31", "Dressed to impress"),
        texts: ("Porter une tenue complète", "Wear a full outfit"),
        goal: 5,
        value: |facts| facts.outfit as u32,
    },
    Achievement {
        id: "pet",
        names: ("Meilleurs amis", "Best friends"),
        texts: ("Adopter un compagnon", "Adopt a pet"),
        goal: 1,
        value: |facts| facts.pets as u32,
    },
    Achievement {
        id: "all_pets",
        names: ("L'arche de Kitsu", "Kitsu's ark"),
        texts: ("Adopter les 8 compagnons", "Adopt all 8 pets"),
        goal: 8,
        value: |facts| facts.pets as u32,
    },
    Achievement {
        id: "geysers",
        names: ("Haut vol", "High flyer"),
        texts: ("S'envoler 20 fois sur un geyser", "Ride a geyser 20 times"),
        goal: 20,
        value: |facts| facts.progress.geysers,
    },
    Achievement {
        id: "blasts",
        names: ("Pêche à la dynamite", "Dynamite fishing"),
        texts: (
            "Éliminer 10 animaux marins avec des mines",
            "Blow up 10 sea creatures with mines",
        ),
        goal: 10,
        value: |facts| facts.progress.blasts,
    },
    Achievement {
        id: "powers",
        names: ("Super Kitsu", "Super Kitsu"),
        texts: (
            "Éliminer 50 ennemis avec des pouvoirs",
            "Defeat 50 enemies with power-ups",
        ),
        goal: 50,
        value: |facts| facts.progress.powers,
    },
    Achievement {
        id: "rovers",
        names: ("Allô la Terre ?", "Hello, Earth?"),
        texts: (
            "Détruire 3 rovers sur la lune",
            "Destroy 3 rovers on the moon",
        ),
        goal: 3,
        value: |facts| facts.progress.rovers,
    },
    Achievement {
        id: "icicles",
        names: ("Attention à la tête !", "Heads up!"),
        texts: (
            "Écraser 5 ennemis avec des stalactites",
            "Crush 5 enemies with falling icicles",
        ),
        goal: 5,
        value: |facts| facts.progress.icicles,
    },
    Achievement {
        id: "strikes",
        names: ("Strike !", "Strike!"),
        texts: (
            "Renverser 10 ennemis en glissant",
            "Bowl over 10 enemies while sliding",
        ),
        goal: 10,
        value: |facts| facts.progress.strikes,
    },
    Achievement {
        id: "night",
        names: ("Même pas peur !", "Not even scared!"),
        texts: (
            "Traverser la forêt sans lumière",
            "Cross the forest without light",
        ),
        goal: 1,
        value: |facts| facts.progress.nights,
    },
    Achievement {
        id: "hold",
        names: ("Passager clandestin", "Stowaway"),
        texts: ("Traverser la cale du galion", "Cross the galleon's hold"),
        goal: 1,
        value: |facts| facts.progress.holds,
    },
    Achievement {
        id: "medals",
        names: ("Chasseur de trésors", "Treasure hunter"),
        texts: ("Trouver les 45 grosses pièces", "Find all 45 big coins"),
        goal: medal::ALL as u32,
        value: |facts| facts.medals as u32,
    },
    Achievement {
        id: "explorer",
        names: ("Explorateur", "Explorer"),
        texts: (
            "Trouver les 5 niveaux cachés dans des tuyaux",
            "Find all 5 levels hidden in pipes",
        ),
        goal: HIDDEN,
        value: |facts| facts.progress.hidden.len() as u32,
    },
    Achievement {
        id: "tanuki",
        names: ("À dos de tanuki", "Tanuki rider"),
        texts: (
            "Écraser 10 hérissons sur le dos du tanuki",
            "Squash 10 spiky foes while riding the tanuki",
        ),
        goal: 10,
        value: |facts| facts.progress.crushed,
    },
    Achievement {
        id: "coats",
        names: ("Toute la famille", "The whole family"),
        texts: (
            "Monter sur les 6 couleurs de tanuki",
            "Ride all 6 colors of tanuki",
        ),
        goal: COATS as u32,
        value: |facts| facts.progress.coats.len() as u32,
    },
    // Le monde secret.
    Achievement {
        id: "moon_ropes",
        names: ("Singe de l'espace", "Space monkey"),
        texts: (
            "Finir le niveau S1, les cordes de la lune",
            "Finish level S1, Moon Ropes",
        ),
        goal: 1,
        value: |facts| facts.finished_secret(1),
    },
    Achievement {
        id: "shell_race",
        names: ("Tortue express", "Shell express"),
        texts: (
            "Finir le niveau S2, la course aux carapaces",
            "Finish level S2, The Shell Race",
        ),
        goal: 1,
        value: |facts| facts.finished_secret(2),
    },
    Achievement {
        id: "fading_sky",
        names: ("La tête dans les nuages", "Head in the clouds"),
        texts: (
            "Finir le niveau S3, le ciel qui s'efface",
            "Finish level S3, The Fading Sky",
        ),
        goal: 1,
        value: |facts| facts.finished_secret(3),
    },
    Achievement {
        id: "kuro_trial",
        names: ("Digne de Kuro", "Worthy of Kuro"),
        texts: (
            "Finir le niveau S4, l'épreuve de Kuro",
            "Finish level S4, Kuro's Trial",
        ),
        goal: 1,
        value: |facts| facts.finished_secret(4),
    },
    Achievement {
        id: "all_secrets",
        names: ("De l'autre côté", "The other side"),
        texts: ("Finir les 4 niveaux secrets", "Finish all 4 secret levels"),
        goal: SECRETS as u32,
        value: |facts| (1..=SECRETS).map(|rank| facts.finished_secret(rank)).sum(),
    },
    Achievement {
        id: "secret_medals",
        names: ("Trésor caché", "Hidden treasure"),
        texts: (
            "Trouver les 12 grosses pièces du monde secret",
            "Find all 12 big coins in the secret world",
        ),
        goal: (SECRETS * medal::PER_LEVEL) as u32,
        value: |facts| facts.secret_medals as u32,
    },
    Achievement {
        id: "secret_unhurt",
        names: ("Intouchable", "Untouchable"),
        texts: (
            "Finir un niveau secret sans perdre de vie",
            "Finish a secret level without losing a life",
        ),
        goal: 1,
        value: |facts| facts.progress.secret_unhurt,
    },
    Achievement {
        id: "secret_hard",
        names: ("Même pas mal !", "Didn't hurt a bit!"),
        texts: (
            "Finir les 4 niveaux secrets en difficile",
            "Finish all 4 secret levels on Hard",
        ),
        goal: SECRETS as u32,
        value: |facts| facts.progress.secret_hard.len() as u32,
    },
    Achievement {
        id: DEN,
        names: ("Un vieil ami", "An old friend"),
        texts: ("Trouver la tanière de Kuro", "Find Kuro's den"),
        goal: 1,
        value: |facts| u32::from(facts.progress.den),
    },
    Achievement {
        id: "legend",
        names: ("La légende de Kitsu", "The Legend of Kitsu"),
        texts: (
            "Débloquer tous les autres succès",
            "Unlock every other achievement",
        ),
        goal: COUNT as u32 - 1,
        value: |facts| {
            let others = &ACHIEVEMENTS[..COUNT - 1];
            others.iter().filter(|a| facts.progress.has(a)).count() as u32
        },
    },
];

impl Achievement {
    /// Son nom et ce qu'il faut faire, si on a le droit de le savoir.
    fn words(&self, done: bool) -> [(&'static str, &'static str); 2] {
        if self.id == DEN && !done {
            [MYSTERY, MYSTERY_TEXT]
        } else {
            [self.names, self.texts]
        }
    }
}

/// Le rang de son image : un point d'interrogation pour le secret pas trouve.
fn picture(index: usize, done: bool) -> usize {
    if ACHIEVEMENTS[index].id == DEN && !done {
        COUNT
    } else {
        index
    }
}

/// Les succes qui viennent d'etre atteints.
fn newly_reached(facts: &Facts) -> Vec<usize> {
    (0..COUNT)
        .filter(|&i| {
            let achievement = &ACHIEVEMENTS[i];
            !facts.progress.has(achievement) && (achievement.value)(facts) >= achievement.goal
        })
        .collect()
}

/// Ou est l'image de ce succes, dans achievements.png.
pub fn rank(id: &str) -> Option<usize> {
    ACHIEVEMENTS.iter().position(|one| one.id == id)
}

/// Ce que le petit panneau annonce.
enum News {
    /// Un succes, par son rang.
    Trophy(usize),
    /// Une page du carnet de souvenirs, par son nom (voir memoir.rs).
    Page(String),
}

/// Ce qu'il reste a annoncer, l'un apres l'autre.
#[derive(Resource, Default)]
pub struct Announced(VecDeque<News>);

impl Announced {
    /// Avant les succes : une page est plus rare.
    pub fn add_page(&mut self, name: String) {
        self.0.push_front(News::Page(name));
    }
}

/// Le panneau d'annonce, et son temps restant.
#[derive(Component)]
struct Toast(f32);

const TOAST_TIME: f32 = 3.5;
/// Duree de son arrivee et de son depart.
const TOAST_SLIDE: f32 = 0.25;

/// Une image par succes, de 48x48, et celle du carnet de souvenirs.
#[derive(Resource)]
struct Icons(Handle<Image>, Handle<Image>);

const ICON: f32 = 48.0;

pub struct AchievementsPlugin;

impl Plugin for AchievementsPlugin {
    fn build(&self, app: &mut App) {
        let assets = app.world().resource::<AssetServer>();
        let icons = Icons(
            assets.load("ui/achievements.png"),
            assets.load("ui/memoir_icon.png"),
        );
        app.insert_resource(icons)
            .insert_resource(Progress::load())
            .init_resource::<Announced>()
            .add_message::<Feat>()
            .add_plugins((hall::HallPlugin, podium::PodiumPlugin))
            .add_systems(OnExit(AppState::Playing), store_progress)
            // Quitter en pleine partie ne perd rien.
            .add_systems(Last, store_progress.run_if(on_message::<AppExit>))
            .add_systems(
                Update,
                (
                    find_secrets.run_if(in_state(AppState::Playing)),
                    count_feats,
                    unlock.run_if(
                        resource_changed::<Progress>
                            .or_else(resource_changed::<BestTimes>)
                            .or_else(resource_changed::<Wardrobe>)
                            .or_else(resource_changed::<Medals>),
                    ),
                    announce,
                )
                    .chain(),
            );
    }
}

fn count_feats(mut feats: MessageReader<Feat>, game: Res<Game>, mut progress: ResMut<Progress>) {
    if !game.counts() {
        feats.clear();
        return;
    }
    for &feat in feats.read() {
        progress.count(feat);
    }
}

/// Les salles secretes et les niveaux caches. Il n'y a de sol sous terre que dans
/// ces salles, et au fond de la mer.
fn find_secrets(
    player: Single<(&Transform, &Player)>,
    level: Res<Level>,
    game: Res<Game>,
    mut progress: ResMut<Progress>,
) {
    let (transform, player) = player.into_inner();
    // Une fois suffit : `progress` n'est pas modifie pour rien.
    // Quand il meurt, il traverse le sol : ca ne compte pas.
    let place = transform.translation;
    let below = place.y < 0.0 && !level.is_bathing(place.x);
    let below = below && player.grounded && player.death.is_none();
    if progress.secrets == 0 && game.counts() && below {
        progress.secrets = 1;
    }
    let hidden = level.hidden_at(place.x).is_some() && player.grounded && player.death.is_none();
    if hidden && game.counts() && !progress.hidden.contains(&game.level) {
        progress.hidden.insert(game.level);
    }
    // Le faux mur, epais de deux cases, est derriere lui.
    if hidden && game.counts() && !progress.den && level.in_den(place.x - 2.0 * TILE) {
        progress.den = true;
    }
}

fn store_progress(progress: Res<Progress>) {
    progress.store();
}

fn unlock(
    mut progress: ResMut<Progress>,
    best: Res<BestTimes>,
    wardrobe: Res<Wardrobe>,
    medals: Res<Medals>,
    levels: Res<Levels>,
    mut announced: ResMut<Announced>,
) {
    let reached = newly_reached(&Facts {
        progress: &progress,
        best: &best,
        levels: levels.names().count(),
        outfit: wardrobe.outfit(),
        pets: wardrobe.pets(),
        medals: medals.total(),
        secret_medals: medals.secret_total(),
    });
    if reached.is_empty() {
        return;
    }
    for &i in &reached {
        progress.unlocked.insert(ACHIEVEMENTS[i].id.into());
    }
    announced.0.extend(reached.into_iter().map(News::Trophy));
    progress.store();
}

fn icon(icons: &Icons, index: usize) -> ImageNode {
    let corner = Vec2::new(index as f32 * ICON, 0.0);
    ImageNode::new(icons.0.clone()).with_rect(Rect::from_corners(corner, corner + ICON))
}

const GOLD: Color = Color::srgb(1.0, 0.80, 0.25);

/// Un panneau descend en haut de l'ecran, reste un peu, puis remonte.
fn announce(
    mut commands: Commands,
    time: Res<Time<Real>>,
    art: Res<UiArt>,
    icons: Res<Icons>,
    mut announced: ResMut<Announced>,
    toast: Option<Single<(Entity, &mut Toast, &mut Node)>>,
    state: Res<State<AppState>>,
    mut sfx: MessageWriter<Sfx>,
) {
    // Sur la carte, le haut de l'ecran montre deja le niveau : il se met a
    // droite (des le fondu, pour ne pas sauter de l'un a l'autre).
    let side = match state.get() {
        AppState::LevelSelect | AppState::Transition => JustifyContent::End,
        _ => JustifyContent::Center,
    };
    if let Some(toast) = toast {
        let (entity, mut toast, mut node) = toast.into_inner();
        // Une longue image (chargement) ne doit pas le faire disparaitre.
        toast.0 -= time.delta_secs().min(0.1);
        if toast.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
        node.top = Val::Px(toast_top(toast.0));
        node.justify_content = side;
        return;
    }
    if announced.0.is_empty() {
        return;
    }
    let Some(news) = announced.0.pop_front() else {
        return;
    };
    let (image, title, name) = match news {
        News::Trophy(index) => {
            let (french, english) = ACHIEVEMENTS[index].names;
            let title = tr("Succès débloqué !", "Achievement unlocked!");
            (icon(&icons, index), title, tr(french, english).to_string())
        }
        News::Page(name) => {
            let title = tr("Nouvelle page du carnet !", "New memory book page!");
            (ImageNode::new(icons.1.clone()), title, name)
        }
    };
    sfx.write(Sfx::Achievement);
    commands
        .spawn((
            Toast(TOAST_TIME),
            // Devant tout, le fondu entre les niveaux compris.
            GlobalZIndex(20),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(toast_top(TOAST_TIME)),
                width: Val::Percent(100.0),
                justify_content: side,
                padding: UiRect::horizontal(Val::Px(12.0)),
                ..default()
            },
            // Il ne doit pas bloquer les clics sur un menu.
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            line.spawn((framed(art.panel.clone()), Pickable::IGNORE))
                .with_children(|frame| {
                    frame
                        .spawn((
                            Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(16.0),
                                padding: UiRect::axes(Val::Px(24.0), Val::Px(16.0)),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|panel| {
                            panel.spawn((
                                image,
                                Node {
                                    width: Val::Px(ICON),
                                    height: Val::Px(ICON),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ));
                            panel.spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    ..default()
                                },
                                Pickable::IGNORE,
                                children![
                                    label(title, SMALL, GOLD),
                                    label(&name, MEDIUM, Color::WHITE),
                                ],
                            ));
                        });
                });
        });
}

/// Sa hauteur a l'ecran selon le temps restant.
fn toast_top(left: f32) -> f32 {
    let shown = (left.min(TOAST_TIME - left) / TOAST_SLIDE).clamp(0.0, 1.0);
    -100.0 + 112.0 * shown
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVELS: usize = 15;

    fn reached(
        progress: &Progress,
        best: &BestTimes,
        outfit: usize,
        pets: usize,
        medals: usize,
    ) -> Vec<&'static str> {
        let facts = Facts {
            progress,
            best,
            levels: LEVELS,
            outfit,
            pets,
            medals,
            secret_medals: if medals == medal::ALL { 12 } else { 0 },
        };
        let new = newly_reached(&facts);
        new.into_iter().map(|i| ACHIEVEMENTS[i].id).collect()
    }

    #[test]
    fn a_new_player_has_nothing() {
        assert!(reached(&Progress::default(), &BestTimes::default(), 0, 0, 0).is_empty());
        let ids: BTreeSet<_> = ACHIEVEMENTS.iter().map(|a| a.id).collect();
        assert_eq!(ids.len(), COUNT);
        // Le succes "tous les niveaux" suit le vrai nombre de niveaux.
        assert_eq!(Levels::load().names().count(), LEVELS);
    }

    /// Steam recoit ceux qui sont gagnes, jamais ceux du menu de debug.
    #[test]
    fn steam_gets_only_what_is_earned() {
        let mut progress = Progress::default();
        assert_eq!(progress.earned().count(), 0);
        progress.unlocked.insert("scarab".into());
        // D'une autre version du jeu : Steam ne le connait pas.
        progress.unlocked.insert("ancien".into());
        assert!(progress.earned().eq(["scarab"]));
        progress.unlock_all();
        assert_eq!(progress.unlocked(), (COUNT, COUNT));
        // Meme apres avoir relance le jeu.
        let text = serde_json::to_string(&progress).unwrap();
        let progress: Progress = serde_json::from_str(&text).unwrap();
        assert_eq!(progress.earned().count(), 0);
    }

    /// Chaque succes est possible, et le dernier vient apres tous les autres.
    #[test]
    fn everything_can_be_unlocked() {
        let (mut progress, mut best) = (Progress::default(), BestTimes::default());
        for (feat, times) in [
            (Feat::Enemy, 100),
            (Feat::Brick, 50),
            (Feat::WallJump, 50),
            (Feat::Spring, 30),
            (Feat::Geyser, 20),
            (Feat::Burn, 1),
            (Feat::Blast, 10),
            (Feat::Power, 50),
            (Feat::Rover, 3),
            (Feat::Icicle, 5),
            (Feat::Strike(1), 10),
            (Feat::Crush, 10),
            (Feat::Night, 1),
            (Feat::Hold, 1),
            (Feat::Boss(Kind::Scarab), 1),
            (Feat::Boss(Kind::Queen), 1),
            (Feat::Boss(Kind::Jelly), 1),
            (Feat::Boss(Kind::Kuro), 1),
            (Feat::Boss(Kind::Captain), 1),
            (Feat::Boss(Kind::Kraken), 1),
        ] {
            (0..times).for_each(|_| progress.count(feat));
        }
        (0..COATS).for_each(|coat| progress.count(Feat::Ride(coat)));
        let secrets = SECRET + 1..=SECRET + SECRETS;
        for level in (1..=LEVELS).chain(secrets.clone()) {
            progress.count(Feat::Finish {
                level,
                hard: true,
                coins: 100,
                unhurt: true,
                complete: true,
            });
        }
        progress.secrets = 1;
        progress.den = true;
        progress.hidden = (1..=HIDDEN as usize).collect();
        (1..=LEVELS).chain(secrets).for_each(|level| {
            best.improve(level, FAST);
        });
        let first = reached(&progress, &best, 5, crate::shop::COLUMNS, medal::ALL);
        assert_eq!(first.len(), COUNT - 1, "{first:?}");
        progress
            .unlocked
            .extend(first.iter().map(|id| id.to_string()));
        assert_eq!(
            reached(&progress, &best, 5, crate::shop::COLUMNS, medal::ALL),
            ["legend"]
        );
        // Deja obtenus : ils ne reviennent pas, meme sans la tenue.
        progress.unlocked.insert("legend".into());
        assert!(reached(&progress, &best, 0, 0, 0).is_empty());
    }

    /// Les 15 niveaux, dans n'importe quel ordre ; ni les autres difficultes,
    /// ni le meme niveau deux fois.
    #[test]
    fn hard_needs_every_level_on_hard() {
        let finish = |level, hard| Feat::Finish {
            level,
            hard,
            coins: 0,
            unhurt: false,
            complete: false,
        };
        let (mut progress, best) = (Progress::default(), BestTimes::default());
        (2..=LEVELS).for_each(|level| progress.count(finish(level, true)));
        progress.count(finish(2, true));
        progress.count(finish(1, false));
        assert!(reached(&progress, &best, 0, 0, 0).is_empty());
        // La sauvegarde les garde.
        let text = serde_json::to_string(&progress).unwrap();
        let mut progress: Progress = serde_json::from_str(&text).unwrap();
        progress.count(finish(1, true));
        assert_eq!(reached(&progress, &best, 0, 0, 0), ["hard"]);
    }

    /// Le monde secret a les siens, et ne compte pas pour les 15 niveaux.
    #[test]
    fn secret_levels_have_their_own() {
        let finish = |rank, hard, unhurt| Feat::Finish {
            level: SECRET + rank,
            hard,
            coins: 0,
            unhurt,
            complete: false,
        };
        let (mut progress, mut best) = (Progress::default(), BestTimes::default());
        best.finish(SECRET + 2);
        assert_eq!(reached(&progress, &best, 0, 0, 0), ["shell_race"]);
        progress.unlocked.insert("shell_race".into());
        [1, 3, 4].iter().for_each(|rank| best.finish(SECRET + rank));
        let all = ["moon_ropes", "fading_sky", "kuro_trial", "all_secrets"];
        assert_eq!(reached(&progress, &best, 0, 0, 0), all);
        progress.unlocked.extend(all.map(String::from));
        (1..SECRETS).for_each(|rank| progress.count(finish(rank, true, false)));
        progress.count(finish(SECRETS, false, false));
        assert!(reached(&progress, &best, 0, 0, 0).is_empty());
        progress.count(finish(SECRETS, true, true));
        assert_eq!(
            reached(&progress, &best, 0, 0, 0),
            ["unhurt", "secret_unhurt", "secret_hard"]
        );
        assert!(progress.hard.is_empty());
    }

    /// Il en faut autant que dans le jeu, et la sauvegarde les garde.
    #[test]
    fn the_explorer_finds_every_hidden_level() {
        let levels = Levels::load();
        let numbers = levels.all().map(|(number, _)| number);
        let hiding: Vec<_> = numbers
            .filter(|&number| levels.get(number).unwrap().hidden.is_some())
            .collect();
        assert_eq!(hiding.len(), HIDDEN as usize);
        let (mut progress, best) = (Progress::default(), BestTimes::default());
        progress.hidden.extend(&hiding[1..]);
        assert!(reached(&progress, &best, 0, 0, 0).is_empty());
        let text = serde_json::to_string(&progress).unwrap();
        let mut progress: Progress = serde_json::from_str(&text).unwrap();
        progress.hidden.insert(hiding[0]);
        assert_eq!(reached(&progress, &best, 0, 0, 0), ["explorer"]);
    }

    /// Rien ne dit ce que c'est avant de l'avoir. Il faut etre entre pour de bon,
    /// et la sauvegarde le garde.
    #[test]
    fn the_den_stays_a_secret_until_found() {
        use bevy::ecs::system::RunSystemOnce;

        let index = (0..COUNT).find(|&i| ACHIEVEMENTS[i].id == DEN).unwrap();
        let den = &ACHIEVEMENTS[index];
        assert_eq!(den.words(false), [MYSTERY, MYSTERY_TEXT]);
        assert_eq!(den.words(true), [den.names, den.texts]);
        assert_eq!(
            [picture(index, false), picture(index, true)],
            [COUNT, index]
        );
        assert_eq!([picture(0, false), picture(0, true)], [0, 0]);

        let levels = Levels::load();
        let found = |cells: f32, grounded, casual| {
            let level = Level::new(levels.get(4).unwrap());
            let place = Vec3::new(level.den.unwrap() + cells * TILE, 2.5 * TILE, 0.0);
            let mut world = World::new();
            world.insert_resource(level);
            let mut game = Game::default();
            game.level = if casual { crate::level::CUSTOM } else { 4 };
            world.insert_resource(game);
            world.init_resource::<Progress>();
            let mut player = Player::default();
            player.grounded = grounded;
            world.spawn((player, Transform::from_translation(place)));
            world.run_system_once(find_secrets).unwrap();
            world.remove_resource::<Progress>().unwrap()
        };
        assert!(!found(-1.0, true, false).den && !found(1.0, true, false).den);
        assert!(!found(6.0, false, false).den && !found(6.0, true, true).den);
        let progress = found(6.0, true, false);
        let text = serde_json::to_string(&progress).unwrap();
        let progress: Progress = serde_json::from_str(&text).unwrap();
        let reached = reached(&progress, &BestTimes::default(), 0, 0, 0);
        assert_eq!(reached, [DEN]);
    }

    /// Chaque couleur ne compte qu'une fois, et la sauvegarde les garde.
    #[test]
    fn the_family_needs_every_coat() {
        let (mut progress, best) = (Progress::default(), BestTimes::default());
        for coat in (1..COATS).chain([1, 1]) {
            progress.count(Feat::Ride(coat));
        }
        assert!(reached(&progress, &best, 0, 0, 0).is_empty());
        let text = serde_json::to_string(&progress).unwrap();
        let mut progress: Progress = serde_json::from_str(&text).unwrap();
        progress.count(Feat::Ride(0));
        assert_eq!(reached(&progress, &best, 0, 0, 0), ["coats"]);
    }

    #[test]
    fn counters_need_the_exact_goal() {
        let (mut progress, best) = (Progress::default(), BestTimes::default());
        (0..99).for_each(|_| progress.count(Feat::Enemy));
        assert!(reached(&progress, &best, 4, 0, 0).is_empty());
        progress.count(Feat::Enemy);
        assert_eq!(reached(&progress, &best, 4, 0, 0), ["enemies"]);
        // La sauvegarde garde tout, et une ancienne peut avoir moins de champs.
        let text = serde_json::to_string(&progress).unwrap();
        let read: Progress = serde_json::from_str(&text).unwrap();
        assert_eq!(read.enemies, 100);
        let old: Progress =
            serde_json::from_str(r#"{"bricks": 3, "bosses": [1, 0, 0, 2]}"#).unwrap();
        assert_eq!((old.bricks, old.enemies, old.captain), (3, 0, 0));
    }
}
