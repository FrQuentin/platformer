//! Ce que partagent les ecrans de defaite, de pause et de bienvenue : le voile sur le niveau,
//! la barre qui montre ou il en est, et le conseil.

use bevy::prelude::*;

use crate::{
    hud::{marks, progress},
    level::Level,
    menu::AppState,
    physics::step,
    results::{CREAM, Clock, How, SCREEN, at, enter, loud, play, sized},
    shop::{OutfitArt, spawn_head},
    sound::Sfx,
    ui::{MEDIUM, UiArt, framed, label},
};

const TRACK: f32 = 500.0;

/// La couleur qui assombrit le niveau, et le temps qu'elle met a venir.
#[derive(Component)]
struct Veil {
    color: Color,
    time: f32,
}

/// Un morceau de la barre : il part a `start`, et arrive `time` plus tard.
#[derive(Component)]
struct Trip {
    what: What,
    reached: f32,
    start: f32,
    time: f32,
}

#[derive(Clone, Copy)]
enum What {
    Fill,
    Head,
    Percent,
}

/// L'allure de la barre.
pub struct Look {
    pub color: Color,
    /// Marque l'endroit ou il est tombe.
    pub cross: Option<ImageNode>,
    pub start: f32,
    pub time: f32,
}

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        let shown = in_state(AppState::Lost)
            .or_else(in_state(AppState::Paused))
            .or_else(in_state(AppState::Welcome));
        app.add_systems(Update, (advance, travel).chain().before(play).run_if(shown));
    }
}

/// Tout se place dans un cadre de la taille de `SCREEN`, detruit en quittant
/// `state`.
pub fn open(
    commands: &mut Commands,
    state: AppState,
    (color, time): (Color, f32),
    content: impl FnOnce(&mut ChildSpawnerCommands),
) {
    commands
        .spawn((
            DespawnOnExit(state),
            Clock::default(),
            Veil { color, time },
            GlobalZIndex(1),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Px(SCREEN.x),
                height: Val::Px(SCREEN.y),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(content);
        });
}

/// Un decor qui remplit l'ecran, pose en bas : `sky` remplit le reste. Celui
/// qui l'ouvre fait avancer son `Clock`, qu'il retrouve avec `marker`.
pub fn open_decor(
    commands: &mut Commands,
    state: AppState,
    marker: impl Component,
    sky: Color,
    content: impl FnOnce(&mut ChildSpawnerCommands),
) {
    commands
        .spawn((
            DespawnOnExit(state),
            marker,
            Clock::default(),
            GlobalZIndex(1),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::End,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(sky),
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Px(SCREEN.x),
                height: Val::Px(SCREEN.y),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(content);
        });
}

/// Une bande d'images de assets/ui/ (voir `strip` dans generate_results.py).
pub fn strip(
    assets: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    name: &str,
    size: UVec2,
    count: usize,
) -> ImageNode {
    let gap = Some(UVec2::splat(2));
    let layout = TextureAtlasLayout::from_grid(size, count as u32, 1, gap, Some(UVec2::ONE));
    ImageNode::from_atlas_image(
        assets.load(format!("ui/{name}.png")),
        layouts.add(layout).into(),
    )
}

fn advance(time: Res<Time>, clock: Single<(&mut Clock, &Veil, &mut BackgroundColor)>) {
    let (mut clock, veil, mut background) = clock.into_inner();
    clock.now += step(&time);
    let alpha = veil.color.alpha() * (clock.now / veil.time).min(1.0);
    background.0 = veil.color.with_alpha(alpha);
}

/// La part du niveau deja faite, en pour cent. Jamais 100 : il
/// n'a pas fini.
pub fn percent(part: f32) -> u32 {
    ((part * 100.0) as u32).min(99)
}

/// Comme la barre en haut du jeu, en plus grand.
pub fn add_track(
    panel: &mut ChildSpawnerCommands,
    ui: &UiArt,
    outfits: &OutfitArt,
    level: &Level,
    reached: f32,
    look: Look,
) {
    let trip = |what| Trip {
        what,
        reached,
        start: look.start,
        time: look.time,
    };
    const HEIGHT: f32 = 12.0;
    let centered =
        |part: f32, size: Vec2| sized(part * TRACK - size.x / 2.0, (HEIGHT - size.y) / 2.0, size);
    panel
        .spawn(Node {
            column_gap: Val::Px(46.0),
            align_items: AlignItems::Center,
            height: Val::Px(56.0),
            ..default()
        })
        .with_children(|line| {
            line.spawn((
                Node {
                    width: Val::Px(TRACK),
                    height: Val::Px(HEIGHT),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.14, 0.1, 0.2)),
            ))
            .with_children(|track| {
                track.spawn((
                    trip(What::Fill),
                    Node {
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(look.color),
                ));
                for x in marks(level) {
                    let color = if x <= level.spawn.x {
                        Color::srgb(0.35, 0.8, 0.3)
                    } else {
                        Color::srgb(0.6, 0.55, 0.7)
                    };
                    let place = centered(progress(level, x), Vec2::new(6.0, 26.0));
                    track.spawn((place, BackgroundColor(color)));
                }
                if let Some(boss) = &level.boss {
                    let place = centered(progress(level, boss.center()), Vec2::new(27.0, 24.0));
                    track.spawn((ImageNode::new(ui.progress_boss.clone()), place));
                }
                let place = centered(1.0 + 16.0 / TRACK, Vec2::new(30.0, 27.0));
                track.spawn((ImageNode::new(ui.progress_flag.clone()), place));
                if let Some(cross) = look.cross {
                    track.spawn((
                        cross,
                        centered(reached, Vec2::splat(13.0 * 3.0)),
                        loud(look.start + look.time, How::Slam, Sfx::Stomp),
                    ));
                }
                track
                    .spawn((
                        trip(What::Head),
                        // Au-dessus de la barre, pour laisser voir la croix.
                        at(0.0, -18.0),
                    ))
                    .with_children(|hero| spawn_head(hero, ui.progress_hero.clone(), outfits));
            });
            line.spawn((
                trip(What::Percent),
                label("0 %", MEDIUM, Color::WHITE),
                Node {
                    width: Val::Px(66.0),
                    ..default()
                },
            ));
        });
}

/// Un conseil, a cette hauteur de l'ecran.
pub fn add_tip(
    screen: &mut ChildSpawnerCommands,
    ui: &UiArt,
    bulb: ImageNode,
    tip: &str,
    top: f32,
    start: f32,
) {
    let size = Vec2::new(720.0, 86.0);
    screen
        .spawn((
            sized((SCREEN.x - size.x) / 2.0, top, size),
            enter(start, How::Pop),
        ))
        .with_children(|place| {
            place.spawn((framed(ui.panel.clone()), sized(0.0, 0.0, size)));
            place
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(18.0),
                    padding: UiRect::horizontal(Val::Px(24.0)),
                    width: Val::Px(size.x),
                    height: Val::Px(size.y),
                    ..default()
                })
                .with_children(|card| {
                    card.spawn((
                        bulb,
                        Node {
                            width: Val::Px(48.0),
                            height: Val::Px(54.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ));
                    // Sur deux lignes au plus (voir le test dans level.rs).
                    card.spawn(label(tip, MEDIUM, CREAM));
                });
        });
}

/// Ou en est sa tete sur la barre, de 0 a 1 : elle ralentit a la fin.
fn travelled(age: f32, time: f32) -> f32 {
    let t = (age / time).clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn travel(clock: Single<&Clock>, mut parts: Query<(&Trip, &mut Node, Option<&mut Text>)>) {
    for (trip, mut node, text) in &mut parts {
        let part = travelled(clock.now - trip.start, trip.time);
        match trip.what {
            What::Fill => node.width = Val::Px(trip.reached * part * TRACK),
            What::Head => node.left = Val::Px(trip.reached * part * TRACK),
            What::Percent => {
                if let Some(mut text) = text {
                    // Il s'arrete pile sur le bon nombre.
                    let shown = (percent(trip.reached) as f32 * part).round();
                    text.set_if_neq(Text(format!("{shown} %")));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trip_ends_where_he_is() {
        assert_eq!(travelled(-1.0, 1.2), 0.0);
        assert_eq!(travelled(1.2, 1.2), 1.0);
        assert_eq!([percent(0.0), percent(0.724), percent(1.0)], [0, 72, 99]);
    }
}
