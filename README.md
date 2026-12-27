<div align="center">

<img src="icon/icon.png" width="180" alt="L'icône de Kitsu : un renard avec une écharpe bleue">

# Kitsu et les 15 mondes

**Un jeu de plateforme en pixel art, écrit en Rust avec [Bevy](https://bevy.org).**

Cours, saute et glisse avec Kitsu, le petit renard à l'écharpe bleue,<br>
de sa prairie jusqu'au galion du capitaine pirate.

</div>

![Kitsu face à Kuro, avec la Flamme bleue](docs/itch/cover.png)

![La carte des mondes](docs/carte.png)

## Le jeu

- 📖 **Une histoire en images** : Kuro a volé la Flamme bleue, à toi de la ramener. Avec une vraie fin, un générique… et une fin secrète.
- 🎚️ **Trois difficultés** : facile, moyen ou difficile, à changer quand on veut.
- 🗺️ **15 mondes sur une carte** où Kitsu marche d'un niveau à l'autre : lave, pyramides, bois hanté, lune, bonbons, abysses, ville néon…
- 🦊 **Des mouvements qui s'enchaînent** : glissade dans les pentes, saut contre les murs, dash à recharger avec des flammes bleues, et briques à casser d'un coup de tête ou d'une attaque vers le bas.
- 🔥 **Trois pouvoirs** : le feu de renard à lancer, la ronde de flammes qui protège, et l'éclair qui frappe tout l'écran.
- 🌕 **Une pleine lune** qui change Kitsu en loup géant : il renverse les ennemis, casse les briques en courant, gobe les monstres, et encaisse un coup sans perdre de vie.
- 🐢 **Des tortues** : saute dessus, puis pousse leur carapace pour faucher les ennemis et casser des briques.
- 👑 **5 boss**, chacun avec sa façon d'être battu.
- 💎 **Des salles secrètes** cachées sous les niveaux.
- 🎩 **Une boutique** : chapeaux, manteaux, bottes, écharpes, pelages, et des compagnons qui te suivent partout.
- 🚪 **Une forêt sans lumière**, derrière une porte du bois hanté : seuls les yeux des animaux y brillent.
- 🏮 **La cale du galion**, derrière une porte sur le pont : des rats, des lanternes et des gemmes.
- 🛠️ **Un éditeur de niveaux** : dessine les tiens avec tout ce que contient le jeu, et essaie-les d'une touche.
- 🗼 **Des tours à grimper**, jusqu'à cinq écrans de haut, dans cinq des mondes.
- 🪙 **45 grosses pièces** à dénicher, trois par niveau, avec une tenue de légende pour qui les trouve toutes.
- 🏆 **32 succès** et un chrono pour battre tes records.
- 📊 **Une page de statistiques** : temps de jeu, sauts, ennemis battus, morts, et bien plus.
- 🎵 **Une musique différente** dans chaque niveau.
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

**Éditeur de niveaux**, à l'accueil : pars d'un niveau vide ou d'une copie d'un
niveau du jeu. Il s'enregistre tout seul.

![L'éditeur de niveaux](docs/editeur.png)

| Action | Touche |
|---|---|
| Poser, effacer | Clic gauche, clic droit |
| Se déplacer | Molette, flèches, ou clic du milieu |
| Zoomer | `Ctrl` (ou `Cmd`) + molette |
| Annuler, rétablir | `Ctrl` + `Z`, `Ctrl` + `Y` |
| Copier, couper, coller | `Ctrl` + `C`, `X`, `V` (avec **Sélection**) |
| Tester, puis revenir | `Tab` |
| Tester à partir de la souris | `Maj` + `Tab` |

L'onglet **Surprises** pose des blocs `?` avec un bonus dedans. Le bloc
violet en donne un au hasard, différent à chaque partie. L'onglet **Zones** pose
les boss, les portails, les portes et les tours. Une porte a deux bouts, s'ouvre
avec la touche des portes et marche dans les deux sens. **Réglages**
change le nom, le monde et la longueur, fait avancer l'écran tout seul ou ajoute
une zone sombre.

**Faisable ?** fait chercher un chemin jusqu'au drapeau par un joueur automatique,
et le dessine. S'il n'en trouve pas, il montre où il bloque.

**Partager** crée un fichier `.kitsu` dans Téléchargements. Pour jouer au niveau
d'un ami, mets son fichier au même endroit puis choisis **Importer un niveau**, ou
dépose-le sur la fenêtre du jeu.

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
