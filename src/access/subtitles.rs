//! Les sous-titres : ce qui se passe dans le jeu, et les bruits, par ecrit.
//!
//! Le systeme qui provoque un evenement ecrit un `Notice`, avec sa place : rien
//! n'est devine ici. Ceux que le jeu annonce deja (`Feat`, `Sfx`) sont relayes.
//! Un bruit que rien n'explique garde sa legende (voir `caption`).

use bevy::{prelude::*, text::LineHeight};
use serde::{Deserialize, Serialize};

use super::is_in_level;
use crate::{
    achievements::Feat,
    boss::{Style, Trick},
    enemy::Kind,
    graphics::Choice,
    hud::HelpTag,
    item::Item,
    lang::tr,
    lettering::TextSize,
    level::Level,
    menu::AppState,
    physics::TILE,
    player::Player,
    settings::Settings,
    sound::{Sfx, family},
    ui::{BIG, MEDIUM, label},
};

/// Ce qu'on veut lire.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Subtitles {
    #[default]
    Off,
    /// Les dangers et les moments critiques.
    Essential,
    Full,
    /// Les sujets de `Topics`.
    Custom,
}

impl Choice for Subtitles {
    const ALL: &'static [Self] = &[Self::Off, Self::Essential, Self::Full, Self::Custom];
}

impl Subtitles {
    pub fn name(self) -> &'static str {
        match self {
            Self::Off => tr("Aucun", "Off"),
            Self::Essential => tr("Essentiel", "Essential"),
            Self::Full => tr("Complet", "Full"),
            Self::Custom => tr("Personnalisé", "Custom"),
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Self::Off => "",
            Self::Essential => tr(
                "Seulement les dangers et les moments critiques.",
                "Only dangers and critical moments.",
            ),
            Self::Full => tr("Tous les événements importants.", "Every important event."),
            Self::Custom => tr(
                "Les sujets que tu choisis en dessous.",
                "The topics you pick below.",
            ),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Topic {
    Player,
    Enemies,
    Boss,
    Dangers,
    World,
    Sounds,
}

impl Topic {
    /// Ecrit devant chaque ligne : la couleur ne suffit pas a tout le monde.
    fn tag(self) -> &'static str {
        match self {
            Self::Player => "KITSU",
            Self::Enemies => tr("ENNEMI", "ENEMY"),
            Self::Boss => "BOSS",
            Self::Dangers => "DANGER",
            Self::World => tr("DÉCOR", "WORLD"),
            Self::Sounds => tr("SON", "SOUND"),
        }
    }

    /// Le fond de cette etiquette, assez clair pour des lettres noires.
    fn color(self) -> Color {
        let [red, green, blue] = match self {
            Self::Player => [110, 215, 255],
            Self::Enemies => [255, 170, 70],
            Self::Boss => [225, 150, 255],
            Self::Dangers => [255, 115, 105],
            Self::World => [130, 225, 130],
            Self::Sounds => [255, 235, 130],
        };
        Color::srgb_u8(red, green, blue)
    }
}

/// Les sujets choisis, pour le mode personnalise.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Topics {
    pub player: bool,
    pub enemies: bool,
    pub boss: bool,
    pub dangers: bool,
    pub world: bool,
    pub sounds: bool,
}

impl Default for Topics {
    fn default() -> Self {
        Self {
            player: true,
            enemies: true,
            boss: true,
            dangers: true,
            world: true,
            sounds: true,
        }
    }
}

impl Topics {
    pub fn has(&self, topic: Topic) -> bool {
        match topic {
            Topic::Player => self.player,
            Topic::Enemies => self.enemies,
            Topic::Boss => self.boss,
            Topic::Dangers => self.dangers,
            Topic::World => self.world,
            Topic::Sounds => self.sounds,
        }
    }

    pub fn toggle(&mut self, topic: Topic) {
        let chosen = match topic {
            Topic::Player => &mut self.player,
            Topic::Enemies => &mut self.enemies,
            Topic::Boss => &mut self.boss,
            Topic::Dangers => &mut self.dangers,
            Topic::World => &mut self.world,
            Topic::Sounds => &mut self.sounds,
        };
        *chosen = !*chosen;
    }
}

/// Du moins au plus important.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Rank {
    /// Ce qu'il fait lui-meme, et souvent.
    Info,
    Notable,
    /// Un danger, ou un moment critique : toujours devant les autres.
    Danger,
}

impl Rank {
    /// Le temps de lire la ligne.
    fn read(self) -> f32 {
        match self {
            Self::Info => 1.6,
            Self::Notable => 2.5,
            Self::Danger => 3.0,
        }
    }

    /// Le silence avant de redire la meme chose. Un danger n'attend pas.
    fn rest(self) -> f32 {
        match self {
            Self::Info => 4.0,
            Self::Notable => 2.0,
            Self::Danger => 0.0,
        }
    }

    /// Combien de lignes ils peuvent occuper ensemble.
    fn most(self) -> usize {
        match self {
            Self::Info => 2,
            _ => LINES,
        }
    }
}

/// Ce qui vient de se passer.
#[derive(Clone, Copy, PartialEq)]
pub enum What {
    Jump,
    Dash,
    /// Il perd une vie : touche, brule, ou au fond d'un trou.
    Dies,
    Burns,
    Falls,
    /// Sa bulle, ou sa forme de loup, a pris le coup.
    Unshielded,
    TanukiFlees,

    /// Des ennemis sont revenus a leur place.
    Returns,
    PlantRises,
    GhostWakes,
    /// Il a vu le heros, et prepare son attaque.
    Attacks(Kind),
    /// Une graine, un laser, une pierre, une flamme, un boulet...
    Shoots,
    Beaten,
    /// Le cameleon lui a pris quelque chose ; il le lui a repris.
    Robbed,
    Recovers,

    BossEnters,
    BossPrepares(Style),
    BossOmen(Trick),
    BossTrick,
    BossShoots,
    BossRages,
    /// Ses projectiles tombent du plafond.
    BossRain,
    BossStunned,
    BossBeaten,

    Lava,
    /// Elle monte derriere lui (voir tide.rs).
    LavaRises,
    Fireball,
    Meteor,
    Laser,
    Crusher,
    /// Le broyeur mache sa ferraille, ou le heros.
    Grinder,
    Cannon,
    IceCannon,
    Piranha,
    /// Une stalactite tremble.
    Icicle,
    Crumbles,
    RopeSnaps,

    Secret,
    Door,
    Portal,
    Pipe,
    Plate,
    /// Un objet sort d'un bloc.
    Gift,
    Finds(Item),
    /// Un courant l'emporte, dans ce sens.
    Current(IVec2),

    Explosion,
    /// Une mine va sauter.
    Alarm,
    Geyser,
}

/// Comment dire d'ou ca vient.
#[derive(Clone, Copy, PartialEq)]
enum Bearing {
    /// Sa place n'apprend rien.
    Unsaid,
    /// "a droite"
    At,
    /// "depuis la droite" : ca vient vers lui.
    From,
    /// "venant de la droite"
    Coming,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Side {
    Left,
    Right,
    Above,
    Below,
}

impl Side {
    /// Rien quand c'est tout contre lui.
    fn of(gap: Vec2) -> Option<Self> {
        let far = gap.abs();
        if far.max_element() < 1.5 * TILE {
            return None;
        }
        Some(match (far.x >= far.y, gap.x < 0.0, gap.y < 0.0) {
            (true, true, _) => Self::Left,
            (true, false, _) => Self::Right,
            (false, _, true) => Self::Below,
            (false, _, false) => Self::Above,
        })
    }

    fn words(self, bearing: Bearing) -> &'static str {
        match (bearing, self) {
            (Bearing::Unsaid, _) => "",
            (Bearing::At, Self::Left) => tr("à gauche", "on the left"),
            (Bearing::At, Self::Right) => tr("à droite", "on the right"),
            (Bearing::At, Self::Above) => tr("au-dessus", "above"),
            (Bearing::At, Self::Below) => tr("en dessous", "below"),
            (Bearing::From, Self::Left) => tr("depuis la gauche", "from the left"),
            (Bearing::From, Self::Right) => tr("depuis la droite", "from the right"),
            (Bearing::From, Self::Above) => tr("depuis le haut", "from above"),
            (Bearing::From, Self::Below) => tr("depuis le bas", "from below"),
            (Bearing::Coming, Self::Left) => tr("venant de la gauche", "coming from the left"),
            (Bearing::Coming, Self::Right) => tr("venant de la droite", "coming from the right"),
            (Bearing::Coming, Self::Above) => tr("venant d'en haut", "coming from above"),
            (Bearing::Coming, Self::Below) => tr("venant d'en bas", "coming from below"),
        }
    }
}

impl What {
    fn topic(self) -> Topic {
        use What::*;
        match self {
            Jump | Dash | Dies | Burns | Falls | Unshielded | TanukiFlees => Topic::Player,
            Returns | PlantRises | GhostWakes | Attacks(_) | Shoots | Beaten | Robbed
            | Recovers => Topic::Enemies,
            BossEnters | BossPrepares(_) | BossOmen(_) | BossTrick | BossShoots | BossRages
            | BossRain | BossStunned | BossBeaten => Topic::Boss,
            Lava | LavaRises | Fireball | Meteor | Laser | Crusher | Grinder | Cannon
            | IceCannon | Piranha | Icicle | Crumbles | RopeSnaps => Topic::Dangers,
            Secret | Door | Portal | Pipe | Plate | Gift | Finds(_) | Current(_) => Topic::World,
            Explosion | Alarm | Geyser => Topic::Sounds,
        }
    }

    fn rank(self) -> Rank {
        use What::*;
        match self {
            Jump | Dash | Beaten => Rank::Info,
            Returns | Recovers | BossStunned | Geyser => Rank::Notable,
            _ if self.topic() == Topic::World => Rank::Notable,
            _ => Rank::Danger,
        }
    }

    fn bearing(self) -> Bearing {
        use What::*;
        match self {
            Shoots | BossShoots => Bearing::Coming,
            // Il ne bouge pas : sa pierre, elle, viendra.
            Attacks(Kind::Golem | Kind::Bomber | Kind::Mole | Kind::Beaver) => Bearing::At,
            Attacks(_) | GhostWakes | BossPrepares(_) => Bearing::From,
            PlantRises | BossEnters | BossStunned | Fireball | Meteor | Laser | Crusher
            | Grinder | Cannon | IceCannon | Piranha | Icicle | Plate | Gift | Explosion
            | Alarm | Geyser => Bearing::At,
            _ => Bearing::Unsaid,
        }
    }

    /// Les bruits qu'il explique, comme dans `caption`.
    fn sounds(self) -> &'static [&'static str] {
        match self {
            Self::Dies | Self::Burns | Self::Falls => &["hurt"],
            Self::Unshielded => &["unshield"],
            Self::TanukiFlees => &["yelp"],
            Self::PlantRises => &["chomp"],
            Self::GhostWakes => &["boo"],
            Self::Attacks(Kind::Rover) => &["beep"],
            Self::Attacks(Kind::Bat) => &["squeak"],
            Self::Attacks(Kind::Snake) => &["hiss"],
            Self::Attacks(Kind::Stag) => &["bellow"],
            Self::Attacks(Kind::Golem) => &["golem"],
            Self::Attacks(Kind::Bomber) => &["fuse"],
            Self::Attacks(Kind::Mole) => &["dig"],
            Self::Attacks(Kind::Chameleon) => &["slurp"],
            Self::Attacks(Kind::Snowball) => &["snowball"],
            Self::Attacks(Kind::Treant) => &["treant"],
            Self::Shoots => &["laser", "spit", "log"],
            Self::BossShoots => &["cannon"],
            Self::BossEnters | Self::BossRages => &["bellow", "howl"],
            Self::BossOmen(trick) => std::slice::from_ref(omen(trick)),
            Self::Crusher => &["crusher"],
            Self::Grinder => &["grinder"],
            Self::LavaRises => &["lava"],
            Self::Cannon => &["cannon"],
            Self::IceCannon => &["ice_shot"],
            Self::Piranha => &["splash"],
            Self::Icicle => &["crack"],
            Self::RopeSnaps => &["snap"],
            Self::Secret | Self::Door => &["door", "airlock"],
            Self::Plate => &["plate"],
            Self::Finds(Item::Moon) => &["howl"],
            Self::Finds(Item::Checkpoint) => &["checkpoint"],
            Self::Explosion => &["explosion", "tnt"],
            Self::Alarm => &["beep"],
            Self::Geyser => &["geyser"],
            Self::Current(_) => &["current"],
            _ => &[],
        }
    }

    fn words(self) -> &'static str {
        match self {
            Self::Jump => tr("Saut", "Jump"),
            Self::Dash => tr("Dash", "Dash"),
            Self::Dies => tr("Touché : une vie perdue", "Hit: one life lost"),
            Self::Burns => tr("Brûlé : une vie perdue", "Burnt: one life lost"),
            Self::Falls => tr(
                "Tombé dans le vide : une vie perdue",
                "Fell into the void: one life lost",
            ),
            Self::Unshielded => tr("Touché : protection perdue", "Hit: protection lost"),
            Self::TanukiFlees => tr("Touché : le tanuki s'enfuit", "Hit: the tanuki runs away"),

            Self::Robbed => tr("Le caméléon t'a volé !", "The chameleon robbed you!"),
            Self::Recovers => tr("Butin récupéré", "Loot recovered"),
            Self::Returns => tr("Des ennemis reviennent", "Some enemies are back"),
            Self::PlantRises => tr("Une plante surgit", "A plant pops out"),
            Self::GhostWakes => tr("Un fantôme te poursuit", "A ghost is chasing you"),
            Self::Attacks(kind) => match kind {
                Kind::Rover => tr("Un rover te vise", "A rover takes aim"),
                Kind::Bat => tr("Une chauve-souris plonge", "A bat swoops"),
                Kind::Snake => tr("Un serpent attaque", "A snake attacks"),
                Kind::Stag => tr("Un cerf charge", "A stag charges"),
                Kind::Shark => tr("Un requin fonce", "A shark charges"),
                Kind::Golem => tr("Un golem arrache une pierre", "A golem rips out a rock"),
                Kind::Bomber => tr("Un blaireau allume une bombe", "A badger lights a bomb"),
                Kind::Chameleon => tr(
                    "Un caméléon vise tes poches",
                    "A chameleon eyes your pockets",
                ),
                Kind::Snowball => tr(
                    "Une boule de neige géante dévale la pente",
                    "A giant snowball rolls downhill",
                ),
                Kind::Treant => tr("Un arbre géant se réveille", "A giant tree wakes up"),
                Kind::Beaver => tr("Un castor pousse un tronc", "A beaver pushes a log"),
                Kind::Mole => tr("Une taupe va jaillir du sol", "A mole is about to pop out"),
                _ => tr("Un ennemi charge", "An enemy charges"),
            },
            Self::Shoots | Self::BossShoots => tr("Projectile", "Projectile"),
            Self::Beaten => tr("Ennemi éliminé", "Enemy defeated"),

            Self::BossEnters => tr("Le boss apparaît", "The boss appears"),
            Self::BossPrepares(style) => match style {
                Style::Charge => tr("Il va charger", "It is about to charge"),
                Style::Fly => tr("Il va piquer", "It is about to dive"),
                Style::Leap => tr("Il va bondir", "It is about to leap"),
                Style::Barrage => tr("Il va tirer au canon", "It is about to fire its cannon"),
                Style::Grab => tr("Ses tentacules arrivent", "Its tentacles are coming"),
                Style::Ram => tr("Il va foncer", "It is about to ram"),
            },
            Self::BossOmen(trick) => caption(omen(trick)).unwrap_or_default(),
            Self::BossTrick => tr("Attaque spéciale", "Special attack"),
            Self::BossRages => tr("Furieux : nouvelle phase", "Furious: new phase"),
            Self::BossRain => tr("Ça tombe du plafond", "Things fall from the ceiling"),
            Self::BossStunned => tr("Il est sonné", "It is dazed"),
            Self::BossBeaten => tr("Le boss est vaincu", "The boss is defeated"),

            Self::Lava => tr("Tu touches la lave", "You are touching lava"),
            Self::LavaRises => tr("La lave monte : grimpe !", "The lava is rising: climb!"),
            Self::Fireball => tr(
                "La lave crache une boule de feu",
                "The lava spits a fireball",
            ),
            Self::Meteor => tr("Une météorite tombe", "A meteor is falling"),
            Self::Laser => tr("Un laser s'allume", "A laser turns on"),
            Self::Crusher => tr("Une presse s'écrase", "A crusher slams down"),
            Self::Grinder => tr("Le broyeur mâche", "The grinder munches"),
            Self::Cannon => tr("Un canon tire", "A cannon fires"),
            Self::IceCannon => tr("Un canon à glace tire", "An ice cannon fires"),
            Self::Piranha => tr("Un piranha bondit", "A piranha leaps"),
            Self::Icicle => tr("Ça craque, ça va tomber", "It cracks and will fall"),
            Self::Crumbles => tr("La plateforme s'effondre", "The platform is collapsing"),
            Self::RopeSnaps => tr("La corde de la poulie casse", "The pulley rope snaps"),

            Self::Secret => tr("Passage secret découvert", "Secret passage found"),
            Self::Door => tr("Une porte s'ouvre", "A door opens"),
            Self::Portal => tr("Un portail te téléporte", "A portal teleports you"),
            Self::Pipe => tr("Un tuyau t'aspire", "A pipe takes you in"),
            Self::Plate => tr(
                "Mécanisme : une dalle s'enfonce",
                "Mechanism: a plate clicks",
            ),
            Self::Current(way) => match (way.x, way.y) {
                (1, _) => tr("Un courant t'emporte à droite", "A current pulls you right"),
                (-1, _) => tr("Un courant t'emporte à gauche", "A current pulls you left"),
                (_, 1) => tr("Un courant te fait monter", "A current lifts you up"),
                _ => tr("Un courant t'entraîne au fond", "A current drags you down"),
            },
            Self::Gift => tr("Un objet sort du bloc", "An item comes out of the block"),
            Self::Finds(item) => match item {
                Item::Coin => tr("Pièce", "Coin"),
                Item::Gem => tr("Trouvé : une gemme", "Found: a gem"),
                Item::Medal(_) => tr("Trouvé : une grosse pièce", "Found: a big coin"),
                Item::Heart => tr("Trouvé : un cœur", "Found: a heart"),
                Item::Star => tr("Trouvé : l'étoile", "Found: the star"),
                Item::Wings => tr("Trouvé : les ailes", "Found: the wings"),
                Item::Bubble => tr("Trouvé : une bulle", "Found: a bubble"),
                Item::Flame => tr("Trouvé : un dash", "Found: a dash"),
                Item::Fox => tr("Trouvé : le feu de renard", "Found: the fox fire"),
                Item::Ring => tr("Trouvé : la ronde de flammes", "Found: the flame ring"),
                Item::Thunder => tr("Trouvé : l'éclair", "Found: the lightning"),
                Item::Moon => tr("Trouvé : la pleine lune", "Found: the full moon"),
                Item::Egg => tr("Trouvé : l'œuf du tanuki", "Found: the tanuki egg"),
                Item::Checkpoint => tr("Point de passage activé", "Checkpoint reached"),
            },

            Self::Explosion => tr("Explosion", "Explosion"),
            Self::Alarm => tr(
                "Alerte : une mine va sauter",
                "Alert: a mine is about to blow",
            ),
            Self::Geyser => tr("Grondement : un geyser jaillit", "Rumble: a geyser erupts"),
        }
    }

    /// La ligne entiere. `gap` : du heros jusqu'a ce qui se passe.
    fn line(self, gap: Option<Vec2>) -> String {
        // Les ruses des boss ont deja leur ponctuation.
        let words = self.words().trim_end_matches('!').trim_end();
        let side = gap
            .and_then(Side::of)
            .map(|side| side.words(self.bearing()));
        let space = if side.is_some_and(|side| !side.is_empty()) {
            " "
        } else {
            ""
        };
        let end = if self.rank() == Rank::Danger {
            tr(" !", "!")
        } else {
            ""
        };
        format!("{words}{space}{}{end}", side.unwrap_or_default())
    }
}

/// Le bruit d'une ruse de boss.
fn omen(trick: Trick) -> &'static &'static str {
    match trick {
        Trick::Burrow => &"omen_burrow",
        Trick::Dung => &"omen_dung",
        Trick::Swarm => &"omen_swarm",
        Trick::Ring => &"omen_ring",
        Trick::Candy => &"omen_candy",
        Trick::Blobs => &"omen_blobs",
        Trick::Blink => &"omen_blink",
        Trick::Tails => &"omen_tails",
        Trick::Hook => &"omen_hook",
        Trick::Kegs => &"omen_kegs",
        Trick::Spiral => &"omen_spiral",
        Trick::Wave => &"omen_wave",
    }
}

/// Un evenement du jeu, annonce par le systeme qui le provoque.
#[derive(Message, Clone, Copy, PartialEq)]
pub struct Notice {
    what: What,
    place: Option<Vec2>,
}

impl Notice {
    pub fn new(what: What) -> Self {
        Self { what, place: None }
    }

    pub fn at(what: What, place: Vec2) -> Self {
        Self {
            what,
            place: Some(place),
        }
    }

    /// Pour les tests des autres modules.
    #[cfg(test)]
    pub fn tells(&self, what: What) -> bool {
        self.what == what
    }

    /// Trop loin pour compter. Une arene de boss tient a l'ecran.
    fn is_far(&self, hero: Vec2) -> bool {
        let far = self.place.is_some_and(|place| place.distance(hero) > REACH);
        far && self.what.topic() != Topic::Boss
    }
}

/// Un peu plus que la moitie de l'ecran.
const REACH: f32 = 18.0 * TILE;

/// Ce que le jeu annonce deja a d'autres.
fn relay(
    mut feats: MessageReader<Feat>,
    mut sounds: MessageReader<Sfx>,
    mut notices: MessageWriter<Notice>,
) {
    let feats: Vec<_> = feats.read().collect();
    let burns = feats.iter().any(|feat| matches!(feat, Feat::Burn));
    notices.write_batch(feats.into_iter().filter_map(|feat| {
        Some(Notice::new(match feat {
            Feat::Jump => What::Jump,
            Feat::Dash => What::Dash,
            Feat::Death { fell: true } => What::Falls,
            Feat::Death { .. } if burns => What::Burns,
            Feat::Death { .. } => What::Dies,
            Feat::Enemy => What::Beaten,
            Feat::Boss(_) => What::BossBeaten,
            _ => return None,
        }))
    }));
    notices.write_batch(sounds.read().filter_map(|sfx| {
        Some(Notice::new(match sfx {
            Sfx::Unshield => What::Unshielded,
            Sfx::Yelp => What::TanukiFlees,
            Sfx::Snap => What::RopeSnaps,
            Sfx::Portal => What::Portal,
            Sfx::Pipe => What::Pipe,
            _ => return None,
        }))
    }));
}

impl Settings {
    /// Qui a deja agrandi tous les textes ne veut pas ceux-la plus petits.
    fn subtitle_zoom(&self) -> f32 {
        self.subtitle_size.zoom().max(self.text_size.zoom())
    }

    fn subtitle_lines(&self) -> usize {
        if self.subtitle_zoom() >= TextSize::Huge.zoom() {
            HUGE_LINES
        } else {
            LINES
        }
    }

    /// Faut-il ecrire ca ?
    fn tells(&self, topic: Topic, rank: Rank) -> bool {
        match self.subtitles {
            Subtitles::Off => false,
            Subtitles::Essential => rank == Rank::Danger,
            Subtitles::Full => true,
            Subtitles::Custom => self.topics.has(topic),
        }
    }
}

/// Ce qu'on ecrit pour un fichier de assets/sounds/. Rien pour les bruits de
/// tous les instants : ils cacheraient ceux qui comptent.
fn caption(sound: &str) -> Option<&'static str> {
    Some(match sound {
        // Des dangers.
        "chomp" => tr("Une plante claque des dents", "A plant snaps its jaws"),
        "spit" => tr("Une plante crache du feu", "A plant spits fire"),
        "crack" => tr("Ça craque au-dessus !", "Something cracks above!"),
        "rubble" => tr("Des pierres tombent", "Rocks are falling"),
        "shatter" => tr("De la glace se brise", "Ice shatters"),
        "explosion" | "tnt" => tr("Explosion !", "Explosion!"),
        "beep" => tr("Bip d'alerte !", "Warning beep!"),
        "laser" => tr("Tir de laser", "Laser shot"),
        "current" => tr("L'eau gronde", "The water rushes"),
        "geyser" => tr("Un geyser gronde", "A geyser roars"),
        "crusher" => tr("Une presse s'écrase", "A crusher slams down"),
        "cannon" => tr("Coup de canon", "Cannon shot"),
        "ice_shot" => tr("Un canon à glace tire", "An ice cannon fires"),
        "splash" => tr("Plouf !", "Splash!"),
        "slurp" => tr("Une langue claque", "A tongue snaps"),
        "dig" => tr("Ça creuse sous terre", "Digging underground"),
        "fuse" => tr("Une mèche crépite", "A fuse crackles"),
        "golem" => tr("Un golem arrache une pierre", "A golem rips out a rock"),
        "snowball" => tr("Une avalanche gronde", "An avalanche rumbles"),
        "treant" => tr("Un arbre géant rugit", "A giant tree roars"),
        "grinder" => tr("Le broyeur mâche", "The grinder munches"),
        "lava" => tr("La lave gronde", "The lava rumbles"),
        "stride" => tr("Des pas énormes", "Huge footsteps"),
        "log" => tr("Un tronc roule", "A log is rolling"),
        "boulder" => tr("Un rocher tombe", "A boulder lands"),
        "boo" => tr("Un fantôme ouvre les yeux", "A ghost opens its eyes"),
        "squeak" => tr("Petit cri aigu", "High-pitched squeak"),
        "hiss" => tr("Sifflement", "Hissing"),
        "bellow" => tr("Un cerf brame", "A stag bellows"),
        // Les ruses des boss.
        "omen_burrow" => tr("Le scarabée va s'enfouir !", "The scarab digs in!"),
        "omen_dung" => tr(
            "Une grosse boule va rouler !",
            "A big ball is about to roll!",
        ),
        "omen_swarm" => tr("L'essaim arrive !", "The swarm is coming!"),
        "omen_ring" => tr(
            "La reine va lancer ses dards !",
            "The queen readies her stingers!",
        ),
        "omen_candy" => tr("Il va pleuvoir des bonbons !", "Candy is about to rain!"),
        "omen_blobs" => tr("Le géant va cracher !", "The giant is about to spit!"),
        "omen_blink" => tr("Kuro va disparaître !", "Kuro is about to vanish!"),
        "omen_tails" => tr(
            "Les queues de Kuro s'enflamment !",
            "Kuro's tails catch fire!",
        ),
        "omen_hook" => tr("Le crochet tournoie !", "The hook is swinging!"),
        "omen_kegs" => tr("Une mèche grésille !", "A fuse is fizzing!"),
        "omen_spiral" => tr(
            "Le calmar se gonfle d'encre !",
            "The squid swells with ink!",
        ),
        "omen_wave" => tr("Des tentacules montent !", "Tentacles are rising!"),
        // Ce qui presse.
        "tick" => tr("Tic-tac...", "Tick-tock..."),
        "pulley" => tr("Une poulie grince", "A pulley creaks"),
        "snap" => tr("Une corde casse !", "A rope snaps!"),
        "pebbles" => tr("Des cailloux tombent du bord", "Pebbles fall off the edge"),
        "unshield" => tr("Protection perdue", "Protection lost"),
        "pop" => tr("La bulle éclate", "The bubble pops"),
        "yelp" => tr("Le tanuki s'enfuit !", "The tanuki runs away!"),
        "hurt" => tr("Aïe !", "Ouch!"),
        // De bonnes nouvelles.
        "checkpoint" => tr("Point de passage", "Checkpoint"),
        "achievement" => tr("Petite fanfare", "Little fanfare"),
        "plate" => tr("Une dalle s'enfonce", "A pressure plate clicks"),
        "door" | "airlock" => tr("Une porte s'ouvre", "A door opens"),
        "howl" => tr("Kitsu hurle comme un loup", "Kitsu howls like a wolf"),
        "thunder" => tr("Coup de tonnerre", "Thunderclap"),
        _ => return None,
    })
}

/// Les bruits qui previennent d'un danger, quand rien d'autre ne le dit.
fn sound_rank(sound: &str) -> Rank {
    let danger = matches!(sound, "rubble" | "tick" | "explosion" | "tnt" | "beep");
    if danger { Rank::Danger } else { Rank::Notable }
}

/// Combien de lignes au plus ; et en tres grand, ou elles cacheraient le sol.
const LINES: usize = 4;
const HUGE_LINES: usize = 3;
/// Un bruit arrive en meme temps que son evenement, a quelques images pres.
const TOGETHER: f32 = 0.3;

struct Line {
    topic: Topic,
    rank: Rank,
    text: String,
    left: f32,
}

/// Les lignes a l'ecran, la plus importante d'abord, puis la plus ancienne.
#[derive(Resource)]
struct Feed {
    lines: Vec<Line>,
    /// Combien il y a de place.
    room: usize,
    /// Deja lues : elles attendent avant de revenir.
    rests: Vec<(String, f32)>,
    /// Les bruits deja expliques.
    told: Vec<(&'static str, f32)>,
}

impl Default for Feed {
    fn default() -> Self {
        Self {
            lines: Vec::new(),
            room: LINES,
            rests: Vec::new(),
            told: Vec::new(),
        }
    }
}

impl Feed {
    /// Les moins importantes s'en vont s'il y a moins de place.
    fn fit(&mut self, room: usize) {
        self.room = room;
        self.lines.truncate(room);
    }

    fn say(&mut self, topic: Topic, rank: Rank, text: String) {
        if let Some(line) = self.lines.iter_mut().find(|line| line.text == text) {
            // Un danger qui dure reste ; le reste s'en va, meme repete.
            if rank == Rank::Danger {
                line.left = rank.read();
            }
            return;
        }
        if self.rests.iter().any(|rest| rest.0 == text) {
            return;
        }
        // La plus ancienne des moins importantes laisse sa place.
        let same = self.lines.iter().filter(|line| line.rank == rank).count();
        if same >= rank.most() || self.lines.len() >= self.room {
            let least = self.lines.iter().map(|line| line.rank).min();
            let least = least.filter(|least| *least <= rank);
            let Some(index) = self.lines.iter().position(|line| Some(line.rank) == least) else {
                return;
            };
            self.lines.remove(index);
        }
        let index = self.lines.partition_point(|line| line.rank >= rank);
        let left = rank.read();
        self.lines.insert(
            index,
            Line {
                topic,
                rank,
                text,
                left,
            },
        );
    }

    /// Un bruit, sauf si un evenement vient de le dire.
    fn hear(&mut self, sound: &str) {
        if let Some(text) = caption(sound)
            && !self.told.iter().any(|told| told.0 == sound)
        {
            self.say(Topic::Sounds, sound_rank(sound), text.into());
        }
    }

    fn explain(&mut self, what: What) {
        let sounds = what.sounds().iter();
        self.told.extend(sounds.map(|&sound| (sound, TOGETHER)));
    }

    fn fade(&mut self, dt: f32) {
        let lasts = |left: &mut f32| {
            *left -= dt;
            *left > 0.0
        };
        self.rests.retain_mut(|rest| lasts(&mut rest.1));
        self.told.retain_mut(|told| lasts(&mut told.1));
        let rests = &mut self.rests;
        self.lines.retain_mut(|line| {
            let stays = lasts(&mut line.left);
            if !stays && line.rank.rest() > 0.0 {
                rests.push((std::mem::take(&mut line.text), line.rank.rest()));
            }
            stays
        });
    }

    fn clear(&mut self) {
        *self = Self::default();
    }
}

/// Toutes les lignes.
#[derive(Component)]
struct Column;

/// Leur distance au bas de l'ecran ; et quand la barre de vie d'un boss, ou une
/// touche a appuyer, y est deja.
const LOW: Val = Val::Px(12.0);
const RAISED: Val = Val::Px(96.0);

/// Une des lignes, de haut en bas ; son etiquette ; et son texte.
#[derive(Component)]
struct LineBox(usize);

#[derive(Component)]
struct LineTag(usize);

#[derive(Component)]
struct LineText {
    row: usize,
    /// Dans l'etiquette.
    tag: bool,
}

/// Une hauteur de ligne en pixels : lettering.rs laisse ces textes tranquilles,
/// ils ont leur propre reglage de taille.
const HEIGHT: f32 = 1.05;

fn spawn_lines(mut commands: Commands) {
    let column = Node {
        position_type: PositionType::Absolute,
        left: Val::Px(12.0),
        bottom: LOW,
        max_width: Val::Percent(96.0),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::FlexStart,
        row_gap: Val::Px(4.0),
        ..default()
    };
    let text = |size: f32, color| (label("", size, color), LineHeight::Px(HEIGHT * size));
    commands
        .spawn((Column, column, GlobalZIndex(1), Pickable::IGNORE))
        .with_children(|column| {
            for row in 0..LINES {
                let line = Node {
                    display: Display::None,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    padding: UiRect::new(Val::Px(6.0), Val::Px(12.0), Val::Px(4.0), Val::Px(4.0)),
                    ..default()
                };
                let dark = BackgroundColor(Color::srgba(0.05, 0.04, 0.09, 0.92));
                column
                    .spawn((LineBox(row), line, dark, Pickable::IGNORE))
                    .with_children(|line| {
                        let tag = Node {
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(1.0)),
                            flex_shrink: 0.0,
                            ..default()
                        };
                        let black = Color::srgb(0.05, 0.04, 0.09);
                        line.spawn((LineTag(row), tag, BackgroundColor::default()))
                            .with_child((LineText { row, tag: true }, text(MEDIUM, black)));
                        line.spawn((LineText { row, tag: false }, text(BIG, Color::WHITE)));
                    });
            }
        });
}

#[allow(clippy::too_many_arguments)]
fn listen(
    time: Res<Time>,
    settings: Res<Settings>,
    state: Res<State<AppState>>,
    assets: Res<AssetServer>,
    hero: Option<Single<&Transform, With<Player>>>,
    mut notices: MessageReader<Notice>,
    // Tous les bruits passent par un `AudioPlayer`, d'ou qu'ils viennent.
    sounds: Query<&AudioPlayer, Added<AudioPlayer>>,
    mut feed: ResMut<Feed>,
) {
    let off = settings.subtitles == Subtitles::Off && !settings.captions;
    if off || !is_in_level(state.get()) {
        notices.clear();
        feed.clear();
        return;
    }
    if *state.get() == AppState::Paused {
        return;
    }
    feed.fade(time.delta_secs());
    feed.fit(settings.subtitle_lines());
    let hero = hero.map(|hero| hero.translation.truncate());
    for notice in notices.read() {
        let what = notice.what;
        let far = hero.is_some_and(|hero| notice.is_far(hero));
        if !far && settings.tells(what.topic(), what.rank()) {
            feed.explain(what);
            let gap = notice.place.zip(hero).map(|(place, hero)| place - hero);
            feed.say(what.topic(), what.rank(), what.line(gap));
        }
    }
    for sound in &sounds {
        let path = assets.get_path(sound.0.id());
        let name = path.as_ref().and_then(|path| path.path().file_stem());
        if let Some(name) = name.and_then(|name| name.to_str()).map(family)
            && (settings.captions || settings.tells(Topic::Sounds, sound_rank(name)))
        {
            feed.hear(name);
        }
    }
}

fn make_room(
    level: Option<Res<Level>>,
    help: Query<&Node, (With<HelpTag>, Without<Column>)>,
    mut column: Single<&mut Node, With<Column>>,
) {
    let boss = level.as_ref().and_then(|level| level.boss.as_ref());
    let busy = boss.is_some_and(|boss| boss.is_fighting())
        || help.iter().any(|node| node.display != Display::None);
    let bottom = if busy { RAISED } else { LOW };
    if column.bottom != bottom {
        column.bottom = bottom;
    }
}

fn show_lines(
    feed: Res<Feed>,
    settings: Res<Settings>,
    state: Res<State<AppState>>,
    mut boxes: Query<(&LineBox, &mut Node)>,
    mut tags: Query<(&LineTag, &mut BackgroundColor)>,
    mut texts: Query<(&LineText, &mut Text, &mut TextFont, &mut LineHeight)>,
) {
    let line = |row: usize| {
        let playing = *state.get() == AppState::Playing;
        feed.lines.get(row).filter(|_| playing)
    };
    for (row, mut node) in &mut boxes {
        let display = if line(row.0).is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (row, mut color) in &mut tags {
        if let Some(line) = line(row.0) {
            color.set_if_neq(BackgroundColor(line.topic.color()));
        }
    }
    let zoom = settings.subtitle_zoom();
    for (part, mut text, mut font, mut height) in &mut texts {
        let Some(line) = line(part.row) else {
            continue;
        };
        let (wanted, size) = if part.tag {
            (line.topic.tag(), MEDIUM * zoom)
        } else {
            (&*line.text, BIG * zoom)
        };
        if text.0 != wanted {
            text.0 = wanted.into();
        }
        if font.font_size != FontSize::Px(size) {
            font.font_size = FontSize::Px(size);
            *height = LineHeight::Px(HEIGHT * size);
        }
    }
}

pub struct SubtitlesPlugin;

impl Plugin for SubtitlesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Notice>()
            .init_resource::<Feed>()
            .add_systems(Startup, spawn_lines)
            .add_systems(Update, (relay, listen, make_room, show_lines).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque legende correspond a un vrai fichier : un nom mal ecrit ne
    /// s'afficherait jamais.
    #[test]
    fn captions_name_real_sounds() {
        let source = include_str!("subtitles.rs");
        let start = source.find("fn caption(").unwrap();
        let body = &source[start..start + source[start..].find("_ => return None").unwrap()];
        let mut count = 0;
        for line in body.lines().filter(|line| line.contains("=>")) {
            let names = line.split("=>").next().unwrap().split('|');
            for name in names.map(|name| name.trim().trim_matches('"')) {
                assert!(caption(name).is_some(), "{name}");
                let file = format!("assets/sounds/{name}.ogg");
                assert!(std::path::Path::new(&file).exists(), "{file}");
                count += 1;
            }
        }
        assert!(count > 30);
        assert_eq!(caption("jump"), None);
    }

    fn texts(feed: &Feed) -> Vec<&str> {
        feed.lines.iter().map(|line| &*line.text).collect()
    }

    fn say(feed: &mut Feed, rank: Rank, text: &str) {
        feed.say(Topic::World, rank, text.into());
    }

    /// Un danger passe devant, et n'est jamais chasse par moins important.
    #[test]
    fn dangers_come_first_and_stay() {
        let mut feed = Feed::default();
        say(&mut feed, Rank::Info, "saut");
        say(&mut feed, Rank::Notable, "objet");
        for text in ["a", "b", "c"] {
            say(&mut feed, Rank::Danger, text);
        }
        assert_eq!(texts(&feed), ["a", "b", "c", "objet"]);
        say(&mut feed, Rank::Danger, "d");
        say(&mut feed, Rank::Notable, "porte");
        assert_eq!(texts(&feed), ["a", "b", "c", "d"]);
        // Entre dangers, le plus recent gagne.
        say(&mut feed, Rank::Danger, "e");
        assert_eq!(texts(&feed), ["b", "c", "d", "e"]);
    }

    /// En tres grand, trois lignes : les dangers gardent les leurs.
    #[test]
    fn huge_subtitles_have_fewer_lines() {
        let mut settings = Settings::default();
        assert_eq!(settings.subtitle_lines(), 4);
        settings.subtitle_size = TextSize::Large;
        assert_eq!(settings.subtitle_lines(), 4);
        settings.subtitle_size = TextSize::Huge;
        assert_eq!(settings.subtitle_lines(), 3);
        let mut feed = Feed::default();
        say(&mut feed, Rank::Notable, "objet");
        for text in ["a", "b", "c"] {
            say(&mut feed, Rank::Danger, text);
        }
        feed.fit(settings.subtitle_lines());
        assert_eq!(texts(&feed), ["a", "b", "c"]);
        say(&mut feed, Rank::Notable, "porte");
        say(&mut feed, Rank::Danger, "d");
        assert_eq!(texts(&feed), ["b", "c", "d"]);
    }

    #[test]
    fn repeated_lines_do_not_flood_the_screen() {
        let mut feed = Feed::default();
        // Il saute sans arret : la ligne s'en va, puis attend.
        let mut shown = 0;
        for _ in 0..500 {
            say(&mut feed, Rank::Info, "saut");
            feed.fade(0.01);
            shown += feed.lines.len();
        }
        assert!((150..=170).contains(&shown), "{shown}");
        // Un danger qui se repete, lui, reste sur une seule ligne.
        for _ in 0..500 {
            say(&mut feed, Rank::Danger, "lave");
            feed.fade(0.01);
        }
        assert_eq!(texts(&feed), ["lave"]);
        feed.fade(Rank::Danger.read());
        assert!(feed.lines.is_empty());
        for text in ["saut", "dash", "battu"] {
            say(&mut feed, Rank::Info, text);
        }
        assert!(feed.lines.len() <= Rank::Info.most());
    }

    #[test]
    fn an_explained_sound_is_not_written_twice() {
        let mut feed = Feed::default();
        feed.explain(What::Explosion);
        feed.hear("tnt");
        assert!(feed.lines.is_empty());
        feed.hear("rubble");
        assert_eq!(feed.lines.len(), 1);
        feed.fade(TOGETHER);
        feed.hear("tnt");
        assert_eq!(feed.lines.len(), 2);
    }

    #[test]
    fn directions_are_seen_from_the_hero() {
        for (x, y, side) in [
            (9.0, 2.0, Some(Side::Right)),
            (-9.0, 2.0, Some(Side::Left)),
            (1.0, 5.0, Some(Side::Above)),
            (1.0, -5.0, Some(Side::Below)),
            (1.0, 0.5, None),
        ] {
            assert_eq!(Side::of(Vec2::new(x, y) * TILE), side);
        }
        let right = Some(Vec2::X * 9.0 * TILE);
        let line = What::Shoots.line(right);
        let wanted = [
            "Projectile venant de la droite !",
            "Projectile coming from the right!",
        ];
        assert!(wanted.contains(&&*line), "{line}");
        // Une seule ponctuation, et pas de direction qui n'apprend rien.
        let line = What::BossOmen(Trick::Swarm).line(right);
        assert_eq!(line.matches('!').count(), 1);
        assert!(!line.contains("droite") && !line.contains("right"));
    }

    #[test]
    fn modes_choose_what_is_told() {
        let mut settings = Settings::default();
        let tells = |settings: &Settings, what: What| settings.tells(what.topic(), what.rank());
        assert!(!tells(&settings, What::Lava));
        settings.subtitles = Subtitles::Essential;
        for what in [What::Lava, What::Shoots, What::BossRages, What::Dies] {
            assert!(tells(&settings, what));
        }
        for what in [What::Jump, What::Beaten, What::Secret] {
            assert!(!tells(&settings, what));
        }
        settings.subtitles = Subtitles::Full;
        assert!(tells(&settings, What::Jump) && tells(&settings, What::Secret));
        settings.subtitles = Subtitles::Custom;
        settings.topics.toggle(Topic::Enemies);
        assert!(!tells(&settings, What::Shoots) && tells(&settings, What::Lava));
    }

    /// Un bruit mal ecrit ici ne serait jamais reconnu.
    #[test]
    fn explained_sounds_have_a_caption() {
        let kinds = [
            Kind::Rover,
            Kind::Bat,
            Kind::Snake,
            Kind::Stag,
            Kind::Golem,
            Kind::Bomber,
            Kind::Mole,
            Kind::Chameleon,
            Kind::Snowball,
            Kind::Treant,
        ];
        let mut all = vec![
            What::Dies,
            What::Unshielded,
            What::TanukiFlees,
            What::PlantRises,
            What::GhostWakes,
            What::Shoots,
            What::BossEnters,
            What::BossShoots,
            What::BossOmen(Trick::Wave),
            What::Crusher,
            What::Grinder,
            What::LavaRises,
            What::Cannon,
            What::IceCannon,
            What::Piranha,
            What::Icicle,
            What::RopeSnaps,
            What::Secret,
            What::Plate,
            What::Finds(Item::Moon),
            What::Finds(Item::Checkpoint),
            What::Explosion,
            What::Alarm,
            What::Geyser,
            What::Current(IVec2::X),
        ];
        all.extend(kinds.map(What::Attacks));
        for what in all {
            assert!(!what.sounds().is_empty());
            for sound in what.sounds() {
                assert!(caption(sound).is_some(), "{sound}");
            }
        }
    }
}
