//! The wine cellars of Gombos Hill at Hercegkút, in the Tokaj country: row above row of little pointed
//! fronts of stone, each the door to a tunnel, with grass growing over all of them. `+z` looks downhill.
use super::*;

const FRONT: Colour = [196, 182, 156];
const EDGE: Colour = [150, 136, 116];
const TUFF: Colour = [218, 206, 180];
const DOORS: [Colour; 4] = [[112, 78, 52], [88, 112, 78], [134, 66, 48], [96, 90, 84]];
/// The rows: where each stands, how high its terrace is, and how many cellars it has.
const ROWS: [(f32, f32, usize); 4] = [
    (15., 0.66, 14),
    (5., 4.2, 14),
    (-5., 7.7, 13),
    (-15., 11.2, 12),
];

pub(super) fn cellars(s: &mut Site) {
    let all = s.phase.unwrap_or("now") == "now";
    hill(s, all);
    let rows = if all { &ROWS[..] } else { &ROWS[..1] };
    for (row, &(z, y, n)) in rows.iter().enumerate() {
        let gap = 5.;
        for i in 0..n {
            // Nobody measured: some fronts stand a little forward, and some are wider.
            let jog = ((i * 7 + row * 3) % 5) as f32 * 0.12;
            let x = gap * (i as f32 - 0.5 * (n as f32 - 1.));
            cellar(s, Vec3::new(x, y, z + jog), 1.8 + 0.6 * jog, i * 3 + row);
        }
    }
    if all {
        chapel(s);
    }
    for (i, p) in [(-38., 20.), (39., 18.), (38., -8.), (-39., -10.)]
        .iter()
        .enumerate()
    {
        tree(s, Vec2::from(*p), 6. + (i % 3) as f32, i);
    }
}

/// The hill in steps: a green bank behind each row, which the row's tunnels run into.
fn hill(s: &mut Site, all: bool) {
    s.block(GRASS, [0., 0., 86., 52.], 0., 0.62);
    let n = if all { 4 } else { 1 };
    for (i, &(z, y, _)) in ROWS[..n].iter().enumerate() {
        let next = ROWS.get(i + 1).map_or(y + 3.4, |r| r.1);
        let back = -24.;
        // The bank starts just behind the fronts and slopes up to the next row's path.
        let front = z - 0.6;
        let [mid, deep] = [0.5 * (front + back), front - back];
        s.taper(
            GRASS,
            [0., mid, 80. - 3. * i as f32, deep],
            y - 0.7,
            next,
            [76. - 3. * i as f32, deep - 5.6],
        );
        s.block(
            EARTH,
            [0., z + 2.6, 74. - 2. * i as f32, 3.4],
            y - 0.4,
            y + 0.03,
        );
    }
}

const EARTH: Colour = [176, 158, 122];

/// One front: a wall shaped like a tent, with a dark edge, a round-headed door and a hump of turf behind.
fn cellar(s: &mut Site, at: Vec3, half: f32, i: usize) {
    let v = Vec2::Y;
    let high = 1.75 * half;
    let tent = |w: f32, h: f32| {
        [
            Vec2::new(-w, 0.),
            Vec2::new(w, 0.),
            Vec2::new(w, 0.5),
            Vec2::new(0., h),
            Vec2::new(-w, 0.5),
        ]
    };
    s.relief(EDGE, at, v, &tent(half + 0.18, high + 0.22), 0.3);
    let wall = if i.is_multiple_of(4) { LIME } else { FRONT };
    s.relief(
        wall,
        at + Vec3::Z * 0.3,
        v,
        &tent(half - 0.08, high - 0.1),
        0.08,
    );
    let face = at + Vec3::Z * 0.4;
    s.light(TUFF, face, v, [1.4, 2.1], false);
    s.light(DOORS[i % 4], face + Vec3::Z * 0.05, v, [1.1, 1.9], false);
    // The turf over the tunnel, a ridge that sinks into the bank.
    let deep = 4.2;
    s.taper(
        GRASS,
        [at.x, at.z - 0.5 * deep, 2. * half + 0.5, deep],
        at.y,
        at.y + high + 0.05,
        [0.5, deep],
    );
}

/// The chapel with its lookout, on top of the hill since 2004.
fn chapel(s: &mut Site) {
    let p = Vec2::new(0., -21.6);
    s.block(LIME, [p.x, p.y, 5., 4.4], 13.6, 18.4);
    s.taper(TILES, [p.x, p.y, 6., 5.4], 18.3, 22.6, [0.3, 0.3]);
    s.light(
        OAK,
        Vec3::new(p.x, 14.7, p.y + 2.25),
        Vec2::Y,
        [1.3, 2.4],
        false,
    );
    cross(s, p, 22.4, 1.4);
}
