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
- **Copier un niveau** : pars d'une copie d'un des 15 niveaux du jeu. Ceux que tu n'as pas encore
  atteints dans l'aventure restent cachés derrière un cadenas, pour garder la surprise.
- **Importer** : ajoute le niveau d'un ami.

Valide un niveau pour le **modifier**, le **jouer**, le **partager**, le **dupliquer** ou le
**supprimer**.

### Les niveaux à débloquer

Fais tes propres S1, S2, S3… Sur la page d'un niveau, clique sur **À débloquer**, puis choisis
le niveau qui l'ouvrira. Le tien reste fermé, avec un cadenas, jusqu'à ce qu'on finisse
l'autre avec toutes ses grosses pièces. On peut les prendre en plusieurs parties. S'il n'en a
pas, il suffit de le finir.

- Ils peuvent se suivre : S1 ouvre S2, qui ouvre S3.
- Même fermé, un niveau se modifie et s'essaie dans l'éditeur. Ces essais n'ouvrent rien.
- **Toujours ouvert** en refait un niveau comme les autres.
- Un niveau partagé ou dupliqué est toujours ouvert.

## Dessiner

![L'éditeur de niveaux](editeur.png)

**À gauche, les blocs**, rangés en 12 familles, chacun avec son image et son nom. Le bouton
**Blocs** les range pour agrandir la vue, et les ressort.

**En bas**, les 8 derniers blocs pris restent à portée de main, à côté des façons de
dessiner : pinceau, rectangle, remplir, sélection et gomme.

**En haut**, la mini-carte, annuler et rétablir, les réglages, et **Tester**. Le bouton
**···** cache le reste : tester à partir d'un endroit, vérifier si le niveau est faisable, et
la liste des touches.

| Famille | Ce qu'on y trouve |
|---|---|
| **Terrain** | Sol, briques, acier incassable, TNT, glace, pentes, ressorts, blocs de note, lave qui monte, broyeurs et leur goulotte |
| **Tuyaux** | Tuyaux, entrée et sortie secrètes, plantes |
| **Plateformes** | Mobiles, à poulie, caisses à porter, fragiles ou clignotantes, nuages, tapis roulants, cordes où se balancer, plantes à grimper |
| **Ennemis** | Marcheurs, piquants, sauteurs, cracheurs, fonceurs, volants |
| **Filous** | Tortues, rovers, golems, lanceurs de bombes, taupes, caméléons voleurs, castors et leur tronc, boules de neige géantes, arbres géants, fantômes |
| **Mer** | Requins, piranhas, méduses, oursins, mines, baleines |
| **Pièges** | Lave, piques, scies, presses, lasers, canons, geysers… |
| **Trésors** | Pièces, gemmes, grosses pièces (trois au maximum), blocs `?`. Le violet donne un bonus au hasard à chaque partie |
| **Pouvoirs** | Cœurs, flammes, pouvoirs, et l'œuf du tanuki |
| **Surprises** | Les mêmes, cachés dans un bloc `?` |
| **Passages** | Portails et portes, dalles et leurs plateformes magiques, faux murs |
| **Boss** | Les six boss, avec leur arène |
| **Parcours** | Départ, points de passage, drapeau d'arrivée, décor, tours à grimper |

Certains outils n'existent que dans leur monde. Un boss grisé ne vit pas dans celui-ci :
le calmar géant est réservé à l'océan, et les autres boss n'y vont pas.

Avant de cliquer, tu vois en transparence ce que tu vas poser, à sa vraie taille : le tuyau
jusqu'au sol, le mât d'une **corde** avec sa longueur, le mât du **drapeau d'arrivée**,
une **presse** et jusqu'où elle tape.

### Les tuyaux et les passages

Un clic pose un **tuyau** entier, qui descend jusqu'au sol. Pour en poser un en l'air ou au
plafond, prends **Rectangle**. La gomme l'enlève toujours sur toute sa largeur.

Pour un passage secret, choisis **Entrée secrète** et clique sur un tuyau : la flèche se
pose toute seule au bon endroit. L'éditeur te donne ensuite la **sortie**, à poser sur un
autre tuyau. Chaque bout porte son nom, en rouge tant que l'autre manque, et un trait les
relie. S'il y a plusieurs passages, ils vont par deux, de gauche à droite : la première
entrée mène à la première sortie.

Les **portails** et les **portes** se posent pareil, un bout après l'autre. Une porte s'ouvre
avec la touche des portes. Portes et tuyaux secrets marchent dans les deux sens.

![Un passage secret](editeur-tuyaux.png)

## Le niveau caché

Chaque niveau peut en cacher un autre, au bout d'un tuyau, dans le même décor. Clique sur
l'onglet **Niveau caché**, au-dessus du dessin : une petite salle est créée, avec ses deux
tuyaux, et deux autres sont posés dans ton niveau, un pour y aller et un pour en revenir.

- Chaque onglet montre un seul des deux niveaux, avec sa vue et sa mini-carte.
- Pour changer de tuyau, prends **Aller caché** ou **Retour caché**, dans **Tuyaux**, et
  clique sur un autre tuyau.
- Dans son onglet, **Réglages** change son nom et sa longueur (de 30 à 300 cases), ou le
  supprime. **Tester** commence dans son tuyau d'arrivée, et **Faisable ?** cherche un chemin
  jusqu'à sa sortie.
- En le traversant d'un tuyau à l'autre, on voit la coupe gagnée : bronze, argent ou or. Elle
  n'est pas gardée.
- Le départ, le drapeau, les boss et les tours restent dans le niveau. Le niveau caché ne va
  ni avec la zone sombre, ni avec l'écran qui avance tout seul.

![Le niveau caché](editeur-cache.png)

Les **blocs de note** jouent « Au clair de la lune » de gauche à droite, dans tout le niveau :
la chanson entière en demande 44, et sa première phrase 11. En sautant juste au moment où il
retombe dessus, Kitsu monte à plus de 7 cases, au lieu de 4 et demie : de quoi cacher des
pièces très haut.

Une **poulie** se pose en entier, d'un seul clic : deux plateformes, la corde, les roues et le
mât. Tu la vois sous la souris avant de cliquer. Quand Kitsu se pose sur une plateforme, elle
descend, et l'autre monte. Garde le bouton enfoncé et glisse pour choisir où va la seconde : plus
loin, plus haut ou plus bas. Le cadre montre jusqu'où elles vont : 3 cases, ou moins si le sol ou
un plafond les arrête. En rouge, la poulie ne tient pas ici : il lui faut du vide au-dessus et en
dessous. La gomme enlève la poulie entière.

Une **caisse** se ramasse et se pose avec la touche de l'attaque vers le bas ; en courant, Kitsu
la lance. Elle pèse deux fois plus que lui : posée sur une poulie, elle fait descendre son côté et
tient l'autre en l'air, sans jamais user la corde. De quoi cacher un trésor trop haut pour un
simple saut ! Perdue dans un trou, elle revient à sa place. **Faisable ?** sait s'en servir.

Une **dalle** s'enfonce quand Kitsu marche dessus : ses **plateformes magiques** apparaissent, et
restent 7 secondes après qu'il l'a quittée. Elles clignotent avant de partir, avec un petit
tic-tac. Chacune obéit à la dalle la plus proche ; éteinte, on voit ses pointillés. Une caisse
posée sur la dalle les garde allumées. Avec plusieurs dalles, tu peux faire une énigme où chacune
donne accès à la suivante. **Faisable ?** sait s'en servir.

Un **faux mur** ressemble au sol à côté duquel tu le poses, mais on passe à travers. Tout le
passage s'efface quand Kitsu y entre, avec les trésors entourés de faux murs. Une étincelle en
sort de temps en temps : laisse aussi un indice, comme une pièce qui mène droit dans le mur.

Une **plante à grimper** se dessine case par case, aussi haute que tu veux : une colonne fait une
seule plante. Kitsu s'y accroche en sautant, ou depuis le sol avec la touche pour monter. Elle se
grimpe comme une corde, mais ne se balance pas. Sous un plafond, elle pend.

Attention : si Kitsu reste plus d'une seconde tout en bas, la plateforme tremble, puis la corde
casse, et les deux tombent dans le vide. Elles reviennent après 3 secondes et demie.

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

- **La pipette** reprend le bloc de ce qui est déjà posé.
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
| Prendre un des 8 blocs du bas | `1` à `8` | L1, R1 | LB, RB |
| Aller aux blocs de gauche | Clic | △ | Y |
| Aller aux boutons | | Create | Affichage |
| Annuler | `Ctrl` + `Z` | L2 | LT |
| Rétablir | `Ctrl` + `Y` ou `Ctrl` + `Maj` + `Z` | R2 | RT |
| Copier, couper, coller | `Ctrl` + `C`, `X`, `V` | Boutons de **Sélection** | Boutons de **Sélection** |
| Retourner | `R` | Bouton de **Sélection** | Bouton de **Sélection** |
| Vider la sélection | `Suppr` | Bouton de **Sélection** | Bouton de **Sélection** |
| Tester depuis le départ | `Tab` | Options | Menu |
| Tester depuis le curseur | `Maj` + `Tab` | **···**, **Tester d'ici** | **···**, **Tester d'ici** |
| Revenir de l'essai | `Tab` | Create | Affichage |
| Fermer, renoncer | `Échap` | ◯ | B |

Sur Mac, `Cmd` remplace `Ctrl`. Quand il n'y a plus rien à fermer, `Échap` ramène à
**Mes niveaux**.

## Les réglages d'un niveau

- **Nom** : écris directement au clavier, ou avec le clavier à l'écran à la manette.
- **Monde** : 14 décors à choisir en image, chacun avec son sol, ses ennemis et sa musique.
  On nage dans l'océan, et on saute plus haut dans l'espace.
- **Longueur** : de 50 à 800 cases. **Hauteur** : pour monter le plafond de tout le niveau.
  Garde **−** ou **+** appuyé pour aller plus vite.

**Plus de réglages** montre les deux qui servent moins souvent :

- **L'écran avance** : tout seul, lentement, normalement ou vite.
- **Zone sombre** : une salle sans lumière au bout du niveau, courte, moyenne ou longue.

## Essayer

- **Tester** lance le niveau tout de suite, depuis le départ ou depuis l'endroit de ton
  choix (**Tester d'ici**, dans **···**). Au retour, ton **trajet** est dessiné en rose, avec une croix rouge à
  chaque mort. Pratique pour régler un saut.
- **Faisable ?**, dans **···**, fait chercher un chemin jusqu'au drapeau par un joueur automatique, et le
  dessine. S'il n'en trouve pas, il montre où il bloque. Il ne combat pas les boss.

## Partager

**Partager** crée un fichier `.kitsu` dans Téléchargements. Pour jouer au niveau d'un ami,
mets son fichier au même endroit puis choisis **Importer**, ou dépose-le sur la fenêtre de
**Mes niveaux**.

Ces niveaux ne rapportent ni pièces ni succès.
