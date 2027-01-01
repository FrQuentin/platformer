//! Le pelage de Kitsu se salit : la poussiere et la suie en courant, en glissant
//! et en tombant, la neige aussi quand elle lui tombe dessus. L'eau le lave d'un
//! coup, et quand il en a trop, il s'ebroue (voir hero.rs). Rien que du decor.
//! Son compagnon se salit avec lui ; les ennemis le sont deja un peu, chez eux. Ses bottes et le bas de ses manteaux aussi (voir shop/clothes.rs).
//! Les images viennent de generate_dirt.py.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Retouch, foe, golem, night, turtle},
    enemy::{Enemy, Kind},
    hero::{self, SHAKE_TIME, pose},
    level::{Level, Theme},
    menu::AppState,
    particles::dust_off,
    pet::{self, Pet},
    physics::{TILE, Velocity, step},
    player::{PLAYER_SIZE, Player},
    prints::Walk,
    wolf,
};

/// Des bandes l'une sous l'autre dans dirt.png et wolf_dirt.png : la poussiere,
/// de plus en plus, puis la neige.
pub const DEGREES: usize = 3;
const STYLES: usize = 2;
const SNOW: usize = 1;
/// Sale a partir de la, puis de plus en plus.
const STEPS: [f32; DEGREES] = [0.2, 0.5, 0.8];
/// Entre son pelage de la boutique et ses vetements.
const DEPTH: f32 = 0.07;

/// Il faut courir tout ca pour etre sale des pattes a la tete.
const RUN: f32 = 90.0 * TILE;
/// Glisser salit plus vite.
const GLIDE: f32 = 3.0;
/// Un atterrissage a cette vitesse au moins, et une attaque vers le bas.
const FALL: f32 = 300.0;
const LANDING: f32 = 0.03;
const POUND: f32 = 0.2;
/// La neige qui tombe, par seconde, s'il n'a pas de toit a cette hauteur.
const SNOWFALL: f32 = 0.025;
const ROOF: f32 = 8.0 * TILE;
/// L'eau le lave en un tiers de seconde.
const WASH: f32 = 3.0;
/// Trop sale et tranquille depuis un moment, il s'ebroue.
const TOO_MUCH: f32 = 0.95;
const ITCH: f32 = 1.6;
/// Son compagnon le regarde faire, puis l'imite : il fretille, deux fois.
const PET_ITCH: f32 = 2.5;
const WIGGLE: f32 = 70.0;
/// Les ennemis arrivent plus ou moins sales, jusqu'a ca.
const SETTLED: f32 = 0.85;

/// Ce qui le salit ici : la bande de l'image (0 : poussiere, 1 : neige), et sa
/// couleur.
fn soil(theme: Theme) -> Option<(usize, Color)> {
    let (style, [red, green, blue]) = match theme {
        Theme::Desert => (0, [246, 212, 146]),
        Theme::Island => (0, [250, 228, 172]),
        // De la pierre pilee, et de la suie.
        Theme::Cave => (0, [184, 172, 184]),
        Theme::Factory => (0, [84, 76, 92]),
        Theme::Ice => (1, [255, 255, 255]),
        _ => return None,
    };
    Some((style, Color::srgb_u8(red, green, blue)))
}

/// A quel point il est sale, de 0 a 1.
#[derive(Component, Default)]
pub struct Dirt {
    amount: f32,
    /// Temps restant a s'ebrouer.
    shaking: f32,
    /// Sa vitesse de chute, juste avant de toucher le sol.
    fall: f32,
    pounding: bool,
}

/// Ce qui vient de lui arriver.
#[derive(Default)]
struct Day {
    /// Le chemin parcouru sur un sol qui salit ; rien s'il n'est pas dessus.
    ran: Option<f32>,
    gliding: bool,
    /// Il vient de toucher ce sol, a cette vitesse.
    fell: f32,
    pounded: bool,
    snows: bool,
    swims: bool,
}

impl Dirt {
    /// Celle d'un ennemi, qui vit la : chacun la sienne, toujours la meme.
    pub fn settled(enemy: &Enemy, theme: Theme) -> Self {
        let takes = soil(theme).is_some_and(|(style, _)| style == SNOW || walks(enemy.kind));
        let cell = enemy.position / TILE;
        let luck = (cell.x * 0.618_034 + cell.y * 0.414_214).fract();
        Self {
            amount: if takes { luck * SETTLED } else { 0.0 },
            ..default()
        }
    }

    /// Veut-il s'ebrouer, sans bouger depuis `idle` secondes ?
    pub fn itches(&self, idle: f32) -> bool {
        self.amount >= TOO_MUCH && self.shaking <= 0.0 && idle > ITCH
    }

    /// Il s'ebroue : tout s'en va pendant ce temps.
    pub fn shake(&mut self) {
        self.shaking = SHAKE_TIME;
    }

    /// La couleur de ce qui vole quand il s'ebroue ; rien si c'est de l'eau.
    pub fn flies(&self, theme: Theme) -> Option<Color> {
        (self.shaking > 0.0)
            .then(|| soil(theme).map(|(_, color)| color))
            .flatten()
    }

    fn live(&mut self, day: Day, dt: f32) {
        if day.swims {
            self.amount -= WASH * dt;
            self.shaking = 0.0;
        } else if self.shaking > 0.0 {
            self.shaking -= dt;
            self.amount -= dt / SHAKE_TIME;
            if self.shaking <= 0.0 {
                self.amount = 0.0;
            }
        } else {
            if let Some(ran) = day.ran {
                self.amount += ran / RUN * if day.gliding { GLIDE } else { 1.0 };
                if day.pounded {
                    self.amount += POUND;
                } else if day.fell > FALL {
                    self.amount += LANDING;
                }
            }
            if day.snows {
                self.amount += SNOWFALL * dt;
            }
        }
        self.amount = self.amount.clamp(0.0, 1.0);
    }

    /// Les taches de ses vetements : a quel point, et de quelle couleur.
    pub fn stain(&self, theme: Theme) -> Option<(usize, Color)> {
        Some((self.degree()?, soil(theme)?.1))
    }

    fn degree(&self) -> Option<usize> {
        STEPS.iter().rposition(|&step| self.amount >= step)
    }
}

/// Le compagnon marche dans la meme terre, et recoit la meme neige. Ceux qui
/// volent n'ont que la neige.
fn get_pet_dirty(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    mut pets: Query<(&Pet, &Walk, &mut Transform, &mut Dirt)>,
) {
    let dt = step(&time);
    if dt <= 0.0 || soil(level.theme).is_none() {
        return;
    }
    for (pet, walk, mut transform, mut dirt) in &mut pets {
        if pet.stays_clean() {
            continue;
        }
        let (at, still) = pet.rest();
        let walks = pet.feet().filter(|&(feet, _)| on_soil(&level, feet));
        let day = Day {
            ran: walks.map(|_| walk.moved().x.abs()),
            snows: snows(&level, at),
            swims: level.swims(at),
            ..default()
        };
        let starts = dirt.amount >= TOO_MUCH && dirt.shaking <= 0.0 && still > PET_ITCH;
        if starts {
            dirt.shake();
        }
        // Un nuage au debut, un autre au milieu.
        let half = SHAKE_TIME / 2.0;
        let before = dirt.shaking;
        dirt.live(day, dt);
        let again = before > half && (0.0..=half).contains(&dirt.shaking);
        if (starts || again)
            && let Some(color) = dirt.flies(level.theme)
        {
            let ears = transform.translation.truncate() + Vec2::Y * 10.0;
            dust_off(&mut commands, ears, color);
        }
        if dirt.shaking > 0.0 {
            // pet.rs le remet a sa place a chaque image.
            transform.translation.x += 2.0 * (dirt.shaking * WIGGLE).sin().signum();
        }
    }
}

/// Ceux qui volent et les plantes ne prennent que la neige.
fn walks(kind: Kind) -> bool {
    !matches!(kind, Kind::Flyer | Kind::Bat | Kind::Shark | Kind::Spitter)
}

/// Ils ne s'ebrouent pas : ca leur est bien egal.
fn get_enemies_dirty(
    time: Res<Time>,
    level: Res<Level>,
    mut enemies: Query<(&Enemy, &Walk, &mut Dirt)>,
) {
    let dt = step(&time);
    if dt <= 0.0 || soil(level.theme).is_none() {
        return;
    }
    for (enemy, walk, mut dirt) in &mut enemies {
        let at = enemy.position;
        let feet = at - Vec2::Y * enemy.size().y / 2.0;
        let day = Day {
            ran: (walks(enemy.kind) && on_soil(&level, feet)).then(|| walk.moved().x.abs()),
            snows: snows(&level, at),
            swims: level.swims(at),
            ..default()
        };
        dirt.live(day, dt);
    }
}

/// La neige lui tombe-t-elle dessus ?
fn snows(level: &Level, place: Vec2) -> bool {
    level.theme == Theme::Ice && level.is_clear(place, place + Vec2::Y * ROOF)
}

/// La salete s'efface et rougit avec lui.
pub fn tint(dirt: Color, body: Color) -> Color {
    let (dirt, body) = (dirt.to_srgba(), body.to_srgba());
    Color::srgba(
        dirt.red * body.red,
        dirt.green * body.green,
        dirt.blue * body.blue,
        body.alpha,
    )
}

/// Est-il sur de la terre, et pas sur un bloc ou une plateforme ?
fn on_soil(level: &Level, feet: Vec2) -> bool {
    let under = (feet - Vec2::Y * 2.0) / TILE;
    level.slope(feet).is_some() || level.solid(under.floor().as_ivec2()) == '#'
}

fn get_dirty(
    time: Res<Time>,
    level: Res<Level>,
    hero: Option<Single<(&Transform, &Velocity, &Player, &Walk, &mut Dirt)>>,
) {
    let dt = step(&time);
    let Some(hero) = hero.filter(|_| dt > 0.0) else {
        return;
    };
    let (transform, velocity, player, walk, mut dirt) = hero.into_inner();
    let position = transform.translation.truncate();
    let feet = position - Vec2::Y * PLAYER_SIZE.y / 2.0;
    let (fell, pounded) = (dirt.fall, dirt.pounding);
    dirt.fall = if player.grounded { 0.0 } else { -velocity.0.y };
    dirt.pounding = !player.grounded && player.is_pounding();
    let swims = level.swims(position);
    // Sur le tanuki, il garde les pattes propres.
    let dusty = soil(level.theme).is_some()
        && player.grounded
        && player.riding.is_none()
        && !player.mount
        && player.death.is_none()
        && on_soil(&level, feet);
    let day = Day {
        ran: dusty.then(|| walk.moved().x.abs()),
        gliding: player.gliding,
        fell,
        pounded,
        snows: snows(&level, position),
        swims,
    };
    dirt.live(day, dt);
}

type Bands = (Handle<Image>, Handle<TextureAtlasLayout>);

#[derive(Resource)]
struct DirtArt {
    fox: Bands,
    wolf: Bands,
    pets: Bands,
    foes: Bands,
    night: Bands,
    golem: Bands,
    turtle: Bands,
}

/// Les lignes de wolf.png.
const WOLF_LINES: usize = wolf::POSES.div_ceil(wolf::COLUMNS);
/// Une image de pets.png, et ses lignes.
const PET: UVec2 = UVec2::splat(16);
const PETS: usize = 8;
const FOE: UVec2 = UVec2::splat(foe::SIDE);
const NIGHT: UVec2 = UVec2::splat(32);
const GOLEM: UVec2 = UVec2::new(40, 48);
const TURTLE: UVec2 = UVec2::new(24, 20);
/// Les lignes de foes.png qui ont leur salete dans foes_dirt.png, trois degres
/// chacune : celles des mondes qui salissent, et la derniere, celle du pingouin
/// qui glisse. Memes lignes que dans generate_dirt.py.
const FOES: [usize; 6] = [
    Theme::Cave as usize,
    Theme::Desert as usize,
    Theme::Ice as usize,
    Theme::Factory as usize,
    Theme::Island as usize,
    foe::ROWS - 1,
];

/// L'image de sa salete, pour cette image de foes.png.
fn foe_dirt(image: usize, degree: usize) -> Option<usize> {
    let line = FOES.iter().position(|&line| line == image / foe::COLUMNS)?;
    Some((line * DEGREES + degree) * foe::COLUMNS + image % foe::COLUMNS)
}

/// Qui est sale ?
#[derive(Clone, Copy)]
enum Who {
    Fox,
    Wolf,
    Pet,
    Enemy(Kind),
}

impl DirtArt {
    /// La planche et l'image de sa salete, et la taille de sa case.
    fn find(
        &self,
        who: Who,
        image: usize,
        style: usize,
        degree: usize,
    ) -> Option<(&Bands, usize, UVec2)> {
        let band = |count: usize| (style * DEGREES + degree) * count + image;
        Some(match who {
            Who::Fox => (&self.fox, band(pose::COUNT), hero::SIZE),
            Who::Wolf => (&self.wolf, band(wolf::COLUMNS * WOLF_LINES), wolf::SIZE),
            Who::Pet => (&self.pets, band(pet::FRAMES * PETS), PET),
            // Leurs mondes ne salissent pas. Le blaireau et la taupe, eux,
            // sont deja pleins de suie ou de terre.
            Who::Enemy(
                Kind::Rover
                | Kind::Shark
                | Kind::Bomber
                | Kind::Mole
                | Kind::Chameleon
                | Kind::Beaver
                | Kind::Snowball
                | Kind::Treant,
            ) => return None,
            Who::Enemy(Kind::Bat | Kind::Snake | Kind::Stag) => {
                (&self.night, band(night::COLUMNS * night::ROWS), NIGHT)
            }
            Who::Enemy(Kind::Golem) => (&self.golem, band(golem::COUNT), GOLEM),
            Who::Enemy(Kind::Turtle) => (&self.turtle, band(turtle::COUNT), TURTLE),
            Who::Enemy(_) => (&self.foes, foe_dirt(image, degree)?, FOE),
        })
    }
}

impl FromWorld for DirtArt {
    fn from_world(world: &mut World) -> Self {
        let bands = (STYLES * DEGREES) as u32;
        let mut layouts = world.resource_mut::<Assets<TextureAtlasLayout>>();
        let fox = TextureAtlasLayout::from_grid(hero::SIZE, pose::COUNT as u32, bands, None, None);
        let wolf = TextureAtlasLayout::from_grid(
            wolf::SIZE,
            wolf::COLUMNS as u32,
            bands * WOLF_LINES as u32,
            Some(UVec2::splat(2)),
            Some(UVec2::ONE),
        );
        let (fox, wolf) = (layouts.add(fox), layouts.add(wolf));
        // Avec leur marge d'un pixel, comme les images d'origine.
        let mut grid = |cell: UVec2, columns: usize, rows: usize| {
            layouts.add(TextureAtlasLayout::from_grid(
                cell,
                columns as u32,
                rows as u32,
                Some(UVec2::splat(2)),
                Some(UVec2::ONE),
            ))
        };
        let all = STYLES * DEGREES;
        let pets = grid(PET, pet::FRAMES, all * PETS);
        let foes = grid(FOE, foe::COLUMNS, FOES.len() * DEGREES);
        let night = grid(NIGHT, night::COLUMNS, all * night::ROWS);
        let golem = grid(GOLEM, golem::COUNT, all);
        let turtle = grid(TURTLE, turtle::COUNT, all);
        let assets = world.resource::<AssetServer>();
        Self {
            fox: (assets.load("dirt.png"), fox),
            wolf: (assets.load("wolf_dirt.png"), wolf),
            pets: (assets.load("pets_dirt.png"), pets),
            foes: (assets.load("foes_dirt.png"), foes),
            night: (assets.load("night_dirt.png"), night),
            golem: (assets.load("golem_dirt.png"), golem),
            turtle: (assets.load("turtle_dirt.png"), turtle),
        }
    }
}

/// Ce qui le salit, dessine par-dessus lui.
#[derive(Component)]
struct Coating;

fn add_coating(hero: On<Add<Dirt>>, mut commands: Commands, art: Res<DirtArt>) {
    let (image, layout) = art.fox.clone();
    commands.entity(hero.entity).with_child((
        Coating,
        Sprite::from_atlas_image(image, layout.into()),
        Transform::from_xyz(0.0, 0.0, DEPTH),
        Visibility::Hidden,
    ));
}

/// Meme image, meme sens et meme taille que lui.
#[allow(clippy::type_complexity)]
fn show_dirt(
    art: Res<DirtArt>,
    level: Option<Res<Level>>,
    heroes: Query<(&Sprite, &Anchor, Option<&Player>, Option<&Enemy>, &Dirt), Without<Coating>>,
    mut coatings: Query<(&ChildOf, &mut Sprite, &mut Transform, &mut Visibility), With<Coating>>,
) {
    let soil = level.and_then(|level| soil(level.theme));
    for (parent, mut sprite, mut transform, mut visibility) in &mut coatings {
        let shown = heroes.get(parent.parent()).ok().and_then(|hero| {
            let (body, anchor, player, enemy, dirt) = hero;
            let (style, color) = soil?;
            let who = match (player, enemy) {
                (Some(player), _) if player.looks_wolf() => Who::Wolf,
                (Some(_), _) => Who::Fox,
                (_, Some(enemy)) => Who::Enemy(enemy.kind),
                _ => Who::Pet,
            };
            let image = body.texture_atlas.as_ref()?.index;
            let found = art.find(who, image, style, dirt.degree()?)?;
            Some((body, anchor, found, color))
        });
        let Some((body, anchor, (sheet, index, cell), color)) = shown else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        if sprite.image != sheet.0 {
            sprite.image = sheet.0.clone();
        }
        sprite.texture_atlas = Some(TextureAtlas {
            layout: sheet.1.clone(),
            index,
        });
        let size = body.custom_size.unwrap_or(cell.as_vec2() * 2.0);
        sprite.custom_size = Some(size);
        sprite.flip(body.flip_x);
        sprite.paint(tint(color, body.color));
        transform.translation = (-anchor.0 * size).extend(DEPTH);
    }
}

pub struct DirtPlugin;

impl Plugin for DirtPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DirtArt>()
            .add_observer(add_coating)
            .add_systems(Update, get_dirty.run_if(in_state(AppState::Playing)))
            .add_systems(
                Update,
                get_enemies_dirty.run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                Update,
                get_pet_dirty
                    .after(pet::pet_movement)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(PostUpdate, show_dirt.before(TransformSystems::Propagate));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{level::Levels, player::RUN_SPEED};

    const DT: f32 = 1.0 / 60.0;

    fn run(dirt: &mut Dirt, seconds: f32) {
        for _ in 0..(seconds / DT) as usize {
            let ran = Some(RUN_SPEED * DT);
            dirt.live(Day { ran, ..default() }, DT);
        }
    }

    #[test]
    fn the_images_match() {
        let bands = (STYLES * DEGREES) as u32;
        let size = |file: &str| {
            let png = std::fs::read(format!("assets/{file}")).unwrap();
            UVec2::from([16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap())))
        };
        assert_eq!(
            size("dirt.png"),
            hero::SIZE * UVec2::new(pose::COUNT as u32, bands)
        );
        let cells = UVec2::new(wolf::COLUMNS as u32, WOLF_LINES as u32 * bands);
        assert_eq!(size("wolf_dirt.png"), (wolf::SIZE + 2) * cells);
        let cells = UVec2::new(pet::FRAMES as u32, PETS as u32);
        assert_eq!(size("pets.png"), (PET + 2) * cells);
        for name in ["pets", "night", "golem", "turtle"] {
            let clean = size(&format!("{name}.png"));
            assert_eq!(
                size(&format!("{name}_dirt.png")),
                clean * UVec2::new(1, bands),
                "{name}"
            );
        }
        let rows = (FOES.len() * DEGREES) as u32;
        let cells = UVec2::new(foe::COLUMNS as u32, rows);
        assert_eq!(size("foes_dirt.png"), (FOE + 2) * cells);
    }

    #[test]
    fn running_makes_him_dirty_little_by_little() {
        let mut dirt = Dirt::default();
        run(&mut dirt, 1.0);
        assert_eq!(dirt.degree(), None);
        run(&mut dirt, 3.0);
        assert_eq!(dirt.degree(), Some(0));
        run(&mut dirt, 20.0);
        assert_eq!((dirt.degree(), dirt.amount), (Some(2), 1.0));
        // Une attaque vers le bas salit d'un coup.
        let mut dirt = Dirt::default();
        let day = Day {
            ran: Some(0.0),
            pounded: true,
            ..default()
        };
        dirt.live(day, DT);
        assert_eq!(dirt.degree(), Some(0));
    }

    #[test]
    fn water_and_shaking_clean_him() {
        let mut dirt = Dirt::default();
        run(&mut dirt, 30.0);
        for _ in 0..30 {
            let swims = true;
            dirt.live(Day { swims, ..default() }, DT);
        }
        assert_eq!(dirt.amount, 0.0);
        run(&mut dirt, 30.0);
        // Pas tout de suite : on a le temps de le voir sale.
        assert!(!dirt.itches(0.5) && dirt.itches(2.0));
        assert_eq!(dirt.flies(Theme::Desert), None);
        dirt.shake();
        assert!(dirt.flies(Theme::Desert).is_some() && !dirt.itches(2.0));
        (0..60).for_each(|_| dirt.live(Day::default(), DT));
        assert_eq!((dirt.amount, dirt.flies(Theme::Desert)), (0.0, None));
    }

    /// Chaque ennemi d'un monde qui salit a ses images, et aucun ne vole couvert
    /// de sable.
    #[test]
    fn enemies_are_dirty_where_they_live() {
        let levels = Levels::load();
        let (mut clean, mut dirty) = (0, 0);
        for number in 1..=15 {
            let level = Level::new(levels.get(number).unwrap());
            for enemy in &level.enemies {
                let dirt = Dirt::settled(enemy, level.theme);
                assert!((0.0..=SETTLED).contains(&dirt.amount));
                let Some((style, _)) = soil(level.theme) else {
                    assert_eq!(dirt.amount, 0.0, "niveau {number}");
                    continue;
                };
                if style != SNOW && !walks(enemy.kind) {
                    assert_eq!(dirt.amount, 0.0, "niveau {number}");
                }
                let own = matches!(
                    enemy.kind,
                    Kind::Bat | Kind::Snake | Kind::Stag | Kind::Golem | Kind::Turtle
                );
                let first = level.theme as usize * foe::COLUMNS;
                assert!(own || foe_dirt(first, 0).is_some(), "niveau {number}");
                match dirt.degree() {
                    Some(_) => dirty += 1,
                    None => clean += 1,
                }
            }
        }
        assert!(clean > 10 && dirty > 30, "{clean} propres, {dirty} sales");
        assert_eq!(foe_dirt(foe::PENGUIN_SLIDE, 2), Some(17 * foe::COLUMNS + 1));
        assert_eq!(foe_dirt(0, 0), None);
    }

    /// Le compagnon s'ebroue tout seul, une seule fois, et redevient propre.
    #[test]
    fn the_pet_shakes_itself_clean() {
        let levels = Levels::load();
        let mut app = App::new();
        app.insert_resource(Level::new(levels.get(4).unwrap()))
            .init_resource::<Time>()
            .add_systems(Update, get_pet_dirty);
        let hero = app.world().resource::<Level>().spawn;
        for (kind, cleans) in [(0, true), (6, false)] {
            let mut pet = Pet::resting(kind, hero, app.world().resource::<Level>());
            pet.wait(PET_ITCH + 1.0);
            let dirt = Dirt {
                amount: 1.0,
                ..default()
            };
            let pet = app
                .world_mut()
                .spawn((pet, Transform::default(), dirt))
                .id();
            for _ in 0..60 {
                let dt = std::time::Duration::from_secs_f32(DT);
                app.world_mut().resource_mut::<Time>().advance_by(dt);
                app.update();
            }
            let dirt = app.world().get::<Dirt>(pet).unwrap();
            // Le petit fantome n'est meme pas regarde.
            assert_eq!(dirt.amount == 0.0, cleans, "{kind}");
            app.world_mut().despawn(pet);
        }
    }

    #[test]
    fn he_starts_every_dirty_world_on_real_ground_or_ice() {
        let levels = Levels::load();
        for number in 1..=15 {
            let level = Level::new(levels.get(number).unwrap());
            let feet = level.spawn - Vec2::Y * TILE / 2.0;
            if soil(level.theme).is_some_and(|(style, _)| style == 0) {
                assert!(on_soil(&level, feet), "niveau {number}");
            }
        }
    }
}
