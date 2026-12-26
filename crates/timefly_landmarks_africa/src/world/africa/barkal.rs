//! Gebel Barkal, the flat-topped rock where Kush and Egypt said Amun lived, his temple below the
//! cliff and the pyramids beside it. `+x` runs south-east, toward the Nile, and `+z` south-west.
use super::*;

const CLIFF: Colour = [172, 120, 84];
const SCREE: Colour = [196, 154, 108];
const TOP: Colour = [184, 140, 98];
const SAND: Colour = [214, 180, 130];
const BRICK: Colour = [168, 134, 96];
const PALE_STONE: Colour = [220, 196, 154];
/// The rock's middle, from the model's.
const MID: Vec2 = Vec2::new(-45., 0.);
/// "104 m high", with its cliff 80 to 90 m sheer.
const H: f32 = 104.;
/// How far out the rock reaches at each height, every 15 degrees round from `+x` toward `+z`,
/// from the ground's surveyed heights. The cliff's face, which they smooth, is drawn upright.
const OUT: [(f32, [f32; 24]); 6] = [
    (
        0.,
        [
            190., 188., 198., 204., 198., 196., 180., 168., 160., 180., 214., 240., 246., 246.,
            240., 232., 204., 186., 190., 193., 198., 198., 200., 196.,
        ],
    ),
    (
        18.,
        [
            168., 166., 174., 176., 170., 162., 146., 138., 132., 144., 176., 220., 230., 230.,
            216., 206., 172., 154., 158., 160., 164., 164., 170., 170.,
        ],
    ),
    (
        50.,
        [
            158., 156., 162., 162., 152., 134., 113., 108., 104., 106., 122., 180., 212., 206.,
            188., 170., 138., 126., 126., 126., 138., 150., 157., 159.,
        ],
    ),
    (
        74.,
        [
            155., 153., 158., 156., 142., 110., 90., 84., 78., 78., 88., 116., 185., 182., 164.,
            128., 112., 106., 102., 102., 112., 140., 153., 156.,
        ],
    ),
    (
        94.,
        [
            152., 150., 154., 150., 128., 80., 62., 58., 56., 58., 64., 80., 120., 160., 126., 98.,
            90., 86., 84., 84., 94., 126., 148., 152.,
        ],
    ),
    (
        H,
        [
            128., 124., 122., 116., 88., 52., 44., 42., 40., 42., 46., 56., 80., 116., 96., 78.,
            72., 70., 68., 68., 74., 98., 118., 126.,
        ],
    ),
];
/// The temple of Amun, 156 m long when finished, from the front of its gate back.
const FRONT: f32 = 294.;
const TEMPLE_Z: f32 = -26.;

pub(super) fn mountain(s: &mut Site) {
    let rings: Vec<_> = OUT
        .iter()
        .map(|(y, out)| {
            let line = out.iter().enumerate().map(|(i, r)| radial(i, 24) * *r);
            (line.collect::<Vec<_>>(), *y)
        })
        .collect();
    s.placed(MID, 0., |s| {
        s.crag(&[SCREE, CLIFF, CLIFF, CLIFF, TOP, TOP], &rings, 14., 0.012);
        needle(s);
    });
    s.with_finish(Finish::Stone, |s| match s.phase {
        Some("shrine") => {
            // Thutmose's temple, and the gate and court his heirs set before it.
            hall(s, [148., 40., 18.], 7., 8);
            gate(s, 190., 26., 11.);
            enclosure(s, [150., 90., 56.]);
        }
        Some("temple") => amun(s, true),
        Some("pyramids") => {
            amun(s, true);
            pyramids(s, false);
        }
        Some("ruin") => {
            amun(s, false);
            pyramids(s, true);
        }
        _ => {}
    });
    if s.near() {
        // Boulders at the cliff's foot.
        for i in 0..s.steps(46, 20, 0) {
            let a = -0.9 + 1.9 * spread(i * 3);
            let p = MID + Vec2::from_angle(a) * (176. + 22. * spread(i + 5));
            let k = 2.4 + 4. * spread(i * 7 + 2);
            s.taper(
                CLIFF,
                [p.x, p.y, 1.4 * k, k],
                0.,
                6. + 0.7 * k,
                [k, 0.6 * k],
            );
        }
    }
}

/// The needle of rock at the cliff's south corner, 75 m high, in which people saw a cobra. Kings
/// had their names cut and gilded at its tip.
fn needle(s: &mut Site) {
    let p = Vec2::from_angle(50_f32.to_radians()) * 172.;
    let lean = Vec2::new(3., -2.);
    let sizes = [
        (0., 24., 20.),
        (22., 17., 15.),
        (48., 13., 11.),
        (66., 10., 9.),
        (75., 5., 5.),
    ];
    for pair in sizes.windows(2) {
        let [(a, la, wa), (b, lb, wb)] = [pair[0], pair[1]];
        let at = p + lean * (a / 75.);
        s.taper(CLIFF, [at.x, at.y, la, wa], a, b, [lb, wb]);
    }
    if matches!(s.phase, Some("temple" | "pyramids")) {
        let at = p + lean * 0.8;
        s.block(GILT, [at.x + 5.2, at.y, 0.4, 5.], 58., 65.);
    }
}

/// A gate of two sloping towers with a doorway between, its front at `x`.
fn gate(s: &mut Site, x: f32, wide: f32, h: f32) {
    let c = PALE_STONE;
    let deep = 0.2 * wide;
    let door = 0.14 * wide;
    let each = 0.5 * (wide - door);
    for side in [-1., 1.] {
        let z = TEMPLE_Z + side * 0.5 * (door + each);
        let at = [x - 0.5 * deep, z, deep, each];
        s.taper(c, at, 0., h, [0.7 * deep, 0.9 * each]);
        s.block(c, [at[0], z, 0.82 * deep, 0.93 * each], h, h + 0.8);
        if s.near() {
            for k in [-0.25, 0.25] {
                let q = Vec3::new(x + 0.5, 0., z + k * each);
                s.beam(TIMBER, q, q + Vec3::Y * 1.45 * h, 0.22);
            }
        }
    }
    let lintel = [x - 0.5 * deep, TEMPLE_Z, 0.7 * deep, door + 0.1 * each];
    s.block(c, lintel, 0.62 * h, 0.8 * h);
}

/// A roofed hall `[front, length, width]` with `n` columns a side showing along its middle.
fn hall(s: &mut Site, [x, l, w]: [f32; 3], h: f32, n: usize) {
    let c = PALE_STONE;
    let at = [x - 0.5 * l, TEMPLE_Z, l, w];
    s.room(c, at, 1.4, [0., h], [NONE, [3.4, 0.7 * h], NONE, NONE]);
    s.block(c, at, h, h + 0.8);
    for side in [-1., 1.] {
        let ends = [-0.44 * l, 0.4 * l].map(|u| Vec2::new(at[0] + u, TEMPLE_Z + side * 0.24 * w));
        s.row(c, ends, n, 0., [0.07 * h, h], 1.);
    }
}

/// The mud-brick wall round the holy ground.
fn enclosure(s: &mut Site, [x, l, w]: [f32; 3]) {
    let at = [x, TEMPLE_Z, l, w];
    s.room(BRICK, at, 2.4, [0., 4.6], [NONE, [9., 5.], NONE, NONE]);
}

/// Amun's temple as Piye finished it: gate, court, gate, pillared hall and the dark rooms behind.
fn amun(s: &mut Site, whole: bool) {
    let c = PALE_STONE;
    let z = TEMPLE_Z;
    // `[front, length, width]` of the outer court and the hall.
    let court = [FRONT - 9., 46., 40.];
    let inner = [FRONT - 62., 34., 28.];
    if whole {
        gate(s, FRONT, 50., 17.);
        gate(s, FRONT - 55., 34., 13.);
        s.room(
            c,
            [court[0] - 23., z, court[1], court[2]],
            1.6,
            [0., 8.],
            [[4., 6.], [6., 7.], NONE, NONE],
        );
        for side in [-1., 1.] {
            let v = z + side * 15.;
            let ends = [court[0] - 42., court[0] - 5.].map(|x| Vec2::new(x, v));
            s.row(c, ends, 11, 0., [0.75, 7.], 1.);
            s.block(c, [court[0] - 23.5, v + side * 1.6, 41., 5.4], 7., 7.8);
        }
        hall(s, inner, 9., 9);
        hall(s, [inner[0] - 34., 22., 24.], 8., 5);
        hall(s, [inner[0] - 56., 32., 26.], 6.6, 7);
        // Rams lie along the way in.
        for i in 0..3 {
            for side in [-1., 1.] {
                ram(
                    s,
                    Vec2::new(
                        FRONT + 2.4 + 1.6 * i as f32,
                        z + side * (4.6 + 3.6 * i as f32),
                    ),
                );
            }
        }
        return;
    }
    let long = 150.;
    let mid = FRONT - 0.5 * long - 2.;
    s.block(SAND, [mid, z, long, 34.], 0., 0.62);
    for (x, l, w) in [
        (court[0] - 23., 46., 40.),
        (inner[0] - 17., 34., 28.),
        (inner[0] - 45., 22., 24.),
        (inner[0] - 72., 32., 26.),
    ] {
        s.rooms_broken(c, [x, z, l, w], 1.6, 1.4);
    }
    for (x, w) in [(FRONT - 5., 50.), (FRONT - 58., 34.)] {
        for side in [-1., 1.] {
            let at = [x, z + side * 0.29 * w, 8., 0.4 * w];
            s.broken(c, at, 0., 2.6);
        }
    }
    for (n, x0, x1, v) in [
        (11, court[0] - 42., court[0] - 5., 15.),
        (9, inner[0] - 32., inner[0] - 3., 7.),
        (5, inner[0] - 54., inner[0] - 37., 6.),
    ] {
        for side in [-1., 1.] {
            let ends = [x0, x1].map(|x| Vec2::new(x, z + side * v));
            s.row(c, ends, n, 0.3, [0.75, 7.], 0.12);
        }
    }
    // Two columns stand to their full height.
    for x in [inner[0] - 40., inner[0] - 44.] {
        s.smooth_column(c, Vec2::new(x, z + 6.), 0., [0.75, 7.]);
    }
    for side in [-1., 1.] {
        ram(s, Vec2::new(FRONT + 3., z + side * 5.));
    }
    let n = s.steps(90, 40, 12);
    s.strewn(c, [mid, z, long + 6., 46.], 0., n, 1.2);
}

fn ram(s: &mut Site, p: Vec2) {
    let c = PALE_STONE;
    s.block(c, [p.x, p.y, 3., 1.5], 0., 0.8);
    s.taper(c, [p.x - 0.2, p.y, 2.4, 1.1], 0.8, 1.8, [2.1, 0.8]);
    s.block(c, [p.x + 0.9, p.y, 0.8, 0.7], 1.5, 2.4);
}

/// Steep royal pyramids, each with a chapel on the side toward the river.
fn pyramids(s: &mut Site, worn: bool) {
    let c = SCREE;
    for i in 0..9 {
        let side = 8.5 + 4.5 * spread(i * 3 + 1);
        let p = Vec2::new(
            -118. + 23. * (i % 5) as f32 + 10. * (i / 5) as f32,
            213. + 24. * (i / 5) as f32,
        );
        let h = 1.25 * side * if worn { 0.62 + 0.38 * spread(i) } else { 1. };
        let left = side * (1. - h / (1.32 * side));
        s.block(c, [p.x, p.y, side + 1., side + 1.], 0., 0.8);
        let steps = s.steps(8, 5, 3);
        for k in 0..steps {
            let at = |k: usize| k as f32 / steps as f32;
            let wide = side + (left - side) * at(k);
            let (a, b) = (0.8 + h * at(k), 0.8 + h * at(k + 1));
            s.taper(c, [p.x, p.y, wide, wide], a, b, [wide - 0.35, wide - 0.35]);
        }
        let front = p.x + 0.5 * side;
        if !worn {
            s.block(PALE_STONE, [front + 1.6, p.y, 3.4, 3.], 0., 3.2);
            s.block(DARK, [front + 3.32, p.y, 0.06, 1.], 0.4, 2.3);
            s.gatelet(Vec2::new(front + 3.7, p.y));
        } else if i % 2 == 0 {
            s.broken(PALE_STONE, [front + 1.6, p.y, 3.4, 3.], 0., 1.6);
        }
    }
}

impl Site<'_> {
    /// The two small towers before a pyramid's chapel.
    fn gatelet(&mut self, p: Vec2) {
        for side in [-1., 1.] {
            let at = [p.x, p.y + side * 1.35, 0.8, 1.6];
            self.taper(PALE_STONE, at, 0., 4., [0.6, 1.3]);
        }
    }
}
