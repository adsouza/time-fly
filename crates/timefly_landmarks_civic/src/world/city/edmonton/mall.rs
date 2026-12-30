//! West Edmonton Mall: seven hundred metres of shops, two floors deep, with a glass vault down the
//! middle, the wave pool's great glazed shed, the indoor fairground and a hotel tower
//! (<https://en.wikipedia.org/wiki/West_Edmonton_Mall>).
//!
//! `+x` is north, `+z` east. The plan is OpenStreetMap's outline cut into rectangles; the heights
//! are estimates.
use super::*;

/// From the outline's own axis to the middle of the footprint.
const EAST: f32 = -73.;

/// The shops, as `[x, z, length, width]` and their roof.
const HALLS: [([f32; 4], f32); 9] = [
    ([46., -265., 242., 102.], 13.),
    ([17., -117., 264., 194.], 12.5),
    ([62., 22., 192., 86.], 12.),
    ([32., 102., 284., 76.], 13.),
    ([57., 182., 244., 84.], 12.5),
    ([-18., 262., 194., 76.], 12.),
    ([48., 345., 340., 90.], 13.),
    ([-172., 338., 100., 98.], 12.),
    ([-26., 426., 106., 72.], 14.),
];

pub(super) fn build(s: &mut Site) {
    s.placed(Vec2::new(0., EAST), 0., |s| {
        for (i, (plan, top)) in HALLS.into_iter().enumerate() {
            hall(s, if i % 2 == 0 { SAND } else { PALE }, plan, top);
        }
        parkade(s, [200., -125., 100., 300.]);
        vaults(s);
        waterpark(s);
        fairground(s);
        hotel(s);
        for (x, z, side) in [
            (170., -262., -1.),
            (165., 345., 1.),
            (-76., -262., -1.),
            (-122., 100., -1.),
        ] {
            entrance(s, [x, z], side);
        }
    });
}

/// Blank walls with a band of colour, and the plant on the roof.
fn hall(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], top: f32) {
    s.block(c, [x, z, l, w], 0., top - 1.6);
    s.block(TILE, [x, z, l + 0.5, w + 0.5], top - 1.6, top);
    s.roofing([x, z, l, w], top);
    let n = s.steps(4, 2, 0);
    for i in 0..n {
        for side in [-1., 1.] {
            let at = l * ((i as f32 + 0.5) / n as f32 - 0.5);
            s.block(METAL, [x + at, z + side * w * 0.33, 9., 5.], top, top + 2.6);
        }
    }
}

/// Three open decks of parking along the north side.
fn parkade(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    for y in [3., 6.2, 9.4] {
        s.block(PALE, [x, z, l, w], y - 0.5, y);
        if s.near() {
            for side in [-1., 1.] {
                s.block(PALE, [x + side * l * 0.5, z, 0.3, w], y, y + 1.);
                s.block(PALE, [x, z + side * w * 0.5, l, 0.3], y, y + 1.);
            }
        }
    }
    let n = s.steps(16, 8, 4);
    for i in 0..=n {
        for side in [-0.48, -0.16, 0.16, 0.48] {
            let at = w * 0.97 * (i as f32 / n as f32 - 0.5);
            s.block(PALE, [x + side * l, z + at, 0.9, 0.9], 0., 9.);
        }
    }
}

/// The glass vaults over the main street, the rink and the lake.
fn vaults(s: &mut Site) {
    for ([x, z, l, w], top) in [
        ([28., 60., 14., 640.], 17.5),
        ([12., -165., 30., 110.], 20.),
        ([-8., 117., 34., 66.], 21.),
    ] {
        s.block(PALE, [x, z, l + 2., w + 2.], 11.5, 13.6);
        s.barrel(GLASS, [x, z, l, w], 13.6, top);
    }
}

/// The wave pool's shed, two hectares under one arched roof of steel and glass.
fn waterpark(s: &mut Site) {
    let [x, z, l, w] = [-64., -118., 88., 176.];
    s.block(PALE, [x, z, l + 2., w + 2.], 0., 15.);
    s.barrel(GLASS, [x, z, l, w], 15., 31.);
    if s.near() {
        for i in 0..=8 {
            let at = z + w * (i as f32 / 8. - 0.5);
            let arch = |t: f32| {
                let a = PI * t;
                Vec3::new(x - l * 0.5 * a.cos() * 1.01, 15. + 16.3 * a.sin(), at)
            };
            let n = s.steps(12, 8, 6);
            for k in 0..n {
                let (a, b) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
                s.beam(WHITE, arch(a), arch(b), 0.35);
            }
        }
    }
}

/// The fairground's tall shed, over the triple-loop coaster.
fn fairground(s: &mut Site) {
    s.block(PALE, [128., 246., 132., 54.], 0., 26.);
    s.block(BLUE, [128., 246., 133., 55.], 22., 24.);
    s.roofing([128., 246., 132., 54.], 26.);
}

/// The hotel's slab over the west doors.
fn hotel(s: &mut Site) {
    s.curtain(PALE, [-44., -232., 18., 74.], 12., 48.);
    s.masonry(PALE, [-44., -232., 13., 20.], 48., 53.);
}

/// A glazed porch at one of the doors.
fn entrance(s: &mut Site, [x, z]: [f32; 2], side: f32) {
    let x = x - side * 3.;
    s.curtain(GLASS, [x, z, 10., 30.], 0., 15.);
    s.block(BLUE, [x, z, 11., 32.], 15., 16.2);
}
