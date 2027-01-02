<div align="center">

<img src="icon/icon.png" width="140" alt="L'icône de Kitsu : un renard avec une écharpe bleue">

# Kitsu et les 15 mondes

**Un jeu de plateforme en pixel art, écrit en Rust avec [Bevy](https://bevy.org).**

[Le jeu](#le-jeu) · [Les mondes](#les-mondes) · [Les touches](#les-touches) · [L'éditeur](#léditeur-de-niveaux) · [Installer](#installer) · [Sous le capot](#sous-le-capot)

<img src="docs/cover.png" width="720" alt="Kitsu face à Kuro, avec la Flamme bleue">

</div>

Kuro a volé la Flamme bleue. Cours, saute et glisse avec Kitsu, le petit renard à
l'écharpe bleue, de sa prairie jusqu'au galion du capitaine pirate, pour la ramener.

## Le jeu

**L'aventure**
- **15 mondes** reliés par une grande carte en relief, avec 6 boss et une histoire en images.
- **45 grosses pièces** bien cachées. Trouve-les toutes, et un portail s'éveille…
- **Des tuyaux secrets** dans 12 niveaux : un petit éclat les trahit. La plupart mènent à
  une salle au trésor sous le sol…
- **Des dalles anciennes** qui font apparaître des plateformes pour quelques secondes. Parfois,
  l'une mène à la suivante, et l'ordre compte.
- **Des coraux** de toutes les couleurs au fond des abysses et de la mer autour de l'île, qui se balancent
  dans le courant.
- **Un galion qui a pris l'eau** : voiles trouées, planches rafistolées, bernacles, et des algues échouées
  qui pendent du pont.
- **Des portes qui s'ouvrent vraiment** : battant, double battant ou panneaux qui coulissent, selon le
  monde. Kitsu y entre, et elles se referment derrière lui.
- **Des murs qui n'en sont pas** : une étincelle, une pièce qui mène droit dans la pierre… Aucun
  n'est noté sur la carte.
- **5 niveaux cachés** au bout de certains tuyaux, dans le même monde que leur niveau, avec
  leurs propres pièges et un trésor à la fin.
- **Des coupes de bronze, d'argent et d'or** à gagner dans chaque niveau caché, et un podium
  pour les exposer.
- **Des blocs `?`** d'où la pièce ou le bonus saute, tombe par terre et roule un peu avant de
  s'arrêter, jamais dans un trou ni sur un piège.
- **Des blocs de note** qui s'enfoncent sous tes pas et jouent « Au clair de la lune ». Saute
  juste en retombant dessus pour rebondir bien plus haut.
- **Ton fantôme de course** : dans un niveau déjà fini, ta course la plus rapide rejoue à côté de toi, en
  transparence. Ça se coupe dans les réglages.
- **44 succès**, des chronos à battre et un carnet de statistiques.
- **Le carnet de souvenirs de Kitsu**, dans le menu principal et en pause : une page illustrée par monde fini, où
  il raconte son voyage à sa façon, selon tes exploits. Et quelques pages secrètes…
- **Un castor bûcheron**, dans les collines : du haut de sa pente, il pousse vers toi un tronc géant. Saute
  par-dessus, ou brise-le d'un dash !
- **Une boule de neige géante** au sommet du pic gelé : dès que tu la dépasses, elle dévale la pente derrière toi
  et grossit, grossit…
- **De la lave qui monte** dans la grande tour de la grotte : elle grimpe derrière toi, d'autant plus vite que tu
  prends de l'avance.
- **Un broyeur affamé** dans l'usine : un tapis t'y entraîne pendant que la ferraille te fonce dessus, puis un
  autre t'emporte sous les presses vers le suivant
- **Un arbre géant qui ronfle** dans le bois hanté : passe à côté, et il se réveille, te poursuit et fait jaillir
  ses racines devant toi. Rien ne l'arrête… sauf un passage trop étroit.
- **Des ennemis qui ont leur vie** : tant qu'ils ne t'ont pas vu, ils font la sieste, se disputent ou
  jouent au ballon.
- **Des ennemis qui prennent peur** : bats-en deux coup sur coup, et ceux qui te voient reculent ou
  tremblent sur place, le temps que ta série s'arrête. Les plus coriaces, eux, ne bronchent pas.
- **Une musique qui réagit** : des tambours et des cordes s'ajoutent quand le danger approche ou face
  à un boss, des cuivres quand il devient furieux, et des clochettes pendant une série d'ennemis battus.
- **Une fanfare** quand un boss est battu, et une autre, façon chant de marins, pour le capitaine.
- **Une musique qui s'efface** un instant quand tu prends un coup ou trouves une grosse pièce.
- **Une ambiance par monde** : les oiseaux de la prairie, les gouttes de la grotte, les machines de l'usine,
  les vagues et les mouettes de l'île…
- **Des pas qui changent avec le sol** : l'herbe, la pierre, le sable, la neige, la glace, le métal, le bois et les
  nuages ont chacun leur bruit.
- **Le son à gauche ou à droite** : au casque, on entend de quel côté arrive un canon, un ennemi ou un boss.
- **De l'écho** : dans la grotte, le château et les souterrains, chaque bruit résonne contre les murs.
- **Des petites phrases** : de temps en temps, Kitsu et les 42 familles d'ennemis disent un mot dans
  une bulle, selon ce qui leur arrive. Ça se coupe dans les réglages.
- **Le feu et les explosions** noircissent le sol : une braise s'y éteint, puis la suie s'efface.
- **Une petite fleur** pousse là où Kitsu meurt souvent ; à force, c'est tout un bouquet.
- **La météo** : Kitsu plisse les yeux face au vent de sable, et attrape parfois un flocon sur sa langue.
- **Le souffle** : après une longue course, Kitsu s'arrête les mains sur les genoux, la langue pendante.
- **Les murs** : arrêté tout contre, il y pose une patte.
- **Les lanternes et les chaînes** pendues aux plafonds se balancent et cliquettent quand Kitsu passe dessous en dash.
- **Les petites bêtes** : des lézards dans le désert, des crabes minuscules sur l'île et des souris dans le château filent dans leur trou quand Kitsu arrive, puis passent la tête pour voir s'il est parti.
- **Les flaques** : dans la grotte et la ville néon, le monde se reflète à l'envers, et les pas font des ronds dans l'eau.
- **Il fredonne** : s'il attend, Kitsu chantonne la musique du niveau, et de petites notes s'envolent.
- **Des avis de recherche** signés Kuro : Kitsu y porte sa tenue du moment, et la prime monte de monde en monde.
- **Barnabé, l'escargot voyageur** : le plus lent des animaux, et toujours arrivé avant toi. Il se souvient de
  vos rencontres, et a son avis sur tes exploits. Près de sa lanterne, personne ne peut te blesser.
  Une fois l'aventure finie, il s'installe près du feu de l'accueil.
- **3 difficultés**, à changer quand tu veux.
- **Une petite leçon** au premier lancement : Barnabé t'apprend chaque mouvement. Elle se refait
  depuis **Nouvelle partie**, avec **Apprendre à jouer**.

**Kitsu**
- **Des mouvements qui s'enchaînent** : dash, saut contre les murs, glissade dans les pentes, attaque vers le bas, cordes où se balancer, plantes à grimper, plateformes à poulie, caisses à porter.
- **Des pouvoirs** : feu de renard, ronde de flammes, éclair, ailes, bulle, étoile.
- **La pleine lune** le change en loup géant, qui renverse et gobe les monstres.
- **Le tanuki** sort d'un œuf, parfois caché dans un bloc `?` ou un bloc mystère : saute sur
  son dos. Garde la touche de saut pour planer, et écrase les hérissons sans te blesser : au
  bout de 10, tu gagnes le succès « À dos de tanuki ». S'il prend un coup, rattrape-le vite !
  Il existe en 6 couleurs : les taches de l'œuf annoncent la sienne. Monte-les toutes pour
  le succès « Toute la famille » : dans l'écran des succès, les œufs restés dans l'ombre sont
  les couleurs qui te manquent.
- **50 articles à la boutique** : chapeaux, manteaux, bottes, écharpes, pelages et compagnons.

**Le confort**
- **Clavier ou manette** Xbox et PlayStation, avec des touches réglables et des vibrations.
  Passe de l'un à l'autre quand tu veux : les aides à l'écran montrent les touches de celui que
  tu utilises.
- **La lumière de la manette PS5** suit l'aventure, sur Mac et Windows : bleue d'habitude, rouge au dernier cœur,
  dorée avec l'étoile.
- **Des sous-titres d'action** pour les joueurs sourds et malentendants : attaques,
  projectiles, pièges et secrets s'écrivent à l'écran, avec leur direction.
- **De vraies lumières** : la lave, les lasers, les néons et les flammes éclairent les murs, qui font
  de l'ombre. Ça se coupe dans les réglages.
- **Des réglages complets** : graphismes, vitesse du jeu, filtres pour daltoniens…
- En **français** et en **anglais**, sur **Mac**, **Windows** et **Linux**.

![La carte des 15 mondes](docs/carte.png)

## Les mondes

| | | |
|:---:|:---:|:---:|
| ![Un golem dans la grotte de lave](docs/grotte.png)<br>La grotte de lave | ![Un pingouin sur le pic gelé](docs/glace.png)<br>Le pic gelé | ![Kitsu en loup dans le bois hanté](docs/bois.png)<br>Le bois hanté |
| ![Kitsu vole au-dessus des nuages](docs/nuages.png)<br>Le royaume des nuages | ![Des oursons au pays des bonbons](docs/bonbons.png)<br>Le pays des bonbons | ![Kitsu nage entre les méduses](docs/abysses.png)<br>Les abysses |
| ![La ville de la dimension néon](docs/neon.png)<br>La dimension néon | ![Une baleine près de l'île au trésor](docs/ile.png)<br>L'île au trésor | ![Le pont du galion pirate](docs/galion.png)<br>Le galion pirate |

| | |
|:---:|:---:|
| ![Le combat contre Kuro](docs/kuro.png)<br>Le combat contre Kuro | ![La boutique](docs/boutique.png)<br>La boutique |

## Les touches

![La leçon de Barnabé : il montre la touche pour casser les briques](docs/lecon.png)

Au premier lancement, la leçon de Barnabé te les apprend une par une.

| Action | Clavier | PlayStation | Xbox |
|---|:---:|:---:|:---:|
| Marcher | `Q` `D` ou `←` `→` | Stick gauche ou croix | Stick gauche ou croix |
| Sauter | `Espace` ou `↑` | ✕ | A |
| Grand rebond, en retombant sur un bloc de note | `Espace` ou `↑` | ✕ | A |
| Dash | `E` | ▢ | X |
| Monter ou descendre à une corde | `Z`, `S` ou `↓` | Stick gauche ou croix, haut et bas | Stick gauche ou croix, haut et bas |
| Attaque vers le bas, en l'air | `S` ou `↓` | ◯ | B |
| Ramasser, puis lancer une carapace | `S` ou `↓` | ◯ | B |
| Lancer le feu, avec le pouvoir | `F` | R1 | RB |
| Entrer dans un tuyau, debout dessus | `S` ou `↓` | ◯ ou bas | B ou bas |
| Prendre une porte, descendre du tanuki | `Z` | △ | Y |
| Gober un monstre, en loup | `C` | L1 | LB |
| Recommencer le niveau | `R` | | |
| Pause | `Échap` | Options | Menu |

Les actions se changent dans **Réglages**.

## L'éditeur de niveaux

![L'éditeur de niveaux](docs/editeur.png)

Dessine tes niveaux avec tout ce que contient le jeu, à la souris ou à la manette.
Cache un autre niveau dans le tien, au bout d'un tuyau secret.
Essaie-les d'une touche, demande au robot s'ils sont faisables, puis partage-les dans un
fichier `.kitsu`.

**[Lire le guide de l'éditeur →](docs/editeur.md)**

## Installer

### Depuis le code

Il faut [Rust](https://rustup.rs). La première compilation prend plusieurs minutes. Sur
Ubuntu et Debian, installe d'abord : `sudo apt install build-essential pkg-config
libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`.

```sh
git clone https://github.com/FrQuentin/platformer.git
cd platformer
cargo run --release
```

### Fabriquer l'application

- **Mac** : `./make_app.sh` crée `target/Kitsu.app`, pour les Mac Apple et Intel, et
  `target/Kitsu-Mac.zip`, à mettre en ligne.
- **Windows** : sur GitHub, onglet **Actions** → **Windows** → **Run workflow**, puis
  télécharge `Kitsu-Windows` en bas de la page.
- **Linux** : pareil, avec **Actions** → **Linux** et `Kitsu-Linux`. Pour jouer, décompresse
  `Kitsu-Linux.tar.gz` et lance `Kitsu/kitsu`.
- **Steam** : succès et sauvegardes en ligne, en préparation. Tout est dans
  [`docs/steam.md`](docs/steam.md).

## Si le jeu plante

Il note l'erreur dans `crash.log`, avec la version, le niveau et l'endroit. Rien n'est envoyé :
joins ce fichier à ton message. Il est dans :

- **Windows** : `%APPDATA%\Kitsu`, à coller dans la barre d'adresse de l'Explorateur
- **Mac** : `~/Library/Application Support/Kitsu`, avec **Aller** → **Aller au dossier…** dans le Finder
- **Linux** : `~/.local/share/kitsu`

## Sous le capot

| | |
|---|---|
| `src/` | Le code du jeu |
| `assets/levels/` | Les niveaux, en JSON : chaque caractère est une case |
| `generate_*.py` | Les scripts qui dessinent les images et composent les sons |
| `docs/` | Le guide de l'éditeur, celui de Steam et les captures |

- **Tout est généré par du code** : images, musiques et bruitages sortent de scripts
  Python. Pour les refaire : `pip install pillow numpy soundfile`.
- **Un robot joue aux niveaux** : `cargo test` vérifie que chacun peut être fini, et que
  toutes ses pièces peuvent être ramassées, et qu'on ne reste coincé dans aucune cachette. Il
  traverse aussi les niveaux cachés.
- **Les symboles des niveaux** sont expliqués au-dessus de `LevelFile`, dans
  [`src/level.rs`](src/level.rs).

## Crédits

- Moteur : [Bevy](https://bevy.org)
- Mise à l'échelle : [AMD FidelityFX FSR 1](https://github.com/GPUOpen-Effects/FidelityFX-FSR), sous licence MIT
- Police : [Jersey 10](https://fonts.google.com/specimen/Jersey+10), sous [licence OFL](assets/fonts/Jersey10-OFL.txt)
