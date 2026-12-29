//! What every set of the present has on: Time Fly itself. Its picture stands over a bar that
//! fills, as on its page while it loads, and then its globe turns, with the fly before it.
//!
//! `tools/bakers/bake_tv_time_fly.py` makes the pictures.

use std::sync::OnceLock;

use bevy_math::{Vec2, vec2};
use timefly_texgen::{hash3, smooth, unit};

use super::canvas::{Rgb, rgb};
use super::{cover, oval, slab};

/// The picture's size (texels), as wide as today's screens.
pub const SIZE: [u32; 2] = [320, 180];
/// How long (s) it loads, how long the globe turns after, and how long each takes to appear.
const LOADS_S: f32 = 20.0;
const TURNS_S: f32 = 40.0;
const FADE_S: f32 = 0.7;

/// The pictures that are baked, and their sizes: 256 colours and then an index a texel.
const PREVIEW: (&[u8], [usize; 2]) = (include_bytes!("preview.idx"), [240, 120]);
const EARTH: (&[u8], [usize; 2]) = (include_bytes!("earth.idx"), [360, 180]);
/// The lines of words, a byte a texel, each of the same size.
const WORDS: &[u8] = include_bytes!("words.a8");
const LINE: [usize; 2] = [200, 14];
/// The label of the slider's end, which comes after the lines of the loading.
const PRESENT: usize = 4;

/// When (s) each line of the loading comes, and how full the bar is then.
const STAGES: [(f32, f32); 5] = [
    (0.0, 0.0),
    (3.0, 0.08),
    (11.0, 0.62),
    (14.0, 0.7),
    (19.4, 1.0),
];
const GROUND: u32 = 0x101c28;
const LIGHT: u32 = 0x87c8f5;
/// The bar's left and top corner and its size.
const BAR: [[f32; 2]; 2] = [[105.0, 163.0], [110.0, 4.0]];

/// The globe's middle and radius, how far north it is seen from, and where the slider is.
const MIDDLE: Vec2 = Vec2::new(160.0, 78.0);
const RADIUS: f32 = 68.0;
const SEEN_FROM_N: f32 = 0.3;
const SLIDER_Y: f32 = 158.0;
const SLIDER_X: [f32; 2] = [40.0, 280.0];

struct Picture {
    texels: Vec<Rgb>,
    size: [usize; 2],
}

impl Picture {
    fn unpacked((bytes, size): (&[u8], [usize; 2])) -> Self {
        let (colours, texels) = bytes.split_at(768);
        let of = |k: &u8| [0, 1, 2].map(|c| f32::from(colours[usize::from(*k) * 3 + c]) / 255.0);
        Self {
            texels: texels.iter().map(of).collect(),
            size,
        }
    }

    /// Between the texels at `x`, which goes round, and `y`.
    fn at(&self, x: f32, y: f32) -> Rgb {
        let [wide, high] = self.size;
        let (x, y) = (x - 0.5, (y - 0.5).clamp(0.0, high as f32 - 1.0));
        let row = |v: usize| {
            let u = x.floor();
            let texel = |u: f32| self.texels[v * wide + u.rem_euclid(wide as f32) as usize % wide];
            mixed(texel(u), texel(u + 1.0), x - u)
        };
        let v = y as usize;
        mixed(row(v), row((v + 1).min(high - 1)), y.fract())
    }
}

fn mixed(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

/// A picture that is being drawn.
#[derive(Clone)]
struct Screen(Vec<Rgb>);

impl Screen {
    fn new(ground: u32) -> Self {
        Self(vec![rgb(ground); (SIZE[0] * SIZE[1]) as usize])
    }

    /// Paints `c` over the box from `lo` to `hi`, as much of it as `share` says for each texel's
    /// middle.
    fn paint(&mut self, lo: Vec2, hi: Vec2, c: Rgb, share: impl Fn(Vec2) -> f32) {
        let [wide, high] = SIZE;
        for y in lo.y.max(0.0) as u32..(hi.y.ceil().max(0.0) as u32).min(high) {
            for x in lo.x.max(0.0) as u32..(hi.x.ceil().max(0.0) as u32).min(wide) {
                let on = &mut self.0[(y * wide + x) as usize];
                *on = mixed(*on, c, share(vec2(x as f32 + 0.5, y as f32 + 0.5)));
            }
        }
    }

    fn block(&mut self, [x, y]: [f32; 2], [w, h]: [f32; 2], c: u32) {
        let (lo, size) = (vec2(x, y), vec2(w, h));
        let edge = |p| cover(slab(p, lo + size / 2.0, size / 2.0));
        self.paint(lo, lo + size, rgb(c), edge);
    }

    /// The `n`th line of words, its middle at `x` and its top at `y`.
    fn words(&mut self, n: usize, [x, y]: [f32; 2]) {
        let [wide, high] = LINE;
        let lo = vec2(x - wide as f32 / 2.0, y);
        let line = &WORDS[n * wide * high..][..wide * high];
        self.paint(lo, lo + vec2(wide as f32, high as f32), [1.0; 3], |p| {
            let q = p - lo;
            f32::from(line[q.y as usize * wide + q.x as usize]) / 255.0
        });
    }
}

/// The page while the game loads, `t` seconds in.
fn loading(t: f32) -> Screen {
    static PAGE: OnceLock<Screen> = OnceLock::new();
    let page = PAGE.get_or_init(|| {
        let mut page = Screen::new(GROUND);
        let preview = Picture::unpacked(PREVIEW);
        let [wide, high] = preview.size;
        let (left, top) = ((SIZE[0] as usize - wide) / 2, 12);
        for y in 0..high {
            let from = (top + y) * SIZE[0] as usize + left;
            page.0[from..from + wide].copy_from_slice(&preview.texels[y * wide..][..wide]);
        }
        let [at, size] = BAR;
        page.block(at, size, 0x30485a);
        page
    });
    let mut screen = page.clone();
    let line = STAGES[..PRESENT].iter().rposition(|s| s.0 <= t);
    screen.words(line.unwrap_or(0), [160.0, 142.0]);
    let [at, size] = BAR;
    screen.block(at, [size[0] * filled(t), size[1]], LIGHT);
    screen
}

/// How full the bar is: it goes on by fits and starts.
fn filled(t: f32) -> f32 {
    let now = STAGES.windows(2).find(|s| t < s[1].0);
    let Some([(from, a), (to, b)]) = now.and_then(|s| s.first_chunk::<2>()).copied() else {
        return 1.0;
    };
    let on = (t - from) / (to - from) * 5.0;
    a + (b - a) * (on.floor() + smooth(on.fract())) / 5.0
}

/// A texel of the globe: which it is, the row and the column of the map it shows when the map's
/// first column faces us, and its light.
struct Spot {
    texel: usize,
    map: Vec2,
    light: f32,
    /// How much of it the haze at the globe's edge hides.
    haze: f32,
    share: f32,
}

/// The sky with its stars, and the globe's texels before it.
fn space() -> (Screen, Vec<Spot>) {
    let mut sky = Screen::new(0x05070d);
    for k in 0..150 {
        let at = |i: u32, size: u32| (hash3(k, i, 11) % size) as usize;
        let bright = 0.25 + 0.6 * unit(hash3(k, 2, 11)).powi(3);
        sky.0[at(1, SIZE[1]) * SIZE[0] as usize + at(0, SIZE[0])] = [bright; 3];
    }
    let mut spots = Vec::new();
    for texel in 0..sky.0.len() {
        let [x, y] = [texel % SIZE[0] as usize, texel / SIZE[0] as usize];
        let off = (vec2(x as f32 + 0.5, y as f32 + 0.5) - MIDDLE) / RADIUS;
        let far = off.length();
        let share = cover((far - 1.0) * RADIUS);
        // The air glows a little past the edge.
        let glow = 0.4 * (1.0 - (far - 1.0) / 0.09).clamp(0.0, 1.0).powi(2);
        sky.0[texel] = mixed(sky.0[texel], rgb(0x6fa8e0), glow);
        if share == 0.0 {
            continue;
        }
        // Towards us, and up the screen, turned to the north by what we are above the equator.
        let near = (1.0 - far * far).max(0.0).sqrt();
        let up = -off.y;
        let (sin, cos) = SEEN_FROM_N.sin_cos();
        let north = (up * cos + near * sin).clamp(-1.0, 1.0);
        let front = near * cos - up * sin;
        let east = off.x.atan2(front);
        let sun = (-0.45 * off.x + 0.5 * up + 0.74 * near).max(0.0);
        spots.push(Spot {
            texel,
            map: vec2(east.to_degrees(), 90.0 - north.asin().to_degrees()),
            light: 0.35 + 0.8 * sun,
            haze: 0.55 * (1.0 - near).powi(3),
            share,
        });
    }
    (sky, spots)
}

/// Paints the fly from behind and above, its middle at `at`: two pairs of wings that beat, and a
/// long thin body.
fn fly(screen: &mut Screen, at: Vec2, t: f32) {
    let beat = 0.72 + 0.28 * (t * 40.0).sin();
    let around = Vec2::splat(18.0);
    for (y, long, lean, c) in [(-2.5, 7.5, -0.22, 0xc4f0ff), (1.5, 6.5, 0.2, 0xa8d8f8)] {
        for side in [-1.0, 1.0] {
            let half = vec2(long * beat, 1.8);
            let mid = at + vec2(side * (half.x + 0.8), y);
            screen.paint(at - around, at + around, rgb(c), |p| {
                let off = p - mid;
                let level = mid + off - Vec2::Y * off.x * side * lean;
                0.8 * cover(oval(level, mid, half))
            });
        }
    }
    for (mid, half, c) in [
        (vec2(0.0, 6.0), vec2(0.9, 7.5), 0x2f8cc0),
        (vec2(0.0, -1.5), vec2(1.9, 3.4), 0x3cc890),
        (vec2(0.0, -5.5), vec2(2.2, 1.5), 0x70e8b0),
    ] {
        let body = |p| cover(oval(p, at + mid, half));
        screen.paint(at - around, at + around, rgb(c), body);
    }
}

/// The globe `t` seconds after the game has loaded.
fn globe(t: f32) -> Screen {
    static SPACE: OnceLock<(Screen, Vec<Spot>, Picture)> = OnceLock::new();
    let (sky, spots, earth) = SPACE.get_or_init(|| {
        let (sky, spots) = space();
        (sky, spots, Picture::unpacked(EARTH))
    });
    let mut screen = sky.clone();
    // Twice round while it is on. The Americas come first.
    let faces = 180.0 - 75.0 - t * 720.0 / TURNS_S;
    for spot in spots {
        let land = earth.at(spot.map.x + faces, spot.map.y);
        let lit = mixed(land.map(|c| c * spot.light), rgb(0x9cc8f0), spot.haze);
        let on = &mut screen.0[spot.texel];
        *on = mixed(*on, lit, spot.share);
    }
    // The slider of time, at its end.
    let [from, to] = SLIDER_X;
    screen.block([from, SLIDER_Y - 1.0], [to - from, 2.0], 0x4a6274);
    for k in 0..=12 {
        let x = from + (to - from) * k as f32 / 12.0;
        screen.block([x - 0.5, SLIDER_Y - 4.0], [1.0, 8.0], 0x4a6274);
    }
    let knob = vec2(to, SLIDER_Y);
    screen.paint(knob - 6.0, knob + 6.0, rgb(LIGHT), |p| {
        cover(p.distance(knob) - 4.5)
    });
    screen.words(PRESENT, [to - 4.0, SLIDER_Y + 5.0]);
    let bob = vec2((t * 0.9).sin() * 5.0, (t * 1.7).sin() * 3.0);
    fly(&mut screen, MIDDLE + vec2(0.0, 28.0) + bob, t);
    screen
}

/// The picture `t` seconds in, as sRGB texels with alpha, from the top.
pub fn picture(t: f32) -> Vec<u8> {
    let t = t.max(0.0) % (LOADS_S + TURNS_S);
    let loads = t < LOADS_S;
    let (screen, on, left) = if loads {
        (loading(t), t, LOADS_S - t)
    } else {
        let on = t - LOADS_S;
        (globe(on), on, TURNS_S - on)
    };
    let shown = smooth((on.min(left) / FADE_S).clamp(0.0, 1.0));
    let texel = |c: Rgb| {
        let [r, g, b] = c.map(|c| ((c * shown).clamp(0.0, 1.0) * 255.0) as u8);
        [r, g, b, 255]
    };
    screen.0.into_iter().flat_map(texel).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_baked_pictures_have_their_sizes() {
        for (bytes, [wide, high]) in [PREVIEW, EARTH] {
            assert_eq!(bytes.len(), 768 + wide * high);
        }
        assert_eq!(WORDS.len(), (PRESENT + 1) * LINE[0] * LINE[1]);
    }

    /// The bar only ever fills, and is full when the globe comes.
    #[test]
    fn it_loads_to_the_end() {
        let bar: Vec<f32> = (0..=200)
            .map(|k| filled(k as f32 * LOADS_S / 200.0))
            .collect();
        assert!(bar[0] == 0.0 && bar[200] == 1.0);
        assert!(bar.windows(2).all(|b| b[0] <= b[1]));
    }

    /// The globe turns eastward, as the Earth does: what is in the middle goes to the right.
    #[test]
    fn the_globe_turns_the_right_way() {
        let (_, spots) = space();
        let faces = |t: f32| 105.0 - t * 720.0 / TURNS_S;
        let row = |t: f32| {
            let at = spots.iter().filter(move |s| s.texel / 320 == 60);
            at.map(move |s| s.map.x + faces(t))
        };
        // The same place on the map is farther along the row a little later.
        let found = |t: f32| row(t).position(|x| x >= 105.0).unwrap();
        assert!(found(1.0) > found(0.0) + 5, "{} {}", found(0.0), found(1.0));
        // North is up, and east is on the right.
        let map: Vec<Vec2> = row(0.0).map(|x| vec2(x, 0.0)).collect();
        assert!(map[0].x < map[map.len() - 1].x);
        assert!(spots[0].map.y < spots[spots.len() - 1].map.y);
    }
}
