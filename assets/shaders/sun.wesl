// Le soleil dans l'eau : la ou passent ses rayons. Partage par rays.wesl et
// caustics.wesl, pour que la lumiere du fond suive toujours les rayons.

fn chance(at: f32) -> f32 {
    return fract(sin((at - floor(at / 289.0) * 289.0) * 12.9898) * 43758.547);
}

fn noise(at: f32) -> f32 {
    let part = fract(at);
    return mix(chance(floor(at)), chance(floor(at) + 1.0), part * part * (3.0 - 2.0 * part));
}

// La force des rayons a cette place, `down` sous la surface : de 0 a 1.
fn beam(x: f32, down: f32, clock: f32) -> f32 {
    // La meme pente partout, du debut a la fin du niveau.
    let across = x + 0.5 * down;
    let wide = noise(across / 58.0 + clock * 0.10);
    let thin = noise(across / 23.0 - clock * 0.16 + 40.0);
    return smoothstep(0.42, 0.85, 0.6 * wide + 0.4 * thin);
}
