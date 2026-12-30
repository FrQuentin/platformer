// Une lumiere ronde et diffuse, qui s'ajoute a ce qu'elle eclaire. Sa couleur
// est dans l'etiquette de son maillage. Voir src/gleam.rs.

import bevy_sprite_render::mesh2d::{
    functions::get_tag,
    vertex_output::VertexOutput,
};
@if(SRGB_OUTPUT)
import bevy_render::color_operations::linear_to_srgb;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let light = unpack4x8unorm(get_tag(in.instance_index));
    let far = length(in.uv - 0.5) * 2.0;
    // Vive au coeur, elle s'eteint tout en douceur vers le bord.
    let left = saturate(1.0 - far);
    var color = light.rgb * light.a * left * left;
@if(SRGB_OUTPUT)
    color = linear_to_srgb(color);
    return vec4(color, 0.0);
}
