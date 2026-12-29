//! La fin du jeu : la fete au village, autour de la Flamme bleue. Kitsu, Kuro
//! et les compagnons dansent sous les feux d'artifice, et on voit ce qu'on a
//! gagne. Ses images viennent de generate_victory.py.

use bevy::prelude::*;

use crate::{
    art::Art,
    difficulty::FACES,
    editor::{self, icon_image},
    game::Game,
    gamepad::spawn_menu_bar,
    lang::tr,
    level::{LevelFile, Levels},
    medal::{Medals, PER_LEVEL},
    menu::{Action, AppState, Selection, add_image, add_sized_button, home_button},
    pet,
    physics::step,
    results::{
        CREAM, Clock, Dancer, FAINT, GOLD, How, SCREEN, add_confetti, add_ribbon, at, enter, loud,
        play, sized,
    },
    scene::{open_decor, strip},
    settings::Settings,
    shop::{Doll, OutfitArt, spawn_doll},
    sound::Sfx,
    times::{LevelTime, format_time},
    ui::{MEDIUM, SMALL, UiArt, framed, label},
};

/// Le ciel, plus haut que l'image.
const SKY: Color = Color::srgb_u8(12, 12, 38);
const PIXEL: f32 = 4.0;
/// Les lignes de plus en haut du decor, pour les ecrans hauts.
const ABOVE: f32 = 60.0;
/// La ou tous dansent.
const GROUND: f32 = 444.0;

const FLAME: UVec2 = UVec2::new(40, 48);
const FLAME_FRAMES: usize = 8;
/// Le plateau de l'autel.
const ALTAR: f32 = 344.0;

const BURST: UVec2 = UVec2::splat(48);
const BURST_FRAMES: usize = 8;
const ROCKETS: usize = 7;
/// D'une fusee a la suivante, le temps de monter, puis celui du bouquet.
const CYCLE: f32 = 3.6;
const RISE: f32 = 0.7;
const BLOOM: f32 = 1.1;
const COLORS: [Color; 6] = [
    Color::srgb(1.0, 0.82, 0.30),
    Color::srgb(1.0, 0.42, 0.46),
    Color::srgb(0.45, 0.82, 1.0),
    Color::srgb(0.55, 0.95, 0.55),
    Color::srgb(0.85, 0.58, 1.0),
    Color::srgb(1.0, 0.62, 0.84),
];

/// Kuro, dans story/kuro.png.
const KURO: u32 = 48;
/// Le milieu de chaque compagnon, dans l'ordre de pets.png.
const FRIENDS: [f32; 8] = [70.0, 148.0, 226.0, 304.0, 986.0, 1062.0, 1138.0, 1214.0];

const STARS: usize = 3;
const STAR: f32 = 56.0;
const STAR_TOP: f32 = 456.0;
const STARS_AT: f32 = 0.9;
const STAR_GAP: f32 = 0.3;
const SCORES: Rect = Rect {
    min: Vec2::new(140.0, 520.0),
    max: Vec2::new(1140.0, 606.0),
};
const BUTTONS: f32 = 614.0;
const BUTTON: Vec2 = Vec2::new(320.0, 44.0);
/// Les boutons sont en place : avant, on ne peut rien choisir.
const READY: f32 = 1.4;
/// Cote a cote (voir `workshop::step`).
pub const ROWS: [usize; 1] = [3];

#[derive(Component)]
struct Feast;

/// Une image qui bouge : `count` images depuis `first`, en boucle.
#[derive(Component)]
struct Moving {
    first: usize,
    count: usize,
    fps: f32,
}

/// Un compagnon saute, chacun a son rythme.
#[derive(Component)]
struct Hopping(f32);

/// Une fusee du feu d'artifice.
#[derive(Component)]
struct Rocket(usize);

pub struct VictoryPlugin;

impl Plugin for VictoryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Won), spawn_feast)
            .add_systems(
                Update,
                (advance.before(play), animate, hop, launch)
                    .chain()
                    .run_if(in_state(AppState::Won)),
            );
    }
}

/// 1 etoile pour avoir fini, 2 avec la moitie des pieces, 3 avec toutes.
fn stars(coins: u32, total: u32) -> usize {
    1 + usize::from(coins * 2 >= total) + usize::from(coins >= total)
}

#[allow(clippy::too_many_arguments)]
fn spawn_feast(
    mut commands: Commands,
    (ui, art, outfits): (Res<UiArt>, Res<Art>, Res<OutfitArt>),
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    settings: Res<Settings>,
    game: Res<Game>,
    levels: Res<Levels>,
    time: Res<LevelTime>,
    medals: Res<Medals>,
) {
    commands.insert_resource(Selection::after(READY));
    // Rejoue depuis la carte, seul ce niveau compte.
    let total = if game.free {
        levels.get(game.level).map_or(0, LevelFile::total_coins)
    } else {
        levels.total_coins()
    };
    let stars = stars(game.coins, total);
    let image = |name: &str| ImageNode::new(assets.load(format!("ui/{name}.png")));
    let flame = strip(&assets, &mut layouts, "feast_flame", FLAME, FLAME_FRAMES);
    let burst = strip(&assets, &mut layouts, "firework", BURST, BURST_FRAMES);
    let kuro = TextureAtlasLayout::from_grid(UVec2::splat(KURO), 4, 1, None, None);
    let kuro = ImageNode::from_atlas_image(assets.load("story/kuro.png"), layouts.add(kuro).into())
        .with_flip_x();

    open_decor(&mut commands, AppState::Won, Feast, SKY, |screen| {
        // Le decor depasse des deux cotes.
        let size = Vec2::new(640.0, 180.0 + ABOVE) * PIXEL;
        let wall = sized((SCREEN.x - size.x) / 2.0, -ABOVE * PIXEL, size);
        screen.spawn((image("feast_wall"), wall));
        for i in 0..ROCKETS {
            let node = sized(0.0, 0.0, BURST.as_vec2() * PIXEL);
            screen.spawn((Rocket(i), burst.clone(), node, Visibility::Hidden));
        }
        let size = FLAME.as_vec2() * PIXEL;
        screen.spawn((
            Moving {
                first: 0,
                count: FLAME_FRAMES,
                fps: 10.0,
            },
            flame,
            sized((SCREEN.x - size.x) / 2.0, ALTAR + PIXEL - size.y, size),
        ));
        add_friends(screen, &art);
        add_heroes(screen, &outfits, kuro);
        // Trois etoiles en meritent deux fois plus.
        let amount = if stars == STARS { 2.0 } else { 1.0 };
        add_confetti(screen, &assets, &mut layouts, &settings, amount);
        let title = tr("Gagné !", "You win!");
        add_ribbon(screen, image("feast_sign"), title, 0.1);
        add_stars(screen, &ui, stars);
        screen
            .spawn((
                sized(SCORES.min.x, SCORES.min.y, SCORES.size()),
                enter(0.5, How::Slide(Vec2::Y * 260.0)),
            ))
            .with_children(|place| {
                let medals = (medals.total(), PER_LEVEL * levels.names().count());
                add_scores(place, &ui, &game, total, medals, &time);
            });
        add_buttons(screen, &ui);
        spawn_menu_bar(screen, &ui, false);
    });
}

fn add_friends(screen: &mut ChildSpawnerCommands, art: &Art) {
    for (kind, x) in FRIENDS.into_iter().enumerate() {
        let mut image =
            ImageNode::from_atlas_image(art.pets.image.clone(), art.pets.layout.clone().into());
        // Ils regardent la Flamme.
        image.flip_x = x > SCREEN.x / 2.0;
        let size = 64.0;
        screen.spawn((
            Hopping(kind as f32),
            Moving {
                first: kind * pet::FRAMES + pet::image::TRICK,
                count: 4,
                fps: 6.0,
            },
            image,
            sized(x - size / 2.0, GROUND - size, Vec2::splat(size)),
        ));
    }
}

fn add_heroes(screen: &mut ChildSpawnerCommands, outfits: &OutfitArt, kuro: ImageNode) {
    screen
        .spawn((
            at(450.0, GROUND),
            enter(0.2, How::Slide(Vec2::NEG_X * 620.0)),
        ))
        .with_children(|place| {
            place
                .spawn((Dancer, Doll::default(), at(0.0, 0.0)))
                .with_children(|hero| spawn_doll(hero, outfits, 5.0));
        });
    let size = KURO as f32 * 5.0;
    screen
        .spawn((
            at(840.0, GROUND + 5.0),
            enter(0.2, How::Slide(Vec2::X * 620.0)),
        ))
        .with_children(|place| {
            let breath = Moving {
                first: 0,
                count: 2,
                fps: 2.0,
            };
            place.spawn((breath, kuro, sized(-size / 2.0, -size, Vec2::splat(size))));
        });
}

fn add_stars(screen: &mut ChildSpawnerCommands, ui: &UiArt, won: usize) {
    for i in 0..STARS {
        let x = SCREEN.x / 2.0 + (i as f32 - 1.0) * (STAR + 14.0) - STAR / 2.0;
        let place = sized(x, STAR_TOP, Vec2::splat(STAR));
        let late = STARS_AT + STAR_GAP * i as f32;
        screen.spawn((
            ImageNode::new(ui.star_empty.clone()),
            place.clone(),
            enter(0.5, How::Pop),
        ));
        if i < won {
            let sound = Sfx::Combo(2 * i as u32 + 1);
            screen.spawn((
                ImageNode::new(ui.star_full.clone()),
                place,
                loud(late, How::Pop, sound),
            ));
        }
    }
}

/// Une case par chose gagnee : son image, sa valeur, et son nom en dessous.
fn add_scores(
    place: &mut ChildSpawnerCommands,
    ui: &UiArt,
    game: &Game,
    total: u32,
    (medals, all): (usize, usize),
    time: &LevelTime,
) {
    let size = SCORES.size();
    place.spawn((framed(ui.panel.clone()), sized(0.0, 0.0, size)));
    let row = Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceEvenly,
        padding: UiRect::horizontal(Val::Px(18.0)),
        ..sized(0.0, 0.0, size)
    };
    let icon = |image: &Handle<Image>| {
        let node = Node {
            width: Val::Px(30.0),
            height: Val::Px(30.0),
            ..default()
        };
        (ImageNode::new(image.clone()), node)
    };
    // Le menu de debug a servi : son bandeau est cache par cet ecran.
    let mode = if game.debugged {
        tr("Difficulté (debug)", "Difficulty (debug)")
    } else {
        tr("Difficulté", "Difficulty")
    };
    let record = if time.record {
        tr("Nouveau record !", "New record!")
    } else {
        tr("Dernier niveau", "Last level")
    };
    place.spawn(row).with_children(|row| {
        let coins = format!("{} / {total}", game.coins);
        add_score(row, icon(&ui.coin), &coins, tr("Pièces", "Coins"));
        let big = format!("{medals} / {all}");
        let name = tr("Grosses pièces", "Big coins");
        add_score(row, icon(&ui.medal_full), &big, name);
        let lives = format!("{} / {}", game.lives, game.difficulty.lives());
        let name = tr("Vies restantes", "Lives left");
        add_score(row, icon(&ui.heart_full), &lives, name);
        add_score(row, icon(&ui.clock), &format_time(time.tenths()), record);
        let face = icon_image(ui, FACES + game.difficulty as usize, 30.0);
        add_score(row, face, game.difficulty.name(), mode);
    });
}

fn add_score(row: &mut ChildSpawnerCommands, icon: impl Bundle, value: &str, name: &str) {
    row.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: Val::Px(2.0),
        ..default()
    })
    .with_children(|cell| {
        cell.spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|line| {
            line.spawn(icon);
            line.spawn(label(value, MEDIUM, CREAM));
        });
        let color = if name.ends_with('!') { GOLD } else { FAINT };
        cell.spawn(label(name, SMALL, color));
    });
}

fn add_buttons(screen: &mut ChildSpawnerCommands, ui: &UiArt) {
    let line = Node {
        justify_content: JustifyContent::Center,
        column_gap: Val::Px(24.0),
        ..sized(0.0, BUTTONS, Vec2::new(SCREEN.x, BUTTON.y))
    };
    // La carte, devant le niveau qu'il vient de finir : la meme aventure, sans
    // rechoisir la difficulte.
    let on = tr("Continuer", "Continue");
    let again = tr("Rejouer", "Play again");
    let choices: [_; ROWS[0]] = [
        (on, Action::OpenLevels, editor::PLAY),
        (again, Action::NewGame, editor::RESTART),
        home_button(),
    ];
    screen
        .spawn((line, enter(READY - 0.5, How::Slide(Vec2::Y * 160.0))))
        .with_children(|line| {
            for (index, (text, action, icon)) in choices.into_iter().enumerate() {
                let mut button = add_sized_button(line, ui, index, text, action, BUTTON);
                add_image(&mut button, icon_image(ui, icon, 24.0));
            }
        });
}

fn advance(time: Res<Time>, mut clock: Single<&mut Clock, With<Feast>>) {
    clock.now += step(&time);
}

fn animate(clock: Single<&Clock, With<Feast>>, mut images: Query<(&Moving, &mut ImageNode)>) {
    for (moving, mut image) in &mut images {
        let index = moving.first + (clock.now * moving.fps) as usize % moving.count;
        if let Some(atlas) = &mut image.texture_atlas
            && atlas.index != index
        {
            atlas.index = index;
        }
    }
}

fn hop(clock: Single<&Clock, With<Feast>>, mut friends: Query<(&Hopping, &mut UiTransform)>) {
    for (&Hopping(seed), mut transform) in &mut friends {
        let beat = 0.9 + (seed * 0.618).fract() * 0.5;
        // Un saut, puis il se repose.
        let part = ((clock.now / beat + seed * 0.37).fract() / 0.55).min(1.0);
        let height = 4.0 * 26.0 * part * (1.0 - part);
        transform.translation = Val2::px(0.0, -height);
    }
}

/// Sa place, son image et le numero de son tir ; rien entre deux tirs.
fn rocket(index: usize, now: f32) -> Option<(Vec2, usize, usize)> {
    let now = now - 0.3 - CYCLE * index as f32 / ROCKETS as f32;
    if now < 0.0 {
        return None;
    }
    let shot = (now / CYCLE) as usize * ROCKETS + index;
    let age = now % CYCLE;
    let random = |factor: f32| ((shot as f32 + 1.0) * factor).fract();
    // A gauche puis a droite, jamais derriere le titre.
    let aside = 70.0 + 240.0 * random(0.618_034);
    let x = if shot.is_multiple_of(2) {
        aside
    } else {
        SCREEN.x - aside
    };
    let y = 70.0 + 100.0 * random(0.754_877_7);
    if age < RISE {
        let left = 1.0 - age / RISE;
        return Some((Vec2::new(x, y + 300.0 * left * left), 0, shot));
    }
    let part = (age - RISE) / BLOOM;
    let frame = 1 + (part * (BURST_FRAMES - 1) as f32) as usize;
    (frame < BURST_FRAMES).then_some((Vec2::new(x, y), frame, shot))
}

fn launch(
    clock: Single<&Clock, With<Feast>>,
    mut rockets: Query<(&Rocket, &mut UiTransform, &mut ImageNode, &mut Visibility)>,
) {
    for (&Rocket(index), mut transform, mut image, mut visibility) in &mut rockets {
        let Some((place, frame, shot)) = rocket(index, clock.now) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let corner = place - BURST.as_vec2() * PIXEL / 2.0;
        transform.translation = Val2::px(corner.x, corner.y);
        image.color = COLORS[shot % COLORS.len()];
        if let Some(atlas) = &mut image.texture_atlas {
            atlas.index = frame;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stars_follow_the_coins() {
        assert_eq!(
            [0, 49, 50, 99, 100, 120].map(|coins| stars(coins, 100)),
            [1, 1, 2, 2, 3, 3]
        );
    }

    /// Chaque fusee monte, eclate en entier, et reste dans le ciel.
    #[test]
    fn every_rocket_blooms() {
        for index in 0..ROCKETS {
            let mut seen = [false; BURST_FRAMES];
            for tick in 0..1200 {
                if let Some((place, frame, _)) = rocket(index, tick as f32 / 60.0) {
                    seen[frame] = true;
                    assert!((0.0..=SCREEN.x).contains(&place.x));
                    assert!(place.y > 0.0 && (frame == 0 || place.y < 200.0));
                }
            }
            assert_eq!(seen, [true; BURST_FRAMES]);
        }
    }

    #[test]
    fn everything_has_its_place() {
        assert!(GROUND <= STAR_TOP && STAR_TOP + STAR <= SCORES.min.y);
        assert!(SCORES.max.y <= BUTTONS);
        let count = ROWS[0] as f32;
        assert!(count * BUTTON.x + (count - 1.0) * 24.0 < SCREEN.x);
        // Les boutons sont poses quand on peut choisir.
        assert!(STARS_AT + STAR_GAP * (STARS - 1) as f32 <= READY + 0.2);
        let size = |name: &str| {
            let png = std::fs::read(format!("assets/{name}.png")).unwrap();
            [16, 20].map(|at| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()))
        };
        let wide = |size: UVec2, count: usize| [(size.x + 2) * count as u32, size.y + 2];
        assert_eq!(size("ui/feast_flame"), wide(FLAME, FLAME_FRAMES));
        assert_eq!(size("ui/firework"), wide(BURST, BURST_FRAMES));
        assert_eq!(size("ui/feast_sign"), size("ui/ribbon"));
        let row = size("pets")[1] / FRIENDS.len() as u32;
        assert_eq!(size("pets")[0], row * pet::FRAMES as u32);
    }
}
