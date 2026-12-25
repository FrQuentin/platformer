//! L'ecran de choix du niveau : une grille de mini images.

use bevy::{
    asset::io::file::FileAssetReader,
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};

use crate::{
    lang::tr,
    level::Levels,
    menu::{Action, AppState, Hovered, Selection, add_button, spawn_screen},
    save::Save,
    settings::Settings,
    times::{BestTimes, format_time},
    ui::{MEDIUM, UiArt, button, framed, label},
};

pub const COLUMNS: usize = 5;
const CELL: Vec2 = Vec2::new(172.0, 100.0);
/// Taille affichee d'une mini image (le fichier est deux fois plus grand).
const PREVIEW: Vec2 = Vec2::new(152.0, 80.0);
const INK: Color = Color::srgb(0.14, 0.10, 0.16);

/// Le nom et le record du niveau selectionne. Contient le nombre de niveaux
/// debloques.
#[derive(Component)]
struct LevelInfo(usize);

pub struct SelectPlugin;

impl Plugin for SelectPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::LevelSelect), spawn_level_select)
            .add_systems(Update, update_info.run_if(in_state(AppState::LevelSelect)));
    }
}

/// Nombre de niveaux jouables : tous ceux deja atteints ou finis, et le
/// suivant.
pub fn unlocked(levels: &Levels, best: &BestTimes, save: Option<&Save>) -> usize {
    let count = levels.names().count();
    let finished = (1..=count).rev().find(|&n| best.is_finished(n));
    let reached = save.map_or(1, |save| save.level);
    reached.max(finished.unwrap_or(0) + 1).min(count)
}

fn spawn_level_select(
    mut commands: Commands,
    art: Res<UiArt>,
    assets: Res<AssetServer>,
    levels: Res<Levels>,
    best: Res<BestTimes>,
    settings: Res<Settings>,
) {
    let count = levels.names().count();
    let open = if settings.developer {
        count
    } else {
        unlocked(&levels, &best, Save::load(&levels).as_ref())
    };
    spawn_screen(
        &mut commands,
        &art,
        AppState::LevelSelect,
        art.title_levels.image(),
        |panel| {
            panel
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(12.0),
                    ..default()
                })
                .with_children(|grid| {
                    for start in (1..=count).step_by(COLUMNS) {
                        grid.spawn(Node {
                            column_gap: Val::Px(12.0),
                            ..default()
                        })
                        .with_children(|row| {
                            for number in start..(start + COLUMNS).min(count + 1) {
                                if number <= open {
                                    add_level(row, &art, &assets, number);
                                } else {
                                    add_locked(row, &art);
                                }
                            }
                        });
                    }
                });
            panel.spawn((LevelInfo(open), label("", MEDIUM, Color::WHITE)));
            add_button(panel, &art, open, tr("Retour", "Back"), Action::Home);
        },
    );
    // Le dernier niveau debloque est choisi d'avance.
    commands.insert_resource(Selection::at(open - 1));
}

/// La mini image du niveau (voir generate_previews.py), si elle existe.
fn preview(number: usize) -> Option<String> {
    let image = format!("previews/{number}.png");
    let file = FileAssetReader::get_base_path().join("assets").join(&image);
    file.exists().then_some(image)
}

fn add_level(row: &mut ChildSpawnerCommands, art: &UiArt, assets: &AssetServer, number: usize) {
    let index = number - 1;
    let action = Action::StartLevel(number);
    row.spawn(button(art, index, action, CELL))
        .with_children(|cell| {
            if let Some(image) = preview(number) {
                // Lissee, car affichee plus petite que le fichier.
                let image = assets
                    .load_builder()
                    .with_settings(|settings: &mut ImageLoaderSettings| {
                        settings.sampler = ImageSampler::linear();
                    })
                    .load(image);
                cell.spawn((
                    ImageNode::new(image),
                    Node {
                        width: Val::Px(PREVIEW.x),
                        height: Val::Px(PREVIEW.y),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            }
            // Le numero, dans le coin.
            cell.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(10.0),
                    top: Val::Px(10.0),
                    min_width: Val::Px(28.0),
                    height: Val::Px(26.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(INK),
                Pickable::IGNORE,
                children![(
                    label(&number.to_string(), MEDIUM, Color::WHITE),
                    Pickable::IGNORE
                )],
            ));
        })
        .observe(
            move |_: On<PointerOver>, mut hovered: MessageWriter<Hovered>| {
                hovered.write(Hovered(index));
            },
        )
        .observe(
            move |_: On<PointerClick>, mut actions: MessageWriter<Action>| {
                actions.write(action);
            },
        );
}

/// Une case grise, qui n'est pas un bouton.
fn add_locked(row: &mut ChildSpawnerCommands, art: &UiArt) {
    row.spawn((
        ImageNode {
            color: Color::srgb(0.42, 0.38, 0.50),
            ..framed(art.button.clone())
        },
        Node {
            width: Val::Px(CELL.x),
            height: Val::Px(CELL.y),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![label("?", MEDIUM, Color::srgb(0.25, 0.21, 0.32))],
    ));
}

fn update_info(
    selection: Res<Selection>,
    levels: Res<Levels>,
    best: Res<BestTimes>,
    info: Single<(&LevelInfo, &mut Text)>,
) {
    let (LevelInfo(open), mut shown) = info.into_inner();
    let number = selection.index + 1;
    // "Retour" vient juste apres les niveaux debloques.
    let text = match levels.get(number) {
        Some(level) if number <= *open => match best.get(number) {
            Some(tenths) => format!("{}   {}", level.name(), format_time(tenths)),
            None => level.name().into(),
        },
        // Une espace garde la hauteur de la ligne.
        _ => " ".into(),
    };
    if shown.0 != text {
        shown.0 = text;
    }
}

/// Deplacement au clavier (la boutique s'en sert aussi) : `levels` cases
/// numerotees de 0, puis "Retour".
pub fn move_in_grid(index: usize, levels: usize, columns: usize, right: i32, down: i32) -> usize {
    let back = levels;
    let last = levels - 1;
    if index >= back {
        return match down {
            0 => back,
            1 => 0,
            _ => last,
        };
    }
    let index = index.saturating_add_signed(right as isize).min(last);
    match down {
        0 => index,
        1 if index + columns <= last => index + columns,
        // La derniere ligne peut etre plus courte.
        1 if index / columns < last / columns => last,
        1 => back,
        _ => index.checked_sub(columns).unwrap_or(back),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un nouveau niveau sans mini image : relancer generate_previews.py.
    #[test]
    fn every_level_has_a_preview() {
        for (number, name) in Levels::load().names() {
            assert!(preview(number).is_some(), "{number}. {name}");
        }
    }

    #[test]
    fn grid_navigation() {
        // 0 1 2 3 4 / 5 6 7 / Retour (8)
        let go = |index, right, down| move_in_grid(index, 8, COLUMNS, right, down);
        assert_eq!([go(0, 1, 0), go(0, -1, 0), go(7, 1, 0)], [1, 0, 7]);
        assert_eq!([go(1, 0, 1), go(4, 0, 1), go(6, 0, 1)], [6, 7, 8]);
        assert_eq!([go(6, 0, -1), go(2, 0, -1)], [1, 8]);
        assert_eq!([go(8, 0, -1), go(8, 0, 1), go(8, 1, 0)], [7, 0, 8]);
        // Un seul niveau debloque.
        assert_eq!(move_in_grid(0, 1, COLUMNS, 0, 1), 1);
        assert_eq!(move_in_grid(1, 1, COLUMNS, 0, -1), 0);
    }

    #[test]
    fn levels_unlock_one_by_one() {
        let levels = Levels::load();
        let count = levels.names().count();
        let mut best = BestTimes::default();
        assert_eq!(unlocked(&levels, &best, None), 1);
        best.improve(1, 200);
        best.improve(2, 200);
        assert_eq!(unlocked(&levels, &best, None), 3);
        let save = Save { level: 5, coins: 0 };
        assert_eq!(unlocked(&levels, &best, Some(&save)), 5);
        best.improve(count, 200);
        assert_eq!(unlocked(&levels, &best, None), count);
    }
}
