//! Regles : pieces, vies, victoire et redemarrage.

use bevy::prelude::*;

use crate::{
    access::{Notice, What},
    achievements::Feat,
    art::Art,
    bits::Remains,
    chameleon::Loot,
    chatter::Snail,
    checkpoint::Banner,
    debug::Debug,
    difficulty::Difficulty,
    enemy::{Contact, Enemy, Look, squash},
    finish::Finale,
    gift::Emerging,
    hazard::Trap,
    hero::{Death, respawn},
    item::{GEM_VALUE, Item, STAR_TIME},
    lesson::Lesson,
    level::{BOTTOM, CUSTOM, Level, spawn_level},
    medal::{self, Fresh, Taken},
    memoir::Manner,
    particles::{egg_shell, float_gain, float_loss, ice_shards, leaves, sparkle},
    physics::{TILE, Velocity, overlaps},
    plant::spit_burns,
    player::{INVINCIBLE_TIME, MAX_DASHES, PLAYER_SIZE, Player, SPRING_SPEED},
    power::{RING_TIME, SHOTS},
    save::Save,
    settings::Settings,
    sound::Sfx,
    tanuki::{Tanuki, hatch},
    tide,
    times::{HitStop, LevelTime},
    wolf::body,
};

#[derive(PartialEq, Clone, Copy, Default)]
pub enum Status {
    #[default]
    Playing,
    /// Il a touche le drapeau : la scene de fin se joue (voir finish.rs).
    Finale,
    Won,
    Lost,
}

#[derive(Resource)]
pub struct Game {
    /// Numero du niveau en cours (1 = 1.json).
    pub level: usize,
    pub coins: u32,
    /// Pieces en arrivant dans ce niveau, rendues si on le recommence.
    start_coins: u32,
    /// Celles gagnees en glissant : en plus de toutes celles du niveau.
    bonus: u32,
    pub lives: u32,
    /// Celle du debut de ce niveau.
    pub difficulty: Difficulty,
    /// Grosses pieces prises : gardees seulement si on finit le niveau.
    pub medals: Taken,
    /// La derniere prise, et quand.
    pub fresh: Option<Fresh>,
    /// Aucune vie perdue dans ce niveau.
    pub unhurt: bool,
    /// Comment il s'y prend, pour le carnet (voir memoir.rs).
    pub manner: Manner,
    /// Niveau rejoue depuis la carte : il ne doit pas faire reculer la
    /// sauvegarde.
    pub free: bool,
    /// Le menu de debug a triche dans ce niveau, meme un instant : ni temps,
    /// ni pieces, ni succes, ni sauvegarde.
    pub debugged: bool,
    pub status: Status,
}

impl Default for Game {
    fn default() -> Self {
        Self::at_level(1, 0)
    }
}

impl Game {
    /// Debut d'un niveau : on a toujours toutes ses vies.
    pub fn at_level(level: usize, coins: u32) -> Self {
        Self {
            level,
            coins,
            start_coins: coins,
            bonus: 0,
            lives: Difficulty::default().lives(),
            difficulty: Difficulty::default(),
            medals: Taken::default(),
            fresh: None,
            unhurt: true,
            manner: Manner::default(),
            free: false,
            debugged: false,
            status: Status::Playing,
        }
    }

    /// Le meme niveau, a cette difficulte. Seulement avant de le commencer.
    pub fn on(self, difficulty: Difficulty) -> Self {
        Self {
            difficulty,
            lives: difficulty.lives(),
            ..self
        }
    }

    /// Un niveau choisi sur la carte. Celui ou la partie en est la continue ;
    /// les autres sont rejoues a part. `started` : le premier niveau a deja ete
    /// fini, on ne recommence pas l'aventure sans le vouloir.
    pub fn from_map(level: usize, save: Option<&Save>, started: bool) -> Self {
        match save {
            Some(save) if save.level == level => Self::at_level(level, save.coins),
            None if level == 1 && !started => Self::default(),
            _ => Self::from_selection(level),
        }
    }

    fn from_selection(level: usize) -> Self {
        Self {
            free: true,
            ..Self::at_level(level, 0)
        }
    }

    /// Un changement de difficulte compte a partir d'ici.
    pub fn restart_level(&mut self, difficulty: Difficulty) {
        *self = Self {
            free: self.free,
            // Le niveau a pu etre lance depuis le menu de debug.
            debugged: self.debugged,
            ..Self::at_level(self.level, self.start_coins).on(difficulty)
        };
    }

    /// Compte-t-il pour les succes et les statistiques ? Ni avec le menu
    /// de debug, ni dans un niveau du joueur : ce serait trop facile.
    pub fn counts(&self) -> bool {
        !self.debugged && self.level < CUSTOM
    }

    pub fn add_bonus(&mut self, coins: u32) {
        self.coins += coins;
        self.bonus += coins;
    }

    /// Une piece de moins, si on en a gagne dans ce niveau. Dit si c'etait un
    /// bonus, pour la rendre telle quelle.
    pub fn lose_coin(&mut self) -> Option<bool> {
        if self.level_coins() == 0 {
            return None;
        }
        let bonus = self.bonus > 0;
        self.coins -= 1;
        self.bonus -= u32::from(bonus);
        Some(bonus)
    }

    pub fn regain_coin(&mut self, bonus: bool) {
        self.coins += 1;
        self.bonus += u32::from(bonus);
    }

    /// Les pieces du niveau trouvees, sans celles gagnees en battant des ennemis.
    pub fn found_coins(&self) -> u32 {
        self.level_coins() - self.bonus
    }

    /// Pieces gagnees dans le niveau en cours.
    pub fn level_coins(&self) -> u32 {
        self.coins - self.start_coins
    }
}

/// Invincible (voir debug.rs) : le heros ressort du trou d'un grand bond, ou passe
/// au-dessus du mur qui l'ecrase.
fn leap_out(level: &Level, position: &mut Vec3, velocity: &mut Vec2, player: &mut Player) {
    let column = (position.x / TILE).floor() as i32;
    let free = (2..level.height).find(|&y| {
        // L'ecran qui avance le pousse aussitot dans la colonne suivante.
        let columns = column..=column + i32::from(level.scroll.is_some());
        columns
            .into_iter()
            .all(|x| !level.is_solid(IVec2::new(x, y)))
    });
    match free {
        Some(y) => position.y = (y as f32 + 0.5) * TILE,
        None => *position = level.spawn.extend(position.z),
    }
    *velocity = Vec2::new(0.0, SPRING_SPEED);
    player.launched = true;
    player.pound = None;
    player.dash = 0.0;
}

pub fn restart(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    mut game: ResMut<Game>,
) {
    if !keys.just_pressed(KeyCode::KeyR) || game.status == Status::Finale {
        return;
    }
    game.restart_level(settings.difficulty);
    commands.insert_resource(Lesson::default());
    commands.run_system_cached(spawn_level);
}

/// Un ennemi ecrase : des pieces, et une note de plus en plus haute.
fn reward(
    commands: &mut Commands,
    game: &mut Game,
    player: &mut Player,
    place: Vec2,
    sfx: &mut MessageWriter<Sfx>,
) {
    let (rank, coins) = player.stomp();
    game.add_bonus(coins);
    float_gain(commands, place, coins);
    sfx.write(Sfx::Combo(rank));
}

/// La grosse piece sauvee, a cote de lui : au-dessus, sa bulle la cacherait.
const BESIDE: Vec2 = Vec2::new(3.2 * TILE, 0.5 * TILE);

#[allow(clippy::too_many_arguments)]
pub fn interactions(
    mut commands: Commands,
    mut game: ResMut<Game>,
    time: Res<LevelTime>,
    debug: Res<Debug>,
    settings: Res<Settings>,
    mut level: ResMut<Level>,
    player: Single<(&mut Transform, &mut Velocity, &mut Player)>,
    mut items: Query<
        (Entity, &Transform, &Item, Option<&mut Banner>),
        (Without<Player>, Without<Enemy>, Without<Emerging>),
    >,
    mut enemies: Query<(Entity, &mut Enemy, &Look, &mut Sprite), Without<Player>>,
    mut sfx: MessageWriter<Sfx>,
    mut feats: MessageWriter<Feat>,
    mut stop: ResMut<HitStop>,
    art: Res<Art>,
    mut tanukis: Query<&mut Tanuki>,
    mut notices: MessageWriter<Notice>,
    snails: Query<&Snail>,
) {
    if game.status != Status::Playing {
        return;
    }
    let (mut transform, mut velocity, mut player) = player.into_inner();
    if player.death.is_some() {
        return;
    }
    let position = transform.translation.truncate();
    let (center, size) = body(&player, &level, position);

    for (entity, place, item, banner) in &mut items {
        let place = place.translation.truncate();
        if !overlaps(center, size, place, item.size()) {
            continue;
        }
        if *item == Item::Checkpoint {
            // Il reste en place : on ne le prend qu'une fois.
            if level.spawn != place {
                level.spawn = place;
                if let Some(mut banner) = banner {
                    banner.raise();
                }
                sparkle(&mut commands, place + Vec2::new(24.0, 20.0), *item);
                commands.entity(entity).remove::<Item>();
                sfx.write(item.sound());
                notices.write(Notice::new(What::Finds(*item)));
            }
            continue;
        }
        if *item == Item::Flame && player.dashes == MAX_DASHES {
            continue; // elle attend qu'il en ait besoin
        }
        let again = *item == Item::Moon && player.wolf;
        if player.deserves_boost(*item) {
            player.start_boost(*item);
        }
        match item {
            Item::Coin => game.coins += 1,
            Item::Gem => game.coins += GEM_VALUE,
            Item::Medal(index) => {
                game.medals[*index] = true;
                game.fresh = Some(Fresh::new(*index, place, time.seconds()));
            }
            Item::Heart if game.lives < game.difficulty.lives() => game.lives += 1,
            Item::Heart => game.coins += GEM_VALUE,
            Item::Star => player.star = STAR_TIME,
            Item::Wings => player.wings = true,
            Item::Bubble => player.bubble = true,
            Item::Flame => player.dashes += 1,
            Item::Fox => player.shots = SHOTS,
            Item::Ring => player.ring = RING_TIME,
            Item::Thunder => player.thunder = true,
            // Deja loup : elle vaut une gemme.
            Item::Moon if again => game.add_bonus(GEM_VALUE),
            Item::Moon => player.become_wolf(),
            Item::Egg => {
                egg_shell(&mut commands, place);
                hatch(&mut commands, &art, place);
            }
            Item::Checkpoint => {}
        }
        commands.entity(entity).despawn();
        sparkle(&mut commands, place, *item);
        sfx.write(if again { Sfx::Gem } else { item.sound() });
        // Les pieces sont partout.
        if *item != Item::Coin {
            notices.write(Notice::new(What::Finds(*item)));
        }
    }

    // Rien ne protege d'une chute, et seule l'etoile protege de la lave...
    let fell = position.y < BOTTOM;
    let mut dead = false;
    // ... alors qu'une bulle, par exemple, protege d'un coup.
    let mut hurt = false;
    let mut burning = false;

    player.end_chain(level.swims(position));
    // Son elan d'avant le rebond : il peut en ecraser deux d'un coup.
    let fall = velocity.0;
    let big = body(&player, &level, position);
    for (entity, mut enemy, look, mut sprite) in &mut enemies {
        let Some(mut contact) = enemy.meet(position, big, fall) else {
            continue;
        };
        if player.mount && contact == Contact::Body && enemy.crushed_by(position, fall) {
            contact = Contact::Stomp;
            feats.write(Feat::Crush);
        }
        if contact == Contact::Kick {
            enemy.kick(position);
            sfx.write(Sfx::Shell);
            continue;
        }
        if contact == Contact::Tongue {
            // Ni l'etoile, ni un heros qui vient d'etre touche.
            if player.is_safe() {
                continue;
            }
            let Some(loot) = Loot::steal(&mut game, &mut player) else {
                enemy.miss();
                continue;
            };
            enemy.snatch();
            commands.entity(entity).insert(loot);
            notices.write(Notice::new(What::Robbed));
            float_loss(&mut commands, position, loot.loss());
            continue;
        }
        if contact == Contact::Catch {
            squash(&mut commands, entity, look, &mut sprite);
            feats.write(Feat::Enemy);
            sfx.write(Sfx::Stomp);
            stop.hit();
            continue;
        }
        let charging = player.is_charging();
        if charging && contact == Contact::Boulder {
            // Un dash la brise.
            enemy.boulder = None;
            stop.hit();
            continue;
        }
        let stomp = contact == Contact::Stomp;
        if stomp || (charging && contact == Contact::Body) {
            // Une charge le bat toujours ; un simple saut, pas forcement.
            if charging || enemy.take_stomp(position) {
                squash(&mut commands, entity, look, &mut sprite);
                feats.write(Feat::Enemy);
                feats.write_batch(enemy.is_rover().then_some(Feat::Rover));
                if player.gliding {
                    let coins = player.strike();
                    game.add_bonus(coins);
                    float_gain(&mut commands, position, coins);
                    feats.write(Feat::Strike(coins));
                    sfx.write(Sfx::Combo(coins));
                } else if stomp {
                    reward(&mut commands, &mut game, &mut player, position, &mut sfx);
                }
            } else if enemy.is_tough() {
                // Seulement cabosse.
                Remains::of(enemy.kind, level.theme).scatter(&mut commands, enemy.position, 4);
            }
            // En glissant, il file droit sur le suivant.
            if stomp && !player.gliding {
                velocity.0.y = player.bounce();
            }
            sfx.write(Sfx::Stomp);
            stop.hit();
        } else {
            hurt = true;
        }
    }

    let now = time.seconds();
    let mut broken = None;
    for hazard in &level.hazards {
        if let Some((center, size)) = hazard.area(now)
            && overlaps(position, PLAYER_SIZE, center, size)
            && !level.is_shattered(hazard, now)
        {
            if hazard.breakable() {
                let stomp = velocity.0.y < 0.0 && position.y > center.y + 8.0;
                let charging = player.is_charging();
                if stomp || charging {
                    if stomp {
                        velocity.0.y = player.bounce();
                    }
                    if stomp && hazard.is_piranha() {
                        reward(&mut commands, &mut game, &mut player, position, &mut sfx);
                    }
                    broken = Some((*hazard, center));
                    continue;
                }
            }
            burning |= hazard.burns();
            if hazard.always() {
                let grinds = hazard.trap == Trap::Grinder;
                let what = if grinds { What::Grinder } else { What::Lava };
                notices.write(Notice::new(what));
                // Seule l'etoile laisse marcher dans la lave.
                dead |= player.star <= 0.0;
            } else {
                hurt = true;
            }
        }
    }

    if tide::burns_hero(&level.tides, position) {
        notices.write(Notice::new(What::Lava));
        burning = true;
        dead |= player.star <= 0.0;
    }

    let ghosts = &level.ghosts;
    let mut areas = ghosts.iter().filter_map(|ghost| ghost.area());
    hurt |= areas.any(|(center, size)| overlaps(position, PLAYER_SIZE, center, size));

    let mut areas = level.icicles.iter().filter_map(|icicle| icicle.area());
    hurt |= areas.any(|(center, size)| overlaps(position, PLAYER_SIZE, center, size));

    hurt |= level.mines.iter().any(|mine| mine.hurts(position, 0.0));

    let charging = player.is_charging();
    let touches = |area: Option<(Vec2, Vec2)>| {
        area.is_some_and(|(center, size)| overlaps(position, PLAYER_SIZE, center, size))
    };
    let burns = spit_burns(level.theme);
    let theme = level.theme;
    for plant in &mut level.plants {
        // Le loup lance la croque avant qu'elle ne le touche.
        let bitten = plant.area();
        if charging && bitten.is_some_and(|(center, size)| overlaps(big.0, big.1, center, size))
            || touches(bitten)
        {
            if charging {
                leaves(&mut commands, plant.defeat(), plant.colors(theme));
                stop.hit();
                feats.write(Feat::Enemy);
                sfx.write(Sfx::Stomp);
            } else {
                hurt = true;
            }
        }
        if touches(plant.fire_area()) {
            hurt = true;
            burning |= burns;
        }
    }

    if let Some((hazard, place)) = broken {
        level.shatter(hazard.home, now);
        stop.hit();
        if hazard.is_piranha() {
            Remains::of_piranha().scatter(&mut commands, place, 9);
            feats.write(Feat::Enemy);
            sfx.write(Sfx::Stomp);
        } else {
            ice_shards(&mut commands, place);
            sfx.write(Sfx::Shatter);
        }
    }

    if let Some(boss) = &mut level.boss {
        let bounce = velocity.0.y;
        hurt |= boss.strike(position, &mut velocity.0, &mut player);
        if velocity.0.y != bounce {
            if boss.is_dying() {
                stop.last_blow();
            } else {
                stop.hit();
            }
            sfx.write(Sfx::Stomp);
        }
    }

    // Les coups seulement : la lave et les trous restent ce qu'ils sont.
    hurt &= !snails.iter().any(|snail| snail.shelters(position));

    // L'aide compte comme un coup recu : il n'a pas fini sans etre touche.
    game.unhurt &= !settings.shield;
    if debug.is_untouchable() || settings.shield {
        (hurt, dead) = (false, false);
        if fell || player.crushed {
            player.crushed = false;
            leap_out(
                &level,
                &mut transform.translation,
                &mut velocity.0,
                &mut player,
            );
            sfx.write(Sfx::Boing);
            return;
        }
    }

    if hurt && !player.is_safe() {
        if player.bubble {
            player.lose_bubble();
            player.invincible = INVINCIBLE_TIME;
            sfx.write(Sfx::Unshield);
        } else if player.mount {
            // Le tanuki prend le coup, et s'enfuit.
            player.hop_off();
            player.invincible = INVINCIBLE_TIME;
            for mut tanuki in tanukis.iter_mut().filter(|tanuki| tanuki.is_ridden()) {
                tanuki.scare(position, !player.facing_left);
            }
            velocity.0.y = velocity.0.y.max(300.0);
            sfx.write(Sfx::Yelp);
        } else if player.wolf {
            // Il redevient renard, sans perdre de vie.
            player.become_fox();
            player.invincible = INVINCIBLE_TIME;
            sfx.write(Sfx::Unshield);
        } else {
            dead = true;
        }
    }

    // Rien ne protege non plus du bord de l'ecran.
    dead |= player.crushed;
    if dead || fell {
        (player.morph, player.boost) = (None, None);
        game.lives -= 1;
        game.unhurt = false;
        feats.write(Feat::Death { fell });
        if burning && !fell {
            feats.write(Feat::Burn);
        }
        // Au dernier coeur, le son de la defaite suffit.
        if game.lives > 0 {
            sfx.write(Sfx::Hurt);
        }
        if !fell {
            player.death = Some(Death::new(burning));
        } else if game.lives == 0 {
            game.status = Status::Lost;
        } else {
            // Au fond d'un trou, il n'y a rien a montrer.
            let now = time.seconds();
            respawn(&mut level, now, &mut transform, &mut velocity, &mut player);
            player.bubble = game.difficulty.gives_bubble();
        }
        // Il a encore des vies : sa grosse piece n'est pas perdue. Apres une
        // chute, on la voit a cote de l'endroit ou il reapparait.
        let fresh = game.fresh.take().filter(|_| game.lives > 0);
        if let Some(fresh) = fresh.filter(|fresh| fresh.is_recent(time.seconds())) {
            let place = if fell {
                level.spawn + BESIDE
            } else {
                fresh.place
            };
            medal::rescue(&mut commands, &art, fresh.index, place);
        }
    } else if !debug.is_flying() && level.is_won(position) {
        game.status = Status::Finale;
        // Plus rien ne le gene pendant la scene.
        (player.dash, player.pound, player.sliding) = (0.0, None, false);
        (player.rampage, player.invincible) = (false, 0.0);
        player.finale = Some(Finale::new(position));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Changer de difficulte en jeu compte quand on recommence.
    #[test]
    fn difficulty_sets_the_lives() {
        let mut game = Game::at_level(3, 40).on(Difficulty::Hard);
        assert_eq!((game.lives, game.coins), (2, 40));
        game.lives = 1;
        game.restart_level(Difficulty::Easy);
        assert_eq!((game.level, game.lives, game.coins), (3, 5, 40));
        assert_eq!(game.difficulty, Difficulty::Easy);
    }

    #[test]
    fn custom_levels_earn_nothing() {
        assert!(Game::at_level(1, 0).counts());
        let mut game = Game::at_level(CUSTOM, 0);
        assert!(!game.counts());
        game.restart_level(Difficulty::Easy);
        assert!(!game.counts());
    }

    /// Recommencer n'efface pas la triche : le niveau a pu etre ouvert avec.
    #[test]
    fn a_debugged_level_never_counts() {
        let mut game = Game::at_level(9, 0);
        game.debugged = true;
        game.restart_level(Difficulty::Easy);
        assert!(!game.counts());
        assert!(Game::at_level(9, 0).counts());
    }

    /// Le combo ne remplace pas une piece oubliee dans le niveau.
    #[test]
    fn slide_coins_are_a_bonus() {
        let mut game = Game::at_level(1, 40);
        game.coins += 5;
        game.add_bonus(3);
        assert_eq!((game.level_coins(), game.found_coins()), (8, 5));
        game.restart_level(Difficulty::Easy);
        assert_eq!((game.coins, game.found_coins()), (40, 0));
    }

    /// Passer par la carte ne coupe pas la partie en cours.
    #[test]
    fn the_map_continues_the_saved_game() {
        let save = Save {
            level: 5,
            coins: 80,
        };
        let game = Game::from_map(5, Some(&save), true);
        assert!(!game.free && game.coins == 80 && game.level_coins() == 0);
        let game = Game::from_map(2, Some(&save), true);
        assert!(game.free && game.coins == 0);
        // Tout premier niveau, puis une partie deja finie.
        assert!(!Game::from_map(1, None, false).free);
        assert!(Game::from_map(1, None, true).free);
        assert!(Game::from_map(4, None, true).free);
    }
}
