//! Tout ce que disent Kitsu et les ennemis. Court : une bulle se lit en
//! courant. Voir `every_line_is_short`.

use crate::{enemy::Kind, level::Theme};

/// En francais, puis en anglais.
pub type Words = (&'static str, &'static str);

/// La forme de la bulle, dans l'ordre de talk.png.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tone {
    /// Kitsu parle.
    Fox,
    /// Un ennemi parle.
    Foe,
    Shout,
    /// Un murmure, ou un reve.
    Whisper,
    /// Une replique rare.
    Gold,
    /// Un ami parle (voir snail.rs).
    Friend,
}

pub struct Line {
    pub words: Words,
    /// `None` : la bulle ordinaire de celui qui parle.
    pub tone: Option<Tone>,
    /// Ce que l'autre repond, s'il est encore la.
    pub reply: Option<Words>,
}

const fn say(french: &'static str, english: &'static str) -> Line {
    Line {
        words: (french, english),
        tone: None,
        reply: None,
    }
}

const fn shout(french: &'static str, english: &'static str) -> Line {
    Line {
        tone: Some(Tone::Shout),
        ..say(french, english)
    }
}

const fn hush(french: &'static str, english: &'static str) -> Line {
    Line {
        tone: Some(Tone::Whisper),
        ..say(french, english)
    }
}

/// Une question, et sa reponse.
const fn duo(words: Words, reply: Words) -> Line {
    Line {
        reply: Some(reply),
        ..say(words.0, words.1)
    }
}

/// Une famille : l'animal qu'on voit, quel que soit son monde.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Animal {
    Jelly,
    Salamander,
    Scorpion,
    Seal,
    Spider,
    Sheep,
    Mouse,
    Alien,
    Gummy,
    Crab,
    Rat,
    Skeleton,
    Hedgehog,
    Urchin,
    Frog,
    Hare,
    Jerboa,
    Cat,
    Chick,
    Plant,
    Beetle,
    Penguin,
    Boar,
    Bee,
    Bat,
    Owl,
    Drone,
    Saucer,
    Butterfly,
    Fish,
    Dragon,
    Parrot,
    Gull,
    Rover,
    Snake,
    Stag,
    Shark,
    Turtle,
    Golem,
    Badger,
    Mole,
    Chameleon,
    Beaver,
    Snowman,
    Treant,
}

impl Animal {
    /// Les memes que dans generate_foes.py.
    pub fn of(kind: Kind, theme: Theme) -> Self {
        match (kind, theme) {
            (Kind::Walker, Theme::Meadow) => Self::Jelly,
            (Kind::Walker, Theme::Cave) => Self::Salamander,
            (Kind::Walker, Theme::Desert) => Self::Scorpion,
            (Kind::Walker, Theme::Ice) => Self::Seal,
            (Kind::Walker, Theme::Haunted) => Self::Spider,
            (Kind::Walker, Theme::Clouds) => Self::Sheep,
            (Kind::Walker, Theme::Factory | Theme::Neon) => Self::Mouse,
            (Kind::Walker, Theme::Space) => Self::Alien,
            (Kind::Walker, Theme::Candy) => Self::Gummy,
            (Kind::Walker, Theme::Ocean | Theme::Island) => Self::Crab,
            (Kind::Walker, Theme::Castle) | (Kind::Charger, Theme::Pirate) => Self::Rat,
            (Kind::Walker, Theme::Pirate) => Self::Skeleton,
            (Kind::Spiky, Theme::Ocean | Theme::Island) => Self::Urchin,
            (Kind::Spiky, _) => Self::Hedgehog,
            (Kind::Hopper, Theme::Ice | Theme::Candy) => Self::Hare,
            (Kind::Hopper, Theme::Desert) => Self::Jerboa,
            (Kind::Hopper, Theme::Haunted | Theme::Pirate) => Self::Cat,
            (Kind::Hopper, Theme::Clouds) => Self::Chick,
            (Kind::Hopper, _) => Self::Frog,
            (Kind::Spitter, _) => Self::Plant,
            (Kind::Charger, Theme::Ice) => Self::Penguin,
            (Kind::Charger, Theme::Haunted | Theme::Castle | Theme::Island) => Self::Boar,
            (Kind::Charger, _) => Self::Beetle,
            (Kind::Flyer, Theme::Meadow | Theme::Desert | Theme::Clouds) => Self::Bee,
            (Kind::Flyer, Theme::Cave | Theme::Haunted) | (Kind::Bat, _) => Self::Bat,
            (Kind::Flyer, Theme::Ice) => Self::Owl,
            (Kind::Flyer, Theme::Factory | Theme::Neon) => Self::Drone,
            (Kind::Flyer, Theme::Space) => Self::Saucer,
            (Kind::Flyer, Theme::Candy) => Self::Butterfly,
            (Kind::Flyer, Theme::Ocean) => Self::Fish,
            (Kind::Flyer, Theme::Castle) => Self::Dragon,
            (Kind::Flyer, Theme::Island) => Self::Parrot,
            (Kind::Flyer, Theme::Pirate) => Self::Gull,
            (Kind::Rover, _) => Self::Rover,
            (Kind::Snake, _) => Self::Snake,
            (Kind::Stag, _) => Self::Stag,
            (Kind::Shark, _) => Self::Shark,
            (Kind::Turtle, _) => Self::Turtle,
            (Kind::Golem, _) => Self::Golem,
            (Kind::Bomber, _) => Self::Badger,
            (Kind::Mole, _) => Self::Mole,
            (Kind::Chameleon, _) => Self::Chameleon,
            (Kind::Beaver, _) => Self::Beaver,
            (Kind::Snowball, _) => Self::Snowman,
            (Kind::Treant, _) => Self::Treant,
        }
    }

    pub fn voice(self) -> &'static Voice {
        &VOICES[self as usize]
    }
}

pub struct Voice {
    #[cfg_attr(not(test), expect(dead_code))]
    pub animal: Animal,
    /// Kitsu, la toute premiere fois qu'il en voit un.
    pub meet: [Line; 1],
    /// L'animal, en voyant Kitsu.
    pub greet: [Line; 3],
}

const fn voice(animal: Animal, meet: Line, greet: [Line; 3]) -> Voice {
    Voice {
        animal,
        meet: [meet],
        greet,
    }
}

/// Dans l'ordre d'`Animal`.
pub const VOICES: [Voice; 45] = [
    voice(
        Animal::Jelly,
        duo(
            ("Oh ! Un dessert qui marche !", "Oh! A walking dessert!"),
            ("Pardon ?!", "Excuse me?!"),
        ),
        [
            say("Bloup.", "Bloop."),
            duo(
                ("Tu veux être mon ami ?", "Wanna be friends?"),
                ("Euh… tu me fonces dessus.", "Um… you're charging at me."),
            ),
            say(
                "Je tremble. C'est ma nature.",
                "I'm shaking. It's just how I am.",
            ),
        ],
    ),
    voice(
        Animal::Salamander,
        say("Tu as l'air… très chaud, toi.", "You look… very hot."),
        [
            say(
                "La lave est bonne aujourd'hui !",
                "The lava is lovely today!",
            ),
            say(
                "Attention, je viens de sortir du four.",
                "Careful, fresh out of the oven.",
            ),
            duo(
                ("Tu as une serviette ?", "Got a towel?"),
                ("Dans un volcan ?!", "In a volcano?!"),
            ),
        ],
    ),
    voice(
        Animal::Scorpion,
        say(
            "Une queue plus dangereuse que la mienne.",
            "A tail more dangerous than mine.",
        ),
        [
            say("Je pince, mais avec tendresse.", "I pinch, but tenderly."),
            duo(
                ("On compare nos queues ?", "Shall we compare tails?"),
                ("La mienne est plus douce.", "Mine's softer."),
            ),
            say("Sable devant, sable derrière…", "Sand ahead, sand behind…"),
        ],
    ),
    voice(
        Animal::Seal,
        say(
            "Il est tout rond ! Je craque.",
            "It's so round! I can't even.",
        ),
        [
            say("Ork ! Ork ! Ork !", "Ork! Ork! Ork!"),
            say("Tu n'aurais pas un poisson ?", "Got any fish?"),
            say(
                "Je ne suis pas gros, je suis isolé.",
                "I'm not fat, I'm insulated.",
            ),
        ],
    ),
    voice(
        Animal::Spider,
        say(
            "Huit pattes ?! C'est beaucoup trop.",
            "Eight legs?! That's way too many.",
        ),
        [
            duo(
                ("Je tricote. Tu veux une écharpe ?", "I knit. Want a scarf?"),
                ("J'en ai déjà une !", "I already have one!"),
            ),
            say(
                "Tu as marché dans mon salon.",
                "You walked through my living room.",
            ),
            hush("Approche… plus près…", "Come closer… closer…"),
        ],
    ),
    voice(
        Animal::Sheep,
        say(
            "Un mouton-nuage ! Ou un nuage-mouton ?",
            "A cloud-sheep! Or a sheep-cloud?",
        ),
        [
            say(
                "Bêêê… surtout ne me compte pas.",
                "Baaa… please don't count me.",
            ),
            say("Je suis lavable à trente degrés.", "I'm machine washable."),
            duo(
                ("Tu as sommeil ?", "Feeling sleepy?"),
                ("Maintenant que tu le dis…", "Now that you mention it…"),
            ),
        ],
    ),
    voice(
        Animal::Mouse,
        say("Une souris à piles !", "A battery-powered mouse!"),
        [
            say("Couic. Batterie faible.", "Squeak. Low battery."),
            say("Clic droit ? Clic gauche ?", "Left click? Right click?"),
            say(
                "Je travaille, moi, monsieur.",
                "Some of us are working, sir.",
            ),
        ],
    ),
    voice(
        Animal::Alien,
        duo(
            ("Bonjour ! Je viens en paix !", "Hello! I come in peace!"),
            ("C'est MA phrase !", "That's MY line!"),
        ),
        [
            duo(
                (
                    "Terrien ! Conduis-moi à ton chef.",
                    "Earthling! Take me to your leader.",
                ),
                ("C'est loin…", "It's far…"),
            ),
            say(
                "Tu as beaucoup de poils, Terrien.",
                "So much hair, Earthling.",
            ),
            say("Zblorg ! …Pardon. Bonjour.", "Zblorg! …Sorry. Hello."),
        ],
    ),
    voice(
        Animal::Gummy,
        say(
            "Ne pas le manger. Ne pas le manger.",
            "Don't eat it. Don't eat it.",
        ),
        [
            duo(
                ("Tu me regardes bizarrement.", "You're looking at me funny."),
                ("Pas du tout. Miam.", "Not at all. Yum."),
            ),
            say(
                "Je suis à la fraise. Oublie ça.",
                "I'm strawberry. Forget I said that.",
            ),
            say(
                "Zéro os, cent pour cent courage !",
                "No bones, all courage!",
            ),
        ],
    ),
    voice(
        Animal::Crab,
        say(
            "Il marche de travers. Comme moi le matin.",
            "It walks sideways. Like me at dawn.",
        ),
        [
            say(
                "Je peux aller tout droit. Je n'ai pas envie.",
                "I can walk straight. I don't want to.",
            ),
            say(
                "Clac clac ! Ça veut dire bonjour.",
                "Snip snap! That means hello.",
            ),
            duo(
                ("Tu me serres la pince ?", "Shake my claw?"),
                ("Non merci !", "No thanks!"),
            ),
        ],
    ),
    voice(
        Animal::Rat,
        say(
            "Il a l'air d'avoir des dettes.",
            "He looks like he owes money.",
        ),
        [
            say(
                "Ce fromage est à moi. Tout est à moi.",
                "That cheese is mine. It's all mine.",
            ),
            say("Je n'ai rien volé. Aujourd'hui.", "I stole nothing. Today."),
            duo(
                ("T'as pas une pièce ?", "Spare a coin?"),
                ("Je les ramasse moi-même !", "I collect my own!"),
            ),
        ],
    ),
    voice(
        Animal::Skeleton,
        say(
            "Il devrait vraiment manger quelque chose.",
            "He really should eat something.",
        ),
        [
            say("Je suis sur les os.", "I'm bone tired."),
            duo(
                ("Tu n'aurais pas vu mon bras ?", "Have you seen my arm?"),
                ("Il est… sur toi.", "It's… on you."),
            ),
            say(
                "J'ai ri si fort que j'ai perdu une côte.",
                "I laughed so hard I lost a rib.",
            ),
        ],
    ),
    voice(
        Animal::Hedgehog,
        say(
            "Celui-là, on ne lui saute pas dessus.",
            "That one's not for jumping on.",
        ),
        [
            duo(("Un câlin ?", "Hug?"), ("Je passe mon tour.", "I'll pass.")),
            say("Vas-y, saute. Pour voir.", "Go on, jump. I dare you."),
            say(
                "Personne ne s'assoit jamais à côté de moi.",
                "Nobody ever sits next to me.",
            ),
        ],
    ),
    voice(
        Animal::Urchin,
        say("Une pelote d'aiguilles qui boude.", "A grumpy pincushion."),
        [
            say("Regarde où tu mets les pattes.", "Watch your paws."),
            say(
                "Je ne boude pas. Je pique.",
                "I'm not sulking. I'm spiking.",
            ),
            say("…", "…"),
        ],
    ),
    voice(
        Animal::Frog,
        say(
            "Elle saute presque aussi bien que moi !",
            "It jumps almost as well as me!",
        ),
        [
            say("Côa ?", "Ribbit?"),
            duo(
                ("Côa de neuf ?", "What's hopping?"),
                ("…Elle est nulle, celle-là.", "…That was a bad one."),
            ),
            say(
                "Un bisou et je deviens prince. Non ?",
                "One kiss and I'm a prince. No?",
            ),
        ],
    ),
    voice(
        Animal::Hare,
        say(
            "Quelles oreilles ! Et je m'y connais.",
            "What ears! And I know ears.",
        ),
        [
            say("En retard, en retard !", "I'm late, I'm late!"),
            duo(
                ("On fait la course ?", "Wanna race?"),
                ("Je gagne toujours.", "I always win."),
            ),
            say(
                "Un renard ?! Officiellement, je panique.",
                "A fox?! I am officially panicking.",
            ),
        ],
    ),
    voice(
        Animal::Jerboa,
        say(
            "Toute cette taille, et que des pattes !",
            "So tiny, and all legs!",
        ),
        [
            say("Hop ! Hop ! Le sable brûle !", "Hop! Hop! Hot sand!"),
            say(
                "Tu as de l'eau ? Juste une goutte ?",
                "Got water? Just a drop?",
            ),
            say("Petit, mais nerveux.", "Small, but nervous."),
        ],
    ),
    voice(
        Animal::Cat,
        say(
            "Un chat. Il me juge déjà.",
            "A cat. It's already judging me.",
        ),
        [
            say("Miaou. Enfin, si je veux.", "Meow. If I feel like it."),
            duo(("Chien ou chat ?", "Dog or cat?"), ("Renard !", "Fox!")),
            say(
                "Je pousse les gens dans le vide. Par principe.",
                "I push people off ledges. On principle.",
            ),
        ],
    ),
    voice(
        Animal::Chick,
        say(
            "Trop mignon pour être méchant. Pas vrai ?",
            "Too cute to be evil. Right?",
        ),
        [
            shout("PIOU !!", "CHEEP!!"),
            duo(("Maman ?", "Mommy?"), ("Euh… non.", "Uh… no.")),
            say("Je suis TERRIFIANT.", "I am TERRIFYING."),
        ],
    ),
    voice(
        Animal::Plant,
        say(
            "Une fleur qui crache. Charmant.",
            "A spitting flower. Charming.",
        ),
        [
            say(
                "Arrose-moi, au lieu de courir.",
                "Water me instead of running.",
            ),
            say("Ptou ! Oh, pardon, un pépin.", "Ptoo! Oops, a seed."),
            duo(
                ("Sens comme je sens bon.", "Smell how nice I smell."),
                ("Je connais le piège.", "I know this trap."),
            ),
        ],
    ),
    voice(
        Animal::Beetle,
        say(
            "Il gratte le sol. Mauvais signe.",
            "It's pawing the ground. Bad sign.",
        ),
        [
            say(
                "Tu es dans mon couloir de charge.",
                "You're in my charging lane.",
            ),
            say(
                "Je freine mal. Je préviens.",
                "I brake badly. Just so you know.",
            ),
            say("Ma corne est neuve !", "Brand new horn!"),
        ],
    ),
    voice(
        Animal::Penguin,
        say(
            "Très élégant. Très, très rapide.",
            "Very elegant. Very, very fast.",
        ),
        [
            say("Tenue de soirée exigée, monsieur.", "Black tie only, sir."),
            say(
                "Attention, ça glisse. C'est le but.",
                "Slippery. That's the point.",
            ),
            duo(
                ("Tu trouves que je marche drôle ?", "Do I walk funny?"),
                ("Non non. Si.", "No no. Yes."),
            ),
        ],
    ),
    voice(
        Animal::Boar,
        say(
            "Il a des défenses. Moi, des excuses.",
            "He has tusks. I have excuses.",
        ),
        [
            say("Groumpf.", "Hrumph."),
            say("Qui a mangé MES glands ?", "Who ate MY acorns?"),
            say(
                "Je ne suis pas en colère. C'est ma tête.",
                "I'm not angry. It's my face.",
            ),
        ],
    ),
    voice(
        Animal::Bee,
        say(
            "Elle a du miel ? Je peux avoir du miel ?",
            "Does it have honey? Can I have honey?",
        ),
        [
            say("Bzzz. Je bosse, là.", "Bzzz. I'm working here."),
            duo(
                ("Tu es une fleur ?", "Are you a flower?"),
                ("Non, mais merci.", "No, but thank you."),
            ),
            say(
                "La Reine est au courant de ta visite.",
                "The Queen knows you're here.",
            ),
        ],
    ),
    voice(
        Animal::Bat,
        say(
            "Elle a la tête en bas. Ou c'est moi ?",
            "It's upside down. Or am I?",
        ),
        [
            say("Iiik ! Éteins la lumière !", "Eeek! Turn off the lights!"),
            say(
                "Je t'entends avec mes yeux. Non. Si ?",
                "I hear with my eyes. No. Yes?",
            ),
            hush(
                "Tu respires fort, tu sais.",
                "You breathe loudly, you know.",
            ),
        ],
    ),
    voice(
        Animal::Owl,
        say(
            "Elle me regarde comme un maître d'école.",
            "It stares like a teacher.",
        ),
        [
            say(
                "Hou. Hou. As-tu fait tes devoirs ?",
                "Hoo. Hoo. Did you do your homework?",
            ),
            say(
                "Je sais tout. Sauf l'heure.",
                "I know everything. Except the time.",
            ),
            duo(("Hou ?", "Hoo?"), ("Moi, Kitsu !", "Me, Kitsu!")),
        ],
    ),
    voice(
        Animal::Drone,
        say(
            "Il me filme ? Mon meilleur profil !",
            "Is it filming me? My best side!",
        ),
        [
            say(
                "Bip. Intrus tout doux détecté.",
                "Beep. Fluffy intruder detected.",
            ),
            say("Souriez, vous êtes filmé.", "Smile, you're on camera."),
            say("Mise à jour 1 sur 4 096…", "Update 1 of 4,096…"),
        ],
    ),
    voice(
        Animal::Saucer,
        say(
            "Une assiette volante ! Et rien dedans…",
            "A flying saucer! And no snacks on it…",
        ),
        [
            say(
                "Ouverture de la soute. Ah non.",
                "Opening cargo bay. Oh wait.",
            ),
            say(
                "On cherche une vache. Tu as vu ?",
                "Seeking one cow. Seen any?",
            ),
            say("Vitesse maximale : bof.", "Maximum speed: meh."),
        ],
    ),
    voice(
        Animal::Butterfly,
        say("Oh… il est magnifique.", "Oh… it's gorgeous."),
        [
            say(
                "Hier, j'étais une chenille !",
                "Yesterday I was a caterpillar!",
            ),
            say("Regarde mes ailes. REGARDE.", "Look at my wings. LOOK."),
            say(
                "Je bats des ailes, et il pleut ailleurs.",
                "I flap, and it rains elsewhere.",
            ),
        ],
    ),
    voice(
        Animal::Fish,
        say(
            "Bonjour, déjeuner. Euh, monsieur.",
            "Hello, lunch. I mean, sir.",
        ),
        [
            say("Blub.", "Blub."),
            say(
                "Bonjour ! On se connaît ? Bonjour !",
                "Hello! Have we met? Hello!",
            ),
            duo(
                ("Elle est bonne ?", "How's the water?"),
                ("Mouillée.", "Wet."),
            ),
        ],
    ),
    voice(
        Animal::Dragon,
        say("Un dragon ! Format de poche.", "A dragon! Travel size."),
        [
            say("Tremble ! Je grandirai !", "Tremble! I'll grow up!"),
            say(
                "Je garde le château. Et le goûter.",
                "I guard the castle. And the snacks.",
            ),
            say(
                "Atchoum ! …Pardon pour les flammes.",
                "Achoo! …Sorry about the flames.",
            ),
        ],
    ),
    voice(
        Animal::Parrot,
        duo(
            ("Bonjour !", "Hello!"),
            ("Bonjour ! Bonjour !", "Hello! Hello!"),
        ),
        [
            say("Coco veut une pièce !", "Polly wants a coin!"),
            duo(
                ("Renard ! Renard !", "Fox! Fox!"),
                ("Oui, je sais.", "Yes, I know."),
            ),
            say(
                "Je répète tout ce qu'on… ce qu'on…",
                "I repeat everything you… thing you…",
            ),
        ],
    ),
    voice(
        Animal::Gull,
        say(
            "Elle a vu mon goûter. Je le sens.",
            "It saw my snack. I can feel it.",
        ),
        [
            shout("À MOI ! À MOI ! À MOI !", "MINE! MINE! MINE!"),
            say("Tu vas finir tes frites ?", "You gonna finish those fries?"),
            say("Je suis né sur ce mât, moi.", "I was born on this mast."),
        ],
    ),
    voice(
        Animal::Rover,
        say(
            "Il est tout seul ici ? Le pauvre…",
            "All alone up here? Poor thing…",
        ),
        [
            say("Allô la Terre ? …Allô ?", "Hello, Earth? …Hello?"),
            say(
                "Jour 5 214. Un renard. Je note.",
                "Day 5,214. A fox. Noted.",
            ),
            duo(
                ("Tu viens me ramener ?", "Are you here to take me home?"),
                ("Je… désolé.", "I… I'm sorry."),
            ),
        ],
    ),
    voice(
        Animal::Snake,
        say(
            "Une corde qui fait « sss ». Pas une corde.",
            "A rope that hisses. Not a rope.",
        ),
        [
            hush("Ssssalut.", "Hisss-hello."),
            hush("Ssssuper écharpe.", "Nisss-ce ssscarf."),
            hush(
                "Je n'ai pas de bras. Ça me manque.",
                "I have no armsss. I missss them.",
            ),
        ],
    ),
    voice(
        Animal::Stag,
        hush(
            "Il brille… Je n'ose plus bouger.",
            "It glows… I don't dare move.",
        ),
        [
            hush("Peu de gens viennent jusqu'ici.", "Few come this far."),
            hush(
                "La forêt te connaît, petit renard.",
                "The forest knows you, little fox.",
            ),
            hush("Marche doucement. Elle dort.", "Walk softly. She sleeps."),
        ],
    ),
    voice(
        Animal::Shark,
        shout("DES DENTS ! PLEIN DE DENTS !", "TEETH! SO MANY TEETH!"),
        [
            say(
                "Je suis végétarien. Le lundi.",
                "I'm a vegetarian. On Mondays.",
            ),
            say("Tu nages comme un goûter.", "You swim like a snack."),
            say("Ta-dam. Ta-dam. Ta-dam.", "Da-dum. Da-dum. Da-dum."),
        ],
    ),
    voice(
        Animal::Turtle,
        say(
            "Elle porte sa maison. Pratique !",
            "It carries its house. Handy!",
        ),
        [
            say(
                "Doucement. On a toute la vie.",
                "Easy. We've got all our lives.",
            ),
            say(
                "Ne me lance pas. J'ai mal au cœur.",
                "Don't throw me. I get dizzy.",
            ),
            duo(
                ("Tu viens visiter ?", "Want a tour?"),
                ("Je ne rentre pas !", "I don't fit!"),
            ),
        ],
    ),
    voice(
        Animal::Golem,
        say(
            "Le mur a des yeux. Le mur se lève.",
            "The wall has eyes. It's standing up.",
        ),
        [
            say("CAILLOU.", "ROCK."),
            say(
                "Moi garder grotte. Grotte jolie.",
                "Me guard cave. Cave pretty.",
            ),
            duo(
                ("Toi vouloir caillou ?", "You want rock?"),
                ("Pas à cette vitesse !", "Not at that speed!"),
            ),
        ],
    ),
    voice(
        Animal::Badger,
        say(
            "Une bombe ? Je peux la lui renvoyer !",
            "A bomb? I can throw it right back!",
        ),
        [
            say("Cadeau ! Attrape !", "A gift! Catch!"),
            say("Ça va faire boum !", "It's going to go boom!"),
            duo(
                ("Ne me la renvoie pas, hein ?", "Don't throw it back, okay?"),
                ("Euh… promis.", "Um… promise."),
            ),
        ],
    ),
    voice(
        Animal::Mole,
        say(
            "Cette pâquerette vient de bouger, non ?",
            "Did that daisy just move?",
        ),
        [
            say(
                "Coucou, c'est la Taupinouille !",
                "Peekaboo! Diggadoodle here!",
            ),
            duo(
                ("Tu marches sur mon toit !", "You're walking on my roof!"),
                ("Pardon, madame.", "Sorry, ma'am."),
            ),
            say("Je te vois ! Enfin… presque.", "I see you! Well… almost."),
        ],
    ),
    voice(
        Animal::Chameleon,
        say(
            "Hé ! Rends-moi ça, chapardeur !",
            "Hey! Give that back, thief!",
        ),
        [
            say("Merci pour le cadeau !", "Thanks for the gift!"),
            say("Tu ne m'as jamais vu.", "You never saw me."),
            duo(
                ("C'était à toi ? Ah bon ?", "Was that yours? Really?"),
                ("Oui, à moi !", "Yes, mine!"),
            ),
        ],
    ),
    voice(
        Animal::Beaver,
        say(
            "C'est donc toi, les troncs !",
            "So YOU'RE the one with the logs!",
        ),
        [
            say("Attention, ça rouuule !", "Look out, it's rolliiing!"),
            say("C'est MA colline.", "This is MY hill."),
            duo(
                ("Tu m'aides à pousser ?", "Want to help me push?"),
                ("Pas dans ce sens !", "Not that way!"),
            ),
        ],
    ),
    voice(
        Animal::Snowman,
        say(
            "Cette boule de neige a… un nez ?",
            "Does that snowball have… a nose?",
        ),
        [
            say("J'ai la tête qui tourne…", "My head is spinning…"),
            say("Ne me pousse pas, hein ?", "Don't push me, okay?"),
            duo(
                ("Tu n'as pas vu mes jambes ?", "Have you seen my legs?"),
                ("Tu en avais ?", "You had legs?"),
            ),
        ],
    ),
    voice(
        Animal::Treant,
        say("Cet arbre… il RONFLE ?", "Is that tree… SNORING?"),
        [
            say("Mes racines… aïe aïe aïe…", "My roots… ow ow ow…"),
            say("Trop… vieux… pour courir…", "Too… old… for running…"),
            duo(
                ("Reviens… pfff… demain…", "Come back… phew… tomorrow…"),
                ("Sans façon !", "No thanks!"),
            ),
        ],
    ),
];

/// Ce qui se passe, en dehors des premieres rencontres et des bonjours.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Event {
    // Kitsu.
    World(Theme),
    LastLife,
    Again,
    Bored,
    Asleep,
    Combo,
    /// Un ennemi dort tout pres, et un boss.
    Hush,
    Giant,
    Medal,
    Wolf,
    Star,
    Ride,
    Hidden,
    Dark,
    /// Devant un avis de recherche (voir poster.rs), entier puis dechire.
    Poster,
    Torn,
    /// Un tronc arrive sur lui (voir beaver.rs).
    LogComes,
    /// La boule de neige le poursuit (voir snowball.rs), puis elle n'est plus la.
    Chased,
    Phew,
    /// L'arbre geant le poursuit (voir treant.rs), puis abandonne.
    Hunted,
    Escapes,
    /// La lave monte sous ses pattes (voir tide.rs), puis il en sort.
    LavaRises,
    Cooler,
    /// Le tapis l'emporte vers le broyeur.
    Dragged,
    // Les ennemis.
    Charge,
    /// Le castor pousse son tronc, et le bonhomme de neige roule dans sa boule.
    Timber,
    Tumbles,
    /// L'arbre geant se reveille.
    Uproots,
    Dream,
    Witness,
    Gloat,
    Dazzled,
    SeesWolf,
    Pity,
}

pub fn lines(event: Event) -> &'static [Line] {
    match event {
        Event::World(theme) => world(theme),
        Event::LastLife => {
            const {
                &[
                    say(
                        "Un seul cœur. Il bat vite.",
                        "One heart left. It's beating fast.",
                    ),
                    say(
                        "Pas de panique. PAS DE PANIQUE.",
                        "Don't panic. DON'T PANIC.",
                    ),
                    say(
                        "Là, je fais très attention.",
                        "Okay. Being very careful now.",
                    ),
                    hush(
                        "Kuro, lui, ne tremblerait pas…",
                        "Kuro wouldn't be shaking…",
                    ),
                    say(
                        "Je rentre pour le dîner. Promis.",
                        "I'll be home for dinner. Promise.",
                    ),
                    say("Courage, petites pattes.", "Come on, little paws."),
                ]
            }
        }
        Event::Again => {
            const {
                &[
                    say("Ça, c'était un essai.", "That was a practice run."),
                    say("Personne n'a vu ? Parfait.", "Nobody saw? Perfect."),
                    say("Aïe. Ma fierté.", "Ouch. My pride."),
                    say(
                        "J'ai glissé. Le sol a bougé.",
                        "I slipped. The ground moved.",
                    ),
                    say("Même pas mal. Un peu mal.", "Didn't hurt. Hurt a bit."),
                    say("On la refait !", "Take two!"),
                    say(
                        "Le sol et moi, on se connaît bien.",
                        "The ground and I are close now.",
                    ),
                ]
            }
        }
        Event::Bored => {
            const {
                &[
                    say(
                        "Tu es parti chercher un goûter ?",
                        "Did you go get a snack?",
                    ),
                    say(
                        "Je peux aussi avancer tout seul. Non ?",
                        "I could walk by myself. No?",
                    ),
                    say("Il fait bon, ici.", "It's nice here."),
                    say(
                        "La Flamme ne va pas se sauver. Ah si.",
                        "The Flame won't run off. Oh wait.",
                    ),
                    say(
                        "Un, deux, trois… je m'ennuie.",
                        "One, two, three… I'm bored.",
                    ),
                    hush(
                        "J'entends mes moustaches pousser.",
                        "I can hear my whiskers grow.",
                    ),
                    say(
                        "Hé ho ? De l'autre côté de l'écran ?",
                        "Hello? Behind the screen?",
                    ),
                ]
            }
        }
        Event::Asleep => {
            const {
                &[
                    hush("Zzz… encore une pomme…", "Zzz… one more apple…"),
                    hush("Zzz… c'est moi le plus rapide…", "Zzz… I'm the fastest…"),
                    hush("Zzz… attends-moi, Kuro…", "Zzz… wait for me, Kuro…"),
                    hush("Zzz… pas les hérissons…", "Zzz… not the hedgehogs…"),
                ]
            }
        }
        Event::Combo => {
            const {
                &[
                    shout("Et de trois !", "And that's three!"),
                    say("Je ne touche plus terre !", "Who needs the ground?"),
                    say("Pardon ! Pardon ! Pardon !", "Sorry! Sorry! Sorry!"),
                    say("Vous avez vu ça ?!", "Did you SEE that?!"),
                    say("On dirait une danse.", "It's like dancing."),
                ]
            }
        }
        Event::Hush => {
            const {
                &[
                    hush("Chut… il dort.", "Shh… it's asleep."),
                    hush("Sur la pointe des pattes…", "On tiptoe…"),
                    hush("Il est mignon quand il dort.", "It's cute when it sleeps."),
                    hush("Pas un bruit, l'écharpe.", "Not a sound, scarf."),
                ]
            }
        }
        Event::Giant => {
            const {
                &[
                    hush("Il est… vraiment grand.", "That is… really big."),
                    hush("Et si on le laissait dormir ?", "What if we let it sleep?"),
                    say("Bon. Respire, Kitsu.", "Okay. Breathe, Kitsu."),
                    say(
                        "Plus ils sont grands… plus ils sont grands.",
                        "The bigger they are… the bigger they are.",
                    ),
                ]
            }
        }
        Event::Medal => {
            const {
                &[
                    say(
                        "Une grosse ! Elle me ressemble.",
                        "A big one! It looks like me.",
                    ),
                    say("Brillant ! Brillant ! BRILLANT !", "Shiny! Shiny! SHINY!"),
                    say(
                        "Celle-là, je la garde sous l'oreiller.",
                        "This one goes under my pillow.",
                    ),
                    say("Qui les cache aussi bien ?", "Who hides these so well?"),
                ]
            }
        }
        Event::Wolf => {
            const {
                &[
                    shout("AOUUUH ! …C'est moi, ça ?", "AWOOO! …Was that me?"),
                    say("J'ai soudain très faim.", "I'm suddenly very hungry."),
                    say("Si Kuro me voyait !", "If only Kuro could see me!"),
                ]
            }
        }
        Event::Star => {
            const {
                &[
                    shout("JE BRILLE !", "I'M SPARKLING!"),
                    shout("Poussez-vous, ça va vite !", "Out of the way!"),
                    say("Ça chatouille partout !", "It tickles everywhere!"),
                ]
            }
        }
        Event::Ride => {
            const {
                &[
                    say("En avant, mon gros !", "Onward, big guy!"),
                    duo(("Je suis lourd ?", "Am I heavy?"), ("Prrrt.", "Prrrt.")),
                    say("Il est chaud comme un petit pain.", "It's warm like a bun."),
                ]
            }
        }
        Event::Hidden => {
            const {
                &[
                    hush(
                        "Personne ne m'a parlé d'ici…",
                        "Nobody told me about this place…",
                    ),
                    say(
                        "Un passage secret ! Je le savais.",
                        "A secret passage! I knew it.",
                    ),
                    say(
                        "Ça sent le mystère. Et le tuyau.",
                        "Smells like mystery. And pipe.",
                    ),
                ]
            }
        }
        Event::Dark => {
            const {
                &[
                    hush(
                        "Je n'ai pas peur. Je n'ai pas peur.",
                        "I'm not scared. I'm not scared.",
                    ),
                    hush(
                        "Il y a quelqu'un ? …Non ? Tant mieux.",
                        "Anybody there? …No? Good.",
                    ),
                    hush("Mes yeux brillent, au moins.", "At least my eyes glow."),
                ]
            }
        }
        Event::Poster => {
            const {
                &[
                    say("Recherché ? Moi ?!", "Wanted? Me?!"),
                    say(
                        "Ce n'est pas mon meilleur profil.",
                        "That's not my best side.",
                    ),
                    say("Il dessine bien, ce Kuro.", "He draws well, that Kuro."),
                    say("Je vaux tant que ça ?", "I'm worth that much?"),
                    say(
                        "Même ma tenue y est. Il m'espionne ?",
                        "Even my outfit. Is he spying on me?",
                    ),
                ]
            }
        }
        Event::Torn => {
            const {
                &[
                    hush(
                        "Il a arraché toutes ses affiches…",
                        "He tore down all his posters…",
                    ),
                    say(
                        "Dommage. Je gardais bien celle-là.",
                        "Too bad. I'd have kept this one.",
                    ),
                ]
            }
        }
        Event::LogComes => {
            const {
                &[
                    shout("Un tronc ! UN TRONC !", "A log! A LOG!"),
                    shout("Saute, Kitsu, SAUTE !", "Jump, Kitsu, JUMP!"),
                    say("Les arbres roulent, ici ?!", "Trees ROLL around here?!"),
                    say("Encore un ? Sérieusement ?", "Another one? Seriously?"),
                ]
            }
        }
        Event::Chased => {
            const {
                &[
                    shout("COURS, KITSU, COURS !", "RUN, KITSU, RUN!"),
                    shout("ELLE GROSSIT ! ELLE GROSSIT !", "IT'S GETTING BIGGER!"),
                    shout("Pourquoi MOI ?!", "Why ME?!"),
                    say(
                        "Ne pas regarder. Ne PAS regarder.",
                        "Don't look back. DON'T look back.",
                    ),
                ]
            }
        }
        Event::Phew => {
            const {
                &[
                    say("Ouf. Pauvre bonhomme de neige.", "Phew. Poor snowman."),
                    say(
                        "J'ai gagné la course ! Je crois.",
                        "I won the race! I think.",
                    ),
                    say(
                        "Plus jamais de bataille de neige.",
                        "No more snowball fights. Ever.",
                    ),
                ]
            }
        }
        Event::Hunted => {
            const {
                &[
                    shout("L'ARBRE ! L'ARBRE COURT !", "THE TREE! IT'S RUNNING!"),
                    shout("J'AI RIEN FAIT !", "I DIDN'T DO ANYTHING!"),
                    shout(
                        "Les arbres, ça RESTE PLANTÉ !",
                        "Trees are supposed to STAY PUT!",
                    ),
                    shout("PARDON ! PARDON ! PARDON !", "SORRY! SORRY! SORRY!"),
                ]
            }
        }
        Event::Escapes => {
            const {
                &[
                    say(
                        "Trop large. Ha ! Merci, petite porte.",
                        "Too wide. Ha! Thanks, little door.",
                    ),
                    say(
                        "Plus jamais de sieste sous un arbre.",
                        "No more naps under trees.",
                    ),
                    say("Mes pattes… Il est parti ?", "My paws… Is it gone?"),
                ]
            }
        }
        Event::Uproots => {
            const {
                &[
                    shout("QUI… ME… RÉVEILLE ?!", "WHO… WOKE… ME?!"),
                    shout("MES FEUILLES ! VOLEUR !", "MY LEAVES! THIEF!"),
                    shout("DEUX CENTS ANS QUE JE DORS !", "I SLEPT TWO HUNDRED YEARS!"),
                ]
            }
        }
        Event::Dragged => {
            const {
                &[
                    shout("PAS PAR LÀ ! PAS PAR LÀ !", "WRONG WAY! WRONG WAY!"),
                    shout("IL A DES DENTS, LE TAPIS !", "THIS BELT HAS TEETH!"),
                    say(
                        "Je ne suis pas de la ferraille, moi !",
                        "Hey, I'm not scrap!",
                    ),
                    say(
                        "Courir pour rester sur place, super.",
                        "Running to stand still. Great.",
                    ),
                ]
            }
        }
        Event::LavaRises => {
            const {
                &[
                    shout("LA LAVE MONTE ! GRIMPE !", "THE LAVA'S RISING! CLIMB!"),
                    shout("PAS MA QUEUE ! PAS MA QUEUE !", "NOT MY TAIL! NOT MY TAIL!"),
                    shout("PLUS HAUT ! PLUS HAUT !", "HIGHER! HIGHER!"),
                    say("Ça sent le renard grillé, non ?", "Do I smell roasted fox?"),
                ]
            }
        }
        Event::Cooler => {
            const {
                &[
                    say("De l'air ! De l'air FRAIS !", "Air! COOL air!"),
                    say(
                        "Ma queue fume encore un peu.",
                        "My tail is still smoking a bit.",
                    ),
                    say("Trop lente, la soupe !", "Too slow, soup!"),
                ]
            }
        }
        Event::Timber => {
            const {
                &[
                    shout("ATTENTION DESSOUS !", "TIMBEEER!"),
                    shout("HO ! HISSE !", "HEAVE! HO!"),
                    say("Livraison de bois !", "Wood delivery!"),
                    say(
                        "Celui-là, je l'ai rongé moi-même.",
                        "I chewed this one myself.",
                    ),
                ]
            }
        }
        Event::Tumbles => {
            const {
                &[
                    shout("JE NE CONTRÔLE RIEN !", "I CAN'T STEER!"),
                    shout("POUSSE-TOI, RENARD !", "MOVE IT, FOX!"),
                    say("Haut… bas… haut… beurk…", "Up… down… up… urgh…"),
                    say("Attends ! Je veux un câlin !", "Wait! I want a hug!"),
                ]
            }
        }
        Event::Charge => {
            const {
                &[
                    shout("CHAAARGEZ !", "CHAAARGE!"),
                    shout("DEVANT ! DEVANT !", "COMING THROUGH!"),
                    shout("JE NE SAIS PAS FREINER !", "I CAN'T STOP!"),
                    shout("POUR LA GLOIRE !", "FOR GLORY!"),
                    shout("TÊTE BAISSÉE !", "HEAD DOWN!"),
                ]
            }
        }
        Event::Dream => {
            const {
                &[
                    hush("Zzz… encore cinq minutes…", "Zzz… five more minutes…"),
                    hush("Zzz… un renard rôti… mmh…", "Zzz… roast fox… mmh…"),
                    hush("Zzz… non maman, pas l'école…", "Zzz… no mom, not school…"),
                    hush("Zzz… je suis… un aigle…", "Zzz… I am… an eagle…"),
                    hush(
                        "Zzz… qui a éteint… ah, moi…",
                        "Zzz… who turned off… oh, me…",
                    ),
                ]
            }
        }
        Event::Witness => {
            const {
                &[
                    shout("GÉRARD ! NOOON !", "GERALD! NOOO!"),
                    say("Il me devait des sous…", "He owed me money…"),
                    say(
                        "Je n'ai rien vu. Rien du tout.",
                        "I saw nothing. Nothing at all.",
                    ),
                    say(
                        "Bon. Je suis le chef, maintenant.",
                        "Well. I'm the boss now.",
                    ),
                    say(
                        "Finalement, je vais rentrer.",
                        "On second thought, I'm going home.",
                    ),
                    say("C'était son premier jour…", "It was his first day…"),
                ]
            }
        }
        Event::Gloat => {
            const {
                &[
                    say("Au suivant !", "Next!"),
                    say("Je n'ai même rien fait !", "I didn't even do anything!"),
                    say("Oups. Ça va ?", "Oops. You okay?"),
                    say(
                        "Je raconterai ça à mes enfants.",
                        "I'll tell my kids about this.",
                    ),
                    say("Victoire ! Enfin, je crois.", "Victory! I think."),
                ]
            }
        }
        Event::Dazzled => {
            const {
                &[
                    shout("IL BRILLE ! FUYEZ !", "IT'S GLOWING! RUN!"),
                    say("Mes yeux ! Mes jolis yeux !", "My eyes! My pretty eyes!"),
                    say("Ce n'est pas du jeu !", "That's cheating!"),
                ]
            }
        }
        Event::SeesWolf => {
            const {
                &[
                    shout("UN LOUP ! UN VRAI !", "A WOLF! A REAL ONE!"),
                    duo(
                        ("Tu n'étais pas plus petit ?", "Weren't you smaller?"),
                        ("J'ai grandi. Grrr.", "I grew. Grrr."),
                    ),
                    say("Je ne suis pas bon à manger !", "I taste terrible!"),
                ]
            }
        }
        Event::Pity => {
            const {
                &[
                    say(
                        "Un seul cœur ? Je te laisse passer. Non.",
                        "One heart? I'll let you pass. Nope.",
                    ),
                    say("Tu es tout pâle, petit.", "You look pale, kid."),
                    duo(
                        ("Tu devrais te reposer.", "You should rest."),
                        ("Pas le temps !", "No time!"),
                    ),
                ]
            }
        }
    }
}

fn world(theme: Theme) -> &'static [Line] {
    match theme {
        Theme::Meadow => {
            const {
                &[
                    say(
                        "L'herbe sent bon. En route !",
                        "The grass smells nice. Off we go!",
                    ),
                    say(
                        "Belle journée pour rattraper un voleur.",
                        "Lovely day to catch a thief.",
                    ),
                ]
            }
        }
        Theme::Cave => {
            const {
                &[
                    say("Écho ? …Écho… Il a répondu !", "Echo? …Echo… It answered!"),
                    say("Qui a allumé le chauffage ?", "Who turned up the heat?"),
                ]
            }
        }
        Theme::Desert => {
            const {
                &[
                    say(
                        "Du sable. Et derrière ? Du sable.",
                        "Sand. And beyond it? Sand.",
                    ),
                    say("J'aurais dû prendre une gourde.", "Should've packed water."),
                ]
            }
        }
        Theme::Ice => {
            const {
                &[
                    say("B-b-bien. Il f-fait bon.", "N-n-nice. L-lovely weather."),
                    say(
                        "Je suis content d'avoir une écharpe.",
                        "Glad I have this scarf.",
                    ),
                ]
            }
        }
        Theme::Haunted => {
            const {
                &[
                    hush(
                        "Ce craquement, c'était moi. Hein ?",
                        "That creak was me. Right?",
                    ),
                    say("Joli bois. Très… mort.", "Nice woods. Very… dead."),
                ]
            }
        }
        Theme::Clouds => {
            const {
                &[
                    say(
                        "Ne regarde pas en bas. J'ai regardé.",
                        "Don't look down. I looked.",
                    ),
                    say("Ça se mange, un nuage ?", "Can you eat a cloud?"),
                ]
            }
        }
        Theme::Factory => {
            const {
                &[
                    say(
                        "Ça sent l'huile et les heures sup.",
                        "Smells like oil and overtime.",
                    ),
                    say(
                        "Je ne touche à rien. Promis.",
                        "Not touching anything. Promise.",
                    ),
                ]
            }
        }
        Theme::Space => {
            const {
                &[
                    say("Un petit pas pour un renard…", "One small step for a fox…"),
                    say("On voit la maison d'ici !", "I can see home from here!"),
                ]
            }
        }
        Theme::Candy => {
            const {
                &[
                    say(
                        "Je suis au paradis. Ou j'ai faim.",
                        "This is heaven. Or I'm hungry.",
                    ),
                    say("Une léchouille, et on y va.", "One lick, then we go."),
                ]
            }
        }
        Theme::Ocean => {
            const {
                &[
                    say(
                        "Blub ! J'ai retenu mon souffle. Longtemps.",
                        "Blub! I held my breath. Long.",
                    ),
                    say(
                        "Mon écharpe va mettre un an à sécher.",
                        "This scarf will take a year to dry.",
                    ),
                ]
            }
        }
        Theme::Neon => {
            const {
                &[
                    say(
                        "Tout clignote. J'adore. J'ai mal.",
                        "It all blinks. Love it. Ow.",
                    ),
                    say(
                        "Mes pattes bougent toutes seules !",
                        "My paws are moving by themselves!",
                    ),
                ]
            }
        }
        Theme::Castle => {
            const {
                &[
                    hush("Il est là. Je le sens.", "He's here. I can feel it."),
                    hush("Kuro… me voilà.", "Kuro… here I am."),
                ]
            }
        }
        Theme::Island => {
            const {
                &[
                    say(
                        "Du soleil ! Cinq minutes de vacances ?",
                        "Sun! Five-minute vacation?",
                    ),
                    say(
                        "J'ai du sable là où il ne faut pas.",
                        "I have sand in bad places.",
                    ),
                ]
            }
        }
        Theme::Pirate => {
            const {
                &[
                    shout(
                        "À L'ABORDAGE ! …Je suis tout seul.",
                        "ALL ABOARD! …It's just me.",
                    ),
                    say(
                        "Ça tangue. Je tangue. On tangue.",
                        "It sways. I sway. We sway.",
                    ),
                ]
            }
        }
    }
}

/// Les perles : une chance sur vingt-cinq de remplacer une replique.
pub const RARE_FOX: [Line; 8] = [
    say(
        "Et si le vrai trésor, c'était… non, c'est la Flamme.",
        "What if the real treasure is… no, it's the Flame.",
    ),
    say(
        "Je viens de compter mes pas. J'ai perdu le compte.",
        "I was counting my steps. I lost count.",
    ),
    say(
        "Hé, toi. Merci de m'accompagner.",
        "Hey, you. Thanks for coming along.",
    ),
    say(
        "Un jour, on écrira un jeu sur moi.",
        "Someday they'll make a game about me.",
    ),
    say(
        "J'ai un nom, tu sais. Mon écharpe aussi.",
        "I have a name. So does my scarf.",
    ),
    say(
        "Chaque étoile est une flamme très loin.",
        "Every star is a flame far away.",
    ),
    say(
        "Je cours moins vite quand tu clignes des yeux.",
        "I run slower when you blink.",
    ),
    say(
        "Et si c'était moi, le méchant de leur histoire ?",
        "What if I'm the villain in their story?",
    ),
];

pub const RARE_FOE: [Line; 8] = [
    say(
        "Ma réplique était mieux à la répétition.",
        "I did this line better in rehearsal.",
    ),
    duo(
        (
            "On m'a dit que tu étais gentil.",
            "They told me you were kind.",
        ),
        ("…Je fais de mon mieux.", "…I do my best."),
    ),
    say(
        "J'écris un poème. Rien ne rime avec « renard ».",
        "I'm writing a poem. Nothing rhymes with \"fox\".",
    ),
    say(
        "Tu sais que je marche ici depuis toujours ?",
        "I've walked here forever, you know.",
    ),
    duo(
        ("Et après, tu feras quoi ?", "What will you do after?"),
        ("Dormir. Longtemps.", "Sleep. For ages."),
    ),
    say("Dis bonjour à Gérard pour moi.", "Say hi to Gerald for me."),
    say(
        "Je ne suis payé que si je te touche.",
        "I only get paid if I touch you.",
    ),
    say(
        "J'ai déjà vu passer un renard noir. Il pleurait.",
        "A black fox came by once. He was crying.",
    ),
];
