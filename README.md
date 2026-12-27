<div align="center">

<img src="icon/icon.png" width="180" alt="L'icône de Kitsu : un renard avec une écharpe bleue">

# Kitsu et les 15 mondes

**Un jeu de plateforme en pixel art, écrit en Rust avec [Bevy](https://bevy.org).**

Cours, saute et glisse avec Kitsu, le petit renard à l'écharpe bleue,<br>
de sa prairie jusqu'au galion du capitaine pirate.

</div>

![Kitsu face à Kuro, avec la Flamme bleue](docs/cover.png)

![La carte des mondes](docs/carte.png)

## Le jeu

- 📖 **Une histoire en images** : Kuro a volé la Flamme bleue, à toi de la ramener. Avec une vraie fin, un générique… et une fin secrète.
- 🎚️ **Trois difficultés** : facile, moyen ou difficile, à changer quand on veut.
- 🗺️ **15 mondes sur une carte** où Kitsu marche d'un niveau à l'autre : lave, pyramides, bois hanté, lune, bonbons, abysses, ville néon…
- 🦊 **Des mouvements qui s'enchaînent** : glissade dans les pentes, saut contre les murs, dash à recharger avec des flammes bleues, et briques à casser d'un coup de tête ou d'une attaque vers le bas.
- 🔥 **Trois pouvoirs** : le feu de renard à lancer, la ronde de flammes qui protège, et l'éclair qui frappe tout l'écran. Quand Kitsu en prend un, le jeu se fige un instant : il brandit le bonus et grossit en clignotant.
- 🌕 **Une pleine lune** qui change Kitsu en loup géant : il renverse les ennemis, casse les briques en courant, gobe les monstres, et encaisse un coup sans perdre de vie.
- 🪨 **Des golems** : leurs pierres roulent vers toi, saute par-dessus, puis saute-leur deux fois sur la tête.
- 🐢 **Des tortues** : saute dessus, puis pousse leur carapace pour faucher les ennemis et casser des briques.
- 👑 **6 boss**, chacun avec sa façon d'être battu.
- 🚩 **Un drapeau à attraper le plus haut possible** : de 1 pièce, à pied, jusqu'à 10 tout en haut du mât.
- 💎 **Des salles secrètes** cachées sous les niveaux.
- 🎩 **Une boutique** : chapeaux, manteaux, bottes, écharpes, pelages, et des compagnons qui te suivent partout.
- 🚪 **Une forêt sans lumière**, derrière une porte du bois hanté : seuls les yeux des animaux y brillent.
- 🏮 **La cale du galion**, derrière une porte sur le pont : des rats, des lanternes et des gemmes.
- 🛠️ **Un [éditeur de niveaux](#léditeur-de-niveaux)** : dessine les tiens avec tout ce que contient le jeu, essaie-les d'une touche et partage-les.
- 🗼 **Des tours à grimper**, jusqu'à cinq écrans de haut, dans cinq des mondes.
- 🪙 **45 grosses pièces** à dénicher, trois par niveau, avec une tenue de légende pour qui les trouve toutes.
- 🏆 **40 succès** et un chrono pour battre tes records.
- 📊 **Une page de statistiques** : temps de jeu, sauts, ennemis battus, morts, et bien plus.
- 🎵 **Une musique différente** dans chaque niveau, et une autre, pleine de questions, dans les souterrains.
- 🎮 **Clavier ou manette** Xbox et PlayStation, avec toutes les touches réglables.
- ⚙️ **Des réglages très complets** : FSR 1, anticrénelage, lueurs, filtre écran cathodique, limite de FPS, ralenti, filtres pour daltoniens…
- 🌍 En **français** et en **anglais**.

## En images

| | |
|:---:|:---:|
| ![Le royaume des nuages](docs/nuages.png)<br>Le royaume des nuages | ![La dimension néon](docs/neon.png)<br>La dimension néon |
| ![Le bois hanté et sa porte](docs/bois.png)<br>Le bois hanté et sa porte | ![Les abysses](docs/abysses.png)<br>Les abysses |
| ![Le pays des bonbons](docs/bonbons.png)<br>Le pays des bonbons | ![La grotte de lave](docs/grotte.png)<br>La grotte de lave |
| ![Le pic gelé](docs/glace.png)<br>Le pic gelé | ![L'île au trésor](docs/ile.png)<br>L'île au trésor |
| ![Le galion pirate](docs/galion.png)<br>Le galion pirate | ![La grande tour du château](docs/tour.png)<br>La grande tour du château |
| ![Le combat contre Kuro](docs/kuro.png)<br>Le combat contre Kuro | ![La boutique](docs/boutique.png)<br>La boutique |

## Les touches

| Action | Clavier | Manette PlayStation | Manette Xbox |
|---|---|---|---|
| Marcher | `Q` `D` ou `←` `→` | Stick gauche ou croix | Stick gauche ou croix |
| Sauter | `Espace` ou `↑` | ✕ | A |
| Dash | `E` | ▢ | X |
| Attaque vers le bas (en l'air) | `S` ou `↓` | ◯ | B |
| Lancer le feu (avec le pouvoir) | `F` | R1 | RB |
| Prendre une porte | `Z` | △ | Y |
| Gober un monstre (en loup) | `C` | L1 | LB |
| Recommencer le niveau | `R` | | |
| Pause | `Échap` | Options | Menu |

Pour sauter contre un mur, laisse-toi glisser dessus et saute. Les actions se
changent dans **Réglages**, dont les onglets se parcourent avec `Tab` (ou L1 et R1).

## L'éditeur de niveaux

**Éditeur**, à l'accueil, ouvre **Mes niveaux**. Tout se fait à la souris et au clavier,
ou entièrement à la manette.

### Mes niveaux

![Mes niveaux](docs/mes-niveaux.png)

Chaque niveau a une carte avec son image, son monde et sa longueur. Le dernier modifié
est en premier, et `Tab` (ou L1 et R1) change de page.

- **Nouveau** : un niveau vide, prêt à dessiner.
- **Copier un niveau** : pars d'une copie d'un des 15 niveaux du jeu.
- **Importer** : ajoute le niveau d'un ami.

Choisis un niveau pour ouvrir sa fiche : ce qu'il contient, une vue de tout le niveau, et
de quoi le **modifier**, le **jouer**, le **partager**, le **dupliquer** ou le **supprimer**.

### Dessiner

![L'éditeur de niveaux](docs/editeur.png)

Les outils sont rangés par onglets :

| Onglet | Ce qu'on y trouve |
|---|---|
| **Sol** | Sol, briques, tuyaux, glace, ressorts, tapis roulants, pentes |
| **Plateformes** | Mobiles, fragiles ou clignotantes, nuages, cordes où se balancer |
| **Ennemis** | Marcheurs, volants, tortues, golems, requins, piranhas, plantes des tuyaux… |
| **Pièges** | Lave, piques, scies, presses, lasers, canons, mines, geysers… |
| **Surprises** | Les blocs `?`, avec le bonus de ton choix. Le violet en donne un au hasard à chaque partie |
| **Bonus** | Pièces, gemmes, grosses pièces (trois au maximum), cœurs et pouvoirs |
| **Parcours** | Départ, points de passage, drapeau d'arrivée, décor |
| **Zones** | Boss avec leur arène, portails, portes, tours à grimper |

Certains outils n'existent que dans leur monde. Un boss grisé ne vit pas dans celui-ci :
le calmar géant est réservé à l'océan, et les autres boss n'y vont pas. Une porte a deux
bouts, s'ouvre avec la touche des portes et marche dans les deux sens.

Et quatre façons de s'en servir :

- **Pinceau** : dessine case par case. Un bonus posé sur un bloc `?` va dedans.
- **Rectangle** : remplit tout un cadre.
- **Remplir** : remplit une zone fermée, ou remplace des cases pareilles qui se touchent.
- **Sélection** : trace un cadre autour d'un morceau, puis :
  - **attrape-le** pour le déplacer. Le départ, le drapeau et les portails suivent, mais
    pas les boss ;
  - **retourne-le**, la gauche à droite. Les pentes, les tapis et les canons changent de sens ;
  - **copie-le**, **coupe-le**, **vide-le**, ou **colle-le** ailleurs, même dans un autre
    niveau. Un morceau se retourne aussi juste avant d'être collé.

Pour aider :

- **La pipette** reprend l'outil de ce qui est déjà posé.
- **Tes 5 derniers outils** restent à portée de main, à gauche de **Pinceau**. Chacun garde
  sa place tant que tu t'en sers.
- **Le cadre devient rouge** là où le pinceau, un boss ou un morceau déplacé serait refusé.
- **La mini-carte**, en haut, montre tout le niveau. Clique dessus ou glisse pour t'y déplacer.
- **Annuler** revient jusqu'à 100 changements en arrière.
- Le niveau **s'enregistre tout seul**.

### Les touches de l'éditeur

| Action | Souris et clavier | Manette PlayStation | Manette Xbox |
|---|---|---|---|
| Poser | Clic gauche | ✕ | A |
| Effacer | Clic droit | ▢ | X |
| Bouger le curseur | Souris | Stick gauche ou croix | Stick gauche ou croix |
| Se déplacer dans le niveau | Molette, flèches, `Z` `Q` `S` `D`, clic du milieu ou mini-carte | Stick droit (enfoncé : plus vite) | Stick droit (enfoncé : plus vite) |
| Zoomer | `Ctrl` + molette | Stick droit, haut et bas | Stick droit, haut et bas |
| Pipette | `Alt` + clic | L3 | Clic du stick gauche |
| Reprendre un des derniers outils | `1` à `5` | Leur bouton | Leur bouton |
| Outil d'à côté | | L1, R1 | LB, RB |
| Aller aux outils | | △ | Y |
| Aller aux boutons du haut | | Create | Affichage |
| Annuler | `Ctrl` + `Z` | L2 | LT |
| Rétablir | `Ctrl` + `Y` ou `Ctrl` + `Maj` + `Z` | R2 | RT |
| Copier, couper, coller | `Ctrl` + `C`, `X`, `V` | Boutons de **Sélection** | Boutons de **Sélection** |
| Retourner | `R` | Bouton de **Sélection** | Bouton de **Sélection** |
| Vider la sélection | `Suppr` | Bouton de **Sélection** | Bouton de **Sélection** |
| Tester depuis le départ | `Tab` | Options | Menu |
| Tester depuis le curseur | `Maj` + `Tab` | Bouton **D'ici** | Bouton **D'ici** |
| Revenir de l'essai | `Tab` | Create | Affichage |
| Fermer, renoncer | `Échap` | ◯ | B |

Sur Mac, `Cmd` remplace `Ctrl`. Quand il n'y a plus rien à fermer, `Échap` ramène à
**Mes niveaux**.

### Les réglages d'un niveau

- **Nom** : au clavier, ou avec le clavier à l'écran à la manette.
- **Monde** : 14 décors, chacun avec son sol, ses ennemis et sa musique. On nage dans
  l'océan, et on saute plus haut dans l'espace.
- **Longueur** : de 50 à 800 cases.
- **Hauteur** : pour monter le plafond de tout le niveau.
- **L'écran avance** : tout seul, lentement, normalement ou vite.
- **Zone sombre** : une salle sans lumière au bout du niveau, courte, moyenne ou longue.

### Essayer

- **Tester** lance le niveau tout de suite, depuis le départ ou depuis l'endroit de ton
  choix (**D'ici**). Au retour, ton **trajet** est dessiné en rose, avec une croix rouge à
  chaque mort. Pratique pour régler un saut.
- **Faisable ?** fait chercher un chemin jusqu'au drapeau par un joueur automatique, et le
  dessine. S'il n'en trouve pas, il montre où il bloque. Il ne combat pas les boss.

### Partager

**Partager** crée un fichier `.kitsu` dans Téléchargements. Pour jouer au niveau d'un ami,
mets son fichier au même endroit puis choisis **Importer**, ou dépose-le sur la fenêtre de
**Mes niveaux**.

Ces niveaux ne rapportent ni pièces ni succès.

## Lancer le jeu

Il faut [Rust](https://rustup.rs) :

```sh
git clone https://github.com/FrQuentin/platformer.git
cd platformer
cargo run --release
```

La première fois, la compilation prend plusieurs minutes : Bevy est un gros moteur.

### L'application pour macOS

```sh
./make_app.sh
```

Le script fabrique `target/Kitsu.app`, avec son icône, pour les Mac Apple (M1 et
après) et Intel. Glisse-la dans **Applications** et c'est prêt. Il fabrique aussi
`target/Kitsu-Mac.zip`, à mettre en ligne.

### La version Windows

Sur GitHub : onglet **Actions** → **Windows** → **Run workflow**. À la fin, télécharge
`Kitsu-Windows` en bas de la page, décompresse-le et lance `kitsu.exe`.

## Comment c'est fait

| | |
|---|---|
| `src/` | Le code du jeu |
| `assets/levels/` | Les niveaux, en JSON : chaque caractère est une case |
| `assets/map.json` | Le chemin de la carte |
| `generate_*.py` | Les scripts qui dessinent les images et composent les sons |

Les images, les musiques et les bruitages sont **générés par du code Python**.
Pour les refaire, il faut `pip install pillow numpy`, et `ffmpeg` pour les sons.

Le dossier `docs/itch/` contient les images de la page itch.io : la couverture, faite
par `generate_cover.py`, et des captures en anglais.

Pour créer un niveau, tous les symboles sont expliqués au-dessus de `LevelFile` dans
[`src/level.rs`](src/level.rs).

```sh
cargo test
```

Les tests comprennent un petit **robot qui joue aux niveaux** : il vérifie que chacun
peut être fini, et que toutes les pièces peuvent être ramassées.

## Crédits

- Moteur : [Bevy](https://bevy.org)
- Mise à l'échelle : [AMD FidelityFX FSR 1](https://github.com/GPUOpen-Effects/FidelityFX-FSR),
  sous licence MIT (traduit dans `assets/shaders/screen.wgsl`)
- Police : [Jersey 10](https://fonts.google.com/specimen/Jersey+10), sous
  [licence OFL](assets/fonts/Jersey10-OFL.txt)
