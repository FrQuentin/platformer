//! Les mines des abysses : elles bipent quand le heros approche, puis
//! explosent. Les toucher les fait sauter tout de suite, et une explosion
//! declenche les mines voisines. Les animaux trop pres n'y survivent pas.

use bevy::{audio::Volume, prelude::*};

use crate::{
    access::{Notice, What},
    achievements::Feat,
    ambience::nearness,
    art::Art,
    camera::{SHAKE_TIME, Shake},
    enemy::{Enemy, Look, squash},
    hazard::{Hazard, Trap},
    level::{Level, LevelEntity},
    particles::jelly_bits,
    physics::{TILE, overlaps, step},
    player::{PLAYER_SIZE, Player},
    settings::Settings,
    shock::shock,
    sound::volume,
    times::LevelTime,
};

/// A cette distance du heros, elle s'arme.
const SIGHT: f32 = 2.8 * TILE;
/// Du premier bip a l'explosion, et l'instant de chaque bip.
const FUSE: f32 = 0.95;
const BEEPS: [f32; 5] = [0.0, 0.3, 0.52, 0.68, 0.8];
/// L'explosion blesse pendant ce temps, si le heros est a cette distance.
const BLAST: f32 = 0.15;
const BLAST_REACH: f32 = 62.0;
/// Le temps que dure son image.
pub const FLASH: f32 = 0.4;
/// Elle fait sauter les mines plus proches que ca, un instant apres.
const CHAIN_REACH: f32 = 3.2 * TILE;
const CHAIN_DELAY: f32 = 0.15;

/// Les animaux plus proches que ca sautent avec elle. Le solveur l'ignore :
/// le niveau doit etre faisable sans.
const CATCH: f32 = 2.6 * TILE;

const BODY: Vec2 = Vec2::splat(26.0);
/// Les images de mine.png : eteinte, puis allumee.
pub const LOOKS: usize = 2;
const SIZE: Vec2 = Vec2::splat(44.0);
/// Les images de blast.png, sous l'eau. Autant suivent pour la TNT.
pub const FLASHES: usize = 4;
pub const FLASH_SIZE: Vec2 = Vec2::splat(144.0);

#[derive(Clone, Copy)]
pub struct Mine {
    home: Vec2,
    /// La longueur de sa chaine, jusqu'au fond.
    chain: f32,
    clock: f32,
    /// Depuis quand elle est armee.
    fuse: Option<f32>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    Beep,
    Blast,
}

impl Mine {
    /// `free` : les cases libres sous la sienne.
    pub fn new(home: Vec2, free: usize) -> Self {
        Self {
            home,
            chain: (free as f32 + 0.5) * TILE,
            clock: home.x, // les voisines ne bougent pas ensemble
            fuse: None,
        }
    }

    /// Elle flotte doucement.
    fn place(&self) -> Vec2 {
        self.home + Vec2::Y * 4.0 * (self.clock * 1.7).sin()
    }

    fn act(&mut self, hero: Vec2, dt: f32) -> Option<Event> {
        self.clock += dt;
        let place = self.place();
        let Some(fuse) = &mut self.fuse else {
            if hero.distance(place) > SIGHT {
                return None;
            }
            self.fuse = Some(0.0);
            return Some(Event::Beep);
        };
        let before = *fuse;
        *fuse += dt;
        if before < FUSE && overlaps(hero, PLAYER_SIZE, place, BODY) {
            *fuse = FUSE;
        }
        let passes = |instant: f32| before < instant && *fuse >= instant;
        if passes(FUSE) {
            Some(Event::Blast)
        } else {
            BEEPS.into_iter().any(passes).then_some(Event::Beep)
        }
    }

    /// Son explosion touche-t-elle le heros ? `margin` : pour le solveur.
    pub fn hurts(&self, hero: Vec2, margin: f32) -> bool {
        let explodes = |fuse| (FUSE..FUSE + BLAST).contains(&fuse);
        self.fuse.is_some_and(explodes) && hero.distance(self.place()) < BLAST_REACH + margin
    }

    /// Le centre et la portee de son explosion.
    pub fn blast(&self) -> (Vec2, f32) {
        (self.place(), BLAST_REACH)
    }

    /// Entre un bip et la moitie du temps jusqu'au suivant.
    fn is_lit(&self) -> bool {
        self.fuse.is_some_and(|fuse| {
            let last = BEEPS.into_iter().rfind(|&beep| fuse >= beep);
            last.is_some_and(|beep| fuse - beep < 0.09)
        })
    }
}

/// Un pas de temps pour toutes les mines. Ne depend que de ses arguments : le
/// solveur a les memes. Donne ce qui s'entend, et ou.
pub fn act_all(mines: &mut [Mine], hero: Vec2, dt: f32) -> Vec<(Event, Vec2)> {
    let mut events = Vec::new();
    for mine in mines.iter_mut() {
        if let Some(event) = mine.act(hero, dt) {
            events.push((event, mine.place()));
        }
    }
    for &(_, center) in events.iter().filter(|(event, _)| *event == Event::Blast) {
        for mine in mines.iter_mut() {
            let late = mine.fuse.is_none_or(|fuse| fuse < FUSE - CHAIN_DELAY);
            if late && mine.place().distance(center) < CHAIN_REACH {
                mine.fuse = Some(FUSE - CHAIN_DELAY);
            }
        }
    }
    events
}

/// Les meduses prises dans cette explosion quittent le niveau. Donne leur case
/// de depart, et l'endroit ou elles etaient.
fn catch_jellies(hazards: &mut Vec<Hazard>, center: Vec2, time: f32) -> Vec<(Vec2, Vec2)> {
    let mut caught = Vec::new();
    hazards.retain(|hazard| {
        let place = hazard.pose(time).center;
        let hit = hazard.trap == Trap::Jelly && place.distance(center) < CATCH;
        if hit {
            caught.push((hazard.home, place));
        }
        !hit
    });
    caught
}

/// Une image d'une mine : son numero dans le niveau, et ce que c'est.
#[derive(Component)]
pub struct Floater {
    index: usize,
    part: Part,
}

#[derive(PartialEq)]
enum Part {
    Body,
    Chain,
    Flash,
}

/// Le bip, puis l'explosion.
#[derive(Resource)]
pub struct Alarms([Handle<AudioSource>; 2]);

pub fn load_alarms(mut commands: Commands, assets: Res<AssetServer>) {
    let sounds = ["beep", "explosion"];
    commands.insert_resource(Alarms(
        sounds.map(|name| assets.load(format!("sounds/{name}.ogg"))),
    ));
}

pub fn sprite(art: &Art) -> Sprite {
    Sprite {
        custom_size: Some(SIZE),
        ..art.mine.sprite(0)
    }
}

pub fn spawn_mines(commands: &mut Commands, art: &Art, level: &Level) {
    for (index, mine) in level.mines.iter().enumerate() {
        let mut spawn = |part, sprite: Sprite, size: Vec2, place: Vec2, depth: f32| {
            commands.spawn((
                LevelEntity,
                Floater { index, part },
                Sprite {
                    custom_size: Some(size),
                    ..sprite
                },
                Transform::from_translation(place.extend(depth)),
            ));
        };
        spawn(Part::Body, art.mine.sprite(0), SIZE, mine.home, 2.5);
        spawn(Part::Flash, art.blast.sprite(0), FLASH_SIZE, mine.home, 3.8);
        // La chaine se repete du fond jusqu'a elle.
        let chain = Sprite {
            image_mode: SpriteImageMode::Tiled {
                tile_x: false,
                tile_y: true,
                stretch_value: 2.0,
            },
            ..Sprite::from_image(art.chain.clone())
        };
        let size = Vec2::new(12.0, mine.chain);
        let middle = mine.home - Vec2::Y * mine.chain / 2.0;
        spawn(Part::Chain, chain, size, middle, 0.3);
    }
}

/// Dans l'editeur, aucune n'explose.
pub fn settle_mines(mut floaters: Query<(&Floater, &mut Sprite)>) {
    for (floater, mut sprite) in &mut floaters {
        if matches!(floater.part, Part::Flash) {
            sprite.color.set_alpha(0.0);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn mine_movement(
    mut commands: Commands,
    time: Res<Time>,
    level_time: Res<LevelTime>,
    alarms: Res<Alarms>,
    settings: Res<Settings>,
    mut level: ResMut<Level>,
    hero: Single<&Transform, (With<Player>, Without<Floater>)>,
    mut floaters: Query<(&Floater, &mut Transform, &mut Sprite)>,
    mut enemies: Query<(Entity, &Enemy, &Look, &mut Sprite), Without<Floater>>,
    hazards: Query<(Entity, &Hazard)>,
    mut feats: MessageWriter<Feat>,
    mut shake: ResMut<Shake>,
    mut notices: MessageWriter<Notice>,
) {
    let place = hero.translation.truncate();
    let mut near = [0.0_f32; 2];
    for (event, center) in act_all(&mut level.mines, place, step(&time)) {
        let loud = nearness(place.distance(center), 16.0);
        near[event as usize] = near[event as usize].max(loud);
        let what = match event {
            Event::Beep => What::Alarm,
            Event::Blast => What::Explosion,
        };
        notices.write(Notice::at(what, center));
        if event == Event::Blast {
            shock(&mut commands, center);
            shake.0 = shake.0.max(1.3 * loud * SHAKE_TIME);
            for (entity, enemy, look, mut sprite) in &mut enemies {
                if enemy.position.distance(center) < CATCH {
                    squash(&mut commands, entity, look, &mut sprite);
                    feats.write_batch([Feat::Enemy, Feat::Blast]);
                }
            }
            let now = level_time.seconds();
            for (home, place) in catch_jellies(&mut level.hazards, center, now) {
                jelly_bits(&mut commands, place);
                feats.write_batch([Feat::Enemy, Feat::Blast]);
                let jelly = |hazard: &Hazard| hazard.trap == Trap::Jelly && hazard.home == home;
                for (entity, _) in hazards.iter().filter(|(_, hazard)| jelly(hazard)) {
                    commands.entity(entity).despawn();
                }
            }
        }
    }
    for (near, sound) in near.into_iter().zip(&alarms.0) {
        if near > 0.0 {
            let volume = volume(&settings, settings.sfx) * Volume::Linear(near);
            commands.spawn((
                AudioPlayer::new(sound.clone()),
                PlaybackSettings::DESPAWN.with_volume(volume),
            ));
        }
    }
    for (floater, mut transform, mut sprite) in &mut floaters {
        let mine = &level.mines[floater.index];
        let burst = mine.fuse.map_or(-1.0, |fuse| (fuse - FUSE) / FLASH);
        let (shown, image) = match floater.part {
            Part::Flash => (
                (0.0..1.0).contains(&burst),
                (burst.clamp(0.0, 0.99) * FLASHES as f32) as usize,
            ),
            _ => (burst < 0.0, usize::from(mine.is_lit())),
        };
        sprite.color.set_alpha(if shown { 1.0 } else { 0.0 });
        if floater.part != Part::Chain {
            transform.translation.y = mine.place().y;
        }
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = image;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{item::Item, level::Levels, player::SWIM_SPEED};

    const DT: f32 = 1.0 / 60.0;

    fn mine() -> Mine {
        Mine::new(Vec2::new(1000.0, 200.0), 3)
    }

    /// Le heros nage a cette hauteur et cette vitesse : est-il blesse ?
    fn swims_by(height: f32, speed: f32) -> bool {
        let mut mines = [mine()];
        let mut hero = mines[0].home + Vec2::new(-200.0, height);
        (0..600).any(|_| {
            hero.x += speed * DT;
            act_all(&mut mines, hero, DT);
            mines[0].hurts(hero, 0.0)
        })
    }

    #[test]
    fn swimming_past_is_safe_but_not_slowly() {
        assert!(!swims_by(45.0, SWIM_SPEED));
        assert!(swims_by(45.0, SWIM_SPEED / 2.0));
        // En plein dessus, elle saute aussitot ; tres loin, elle dort.
        assert!(swims_by(0.0, SWIM_SPEED));
        assert!(!swims_by(120.0, SWIM_SPEED / 2.0));
    }

    #[test]
    fn a_blast_sets_off_the_neighbours_only_once() {
        let mut mines = [mine(); 3];
        mines[1].home.x += 2.5 * TILE;
        mines[2].home.x += 9.0 * TILE;
        let hero = mines[0].home - Vec2::X * 80.0;
        let mut blasts = Vec::new();
        for _ in 0..600 {
            let events = act_all(&mut mines, hero, DT);
            blasts.extend(
                events
                    .into_iter()
                    .filter(|(event, _)| *event == Event::Blast),
            );
        }
        assert_eq!(blasts.len(), 2);
        assert!(mines[2].fuse.is_none());
    }

    #[test]
    fn a_blast_only_catches_close_jellies() {
        let center = Vec2::new(1000.0, 200.0);
        let at = |trap, x: f32| Hazard {
            trap,
            home: center + Vec2::X * x,
        };
        let mut hazards = vec![
            at(Trap::Jelly, 10.0),
            at(Trap::Jelly, 200.0),
            at(Trap::FloorSpikes, 10.0),
        ];
        // Au moment ou la premiere passe a la hauteur de la mine.
        let time = (0..500).map(|i| i as f32 / 100.0);
        let time = time
            .min_by_key(|&time| hazards[0].pose(time).center.distance(center) as i32)
            .unwrap();
        let caught = catch_jellies(&mut hazards, center, time);
        assert_eq!(caught.len(), 1);
        assert_eq!(caught[0].0, center + Vec2::X * 10.0);
        assert_eq!(hazards.len(), 2);
    }

    /// Dans l'eau, et loin de l'endroit ou l'on revient.
    #[test]
    fn mines_are_well_placed() {
        let levels = Levels::load();
        let mut count = 0;
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            count += level.mines.len();
            for mine in &level.mines {
                assert!(level.swims(mine.home), "niveau {number}, {}", mine.home);
                let far = |place: Vec2| place.distance(mine.home) > SIGHT + 2.0 * TILE;
                let mut items = level.items.iter();
                let safe = far(level.spawn)
                    && items.all(|(item, place)| *item != Item::Checkpoint || far(*place));
                assert!(safe, "niveau {number}, {}", mine.home / TILE);
            }
        }
        assert!(count > 0);
    }
}
