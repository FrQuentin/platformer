//! La pause : un petit campement. Kitsu dort sur son coussin, pres du feu, et
//! l'on voit ou en est le niveau. Tout arrive vite : on peut choisir aussitot.
//! Ses images viennent de generate_results.py.

use bevy::prelude::*;

use crate::{
    game::Game,
    gamepad::spawn_pad_bar,
    hero::pose,
    hud::progress,
    lang::tr,
    level::{Level, Levels},
    medal::{Medals, PER_LEVEL},
    menu::{Action, AppState, Selection, add_choices, exit_button},
    player::Player,
    results::{CREAM, Clock, GOLD, How, SCREEN, add_ribbon, at, enter, sized},
    scene::{self, Look, add_tip, add_track},
    shop::{Doll, OutfitArt, spawn_doll},
    times::{LevelTime, format_time},
    ui::{MEDIUM, UiArt, framed, label},
    workshop::Workshop,
};

const FIRE: UVec2 = UVec2::new(40, 44);
const FIRE_FRAMES: usize = 8;
const GLINT_FRAMES: usize = 4;

#[derive(Component)]
struct Sleeper;
/// Un "Z", et son retard sur le premier.
#[derive(Component)]
struct Snore(f32);
/// Une image qui tourne en boucle.
#[derive(Component)]
struct Looping {
    frames: usize,
    fps: f32,
    late: f32,
}
#[derive(Component)]
struct Crescent;

const SNORES: usize = 3;
const SNORE_TIME: f32 = 3.0;
const GLINTS: usize = 26;

pub struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Paused), spawn_pause)
            .add_systems(
                Update,
                doze.before(crate::results::play)
                    .run_if(in_state(AppState::Paused)),
            );
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_pause(
    mut commands: Commands,
    game: Res<Game>,
    workshop: Res<Workshop>,
    (level, levels): (Res<Level>, Res<Levels>),
    (time, medals): (Res<LevelTime>, Res<Medals>),
    assets: Res<AssetServer>,
    (ui, outfits): (Res<UiArt>, Res<OutfitArt>),
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    hero: Single<&Transform, With<Player>>,
) {
    commands.insert_resource(Selection::at(0));
    let mut strip = |name: &str, size: UVec2, count: usize| {
        let layout = layouts.add(TextureAtlasLayout::from_grid(
            size,
            count as u32,
            1,
            Some(UVec2::splat(2)),
            Some(UVec2::ONE),
        ));
        ImageNode::from_atlas_image(assets.load(format!("ui/{name}.png")), layout.into())
    };
    let fire = strip("campfire", FIRE, FIRE_FRAMES);
    let glint = strip("glint", UVec2::splat(5), GLINT_FRAMES);
    let image = |name: &str| ImageNode::new(assets.load(format!("ui/{name}.png")));

    let file = levels.get(game.level);
    // Devant un boss, c'est de lui qu'il faut parler.
    let boss = level.boss.as_ref().filter(|boss| boss.is_fighting());
    let tip = match boss {
        Some(boss) => boss.hint(),
        None => file.map_or("", |file| file.hint()),
    };
    let owned = medals.get(game.level);
    let taken = std::array::from_fn::<_, PER_LEVEL, _>(|i| owned[i] || game.medals[i]);
    let total = file.map_or(0, |file| file.total_coins());

    let veil = (Color::srgba(0.04, 0.05, 0.14, 0.86), 0.2);
    scene::open(&mut commands, AppState::Paused, veil, |screen| {
        for i in 0..GLINTS {
            add_glint(screen, glint.clone(), i);
        }
        add_camp(screen, &outfits, &image, fire);
        add_ribbon(screen, image("ribbon_pause"), tr("Pause", "Paused"), 0.0);
        screen
            .spawn((at(280.0, 160.0), enter(0.0, How::Slide(Vec2::NEG_Y * 60.0))))
            .with_children(|place| {
                let size = Vec2::new(720.0, 172.0);
                place.spawn((framed(ui.panel.clone()), sized(0.0, 0.0, size)));
                place
                    .spawn(Node {
                        width: Val::Px(size.x),
                        height: Val::Px(size.y),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::top(Val::Px(18.0)),
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|panel| {
                        let name = file.map_or("", |file| file.name());
                        let title = format!("{name}  -  {}", game.difficulty.name());
                        panel.spawn(label(&title, MEDIUM, GOLD));
                        let coins = format!("{} / {total}", game.found_coins().min(total));
                        add_state(panel, &ui, taken, coins, format_time(time.tenths()));
                        let look = Look {
                            color: Color::srgb(1.0, 0.8, 0.16),
                            cross: None,
                            start: 0.1,
                            time: 0.5,
                        };
                        let reached = progress(&level, hero.translation.x);
                        add_track(panel, &ui, &outfits, &level, reached, look);
                    });
            });
        if !tip.is_empty() {
            add_tip(screen, &ui, image("bulb"), tip, 340.0, 0.05);
        }
        screen
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    ..at((SCREEN.x - 360.0) / 2.0, 436.0)
                },
                enter(0.0, How::Slide(Vec2::Y * 60.0)),
            ))
            .with_children(|column| {
                let choices = [
                    (
                        tr("Reprendre", "Resume"),
                        Action::Resume,
                        crate::editor::PLAY,
                    ),
                    (
                        tr("Recommencer", "Restart"),
                        Action::Restart,
                        crate::editor::RESTART,
                    ),
                    (
                        tr("Réglages", "Settings"),
                        Action::OpenSettings,
                        crate::editor::GEAR,
                    ),
                    exit_button(&game, &workshop),
                ];
                add_choices(column, &ui, &choices);
            });
        spawn_pad_bar(screen, &ui, true, Color::NONE);
    });
}

/// Des etoiles dans le ciel, au-dessus du campement.
fn add_glint(screen: &mut ChildSpawnerCommands, image: ImageNode, index: usize) {
    let seed = index as f32 + 0.5;
    let random = |factor: f32| (seed * factor).fract();
    let place = Vec2::new(
        -160.0 + random(0.754_877_7) * (SCREEN.x + 320.0),
        random(0.569_840_3) * 400.0,
    );
    screen.spawn((
        Looping {
            frames: GLINT_FRAMES,
            fps: 1.5 + random(0.618_034),
            late: 9.0 * random(0.381_966),
        },
        image,
        sized(place.x, place.y, Vec2::splat(15.0)),
        Pickable::IGNORE,
    ));
}

/// Kitsu dort a gauche ; a droite, le feu, sous la lune.
fn add_camp(
    screen: &mut ChildSpawnerCommands,
    outfits: &OutfitArt,
    image: &dyn Fn(&str) -> ImageNode,
    fire: ImageNode,
) {
    let floor = 560.0;
    screen
        .spawn((
            at(140.0, floor),
            enter(0.0, How::Slide(Vec2::NEG_X * 300.0)),
        ))
        .with_children(|place| {
            let size = Vec2::new(54.0, 20.0) * 4.0;
            place.spawn((image("cushion"), sized(-size.x / 2.0, -size.y, size)));
            place
                .spawn((Sleeper, Doll::default(), at(0.0, 26.0 - size.y)))
                .with_children(|hero| spawn_doll(hero, outfits, 8.0));
            for i in 0..SNORES {
                place.spawn((
                    Snore(SNORE_TIME * i as f32 / SNORES as f32),
                    image("snore"),
                    sized(0.0, 0.0, Vec2::splat(36.0)),
                ));
            }
        });
    screen
        .spawn((at(1140.0, floor), enter(0.0, How::Slide(Vec2::X * 300.0))))
        .with_children(|place| {
            let size = FIRE.as_vec2() * 4.0;
            place.spawn((
                Looping {
                    frames: FIRE_FRAMES,
                    fps: 10.0,
                    late: 0.0,
                },
                fire,
                sized(-size.x / 2.0, -size.y, size),
            ));
            let size = Vec2::splat(34.0 * 4.0);
            place.spawn((
                Crescent,
                image("crescent"),
                sized(-size.x / 2.0, 170.0 - floor, size),
            ));
        });
}

/// Les grosses pieces, les pieces et le temps.
fn add_state(
    panel: &mut ChildSpawnerCommands,
    ui: &UiArt,
    taken: [bool; PER_LEVEL],
    coins: String,
    time: String,
) {
    let gap = |gap: f32| Node {
        align_items: AlignItems::Center,
        column_gap: Val::Px(gap),
        ..default()
    };
    panel.spawn(gap(48.0)).with_children(|row| {
        row.spawn(gap(6.0)).with_children(|medals| {
            for taken in taken {
                let image = if taken {
                    &ui.medal_full
                } else {
                    &ui.medal_empty
                };
                medals.spawn(ImageNode::new(image.clone()));
            }
        });
        for (icon, text) in [(&ui.coin, coins), (&ui.clock, time)] {
            row.spawn(gap(10.0)).with_children(|cell| {
                cell.spawn(ImageNode::new(icon.clone()));
                cell.spawn(label(&text, MEDIUM, CREAM));
            });
        }
    });
}

impl Snore {
    /// Il monte en ondulant et grandit : sa place, sa taille et son opacite.
    fn at(&self, now: f32) -> (Vec2, f32, f32) {
        let part = ((now + self.0) / SNORE_TIME).fract();
        let place = Vec2::new(
            44.0 + 34.0 * part + 9.0 * (part * 9.0).sin(),
            -190.0 - 130.0 * part,
        );
        let alpha = (part * 6.0).min((1.0 - part) * 3.0).min(1.0);
        (place, 0.5 + 0.7 * part, alpha)
    }
}

#[allow(clippy::type_complexity)]
fn doze(
    clock: Single<&Clock>,
    mut hero: Single<&mut Doll, With<Sleeper>>,
    mut snores: Query<(&Snore, &mut UiTransform, &mut ImageNode), Without<Looping>>,
    mut loops: Query<(&Looping, &mut ImageNode)>,
    mut moon: Single<&mut UiTransform, (With<Crescent>, Without<Snore>)>,
) {
    let now = clock.now;
    hero.image = pose::SLEEP + (now * 2.5) as usize % 4;
    for (snore, mut transform, mut image) in &mut snores {
        let (place, scale, alpha) = snore.at(now);
        transform.translation = Val2::px(place.x, place.y);
        transform.scale = Vec2::splat(scale);
        image.color = Color::WHITE.with_alpha(alpha);
    }
    for (looping, mut image) in &mut loops {
        let index = ((now + looping.late) * looping.fps) as usize % looping.frames;
        if let Some(atlas) = &mut image.texture_atlas
            && atlas.index != index
        {
            atlas.index = index;
        }
    }
    moon.rotation = Rot2::radians(0.08 * (now * 0.9).sin());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_images_match() {
        let size = |name: &str| {
            let png = std::fs::read(format!("assets/ui/{name}.png")).unwrap();
            [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()))
        };
        let fire = [(FIRE.x + 2) * FIRE_FRAMES as u32, FIRE.y + 2];
        assert_eq!(size("campfire"), fire);
        assert_eq!(size("glint"), [7 * GLINT_FRAMES as u32, 7]);
        assert_eq!(size("ribbon_pause"), size("ribbon"));
    }

    /// Un "Z" apparait et disparait en douceur.
    #[test]
    fn snores_fade() {
        for late in [0.0, SNORE_TIME - 0.001] {
            assert!(Snore(late).at(0.0).2 < 0.01);
        }
        assert_eq!(Snore(0.0).at(SNORE_TIME / 2.0).2, 1.0);
    }
}
