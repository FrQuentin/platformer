# L'éditeur de niveaux

[← Retour au README](../README.md)

**Éditeur**, à l'accueil, ouvre **Mes niveaux**. Tout se fait à la souris et au clavier,
ou entièrement à la manette.

- [Mes niveaux](#mes-niveaux)
- [Dessiner](#dessiner)
- [Les touches de l'éditeur](#les-touches-de-léditeur)
- [Les réglages d'un niveau](#les-réglages-dun-niveau)
- [Essayer](#essayer)
- [Partager](#partager)

## Mes niveaux

![Mes niveaux](mes-niveaux.png)

Dans l'atelier, tes niveaux sont punaisés sur le tableau de liège, le dernier modifié en
premier. Celui que tu choisis s'étale sur la planche à dessin : son image, son monde, ce
qu'il contient et une vue du niveau entier. Un nom en rouge n'est pas encore jouable, et la
planche dit pourquoi. `Tab` (ou L1 et R1) change de page.

- **Nouveau** : un niveau vide, prêt à dessiner.
- **Copier un niveau** : pars d'une copie d'un des 15 niveaux du jeu.
- **Importer** : ajoute le niveau d'un ami.

Valide un niveau pour le **modifier**, le **jouer**, le **partager**, le **dupliquer** ou le
**supprimer**.

## Dessiner

![L'éditeur de niveaux](editeur.png)

Les outils sont rangés par onglets :

| Onglet | Ce qu'on y trouve |
|---|---|
| **Sol** | Sol, briques, acier incassable, TNT, blocs de note, tuyaux, glace, ressorts, tapis roulants, pentes |
| **Plateformes** | Mobiles, fragiles ou clignotantes, nuages, cordes où se balancer |
| **Ennemis** | Marcheurs, volants, tortues, golems, requins, piranhas, plantes des tuyaux… |
| **Pièges** | Lave, piques, scies, presses, lasers, canons, mines, geysers… |
| **Surprises** | Les blocs `?`, avec le bonus de ton choix. Le violet en donne un au hasard à chaque partie |
| **Bonus** | Pièces, gemmes, grosses pièces (trois au maximum), cœurs, pouvoirs, et l'œuf du tanuki |
| **Parcours** | Départ, points de passage, drapeau d'arrivée, décor |
| **Zones** | Boss avec leur arène, portails, portes, tuyaux secrets, tours à grimper |

Certains outils n'existent que dans leur monde. Un boss grisé ne vit pas dans celui-ci :
le calmar géant est réservé à l'océan, et les autres boss n'y vont pas. Une porte a deux
bouts, s'ouvre avec la touche des portes et marche dans les deux sens. Un **tuyau secret**
marche pareil : pose une flèche au-dessus de la moitié gauche d'un tuyau, et l'autre sur un
tuyau dans une salle du sous-sol. S'il y en a plusieurs, ils vont par deux, de gauche à droite.

Les **blocs de note** jouent « Au clair de la lune » de gauche à droite, dans tout le niveau :
la chanson entière en demande 44, et sa première phrase 11. En sautant juste au moment où il
retombe dessus, Kitsu monte à plus de 7 cases, au lieu de 4 et demie : de quoi cacher des
pièces très haut.

L'**œuf du tanuki** se pose sur le sol, avec un peu de place au-dessus. Le niveau doit rester
faisable sans lui. Pour changer la couleur du tanuki, décale l'œuf d'une case : ses taches
annoncent celle que tu auras.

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

## Les touches de l'éditeur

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

## Les réglages d'un niveau

- **Nom** : au clavier, ou avec le clavier à l'écran à la manette.
- **Monde** : 14 décors, chacun avec son sol, ses ennemis et sa musique. On nage dans
  l'océan, et on saute plus haut dans l'espace.
- **Longueur** : de 50 à 800 cases.
- **Hauteur** : pour monter le plafond de tout le niveau.
- **L'écran avance** : tout seul, lentement, normalement ou vite.
- **Zone sombre** : une salle sans lumière au bout du niveau, courte, moyenne ou longue.

## Essayer

- **Tester** lance le niveau tout de suite, depuis le départ ou depuis l'endroit de ton
  choix (**D'ici**). Au retour, ton **trajet** est dessiné en rose, avec une croix rouge à
  chaque mort. Pratique pour régler un saut.
- **Faisable ?** fait chercher un chemin jusqu'au drapeau par un joueur automatique, et le
  dessine. S'il n'en trouve pas, il montre où il bloque. Il ne combat pas les boss.

## Partager

**Partager** crée un fichier `.kitsu` dans Téléchargements. Pour jouer au niveau d'un ami,
mets son fichier au même endroit puis choisis **Importer**, ou dépose-le sur la fenêtre de
**Mes niveaux**.

Ces niveaux ne rapportent ni pièces ni succès.
