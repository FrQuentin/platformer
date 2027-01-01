//! Les ennemis : apparition, comportements et disparition.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    access::{Notice, What},
    achievements::Feat,
    art::{
        Animated, Art, Retouch, beaver, bomber, chameleon, foe, golem, mole, night, rover, turtle,
    },
    beaver::{
        BEAVER, HEAVE, HOP_OVER, LOG_GAP, LOG_SPEED, PUSH, RELOAD, SIGHT as BEAVER_SIGHT, TOO_NEAR,
    },
    bits::{Remains, cloud},
    bomb::{BOMBER, Bomb},
    breath::Lungs,
    chameleon::CHAMELEON,
    dark::eyes,
    dirt::Dirt,
    game::{Game, Status},
    golem::{Boulder, End, LOG_SIZE},
    hazard::Trap,
    item::{Item, spawn_item},
    level::{BOTTOM, Level, LevelEntity, Theme},
    mole::MOLE,
    pan::Heard,
    physics::{GRAVITY, MAX_FALL, TILE, is_stuck, move_and_collide, overlaps, step},
    player::{PLAYER_SIZE, Player},
    prints::Walk,
    smash::{Debris, Knocked},
    snowball::{self, SNOWBALL},
    sound::Sfx,
    tanuki::Tanuki,
    treant::{self, TREANT, Tree},
};

/// Au-dela de cette distance du heros, ils attendent.
const SLEEP: f32 = 600.0;
const ENEMY_SIZE: Vec2 = Vec2::new(28.0, 24.0);
/// Une image de foes.png, a l'ecran.
const FOE_IMAGE: Vec2 = Vec2::splat(2.0 * foe::SIDE as f32);

const WALK_SPEED: f32 = 70.0;
const SPIKY_SPEED: f32 = 45.0;

/// Un saut, et le repos au sol.
const HOP: Vec2 = Vec2::new(130.0, 430.0);
const HOP_REST: f32 = 0.9;

/// La plante crache toutes les `SPIT_EVERY` secondes si le heros est assez
/// pres ; elle ouvre la bouche un peu avant.
const SPIT_EVERY: f32 = 2.6;
const SPIT_WARNING: f32 = 0.6;
const SPIT_RANGE: f32 = 12.0 * TILE;
const SEED_SPEED: f32 = 170.0;
const SEED_LIFE: f32 = 2.4;
const SEED_SIZE: Vec2 = Vec2::splat(10.0);

/// Il marche, rougit en voyant le heros, fonce, puis souffle.
const PROWL_SPEED: f32 = 50.0;
const CHARGE_SIGHT: f32 = 7.0 * TILE;
const CHARGE_SPEED: f32 = 235.0;
const CHARGE_START: f32 = 0.55;
const CHARGE_END: f32 = 1.6;
const CHARGE_REST: f32 = 2.5;

/// Les animaux de la foret sans lumiere (voir dark.rs), et leurs images.
const SNAKE_SIZE: Vec2 = Vec2::new(44.0, 16.0);
const STAG_SIZE: Vec2 = Vec2::splat(44.0);
const NIGHT_IMAGE: Vec2 = Vec2::splat(64.0);
/// La chauve-souris dort au plafond, se reveille quand il passe dessous,
/// plonge a travers sa place, puis rentre dormir.
const BAT_SIGHT: f32 = 4.5 * TILE;
const BAT_WAKE: f32 = 0.5;
const BAT_DIVE: f32 = 1.5;
const BAT_RETURN: f32 = 1.4;
const BAT_REST: f32 = 1.2;

/// Le requin patrouille, ouvre la gueule en voyant le heros dans l'eau, fonce
/// tout droit vers lui, souffle, puis revient d'ou il est parti.
const SHARK_SIZE: Vec2 = Vec2::new(62.0, 24.0);
/// Une image de shark.png, a l'ecran.
const SHARK_IMAGE: Vec2 = Vec2::new(88.0, 52.0);
const SHARK_SIGHT: Vec2 = Vec2::new(8.0 * TILE, 3.5 * TILE);
/// Il nage a cette distance de sa case, de chaque cote.
const SHARK_ROUND: f32 = 4.0 * TILE;
const SHARK_RETURN: f32 = 110.0;
/// Rentre chez lui, il laisse le heros tranquille ce temps-la.
const SHARK_CALM: f32 = 1.0;

/// Apeure (voir fear.rs) : il recule a cette vitesse, jusqu'a cette distance du
/// heros. Son image tremble d'autant, tant de fois par seconde.
const BACK_SPEED: f32 = 55.0;
const BACK_OFF: f32 = 7.0 * TILE;
const SHIVER: f32 = 1.0;
const SHIVERS: f32 = 14.0;

/// Une charge : la marche avant, la distance ou il voit le heros, sa vitesse,
/// puis les instants ou elle part, s'arrete, et ou il a repris son souffle.
struct Rush {
    prowl: f32,
    sight: f32,
    speed: f32,
    start: f32,
    end: f32,
    rest: f32,
}

/// Le rover patrouille, s'arrete en voyant le heros, vise, tire un laser et
/// repart. Un premier saut l'abime : il devient plus rapide.
const ROVER_SIZE: Vec2 = Vec2::new(40.0, 28.0);
/// Une case de rover.png, a l'ecran.
const ROVER_IMAGE: Vec2 = Vec2::new(56.0, 80.0);
const ROVER_SIGHT: Vec2 = Vec2::new(9.0 * TILE, 4.5 * TILE);
const LASER_SPEED: f32 = 240.0;
/// Le temps du recul, juste apres le tir.
const RECOIL: f32 = 0.2;
/// Sonne, il ne blesse pas. On peut lui resauter dessus apres `UNTOUCHED`.
const STUN: f32 = 0.8;
const UNTOUCHED: f32 = 0.2;

/// Un saut, et la tortue rentre dans sa carapace. On la lance en la touchant ;
/// sinon, elle ressort apres `SHELL_NAP`, et gigote un peu avant.
/// Une image de turtle.png, a l'ecran.
const TURTLE_IMAGE: Vec2 = Vec2::new(48.0, 40.0);
const TURTLE_SPEED: f32 = 50.0;
pub const SHELL_SPEED: f32 = 340.0;
const SHELL_NAP: f32 = 6.0;
const SHELL_WAKE: f32 = 1.4;
/// Portee, elle bat autant d'ennemis, puis se brise.
const SHELL_LASTS: u32 = 2;
/// Juste apres un saut ou un coup de patte, elle ne touche pas le heros.
const SHELL_GRACE: f32 = 0.25;

/// Sa vitesse, la duree de sa visee, et celle de toute son attaque.
struct Mood {
    speed: f32,
    aim: f32,
    end: f32,
}
const LOST: Mood = Mood {
    speed: 40.0,
    aim: 0.8,
    end: 2.5,
};
const ANGRY: Mood = Mood {
    speed: 75.0,
    aim: 0.55,
    end: 1.8,
};

/// Le golem marche a pas lourds. En voyant le heros, il arrache une pierre, la
/// leve, et la lance devant lui : elle roule (voir golem.rs). Un premier saut le
/// fissure, il devient plus vif.
const GOLEM_SIZE: Vec2 = Vec2::new(44.0, 52.0);
/// Une image de golem.png, a l'ecran.
const GOLEM_IMAGE: Vec2 = Vec2::new(80.0, 96.0);
const GOLEM_SIGHT: Vec2 = Vec2::new(10.0 * TILE, 4.5 * TILE);
/// Le temps du geste, juste apres le lancer.
const FOLLOW: f32 = 0.4;
const HEAVY: Mood = Mood {
    speed: 24.0,
    aim: 1.1,
    end: 2.7,
};
const CRACKED: Mood = Mood {
    speed: 42.0,
    aim: 0.8,
    end: 2.1,
};
const BOULDER_SPEED: f32 = 165.0;
const CRACKED_SPEED: f32 = 200.0;

/// Le blaireau artificier leve une bombe et la lance vers le heros (voir
/// bomb.rs). Un premier saut lui fait perdre son chapeau, et sa patience.
const BOMBER_SIZE: Vec2 = Vec2::new(32.0, 40.0);
/// Une image de bomber.png, a l'ecran.
const BOMBER_IMAGE: Vec2 = Vec2::new(64.0, 88.0);
const BOMBER_SIGHT: Vec2 = Vec2::new(9.0 * TILE, 4.5 * TILE);
const SLY: Mood = Mood {
    speed: 36.0,
    aim: 0.8,
    end: 2.4,
};
const CROSS: Mood = Mood {
    speed: 60.0,
    aim: 0.6,
    end: 1.8,
};

/// Le castor (voir beaver.rs).
const BEAVER_SIZE: Vec2 = Vec2::new(32.0, 40.0);
/// Une image de beaver.png, a l'ecran.
const BEAVER_IMAGE: Vec2 = Vec2::splat(64.0);

/// La taupe attend sous sa motte. Le heros approche : la terre tremble, elle
/// jaillit, puis lui court apres (voir mole.rs).
const MOLE_IMAGE: Vec2 = Vec2::splat(56.0);
const MOLE_SIGHT: Vec2 = Vec2::new(4.5 * TILE, 3.0 * TILE);
const MOLE_WARNING: f32 = 0.55;
const MOLE_LEAP: f32 = 400.0;
/// Elle ne blesse pas tant qu'elle sort de terre.
const MOLE_GRACE: f32 = 0.35;
const MOLE_SPEED: f32 = 92.0;
const MOLE_CHASE: Vec2 = Vec2::new(10.0 * TILE, 4.0 * TILE);
/// Emportee par son elan, elle ne se retourne pas plus souvent que ca.
const MOLE_TURN: f32 = 0.55;

/// Le cameleon, camoufle contre un mur, guette le heros. Il vise, tire la
/// langue, et detale avec ce qu'il a pris (voir chameleon.rs).
const CHAMELEON_IMAGE: Vec2 = Vec2::new(72.0, 60.0);
const CHAMELEON_BLINK: f32 = 0.2;
const TONGUE_REACH: f32 = 4.6 * TILE;
/// Ce qui vole : le bout de sa langue.
const TONGUE_TIP: Vec2 = Vec2::splat(16.0);
const TONGUE_AIM: f32 = 0.5;
const TONGUE_TIME: f32 = 0.4;
/// Il a rate : il attend avant de recommencer.
const TONGUE_REST: f32 = 2.0;
/// Moins vite que le heros : on peut le rattraper.
const FLEE_SPEED: f32 = 185.0;
/// Un mur ne l'arrete pas, s'il n'est pas trop haut.
const FLEE_CLIMB: f32 = 200.0;
const FLEE_HEIGHT: f32 = 5.5 * TILE;
/// Plus loin que ca, il se croit a l'abri et se camoufle de nouveau ; plus
/// pres que ca, il repart avec son butin.
const FLEE_FAR: f32 = 9.0 * TILE;
const FLEE_NEAR: f32 = 3.5 * TILE;

/// Un comportement. L'animal, lui, depend du monde (voir generate_foes.py).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Marche tout droit : gelee, phoque, mouton...
    Walker,
    /// Ses piques interdisent de lui sauter dessus : herisson, oursin.
    Spiky,
    /// Grenouille, lievre, chat...
    Hopper,
    /// Une plante qui crache des graines.
    Spitter,
    /// Fonce sur le heros : scarabee, sanglier, pingouin.
    Charger,
    /// Vole en ondulant : abeille, chauve-souris, poisson...
    Flyer,
    /// Le rover de la lune, qui a perdu la Terre : il tire, et il faut lui
    /// sauter dessus deux fois. Il a ses propres images (rover.png).
    Rover,
    /// Dans le noir : pendue au plafond, elle plonge.
    Bat,
    /// Il se dresse, puis se detend d'un coup.
    Snake,
    /// Il charge de loin. Ses bois le protegent tant qu'il court.
    Stag,
    /// Seulement dans l'eau. On ne lui saute pas dessus pendant sa charge.
    Shark,
    /// Sa carapace se lance (voir shell.rs).
    Turtle,
    /// Il lance des pierres qui roulent. Lui aussi demande deux sauts.
    Golem,
    /// Il lance des bombes, qu'on peut lui renvoyer.
    Bomber,
    /// Cachee sous terre, elle jaillit et court apres le heros.
    Mole,
    /// Camoufle, il vole une piece ou un pouvoir, et s'enfuit avec.
    Chameleon,
    /// Il pousse un tronc geant vers le heros (voir beaver.rs).
    Beaver,
    /// Elle devale la pente derriere le heros (voir snowball.rs).
    Snowball,
    /// Il se reveille et poursuit le heros. Rien ne le bat (voir treant.rs).
    Treant,
}

impl Kind {
    pub fn from_symbol(symbol: char) -> Option<Self> {
        Some(match symbol {
            'E' => Self::Walker,
            'H' => Self::Spiky,
            'R' => Self::Hopper,
            'N' => Self::Spitter,
            'K' => Self::Charger,
            'V' => Self::Flyer,
            'j' => Self::Rover,
            'g' => Self::Bat,
            'k' => Self::Snake,
            'p' => Self::Stag,
            'u' => Self::Shark,
            '-' => Self::Turtle,
            '`' => Self::Golem,
            BOMBER => Self::Bomber,
            MOLE => Self::Mole,
            CHAMELEON => Self::Chameleon,
            BEAVER => Self::Beaver,
            SNOWBALL => Self::Snowball,
            TREANT => Self::Treant,
            _ => return None,
        })
    }

    fn size(self) -> Vec2 {
        match self {
            Self::Rover => ROVER_SIZE,
            Self::Snake => SNAKE_SIZE,
            Self::Stag => STAG_SIZE,
            Self::Shark => SHARK_SIZE,
            Self::Golem => GOLEM_SIZE,
            Self::Bomber => BOMBER_SIZE,
            Self::Beaver => BEAVER_SIZE,
            Self::Snowball => Vec2::splat(snowball::SMALLEST),
            Self::Treant => treant::SIZE,
            _ => ENEMY_SIZE,
        }
    }

    fn flies(self) -> bool {
        matches!(self, Self::Flyer | Self::Bat | Self::Shark)
    }

    /// Sa ligne dans night.png, s'il vit dans le noir.
    fn night_row(self) -> Option<usize> {
        let animals = [Self::Bat, Self::Snake, Self::Stag];
        animals.iter().position(|&kind| kind == self)
    }

    /// La premiere de ses images (voir `foe`). Une ligne de
    /// foes.png par monde, et les comportements dans l'ordre de `Kind`.
    /// Son image, sans son comportement : pour l'editeur.
    pub fn sprite(self, art: &Art, theme: Theme) -> Sprite {
        let first = self.first_image(theme);
        if self == Self::Rover {
            Sprite {
                custom_size: Some(ROVER_IMAGE),
                ..art.rover.sprite(first)
            }
        } else if self == Self::Shark {
            Sprite {
                custom_size: Some(SHARK_IMAGE),
                ..art.shark.sprite(first)
            }
        } else if self == Self::Turtle {
            Sprite {
                custom_size: Some(TURTLE_IMAGE),
                ..art.turtle.sprite(first)
            }
        } else if self == Self::Golem {
            Sprite {
                custom_size: Some(GOLEM_IMAGE),
                ..art.golem.sprite(first)
            }
        } else if self == Self::Bomber {
            Sprite {
                custom_size: Some(BOMBER_IMAGE),
                ..art.bomber.sprite(first)
            }
        } else if self == Self::Snowball {
            Sprite {
                custom_size: Some(snowball::IMAGE),
                ..art.snowball.sprite(first)
            }
        } else if self == Self::Treant {
            Sprite {
                custom_size: Some(treant::IMAGE),
                ..art.treant.sprite(first)
            }
        } else if self == Self::Beaver {
            Sprite {
                custom_size: Some(BEAVER_IMAGE),
                ..art.beaver.sprite(first)
            }
        } else if self == Self::Mole {
            // Sortie de terre : dans l'editeur, on la reconnait.
            Sprite {
                custom_size: Some(MOLE_IMAGE),
                ..art.mole.sprite(first + mole::LEAP)
            }
        } else if self == Self::Chameleon {
            Sprite {
                custom_size: Some(CHAMELEON_IMAGE),
                ..art.chameleon.sprite(chameleon::AIM + 2)
            }
        } else if self.night_row().is_some() {
            Sprite {
                custom_size: Some(NIGHT_IMAGE),
                ..art.night.sprite(first)
            }
        } else {
            foe_sprite(art, first)
        }
    }

    fn first_image(self, theme: Theme) -> usize {
        if matches!(
            self,
            Self::Rover
                | Self::Shark
                | Self::Turtle
                | Self::Golem
                | Self::Bomber
                | Self::Mole
                | Self::Beaver
                | Self::Snowball
                | Self::Treant
        ) {
            return 0;
        }
        if self == Self::Chameleon {
            // Ses couleurs de camouflage : celles du monde.
            return chameleon::HIDDEN + theme.row() * chameleon::LOOKS;
        }
        if let Some(row) = self.night_row() {
            return row * night::COLUMNS;
        }
        theme as usize * foe::COLUMNS + self as usize * foe::FRAMES
    }

    /// L'image de sa charge, s'il en a une a lui.
    fn charge_image(self, theme: Theme) -> Option<usize> {
        // Le pingouin glisse sur le ventre.
        (self == Self::Charger && theme == Theme::Ice).then_some(foe::PENGUIN_SLIDE)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Shell {
    /// Elle marche, la tete dehors.
    Out,
    Still,
    /// Dans les pattes du heros (voir shell.rs).
    Held,
    Spinning,
}

/// Ce que fait le cameleon.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Ruse {
    Hidden,
    Aiming,
    Licking,
    Fleeing,
}

/// Ce qu'il fait tant qu'il n'a pas vu le heros (voir pastime.rs).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Pose {
    #[default]
    Rests,
    Asleep,
    Shouts,
}

#[derive(Clone, Copy, Debug)]
pub struct Stance {
    /// Le cote qu'il regarde, sa vitesse, et son elan s'il saute.
    pub face: f32,
    pub walk: f32,
    pub jump: f32,
    pub pose: Pose,
    /// Sa hauteur : il se gonfle en respirant.
    pub height: f32,
}

impl Default for Stance {
    fn default() -> Self {
        Self {
            face: -1.0,
            walk: 0.0,
            jump: 0.0,
            pose: Pose::Rests,
            height: 1.0,
        }
    }
}

/// Le petit saut de celui qui voit le heros.
const STARTLE: f32 = 190.0;

#[derive(Clone, Copy)]
pub struct Seed {
    pub position: Vec2,
    direction: f32,
    age: f32,
}

#[derive(Component, Clone)]
#[require(Walk, Lungs, Dirt)]
pub struct Enemy {
    pub kind: Kind,
    home: Vec2,
    pub position: Vec2,
    velocity: Vec2,
    /// -1 = gauche, 1 = droite.
    direction: f32,
    grounded: bool,
    /// Avancement de son action en cours, en secondes.
    clock: f32,
    /// Une graine, ou un laser.
    pub seed: Option<Seed>,
    /// Golem, castor : sa pierre ou son tronc, et les cases du mur ou elle vient de se briser.
    pub boulder: Option<Boulder>,
    pub crash: Vec<IVec2>,
    /// Blaireau : la bombe qu'il a lancee, meme dans les pattes du heros.
    pub bomb: Option<Bomb>,
    /// Taupe : elle est sortie de terre.
    out: bool,
    /// Cameleon : sa ruse, et s'il a deja vole quelque chose. `dive` est ou il
    /// regarde, puis ou va sa langue ; `from`, le pied du mur qu'il grimpe.
    ruse: Ruse,
    loaded: bool,
    /// Boule de neige : le chemin qu'elle a roule, et combien de tours. Elle roule
    /// quand elle est `out`, et `loaded` dit qu'elle s'est brisee. `dive` garde le
    /// cote d'ou le heros est venu.
    rolled: f32,
    spun: f32,
    /// Rover, golem, blaireau : deja abime, et encore sonne pour ce temps.
    hurt: bool,
    stun: f32,
    /// Chauve-souris : ou elle plonge, depuis son plafond, et d'ou elle rentre.
    /// Requin : le sens de sa charge, et ou il revient ensuite.
    dive: Vec2,
    from: Vec2,
    /// Tortue : sa carapace, si elle vient de cogner un mur, et combien
    /// d'ennemis elle a fauches depuis qu'on l'a lancee.
    shell: Shell,
    bounced: bool,
    pub mowed: u32,
    /// Et combien elle en a cogne dans les pattes du heros (voir shell.rs).
    dents: u32,
    /// Temps de peur restant, et s'il est en train de reculer.
    pub fear: f32,
    backs: bool,
    /// Son occupation, tant qu'il n'a pas vu le heros.
    pub stance: Option<Stance>,
    /// L'arbre geant : son humeur, et ses racines.
    pub tree: Tree,
}

/// Comment le heros touche un ennemi.
#[derive(PartialEq, Debug)]
pub enum Contact {
    /// Il lui saute dessus.
    Stomp,
    /// Il pousse une carapace arretee.
    Kick,
    Body,
    Seed,
    /// La pierre d'un golem, ou le tronc d'un castor.
    Boulder,
    /// Une bombe qui explose.
    Blast,
    /// La langue du cameleon.
    Tongue,
    /// L'arbre geant, ou une de ses racines : meme un dash n'y peut rien.
    Grip,
    /// Il attrape le cameleon, qui ne blesse jamais.
    Catch,
}

impl Kind {
    /// Revient-il quand le heros repart d'un point de passage ?
    fn returns(self) -> bool {
        // L'arbre se rendort a sa place : la poursuite recommence.
        matches!(self, Self::Flyer | Self::Turtle | Self::Treant)
    }
}

impl Enemy {
    pub fn new(kind: Kind, home: Vec2) -> Self {
        // Plus grand qu'une case, il a quand meme les pieds sur le sol.
        let lift = (kind.size().y - TILE).max(0.0) / 2.0;
        let home = home + Vec2::Y * lift;
        Self {
            kind,
            home,
            position: home,
            velocity: Vec2::ZERO,
            direction: -1.0,
            grounded: false,
            clock: 0.0,
            seed: None,
            boulder: None,
            crash: Vec::new(),
            bomb: None,
            out: false,
            ruse: Ruse::Hidden,
            loaded: false,
            rolled: 0.0,
            spun: 0.0,
            hurt: false,
            stun: 0.0,
            dive: Vec2::ZERO,
            from: home,
            shell: Shell::Out,
            bounced: false,
            mowed: 0,
            dents: 0,
            fear: 0.0,
            backs: false,
            stance: None,
            tree: Tree::default(),
        }
    }

    pub fn is_rover(&self) -> bool {
        self.kind == Kind::Rover
    }

    /// Il lui faut deux sauts.
    pub fn is_tough(&self) -> bool {
        matches!(self.kind, Kind::Rover | Kind::Golem | Kind::Bomber)
    }

    pub fn size(&self) -> Vec2 {
        if self.kind == Kind::Snowball {
            return Vec2::splat(snowball::width(self.rolled));
        }
        self.kind.size()
    }

    /// Le castor s'arc-boute contre son tronc.
    pub fn is_heaving(&self) -> bool {
        self.kind == Kind::Beaver && self.clock > 0.0 && self.clock < PUSH
    }

    /// Ou est son tronc, s'il roule.
    pub fn rolling_log(&self) -> Option<Vec2> {
        let log = self
            .boulder
            .as_ref()
            .filter(|_| self.kind == Kind::Beaver)?;
        log.area().map(|(place, _)| place)
    }

    /// L'arbre geant poursuit le heros.
    pub fn hunts(&self) -> bool {
        self.tree.mood == treant::Mood::Hunts
    }

    /// Rien ne peut le battre : ni un pouvoir, ni une carapace. La boule de neige
    /// non plus avant de rouler : un eclair pris plus bas la casserait sans qu'on
    /// l'ait vue.
    pub fn is_untouchable(&self) -> bool {
        let asleep = self.kind == Kind::Snowball && !self.out;
        self.kind == Kind::Treant || asleep || self.is_buried()
    }

    /// La boule de neige est partie.
    pub fn avalanches(&self) -> bool {
        self.kind == Kind::Snowball && self.out
    }

    pub fn is_broken(&self) -> bool {
        self.kind == Kind::Snowball && self.loaded
    }

    /// Le heros, a cette place, lui a saute dessus : est-il battu ?
    /// Un herisson sous les pattes du tanuki : ses piques ne lui font rien.
    pub fn crushed_by(&self, hero: Vec2, velocity: Vec2) -> bool {
        self.kind == Kind::Spiky && velocity.y < 0.0 && hero.y > self.position.y + 8.0
    }

    pub fn take_stomp(&mut self, hero: Vec2) -> bool {
        if self.kind == Kind::Turtle {
            if self.shell == Shell::Still {
                self.kick(hero);
            } else {
                self.shell = Shell::Still;
                self.stun = SHELL_GRACE;
                self.clock = 0.0;
            }
            return false;
        }
        if !self.is_tough() || self.hurt {
            return true;
        }
        self.hurt = true;
        self.stun = STUN;
        self.clock = 0.0;
        false
    }

    /// La carapace part a l'oppose du heros.
    pub fn kick(&mut self, hero: Vec2) {
        self.shell = Shell::Spinning;
        self.direction = if hero.x > self.position.x { -1.0 } else { 1.0 };
        self.stun = SHELL_GRACE;
        self.mowed = 0;
    }

    /// Une carapace a ramasser.
    /// Ou est sa bouche, depuis ses pattes et devant lui, s'il respire : ni les
    /// plantes, ni la pierre, ni les machines, ni une tortue dans sa carapace.
    /// Ceux de foes.png sont mesures dans le monde de glace.
    pub fn mouth(&self) -> Option<Vec2> {
        let (x, y) = match self.kind {
            Kind::Turtle if self.shell != Shell::Out => return None,
            Kind::Mole if self.is_buried() => return None,
            Kind::Chameleon if self.is_camouflaged() => return None,
            Kind::Spitter
            | Kind::Rover
            | Kind::Golem
            | Kind::Shark
            | Kind::Snowball
            | Kind::Treant => return None,
            // La chauve-souris dort.
            Kind::Bat if self.is_dozing() => return None,
            Kind::Walker | Kind::Turtle => (26.0, 16.0),
            Kind::Spiky => (28.0, 11.0),
            Kind::Hopper => (25.0, 18.0),
            // Le pingouin, puis sa glissade sur le ventre.
            Kind::Charger if self.is_charging() => (28.0, 12.0),
            Kind::Charger => (27.0, 27.0),
            Kind::Flyer => (4.0, 18.0),
            Kind::Bat => (0.0, -6.0),
            Kind::Snake => (35.0, 12.0),
            Kind::Stag => (32.0, 38.0),
            Kind::Bomber => (20.0, 28.0),
            Kind::Beaver => (22.0, 20.0),
            Kind::Mole => (22.0, 12.0),
            Kind::Chameleon => (28.0, 16.0),
        };
        Some(Vec2::new(x, y))
    }

    pub fn faces_left(&self) -> bool {
        self.direction <= 0.0
    }

    /// Un cameleon qui n'a pas encore montre ses couleurs.
    pub fn is_camouflaged(&self) -> bool {
        self.kind == Kind::Chameleon && self.ruse == Ruse::Hidden
    }

    /// Il s'enfuit avec ce qu'il a pris.
    pub fn snatch(&mut self) {
        (self.ruse, self.clock, self.loaded) = (Ruse::Fleeing, 0.0, true);
        self.from = self.position;
    }

    /// Le heros n'avait rien sur lui.
    pub fn miss(&mut self) {
        (self.ruse, self.clock) = (Ruse::Hidden, TONGUE_REST);
    }

    /// Le mur auquel il s'accroche : -1 a gauche, 1 a droite.
    fn wall(&self, level: &Level) -> Option<f32> {
        let side = |side: f32| self.position + Vec2::X * side * (self.size().x / 2.0 + 6.0);
        [1.0, -1.0]
            .into_iter()
            .find(|&at| level.is_ground(side(at)))
    }

    /// Sa langue : d'ou elle part, et ou est son bout.
    pub fn tongue(&self) -> Option<(Vec2, Vec2)> {
        if self.kind != Kind::Chameleon || self.ruse != Ruse::Licking {
            return None;
        }
        // Accroche au mur, sa tete est plus haute.
        let jaw = if self.out {
            Vec2::new(10.0, 18.0)
        } else {
            Vec2::new(26.0, 6.0)
        };
        let root = self.position + jaw * Vec2::new(self.direction, 1.0);
        let part = (std::f32::consts::PI * self.clock / TONGUE_TIME).sin();
        Some((root, root + self.dive * part.max(0.0)))
    }

    /// Une taupe sous sa motte : rien ne la touche, et elle ne touche rien.
    pub fn is_buried(&self) -> bool {
        self.kind == Kind::Mole && !self.out
    }

    /// Elle creuse, et va jaillir.
    pub fn stirs(&self) -> bool {
        self.is_buried() && self.clock > 0.0
    }

    /// Elle jaillit a cette image.
    pub fn bursts_out(&self) -> bool {
        self.kind == Kind::Mole && self.out && self.stun == MOLE_GRACE
    }

    pub fn is_still(&self) -> bool {
        self.shell == Shell::Still
    }

    pub fn is_held(&self) -> bool {
        self.shell == Shell::Held
    }

    /// Dans les pattes du heros, elle vient de cogner un ennemi. Vrai si elle se
    /// brise.
    pub fn dent(&mut self) -> bool {
        self.dents += 1;
        self.dents >= SHELL_LASTS
    }

    pub fn dents(&self) -> u32 {
        self.dents
    }

    pub fn pick_up(&mut self) {
        self.shell = Shell::Held;
        self.velocity = Vec2::ZERO;
    }

    /// La chauve-souris pend au plafond, la tortue est au fond de sa carapace.
    pub fn is_dozing(&self) -> bool {
        match self.kind {
            Kind::Bat => self.clock <= 0.0,
            Kind::Turtle => self.is_still() && self.clock < SHELL_NAP - SHELL_WAKE,
            Kind::Mole => self.is_buried(),
            Kind::Chameleon => self.is_camouflaged(),
            Kind::Treant => match self.tree.mood {
                treant::Mood::Asleep => true,
                treant::Mood::Tired => self.tree.clock > treant::PANTS,
                _ => false,
            },
            _ => self.naps(),
        }
    }

    fn naps(&self) -> bool {
        self.stance
            .is_some_and(|stance| stance.pose == Pose::Asleep)
    }

    /// Est-il assez pres du heros pour bouger ?
    pub fn is_awake(&self, hero: Vec2) -> bool {
        (hero.x - self.position.x).abs() <= SLEEP
    }

    /// Il voit le heros : il sursaute, et se tourne vers lui.
    pub fn startle(&mut self, hero: Vec2) {
        self.stance = None;
        self.direction = if hero.x < self.position.x { -1.0 } else { 1.0 };
        // La plante a des racines.
        if self.grounded && self.kind != Kind::Spitter {
            self.velocity.y = STARTLE;
        }
    }

    /// Il est a son occupation. Faux s'il n'en a pas.
    fn idle(&mut self, level: &Level, dt: f32) -> bool {
        let Some(stance) = &mut self.stance else {
            return false;
        };
        let jump = std::mem::take(&mut stance.jump);
        let stance = *stance;
        self.clock = 0.0;
        self.direction = stance.face;
        let edge = stance.walk.signum() * (self.size().x / 2.0 + 2.0);
        let free = self.grounded && self.ground_at(edge, level);
        self.velocity.x = if free { stance.walk } else { 0.0 };
        if self.grounded && jump > 0.0 {
            self.velocity.y = jump;
        }
        self.fall(level, dt);
        true
    }

    /// Il a vu le heros, et prend son elan.
    pub fn is_about_to_charge(&self) -> bool {
        self.kind == Kind::Charger && self.clock > 0.0 && self.clock < CHARGE_START
    }

    /// Voit-il quelqu'un a cette place ?
    pub fn notices(&self, place: Vec2, level: &Level) -> bool {
        self.sees(place - self.position, level)
    }

    /// Elle tombe de ses pattes, et ne se reveille pas tout de suite.
    pub fn drop_shell(&mut self) {
        self.shell = Shell::Still;
        self.stun = SHELL_GRACE;
        self.clock = 0.0;
    }

    /// Il la lance de ce cote : -1 a gauche, 1 a droite.
    pub fn throw(&mut self, side: f32) {
        self.kick(self.position - Vec2::X * side);
    }

    pub fn is_spinning(&self) -> bool {
        self.shell == Shell::Spinning
    }

    /// Tombee dans un trou, ou partie trop loin du heros.
    pub fn is_lost(&self, hero: Vec2) -> bool {
        let far = (hero.x - self.position.x).abs() > SLEEP;
        self.kind == Kind::Turtle && (self.position.y < BOTTOM || (self.is_spinning() && far))
    }

    /// Les cases du mur que sa carapace vient de cogner.
    pub fn bumped(&self) -> Option<Vec<IVec2>> {
        let half = self.size() / 2.0;
        // Elle est deja repartie dans l'autre sens.
        let side = self.position.x - self.direction * (half.x + 4.0);
        let cell = |y: f32| (Vec2::new(side, y) / TILE).floor().as_ivec2();
        let mut cells = [1.0, -1.0]
            .map(|end| cell(self.position.y + end * (half.y - 2.0)))
            .to_vec();
        cells.dedup();
        self.bounced.then_some(cells)
    }

    /// Est-il pose sur cette case ?
    fn stands_on(&self, cell: IVec2) -> bool {
        let half = self.size() / 2.0;
        let center = (cell.as_vec2() + 0.5) * TILE;
        let height = self.position.y - half.y - (center.y + TILE / 2.0);
        !self.kind.flies()
            && height.abs() < 6.0
            && (self.position.x - center.x).abs() < half.x + TILE / 2.0
    }

    fn mood(&self) -> Mood {
        match (self.kind, self.hurt) {
            (Kind::Golem, false) => HEAVY,
            (Kind::Golem, true) => CRACKED,
            (Kind::Bomber, false) => SLY,
            (Kind::Bomber, true) => CROSS,
            (_, false) => LOST,
            (_, true) => ANGRY,
        }
    }

    pub fn is_afraid(&self) -> bool {
        self.fear > 0.0
    }

    /// Ni les machines, ni la pierre, ni le requin. La chauve-souris dort, ou
    /// plonge deja. Un animal lance ne s'arrete pas, et au fond de sa carapace
    /// la tortue ne voit rien.
    pub fn can_fear(&self) -> bool {
        match self.kind {
            Kind::Rover | Kind::Golem | Kind::Shark | Kind::Bat | Kind::Chameleon => false,
            // Il ne lache pas son tronc.
            Kind::Beaver | Kind::Snowball | Kind::Treant => false,
            Kind::Charger | Kind::Snake | Kind::Stag => !self.is_charging(),
            Kind::Turtle => self.shell == Shell::Out,
            Kind::Mole => self.out && self.stun <= 0.0,
            _ => !self.naps(),
        }
    }

    /// Il a peur : face au heros, il recule tant qu'il y a du sol, ou tremble sur
    /// place. Faux s'il fait comme d'habitude : ceux qui volent gardent leur
    /// chemin, il faut parfois leur sauter dessus pour passer.
    fn cower(&mut self, gap: Vec2, level: &Level, dt: f32) -> bool {
        self.backs = false;
        self.fear = (self.fear - dt).max(0.0);
        let leaps = self.kind == Kind::Hopper && !self.grounded;
        if !self.is_afraid() || !self.can_fear() || self.kind == Kind::Flyer || leaps {
            return false;
        }
        self.clock = 0.0;
        // Juste au-dessus de lui : il ne se retourne pas sans arret.
        if gap.x.abs() > 4.0 {
            self.direction = gap.x.signum();
        }
        let moves = matches!(
            self.kind,
            Kind::Walker | Kind::Spiky | Kind::Charger | Kind::Stag | Kind::Mole
        );
        let edge = -self.direction * (self.size().x / 2.0 + 2.0);
        self.velocity.x = 0.0;
        if moves && self.grounded && gap.x.abs() < BACK_OFF && self.ground_at(edge, level) {
            self.velocity.x = -self.direction * BACK_SPEED;
            self.backs = true;
        }
        if self.fall(level, dt) {
            self.backs = false; // dos au mur
        }
        true
    }

    /// De combien son image se decale quand il tremble.
    fn shiver(&self) -> f32 {
        if self.kind == Kind::Snowball && !self.out && self.clock > 0.0 {
            let side = (self.clock * SHIVERS).fract() < 0.5;
            return if side { 2.0 } else { -2.0 };
        }
        if !self.is_afraid() {
            return 0.0;
        }
        let side = (self.fear * SHIVERS).fract() < 0.5;
        if side { SHIVER } else { -SHIVER }
    }

    /// Un pas de temps. Ne depend que de ses arguments : le solveur
    /// (solver.rs) a donc exactement les memes ennemis que le jeu.
    pub fn act(&mut self, hero: Vec2, level: &Level, dt: f32) {
        let dt = dt * level.pace;
        let gap = hero - self.position;
        self.bounced = false;
        // Meme loin de lui : le heros est peut-etre parti avec.
        if self.bomb.as_mut().is_some_and(|bomb| !bomb.act(level, dt)) {
            self.bomb = None;
        }
        match self.boulder.as_mut().and_then(|stone| stone.act(level, dt)) {
            Some(End::Wall(cells)) => (self.boulder, self.crash) = (None, cells),
            Some(End::Gone) => self.boulder = None,
            None => {}
        }
        // Partie, elle ne s'arrete plus, meme loin de lui.
        if gap.x.abs() > SLEEP && !self.avalanches() && !self.hunts() {
            return;
        }
        let busy = self.cower(gap, level, dt) || self.idle(level, dt);
        match self.kind {
            _ if busy => {}
            Kind::Walker => self.walk(WALK_SPEED, level, dt),
            Kind::Spiky => self.walk(SPIKY_SPEED, level, dt),
            Kind::Hopper => self.hop(level, dt),
            Kind::Spitter => {
                let near = gap.x.abs() < SPIT_RANGE && self.sees(gap, level);
                if near {
                    self.direction = if gap.x < 0.0 { -1.0 } else { 1.0 };
                }
                self.fall(level, dt);
                self.spit(near, dt);
            }
            Kind::Charger | Kind::Snake | Kind::Stag => self.hunt(gap, level, dt),
            Kind::Bat => self.swoop(gap, level, dt),
            Kind::Shark => self.stalk(gap, level, dt),
            Kind::Rover => self.drive(gap, level, dt),
            Kind::Turtle => self.roll(level, dt),
            Kind::Mole => self.tunnel(gap, level, dt),
            Kind::Chameleon => self.pilfer(gap, level, dt),
            Kind::Golem | Kind::Bomber => self.lob(gap, level, dt),
            Kind::Beaver => self.log(gap, level, dt),
            Kind::Snowball => self.tumble(gap, level, dt),
            Kind::Treant => {
                let lift = Vec2::Y * treant::SIZE.y / 2.0;
                let mut feet = self.position - lift;
                self.direction = self.tree.act(&mut feet, self.direction, hero, level, dt);
                self.position = feet + lift;
            }
            Kind::Flyer => {
                self.clock += dt;
                self.position = self.flight(self.clock);
                self.direction = -(self.clock * 0.9).cos().signum();
            }
        }
        let speed = if self.kind == Kind::Rover {
            LASER_SPEED
        } else {
            SEED_SPEED
        };
        if let Some(seed) = &mut self.seed {
            seed.age += dt;
            seed.position.x += seed.direction * speed * dt;
            if seed.age > SEED_LIFE || level.is_ground(seed.position) {
                self.seed = None;
            }
        }
    }

    /// Voit-il le heros, a `gap` de lui, sans mur entre eux ? Le bout de ses
    /// oreilles suffit.
    fn sees(&self, gap: Vec2, level: &Level) -> bool {
        let eyes = self.position + Vec2::Y * self.size().y / 4.0;
        let hero = self.position + gap;
        let ears = hero + Vec2::Y * (PLAYER_SIZE.y / 2.0 - 3.0);
        [hero, ears].iter().any(|&spot| level.is_clear(eyes, spot))
    }

    /// Du haut d'une corniche, le golem devine celui qui passe dessous : sa
    /// pierre lui tombera dessus.
    fn overlooks(&self, gap: Vec2, level: &Level) -> bool {
        let edge = self.position + Vec2::X * gap.x;
        gap.y < 0.0
            && level.is_clear(self.position, edge)
            && level.is_clear(edge, self.position + gap)
    }

    /// Sa place pendant le vol, a cet instant.
    fn flight(&self, clock: f32) -> Vec2 {
        let wave = Vec2::new(
            -3.0 * (clock * 0.9).sin(),
            0.6 * (clock * 2.7 + self.home.x).sin(),
        );
        self.home + wave * TILE
    }

    /// Avance, tombe, et repond vrai contre un mur.
    fn fall(&mut self, level: &Level, dt: f32) -> bool {
        self.velocity.y = (self.velocity.y - GRAVITY * dt).max(-MAX_FALL);
        let mut size = self.size();
        if self.kind == Kind::Snowball {
            size.x = size.x.min(snowball::CORE);
        }
        let hits = move_and_collide(&mut self.position, &mut self.velocity, size, level, dt);
        self.grounded = hits.ground;
        hits.wall
    }

    /// Y a-t-il du sol juste en dessous, `ahead` plus loin ?
    fn ground_at(&self, ahead: f32, level: &Level) -> bool {
        let below = (self.size().y / 2.0 + 4.0).max(TILE / 2.0);
        let point = self.position + Vec2::new(ahead, -below);
        // Une pente qui descend compte aussi.
        let slope = level.slope(point);
        level.is_ground(point) || slope.is_some_and(|slope| point.y - slope.top < 0.75 * TILE)
    }

    /// Du sol en dessous, meme quelques cases plus bas : il ose sauter. Jamais
    /// dans la lave.
    fn can_drop(&self, ahead: f32, level: &Level) -> bool {
        let lava = |point: Vec2| {
            level.hazards.iter().any(|hazard| {
                hazard.trap == Trap::Lava && (hazard.home - point).abs().max_element() <= TILE / 2.0
            })
        };
        let foot = self.position + Vec2::new(ahead, 0.0);
        self.ground_at(ahead, level)
            || (1..=7)
                .map(|down| foot - Vec2::Y * down as f32 * TILE)
                .take_while(|&point| !lava(point))
                .any(|point| level.is_ground(point))
    }

    /// Marche, et fait demi-tour contre un mur ou au bord d'un trou.
    fn walk(&mut self, speed: f32, level: &Level, dt: f32) {
        self.velocity.x = self.direction * speed;
        let wall = self.fall(level, dt);
        let ahead = self.direction * self.size().x / 2.0;
        if wall || (self.grounded && !self.ground_at(ahead, level)) {
            self.direction = -self.direction;
        }
    }

    /// Se repose, puis saute s'il y a du sol a l'arrivee.
    fn hop(&mut self, level: &Level, dt: f32) {
        if self.fall(level, dt) {
            self.direction = -self.direction;
        }
        if !self.grounded {
            return;
        }
        self.velocity.x = 0.0;
        self.clock += dt;
        if self.clock < HOP_REST {
            return;
        }
        self.clock = 0.0;
        let length = HOP.x * 2.0 * HOP.y / GRAVITY;
        let safe = |direction: f32| {
            [-0.5, 0.5]
                .iter()
                .all(|side| self.ground_at(direction * length + side * ENEMY_SIZE.x, level))
        };
        let (ahead, behind) = (safe(self.direction), safe(-self.direction));
        if !ahead {
            self.direction = -self.direction;
        }
        // Coincee : elle saute sur place.
        let speed = if ahead || behind { HOP.x } else { 0.0 };
        self.velocity = Vec2::new(self.direction * speed, HOP.y);
    }

    /// `near` : le heros est a portee, et elle le voit.
    fn spit(&mut self, near: bool, dt: f32) {
        // Sinon, elle garde la bouche fermee.
        if near || self.clock > SPIT_EVERY - SPIT_WARNING {
            self.clock += dt;
        }
        if self.clock >= SPIT_EVERY {
            self.clock = 0.0;
            self.seed = Some(Seed {
                position: self.position,
                direction: self.direction,
                age: 0.0,
            });
        }
    }

    fn drive(&mut self, gap: Vec2, level: &Level, dt: f32) {
        if self.stun > 0.0 {
            self.stun -= dt;
            self.velocity.x = 0.0;
            self.fall(level, dt);
            return;
        }
        let mood = self.mood();
        let toward = if gap.x < 0.0 { -1.0 } else { 1.0 };
        if self.clock == 0.0 {
            self.walk(mood.speed, level, dt);
            let near = gap.x.abs() < ROVER_SIGHT.x && gap.y.abs() < ROVER_SIGHT.y;
            if near && self.grounded && self.sees(gap, level) {
                self.direction = toward;
                self.clock = dt;
            }
            return;
        }
        self.velocity.x = 0.0;
        self.fall(level, dt);
        let before = self.clock;
        self.clock += dt;
        if self.clock < 0.6 * mood.aim {
            self.direction = toward; // ensuite, il ne corrige plus son tir
        }
        if before < mood.aim && self.clock >= mood.aim {
            self.seed = Some(Seed {
                position: self.position + Vec2::X * self.direction * ROVER_SIZE.x / 2.0,
                direction: self.direction,
                age: 0.0,
            });
        }
        // Il repart apres le recul, et ne vise de nouveau qu'a la fin.
        if self.clock > mood.aim + 2.0 * RECOIL {
            self.walk(mood.speed, level, dt);
        }
        if self.clock > mood.end {
            self.clock = 0.0;
        }
    }

    /// Le golem lance sa pierre, le blaireau sa bombe.
    fn lob(&mut self, gap: Vec2, level: &Level, dt: f32) {
        if self.stun > 0.0 {
            self.stun -= dt;
            self.velocity.x = 0.0;
            self.fall(level, dt);
            return;
        }
        let mood = self.mood();
        let toward = if gap.x < 0.0 { -1.0 } else { 1.0 };
        if self.clock == 0.0 {
            self.walk(mood.speed, level, dt);
            let sight = if self.kind == Kind::Bomber {
                BOMBER_SIGHT
            } else {
                GOLEM_SIGHT
            };
            let near = gap.x.abs() < sight.x && gap.y.abs() < sight.y;
            // Une seule pierre, ou une seule bombe, a la fois.
            let empty = self.boulder.is_none() && self.bomb.is_none();
            let ready = near && self.grounded && empty;
            if ready && (self.sees(gap, level) || self.overlooks(gap, level)) {
                self.direction = toward;
                self.clock = dt;
            }
            return;
        }
        let before = self.clock;
        self.clock += dt;
        if self.clock < 0.6 * mood.aim {
            self.direction = toward;
        }
        let throws = before < mood.aim && self.clock >= mood.aim;
        if throws && self.kind == Kind::Bomber {
            let hands = Vec2::new(self.direction * 4.0, 34.0);
            self.bomb = Some(Bomb::lobbed(self.position + hands, gap.x - hands.x));
        } else if throws {
            let speed = if self.hurt {
                CRACKED_SPEED
            } else {
                BOULDER_SPEED
            };
            let hands = self.position + Vec2::new(self.direction * 6.0, 30.0);
            self.boulder = Some(Boulder::thrown(hands, self.direction * speed));
        }
        if self.clock > mood.aim + FOLLOW {
            self.walk(mood.speed, level, dt);
        } else {
            self.velocity.x = 0.0;
            self.fall(level, dt);
        }
        if self.clock > mood.end {
            self.clock = 0.0;
        }
    }

    /// Le castor garde son tronc, le pousse vers le heros, puis en abat un autre.
    /// Son horloge : sous zero, il ronge ; a zero, il guette ; ensuite, il pousse.
    fn log(&mut self, gap: Vec2, level: &Level, dt: f32) {
        self.fall(level, dt);
        if !self.grounded {
            return; // il passe par-dessus son tronc
        }
        self.velocity.x = 0.0;
        let toward = if gap.x < 0.0 { -1.0 } else { 1.0 };
        let reach = self.size().x / 2.0 + LOG_GAP + LOG_SIZE.x / 2.0;
        if self.clock < 0.0 {
            self.clock = (self.clock + dt).min(0.0);
            return;
        }
        let Some(log) = &mut self.boulder else {
            if self.clock == 0.0 {
                let lift = (LOG_SIZE.y - self.size().y) / 2.0 + 1.0;
                let place = self.position + Vec2::new(self.direction * reach, lift);
                // Dos a un mur ou au bord d'un trou : de l'autre cote.
                let free = !is_stuck(place, LOG_SIZE, level)
                    && self.ground_at(self.direction * reach, level);
                if free {
                    self.boulder = Some(Boulder::felled(place));
                } else {
                    self.direction = -self.direction;
                }
            } else {
                self.clock = -RELOAD; // il s'est brise pendant la poussee
            }
            return;
        };
        if self.clock == 0.0 {
            if !log.waits() {
                return; // un seul tronc a la fois
            }
            let near = gap.x.abs() < BEAVER_SIGHT.x && gap.y.abs() < BEAVER_SIGHT.y;
            let close = gap.x.abs() < TOO_NEAR;
            if !near || close || !(self.sees(gap, level) || self.overlooks(gap, level)) {
                return;
            }
            if toward == self.direction {
                self.clock = dt;
            } else if self.ground_at(2.0 * self.direction * reach, level) {
                // Le heros est derriere lui : il saute de l'autre cote.
                let air = 2.0 * HOP_OVER / GRAVITY;
                self.velocity = Vec2::new(self.direction * 2.0 * reach / air, HOP_OVER);
                self.direction = toward;
            }
            return;
        }
        let before = self.clock;
        self.clock += dt;
        if before < PUSH && self.clock >= PUSH && log.waits() {
            log.push(self.direction * LOG_SPEED);
        }
        if self.clock > PUSH + HEAVE {
            self.clock = -RELOAD;
        }
    }

    /// La boule attend que le heros la depasse, tremble, puis roule apres lui.
    fn tumble(&mut self, gap: Vec2, level: &Level, dt: f32) {
        if self.loaded {
            return;
        }
        let side = if gap.x < 0.0 { -1.0 } else { 1.0 };
        if !self.out {
            self.velocity.x = 0.0;
            self.fall(level, dt);
            if self.clock > 0.0 {
                self.clock += dt;
                if self.clock >= snowball::TREMBLE {
                    (self.out, self.clock) = (true, 0.0);
                    self.velocity.x = self.direction * snowball::START;
                }
            } else if gap.y.abs() < snowball::NEAR.y {
                let far = gap.x.abs();
                if far > snowball::NEAR.x {
                    self.dive.x = 0.0;
                } else if self.dive.x == 0.0 {
                    self.dive.x = side;
                }
                if self.dive.x == -side && far > snowball::PASSED {
                    (self.direction, self.clock) = (side, dt);
                }
            }
            return;
        }
        self.clock += dt;
        let feet = self.position - Vec2::Y * self.size().y / 2.0;
        let slope = level.slope(feet);
        let down = slope.is_some_and(|slope| {
            slope.downhill == self.direction && feet.y - slope.top < TILE / 2.0
        });
        let change = if down {
            snowball::GAIN
        } else {
            -snowball::LOSS
        };
        let speed = self.velocity.x.abs() + change * dt;
        let speed = speed.clamp(snowball::START, snowball::FASTEST);
        self.velocity.x = self.direction * speed;
        let before = self.position.x;
        let wall = self.fall(level, dt);
        let moved = (self.position.x - before).abs();
        let old = self.size().y;
        self.spun += moved / (std::f32::consts::PI * old);
        if self.grounded {
            self.rolled += moved;
            // Elle grossit vers le haut.
            self.position.y += (self.size().y - old) / 2.0;
        }
        let drowned = level.swims(self.position) || self.position.y < BOTTOM;
        self.loaded = wall || drowned || self.clock > snowball::LIFE;
    }

    /// Le heros contre une boule : pas de coins, et un peu d'indulgence.
    fn rolls_over(&self, body: (Vec2, Vec2)) -> bool {
        let gap = (body.0 - self.position).abs() - body.1 / 2.0;
        self.out && !self.loaded && gap.max(Vec2::ZERO).length() < self.size().x / 2.0 - 5.0
    }

    fn snowball_look(&self) -> (usize, usize, f32) {
        let turn = (self.spun * snowball::TURNS as f32) as usize % snowball::TURNS;
        let first = snowball::rank(self.rolled) * snowball::TURNS;
        (first + turn, 1, 1.0)
    }

    fn beaver_look(&self) -> (usize, usize, f32) {
        if !self.grounded {
            (beaver::HOP, 1, 1.0)
        } else if self.clock < 0.0 {
            (beaver::GNAW, 2, 9.0)
        } else if self.clock == 0.0 {
            (0, beaver::RESTS, 4.0)
        } else if self.clock < PUSH {
            (beaver::PUSH, 2, 14.0)
        } else {
            (
                beaver::SHOVE + usize::from(self.clock > PUSH + 0.18),
                1,
                1.0,
            )
        }
    }

    fn roll(&mut self, level: &Level, dt: f32) {
        self.stun -= dt;
        match self.shell {
            Shell::Out => self.walk(TURTLE_SPEED, level, dt),
            Shell::Still => {
                self.velocity.x = 0.0;
                self.fall(level, dt);
                self.clock += dt;
                if self.clock > SHELL_NAP {
                    self.shell = Shell::Out;
                    self.clock = 0.0;
                    self.dents = 0; // reposee, elle est comme neuve
                }
            }
            Shell::Held => {}
            // Lancee, elle ne s'arrete pas au bord des trous.
            Shell::Spinning => {
                self.velocity.x = self.direction * SHELL_SPEED;
                self.bounced = self.fall(level, dt);
                if self.bounced {
                    self.direction = -self.direction;
                }
            }
        }
    }

    fn tunnel(&mut self, gap: Vec2, level: &Level, dt: f32) {
        let toward = if gap.x < 0.0 { -1.0 } else { 1.0 };
        if !self.out {
            self.velocity.x = 0.0;
            self.fall(level, dt);
            if self.clock == 0.0 {
                let near = gap.x.abs() < MOLE_SIGHT.x && gap.y.abs() < MOLE_SIGHT.y;
                if !near || !self.grounded || !self.sees(gap, level) {
                    return;
                }
            }
            self.direction = toward;
            self.clock += dt;
            if self.clock >= MOLE_WARNING {
                (self.out, self.clock, self.stun) = (true, 0.0, MOLE_GRACE);
                self.velocity.y = MOLE_LEAP;
            }
            return;
        }
        self.stun = (self.stun - dt).max(0.0);
        self.clock += dt;
        if gap.x.abs() > MOLE_CHASE.x || gap.y.abs() > MOLE_CHASE.y {
            self.walk(WALK_SPEED, level, dt);
            return;
        }
        if self.grounded {
            let late = gap.x.abs() > TILE && self.clock > MOLE_TURN;
            if toward != self.direction && late {
                (self.direction, self.clock) = (toward, 0.0);
            }
            // Au bord d'un trou, elle l'attend.
            let edge = self.direction * (self.size().x / 2.0 + 2.0);
            let free = self.ground_at(edge, level);
            self.velocity.x = if free {
                self.direction * MOLE_SPEED
            } else {
                0.0
            };
        }
        self.fall(level, dt);
    }

    fn pilfer(&mut self, gap: Vec2, level: &Level, dt: f32) {
        if self.ruse == Ruse::Fleeing {
            self.flee(gap, level, dt);
            return;
        }
        // `out` : accroche a un mur, il ne tombe pas.
        let wall = self.wall(level);
        self.out = wall.is_some();
        if let Some(side) = wall {
            self.velocity = Vec2::ZERO;
            self.direction = -side;
        } else {
            self.velocity.x = 0.0;
            self.fall(level, dt);
            if self.ruse != Ruse::Licking && gap.x.abs() > 4.0 {
                self.direction = gap.x.signum();
            }
        }
        match self.ruse {
            Ruse::Hidden => {
                self.dive = gap;
                self.clock = (self.clock - dt).max(0.0);
                let far = gap.length();
                if self.loaded && far < FLEE_NEAR {
                    self.snatch();
                } else if !self.loaded
                    && self.clock == 0.0
                    && far < TONGUE_REACH - 0.4 * TILE
                    && gap.x * self.direction > 0.0
                    && self.sees(gap, level)
                {
                    self.ruse = Ruse::Aiming;
                }
            }
            Ruse::Aiming => {
                self.clock += dt;
                if self.clock >= TONGUE_AIM {
                    (self.ruse, self.clock) = (Ruse::Licking, 0.0);
                    self.dive = Vec2::ZERO;
                    // Ensuite, elle ne corrige plus sa course.
                    let (root, _) = self.tongue().unwrap_or_default();
                    let aim = self.position + gap - root;
                    self.dive = aim.normalize_or_zero() * TONGUE_REACH;
                }
            }
            _ => {
                self.clock += dt;
                let blocked = self
                    .tongue()
                    .is_some_and(|(root, tip)| !level.is_clear(root, tip));
                if self.clock >= TONGUE_TIME || blocked {
                    self.miss();
                }
            }
        }
    }

    /// Il detale loin du heros, et grimpe aux murs.
    fn flee(&mut self, gap: Vec2, level: &Level, dt: f32) {
        self.clock += dt;
        if self.grounded || self.clock <= dt {
            self.from = self.position;
            if gap.x.abs() > 8.0 {
                self.direction = -gap.x.signum();
            }
        }
        if gap.length() > FLEE_FAR && self.clock > 1.0 && self.grounded {
            (self.ruse, self.clock) = (Ruse::Hidden, 0.0);
            return;
        }
        // Il descend d'un mur, mais au bord d'un trou, il est coince.
        let edge = self.direction * (self.size().x / 2.0 + 2.0);
        let free = !self.grounded || self.can_drop(edge, level);
        self.velocity.x = if free {
            self.direction * FLEE_SPEED
        } else {
            0.0
        };
        self.out = self.fall(level, dt);
        if self.out && self.position.y - self.from.y < FLEE_HEIGHT {
            self.velocity.y = FLEE_CLIMB;
        }
    }

    /// `hidden` : la premiere de ses images camouflees dans ce monde.
    fn chameleon_look(&self, hidden: usize) -> (usize, usize, f32) {
        // Accroche au mur, ou sur ses pattes.
        let sits = usize::from(!self.out);
        // Ses vraies couleurs reviennent en clignotant.
        let blinks = self.clock < CHAMELEON_BLINK && (self.clock * 20.0) as u32 % 2 == 1;
        match self.ruse {
            Ruse::Aiming if blinks => (hidden + 3 * sits, 1, 1.0),
            Ruse::Hidden => {
                let look = match self.dive.y {
                    y if y > TILE => 1,
                    y if y < -TILE => 2,
                    _ => 0,
                };
                (hidden + 3 * sits + look, 1, 1.0)
            }
            Ruse::Aiming => (chameleon::AIM + 2 * sits, 1, 1.0),
            Ruse::Licking => (chameleon::AIM + 2 * sits + 1, 1, 1.0),
            Ruse::Fleeing if self.out => (chameleon::CLIMB, 2, 12.0),
            Ruse::Fleeing => (chameleon::RUN, chameleon::STEPS, 18.0),
        }
    }

    fn mole_look(&self) -> (usize, usize, f32) {
        if self.stirs() {
            (mole::STIR, 2, 16.0)
        } else if self.is_buried() {
            (0, mole::HIDES, 2.0)
        } else if !self.grounded {
            (mole::LEAP, 1, 1.0)
        } else if self.velocity.x == 0.0 {
            (mole::WAIT, 2, 3.0)
        } else {
            (mole::RUN, mole::STEPS, 14.0)
        }
    }

    /// Ce qu'on entend de lui, compare a l'image d'avant.
    fn noise(&self, before: &Self) -> Option<Sfx> {
        let starts = before.clock == 0.0 && self.clock > 0.0;
        match self.kind {
            Kind::Rover => {}
            Kind::Bat => return starts.then_some(Sfx::Squeak),
            Kind::Snake => return starts.then_some(Sfx::Hiss),
            Kind::Stag => return starts.then_some(Sfx::Bellow),
            Kind::Golem => {
                let landed = |enemy: &Self| enemy.boulder.as_ref().is_some_and(|b| b.landed);
                if landed(self) && !landed(before) {
                    return Some(Sfx::Boulder);
                }
                return starts.then_some(Sfx::Golem);
            }
            Kind::Bomber => return starts.then_some(Sfx::Fuse),
            Kind::Beaver => return self.has_pushed(before).then_some(Sfx::Log),
            Kind::Mole => return (starts && self.stirs()).then_some(Sfx::Dig),
            Kind::Snowball => return (starts && !self.out).then_some(Sfx::Snowball),
            Kind::Treant if self.wakes(before) => return Some(Sfx::Treant),
            Kind::Treant => {
                let sprouts = self.tree.sprouts.iter().any(|root| root.age == 0.0);
                return sprouts.then_some(Sfx::Dig);
            }
            Kind::Chameleon => {
                let licks = self.tongue().is_some() && before.tongue().is_none();
                return licks.then_some(Sfx::Slurp);
            }
            Kind::Shark => {
                let bites = self.is_charging() && !before.is_charging();
                return bites.then_some(Sfx::Bite);
            }
            _ => return None,
        }
        if self.has_shot(before) {
            return Some(Sfx::Laser);
        }
        starts.then_some(Sfx::Beep)
    }

    /// L'arbre vient d'ouvrir les yeux.
    fn wakes(&self, before: &Self) -> bool {
        let wakes = |enemy: &Self| enemy.tree.mood == treant::Mood::Wakes;
        wakes(self) && !wakes(before)
    }

    /// Le tronc vient de partir.
    fn has_pushed(&self, before: &Self) -> bool {
        let rolls = |enemy: &Self| enemy.boulder.as_ref().is_some_and(|log| !log.waits());
        self.kind == Kind::Beaver && rolls(self) && !rolls(before)
    }

    /// Une graine, ou un laser, vient de partir.
    fn has_shot(&self, before: &Self) -> bool {
        let age = |enemy: &Self| enemy.seed.map_or(f32::MAX, |seed| seed.age);
        age(self) < age(before)
    }

    /// Ce qu'il vient de tenter contre le heros, compare a l'image d'avant (voir
    /// access/subtitles.rs). Meme ceux qui ne font pas de bruit.
    fn threat(&self, before: &Self) -> Option<What> {
        let lifts = self.boulder.is_some() && before.boulder.is_none();
        let lobs = (lifts && self.kind == Kind::Golem)
            || self.has_pushed(before)
            || (self.bomb.is_some() && before.bomb.is_none());
        if self.has_shot(before) || lobs {
            return Some(What::Shoots);
        }
        let hunts = matches!(
            self.kind,
            Kind::Charger
                | Kind::Snake
                | Kind::Stag
                | Kind::Shark
                | Kind::Bat
                | Kind::Rover
                | Kind::Golem
                | Kind::Bomber
                | Kind::Beaver
                | Kind::Snowball
        );
        if self.kind == Kind::Chameleon {
            let aims = self.ruse == Ruse::Aiming && before.ruse != Ruse::Aiming;
            return aims.then_some(What::Attacks(self.kind));
        }
        if self.kind == Kind::Mole {
            let digs = self.stirs() && !before.stirs();
            return digs.then_some(What::Attacks(self.kind));
        }
        if self.kind == Kind::Treant {
            return self.wakes(before).then_some(What::Attacks(self.kind));
        }
        // Pour eux tous, l'horloge ne tourne que pendant une attaque.
        let starts = before.clock <= 0.0 && self.clock > 0.0;
        (hunts && starts).then_some(What::Attacks(self.kind))
    }

    fn rush(&self) -> Rush {
        match self.kind {
            Kind::Snake => Rush {
                prowl: 32.0,
                sight: 3.4 * TILE,
                speed: 340.0,
                start: 0.5,
                end: 0.75,
                rest: 1.8,
            },
            Kind::Stag => Rush {
                prowl: 38.0,
                sight: 9.0 * TILE,
                speed: 290.0,
                start: 0.75,
                end: 2.2,
                rest: 3.6,
            },
            Kind::Shark => Rush {
                prowl: 60.0,
                sight: SHARK_SIGHT.x,
                speed: 270.0,
                start: 0.65,
                end: 1.5,
                rest: 2.5,
            },
            _ => Rush {
                prowl: PROWL_SPEED,
                sight: CHARGE_SIGHT,
                speed: CHARGE_SPEED,
                start: CHARGE_START,
                end: CHARGE_END,
                rest: CHARGE_REST,
            },
        }
    }

    fn swoop(&mut self, gap: Vec2, level: &Level, dt: f32) {
        if self.clock < 0.0 {
            self.clock = (self.clock + dt).min(0.0);
            return;
        }
        if self.clock == 0.0 {
            // Seulement s'il passe dessous.
            if gap.x.abs() < BAT_SIGHT && gap.y < -TILE && self.sees(gap, level) {
                self.clock = dt;
            }
            return;
        }
        let before = self.clock;
        self.clock += dt;
        if self.clock < BAT_WAKE {
            self.direction = if gap.x < 0.0 { -1.0 } else { 1.0 };
            return;
        }
        if before < BAT_WAKE {
            // Ensuite, elle ne corrige plus sa trajectoire.
            self.dive = Vec2::new(gap.x.clamp(-BAT_SIGHT, BAT_SIGHT), gap.y);
        }
        let part = (self.clock - BAT_WAKE) / BAT_DIVE;
        if part < 1.0 {
            let shift = Vec2::new(2.0 * part, 4.0 * part * (1.0 - part));
            let next = self.home + self.dive * shift;
            let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
            let blocked = corners.into_iter().any(|(x, y)| {
                let corner = next + Vec2::new(x, y) * (self.size() / 2.0 - 0.5);
                level.is_ground(corner)
            });
            if blocked {
                self.clock = BAT_WAKE + BAT_DIVE;
            } else {
                self.position = next;
            }
            self.from = self.position;
            return;
        }
        let part = (self.clock - BAT_WAKE - BAT_DIVE) / BAT_RETURN;
        self.position = self.from.lerp(self.home, part.min(1.0));
        if self.from.x != self.home.x {
            self.direction = (self.home.x - self.from.x).signum();
        }
        if part >= 1.0 {
            self.clock = -BAT_REST;
        }
    }

    /// Tout son corps est-il dans l'eau, a cette place ?
    fn floats(&self, place: Vec2, level: &Level) -> bool {
        let half = self.size() / 2.0 - 0.5;
        (-2..=2).all(|x| {
            [-1.0, 0.0, 1.0].into_iter().all(|y| {
                let point = place + Vec2::new(x as f32 / 2.0, y) * half;
                level.swims(point) && !level.is_ground(point)
            })
        })
    }

    fn stalk(&mut self, gap: Vec2, level: &Level, dt: f32) {
        let rush = self.rush();
        let toward = if gap.x < 0.0 { -1.0 } else { 1.0 };
        if self.clock <= 0.0 {
            self.clock = (self.clock + dt).min(0.0);
            let next = self.position + Vec2::X * self.direction * rush.prowl * dt;
            let far = (next.x - self.home.x) * self.direction > SHARK_ROUND;
            if !far && self.floats(next, level) {
                self.position = next;
            } else if self.floats(self.position, level) {
                self.direction = -self.direction;
            }
            // Seulement dans l'eau, et sans mur entre eux.
            let hero = self.position + gap;
            let sees = gap.x.abs() < rush.sight
                && gap.y.abs() < SHARK_SIGHT.y
                && level.swims(hero)
                && level.is_clear(self.position, hero);
            if self.clock == 0.0 && sees && self.floats(self.position, level) {
                self.direction = toward;
                self.from = self.position;
                self.clock = dt;
            }
            return;
        }
        let before = self.clock;
        self.clock += dt;
        if self.clock < rush.start {
            self.direction = toward;
        } else if self.clock < rush.end {
            if before < rush.start {
                // Ensuite, il ne corrige plus sa course. Jamais a la verticale.
                self.direction = toward;
                let long = gap.x.abs().max(TILE);
                let aim = Vec2::new(toward * long, gap.y.clamp(-long, long));
                self.dive = aim.normalize();
            }
            let next = self.position + self.dive * rush.speed * dt;
            if self.floats(next, level) {
                self.position = next;
            } else {
                self.clock = rush.end;
            }
        } else if self.clock > rush.rest {
            // Par le meme chemin : il est libre.
            let way = self.from - self.position;
            let step = SHARK_RETURN * dt;
            if way.length() <= step {
                self.position = self.from;
                self.clock = -SHARK_CALM;
            } else {
                self.position += way.normalize() * step;
                self.direction = way.x.signum();
            }
        }
    }

    /// De combien il penche : le requin regarde ou il fonce.
    fn tilt(&self) -> f32 {
        if self.kind == Kind::Shark && self.is_charging() {
            self.direction * self.dive.y.atan2(self.dive.x.abs())
        } else {
            0.0
        }
    }

    fn hunt(&mut self, gap: Vec2, level: &Level, dt: f32) {
        let rush = self.rush();
        if self.clock == 0.0 {
            self.walk(rush.prowl, level, dt);
            let toward = if gap.x < 0.0 { -1.0 } else { 1.0 };
            let near = gap.x.abs() < rush.sight && gap.y.abs() < 1.5 * TILE;
            // Au bord d'un trou, il ne fonce pas : il finirait par y tomber.
            let ready = near && self.grounded && self.ground_at(toward * TILE, level);
            if ready && self.sees(gap, level) {
                self.direction = toward;
                self.clock = dt;
            }
            return;
        }
        self.clock += dt;
        if self.is_charging() {
            let direction = self.direction;
            self.walk(rush.speed, level, dt);
            // Arrete par un mur ou un trou.
            if self.direction != direction {
                self.clock = rush.end;
            }
        } else {
            self.velocity.x = 0.0;
            self.fall(level, dt);
            if self.clock > rush.rest {
                self.clock = 0.0;
            }
        }
    }

    /// Ses images : la premiere, leur nombre et leur vitesse.
    fn rover_look(&self) -> (usize, usize, f32) {
        let (drive, aim, fire) = if self.hurt {
            (rover::HURT, rover::HURT_AIM, rover::HURT_FIRE)
        } else {
            (rover::ROLL, rover::AIM, rover::FIRE)
        };
        let mood = self.mood();
        if self.stun > 0.0 {
            (rover::STUNNED, 4, 12.0)
        } else if self.clock == 0.0 || self.clock > mood.aim + 2.0 * RECOIL {
            (drive, rover::ROLLS, mood.speed / 3.0)
        } else if self.clock < mood.aim {
            // Son canon se charge jusqu'au tir.
            let charge = (self.clock / mood.aim * rover::AIMS as f32) as usize;
            (aim + charge.min(rover::AIMS - 1), 1, 1.0)
        } else {
            (fire, 1, 1.0)
        }
    }

    fn golem_look(&self) -> (usize, usize, f32) {
        let first = if self.hurt { golem::HURT } else { 0 };
        let aim = self.mood().aim;
        let (image, frames, fps) = if self.stun > 0.0 {
            (golem::STUNNED, 2, 6.0)
        } else if self.clock == 0.0 || self.clock > aim + FOLLOW {
            (0, golem::STEPS, self.mood().speed / 4.0)
        } else if self.clock < 0.45 * aim {
            // Il se penche, puis la pierre sort du sol.
            (golem::GRAB + usize::from(self.clock > 0.2 * aim), 1, 1.0)
        } else if self.clock < aim {
            (golem::LIFT, 2, 16.0)
        } else {
            (golem::THROW + usize::from(self.clock > aim + 0.14), 1, 1.0)
        };
        (first + image, frames, fps)
    }

    fn bomber_look(&self) -> (usize, usize, f32) {
        let first = if self.hurt { bomber::HURT } else { 0 };
        let aim = self.mood().aim;
        let (image, frames, fps) = if self.stun > 0.0 {
            (bomber::STUNNED, 2, 6.0)
        } else if self.clock == 0.0 || self.clock > aim + FOLLOW {
            (0, bomber::STEPS, self.mood().speed / 5.0)
        } else if self.clock < aim {
            (bomber::LIFT, 2, 14.0)
        } else {
            (bomber::THROW + usize::from(self.clock > aim + 0.14), 1, 1.0)
        };
        (first + image, frames, fps)
    }

    pub fn is_charging(&self) -> bool {
        let rush = self.rush();
        (rush.start..rush.end).contains(&self.clock)
    }

    pub fn seed_area(&self) -> Option<(Vec2, Vec2)> {
        self.seed.map(|seed| (seed.position, SEED_SIZE))
    }

    pub fn contact(&self, hero: Vec2, hero_velocity: Vec2) -> Option<Contact> {
        self.meet(hero, (hero, PLAYER_SIZE), hero_velocity)
    }

    /// La meme chose quand son corps est plus grand (voir wolf.rs). Les
    /// graines, elles, visent toujours le renard.
    pub fn meet(&self, hero: Vec2, body: (Vec2, Vec2), hero_velocity: Vec2) -> Option<Contact> {
        if self.is_buried() {
            return None;
        }
        if self.kind == Kind::Treant {
            let trunk = self.hunts().then_some((self.position, self.size()));
            let roots = self.tree.sprouts.iter().filter_map(treant::Sprout::area);
            let caught = trunk.is_some_and(|(at, size)| overlaps(body.0, body.1, at, size))
                || roots
                    .into_iter()
                    .any(|(at, size)| overlaps(hero, PLAYER_SIZE, at, size));
            return caught.then_some(Contact::Grip);
        }
        if self.kind == Kind::Snowball {
            return self.rolls_over(body).then_some(Contact::Body);
        }
        if !self.is_held() && overlaps(body.0, body.1, self.position, self.size()) {
            let above = hero_velocity.y < 0.0 && hero.y > self.position.y + 8.0;
            let turtle = self.kind == Kind::Turtle;
            let ready = self.stun <= if turtle { 0.0 } else { STUN - UNTOUCHED };
            // Des piques, ou des bois ou des dents en avant.
            let fierce = matches!(self.kind, Kind::Stag | Kind::Shark);
            let armed = self.kind == Kind::Spiky || (fierce && self.is_charging());
            if above && ready && !armed {
                return Some(Contact::Stomp);
            } else if self.stun <= 0.0 {
                return Some(if self.shell == Shell::Still {
                    Contact::Kick
                } else if self.kind == Kind::Chameleon {
                    Contact::Catch
                } else {
                    Contact::Body
                });
            }
        }
        let touches = |(center, size)| overlaps(hero, PLAYER_SIZE, center, size);
        let licks = |(_, tip)| touches((tip, TONGUE_TIP));
        if self.tongue().is_some_and(licks) {
            return Some(Contact::Tongue);
        }
        if self.seed_area().is_some_and(touches) {
            return Some(Contact::Seed);
        }
        if self.bomb.as_ref().is_some_and(|bomb| bomb.hurts(hero)) {
            return Some(Contact::Blast);
        }
        let stone = self.boulder.as_ref()?.area()?;
        touches(stone).then_some(Contact::Boulder)
    }
}

/// Ennemi ecrase : reste visible un court instant.
#[derive(Component)]
pub struct Dying(Timer);

/// Une image de foes.png, a sa taille en jeu : elle depasse de sa case.
fn foe_sprite(art: &Art, image: usize) -> Sprite {
    Sprite {
        custom_size: Some(FOE_IMAGE),
        ..art.foes.sprite(image)
    }
}

/// La graine crachee, enfant de sa plante.
#[derive(Component)]
pub struct SeedSprite;

pub fn spawn_enemy(commands: &mut Commands, art: &Art, enemy: &Enemy, theme: Theme) {
    let first = enemy.kind.first_image(theme);
    let is_rover = enemy.kind == Kind::Rover;
    let (body, seed, anchor) = if is_rover {
        let image = |index| Sprite {
            custom_size: Some(ROVER_IMAGE),
            ..art.rover.sprite(index)
        };
        let anchor = ROVER_SIZE.y / 2.0 / ROVER_IMAGE.y - 0.5;
        (image(first), image(rover::LASER), anchor)
    } else if matches!(enemy.kind, Kind::Shark | Kind::Snowball) {
        let image = enemy.kind.sprite(art, theme);
        (image.clone(), image, 0.0)
    } else if enemy.kind.night_row().is_some() {
        let image = |index| Sprite {
            custom_size: Some(NIGHT_IMAGE),
            ..art.night.sprite(index)
        };
        // Elle vole : son image est centree sur elle.
        let anchor = if enemy.kind == Kind::Bat {
            0.0
        } else {
            enemy.size().y / 2.0 / NIGHT_IMAGE.y - 0.5
        };
        (image(first), image(first), anchor)
    } else {
        let body = enemy.kind.sprite(art, theme);
        // Les pieds en bas de son image.
        let height = body.custom_size.map_or(TILE, |size| size.y);
        let anchor = enemy.size().y / 2.0 / height - 0.5;
        let mut body = body;
        // Au debut, on ne voit que sa motte.
        if let Some(atlas) = &mut body.texture_atlas {
            atlas.index = first;
        }
        (body, foe_sprite(art, foe::SEED), anchor)
    };
    let mut entity = commands.spawn((
        LevelEntity,
        enemy.clone(),
        Look {
            first,
            flat: if enemy.kind == Kind::Chameleon {
                chameleon::FLAT
            } else {
                first
                    + if is_rover {
                        rover::WRECK
                    } else if enemy.kind == Kind::Turtle {
                        turtle::FLAT
                    } else if enemy.kind == Kind::Golem {
                        golem::FLAT
                    } else if enemy.kind == Kind::Bomber {
                        bomber::FLAT
                    } else if enemy.kind == Kind::Snowball {
                        snowball::FLAT
                    } else if enemy.kind == Kind::Treant {
                        0 // rien ne le bat
                    } else if enemy.kind == Kind::Beaver {
                        beaver::FLAT
                    } else if enemy.kind == Kind::Mole {
                        mole::FLAT
                    } else if enemy.kind == Kind::Shark || enemy.kind.night_row().is_some() {
                        night::FLAT
                    } else {
                        foe::FLAT
                    }
            },
            charge: enemy.kind.charge_image(theme),
            remains: Remains::of(enemy.kind, theme),
            masked: (enemy.kind == Kind::Chameleon)
                .then(|| (first + chameleon::LOOKS - 1, Remains::of_camouflage(theme))),
        },
        body,
        Dirt::settled(enemy, theme),
        Anchor(Vec2::new(0.0, anchor)),
        Animated {
            first,
            frames: 4,
            fps: 8.0,
        },
        Transform::from_translation(enemy.position.extend(2.0)),
    ));
    if enemy.kind.night_row().is_some() {
        let place = Anchor(Vec2::new(0.0, anchor));
        entity.with_child((eyes(art, first, NIGHT_IMAGE, 2.0), place));
    }
    if is_rover || enemy.kind == Kind::Spitter {
        entity.with_child((SeedSprite, seed, Visibility::Hidden));
    }
}

/// Les numeros de ses images.
#[derive(Component)]
pub struct Look {
    first: usize,
    /// Ecrase.
    flat: usize,
    charge: Option<usize>,
    remains: Remains,
    /// Cameleon camoufle : ecrase, et ses morceaux, aux couleurs du monde.
    masked: Option<(usize, Remains)>,
}

impl Look {
    /// Ecrase, et ses morceaux : de la couleur qu'il a sur cette image.
    fn dead(&self, image: usize) -> (usize, &Remains) {
        match &self.masked {
            Some((flat, remains)) if image >= chameleon::HIDDEN => (*flat, remains),
            _ => (self.flat, &self.remains),
        }
    }
}

#[cfg(test)]
impl Look {
    pub fn plain() -> Self {
        Self {
            first: 0,
            flat: 0,
            charge: None,
            remains: Remains::of(Kind::Walker, Theme::Meadow),
            masked: None,
        }
    }
}

/// Remplace l'ennemi par son image ecrasee, qui part bientot en fumee. Ses
/// morceaux volent.
/// Il est tombe : les soucoupes et les tortues, qu'il faut parfois pour passer,
/// reviennent a leur place. Les flammes aussi : un trou peut demander un dash.
pub fn revive(
    mut commands: Commands,
    art: Res<Art>,
    mut level: ResMut<Level>,
    alive: Query<(Entity, &Enemy)>,
    items: Query<(&Item, &Transform)>,
    tanukis: Query<Entity, With<Tanuki>>,
    mut notices: MessageWriter<Notice>,
) {
    if !level.revive {
        return;
    }
    level.revive = false;
    for (entity, _) in alive.iter().filter(|(_, enemy)| enemy.kind.returns()) {
        commands.entity(entity).despawn();
    }
    for enemy in level.enemies.iter().filter(|enemy| enemy.kind.returns()) {
        spawn_enemy(&mut commands, &art, enemy, level.theme);
        notices.write(Notice::new(What::Returns));
    }
    // Le tanuki, lui, l'attend dans son oeuf.
    for tanuki in &tanukis {
        commands.entity(tanuki).despawn();
    }
    let back = |item: &Item| matches!(item, Item::Flame | Item::Egg);
    let flames = level.items.iter().filter(|(item, _)| back(item));
    for &(item, home) in flames.filter(|(_, home)| !level.is_dark(home.x)) {
        let near = |place: &Transform| place.translation.truncate().distance(home) < TILE;
        if !items
            .iter()
            .any(|(kind, place)| *kind == item && near(place))
        {
            spawn_item(&mut commands, &art, item, home);
        }
    }
}

pub fn squash(commands: &mut Commands, entity: Entity, look: &Look, sprite: &mut Sprite) {
    let image = sprite.texture_atlas.as_ref().map_or(0, |atlas| atlas.index);
    let (flat, remains) = look.dead(image);
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = flat;
    }
    sprite.color = Color::WHITE;
    remains.scatter_from(commands, entity);
    commands
        .entity(entity)
        .remove::<(Enemy, Animated)>()
        .despawn_related::<Children>()
        .insert(Dying(Timer::from_seconds(0.4, TimerMode::Once)));
}

/// Casser une brique ou ouvrir un bloc "?" bat les ennemis poses dessus : ils basculent dans le vide.
pub fn knock_off(
    mut commands: Commands,
    mut knocked: MessageReader<Knocked>,
    mut enemies: Query<(Entity, &Enemy, &Look, &mut Sprite)>,
    mut sfx: MessageWriter<Sfx>,
    mut feats: MessageWriter<Feat>,
) {
    let cells: Vec<_> = knocked.read().map(|block| block.0).collect();
    for (entity, enemy, look, mut sprite) in &mut enemies {
        let Some(cell) = cells.iter().find(|&&cell| enemy.stands_on(cell)) else {
            continue;
        };
        let image = sprite.texture_atlas.as_ref().map_or(0, |atlas| atlas.index);
        // Le cameleon garde son image, et donc sa couleur.
        if let Some(atlas) = &mut sprite.texture_atlas
            && look.masked.is_none()
        {
            atlas.index = look.first;
        }
        sprite.paint(Color::WHITE);
        look.dead(image).1.scatter_from(&mut commands, entity);
        let side = (enemy.position.x - (cell.x as f32 + 0.5) * TILE).signum();
        commands
            .entity(entity)
            .remove::<(Enemy, Animated)>()
            .despawn_related::<Children>()
            .insert(Debris {
                velocity: Vec2::new(side * 70.0, 330.0),
                gravity: GRAVITY,
                spin: 6.0,
                life: 0.9,
                age: 0.0,
            });
        sfx.write(Sfx::Stomp);
        feats.write(Feat::Enemy);
        feats.write_batch(enemy.is_rover().then_some(Feat::Rover));
    }
}

pub fn enemy_movement(
    time: Res<Time>,
    game: Res<Game>,
    level: Res<Level>,
    player: Single<&Transform, (With<Player>, Without<Enemy>)>,
    mut enemies: Query<(&mut Enemy, &mut Transform)>,
    mut sfx: MessageWriter<Heard>,
    mut notices: MessageWriter<Notice>,
) {
    if game.status != Status::Playing {
        return;
    }
    let hero = player.translation.truncate();
    for (mut enemy, mut transform) in &mut enemies {
        let before = enemy.clone();
        enemy.act(hero, &level, step(&time));
        let noise = enemy.noise(&before);
        sfx.write_batch(noise.map(|noise| Heard(noise, enemy.position)));
        let threat = enemy.threat(&before);
        notices.write_batch(threat.map(|what| Notice::at(what, enemy.position)));
        transform.translation.x = enemy.position.x + enemy.shiver();
        transform.translation.y = enemy.position.y;
        transform.rotation = Quat::from_rotation_z(enemy.tilt());
        // Le dormeur respire, les pattes au sol.
        let height = enemy.stance.map_or(1.0, |stance| stance.height);
        transform.scale.y = height;
        transform.translation.y -= (1.0 - height) * enemy.size().y / 2.0;
    }
}

/// Le sens, la couleur et le rythme annoncent ce qu'il va faire.
pub fn enemy_look(
    mut enemies: Query<(&Enemy, &Look, &mut Sprite, &mut Animated)>,
    mut seeds: Query<(&ChildOf, &mut Transform, &mut Visibility), With<SeedSprite>>,
) {
    for (enemy, look, mut sprite, mut animation) in &mut enemies {
        let still = |image: usize| (look.first + image, 1, 1.0);
        // Au repos, il respire et cligne des yeux.
        let breathe = |fps: f32| (look.first + foe::REST, 4, fps);
        let ready = |fps: f32| (look.first + foe::READY, 2, fps);
        let walk = |fps: f32| (look.first, foe::MOVES, fps);
        // Les animaux de la nuit ont leurs propres images.
        let prowl = |fps: f32| (look.first, night::MOVES, fps);
        let alert = (look.first + night::READY, 2, 8.0);
        let mut color = Color::WHITE;
        let stuck = enemy.is_afraid() && enemy.clock == 0.0 && !enemy.backs;
        let (first, frames, fps) = match enemy.kind {
            _ if enemy.naps() => still(foe::DOZE),
            _ if enemy
                .stance
                .is_some_and(|stance| stance.pose == Pose::Shouts) =>
            {
                ready(14.0)
            }
            // Il attend l'autre, ou le rejoint.
            Kind::Walker | Kind::Spiky | Kind::Charger if let Some(stance) = enemy.stance => {
                if stance.walk == 0.0 {
                    breathe(5.0)
                } else {
                    walk(8.0)
                }
            }
            // Il tremble sur place.
            Kind::Turtle | Kind::Bomber if stuck => still(0),
            Kind::Mole if stuck => (mole::WAIT, 2, 12.0),
            Kind::Snake | Kind::Stag if stuck => alert,
            Kind::Walker | Kind::Spiky | Kind::Spitter | Kind::Charger if stuck => breathe(12.0),
            Kind::Walker | Kind::Spiky => walk(12.0),
            Kind::Hopper if !enemy.grounded => still(if enemy.velocity.y > 0.0 {
                foe::RISE
            } else {
                foe::FALL
            }),
            // Il se tasse avant de sauter.
            Kind::Hopper if enemy.clock > HOP_REST - 0.22 => ready(14.0),
            Kind::Hopper => breathe(4.0),
            Kind::Spitter if enemy.clock > SPIT_EVERY - SPIT_WARNING => ready(10.0),
            // Le contrecoup, quand la graine part.
            Kind::Spitter if enemy.seed.is_some_and(|seed| seed.age < 0.1) => still(foe::RISE),
            Kind::Spitter if enemy.seed.is_some_and(|seed| seed.age < 0.2) => still(foe::FALL),
            Kind::Spitter => breathe(3.0),
            Kind::Charger if enemy.clock > 0.0 && enemy.clock < CHARGE_END => {
                color = Color::srgb(1.0, 0.45, 0.45);
                match look.charge {
                    // Reconnaissable a sa pose : pas besoin de rouge.
                    Some(image) if enemy.is_charging() => {
                        color = Color::WHITE;
                        (image, 2, 10.0)
                    }
                    // Il gratte le sol, puis fonce.
                    _ if enemy.is_charging() => walk(36.0),
                    _ => ready(14.0),
                }
            }
            // Essouffle apres sa charge.
            Kind::Charger if enemy.clock > 0.0 => breathe(12.0),
            Kind::Charger => walk(12.0),
            Kind::Flyer => walk(20.0),
            Kind::Rover => enemy.rover_look(),
            Kind::Golem => enemy.golem_look(),
            Kind::Bomber => enemy.bomber_look(),
            Kind::Beaver => enemy.beaver_look(),
            Kind::Snowball => enemy.snowball_look(),
            Kind::Treant => enemy.tree.look(),
            Kind::Mole => enemy.mole_look(),
            Kind::Chameleon => enemy.chameleon_look(look.first),
            Kind::Turtle => match enemy.shell {
                Shell::Out => (look.first, turtle::STEPS, 8.0),
                // Ses pattes ressortent : elle va se reveiller.
                Shell::Still if enemy.clock > SHELL_NAP - SHELL_WAKE => {
                    let shell = if enemy.dents > 0 {
                        turtle::CRACKED
                    } else {
                        turtle::SHELL
                    };
                    (look.first + shell, 2, 10.0)
                }
                Shell::Still | Shell::Held if enemy.dents > 0 => still(turtle::CRACKED),
                Shell::Still | Shell::Held => still(turtle::SHELL),
                Shell::Spinning if enemy.dents > 0 => {
                    (look.first + turtle::CRACKED_SPIN, turtle::SPINS, 24.0)
                }
                Shell::Spinning => (look.first + turtle::SPIN, turtle::SPINS, 24.0),
            },
            Kind::Bat if enemy.clock <= 0.0 => (look.first + night::REST, 4, 2.5),
            Kind::Bat if enemy.clock < BAT_WAKE => alert,
            Kind::Bat if enemy.clock < BAT_WAKE + BAT_DIVE / 2.0 => {
                (look.first + night::ATTACK, 4, 24.0)
            }
            Kind::Bat => prowl(28.0),
            // Il rentre chez lui.
            Kind::Shark if enemy.clock > enemy.rush().rest => prowl(12.0),
            Kind::Snake | Kind::Stag | Kind::Shark if enemy.clock > 0.0 => {
                let rush = enemy.rush();
                if enemy.clock < rush.start {
                    alert
                } else if enemy.clock < rush.end {
                    (look.first + night::ATTACK, 4, 16.0)
                } else {
                    (look.first + night::REST, 4, 5.0)
                }
            }
            Kind::Snake | Kind::Stag | Kind::Shark => prowl(12.0),
        };
        (animation.first, animation.frames, animation.fps) = (first, frames, fps);
        sprite.paint(color);
        // Dessines tournes vers la gauche.
        sprite.flip(enemy.direction > 0.0);
    }
    for (plant, mut transform, mut visibility) in &mut seeds {
        let Ok((enemy, ..)) = enemies.get(plant.parent()) else {
            continue;
        };
        visibility.set_if_neq(if enemy.seed.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(seed) = enemy.seed {
            transform.translation = (seed.position - enemy.position).extend(0.5);
        }
    }
}

pub fn remove_dying(
    mut commands: Commands,
    time: Res<Time>,
    mut dying: Query<(Entity, &mut Dying, &Transform)>,
) {
    for (entity, mut timer, transform) in &mut dying {
        if timer.0.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
            let place = transform.translation.truncate();
            cloud(&mut commands, place - Vec2::Y * 4.0, Color::WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    const DT: f32 = 1.0 / 60.0;

    /// Ecrase, il garde la couleur qu'il avait : camoufle dans ce monde, ou vert.
    #[test]
    fn a_dead_chameleon_keeps_its_color() {
        let themes = Theme::DIMENSIONS.map(|(theme, _)| theme);
        for theme in [Theme::Meadow, Theme::Cave].into_iter().chain(themes) {
            let first = Kind::Chameleon.first_image(theme);
            let flat = first + chameleon::LOOKS - 1;
            let look = Look {
                first,
                flat: chameleon::FLAT,
                masked: Some((flat, Remains::of_camouflage(theme))),
                ..Look::plain()
            };
            assert!(flat < chameleon::COUNT);
            assert!((first..flat).all(|image| look.dead(image).0 == flat));
            assert!((0..chameleon::HIDDEN).all(|image| look.dead(image).0 == chameleon::FLAT));
        }
    }

    /// Dans tous les niveaux : rien ne vole dans un mur, et rien ne tombe
    /// dans un trou, que le heros soit a gauche ou a droite.
    /// Sinon, apres une chute, on ne pourrait plus traverser le vide.
    #[test]
    fn flyers_come_back_with_the_hero() {
        let back = |symbol| Kind::from_symbol(symbol).unwrap().returns();
        assert!(back('V') && back('-') && !back('E') && !back('H'));
    }

    #[test]
    fn enemies_stay_in_place() {
        let levels = Levels::load();
        for (number, name) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            for start in &level.enemies {
                for side in [-5.0, 5.0] {
                    let mut enemy = start.clone();
                    for _ in 0..60 * 30 {
                        let hero = enemy.position + Vec2::X * side * TILE;
                        enemy.act(hero, &level, DT);
                        let column = (start.home.x / TILE) as i32 + 1;
                        let what = format!("{name}, colonne {column} : {:?}", start.kind);
                        let bottom = TILE.min(start.home.y - TILE);
                        assert!(enemy.position.y > bottom, "{what} tombe");
                        if enemy.kind.flies() {
                            let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
                            for (x, y) in corners {
                                let corner =
                                    enemy.position + Vec2::new(x, y) * (enemy.size() / 2.0 - 0.1);
                                let cell = (corner / TILE).floor().as_ivec2();
                                assert!(!level.is_solid(cell), "{what} vole dans un mur");
                            }
                        }
                    }
                }
            }
        }
    }

    /// Un nouveau monde ou un nouvel ennemi : relancer generate_foes.py.
    #[test]
    fn every_world_has_its_animals() {
        assert_eq!((Kind::Flyer as usize + 1) * foe::FRAMES, foe::COLUMNS);
        let png = include_bytes!("../assets/foes.png");
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        let wanted = [foe::COLUMNS, foe::ROWS].map(|cells| (foe::SIDE + 2) * cells as u32);
        assert_eq!([side(16), side(20)], wanted);
    }

    #[test]
    fn a_knocked_block_beats_what_stands_on_it() {
        let cell = IVec2::new(4, 2);
        let on = |kind, x: f32, lift: f32| {
            let mut enemy = Enemy::new(kind, Vec2::ZERO);
            enemy.position = Vec2::new(x * TILE, 3.0 * TILE + enemy.size().y / 2.0 + lift);
            enemy.stands_on(cell)
        };
        // Au milieu, ou avec une seule patte dessus.
        assert!(on(Kind::Walker, 4.5, 0.0) && on(Kind::Spiky, 5.3, 0.0));
        assert!(on(Kind::Rover, 5.5, 0.0));
        // A cote, en plein saut, ou en vol.
        assert!(!on(Kind::Walker, 6.0, 0.0) && !on(Kind::Hopper, 4.5, 20.0));
        assert!(!on(Kind::Flyer, 4.5, 0.0));
    }

    /// Le rover vise, tire vers le heros, et ne cede qu'au deuxieme saut.
    #[test]
    fn the_rover_shoots_and_takes_two_stomps() {
        let level = Level::new(Levels::load().get(9).unwrap());
        let rovers = level
            .enemies
            .iter()
            .filter(|enemy| enemy.kind == Kind::Rover);
        assert_eq!(rovers.clone().count(), 3);
        for start in rovers {
            for side in [-1.0, 1.0] {
                let mut enemy = start.clone();
                let mut heard = Vec::new();
                let mut told = Vec::new();
                let mut aimed = None;
                for _ in 0..100 {
                    let before = enemy.clone();
                    enemy.act(start.home + Vec2::X * side * 6.0 * TILE, &level, DT);
                    // Un mur proche arrete vite le tir : on retient son sens.
                    aimed = enemy.seed.map(|seed| seed.direction).or(aimed);
                    heard.extend(enemy.noise(&before));
                    told.extend(enemy.threat(&before));
                }
                assert_eq!(heard, [Sfx::Beep, Sfx::Laser]);
                // Les sous-titres disent la meme chose.
                assert!(told == [What::Attacks(Kind::Rover), What::Shoots]);
                assert_eq!(aimed, Some(side));

                enemy.seed = None;
                let above = enemy.position + Vec2::Y * 20.0;
                let contact = |enemy: &Enemy| enemy.contact(above, -200.0 * Vec2::Y);
                assert_eq!(contact(&enemy), Some(Contact::Stomp));
                assert!(!enemy.take_stomp(above));
                assert_eq!(contact(&enemy), None);
                // Il retombe dessus : son deuxieme saut compte.
                for _ in 0..20 {
                    enemy.act(enemy.position + 900.0 * Vec2::Y, &level, DT);
                }
                assert_eq!(contact(&enemy), Some(Contact::Stomp));
                // Sonne, il ne blesse pas ; ensuite, si.
                let touch = |enemy: &Enemy| enemy.contact(enemy.position, Vec2::ZERO);
                assert_eq!(touch(&enemy), None);
                for _ in 0..60 {
                    enemy.act(enemy.position + 900.0 * Vec2::Y, &level, DT);
                }
                assert_eq!(touch(&enemy), Some(Contact::Body));
                assert!(enemy.take_stomp(above));
            }
        }
    }

    /// Personne n'attaque a travers un mur ; sans lui, tous le font.
    #[test]
    fn walls_hide_the_hero() {
        for symbol in ['K', 'k', 'p', 'j', 'N', '`', 'g'] {
            for walled in [false, true] {
                let mut file = crate::level::LevelFile::blank("Essai".into());
                // La chauve-souris pend au plafond, les autres sont au sol.
                let bat = symbol == 'g';
                let home = IVec2::new(30, if bat { 7 } else { 2 });
                file.paint(home, symbol).unwrap();
                if bat {
                    file.paint(home + IVec2::Y, '#').unwrap();
                }
                for y in 2..=7 {
                    if walled {
                        file.paint(IVec2::new(28, y), '#').unwrap();
                    }
                }
                let level = Level::new(&file);
                let mut enemy = level.enemies[0].clone();
                let hero = Vec2::new(27.4, 2.5) * TILE;
                let mut attacks = false;
                for _ in 0..240 {
                    enemy.act(hero, &level, DT);
                    attacks |= enemy.clock > 0.0 || enemy.seed.is_some();
                }
                assert_eq!(attacks, !walled, "{symbol} {walled}");
            }
        }
    }

    /// Un golem perche lance sa pierre sur celui qui est au pied de la falaise.
    #[test]
    fn a_golem_guards_its_ledge() {
        let mut file = crate::level::LevelFile::blank("Essai".into());
        for x in 26..36 {
            for y in 2..5 {
                file.paint(IVec2::new(x, y), '#').unwrap();
            }
        }
        file.paint(IVec2::new(31, 5), '`').unwrap();
        let level = Level::new(&file);
        let mut golem = level.enemies[0].clone();
        let hero = Vec2::new(24.5, 2.5) * TILE;
        assert!(!golem.sees(hero - golem.position, &level));
        (0..150).for_each(|_| golem.act(hero, &level, DT));
        assert!(golem.boulder.is_some());
    }

    /// Un sol de 60 cases, avec une tortue colonne 20, et ce qu'on y ajoute.
    fn turtle_level(more: &[(IVec2, char)]) -> (Level, Enemy) {
        let mut file = crate::level::LevelFile::blank("Essai".into());
        file.paint(IVec2::new(20, 2), '-').unwrap();
        for &(cell, symbol) in more {
            file.paint(cell, symbol).unwrap();
        }
        let level = Level::new(&file);
        let turtle = level.enemies[0].clone();
        (level, turtle)
    }

    /// Un saut l'arrete, un coup de patte la lance, un autre saut l'arrete.
    #[test]
    fn a_turtle_becomes_a_shell_to_kick() {
        let (level, mut turtle) = turtle_level(&[]);
        let far = |turtle: &Enemy| turtle.position - 5.0 * TILE * Vec2::X;
        let wait = |turtle: &mut Enemy, frames: u32| {
            (0..frames).for_each(|_| turtle.act(far(turtle), &level, DT));
        };
        let above = |turtle: &Enemy| turtle.position + 20.0 * Vec2::Y;
        let stomp = |turtle: &Enemy| turtle.contact(above(turtle), -200.0 * Vec2::Y);
        let touch = |turtle: &Enemy| turtle.contact(turtle.position - 20.0 * Vec2::X, Vec2::ZERO);
        wait(&mut turtle, 30);
        assert_eq!(touch(&turtle), Some(Contact::Body));
        assert_eq!(stomp(&turtle), Some(Contact::Stomp));
        assert!(!turtle.take_stomp(above(&turtle)));
        // Il ne la lance pas en rebondissant.
        assert_eq!(touch(&turtle), None);
        wait(&mut turtle, 30);
        let place = turtle.position;
        assert_eq!(touch(&turtle), Some(Contact::Kick));
        turtle.kick(place - 20.0 * Vec2::X);
        assert_eq!(touch(&turtle), None);
        wait(&mut turtle, 60);
        let run = turtle.position.x - place.x;
        assert!((run - SHELL_SPEED).abs() < 2.0, "{run}");
        assert_eq!(touch(&turtle), Some(Contact::Body));
        assert!(!turtle.take_stomp(above(&turtle)) && !turtle.is_spinning());
        // Oubliee, elle ressort.
        wait(&mut turtle, 60 * 5);
        assert_eq!(touch(&turtle), Some(Contact::Kick));
        wait(&mut turtle, 60 * 2);
        assert_eq!(touch(&turtle), Some(Contact::Body));
    }

    /// Contre un mur, elle repart, et designe les briques a casser.
    #[test]
    fn a_shell_can_be_carried_then_thrown() {
        let (level, mut shell) = turtle_level(&[]);
        let hero = shell.position - 20.0 * Vec2::X;
        shell.take_stomp(hero);
        assert!(shell.is_still());
        shell.pick_up();
        let place = shell.position + 40.0 * Vec2::Y;
        shell.position = place;
        // Dans ses pattes, elle ne tombe pas, ne se reveille pas, ne le gene pas.
        (0..60 * 10).for_each(|_| shell.act(hero, &level, DT));
        assert!(shell.is_held() && shell.position == place);
        assert_eq!(shell.contact(place, -200.0 * Vec2::Y), None);
        shell.throw(-1.0);
        (0..60).for_each(|_| shell.act(hero, &level, DT));
        assert!(shell.is_spinning() && shell.position.y < place.y);
        assert!((place.x - shell.position.x - SHELL_SPEED).abs() < 2.0);
        // Lachee, elle redevient une carapace arretee.
        shell.pick_up();
        shell.drop_shell();
        assert!(shell.is_still());
    }

    #[test]
    fn a_shell_bounces_and_finds_the_bricks() {
        let wall = IVec2::new(26, 2);
        for rate in [30.0, 60.0, 240.0] {
            let (level, mut shell) = turtle_level(&[(wall, 'B')]);
            let hero = shell.position - 3.0 * TILE * Vec2::X;
            shell.kick(hero);
            let mut bumps = Vec::new();
            for _ in 0..(rate * 0.8) as u32 {
                shell.act(hero, &level, 1.0 / rate);
                bumps.extend(shell.bumped());
            }
            assert_eq!(bumps, [[wall]], "{rate} Hz");
            assert!(shell.position.x < wall.x as f32 * TILE - TILE);
            assert!(!shell.is_lost(hero));
            assert!(shell.is_lost(hero - 700.0 * Vec2::X));
        }
    }

    /// Elle dort, plonge a travers la place du heros, puis rentre chez elle.
    #[test]
    fn the_bat_dives_then_goes_home() {
        let level = Level::new(Levels::load().get(6).unwrap());
        let bats = level.enemies.iter().filter(|enemy| enemy.kind == Kind::Bat);
        assert!(bats.clone().count() >= 3);
        for start in bats {
            let mut enemy = start.clone();
            let far = start.home - Vec2::new(6.0, 6.0) * TILE;
            (0..60).for_each(|_| enemy.act(far, &level, DT));
            assert_eq!(enemy.position, start.home);
            // Le sol est sept cases plus bas que son plafond.
            let hero = start.home - Vec2::new(1.5, 5.5) * TILE;
            let mut closest = f32::MAX;
            enemy.act(hero, &level, DT);
            for _ in 0..240 {
                enemy.act(hero, &level, DT);
                closest = closest.min(enemy.position.distance(hero));
            }
            assert!(closest < 0.5 * TILE, "{closest}");
            (0..240).for_each(|_| enemy.act(far, &level, DT));
            assert_eq!(enemy.position, start.home);
        }
    }

    /// Ses bois le protegent seulement pendant sa charge.
    #[test]
    fn the_stag_is_safe_only_while_it_charges() {
        let level = Level::new(Levels::load().get(6).unwrap());
        let mut stags = level
            .enemies
            .iter()
            .filter(|enemy| enemy.kind == Kind::Stag);
        let mut stag = stags.next().unwrap().clone();
        let contact = |stag: &Enemy| {
            let above = stag.position + 24.0 * Vec2::Y;
            stag.contact(above, -200.0 * Vec2::Y)
        };
        let hero = stag.position - 7.0 * TILE * Vec2::X;
        let mut seen = Vec::new();
        for _ in 0..240 {
            stag.act(hero, &level, DT);
            seen.push((stag.is_charging(), contact(&stag)));
        }
        assert!(seen.iter().any(|(charging, _)| *charging));
        for (charging, contact) in seen {
            let wanted = if charging {
                Contact::Body
            } else {
                Contact::Stomp
            };
            assert_eq!(contact, Some(wanted));
        }
    }

    /// Il previent, fonce, puis revient ; il ne quitte jamais l'eau, et ne voit
    /// pas un heros au sec.
    #[test]
    fn the_shark_charges_and_never_leaves_the_water() {
        let levels = Levels::load();
        for (number, least) in [(11, 5), (14, 3)] {
            let level = Level::new(levels.get(number).unwrap());
            let sharks = level.enemies.iter().filter(|e| e.kind == Kind::Shark);
            assert!(sharks.clone().count() >= least);
            for start in sharks {
                assert!(start.floats(start.home, &level), "{number} {}", start.home);
                for (x, y) in [(-5.0, 0.0), (5.0, 1.0), (-4.0, -1.5), (1.0, 3.0)] {
                    let mut shark = start.clone();
                    let hero = start.home + Vec2::new(x, y) * TILE;
                    let (mut warned, mut charged) = (0, 0);
                    for _ in 0..60 * 12 {
                        shark.act(hero, &level, DT);
                        assert!(shark.floats(shark.position, &level));
                        let above = shark.position + 14.0 * Vec2::Y;
                        let contact = shark.contact(above, -200.0 * Vec2::Y);
                        let wanted = if shark.is_charging() {
                            charged += 1;
                            Contact::Body
                        } else {
                            warned += usize::from(charged == 0 && shark.clock > 0.0);
                            Contact::Stomp
                        };
                        assert_eq!(contact, Some(wanted));
                    }
                    let seen = level.swims(hero) && !level.is_ground(hero);
                    assert!(charged == 0 || warned >= 38, "{warned}");
                    assert!(charged > 0 || !seen || y != 0.0, "{number} {}", start.home);
                }
                // Au sec, au-dessus de la mer.
                if number == 14 {
                    let mut shark = start.clone();
                    let hero = Vec2::new(start.home.x, 2.5 * TILE);
                    (0..300).for_each(|_| shark.act(hero, &level, DT));
                    assert!(shark.clock <= 0.0);
                }
            }
        }
    }

    #[test]
    fn spiky_ones_cannot_be_stomped() {
        let falling = Vec2::new(0.0, -200.0);
        let above = Vec2::new(0.0, 20.0);
        let contact = |kind| Enemy::new(kind, Vec2::ZERO).contact(above, falling);
        assert_eq!(contact(Kind::Charger), Some(Contact::Stomp));
        assert_eq!(contact(Kind::Spiky), Some(Contact::Body));
    }
}
