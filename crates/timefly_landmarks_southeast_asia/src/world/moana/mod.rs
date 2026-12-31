//! The islands, and the big one: a town of stone logs in a lagoon, a court where every canoe came from, a
//! clock that strikes twice, a swamp with a garden in it, traps for eels, and an empty beach.
use super::*;

mod bikini;
mod budj_bim;
mod eretoka;
mod iipona;
mod kuk;
mod levuka;
mod murujuga;
mod nandauwas;
mod port_arthur;
mod taputapuatea;

const SAND: Colour = [226, 212, 178];
const CORAL: Colour = [222, 214, 194];
const BASALT: Colour = [88, 86, 88];
const THATCH: Colour = [176, 150, 104];
pub(super) const OAK: Colour = [112, 88, 66];
const TURF: Colour = [112, 142, 78];
const LIME: Colour = [236, 230, 216];
pub(super) const LEAF: Colour = [78, 118, 64];
/// The top of any flat thing that lies on a pad, clear of the pad.
const LOW: f32 = 0.64;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "nandauwas" => nandauwas::tomb(s),
        "taputapuatea" => taputapuatea::court(s),
        "levuka-sacred-heart" => levuka::church(s),
        "eretoka" => eretoka::island(s),
        "kuk-swamp" => kuk::garden(s),
        "meae-iipona" => iipona::terraces(s),
        "port-arthur-penitentiary" => port_arthur::prison(s),
        "budj-bim-eel-traps" => budj_bim::traps(s),
        "murujuga" => murujuga::heaps(s),
        "bikini-beach" => bikini::beach(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

pub(super) fn tone(c: Colour, by: i32) -> Colour {
    c.map(|v| (v as i32 + by).clamp(0, 255) as u8)
}

/// A number from 0 to 1 that looks picked by nobody.
pub(super) fn odd(i: usize) -> f32 {
    let mut h = (i as u32 + 7).wrapping_mul(0x9E37_79B9);
    for by in [0x85EB_CA6B, 0xC2B2_AE35_u32] {
        h = (h ^ (h >> 15)).wrapping_mul(by);
    }
    ((h ^ (h >> 16)) >> 8) as f32 / (1 << 24) as f32
}

fn pane(s: &mut Site, c: Colour, at: Vec3, out: Vec2, size: [f32; 2]) {
    masonry::arabia::pane(s, c, at, out, size);
}

/// A few people. Only near by, since nobody can see a person from there anyway.
pub(super) fn folk(s: &mut Site, all: &[(f32, f32)], lo: f32) {
    const COATS: [Colour; 5] = [
        [226, 214, 186],
        [182, 84, 62],
        [74, 104, 138],
        [214, 164, 82],
        [118, 130, 92],
    ];
    if s.near() {
        for (i, &(x, z)) in all.iter().enumerate() {
            s.figure(
                COATS[i % 5],
                Vec2::new(x, z),
                lo,
                1.6 + 0.05 * (i % 3) as f32,
            );
        }
    }
}

/// A coconut palm.
pub(super) fn palm(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let lean = Vec2::from_angle(5. * p.x) * 0.12 * h;
    s.beam([168, 152, 130], point(p, lo), point(p + lean, lo + h), 0.42);
    let n = s.steps(9, 6, 4);
    let top = point(p + lean, lo + h);
    for k in 0..n {
        let v = Vec2::from_angle(TAU * k as f32 / n as f32 + p.x);
        let [b, c] = [top + point(1.9 * v, 0.8), top + point(3.8 * v, -1.2)];
        let w = 0.45 * point(v.perp(), 0.);
        let part = s.m.part(LEAF);
        face(part, &[top, b - w, c, b + w], Vec3::Y);
        face(part, &[top, b + w, c, b - w], Vec3::NEG_Y);
    }
}

/// A thatched house, its ridge along x, with its door on `+z`.
fn hut(s: &mut Site, [x, z, l, w]: [f32; 4], lo: f32, high: f32) {
    s.block([150, 126, 98], [x, z, l, w], lo, lo + high);
    s.ridged(THATCH, [x, z, l + 1.4, w + 1.8], lo + high - 0.2, 0.62 * w);
    pane(
        s,
        DARK,
        Vec3::new(x, lo + 0.1, z + 0.5 * w),
        Vec2::Y,
        [1., 0.76 * high],
    );
}

/// A canoe `l` long along x, with a float beside it if it's going anywhere.
pub(super) fn canoe(s: &mut Site, l: f32, lo: f32, float: bool) {
    let ring = |k: f32| -> Vec<Vec2> {
        [
            (-1., 0.),
            (-0.6, -1.),
            (0.6, -1.),
            (1., 0.),
            (0.6, 1.),
            (-0.6, 1.),
        ]
        .map(|(a, b)| Vec2::new(0.5 * l * k * a, 0.4 * k * b))
        .to_vec()
    };
    s.polygon(OAK, &ring(1.), lo, lo + 0.6);
    s.polygon([188, 152, 106], &ring(0.8), lo + 0.5, lo + 0.68);
    if float {
        s.beam(
            OAK,
            Vec3::new(-0.3 * l, lo + 0.2, 2.),
            Vec3::new(0.3 * l, lo + 0.2, 2.),
            0.24,
        );
        for x in [-0.2, 0.2] {
            s.beam(
                OAK,
                Vec3::new(x * l, lo + 0.7, 0.),
                Vec3::new(x * l, lo + 0.4, 2.),
                0.12,
            );
        }
    }
}

/// An island's flat top, a ring of many corners `[l, w]` half across, that bulges here and there.
pub(super) fn shore([l, w]: [f32; 2], k: f32) -> Vec<Vec2> {
    (0..20)
        .map(|i| {
            let a = TAU * i as f32 / 20. + 0.05;
            let r = k * (1. + 0.05 * (3. * a).sin() + 0.04 * (5. * a + 1.).cos());
            Vec2::new(l * r * a.cos(), w * r * a.sin())
        })
        .collect()
}
