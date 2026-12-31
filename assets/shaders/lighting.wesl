// La carte de lumiere, posee sur tout le niveau : ce qu'il y a derriere est
// multiplie par elle. A la moitie, rien ne change ; au-dessus, ca s'eclaire.
// Voir src/lighting.rs.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
@if(SRGB_OUTPUT)
import bevy_render::color_operations::linear_to_srgb;

// Son coin en bas a gauche, puis sa taille.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> frame: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var map_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // En pixels des images du jeu.
    let place = floor(in.world_position.xy / 2.0) * 2.0 + 1.0;
    let at = (place - frame.xy) / frame.zw;
    let read = textureSampleLevel(map, map_sampler, vec2(at.x, 1.0 - at.y), 0.0).rgb;
    // Le melange double deja : `light` vaut 1 quand rien ne change.
    let light = 2.0 * read * read;
    var color = 0.5 * light;
@if(SRGB_OUTPUT)
    color = 0.5 * linear_to_srgb(light);
    return vec4(color, 1.0);
}
