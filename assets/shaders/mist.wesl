// La brume d'un monde : des volutes qui glissent avec le vent, plus epaisses pres
// du sol. En gros pixels, comme le reste. Voir src/weather.rs.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
@if(SRGB_OUTPUT)
import bevy_render::color_operations::linear_to_srgb;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> color: vec4<f32>;
// Le chemin fait par le vent, l'heure, et la hauteur de la brume.
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> flow: vec4<f32>;

// Un pixel des images du jeu.
const PIXEL: f32 = 2.0;
const SHADES: f32 = 7.0;

fn chance(cell: vec2<f32>) -> f32 {
    // Borne les nombres : loin dans le niveau, le hasard reste du hasard.
    let near = cell - floor(cell / 289.0) * 289.0;
    return fract(sin(dot(near, vec2(12.9898, 78.233))) * 43758.547);
}

fn noise(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let part = fract(at);
    let soft = part * part * (3.0 - 2.0 * part);
    let low = mix(chance(cell), chance(cell + vec2(1.0, 0.0)), soft.x);
    let high = mix(chance(cell + vec2(0.0, 1.0)), chance(cell + vec2(1.0, 1.0)), soft.x);
    return mix(low, high, soft.y);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let place = floor(in.world_position.xy / PIXEL) * PIXEL;
    let at = vec2(place.x - flow.x, place.y) / vec2(210.0, 84.0);
    let slow = flow.y * 0.06;
    // Trois couches, qui ne vont pas tout a fait a la meme vitesse.
    let wisps = 0.55 * noise(at + vec2(0.0, slow))
        + 0.3 * noise(at * 2.1 + vec2(slow * 2.0, 7.0))
        + 0.15 * noise(at * 4.3 + vec2(3.0, -slow * 3.0));
    // Rien sous terre, et de moins en moins vers le haut.
    let height = 1.0 - smoothstep(0.25 * flow.z, flow.z, place.y);
    let above = smoothstep(0.0, 24.0, place.y);
    let thick = smoothstep(0.28, 0.72, wisps) * 0.75 + 0.25;
    let alpha = floor(thick * height * above * SHADES + 0.5) / SHADES * color.a;
    var shown = color.rgb;
@if(SRGB_OUTPUT)
    shown = linear_to_srgb(shown);
    return vec4(shown, alpha);
}
