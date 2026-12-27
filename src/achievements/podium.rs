//! Le podium : les coupes des niveaux caches (voir cups.rs). Chaque marche se
//! gagne quand tous ont au moins sa coupe.

use super::{
    hall::{SHADOW, Tab, add_room, eased},
    *,
};
use crate::{
    cups::{Cup, Cups, hiding},
    menu::{BUTTON, Selection, add_back},
    physics::step as tick,
    results::{CREAM, Clock, FAINT, How, at, enter, play, sized},
    ui::BIG,
};

const PIXEL: f32 = 4.0;
const STEPS: Vec2 = Vec2::new(144.0, 58.0);
const STEPS_PLACE: Vec2 = Vec2::new(32.0, 424.0);
/// Le milieu et le dessus de chaque marche, en pixels : bronze, argent, or.
const TOPS: [Vec2; 3] = [
    Vec2::new(118.0, 30.0),
    Vec2::new(26.0, 20.0),
    Vec2::new(72.0, 4.0),
];
const CUP: u32 = 32;
const CUP_SIZE: f32 = CUP as f32 * 5.0;
const SMALL_CUP: u32 = 16;
const RAYS: f32 = 380.0;

const PANEL: Vec2 = Vec2::new(608.0, 382.0);
const PANEL_PLACE: Vec2 = Vec2::new(640.0, 206.0);

/// Une coupe gagnee : elle flotte.
#[derive(Component)]
struct Floating(f32);

#[derive(Component)]
struct Spinning;

pub struct PodiumPlugin;

impl Plugin for PodiumPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Podium), spawn_podium)
            .add_systems(
                Update,
                (advance, float)
                    .chain()
                    .before(play)
                    .run_if(in_state(AppState::Podium)),
            );
    }
}

fn spawn_podium(
    mut commands: Commands,
    ui: Res<UiArt>,
    cups: Res<Cups>,
    progress: Res<Progress>,
    levels: Res<Levels>,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    commands.insert_resource(Selection::at(0));
    let hiding = hiding(&levels);
    let mut strip = |name: &str, side: u32| {
        let layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(side),
            3,
            1,
            Some(UVec2::splat(2)),
            Some(UVec2::ONE),
        ));
        ImageNode::from_atlas_image(assets.load(format!("ui/{name}.png")), layout.into())
    };
    let (big, small) = (strip("cups", CUP), strip("small_cups", SMALL_CUP));
    let image = |name: &str| ImageNode::new(assets.load(format!("ui/{name}.png")));
    add_room(&mut commands, &assets, &ui, Tab::Podium, |screen| {
        let all = |cup| cups.count(cup, &hiding) == hiding.len();
        if all(Cup::Gold) {
            let middle = STEPS_PLACE + TOPS[2] * PIXEL - Vec2::Y * CUP_SIZE / 2.0;
            let corner = middle - RAYS / 2.0;
            screen.spawn((
                Spinning,
                image("rays").with_color(GOLD.with_alpha(0.3)),
                sized(corner.x, corner.y, Vec2::splat(RAYS)),
            ));
        }
        let size = STEPS * PIXEL;
        screen
            .spawn((
                image("cup_podium"),
                sized(STEPS_PLACE.x, STEPS_PLACE.y, size),
                enter(0.1, How::Slide(Vec2::Y * 340.0)),
            ))
            .with_children(|steps| {
                for (cup, top) in Cup::ALL.into_iter().zip(TOPS) {
                    let count = cups.count(cup, &hiding);
                    let color = if all(cup) { GOLD } else { CREAM };
                    let wide = 44.0 * PIXEL;
                    steps
                        .spawn(Node {
                            width: Val::Px(wide),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            ..at(top.x * PIXEL - wide / 2.0, (top.y + 7.0) * PIXEL)
                        })
                        .with_children(|text| {
                            text.spawn(label(cup.name(), MEDIUM, Color::WHITE));
                            let count = format!("{count} / {}", hiding.len());
                            text.spawn(label(&count, MEDIUM, color));
                        });
                }
            });
        for (i, (cup, top)) in Cup::ALL.into_iter().zip(TOPS).enumerate() {
            let place = STEPS_PLACE + top * PIXEL - Vec2::new(CUP_SIZE / 2.0, CUP_SIZE - 4.0);
            // Bronze, argent, puis or.
            let how = enter(0.45 + 0.18 * i as f32, How::Drop);
            screen
                .spawn((sized(place.x, place.y, Vec2::splat(CUP_SIZE)), how))
                .with_children(|place| {
                    let mut entity = place.spawn((
                        cup_image(&big, cup, all(cup)),
                        sized(0.0, 0.0, Vec2::splat(CUP_SIZE)),
                    ));
                    if all(cup) {
                        entity.insert(Floating(i as f32));
                    }
                });
        }
        screen
            .spawn((
                framed(ui.panel.clone()),
                sized(PANEL_PLACE.x, PANEL_PLACE.y, PANEL),
                enter(0.15, How::Slide(Vec2::X * 680.0)),
            ))
            .with_children(|panel| {
                panel
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        padding: UiRect::axes(Val::Px(28.0), Val::Px(18.0)),
                        ..default()
                    })
                    .with_children(|lines| {
                        for &number in &hiding {
                            let cup = cups.get(number);
                            let found = cup.is_some() || progress.hidden.contains(&number);
                            let hidden = levels.get(number).and_then(|file| file.hidden.as_ref());
                            let name = hidden.filter(|_| found).map_or("? ? ?", |one| one.name());
                            add_level(lines, &small, name, found, cup);
                        }
                        lines.spawn((
                            Node {
                                height: Val::Px(3.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.14, 0.10, 0.20)),
                        ));
                        for cup in Cup::ALL {
                            add_rule(lines, &small, cup);
                        }
                    });
            });
        screen
            .spawn((
                at(PANEL_PLACE.x + (PANEL.x - BUTTON.x) / 2.0, 600.0),
                enter(0.2, How::Slide(Vec2::Y * 160.0)),
            ))
            .with_children(|place| add_back(place, &ui, 0, BUTTON));
    });
}

/// Une coupe a gagner n'est qu'une ombre.
fn cup_image(strip: &ImageNode, cup: Cup, won: bool) -> ImageNode {
    let mut image = strip.clone();
    if let Some(atlas) = &mut image.texture_atlas {
        atlas.index = cup as usize;
    }
    image.color = if won { Color::WHITE } else { SHADOW };
    image
}

fn small_node() -> Node {
    Node {
        width: Val::Px(SMALL_CUP as f32 * 2.0),
        height: Val::Px(SMALL_CUP as f32 * 2.0),
        ..default()
    }
}

/// Le nom d'un niveau cache, et ses trois coupes.
fn add_level(
    lines: &mut ChildSpawnerCommands,
    small: &ImageNode,
    name: &str,
    found: bool,
    best: Option<Cup>,
) {
    lines
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(12.0),
            ..default()
        })
        .with_children(|line| {
            let color = match (best, found) {
                (Some(Cup::Gold), _) => GOLD,
                (_, true) => CREAM,
                _ => FAINT,
            };
            line.spawn((
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
                children![label(name, BIG, color)],
            ));
            for cup in Cup::ALL {
                line.spawn((cup_image(small, cup, best >= Some(cup)), small_node()));
            }
        });
}

/// Ce qu'il faut faire pour cette coupe.
fn add_rule(lines: &mut ChildSpawnerCommands, small: &ImageNode, cup: Cup) {
    lines
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(12.0),
            ..default()
        })
        .with_children(|line| {
            line.spawn((cup_image(small, cup, true), small_node()));
            let text = format!("{}{} {}", cup.name(), tr(" :", ":"), cup.rule());
            line.spawn(label(&text, MEDIUM, CREAM));
        });
}

fn advance(time: Res<Time>, mut clock: Single<&mut Clock>) {
    clock.now += tick(&time);
}

#[allow(clippy::type_complexity)]
fn float(
    clock: Single<&Clock>,
    mut cups: Query<(&Floating, &mut UiTransform)>,
    mut rays: Query<&mut UiTransform, (With<Spinning>, Without<Floating>)>,
) {
    let now = clock.now;
    for (Floating(late), mut transform) in &mut cups {
        let lift = 8.0 + 5.0 * (now * 2.2 - late).sin();
        transform.translation = Val2::px(0.0, -lift);
    }
    for mut transform in &mut rays {
        transform.rotation = Rot2::radians(now * 0.35);
        transform.scale = Vec2::splat(eased(now - 0.8, 0.4));
    }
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
        assert_eq!(size("cup_podium"), [STEPS.x as u32, STEPS.y as u32]);
        assert_eq!(size("cups"), [(CUP + 2) * 3, CUP + 2]);
        assert_eq!(size("small_cups"), [(SMALL_CUP + 2) * 3, SMALL_CUP + 2]);
    }
}
