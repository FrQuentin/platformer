// Une flaque : la scene filmee par une petite camera, a l'envers et un peu
// tassee. Des ronds y courent. En gros pixels, comme le reste. Voir src/puddle.rs.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
@if(SRGB_OUTPUT)
import bevy_render::color_operations::linear_to_srgb;

struct Shape {
    // Son milieu, le dessus du sol, sa moitie, et l'heure.
    place: vec4<f32>,
    // Le coin en bas a gauche de la scene filmee, et ce que l'eau en cache.
    view: vec4<f32>,
    // La couleur de l'eau, et l'eclat du reflet.
    tint: vec4<f32>,
    // Leur place, leur age de 0 a 1, et leur force.
    ripples: array<vec4<f32>, 8>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var scene: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> shape: Shape;

// En pixels : sa profondeur, et ce qui depasse derriere les pieds.
const DEEP: f32 = 15.0;
const BACK: f32 = 6.0;
// On la voit de biais : le reflet est tasse, les ronds sont aplatis.
const SQUASH: f32 = 1.7;
const FLAT: f32 = 2.6;
// Jusqu'ou va un rond, en pixels.
const REACH: f32 = 30.0;

// `at` : depuis son milieu, vers la droite et vers le bas.
fn is_wet(at: vec2<f32>) -> bool {
    let half = shape.place.z / 2.0;
    let across = at.x / half;
    if abs(across) >= 1.0 {
        return false;
    }
    // Son bord n'est pas tout a fait rond.
    let seed = shape.place.x * 0.37;
    let wave = 0.9 * sin(at.x * 0.45 + seed) + 0.7 * sin(at.x * 0.21 - seed);
    let oval = sqrt(1.0 - across * across);
    return at.y > -BACK * oval && at.y < (DEEP - 1.6 + wave) * oval;
}

fn load(place: vec2<f32>) -> vec3<f32> {
    let size = vec2<i32>(textureDimensions(scene));
    let at = vec2<i32>(floor(place));
    let spot = clamp(vec2(at.x, size.y - 1 - at.y), vec2(0), size - 1);
    return textureLoad(scene, spot, 0).rgb;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let pixel = floor(in.world_position.xy / 2.0) + 0.5;
    let middle = shape.place.xy / 2.0;
    let at = vec2(pixel.x - middle.x, middle.y - pixel.y);
    if !is_wet(at) {
        discard;
    }
    let clock = shape.place.w;
    // L'eau n'est jamais tout a fait lisse.
    var shift = 0.75 * sin(at.y * 0.9 + clock * 1.6 + shape.place.x);
    var shine = 0.0;
    for (var i = 0; i < 8; i++) {
        let ripple = shape.ripples[i];
        if ripple.z <= 0.0 {
            break;
        }
        let away = vec2(pixel.x - ripple.x / 2.0, (at.y - 2.0) * FLAT);
        let gap = length(away) - REACH * sqrt(ripple.y) * (0.5 + 0.5 * ripple.z);
        let left = ripple.z * (1.0 - ripple.y);
        shift += 2.2 * left * sin(gap * 0.7) * exp(-abs(gap) * 0.12);
        if abs(gap) < 1.1 {
            shine = max(shine, left);
        }
    }
    let down = max(at.y, 0.5);
    var up = middle.y + 1.0 + (down - 0.5) * SQUASH;
    // Derriere ses pieds, c'est le decor qu'on voit, plus haut que les bulles.
    if at.y < 0.0 {
        up = middle.y + 66.0 - at.y * SQUASH;
    }
    let spot = vec2(pixel.x + round(shift), up) - shape.view.xy / 2.0;
    // Deux lignes a la fois : tasse, il en perdrait.
    let seen = 0.5 * (load(spot) + load(spot + vec2(0.0, 1.0))) * shape.tint.a;
    var color = mix(seen, shape.tint.rgb, shape.view.z + 0.02 * down);
    // Les deux se fondent l'un dans l'autre a la hauteur des pieds.
    color = mix(color, shape.tint.rgb, 0.45 * exp(-0.45 * max(at.y, 0.0)));
    // Le bord accroche la lumiere, et les ronds aussi.
    let light = vec3(0.45, 0.55, 0.8);
    if !is_wet(at + vec2(0.0, 1.0)) {
        color = mix(color, light, 0.5);
    } else if !is_wet(at - vec2(0.0, 1.0)) {
        color = mix(color, light, 0.3);
    }
    color = mix(color, vec3(0.75, 0.85, 1.0), 0.5 * shine);
@if(SRGB_OUTPUT)
    color = linear_to_srgb(color);
    return vec4(color, 1.0);
}
