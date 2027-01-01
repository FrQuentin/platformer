//! La foret sans lumiere, derriere la porte du bois hante : tout est noir,
//! sauf autour du heros. Seuls brillent les yeux des animaux, les pieces et
//! des champignons. La cale du bateau pirate est pareille, avec des lanternes.

use bevy::prelude::*;

use crate::{
    art::{Animated, Art, DOOR_LOOKS, DOOR_STEPS, light},
    gleam::{self, Gleam},
    level::{Level, LevelEntity, Theme},
    physics::{TILE, step},
    pipe::DOOR_OPENS,
    player::Player,
    title::OnTitle,
};

/// Le noir passe devant tout le niveau, et ce qui brille devant le noir.
const DARK: f32 = 7.0;
pub const SHINE: f32 = 7.2;
/// La taille du trou de lumiere, bords compris.
const HOLE: f32 = 480.0;
/// Assez grand pour cacher tout l'ecran autour du trou.
const COVER: f32 = 40_000.0;
const BLACK: Color = Color::srgb_u8(6, 4, 14);
/// La lumiere s'ouvre quand il entre.
const OPENING: f32 = 0.6;

#[derive(Component)]
pub struct Darkness;

pub fn spawn_darkness(mut commands: Commands, art: Res<Art>) {
    let far = (HOLE + COVER) / 2.0 - 2.0;
    commands
        .spawn((
            Darkness,
            Sprite {
                custom_size: Some(Vec2::splat(HOLE)),
                ..art.dark.sprite(0)
            },
            Transform::from_xyz(0.0, 0.0, DARK),
            Visibility::Hidden,
        ))
        .with_children(|hole| {
            for side in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                let size = Vec2::new(COVER, if side.x == 0.0 { COVER } else { HOLE });
                hole.spawn((
                    Sprite::from_color(BLACK, size),
                    Transform::from_translation((side * far).extend(0.0)),
                ));
            }
        });
}

pub fn update_darkness(
    time: Res<Time>,
    on_title: Res<OnTitle>,
    level: Res<Level>,
    hero: Single<&Transform, (With<Player>, Without<Darkness>)>,
    darkness: Single<(&mut Transform, &mut Visibility, &mut Sprite), With<Darkness>>,
    mut inside: Local<f32>,
) {
    let (mut transform, mut visibility, mut sprite) = darkness.into_inner();
    let hero = hero.translation.truncate();
    if on_title.0 || !level.is_dark(hero.x) {
        *inside = 0.0;
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    *inside += time.delta_secs();
    let open = (*inside / OPENING).min(1.0);
    let scale = 0.1 + 0.9 * open * (2.0 - open);
    transform.translation = hero.extend(DARK);
    transform.scale = Vec2::splat(scale).extend(1.0);
    // La lumiere tremble un peu, comme une flamme.
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = [0, 1, 2, 1][(time.elapsed_secs() * 6.0) as usize % 4];
    }
}

/// Ce qui brille chez un animal, par-dessus le noir : son enfant.
#[derive(Component)]
pub struct Eyes;

/// `depth` : la profondeur de l'animal.
pub fn eyes(art: &Art, image: usize, size: Vec2, depth: f32) -> impl Bundle + use<> {
    (
        Eyes,
        Sprite {
            custom_size: Some(size),
            ..art.night_eyes.sprite(image)
        },
        Transform::from_xyz(0.0, 0.0, SHINE - depth),
    )
}

/// Les yeux suivent l'animal, et clignent de temps en temps.
pub fn update_eyes(
    time: Res<Time>,
    animals: Query<(&Sprite, &Transform), Without<Eyes>>,
    mut eyes: Query<(&ChildOf, &mut Sprite, &mut Visibility), With<Eyes>>,
) {
    for (animal, mut sprite, mut visibility) in &mut eyes {
        let Ok((body, place)) = animals.get(animal.parent()) else {
            continue;
        };
        sprite.flip_x = body.flip_x;
        if let (Some(eyes), Some(body)) = (&mut sprite.texture_atlas, &body.texture_atlas) {
            eyes.index = body.index;
        }
        // Chacun a son rythme.
        let clock = time.elapsed_secs() + place.translation.x * 0.001;
        visibility.set_if_neq(if clock % 3.1 < 0.12 {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// L'eclat d'une piece, enfant de cette piece.
#[derive(Component)]
pub struct Glint(f32);

/// `depth` : la profondeur de l'objet.
pub fn glint(art: &Art, x: f32, depth: f32) -> impl Bundle + use<> {
    (
        Glint(x / TILE * 0.35),
        Sprite {
            custom_size: Some(Vec2::splat(2.0 * TILE)),
            ..art.night_lights.sprite(light::SPARK)
        },
        Transform::from_xyz(4.0, 6.0, SHINE - depth),
    )
}

/// Les eclats passent d'une piece a l'autre.
pub fn twinkle(time: Res<Time>, mut glints: Query<(&Glint, &mut Transform)>) {
    for (&Glint(shift), mut transform) in &mut glints {
        let turn = (time.elapsed_secs() * 0.55 - shift).rem_euclid(1.0);
        let size = (1.0 - (turn * 6.0 - 1.0).abs()).max(0.0);
        transform.scale = Vec2::splat(size).extend(1.0);
    }
}

/// La lueur d'un champignon ou d'une lanterne, par-dessus le noir.
#[derive(Component)]
pub struct Glow;

/// Un champignon qui brille, ou une lanterne, pose au bas de sa case.
/// `first` : sa premiere image (voir `light`).
pub fn spawn_light(commands: &mut Commands, art: &Art, first: usize, place: Vec2) {
    let picture = || {
        let sprite = Sprite {
            custom_size: Some(Vec2::splat(2.0 * TILE)),
            ..art.night_lights.sprite(first)
        };
        let animation = Animated {
            first,
            frames: 2,
            fps: 1.5,
        };
        (LevelEntity, sprite, animation)
    };
    let place = place + Vec2::Y * TILE / 2.0;
    let gleam = if first == light::LANTERN {
        Gleam::flame(gleam::FIRE, 5.0 * TILE)
    } else {
        Gleam::calm(gleam::CRYSTAL, 5.0 * TILE, 0.45)
    };
    commands.spawn((
        picture(),
        gleam,
        Transform::from_translation(place.extend(0.6)),
    ));
    commands.spawn((
        picture(),
        Glow,
        Transform::from_translation(place.extend(SHINE)),
    ));
}

/// Pres du heros, on voit deja le champignon : sa lueur s'efface, pour ne pas
/// cacher ceux qui passent devant.
pub fn fade_glows(
    hero: Single<&Transform, (With<Player>, Without<Glow>)>,
    mut glows: Query<(&Transform, &mut Sprite), With<Glow>>,
) {
    let hero = hero.translation.truncate();
    for (place, mut sprite) in &mut glows {
        let far = hero.distance(place.translation.truncate());
        let light = ((far - 100.0) / 70.0).clamp(0.0, 1.0);
        sprite.color = Color::WHITE.with_alpha(light);
    }
}

/// La taille de la porte.
const DOOR: Vec2 = Vec2::new(56.0, 72.0);

/// Elle se referme derriere lui, un peu plus doucement.
const DOOR_CLOSES: f32 = 0.3;
/// Fermee, sa lumiere clignote.
const DOOR_BLINKS: f32 = 2.0;

/// Une porte : sa place dans le niveau, et sa part ouverte, de 0 a 1.
#[derive(Component)]
pub struct Door {
    place: Vec2,
    first: usize,
    open: f32,
}

/// Chaque monde a la sienne, eteinte, allumee, puis de plus en plus ouverte.
fn first_image(theme: Theme) -> usize {
    DOOR_LOOKS * theme.row()
}

/// L'image d'une porte, parmi celles de son monde.
fn door_look(open: f32, clock: f32) -> usize {
    if open > 0.0 {
        2 + ((open * DOOR_STEPS as f32) as usize).min(DOOR_STEPS - 1)
    } else {
        (clock * DOOR_BLINKS) as usize % 2
    }
}

/// Les deux bouts s'ouvrent quand il passe, et se referment derriere lui.
pub fn swing_doors(
    time: Res<Time>,
    hero: Single<&Player>,
    mut doors: Query<(&mut Door, &mut Sprite)>,
) {
    let dt = step(&time);
    for (mut door, mut sprite) in &mut doors {
        let opens = hero.trip.is_some_and(|trip| trip.opens(door.place));
        let change = if opens {
            dt / DOOR_OPENS
        } else {
            -dt / DOOR_CLOSES
        };
        door.open = (door.open + change).clamp(0.0, 1.0);
        let image = door.first + door_look(door.open, time.elapsed_secs());
        if let Some(atlas) = &mut sprite.texture_atlas
            && atlas.index != image
        {
            atlas.index = image;
        }
    }
}

pub fn door_sprite(art: &Art, theme: Theme) -> Sprite {
    Sprite {
        custom_size: Some(DOOR),
        ..art.door.sprite(first_image(theme))
    }
}

pub fn spawn_door(commands: &mut Commands, art: &Art, theme: Theme, place: Vec2) {
    let first = first_image(theme);
    commands.spawn((
        LevelEntity,
        door_sprite(art, theme),
        Transform::from_translation((place + Vec2::Y * (DOOR.y - TILE) / 2.0).extend(0.4)),
        Door {
            place,
            first,
            open: 0.0,
        },
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{art::DOOR_IMAGES, level::Levels};

    /// La porte mene dans le noir, celle du fond en ramene, et le niveau ne se
    /// finit pas la-bas.
    #[test]
    fn the_door_leads_to_the_dark_and_back() {
        let levels = Levels::load();
        let dark = |number| Level::new(levels.get(number).unwrap());
        assert!(!dark(1).is_dark(9e9));
        for level in [6, 15].map(dark) {
            let doors: Vec<_> = level
                .portals
                .iter()
                .map(|(entrance, exit)| (level.is_dark(entrance.x), level.is_dark(exit.x)))
                .collect();
            assert_eq!(doors, [(false, true), (true, false)]);
            let inside = level.portals[0].1;
            assert!(inside.x > level.flag.x && !level.is_won(inside));
            assert!(level.is_won(level.flag));
            // La barre d'avancement attend devant la porte.
            assert_eq!(level.outside(inside.x), level.portals[0].0.x);
            // La camera ne montre jamais les deux endroits a la fois.
            let (outside, dark) = (level.bounds(level.flag.x), level.bounds(inside.x));
            assert!(outside.1 == dark.0 && dark.1 == level.width as f32 * TILE);
        }
    }

    /// Chaque monde a sa porte dans door.png.
    #[test]
    fn every_world_has_its_door() {
        let mut themes = vec![Theme::Meadow, Theme::Cave];
        themes.extend(Theme::DIMENSIONS.map(|(theme, _)| theme));
        let mut images: Vec<_> = themes.into_iter().map(first_image).collect();
        images.sort();
        let wanted: Vec<_> = (0..DOOR_IMAGES).step_by(DOOR_LOOKS).collect();
        assert_eq!(images, wanted);
        // La largeur est ecrite dans l'entete du PNG.
        let png = std::fs::read("assets/door.png").unwrap();
        let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
        assert_eq!(width as usize, 30 * DOOR_IMAGES);
    }

    /// Fermee, elle clignote ; puis chaque image de l'ouverture, dans l'ordre.
    #[test]
    fn a_door_opens_step_by_step() {
        assert_eq!([0.0, 0.6].map(|clock| door_look(0.0, clock)), [0, 1]);
        let mut looks: Vec<_> = (1..=100)
            .map(|part| door_look(part as f32 / 100.0, 0.0))
            .collect();
        assert!(looks.is_sorted());
        looks.dedup();
        assert_eq!(looks, (2..DOOR_LOOKS).collect::<Vec<_>>());
    }

    /// Dans la cale, l'ecran attend le heros et le capitaine dort.
    #[test]
    fn the_ship_waits_while_the_hero_is_in_the_hold() {
        let mut level = Level::new(Levels::load().get(15).unwrap());
        let inside = level.portals[0].1;
        let (mut position, mut velocity) = (inside, Vec2::ZERO);
        let scroll = level.scroll.unwrap();
        assert!(!scroll.hold(&mut position, &mut velocity, &level, 500.0));
        assert_eq!(position, inside);
        let boss = level.boss.as_mut().unwrap();
        for _ in 0..60 {
            boss.act(inside, 1.0 / 60.0);
        }
        assert!(!boss.is_fighting());
    }
}
