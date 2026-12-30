//! Le fantome de course : Kitsu court contre sa meilleure course, en
//! transparence. Elle est notee pendant le niveau, et gardee si elle est la plus
//! rapide. Rien que du decor : il ne touche a rien. Se coupe dans les reglages.
//! Les fantomes qui font peur sont dans ghost.rs.

use std::collections::BTreeMap;

use bevy::{prelude::*, sprite::Anchor};
use serde::{Deserialize, Serialize};

use crate::{
    art::{Animated, Art},
    disk,
    game::{Game, Status},
    hero,
    level::{Fixture, LevelEntity},
    menu::AppState,
    note::Dip,
    physics::TILE,
    player::Player,
    players::{self, path_of},
    save::write_json,
    second::Second,
    settings::Settings,
    tanuki::{self, Tanuki},
    times::LevelTime,
    wolf,
};

const FILE: &str = "races.json";
/// Le temps entre deux places notees. Entre elles, il glisse de l'une a l'autre.
const STEP: f32 = 1.0 / 15.0;
/// Une course plus longue n'est pas gardee : un quart d'heure.
const LONGEST: usize = 15 * 60 * 15;
/// Plus loin entre deux places, c'est un tuyau, une porte ou une reapparition : il
/// ne traverse pas l'ecran.
const LEAP: f32 = 3.0 * TILE;
/// Derriere le heros et son compagnon, devant les ennemis.
const DEPTH: f32 = 2.6;
/// Son opacite, et celle qu'il a tout pres du heros, pour ne pas le cacher.
const FAINT: f32 = 0.6;
const FAINTER: f32 = 0.2;
/// Arrive, il disparait en ce temps-la.
const VANISH: f32 = 0.6;

/// Ou il etait, et son image.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Spot {
    x: i32,
    y: i32,
    image: usize,
    left: bool,
    wolf: bool,
    mount: Option<Mount>,
}

/// Le tanuki qu'il montait : son image, qui dit aussi son pelage, ou elle etait
/// par rapport a lui, et de combien il etait assis plus haut.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Mount {
    image: usize,
    x: i32,
    y: i32,
    seat: i32,
}

impl Spot {
    fn place(&self) -> Vec2 {
        IVec2::new(self.x, self.y).as_vec2()
    }
}

/// Une course gardee. Le chemin est un texte compact : pour chaque place, de
/// combien il a bouge, et son image. Un nombre par ligne ferait un fichier
/// enorme.
#[derive(Clone, Serialize, Deserialize)]
struct Race {
    tenths: u32,
    path: String,
}

fn write(spots: &[Spot]) -> String {
    let mut last = Spot::default();
    let mut words = Vec::with_capacity(spots.len());
    for spot in spots {
        let look = spot.image * 4 + usize::from(spot.left) + 2 * usize::from(spot.wolf);
        let mut word = format!("{} {} {look}", spot.x - last.x, spot.y - last.y);
        if let Some(Mount { image, x, y, seat }) = spot.mount {
            word += &format!(" {image} {x} {y} {seat}");
        }
        words.push(word);
        last = *spot;
    }
    words.join(",")
}

/// Rien si le fichier a ete abime.
fn read(path: &str) -> Option<Vec<Spot>> {
    let (mut x, mut y) = (0_i32, 0_i32);
    let spot = |text: &str| {
        let mut words = text.split(' ');
        x = x.checked_add(words.next()?.parse().ok()?)?;
        y = y.checked_add(words.next()?.parse().ok()?)?;
        let look: usize = words.next()?.parse().ok()?;
        // Rien de plus a pied, ni dans les courses d'avant le tanuki.
        let mount = match words.next() {
            Some(image) => Some(Mount {
                image: image.parse().ok()?,
                x: words.next()?.parse().ok()?,
                y: words.next()?.parse().ok()?,
                seat: words.next()?.parse().ok()?,
            }),
            None => None,
        };
        Some(Spot {
            x,
            y,
            image: look / 4,
            left: look % 2 == 1,
            wolf: look / 2 % 2 == 1,
            mount,
        })
    };
    path.split(',').map(spot).collect()
}

/// La meilleure course de chaque niveau.
#[derive(Resource, Default, Serialize, Deserialize)]
pub struct Races(BTreeMap<usize, Race>);

impl Races {
    pub fn load() -> Self {
        disk::read(&path_of(players::current(), FILE)).unwrap_or_default()
    }

    /// Garde cette course si aucune n'est plus rapide. Un record d'avant les
    /// fantomes n'a pas de course : la premiere finie en tient lieu.
    fn keep(&mut self, level: usize, tenths: u32, spots: &[Spot]) -> bool {
        let faster = self.0.get(&level).is_none_or(|race| tenths < race.tenths);
        let whole = !spots.is_empty() && spots.len() < LONGEST;
        if faster && whole {
            let path = write(spots);
            self.0.insert(level, Race { tenths, path });
        }
        faster && whole
    }

    pub fn store(&self) {
        if let Err(error) = write_json(FILE, self) {
            warn!("Impossible d'enregistrer les courses : {error}");
        }
    }
}

/// La course en cours, et celle du fantome.
#[derive(Resource, Default)]
pub struct Run {
    level: usize,
    /// Le chronometre a l'image d'avant : s'il recule, le niveau recommence.
    clock: Option<f32>,
    spots: Vec<Spot>,
    rival: Vec<Spot>,
}

impl Run {
    /// Le niveau vient-il de commencer ?
    fn starts(&mut self, level: usize, now: f32) -> bool {
        let before = self.clock.replace(now);
        let same = self.level == level && before.is_some_and(|before| before <= now);
        self.level = level;
        !same
    }

    /// Note sa place, a intervalles reguliers.
    fn note(&mut self, now: f32, spot: Spot) {
        while self.spots.len() < LONGEST && self.spots.len() as f32 * STEP <= now {
            self.spots.push(spot);
        }
    }
}

/// Sa place a cet instant, son image, et ce qui reste de lui, de 1 a 0.
fn ghost_at(spots: &[Spot], now: f32) -> Option<(Vec2, Spot, f32)> {
    let index = (now / STEP) as usize;
    let last = spots.last()?;
    let Some(next) = spots.get(index + 1) else {
        let since = now - (spots.len() - 1) as f32 * STEP;
        let left = 1.0 - since / VANISH;
        return (left > 0.0).then_some((last.place(), *last, left.min(1.0)));
    };
    let spot = spots[index];
    let (from, to) = (spot.place(), next.place());
    let place = if from.distance(to) > LEAP {
        from
    } else {
        from.lerp(to, now / STEP - index as f32)
    };
    Some((place, spot, 1.0))
}

#[derive(Component)]
pub struct Rival;
/// Son tanuki.
#[derive(Component)]
pub struct RivalMount;

/// Apres les images du heros.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn run_race(
    mut commands: Commands,
    game: Res<Game>,
    time: Res<LevelTime>,
    settings: Res<Settings>,
    races: Res<Races>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    hero: Single<
        (&Player, &Transform, &Sprite, &Animated, &Dip),
        (Without<Rival>, Without<RivalMount>, Without<Second>),
    >,
    tanukis: Query<(&Tanuki, &Transform, &Sprite), (Without<Rival>, Without<RivalMount>)>,
    mut rival: Query<(&mut Transform, &mut Sprite, &mut Anchor), With<Rival>>,
    mut ridden: Query<(&mut Transform, &mut Sprite), (With<RivalMount>, Without<Rival>)>,
) {
    let (player, place, sprite, animation, dip) = hero.into_inner();
    let here = place.translation.truncate();
    let now = time.seconds();
    if run.starts(game.level, now) {
        run.spots.clear();
        let race = races.0.get(&game.level);
        run.rival = race.and_then(|race| read(&race.path)).unwrap_or_default();
    }
    if game.status == Status::Playing {
        let under = tanukis
            .iter()
            .filter(|(tanuki, ..)| tanuki.is_ridden())
            .min_by(|a, b| a.0.gap(here).total_cmp(&b.0.gap(here)));
        let mount = under.filter(|_| player.mount).map(|(_, at, picture)| {
            let gap = (at.translation.truncate() - here).round().as_ivec2();
            Mount {
                image: picture
                    .texture_atlas
                    .as_ref()
                    .map_or(0, |atlas| atlas.index),
                x: gap.x,
                y: gap.y,
                seat: dip.seat.round() as i32,
            }
        });
        let spot = Spot {
            x: here.x.round() as i32,
            y: here.y.round() as i32,
            image: animation.first,
            left: sprite.flip_x,
            wolf: player.looks_wolf(),
            mount,
        };
        run.note(now, spot);
    }

    if run.rival.is_empty() {
        return;
    }
    let (Ok((mut transform, mut image, mut anchor)), Ok((mut below, mut tanuki))) =
        (rival.single_mut(), ridden.single_mut())
    else {
        // Il part avec le niveau.
        commands.spawn((
            LevelEntity,
            Fixture,
            Rival,
            art.hero.sprite(0),
            Anchor::default(),
            Transform::from_xyz(0.0, -1000.0, DEPTH),
        ));
        commands.spawn((
            LevelEntity,
            Fixture,
            RivalMount,
            Sprite {
                color: Color::NONE,
                ..art.tanuki.sprite(0)
            },
            tanuki::anchor(),
            Transform::from_xyz(0.0, -1000.0, DEPTH - 0.05),
        ));
        return;
    };
    let shown = ghost_at(&run.rival, now).filter(|_| settings.show_race);
    let Some((at, spot, left)) = shown else {
        // Pas `Visibility` : elle est a l'ecran d'accueil, qui la remet a tout le
        // niveau (voir title.rs).
        (image.color, tanuki.color) = (Color::NONE, Color::NONE);
        return;
    };
    let seat = spot.mount.map_or(0, |mount| mount.seat) as f32;
    transform.translation = (at + Vec2::Y * seat).extend(DEPTH);
    let (sheet, cell, ahead) = if spot.wolf {
        (&art.wolf, wolf::SIZE, 2.0)
    } else {
        (&art.hero, hero::SIZE, 0.0)
    };
    let size = cell.as_vec2() * 2.0;
    let side = if spot.left { -1.0 } else { 1.0 };
    let near = (here.distance(at) / (2.5 * TILE)).min(1.0);
    let faint = FAINTER + (FAINT - FAINTER) * near;
    // Un reflet bleu pale. L'orange n'a presque pas de bleu : il faut le pousser
    // fort, comme pour la trainee du dash (voir hero.rs).
    let color = Color::linear_rgba(0.5, 2.2, 18.0, faint * left);
    if let Some(mount) = spot.mount {
        let gap = IVec2::new(mount.x, mount.y).as_vec2();
        below.translation = (at + gap).extend(DEPTH - 0.05);
        *tanuki = Sprite {
            custom_size: Some(tanuki::SIZE.as_vec2() * 2.0),
            flip_x: spot.left,
            color,
            ..art.tanuki.sprite(mount.image)
        };
    } else {
        tanuki.color = Color::NONE;
    }
    *image = Sprite {
        custom_size: Some(size),
        flip_x: spot.left,
        color,
        ..sheet.sprite(spot.image)
    };
    anchor.0 = Vec2::new(-side * ahead / size.x, hero::FEET / size.y - 0.5);
}

/// Le niveau est fini : la course compte aux memes conditions que le temps
/// (voir menu.rs).
fn keep_race(game: Res<Game>, time: Res<LevelTime>, run: Res<Run>, mut races: ResMut<Races>) {
    let fair = game.status == Status::Won && game.counts() && !time.slowed;
    if fair && run.level == game.level && races.keep(game.level, time.tenths(), &run.spots) {
        races.store();
    }
}

pub struct RacePlugin;

impl Plugin for RacePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Races::load())
            .init_resource::<Run>()
            .add_systems(OnEnter(AppState::Transition), keep_race);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::load_art;

    fn spots(count: i32) -> Vec<Spot> {
        let spot = |i: i32| Spot {
            x: 100 + 9 * i,
            y: 80 - i % 7,
            image: (i % 40) as usize,
            left: i % 3 == 0,
            wolf: i % 5 == 0,
            mount: (i % 4 == 0).then_some(Mount {
                image: i as usize % 90,
                x: 12 - i % 24,
                y: -14,
                seat: i % 29,
            }),
        };
        (0..count).map(spot).collect()
    }

    #[test]
    fn a_race_survives_the_file() {
        let path = spots(500);
        assert_eq!(read(&write(&path)), Some(path.clone()));
        let mut races = Races::default();
        assert!(races.keep(3, 400, &path));
        let text = serde_json::to_string_pretty(&races).unwrap();
        // Une demi-minute tient en quelques Ko.
        assert!(text.len() < 8_000, "{}", text.len());
        let races: Races = serde_json::from_str(&text).unwrap();
        assert_eq!(read(&races.0[&3].path), Some(path));
        // Une course d'avant le tanuki se lit toujours.
        assert_eq!(read("80 80 76,3 0 77").unwrap()[1].mount, None);
        for broken in [
            "",
            "1 2",
            "1 2 3 4",
            "1 2 x",
            "1 2 3,,",
            "2147483647 0 0,1 0 0",
        ] {
            assert_eq!(read(broken), None, "{broken}");
        }
    }

    #[test]
    fn only_the_fastest_stays() {
        let mut races = Races::default();
        assert!(races.keep(1, 300, &spots(10)));
        assert!(!races.keep(1, 300, &spots(20)));
        assert!(!races.keep(1, 350, &spots(20)));
        assert!(races.keep(1, 250, &spots(20)));
        assert!(races.keep(2, 900, &spots(5)));
        assert_eq!((races.0[&1].tenths, races.0.len()), (250, 2));
        // Ni une course vide, ni une course sans fin.
        assert!(!races.keep(4, 1, &[]));
        assert!(!races.keep(4, 1, &vec![Spot::default(); LONGEST]));
    }

    /// Quel que soit le nombre d'images par seconde, il repasse au meme endroit au
    /// meme moment.
    #[test]
    fn he_runs_the_same_race_again() {
        for rate in [10.0, 30.0, 60.0, 144.0] {
            let mut run = Run::default();
            assert!(run.starts(1, 0.0));
            let walk = |now: f32| 100.0 + 200.0 * now;
            for i in 0..(5.0 * rate) as i32 {
                let now = i as f32 / rate;
                assert!(i == 0 || !run.starts(1, now));
                let x = walk(now).round() as i32;
                run.note(now, Spot { x, ..default() });
            }
            for i in 0..45 {
                let now = i as f32 / 10.0;
                let (place, _, left) = ghost_at(&run.spots, now).unwrap();
                let late = (place.x - walk(now)).abs();
                assert!(late < 200.0 / rate + 2.0, "{rate} : {late}");
                assert_eq!(left, 1.0);
            }
            assert!(ghost_at(&run.spots, 6.0).is_none(), "il a disparu");
        }
        assert!(ghost_at(&[], 0.0).is_none());
    }

    #[test]
    fn pipes_and_falls_are_not_crossed() {
        let far = |x| Spot { x, ..default() };
        let path = [far(0), far(1000), far(1010)];
        let (place, ..) = ghost_at(&path, STEP * 0.9).unwrap();
        assert_eq!(place.x, 0.0);
        let (place, ..) = ghost_at(&path, STEP * 1.5).unwrap();
        assert!((place.x - 1005.0).abs() < 0.1);
    }

    #[test]
    fn a_restart_begins_a_new_race() {
        let mut run = Run::default();
        assert!(run.starts(1, 0.0) && !run.starts(1, 4.0));
        // Le chronometre ne bouge plus : la fete de la fin, ou un pouvoir.
        assert!(!run.starts(1, 4.0));
        assert!(run.starts(1, 0.1));
        assert!(run.starts(2, 5.0));
    }

    /// Le premier niveau, avec ces courses.
    fn stage(races: Races) -> App {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<TextureAtlasLayout>()
            .add_systems(Startup, load_art)
            .insert_resource(races)
            .init_resource::<Game>()
            .init_resource::<LevelTime>()
            .init_resource::<Settings>()
            .init_resource::<Run>()
            .add_systems(Update, run_race);
        let idle = Animated {
            first: 0,
            frames: 1,
            fps: 1.0,
        };
        app.world_mut().spawn((
            Player::default(),
            Transform::default(),
            Sprite::default(),
            idle,
        ));
        app
    }

    /// Coupe dans les reglages, il disparait, et revient quand on le rallume.
    #[test]
    fn the_setting_hides_him() {
        let mut races = Races::default();
        races.keep(1, 300, &spots(200));
        let mut app = stage(races);
        app.update();
        for shown in [true, false, true] {
            app.world_mut().resource_mut::<Settings>().show_race = shown;
            app.update();
            let mut rival = app.world_mut().query_filtered::<&Sprite, With<Rival>>();
            let alpha = rival.single(app.world()).unwrap().color.alpha();
            assert_eq!(alpha > 0.0, shown);
        }
    }

    /// Son tanuki se voit sous lui, avec son pelage, et seulement s'il le montait.
    #[test]
    fn he_rides_his_tanuki_again() {
        let mount = Mount {
            image: 2 * tanuki::image::COUNT + 3,
            x: 12,
            y: -14,
            seat: 28,
        };
        for mount in [Some(mount), None] {
            let spot = Spot {
                x: 500,
                y: 80,
                mount,
                ..default()
            };
            let mut races = Races::default();
            races.keep(1, 300, &[spot; 50]);
            let mut app = stage(races);
            (0..2).for_each(|_| app.update());
            let world = app.world_mut();
            let mut fox = world.query_filtered::<&Transform, With<Rival>>();
            let height = fox.single(world).unwrap().translation.y;
            assert_eq!(height, if mount.is_some() { 108.0 } else { 80.0 });
            let mut below = world.query_filtered::<(&Transform, &Sprite), With<RivalMount>>();
            let (place, sprite) = below.single(world).unwrap();
            assert_eq!(sprite.color.alpha() > 0.0, mount.is_some());
            if let Some(mount) = mount {
                assert_eq!(place.translation.truncate(), Vec2::new(512.0, 66.0));
                assert_eq!(sprite.texture_atlas.as_ref().unwrap().index, mount.image);
            }
        }
    }
}
