// La lumiere du soleil qui traverse l'eau : des rayons penches, qui glissent et se
// croisent. Elle s'ajoute a ce qu'elle eclaire. Voir src/water.rs.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
@if(SRGB_OUTPUT)
import bevy_render::color_operations::linear_to_srgb;

// Le haut, la profondeur, l'heure, et la force.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> shape: vec4<f32>;

const SHADES: f32 = 6.0;

fn chance(at: f32) -> f32 {
    return fract(sin((at - floor(at / 289.0) * 289.0) * 12.9898) * 43758.547);
}

fn noise(at: f32) -> f32 {
    let part = fract(at);
    return mix(chance(floor(at)), chance(floor(at) + 1.0), part * part * (3.0 - 2.0 * part));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let place = floor(in.world_position.xy / 2.0) * 2.0;
    let down = shape.x - place.y;
    // Ils s'ecartent un peu en descendant.
    let across = (place.x + 0.5 * down) / (1.0 + 0.0006 * down);
    let wide = noise(across / 58.0 + shape.z * 0.10);
    let thin = noise(across / 23.0 - shape.z * 0.16 + 40.0);
    let beam = smoothstep(0.42, 0.85, 0.6 * wide + 0.4 * thin);
    let fade = 1.0 - smoothstep(0.1, 1.0, down / shape.y);
    let light = floor(beam * fade * SHADES + 0.5) / SHADES * shape.w;
    var color = vec3(0.55, 0.95, 1.0) * light;
@if(SRGB_OUTPUT)
    color = linear_to_srgb(color);
    return vec4(color, 0.0);
}
