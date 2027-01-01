//! L'ecran des reglages : des onglets, une liste d'options, et a gauche une
//! plaque qui explique celle qui est choisie. Le decor est dans
//! options/machine.rs.

mod machine;

use bevy::{
    prelude::*,
    ui_widgets::{
        Slider, SliderDragState, SliderPrecision, SliderRange, SliderThumb, SliderValue,
        TrackClick, ValueChange,
    },
    window::PrimaryWindow,
};

use machine::{MachinePlugin, Slots, add_vent, furnish, image};

use crate::{
    access::Subtitles,
    editor::{self, icon_image},
    gamepad::{Icon, Pad, PadIcon, icon_index, pad_icon, spawn_bars},
    graphics::{Choice, ColorFilter, Preset, Upscaler, render_size},
    keycap::{KeyCap, key_cap},
    lang::{Language, tr},
    menu::{Action, AppState, Hovered, Selection, add_image},
    settings::{GameKey, PadKey, Rebinding, Settings, Target},
    sound::Sfx,
    ui::{BIG, MEDIUM, MenuButton, SMALL, UiArt, button, framed, label},
};

/// Un reglage qu'on change avec gauche / droite.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Field {
    Language,
    Difficulty,
    PauseAway,
    Timer,
    Progress,
    Race,
    Chatter,
    Fullscreen,
    Resolution,
    Vsync,
    FpsLimit,
    Fps,
    Preset,
    Upscaler,
    Quality,
    Sharpness,
    AntiAliasing,
    Glow,
    Lights,
    Particles,
    Brightness,
    Contrast,
    Saturation,
    Crt,
    Vignette,
    Aberration,
    Grain,
    /// Le volume de tout le jeu.
    General,
    Music,
    Sfx,
    MuteAway,
    GameSpeed,
    AutoRun,
    FullJump,
    Gentle,
    Shield,
    Shake,
    Vibration,
    TextSize,
    Calm,
    Backdrop,
    Marks,
    ColorFilter,
    ColorStrength,
    Subtitles,
    SubtitleSize,
    TellPlayer,
    TellEnemies,
    TellBoss,
    TellDangers,
    TellWorld,
    TellSounds,
    Captions,
}

/// Les onglets de l'ecran des reglages.
#[derive(Resource, Clone, Copy, PartialEq, Debug, Default)]
pub enum Page {
    #[default]
    Game,
    Display,
    Graphics,
    Image,
    Sound,
    Keyboard,
    Gamepad,
    /// Pour voir, entendre et sentir le jeu autrement.
    Comfort,
    /// Ce qui se passe et ce qui s'entend, par ecrit.
    Subtitles,
    /// Pour y jouer plus facilement.
    Help,
}

impl Choice for Page {
    const ALL: &'static [Self] = &[
        Self::Game,
        Self::Display,
        Self::Graphics,
        Self::Image,
        Self::Sound,
        Self::Keyboard,
        Self::Gamepad,
        Self::Comfort,
        Self::Subtitles,
        Self::Help,
    ];
}

impl Page {
    fn name(self) -> &'static str {
        match self {
            Self::Game => tr("Jeu", "Game"),
            Self::Display => tr("Écran", "Display"),
            Self::Graphics => tr("Graphismes", "Graphics"),
            Self::Image => "Image",
            Self::Sound => tr("Son", "Sound"),
            Self::Keyboard => tr("Clavier", "Keyboard"),
            Self::Gamepad => tr("Manette", "Controller"),
            Self::Comfort => tr("Confort", "Comfort"),
            Self::Subtitles => tr("Sous-titres", "Subtitles"),
            Self::Help => tr("Aides", "Assists"),
        }
    }

    fn icon(self) -> usize {
        match self {
            Self::Game => editor::GEAR,
            Self::Display => editor::SCREEN,
            Self::Graphics => GAUGE,
            Self::Image => editor::BRUSH,
            Self::Sound => SPEAKER,
            Self::Keyboard => KEYBOARD,
            Self::Gamepad => GAMEPAD,
            Self::Comfort => editor::CHECK,
            Self::Subtitles => BUBBLE,
            Self::Help => HEART,
        }
    }

    /// Ses reglages, dans l'ordre. Le clavier et la manette ont des touches.
    fn fields(self) -> &'static [Field] {
        use Field::*;
        match self {
            Self::Game => &[
                Language, Difficulty, PauseAway, Timer, Progress, Race, Chatter,
            ],
            Self::Display => &[Fullscreen, Resolution, Vsync, FpsLimit, Fps],
            Self::Graphics => &[
                Preset,
                Upscaler,
                Quality,
                Sharpness,
                AntiAliasing,
                Glow,
                Lights,
                Particles,
            ],
            Self::Image => &[
                Brightness, Contrast, Saturation, Crt, Vignette, Aberration, Grain,
            ],
            Self::Sound => &[General, Music, Sfx, MuteAway],
            Self::Keyboard | Self::Gamepad => &[],
            Self::Comfort => &[
                TextSize,
                Calm,
                Backdrop,
                Marks,
                ColorFilter,
                ColorStrength,
                Shake,
                Vibration,
            ],
            Self::Subtitles => &[
                Subtitles,
                SubtitleSize,
                TellPlayer,
                TellEnemies,
                TellBoss,
                TellDangers,
                TellWorld,
                TellSounds,
                Captions,
            ],
            Self::Help => &[GameSpeed, AutoRun, FullJump, Gentle, Shield],
        }
    }

    fn targets(self) -> Vec<Target> {
        match self {
            Self::Keyboard => GameKey::ALL.map(Target::Key).to_vec(),
            Self::Gamepad => PadKey::ALL.map(Target::Pad).to_vec(),
            _ => Vec::new(),
        }
    }
}

/// Celui des vies.
const HEART: usize = 21;
// Les places de leurs icones dans editor_icons.png, apres celles des menus.
pub const KEYBOARD: usize = 46;
const GAMEPAD: usize = 47;
const SPEAKER: usize = 48;
const BUBBLE: usize = 49;
const SKULL: usize = 50;
const CORNERS: usize = 51;
const VSYNC: usize = 52;
const GAUGE: usize = 53;
const NOTE: usize = 54;
const BELL: usize = 55;
const LEFT: usize = 56;
const RIGHT: usize = 57;
const JUMP: usize = 58;
const POUND: usize = 59;
const FIRE: usize = 60;
const DOOR: usize = 61;
const PAUSE: usize = 62;
/// La derniere de l'image.
pub const JAWS: usize = 76;

impl Field {
    /// Regle avec une barre, de 0 a 100 %.
    fn is_slider(self) -> bool {
        Settings::default().slider_mut(self).is_some()
    }

    /// Sur la fiche : la sienne, ou celle de son onglet.
    fn icon(self) -> usize {
        match self {
            Self::Difficulty => SKULL,
            Self::Language | Self::Chatter => BUBBLE,
            Self::Fullscreen => CORNERS,
            Self::Resolution => editor::RULER,
            Self::Vsync => VSYNC,
            Self::Fps | Self::FpsLimit => GAUGE,
            Self::General => SPEAKER,
            Self::Music => NOTE,
            Self::Sfx => BELL,
            Self::PauseAway => PAUSE,
            Self::Vibration => GAMEPAD,
            Self::TextSize => BUBBLE,
            Self::AutoRun => RIGHT,
            Self::FullJump | Self::Gentle => JUMP,
            _ => Page::ALL
                .iter()
                .find(|page| page.fields().contains(&self))
                .map_or(editor::GEAR, |page| page.icon()),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Language => tr("Langue", "Language"),
            Self::Difficulty => tr("Difficulté", "Difficulty"),
            Self::PauseAway => tr("Pause en arrière-plan", "Pause in background"),
            Self::Timer => tr("Chronomètre", "Timer"),
            Self::Progress => tr("Barre d'avancement", "Progress bar"),
            Self::Race => tr("Fantôme de course", "Race ghost"),
            Self::Chatter => tr("Petites phrases", "Chatter"),
            Self::Fullscreen => tr("Plein écran", "Fullscreen"),
            Self::Resolution => tr("Taille de la fenêtre", "Window size"),
            Self::Vsync => tr("Synchro verticale", "V-Sync"),
            Self::FpsLimit => tr("Limite de FPS", "FPS limit"),
            Self::Fps => tr("Compteur de FPS", "FPS counter"),
            Self::Preset => tr("Qualité générale", "Overall quality"),
            Self::Upscaler => tr("Mise à l'échelle", "Upscaling"),
            Self::Quality => tr("Mode de l'échelle", "Upscaling mode"),
            Self::Sharpness => tr("Netteté FSR", "FSR sharpness"),
            Self::AntiAliasing => tr("Anticrénelage", "Anti-aliasing"),
            Self::Glow => tr("Lueurs (bloom)", "Bloom"),
            Self::Lights => tr("Lumières et ombres", "Lights and shadows"),
            Self::Particles => tr("Particules", "Particles"),
            Self::Brightness => tr("Luminosité", "Brightness"),
            Self::Contrast => tr("Contraste", "Contrast"),
            Self::Saturation => "Saturation",
            Self::Crt => tr("Écran cathodique", "CRT screen"),
            Self::Vignette => tr("Vignettage", "Vignette"),
            Self::Aberration => tr("Aberration chromatique", "Chromatic aberration"),
            Self::Grain => tr("Grain de film", "Film grain"),
            Self::General => tr("Volume général", "Master volume"),
            Self::Music => tr("Musique", "Music"),
            Self::Sfx => tr("Bruitages", "Sounds"),
            Self::MuteAway => tr("Muet en arrière-plan", "Mute in background"),
            Self::GameSpeed => tr("Vitesse du jeu", "Game speed"),
            Self::Shake => tr("Secousses de l'écran", "Screen shake"),
            Self::Vibration => tr("Vibrations", "Vibration"),
            Self::ColorFilter => tr("Filtre daltonien", "Color-blind filter"),
            Self::ColorStrength => tr("Force du filtre", "Filter strength"),
            Self::TextSize => tr("Taille des textes", "Text size"),
            Self::Calm => tr("Réduire les flashs", "Reduce flashes"),
            Self::Backdrop => tr("Estomper le décor", "Fade the background"),
            Self::Marks => tr("Repères visuels", "Visual markers"),
            Self::Captions => tr("Bruits par écrit", "Sound captions"),
            Self::Subtitles => tr("Sous-titres d'action", "Action subtitles"),
            Self::SubtitleSize => tr("Taille des sous-titres", "Subtitle size"),
            Self::TellPlayer => "Kitsu",
            Self::TellEnemies => tr("Ennemis", "Enemies"),
            Self::TellBoss => "Boss",
            Self::TellDangers => "Dangers",
            Self::TellWorld => tr("Décor", "World"),
            Self::TellSounds => tr("Sons importants", "Important sounds"),
            Self::AutoRun => tr("Course automatique", "Auto-run"),
            Self::FullJump => tr("Saut en un appui", "One-tap jump"),
            Self::Gentle => tr("Sauts indulgents", "Forgiving jumps"),
            Self::Shield => tr("Invincible", "Invincible"),
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Language => tr(
                "La langue de tout le jeu.",
                "The language of the whole game.",
            ),
            Self::Difficulty => tr(
                "Le nombre de vies et la force des pièges. Compte à partir du prochain niveau.",
                "Lives and how nasty the traps are. Applies from the next level.",
            ),
            Self::PauseAway => tr(
                "Met le jeu en pause quand tu passes à une autre fenêtre.",
                "Pauses the game when you switch to another window.",
            ),
            Self::Timer => tr(
                "Affiche ton temps en haut à droite. Il est compté même caché.",
                "Shows your time in the top right corner. It still runs when hidden.",
            ),
            Self::Progress => tr(
                "Affiche où tu en es dans le niveau, en haut de l'écran.",
                "Shows how far you are in the level, at the top of the screen.",
            ),
            Self::Race => tr(
                "Ta course la plus rapide rejoue le niveau avec toi, en transparence.",
                "Your fastest run plays the level alongside you, see-through.",
            ),
            Self::Chatter => tr(
                "De temps en temps, Kitsu et les ennemis disent un mot dans une petite bulle.",
                "Once in a while, Kitsu and the enemies say something in a little bubble.",
            ),
            Self::Fullscreen => tr(
                "Remplit tout l'écran, ou joue dans une fenêtre.",
                "Fills the whole screen, or plays in a window.",
            ),
            Self::Resolution => tr(
                "La taille de la fenêtre. Sans effet en plein écran.",
                "The size of the window. No effect in fullscreen.",
            ),
            Self::Vsync => tr(
                "Attend l'écran avant chaque image : pas de déchirures, mais un tout petit retard des touches.",
                "Waits for the screen before each frame: no tearing, but slightly slower controls.",
            ),
            Self::FpsLimit => tr(
                "Limite le nombre d'images par seconde, pour moins chauffer et économiser la batterie.",
                "Caps the frames per second, to run cooler and save battery.",
            ),
            Self::Fps => tr(
                "Affiche le nombre d'images par seconde en bas à droite.",
                "Shows the frames per second in the bottom right corner.",
            ),
            Self::Preset => tr(
                "Règle tout cet onglet d'un coup.",
                "Sets this whole tab at once.",
            ),
            Self::Upscaler => tr(
                "Dessine le jeu en plus petit, puis l'agrandit : plus d'images par seconde. FSR 1 garde des bords nets, Simple est plus flou.",
                "Draws the game smaller, then enlarges it for more frames per second. FSR 1 keeps edges crisp, Simple is blurrier.",
            ),
            Self::Quality => tr(
                "La taille du rendu avant agrandissement. Performance est le plus rapide, Ultra qualité le plus beau.",
                "The render size before upscaling. Performance is the fastest, Ultra quality looks best.",
            ),
            Self::Sharpness => tr(
                "Renforce les détails après l'agrandissement par FSR.",
                "Brings details back after FSR upscaling.",
            ),
            Self::AntiAliasing => tr(
                "FXAA et SMAA adoucissent toute l'image. MSAA garde le pixel art net, mais coûte cher pour un effet presque invisible.",
                "FXAA and SMAA soften the whole image. MSAA keeps pixel art crisp, but costs a lot for a barely visible effect.",
            ),
            Self::Glow => tr(
                "Objets : une lumière douce autour des flammes, cristaux et objets magiques. Léger et Fort font aussi déborder la lave et les néons.",
                "Objects: a soft light around flames, crystals and magic items. Soft and Strong also make lava and neon bleed.",
            ),
            Self::Lights => tr(
                "La lave, les flammes et les néons éclairent le décor, et les murs font de l'ombre. Coupé : tout est éclairé pareil.",
                "Lava, flames and neon light up the scenery, and walls cast shadows. Off: everything is evenly lit.",
            ),
            Self::Particles => tr(
                "La quantité de neige, de feuilles, de poussière et d'éclats.",
                "The amount of snow, leaves, dust and debris.",
            ),
            Self::Brightness => tr(
                "Éclaircit ou assombrit le jeu. 50 % : normal.",
                "Makes the game lighter or darker. 50%: normal.",
            ),
            Self::Contrast => tr(
                "L'écart entre les couleurs claires et sombres. 50 % : normal.",
                "The gap between light and dark colors. 50%: normal.",
            ),
            Self::Saturation => tr(
                "0 % : noir et blanc. 50 % : normal. 100 % : très vif.",
                "0%: black and white. 50%: normal. 100%: very vivid.",
            ),
            Self::Crt => tr(
                "Les lignes d'une vieille télé, pour jouer comme en 1990.",
                "The scanlines of an old TV, to play like it's 1990.",
            ),
            Self::Vignette => tr(
                "Assombrit les coins de l'image, comme au cinéma.",
                "Darkens the corners of the image, like in movies.",
            ),
            Self::Aberration => tr(
                "Décale le rouge et le bleu vers les bords, comme un vieil objectif.",
                "Splits red and blue near the edges, like an old lens.",
            ),
            Self::Grain => tr(
                "Un léger bruit animé, comme sur une pellicule.",
                "A light moving noise, like on film.",
            ),
            Self::General => tr("Le volume de tout le jeu.", "The volume of the whole game."),
            Self::Music => tr("Le volume de la musique.", "The volume of the music."),
            Self::Sfx => tr(
                "Le volume des sauts, des pièces et de tout le reste.",
                "The volume of jumps, coins and everything else.",
            ),
            Self::MuteAway => tr(
                "Coupe le son quand tu passes à une autre fenêtre.",
                "Turns the sound off when you switch to another window.",
            ),
            Self::GameSpeed => tr(
                "Ralentit tout le jeu, pour prendre son temps. En dessous de 100 %, ton temps ne compte pas pour les records.",
                "Slows the whole game down. Below 100%, your time does not count as a record.",
            ),
            Self::Shake => tr(
                "La force des tremblements de l'écran. À baisser s'ils te gênent.",
                "How strongly the screen shakes. Lower it if it bothers you.",
            ),
            Self::Vibration => tr(
                "La manette vibre quand tu es touché, et quand ça cogne. Selon la manette.",
                "The controller rumbles on hits and impacts. Depends on the controller.",
            ),
            Self::ColorFilter => tr(
                "Décale les couleurs difficiles à distinguer. Protanopie et deutéranopie : rouge et vert. Tritanopie : bleu et jaune.",
                "Shifts colors that are hard to tell apart. Protanopia and deuteranopia: red and green. Tritanopia: blue and yellow.",
            ),
            Self::TextSize => tr(
                "Agrandit les textes des menus, des dialogues et du jeu, autant que la place le permet.",
                "Enlarges the text in menus, dialogues and the game, as far as there is room.",
            ),
            Self::Calm => tr(
                "Rien ne clignote vite, et la foudre n'éclaire plus tout l'écran. Conseillé si les flashs te gênent.",
                "Nothing blinks fast, and lightning no longer lights up the whole screen. Recommended if flashes bother you.",
            ),
            Self::Backdrop => tr(
                "Couvre le paysage du fond d'un voile sombre, pour mieux voir le chemin et les ennemis.",
                "Covers the scenery with a dark veil, so the path and the enemies stand out.",
            ),
            Self::Marks => tr(
                "Un cercle bleu entoure Kitsu, et un losange rouge les ennemis et la plupart des pièges.",
                "A blue circle surrounds Kitsu, and a red diamond the enemies and most traps.",
            ),
            Self::Captions => tr(
                "Écrit les bruits importants en bas à gauche, même sans sous-titres d'action : ce qui craque, ce qui tire, ce qui explose.",
                "Writes the important sounds in the bottom left corner, even without action subtitles: cracks, shots, explosions.",
            ),
            Self::Subtitles => tr(
                "Écrit en bas à gauche ce qui se passe, et d'où ça vient : attaques, projectiles, pièges, secrets...",
                "Writes what happens in the bottom left corner, and where it comes from: attacks, projectiles, traps, secrets...",
            ),
            Self::SubtitleSize => tr(
                "La taille des sous-titres et des bruits par écrit. Jamais plus petits que la taille des textes de l'onglet Confort.",
                "The size of subtitles and sound captions. Never smaller than the text size of the Comfort tab.",
            ),
            Self::TellPlayer => tr(
                "Ses sauts, ses dashs, les coups reçus et les vies perdues.",
                "Jumps, dashes, hits taken and lives lost.",
            ),
            Self::TellEnemies => tr(
                "Ils surgissent, attaquent, tirent, ou sont éliminés.",
                "They pop out, attack, shoot, or get defeated.",
            ),
            Self::TellBoss => tr(
                "L'attaque qu'il prépare, ses attaques spéciales et ses changements de phase.",
                "The attack it prepares, its special attacks and its phase changes.",
            ),
            Self::TellDangers => tr(
                "La lave, les pièges et les plateformes qui s'effondrent. Toujours en premier.",
                "Lava, traps and collapsing platforms. Always listed first.",
            ),
            Self::TellWorld => tr(
                "Passages secrets, portes, mécanismes et objets trouvés.",
                "Secret passages, doors, mechanisms and items found.",
            ),
            Self::TellSounds => tr(
                "Explosions, grondements, alertes, et les autres bruits qui comptent.",
                "Explosions, rumbles, alerts, and the other sounds that matter.",
            ),
            Self::AutoRun => tr(
                "Appuie une fois sur une direction pour courir, et encore une fois pour t'arrêter. Pas besoin de rester appuyé.",
                "Press a direction once to run, and once more to stop. No need to hold it.",
            ),
            Self::FullJump => tr(
                "Un petit appui suffit pour sauter au plus haut. Tu ne peux plus faire de petits sauts.",
                "A quick tap is enough for the highest jump. Small jumps are no longer possible.",
            ),
            Self::Gentle => tr(
                "Tu as deux fois plus de temps pour sauter après un rebord, ou juste avant de toucher le sol.",
                "You get twice as long to jump after leaving a ledge, or just before landing.",
            ),
            Self::Shield => tr(
                "Rien ne te blesse, et tu ressors des trous. Tu avances dans l'histoire, mais ton temps ne compte pas pour les records, ni le succès sans être touché.",
                "Nothing hurts you, and you bounce out of pits. The story goes on, but your time is not a record, and the run does not count as unhurt.",
            ),
            Self::ColorStrength => tr(
                "À quel point le filtre change les couleurs.",
                "How much the filter changes colors.",
            ),
        }
    }

    /// Oui ou non, pour ceux qui n'ont que ces deux positions.
    fn switch(self, settings: &Settings) -> Option<bool> {
        Some(match self {
            Self::PauseAway => settings.pause_away,
            Self::Timer => settings.show_timer,
            Self::Progress => settings.show_progress,
            Self::Race => settings.show_race,
            Self::Chatter => settings.chatter,
            Self::Fullscreen => settings.fullscreen,
            Self::Vsync => settings.vsync,
            Self::Fps => settings.show_fps,
            Self::Crt => settings.crt,
            Self::Lights => settings.lights,
            Self::MuteAway => settings.mute_away,
            Self::Calm => settings.calm,
            Self::Marks => settings.marks,
            Self::Captions => settings.captions,
            Self::TellPlayer => settings.topics.player,
            Self::TellEnemies => settings.topics.enemies,
            Self::TellBoss => settings.topics.boss,
            Self::TellDangers => settings.topics.dangers,
            Self::TellWorld => settings.topics.world,
            Self::TellSounds => settings.topics.sounds,
            Self::AutoRun => settings.auto_run,
            Self::FullJump => settings.full_jump,
            Self::Gentle => settings.gentle,
            Self::Shield => settings.shield,
            _ => return None,
        })
    }

    /// Sans effet pour l'instant : il s'affiche en gris.
    fn is_idle(self, settings: &Settings) -> bool {
        match self {
            Self::Resolution => settings.fullscreen,
            Self::Quality => settings.upscaler == Upscaler::Off,
            Self::Sharpness => settings.upscaler != Upscaler::Fsr,
            Self::ColorStrength => settings.color_filter == ColorFilter::Off,
            Self::SubtitleSize => settings.subtitles == Subtitles::Off && !settings.captions,
            Self::TellPlayer
            | Self::TellEnemies
            | Self::TellBoss
            | Self::TellDangers
            | Self::TellWorld
            | Self::TellSounds => settings.subtitles != Subtitles::Custom,
            // Ils y sont deja.
            Self::Captions => match settings.subtitles {
                Subtitles::Full => true,
                Subtitles::Custom => settings.topics.sounds,
                _ => false,
            },
            _ => false,
        }
    }

    fn value(self, settings: &Settings) -> String {
        if let Some(on) = self.switch(settings) {
            let word = if on {
                tr("Oui", "Yes")
            } else {
                tr("Non", "No")
            };
            return word.into();
        }
        match self {
            Self::Language => tr("Français", "English").into(),
            Self::Difficulty => settings.difficulty.name().into(),
            Self::Resolution if settings.fullscreen => tr("Écran entier", "Full screen").into(),
            Self::Resolution => {
                let [width, height] = settings.resolution;
                format!("{width} x {height}")
            }
            Self::FpsLimit if settings.fps_limit == 0 => tr("Aucune", "None").into(),
            Self::FpsLimit => format!("{} FPS", settings.fps_limit),
            Self::Preset => match Preset::of(settings) {
                Some(preset) => preset.name().into(),
                None => tr("Personnalisé", "Custom").into(),
            },
            Self::Upscaler => settings.upscaler.name().into(),
            Self::Quality => settings.quality.name().into(),
            Self::AntiAliasing => settings.antialiasing.name().into(),
            Self::Glow => settings.glow.name().into(),
            Self::Particles => settings.particles.name().into(),
            Self::GameSpeed => format!("{}%", settings.game_speed),
            Self::ColorFilter => settings.color_filter.name().into(),
            Self::TextSize => settings.text_size.name().into(),
            Self::Subtitles => settings.subtitles.name().into(),
            Self::SubtitleSize => settings.subtitle_size.name().into(),
            _ => format!("{}%", settings.slider(self)),
        }
    }

    /// Une ligne de plus sur la fiche.
    fn note(self, settings: &Settings, screen: UVec2) -> String {
        match self {
            Self::Upscaler | Self::Quality | Self::Preset => {
                let size = render_size(settings, screen);
                tr(
                    format!(
                        "Rendu : {} x {}\nÉcran : {} x {}",
                        size.x, size.y, screen.x, screen.y
                    ),
                    format!(
                        "Render: {} x {}\nScreen: {} x {}",
                        size.x, size.y, screen.x, screen.y
                    ),
                )
            }
            Self::Subtitles => settings.subtitles.summary().into(),
            Self::Brightness
            | Self::Contrast
            | Self::Saturation
            | Self::Crt
            | Self::Vignette
            | Self::Aberration
            | Self::Grain
            | Self::ColorFilter
            | Self::ColorStrength => tr(
                "Ne change pas les menus ni le bandeau du haut.",
                "Menus and the top bar are not affected.",
            )
            .into(),
            _ => String::new(),
        }
    }
}

impl Target {
    fn icon(self) -> usize {
        match self {
            Self::Key(GameKey::Left) | Self::Pad(PadKey::Left) => LEFT,
            Self::Key(GameKey::Right) | Self::Pad(PadKey::Right) => RIGHT,
            Self::Key(GameKey::Jump) | Self::Pad(PadKey::Jump) => JUMP,
            Self::Key(GameKey::Dash) | Self::Pad(PadKey::Dash) => editor::FAST,
            Self::Key(GameKey::Pound) | Self::Pad(PadKey::Pound) => POUND,
            Self::Key(GameKey::Throw) | Self::Pad(PadKey::Throw) => FIRE,
            Self::Key(GameKey::Enter) | Self::Pad(PadKey::Enter) => DOOR,
            Self::Key(GameKey::Eat) | Self::Pad(PadKey::Eat) => JAWS,
            Self::Pad(PadKey::Pause) => PAUSE,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Key(GameKey::Left) | Self::Pad(PadKey::Left) => tr("Gauche", "Left"),
            Self::Key(GameKey::Right) | Self::Pad(PadKey::Right) => tr("Droite", "Right"),
            Self::Key(GameKey::Jump) | Self::Pad(PadKey::Jump) => tr("Sauter", "Jump"),
            Self::Key(GameKey::Dash) | Self::Pad(PadKey::Dash) => "Dash",
            Self::Key(GameKey::Pound) | Self::Pad(PadKey::Pound) => {
                tr("Attaque bas", "Ground pound")
            }
            Self::Key(GameKey::Throw) | Self::Pad(PadKey::Throw) => {
                tr("Lancer le feu", "Throw fire")
            }
            Self::Key(GameKey::Enter) | Self::Pad(PadKey::Enter) => {
                tr("Prendre une porte", "Use a door")
            }
            Self::Key(GameKey::Eat) | Self::Pad(PadKey::Eat) => tr("Gober (loup)", "Gobble (wolf)"),
            Self::Pad(PadKey::Pause) => "Pause",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Key(_) => tr(
                "Valide, puis appuie sur la nouvelle touche. Échap annule (B ou Rond à la manette). Les flèches restent toujours actives.",
                "Confirm, then press the new key. Esc cancels (B or Circle on a gamepad). The arrow keys always work.",
            ),
            Self::Pad(_) => tr(
                "Valide, puis appuie sur le nouveau bouton. Le stick gauche déplace toujours le héros.",
                "Confirm, then press the new button. The left stick always moves the hero.",
            ),
        }
    }

    fn value(self, settings: &Settings, rebinding: &Rebinding) -> String {
        if rebinding.target == Some(self) {
            return tr("Appuie...", "Press...").into();
        }
        match self {
            // La touche est dessinee.
            Self::Key(_) => String::new(),
            Self::Pad(key) => {
                let button = settings.pad.get(key);
                // L'icone suffit ; sans icone, le nom donne par Bevy.
                match icon_index(button) {
                    Some(_) => String::new(),
                    None => format!("{button:?}"),
                }
            }
        }
    }
}

/// Un texte qui affiche la valeur d'un reglage.
#[derive(Component, Clone, Copy)]
enum Caption {
    Field(Field),
    /// Sur un petit ecran sombre.
    Screen(Field),
    Rebind(Target),
}

/// Le nom d'un reglage, gris quand il est sans effet.
#[derive(Component)]
struct FieldName(Field);

/// L'icone du bouton choisi pour une action.
#[derive(Component)]
struct BoundIcon(PadKey);

/// La touche choisie pour une action.
#[derive(Component)]
struct BoundKey(GameKey);

/// Les parties de la fiche.
#[derive(Component, Clone, Copy)]
enum Detail {
    Title,
    Text,
    Note,
}

#[derive(Component)]
struct DetailIcon;

pub struct OptionsPlugin;

impl Plugin for OptionsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Page>()
            .add_plugins(MachinePlugin)
            .add_systems(OnExit(AppState::Settings), cancel_rebinding)
            .add_systems(
                Update,
                (
                    show_page,
                    slide_held,
                    update_captions,
                    update_switches,
                    update_names,
                    update_bound_icons,
                    update_sliders,
                    update_details,
                )
                    .chain()
                    .run_if(in_state(AppState::Settings)),
            );
    }
}

fn cancel_rebinding(mut rebinding: ResMut<Rebinding>) {
    rebinding.target = None;
}

const INK: Color = Color::srgb(0.14, 0.10, 0.16);
const FADED: Color = Color::srgb(0.55, 0.50, 0.52);
const GOLD: Color = Color::srgb(1.0, 0.80, 0.25);
/// Un petit ecran, ce qui y est ecrit, et ce qui est sans effet.
const DARK: Color = Color::srgb(0.14, 0.10, 0.20);
const LIT: Color = Color::srgb(1.0, 0.90, 0.66);
const DIM: Color = Color::srgb(0.46, 0.42, 0.54);
/// Un onglet ferme.
const CLOSED: Color = Color::srgb(0.70, 0.69, 0.76);

/// La hauteur d'un onglet.
const TAB: f32 = 44.0;
/// La largeur d'une ligne, et la place des valeurs, a droite.
const ROW: f32 = 644.0;
const VALUE: f32 = 300.0;
const TRACK: Vec2 = Vec2::new(210.0, 27.0);
const THUMB: f32 = 21.0;
const SWITCH: Vec2 = Vec2::new(66.0, 30.0);

/// La hauteur des lignes et leur ecart : le tableau garde sa taille d'un onglet
/// a l'autre.
fn row_height(count: usize) -> (f32, f32) {
    if count > 7 { (35.0, 3.0) } else { (44.0, 5.0) }
}

/// La page actuellement a l'ecran, et sa langue.
#[derive(Component, PartialEq)]
struct ShownPage(Page, Language);

/// Affiche la page demandee a la place de la precedente, ou la meme quand la
/// langue change.
fn show_page(
    mut commands: Commands,
    art: Res<UiArt>,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    page: Res<Page>,
    shown: Query<(Entity, &ShownPage)>,
) {
    let previous = shown.iter().next();
    let wanted = ShownPage(*page, Language::current());
    if previous.is_some_and(|(_, shown)| *shown == wanted) {
        return;
    }
    if let Some((entity, _)) = previous {
        commands.entity(entity).despawn();
    }
    // La langue est la premiere ligne de son onglet : on y reste.
    commands.insert_resource(Selection::at(0));
    let size = (SWITCH / 3.0).as_uvec2();
    let layout = TextureAtlasLayout::from_grid(size, 2, 1, Some(UVec2::splat(2)), Some(UVec2::ONE));
    let parts = Parts {
        art: &art,
        arrow: image(&assets, "machine_arrow"),
        knob: image(&assets, "machine_knob"),
        switch: ImageNode::from_atlas_image(
            assets.load("ui/machine_switch.png"),
            layouts.add(layout).into(),
        ),
    };
    let mut root = commands.spawn((wanted, DespawnOnExit(AppState::Settings), GlobalZIndex(1)));
    let slots = Slots {
        tabs: &|line| spawn_tabs(line, &art, *page),
        sheet: &|sheet| spawn_details(sheet, &art),
        rack: &|list| {
            let count = page.fields().len() + page.targets().len();
            let (_, gap) = row_height(count);
            let rows = Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(gap),
                ..default()
            };
            list.spawn(rows).with_children(|rows| {
                for (index, &field) in page.fields().iter().enumerate() {
                    field_row(rows, &parts, index, field, count);
                }
                for (index, target) in page.targets().into_iter().enumerate() {
                    rebind_row(rows, &art, index, target, count);
                }
            });
            if count <= 5 {
                add_vent(list, &assets);
            }
        },
        footer: &|line| spawn_footer(line, &art, *page),
        help: &|screen| spawn_help(screen, &art),
    };
    furnish(&mut root, &assets, previous.is_some(), slots);
}

fn spawn_tabs(line: &mut ChildSpawnerCommands, art: &UiArt, open: Page) {
    line.spawn(Node {
        width: Val::Percent(100.0),
        column_gap: Val::Px(4.0),
        ..default()
    })
    .with_children(|tabs| {
        for &page in Page::ALL {
            let (image, color) = if page == open {
                (art.button_selected.clone(), Color::WHITE)
            } else {
                (art.button.clone(), CLOSED)
            };
            tabs.spawn((
                ImageNode {
                    color,
                    ..framed(image)
                },
                Node {
                    // Les noms longs prennent plus de place que les courts.
                    flex_grow: 1.0,
                    height: Val::Px(TAB),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(6.0),
                    ..default()
                },
            ))
            .with_children(|tab| {
                tab.spawn(icon_image(art, page.icon(), 24.0));
                tab.spawn(label(page.name(), MEDIUM, INK));
            })
            .observe(
                move |_: On<PointerClick>, mut actions: MessageWriter<Action>| {
                    actions.write(Action::OpenPage(page));
                },
            );
        }
    });
}

fn spawn_details(sheet: &mut ChildSpawnerCommands, art: &UiArt) {
    sheet
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(12.0),
            ..default()
        })
        .with_children(|top| {
            top.spawn((DetailIcon, icon_image(art, editor::GEAR, 36.0)));
            top.spawn((Detail::Title, label("", BIG, GOLD)));
        });
    sheet.spawn((Detail::Text, label("", MEDIUM, Color::WHITE)));
    let gray = Color::srgb(0.75, 0.70, 0.85);
    sheet.spawn((Detail::Note, label("", SMALL, gray)));
}

fn spawn_footer(footer: &mut ChildSpawnerCommands, art: &UiArt, page: Page) {
    let first = page.fields().len() + page.targets().len();
    for (index, text, action, icon) in [
        (
            first,
            tr("Tout par défaut", "Reset all"),
            Action::ResetSettings,
            editor::RESTART,
        ),
        (first + 1, tr("Retour", "Back"), Action::Back, editor::BACK),
    ] {
        let size = Vec2::new(300.0, 44.0);
        let mut button = add_row(footer, art, index, action, size, true);
        button.with_child(label(text, MEDIUM, INK));
        add_image(&mut button, icon_image(art, icon, 24.0));
    }
}

/// En bas de l'ecran : les boutons de la manette, ou les touches.
fn spawn_help(frame: &mut ChildSpawnerCommands, art: &UiArt) {
    let (confirm, back) = (tr("Valider", "Confirm"), tr("Retour", "Back"));
    let next = tr("Onglet suivant", "Next tab");
    let pad = vec![
        (
            vec![Icon::pad(GamepadButton::LeftTrigger)],
            tr("Onglet précédent", "Previous tab"),
        ),
        (vec![Icon::pad(GamepadButton::RightTrigger)], next),
        (vec![Icon::pad(GamepadButton::South)], confirm),
        (vec![Icon::pad(GamepadButton::East)], back),
    ];
    let keys = vec![
        (vec![Icon::key(KeyCode::Tab)], next),
        (
            [KeyCode::ArrowUp, KeyCode::ArrowDown].map(Icon::key).into(),
            tr("Choisir", "Select"),
        ),
        (
            [KeyCode::ArrowLeft, KeyCode::ArrowRight]
                .map(Icon::key)
                .into(),
            tr("Changer", "Change"),
        ),
        (vec![Icon::key(KeyCode::Enter)], confirm),
        (vec![Icon::key(KeyCode::Escape)], back),
    ];
    spawn_bars(frame, art, pad, keys);
}

/// Un bouton vide ; `clicks` : cliquer dessus declenche son action.
fn add_row<'a>(
    list: &'a mut ChildSpawnerCommands,
    art: &UiArt,
    index: usize,
    action: Action,
    size: Vec2,
    clicks: bool,
) -> EntityCommands<'a> {
    let mut row = list.spawn(button(art, index, action, size));
    row.observe(
        move |_: On<PointerOver>, mut hovered: MessageWriter<Hovered>| {
            hovered.write(Hovered(index));
        },
    );
    if clicks {
        row.observe(
            move |_: On<PointerClick>, mut actions: MessageWriter<Action>| {
                actions.write(action);
            },
        );
    }
    row
}

/// Le nom a gauche ; `value` ajoute ce qu'il y a a droite.
fn fill_row(
    row: &mut EntityCommands,
    name: impl Bundle,
    value: impl FnOnce(&mut ChildSpawnerCommands),
) {
    // Bevy dessine l'image a l'interieur du padding : il est sur un autre noeud.
    row.with_children(|row| {
        row.spawn(Node {
            width: Val::Percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::axes(Val::Px(18.0), Val::Px(0.0)),
            ..default()
        })
        .with_children(|line| {
            line.spawn(name);
            line.spawn(Node {
                width: Val::Px(VALUE),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(value);
        });
    });
}

/// Les pieces des lignes (voir generate_machine.py).
struct Parts<'a> {
    art: &'a UiArt,
    arrow: ImageNode,
    knob: ImageNode,
    switch: ImageNode,
}

/// L'interrupteur d'un reglage a deux positions.
#[derive(Component)]
struct FieldSwitch(Field);

fn field_row(
    list: &mut ChildSpawnerCommands,
    parts: &Parts,
    index: usize,
    field: Field,
    count: usize,
) {
    let slides = field.is_slider();
    let size = Vec2::new(ROW, row_height(count).0);
    let action = Action::Adjust(field, 1);
    let mut row = add_row(list, parts.art, index, action, size, !slides);
    let name = (FieldName(field), label(field.name(), MEDIUM, INK));
    fill_row(&mut row, name, |value| {
        if slides {
            value
                .spawn(slider(field, parts.knob.clone()))
                .observe(slide)
                .observe(click_slider);
            screen(value, field, Val::Px(76.0));
        } else if field.switch(&Settings::default()).is_some() {
            let node = Node {
                width: Val::Px(SWITCH.x),
                height: Val::Px(SWITCH.y),
                ..default()
            };
            value.spawn(node);
            value.spawn((label("", MEDIUM, INK), Caption::Field(field)));
            value.spawn((
                FieldSwitch(field),
                parts.switch.clone(),
                Node {
                    width: Val::Px(SWITCH.x),
                    height: Val::Px(SWITCH.y),
                    ..default()
                },
            ));
        } else {
            arrow(value, parts, true, Action::Adjust(field, -1));
            screen(value, field, Val::Px(VALUE - 76.0));
            arrow(value, parts, false, Action::Adjust(field, 1));
        }
    });
}

/// La valeur d'un reglage, sur un petit ecran.
fn screen(value: &mut ChildSpawnerCommands, field: Field, width: Val) {
    let node = Node {
        width,
        height: Val::Px(30.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border: UiRect::top(Val::Px(3.0)),
        ..default()
    };
    let shade = BorderColor::all(Color::srgb(0.07, 0.05, 0.11));
    value
        .spawn((node, BackgroundColor(DARK), shade))
        .with_child((label("", MEDIUM, LIT), Caption::Screen(field)));
}

fn arrow(value: &mut ChildSpawnerCommands, parts: &Parts, flip_x: bool, action: Action) {
    value
        .spawn((
            ImageNode {
                flip_x,
                ..parts.arrow.clone()
            },
            Node {
                width: Val::Px(30.0),
                height: Val::Px(30.0),
                ..default()
            },
        ))
        .observe(
            move |mut click: On<PointerClick>, mut actions: MessageWriter<Action>| {
                // Sinon la ligne, dessous, avancerait aussi.
                click.propagate(false);
                actions.write(action);
            },
        );
}

fn rebind_row(
    list: &mut ChildSpawnerCommands,
    art: &UiArt,
    index: usize,
    target: Target,
    count: usize,
) {
    let size = Vec2::new(ROW, row_height(count).0);
    let mut row = add_row(list, art, index, Action::Rebind(target), size, true);
    fill_row(&mut row, label(target.name(), MEDIUM, INK), |value| {
        value
            .spawn(Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|value| {
                value.spawn((label("", MEDIUM, INK), Caption::Rebind(target)));
                match target {
                    Target::Pad(key) => value.spawn((BoundIcon(key), pad_icon(art, None))),
                    Target::Key(key) => value.spawn((BoundKey(key), key_cap(art, None))),
                };
            });
    });
}

/// La barre d'un reglage.
#[derive(Component)]
struct FieldSlider(Field);

/// Sa partie remplie.
#[derive(Component)]
struct FieldFill(Field);

/// Sa poignee.
#[derive(Component)]
struct FieldThumb(Field);

fn slider(field: Field, knob: ImageNode) -> impl Bundle {
    let part = |width: f32, height: f32| Node {
        position_type: PositionType::Absolute,
        width: Val::Px(width),
        height: Val::Px(height),
        ..default()
    };
    (
        FieldSlider(field),
        Slider {
            // Cliquer sur la barre y amene la poignee.
            track_click: TrackClick::Snap,
            ..default()
        },
        SliderRange::new(0.0, 100.0),
        SliderPrecision(0),
        Node {
            width: Val::Px(TRACK.x),
            height: Val::Px(TRACK.y),
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            (part(TRACK.x, 12.0), BackgroundColor(DARK)),
            (
                FieldFill(field),
                Node {
                    margin: UiRect::left(Val::Px(3.0)),
                    ..part(0.0, 6.0)
                },
                BackgroundColor(Color::srgb(0.92, 0.49, 0.14)),
            ),
            (FieldThumb(field), SliderThumb, knob, part(THUMB, TRACK.y),),
        ],
    )
}

/// Les volumes jouent un son, pour en juger ; la musique s'entend deja.
fn is_heard(field: Field) -> bool {
    matches!(field, Field::General | Field::Sfx)
}

/// La souris a glisse la poignee ou touche la barre.
fn slide(
    change: On<ValueChange<f32>>,
    sliders: Query<&FieldSlider>,
    mut settings: ResMut<Settings>,
    mut sfx: MessageWriter<Sfx>,
) {
    let Ok(&FieldSlider(field)) = sliders.get(change.source) else {
        return;
    };
    set_slider(&mut settings, field, change.value.round() as u8);
    if change.is_final && is_heard(field) {
        sfx.write(Sfx::Coin);
    }
}

/// N'enregistre rien si la valeur est la meme.
fn set_slider(settings: &mut ResMut<Settings>, field: Field, wanted: u8) {
    if settings.slider(field) != wanted
        && let Some(value) = settings.slider_mut(field)
    {
        *value = wanted;
    }
}

/// Un simple clic sur la barre : meme essai qu'en relachant la poignee.
fn click_slider(
    click: On<PointerClick>,
    sliders: Query<(&FieldSlider, &SliderDragState)>,
    mut sfx: MessageWriter<Sfx>,
) {
    if let Ok((slider, drag)) = sliders.get(click.entity)
        && !drag.dragging
        && is_heard(slider.0)
    {
        sfx.write(Sfx::Coin);
    }
}

/// Attente avant le defilement, puis % par seconde.
const HOLD_DELAY: f32 = 0.35;
const HOLD_SPEED: f32 = 45.0;

/// Gauche ou droite maintenu : la barre defile. Le premier pas de 1 % est
/// fait par les menus.
fn slide_held(
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    pad: Res<Pad>,
    selection: Res<Selection>,
    buttons: Query<&MenuButton>,
    mut held: Local<f32>,
    mut settings: ResMut<Settings>,
) {
    let pressed = |pair: [KeyCode; 2]| i32::from(keys.any_pressed(pair));
    let side = pressed([KeyCode::ArrowRight, KeyCode::KeyD])
        - pressed([KeyCode::ArrowLeft, KeyCode::KeyA])
        + pad.held.x;
    let selected = buttons.iter().find(|b| b.index == selection.index);
    let field = match selected.map(|b| b.action) {
        Some(Action::Adjust(field, _)) if side != 0 && field.is_slider() => field,
        _ => {
            *held = 0.0;
            return;
        }
    };
    let steps = |held: f32| ((held - HOLD_DELAY).max(0.0) * HOLD_SPEED) as i32;
    let before = steps(*held);
    *held += time.delta_secs();
    let change = (steps(*held) - before) * side.signum();
    let wanted = (i32::from(settings.slider(field)) + change).clamp(0, 100) as u8;
    set_slider(&mut settings, field, wanted);
}

/// Place les poignees, quelle que soit la facon dont la valeur a change.
fn update_sliders(
    mut commands: Commands,
    settings: Res<Settings>,
    sliders: Query<(Entity, &FieldSlider, &SliderValue)>,
    mut fills: Query<(&FieldFill, &mut Node), Without<FieldThumb>>,
    mut thumbs: Query<(&FieldThumb, &mut Node), Without<FieldFill>>,
) {
    for (entity, slider, value) in &sliders {
        let wanted = SliderValue(settings.slider(slider.0).into());
        if *value != wanted {
            commands.entity(entity).insert(wanted);
        }
    }
    let left = |field| f32::from(settings.slider(field)) / 100.0 * (TRACK.x - THUMB);
    for (thumb, mut node) in &mut thumbs {
        let wanted = Val::Px(left(thumb.0));
        if node.left != wanted {
            node.left = wanted;
        }
    }
    for (fill, mut node) in &mut fills {
        let wanted = Val::Px(left(fill.0) + THUMB / 2.0);
        if node.width != wanted {
            node.width = wanted;
        }
    }
}

/// Pas d'icone tant qu'on attend le nouveau bouton.
fn update_bound_icons(
    settings: Res<Settings>,
    rebinding: Res<Rebinding>,
    mut icons: Query<(&BoundIcon, &mut PadIcon)>,
    mut caps: Query<(&BoundKey, &mut KeyCap)>,
) {
    for (&BoundKey(key), mut cap) in &mut caps {
        let waiting = rebinding.target == Some(Target::Key(key));
        cap.set_if_neq(KeyCap((!waiting).then(|| settings.key_cap(key))));
    }
    for (&BoundIcon(key), mut icon) in &mut icons {
        let waiting = rebinding.target == Some(Target::Pad(key));
        let wanted = icon_index(settings.pad.get(key)).filter(|_| !waiting);
        if icon.0 != wanted {
            icon.0 = wanted;
        }
    }
}

fn ink(field: Field, settings: &Settings) -> TextColor {
    TextColor(if field.is_idle(settings) { FADED } else { INK })
}

/// Ecrit (et remet a jour) les valeurs.
fn update_captions(
    settings: Res<Settings>,
    rebinding: Res<Rebinding>,
    mut captions: Query<(&Caption, &mut Text, &mut TextColor)>,
) {
    for (&caption, mut text, mut color) in &mut captions {
        let wanted = match caption {
            Caption::Field(field) => {
                color.set_if_neq(ink(field, &settings));
                field.value(&settings)
            }
            Caption::Screen(field) => {
                let tint = if field.is_idle(&settings) { DIM } else { LIT };
                color.set_if_neq(TextColor(tint));
                field.value(&settings)
            }
            Caption::Rebind(target) => target.value(&settings, &rebinding),
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
}

fn update_switches(settings: Res<Settings>, mut switches: Query<(&FieldSwitch, &mut ImageNode)>) {
    for (switch, mut image) in &mut switches {
        let wanted = usize::from(switch.0.switch(&settings) == Some(true));
        if image.texture_atlas.as_ref().map(|atlas| atlas.index) != Some(wanted)
            && let Some(atlas) = &mut image.texture_atlas
        {
            atlas.index = wanted;
        }
    }
}

fn update_names(settings: Res<Settings>, mut names: Query<(&FieldName, &mut TextColor)>) {
    for (name, mut color) in &mut names {
        color.set_if_neq(ink(name.0, &settings));
    }
}

/// Remplit la fiche d'apres la ligne choisie.
fn update_details(
    settings: Res<Settings>,
    selection: Res<Selection>,
    window: Single<&Window, With<PrimaryWindow>>,
    buttons: Query<&MenuButton>,
    mut icon: Query<&mut ImageNode, With<DetailIcon>>,
    mut texts: Query<(&Detail, &mut Text)>,
) {
    let selected = buttons.iter().find(|b| b.index == selection.index);
    let (index, title, text, note) = match selected.map(|b| b.action) {
        Some(Action::Adjust(field, _)) => (
            field.icon(),
            field.name(),
            field.description(),
            field.note(&settings, window.physical_size()),
        ),
        Some(Action::Rebind(target)) => (
            target.icon(),
            target.name(),
            target.description(),
            String::new(),
        ),
        Some(Action::ResetSettings) => (
            editor::RESTART,
            tr("Tout par défaut", "Reset all"),
            tr(
                "Remet tous les réglages de tous les onglets comme au premier jour, sauf la langue.",
                "Puts every setting of every tab back to its first value, except the language.",
            ),
            String::new(),
        ),
        Some(Action::Back) => (
            editor::BACK,
            tr("Retour", "Back"),
            tr(
                "Tes réglages sont enregistrés tout seuls.",
                "Your settings are saved automatically.",
            ),
            String::new(),
        ),
        _ => return,
    };
    for mut image in &mut icon {
        if image.texture_atlas.as_ref().map(|atlas| atlas.index) != Some(index)
            && let Some(atlas) = &mut image.texture_atlas
        {
            atlas.index = index;
        }
    }
    for (detail, mut shown) in &mut texts {
        let wanted = match detail {
            Detail::Title => title,
            Detail::Text => text,
            Detail::Note => &note,
        };
        if shown.0 != wanted {
            shown.0 = wanted.into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_drawing_is_used() {
        let fields = Page::ALL.iter().flat_map(|page| page.fields());
        let targets = Page::ALL.iter().flat_map(|page| page.targets());
        let used: Vec<_> = Page::ALL
            .iter()
            .map(|page| page.icon())
            .chain(fields.map(|field| field.icon()))
            .chain(targets.map(|target| target.icon()))
            .collect();
        // Aucun dessin ne manque, ni ne reste sans servir.
        let end = crate::difficulty::FACES;
        assert!((KEYBOARD..end).all(|icon| used.contains(&icon)));
        assert!(used.iter().all(|&icon| icon < end || icon == JAWS));
    }

    #[test]
    fn pages_fit_and_have_no_double() {
        let mut seen: Vec<Field> = Vec::new();
        for page in Page::ALL {
            assert!(page.fields().len() + page.targets().len() <= 9, "{page:?}");
            for &field in page.fields() {
                assert!(!seen.contains(&field), "{field:?}");
                seen.push(field);
            }
        }
        // Le dernier de la liste des reglages : aucun n'est oublie.
        assert_eq!(seen.len(), Field::Captions as usize + 1);
    }

    /// Chaque reglage a choix change de valeur, puis y revient.
    #[test]
    fn every_choice_goes_around() {
        let screen = Vec2::new(3000.0, 2000.0);
        for &field in Page::ALL.iter().flat_map(|page| page.fields()) {
            // La langue est commune a tous les tests ; Personnalise ne se choisit pas.
            if field.is_slider() || field == Field::Language {
                continue;
            }
            let mut settings = Settings::default();
            settings.fullscreen = false;
            let start = field.value(&settings);
            settings.adjust(field, 1, screen);
            assert_ne!(field.value(&settings), start, "{field:?}");
            settings.adjust(field, -1, screen);
            assert_eq!(field.value(&settings), start, "{field:?}");
        }
    }
}
