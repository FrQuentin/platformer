//! L'histoire : des images avec leur texte, puis le generique. Les images
//! viennent de generate_story.py.

use std::collections::VecDeque;

use bevy::prelude::*;

use crate::{
    boss::Kind,
    gamepad::{Icon, Pad, spawn_bars},
    hero::pose,
    lang::tr,
    level::{Levels, Theme},
    menu::AppState,
    physics::step,
    results::overshoot,
    shop::{Doll, OutfitArt, spawn_doll},
    sound::Sfx,
    ui::{BIG, LARGE, MEDIUM, UiArt, label},
};

/// Une image et ce qu'elle raconte.
struct Scene {
    /// Le fichier, dans assets/story/.
    image: &'static str,
    text: (&'static str, &'static str),
    /// Celui qui le dit, si ce n'est pas le conteur.
    voice: Option<Voice>,
    sound: Option<Sfx>,
}

/// Sa bulle le montre du bout de sa pointe.
#[derive(Clone, Copy)]
struct Voice {
    name: (&'static str, &'static str),
    color: Color,
    /// Le bout de la pointe, sur l'ecran.
    tip: Vec2,
    /// Le bord gauche de la bulle, et sa largeur.
    left: f32,
    width: f32,
}

const fn voice(name: (&'static str, &'static str), color: Color, tip: Vec2) -> Voice {
    Voice {
        name,
        color,
        tip,
        left: 0.0,
        width: 0.0,
    }
}

const fn kuro(tip: Vec2) -> Voice {
    voice(("Kuro", "Kuro"), Color::srgb(0.45, 0.22, 0.78), tip)
}

impl Voice {
    const fn over(self, left: f32, width: f32) -> Self {
        Self {
            left,
            width,
            ..self
        }
    }

    /// Il est a droite de sa bulle : la pointe part de ce cote.
    fn leans_right(&self) -> bool {
        self.tip.x > self.left + self.width / 2.0
    }
}

const fn said(scene: Scene, voice: Voice) -> Scene {
    Scene {
        voice: Some(voice),
        ..scene
    }
}

const fn scene(image: &'static str, french: &'static str, english: &'static str) -> Scene {
    Scene {
        image,
        text: (french, english),
        voice: None,
        sound: None,
    }
}

const fn loud(scene: Scene, sound: Sfx) -> Scene {
    Scene {
        sound: Some(sound),
        ..scene
    }
}

const INTRO: &[Scene] = &[
    scene(
        "flame",
        "Au cœur de la prairie brûle la Flamme bleue. C'est elle qui éclaire les 15 mondes.",
        "In the heart of the meadow burns the Blue Flame. It lights up all 15 worlds.",
    ),
    scene(
        "guard",
        "Kitsu veille sur elle. Son écharpe en garde la couleur.",
        "Kitsu watches over it. The scarf still holds its color.",
    ),
    scene(
        "night",
        "Mais une nuit, une ombre se glisse dans l'herbe… Kuro, son ami d'autrefois !",
        "But one night, a shadow creeps through the grass… Kuro, an old friend!",
    ),
    loud(
        scene(
            "theft",
            "Il vole la Flamme et s'enfuit. Des étincelles s'éparpillent dans tous les mondes.",
            "He steals the Flame and runs away. Sparks scatter across all the worlds.",
        ),
        Sfx::Dash,
    ),
    scene(
        "vow",
        "Sur l'autel, il ne reste qu'un peu de fumée. Kitsu serre son écharpe…",
        "Only a wisp of smoke is left on the altar. Kitsu tightens the scarf…",
    ),
    said(
        scene(
            "vow",
            "Cette Flamme, je vais la ramener !",
            "I'm bringing that Flame back home!",
        ),
        voice(
            ("Kitsu", "Kitsu"),
            Color::srgb(0.84, 0.36, 0.08),
            Vec2::new(884.0, 330.0),
        )
        .over(850.0, 390.0),
    ),
];

const BETRAYAL: &[Scene] = &[
    scene("kneel", "Kuro tombe à genoux.", "Kuro falls to his knees."),
    said(
        scene(
            "kneel",
            "Je voulais juste qu'on me choisisse, moi aussi…",
            "I just wanted to be chosen too…",
        ),
        kuro(Vec2::new(650.0, 326.0)).over(150.0, 510.0),
    ),
    said(
        scene(
            "captain",
            "Mais je n'ai plus la Flamme. Le capitaine Croc-Salé me l'a prise !",
            "But I no longer have the Flame. Captain Saltfang took it from me!",
        ),
        kuro(Vec2::new(890.0, 240.0)).over(700.0, 540.0),
    ),
    scene(
        "galleon",
        "Au loin, un galion s'éloigne, avec une lueur bleue à bord.",
        "Far away, a galleon sails off, with a blue glow on board.",
    ),
];

const ENDING: &[Scene] = &[
    loud(
        scene(
            "sinking",
            "Croc-Salé est battu, mais le galion coule ! Kitsu attrape la Flamme… et glisse.",
            "Saltfang is beaten, but the galleon is sinking! Kitsu grabs the Flame… and slips.",
        ),
        Sfx::Splash,
    ),
    scene(
        "paw",
        "Une patte noire le rattrape. C'est Kuro !",
        "A black paw catches the little fox. It's Kuro!",
    ),
    loud(
        scene(
            "home",
            "La Flamme retrouve sa place, et les 15 mondes s'illuminent.",
            "The Flame is back where it belongs, and the 15 worlds light up.",
        ),
        Sfx::Power,
    ),
    scene(
        "together",
        "Désormais, ils sont deux à veiller sur elle.",
        "From now on, there are two of them to watch over it.",
    ),
];

const KING: &[Scene] = &[
    loud(
        scene(
            "king",
            "Les 45 grosses pièces brillent ensemble… et le Roi des renards apparaît !",
            "The 45 big coins shine together… and the King of Foxes appears!",
        ),
        Sfx::Star,
    ),
    said(
        scene(
            "king",
            "Tu as réuni mon trésor. Ma tenue t'attend à la boutique !",
            "You have gathered my treasure. My outfit awaits you in the shop!",
        ),
        voice(
            ("Le Roi des renards", "The King of Foxes"),
            Color::srgb(0.70, 0.44, 0.04),
            Vec2::new(664.0, 262.0),
        )
        .over(110.0, 580.0),
    ),
];

const GUARDIAN: &[Scene] = &[
    scene(
        "trial",
        "Kuro s'incline en souriant.",
        "Kuro bows with a smile.",
    ),
    said(
        scene(
            "trial",
            "Ce n'était pas un combat. C'était ta dernière épreuve.",
            "That was no fight. It was your final trial.",
        ),
        kuro(Vec2::new(850.0, 236.0)).over(690.0, 540.0),
    ),
    loud(
        said(
            scene(
                "armor",
                "Ce temple garde l'armure des premiers gardiens. Elle attendait un cœur vaillant.",
                "This temple keeps the first guardians' armor. It was waiting for a brave heart.",
            ),
            kuro(Vec2::new(872.0, 240.0)).over(620.0, 630.0),
        ),
        Sfx::Star,
    ),
    loud(
        scene(
            "guardian",
            "Kitsu devient le gardien des étoiles ! Sa tenue dorée l'attend à la boutique.",
            "Kitsu becomes the Guardian of the Stars! The golden outfit awaits in the shop.",
        ),
        Sfx::Power,
    ),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Chapter {
    Intro,
    /// Kuro battu, on apprend qui a la Flamme.
    Betrayal,
    Ending,
    /// La fin secrete, avec les 45 grosses pieces.
    King,
    /// Le monde secret est fini.
    Guardian,
    Credits,
}

impl Chapter {
    fn scenes(self) -> &'static [Scene] {
        match self {
            Self::Intro => INTRO,
            Self::Betrayal => BETRAYAL,
            Self::Ending => ENDING,
            Self::King => KING,
            Self::Guardian => GUARDIAN,
            Self::Credits => &[],
        }
    }
}

/// Ce qu'il reste a raconter, et ou l'on va ensuite.
#[derive(Resource, Default)]
pub struct Story {
    chapters: VecDeque<Chapter>,
    page: usize,
    /// Temps passe sur cette page, ou dans le generique.
    clock: f32,
    then: AppState,
}

impl Story {
    pub fn tell(&mut self, chapters: impl IntoIterator<Item = Chapter>, then: AppState) {
        *self = Self {
            chapters: chapters.into_iter().collect(),
            then,
            ..default()
        };
    }

    pub fn is_waiting(&self) -> bool {
        !self.chapters.is_empty()
    }

    pub fn in_credits(&self) -> bool {
        self.chapters.front() == Some(&Chapter::Credits)
    }

    fn scene(&self) -> Option<&'static Scene> {
        self.chapters.front()?.scenes().get(self.page)
    }

    fn turn_page(&mut self) {
        self.page += 1;
        self.clock = 0.0;
        if self.scene().is_none() {
            self.skip();
        }
    }

    /// Passe au chapitre suivant.
    fn skip(&mut self) {
        self.chapters.pop_front();
        (self.page, self.clock) = (0, 0.0);
    }
}

/// Ce que l'on raconte apres un niveau. `last` : c'etait le dernier ; `king` :
/// c'est le moment de la fin secrete.
pub fn after_level(boss: Option<Kind>, last: bool, king: bool) -> Vec<Chapter> {
    let mut chapters = Vec::new();
    if last {
        chapters.push(Chapter::Ending);
    } else if boss == Some(Kind::Kuro) {
        chapters.push(Chapter::Betrayal);
    }
    if king {
        chapters.push(Chapter::King);
    }
    if last {
        chapters.push(Chapter::Credits);
    }
    chapters
}

pub struct StoryPlugin;

impl Plugin for StoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Story>()
            .add_systems(OnEnter(AppState::Story), spawn_stage)
            .add_systems(
                Update,
                (read_on, set_stage, animate_page, roll_credits)
                    .chain()
                    .run_if(in_state(AppState::Story)),
            );
    }
}

/// L'interface est dessinee pour cette taille (voir display.rs).
const SCREEN: Vec2 = Vec2::new(1280.0, 720.0);
/// Une image de l'histoire, et combien on l'agrandit. Elle depasse de l'ecran
/// des deux cotes et en haut, pour ceux qui sont plus larges ou plus hauts.
const PICTURE: Vec2 = Vec2::new(430.0, 240.0);
const PIXEL: f32 = 4.0;
const FRAMES: usize = 8;
const FPS: f32 = 8.0;
const FADE: f32 = 0.5;
/// Lettres ecrites par seconde.
const TYPING: f32 = 45.0;
/// La bulle arrive apres l'image, puis elle s'ecrit.
const BUBBLE: f32 = 0.35;
const POP: f32 = 0.25;
/// Le conteur : la largeur de sa bulle, et sa place au-dessus des touches.
const TELLER: f32 = 920.0;
const TELLER_BOTTOM: f32 = 70.0;
/// Les coins de bubble.png, et la taille de tail.png.
const CORNER: f32 = 32.0;
const TAIL: f32 = 64.0;
/// Pour ne pas sauter une page en validant la precedente trop vite.
const PATIENCE: f32 = 0.25;

const NIGHT: Color = Color::srgb(0.05, 0.04, 0.08);
const INK: Color = Color::srgb(0.14, 0.10, 0.16);
const CREAM: Color = Color::srgb(1.0, 0.96, 0.8);
const GOLD: Color = Color::srgb(1.0, 0.80, 0.16);

/// Le cadre ou tout se passe. `shown` : la page ou le generique affiche.
#[derive(Component, Default)]
struct Stage {
    shown: Option<(Chapter, usize)>,
}
/// L'image de la page. `new` : ce n'est pas deja celle d'avant.
#[derive(Component)]
struct Picture {
    new: bool,
}
#[derive(Component)]
struct Bubble;
/// Le texte deja ecrit ; la suite est la aussi, mais invisible : les lignes ne
/// bougent pas pendant qu'il s'ecrit.
#[derive(Component)]
struct Written;
#[derive(Component)]
struct Unwritten;

fn spawn_stage(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(AppState::Story),
        // Devant le niveau et son compteur, derriere le fondu.
        GlobalZIndex(5),
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(NIGHT),
        children![(
            Stage::default(),
            Node {
                width: Val::Px(SCREEN.x),
                height: Val::Px(SCREEN.y),
                flex_shrink: 0.0,
                overflow: Overflow::clip(),
                ..default()
            },
        )],
    ));
}

/// Quand tout le texte est ecrit.
fn written_at(scene: &Scene) -> f32 {
    let letters = tr(scene.text.0, scene.text.1).chars().count();
    BUBBLE + POP + letters as f32 / TYPING
}

/// Les lettres deja ecrites.
fn typed(clock: f32) -> usize {
    ((clock - BUBBLE - POP).max(0.0) * TYPING) as usize
}

/// Clavier, souris et manette : la suite, ou passer.
fn read_on(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pad: Res<Pad>,
    mut story: ResMut<Story>,
    mut next: ResMut<NextState<AppState>>,
) {
    let hurry = keys.any_pressed([KeyCode::Enter, KeyCode::Space])
        || mouse.pressed(MouseButton::Left)
        || pad.jump_held;
    let confirm = keys.any_just_pressed([KeyCode::Enter, KeyCode::Space])
        || mouse.just_pressed(MouseButton::Left)
        || pad.confirm;
    // Une touche gardee enfoncee accelere le generique.
    let pace = if story.in_credits() && hurry && story.clock > 1.0 {
        4.0
    } else {
        1.0
    };
    story.clock += step(&time) * pace;

    if keys.just_pressed(KeyCode::Escape) || pad.back || pad.pause {
        story.skip();
    } else if let Some(scene) = story.scene() {
        if confirm && story.clock > PATIENCE {
            let written = written_at(scene);
            if story.clock < written {
                story.clock = written;
            } else {
                story.turn_page();
            }
        }
    } else if story.clock > CREDITS_TIME + LAST_WORD {
        story.skip();
    }
    if !story.is_waiting() {
        next.set(story.then.clone());
    }
}

/// Installe la page suivante, ou le generique.
#[allow(clippy::too_many_arguments)]
fn set_stage(
    mut commands: Commands,
    story: Res<Story>,
    levels: Res<Levels>,
    assets: Res<AssetServer>,
    art: Res<UiArt>,
    outfits: Res<OutfitArt>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    stage: Single<(Entity, &mut Stage, &mut Node)>,
    pictures: Query<&ImageNode, With<Picture>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let (entity, mut stage, mut frame) = stage.into_inner();
    let wanted = story.chapters.front().map(|&chapter| (chapter, story.page));
    // Une fois tout raconte, la derniere image reste le temps de partir.
    if wanted.is_none() || stage.shown == wanted {
        return;
    }
    stage.shown = wanted;
    let mut screen = commands.entity(entity);
    screen.despawn_children();
    if let Some(scene) = story.scene() {
        if let Some(sound) = scene.sound {
            sfx.write(sound);
        }
        // Posee en bas de l'ecran, l'image le remplit en debordant.
        frame.align_self = AlignSelf::End;
        frame.overflow = Overflow::visible();
        let image = assets.load(format!("story/{}.png", scene.image));
        let new = pictures.iter().all(|before| before.image != image);
        let [paper, tail] = ["bubble", "tail"].map(|name| assets.load(format!("story/{name}.png")));
        screen.with_children(|screen| {
            add_picture(screen, image, new);
            add_bubble(screen, scene.voice, paper, tail);
            add_help(screen, &art, tr("Suite", "Next"));
        });
    } else {
        frame.align_self = AlignSelf::Center;
        frame.overflow = Overflow::clip();
        let kuro = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(KURO as u32),
            4,
            1,
            None,
            None,
        ));
        let worlds = levels.names().count();
        screen.with_children(|screen| {
            add_credits(screen, &assets, &art, &outfits, kuro, worlds);
        });
    }
}

fn add_picture(screen: &mut ChildSpawnerCommands, image: Handle<Image>, new: bool) {
    let size = PICTURE * PIXEL;
    screen.spawn((
        Picture { new },
        ImageNode::new(image).with_color(if new { Color::BLACK } else { Color::WHITE }),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px((SCREEN.x - size.x) / 2.0),
            top: Val::Px(SCREEN.y - size.y),
            width: Val::Px(size.x),
            height: Val::Px(size.y),
            ..default()
        },
    ));
}

/// Une bulle de papier : en bas pour le conteur, sinon au-dessus de celui qui
/// parle. Elle grandit vers le haut avec son texte.
fn add_bubble(
    screen: &mut ChildSpawnerCommands,
    voice: Option<Voice>,
    paper: Handle<Image>,
    tail: Handle<Image>,
) {
    let (left, width, bottom) = match voice {
        // La pointe cache le bord de la bulle.
        Some(voice) => (
            voice.left,
            voice.width,
            SCREEN.y - voice.tip.y + TAIL - 2.0 * PIXEL,
        ),
        None => ((SCREEN.x - TELLER) / 2.0, TELLER, TELLER_BOTTOM),
    };
    screen
        .spawn((
            Bubble,
            UiTransform::from_scale(Vec2::ZERO),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(left),
                width: Val::Px(width),
                bottom: Val::Px(bottom),
                ..default()
            },
        ))
        .with_children(|bubble| {
            // Le papier et le padding sont sur deux noeuds : sinon, l'image se
            // dessine a l'interieur du padding.
            bubble.spawn((
                ImageNode::new(paper).with_mode(NodeImageMode::Sliced(TextureSlicer {
                    border: BorderRect::all(CORNER),
                    max_corner_scale: 1.0,
                    ..default()
                })),
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
            ));
            bubble
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(2.0),
                    padding: UiRect::new(
                        Val::Px(30.0),
                        Val::Px(30.0),
                        Val::Px(18.0),
                        Val::Px(24.0),
                    ),
                    ..default()
                })
                .with_children(|page| {
                    if let Some(voice) = voice {
                        page.spawn(label(tr(voice.name.0, voice.name.1), MEDIUM, voice.color));
                    }
                    add_text(page);
                });
            if let Some(voice) = voice {
                let right = voice.leans_right();
                let mut tail = ImageNode::new(tail);
                tail.flip_x = right;
                let x = voice.tip.x - voice.left - if right { TAIL } else { 0.0 };
                bubble.spawn((
                    tail,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(x),
                        bottom: Val::Px(2.0 * PIXEL - TAIL),
                        width: Val::Px(TAIL),
                        height: Val::Px(TAIL),
                        ..default()
                    },
                ));
            }
        });
}

fn add_text(page: &mut ChildSpawnerCommands) {
    page.spawn((
        Written,
        label("", BIG, INK),
        TextLayout::justify(Justify::Center),
    ))
    .with_children(|text| {
        text.spawn((
            Unwritten,
            TextSpan::default(),
            TextFont {
                font_size: FontSize::Px(BIG),
                ..default()
            },
            TextColor(Color::NONE),
        ));
    });
}

fn add_help(screen: &mut ChildSpawnerCommands, art: &UiArt, next: &str) {
    let skip = tr("Passer", "Skip");
    let pad = vec![
        (vec![Icon::pad(GamepadButton::South)], next),
        (vec![Icon::pad(GamepadButton::East)], skip),
    ];
    let keys = vec![
        (vec![Icon::key(KeyCode::Enter)], next),
        (vec![Icon::key(KeyCode::Escape)], skip),
    ];
    spawn_bars(screen, art, pad, keys);
}

fn animate_page(
    time: Res<Time>,
    story: Res<Story>,
    picture: Option<Single<(&Picture, &mut ImageNode)>>,
    mut bubble: Query<&mut UiTransform, With<Bubble>>,
    images: Res<Assets<Image>>,
    written: Option<Single<&mut Text, With<Written>>>,
    unwritten: Option<Single<&mut TextSpan, With<Unwritten>>>,
) {
    let (Some(scene), Some(picture)) = (story.scene(), picture) else {
        return;
    };
    let (page, mut picture) = picture.into_inner();
    let light = if page.new {
        (story.clock / FADE).min(1.0)
    } else {
        1.0
    };
    for mut transform in &mut bubble {
        let part = (story.clock - BUBBLE) / POP;
        transform.scale = Vec2::splat(overshoot(part).max(0.0));
    }
    picture.color = Color::srgb(light, light, light);
    if let Some(image) = images.get(&picture.image) {
        let size = image.size_f32() / Vec2::new(1.0, FRAMES as f32);
        let frame = (time.elapsed_secs() * FPS) as usize % FRAMES;
        let corner = Vec2::Y * size.y * frame as f32;
        picture.rect = Some(Rect::from_corners(corner, corner + size));
    }
    let (Some(mut written), Some(mut unwritten)) = (written, unwritten) else {
        return;
    };
    let text = tr(scene.text.0, scene.text.1);
    let count = typed(story.clock);
    let cut = text
        .char_indices()
        .nth(count)
        .map_or(text.len(), |(i, _)| i);
    written.set_if_neq(Text(text[..cut].into()));
    if unwritten.0 != text[cut..] {
        unwritten.0 = text[cut..].into();
    }
}

// --- Le generique : Kitsu et Kuro traversent les mondes cote a cote. ---

/// Les images du jeu, agrandies.
const ZOOM: f32 = 3.0;
const TILE: f32 = 16.0 * ZOOM;
/// Une ligne de grounds.png : le dessus du sol, qui depasse de BACK derriere les
/// pieds, puis deux cases.
const GROUND: Vec2 = Vec2::new(448.0, BACK + 32.0);
const BACK: f32 = 10.0;
/// Taille de Kuro dans kuro.png.
const KURO: f32 = 48.0;
/// Du premier nom au mot de la fin, puis le temps de le lire.
const CREDITS_TIME: f32 = 56.0;
const LAST_WORD: f32 = 6.0;
const WALK_SPEED: f32 = 150.0;
/// Le fondu entre deux mondes.
const BLINK: f32 = 0.35;
/// La ou les noms defilent : au-dessus des deux renards.
const NAMES: Vec2 = Vec2::new(640.0, 440.0);

/// (ciel, au loin, tout pres) des deux premiers mondes ; les autres portent
/// tous le nom de leur dimension.
const FIRST_WORLDS: [[&str; 4]; 2] = [
    ["sky", "mountains", "hills", "forest"],
    ["cave_wall", "cave_far", "cave_mid", "cave_near"],
];
const WORLDS: usize = FIRST_WORLDS.len() + Theme::DIMENSIONS.len();

/// Les decors, charges d'avance.
#[derive(Component)]
struct Scenery(Vec<[Handle<Image>; 4]>);

#[derive(Component, Clone, Copy)]
enum Layer {
    /// Ciel, au loin ou tout pres (0, 1 ou 2), et sa copie.
    Landscape(usize, usize),
    Ground,
    Veil,
}

#[derive(Component)]
struct Names {
    /// Distance a parcourir pour que le mot de la fin soit au milieu.
    travel: f32,
}
#[derive(Component)]
struct Walker;

/// Les lignes : (texte, taille, couleur, hauteur de la ligne).
fn credits(worlds: usize) -> Vec<(String, f32, Color, f32)> {
    let mut lines = vec![
        ("KITSU".into(), LARGE, GOLD, 60.0),
        (
            tr(
                format!("et les {worlds} mondes"),
                format!("and the {worlds} Worlds"),
            ),
            BIG,
            CREAM,
            110.0,
        ),
    ];
    let mut part = |title: &str, names: &[&str]| {
        lines.push((title.into(), MEDIUM, GOLD, 44.0));
        for (i, name) in names.iter().enumerate() {
            let last = i + 1 == names.len();
            lines.push((
                (*name).into(),
                BIG,
                Color::WHITE,
                if last { 104.0 } else { 46.0 },
            ));
        }
    };
    part(tr("Créé par", "Created by"), &["Quentin Fouilleul"]);
    part(
        tr("Avec", "Starring"),
        &["Kitsu", tr("Kuro, le renard noir", "Kuro, the Black Fox")],
    );
    part(
        tr("Et dans le rôle des méchants", "And the villains"),
        &[
            tr("Le Roi Scarabée", "The Scarab King"),
            tr("La Reine des abeilles", "The Queen Bee"),
            tr("Le Géant de gelée", "The Jelly Giant"),
            tr("Tentaclor, le calmar géant", "Tentaclor, the Giant Squid"),
            tr("Le capitaine Croc-Salé", "Captain Saltfang"),
        ],
    );
    part(tr("Fait avec", "Made with"), &["Rust", "Bevy"]);
    part(tr("Police de caractères", "Font"), &["Jersey 10"]);
    lines.push((
        tr("Merci d'avoir joué !", "Thank you for playing!").into(),
        BIG,
        CREAM,
        70.0,
    ));
    lines.push((tr("Fin", "The End").into(), LARGE, GOLD, 60.0));
    lines
}

fn add_credits(
    screen: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    art: &UiArt,
    outfits: &OutfitArt,
    kuro: Handle<TextureAtlasLayout>,
    worlds: usize,
) {
    let load = |name: String| assets.load(format!("background/{name}.png"));
    let dimensions = Theme::DIMENSIONS
        .iter()
        .map(|(_, name)| ["sky", "far", "mid", "near"].map(|part| load(format!("{name}_{part}"))));
    let scenery: Vec<_> = FIRST_WORLDS
        .iter()
        .map(|names| names.map(|name| load(name.into())))
        .chain(dimensions)
        .collect();
    let layer = |layer: Layer, image: Handle<Image>, size: Vec2| {
        (
            layer,
            // Le ciel ne fait qu'un pixel de large.
            ImageNode::new(image).with_mode(NodeImageMode::Stretch),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                ..default()
            },
        )
    };
    let wide = Vec2::new(512.0, 240.0) * ZOOM;
    screen.spawn(layer(Layer::Landscape(0, 0), scenery[0][0].clone(), SCREEN));
    for depth in 1..scenery[0].len() {
        for copy in [0, 1] {
            let image = scenery[0][depth].clone();
            screen.spawn(layer(Layer::Landscape(depth, copy), image, wide));
        }
    }
    let mut ground = layer(
        Layer::Ground,
        assets.load("story/grounds.png"),
        GROUND * ZOOM,
    );
    ground.2.top = Val::Px(SCREEN.y - 2.0 * TILE - BACK * ZOOM);
    screen.spawn(ground);
    screen.spawn(Scenery(scenery));

    let feet = SCREEN.y - 2.0 * TILE;
    let place = |x: f32, y: f32| Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x),
        top: Val::Px(y),
        ..default()
    };
    screen
        .spawn((Walker, Doll::default(), place(SCREEN.x / 2.0 - 90.0, feet)))
        .with_children(|hero| spawn_doll(hero, outfits, ZOOM));
    let size = KURO * ZOOM;
    screen.spawn((
        Walker,
        ImageNode::from_atlas_image(assets.load("story/kuro.png"), kuro.into()),
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            // Le contour de ses pattes mord sur l'herbe.
            ..place(SCREEN.x / 2.0, feet - size + ZOOM)
        },
    ));
    screen.spawn((
        Layer::Veil,
        Node {
            width: Val::Px(SCREEN.x),
            height: Val::Px(SCREEN.y),
            ..place(0.0, 0.0)
        },
        BackgroundColor(Color::NONE),
    ));

    let lines = credits(worlds);
    let last = lines.iter().rev().take(2).map(|line| line.3).sum::<f32>();
    let total = lines.iter().map(|line| line.3).sum::<f32>();
    let names = Names {
        travel: NAMES.y + total - last / 2.0 - NAMES.y / 2.0,
    };
    screen
        .spawn((
            Node {
                width: Val::Px(NAMES.x),
                height: Val::Px(NAMES.y),
                overflow: Overflow::clip(),
                ..place((SCREEN.x - NAMES.x) / 2.0, 0.0)
            },
            BackgroundColor(Color::srgba(0.05, 0.04, 0.08, 0.6)),
        ))
        .with_children(|window| {
            window
                .spawn((
                    names,
                    Node {
                        width: Val::Px(NAMES.x),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..place(0.0, NAMES.y)
                    },
                ))
                .with_children(|column| {
                    for (text, size, color, height) in lines {
                        column.spawn((
                            Node {
                                height: Val::Px(height),
                                flex_shrink: 0.0,
                                ..default()
                            },
                            children![label(&text, size, color)],
                        ));
                    }
                });
        });
    add_help(screen, art, tr("Plus vite", "Faster"));
}

/// Le monde a l'ecran a cet instant du generique, et son voile (0 a 1).
fn world_at(clock: f32) -> (usize, f32) {
    let each = CREDITS_TIME / WORLDS as f32;
    let world = ((clock / each) as usize).min(WORLDS - 1);
    let since = clock - world as f32 * each;
    let mut veil = 1.0 - since / BLINK;
    if world + 1 < WORLDS {
        veil = veil.max(1.0 - (each - since) / BLINK);
    }
    (world, veil.clamp(0.0, 1.0))
}

#[allow(clippy::type_complexity)]
fn roll_credits(
    story: Res<Story>,
    scenery: Option<Single<&Scenery>>,
    mut layers: Query<(
        &Layer,
        Option<&mut ImageNode>,
        &mut UiTransform,
        Option<&mut BackgroundColor>,
    )>,
    names: Option<Single<(&Names, &mut UiTransform), Without<Layer>>>,
    mut walkers: Query<(Option<&mut Doll>, Option<&mut ImageNode>), (With<Walker>, Without<Layer>)>,
) {
    let (Some(scenery), Some(names)) = (scenery, names) else {
        return;
    };
    let clock = story.clock;
    let (world, veil) = world_at(clock);
    let walked = clock * WALK_SPEED;
    // Des pixels entiers, a la taille de ceux du decor.
    let snap = |x: f32| (x / ZOOM).round() * ZOOM;
    for (layer, image, mut transform, paint) in &mut layers {
        match *layer {
            Layer::Landscape(depth, copy) => {
                let Some(mut image) = image else { continue };
                let wanted = &scenery.0[world][depth];
                if image.image != *wanted {
                    image.image = wanted.clone();
                }
                let width = 512.0 * ZOOM;
                let x = match depth {
                    0 => 0.0,
                    1 => -(walked * 0.2).rem_euclid(width),
                    2 => -(walked * 0.33).rem_euclid(width),
                    _ => -(walked * 0.48).rem_euclid(width),
                };
                transform.translation = Val2::px(snap(x) + copy as f32 * width, 0.0);
            }
            Layer::Ground => {
                let Some(mut image) = image else { continue };
                let top = Vec2::Y * GROUND.y * world as f32;
                image.rect = Some(Rect::from_corners(top, top + GROUND));
                transform.translation = Val2::px(snap(-walked.rem_euclid(TILE)), 0.0);
            }
            Layer::Veil => {
                if let Some(mut paint) = paint {
                    paint.0 = NIGHT.with_alpha(veil);
                }
            }
        }
    }
    let (names, mut transform) = names.into_inner();
    let done = (clock / CREDITS_TIME).min(1.0);
    transform.translation = Val2::px(0.0, -(names.travel * done).round());
    for (doll, image) in &mut walkers {
        if let Some(mut doll) = doll {
            doll.image = pose::RUN + (clock * 14.0) as usize % pose::RUN_FRAMES;
        }
        if let Some(atlas) = image.and_then(|image| image.into_inner().texture_atlas.as_mut()) {
            atlas.index = (clock * 7.0) as usize % 4;
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::asset::io::file::FileAssetReader;

    use super::*;

    const ALL: [Chapter; 5] = [
        Chapter::Intro,
        Chapter::Betrayal,
        Chapter::Ending,
        Chapter::King,
        Chapter::Guardian,
    ];

    /// Une image qui manque : relancer generate_story.py.
    #[test]
    fn every_scene_has_its_picture() {
        let folder = FileAssetReader::get_base_path().join("assets");
        let size = |name: &str| {
            let bytes = std::fs::read(folder.join(format!("story/{name}.png"))).expect(name);
            let read = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
            (read(16), read(20))
        };
        for scene in ALL.into_iter().flat_map(Chapter::scenes) {
            let sheet = (PICTURE.x as u32, PICTURE.y as u32 * FRAMES as u32);
            assert_eq!(size(scene.image), sheet, "{}", scene.image);
        }
        assert_eq!(size("tail"), (TAIL as u32, TAIL as u32));
        assert!(size("bubble").0 as f32 > 2.0 * CORNER);
        assert_eq!(
            size("grounds"),
            (GROUND.x as u32, GROUND.y as u32 * WORLDS as u32)
        );
        assert_eq!(size("kuro"), (4 * KURO as u32, KURO as u32));
        for name in FIRST_WORLDS.iter().flatten() {
            assert!(folder.join(format!("background/{name}.png")).exists());
        }
    }

    /// La pointe part bien de la bulle, et tout tient dans l'ecran.
    #[test]
    fn bubbles_stay_on_the_screen() {
        for voice in ALL
            .into_iter()
            .flat_map(Chapter::scenes)
            .filter_map(|scene| scene.voice)
        {
            let right = voice.left + voice.width;
            assert!(voice.left >= 0.0 && right <= SCREEN.x);
            let start = voice.tip.x - if voice.leans_right() { TAIL } else { 0.0 };
            assert!(start >= voice.left + 16.0 && start + TAIL <= right - 8.0);
        }
    }

    #[test]
    fn letters_wait_for_the_bubble() {
        assert_eq!(typed(0.0), 0);
        assert_eq!(typed(BUBBLE + POP), 0);
        for scene in INTRO {
            let text = tr(scene.text.0, scene.text.1);
            assert!(typed(written_at(scene) + 0.01) >= text.chars().count());
        }
    }

    #[test]
    fn the_right_chapters_follow_each_level() {
        use Chapter::*;
        assert_eq!(after_level(None, false, false), []);
        assert_eq!(after_level(Some(Kind::Jelly), false, false), []);
        assert_eq!(after_level(Some(Kind::Kuro), false, false), [Betrayal]);
        assert_eq!(after_level(None, false, true), [King]);
        let last = Some(Kind::Captain);
        assert_eq!(after_level(last, true, false), [Ending, Credits]);
        assert_eq!(after_level(last, true, true), [Ending, King, Credits]);
    }

    #[test]
    fn pages_turn_until_the_end() {
        let mut story = Story::default();
        assert!(!story.is_waiting());
        story.tell([Chapter::Ending, Chapter::Credits], AppState::Won);
        for _ in ENDING {
            assert!(story.scene().is_some() && !story.in_credits());
            story.turn_page();
        }
        assert!(story.in_credits() && story.clock == 0.0);
        story.skip();
        assert!(!story.is_waiting() && story.then == AppState::Won);
    }

    #[test]
    fn the_credits_visit_every_world() {
        let mut seen = Vec::new();
        for tenth in 0..((CREDITS_TIME + LAST_WORD) * 10.0) as usize {
            let (world, veil) = world_at(tenth as f32 / 10.0);
            if seen.last() != Some(&world) {
                assert!(veil > 0.5, "le monde {world} arrive sans fondu");
                seen.push(world);
            }
        }
        assert_eq!(seen, (0..WORLDS).collect::<Vec<_>>());
    }
}
