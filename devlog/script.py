"""Le texte du devlog, et ce qu'on voit pendant chaque phrase (voir
generate_devlog.py). Une scene : ce que dit la voix, puis ses images, qui se
partagent sa duree. Le texte entre crochets ne sert qu'a bien prononcer :
« Bevy[Bévi] » s'ecrit Bevy, et se dit Bévi."""


def clip(name, start=0.0, weight=1.0):
    """Un plan du jeu, filme dans generate_devlog.py."""
    return "clip", weight, name, start


def image(path, weight=1.0):
    return "image", weight, path


def code(path, first, lines=24, mark=None, weight=1.0):
    """Du vrai code du projet, a partir de la ligne qui contient `first`. `mark` :
    le debut et le nombre de lignes a surligner."""
    return "code", weight, path, first, lines, mark


def duo(path, first, sheets, weight=1.0):
    """Le script a gauche, et les images qu'il dessine a droite."""
    return "duo", weight, path, first, sheets


def listen(*sounds, seconds):
    """Sans la voix : on ecoute le jeu. Chaque bruit : son fichier et son nom."""
    return "listen", seconds, sounds


def layers(seconds):
    """La musique seule, puis avec le danger, puis sous l'eau."""
    return "layers", seconds


CHAPTERS = [
    (None, [
        ("Salut tout le monde !", [clip("meadow", 0.2)]),
        ("Aujourd’hui, j’ai envie de vous présenter un projet qui me tient énormément à cœur : Kitsu, mon propre jeu vidéo !",
         [clip("meadow", 1.6), ("title", 1.3)]),
        ("Créer un jeu vidéo, c’est un rêve que j’ai depuis que je suis adolescent. Et aujourd’hui, je suis en train de le concrétiser, petit à petit.",
         [code("src/main.rs", "fn main", 26), clip("hills", 0.8)]),
        ("Kitsu, c’est un jeu de plateforme en pixel art, dans lequel on incarne un petit renard qui part à l’aventure pour retrouver une mystérieuse flamme bleue qui lui a été volée.",
         [clip("ice", 1.3), image("docs/cover.png"), clip("clouds", 1.5)]),
        ("Mais derrière ce petit renard se cache énormément de travail : du gameplay, des graphismes, de la musique, des effets, des ennemis, des boss… et même un éditeur de niveaux !",
         [clip("wall", 0.3), clip("neon", 0.8), clip("thunder", 2.4), clip("kuro", 4.0), clip("editor", 1.0)]),
        ("Dans cette vidéo, je vais vous montrer tout ce que j’ai déjà créé, et vous emmener dans les coulisses du développement.",
         [clip("map", 0.5), code("src/player.rs", "pub struct Player", 24)]),
    ]),
    ("UN JEU FAIT (PRESQUE) TOUT SEUL", [
        ("Kitsu est développé en Rust, avec le moteur Bevy[Bévi].",
         [code("Cargo.toml", "[dependencies]", 12, ("bevy = ", 3))]),
        ("Je réalise moi-même une très grande partie du projet : les mécaniques de jeu, les ennemis, les niveaux, les animations, les effets visuels, les outils de développement, et bien d’autres choses.",
         [clip("slide", 0.5), clip("badger", 3.2), clip("desert", 1.5), clip("lava", 1.2), code("src/mole.rs", "pub fn throw_soil", 24)]),
        ("C’est un projet assez ambitieux, et je cherche constamment à améliorer le jeu, aussi bien au niveau technique qu’au niveau de l’expérience de jeu.",
         [code("src/solver.rs", "fn solve(", 24), clip("galleon", 0.6)]),
    ]),
    ("UNE GROSSE OPTIMISATION", [
        ("Récemment, j’ai également réalisé une grosse passe d’optimisation sur le fonctionnement de Kitsu.",
         [clip("diagnostic", 1.5)]),
        ("Par exemple, j’ai retravaillé la configuration de Bevy[Bévi] pour ne conserver que les fonctionnalités dont le jeu a réellement besoin.",
         [code("Cargo.toml", "[dependencies]", 16, ("# Sans la 3D", 5))]),
        ("Kitsu étant un jeu en deux D, je n’ai pas besoin de toutes les fonctionnalités destinées à la trois D. J’ai donc désactivé certaines fonctionnalités inutiles, ce qui permet notamment d’alléger les dépendances du projet.",
         [clip("candy", 0.6), code("Cargo.toml", "[dependencies]", 16, ("bevy = ", 3))]),
        ("J’ai aussi amélioré la gestion des images.", [clip("memoir", 0.5)]),
        ("Certaines images utilisées dans les menus et les écrans du jeu peuvent être assez volumineuses. Plutôt que de conserver inutilement toutes leurs données en mémoire, j’ai mis en place un système qui permet de libérer une partie de ces données après leur transfert vers le rendu graphique.",
         [clip("map", 1.0), code("src/gallery.rs", "/// Les grandes images ne laissent rien", 27, ("if let Some(image) = images", 5), 1.6)]),
        ("Et lorsque l’image est nécessaire à nouveau, elle peut être rechargée.", [clip("memoir", 2.0)]),
        ("J’ai également optimisé la gestion des composants, pour éviter de les modifier lorsque leur valeur n’a pas réellement changé. Ça peut sembler être un petit détail, mais cela évite du travail inutile au moteur.",
         [code("src/boss.rs", "visibility.set_if_neq(Visibility::Hidden);", 22, ("visibility.set_if_neq(Visibility::Hidden);", 1), 1.5), clip("queen", 6.0)]),
        ("Enfin, j’ai créé un tableau de diagnostic qui me permet de surveiller beaucoup de choses : les FPS[èf pé èss], le temps de rendu, le processeur, la mémoire, les entités, et même les systèmes les plus coûteux du jeu.",
         [clip("diagnostic", 2.0)]),
        ("L’objectif, c’est de pouvoir identifier plus facilement les problèmes, et continuer à améliorer les performances.",
         [code("src/diagnostic.rs", "impl Plugin for DiagnosticPlugin", 24)]),
    ]),
    ("DES GRAPHISMES EN PYTHON", [
        ("Un autre aspect assez particulier de Kitsu, c’est que je réalise mes assets graphiques avec Python.",
         [duo("generate_bomber.py", "def bomb(", ["bomber.png", "bomb.png"])]),
        ("J’utilise des scripts pour créer et générer les différents éléments visuels du jeu : les sprites, les décors, les animations, et certains effets graphiques.",
         [duo("generate_hero.py", "def ", ["hero.png"]), duo("generate_bosses.py", "def ", ["bosses.png"])]),
        ("Cela me permet d’automatiser beaucoup de choses, et de garder une certaine cohérence visuelle.",
         [duo("generate_foes.py", "def ", ["foes.png"])]),
        ("Je peux aussi modifier rapidement certains paramètres, et régénérer les éléments sans devoir tout refaire manuellement.",
         [duo("generate_mole.py", "def ", ["mole.png"])]),
        ("C’est une manière de travailler qui me plaît beaucoup, parce que je peux vraiment construire l’identité graphique de Kitsu à ma façon.",
         [clip("island", 0.8), clip("abyss", 1.0)]),
    ]),
    ("UNE IDENTITÉ SONORE UNIQUE", [
        ("Pour les sons, j’utilise également Python.", [code("generate_sounds.py", "def tone(", 20)]),
        (None, listen(("coin", "PIÈCE"), ("jump", "SAUT"), ("dash", "DASH"), ("boing", "RESSORT"), ("medal", "GROSSE PIÈCE"), seconds=7.5)),
        ("Je veux que Kitsu ait une véritable identité sonore, avec des bruitages reconnaissables et une ambiance musicale qui lui soit propre.",
         [code("generate_sounds.py", "def boing(", 20), clip("notes", 0.5)]),
        ("Un peu comme dans les jeux Mario, où certains sons sont immédiatement reconnaissables, j’aimerais que les joueurs puissent identifier Kitsu simplement en entendant quelques notes ou certains bruitages.",
         [clip("medal", 0.2), clip("notes", 2.5), clip("bricks", 1.2)]),
        ("Je travaille aussi sur un système de musiques dynamiques. Par exemple, la musique peut changer selon la situation : une couche sonore supplémentaire peut apparaître lorsqu’un danger approche, ou lorsque l’action s’intensifie.",
         [code("src/muffle.rs", "/// Les couches d'une musique", 24, ("/// Des tambours", 4)), clip("woods", 1.0)]),
        ("Et sous l’eau, le son est filtré pour donner une véritable sensation d’immersion.", [clip("abyss", 0.4)]),
        (None, layers(13.5)),
        ("Le but, c’est que le son accompagne vraiment le gameplay, et participe à l’ambiance du jeu.", [clip("snowball", 7.0)]),
    ]),
    ("UN GAMEPLAY VARIÉ", [
        ("Côté gameplay, Kitsu possède déjà pas mal de mouvements et de mécaniques.", [clip("rope", 0.4), clip("clouds", 1.5)]),
        ("On retrouve notamment le dash, le wall-jump[wall jump], la glissade, ou encore les attaques plongeantes.",
         [clip("meadow", 1.3), clip("wall", 0.4), clip("slide", 0.8), clip("pound", 0.5)]),
        ("Mais ce n’est pas tout !", [clip("crate", 1.0)]),
        ("Le joueur pourra aussi utiliser différents pouvoirs, comme le feu, les éclairs, les ailes, les bulles, ou encore l’étoile.",
         [clip("fire", 1.3), clip("thunder", 2.6), clip("wings", 0.8), clip("bubble", 0.5), clip("star", 0.5)]),
        ("Et il y a même une transformation en loup géant !", [clip("wolf", 0.4)]),
        ("Je veux que chaque pouvoir apporte quelque chose de différent, et permette de découvrir de nouvelles façons de progresser dans les niveaux.",
         [clip("gobble", 1.0), clip("ring", 0.5)]),
        ("Il y a également plusieurs types d’ennemis.", [clip("ball", 0.5)]),
        ("Par exemple, le blaireau artificier peut lancer des bombes, que le joueur peut récupérer et lui renvoyer.", [clip("badger", 2.5)]),
        ("On retrouve aussi la Taupinouille, une petite taupe qui se cache sous terre avant de surgir pour poursuivre Kitsu.", [clip("mole", 2.0)]),
        ("Et bien sûr, il y aura plusieurs boss, avec leurs propres mécaniques et leurs propres défis.",
         [clip("scarab", 9.5), clip("kraken", 7.0), clip("captain", 5.5)]),
    ]),
    ("UN ÉDITEUR DE NIVEAUX COMPLET", [
        ("L’une des fonctionnalités dont je suis particulièrement fier, c’est l’éditeur de niveaux intégré directement au jeu.", [clip("editor", 0.5)]),
        ("Je ne voulais pas simplement créer un petit outil permettant de placer quelques blocs.", [clip("editor", 3.0)]),
        ("J’ai voulu construire un véritable éditeur, avec différents outils : pinceau, rectangle, remplissage, sélection…", [clip("tools", 0.5)]),
        ("On peut placer des blocs, des ennemis, des mécanismes, des portes secrètes, des tuyaux, des caisses, des poulies, et bien d’autres éléments.", [clip("families", 0.5)]),
        ("Il est également possible de créer des passages cachés, des faux murs, des obstacles et des éléments interactifs.",
         [clip("fake", 0.7), clip("pipe", 0.9), clip("slabs", 0.6)]),
        ("Et surtout, on peut tester directement son niveau depuis l’éditeur.", [clip("editor", 5.0)]),
        ("J’ai aussi développé un système de vérification, qui permet notamment de contrôler si les objets à récupérer sont accessibles, et si le niveau peut réellement être terminé.",
         [clip("check", 0.5), code("src/solver.rs", "fn every_item_can_be_taken", 24)]),
        ("L’idée, à terme, c’est aussi de permettre aux joueurs de créer leurs propres niveaux, et de les partager avec d’autres personnes, grâce à un format de fichier dédié.", [clip("levels", 0.8)]),
    ]),
    ("UN PROJET QUI PREND DE L'AMPLEUR", [
        ("Au fil du développement, Kitsu a énormément grandi.", [clip("map", 1.5)]),
        ("Le jeu prévoit environ quinze mondes, plusieurs boss, de nombreuses grosses pièces à collectionner, des passages secrets, et même des niveaux cachés.",
         [clip("moon", 0.8), clip("castle", 1.0), clip("jelly", 4.3), clip("medal", 0.2), clip("pipe", 2.8), clip("rope", 1.0)]),
        ("Il y a aussi une boutique de cosmétiques, des compagnons, beaucoup d’effets visuels, et différents environnements avec leurs propres ambiances.",
         [clip("shop", 1.5), clip("look_pirate", 0.5), clip("look_tails", 0.5), clip("factory", 1.5)]),
        ("J’ai également travaillé sur de nombreux effets : la météo, les particules, les éclairages, les animations, et les effets de caméra.",
         [clip("ice", 2.5), clip("tower", 3.5), clip("neon", 1.5), clip("tree", 5.4)]),
        ("J’essaie vraiment de faire en sorte que chaque monde ait sa propre personnalité, et que le joueur ait toujours quelque chose à découvrir.",
         [clip("candy", 1.0), clip("island", 2.0), clip("woods", 2.0)]),
    ]),
    (None, [
        ("Évidemment, tout ça représente énormément de travail.", [clip("galleon", 1.5)]),
        ("Il y a des bugs, des problèmes techniques, des fonctionnalités à recommencer, et parfois des choses qui ne fonctionnent absolument pas comme prévu.",
         [code("src/solver.rs", "fn no_hideout_is_a_trap", 24), clip("fall", 0.3)]),
        ("Mais c’est aussi ça, le développement d’un jeu vidéo.", [code("generate_bosses.py", "def ", 24)]),
        ("Je suis vraiment heureux de voir jusqu’où ce projet a pu évoluer depuis mes débuts.", [clip("tanuki", 0.5)]),
        ("Ce qui était au départ une envie de créer mon propre jeu est devenu un projet de plus en plus ambitieux, dans lequel j’investis énormément de temps et de passion.",
         [clip("lava", 0.6), clip("clouds", 2.0)]),
        ("Kitsu est encore en développement, et il reste beaucoup de choses à faire. Mais j’espère sincèrement qu’un jour, vous pourrez tous découvrir le jeu, et partir à l’aventure avec ce petit renard.",
         [clip("desert", 1.5), clip("snail", 0.8)]),
        # La page Steam n'est pas encore en ligne au 2027-01-02.
        ("Et si vous voulez vraiment m’aider, ajoutez Kitsu à votre liste de souhaits sur Steam[Stim], dès que la page sera en ligne. Pour un petit jeu indépendant, ça change tout !",
         [("steam", 1.0)]),
        ("Si le projet vous plaît, n’hésitez pas à vous abonner pour suivre son évolution, parce que je compte vous partager régulièrement les nouveautés et les coulisses du développement !",
         [clip("hills", 0.8), clip("look_rainbow", 0.4)]),
        ("Merci d’avoir regardé cette vidéo, et à très bientôt !", [clip("whale", 1.0)]),
        ("Ce n’est pas juste un jeu que je suis en train de développer… c’est un rêve que je suis en train de construire, petit à petit.",
         [clip("sunset", 0.5), ("title", 1.0)]),
    ]),
]


def chapters(language):
    """Les chapitres, dans cette langue."""
    if language == "fr":
        return CHAPTERS
    from english import LINES, TITLES, WORDS

    def change(part):
        if isinstance(part, tuple):
            return tuple(change(piece) for piece in part)
        return WORDS.get(part, part) if isinstance(part, str) else part

    lines = iter(LINES)
    made = [(title, [(text and next(lines), change(what) if isinstance(what, tuple) else [change(part) for part in what])
                     for text, what in scenes])
            for title, (_, scenes) in zip(TITLES, CHAPTERS)]
    assert next(lines, None) is None, "trop de phrases en anglais"
    return made
