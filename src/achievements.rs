//! Les succes : ce qu'on compte, quand ils se debloquent, leur ecran et le
//! petit panneau qui les annonce.

use std::{
    collections::{BTreeSet, VecDeque},
    fs,
};

use bevy::{prelude::*, ui_widgets::ScrollArea};
use serde::{Deserialize, Serialize};

use crate::{
    boss::Kind,
    game::Game,
    gamepad::Pad,
    lang::tr,
    level::{Level, Levels},
    medal::{self, Medals},
    menu::{AppState, BUTTON, add_back, add_scrollbar, spawn_screen},
    player::Player,
    save::write_json,
    settings::data_path,
    shop::Wardrobe,
    sound::Sfx,
    times::BestTimes,
    ui::{MEDIUM, SMALL, UiArt, framed, label},
};

const FILE: &str = "achievements.json";

/// Un exploit du joueur, annonce par le jeu.
#[derive(Message, Clone, Copy)]
pub enum Feat {
    Enemy,
    Brick,
    WallJump,
    Spring,
    Geyser,
    Burn,
    /// Un animal pris dans l'explosion d'une mine.
    Blast,
    /// Un ennemi battu avec un pouvoir (voir power.rs).
    Power,
    /// Un rover detruit, d'une facon ou d'une autre.
    Rover,
    /// Un ennemi ecrase par une stalactite.
    Icicle,
    /// Un ennemi renverse en glissant dans une pente.
    /// Son rang dans cette glissade : 1, 2, 3...
    Strike(u32),
    /// La foret sans lumiere traversee, jusqu'a la porte du fond.
    Night,
    /// La cale du galion traversee, jusqu'a la porte du fond.
    Hold,
    Boss(Kind),
    /// Ceux-ci ne servent qu'aux statistiques (voir stats.rs).
    Jump,
    Stroke,
    Dash,
    Slide,
    Pound,
    Death {
        fell: bool,
    },
    /// Un niveau fini.
    Finish {
        level: usize,
        /// En difficile, du debut a la fin.
        hard: bool,
        coins: u32,
        /// Sans perdre une vie.
        unhurt: bool,
        /// Avec toutes les pieces.
        complete: bool,
    },
}

/// Tout ce qui est compte, et les succes obtenus : achievements.json.
#[derive(Resource, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Progress {
    unlocked: BTreeSet<String>,
    pub enemies: u32,
    pub bricks: u32,
    pub wall_jumps: u32,
    pub springs: u32,
    pub geysers: u32,
    burns: u32,
    blasts: u32,
    pub powers: u32,
    rovers: u32,
    icicles: u32,
    pub strikes: u32,
    nights: u32,
    holds: u32,
    secrets: u32,
    pub coins: u32,
    unhurt: u32,
    complete: u32,
    /// Victoires contre chaque boss, dans l'ordre de `Kind`.
    pub bosses: [u32; 4],
    /// Arrive apres : a part, pour lire les anciennes sauvegardes.
    pub captain: u32,
    pub kraken: u32,
    /// Les niveaux finis en difficile.
    hard: BTreeSet<usize>,
}

impl Progress {
    fn load() -> Self {
        let Ok(text) = fs::read_to_string(data_path(FILE)) else {
            return Self::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            warn!("Succes illisibles : {error}");
            // Mis de cote, pour ne pas les ecraser.
            let _ = fs::rename(data_path(FILE), data_path("achievements.bad.json"));
            Self::default()
        })
    }

    fn store(&self) {
        if let Err(error) = write_json(FILE, self) {
            warn!("Impossible d'enregistrer les succes : {error}");
        }
    }

    fn count(&mut self, feat: Feat) {
        match feat {
            Feat::Enemy => self.enemies += 1,
            Feat::Brick => self.bricks += 1,
            Feat::WallJump => self.wall_jumps += 1,
            Feat::Spring => self.springs += 1,
            Feat::Geyser => self.geysers += 1,
            Feat::Burn => self.burns += 1,
            Feat::Blast => self.blasts += 1,
            Feat::Power => self.powers += 1,
            Feat::Rover => self.rovers += 1,
            Feat::Icicle => self.icicles += 1,
            Feat::Strike(_) => self.strikes += 1,
            Feat::Night => self.nights += 1,
            Feat::Hold => self.holds += 1,
            Feat::Boss(Kind::Captain) => self.captain += 1,
            Feat::Boss(Kind::Kraken) => self.kraken += 1,
            Feat::Boss(kind) => self.bosses[kind as usize] += 1,
            Feat::Finish {
                level,
                hard,
                coins,
                unhurt,
                complete,
            } => {
                if hard {
                    self.hard.insert(level);
                }
                self.coins += coins;
                self.unhurt += u32::from(unhurt);
                self.complete += u32::from(complete);
            }
            Feat::Jump
            | Feat::Stroke
            | Feat::Dash
            | Feat::Slide
            | Feat::Pound
            | Feat::Death { .. } => {}
        }
    }

    /// Les succes obtenus, et leur nombre total.
    pub fn unlocked(&self) -> (usize, usize) {
        let done = ACHIEVEMENTS.iter().filter(|a| self.has(a)).count();
        (done, COUNT)
    }

    fn has(&self, achievement: &Achievement) -> bool {
        self.unlocked.contains(achievement.id)
    }
}

/// Ce que regardent les conditions.
struct Facts<'a> {
    progress: &'a Progress,
    best: &'a BestTimes,
    /// Nombre de niveaux du jeu.
    levels: usize,
    /// Nombre de vetements portes en meme temps.
    outfit: usize,
    /// Nombre de compagnons achetes.
    pets: usize,
    /// Nombre de grosses pieces gardees.
    medals: usize,
}

impl Facts<'_> {
    fn finished(&self) -> u32 {
        (1..=self.levels)
            .filter(|&level| self.best.is_finished(level))
            .count() as u32
    }
}

struct Achievement {
    /// Ecrit dans la sauvegarde : ne pas le changer.
    id: &'static str,
    /// En francais, puis en anglais.
    names: (&'static str, &'static str),
    texts: (&'static str, &'static str),
    /// Il faut que `value` atteigne ce nombre.
    goal: u32,
    value: fn(&Facts) -> u32,
}

/// Temps a battre au niveau 1, en dixiemes de seconde.
const FAST: u32 = 650;
const COUNT: usize = 32;

/// Meme ordre que les images de generate_achievements.py.
const ACHIEVEMENTS: [Achievement; COUNT] = [
    Achievement {
        id: "first_level",
        names: ("Premiers pas", "First steps"),
        texts: ("Finir un niveau", "Finish a level"),
        goal: 1,
        value: |facts| facts.finished(),
    },
    Achievement {
        id: "scarab",
        names: ("Chasse au scarabée", "Bug hunt"),
        texts: ("Battre le Roi Scarabée", "Beat the Scarab King"),
        goal: 1,
        value: |facts| facts.progress.bosses[Kind::Scarab as usize],
    },
    Achievement {
        id: "queen",
        names: ("Même pas piqué", "Not even stung"),
        texts: ("Battre la Reine des abeilles", "Beat the Queen Bee"),
        goal: 1,
        value: |facts| facts.progress.bosses[Kind::Queen as usize],
    },
    Achievement {
        id: "jelly",
        names: ("Dessert géant", "Giant dessert"),
        texts: ("Battre le Géant de gelée", "Beat the Jelly Giant"),
        goal: 1,
        value: |facts| facts.progress.bosses[Kind::Jelly as usize],
    },
    Achievement {
        id: "kuro",
        names: ("Le plus rusé des deux", "The slyer fox"),
        texts: ("Battre Kuro, le renard noir", "Beat Kuro, the Black Fox"),
        goal: 1,
        value: |facts| facts.progress.bosses[Kind::Kuro as usize],
    },
    Achievement {
        id: "captain",
        names: ("À l'abordage !", "Boarding party"),
        texts: ("Battre le capitaine Croc-Salé", "Beat Captain Saltfang"),
        goal: 1,
        value: |facts| facts.progress.captain,
    },
    Achievement {
        id: "kraken",
        names: ("Fruits de mer", "Seafood platter"),
        texts: (
            "Battre Tentaclor, le calmar géant",
            "Beat Tentaclor, the Giant Squid",
        ),
        goal: 1,
        value: |facts| facts.progress.kraken,
    },
    Achievement {
        id: "all_levels",
        names: ("Le tour des mondes", "Around the worlds"),
        texts: ("Finir les 15 niveaux", "Finish all 15 levels"),
        goal: 15,
        value: |facts| facts.finished(),
    },
    Achievement {
        id: "hard",
        names: ("Dur à cuire", "Tough as nails"),
        texts: (
            "Finir les 15 niveaux en difficile",
            "Finish all 15 levels on Hard",
        ),
        goal: 15,
        value: |facts| facts.progress.hard.len() as u32,
    },
    Achievement {
        id: "unhurt",
        names: ("Sans une égratignure", "Not a scratch"),
        texts: (
            "Finir un niveau sans perdre de vie",
            "Finish a level without losing a life",
        ),
        goal: 1,
        value: |facts| facts.progress.unhurt,
    },
    Achievement {
        id: "complete",
        names: ("Rien ne m'échappe", "Nothing left behind"),
        texts: (
            "Prendre toutes les pièces d'un niveau",
            "Take every coin in a level",
        ),
        goal: 1,
        value: |facts| facts.progress.complete,
    },
    Achievement {
        id: "fast",
        names: ("Éclair bleu", "Blue lightning"),
        texts: (
            "Finir le niveau 1 en 1:05 ou moins",
            "Finish level 1 in 1:05 or less",
        ),
        goal: 1,
        value: |facts| u32::from(facts.best.get(1).is_some_and(|time| time <= FAST)),
    },
    Achievement {
        id: "enemies",
        names: ("Saute-mouton", "Leapfrog"),
        texts: ("Assommer 100 ennemis", "Knock out 100 enemies"),
        goal: 100,
        value: |facts| facts.progress.enemies,
    },
    Achievement {
        id: "bricks",
        names: ("Casse-briques", "Brick breaker"),
        texts: ("Casser 50 briques", "Break 50 bricks"),
        goal: 50,
        value: |facts| facts.progress.bricks,
    },
    Achievement {
        id: "wall_jumps",
        names: ("Renard ninja", "Ninja fox"),
        texts: ("Sauter 50 fois contre un mur", "Jump off walls 50 times"),
        goal: 50,
        value: |facts| facts.progress.wall_jumps,
    },
    Achievement {
        id: "springs",
        names: ("Boing !", "Boing!"),
        texts: (
            "Rebondir 30 fois sur un ressort",
            "Bounce on springs 30 times",
        ),
        goal: 30,
        value: |facts| facts.progress.springs,
    },
    Achievement {
        id: "secret",
        names: ("Petit curieux", "Curious fox"),
        texts: ("Trouver une salle secrète", "Find a secret room"),
        goal: 1,
        value: |facts| facts.progress.secrets,
    },
    Achievement {
        id: "burn",
        names: ("Renard grillé", "Roasted fox"),
        texts: ("Prendre feu", "Catch fire"),
        goal: 1,
        value: |facts| facts.progress.burns,
    },
    Achievement {
        id: "coins",
        names: ("Riche comme un renard", "Filthy rich"),
        texts: ("Gagner 1000 pièces", "Earn 1000 coins"),
        goal: 1000,
        value: |facts| facts.progress.coins,
    },
    Achievement {
        id: "outfit",
        names: ("Sur son 31", "Dressed to impress"),
        texts: ("Porter une tenue complète", "Wear a full outfit"),
        goal: 5,
        value: |facts| facts.outfit as u32,
    },
    Achievement {
        id: "pet",
        names: ("Meilleurs amis", "Best friends"),
        texts: ("Adopter un compagnon", "Adopt a pet"),
        goal: 1,
        value: |facts| facts.pets as u32,
    },
    Achievement {
        id: "all_pets",
        names: ("L'arche de Kitsu", "Kitsu's ark"),
        texts: ("Adopter les 8 compagnons", "Adopt all 8 pets"),
        goal: 8,
        value: |facts| facts.pets as u32,
    },
    Achievement {
        id: "geysers",
        names: ("Haut vol", "High flyer"),
        texts: ("S'envoler 20 fois sur un geyser", "Ride a geyser 20 times"),
        goal: 20,
        value: |facts| facts.progress.geysers,
    },
    Achievement {
        id: "blasts",
        names: ("Pêche à la dynamite", "Dynamite fishing"),
        texts: (
            "Éliminer 10 animaux marins avec des mines",
            "Blow up 10 sea creatures with mines",
        ),
        goal: 10,
        value: |facts| facts.progress.blasts,
    },
    Achievement {
        id: "powers",
        names: ("Super Kitsu", "Super Kitsu"),
        texts: (
            "Éliminer 50 ennemis avec des pouvoirs",
            "Defeat 50 enemies with power-ups",
        ),
        goal: 50,
        value: |facts| facts.progress.powers,
    },
    Achievement {
        id: "rovers",
        names: ("Allô la Terre ?", "Hello, Earth?"),
        texts: (
            "Détruire 3 rovers sur la lune",
            "Destroy 3 rovers on the moon",
        ),
        goal: 3,
        value: |facts| facts.progress.rovers,
    },
    Achievement {
        id: "icicles",
        names: ("Attention à la tête !", "Heads up!"),
        texts: (
            "Écraser 5 ennemis avec des stalactites",
            "Crush 5 enemies with falling icicles",
        ),
        goal: 5,
        value: |facts| facts.progress.icicles,
    },
    Achievement {
        id: "strikes",
        names: ("Strike !", "Strike!"),
        texts: (
            "Renverser 10 ennemis en glissant",
            "Bowl over 10 enemies while sliding",
        ),
        goal: 10,
        value: |facts| facts.progress.strikes,
    },
    Achievement {
        id: "night",
        names: ("Même pas peur !", "Not even scared!"),
        texts: (
            "Traverser la forêt sans lumière",
            "Cross the forest without light",
        ),
        goal: 1,
        value: |facts| facts.progress.nights,
    },
    Achievement {
        id: "hold",
        names: ("Passager clandestin", "Stowaway"),
        texts: ("Traverser la cale du galion", "Cross the galleon's hold"),
        goal: 1,
        value: |facts| facts.progress.holds,
    },
    Achievement {
        id: "medals",
        names: ("Chasseur de trésors", "Treasure hunter"),
        texts: ("Trouver les 45 grosses pièces", "Find all 45 big coins"),
        goal: medal::ALL as u32,
        value: |facts| facts.medals as u32,
    },
    Achievement {
        id: "legend",
        names: ("La légende de Kitsu", "The Legend of Kitsu"),
        texts: (
            "Débloquer tous les autres succès",
            "Unlock every other achievement",
        ),
        goal: COUNT as u32 - 1,
        value: |facts| {
            let others = &ACHIEVEMENTS[..COUNT - 1];
            others.iter().filter(|a| facts.progress.has(a)).count() as u32
        },
    },
];

/// Les succes qui viennent d'etre atteints.
fn newly_reached(facts: &Facts) -> Vec<usize> {
    (0..COUNT)
        .filter(|&i| {
            let achievement = &ACHIEVEMENTS[i];
            !facts.progress.has(achievement) && (achievement.value)(facts) >= achievement.goal
        })
        .collect()
}

/// Les succes a annoncer, l'un apres l'autre.
#[derive(Resource, Default)]
struct Announced(VecDeque<usize>);

/// Le panneau d'annonce, et son temps restant.
#[derive(Component)]
struct Toast(f32);

const TOAST_TIME: f32 = 3.5;
/// Duree de son arrivee et de son depart.
const TOAST_SLIDE: f32 = 0.25;

/// Une image par succes, de 48x48.
#[derive(Resource)]
struct Icons(Handle<Image>);

const ICON: f32 = 48.0;

pub struct AchievementsPlugin;

impl Plugin for AchievementsPlugin {
    fn build(&self, app: &mut App) {
        let icons = app
            .world()
            .resource::<AssetServer>()
            .load("ui/achievements.png");
        app.insert_resource(Icons(icons))
            .insert_resource(Progress::load())
            .init_resource::<Announced>()
            .add_message::<Feat>()
            .add_systems(OnEnter(AppState::Achievements), spawn_achievements)
            .add_systems(OnExit(AppState::Playing), store_progress)
            // Quitter en pleine partie ne perd rien.
            .add_systems(Last, store_progress.run_if(on_message::<AppExit>))
            .add_systems(
                Update,
                scroll_achievements.run_if(in_state(AppState::Achievements)),
            )
            .add_systems(
                Update,
                (
                    find_secrets.run_if(in_state(AppState::Playing)),
                    count_feats,
                    unlock.run_if(
                        resource_changed::<Progress>
                            .or_else(resource_changed::<BestTimes>)
                            .or_else(resource_changed::<Wardrobe>)
                            .or_else(resource_changed::<Medals>),
                    ),
                    announce,
                )
                    .chain(),
            );
    }
}

fn count_feats(mut feats: MessageReader<Feat>, game: Res<Game>, mut progress: ResMut<Progress>) {
    if !game.counts() {
        feats.clear();
        return;
    }
    for &feat in feats.read() {
        progress.count(feat);
    }
}

/// Il n'y a de sol sous terre que dans les salles secretes, et au fond de la mer.
fn find_secrets(
    player: Single<(&Transform, &Player)>,
    level: Res<Level>,
    game: Res<Game>,
    mut progress: ResMut<Progress>,
) {
    let (transform, player) = player.into_inner();
    // Une fois suffit : `progress` n'est pas modifie pour rien.
    // Quand il meurt, il traverse le sol : ca ne compte pas.
    let place = transform.translation;
    let below = place.y < 0.0 && !level.is_bathing(place.x);
    let below = below && player.grounded && player.death.is_none();
    if progress.secrets == 0 && game.counts() && below {
        progress.secrets = 1;
    }
}

fn store_progress(progress: Res<Progress>) {
    progress.store();
}

fn unlock(
    mut progress: ResMut<Progress>,
    best: Res<BestTimes>,
    wardrobe: Res<Wardrobe>,
    medals: Res<Medals>,
    levels: Res<Levels>,
    mut announced: ResMut<Announced>,
) {
    let reached = newly_reached(&Facts {
        progress: &progress,
        best: &best,
        levels: levels.names().count(),
        outfit: wardrobe.outfit(),
        pets: wardrobe.pets(),
        medals: medals.total(),
    });
    if reached.is_empty() {
        return;
    }
    for &i in &reached {
        progress.unlocked.insert(ACHIEVEMENTS[i].id.into());
    }
    announced.0.extend(reached);
    progress.store();
}

fn icon(icons: &Icons, index: usize) -> ImageNode {
    let corner = Vec2::new(index as f32 * ICON, 0.0);
    ImageNode::new(icons.0.clone()).with_rect(Rect::from_corners(corner, corner + ICON))
}

const GOLD: Color = Color::srgb(1.0, 0.80, 0.25);

/// Un panneau descend en haut de l'ecran, reste un peu, puis remonte.
fn announce(
    mut commands: Commands,
    time: Res<Time<Real>>,
    art: Res<UiArt>,
    icons: Res<Icons>,
    mut announced: ResMut<Announced>,
    toast: Option<Single<(Entity, &mut Toast, &mut Node)>>,
    state: Res<State<AppState>>,
    mut sfx: MessageWriter<Sfx>,
) {
    // Sur la carte, le haut de l'ecran montre deja le niveau : il se met a
    // droite (des le fondu, pour ne pas sauter de l'un a l'autre).
    let side = match state.get() {
        AppState::LevelSelect | AppState::Transition => JustifyContent::End,
        _ => JustifyContent::Center,
    };
    if let Some(toast) = toast {
        let (entity, mut toast, mut node) = toast.into_inner();
        // Une longue image (chargement) ne doit pas le faire disparaitre.
        toast.0 -= time.delta_secs().min(0.1);
        if toast.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
        node.top = Val::Px(toast_top(toast.0));
        node.justify_content = side;
        return;
    }
    if announced.0.is_empty() {
        return;
    }
    let Some(index) = announced.0.pop_front() else {
        return;
    };
    let (french, english) = ACHIEVEMENTS[index].names;
    sfx.write(Sfx::Achievement);
    commands
        .spawn((
            Toast(TOAST_TIME),
            // Devant tout, le fondu entre les niveaux compris.
            GlobalZIndex(20),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(toast_top(TOAST_TIME)),
                width: Val::Percent(100.0),
                justify_content: side,
                padding: UiRect::horizontal(Val::Px(12.0)),
                ..default()
            },
            // Il ne doit pas bloquer les clics sur un menu.
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            line.spawn((framed(art.panel.clone()), Pickable::IGNORE))
                .with_children(|frame| {
                    frame
                        .spawn((
                            Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(16.0),
                                padding: UiRect::axes(Val::Px(24.0), Val::Px(16.0)),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|panel| {
                            panel.spawn((
                                icon(&icons, index),
                                Node {
                                    width: Val::Px(ICON),
                                    height: Val::Px(ICON),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ));
                            panel.spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    ..default()
                                },
                                Pickable::IGNORE,
                                children![
                                    label(
                                        tr("Succès débloqué !", "Achievement unlocked!"),
                                        SMALL,
                                        GOLD
                                    ),
                                    label(tr(french, english), MEDIUM, Color::WHITE),
                                ],
                            ));
                        });
                });
        });
}

/// Sa hauteur a l'ecran selon le temps restant.
fn toast_top(left: f32) -> f32 {
    let shown = (left.min(TOAST_TIME - left) / TOAST_SLIDE).clamp(0.0, 1.0);
    -100.0 + 112.0 * shown
}

const CARD: Vec2 = Vec2::new(680.0, 60.0);
const CARD_GAP: f32 = 6.0;
/// Hauteur visible de la liste : six succes.
const LIST_HEIGHT: f32 = 6.0 * (CARD.y + CARD_GAP) - CARD_GAP;
/// Vitesse au clavier et a la croix de la manette, en pixels par seconde.
const SCROLL_SPEED: f32 = 640.0;

/// La liste qui defile.
#[derive(Component)]
struct AchievementList;

/// Haut et bas font defiler la liste : l'ecran n'a qu'un bouton. La molette, la
/// barre et le stick droit marchent comme dans les autres listes.
fn scroll_achievements(
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    pad: Res<Pad>,
    list: Single<(&mut ScrollPosition, &ComputedNode), With<AchievementList>>,
) {
    let held = |pair: [KeyCode; 2]| i32::from(keys.any_pressed(pair));
    // KeyW = Z en AZERTY.
    let down = held([KeyCode::ArrowDown, KeyCode::KeyS]) - held([KeyCode::ArrowUp, KeyCode::KeyW]);
    let down = (down + pad.held.y).signum();
    if down == 0 {
        return;
    }
    let (mut position, node) = list.into_inner();
    let hidden = (node.content_size().y - node.size().y) * node.inverse_scale_factor();
    let step = down as f32 * SCROLL_SPEED * time.delta_secs().min(0.1);
    position.y = (position.y + step).clamp(0.0, hidden.max(0.0));
}

fn spawn_achievements(
    mut commands: Commands,
    art: Res<UiArt>,
    icons: Res<Icons>,
    progress: Res<Progress>,
    best: Res<BestTimes>,
    wardrobe: Res<Wardrobe>,
    medals: Res<Medals>,
    levels: Res<Levels>,
) {
    let facts = Facts {
        progress: &progress,
        best: &best,
        levels: levels.names().count(),
        outfit: wardrobe.outfit(),
        pets: wardrobe.pets(),
        medals: medals.total(),
    };
    let (done, _) = progress.unlocked();
    spawn_screen(
        &mut commands,
        &art,
        AppState::Achievements,
        art.title_achievements.image(),
        |panel| {
            panel
                .spawn(Node {
                    column_gap: Val::Px(14.0),
                    ..default()
                })
                .with_children(|row| {
                    let list = row
                        .spawn((
                            AchievementList,
                            ScrollArea,
                            ScrollPosition::default(),
                            Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(CARD_GAP),
                                max_height: Val::Px(LIST_HEIGHT),
                                overflow: Overflow::scroll_y(),
                                ..default()
                            },
                        ))
                        .with_children(|list| {
                            for index in 0..COUNT {
                                add_card(list, &icons, index, &facts);
                            }
                        })
                        .id();
                    add_scrollbar(row, list);
                });
            let total = format!("{done} / {COUNT}");
            panel.spawn(label(&total, MEDIUM, GOLD));
            add_back(panel, &art, 0, BUTTON);
        },
    );
}

fn add_card(list: &mut ChildSpawnerCommands, icons: &Icons, index: usize, facts: &Facts) {
    let achievement = &ACHIEVEMENTS[index];
    let done = facts.progress.has(achievement);
    let (name_color, text_color, border) = if done {
        (GOLD, Color::WHITE, Color::srgb(0.92, 0.49, 0.14))
    } else {
        let gray = Color::srgb(0.62, 0.57, 0.72);
        (gray, gray, Color::srgb(0.30, 0.24, 0.40))
    };
    list.spawn((
        Node {
            width: Val::Px(CARD.x),
            height: Val::Px(CARD.y),
            // Sinon les cartes s'ecrasent au lieu de defiler.
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            column_gap: Val::Px(14.0),
            padding: UiRect::new(Val::Px(8.0), Val::Px(14.0), Val::ZERO, Val::ZERO),
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.14, 0.10, 0.20)),
        BorderColor::all(border),
    ))
    .with_children(|card| {
        let mut image = icon(icons, index);
        if !done {
            image.color = Color::srgb(0.28, 0.25, 0.36);
        }
        card.spawn((
            image,
            Node {
                width: Val::Px(ICON),
                height: Val::Px(ICON),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        card.spawn(Node {
            flex_direction: FlexDirection::Column,
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|texts| {
            texts
                .spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|top| {
                    let (french, english) = achievement.names;
                    top.spawn(label(tr(french, english), MEDIUM, name_color));
                    if !done && achievement.goal > 1 {
                        let value = (achievement.value)(facts).min(achievement.goal);
                        let count = format!("{value}/{}", achievement.goal);
                        top.spawn(label(&count, MEDIUM, GOLD));
                    }
                });
            let (french, english) = achievement.texts;
            texts.spawn(label(tr(french, english), SMALL, text_color));
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVELS: usize = 15;

    fn reached(
        progress: &Progress,
        best: &BestTimes,
        outfit: usize,
        pets: usize,
        medals: usize,
    ) -> Vec<&'static str> {
        let facts = Facts {
            progress,
            best,
            levels: LEVELS,
            outfit,
            pets,
            medals,
        };
        let new = newly_reached(&facts);
        new.into_iter().map(|i| ACHIEVEMENTS[i].id).collect()
    }

    #[test]
    fn a_new_player_has_nothing() {
        assert!(reached(&Progress::default(), &BestTimes::default(), 0, 0, 0).is_empty());
        let ids: BTreeSet<_> = ACHIEVEMENTS.iter().map(|a| a.id).collect();
        assert_eq!(ids.len(), COUNT);
        // Le succes "tous les niveaux" suit le vrai nombre de niveaux.
        assert_eq!(Levels::load().names().count(), LEVELS);
    }

    /// Chaque succes est possible, et le dernier vient apres tous les autres.
    #[test]
    fn everything_can_be_unlocked() {
        let (mut progress, mut best) = (Progress::default(), BestTimes::default());
        for (feat, times) in [
            (Feat::Enemy, 100),
            (Feat::Brick, 50),
            (Feat::WallJump, 50),
            (Feat::Spring, 30),
            (Feat::Geyser, 20),
            (Feat::Burn, 1),
            (Feat::Blast, 10),
            (Feat::Power, 50),
            (Feat::Rover, 3),
            (Feat::Icicle, 5),
            (Feat::Strike(1), 10),
            (Feat::Night, 1),
            (Feat::Hold, 1),
            (Feat::Boss(Kind::Scarab), 1),
            (Feat::Boss(Kind::Queen), 1),
            (Feat::Boss(Kind::Jelly), 1),
            (Feat::Boss(Kind::Kuro), 1),
            (Feat::Boss(Kind::Captain), 1),
            (Feat::Boss(Kind::Kraken), 1),
        ] {
            (0..times).for_each(|_| progress.count(feat));
        }
        for level in 1..=LEVELS {
            progress.count(Feat::Finish {
                level,
                hard: true,
                coins: 100,
                unhurt: true,
                complete: true,
            });
        }
        progress.secrets = 1;
        (1..=LEVELS).for_each(|level| {
            best.improve(level, FAST);
        });
        let first = reached(&progress, &best, 5, crate::shop::COLUMNS, medal::ALL);
        assert_eq!(first.len(), COUNT - 1, "{first:?}");
        progress
            .unlocked
            .extend(first.iter().map(|id| id.to_string()));
        assert_eq!(
            reached(&progress, &best, 5, crate::shop::COLUMNS, medal::ALL),
            ["legend"]
        );
        // Deja obtenus : ils ne reviennent pas, meme sans la tenue.
        progress.unlocked.insert("legend".into());
        assert!(reached(&progress, &best, 0, 0, 0).is_empty());
    }

    /// Les 15 niveaux, dans n'importe quel ordre ; ni les autres difficultes,
    /// ni le meme niveau deux fois.
    #[test]
    fn hard_needs_every_level_on_hard() {
        let finish = |level, hard| Feat::Finish {
            level,
            hard,
            coins: 0,
            unhurt: false,
            complete: false,
        };
        let (mut progress, best) = (Progress::default(), BestTimes::default());
        (2..=LEVELS).for_each(|level| progress.count(finish(level, true)));
        progress.count(finish(2, true));
        progress.count(finish(1, false));
        assert!(reached(&progress, &best, 0, 0, 0).is_empty());
        // La sauvegarde les garde.
        let text = serde_json::to_string(&progress).unwrap();
        let mut progress: Progress = serde_json::from_str(&text).unwrap();
        progress.count(finish(1, true));
        assert_eq!(reached(&progress, &best, 0, 0, 0), ["hard"]);
    }

    #[test]
    fn counters_need_the_exact_goal() {
        let (mut progress, best) = (Progress::default(), BestTimes::default());
        (0..99).for_each(|_| progress.count(Feat::Enemy));
        assert!(reached(&progress, &best, 4, 0, 0).is_empty());
        progress.count(Feat::Enemy);
        assert_eq!(reached(&progress, &best, 4, 0, 0), ["enemies"]);
        // La sauvegarde garde tout, et une ancienne peut avoir moins de champs.
        let text = serde_json::to_string(&progress).unwrap();
        let read: Progress = serde_json::from_str(&text).unwrap();
        assert_eq!(read.enemies, 100);
        let old: Progress =
            serde_json::from_str(r#"{"bricks": 3, "bosses": [1, 0, 0, 2]}"#).unwrap();
        assert_eq!((old.bricks, old.enemies, old.captain), (3, 0, 0));
    }
}
