// La mer et la lave : les images de liquids.png, dont la surface se souleve et se creuse. Un
// remous part de chaque plongeon et rebondit sur les bords. Voir src/water.rs.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
@if(SRGB_OUTPUT)
import bevy_render::color_operations::linear_to_srgb;

struct Shape {
    // Bord gauche, bord droit, heure, et le haut de la case de la surface.
    place: vec4<f32>,
    // Ligne, transparence en haut et au fond, devant ?
    look: vec4<f32>,
    foam: vec4<f32>,
    // Place, age, force, et le haut de leur liquide.
    ripples: array<vec4<f32>, 16>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var liquids: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var tops: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> shape: Shape;

// Les vagues avancent a cette vitesse.
const SPEED: f32 = 150.0;
const FPS: f32 = 6.0;
// La lave est plus epaisse : tout y est plus lent, et plus bas.
const LAVA_SPEED: f32 = 85.0;
const LAVA_FPS: f32 = 5.0;

fn is_lava() -> bool {
    return shape.look.x < 0.5;
}

// Ce remous est-il dans ce liquide ?
fn is_here(ripple: vec4<f32>) -> bool {
    let inside = ripple.x >= shape.place.x && ripple.x <= shape.place.y;
    return inside && abs(ripple.w - shape.place.w) < 1.0;
}

fn chance(at: vec2<f32>) -> f32 {
    let near = at - floor(at / 289.0) * 289.0;
    return fract(sin(dot(near, vec2(12.9898, 78.233))) * 43758.547);
}

// La hauteur d'un remous, a cette distance.
fn swell(far: f32, age: f32, force: f32) -> f32 {
    let front = select(SPEED, LAVA_SPEED, is_lava()) * age;
    let reached = 1.0 - smoothstep(front - 10.0, front + 26.0, far);
    let size = 19.0 * force * exp(-1.5 * age) / (1.0 + far / 150.0);
    // D'abord un creux, sous celui qui plonge.
    return -size * cos((far - front) / 15.0) * reached;
}

// La hauteur de l'eau ici, en unites.
fn height(x: f32) -> f32 {
    let left = shape.place.x;
    let right = shape.place.y;
    var up = 0.0;
    for (var i = 0; i < 16; i++) {
        let ripple = shape.ripples[i];
        // Les places vides sont a la fin.
        if ripple.z <= 0.0 {
            break;
        }
        if !is_here(ripple) {
            continue;
        }
        up += swell(abs(x - ripple.x), ripple.y, ripple.z);
        // Celles qui reviennent des bords, comme venues de l'autre cote.
        up += 0.6 * swell(x + ripple.x - 2.0 * left, ripple.y, ripple.z);
        up += 0.6 * swell(2.0 * right - x - ripple.x, ripple.y, ripple.z);
    }
    // Le clapotis contre les bords.
    let edge = min(x - left, right - x);
    let clock = shape.place.z;
    if is_lava() {
        up += 2.5 * exp(-edge / 26.0) * sin(clock * 1.5 + edge / 13.0);
        // Sa case peut etre la seule : on ne doit pas en voir le fond.
        return clamp(0.8 * up, -14.0, 26.0);
    }
    up += 4.5 * exp(-edge / 26.0) * sin(clock * 2.6 + edge / 13.0);
    return clamp(up, -26.0, 34.0);
}

// L'ecume : autour des plongeons, et contre les bords.
fn foam(x: f32) -> f32 {
    var white = 0.0;
    for (var i = 0; i < 16; i++) {
        let ripple = shape.ripples[i];
        if ripple.z <= 0.0 {
            break;
        }
        if !is_here(ripple) {
            continue;
        }
        let wide = 12.0 + 95.0 * ripple.z * (1.0 - exp(-2.5 * ripple.y));
        let near = 1.0 - smoothstep(0.5 * wide, wide, abs(x - ripple.x));
        white = max(white, near * min(2.2 * ripple.z, 1.0) * exp(-1.1 * ripple.y));
    }
    let edge = min(x - shape.place.x, shape.place.y - x);
    let lap = 0.55 + 0.25 * sin(shape.place.z * 2.6);
    return max(white, lap * (1.0 - smoothstep(4.0, 20.0, edge)));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // En pixels des images du jeu : deux unites chacun.
    var at = floor(in.world_position.xy / 2.0);
    // La surface de la mer est dans la case du dessous de 32.
    at.y += 32.0 - shape.place.w / 2.0;
    let x = at.x * 2.0 + 1.0;
    let clock = shape.place.z;
    let frame = i32(floor(clock * select(FPS, LAVA_FPS, is_lava()))) % 8;
    let kind = i32(shape.look.x);
    let across = i32(at.x - floor(at.x / 16.0) * 16.0);
    let column = i32(floor(at.x / 16.0) - floor(at.x / 64.0) * 4.0);

    var lift = 0.0;
    if at.y > 4.0 {
        lift = round(height(x) / 2.0);
    }
    // Depuis le haut de la case ou est la surface, vers le bas.
    let down = i32(31.0 - (at.y - lift));
    var color = vec4(0.0);
    if down >= 0 && down < 16 {
        let line = kind * 20 + column;
        color = textureLoad(liquids, vec2(18 * frame + 1 + across, 18 * line + 1 + down), 0);
        color.a *= shape.look.y;
    } else if down >= 16 {
        // Le fond, lui, ne bouge pas.
        let deep = 31 - i32(at.y) - 16;
        let row = (((deep % 64) + 64) % 64);
        let line = kind * 20 + 4 + 4 * (row / 16) + column;
        color = textureLoad(liquids, vec2(18 * frame + 1 + across, 18 * line + 1 + row % 16), 0);
        // De plus en plus sombre.
        let dark = select(0.09, 0.0, is_lava());
        let light = 1.0 - dark * f32(clamp(1 + deep / 16, 0, 6));
        color = vec4(color.rgb * pow(light, 2.2), color.a * shape.look.z);
    }

    if shape.look.w < 0.5 {
        // Derriere les vagues, la surface vue de haut.
        let row = 39 - i32(at.y - lift);
        if color.a <= 0.0 && row >= 0 && row < 14 {
            let line = kind * 4 + column;
            color = textureLoad(tops, vec2(18 * frame + 1 + across, 16 * line + 1 + row), 0);
        }
    } else if color.a > 0.0 && down < 16 {
        // Des reflets qui s'allument et s'eteignent, couches sur l'eau.
        let spot = vec2(floor((at.x + 3.0 * f32(down)) / 5.0), f32(down));
        let turn = clock * 0.9 + chance(spot) * 9.0;
        let lit = chance(spot + vec2(floor(turn) * 7.0, 31.0));
        if down > 4 && lit > 0.93 && abs(fract(turn) - 0.5) < 0.3 {
            color = vec4(shape.foam.rgb, 0.8);
        }
        // L'ecume mousse sous la crete.
        let grain = chance(vec2(at.x, f32(down) + floor(clock * 5.0) * 3.0));
        if foam(x) > 0.18 * f32(down - 4) + 0.55 * grain {
            color = vec4(shape.foam.rgb, 0.95);
        }
    }
@if(SRGB_OUTPUT)
    color = vec4(linear_to_srgb(color.rgb), color.a);
    return color;
}
