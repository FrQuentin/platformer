//! Les plantes carnivores des tuyaux : elles sortent, puis y rentrent. Elles
//! attendent quand le heros est sur leur tuyau, ou va s'y poser ; mais pas
//! longtemps : ses feuilles previennent, puis elles sortent quand meme.

use bevy::{audio::Volume, prelude::*};

use crate::{
    access::{Notice, What},
    ambience::nearness,
    art::{Art, Retouch},
    gleam::{FIRE, Gleam},
    level::{Level, LevelEntity, Theme},
    pan::{Loudest, placed},
    particles::rustle,
    physics::{TILE, step},
    player::{PLAYER_SIZE, Player},
    scorch::{Burn, scorch},
    settings::Settings,
    sound::volume,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Species {
    /// Claque des dents.
    Biter,
    /// Crache une boule de feu vers le heros.
    Spitter,
    /// Ses feuilles depassent, puis elle jaillit d'un coup, tres haut.
    Sneaky,
}

/// Cachee, montee, dehors, descente (en secondes), et sa hauteur.
struct Habits {
    rest: f32,
    rise: f32,
    stay: f32,
    sink: f32,
    height: f32,
}

/// Debout sur le tuyau, le heros est plus pres que ca de son milieu. Colle
/// contre lui, il est juste un peu plus loin.
const ON_TOP: f32 = 1.3 * TILE;
/// S'il saute plus haut que le tuyau, il la garde cachee d'un peu plus loin :
/// elle ne sort pas sous ses pieds.
const SHY: f32 = 1.7 * TILE;
/// Elle l'attend pendant ce temps, puis se decide a sortir (apres `Habits::rest`).
const PATIENCE: f32 = 1.2;
/// Plus loin que ca, elle dort.
const SLEEP: f32 = 18.0 * TILE;
/// La sournoise previent pendant ce temps, avec ses feuilles. Les autres aussi,
/// quand le heros est sur leur tuyau.
const PEEK: f32 = 0.6;
const PEEK_HEIGHT: f32 = 12.0;
/// Trop basse pour mordre.
const HARMLESS: f32 = 16.0;
/// La cracheuse tire apres ce temps dehors, la gueule ouverte juste avant.
const AIM: f32 = 1.0;
const OPEN: f32 = 0.35;

const FIRE_SPEED: Vec2 = Vec2::new(135.0, 230.0);
const FIRE_GRAVITY: f32 = 520.0;
const FIRE_SIZE: Vec2 = Vec2::splat(16.0);

/// Les images de plant.png, sur chaque ligne : gueule fermee puis ouverte, pour
/// chaque espece.
pub const FRAMES: usize = 6;
const SIZE: Vec2 = Vec2::new(40.0, 64.0);

/// Pour chaque ligne de plant.png, la couleur des trois fleurs, puis celle de
/// leur tige (voir generate_worlds.py).
const COLORS: [[u32; 4]; 14] = [
    [0xe23c50, 0xf08a28, 0x9a58d0, 0x5cc050],
    [0xd84a30, 0xf0a030, 0x48b8c8, 0x8a9a58],
    [0xe05838, 0xf0b838, 0x4aa878, 0x7aa048],
    [0x5a8ae0, 0xa8dcf8, 0x9a78e0, 0x58b0b8],
    [0xa8d048, 0x58c8d8, 0xd868b0, 0x5a7848],
    [0xf07898, 0xffc050, 0x88a0f0, 0x80cc90],
    [0xc84838, 0xe89830, 0x6890a8, 0x708068],
    [0xe858a8, 0x80e060, 0x8868f0, 0x40a890],
    [0xf04878, 0xa86840, 0x60c8e0, 0x60d088],
    [0xe85878, 0x7858b8, 0xf0a838, 0x38a088],
    [0xff3c98, 0xffd028, 0xa848ff, 0x28d888],
    [0xc82838, 0xf07820, 0x7848a0, 0x687040],
    [0xf05060, 0xff9830, 0x30a8c0, 0x48a850],
    [0xc83848, 0xe88828, 0x4878a8, 0x609048],
];

/// Ce que crache la plante d'un monde, dans spit.png. Rien : une boule de feu.
fn spit(theme: Theme) -> Option<usize> {
    match theme {
        Theme::Ice => Some(0),
        Theme::Ocean => Some(1),
        Theme::Candy => Some(2),
        Theme::Haunted => Some(3),
        _ => None,
    }
}

/// Le heros touche prend-il feu ?
pub fn spit_burns(theme: Theme) -> bool {
    matches!(spit(theme), None | Some(3))
}

#[derive(Clone, Copy)]
pub struct Fire {
    position: Vec2,
    velocity: Vec2,
}

#[derive(Clone, Copy)]
pub struct Plant {
    species: Species,
    /// Le milieu du haut de son tuyau.
    home: Vec2,
    clock: f32,
    /// Depuis combien de temps le heros la retient.
    held: f32,
    /// Le heros est a sa gauche (-1) ou a sa droite (1).
    side: f32,
    eaten: bool,
    fire: Option<Fire>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    /// Le heros est sur son tuyau, et elle va sortir.
    Warn,
    Rise,
    Spit,
}

impl Species {
    pub fn from_symbol(symbol: char) -> Option<Self> {
        Some(match symbol {
            'x' => Self::Biter,
            'y' => Self::Spitter,
            'z' => Self::Sneaky,
            _ => return None,
        })
    }

    fn habits(self) -> Habits {
        let (rest, rise, stay, sink, height) = match self {
            Self::Biter => (1.3, 0.45, 1.6, 0.45, 48.0),
            Self::Spitter => (1.3, 0.45, 2.0, 0.45, 48.0),
            Self::Sneaky => (1.6, 0.12, 0.8, 0.5, 62.0),
        };
        Habits {
            rest,
            rise,
            stay,
            sink,
            height,
        }
    }
}

impl Plant {
    pub fn new(species: Species, home: Vec2) -> Self {
        Self {
            species,
            home,
            clock: 0.0,
            held: 0.0,
            side: -1.0,
            eaten: false,
            fire: None,
        }
    }

    /// Un pas de temps. Ne depend que de ses arguments, pour le solveur.
    pub fn act(&mut self, hero: Vec2, level: &Level, dt: f32) -> Option<Event> {
        if let Some(fire) = &mut self.fire {
            fire.velocity.y -= FIRE_GRAVITY * dt;
            fire.position += fire.velocity * dt;
            if fire.position.y < 0.0 || level.is_ground(fire.position) {
                self.fire = None;
            }
        }
        let gap = hero.x - self.home.x;
        if self.eaten || gap.abs() > SLEEP {
            return None;
        }
        self.side = if gap < 0.0 { -1.0 } else { 1.0 };
        let Habits {
            rest,
            rise,
            stay,
            sink,
            ..
        } = self.species.habits();
        let above = hero.y > self.home.y + PLAYER_SIZE.y / 2.0 + 2.0;
        let shy = if above { SHY } else { ON_TOP };
        if self.clock >= rest || gap.abs() >= shy {
            self.held = 0.0;
        } else {
            self.held += dt;
            if self.held < PATIENCE {
                self.clock = 0.0;
                return None;
            }
        }
        let before = self.clock;
        self.clock += dt;
        let passes = |instant: f32| before < instant && self.clock >= instant;
        if passes(rest) {
            return Some(Event::Rise);
        }
        // Ses feuilles seules ne se verraient pas, derriere le heros.
        if self.held >= PATIENCE && (passes(rest - PEEK) || passes(rest - PEEK / 2.0)) {
            return Some(Event::Warn);
        }
        if self.species == Species::Spitter && passes(rest + rise + AIM) {
            self.fire = Some(Fire {
                position: self.home + Vec2::new(self.side * 14.0, 34.0),
                velocity: FIRE_SPEED * Vec2::new(self.side, 1.0),
            });
            return Some(Event::Spit);
        }
        if self.clock > rest + rise + stay + sink {
            self.clock = 0.0;
        }
        None
    }

    /// De combien elle depasse du tuyau.
    fn height(&self) -> f32 {
        let habits = self.species.habits();
        let out = self.clock - habits.rest;
        if self.eaten {
            0.0
        } else if out < 0.0 {
            let warns = self.species == Species::Sneaky || self.held >= PATIENCE;
            if warns && out > -PEEK {
                PEEK_HEIGHT
            } else {
                0.0
            }
        } else {
            let up = out / habits.rise;
            let down = (habits.rise + habits.stay + habits.sink - out) / habits.sink;
            habits.height * up.min(down).clamp(0.0, 1.0)
        }
    }

    /// Zone mortelle (centre, taille).
    pub fn area(&self) -> Option<(Vec2, Vec2)> {
        let height = self.height();
        let center = self.home + Vec2::Y * (height - 4.0) / 2.0;
        (height > HARMLESS).then_some((center, Vec2::new(22.0, height - 4.0)))
    }

    pub fn fire_area(&self) -> Option<(Vec2, Vec2)> {
        self.fire.map(|fire| (fire.position, FIRE_SIZE))
    }

    /// Le heros l'a battue : elle ne ressort plus. Donne sa place.
    pub fn defeat(&mut self) -> Vec2 {
        let place = self.home + Vec2::Y * self.height() / 2.0;
        self.eaten = true;
        place
    }

    /// Les couleurs de ses eclats : sa fleur, sa tige, et ses taches claires.
    pub fn colors(&self, theme: Theme) -> [Color; 3] {
        let row = COLORS[theme.row()];
        let [flower, stem] = [row[self.species as usize], row[3]].map(|hex| {
            let [_, red, green, blue] = hex.to_be_bytes();
            Color::srgb_u8(red, green, blue)
        });
        [flower, stem, flower.mix(&Color::WHITE, 0.45)]
    }

    /// Son image quand le loup l'arrache.
    pub fn sprite(&self, art: &Art, theme: Theme) -> Sprite {
        Sprite {
            custom_size: Some(SIZE),
            ..art
                .plant
                .sprite(FRAMES * theme.row() + 2 * self.species as usize)
        }
    }

    fn mouth_open(&self) -> bool {
        let habits = self.species.habits();
        let out = self.clock - habits.rest;
        match self.species {
            Species::Biter => (self.clock * 5.0) as u32 % 2 == 0,
            Species::Spitter => (out - habits.rise - AIM).abs() < OPEN,
            Species::Sneaky => out > 0.0 && (self.clock * 9.0) as u32 % 2 == 0,
        }
    }
}

/// L'image d'une plante, ou de sa boule de feu : son numero dans le niveau.
#[derive(Component)]
pub struct Sprout {
    index: usize,
    fire: bool,
}

/// Elle sort, ou elle crache.
#[derive(Resource)]
pub struct Growls([Handle<AudioSource>; 2]);

pub fn load_growls(mut commands: Commands, assets: Res<AssetServer>) {
    let sounds = ["chomp", "spit"];
    commands.insert_resource(Growls(
        sounds.map(|name| assets.load(format!("sounds/{name}.ogg"))),
    ));
}

/// Sortie de son tuyau, pour l'editeur.
pub fn sprite(art: &Art, theme: Theme, symbol: char) -> Sprite {
    let species = "xyz".find(symbol).unwrap_or(0);
    Sprite {
        custom_size: Some(SIZE),
        ..art.plant.sprite(FRAMES * theme.row() + 2 * species + 1)
    }
}

pub fn spawn_plants(commands: &mut Commands, art: &Art, level: &Level) {
    for (index, plant) in level.plants.iter().enumerate() {
        commands.spawn((
            LevelEntity,
            Sprout { index, fire: false },
            Sprite {
                custom_size: Some(SIZE),
                ..art.plant.sprite(FRAMES * level.theme.row())
            },
            // Derriere son tuyau : elle en sort.
            Transform::from_translation(plant.home.extend(-0.5)),
        ));
        if plant.species == Species::Spitter {
            let spit = spit(level.theme);
            let mut shot = commands.spawn((
                LevelEntity,
                Sprout { index, fire: true },
                spit.map_or(art.fireball.sprite(0), |image| art.spit.sprite(image)),
                Transform::from_translation(plant.home.extend(2.5)),
            ));
            if spit.is_none() {
                shot.insert(Gleam::flame(FIRE, 3.0 * TILE));
            }
        }
    }
}

/// Dans l'editeur, c'est lui qui les montre, hors de leur tuyau.
pub fn settle_plants(mut sprouts: Query<&mut Sprite, With<Sprout>>) {
    for mut sprite in &mut sprouts {
        sprite.fade(0.0);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn plant_movement(
    mut commands: Commands,
    time: Res<Time>,
    growls: Res<Growls>,
    settings: Res<Settings>,
    mut level: ResMut<Level>,
    hero: Single<&Transform, (With<Player>, Without<Sprout>)>,
    mut sprouts: Query<(&Sprout, &mut Transform, &mut Sprite)>,
    mut notices: MessageWriter<Notice>,
) {
    let place = hero.translation.truncate();
    let mut near = [Loudest::default(); 2];
    let mut plants = std::mem::take(&mut level.plants);
    for plant in &mut plants {
        let flying = plant.fire;
        let event = plant.act(place, &level, step(&time));
        if let Some(fire) = flying.filter(|_| plant.fire.is_none() && spit_burns(level.theme)) {
            scorch(&mut commands, fire.position, Burn::Flame);
        }
        let (sound, what) = match event {
            Some(Event::Rise) => (0, What::PlantRises),
            Some(Event::Spit) => (1, What::Shoots),
            Some(Event::Warn) => {
                rustle(&mut commands, plant.home, plant.colors(level.theme));
                continue;
            }
            None => continue,
        };
        let loud = nearness(place.distance(plant.home), 14.0);
        near[sound].hear(loud, plant.home.x - place.x);
        notices.write_batch((loud > 0.0).then_some(Notice::at(what, plant.home)));
    }
    for (near, sound) in near.into_iter().zip(&growls.0) {
        if near.loud > 0.0 {
            let volume = volume(&settings, settings.sfx) * Volume::Linear(near.loud);
            commands.spawn(placed(sound, volume, 1.0, near.gap));
        }
    }
    for (sprout, mut transform, mut sprite) in &mut sprouts {
        let plant = &plants[sprout.index];
        if sprout.fire {
            sprite.fade(if plant.fire.is_some() { 1.0 } else { 0.0 });
            if let Some(fire) = plant.fire {
                transform.translation.x = fire.position.x;
                transform.translation.y = fire.position.y;
                // La queue de flamme est a l'arriere.
                sprite.flip_y = fire.velocity.y < 0.0;
            }
            continue;
        }
        let height = plant.height();
        transform.translation.x = plant.home.x;
        if height == PEEK_HEIGHT {
            transform.translation.x += (plant.clock * 60.0).sin() * 1.5; // elle fremit
        }
        transform.translation.y = plant.home.y + height - SIZE.y / 2.0;
        sprite.fade(if height > 0.0 { 1.0 } else { 0.0 });
        sprite.flip(plant.species == Species::Spitter && plant.side > 0.0);
        if let Some(atlas) = &mut sprite.texture_atlas {
            let image = 2 * plant.species as usize + usize::from(plant.mouth_open());
            atlas.index = FRAMES * level.theme.row() + image;
        }
    }
    level.plants = plants;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    const DT: f32 = 1.0 / 60.0;

    /// La plus grande hauteur atteinte, et le nombre de boules de feu.
    fn watch(species: Species, distance: f32) -> (f32, usize) {
        let level = Level::new(Levels::load().get(1).unwrap());
        let home = Vec2::new(33.0, 4.0) * TILE;
        let mut plant = Plant::new(species, home);
        let (mut highest, mut shots) = (0.0_f32, 0);
        for _ in 0..240 {
            let event = plant.act(home + Vec2::X * distance, &level, DT);
            shots += usize::from(event == Some(Event::Spit));
            highest = highest.max(plant.height());
        }
        (highest, shots)
    }

    #[test]
    fn plants_come_out_unless_the_hero_is_too_close() {
        for (species, shots) in [
            (Species::Biter, 0),
            (Species::Spitter, 1),
            (Species::Sneaky, 0),
        ] {
            let height = species.habits().height;
            assert_eq!(watch(species, 150.0), (height, shots), "{species:?}");
            // Tres loin.
            assert_eq!(watch(species, 900.0), (0.0, 0), "{species:?}");
        }
    }

    /// Rester sur le tuyau ne la retient pas pour toujours : ses feuilles
    /// previennent, elle sort, et elle recommence.
    #[test]
    fn a_plant_loses_patience() {
        let level = Level::new(Levels::load().get(1).unwrap());
        for species in [Species::Biter, Species::Spitter, Species::Sneaky] {
            // Debout dessus, puis sur une plateforme juste au-dessus.
            for up in [PLAYER_SIZE.y / 2.0, 3.0 * TILE] {
                let mut plant = Plant::new(species, Vec2::new(1056.0, 128.0));
                let hero = plant.home + Vec2::new(10.0, up);
                let (mut rises, mut warned, mut rustles) = (0, 0.0, 0);
                for frame in 0..1200 {
                    let event = plant.act(hero, &level, DT);
                    rustles += usize::from(event == Some(Event::Warn));
                    if event == Some(Event::Rise) {
                        rises += 1;
                        assert_eq!(std::mem::take(&mut rustles), 2, "{species:?}");
                        assert!(frame as f32 * DT > PATIENCE + 1.0, "{species:?}");
                        assert!(warned > PEEK - 0.1, "{species:?}");
                        warned = 0.0;
                    } else if plant.height() == PEEK_HEIGHT && plant.area().is_none() {
                        warned += DT;
                    }
                }
                assert!(rises >= 3, "{species:?} : {rises}");
            }
            // Il n'a fait que passer : elle l'a laisse tranquille.
            let mut plant = Plant::new(species, Vec2::new(1056.0, 128.0));
            let hero = plant.home + Vec2::Y * PLAYER_SIZE.y / 2.0;
            for _ in 0..120 {
                plant.act(hero, &level, DT);
                assert!(plant.area().is_none());
            }
        }
    }

    /// Le heros qui attend, colle au tuyau, ne l'empeche pas de sortir, et ne
    /// risque rien ; en sautant a cet endroit, il la retient un moment.
    #[test]
    fn a_plant_comes_out_beside_the_hero() {
        let level = Level::new(Levels::load().get(1).unwrap());
        let beside = TILE + PLAYER_SIZE.x / 2.0;
        for species in [Species::Biter, Species::Spitter, Species::Sneaky] {
            for side in [-1.0, 1.0] {
                let rises = |up: f32, frames: usize| {
                    let mut plant = Plant::new(species, Vec2::new(1056.0, 128.0));
                    let hero = plant.home + Vec2::new(side * beside, up);
                    let mut count = 0;
                    for _ in 0..frames {
                        let event = plant.act(hero, &level, DT);
                        count += usize::from(event == Some(Event::Rise));
                        for (center, size) in plant.area().into_iter().chain(plant.fire_area()) {
                            assert!(!crate::physics::overlaps(hero, PLAYER_SIZE, center, size));
                        }
                    }
                    count
                };
                // Au pied du tuyau, sur un sol a sa hauteur, puis en l'air.
                assert!(
                    rises(PLAYER_SIZE.y / 2.0 - 2.0 * TILE, 600) > 1,
                    "{species:?}"
                );
                assert!(rises(PLAYER_SIZE.y / 2.0, 600) > 1, "{species:?}");
                assert_eq!(rises(2.0 * TILE, 120), 0, "{species:?}");
            }
        }
    }

    /// Des couleurs a changer si generate_worlds.py change les fleurs.
    #[test]
    fn petals_have_the_colors_of_the_flower() {
        use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
        let image = Image::from_buffer(
            &std::fs::read("assets/plant.png").unwrap(),
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::Default,
            default(),
        )
        .unwrap();
        // Une case : 20x32, et un pixel vide autour.
        let (wide, tall) = (22, 34);
        assert_eq!(image.height(), tall * COLORS.len() as u32);
        for (row, colors) in COLORS.into_iter().enumerate() {
            for species in 0..3 {
                let left = 2 * species as u32 * wide;
                let count = |hex: u32| {
                    let [_, red, green, blue] = hex.to_be_bytes();
                    let cells = (0..wide).flat_map(|x| (0..tall).map(move |y| (x, y)));
                    let pixel = |(x, y)| {
                        let at = UVec3::new(left + x, row as u32 * tall + y, 0);
                        image.pixel_bytes(at).unwrap() == [red, green, blue, 255]
                    };
                    cells.filter(|&cell| pixel(cell)).count()
                };
                assert!(count(colors[species]) > 60, "ligne {row}, fleur {species}");
                assert!(count(colors[3]) > 10, "ligne {row}, tige");
            }
        }
    }

    #[test]
    fn a_defeated_plant_never_comes_back() {
        let level = Level::new(Levels::load().get(1).unwrap());
        let mut plant = Plant::new(Species::Biter, Vec2::new(1056.0, 128.0));
        let hero = plant.home + Vec2::X * 150.0;
        while plant.area().is_none() {
            plant.act(hero, &level, DT);
        }
        plant.defeat();
        for _ in 0..600 {
            assert_eq!(plant.act(hero, &level, DT), None);
            assert!(plant.area().is_none());
        }
    }

    /// Rien au-dessus d'un tuyau : elle rentrerait dedans en sortant.
    #[test]
    fn plants_have_room_to_come_out() {
        let levels = Levels::load();
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            for plant in &level.plants {
                let middle = plant.home + Vec2::Y * SIZE.y / 2.0;
                let stuck = crate::physics::is_stuck(middle, SIZE, &level);
                assert!(!stuck, "niveau {number}, {}", plant.home / TILE);
            }
        }
    }

    /// Chaque tuyau a la sienne, sauf les secrets, et chaque plante a son tuyau.
    #[test]
    fn every_pipe_has_a_plant() {
        let levels = Levels::load();
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            let pipe = |x, y| level.solid(IVec2::new(x, y)) == 'T';
            let mut tops = Vec::new();
            for y in 0..level.height {
                for x in 0..level.width {
                    if pipe(x, y) && pipe(x + 1, y) && !pipe(x - 1, y) && !pipe(x, y + 1) {
                        // Assez haut pour la cacher.
                        assert!(pipe(x, y - 1), "niveau {number}, {x} {y}");
                        tops.push(Vec2::new(x as f32 + 1.0, y as f32 + 1.0) * TILE);
                    }
                }
            }
            let mut homes: Vec<_> = level.plants.iter().map(|plant| plant.home).collect();
            // Le heros est debout sur les tuyaux secrets.
            let secrets = level.pipes.iter().flat_map(|&(a, b)| [a, b]);
            let secrets: Vec<_> = secrets.collect();
            tops.retain(|top| secrets.iter().all(|place| place.distance(*top) > TILE));
            for list in [&mut tops, &mut homes] {
                list.sort_by(|a, b| a.x.total_cmp(&b.x));
            }
            assert_eq!(tops, homes, "niveau {number}");
        }
    }
}
