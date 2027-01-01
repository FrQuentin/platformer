//! Ce que Kitsu ecrit dans son carnet. Il change au fil des pages : fanfaron et
//! fache contre Kuro au debut, puis il doute, il comprend, et il pardonne.
//!
//! Tout tient sur une page : voir `every_text_fits`.

use std::cmp::Ordering;

use super::{Life, WORLDS, Way, Words};

/// Une page du carnet.
pub struct Page {
    /// Dans la sauvegarde, et le nom de son image : ne pas le changer.
    pub id: &'static str,
    /// Le monde qui l'ecrit, ou le nom d'une page secrete.
    pub about: About,
    /// Ecrite a la main, en haut du texte.
    pub date: Date,
    /// La premiere phrase : d'habitude, sans avoir perdu une vie, et apres
    /// beaucoup de morts ({n}). S'il n'y en a qu'une, c'est toujours elle.
    pub moods: &'static [Words],
    pub body: Words,
    /// Ce qu'il ajoute selon les secrets et les exploits.
    pub notes: &'static [Note],
    /// Ce qu'il a griffonne sur la photo.
    pub scribbles: &'static [Scribble],
    /// Un dessin en bas de la page, s'il reste de la place, et ce qu'il en dit.
    pub corner: Option<(Art, Words)>,
}

pub enum Date {
    Day(u32),
    /// Les pages secretes s'ecrivent n'importe quand.
    Vague(Words),
}

/// Ses dessins, dans l'ordre de memoir_doodles.png.
#[derive(Clone, Copy)]
pub enum Art {
    /// Elle part d'en haut a gauche, et pointe en bas a droite.
    Arrow,
    Crown,
    Sweat,
    Heart,
    Snowman,
    Flat,
    Moustache,
    Fish,
    Note,
    Pair,
    Star,
    Dizzy,
}
pub const ARTS: usize = Art::Dizzy as usize + 1;

/// Pose sur la photo : la place de son milieu, en pixels de la photo.
pub struct Scribble {
    pub what: Scrawl,
    pub at: (f32, f32),
    /// En degres.
    pub turn: f32,
}

pub enum Scrawl {
    Art(Art),
    /// Le meme, vu dans un miroir.
    Mirror(Art),
    Words(Words),
}

const fn draw(art: Art, x: f32, y: f32, turn: f32) -> Scribble {
    let what = Scrawl::Art(art);
    Scribble {
        what,
        at: (x, y),
        turn,
    }
}

const fn mirror(art: Art, x: f32, y: f32, turn: f32) -> Scribble {
    let what = Scrawl::Mirror(art);
    Scribble {
        what,
        at: (x, y),
        turn,
    }
}

const fn say(words: Words, x: f32, y: f32, turn: f32) -> Scribble {
    let what = Scrawl::Words(words);
    Scribble {
        what,
        at: (x, y),
        turn,
    }
}

pub enum About {
    World(usize),
    Secret(Words, fn(&Life) -> bool),
    /// Une page secrete qui change toute seule : `face` choisit la premiere
    /// phrase et la photo.
    Living {
        title: Words,
        found: fn(&Life) -> bool,
        face: fn(&Life) -> usize,
    },
}

pub struct Note {
    /// Le succes dont l'image est collee a cote.
    pub icon: &'static str,
    pub when: fn(&Life) -> bool,
    pub text: Words,
}

const fn note(icon: &'static str, when: fn(&Life) -> bool, text: Words) -> Note {
    Note { icon, when, text }
}

const fn medals(text: Words) -> Note {
    note("medals", |life| life.has_medals(), text)
}

const fn hidden(text: Words) -> Note {
    note("explorer", |life| life.found_hidden(), text)
}

pub const PAGES: [Page; 22] = [
    Page {
        id: "meadow",
        about: About::World(1),
        date: Date::Day(1),
        moods: &[
            (
                "J'ai fini mon premier monde ! Facile. Enfin… presque.",
                "I finished my first world! Easy. Well… almost.",
            ),
            (
                "Mon premier monde, et pas une égratignure ! Je suis le meilleur renard du monde.",
                "My first world, and not a scratch! I'm the best fox in the world.",
            ),
            (
                "Mon premier monde ! J'ai raté {n} fois, mais ça, personne ne le saura.",
                "My first world! I failed {n} times, but nobody will ever know.",
            ),
        ],
        body: (
            "Kuro a volé la Flamme, alors je la lui reprends, et vite. Ce soir, je dors loin de \
             l'autel. C'est juste pour quelques jours.",
            "Kuro stole the Flame, so I'm taking it back, and fast. Tonight I'm sleeping far \
             from the altar for the first time. It's only for a few days.",
        ),
        notes: &[
            medals((
                "Trois grosses pièces, avec un renard dessus. Il me ressemble, en moins beau.",
                "Three big coins with a fox on them. Looks like me, but less handsome.",
            )),
            note(
                "secret",
                |life| life.progress.secrets > 0,
                (
                    "Il y a des salles cachées sous les briques ! J'ai fouillé partout.",
                    "There are rooms hidden under the bricks! I searched everywhere.",
                ),
            ),
            note(
                "all_levels",
                |life| life.has_finished(15),
                (
                    "Relu bien plus tard : « quelques jours », tu parles !",
                    "Read again much later: \"a few days\", yeah right!",
                ),
            ),
        ],
        scribbles: &[
            say(("Moi !", "Me!"), 138.0, 26.0, -6.0),
            mirror(Art::Arrow, 108.0, 34.0, 25.0),
            say(("Haha !", "Haha!"), 178.0, 58.0, 8.0),
        ],
        corner: None,
    },
    Page {
        id: "hills",
        about: About::World(2),
        date: Date::Day(3),
        moods: &[
            (
                "Les collines montent, descendent, et un castor y fait rouler des troncs. Mes pattes ont râlé.",
                "Hills go up, then down, and a beaver rolls logs down them. My paws complained.",
            ),
            (
                "J'ai dévalé toutes les collines sans un bobo. Les hérissons en sont restés bouche bée.",
                "I raced down every hill without a bump. The hedgehogs were speechless.",
            ),
            (
                "{n} ratés. Et les hérissons ont ri à chaque fois. Je les ai entendus.",
                "{n} fails. And the hedgehogs laughed every time. I heard them.",
            ),
        ],
        body: (
            "Avec Kuro, on faisait la course sur des collines comme celles-ci. Je gagnais \
             toujours. Je crois qu'il me laissait gagner. Je ne veux plus y penser : c'est un \
             voleur, point.",
            "Kuro and I used to race on hills like these. I always won. I think he let me win. I \
             don't want to think about it: he's a thief, period.",
        ),
        notes: &[
            medals((
                "Les trois grosses pièces sont à moi. Je les fais briller le soir.",
                "All three big coins are mine. I polish them at night.",
            )),
            hidden((
                "Au bout d'un tuyau, un verger oublié ! J'ai goûté une pomme. Bon, six.",
                "At the end of a pipe, a lost orchard! I tried one apple. Fine, six.",
            )),
        ],
        scribbles: &[
            say(("Ils rigolent !", "They laugh!"), 166.0, 34.0, -5.0),
            draw(Art::Arrow, 156.0, 64.0, 20.0),
        ],
        corner: None,
    },
    Page {
        id: "cave",
        about: About::World(3),
        date: Date::Day(6),
        moods: &[
            (
                "Il fait chaud, il fait noir, et les murs grognent. J'ai adoré. (J'ai eu peur.)",
                "It's hot, it's dark, and the walls growl. I loved it. (I was scared.)",
            ),
            (
                "La lave n'a pas touché un seul de mes poils. Ma queue est encore toute belle !",
                "The lava didn't touch a single hair. My tail still looks great!",
            ),
            (
                "La grotte : {n}. Kitsu : 1. Mais c'est le dernier point qui compte.",
                "Cave: {n}. Kitsu: 1. But only the last point counts.",
            ),
        ],
        body: (
            "Un golem m'a lancé des pierres. Après, je l'ai vu ranger celles qui restaient, une \
             par une. Il gardait juste sa maison. Moi aussi, je gardais quelque chose.",
            "A golem threw rocks at me. Later I saw it tidy up the ones that were left, one by \
             one. It was only guarding its home. I used to guard something too.",
        ),
        notes: &[
            medals((
                "Les trois grosses pièces étaient encore tièdes.",
                "The three big coins were still warm.",
            )),
            note(
                "burn",
                |life| life.progress.burns > 0,
                (
                    "J'ai pris feu une fois. Ça sent le renard grillé. N'en parlons plus.",
                    "I caught fire once. It smells like roasted fox. Let's move on.",
                ),
            ),
        ],
        scribbles: &[
            say(("Ouille !", "Ouch!"), 42.0, 50.0, -8.0),
            draw(Art::Dizzy, 58.0, 78.0, 0.0),
        ],
        corner: None,
    },
    Page {
        id: "desert",
        about: About::World(4),
        date: Date::Day(12),
        moods: &[
            (
                "Du sable dans les oreilles, dans l'écharpe, et même dans ce carnet.",
                "Sand in my ears, in my scarf, and even in this notebook.",
            ),
            (
                "Le Roi Scarabée a chargé, et il n'a trouvé que du vide. Olé !",
                "The Scarab King charged and hit nothing but air. Olé!",
            ),
            (
                "Le désert m'a avalé {n} fois. Il m'a recraché {n} fois aussi.",
                "The desert swallowed me {n} times. It spat me out {n} times too.",
            ),
        ],
        body: (
            "Le Roi Scarabée portait sa couronne même pour se battre. Il n'avait personne à qui \
             la montrer. C'est long, le désert, tout seul. J'ai parlé à un cactus.",
            "The Scarab King wore his crown even in battle. He had nobody to show it to. The \
             desert is long when you're alone. I talked to a cactus.",
        ),
        notes: &[
            medals((
                "Trois grosses pièces dans le sable. J'ai creusé comme un chien.",
                "Three big coins in the sand. I dug like a dog.",
            )),
            hidden((
                "Une pyramide entière dort dessous. J'ai marché sur la pointe des pattes.",
                "A whole pyramid sleeps below. I walked on tiptoe.",
            )),
            note(
                "den",
                |life| life.progress.den,
                (
                    "Et derrière un mur… non. Ça, je l'écris tout au bout du carnet.",
                    "And behind a wall… no. That goes at the very end of this notebook.",
                ),
            ),
        ],
        scribbles: &[
            draw(Art::Crown, 70.0, 36.0, -8.0),
            say(("Haha !", "Haha!"), 118.0, 24.0, 6.0),
        ],
        corner: Some((Art::Crown, ("Le roi, c'est moi.", "I'm the king now."))),
    },
    Page {
        id: "ice",
        about: About::World(5),
        date: Date::Day(17),
        moods: &[
            (
                "Une boule de neige avec un nez m'a poursuivi !",
                "A snowball with a nose chased me!",
            ),
            (
                "J'ai patiné jusqu'en haut sans tomber. J'ai même salué à la fin.",
                "I skated to the top without falling. I even took a bow.",
            ),
            (
                "La glace et moi, on s'est fâchés {n} fois. Maintenant, on est amis.",
                "The ice and I had {n} arguments. We're friends now.",
            ),
        ],
        body: (
            "De là-haut, j'ai vu tous les mondes que la Flamme n'éclaire plus. Je croyais la \
             chercher pour qu'on me dise bravo. En fait, il y a des gens qui ont froid.",
            "From up there I saw all the worlds the Flame no longer lights. I thought I was \
             looking for it to be praised. The truth is, people are cold.",
        ),
        notes: &[
            medals((
                "Trois pièces prises dans la glace. J'ai soufflé dessus pour les décoller.",
                "Three coins stuck in the ice. I blew on them to free them.",
            )),
            hidden((
                "Le glacier secret est tout bleu dedans. Le même bleu que mon écharpe.",
                "The secret glacier is blue inside. The same blue as my scarf.",
            )),
            note(
                "icicles",
                |life| life.progress.icicles > 0,
                (
                    "Un glaçon est tombé sur un monstre. Ce n'était pas moi. (C'était moi.)",
                    "An icicle fell on a monster. It wasn't me. (It was me.)",
                ),
            ),
        ],
        scribbles: &[],
        corner: Some((Art::Snowman, ("Le mien est plus sage.", "Mine is calmer."))),
    },
    Page {
        id: "haunted",
        about: About::World(6),
        date: Date::Day(21),
        moods: &[
            (
                "Je n'ai pas eu peur. J'ai juste marché très vite. En chantant.",
                "I wasn't scared. I just walked very fast. While singing.",
            ),
            (
                "Aucun fantôme ne m'a attrapé. Je crois que c'est moi qui leur ai fait peur !",
                "No ghost caught me. I think I'm the one who scared them!",
            ),
            (
                "J'ai crié {n} fois. Les fantômes ont applaudi.",
                "I screamed {n} times. The ghosts clapped.",
            ),
        ],
        body: (
            "Dans le noir, j'ai appelé Kuro. C'est sorti tout seul. Avant, c'était lui qui \
             marchait devant quand j'avais peur. Personne n'a répondu.",
            "In the dark, I called out for Kuro. It just slipped out. He used to walk in front \
             when I was scared. Nobody answered.",
        ),
        notes: &[
            medals((
                "Les trois grosses pièces brillaient dans le noir. C'est pratique.",
                "The three big coins glowed in the dark. Handy.",
            )),
            note(
                "night",
                |life| life.progress.nights > 0,
                (
                    "J'ai traversé la forêt sans lumière. Un grand cerf m'a regardé passer.",
                    "I crossed the forest without light. A great stag watched me go by.",
                ),
            ),
        ],
        scribbles: &[
            say(("Même pas peur !", "Not scared!"), 92.0, 24.0, -4.0),
            draw(Art::Sweat, 112.0, 56.0, 0.0),
        ],
        corner: None,
    },
    Page {
        id: "clouds",
        about: About::World(7),
        date: Date::Day(26),
        moods: &[
            (
                "J'ai rebondi sur un nuage ! Un vrai ! On dirait un coussin qui respire.",
                "I bounced on a cloud! A real one! It's like a pillow that breathes.",
            ),
            (
                "J'ai dansé de nuage en nuage sans jamais glisser. Le vent m'a félicité.",
                "I danced from cloud to cloud and never slipped. The wind congratulated me.",
            ),
            (
                "J'ai raté {n} fois. On voit très bien le paysage, en tombant du ciel.",
                "I failed {n} times. You get a great view when you fall from the sky.",
            ),
        ],
        body: (
            "La Reine des abeilles défendait sa ruche. Quand j'ai gagné, toutes les petites sont \
             venues se serrer contre elle. Je me suis demandé qui se serrait contre Kuro.",
            "The Queen Bee was defending her hive. When I won, all the little ones came to hug \
             her. I wondered who was there to hug Kuro.",
        ),
        notes: &[
            medals((
                "Trois pièces tout là-haut. Qui les a posées ? Un oiseau riche ?",
                "Three coins way up there. Who put them there? A rich bird?",
            )),
            hidden((
                "Le ciel a un grenier ! On doit y ranger les vieux arcs-en-ciel.",
                "The sky has an attic! It must be where old rainbows are kept.",
            )),
        ],
        scribbles: &[draw(Art::Heart, 84.0, 34.0, -10.0)],
        corner: None,
    },
    Page {
        id: "factory",
        about: About::World(8),
        date: Date::Day(31),
        moods: &[
            (
                "Clang, boum, pschitt. Toute la journée. Mes oreilles sonnent encore.",
                "Clang, boom, pssht. All day long. My ears are still ringing.",
            ),
            (
                "Aucune presse ne m'a aplati. Je suis resté un renard en trois dimensions.",
                "No press flattened me. I am still a three-dimensional fox.",
            ),
            (
                "J'y ai laissé {n} vies. Je tiens maintenant dans une enveloppe.",
                "It cost me {n} lives. I now fit in an envelope.",
            ),
        ],
        body: (
            "Cette usine tourne sans personne. Elle continue parce qu'on lui a dit de continuer. \
             Et moi, pourquoi je continue ? J'ai cherché longtemps. C'est que j'ai envie de le \
             revoir.",
            "This factory runs with nobody in it. It keeps going because it was told to. And me, \
             why do I keep going? I thought about it for a long time. I want to see him again.",
        ),
        notes: &[
            medals((
                "Trois grosses pièces. J'ai vérifié : elles ne sont pas fabriquées ici.",
                "Three big coins. I checked: they're not made here.",
            )),
            note(
                "hard",
                |life| life.hard(),
                (
                    "Fini en difficile. Même les presses ont eu l'air impressionnées.",
                    "Finished on Hard. Even the presses looked impressed.",
                ),
            ),
        ],
        scribbles: &[],
        corner: Some((
            Art::Flat,
            ("Moi, si j'avais glissé.", "Me, if I had slipped."),
        )),
    },
    Page {
        id: "space",
        about: About::World(9),
        date: Date::Day(38),
        moods: &[
            (
                "Un saut, et je vole. Un éternuement, et je vole aussi.",
                "One jump and I fly. One sneeze and I fly too.",
            ),
            (
                "Léger comme une plume ! Rien ne m'a eu, pas même une météorite.",
                "Light as a feather! Nothing got me, not even a meteorite.",
            ),
            (
                "J'ai mordu la poussière {n} fois. La poussière de lune n'a aucun goût.",
                "I bit the dust {n} times. Moon dust has no taste at all.",
            ),
        ],
        body: (
            "D'ici, on voit toute la maison d'un coup. Elle est si petite que je peux la cacher \
             avec ma patte. Kuro et moi, on s'est perdus pour une toute petite lumière.",
            "From here you can see all of home at once. It's so small I can hide it behind my \
             paw. Kuro and I lost each other over one tiny light.",
        ),
        notes: &[
            medals((
                "Trois pièces sur la lune ! Je vais finir par croire qu'elles me suivent.",
                "Three coins on the moon! I'm starting to think they follow me.",
            )),
            hidden((
                "Dans le cratère endormi, j'ai chuchoté. On ne réveille pas la lune.",
                "In the sleeping crater, I whispered. You don't wake the moon.",
            )),
            note(
                "rovers",
                |life| life.progress.rovers > 0,
                (
                    "J'ai cassé un rover. Pardon, la Terre.",
                    "I broke a rover. Sorry, Earth.",
                ),
            ),
        ],
        scribbles: &[
            say(("Ma maison !", "My home!"), 104.0, 24.0, -4.0),
            draw(Art::Arrow, 142.0, 42.0, -35.0),
        ],
        corner: None,
    },
    Page {
        id: "candy",
        about: About::World(10),
        date: Date::Day(43),
        moods: &[
            (
                "J'ai mangé le décor. Il m'en reste sur le museau.",
                "I ate the scenery. There's still some on my nose.",
            ),
            (
                "Pas une seule bêtise ! Enfin, si : j'en ai mangé douze.",
                "Not one mistake! Unless you count the twelve lollipops.",
            ),
            (
                "{n} défaites dans le sucre. Il y a pire, comme défaites.",
                "{n} defeats in sugar. There are worse ways to lose.",
            ),
        ],
        body: (
            "Le Géant de gelée voulait juste jouer. Personne ne voulait de lui : trop gros, trop \
             collant. Alors on a joué. Je crois qu'on devient méchant quand on n'est jamais \
             choisi.",
            "The Jelly Giant only wanted to play. Nobody would have him: too big, too sticky. So \
             we played. I think you turn mean when you never get picked.",
        ),
        notes: &[
            medals((
                "J'ai croqué une des trois pièces pour voir. Ce n'est pas du chocolat.",
                "I bit one of the three coins to check. It isn't chocolate.",
            )),
            note(
                "pet",
                |life| life.pets > 0,
                (
                    "Mon compagnon a tout léché, lui aussi. On ne dira rien.",
                    "My pet licked everything too. We won't tell.",
                ),
            ),
        ],
        scribbles: &[
            draw(Art::Moustache, 155.0, 93.0, 3.0),
            say(("Haha !", "Haha!"), 116.0, 26.0, -8.0),
        ],
        corner: None,
    },
    Page {
        id: "ocean",
        about: About::World(11),
        date: Date::Day(52),
        moods: &[
            (
                "Sous l'eau, personne ne m'entend. J'ai quand même raconté ma journée à une méduse.",
                "Nobody can hear me underwater. I still told a jellyfish about my day.",
            ),
            (
                "J'ai nagé comme un poisson. Un poisson avec des poils.",
                "I swam like a fish. A fish with fur.",
            ),
            (
                "J'ai bu la tasse {n} fois. Il y a un peu moins d'eau, maintenant.",
                "I swallowed the sea {n} times. There's a bit less of it now.",
            ),
        ],
        body: (
            "J'ai repensé au jour où la Flamme m'a choisi. Tout le monde me félicitait. Kuro \
             était derrière, et il souriait. Je n'ai pas vu que son sourire tremblait. J'aurais \
             dû me retourner.",
            "I thought back to the day the Flame chose me. Everyone was cheering. Kuro stood \
             behind me, smiling. I didn't see that his smile was shaking. I should have turned \
             around.",
        ),
        notes: &[
            medals((
                "Trois pièces au fond de la mer. Qui perd ses sous aussi loin ?",
                "Three coins at the bottom of the sea. Who drops money this far down?",
            )),
            note(
                "blasts",
                |life| life.progress.blasts > 0,
                (
                    "Les mines font des bulles énormes. À regarder de loin.",
                    "Mines make huge bubbles. Best watched from far away.",
                ),
            ),
        ],
        scribbles: &[],
        corner: Some((Art::Fish, ("Moi, en poisson.", "Me, as a fish."))),
    },
    Page {
        id: "neon",
        about: About::World(12),
        date: Date::Day(58),
        moods: &[
            (
                "Tout clignote, tout danse. Mes oreilles battent encore la mesure.",
                "Everything blinks, everything dances. My ears still keep the beat.",
            ),
            (
                "J'ai suivi la musique sans rater un temps. Mes pattes connaissaient la chanson.",
                "I followed the music and never missed a beat. My paws knew the song.",
            ),
            (
                "J'ai raté la mesure {n} fois. La musique m'a attendu.",
                "I missed the beat {n} times. The music waited for me.",
            ),
        ],
        body: (
            "J'ai préparé ce que je dirai à Kuro. Au début du voyage, mon premier mot était : \
             voleur. Ce soir, c'est : pardon.",
            "I practiced what I'll say to Kuro. At the start of this journey, it began with \
             \"thief\". Tonight, it begins with \"sorry\".",
        ),
        notes: &[
            medals((
                "Trois pièces bleues, puis roses, puis bleues. Ah non, c'est la lumière.",
                "Three blue coins, no, pink, no, blue. Oh, it's just the lights.",
            )),
            note(
                "hard",
                |life| life.hard(),
                (
                    "Je l'ai refait en difficile. Pour la musique, bien sûr.",
                    "I played it on Hard. For the music, of course.",
                ),
            ),
        ],
        scribbles: &[
            draw(Art::Note, 34.0, 38.0, -10.0),
            draw(Art::Note, 194.0, 54.0, 12.0),
        ],
        corner: None,
    },
    Page {
        id: "castle",
        about: About::World(13),
        date: Date::Day(64),
        moods: &[
            (
                "J'ai gagné. Et je n'ai pas du tout envie de faire la fête.",
                "I won. And I don't feel like celebrating at all.",
            ),
            (
                "Il ne m'a pas battu une seule fois. Je crois qu'il ne voulait pas vraiment.",
                "He didn't beat me once. I don't think he really wanted to.",
            ),
            (
                "J'ai perdu {n} fois dans ce château. La porte est toujours restée ouverte.",
                "I lost {n} times in this castle. The door always stayed open.",
            ),
        ],
        body: (
            "« Je voulais juste qu'on me choisisse, moi aussi. » Il l'a dit tout bas. J'avais \
             préparé plein de phrases, et aucune n'était assez bonne. Et la Flamme n'est même \
             plus ici : un galion l'emporte.",
            "\"I just wanted to be chosen too.\" He said it so quietly. I had practiced so many \
             words, and none of them were good enough. And the Flame isn't even here: a galleon \
             is taking it away.",
        ),
        notes: &[
            medals((
                "Il gardait trois grosses pièces. Il me les a laissées.",
                "He was guarding three big coins. He let me have them.",
            )),
            note(
                "den",
                |life| life.progress.den,
                (
                    "Je l'avais lu sur son mur. L'entendre, c'est autre chose.",
                    "I had read it on his wall. Hearing it is something else.",
                ),
            ),
        ],
        scribbles: &[],
        corner: None,
    },
    Page {
        id: "island",
        about: About::World(14),
        date: Date::Day(71),
        moods: &[
            (
                "Du soleil, du sable, et des crabes qui pincent. Presque des vacances.",
                "Sun, sand and pinching crabs. Almost a vacation.",
            ),
            (
                "Même les crabes n'ont pas réussi à me pincer. J'ai bronzé tranquille.",
                "Even the crabs couldn't pinch me. I sunbathed in peace.",
            ),
            (
                "{n} plongeons ratés. On dira que je me baignais.",
                "{n} belly flops. Let's say I was going for a swim.",
            ),
        ],
        body: (
            "Une baleine m'a lancé en l'air, et j'ai ri. Ça faisait longtemps. J'ai regardé à \
             côté de moi pour voir si Kuro riait aussi. Un jour, je l'emmènerai ici.",
            "A whale tossed me in the air, and I laughed. It had been a while. I looked beside \
             me to see if Kuro was laughing too. One day, I'll bring him here.",
        ),
        notes: &[
            medals((
                "Une île au trésor, et trois trésors. Tout est en ordre.",
                "One treasure island, three treasures. All is well.",
            )),
            note(
                "tanuki",
                |life| life.coats() > 0,
                (
                    "Un tanuki m'a porté sur son dos. Il ronfle en marchant.",
                    "A tanuki carried me on its back. It snores while walking.",
                ),
            ),
        ],
        scribbles: &[say(("Haha !", "Haha!"), 50.0, 62.0, -8.0)],
        corner: Some((
            Art::Pair,
            ("Kuro et moi, un jour ici.", "Kuro and me, here someday."),
        )),
    },
    Page {
        id: "pirate",
        about: About::World(15),
        date: Date::Day(80),
        moods: &[
            (
                "Je l'ai ! J'ai tenu la Flamme dans mes pattes. Et puis j'ai glissé.",
                "I got it! I held the Flame in my paws. And then I slipped.",
            ),
            (
                "Pas une égratignure de toute la bataille. Et à la fin, j'ai glissé.",
                "Not a scratch in the whole battle. And at the very end, I slipped.",
            ),
            (
                "Ce bateau m'a eu {n} fois. La dernière fois, quelqu'un m'a rattrapé.",
                "This ship got me {n} times. The last time, someone caught me.",
            ),
        ],
        body: (
            "Une patte noire m'a tenu. Kuro était venu. On a ramené la Flamme ensemble. Elle ne \
             brille pas plus fort pour moi que pour lui : elle éclaire ceux qui restent. Ce \
             soir, on est deux.",
            "A black paw held on to me. Kuro had come. We brought the Flame home together. It \
             doesn't shine brighter for me than for him: it lights up those who stay. Tonight, \
             there are two of us.",
        ),
        notes: &[
            medals((
                "Trois grosses pièces : une pour moi, une pour Kuro, une pour les glaces.",
                "Three big coins: one for me, one for Kuro, one for ice cream.",
            )),
            note(
                "hold",
                |life| life.progress.holds > 0,
                (
                    "J'ai traversé la cale. Les rats m'ont gardé une place au chaud.",
                    "I made it through the hold. The rats kept me a warm spot.",
                ),
            ),
        ],
        scribbles: &[draw(Art::Heart, 116.0, 58.0, 6.0)],
        corner: Some((
            Art::Pair,
            (
                "Nous. (Il a dit que c'est raté.)",
                "Us. (He said it looks bad.)",
            ),
        )),
    },
    // Les pages secretes.
    Page {
        id: "den",
        about: About::Secret(("Derrière le mur", "Behind the wall"), |life| {
            life.progress.den
        }),
        date: Date::Vague((
            "Une nuit, je ne sais plus quand",
            "One night, I forget which",
        )),
        moods: &[(
            "J'ai marché dans un mur, et le mur m'a laissé passer.",
            "I walked into a wall, and the wall let me through.",
        )],
        body: (
            "Kuro a vécu là, tout seul. Il avait accroché une vieille écharpe, la même que la \
             mienne. On nous les avait données le même jour. La sienne est toute usée. Il ne l'a \
             jamais jetée.",
            "Kuro lived there, all alone. He had hung up an old scarf, just like mine. We were \
             given them on the same day. His is all worn out. He never threw it away.",
        ),
        notes: &[note(
            "den",
            |life| life.has_finished(15),
            (
                "Il y a gravé un mot de plus, pour moi. J'ai dit que j'avais du sable dans les yeux.",
                "He carved one more line there, for me. I said I had sand in my eyes.",
            ),
        )],
        scribbles: &[],
        corner: None,
    },
    Page {
        id: "little",
        about: About::Secret(("Les petits mondes", "The little worlds"), |life| {
            life.found_every_hidden()
        }),
        date: Date::Vague(("Un jour de pluie", "A rainy day")),
        moods: &[(
            "Au bout des tuyaux, il y a des mondes entiers que personne ne regarde.",
            "At the end of the pipes are whole worlds that nobody looks at.",
        )],
        body: (
            "Un verger, une pyramide, un glacier, un grenier, un cratère. J'ai dit bonjour à \
             chacun. Être petit et bien caché, ça n'empêche pas d'être beau.",
            "An orchard, a pyramid, a glacier, an attic, a crater. I said hello to each of them. \
             Being small and well hidden doesn't stop you from being beautiful.",
        ),
        notes: &[note(
            "complete",
            |life| life.has_gold_cups(),
            (
                "J'ai cinq coupes d'or sur mon étagère ! Il faudra acheter une étagère.",
                "I have five gold cups on my shelf! I'll need to buy a shelf.",
            ),
        )],
        scribbles: &[
            draw(Art::Star, 34.0, 78.0, -10.0),
            draw(Art::Star, 196.0, 82.0, 12.0),
        ],
        corner: None,
    },
    Page {
        id: "tanuki",
        about: About::Secret(("Une drôle de famille", "A funny family"), |life| {
            life.coats() >= crate::tanuki::COATS
        }),
        date: Date::Vague(("Un dimanche, je crois", "A Sunday, I think")),
        moods: &[(
            "Ils sont six, un de chaque couleur, et ils ont tous le même gros ventre.",
            "There are six of them, one of each color, all with the same big belly.",
        )],
        body: (
            "Ils se chamaillent pour la meilleure place, puis ils dorment en tas. Le lendemain, \
             ils ont tout oublié. Kuro et moi, on a mis bien plus longtemps. Le secret, c'est \
             peut-être le tas.",
            "They squabble over the best spot, then sleep in a pile. The next day, it's all \
             forgotten. Kuro and I took much longer. Maybe the secret is the pile.",
        ),
        notes: &[note(
            "tanuki",
            |life| life.progress.crushed >= 10,
            (
                "À dos de tanuki, les hérissons ne rigolent plus du tout.",
                "When I ride a tanuki, the hedgehogs stop laughing.",
            ),
        )],
        scribbles: &[
            say(("Zzz…", "Zzz…"), 154.0, 26.0, -10.0),
            say(("Lui, il ronfle", "He snores"), 56.0, 58.0, -5.0),
            draw(Art::Arrow, 38.0, 84.0, 10.0),
        ],
        corner: None,
    },
    Page {
        id: "king",
        about: About::Secret(("Le trésor du Roi", "The King's treasure"), |life| {
            life.medals.open_portal()
        }),
        date: Date::Vague(("Le jour où tout a brillé", "The day everything shone")),
        moods: &[(
            "Quarante-cinq pièces, et le Roi des renards est apparu ! J'en ai perdu mes mots.",
            "Forty-five coins, and the King of Foxes appeared! I was lost for words.",
        )],
        body: (
            "Je lui ai demandé pourquoi il avait éparpillé son trésor. Il a répondu : « Pour que \
             quelqu'un ait envie d'aller voir. » Depuis, je regarde derrière chaque buisson.",
            "I asked him why he had scattered his treasure. He said: \"So that someone would \
             want to go and look.\" I've been checking behind every bush since.",
        ),
        notes: &[note(
            "secret_medals",
            |life| life.medals.secret_total() >= 12,
            (
                "J'en ai trouvé douze autres au-delà du portail. Le Roi m'a fait un clin d'œil.",
                "I found twelve more beyond the portal. The King winked at me.",
            ),
        )],
        scribbles: &[draw(Art::Crown, 56.0, 50.0, -6.0)],
        corner: Some((Art::Star, ("Il a dit bravo !", "He said well done!"))),
    },
    Page {
        id: "guardian",
        about: About::Secret(("Gardien des étoiles", "Guardian of the Stars"), |life| {
            life.has_finished(crate::level::SECRET + crate::level::SECRETS)
        }),
        date: Date::Vague(("Jour 1 de la suite", "Day 1 of what comes next")),
        moods: &[(
            "L'armure brille si fort que je n'arrive pas à dormir à côté.",
            "The armor shines so bright that I can't sleep next to it.",
        )],
        body: (
            "La dernière épreuve, c'était Kuro, et il souriait. Au début de ce carnet, je \
             voulais être le meilleur renard du monde. Maintenant, je voudrais juste que tout le \
             monde rentre bien.",
            "The final trial was Kuro, and he was smiling. At the start of this notebook, I \
             wanted to be the best fox in the world. Now I just want everyone to get home safe.",
        ),
        notes: &[note(
            "legend",
            |life| life.is_legend(),
            (
                "On m'appelle « la légende ». Kuro, lui, m'appelle toujours « petite tête ».",
                "People call me \"the legend\". Kuro still calls me \"silly\".",
            ),
        )],
        scribbles: &[
            say(("Toujours moi !", "Still me!"), 72.0, 22.0, -5.0),
            draw(Art::Arrow, 48.0, 50.0, 10.0),
        ],
        corner: None,
    },
    // Celles qui se reecrivent toutes seules.
    Page {
        id: "portrait",
        about: About::Living {
            title: ("Le renard que je suis", "The fox I am"),
            found: |life| life.known_ways() >= 3,
            // Plutot l'un, plutot l'autre, ou un peu des deux.
            face: |life| match life.ways(Way::Gentle).cmp(&life.ways(Way::Fierce)) {
                Ordering::Equal => 0,
                Ordering::Greater => 1,
                Ordering::Less => 2,
            },
        },
        date: Date::Vague(("Aujourd'hui, en tout cas", "Today, at least")),
        moods: &[
            (
                "Parfois je me bats, parfois je passe sans bruit. Ça dépend du jour, et de ce \
                 que j'ai mangé le matin.",
                "Sometimes I fight, sometimes I sneak by. It depends on the day, and on what I \
                 had for breakfast.",
            ),
            (
                "Je préfère faire le tour que faire mal. Les monstres ont une maison, eux aussi. \
                 Il y en a même qui me saluent.",
                "I'd rather go around than hurt anyone. Monsters have homes too. Some of them \
                 even wave at me.",
            ),
            (
                "Quand un monstre me barre la route, je lui fonce dessus. On m'entend arriver de loin. Même \
                 les cactus se poussent.",
                "When a monster blocks my way, I charge! You can hear me coming from afar. Even \
                 the cacti move aside.",
            ),
        ],
        body: (
            "Kuro dit que ça se lit sur mon museau. Mais rien n'est gravé : si je change, je \
             changerai cette page.",
            "Kuro says it's written all over my face. But nothing is set in stone: if I change, \
             I'll change this page.",
        ),
        notes: &[
            note(
                "tanuki",
                |life| life.worlds(|life| life.deeds().mount) >= 3,
                (
                    "Je finis souvent mes voyages à dos de tanuki. Mes pattes disent merci.",
                    "I often end my trips on a tanuki's back. My paws are grateful.",
                ),
            ),
            note(
                "pet",
                |life| life.worlds(|life| life.deeds().pet.is_some()) >= 3,
                (
                    "Je ne pars plus jamais sans un compagnon. À deux, on a moins peur.",
                    "I never leave without a companion now. Two is less scary than one.",
                ),
            ),
        ],
        scribbles: &[],
        corner: Some((Art::Heart, ("C'est bien moi.", "That's me, all right."))),
    },
    Page {
        id: "exploits",
        about: About::Living {
            title: ("Mes exploits", "My feats"),
            found: |life| life.exploits() >= 3,
            face: |life| match life.exploits() {
                0..15 => 0,
                15..EVERY_EXPLOIT => 1,
                _ => 2,
            },
        },
        date: Date::Vague(("Compté sur mes griffes", "Counted on my claws")),
        moods: &[
            (
                "Je commence une liste, pour que personne n'oublie. Surtout moi.",
                "I'm starting a list, so that nobody forgets. Especially me.",
            ),
            (
                "Ma liste s'allonge ! J'ai dû emprunter les griffes de Kuro pour compter.",
                "My list is growing! I had to borrow Kuro's claws to count.",
            ),
            (
                "La liste est finie. Il n'y a plus rien à ajouter, et je n'en reviens pas.",
                "The list is done. There is nothing left to add, and I can't believe it.",
            ),
        ],
        body: (
            "Mondes finis sans perdre une vie : {unhurt}. En difficile : {hard}. Avec toutes les \
             pièces : {complete}. Il y a quinze mondes, je ne triche pas.",
            "Worlds finished without losing a life: {unhurt}. On Hard: {hard}. With every coin: \
             {complete}. There are fifteen worlds, and I don't cheat.",
        ),
        notes: &[
            note(
                "unhurt",
                |life| life.unhurt_worlds() == WORLDS,
                (
                    "Quinze mondes sans une égratignure ! Même Kuro a sifflé.",
                    "Fifteen worlds without a scratch! Even Kuro whistled.",
                ),
            ),
            note(
                "hard",
                |life| life.hard_worlds() == WORLDS,
                (
                    "Tout en difficile. Mes moustaches en tremblent encore.",
                    "All of it on Hard. My whiskers are still shaking.",
                ),
            ),
            note(
                "coins",
                |life| life.complete_worlds() == WORLDS,
                (
                    "Plus une seule pièce par terre. Les tanukis cherchent encore.",
                    "Not one coin left on the ground. The tanukis are still looking.",
                ),
            ),
        ],
        scribbles: &[],
        corner: Some((
            Art::Star,
            ("Et ce n'est pas fini !", "And there's more to come!"),
        )),
    },
];

/// Trois par monde.
const EVERY_EXPLOIT: usize = 3 * WORLDS;

/// Ce qu'il ajoute dans chaque monde : sans avoir battu un ennemi, puis apres
/// une grosse bagarre (voir echo.rs).
pub const ECHOES: [[Words; 2]; WORLDS] = [
    [
        (
            "Je n'ai tapé personne. Kuro serait vexé.",
            "I hit nobody. Kuro would be annoyed.",
        ),
        (
            "J'ai aplati toutes les gelées. Splotch !",
            "I squashed the jellies. Splat, splat!",
        ),
    ],
    [
        (
            "Aucun hérisson dérangé. Ils m'ont salué.",
            "No hedgehog bothered. They thanked me.",
        ),
        (
            "Le castor lance des troncs ? J'ai lancé le castor.",
            "The beaver throws logs? I threw the beaver.",
        ),
    ],
    [
        (
            "J'ai contourné les golems sans un bruit. L'un d'eux m'a fait coucou.",
            "I tiptoed around the golems. One of them waved at me.",
        ),
        (
            "Les golems lancent des pierres ? Moi, je lance des renards.",
            "Golems throw rocks? Well, I throw foxes.",
        ),
    ],
    [
        (
            "J'ai laissé les scarabées tranquilles.",
            "I left the beetles in peace.",
        ),
        (
            "Les scarabées roulent bien, sur le dos.",
            "Beetles roll nicely on their backs.",
        ),
    ],
    [
        (
            "Les pingouins m'ont laissé passer. Amis !",
            "The penguins let me by. Friends!",
        ),
        (
            "Bagarre sur la glace. J'ai gagné !",
            "Big brawl on the ice. I won!",
        ),
    ],
    [
        (
            "J'ai dit pardon à chaque monstre que je croisais. Ça marche très bien.",
            "I said sorry to every monster I met. It works really well.",
        ),
        (
            "Finalement, c'est la forêt qui a eu peur de moi.",
            "In the end, the forest was scared of me.",
        ),
    ],
    [
        (
            "Je n'ai pas réveillé un seul mouton. Chut…",
            "I didn't wake a single sheep. Shhh…",
        ),
        (
            "Ça fait « pouf » quand on saute dessus. Alors j'ai continué.",
            "They go \"poof\" when you jump on them. So I kept going.",
        ),
    ],
    [
        (
            "Toutes les machines tournent encore. Je n'ai rien cassé, promis.",
            "All the machines still work. I broke nothing, I promise.",
        ),
        (
            "Il y avait des machines. Maintenant, il y a des pièces détachées.",
            "There were machines. Now there are spare parts.",
        ),
    ],
    [
        (
            "Je suis venu en paix. C'est ce qu'on dit, dans l'espace.",
            "I came in peace. That's what you say in space.",
        ),
        (
            "Sans gravité, ils volent très loin !",
            "With low gravity, they fly really far!",
        ),
    ],
    [
        (
            "Je n'ai croqué personne. Pourtant, ils sentaient bon.",
            "I didn't bite anyone. They did smell good, though.",
        ),
        (
            "J'ai tout écrasé, et maintenant j'ai les pattes qui collent.",
            "I squashed them all, and now my paws are sticky.",
        ),
    ],
    [
        (
            "J'ai nagé avec les requins. Ils sont plutôt timides.",
            "I swam with the sharks. They're rather shy.",
        ),
        (
            "Les requins font un détour quand ils me voient.",
            "Sharks take a detour when they see me now.",
        ),
    ],
    [
        (
            "J'ai traversé la ville comme une ombre. Même les chats n'ont rien vu.",
            "I crossed the city like a shadow. Even the cats saw nothing.",
        ),
        (
            "J'ai fait plus de bruit que la musique.",
            "I was louder than the music.",
        ),
    ],
    [
        (
            "Je n'ai combattu que lui. À regret.",
            "I fought only him. And I regret it.",
        ),
        (
            "J'ai cogné ses gardes. J'en ai honte.",
            "I beat up his guards. I'm not proud.",
        ),
    ],
    [
        (
            "Les crabes et moi, on a partagé la plage. Chacun sa serviette.",
            "The crabs and I shared the beach. One towel each.",
        ),
        (
            "Crabes : 0. Kitsu : beaucoup. J'ai arrêté de compter.",
            "Crabs: 0. Kitsu: lots. I stopped counting.",
        ),
    ],
    [
        (
            "Les pirates ne m'ont pas vu passer. Un vrai fantôme !",
            "The pirates never saw me go by. Like a ghost!",
        ),
        (
            "J'ai jeté tout l'équipage à l'eau. Ils savaient nager. Je crois.",
            "I threw the whole crew overboard. They could swim. I think.",
        ),
    ],
];
