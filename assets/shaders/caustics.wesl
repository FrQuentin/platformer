// La lumiere que les vagues dessinent sur le fond : une resille claire qui ondule,
// plus vive la ou tombe un rayon. Le sol est multiplie par elle, plus sombre entre
// ses fils : sur du sable clair, ajouter de la lumiere ne se verrait pas. Voir
// src/water.rs.

import package::shaders::sun::beam;
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
@if(SRGB_OUTPUT)
import bevy_render::color_operations::linear_to_srgb;

// Le haut et la profondeur de l'eau, l'heure, et la force.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> shape: vec4<f32>;

const SHADES: f32 = 5.0;
// La largeur d'une maille.
const MESH: f32 = 34.0;
// Ce qu'elle fait au sol entre ses fils, et sur eux.
const DIM: vec3<f32> = vec3(0.66, 0.82, 0.90);
const LIT: vec3<f32> = vec3(1.55, 1.85, 1.80);

fn scatter(cell: vec2<f32>) -> vec2<f32> {
    let near = cell - floor(cell / 289.0) * 289.0;
    let turn = vec2(dot(near, vec2(12.9898, 78.233)), dot(near, vec2(39.346, 11.135)));
    return fract(sin(turn) * 43758.547);
}

// Une resille : ses fils passent a mi-chemin entre des points qui flottent.
fn web(at: vec2<f32>, clock: f32) -> f32 {
    let cell = floor(at);
    var first = 9.0;
    var second = 9.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let near = cell + vec2(f32(x), f32(y));
            let point = near + 0.5 + 0.4 * sin(clock + 6.2832 * scatter(near));
            let far = distance(at, point);
            if far < first {
                second = first;
                first = far;
            } else if far < second {
                second = far;
            }
        }
    }
    return 1.0 - smoothstep(0.03, 0.26, second - first);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // En pixels des images du jeu, comme les rayons.
    let place = floor(in.world_position.xy / 2.0) * 2.0;
    let clock = shape.z;
    // Combien de soleil arrive ici, et a quelle profondeur dans le sol.
    let sun = in.uv.x;
    let deep = in.uv.y;
    // Le sol est vu presque de face : la resille y est couchee, encore plus sur le
    // sable du dessus.
    let flat = vec2(place.x, 1.9 * place.y + 70.0 * max(-deep, 0.0)) / MESH;
    let lines = web(flat + vec2(0.10 * clock, 0.0), 1.1 * clock);
    let ray = beam(place.x, shape.x - place.y, clock);
    let light = saturate(0.25 * ray + lines * (0.35 + 0.65 * ray)) * sun;
    let step = floor(light * SHADES + 0.5) / SHADES;
    let fade = floor((1.0 - smoothstep(0.2, 1.0, deep)) * SHADES + 0.5) / SHADES;
    let change = mix(vec3(1.0), mix(DIM, LIT, step), fade * shape.w);
    // Le melange la double : a la moitie, le sol ne change pas.
    var color = 0.5 * change;
@if(SRGB_OUTPUT)
    color = 0.5 * linear_to_srgb(change);
    return vec4(color, 0.5);
}
