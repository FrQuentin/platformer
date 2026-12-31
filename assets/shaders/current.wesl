// Un courant : le dessin de flow.png, qui se repete et avance. Chaque point sait
// deja a quel point il s'efface dans l'eau calme. Voir src/current.rs.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
@if(SRGB_OUTPUT)
import bevy_render::color_operations::linear_to_srgb;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var drawing: texture_2d<f32>;
// Le chemin fait, en pixels du dessin.
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> gone: vec4<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<i32>(textureDimensions(drawing));
    let place = vec2<i32>(floor(in.uv - vec2(floor(gone.x), 0.0)));
    var color = textureLoad(drawing, ((place % size) + size) % size, 0);
@if(SRGB_OUTPUT)
    color = vec4(linear_to_srgb(color.rgb), color.a);
@if(VERTEX_COLORS)
    color.a *= in.color.a;
    return color;
}
