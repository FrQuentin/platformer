//! Les niveaux : lecture des fichiers JSON et construction.

use std::fs;

use bevy::{asset::io::file::FileAssetReader, platform::collections::HashMap, prelude::*};
use serde::Deserialize;

use crate::{
    art::{Animated, Art},
    enemy::spawn_enemy,
    game::Game,
    hazard::{Hazard, spawn_fireball},
    physics::TILE,
    player::spawn_player,
    times::LevelTime,
};

/// Hauteur de tous les niveaux, en tuiles : la camera et le decor en dependent.
pub const HEIGHT: usize = 15;

/// L'ambiance d'un niveau : son decor et ses tuiles.
#[derive(Component, Deserialize, Default, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Meadow,
    Cave,
}

/// Un fichier assets/levels/N.json. Symboles de `tiles` :
/// # sol   B brique   ? bloc a piece   T tuyau   o piece
/// E ennemi   P depart   F drapeau   . vide
/// L lave   f lave d'ou saute une boule de feu
/// ^ piques au sol   v piques au plafond
#[derive(Deserialize)]
pub struct LevelFile {
    pub name: String,
    /// "meadow" (par defaut) ou "cave".
    #[serde(default)]
    pub theme: Theme,
    tiles: Vec<String>,
}

impl LevelFile {
    fn parse(text: &str) -> Result<Self, String> {
        let level: Self = serde_json::from_str(text).map_err(|error| error.to_string())?;
        level.check()?;
        Ok(level)
    }

    /// Le reste du jeu suppose que ces regles sont respectees.
    fn check(&self) -> Result<(), String> {
        if self.tiles.len() != HEIGHT {
            return Err(format!("{} lignes au lieu de {HEIGHT}", self.tiles.len()));
        }
        let width = self.tiles[0].len();
        for (i, line) in self.tiles.iter().enumerate() {
            let number = i + 1;
            if let Some(symbol) = line.chars().find(|&c| !".#B?ToEPFLf^v".contains(c)) {
                return Err(format!("ligne {number} : symbole inconnu '{symbol}'"));
            }
            if line.is_empty() || line.len() != width {
                return Err(format!(
                    "ligne {number} : {} cases au lieu de {width}",
                    line.len()
                ));
            }
        }
        for (symbol, name) in [('P', "depart P"), ('F', "drapeau F")] {
            let count = self.count(&[symbol]);
            if count != 1 {
                return Err(format!("il faut un seul {name} (trouve : {count})"));
            }
        }
        Ok(())
    }

    fn count(&self, symbols: &[char]) -> usize {
        self.tiles
            .iter()
            .flat_map(|line| line.chars())
            .filter(|c| symbols.contains(c))
            .count()
    }
}

/// Tous les niveaux, dans l'ordre. Le premier porte le numero 1.
#[derive(Resource)]
pub struct Levels(Vec<LevelFile>);

impl Levels {
    /// Lit 1.json, 2.json... jusqu'au premier numero absent.
    /// S'arrete avec un message clair si un fichier est invalide.
    pub fn load() -> Self {
        // Le meme dossier que celui des images.
        let folder = FileAssetReader::get_base_path().join("assets/levels");
        let mut levels = Vec::new();
        loop {
            let path = folder.join(format!("{}.json", levels.len() + 1));
            if !path.exists() {
                break;
            }
            let level = fs::read_to_string(&path)
                .map_err(|error| error.to_string())
                .and_then(|text| LevelFile::parse(&text))
                .unwrap_or_else(|error| panic!("Niveau invalide {} : {error}", path.display()));
            levels.push(level);
        }
        assert!(!levels.is_empty(), "Aucun niveau dans {}", folder.display());
        Self(levels)
    }

    pub fn get(&self, number: usize) -> Option<&LevelFile> {
        self.0.get(number.checked_sub(1)?)
    }

    /// Les noms des niveaux, avec leur numero.
    pub fn names(&self) -> impl Iterator<Item = (usize, &str)> {
        (1..).zip(self.0.iter().map(|level| level.name.as_str()))
    }

    /// Toutes les pieces du jeu, blocs "?" compris.
    pub fn total_coins(&self) -> u32 {
        self.0
            .iter()
            .map(|level| level.count(&['o', '?']) as u32)
            .sum()
    }
}

#[derive(Resource)]
pub struct Level {
    pub width: i32,
    pub height: i32,
    /// Tuiles solides. La valeur est l'entite, pour pouvoir modifier les blocs "?".
    pub solids: HashMap<IVec2, (Entity, char)>,
    pub spawn: Vec2,
}

impl Level {
    pub fn is_solid(&self, cell: IVec2) -> bool {
        // Les bords gauche et droit sont des murs ; le bas est ouvert (trous).
        cell.x < 0 || cell.x >= self.width || self.solids.contains_key(&cell)
    }
}

/// Tout ce qui est detruit quand on recommence le niveau.
#[derive(Component)]
pub struct LevelEntity;

#[derive(Component)]
pub struct Coin;

#[derive(Component)]
pub struct Flag;

/// Construit le niveau en cours, a la place du precedent.
pub fn spawn_level(
    mut commands: Commands,
    art: Res<Art>,
    levels: Res<Levels>,
    game: Res<Game>,
    old: Query<Entity, With<LevelEntity>>,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let LevelFile { tiles, theme, .. } = levels.get(game.level).expect("niveau inconnu");
    let height = HEIGHT as i32;
    let width = tiles[0].len() as i32;
    let mut solids = HashMap::default();
    let mut spawn = Vec2::ZERO;

    for (row, line) in tiles.iter().enumerate() {
        for (col, symbol) in line.chars().enumerate() {
            // La ligne 0 est en haut, alors que l'axe Y de Bevy monte.
            let cell = IVec2::new(col as i32, height - 1 - row as i32);
            let center = (cell.as_vec2() + 0.5) * TILE;

            // Le caractere d'une case voisine (pour choisir le morceau de tuyau).
            let at = |r: usize, c: usize| tiles[r].as_bytes()[c] as char;

            match symbol {
                '#' | 'B' | '?' | 'T' => {
                    let index = match symbol {
                        // Pierre : un rebord clair seulement si le dessus est libre.
                        '#' if *theme == Theme::Cave => {
                            let covered = row == 0 || at(row - 1, col) == '#';
                            if covered { 11 } else { 10 }
                        }
                        // Herbe seulement s'il n'y a pas de terre au-dessus.
                        '#' if row > 0 && at(row - 1, col) == '#' => 1,
                        '#' => 0,
                        'B' => 2,
                        '?' => 3,
                        _ => {
                            let top = row == 0 || at(row - 1, col) != 'T';
                            let left = col == 0 || at(row, col - 1) != 'T';
                            match (top, left) {
                                (true, true) => 6,
                                (true, false) => 7,
                                (false, true) => 8,
                                (false, false) => 9,
                            }
                        }
                    };
                    let mut entity = commands.spawn((
                        LevelEntity,
                        art.tiles.sprite(index),
                        Transform::from_translation(center.extend(0.0)),
                    ));
                    if symbol == '?' {
                        entity.insert(Animated {
                            first: 3,
                            frames: 2,
                            fps: 3.0,
                        });
                    }
                    solids.insert(cell, (entity.id(), symbol));
                }
                'o' => {
                    commands.spawn((
                        LevelEntity,
                        Coin,
                        art.coin.sprite(0),
                        Animated {
                            first: 0,
                            frames: 4,
                            fps: 8.0,
                        },
                        Transform::from_translation(center.extend(1.0)),
                    ));
                }
                'L' | 'f' => {
                    let surface = row == 0 || !matches!(at(row - 1, col), 'L' | 'f');
                    let mut lava = commands.spawn((
                        LevelEntity,
                        Hazard::LAVA,
                        art.tiles.sprite(if surface { 12 } else { 14 }),
                        Transform::from_translation(center.extend(0.0)),
                    ));
                    if surface {
                        lava.insert(Animated {
                            first: 12,
                            frames: 2,
                            fps: 2.0,
                        });
                    }
                    if symbol == 'f' {
                        spawn_fireball(&mut commands, &art, center);
                    }
                }
                '^' | 'v' => {
                    let ceiling = symbol == 'v';
                    let mut sprite = art.tiles.sprite(15);
                    sprite.flip_y = ceiling;
                    commands.spawn((
                        LevelEntity,
                        if ceiling {
                            Hazard::CEILING_SPIKES
                        } else {
                            Hazard::FLOOR_SPIKES
                        },
                        sprite,
                        Transform::from_translation(center.extend(0.0)),
                    ));
                }
                'E' => spawn_enemy(&mut commands, &art, center),
                'P' => spawn = center,
                'F' => {
                    // Le mat : 6 tuiles de haut, pose sur le sol.
                    let pole = center + Vec2::Y * TILE * 2.5;
                    commands.spawn((
                        LevelEntity,
                        Flag,
                        Sprite::from_color(Color::WHITE, Vec2::new(6.0, TILE * 6.0)),
                        Transform::from_translation(pole.extend(1.0)),
                        children![(
                            art.flag.sprite(0),
                            Animated {
                                first: 0,
                                frames: 2,
                                fps: 4.0,
                            },
                            Transform::from_xyz(19.0, TILE * 3.0 - 16.0, 0.0),
                        )],
                    ));
                }
                _ => {}
            }
        }
    }

    spawn_player(&mut commands, &art, spawn);

    commands.insert_resource(LevelTime::default());
    commands.insert_resource(Level {
        width,
        height,
        solids,
        spawn,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un petit niveau valide, avec sa derniere ligne au choix.
    fn level(last: &str) -> String {
        let mut tiles = vec!["....".to_string(); HEIGHT - 2];
        tiles.push("P..F".into());
        tiles.push(last.into());
        serde_json::json!({ "name": "test", "tiles": tiles }).to_string()
    }

    #[test]
    fn game_levels_are_valid() {
        let levels = Levels::load(); // panique si un fichier est invalide
        let files = fs::read_dir("assets/levels").unwrap().count();
        assert_eq!(levels.0.len(), files, "numero manquant ?");
    }

    #[test]
    fn bad_levels_are_rejected() {
        let error = |text: &str| LevelFile::parse(text).err().unwrap();
        assert!(LevelFile::parse(&level("####")).is_ok());
        assert!(error(&level("###")).contains("ligne 15 : 3 cases"));
        assert!(error(&level("##X#")).contains("symbole inconnu 'X'"));
        assert!(LevelFile::parse(&level("^Lfv")).is_ok());
        assert!(error(&level("##P#")).contains("depart"));
        assert!(error(r#"{"name": "a", "tiles": []}"#).contains("0 lignes"));
    }
}
