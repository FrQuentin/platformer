//! Les tuyaux secrets : debout dessus, on appuie vers le bas pour s'y glisser.
//! Ils menent a une salle sous le sol, ou un autre tuyau en ramene.

use bevy::prelude::*;

use crate::{
    bits::{Bit, Toss, throw},
    cups::{Cup, CupWon},
    lang::tr,
    level::Level,
    physics::TILE,
    player::{PLAYER_SIZE, Player},
    ui::{BIG, MEDIUM, UiArt, label, pad_bar},
};

/// L'entree, dehors, et la sortie, dans la salle. Au-dessus de la moitie gauche
/// d'un tuyau. La premiere entree va avec la premiere sortie, et ainsi de suite.
pub const MOUTHS: (char, char) = ('"', '\\');

/// Les tuyaux du niveau cache : pour y aller, et pour en revenir. La meme marque
/// dehors et dedans.
pub const WAYS: (char, char) = ('\u{2}', '\u{3}');

pub fn is_way(symbol: char) -> bool {
    symbol == WAYS.0 || symbol == WAYS.1
}

/// Ce qui se pose sur la moitie gauche d'un tuyau : les passages et les plantes.
pub fn sits_on(symbol: char) -> bool {
    matches!(symbol, '"' | '\\' | 'x' | 'y' | 'z') || is_way(symbol)
}

/// Le temps de descendre, puis autant pour remonter de l'autre cote.
const SINK: f32 = 0.45;
/// Il se fait d'abord tout mince, debout sur le tuyau.
const SQUEEZE: f32 = 0.1;
/// Du milieu du tuyau a l'interieur de son bord.
pub const INSIDE: f32 = 26.0;
/// Assez pour cacher le loup, plus grand.
const DEPTH: f32 = 2.3 * TILE;
/// De combien on peut etre a cote du milieu.
const REACH: Vec2 = Vec2::new(17.0, 5.0);
/// Derriere les tuyaux et le sol, avec tout ce qu'il porte.
pub const BEHIND: f32 = -0.95;
/// Un eclat sort de chaque tuyau secret, de temps en temps.
const GLINT_EVERY: f32 = 0.7;

/// Une porte : le temps qu'elle s'ouvre, puis qu'il y entre, puis qu'il sorte de
/// l'autre cote.
pub const DOOR_OPENS: f32 = 0.22;
const DOOR_IN: f32 = 0.16;
const DOOR_OUT: f32 = 0.16;

/// Un passage en cours, dans un tuyau ou par une porte.
#[derive(Clone, Copy)]
pub struct Trip {
    from: Vec2,
    to: Vec2,
    clock: f32,
    /// Par une porte : d'ou il etait quand il l'a ouverte.
    door: Option<Vec2>,
}

impl Trip {
    pub fn new(from: Vec2, to: Vec2) -> Self {
        Self {
            from,
            to,
            clock: 0.0,
            door: None,
        }
    }

    /// Par une porte. `hero` : sa place quand il l'ouvre.
    pub fn door(hero: Vec2, from: Vec2, to: Vec2) -> Self {
        Self {
            door: Some(hero),
            ..Self::new(from, to)
        }
    }

    pub fn is_door(&self) -> bool {
        self.door.is_some()
    }

    /// Cette porte est-elle ouverte pour lui ? A un bout ou a l'autre.
    pub fn opens(&self, door: Vec2) -> bool {
        self.is_door() && (door == self.from || door == self.to)
    }

    /// Quand il passe de l'autre cote.
    fn half(&self) -> f32 {
        if self.is_door() {
            DOOR_OPENS + DOOR_IN
        } else {
            SINK
        }
    }

    /// D'ou il part, et ou il va.
    pub fn ends(&self) -> (Vec2, Vec2) {
        (self.from, self.to)
    }

    /// Donne sa place, et s'il vient de passer de l'autre cote.
    pub fn advance(&mut self, dt: f32) -> (Vec2, bool) {
        let before = self.clock;
        self.clock += dt;
        let crossed = before < self.half() && self.clock >= self.half();
        if let Some(hero) = self.door {
            // Il se met devant pendant qu'elle s'ouvre.
            let place = if self.is_rising() {
                self.to
            } else {
                hero.lerp(self.from, (self.clock / DOOR_OPENS).min(1.0))
            };
            return (place, crossed);
        }
        (self.end() - Vec2::Y * DEPTH * self.depth(), crossed)
    }

    /// Il est passe de l'autre cote, et remonte.
    pub fn is_rising(&self) -> bool {
        self.clock >= self.half()
    }

    /// Debout sur le tuyau, ou devant la porte, de ce cote.
    pub fn end(&self) -> Vec2 {
        if self.is_rising() { self.to } else { self.from }
    }

    pub fn is_over(&self) -> bool {
        let out = if self.is_door() { DOOR_OUT } else { SINK };
        self.clock >= self.half() + out
    }

    /// De 0, dehors, a 1, tout au fond.
    fn depth(&self) -> f32 {
        if self.is_door() {
            let part = if self.is_rising() {
                1.0 - (self.clock - self.half()) / DOOR_OUT
            } else {
                (self.clock - DOOR_OPENS) / DOOR_IN
            };
            return part.clamp(0.0, 1.0);
        }
        ((self.inward() - SQUEEZE) / (SINK - SQUEEZE)).clamp(0.0, 1.0)
    }

    /// De 0, sa largeur normale, a 1, assez mince pour le tuyau.
    pub fn squeeze(&self) -> f32 {
        if self.is_door() {
            return 0.0;
        }
        (self.inward() / SQUEEZE).clamp(0.0, 1.0)
    }

    /// De 0, devant la porte, a 1, tout au fond : il a l'air plus loin.
    pub fn away(&self) -> f32 {
        if self.is_door() { self.depth() } else { 0.0 }
    }

    /// Le temps depuis le depart, ou avant l'arrivee. Seulement d'un tuyau.
    fn inward(&self) -> f32 {
        SINK - (self.clock - SINK).abs()
    }
}

/// La place du heros, debout sur le tuyau de cette marque.
pub fn mouth(cell: IVec2) -> Vec2 {
    Vec2::new(cell.x as f32 + 1.0, cell.y as f32) * TILE + Vec2::Y * PLAYER_SIZE.y / 2.0
}

/// S'il est debout sur un tuyau secret : le milieu de ce tuyau, et l'autre bout.
pub fn under(level: &Level, hero: Vec2) -> Option<(Vec2, Vec2)> {
    let ends = level.pipes.iter().flat_map(|&(a, b)| [(a, b), (b, a)]);
    ends.into_iter()
        .find(|(from, _)| (hero - from).abs().cmplt(REACH).all())
}

/// L'ecran devient noir quand il passe d'un cote a l'autre.
#[derive(Component)]
pub struct Veil;

pub fn spawn_veil(mut commands: Commands) {
    commands.spawn((
        Veil,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::NONE),
        // Sous les menus et les compteurs.
        GlobalZIndex(-10),
    ));
}

pub fn draw_veil(player: Single<&Player>, mut veil: Single<&mut BackgroundColor, With<Veil>>) {
    let depth = player.trip.map_or(0.0, |trip| trip.depth());
    // Il ne s'assombrit qu'une fois Kitsu presque cache.
    let alpha = ((depth - 0.6) / 0.35).clamp(0.0, 1.0);
    veil.set_if_neq(BackgroundColor(Color::BLACK.with_alpha(alpha)));
}

/// Combien de temps le nom du niveau cache reste affiche.
const WELCOME: f32 = 2.8;

#[derive(Component)]
pub struct Welcome;

#[derive(Component)]
pub struct WelcomeTitle;

#[derive(Component)]
pub struct WelcomeName;

pub fn spawn_welcome(mut commands: Commands, ui: Res<UiArt>) {
    commands
        .spawn((
            Welcome,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                top: Val::Percent(22.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            line.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(6.0),
                    padding: UiRect::axes(Val::Px(32.0), Val::Px(14.0)),
                    ..default()
                },
                pad_bar(&ui),
            ))
            .with_children(|tag| {
                let gold = Color::srgb(1.0, 0.81, 0.2);
                let title = tr("Niveau caché !", "Hidden level!");
                tag.spawn((WelcomeTitle, label(title, MEDIUM, gold)));
                tag.spawn((WelcomeName, label("", BIG, Color::WHITE)));
            });
        });
}

/// A l'arrivee dans un niveau cache, son nom s'affiche. A la sortie, la coupe
/// gagnee.
#[allow(clippy::too_many_arguments)]
pub fn draw_welcome(
    time: Res<Time>,
    level: Res<Level>,
    hero: Single<&Transform, With<Player>>,
    mut won: MessageReader<CupWon>,
    // Le temps qui reste, s'il est dedans, et si c'est une coupe.
    (mut left, mut inside, mut prize): (Local<f32>, Local<bool>, Local<bool>),
    mut tag: Single<&mut Node, With<Welcome>>,
    mut title: Single<&mut Text, (With<WelcomeTitle>, Without<WelcomeName>)>,
    mut name: Single<&mut Text, With<WelcomeName>>,
) {
    let hidden = level.hidden_at(hero.translation.x);
    let entered = hidden.filter(|_| !*inside);
    *inside = hidden.is_some();
    if let Some(hidden) = entered {
        (*left, *prize) = (WELCOME, false);
        // La langue a pu changer.
        title.0 = tr("Niveau caché !", "Hidden level!").into();
        name.0 = hidden.name().into();
    }
    if let Some(CupWon { cup, step }) = won.read().last() {
        (*left, *prize) = (WELCOME, true);
        title.0 = match cup {
            Cup::Bronze => tr("Coupe de bronze !", "Bronze cup!"),
            Cup::Silver => tr("Coupe d'argent !", "Silver cup!"),
            Cup::Gold => tr("Coupe d'or !", "Gold cup!"),
        }
        .into();
        if *step {
            name.0 = tr("Une marche du podium est gagnée", "A podium step is yours").into();
        } else if let Some(hidden) = &level.hidden {
            name.0 = hidden.name().into();
        }
    }
    *left -= time.delta_secs();
    let shown = *left > 0.0 && (*inside || *prize);
    let display = if shown { Display::Flex } else { Display::None };
    if tag.display != display {
        tag.display = display;
    }
}

/// Un petit eclat les trahit.
pub fn glint_pipes(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    hero: Single<&Transform, With<Player>>,
    mut clock: Local<f32>,
    mut count: Local<u32>,
) {
    *clock += time.delta_secs();
    if *clock < GLINT_EVERY {
        return;
    }
    (*clock, *count) = (0.0, *count + 1);
    let side = [-14.0, 9.0, -3.0, 16.0][*count as usize % 4];
    let hero = hero.translation.truncate();
    let places = level.pipes.iter().flat_map(|&(a, b)| [a, b]);
    // Pas devant son visage.
    for place in places.filter(|place| place.distance(hero) > 2.0 * TILE) {
        let toss = Toss {
            velocity: Vec2::Y * 34.0,
            gravity: 0.0,
            life: 0.8,
        };
        let from = place + Vec2::new(side, -8.0);
        throw(&mut commands, from, Bit::Twinkle, Color::WHITE, toss);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        level::Levels,
        player::{Input, advance},
    };

    const DT: f32 = 1.0 / 60.0;

    /// Dans chaque niveau, on descend par chaque bout et on arrive a l'autre.
    #[test]
    fn every_pipe_leads_to_its_other_end() {
        let levels = Levels::load();
        let mut count = 0;
        for (number, _) in levels.all() {
            let file = levels.get(number).unwrap();
            let level = Level::new(file);
            let (outside, inside) = MOUTHS;
            assert_eq!(file.count(&[outside]), file.count(&[inside]), "{number}");
            for &(a, b) in &level.pipes {
                count += 1;
                // Une salle sous le sol, ou un niveau cache.
                let hidden = level.hidden_at(b.x).is_some();
                assert!(a.y > 0.0 && !level.is_apart(a.x), "{number}");
                assert!(hidden != level.in_cellar(b, false), "{number}");
                for (from, to) in [(a, b), (b, a)] {
                    let mut player = Player::default();
                    let (mut position, mut velocity) = (from + Vec2::X * 8.0, Vec2::ZERO);
                    let mut touched = level.touched.clone();
                    let mut crossed = 0;
                    for frame in 0..90 {
                        let input = Input {
                            down: frame == 20,
                            ..default()
                        };
                        let moved = advance(
                            &mut player,
                            &mut position,
                            &mut velocity,
                            input,
                            &level,
                            &mut touched,
                            0.0,
                            DT,
                        );
                        crossed += usize::from(moved.teleported);
                    }
                    assert!(player.trip.is_none() && player.grounded, "{number}");
                    assert_eq!(crossed, 1, "{number}");
                    assert!(position.distance(to) < 2.0, "{number} : {position} {to}");
                }
            }
        }
        assert!(count > 0);
    }

    #[test]
    fn he_is_hidden_when_he_crosses() {
        let mut trip = Trip::new(Vec2::ZERO, Vec2::X * 500.0);
        let mut crossed = 0;
        while !trip.is_over() {
            let (place, now) = trip.advance(DT);
            // Sous le bord, il est toujours mince.
            assert!(place.y == 0.0 || trip.squeeze() == 1.0);
            if now {
                assert!(place.x == 500.0 && place.y < -0.9 * DEPTH);
                crossed += 1;
            }
        }
        assert_eq!(crossed, 1);
    }
}
