//! Le premier ecran du jeu, et celui de la fin de la lecon : le campement de
//! Barnabe, au petit matin. Kitsu arrive en courant ; lui est deja la. Ses images
//! viennent de generate_welcome.py.

use bevy::prelude::*;

use super::Lesson;
use crate::{
    chatter::{Chatter, MEADOW, SNAIL, portrait, rug_image},
    editor,
    gamepad::spawn_menu_bar,
    hero::pose,
    lang::tr,
    level::Levels,
    menu::{Action, AppState, Choice, Selection, add_choices},
    physics::step,
    results::{Clock, How, SCREEN, add_ribbon, at, enter, play, sized},
    save::Save,
    scene::{open_decor, strip},
    select::current_level,
    settings::Settings,
    shop::{Doll, OutfitArt, spawn_doll},
    times::BestTimes,
    ui::{BIG, MEDIUM, UiArt, label},
};

const INK: Color = Color::srgb_u8(74, 46, 44);
const RED: Color = Color::srgb_u8(176, 48, 56);
/// Le ciel, plus haut que l'image.
const SKY: Color = Color::srgb_u8(88, 148, 214);

const PIXEL: f32 = 4.0;
/// Les lignes de plus en haut du decor, pour les ecrans hauts.
const ABOVE: f32 = 60.0;
const WALL: Vec2 = Vec2::new(640.0, 180.0 + ABOVE);

/// Barnabe, son tapis et Kitsu, un peu plus grands que le decor.
const ZOOM: f32 = 6.0;
/// Le milieu de ses pieds, et la place de Kitsu.
const HOST: Vec2 = Vec2::new(330.0, 610.0);
const GUEST: Vec2 = Vec2::new(140.0, 626.0);
/// Kitsu arrive de la gauche, a cette vitesse par seconde.
const START: f32 = -110.0;
const SPEED: f32 = 420.0;

const FIRE: UVec2 = UVec2::new(40, 44);
const FIRE_FRAMES: usize = 8;
const FIRE_AT: Vec2 = Vec2::new(462.0, 462.0);

/// Le parchemin, et la ou l'on ecrit dedans.
const SCROLL: Vec2 = Vec2::new(166.0, 56.0);
const SCROLL_AT: Vec2 = Vec2::new(480.0, 168.0);
const WRITING: Rect = Rect {
    min: Vec2::new(52.0, 40.0),
    max: Vec2::new(640.0, 172.0),
};

const POST: Vec2 = Vec2::new(20.0, 56.0);
const CHOICES: Vec2 = Vec2::new(640.0, 414.0);
const CHOICE_WIDTH: f32 = 360.0;

/// Ce qui vole : des graines le matin, des confettis a la fin.
const MOTES: usize = 24;
const MOTE_FRAMES: usize = 6;
const PARTY: [Color; 5] = [
    Color::srgb_u8(240, 84, 96),
    Color::srgb_u8(255, 205, 40),
    Color::srgb_u8(92, 190, 110),
    Color::srgb_u8(84, 170, 240),
    Color::srgb_u8(190, 130, 240),
];

#[derive(Component)]
struct Camp;

/// Kitsu : il arrive, il ecoute, et a la fin il fait la fete.
#[derive(Component)]
struct Guest {
    finished: bool,
}

#[derive(Component)]
struct Fire;

/// Une graine ou un confetti, et le hasard qui le guide.
#[derive(Component)]
struct Mote(f32);

pub struct WelcomePlugin;

impl Plugin for WelcomePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Welcome), spawn_welcome)
            .add_systems(OnExit(AppState::Welcome), remember_welcome)
            .add_systems(
                Update,
                (advance.before(play), (arrive, burn, waft))
                    .chain()
                    .run_if(in_state(AppState::Welcome)),
            );
    }
}

/// Le titre, puis ce que dit Barnabe.
fn words(finished: bool) -> [&'static str; 3] {
    if finished {
        [
            tr("Bravo !", "Well done!"),
            tr("Tu sais tout faire !", "You can do it all!"),
            tr(
                "Kuro a volé la Flamme bleue. Va la chercher, petit !\nJe te suis… à mon rythme.",
                "Kuro stole the Blue Flame. Go and get it, little one!\nI'll follow... at my own pace.",
            ),
        ]
    } else {
        [
            tr("Bienvenue !", "Welcome!"),
            tr("Bonjour, moi c'est Barnabé !", "Hello, I'm Barnaby!"),
            tr(
                "Tu dois être Kitsu. Je t'apprends à courir et à sauter ?\nÇa prend deux minutes. Enfin, pour toi.",
                "You must be Kitsu. Shall I teach you to run and jump?\nIt takes two minutes. Well, for you.",
            ),
        ]
    }
}

/// `started` : une partie est deja commencee.
fn choices(finished: bool, started: bool) -> [Choice; 2] {
    if !finished {
        return [
            (tr("Montre-moi !", "Show me!"), Action::Learn, editor::PLAY),
            (
                tr("Je sais déjà jouer", "I already know"),
                Action::Home,
                editor::FAST,
            ),
        ];
    }
    let (text, action) = if started {
        (tr("Continuer l'aventure", "Continue"), Action::Continue)
    } else {
        (
            tr("Partir à l'aventure", "Start the adventure"),
            Action::NewGame,
        )
    };
    let home = tr("Menu principal", "Main menu");
    [
        (text, action, editor::PLAY),
        (home, Action::Home, editor::HOUSE),
    ]
}

#[allow(clippy::too_many_arguments)]
fn spawn_welcome(
    mut commands: Commands,
    mut lesson: ResMut<Lesson>,
    levels: Res<Levels>,
    best: Res<BestTimes>,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    (ui, outfits): (Res<UiArt>, Res<OutfitArt>),
) {
    let finished = std::mem::take(&mut lesson.finished);
    // Pour ne rien choisir en sautant encore.
    commands.insert_resource(Selection::after(if finished { 0.8 } else { 0.3 }));
    let started = current_level(&levels, &best, Save::load(&levels).as_ref()).is_some();
    let choices = choices(finished, started);
    let [title, hello, text] = words(finished);
    let image = |name: &str| ImageNode::new(assets.load(format!("ui/welcome_{name}.png")));
    let fire = strip(&assets, &mut layouts, "campfire", FIRE, FIRE_FRAMES);
    let size = UVec2::splat(6);
    let mote = strip(&assets, &mut layouts, "confetti", size, MOTE_FRAMES);
    open_decor(&mut commands, AppState::Welcome, Camp, SKY, |screen| {
        // Le decor depasse des deux cotes.
        let size = WALL * PIXEL;
        let wall = sized((SCREEN.x - size.x) / 2.0, -ABOVE * PIXEL, size);
        screen.spawn((image("wall"), wall));
        for i in 0..MOTES {
            let (color, size) = if finished {
                (PARTY[i % PARTY.len()], 18.0)
            } else {
                (Color::srgba(1.0, 1.0, 0.9, 0.8), 12.0)
            };
            screen.spawn((
                Mote(i as f32),
                mote.clone().with_color(color),
                sized(0.0, 0.0, Vec2::splat(size)),
                Pickable::IGNORE,
            ));
        }
        add_ribbon(screen, image("sign"), title, 0.1);

        let rug = Vec2::new(2.0 * SNAIL.x + 2.0, SNAIL.y) * ZOOM;
        let corner = HOST - rug * Vec2::new(0.5, 1.0) + Vec2::Y * 24.0;
        screen.spawn((rug_image(&assets, MEADOW), sized(corner.x, corner.y, rug)));
        let size = SNAIL * ZOOM;
        let corner = HOST - size * Vec2::new(0.5, 1.0);
        let him = portrait(&assets, MEADOW, 4.0);
        screen.spawn((him, sized(corner.x, corner.y, size)));
        let size = FIRE.as_vec2() * PIXEL;
        screen.spawn((Fire, fire, sized(FIRE_AT.x, FIRE_AT.y, size)));
        screen
            .spawn((Guest { finished }, Doll::default(), at(START, GUEST.y)))
            .with_children(|hero| spawn_doll(hero, &outfits, ZOOM));

        screen
            .spawn((
                image("scroll"),
                sized(SCROLL_AT.x, SCROLL_AT.y, SCROLL * PIXEL),
                enter(0.5, How::Pop),
            ))
            .with_children(|scroll| {
                let inside = Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: Val::Px(8.0),
                    ..sized(WRITING.min.x, WRITING.min.y, WRITING.size())
                };
                scroll.spawn(inside).with_children(|lines| {
                    lines.spawn(label(hello, BIG, RED));
                    lines.spawn((
                        label(text, MEDIUM, INK),
                        TextLayout::justify(Justify::Center),
                    ));
                });
            });

        // Le poteau, puis les planches qu'il porte.
        let rise = || enter(0.7, How::Slide(Vec2::Y * 340.0));
        let post = sized(
            CHOICES.x + (CHOICE_WIDTH - POST.x * PIXEL) / 2.0,
            CHOICES.y - 20.0,
            POST * PIXEL,
        );
        screen.spawn((image("post"), post, rise()));
        let column = Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(12.0),
            ..at(CHOICES.x, CHOICES.y)
        };
        screen
            .spawn((column, rise()))
            .with_children(|column| add_choices(column, &ui, &choices));
        spawn_menu_bar(screen, &ui, false);
    });
}

/// On ne le montre qu'une fois, et Barnabe n'aura plus a se presenter.
fn remember_welcome(mut settings: ResMut<Settings>, mut chatter: ResMut<Chatter>) {
    if !settings.welcomed {
        settings.welcomed = true;
    }
    chatter.meet_snail();
}

fn advance(time: Res<Time>, mut clock: Single<&mut Clock, With<Camp>>) {
    clock.now += step(&time);
}

/// La place de Kitsu, et s'il court encore.
fn place(now: f32) -> (f32, bool) {
    let x = START + SPEED * now;
    (x.min(GUEST.x), x < GUEST.x)
}

fn arrive(clock: Single<&Clock, With<Camp>>, hero: Single<(&Guest, &mut Doll, &mut Node)>) {
    let (guest, mut doll, mut node) = hero.into_inner();
    let (x, runs) = place(clock.now);
    node.left = Val::Px(x);
    let turn = |first: usize, count: usize, fps: f32| first + (clock.now * fps) as usize % count;
    doll.image = if runs {
        turn(pose::RUN, pose::RUN_FRAMES, 16.0)
    } else if guest.finished {
        turn(pose::WIN, 4, 7.0)
    } else {
        turn(pose::SIT, 4, 4.0)
    };
}

fn burn(clock: Single<&Clock, With<Camp>>, mut fire: Single<&mut ImageNode, With<Fire>>) {
    if let Some(atlas) = &mut fire.texture_atlas {
        atlas.index = (clock.now * 10.0) as usize % FIRE_FRAMES;
    }
}

/// Portes par le vent, ils reviennent par le haut.
fn waft(
    clock: Single<&Clock, With<Camp>>,
    mut motes: Query<(&Mote, &mut UiTransform, &mut ImageNode)>,
) {
    for (&Mote(seed), mut transform, mut image) in &mut motes {
        let time = clock.now + seed * 7.3;
        let fall = 22.0 + (seed * 13.7) % 24.0;
        let x = seed * 211.0 + time * 30.0 + 30.0 * (time * 1.1).sin();
        transform.translation = Val2::px(
            x.rem_euclid(SCREEN.x + 60.0) - 30.0,
            (time * fall).rem_euclid(SCREEN.y + 40.0) - 30.0,
        );
        if let Some(atlas) = &mut image.texture_atlas {
            atlas.index = (time * 6.0) as usize % MOTE_FRAMES;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_runs_in_and_sits_down() {
        assert_eq!(place(0.0), (START, true));
        assert_eq!(place(9.0), (GUEST.x, false));
    }

    #[test]
    fn the_images_match() {
        let size = |name: &str| {
            let png = std::fs::read(format!("assets/ui/{name}.png")).unwrap();
            let read = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
            UVec2::new(read(16), read(20))
        };
        assert_eq!(size("welcome_wall").as_vec2(), WALL);
        assert_eq!(size("welcome_scroll").as_vec2(), SCROLL);
        assert_eq!(size("welcome_post").as_vec2(), POST);
        assert_eq!(size("welcome_sign"), UVec2::new(176, 34));
        let strip = |cell: UVec2, count: usize| UVec2::new((cell.x + 2) * count as u32, cell.y + 2);
        assert_eq!(size("campfire"), strip(FIRE, FIRE_FRAMES));
        assert_eq!(size("confetti"), strip(UVec2::splat(6), MOTE_FRAMES));
    }
}
