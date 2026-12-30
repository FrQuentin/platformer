//! La taniere de Kuro : au bout d'un niveau cache, un mur qui a l'air plein, et
//! une petite salle derriere. Rien dans le jeu n'en parle. Des coups de griffe,
//! et parfois une etincelle violette, sont les seuls indices. Ses images
//! viennent de generate_den.py.

use bevy::prelude::*;

use crate::{
    art::{Art, ground},
    bits::{Bit, Toss, throw},
    lang::tr,
    level::{DEPTH, HEIGHT, Level, LevelEntity, LevelFile, center, ground_sprite},
    menu::{AppState, is_visiting},
    physics::{TILE, step},
    player::Player,
    second::Second,
    sound::Sfx,
    times::BestTimes,
    ui::{BIG, MEDIUM, label},
};

/// La hauteur du passage dans le faux mur, en cases. Le loup y passe aussi.
const OPENING: std::ops::Range<i32> = 2..5;
/// Devant tout ce qui bouge.
const FRONT: f32 = 3.9;
/// Le mur s'efface quand il y a deja le museau.
const TOUCH: f32 = 10.0;
const FADE: f32 = 0.35;

/// La place de chaque chose, en cases depuis le faux mur.
const MURAL: f32 = 8.0;
const SCARF: f32 = 13.2;
const TABLET: f32 = 15.0;
const CANDLES: [f32; 3] = [3.6, 12.2, 17.2];
/// Il lit la pierre d'aussi loin.
const READING: f32 = 1.8 * TILE;

/// Une etincelle s'echappe des griffes, pour qui passe tout pres.
const SPARK_EVERY: f32 = 2.6;
const SPARK_REACH: f32 = 7.0 * TILE;

/// Lettres gravees par seconde.
const CARVING: f32 = 34.0;
/// Le dernier niveau : apres lui, Kuro n'est plus un ennemi.
const LAST: usize = 15;

/// Ce qui cache la salle : il s'efface quand on y entre.
#[derive(Component)]
pub struct Veneer;

#[derive(Component)]
pub struct Candle(f32);

/// Le message, sur l'ecran.
#[derive(Component)]
struct Slab;
#[derive(Component)]
struct Carved;
/// La suite, invisible : les lignes ne bougent pas pendant qu'il s'ecrit.
#[derive(Component)]
struct Uncarved;
/// Ajoute bien plus tard, d'une autre main... ou de la meme.
#[derive(Component)]
struct Postscript;

impl LevelFile {
    /// Mure la taniere : une copie de ce niveau ne la trahit pas.
    pub fn seal_den(&mut self) {
        let Some(den) = self.den.take() else {
            return;
        };
        for line in self.tiles.iter_mut().chain(&mut self.under) {
            line.truncate(den);
            line.push('#');
        }
    }
}

impl Level {
    /// Est-ce dans la taniere, ou deja dans son mur ?
    pub fn in_den(&self, x: f32) -> bool {
        self.den.is_some_and(|den| x > den - TOUCH)
    }
}

fn message() -> &'static str {
    tr(
        "Tu regardes les murs, toi aussi.\n\
         Nous étions deux devant la Flamme.\n\
         Elle n'en a choisi qu'un.\n\
         Je ne veux pas l'éteindre.\n\
         Je veux juste qu'elle me voie.",
        "You look at the walls too.\n\
         There were two of us before the Flame.\n\
         It chose only one.\n\
         I don't want to put it out.\n\
         I just want it to see me.",
    )
}

fn postscript() -> &'static str {
    tr(
        "Plus bas, gravé hier : « Tu savais, et tu es venu quand même. Merci. »",
        "Lower down, carved yesterday: \"You knew, and you came anyway. Thank you.\"",
    )
}

pub fn spawn_den(commands: &mut Commands, art: &Art, assets: &AssetServer, file: &LevelFile) {
    let Some(den) = file.den.map(|den| den as i32) else {
        return;
    };
    let picture = |name: &str, size: Vec2| Sprite {
        custom_size: Some(size * 2.0),
        ..Sprite::from_image(assets.load(format!("den/{name}.png")))
    };
    for x in den..file.width() {
        for y in -DEPTH..HEIGHT as i32 {
            let cell = IVec2::new(x, y);
            if file.at(cell) != '#' {
                let place = Transform::from_translation(center(cell).extend(-1.6));
                commands.spawn((LevelEntity, picture("back", Vec2::splat(16.0)), place));
            }
            // Seul le premier mur se voit de dehors.
            let edge = if x == den && y >= OPENING.start {
                ground::LEFT
            } else {
                0
            };
            commands.spawn((
                LevelEntity,
                Veneer,
                ground_sprite(art, file.theme, cell, edge),
                Transform::from_translation(center(cell).extend(FRONT)),
            ));
        }
    }
    let floor = OPENING.start as f32 * TILE;
    let at = |column: f32, up: f32, z: f32| {
        Transform::from_xyz((den as f32 + column) * TILE, floor + up, z)
    };
    commands.spawn((
        LevelEntity,
        Veneer,
        picture("claws", Vec2::new(16.0, 32.0)),
        at(0.55, 1.45 * TILE, FRONT + 0.05),
    ));
    for (name, size, column, up) in [
        ("mural", Vec2::new(120.0, 54.0), MURAL, 76.0),
        ("scarf", Vec2::new(16.0, 24.0), SCARF, 84.0),
        ("tablet", Vec2::new(26.0, 30.0), TABLET, 30.0),
    ] {
        commands.spawn((LevelEntity, picture(name, size), at(column, up, -1.0)));
    }
    for column in CANDLES {
        let size = Vec2::new(24.0, 32.0);
        let candle = Sprite {
            rect: Some(Rect::from_corners(Vec2::ZERO, size)),
            ..picture("candle", size)
        };
        commands.spawn((LevelEntity, Candle(column), candle, at(column, 31.0, -0.9)));
    }
}

pub struct DenPlugin;

impl Plugin for DenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_slab)
            .add_systems(
                Update,
                (uncover, flicker, spark, read_slab)
                    .run_if(in_state(AppState::Playing).or_else(is_visiting)),
            )
            .add_systems(OnExit(AppState::Playing), hide_slab);
        #[cfg(feature = "steam")]
        app.add_systems(OnExit(AppState::Visiting), hide_slab);
    }
}

/// Le mur s'efface quand il entre, et se referme derriere lui.
fn uncover(
    time: Res<Time>,
    level: Res<Level>,
    hero: Single<&Transform, (With<Player>, Without<Second>)>,
    mut seen: Local<f32>,
    mut inside: Local<bool>,
    mut veneers: Query<&mut Sprite, With<Veneer>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let enters = level.in_den(hero.translation.x);
    if enters && !*inside {
        sfx.write(Sfx::Door);
    }
    *inside = enters;
    let change = step(&time) / FADE;
    *seen = (*seen + if enters { change } else { -change }).clamp(0.0, 1.0);
    let alpha = 1.0 - *seen;
    for mut sprite in &mut veneers {
        if sprite.color.alpha() != alpha {
            sprite.color.set_alpha(alpha);
        }
    }
}

fn flicker(time: Res<Time>, mut candles: Query<(&Candle, &mut Sprite)>) {
    for (&Candle(seed), mut sprite) in &mut candles {
        let frame = (time.elapsed_secs() * 7.0 + seed) as usize % 4;
        let corner = Vec2::X * 24.0 * frame as f32;
        let rect = Some(Rect::from_corners(corner, corner + Vec2::new(24.0, 32.0)));
        if sprite.rect != rect {
            sprite.rect = rect;
        }
    }
}

fn spark(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    hero: Single<&Transform, (With<Player>, Without<Second>)>,
    mut clock: Local<f32>,
) {
    let Some(den) = level.den else {
        return;
    };
    let gap = den - hero.translation.x;
    if !(TOUCH..SPARK_REACH).contains(&gap) {
        return;
    }
    *clock += step(&time);
    if *clock > SPARK_EVERY {
        *clock = 0.0;
        let toss = Toss {
            velocity: Vec2::new(-14.0, 26.0),
            gravity: -20.0,
            life: 0.7,
        };
        let place = Vec2::new(den - 3.0, (OPENING.start as f32 + 1.4) * TILE);
        let violet = Color::srgb_u8(176, 96, 250);
        throw(&mut commands, place, Bit::Flame, violet, toss);
    }
}

fn spawn_slab(mut commands: Commands, assets: Res<AssetServer>) {
    let stone = ImageNode::new(assets.load("den/slab.png")).with_mode(NodeImageMode::Sliced(
        TextureSlicer {
            border: BorderRect::all(24.0),
            max_corner_scale: 1.0,
            ..default()
        },
    ));
    let line = Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        top: Val::Percent(12.0),
        justify_content: JustifyContent::Center,
        ..default()
    };
    commands
        .spawn((Slab, line, Pickable::IGNORE))
        .with_children(|line| {
            // L'image et le padding sont sur deux noeuds.
            line.spawn((stone, Node::default())).with_children(|slab| {
                slab.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(12.0),
                    padding: UiRect::axes(Val::Px(48.0), Val::Px(30.0)),
                    ..default()
                })
                .with_children(|page| {
                    let lilac = Color::srgb(0.86, 0.74, 1.0);
                    page.spawn((
                        Carved,
                        label("", BIG, lilac),
                        TextLayout::justify(Justify::Center),
                    ))
                    .with_child((
                        Uncarved,
                        TextSpan::default(),
                        TextFont {
                            font_size: FontSize::Px(BIG),
                            ..default()
                        },
                        TextColor(Color::NONE),
                    ));
                    page.spawn((
                        ImageNode::new(assets.load("den/paw.png")),
                        Node {
                            width: Val::Px(36.0),
                            height: Val::Px(36.0),
                            ..default()
                        },
                    ));
                    let gold = Color::srgb(1.0, 0.82, 0.45);
                    page.spawn((Postscript, label("", MEDIUM, gold)));
                });
            });
        });
}

fn hide_slab(mut slab: Single<&mut Node, With<Slab>>) {
    slab.display = Display::None;
}

/// Il s'approche de la pierre : les mots apparaissent un a un.
#[allow(clippy::type_complexity)]
fn read_slab(
    time: Res<Time>,
    level: Res<Level>,
    best: Res<BestTimes>,
    hero: Single<&Transform, (With<Player>, Without<Second>)>,
    mut clock: Local<f32>,
    mut slab: Single<&mut Node, (With<Slab>, Without<Postscript>)>,
    mut carved: Single<&mut Text, (With<Carved>, Without<Postscript>)>,
    mut uncarved: Single<&mut TextSpan, With<Uncarved>>,
    postscript_line: Single<(&mut Text, &mut Node), With<Postscript>>,
) {
    let stone = level.den.map(|den| den + TABLET * TILE);
    let reads = stone.is_some_and(|x| (x - hero.translation.x).abs() < READING);
    let display = if reads { Display::Flex } else { Display::None };
    if slab.display != display {
        slab.display = display;
        *clock = 0.0;
    }
    if !reads {
        return;
    }
    *clock += time.delta_secs();
    let text = message();
    let (done, rest) = cut(text, (*clock * CARVING) as usize);
    carved.set_if_neq(Text(done.into()));
    if uncarved.0 != rest {
        uncarved.0 = rest.into();
    }
    let (mut line, mut node) = postscript_line.into_inner();
    let late = best.is_finished(LAST);
    node.display = if late { Display::Flex } else { Display::None };
    let after = *clock - text.chars().count() as f32 / CARVING - 0.6;
    let shown = if after > 0.0 { postscript() } else { "" };
    line.set_if_neq(Text(shown.into()));
}

/// Les premieres lettres, et les autres.
fn cut(text: &str, count: usize) -> (&str, &str) {
    let at = text
        .char_indices()
        .nth(count)
        .map_or(text.len(), |(i, _)| i);
    text.split_at(at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{level::Levels, physics::is_stuck, player::PLAYER_SIZE, wolf};

    /// L'epaisseur du faux mur, en cases.
    const THICK: i32 = 2;

    fn dens() -> Vec<(usize, LevelFile)> {
        let levels = Levels::load();
        let numbers: Vec<_> = levels.all().map(|(number, _)| number).collect();
        let files = numbers
            .into_iter()
            .map(|n| (n, levels.get(n).unwrap().clone()));
        files.filter(|(_, file)| file.den.is_some()).collect()
    }

    /// Il y en a une, on y entre debout, en renard ou en loup, et rien n'y
    /// manque a celui qui ne la trouve pas.
    #[test]
    fn the_den_is_open_and_owes_nothing() {
        let dens = dens();
        assert_eq!(dens.len(), 1);
        for (number, file) in dens {
            let den = file.den.unwrap() as i32;
            let level = Level::new(&file);
            assert!(level.hidden_at(den as f32 * TILE).is_some(), "{number}");
            let high = OPENING.len() as f32 * TILE;
            assert!(high > wolf::SIZE.y as f32 - 4.0 && high > PLAYER_SIZE.y);
            for x in den..file.width() {
                for y in 0..HEIGHT as i32 {
                    let symbol = file.at(IVec2::new(x, y));
                    assert!(!"o$?&U".contains(symbol), "{number} : {x} {y} {symbol}");
                }
            }
            // Du tuyau de sortie jusqu'a la pierre.
            let floor = OPENING.start as f32 * TILE + PLAYER_SIZE.y / 2.0 + 1.0;
            let mut x = (den as f32 - 1.0) * TILE;
            while x < (den as f32 + TABLET + 2.0) * TILE {
                assert!(!is_stuck(Vec2::new(x, floor), PLAYER_SIZE, &level), "{x}");
                x += 4.0;
            }
            for y in OPENING.end..HEIGHT as i32 {
                for x in den..den + THICK {
                    assert_eq!(file.at(IVec2::new(x, y)), '#');
                }
            }
        }
    }

    /// Une copie du niveau est murée, et reste un niveau valable.
    #[test]
    fn a_copy_does_not_betray_it() {
        for (_, mut file) in dens() {
            let den = file.den.unwrap() as i32;
            file.seal_den();
            assert!(file.den.is_none());
            assert_eq!(file.width(), den + 1);
            assert!((0..HEIGHT as i32).all(|y| file.at(IVec2::new(den, y)) == '#'));
            file.check().unwrap();
        }
    }

    #[test]
    fn the_message_is_carved_letter_by_letter() {
        assert_eq!(cut("été", 0), ("", "été"));
        assert_eq!(cut("été", 1), ("é", "té"));
        assert_eq!(cut("été", 9), ("été", ""));
        assert!(Levels::load().is_last(LAST));
    }
}
