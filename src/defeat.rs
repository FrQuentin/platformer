//! L'ecran de defaite : les coeurs se brisent, on voit jusqu'ou il est alle, et
//! Kitsu boude sous la pluie. Ses images viennent de generate_results.py ; ses
//! morceaux entrent comme ceux de results.rs. Les boutons sont la tout de
//! suite : on peut recommencer sans attendre.

use bevy::prelude::*;

use crate::{
    art::{Art, FLAG_SIZE},
    finish::POLE_SIZE,
    game::Game,
    gamepad::spawn_menu_bar,
    hero::pose,
    hud::progress,
    lang::tr,
    level::{Level, Levels},
    menu::{AppState, Selection, add_choices, exit_button, retry_button},
    player::Player,
    results::{CREAM, Clock, FAINT, GOLD, How, SCREEN, add_ribbon, at, enter, loud, sized},
    scene::{self, Look, add_tip, add_track, percent},
    second::Second,
    settings::Settings,
    shop::{Doll, OutfitArt, spawn_doll},
    sound::Sfx,
    times::{LevelTime, format_time},
    ui::{MEDIUM, SMALL, UiArt, framed, label},
    workshop::Workshop,
};

/// Quand chaque morceau arrive, en secondes.
const RIBBON: f32 = 0.1;
const PANEL: f32 = 0.15;
const BUTTONS: f32 = 0.25;
const SIDES: f32 = 0.3;
const TIP: f32 = 0.45;
const HEARTS: f32 = 0.7;
const HEART_GAP: f32 = 0.22;
/// Sa tete avance sur la barre, puis une croix marque l'endroit.
const TRIP: f32 = 0.8;
const TRIP_TIME: f32 = 1.2;
const VERDICT: f32 = TRIP + TRIP_TIME + 0.15;

/// Le temps d'assombrir le niveau.
const FADE: f32 = 0.4;
const VEIL: f32 = 0.88;
/// Pour ne pas recommencer en appuyant encore sur saut.
const PATIENCE: f32 = 0.6;

const HEART: UVec2 = UVec2::new(28, 26);
const HEART_FRAMES: usize = 7;
const CLOUD: UVec2 = UVec2::new(40, 22);
const CLOUD_FRAMES: usize = 4;

/// Un coeur, et quand il se brise.
#[derive(Component)]
struct Breaking(f32);

#[derive(Component)]
struct Sulking;
#[derive(Component)]
struct Cloud;

/// Une goutte. `close` : elle tombe du petit nuage, et s'arrete sur Kitsu.
#[derive(Component)]
struct Drop {
    seed: f32,
    close: bool,
}

const RAIN: usize = 70;
const SHOWER: usize = 14;

pub struct DefeatPlugin;

impl Plugin for DefeatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Lost), spawn_defeat)
            .add_systems(
                Update,
                (crack, mope)
                    .before(crate::results::play)
                    .run_if(in_state(AppState::Lost)),
            );
    }
}

fn cheer_up(percent: u32, boss: bool) -> &'static str {
    match percent {
        _ if boss => tr(
            "Ce boss ne perd rien pour attendre !",
            "That boss won't get away with it!",
        ),
        0..25 => tr(
            "Ce n'était que l'échauffement !",
            "That was just a warm-up!",
        ),
        25..55 => tr(
            "Tu commences à le connaître !",
            "You're getting to know it!",
        ),
        55..85 => tr("Plus de la moitié, continue !", "Over halfway, keep going!"),
        _ => tr("Si près du but !", "So close!"),
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_defeat(
    mut commands: Commands,
    game: Res<Game>,
    workshop: Res<Workshop>,
    (level, levels): (Res<Level>, Res<Levels>),
    time: Res<LevelTime>,
    settings: Res<Settings>,
    assets: Res<AssetServer>,
    (art, ui, outfits): (Res<Art>, Res<UiArt>, Res<OutfitArt>),
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    hero: Single<&Transform, (With<Player>, Without<Second>)>,
) {
    commands.insert_resource(Selection::after(PATIENCE));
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
    let heart = strip("broken_heart", HEART, HEART_FRAMES);
    let cloud = strip("rain_cloud", CLOUD, CLOUD_FRAMES);
    let image = |name: &str| ImageNode::new(assets.load(format!("ui/{name}.png")));

    let reached = progress(&level, hero.translation.x);
    let boss = level.boss.as_ref().filter(|boss| boss.is_fighting());
    let file = levels.get(game.level);
    let name = file.map_or("", |file| file.name());
    let tip = match boss {
        Some(boss) => boss.hint(),
        None => file.map_or("", |file| file.hint()),
    };

    let veil = (Color::srgba(0.04, 0.05, 0.11, VEIL), FADE);
    scene::open(&mut commands, AppState::Lost, veil, |screen| {
        let drops = RAIN as f32 * settings.particles.ratio().min(1.5);
        for i in 0..drops as usize {
            add_drop(screen, image("drop"), i, false);
        }
        add_sides(screen, &art, &outfits, &image, cloud, level.theme.row());
        let title = tr("Perdu !", "Game over!");
        add_ribbon(screen, image("ribbon_lost"), title, RIBBON);
        screen
            .spawn((
                at(280.0, 156.0),
                enter(PANEL, How::Slide(Vec2::NEG_Y * 560.0)),
            ))
            .with_children(|place| {
                let size = Vec2::new(720.0, 296.0);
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
                        panel.spawn(label(name, MEDIUM, GOLD));
                        add_hearts(panel, heart, game.difficulty.lives());
                        let look = Look {
                            color: Color::srgb(0.95, 0.45, 0.35),
                            cross: Some(image("cross")),
                            start: TRIP,
                            time: TRIP_TIME,
                        };
                        add_track(panel, &ui, &outfits, &level, reached, look);
                        let words = cheer_up(percent(reached), boss.is_some());
                        panel.spawn((label(words, MEDIUM, CREAM), enter(VERDICT + 0.2, How::Pop)));
                        add_losses(panel, &ui, &game, &time);
                    });
            });
        if !tip.is_empty() {
            add_tip(screen, &ui, image("bulb"), tip, 458.0, TIP);
        }
        screen
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    ..at((SCREEN.x - 360.0) / 2.0, 549.0)
                },
                enter(BUTTONS, How::Slide(Vec2::Y * 220.0)),
            ))
            .with_children(|column| {
                let choices = [retry_button(), exit_button(&game, &workshop)];
                add_choices(column, &ui, &choices);
            });
        spawn_menu_bar(screen, &ui, false);
    });
}

fn add_drop(parent: &mut ChildSpawnerCommands, image: ImageNode, index: usize, close: bool) {
    parent.spawn((
        Drop {
            seed: index as f32 + 0.5,
            close,
        },
        image.with_color(Color::WHITE.with_alpha(if close { 0.9 } else { 0.45 })),
        sized(0.0, 0.0, Vec2::new(3.0, 7.0) * 4.0),
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
}

/// Kitsu boude sous son nuage ; en face, le drapeau est reste en bas.
fn add_sides(
    screen: &mut ChildSpawnerCommands,
    art: &Art,
    outfits: &OutfitArt,
    image: &dyn Fn(&str) -> ImageNode,
    cloud: ImageNode,
    world: usize,
) {
    let floor = 548.0;
    screen
        .spawn((
            at(140.0, floor),
            enter(SIDES, How::Slide(Vec2::NEG_X * 500.0)),
        ))
        .with_children(|place| {
            let size = Vec2::new(52.0, 30.0) * 4.0;
            for i in 0..SHOWER {
                add_drop(place, image("drop"), i, true);
            }
            place.spawn((image("block"), sized(-size.x / 2.0, -size.y, size)));
            place
                .spawn((Sulking, Doll::default(), at(0.0, 20.0 - size.y)))
                .with_children(|hero| spawn_doll(hero, outfits, 6.0));
            let size = CLOUD.as_vec2() * 5.0;
            place.spawn((Cloud, cloud, sized(-size.x / 2.0, -388.0, size)));
        });
    screen
        .spawn((at(1090.0, floor), enter(SIDES, How::Slide(Vec2::X * 500.0))))
        .with_children(|place| {
            let zoom = 1.75;
            let pole = POLE_SIZE * zoom;
            let faded = Color::srgb(0.62, 0.62, 0.78);
            place.spawn((
                ImageNode::new(art.flag_pole.clone()).with_color(faded),
                sized(-pole.x / 2.0, -pole.y, pole),
            ));
            let size = FLAG_SIZE.as_vec2() * 2.0 * zoom;
            let atlas = TextureAtlas {
                layout: art.finish_flag.layout.clone(),
                index: world * crate::art::FLAG_FRAMES,
            };
            place.spawn((
                ImageNode::from_atlas_image(art.finish_flag.image.clone(), atlas).with_color(faded),
                sized(4.0 * zoom, -size.y - 30.0, size),
                UiTransform::from_rotation(Rot2::radians(0.35)),
            ));
        });
}

fn add_hearts(panel: &mut ChildSpawnerCommands, heart: ImageNode, lives: u32) {
    panel
        .spawn(Node {
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|row| {
            for i in 0..lives {
                let start = HEARTS + HEART_GAP * i as f32;
                let size = HEART.as_vec2() * 3.0;
                row.spawn(Node {
                    width: Val::Px(size.x),
                    height: Val::Px(size.y),
                    ..default()
                })
                .with_children(|slot| {
                    slot.spawn((Breaking(start), heart.clone(), sized(0.0, 0.0, size)));
                    // Seulement pour son bruit, au moment ou il se fend.
                    slot.spawn((Node::default(), loud(start, How::Pop, Sfx::Pop)));
                });
            }
        });
}

/// Ce qu'il a ramasse, et qui s'est envole.
fn add_losses(panel: &mut ChildSpawnerCommands, ui: &UiArt, game: &Game, time: &LevelTime) {
    let coins = game.level_coins();
    let lost = match coins {
        0 | 1 => tr(
            format!("{coins} pièce envolée"),
            format!("{coins} coin{} gone", if coins == 1 { "" } else { "s" }),
        ),
        _ => tr(
            format!("{coins} pièces envolées"),
            format!("{coins} coins gone"),
        ),
    };
    let cells = [(&ui.coin, lost), (&ui.clock, format_time(time.tenths()))];
    panel
        .spawn((
            Node {
                column_gap: Val::Px(48.0),
                ..default()
            },
            enter(VERDICT + 0.35, How::Pop),
        ))
        .with_children(|row| {
            for (icon, text) in cells {
                row.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|cell| {
                    cell.spawn((
                        ImageNode::new(icon.clone()),
                        Node {
                            width: Val::Px(22.0),
                            height: Val::Px(22.0),
                            ..default()
                        },
                    ));
                    cell.spawn(label(&text, SMALL, FAINT));
                });
            }
        });
}

/// L'image d'un coeur, ce temps apres le choc.
fn heart_image(age: f32) -> usize {
    if age < 0.0 {
        return 0;
    }
    1 + ((age / 0.09) as usize).min(HEART_FRAMES - 2)
}

fn crack(clock: Single<&Clock>, mut hearts: Query<(&Breaking, &mut ImageNode)>) {
    for (breaking, mut image) in &mut hearts {
        let index = heart_image(clock.now - breaking.0);
        if let Some(atlas) = &mut image.texture_atlas
            && atlas.index != index
        {
            atlas.index = index;
        }
    }
}

impl Drop {
    /// Sa place. La pluie penche un peu ; celle du nuage tombe droit.
    fn place(&self, now: f32) -> Vec2 {
        let random = |factor: f32| (self.seed * factor).fract();
        let (x, late, pace) = (random(0.754_877_7), random(0.569_840_3), random(0.618_034));
        if self.close {
            // Du bas du nuage jusqu'a sa tete.
            let part = (now * (1.5 + 0.6 * pace) + late).fract();
            return Vec2::new(-82.0 + 158.0 * x, -290.0 + 105.0 * part);
        }
        let height = SCREEN.y + 60.0;
        let fallen = (now * (520.0 + 260.0 * pace) + late * height) % height;
        Vec2::new(-200.0 + x * (SCREEN.x + 400.0), fallen - 40.0)
    }
}

/// La pluie, le nuage, et Kitsu qui ferme parfois les yeux.
fn mope(
    clock: Single<&Clock>,
    mut drops: Query<(&Drop, &mut UiTransform, &mut Visibility)>,
    mut cloud: Single<(&mut ImageNode, &mut UiTransform), (With<Cloud>, Without<Drop>)>,
    mut hero: Single<&mut Doll, With<Sulking>>,
) {
    let now = clock.now;
    for (drop, mut transform, mut visibility) in &mut drops {
        let place = drop.place(now);
        transform.translation = Val2::px(place.x, place.y);
        // La pluie commence avec le voile.
        if drop.close || now > FADE * drop.seed / RAIN as f32 {
            visibility.set_if_neq(Visibility::Inherited);
        }
    }
    let (image, transform) = &mut *cloud;
    if let Some(atlas) = &mut image.texture_atlas {
        atlas.index = (now * 3.0) as usize % CLOUD_FRAMES;
    }
    transform.translation = Val2::px(7.0 * (now * 1.1).sin(), 0.0);
    // Assis, il soupire de temps en temps.
    hero.image = match now % 5.0 {
        sigh if sigh > 4.2 => pose::YAWN + (sigh * 3.0) as usize % 2,
        _ => pose::SIT + (now * 3.0) as usize % 4,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On peut recommencer avant la fin des animations.
    #[test]
    fn retrying_never_waits() {
        let there = BUTTONS + 0.5;
        assert!(there < 1.0, "{there}");
        assert!(there < VERDICT);
    }

    #[test]
    fn hearts_break_once() {
        assert_eq!(heart_image(-0.1), 0);
        let images: Vec<_> = (0..100).map(|i| heart_image(i as f32 / 60.0)).collect();
        assert!(images.is_sorted());
        assert_eq!(images.last(), Some(&(HEART_FRAMES - 1)));
    }

    #[test]
    fn the_images_match() {
        let size = |name: &str| {
            let png = std::fs::read(format!("assets/ui/{name}.png")).unwrap();
            [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()))
        };
        let strip = |cell: UVec2, count: usize| [(cell.x + 2) * count as u32, cell.y + 2];
        assert_eq!(size("broken_heart"), strip(HEART, HEART_FRAMES));
        assert_eq!(size("rain_cloud"), strip(CLOUD, CLOUD_FRAMES));
        assert_eq!(size("ribbon"), size("ribbon_lost"));
    }
}
