//! Les images envoyees a l'invite (voir mirror.rs), en tres peu d'octets : rien
//! que ce qui a change depuis celles qu'il a deja recues.

use std::collections::BTreeMap;

use bevy::prelude::*;

/// Une image du niveau, prete a voyager. Tout est arrondi : deux images pareilles
/// a l'ecran sont egales.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pic {
    /// Son milieu, en huitiemes d'unite.
    place: [i32; 2],
    /// En centiemes.
    depth: i32,
    /// En milliemes de radian.
    turn: i32,
    /// En quarts d'unite.
    size: [i32; 2],
    /// Le morceau du fichier : gauche, haut, largeur, hauteur. Vide : tout.
    rect: [i32; 4],
    /// Le fichier (voir `Files` dans mirror.rs). 0 : un carre blanc.
    pub file: u32,
    /// Retournee, repetee : voir `FLIP_X`...
    pub flags: u8,
    /// En 256es : l'orange pousse au bleu depasse 1.
    color: [i32; 4],
}

pub const FLIP_X: u8 = 1;
pub const FLIP_Y: u8 = 2;
/// Repetee vers le haut, comme une chaine ou un laser.
pub const TILED: u8 = 4;

pub type Pics = BTreeMap<u16, Pic>;

impl Default for Pic {
    fn default() -> Self {
        Self {
            place: [0; 2],
            depth: 0,
            turn: 0,
            size: [0; 2],
            rect: [0; 4],
            file: 0,
            flags: 0,
            color: [256; 4],
        }
    }
}

fn round(value: f32, parts: f32) -> i32 {
    (value * parts).round() as i32
}

impl Pic {
    pub fn new(place: Vec3, turn: f32, size: Vec2) -> Self {
        Self {
            place: [round(place.x, 8.0), round(place.y, 8.0)],
            depth: round(place.z, 100.0),
            turn: round(turn, 1000.0),
            size: [round(size.x, 4.0), round(size.y, 4.0)],
            ..default()
        }
    }

    pub fn cut(&mut self, rect: Option<Rect>) {
        self.rect = rect.map_or([0; 4], |rect| {
            let size = rect.size();
            [rect.min.x, rect.min.y, size.x, size.y].map(|side| round(side, 1.0))
        });
    }

    pub fn paint(&mut self, color: Color) {
        let color = color.to_linear();
        let parts = [color.red, color.green, color.blue, color.alpha];
        self.color = parts.map(|part| round(part, 256.0));
    }

    pub fn place(&self) -> Vec2 {
        IVec2::from(self.place).as_vec2() / 8.0
    }

    pub fn depth(&self) -> f32 {
        self.depth as f32 / 100.0
    }

    pub fn turn(&self) -> f32 {
        self.turn as f32 / 1000.0
    }

    pub fn size(&self) -> Vec2 {
        IVec2::from(self.size).as_vec2() / 4.0
    }

    pub fn rect(&self) -> Option<Rect> {
        let [x, y, width, height] = self.rect.map(|side| side as f32);
        (width > 0.0).then(|| Rect::new(x, y, x + width, y + height))
    }

    pub fn color(&self) -> Color {
        let [red, green, blue, alpha] = self.color.map(|part| part as f32 / 256.0);
        Color::linear_rgba(red, green, blue, alpha)
    }
}

// Ce qui a change, dans l'ordre ou c'est ecrit.
const PLACE: u8 = 1;
const RECT: u8 = 2;
const SIZE: u8 = 4;
const TURN: u8 = 8;
const COLOR: u8 = 16;
const LOOK: u8 = 32;

/// Les petits nombres prennent peu d'octets.
fn write(out: &mut Vec<u8>, mut value: u32) {
    while value >= 0x80 {
        out.push(value as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

/// L'ecart avec avant, negatif ou non.
fn write_gap(out: &mut Vec<u8>, now: i32, before: i32) {
    let gap = now.wrapping_sub(before);
    write(out, ((gap << 1) ^ (gap >> 31)) as u32);
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn byte(&mut self) -> Option<u8> {
        let (&first, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(first)
    }

    fn read(&mut self) -> Option<u32> {
        let mut value = 0;
        for shift in (0..32).step_by(7) {
            let byte = self.byte()?;
            value |= u32::from(byte & 0x7f) << shift;
            if byte < 0x80 {
                return Some(value);
            }
        }
        None
    }

    fn gaps<const N: usize>(&mut self, before: &mut [i32; N]) -> Option<()> {
        for value in before {
            let gap = self.read()?;
            *value = value.wrapping_add((gap >> 1) as i32 ^ -((gap & 1) as i32));
        }
        Some(())
    }

    fn id(&mut self, last: &mut u32) -> Option<u16> {
        *last = last.checked_add(self.read()?)?;
        u16::try_from(*last).ok()
    }
}

/// Ce qu'il faut pour passer de `before` a `now`.
pub fn pack(before: &Pics, now: &Pics) -> Vec<u8> {
    let mut out = Vec::new();
    let gone: Vec<_> = before.keys().filter(|id| !now.contains_key(id)).collect();
    write(&mut out, gone.len() as u32);
    let mut last = 0;
    for &id in gone {
        write(&mut out, u32::from(id - last));
        last = id;
    }
    let mut last = 0;
    for (&id, pic) in now {
        let old = before.get(&id);
        if old == Some(pic) {
            continue;
        }
        let old = old.copied().unwrap_or_default();
        write(&mut out, u32::from(id - last));
        last = id;
        let look = |pic: &Pic| (pic.file, pic.flags, pic.depth);
        let mut mask = 0;
        for (part, changed) in [
            (PLACE, pic.place != old.place),
            (RECT, pic.rect != old.rect),
            (SIZE, pic.size != old.size),
            (TURN, pic.turn != old.turn),
            (COLOR, pic.color != old.color),
            (LOOK, look(pic) != look(&old)),
        ] {
            mask |= if changed { part } else { 0 };
        }
        out.push(mask);
        let mut gaps = |part: u8, now: &[i32], before: &[i32]| {
            if mask & part != 0 {
                for (&now, &before) in now.iter().zip(before) {
                    write_gap(&mut out, now, before);
                }
            }
        };
        gaps(PLACE, &pic.place, &old.place);
        gaps(RECT, &pic.rect, &old.rect);
        gaps(SIZE, &pic.size, &old.size);
        gaps(TURN, &[pic.turn], &[old.turn]);
        gaps(COLOR, &pic.color, &old.color);
        gaps(LOOK, &[pic.depth], &[old.depth]);
        if mask & LOOK != 0 {
            out.extend(pic.file.to_le_bytes());
            out.push(pic.flags);
        }
    }
    out
}

/// L'inverse. Rien si le message est abime.
pub fn unpack(before: &Pics, bytes: &[u8]) -> Option<Pics> {
    let mut reader = Reader(bytes);
    let mut pics = before.clone();
    let mut last = 0;
    for _ in 0..reader.read()? {
        pics.remove(&reader.id(&mut last)?);
    }
    let mut last = 0;
    while !reader.0.is_empty() {
        let id = reader.id(&mut last)?;
        let mut pic = pics.get(&id).copied().unwrap_or_default();
        let mask = reader.byte()?;
        if mask & PLACE != 0 {
            reader.gaps(&mut pic.place)?;
        }
        if mask & RECT != 0 {
            reader.gaps(&mut pic.rect)?;
        }
        if mask & SIZE != 0 {
            reader.gaps(&mut pic.size)?;
        }
        if mask & TURN != 0 {
            reader.gaps(std::array::from_mut(&mut pic.turn))?;
        }
        if mask & COLOR != 0 {
            reader.gaps(&mut pic.color)?;
        }
        if mask & LOOK != 0 {
            reader.gaps(std::array::from_mut(&mut pic.depth))?;
            let file = [
                reader.byte()?,
                reader.byte()?,
                reader.byte()?,
                reader.byte()?,
            ];
            pic.file = u32::from_le_bytes(file);
            pic.flags = reader.byte()?;
        }
        pics.insert(id, pic);
    }
    Some(pics)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some() -> Pics {
        let pic = |i: u16| {
            let far = f32::from(i) * 210.0;
            let mut pic = Pic::new(Vec3::new(far, -40.5, 2.5), -0.4, Vec2::new(32.0, 48.0));
            pic.cut(Some(Rect::new(18.0, 36.0, 34.0, 52.0)));
            pic.paint(Color::linear_rgba(0.06, 2.4, 40.0, 0.5));
            (pic.file, pic.flags) = (0xdead_beef, FLIP_X | TILED);
            (i * 700, pic)
        };
        (0..60).map(pic).collect()
    }

    #[test]
    fn pictures_survive_the_trip() {
        let (none, before) = (Pics::new(), some());
        assert_eq!(unpack(&none, &pack(&none, &before)).as_ref(), Some(&before));
        let mut now = before.clone();
        now.remove(&700);
        now.remove(&2100);
        now.insert(9, Pic::default());
        now.get_mut(&1400).unwrap().place[0] -= 3;
        now.get_mut(&0).unwrap().paint(Color::WHITE);
        let bytes = pack(&before, &now);
        assert_eq!(unpack(&before, &bytes), Some(now));
        assert!(bytes.len() < 40, "{} octets", bytes.len());
        let pic = before[&700];
        assert_eq!((pic.place(), pic.depth()), (Vec2::new(210.0, -40.5), 2.5));
        assert_eq!(pic.rect(), Some(Rect::new(18.0, 36.0, 34.0, 52.0)));
    }

    /// Rien n'a bouge : rien, ou presque, a envoyer.
    #[test]
    fn stillness_is_free() {
        assert_eq!(pack(&some(), &some()), [0]);
    }

    /// Un message coupe ou abime ne fait jamais tomber le jeu.
    #[test]
    fn a_broken_message_is_ignored() {
        let bytes = pack(&Pics::new(), &some());
        for end in 0..bytes.len() {
            let _ = unpack(&Pics::new(), &bytes[..end]);
            let mut wrong = bytes.clone();
            wrong[end] ^= 0xff;
            let _ = unpack(&some(), &wrong);
        }
        assert_eq!(unpack(&Pics::new(), &[0xff; 9]), None);
        assert_eq!(unpack(&Pics::new(), &[]), None);
    }
}
