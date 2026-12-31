// La lumiere du soleil qui traverse l'eau : des rayons penches, qui glissent et se
// croisent. Elle s'ajoute a ce qu'elle eclaire. Voir src/water.rs.

import package::shaders::sun::beam;
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
@if(SRGB_OUTPUT)
import bevy_render::color_operations::linear_to_srgb;

// Le haut, la profondeur, l'heure, et la force.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> shape: vec4<f32>;

const SHADES: f32 = 6.0;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let place = floor(in.world_position.xy / 2.0) * 2.0;
    let down = shape.x - place.y;
    let fade = 1.0 - smoothstep(0.1, 1.0, down / shape.y);
    let light = floor(beam(place.x, down, shape.z) * fade * SHADES + 0.5) / SHADES * shape.w;
    var color = vec3(0.55, 0.95, 1.0) * light;
@if(SRGB_OUTPUT)
    color = linear_to_srgb(color);
    return vec4(color, 0.0);
}
