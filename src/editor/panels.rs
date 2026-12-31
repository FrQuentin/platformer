//! Les blocs, ranges par famille a gauche ; et ce qui ne s'ouvre qu'a la
//! demande : le menu "Plus" et la liste des touches.

use super::*;

/// Un panneau, ouvert par-dessus le niveau.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Panel {
    More,
    Keys,
}

/// Ou est un bouton. La manette ne passe pas de l'un a l'autre.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Zone {
    /// La barre du haut et celle du bas.
    #[default]
    Bars,
    /// Les blocs, a gauche.
    Side,
    /// Les outils, en rond autour du stick.
    Wheel,
    Sheet,
    Panel(Panel),
}

impl Order {
    pub fn zone(self) -> Zone {
        match self {
            Self::Pick(ERASER) => Zone::Bars,
            Self::Tab(_) | Self::Pick(_) => Zone::Side,
            Self::Begin | Self::Judge | Self::Keys => Zone::Panel(Panel::More),
            Self::Shut => Zone::Panel(Panel::Keys),
            order if order.is_in_sheet() => Zone::Sheet,
            _ => Zone::Bars,
        }
    }
}

impl Desk {
    /// Ou l'on peut choisir un bouton.
    pub fn zone(&self) -> Zone {
        match self.panel {
            _ if self.name.is_some() => Zone::Sheet,
            Some(panel) => Zone::Panel(panel),
            None => Zone::Bars,
        }
    }
}

/// Une case de bloc : deux par ligne, et six lignes au plus.
const TILE_SIZE: Vec2 = Vec2::new(94.0, 86.0);
const TILE_GAP: f32 = 5.0;
#[cfg(test)]
const MOST: usize = 12;
/// La colonne des familles.
const FAMILY: Vec2 = Vec2::new(82.0, 40.0);

#[derive(Component)]
pub struct Root(Panel);
/// Tout le panneau de gauche.
#[derive(Component)]
pub struct Side;
/// Les blocs de la famille ouverte : la famille, le monde, la zone sombre, l'eau,
/// le niveau cache.
#[derive(Component)]
pub struct Palette(Option<(usize, Theme, bool, bool, bool)>);

/// Le nom sous une case : sans l'explication, qui se lit dans la bulle.
fn short_name(name: &str) -> String {
    let name = name.split(" (").next().unwrap_or(name);
    let name = match name.split_once(':') {
        Some((family, rest)) => {
            let family = family.trim();
            // Ici, c'est la suite qui compte.
            let told = ["Boss", "Bloc surprise", "Lucky block"].contains(&family);
            if told { rest.trim() } else { family }
        }
        None => name,
    };
    // "Porte 1, l'autre bout" reste entier : il y en a deux.
    let twins = ["Portail", "Portal", "Porte", "Door"];
    let name = if twins.iter().any(|twin| name.starts_with(twin)) {
        name
    } else {
        name.split(',').next().unwrap_or(name)
    };
    let end = [
        " et son arène",
        " and its arena",
        " and her arena",
        " and the arena",
    ];
    let name = end
        .iter()
        .fold(name, |name, end| name.trim_end_matches(end));
    let mut letters = name.trim().chars();
    let first = letters
        .next()
        .map(|letter| letter.to_uppercase().to_string());
    first.unwrap_or_default() + letters.as_str()
}

/// Ouvre ou ferme le panneau demande.
pub fn show_panel(
    mut commands: Commands,
    ui: Res<UiArt>,
    (desk, hand): (Res<Desk>, Res<Hand>),
    roots: Query<(Entity, &Root)>,
) {
    // Les reglages passent devant.
    let wanted = desk.panel.filter(|_| desk.name.is_none());
    let mut found = false;
    for (entity, root) in &roots {
        if Some(root.0) == wanted {
            found = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    let Some(panel) = wanted.filter(|_| !found) else {
        return;
    };
    // A la manette, tout ce que font les barres est dans le menu.
    let corner = panel == Panel::More && !hand.active;
    let shade = if corner { 0.0 } else { 0.45 };
    let (across, down) = match panel {
        Panel::More if corner => (JustifyContent::End, AlignItems::Start),
        _ => (JustifyContent::Center, AlignItems::Center),
    };
    commands
        .spawn((
            DespawnOnExit(AppState::Editor),
            Root(panel),
            GlobalZIndex(2),
            BackgroundColor(Color::srgba(0.05, 0.03, 0.09, shade)),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: across,
                align_items: down,
                padding: UiRect {
                    top: Val::Px(TOP_BAR + 6.0),
                    bottom: Val::Px(BOTTOM_BAR + 10.0),
                    ..UiRect::horizontal(Val::Px(12.0))
                },
                ..default()
            },
        ))
        // Un clic a cote le referme.
        .observe(send(Order::Shut))
        .with_children(|screen| {
            screen
                .spawn((
                    framed(ui.panel.clone()).with_visual_box(VisualBox::PaddingBox),
                    Node {
                        padding: UiRect::all(Val::Px(18.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(10.0),
                        ..default()
                    },
                ))
                // Sauf sur le panneau lui-meme.
                .observe(|mut click: On<PointerClick>| click.propagate(false))
                .with_children(|sheet| match panel {
                    Panel::More => fill_more(sheet, &ui, hand.active, desk.inside),
                    Panel::Keys => fill_keys(sheet, &ui),
                });
        });
}

/// Le panneau de gauche : les familles, puis les blocs de celle qui est ouverte.
pub fn spawn_side(commands: &mut Commands, ui: &UiArt) {
    let side = (
        DespawnOnExit(AppState::Editor),
        Side,
        GlobalZIndex(1),
        BackgroundColor(BAR),
        BorderColor::all(super::EDGE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(TOP_BAR),
            bottom: Val::Px(BOTTOM_BAR),
            width: Val::Px(SIDE),
            padding: UiRect::all(Val::Px(6.0)),
            border: UiRect::right(Val::Px(3.0)),
            column_gap: Val::Px(6.0),
            ..default()
        },
    );
    commands.spawn(side).with_children(|side| {
        let column = Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(3.0),
            ..default()
        };
        side.spawn(column).with_children(|column| {
            for (index, (french, english, _)) in TABS.iter().enumerate() {
                let order = Order::Tab(index);
                let node = Node {
                    width: Val::Px(FAMILY.x),
                    height: Val::Px(FAMILY.y),
                    flex_direction: FlexDirection::Column,
                    ..default()
                };
                column
                    .spawn(small_button(order, node))
                    .with_children(|button| {
                        button.spawn(icon_image(ui, TAB_ICONS[index], 24.0));
                        button.spawn((
                            label(tr(french, english), SMALL, Color::WHITE),
                            bevy::text::LineHeight::Px(14.0),
                            TextLayout::no_wrap(),
                        ));
                    })
                    .observe(send(order));
            }
        });
        side.spawn((
            Palette(None),
            Node {
                flex_grow: 1.0,
                padding: UiRect::all(Val::Px(6.0)),
                border: UiRect::all(Val::Px(2.0)),
                flex_wrap: FlexWrap::Wrap,
                align_content: AlignContent::Start,
                column_gap: Val::Px(TILE_GAP),
                row_gap: Val::Px(TILE_GAP),
                ..default()
            },
            BackgroundColor(WELL),
            BorderColor::all(PLAIN),
        ));
    });
}

/// Range ou ressort le panneau de gauche.
pub fn show_side(desk: Res<Desk>, mut side: Single<&mut Node, With<Side>>) {
    let display = if desk.folded {
        Display::None
    } else {
        Display::Flex
    };
    if side.display != display {
        side.display = display;
    }
}

/// Les onglets du niveau et de son niveau cache, au-dessus du dessin. Vrai
/// quand il y en a un.
#[derive(Component)]
pub struct Parts(Option<bool>);

pub fn spawn_parts(commands: &mut Commands) {
    commands.spawn((
        DespawnOnExit(AppState::Editor),
        Parts(None),
        GlobalZIndex(1),
        BackgroundColor(WELL),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(TOP_BAR),
            right: Val::Px(0.0),
            height: Val::Px(STRIP),
            padding: UiRect::horizontal(Val::Px(8.0)),
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            ..default()
        },
    ));
}

pub fn fill_parts(
    mut commands: Commands,
    ui: Res<UiArt>,
    levels: Res<Levels>,
    desk: Res<Desk>,
    strip: Single<(Entity, &mut Parts, &mut Node)>,
) {
    let (entity, mut parts, mut node) = strip.into_inner();
    let left = Val::Px(if desk.folded { 0.0 } else { SIDE });
    if node.left != left {
        node.left = left;
    }
    let hidden = levels.custom.as_ref().map(|level| level.hidden.is_some());
    if hidden.is_none() || parts.0 == hidden {
        return;
    }
    parts.0 = hidden;
    let hidden = hidden == Some(true);
    let mut strip = commands.entity(entity);
    strip.despawn_children().with_children(|strip| {
        for (inside, image, name) in [
            (false, FLAG, tr("Niveau", "Level")),
            (true, PIPE, tr("Niveau caché", "Hidden level")),
        ] {
            let order = Order::Part(inside);
            let node = Node {
                height: Val::Px(STRIP - 6.0),
                padding: UiRect::horizontal(Val::Px(12.0)),
                column_gap: Val::Px(8.0),
                ..default()
            };
            strip
                .spawn(small_button(order, node))
                .with_children(|button| {
                    // Un plus, tant qu'il n'existe pas.
                    let image = if inside && !hidden { NEW } else { image };
                    button.spawn(icon_image(&ui, image, 24.0));
                    button.spawn(label(name, SMALL, Color::WHITE));
                })
                .observe(send(order));
        }
    });
}

/// Les blocs de la famille ouverte, avec leur nom.
pub fn fill_palette(
    mut commands: Commands,
    (art, boss_art, ui): (Res<Art>, Res<BossArt>, Res<UiArt>),
    levels: Res<Levels>,
    desk: Res<Desk>,
    palette: Single<(Entity, &mut Palette, &mut BorderColor)>,
) {
    let (entity, mut palette, mut border) = palette.into_inner();
    let Some(level) = &levels.custom else {
        return;
    };
    let (dark, hidden) = (level.dark.is_some(), level.hidden.is_some());
    let wanted = Some((desk.tab, level.theme, dark, level.water, hidden));
    if palette.0 == wanted {
        return;
    }
    palette.0 = wanted;
    *border = BorderColor::all(TAB_COLORS[desk.tab]);
    let mut grid = commands.entity(entity);
    grid.despawn_children().with_children(|grid| {
        let tools = TABS[desk.tab].2.iter();
        for &(symbol, french, english) in tools.filter(|tool| exists(tool.0, level)) {
            let node = Node {
                width: Val::Px(TILE_SIZE.x),
                height: Val::Px(TILE_SIZE.y),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(2.0),
                ..default()
            };
            let order = Order::Pick(symbol);
            grid.spawn(small_button(order, node))
                .with_children(|button| {
                    button
                        .spawn((icon_box(), Pickable::IGNORE))
                        .with_children(|place| {
                            add_icon(place, (&art, &boss_art, &ui), level.theme, symbol);
                        });
                    let name = short_name(tr(french, english));
                    button.spawn((
                        label(&name, SMALL, Color::WHITE),
                        TextLayout::justify(Justify::Center),
                        // Deux lignes au plus, bien serrees.
                        bevy::text::LineHeight::Px(15.0),
                        Node {
                            max_width: Val::Px(TILE_SIZE.x - 6.0),
                            height: Val::Px(30.0),
                            ..default()
                        },
                    ));
                })
                .observe(send(order));
        }
    });
}

/// Le menu : a la souris, ce que les barres n'ont pas ; a la manette, tout.
fn fill_more(sheet: &mut ChildSpawnerCommands, ui: &UiArt, pad: bool, inside: bool) {
    let save = (
        Order::Save,
        tr("Enregistrer", "Save"),
        tr("Il le fait aussi tout seul", "It also saves by itself"),
    );
    let begin = (
        Order::Begin,
        tr("Tester d'ici", "Test from here"),
        if pad {
            tr("Commence au curseur", "Starts at the cursor")
        } else {
            tr("Clique là où commencer", "Click where to start")
        },
    );
    let judge = (
        Order::Judge,
        tr("Faisable ?", "Beatable?"),
        tr("Le jeu cherche un chemin", "The game looks for a way"),
    );
    let keys = (
        Order::Keys,
        tr("Les touches", "Controls"),
        tr("Tous les raccourcis", "Every shortcut"),
    );
    if !pad {
        fill_entries(sheet, ui, &[save, begin, judge, keys]);
        return;
    }
    let part = if inside {
        (
            Order::Part(false),
            tr("Niveau", "Level"),
            tr("Revenir au niveau", "Back to the level"),
        )
    } else {
        (
            Order::Part(true),
            tr("Niveau caché", "Hidden level"),
            tr("Au bout d'un tuyau secret", "Behind a secret pipe"),
        )
    };
    let entries = [
        save,
        (
            Order::Test,
            tr("Tester", "Test"),
            tr("Depuis le début", "From the start"),
        ),
        (
            Order::Sheet,
            tr("Réglages", "Settings"),
            tr("Nom, monde, taille...", "Name, world, size..."),
        ),
        begin,
        part,
        judge,
        keys,
        (
            Order::Leave,
            tr("Quitter", "Quit"),
            tr("Enregistre, puis sort", "Saves, then leaves"),
        ),
    ];
    // Deux par ligne : il tient a l'ecran, et tout est a trois pas.
    for pair in entries.chunks(2) {
        let row = Node {
            column_gap: Val::Px(10.0),
            ..default()
        };
        sheet
            .spawn(row)
            .with_children(|row| fill_entries(row, ui, pair));
    }
}

fn fill_entries(sheet: &mut ChildSpawnerCommands, ui: &UiArt, entries: &[(Order, &str, &str)]) {
    for &(order, name, more) in entries {
        let node = Node {
            width: Val::Px(290.0),
            height: Val::Px(62.0),
            ..default()
        };
        sheet
            .spawn((small_button(order, node), Spot(Zone::Panel(Panel::More))))
            .with_children(|button| {
                let line = Node {
                    width: Val::Px(262.0),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(14.0),
                    ..default()
                };
                button
                    .spawn((line, Pickable::IGNORE))
                    .with_children(|line| {
                        line.spawn(icon_image(ui, icon(order).unwrap_or(0), 24.0));
                        let both = Node {
                            flex_direction: FlexDirection::Column,
                            ..default()
                        };
                        line.spawn(both).with_children(|both| {
                            both.spawn(label(name, MEDIUM, Color::WHITE));
                            both.spawn(label(more, SMALL, FAINT));
                        });
                    });
            })
            .observe(send(order));
    }
}

/// Toutes les touches : la souris et le clavier, puis la manette.
fn fill_keys(sheet: &mut ChildSpawnerCommands, ui: &UiArt) {
    use GamepadButton::*;
    let command = if cfg!(target_os = "macos") {
        "Cmd"
    } else {
        "Ctrl"
    };
    let key = |text| Icon::Key(Cap::text(text));
    let device = Icon::Device;
    let pads = |buttons: &[GamepadButton]| buttons.iter().map(|&b| Icon::pad(b)).collect();
    let mouse: Vec<(Vec<Icon>, &str)> = vec![
        (vec![device(Device::LeftClick)], tr("Poser", "Place")),
        (vec![device(Device::RightClick)], tr("Effacer", "Erase")),
        (
            vec![key("Alt"), device(Device::LeftClick)],
            tr("Reprendre ce bloc", "Pick this block"),
        ),
        (vec![key("1 - 8")], tr("Blocs du bas", "Bottom blocks")),
        (vec![device(Device::Wheel)], tr("Se déplacer", "Move")),
        (
            vec![key(command), device(Device::Wheel)],
            tr("Zoomer", "Zoom"),
        ),
        (vec![key(command), key("Z")], tr("Annuler", "Undo")),
        (vec![key(command), key("Y")], tr("Rétablir", "Redo")),
        (vec![key(command), key("S")], tr("Enregistrer", "Save")),
        (vec![key("R")], tr("Retourner un morceau", "Flip a piece")),
        (vec![Icon::key(KeyCode::Tab)], tr("Tester", "Test")),
    ];
    let pad: Vec<(Vec<Icon>, &str)> = vec![
        (pads(&[South]), tr("Poser", "Place")),
        (pads(&[West]), tr("Effacer", "Erase")),
        (
            pads(&[LeftThumb]),
            tr("Reprendre ce bloc", "Pick this block"),
        ),
        (
            pads(&[LeftTrigger, RightTrigger]),
            tr("Blocs du bas", "Bottom blocks"),
        ),
        (pads(&[North]), tr("Tous les blocs", "All blocks")),
        (
            pads(&[RightTrigger2]),
            tr("Outils (maintenir)", "Tools (hold)"),
        ),
        (pads(&[LeftTrigger2]), tr("Annuler", "Undo")),
        (pads(&[RightThumb]), tr("Se déplacer, zoomer", "Move, zoom")),
        (pads(&[Select]), tr("Tester, revenir", "Test, come back")),
        (pads(&[Start]), tr("Menu, enregistrer", "Menu, save")),
    ];
    let both = Node {
        column_gap: Val::Px(56.0),
        padding: UiRect::horizontal(Val::Px(14.0)),
        ..default()
    };
    sheet.spawn(both).with_children(|both| {
        for (title, entries) in [
            (tr("Souris et clavier", "Mouse and keyboard"), mouse),
            (tr("Manette", "Gamepad"), pad),
        ] {
            let column = Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            };
            both.spawn(column).with_children(|column| {
                column.spawn(label(title, BIG, YELLOW));
                for (icons, text) in entries {
                    spawn_entry(column, ui, icons, label(text, MEDIUM, Color::WHITE));
                }
            });
        }
    });
    let center = Node {
        justify_content: JustifyContent::Center,
        ..default()
    };
    sheet.spawn(center).with_children(|row| {
        let image = icon_image(ui, CHECK, 24.0);
        image_button(row, Some(image), tr("Compris", "Got it"), Order::Shut);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque case a un nom court, different de ses voisins.
    #[test]
    fn every_block_has_a_short_name() {
        for (_, _, tools) in TABS {
            assert!(tools.len() <= MOST, "six lignes au plus");
            for pick in [|tool: &Tool| tool.1, |tool: &Tool| tool.2] {
                let names: Vec<_> = tools.iter().map(|tool| short_name(pick(tool))).collect();
                println!("{names:?}");
                for (i, name) in names.iter().enumerate() {
                    assert!(!name.is_empty() && name.chars().count() <= 24, "{name}");
                    assert!(!names[..i].contains(name), "{name}");
                }
            }
        }
        assert_eq!(short_name("Boss : la reine et son arène"), "La reine");
        assert_eq!(short_name("TNT : l'attaque la fait sauter"), "TNT");
    }

    /// Les boutons d'un panneau ne se melangent pas a ceux des barres.
    #[test]
    fn every_button_has_its_place() {
        let mut desk = Desk::default();
        assert_eq!(desk.zone(), Zone::Bars);
        assert_eq!(Order::Pick('#').zone(), Zone::Side);
        assert_eq!(Order::Tab(0).zone(), Zone::Side);
        desk.panel = Some(Panel::More);
        assert_eq!(desk.zone(), Order::Judge.zone());
        for order in [
            Order::Pick(ERASER),
            Order::Recall('#'),
            Order::Box,
            Order::Test,
        ] {
            assert_eq!(order.zone(), Zone::Bars);
        }
        desk.name = Some("Essai".into());
        assert_eq!(desk.zone(), Order::Close.zone());
    }
}
