//! La taille des textes (onglet Confort). Les ecrans sont deja bien remplis :
//! chaque texte grandit par petits pas, et s'arrete avant de deborder de son
//! cadre, de passer a la ligne ou de toucher autre chose. Ceux qui se
//! ressemblent, comme les lignes d'une liste, gardent la meme taille.
//! Cela prend quelques images, une fois l'ecran en place.

use std::collections::{HashMap, HashSet};

use bevy::{prelude::*, text::LineHeight, ui::UiSystems};
use serde::{Deserialize, Serialize};

use crate::{
    graphics::Choice,
    lang::tr,
    menu::AppState,
    settings::Settings,
    ui::{LARGE, MenuButton},
};

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextSize {
    #[default]
    Normal,
    Large,
    Huge,
}

impl Choice for TextSize {
    const ALL: &'static [Self] = &[Self::Normal, Self::Large, Self::Huge];
}

impl TextSize {
    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => tr("Normale", "Normal"),
            Self::Large => tr("Grande", "Large"),
            Self::Huge => tr("Très grande", "Very large"),
        }
    }

    /// Le nombre de pas, s'il y a la place.
    fn steps(self) -> u8 {
        match self {
            Self::Normal => 0,
            Self::Large => 2,
            Self::Huge => 4,
        }
    }

    /// Ce qui multiplie un texte qui a toute la place.
    pub fn zoom(self) -> f32 {
        zoom(self.steps())
    }
}

fn zoom(level: u8) -> f32 {
    1.0 + 0.125 * f32::from(level)
}

/// Un texte de l'interface : sa taille d'origine, et comment il etait avant de
/// grandir.
#[derive(Component)]
struct Fit {
    base: f32,
    group: Group,
    length: usize,
    /// A sa taille d'origine, puis avant le dernier pas.
    first: Measure,
    before: Measure,
    /// A l'image d'avant.
    last: Measure,
}

/// L'ecran, la taille d'origine, la profondeur dans cet ecran, et si c'est dans
/// un bouton : une explication a souvent plus de place.
type Group = (Entity, u32, usize, bool);

#[derive(Clone, Default, PartialEq, Debug)]
struct Measure {
    /// Les lettres, sans le vide au-dessus et au-dessous.
    place: Rect,
    /// Avec un peu de vide a gauche et a droite.
    near: Rect,
    /// Le cadre dessine qui l'entoure de plus pres.
    frame: Rect,
    within: Option<Entity>,
    /// De combien les lettres sortent de chacun de ceux qui les entourent, et de
    /// combien le contenu de chacun deborde.
    beyond: Vec<f32>,
    spill: Vec<f32>,
    /// Il tient sur une ligne.
    single: bool,
}

#[derive(Default)]
struct Growth {
    level: u8,
    /// Au-dela, ca ne tient plus.
    cap: Option<u8>,
    /// Il vient de grandir : a verifier.
    tried: bool,
    /// Depuis combien de secondes il attend, et ne bouge plus.
    waited: f32,
    still: f32,
}

/// En pixels de l'ecran : un arrondi n'est pas un debordement.
const SLACK: f32 = 1.5;
/// Les ecrans arrivent en glissant ou en gonflant : on mesure quand c'est fini.
/// Un texte qui bouge toujours n'attend pas plus longtemps que ca.
const STILL: f32 = 0.35;
const PATIENCE: f32 = 3.0;
/// L'epaisseur du bord des cadres.
const EDGE: f32 = 8.0;
/// Le vide a garder entre les lettres et une icone.
const GAP: f32 = 5.0;
/// Une ligne est plus haute que ses lettres, en part de leur taille : ce vide
/// peut depasser.
const AIR: f32 = 0.2;
/// En dessous il y en a moins : les p et les j descendent.
const AIR_BELOW: f32 = 0.05;

fn rect(node: &ComputedNode, place: &UiGlobalTransform) -> Rect {
    let affine = place.affine();
    let scale = affine.matrix2.x_axis.length();
    Rect::from_center_size(affine.translation, node.size() * scale)
}

/// Ce qui depasse du cadre, du cote ou ca depasse le plus.
fn beyond(inner: Rect, outer: Rect) -> f32 {
    let low = outer.min - inner.min;
    let high = inner.max - outer.max;
    low.max(high).max_element().max(0.0)
}

fn touches(a: Rect, b: Rect) -> bool {
    let shared = a.intersect(b).size();
    shared.min_element() > SLACK
}

/// Est-ce pire qu'avant, de plus de `slack`, pour l'un d'eux ?
fn is_worse(before: &[f32], now: &[f32], slack: f32) -> bool {
    before.iter().zip(now).any(|(old, new)| *new > old + slack)
}

impl Measure {
    /// Il tenait a sa taille d'origine : tient-il encore ? `air` : ce que ses
    /// lignes peuvent prendre de plus.
    fn still_fits(&self, first: &Self, air: f32) -> bool {
        !(is_worse(&first.beyond, &self.beyond, SLACK)
            || is_worse(&first.spill, &self.spill, SLACK + air)
            || first.single && !self.single)
    }

    /// Lui, ou son cadre, vient-il de toucher `other` ?
    fn hits(&self, before: &Self, other: Rect) -> bool {
        touches(self.near, other) && !touches(before.near, other) || self.covers(before, other)
    }

    /// Il etait dans `panel`, a distance du bord : y est-il encore ?
    fn leaves(&self, first: &Self, panel: Rect, edge: f32) -> bool {
        let inside = panel.inflate(-edge);
        beyond(first.place, inside) == 0.0 && beyond(self.place, inside) > SLACK
    }

    /// Son cadre a-t-il grandi avec lui, jusqu'a toucher `other` ?
    fn covers(&self, before: &Self, other: Rect) -> bool {
        touches(self.frame, other) && !touches(before.frame, other)
    }

    fn has_moved(&self, last: &Self) -> bool {
        let gap = (self.place.min - last.place.min).abs();
        gap.max((self.place.max - last.place.max).abs())
            .max_element()
            > 0.4
    }
}

/// Ce qui est dessine a l'ecran, et ce qui y bouge tout seul : un confetti qui
/// passe n'empeche pas un texte de grandir.
#[derive(Default)]
struct Scenery {
    places: HashMap<Entity, Rect>,
    /// Pour combien de secondes encore.
    restless: HashMap<Entity, f32>,
    /// Quelque chose est arrive depuis la derniere verification.
    arrived: bool,
    /// Depuis combien de secondes les textes ne bougent plus.
    calm: f32,
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn grow_texts(
    mut commands: Commands,
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    mut groups: Local<HashMap<Group, Growth>>,
    mut scenery: Local<Scenery>,
    mut texts: Query<(
        Entity,
        &Text,
        &mut TextFont,
        &LineHeight,
        &ComputedNode,
        &UiGlobalTransform,
        &InheritedVisibility,
        Option<&Children>,
        Option<&mut Fit>,
    )>,
    mut spans: Query<(&TextSpan, &mut TextFont), Without<Text>>,
    nodes: Query<(&ComputedNode, &UiGlobalTransform, Has<ImageNode>)>,
    parents: Query<&ChildOf>,
    buttons: Query<(), With<MenuButton>>,
    drawn: Query<(
        Entity,
        &ComputedNode,
        &UiGlobalTransform,
        &InheritedVisibility,
        &BackgroundColor,
        Has<ImageNode>,
        Has<Text>,
        Has<Children>,
    )>,
) {
    let dt = time.delta_secs().min(0.1);
    let most = settings.text_size.steps();
    if most == 0 && groups.is_empty() {
        return;
    }
    let mut places = HashMap::new();
    for (entity, node, place, seen, color, image, text, full) in &drawn {
        let paint = !full && color.0.alpha() > 0.1;
        if seen.get() && !node.is_empty() && !text && (image || paint) {
            places.insert(entity, rect(node, place));
        }
    }
    // Pendant un essai, tout peut bouger.
    if !groups.values().any(|growth| growth.tried) {
        let Scenery {
            places: old,
            restless,
            arrived,
            ..
        } = &mut *scenery;
        restless.retain(|_, left| {
            *left -= dt;
            *left > 0.0
        });
        for (entity, place) in &places {
            *arrived |= !old.contains_key(entity);
            let moved = old.get(entity).is_some_and(|old| {
                let gap = (old.min - place.min).abs();
                gap.max((old.max - place.max).abs()).max_element() > 0.4
            });
            if moved {
                restless.insert(*entity, STILL);
            }
        }
    }

    // D'abord mesurer tout le monde.
    let mut present = HashSet::new();
    let mut restart = HashSet::new();
    let mut shorter = HashSet::new();
    let mut moving = HashSet::new();
    let mut swelling = HashSet::new();
    let mut measures = HashMap::new();
    for (entity, text, font, line, node, place, seen, children, fit) in &mut texts {
        let FontSize::Px(size) = font.font_size else {
            continue;
        };
        let rest = children.into_iter().flatten();
        let rest = rest.filter_map(|&child| spans.get(child).ok());
        let length = text.0.len() + rest.map(|(span, _)| span.0.len()).sum::<usize>();
        let Some(mut fit) = fit else {
            // Sur les lignes d'un carnet, l'ecriture garde sa taille. Les
            // titres sont deja tres grands.
            if matches!(line, LineHeight::Px(_)) || size >= LARGE {
                continue;
            }
            let mut root = entity;
            let mut depth = 0;
            let mut pressed = false;
            for parent in parents.iter_ancestors(entity) {
                (root, depth) = (parent, depth + 1);
                pressed |= buttons.contains(parent);
            }
            let group = (root, size.round() as u32, depth, pressed);
            commands.entity(entity).insert(Fit {
                base: size,
                group,
                length,
                first: default(),
                before: default(),
                last: default(),
            });
            restart.insert(group);
            present.insert(group);
            continue;
        };
        present.insert(fit.group);
        if !seen.get() || node.is_empty() || length == 0 {
            fit.length = 0;
            continue;
        }
        let scale = place.affine().matrix2.x_axis.length();
        if !(0.98..1.02).contains(&scale) {
            swelling.insert(fit.group);
        }
        let pixel = scale / node.inverse_scale_factor();
        let mut letters = rect(node, place);
        letters.min.y += AIR * size * pixel;
        letters.max.y -= AIR_BELOW * size * pixel;
        let mut now = Measure {
            place: letters,
            near: Rect {
                min: letters.min - Vec2::X * GAP * pixel,
                max: letters.max + Vec2::X * GAP * pixel,
            },
            frame: letters,
            single: node.size().y * node.inverse_scale_factor() < 1.9 * size,
            ..default()
        };
        let mut framed = false;
        for parent in parents.iter_ancestors(entity) {
            let Ok((node, place, image)) = nodes.get(parent) else {
                continue;
            };
            let outer = rect(node, place);
            if image && !framed {
                (now.frame, now.within, framed) = (outer, Some(parent), true);
            }
            let edge = if image { EDGE * pixel } else { 0.0 };
            now.beyond.push(beyond(letters, outer.inflate(-edge)));
            let spill = node.content_size() - node.size();
            now.spill.push(spill.max_element().max(0.0));
        }
        // La racine contient des decors qui bougent.
        now.spill.pop();

        if now.has_moved(&fit.last) {
            moving.insert(fit.group);
        }
        if fit.length != length {
            let air = 2.0 * AIR * fit.base * pixel;
            if fit.length == 0 || !now.still_fits(&fit.first, air) {
                restart.insert(fit.group);
            } else if length < fit.length {
                shorter.insert(fit.group);
            }
        }
        fit.length = length;
        fit.last = now.clone();
        measures.insert(entity, (now, pixel));
    }

    // Un texte est pousse hors de son cadre, peut-etre par un autre : tous ceux
    // de ce cadre reculent.
    let mut burst = HashSet::new();
    for (entity, .., fit) in &texts {
        if let (Some(fit), Some((now, _))) = (fit, measures.get(&entity))
            && is_worse(&fit.first.beyond, &now.beyond, SLACK)
        {
            burst.extend(now.within);
        }
    }

    // Puis ceux qui viennent de grandir.
    let mut failed = HashSet::new();
    for (entity, .., fit) in &texts {
        let (Some(fit), Some((now, pixel))) = (fit, measures.get(&entity)) else {
            continue;
        };
        if !groups.get(&fit.group).is_some_and(|growth| growth.tried) {
            continue;
        }
        let images = places.iter();
        let images = images.filter(|(image, _)| !scenery.restless.contains_key(*image));
        let letters = measures.iter().filter(|(other, _)| **other != entity);
        let mut others = images
            .map(|(_, place)| *place)
            .chain(letters.map(|(_, (other, _))| other.place));
        let mut panels = places.values();
        let edge = EDGE * pixel;
        // Une barre qui grandit ne doit pas couvrir un bouton.
        let mut frames = measures
            .values()
            .filter(|(other, _)| other.within != now.within)
            .map(|(other, _)| other.frame);
        let air = 2.0 * AIR * fit.base * pixel;
        let pushed = now.within.is_some_and(|frame| burst.contains(&frame));
        if pushed
            || !now.still_fits(&fit.first, air)
            || others.any(|other| now.hits(&fit.before, other))
            || frames.any(|other| now.covers(&fit.before, other))
            || panels.any(|&panel| now.leaves(&fit.first, panel, edge))
        {
            failed.insert(fit.group);
        }
    }

    // Et decider, tous ceux d'un groupe ensemble. Tant qu'un texte arrive, il
    // peut encore venir se poser a cote d'un autre.
    let unsettled = !restart.is_empty() || !moving.is_empty() || !swelling.is_empty();
    let trying = groups.values().any(|growth| growth.tried);
    scenery.arrived |= !restart.is_empty();
    scenery.calm = if unsettled { 0.0 } else { scenery.calm + dt };
    // Un bouton est venu se poser sous une barre deja agrandie : elle recommence.
    if scenery.arrived && !trying && scenery.calm >= STILL {
        scenery.arrived = false;
        for (entity, .., fit) in &texts {
            let (Some(fit), Some((now, _))) = (fit, measures.get(&entity)) else {
                continue;
            };
            let grown = groups.get(&fit.group).is_some_and(|it| it.level > 0);
            let mut images = places
                .iter()
                .filter(|(image, _)| !scenery.restless.contains_key(*image));
            if grown && images.any(|(_, &image)| now.covers(&fit.first, image)) {
                restart.insert(fit.group);
            }
        }
    }
    // Un texte cache ne peut pas etre verifie : il attend.
    let shown: HashSet<Group> = texts
        .iter()
        .filter(|(entity, ..)| measures.contains_key(entity))
        .filter_map(|(.., fit)| Some(fit?.group))
        .collect();
    groups.retain(|group, _| present.contains(group));
    for &group in &present {
        let growth = groups.entry(group).or_default();
        if restart.contains(&group) {
            *growth = Growth::default();
            continue;
        }
        if !shown.contains(&group) {
            growth.tried = false;
            continue;
        }
        if failed.contains(&group) {
            growth.level = growth.level.saturating_sub(1);
            growth.cap = Some(growth.level);
            growth.tried = false;
            continue;
        }
        if shorter.contains(&group) {
            growth.cap = None;
        }
        if !growth.tried {
            growth.waited += dt;
            growth.still = if unsettled && !trying {
                0.0
            } else {
                growth.still + dt
            };
        }
        let ready = growth.tried || growth.still >= STILL || growth.waited >= PATIENCE;
        growth.tried = false;
        let goal = growth.cap.map_or(most, |cap| cap.min(most));
        if growth.level > goal {
            growth.level = goal;
        } else if growth.level < goal && ready {
            growth.level += 1;
            growth.tried = true;
        }
    }
    scenery.places = places;

    for (entity, _, mut font, _, _, _, _, children, fit) in &mut texts {
        let Some(mut fit) = fit else { continue };
        let Some(growth) = groups.get(&fit.group) else {
            continue;
        };
        if growth.tried
            && let Some((now, _)) = measures.remove(&entity)
        {
            if growth.level == 1 {
                fit.first = now.clone();
            }
            fit.before = now;
        }
        let wanted = FontSize::Px(fit.base * zoom(growth.level));
        if font.font_size != wanted {
            font.font_size = wanted;
            // La fin du texte, pas encore ecrite.
            for &child in children.into_iter().flatten() {
                if let Ok((_, mut font)) = spans.get_mut(child) {
                    font.font_size = wanted;
                }
            }
        }
    }
    if most == 0 && groups.values().all(|growth| growth.level == 0) {
        groups.clear();
    }
}

pub struct LetteringPlugin;

impl Plugin for LetteringPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            grow_texts
                .after(UiSystems::PostLayout)
                // L'editeur a ses propres panneaux, deja serres.
                .run_if(not(in_state(AppState::Editor))),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn measure(place: Rect, beyond: f32) -> Measure {
        Measure {
            place,
            near: place,
            frame: place.inflate(5.0),
            within: None,
            beyond: vec![beyond, 0.0],
            spill: vec![4.0],
            single: true,
        }
    }

    #[test]
    fn a_text_stops_before_what_is_around_it() {
        let small = measure(Rect::new(0.0, 0.0, 50.0, 20.0), 2.0);
        let big = measure(Rect::new(0.0, 0.0, 60.0, 24.0), 2.0);
        assert!(big.still_fits(&small, 0.0));
        // Il sort de son cadre, plus qu'avant.
        assert!(!measure(big.place, 9.0).still_fits(&small, 0.0));
        // Le contenu deborde ; mais le vide de ses lignes ne compte pas.
        let mut burst = big.clone();
        burst.spill = vec![11.0];
        assert!(!burst.still_fits(&small, 0.0) && burst.still_fits(&small, 8.0));
        // Il est trop pres du bord du panneau, ou il etait a l'aise.
        assert!(big.leaves(&small, Rect::new(-9.0, -9.0, 63.0, 90.0), 8.0));
        assert!(!big.leaves(&small, Rect::new(-9.0, -9.0, 90.0, 90.0), 8.0));
        // Il passe a la ligne.
        let mut wrapped = big.clone();
        wrapped.single = false;
        assert!(!wrapped.still_fits(&small, 0.0));
        // Il touche une icone, ou son cadre touche un bouton. Mais le fond etait
        // deja derriere lui.
        assert!(big.hits(&small, Rect::new(55.0, 0.0, 70.0, 20.0)));
        assert!(big.hits(&small, Rect::new(62.0, 0.0, 90.0, 20.0)));
        assert!(!big.hits(&small, Rect::new(70.0, 0.0, 90.0, 20.0)));
        assert!(!big.hits(&small, Rect::new(-9.0, -9.0, 90.0, 90.0)));
    }

    #[test]
    fn sizes_go_up() {
        let zooms = TextSize::ALL.iter().map(|size| size.zoom());
        assert_eq!(zooms.collect::<Vec<_>>(), [1.0, 1.25, 1.5]);
        assert_eq!(
            beyond(Rect::new(0., 0., 9., 9.), Rect::new(1., 0., 6., 9.)),
            3.0
        );
    }
}
