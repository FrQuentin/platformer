//! La petite lumiere diffuse des flammes, des cristaux, des etoiles et des
//! objets magiques. Celui qui brille porte `Gleam` ; son halo est son enfant,
//! dessine par assets/shaders/gleam.wesl. Le bloom de graphics.rs, lui, fait
//! deborder toute l'image.

use bevy::{
    mesh::{MeshTag, MeshVertexBufferLayoutRef},
    prelude::*,
    render::render_resource::{
        AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState,
        RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, Material2dPlugin},
};

use crate::{
    dark::SHINE, graphics, item::Item, level::Level, menu::AppState, particles::tone,
    physics::TILE, player::Player, settings::Settings,
};

/// Juste derriere celui qui brille, mais devant le sol ou il est pose.
const BEHIND: f32 = -0.005;
/// Sur du noir, un halo parait plus fort. Il y reste derriere les lanternes.
const IN_THE_DARK: f32 = 0.6;
const UNDER_LIGHTS: f32 = 0.1;
/// Le temps que met un tresor a s'allumer, une fois son faux mur ouvert.
const WAKE: f32 = 0.3;

pub const FIRE: Color = Color::srgb_u8(255, 130, 40);
pub const FOX_FIRE: Color = Color::srgb_u8(178, 104, 255);
pub const GOLD: Color = Color::srgb_u8(255, 200, 70);
pub const CRYSTAL: Color = Color::srgb_u8(70, 190, 255);

/// Il eclaire un peu autour de lui.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Gleam {
    pub color: Color,
    /// La largeur du halo.
    pub reach: f32,
    /// 0 : eteint, 1 : eblouissant.
    pub force: f32,
    /// Une flamme tremble ; le reste respire lentement.
    pub flame: bool,
    /// Le milieu du halo, par rapport au sien.
    pub shift: Vec2,
}

impl Gleam {
    pub fn calm(color: Color, reach: f32, force: f32) -> Self {
        Self {
            color,
            reach,
            force,
            flame: false,
            shift: Vec2::ZERO,
        }
    }

    pub fn flame(color: Color, reach: f32) -> Self {
        Self {
            flame: true,
            ..Self::calm(color, reach, 0.55)
        }
    }

    /// Les pieces sont trop nombreuses, et un drapeau n'a rien de magique.
    pub fn of(item: Item) -> Option<Self> {
        let color = tone(item);
        Some(match item {
            Item::Coin | Item::Checkpoint => return None,
            Item::Flame | Item::Fox | Item::Ring => Self::flame(color, 3.6 * TILE),
            Item::Star | Item::Moon => Self::calm(color, 4.0 * TILE, 0.55),
            Item::Medal(_) => Self::calm(color, 3.6 * TILE, 0.35),
            Item::Gem | Item::Thunder => Self::calm(color, 3.2 * TILE, 0.45),
            Item::Heart | Item::Wings | Item::Bubble | Item::Egg => {
                Self::calm(color, 3.0 * TILE, 0.3)
            }
        })
    }

    /// Sa force a cet instant. `seed` : chacun a son rythme.
    fn beat(&self, clock: f32, seed: f32) -> f32 {
        let wave = if self.flame {
            // Deux ondes qui ne retombent jamais ensemble.
            0.09 * (clock * 9.0 + seed).sin() + 0.07 * (clock * 14.3 + 2.0 * seed).sin()
        } else {
            0.16 * (clock * 2.2 + seed).sin()
        };
        self.force * (0.84 + wave)
    }
}

/// Le halo d'un `Gleam`, son enfant.
#[derive(Component)]
pub struct Halo {
    /// Sa force a cet instant : lighting.rs en eclaire les murs.
    pub lit: f32,
    seed: f32,
    /// Le faux mur qui le cache : sa lumiere ne doit pas le trahir.
    veil: Option<usize>,
    /// De 0, cache, a 1.
    awake: f32,
    dark: bool,
}

/// Ce qui est dessine ainsi s'ajoute a ce qu'il y a derriere, sans jamais
/// depasser le blanc : un ciel clair reste comme il est.
pub fn add_light(descriptor: &mut RenderPipelineDescriptor) {
    let targets = descriptor.fragment.iter_mut().flat_map(|f| &mut f.targets);
    for target in targets.flatten() {
        target.blend = Some(BlendState {
            color: BlendComponent {
                src_factor: BlendFactor::One,
                dst_factor: BlendFactor::OneMinusSrc,
                operation: BlendOperation::Add,
            },
            alpha: BlendComponent {
                src_factor: BlendFactor::Zero,
                dst_factor: BlendFactor::One,
                operation: BlendOperation::Add,
            },
        });
    }
}

/// Il n'a pas de reglage : chaque couleur est dans un `MeshTag`, et tous les
/// halos se dessinent d'un coup.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct HaloMaterial {}

impl Material2d for HaloMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/gleam.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }

    fn specialize(
        _: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        add_light(descriptor);
        Ok(())
    }
}

#[derive(Resource)]
struct HaloLook(Handle<Mesh>, Handle<HaloMaterial>);

impl FromWorld for HaloLook {
    fn from_world(world: &mut World) -> Self {
        let square = Rectangle::new(1.0, 1.0);
        let mesh = world.resource_mut::<Assets<Mesh>>().add(square);
        let material = world.resource_mut::<Assets<HaloMaterial>>();
        Self(mesh, material.into_inner().add(HaloMaterial {}))
    }
}

pub struct GleamPlugin;

impl Plugin for GleamPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<HaloMaterial>::default())
            .init_resource::<HaloLook>()
            .add_systems(
                PostUpdate,
                (light_up, shine)
                    .chain()
                    .before(TransformSystems::Propagate)
                    .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
            );
    }
}

fn light_up(
    mut commands: Commands,
    look: Res<HaloLook>,
    level: Res<Level>,
    fresh: Query<(Entity, &Gleam, &Transform), Added<Gleam>>,
) {
    for (entity, gleam, transform) in &fresh {
        let place = transform.translation;
        let cell = (place.truncate() / TILE).floor().as_ivec2();
        let dark = level.is_dark(place.x);
        let depth = if dark {
            SHINE - UNDER_LIGHTS - place.z
        } else {
            BEHIND
        };
        commands.entity(entity).with_child((
            Halo {
                lit: 0.0,
                seed: place.x * 0.13 + place.y * 0.07,
                veil: level.veils.iter().position(|veil| veil.contains(&cell)),
                awake: 0.0,
                dark,
            },
            Mesh2d(look.0.clone()),
            MeshMaterial2d(look.1.clone()),
            MeshTag::new(0),
            Transform::from_translation(gleam.shift.extend(depth)),
            Visibility::Hidden,
        ));
    }
}

/// La couleur et la force, pour le shader.
fn tag(color: Color, force: f32) -> u32 {
    let LinearRgba {
        red, green, blue, ..
    } = color.to_linear();
    let byte = |part: f32| (part.clamp(0.0, 1.0) * 255.0).round() as u8;
    u32::from_le_bytes([red, green, blue, force].map(byte))
}

/// Les halos respirent, et suivent l'image de celui qui brille : effacee, ou a
/// moitie transparente, elle n'eclaire plus autant.
#[allow(clippy::type_complexity)]
pub fn shine(
    time: Res<Time>,
    state: Res<State<AppState>>,
    settings: Res<Settings>,
    level: Res<Level>,
    hero: Query<&Transform, (With<Player>, Without<Halo>)>,
    sources: Query<(&Gleam, &Sprite)>,
    mut halos: Query<(
        &ChildOf,
        &mut Halo,
        &mut Transform,
        &mut MeshTag,
        &mut Visibility,
    )>,
    mut clock: Local<f32>,
) {
    // En pause, tout se fige.
    let dt = if *state.get() == AppState::Paused {
        0.0
    } else {
        time.delta_secs()
    };
    *clock += dt;
    let allowed = settings.glow != graphics::Glow::Off;
    let cell = hero
        .single()
        .ok()
        .map(|hero| (hero.translation.truncate() / TILE).floor().as_ivec2());
    for (parent, mut halo, mut transform, mut shown, mut visibility) in &mut halos {
        let Ok((gleam, sprite)) = sources.get(parent.parent()) else {
            continue;
        };
        let open = halo.veil.is_none_or(|veil| {
            let veil = level.veils.get(veil);
            veil.zip(cell)
                .is_some_and(|(veil, cell)| veil.contains(&cell))
        });
        let change = if open { dt } else { -dt } / WAKE;
        halo.awake = if halo.veil.is_none() {
            1.0
        } else {
            (halo.awake + change).clamp(0.0, 1.0)
        };
        let mut force = gleam.beat(*clock, halo.seed) * halo.awake * sprite.color.alpha();
        halo.lit = force;
        if halo.dark {
            force *= IN_THE_DARK;
        }
        visibility.set_if_neq(if allowed && force > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        shown.set_if_neq(MeshTag::new(tag(gleam.color, force)));
        let scale = Vec3::new(gleam.reach, gleam.reach, 1.0);
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halos_beat_softly() {
        for gleam in [
            Gleam::flame(FIRE, 90.0),
            Gleam::calm(CRYSTAL, 90.0, 0.5),
            Gleam::of(Item::Star).unwrap(),
        ] {
            for step in 0..600 {
                let force = gleam.beat(step as f32 / 60.0, 1.3);
                assert!(force > 0.6 * gleam.force && force <= gleam.force);
            }
        }
        assert_eq!(Gleam::calm(FIRE, 90.0, 0.0).beat(1.0, 0.0), 0.0);
    }

    #[test]
    fn plain_coins_do_not_gleam() {
        assert_eq!(Gleam::of(Item::Coin), None);
        assert_eq!(Gleam::of(Item::Checkpoint), None);
        assert!(Gleam::of(Item::Flame).unwrap().flame);
    }

    /// Dans l'ordre que lit `unpack4x8unorm` : le rouge en premier.
    #[test]
    fn the_tag_holds_color_and_force() {
        assert_eq!(tag(Color::srgb(1.0, 0.0, 0.0), 1.0), 0xff00_00ff);
        assert_eq!(tag(Color::WHITE, 0.0), 0x00ff_ffff);
        assert_eq!(tag(Color::BLACK, 7.0), 0xff00_0000);
    }
}
