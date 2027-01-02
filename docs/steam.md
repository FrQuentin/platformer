# Kitsu sur Steam

La version Steam se fait avec l'option `steam`. Sans elle, le jeu ne contient rien de Steam.

```sh
cargo run --features steam   # Steam doit être ouvert ; sinon, le jeu marche sans
./make_app.sh steam          # target/Kitsu-Steam.app
```

Pour Windows et Linux : sur GitHub, onglet **Actions** → **Windows** ou **Linux** → **Run
workflow**, coche **Pour Steam**, puis télécharge `Kitsu-Windows-Steam` ou
`Kitsu-Linux-Steam` en bas de la page.

En attendant notre numéro (App ID), le jeu utilise **480**, celui de Spacewar, le jeu
d'exemple de Valve. Steam affiche alors qu'on joue à Spacewar, et il ne connaît pas nos
succès : le jeu le dit dans la console, et c'est normal.

**Manette bizarre avec 480** (le stick fait sauter, pas de boutons Xbox, LB et RB sans effet) :
Steam transforme la manette en clavier. Sur une console SteamOS, c'est normal en mode Bureau :
en mode Jeu, la manette marche (vu sur une ROG Xbox Ally). Si ça arrive ailleurs, ce sont
peut-être les réglages de manette de Spacewar : essayer la version sans Steam. Avec notre App ID, choisir le
modèle « Generic Gamepad » dans les réglages **Steam Input** du site.

## Quand on aura l'App ID

1. Le mettre dans `APP_ID`, dans [`src/steam.rs`](../src/steam.rs).
2. Créer les succès et régler le Cloud sur le site de Steamworks (plus bas).
3. **Publier** ces réglages sur le site : avant, Steam ne les donne pas au jeu.

## Les succès

`python generate_steam.py` prépare tout dans `steam-page/achievements` : `succes.csv` avec les textes en
français et en anglais, et deux icônes par succès, obtenu ou non.

- **API Name** doit être exactement celui de la liste : c'est le nom que le jeu envoie.
- Cocher **Hidden** pour `den`, le succès secret.
- Tous les joueurs du jeu donnent leurs succès au même compte Steam. Un succès donné le
  reste, même si la partie est effacée.
- Ceux gagnés sans Steam sont envoyés au lancement suivant.
- « Tout débloquer », dans le menu de debug, n'envoie rien.

## Les images de la boutique

Tout sort dans `steam-page`, en anglais. Il faut Python avec Pillow et NumPy, et `ffmpeg`
(`brew install ffmpeg`).

```
python generate_store.py         # les capsules, le logo et les icônes
python generate_screenshots.py   # les dix captures ; un nom (05_neon) : seulement celle-là
python generate_trailer.py       # le trailer et sa miniature, environ 3 minutes
python generate_about.py         # les bandeaux et les GIF du texte, après le trailer
python check_store.py            # contrôle la taille et le format de chaque fichier
```

`generate_trailer.py kuro` refilme un seul plan, `generate_trailer.py montage` ne refait que le
montage, et `generate_trailer.py miniature` que la miniature. Les chapitres du trailer (titre, musique, plans)
sont en haut du script. Des fenêtres du jeu s'ouvrent pendant qu'il filme : il ne faut pas les réduire.

Les textes de la page sont au même endroit : `store_page.md` dit quoi mettre où. Ils ne se refont pas tout
seuls. `trailer.mp4` est trop lourd pour GitHub (100 Mo au plus) : Git l'ignore.

Kitsu y joue pour de vrai, grâce au mode capture (`src/capture.rs`, `--features capture`, absent du
jeu normal). Ses sauvegardes sont dans `target/steam/capture` : celles du joueur ne bougent pas.
Chaque plan est une petite fiche, en haut des deux scripts : niveau, endroit, pouvoir, touches.

## Les vidéos TikTok

`python generate_tiktok.py` filme et monte dix vidéos verticales (1080x1920, en anglais) dans `tiktok`, avec la
même méthode que le trailer. `generate_tiktok.py film wolf` refilme un plan, et
`generate_tiktok.py montage 03_giant_wolf` ne remonte que cette vidéo. Les textes à coller sont dans
`tiktok/captions.md`. Git ignore les `.mp4`.

## Le Cloud

Avec **Steam Auto-Cloud**, Steam copie les fichiers lui-même, au lancement et à la fermeture :
rien à coder. À régler dans **Steam Cloud Settings** :

- **Quota** : 10 Mo et 500 fichiers par joueur, par exemple.
- **Root Paths** : deux lignes, avec la racine `WinAppDataRoaming`, le système
  `[Cross-Platform]` et **Recursive** coché (pour les autres joueurs et les niveaux créés).

| Subdirectory | Pattern |
|---|---|
| `Kitsu/steam/{Steam3AccountID}` | `*.json` |
| `Kitsu/steam/{Steam3AccountID}` | `*.bak` |

Les `.bak` sont les copies de secours. Il les faut aussi : sinon, une partie effacée sur un
ordinateur reviendrait sur l'autre.

- **Root Overrides** : sur Mac et Linux, le dossier n'est pas au même endroit. Cocher **Replace
  Path**.

| Original Root | OS | New Root | Add/Replace Path |
|---|---|---|---|
| `WinAppDataRoaming` | macOS | `MacAppSupport` | `Kitsu/steam/{Steam3AccountID}` |
| `WinAppDataRoaming` | Linux | `LinuxXdgDataHome` | `kitsu/steam/{Steam3AccountID}` |

L'aperçu de Steamworks montre les dossiers obtenus : vérifier qu'ils sont bien ceux-là.

## Les sauvegardes

Chaque compte Steam a son dossier, `steam/<compte>`, dans celui du jeu : ses joueurs, leurs
parties et ses niveaux créés. Ses réglages sont à côté, dans `steam/settings_<compte>.json` :
l'écran, le son, les touches et les noms des joueurs restent propres à chaque ordinateur.

- Le premier compte qui joue reprend la partie d'avant Steam. Elle est copiée : la version
  sans Steam garde la sienne, et les deux avancent ensuite chacune de leur côté.
- Si Steam n'est pas là, c'est le dernier compte qui joue.

## Le Steam Deck

Steam dit au jeu qu'il est sur un Steam Deck (`SteamDeck=1`). Au premier lancement, les textes
sont alors en « Très grande » et les sous-titres en « Grande » ; le joueur peut les changer.
Pour essayer sans Steam Deck, avec un dossier de sauvegarde vide : `SteamDeck=1 cargo run`.

La documentation : [Steam Cloud](https://partner.steamgames.com/doc/features/cloud) et
[les succès](https://partner.steamgames.com/doc/features/achievements).
