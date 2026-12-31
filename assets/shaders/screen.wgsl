// Agrandit l'image du jeu a la taille de l'ecran, puis applique les effets de
// la page Image et le filtre pour daltoniens. Voir src/graphics.rs.
//
// `easu` et ses deux fonctions sont une traduction de la passe EASU de FSR 1
// (ffx_fsr1.h), sous licence MIT :
//
// Copyright (c) 2021 Advanced Micro Devices, Inc. All rights reserved.
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files(the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and / or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions :
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.

struct Look {
    // Taille de l'image du jeu, puis de l'ecran, en pixels.
    input: vec2<f32>,
    output: vec2<f32>,
    // 1 : FSR. 0 : agrandissement simple.
    fsr: u32,
    // 0 : aucun, 1 : protanopie, 2 : deuteranopie, 3 : tritanopie.
    color_filter: u32,
    color_strength: f32,
    // 0 : neutre.
    brightness: f32,
    // 1 : neutres.
    contrast: f32,
    saturation: f32,
    // 0 : absents.
    vignette: f32,
    aberration: f32,
    grain: f32,
    crt: f32,
    time: f32,
    // Un pixel des images du jeu, la hauteur de la surface de l'eau, et l'eclat
    // des ondes de choc.
    dot: f32,
    surface: f32,
    glint: f32,
    // Leur centre, leur rayon et leur force. Voir src/shock.rs.
    waves: array<vec4<f32>, 8>,
}

@group(2) @binding(0) var<uniform> look: Look;
@group(2) @binding(1) var image: texture_2d<f32>;
@group(2) @binding(2) var image_sampler: sampler;

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    let low = c * 12.92;
    let high = 1.055 * pow(max(c, vec3(0.0)), vec3(1.0 / 2.4)) - 0.055;
    return select(high, low, c <= vec3(0.0031308));
}

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    let low = c / 12.92;
    let high = pow((max(c, vec3(0.0)) + 0.055) / 1.055, vec3(2.4));
    return select(high, low, c <= vec3(0.04045));
}

// Un pixel de l'image du jeu, en sRGB : FSR attend des couleurs perceptuelles.
fn tap(place: vec2<i32>) -> vec3<f32> {
    let last = vec2<i32>(look.input) - 1;
    return to_srgb(textureLoad(image, clamp(place, vec2(0), last), 0).rgb);
}

fn luma(c: vec3<f32>) -> f32 {
    return c.b * 0.5 + (c.r * 0.5 + c.g);
}

// Direction et longueur du bord : (dir.x, dir.y, len), ponderees par `w`.
//    a
//  b c d
//    e
fn easu_set(w: f32, a: f32, b: f32, c: f32, d: f32, e: f32) -> vec3<f32> {
    let dir_x = d - b;
    var len_x = saturate(abs(dir_x) / max(max(abs(d - c), abs(c - b)), 1e-5));
    len_x *= len_x;
    let dir_y = e - a;
    var len_y = saturate(abs(dir_y) / max(max(abs(e - c), abs(c - a)), 1e-5));
    len_y *= len_y;
    return vec3(dir_x, dir_y, len_x + len_y) * w;
}

// Une couleur, multipliee par son poids, et ce poids.
fn easu_tap(off: vec2<f32>, dir: vec2<f32>, len: vec2<f32>, lob: f32, clp: f32, c: vec3<f32>) -> vec4<f32> {
    let v = vec2(off.x * dir.x + off.y * dir.y, off.y * dir.x - off.x * dir.y) * len;
    let d2 = min(dot(v, v), clp);
    // Une approximation de lanczos2, sans sin().
    var wb = 2.0 / 5.0 * d2 - 1.0;
    var wa = lob * d2 - 1.0;
    wb *= wb;
    wa *= wa;
    wb = 25.0 / 16.0 * wb - (25.0 / 16.0 - 1.0);
    let w = wb * wa;
    return vec4(c * w, w);
}

fn easu(pixel: vec2<f32>) -> vec3<f32> {
    let position = pixel * look.input / look.output - 0.5;
    let corner = floor(position);
    let pp = position - corner;
    let f0 = vec2<i32>(corner);
    //    b c
    //  e f g h
    //  i j k l
    //    n o
    let b = tap(f0 + vec2(0, -1));
    let c = tap(f0 + vec2(1, -1));
    let e = tap(f0 + vec2(-1, 0));
    let f = tap(f0);
    let g = tap(f0 + vec2(1, 0));
    let h = tap(f0 + vec2(2, 0));
    let i = tap(f0 + vec2(-1, 1));
    let j = tap(f0 + vec2(0, 1));
    let k = tap(f0 + vec2(1, 1));
    let l = tap(f0 + vec2(2, 1));
    let n = tap(f0 + vec2(0, 2));
    let o = tap(f0 + vec2(1, 2));
    let fl = luma(f);
    let gl = luma(g);
    let jl = luma(j);
    let kl = luma(k);
    let edge = easu_set((1.0 - pp.x) * (1.0 - pp.y), luma(b), luma(e), fl, gl, jl)
        + easu_set(pp.x * (1.0 - pp.y), luma(c), fl, gl, luma(h), kl)
        + easu_set((1.0 - pp.x) * pp.y, fl, luma(i), jl, kl, luma(n))
        + easu_set(pp.x * pp.y, gl, jl, kl, luma(l), luma(o));
    var dir = edge.xy;
    let square = dot(dir, dir);
    if square < 1.0 / 32768.0 {
        dir = vec2(1.0, 0.0);
    } else {
        dir *= inverseSqrt(square);
    }
    var len = edge.z * 0.5;
    len *= len;
    let stretch = dot(dir, dir) / max(abs(dir.x), abs(dir.y));
    let len2 = vec2(1.0 + (stretch - 1.0) * len, 1.0 - 0.5 * len);
    let lob = 0.5 + (1.0 / 4.0 - 0.04 - 0.5) * len;
    let clp = 1.0 / lob;
    let sum = easu_tap(vec2(0.0, -1.0) - pp, dir, len2, lob, clp, b)
        + easu_tap(vec2(1.0, -1.0) - pp, dir, len2, lob, clp, c)
        + easu_tap(vec2(-1.0, 1.0) - pp, dir, len2, lob, clp, i)
        + easu_tap(vec2(0.0, 1.0) - pp, dir, len2, lob, clp, j)
        + easu_tap(vec2(0.0, 0.0) - pp, dir, len2, lob, clp, f)
        + easu_tap(vec2(-1.0, 0.0) - pp, dir, len2, lob, clp, e)
        + easu_tap(vec2(1.0, 1.0) - pp, dir, len2, lob, clp, k)
        + easu_tap(vec2(2.0, 1.0) - pp, dir, len2, lob, clp, l)
        + easu_tap(vec2(2.0, 0.0) - pp, dir, len2, lob, clp, h)
        + easu_tap(vec2(1.0, 0.0) - pp, dir, len2, lob, clp, g)
        + easu_tap(vec2(1.0, 2.0) - pp, dir, len2, lob, clp, o)
        + easu_tap(vec2(0.0, 2.0) - pp, dir, len2, lob, clp, n);
    // Pas de halo : on reste entre les quatre pixels les plus proches.
    let low = min(min(f, g), min(j, k));
    let high = max(max(f, g), max(j, k));
    return clamp(sum.rgb / sum.a, low, high);
}

// La couleur a cette place de l'ecran, en sRGB.
fn scene(pixel: vec2<f32>) -> vec3<f32> {
    if look.fsr == 1u {
        return easu(pixel);
    }
    return to_srgb(textureSampleLevel(image, image_sampler, pixel / look.output, 0.0).rgb);
}

// Ce que voit un oeil daltonien (Machado, Oliveira et Fernandes, 2009), puis ce
// qu'il perd, reporte sur les couleurs qu'il distingue. En lineaire.
fn help_colors(c: vec3<f32>) -> vec3<f32> {
    var seen: vec3<f32>;
    if look.color_filter == 1u {
        seen = vec3(
            dot(c, vec3(0.152286, 1.052583, -0.204868)),
            dot(c, vec3(0.114503, 0.786281, 0.099216)),
            dot(c, vec3(-0.003882, -0.048116, 1.051998)),
        );
    } else if look.color_filter == 2u {
        seen = vec3(
            dot(c, vec3(0.367322, 0.860646, -0.227968)),
            dot(c, vec3(0.280085, 0.672501, 0.047413)),
            dot(c, vec3(-0.011820, 0.042940, 0.968881)),
        );
    } else {
        seen = vec3(
            dot(c, vec3(1.255528, -0.076749, -0.178779)),
            dot(c, vec3(-0.078411, 0.930809, 0.147602)),
            dot(c, vec3(0.004733, 0.691367, 0.303900)),
        );
    }
    let lost = c - seen;
    var shift: vec3<f32>;
    if look.color_filter == 3u {
        shift = vec3(lost.r + 0.7 * lost.b, lost.g + 0.7 * lost.b, 0.0);
    } else {
        shift = vec3(0.0, lost.g + 0.7 * lost.r, lost.b + 0.7 * lost.r);
    }
    return saturate(c + shift * look.color_strength);
}

fn noise(place: vec2<f32>) -> f32 {
    let p = fract(vec3(place.xyx) * 0.1031 + look.time);
    let q = p + dot(p, p.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

// L'eau comprimee devie la lumiere : de combien l'image est deplacee ici, et ce
// que l'onde l'eclaircit. En pixels des images du jeu, comme tout le reste.
fn shock(pixel: vec2<f32>) -> vec3<f32> {
    let place = (floor(pixel / look.dot) + 0.5) * look.dot;
    var bent = vec3(0.0);
    if place.y < look.surface {
        return bent;
    }
    for (var i = 0; i < 8; i++) {
        let wave = look.waves[i];
        if wave.w <= 0.0 {
            continue;
        }
        let away = place - wave.xy;
        let far = max(length(away), 0.001);
        // Devant le front, l'eau n'a pas encore bouge ; derriere, elle ondule.
        let behind = (wave.z - far) / look.dot;
        if behind < -1.0 || behind > 16.0 {
            continue;
        }
        let swell = sin(saturate((behind + 1.0) / 17.0) * 6.2831853);
        bent += vec3(-away / far * swell * 7.0 * wave.w, 0.0);
        // Un trait fin et clair, puis un creux a peine plus sombre.
        let crest = 1.0 - smoothstep(0.4, 1.5, abs(behind));
        let trough = 1.0 - smoothstep(0.0, 3.0, abs(behind - 5.0));
        bent.z += (0.55 * crest - 0.10 * trough) * wave.w;
    }
    return vec3(round(bent.xy) * look.dot, bent.z * look.glint);
}

@fragment
fn fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let wave = shock(position.xy);
    let pixel = position.xy + wave.xy;
    let from_center = position.xy / look.output - 0.5;
    var color = scene(pixel);
    if look.aberration > 0.0 {
        let shift = from_center * look.aberration * 0.006 * look.output;
        color.r = scene(pixel + shift).r;
        color.b = scene(pixel - shift).b;
    }

    color += vec3(0.6, 0.92, 1.0) * wave.z;

    color = (color - 0.5) * look.contrast + 0.5;
    let gray = dot(color, vec3(0.299, 0.587, 0.114));
    color = saturate(mix(vec3(gray), color, look.saturation));
    color = pow(color, vec3(exp2(-look.brightness)));

    if look.color_filter != 0u {
        color = to_srgb(help_colors(to_linear(color)));
    }
    if look.crt > 0.0 {
        // 240 lignes, comme une vieille tele, et des colonnes rouge, vert, bleu.
        let line = 0.5 + 0.5 * cos(position.y / look.output.y * 240.0 * 6.2831853);
        color *= 1.12 - 0.34 * line;
        let column = u32(position.x / max(look.output.y / 1080.0, 1.0)) % 3u;
        var mask = vec3(0.92);
        mask[column] = 1.08;
        color *= mask;
    }
    if look.vignette > 0.0 {
        let edge = smoothstep(0.35, 0.8, length(from_center * vec2(1.1, 1.0)));
        color *= 1.0 - edge * look.vignette;
    }
    if look.grain > 0.0 {
        // Des grains de la meme taille sur tous les ecrans.
        let size = max(look.output.y / 720.0, 1.0);
        color += (noise(floor(position.xy / size)) - 0.5) * 0.18 * look.grain;
    }
    return vec4(to_linear(saturate(color)), 1.0);
}
