//! Les stalactites, differentes dans chaque monde : elles tremblent quand le heros approche,
//! tombent, assomment les ennemis dessous, se brisent, puis repoussent.

use bevy::{audio::Volume, prelude::*};

use crate::{
    access::{Notice, What},
    achievements::Feat,
    ambience::nearness,
    art::Art,
    camera::{SHAKE_TIME, Shake},
    enemy::{Enemy, Look, squash},
    level::{Level, LevelEntity, Theme},
    pan::{Heard, Loudest, placed},
    particles::icicle_shards,
    physics::{TILE, overlaps, step},
    player::Player,
    settings::Settings,
    sound::{Sfx, volume},
};

/// A quelle distance, sur les cotes, le heros la reveille.
const SIGHT: f32 = 5.0 * TILE;
/// Elle tremble avant de tomber, de plus en plus vite.
const TREMBLE: f32 = 0.5;
const FALL: f32 = 1100.0;
/// Le temps qu'elle met a revenir, puis a grandir.
const AWAY: f32 = 2.5;
const GROW: f32 = 0.6;

/// Les images de icicle.png : une grande et une double, une ligne par monde.
pub const LOOKS: usize = 2;
pub const SIZE: Vec2 = Vec2::new(TILE, 1.5 * TILE);
/// La partie qui blesse.
const CORE: Vec2 = Vec2::new(14.0, 38.0);

#[derive(Clone, Copy)]
pub struct Icicle {
    /// Le milieu de sa case, sous le plafond.
    home: Vec2,
    /// De combien elle tombe avant que sa pointe touche le sol.
    drop: f32,
    /// Depuis quand elle est reveillee.
    clock: Option<f32>,
}

/// Ce qui vient de lui arriver.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    Crack,
    /// Elle se brise a cet endroit.
    Crash(Vec2),
}

impl Icicle {
    /// `free` : les cases libres sous la sienne.
    pub fn new(home: Vec2, free: usize) -> Self {
        Self {
            home,
            drop: (free as f32 + 1.0) * TILE - SIZE.y,
            clock: None,
        }
    }

    fn landing(&self) -> f32 {
        TREMBLE + (2.0 * self.drop / FALL).sqrt()
    }

    pub fn act(&mut self, hero: Vec2, dt: f32) -> Option<Event> {
        let Some(clock) = &mut self.clock else {
            // Elle ignore ceux qui passent sous son sol, ou au-dessus d'elle.
            let floor = self.home.y - self.drop - SIZE.y;
            let near =
                (hero.x - self.home.x).abs() < SIGHT && (floor..self.home.y).contains(&hero.y);
            self.clock = near.then_some(0.0);
            return near.then_some(Event::Crack);
        };
        let before = *clock;
        *clock += dt;
        let now = *clock;
        let landing = self.landing();
        if now > landing + AWAY + GROW {
            self.clock = None;
        }
        let tip = self.home + Vec2::Y * (TILE / 2.0 - SIZE.y - self.drop);
        (before < landing && now >= landing).then_some(Event::Crash(tip))
    }

    /// Le milieu de son bord superieur, et sa taille : 0 si elle est brisee.
    fn pose(&self) -> (Vec2, f32) {
        let mut top = self.home + Vec2::Y * TILE / 2.0;
        let clock = self.clock.unwrap_or(0.0);
        let landing = self.landing();
        if clock >= landing {
            let grown = (clock - landing - AWAY) / GROW;
            return (top, grown.clamp(0.0, 1.0));
        }
        if clock < TREMBLE {
            top.x += (clock * 75.0).sin() * 2.5 * clock / TREMBLE;
        } else {
            top.y -= FALL * (clock - TREMBLE).powi(2) / 2.0;
        }
        (top, 1.0)
    }

    /// Zone mortelle (centre, taille). Elle ne blesse pas en repoussant.
    pub fn area(&self) -> Option<(Vec2, Vec2)> {
        let (top, grown) = self.pose();
        (grown == 1.0).then_some((top - Vec2::Y * 21.0, CORE))
    }

    /// Touche-t-elle cet ennemi en tombant ? `event` : ce que vient de rendre
    /// `act`. Immobile, elle ne fait rien a ceux qui volent.
    fn strikes(&self, event: Option<Event>, enemy: &Enemy) -> bool {
        let falling = self.clock.is_some_and(|clock| clock >= TREMBLE);
        let zone = match event {
            // Meme si l'image d'avant etait encore trop haute.
            Some(Event::Crash(tip)) => Some((tip + Vec2::Y * CORE.y / 2.0, CORE)),
            _ => self.area().filter(|_| falling),
        };
        !enemy.is_untouchable()
            && zone
                .is_some_and(|(center, size)| overlaps(enemy.position, enemy.size(), center, size))
    }
}

/// L'image d'une stalactite : son numero dans le niveau.
#[derive(Component)]
pub struct Hanging(usize);

/// Elle craque, puis se brise : le verre, ou la pierre.
#[derive(Resource)]
pub struct Cracks([Handle<AudioSource>; 3]);

pub fn load_cracks(mut commands: Commands, assets: Res<AssetServer>) {
    let sounds = ["crack", "shatter", "rubble"];
    commands.insert_resource(Cracks(
        sounds.map(|name| assets.load(format!("sounds/{name}.ogg"))),
    ));
}

pub fn sprite(art: &Art, theme: Theme, index: usize) -> Sprite {
    Sprite {
        custom_size: Some(SIZE),
        ..art.icicle.sprite(LOOKS * theme.row() + index % LOOKS)
    }
}

pub fn spawn_icicles(commands: &mut Commands, art: &Art, level: &Level) {
    for (index, icicle) in level.icicles.iter().enumerate() {
        commands.spawn((
            LevelEntity,
            Hanging(index),
            sprite(art, level.theme, index),
            Transform::from_translation(icicle.home.extend(0.4)),
        ));
    }
}

#[allow(clippy::too_many_arguments)]
pub fn icicle_movement(
    mut commands: Commands,
    time: Res<Time>,
    cracks: Res<Cracks>,
    settings: Res<Settings>,
    mut level: ResMut<Level>,
    hero: Single<&Transform, (With<Player>, Without<Hanging>)>,
    mut hanging: Query<(&Hanging, &mut Transform)>,
    mut shake: ResMut<Shake>,
    mut enemies: Query<(Entity, &Enemy, &Look, &mut Sprite)>,
    mut sfx: MessageWriter<Heard>,
    mut feats: MessageWriter<Feat>,
    mut notices: MessageWriter<Notice>,
) {
    let place = hero.translation.truncate();
    let theme = level.theme;
    let glass = matches!(
        theme,
        Theme::Ice | Theme::Clouds | Theme::Space | Theme::Candy | Theme::Neon
    );
    let mut near = [Loudest::default(); 3];
    let mut struck = Vec::new();
    for icicle in &mut level.icicles {
        let event = icicle.act(place, step(&time));
        for (entity, enemy, look, mut sprite) in &mut enemies {
            if !struck.contains(&entity) && icicle.strikes(event, enemy) {
                struck.push(entity);
                squash(&mut commands, entity, look, &mut sprite);
                sfx.write(Heard(Sfx::Stomp, enemy.position));
                feats.write_batch([Feat::Enemy, Feat::Icicle]);
            }
        }
        match event {
            Some(Event::Crack) => {
                let loud = nearness(place.distance(icicle.home), 18.0);
                near[0].hear(loud, icicle.home.x - place.x);
                notices.write(Notice::at(What::Icicle, icicle.home));
            }
            // Au fond d'un trou, on ne la voit pas se briser.
            Some(Event::Crash(tip)) if tip.y > 0.0 => {
                icicle_shards(&mut commands, tip + Vec2::Y * 8.0, theme);
                let sound = 1 + usize::from(!glass);
                let loud = 0.8 * nearness(place.distance(tip), 14.0);
                near[sound].hear(loud, tip.x - place.x);
            }
            _ => {}
        }
    }
    for (near, sound) in near.into_iter().zip(&cracks.0) {
        if near.loud > 0.0 {
            let volume = volume(&settings, settings.sfx) * Volume::Linear(near.loud);
            commands.spawn(placed(sound, volume, 1.0, near.gap));
        }
    }
    let crash = near[1].loud.max(near[2].loud);
    if crash > 0.0 {
        shake.0 = shake.0.max(0.4 * crash * SHAKE_TIME);
    }
    for (Hanging(index), mut transform) in &mut hanging {
        let (top, grown) = level.icicles[*index].pose();
        transform.translation.x = top.x;
        // Elle grandit depuis le plafond.
        transform.translation.y = top.y - SIZE.y / 2.0 * grown;
        transform.scale = Vec3::new(grown, grown, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        enemy::Kind,
        item::Item,
        level::Levels,
        player::{PLAYER_SIZE, RUN_SPEED},
    };

    const DT: f32 = 1.0 / 60.0;

    fn icicle() -> Icicle {
        Icicle::new(Vec2::new(1000.0, 320.0), 7)
    }

    #[test]
    fn icicles_warn_fall_and_grow_back() {
        let mut icicle = icicle();
        let floor = icicle.home.y - 7.5 * TILE;
        let hero = Vec2::new(1000.0, floor + 16.0);
        // Trop loin, puis sous le sol : elle ne bouge pas.
        assert_eq!(icicle.act(hero - Vec2::X * 200.0, DT), None);
        assert_eq!(icicle.act(hero - Vec2::Y * 100.0, DT), None);
        assert_eq!(icicle.act(hero, DT), Some(Event::Crack));
        let touches = |icicle: &Icicle| {
            let area = icicle.area();
            area.is_some_and(|(center, size)| overlaps(hero, PLAYER_SIZE, center, size))
        };
        // On a le temps de reagir.
        for _ in 0..40 {
            assert_eq!(icicle.act(hero, DT), None);
            assert!(!touches(&icicle));
        }
        let mut hit = false;
        let tip = loop {
            if let Some(Event::Crash(tip)) = icicle.act(hero, DT) {
                break tip;
            }
            hit |= touches(&icicle);
        };
        assert!(hit && (tip.y - floor).abs() < 0.1, "{tip}");
        // Brisee, elle ne blesse plus ; puis elle repousse.
        assert!(icicle.area().is_none());
        let away = hero + Vec2::X * 900.0;
        for _ in 0..240 {
            icicle.act(away, DT);
        }
        assert!(icicle.clock.is_none() && icicle.area().is_some());
    }

    /// Elle assomme en tombant, meme sur un ecran lent, mais pas avant.
    #[test]
    fn a_falling_icicle_strikes_enemies() {
        for dt in [DT, 1.0 / 30.0, 1.0 / 144.0] {
            let mut icicle = icicle();
            let floor = icicle.home.y - 7.5 * TILE;
            let hero = Vec2::new(900.0, floor + 16.0);
            let walker = Enemy::new(Kind::Walker, Vec2::new(1010.0, floor + 12.0));
            let aside = Enemy::new(Kind::Walker, Vec2::new(1030.0, floor + 12.0));
            // Il vole contre elle.
            let flyer = Enemy::new(Kind::Flyer, icicle.home);
            assert!(!icicle.strikes(None, &flyer));
            let mut hit = false;
            loop {
                let event = icicle.act(hero, dt);
                hit |= icicle.strikes(event, &walker);
                assert!(!icicle.strikes(event, &aside));
                if icicle.clock.is_some_and(|clock| clock < TREMBLE) {
                    assert!(!hit && !icicle.strikes(event, &flyer));
                }
                if matches!(event, Some(Event::Crash(_))) {
                    break;
                }
            }
            assert!(hit, "{dt}");
            // Brisee, puis en train de repousser.
            assert!(!icicle.strikes(None, &walker));
        }
    }

    /// Celui qui court sans s'arreter passe juste a temps.
    #[test]
    fn a_runner_gets_through() {
        let mut icicle = icicle();
        let mut hero = Vec2::new(700.0, icicle.home.y - 7.5 * TILE + 16.0);
        while hero.x < 1300.0 {
            hero.x += RUN_SPEED * DT;
            icicle.act(hero, DT);
            let area = icicle.area();
            assert!(!area.is_some_and(|(center, size)| overlaps(hero, PLAYER_SIZE, center, size)));
        }
    }

    /// Chacune pend a un plafond, loin de l'endroit ou l'on revient.
    #[test]
    fn icicles_are_well_placed() {
        let levels = Levels::load();
        let mut count = 0;
        for (number, _) in levels.all() {
            let level = Level::new(levels.get(number).unwrap());
            count += level.icicles.len();
            for icicle in &level.icicles {
                let cell = (icicle.home / TILE).floor().as_ivec2();
                assert!(level.is_solid(cell + IVec2::Y), "niveau {number}, {cell}");
                let mut items = level.items.iter();
                let close = |place: Vec2| (place.x - icicle.home.x).abs() < SIGHT;
                let safe = !close(level.spawn)
                    && !items.any(|(item, place)| *item == Item::Checkpoint && close(*place));
                assert!(safe, "niveau {number}, {cell}");
            }
        }
        assert!(count > 0);
    }
}
