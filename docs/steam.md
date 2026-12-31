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

## Quand on aura l'App ID

1. Le mettre dans `APP_ID`, dans [`src/steam.rs`](../src/steam.rs).
2. Créer les succès et régler le Cloud sur le site de Steamworks (plus bas).
3. **Publier** ces réglages sur le site : avant, Steam ne les donne pas au jeu.

## Les succès

`python generate_steam.py` prépare tout dans `target/steam` : `succes.csv` avec les textes en
français et en anglais, et deux icônes par succès, obtenu ou non.

- **API Name** doit être exactement celui de la liste : c'est le nom que le jeu envoie.
- Cocher **Hidden** pour `den`, le succès secret.
- Tous les joueurs du jeu donnent leurs succès au même compte Steam. Un succès donné le
  reste, même si la partie est effacée.
- Ceux gagnés sans Steam sont envoyés au lancement suivant.
- « Tout débloquer », dans le menu de debug, n'envoie rien.

## Le Cloud

Avec **Steam Auto-Cloud**, Steam copie les fichiers lui-même, au lancement et à la fermeture :
rien à coder. À régler dans **Steam Cloud Settings** :

- **Quota** : 10 Mo et 500 fichiers par joueur, par exemple.
- **Root Paths** : une ligne par motif, avec la racine `WinAppDataRoaming`, le système
  `[Cross-Platform]` et **Recursive** coché (pour les dossiers `player_2`, `player_3`...).

| Subdirectory | Pattern |
|---|---|
| `Kitsu` | `save.json` |
| `Kitsu` | `records.json` |
| `Kitsu` | `times.json` |
| `Kitsu` | `races.json` |
| `Kitsu` | `medals.json` |
| `Kitsu` | `shop.json` |
| `Kitsu` | `achievements.json` |
| `Kitsu` | `cups.json` |
| `Kitsu` | `stats.json` |
| `Kitsu` | `memoir.json` |
| `Kitsu` | `talk.json` |
| `Kitsu` | `map.json` |
| `Kitsu` | `my_medals.json` |
| `Kitsu/levels` | `level_*.json` |

`settings.json` n'y est pas : l'écran, le son et les touches restent propres à chaque
ordinateur. Les noms des joueurs y sont aussi, donc ils ne suivent pas.

- **Root Overrides** : sur Mac et Linux, le dossier n'a pas le même nom.

| Original Root | OS | New Root | Add/Replace Path | Replace Path |
|---|---|---|---|---|
| `WinAppDataRoaming` | macOS | `MacAppSupport` | `Platformer` | voir plus bas |
| `WinAppDataRoaming` | Linux | `LinuxXdgDataHome` | `kitsu` | voir plus bas |

**À vérifier sur le site** : « Replace Path » remplace tout le sous-dossier. C'est bon pour
`Kitsu`, mais `Kitsu/levels` perdrait son `levels`. L'aperçu de Steamworks montre les
dossiers obtenus : c'est lui qui dira s'il faut séparer les niveaux créés.

La documentation : [Steam Cloud](https://partner.steamgames.com/doc/features/cloud) et
[les succès](https://partner.steamgames.com/doc/features/achievements).
