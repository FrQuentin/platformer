//! Les pouvoirs : le feu de renard qu'on lance, la ronde de flammes autour du
//! heros, et l'eclair qui frappe tout l'ecran.

use bevy::{ecs::system::SystemParam, prelude::*, sprite::Anchor};

use crate::{
    achievements::Feat,
    art::{Animated, Art, LOOP, bonus, power},
    bits::{Bit, Toss, throw},
    camera::{SHAKE_TIME, Shake},
    enemy::{Enemy, Look, squash},
    game::{Game, Status},
    gamepad::{PadIcon, ShownWithPad, icon_index, pad_icon},
    ghost,
    hazard::{Hazard, Trap},
    hero::Acting,
    hud::Hud,
    item::Item,
    keycap::{KeyCap, key_cap},
    level::{BOTTOM, Level, LevelEntity},
    particles::{float_gain, ice_shards, jelly_bits, leaves, violet_bits},
    physics::{TILE, overlaps, step},
    player::Player,
    second::{Orders, Second},
    settings::{GameKey, Settings},
    sound::Sfx,
    times::LevelTime,
    ui::{MEDIUM, UiArt, framed, label},
    wolf::Swallowed,
};

/// Le feu lance : il rebondit sur le sol, et s'eteint contre un mur.
const SPEED: f32 = 400.0;
const FALL: f32 = 1100.0;
const BOUNCE: f32 = 230.0;
const LIFE: f32 = 1.5;
const RADIUS: f32 = 8.0;
const FIRE_SIZE: Vec2 = Vec2::splat(20.0);
/// Deux a la fois, et pas dans la meme seconde.
const MOST: usize = 2;
const WAIT: f32 = 0.18;
/// Le nombre de feux que donne un bonus. En reprendre un recharge.
pub const SHOTS: u32 = 8;
const GOLD: Color = Color::srgb(1.0, 0.8, 0.16);
const TRAIL_EVERY: f32 = 0.04;

/// La ronde : duree, nombre de flammes, distance au heros, tours.
pub const RING_TIME: f32 = 12.0;
const RING_END: f32 = 2.5;
const RING_FLAMES: usize = 3;
const RING_REACH: f32 = 50.0;
/// Autour du loup, elle tourne plus loin et plus haut.
const WOLF_RING: (f32, f32) = (76.0, 22.0);
const RING_TURN: f32 = 5.5;
const RING_SIZE: Vec2 = Vec2::splat(26.0);

/// L'eclair frappe un peu moins large que l'ecran.
const STORM: Vec2 = Vec2::new(26.0 * TILE, 40.0 * TILE);
const BOLT_TIME: f32 = 0.36;
const BOLT_SIZE: Vec2 = Vec2::new(48.0, 192.0);

type Zone = (Vec2, Vec2);

/// Un feu lance par le heros.
#[derive(Component)]
pub struct FoxFire {
    velocity: Vec2,
    age: f32,
    trail: f32,
}

impl FoxFire {
    fn new(side: f32) -> Self {
        Self {
            velocity: Vec2::new(side * SPEED, -60.0),
            age: 0.0,
            trail: 0.0,
        }
    }

    /// Un pas de temps. Faux quand il s'eteint.
    fn fly(&mut self, position: &mut Vec2, level: &Level, dt: f32) -> bool {
        let solid = |x: f32, y: f32| level.is_ground(Vec2::new(x, y));
        self.age += dt;
        // Dans l'eau, il file tout droit.
        self.velocity.y = if level.swims(*position) {
            0.0
        } else {
            self.velocity.y - FALL * dt
        };
        let x = position.x + self.velocity.x * dt;
        if solid(x + self.velocity.x.signum() * RADIUS, position.y) {
            return false;
        }
        position.x = x;
        let y = position.y + self.velocity.y * dt;
        if self.velocity.y < 0.0 && solid(x, y - RADIUS) {
            let flat = (((y - RADIUS) / TILE).floor() + 1.0) * TILE;
            let slope = level.slope(Vec2::new(x, y - RADIUS));
            position.y = slope.map_or(flat, |slope| slope.top) + RADIUS;
            self.velocity.y = BOUNCE;
        } else if self.velocity.y > 0.0 && solid(x, y + RADIUS) {
            self.velocity.y = 0.0;
        } else {
            position.y = y;
        }
        self.age < LIFE && position.y > BOTTOM
    }
}

/// Tout ce que les pouvoirs peuvent battre.
#[derive(SystemParam)]
pub struct Prey<'w, 's> {
    commands: Commands<'w, 's>,
    time: Res<'w, LevelTime>,
    pub level: ResMut<'w, Level>,
    enemies: Query<
        'w,
        's,
        (Entity, &'static Enemy, &'static Look, &'static mut Sprite),
        Without<Player>,
    >,
    hazards: Query<'w, 's, (Entity, &'static Hazard)>,
    pub feats: MessageWriter<'w, Feat>,
}

/// Les meduses touchees quittent le niveau. Donne la zone, la case de depart, et
/// l'endroit ou elles etaient.
fn catch_floaters(
    hazards: &mut Vec<Hazard>,
    zones: &[Zone],
    time: f32,
) -> Vec<(usize, Vec2, Vec2)> {
    let mut caught = Vec::new();
    hazards.retain(|hazard| {
        if hazard.trap != Trap::Jelly {
            return true;
        }
        let hit = hazard
            .area(time)
            .and_then(|area| Some((touched(zones, area)?, area.0)));
        if let Some((zone, place)) = hit {
            caught.push((zone, hazard.home, place));
        }
        hit.is_none()
    });
    caught
}

/// La premiere zone qui touche cette cible.
fn touched(zones: &[Zone], (center, size): Zone) -> Option<usize> {
    zones
        .iter()
        .position(|&(place, reach)| overlaps(place, reach, center, size))
}

impl Prey<'_, '_> {
    /// Les monstres de cette zone que voit le loup : ils quittent le niveau,
    /// et leur image file dans sa gueule. Donne leur nombre.
    pub fn swallow(&mut self, art: &Art, zone: Zone, sees: impl Fn(&Level, Vec2) -> bool) -> u32 {
        let mut count = 0;
        for (entity, enemy, _, mut sprite) in &mut self.enemies {
            let caught = touched(&[zone], (enemy.position, enemy.size())).is_some();
            if !caught || !sees(&self.level, enemy.position) {
                continue;
            }
            sprite.color = Color::WHITE;
            self.commands
                .entity(entity)
                .remove::<(Enemy, Animated)>()
                .despawn_related::<Children>()
                .insert(Swallowed::new(enemy.position));
            let rover = enemy.is_rover().then_some(Feat::Rover);
            self.feats.write_batch(rover);
            count += 1;
        }
        let theme = self.level.theme;
        for index in 0..self.level.plants.len() {
            let area = self.level.plants[index].area();
            let Some((center, _)) = area.filter(|area| touched(&[zone], *area).is_some()) else {
                continue;
            };
            if !sees(&self.level, center) {
                continue;
            }
            let plant = &mut self.level.plants[index];
            let sprite = plant.sprite(art, theme);
            let place = plant.defeat();
            leaves(&mut self.commands, place, plant.colors(theme));
            self.commands.spawn((
                LevelEntity,
                sprite,
                Transform::from_translation(center.extend(3.1)),
                Swallowed::new(center),
            ));
            count += 1;
        }
        for index in 0..self.level.ghosts.len() {
            let ghost = self.level.ghosts[index];
            let area = ghost
                .body()
                .filter(|area| touched(&[zone], *area).is_some());
            let Some((center, _)) = area.filter(|(center, _)| sees(&self.level, *center)) else {
                continue;
            };
            self.level.ghosts[index].defeat();
            self.commands.spawn((
                LevelEntity,
                ghost.sprite(art),
                Transform::from_translation(center.extend(3.1)),
                Swallowed::new(center),
            ));
            count += 1;
        }
        let now = self.time.seconds();
        for (entity, hazard) in &self.hazards {
            if hazard.trap != Trap::Jelly {
                continue;
            }
            let area = hazard
                .area(now)
                .filter(|area| touched(&[zone], *area).is_some());
            let Some((center, _)) = area.filter(|(center, _)| sees(&self.level, *center)) else {
                continue;
            };
            let (home, trap) = (hazard.home, hazard.trap);
            self.level
                .hazards
                .retain(|other| other.home != home || other.trap != trap);
            self.commands
                .entity(entity)
                .remove::<(Hazard, Animated)>()
                .insert(Swallowed::new(center));
            count += 1;
        }
        self.feats.write_batch((0..count).map(|_| Feat::Enemy));
        count
    }

    /// Les pieces gagnees, au-dessus du heros.
    pub fn show_gain(&mut self, place: Vec2, coins: u32) {
        float_gain(&mut self.commands, place, coins);
    }

    /// Bat tout ce que touchent ces zones. Donne, pour chaque victime, la zone
    /// et l'endroit. `power` : c'est un pouvoir du heros, pour les succes.
    pub fn strike(&mut self, zones: &[Zone], power: bool) -> Vec<(usize, Vec2)> {
        let mut hits = Vec::new();
        if zones.is_empty() {
            return hits;
        }
        for (entity, enemy, look, mut sprite) in &mut self.enemies {
            if let Some(zone) = touched(zones, (enemy.position, enemy.size())) {
                squash(&mut self.commands, entity, look, &mut sprite);
                violet_bits(&mut self.commands, enemy.position);
                self.feats
                    .write_batch(enemy.is_rover().then_some(Feat::Rover));
                hits.push((zone, enemy.position));
            }
        }
        let theme = self.level.theme;
        for plant in &mut self.level.plants {
            if let Some(zone) = plant.area().and_then(|area| touched(zones, area)) {
                let place = plant.defeat();
                leaves(&mut self.commands, place, plant.colors(theme));
                hits.push((zone, place));
            }
        }
        let now = self.time.seconds();
        for hit in ghost::touched_by(&mut self.level.ghosts, |area| touched(zones, area)) {
            violet_bits(&mut self.commands, hit.1);
            hits.push(hit);
        }
        for (zone, home, place) in catch_floaters(&mut self.level.hazards, zones, now) {
            jelly_bits(&mut self.commands, place);
            hits.push((zone, place));
            for (entity, hazard) in &self.hazards {
                if hazard.home == home && hazard.trap == Trap::Jelly {
                    self.commands.entity(entity).despawn();
                }
            }
        }
        self.feats.write_batch(hits.iter().map(|_| Feat::Enemy));
        let powers = if power { hits.len() } else { 0 };
        self.feats.write_batch((0..powers).map(|_| Feat::Power));

        // Les blocs de glace fondent, mais ce ne sont pas des ennemis ; les
        // piranhas, si.
        let blocks: Vec<_> = self
            .level
            .hazards
            .iter()
            .filter(|hazard| hazard.breakable() && !self.level.is_shattered(hazard, now))
            .filter_map(|hazard| {
                let area = hazard.area(now)?;
                Some((touched(zones, area)?, *hazard, area.0))
            })
            .collect();
        for (zone, hazard, place) in blocks {
            self.level.shatter(hazard.home, now);
            if hazard.is_piranha() {
                violet_bits(&mut self.commands, place);
                self.feats.write(Feat::Enemy);
                self.feats.write_batch(power.then_some(Feat::Power));
            } else {
                ice_shards(&mut self.commands, place);
            }
            hits.push((zone, place));
        }
        hits
    }
}

/// La foudre sur un ennemi, ou la lueur sur tout l'ecran.
#[derive(Component)]
pub struct Bolt {
    age: f32,
    flash: bool,
}

/// Ce qui montre le pouvoir en cours, autour du heros.
#[derive(Component)]
pub enum Glow {
    /// La flammeche au bout de sa queue.
    Tail,
    Ring(usize),
}

pub fn spawn_glows(player: &mut ChildSpawnerCommands, art: &Art) {
    let glows = (0..RING_FLAMES).map(Glow::Ring).chain([Glow::Tail]);
    for glow in glows {
        let size = if matches!(glow, Glow::Tail) {
            18.0
        } else {
            30.0
        };
        player.spawn((
            glow,
            Sprite {
                custom_size: Some(Vec2::splat(size)),
                ..art.power.sprite(power::FIRE)
            },
            Transform::from_xyz(0.0, 0.0, 0.4),
            Visibility::Hidden,
        ));
    }
}

/// La place d'une flamme de la ronde, par rapport au heros.
fn ring_place(index: usize, time: f32, wolf: bool) -> Vec2 {
    let (reach, height) = if wolf { WOLF_RING } else { (RING_REACH, 0.0) };
    let part = index as f32 / RING_FLAMES as f32 * std::f32::consts::TAU;
    Vec2::from_angle(part - time * RING_TURN) * reach + Vec2::Y * height
}

fn fire_image(time: f32) -> usize {
    power::FIRE + (time * 14.0) as usize % power::FIRE_FRAMES
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn use_powers(
    time: Res<Time>,
    game: Res<Game>,
    art: Res<Art>,
    mut prey: Prey,
    mut heroes: Query<
        (&Transform, &mut Player, &Acting, &Orders, Has<Second>),
        (Without<FoxFire>, Without<Bolt>),
    >,
    mut fires: Query<
        (Entity, &mut FoxFire, &mut Transform, &mut Sprite),
        (Without<Enemy>, Without<Bolt>),
    >,
    mut bolts: Query<(Entity, &mut Bolt, &mut Sprite), (Without<Enemy>, Without<FoxFire>)>,
    mut wait: Local<[f32; 2]>,
    mut shake: ResMut<Shake>,
    mut sfx: MessageWriter<Sfx>,
) {
    let dt = step(&time);
    for (entity, mut bolt, mut sprite) in &mut bolts {
        bolt.age += dt;
        let part = bolt.age / BOLT_TIME;
        if part >= 1.0 {
            prey.commands.entity(entity).despawn();
        } else if bolt.flash {
            sprite.color.set_alpha(0.35 * (1.0 - part));
        } else if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = (part * power::BOLT_FRAMES as f32) as usize;
        }
    }
    if game.status != Status::Playing {
        for (entity, ..) in &fires {
            prey.commands.entity(entity).despawn();
        }
        return;
    }
    // Un pouvoir a peine pris attend la fin de sa mise en scene.
    let mut crew: Vec<_> = heroes
        .iter_mut()
        .filter(|(_, player, ..)| player.death.is_none() && player.boost.is_none())
        .collect();
    if crew.is_empty() || dt == 0.0 {
        return;
    }
    let clock = time.elapsed_secs();
    let mut alight = fires.iter().len();
    for (transform, player, _, orders, second) in &mut crew {
        let place = transform.translation.truncate();
        let wait = &mut wait[usize::from(*second)];
        player.ring = (player.ring - dt).max(0.0);
        *wait -= dt;

        if orders.throw && player.shots > 0 && *wait <= 0.0 && alight < MOST {
            *wait = WAIT;
            alight += 1;
            player.shots -= 1;
            // Contre un mur, il tire vers le vide.
            let side = if player.facing_left != player.sliding {
                -1.0
            } else {
                1.0
            };
            let height = if player.wolf { 12.0 } else { 2.0 };
            let start = place + Vec2::new(side * 12.0, height);
            prey.commands.spawn((
                LevelEntity,
                FoxFire::new(side),
                art.power.sprite(power::FIRE),
                Transform::from_translation(start.extend(3.2)),
            ));
            sfx.write(Sfx::Fire);
        }
    }

    // Ce qui frappe pendant cette image : les feux d'abord, dans l'ordre.
    let mut zones = Vec::new();
    let mut thrown = Vec::new();
    for (entity, mut fire, mut transform, mut sprite) in &mut fires {
        let mut position = transform.translation.truncate();
        let burning = fire.fly(&mut position, &prey.level, dt);
        // Un boss est trop fort pour lui.
        let mut boss = prey.level.boss.iter();
        let blocked = boss.any(|boss| boss.blocks(position, FIRE_SIZE));
        if !burning || blocked {
            violet_bits(&mut prey.commands, position);
            prey.commands.entity(entity).despawn();
            continue;
        }
        transform.translation.x = position.x;
        transform.translation.y = position.y;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = fire_image(clock);
        }
        fire.trail += dt;
        if fire.trail > TRAIL_EVERY {
            fire.trail = 0.0;
            let toss = Toss {
                velocity: Vec2::Y * 30.0,
                gravity: 0.0,
                life: 0.3,
            };
            let color = Color::srgb_u8(178, 104, 255);
            throw(&mut prey.commands, position, Bit::Flame, color, toss);
        }
        zones.push((position, FIRE_SIZE));
        thrown.push(entity);
    }
    let mut storm = None;
    for (transform, player, acting, ..) in &mut crew {
        let place = transform.translation.truncate();
        if player.ring > 0.0 {
            // La ou on la voit : devant un mur, elle recule avec lui.
            let center = place + Vec2::X * acting.shift;
            let flames =
                (0..RING_FLAMES).map(|index| center + ring_place(index, clock, player.wolf));
            zones.extend(flames.map(|flame| (flame, RING_SIZE)));
        }
        // Un seul orage a la fois : celui de l'autre attend l'image suivante.
        if storm.is_none() && std::mem::take(&mut player.thunder) {
            storm = Some(zones.len());
            zones.push((place, STORM));
            sfx.write(Sfx::Thunder);
            shake.0 = shake.0.max(1.5 * SHAKE_TIME);
            prey.commands.spawn((
                LevelEntity,
                Bolt {
                    age: 0.0,
                    flash: true,
                },
                Sprite::from_color(Color::srgba(1.0, 1.0, 0.85, 0.35), Vec2::splat(4000.0)),
                Transform::from_translation(place.extend(6.0)),
            ));
        }
    }

    let hits = prey.strike(&zones, true);
    if !hits.is_empty() {
        sfx.write(Sfx::Stomp);
    }
    let mut spent: Vec<Entity> = Vec::new();
    for (zone, victim) in hits {
        if let Some(&fire) = thrown.get(zone) {
            if !spent.contains(&fire) {
                spent.push(fire);
            }
        } else if Some(zone) == storm {
            prey.commands.spawn((
                LevelEntity,
                Bolt {
                    age: 0.0,
                    flash: false,
                },
                Sprite {
                    custom_size: Some(BOLT_SIZE),
                    ..art.bolt.sprite(0)
                },
                Anchor::BOTTOM_CENTER,
                Transform::from_translation((victim - Vec2::Y * 12.0).extend(5.0)),
            ));
        }
    }
    for fire in spent {
        prey.commands.entity(fire).despawn();
    }
}

pub fn update_glows(
    time: Res<Time>,
    heroes: Query<(&Player, &Acting)>,
    mut glows: Query<(
        &ChildOf,
        &Glow,
        &mut Transform,
        &mut Sprite,
        &mut Visibility,
    )>,
) {
    let clock = time.elapsed_secs();
    for (parent, glow, mut transform, mut sprite, mut visibility) in &mut glows {
        let Ok((player, acting)) = heroes.get(parent.parent()) else {
            continue;
        };
        let (shown, place) = match glow {
            Glow::Tail => {
                let side = if player.facing_left { 1.0 } else { -1.0 };
                let sway = (clock * 5.0).sin() * 2.0;
                let tip = if player.looks_wolf() {
                    Vec2::new(side * 50.0, 26.0 + sway)
                } else {
                    Vec2::new(side * 26.0, 12.0 + sway)
                };
                (player.shots > 0 && !player.awaits(Item::Fox), tip)
            }
            Glow::Ring(index) => {
                // Elle clignote avant de s'eteindre.
                let lit = player.ring > RING_END || player.ring % 0.24 > 0.1;
                (
                    player.ring > 0.0 && lit && player.trip.is_none() && !player.awaits(Item::Ring),
                    ring_place(*index, clock, player.wolf),
                )
            }
        };
        let shown = shown && player.death.is_none();
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        transform.translation.x = place.x + acting.shift;
        transform.translation.y = place.y;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = fire_image(clock);
        }
    }
}

/// Le rappel de la touche, sous les vies, tant qu'il a le feu.
#[derive(Component)]
pub struct PowerTag;

#[derive(Component)]
pub struct PowerKey;

/// Le nombre de feux restants.
#[derive(Component)]
pub struct PowerCount;

pub fn spawn_power_tag(mut commands: Commands, ui: Res<UiArt>, art: Res<Art>) {
    commands
        .spawn((
            Hud,
            PowerTag,
            framed(ui.panel.clone()),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                top: Val::Px(84.0),
                left: Val::Px(12.0),
                ..default()
            },
        ))
        .with_children(|frame| {
            frame
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    padding: UiRect::axes(Val::Px(20.0), Val::Px(14.0)),
                    ..default()
                })
                .with_children(|panel| {
                    panel.spawn((
                        ImageNode::from_atlas_image(
                            art.bonus.image.clone(),
                            TextureAtlas {
                                layout: art.bonus.layout.clone(),
                                index: bonus::FOX * LOOP,
                            },
                        ),
                        Node {
                            width: Val::Px(48.0),
                            height: Val::Px(48.0),
                            // L'image a une marge : le cadre garde sa taille.
                            margin: UiRect::all(Val::Px(-8.0)),
                            ..default()
                        },
                    ));
                    panel.spawn((PowerCount, label("", MEDIUM, GOLD)));
                    panel
                        .spawn((ShownWithPad(false), Node::default()))
                        .with_children(|keys| {
                            keys.spawn((PowerKey, key_cap(&ui, None)));
                        });
                    panel
                        .spawn((ShownWithPad(true), Node::default()))
                        .with_children(|pad| {
                            pad.spawn((PowerKey, pad_icon(&ui, None)));
                        });
                });
        });
}

pub fn update_power_tag(
    settings: Res<Settings>,
    player: Single<&Player, Without<Second>>,
    mut tag: Single<&mut Node, With<PowerTag>>,
    mut key: Single<&mut KeyCap, With<PowerKey>>,
    mut count: Single<&mut Text, With<PowerCount>>,
    mut icon: Single<&mut PadIcon, With<PowerKey>>,
) {
    let wanted = if player.shots > 0 {
        Display::Flex
    } else {
        Display::None
    };
    if tag.display != wanted {
        tag.display = wanted;
    }
    let left = format!("x{}", player.shots);
    if count.0 != left {
        count.0 = left;
    }
    key.set_if_neq(KeyCap(Some(settings.key_cap(GameKey::Throw))));
    let button = icon_index(settings.pad.throw);
    if icon.0 != button {
        icon.0 = button;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Levels;

    const DT: f32 = 1.0 / 60.0;

    /// Il rebondit sur le sol, sans jamais y entrer, puis s'eteint.
    #[test]
    fn fox_fire_bounces_along_the_ground() {
        for dt in [DT, DT / 4.0] {
            let level = Level::new(Levels::load().get(1).unwrap());
            let mut fire = FoxFire::new(1.0);
            let mut position = level.spawn;
            let mut bounces = 0;
            let mut frames = 0;
            while fire.fly(&mut position, &level, dt) {
                frames += 1;
                bounces += u32::from(fire.velocity.y == BOUNCE);
                assert!(!level.is_solid((position / TILE).floor().as_ivec2()));
            }
            assert!(bounces >= 2, "{bounces} rebonds");
            assert!(frames as f32 * dt <= LIFE + DT);
            assert!(position.x > level.spawn.x + 6.0 * TILE);
        }
    }

    #[test]
    fn only_animals_are_caught() {
        let at = |trap| Hazard {
            trap,
            home: Vec2::new(500.0, 200.0),
        };
        let mut hazards = vec![at(Trap::Jelly), at(Trap::Lava), at(Trap::FloorSpikes)];
        let far = (Vec2::new(5000.0, 200.0), FIRE_SIZE);
        assert!(catch_floaters(&mut hazards, &[far], 0.0).is_empty());
        let near = (hazards[0].pose(0.0).center, FIRE_SIZE);
        let caught = catch_floaters(&mut hazards, &[far, near], 0.0);
        assert_eq!(caught.len(), 1);
        assert_eq!(caught[0].0, 1);
        assert_eq!(hazards.len(), 2);
    }

    /// Chaque niveau a au moins deux pouvoirs, et aucun n'est oublie.
    #[test]
    fn every_level_has_powers() {
        use Item::*;
        let levels = Levels::load();
        let mut found = [Fox, Ring, Thunder, Moon, Wings, Bubble, Star].map(|power| (power, 0));
        for (number, _) in levels.names() {
            let level = Level::new(levels.get(number).unwrap());
            let items = level.items.iter().map(|(item, _)| *item);
            let items: Vec<_> = items.chain(level.gifts.values().copied()).collect();
            let mut count = 0;
            for (power, places) in &mut found {
                let here = items.contains(power);
                count += usize::from(here);
                *places += usize::from(here);
            }
            assert!(count >= 2, "niveau {number}");
        }
        let places = found.map(|(_, places)| places);
        assert!(places.iter().all(|&places| places >= 2), "{places:?}");
    }
}
