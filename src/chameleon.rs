//! Le cameleon chapardeur : camoufle contre un mur, il suit le heros des yeux,
//! puis lui vole une piece ou un pouvoir d'un coup de langue, et s'enfuit. Le
//! rattraper, ou le battre de n'importe quelle facon, rend le butin. Ses
//! mouvements sont dans enemy.rs. Ses images : generate_chameleon.py.

use bevy::prelude::*;

use crate::{
    access::{Notice, What},
    art::Art,
    enemy::Enemy,
    game::Game,
    item::Item,
    lang::tr,
    level::{Level, LevelEntity},
    particles::{float_gain, sparkle},
    physics::step,
    player::Player,
    sound::Sfx,
};

/// Son symbole en memoire. Dans les fichiers, '¶' (voir note.rs).
pub const CHAMELEON: char = '\u{15}';

/// Ce qu'il a vole, sur lui jusqu'a ce qu'on le batte.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Loot {
    /// Une piece ; gagnee sur un ennemi, elle ne compte pas parmi celles du
    /// niveau.
    Coin {
        bonus: bool,
    },
    /// Tous ses feux de renard.
    Fires(u32),
    Bubble,
}

impl Loot {
    /// Un petit objet s'il en a un, sinon une piece. Rien s'il n'a rien.
    pub fn steal(game: &mut Game, player: &mut Player) -> Option<Self> {
        if player.shots > 0 {
            return Some(Self::Fires(std::mem::take(&mut player.shots)));
        }
        if std::mem::take(&mut player.bubble) {
            return Some(Self::Bubble);
        }
        game.lose_coin().map(|bonus| Self::Coin { bonus })
    }

    fn give_back(self, game: &mut Game, player: &mut Player) {
        match self {
            Self::Coin { bonus } => game.regain_coin(bonus),
            Self::Fires(shots) => player.shots = player.shots.max(shots),
            Self::Bubble => player.bubble = true,
        }
    }

    /// Ce qui s'affiche au-dessus du heros.
    pub fn loss(self) -> &'static str {
        match self {
            Self::Coin { .. } => "-1",
            _ => tr("Volé !", "Stolen!"),
        }
    }

    fn item(self) -> Item {
        match self {
            Self::Coin { .. } => Item::Coin,
            Self::Fires(_) => Item::Fox,
            Self::Bubble => Item::Bubble,
        }
    }
}

/// Pour la peine : en plus de ce qu'il avait pris.
const REWARD: u32 = 2;

/// Battu, il n'a plus son `Enemy` mais encore son butin.
#[allow(clippy::type_complexity)]
pub fn return_loot(
    mut commands: Commands,
    mut game: ResMut<Game>,
    hero: Single<(&Transform, &mut Player)>,
    beaten: Query<(Entity, &Loot), Without<Enemy>>,
    mut sfx: MessageWriter<Sfx>,
    mut notices: MessageWriter<Notice>,
) {
    let (place, mut player) = hero.into_inner();
    for (thief, loot) in &beaten {
        loot.give_back(&mut game, &mut player);
        game.add_bonus(REWARD);
        let hero = place.translation.truncate();
        let coins = REWARD + u32::from(matches!(loot, Loot::Coin { .. }));
        float_gain(&mut commands, hero, coins);
        sparkle(&mut commands, hero, loot.item());
        sfx.write(Sfx::Gem);
        notices.write(Notice::new(What::Recovers));
        commands.entity(thief).remove::<Loot>();
    }
}

/// Ce qu'il emporte, au-dessus de lui : meme camoufle, ca le trahit.
#[derive(Component)]
pub struct LootSprite(Entity);

pub fn show_loot(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    level: Res<Level>,
    fresh: Query<(Entity, &Loot), Added<Loot>>,
    thieves: Query<&Enemy, With<Loot>>,
    mut sprites: Query<(Entity, &LootSprite, &mut Transform)>,
) {
    for (thief, loot) in &fresh {
        let mut sprite = loot.item().sprite(&art, level.theme);
        let size = sprite.custom_size.unwrap_or(Vec2::splat(32.0));
        sprite.custom_size = Some(size * (22.0 / size.max_element()));
        commands.spawn((
            LevelEntity,
            LootSprite(thief),
            sprite,
            Transform::from_xyz(0.0, -1000.0, 2.4),
        ));
    }
    for (entity, owner, mut transform) in &mut sprites {
        let Ok(thief) = thieves.get(owner.0) else {
            commands.entity(entity).despawn();
            continue;
        };
        let bob = 2.0 * (time.elapsed_secs() * 6.0).sin();
        let place = thief.position + Vec2::Y * (42.0 + bob);
        transform.translation = place.extend(2.4);
    }
}

/// Un morceau de sa langue, dessine pour une seule image.
#[derive(Component)]
pub struct TongueSprite;

const EDGE: Color = Color::srgb(0.14, 0.10, 0.16);
const PINK: Color = Color::srgb(1.0, 0.45, 0.55);

pub fn show_tongues(
    mut commands: Commands,
    time: Res<Time>,
    enemies: Query<&Enemy>,
    old: Query<Entity, With<TongueSprite>>,
) {
    if step(&time) <= 0.0 {
        return; // en pause, elle reste en l'air
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    for (root, tip) in enemies.iter().filter_map(Enemy::tongue) {
        let way = tip - root;
        let turn = Quat::from_rotation_z(way.to_angle());
        let mut piece = |place: Vec2, size: Vec2, color: Color, depth: f32| {
            commands.spawn((
                LevelEntity,
                TongueSprite,
                Sprite::from_color(color, size),
                Transform::from_translation(place.extend(depth)).with_rotation(turn),
            ));
        };
        let middle = root + way / 2.0;
        piece(middle, Vec2::new(way.length(), 8.0), EDGE, 2.31);
        piece(tip, Vec2::new(16.0, 16.0), EDGE, 2.32);
        piece(middle, Vec2::new(way.length(), 4.0), PINK, 2.33);
        piece(tip, Vec2::new(12.0, 12.0), PINK, 2.34);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        enemy::Contact,
        level::LevelFile,
        physics::TILE,
        player::{PLAYER_SIZE, RUN_SPEED},
    };

    const DT: f32 = 1.0 / 60.0;

    /// Un sol de 60 cases, un mur de trois cases colonne 31, et lui contre.
    fn scene() -> (Level, Enemy) {
        let mut file = LevelFile::blank("Essai".into());
        for y in 2..5 {
            file.paint(IVec2::new(31, y), '#').unwrap();
        }
        file.paint(IVec2::new(30, 3), CHAMELEON).unwrap();
        let level = Level::new(&file);
        let thief = level.enemies[0].clone();
        (level, thief)
    }

    fn feet(tiles: f32) -> Vec2 {
        Vec2::new(tiles * TILE, 2.0 * TILE + PLAYER_SIZE.y / 2.0)
    }

    /// De loin, il attend, accroche a son mur.
    #[test]
    fn it_waits_on_its_wall() {
        let (level, mut thief) = scene();
        let start = thief.position;
        (0..300).for_each(|_| thief.act(feet(20.0), &level, DT));
        assert!(thief.is_camouflaged() && thief.position == start && thief.faces_left());
    }

    /// Il previent, puis sa langue touche un heros immobile, mais pas celui qui
    /// s'est eloigne.
    #[test]
    fn its_tongue_can_be_dodged() {
        for (away, caught) in [(0.0, true), (6.0, false)] {
            let (level, mut thief) = scene();
            let mut warned = 0;
            while thief.tongue().is_none() {
                thief.act(feet(27.0), &level, DT);
                warned += 1;
                assert!(warned < 120);
            }
            assert!(warned as f32 * DT > 0.45, "{warned}");
            let hero = feet(27.0 - away);
            let hit = (0..40).any(|_| {
                thief.act(hero, &level, DT);
                thief.contact(hero, Vec2::ZERO) == Some(Contact::Tongue)
            });
            assert_eq!(hit, caught);
            assert!(caught || thief.is_camouflaged());
        }
    }

    /// Il passe par-dessus son mur, puis un heros qui court le rattrape.
    #[test]
    fn it_climbs_away_but_can_be_caught() {
        let (level, mut thief) = scene();
        thief.act(feet(27.0), &level, DT);
        thief.snatch();
        (0..90).for_each(|_| thief.act(feet(27.0), &level, DT));
        assert!(
            thief.position.x > 32.0 * TILE,
            "{}",
            thief.position.x / TILE
        );
        let mut hero = feet(33.0);
        let caught = (0..240).any(|_| {
            hero.x += RUN_SPEED * DT;
            thief.act(hero, &level, DT);
            thief.contact(hero, Vec2::ZERO) == Some(Contact::Catch)
        });
        assert!(caught);
    }

    /// De la lave derriere son mur : il reste en haut, ou on peut l'attraper.
    #[test]
    fn it_never_enters_lava() {
        let mut file = LevelFile::blank("Essai".into());
        for y in 2..5 {
            file.paint(IVec2::new(31, y), '#').unwrap();
        }
        for x in 32..36 {
            file.paint(IVec2::new(x, 2), 'L').unwrap();
        }
        file.paint(IVec2::new(30, 3), CHAMELEON).unwrap();
        let level = Level::new(&file);
        let mut thief = level.enemies[0].clone();
        thief.snatch();
        (0..300).for_each(|_| thief.act(feet(28.0), &level, DT));
        assert!(thief.position.y > 5.0 * TILE && !thief.is_camouflaged());
    }

    /// Loin du heros, il se cache de nouveau, et ne vole plus.
    #[test]
    fn it_hides_again_with_its_loot() {
        let (level, mut thief) = scene();
        thief.snatch();
        (0..600).for_each(|_| thief.act(feet(28.0), &level, DT));
        assert!(thief.is_camouflaged());
        let near = thief.position - Vec2::X * 4.0 * TILE;
        (0..120).for_each(|_| thief.act(near, &level, DT));
        assert!(thief.is_camouflaged(), "ses poches sont pleines");
        let near = thief.position - Vec2::X * 3.0 * TILE;
        thief.act(near, &level, DT);
        assert!(!thief.is_camouflaged(), "demasque, il repart");
    }

    /// Tout est rendu, et les comptes du niveau sont justes.
    #[test]
    fn the_loot_comes_back() {
        let (mut game, mut player) = (Game::at_level(3, 40), Player::default());
        assert_eq!(
            Loot::steal(&mut game, &mut player),
            None,
            "pas les anciennes"
        );
        game.coins += 1;
        game.add_bonus(1);
        for bonus in [true, false] {
            let loot = Loot::steal(&mut game, &mut player);
            assert_eq!(loot, Some(Loot::Coin { bonus }));
        }
        assert_eq!((game.coins, game.found_coins()), (40, 0));
        Loot::Coin { bonus: true }.give_back(&mut game, &mut player);
        Loot::Coin { bonus: false }.give_back(&mut game, &mut player);
        assert_eq!((game.coins, game.found_coins()), (42, 1));
        player.shots = 4;
        player.bubble = true;
        let loot = Loot::steal(&mut game, &mut player).unwrap();
        assert_eq!(
            (loot, player.shots, player.bubble),
            (Loot::Fires(4), 0, true)
        );
        loot.give_back(&mut game, &mut player);
        assert_eq!(player.shots, 4);
    }
}
