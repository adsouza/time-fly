//! The great hall: white walls over a dark dado, a timber roof on arched trusses, an organ over
//! the western door and a gallery on arches along the north side. The way in lies under it.
use super::*;
use crate::world::knights::{self, Colours};
use crate::world::limbs::Stand;

/// The roof's thickness, and the gallery's front, floor and arches.
const SLAB: f32 = 0.5;
const GALLERY_Z: f32 = 0.4;
const GALLERY: [f32; 2] = [5.5, 5.95];
/// The terrace door, and the bay window's opening.
const TERRACE_DOOR: [f32; 3] = [-9.6, -7.6, 4.];
const BAY: [f32; 3] = [-15.9, -11.3, 9.8];
const DOORS: &[[f32; 3]] = &[[-9.9, -7.9, 4.]];

const HALL: Hall = Hall {
    wing: [-19.1, -5.3, RANGE_Z[0], RANGE_Z[1]],
    hall: [HALL_X[0], HALL_X[1], HALL_Z[0], HALL_Z[1]],
    y: [FLOOR, EAVES - 0.1],
    top: EAVES,
    ways: [PORCH_WAY, &[BAY, TERRACE_DOOR], OAK_WAY, ALLEY_WAY],
    foot: FLOOR,
    stone: SANDSTONE,
    lining: PLASTER,
    paving: BOARDS,
};
const VESTIBULE: Hall = Hall {
    wing: [-12.4, -5.3, -11.7, RANGE_Z[0]],
    hall: [-11.6, -6.1, -10.9, -4.9],
    y: [FLOOR, 4.9],
    top: 5.2,
    ways: [DOORS, PORCH_WAY, &[], &[]],
    foot: FLOOR,
    stone: SANDSTONE,
    lining: CAST,
    paving: PAVING,
};

/// How high the roof's underside stands at `z`.
fn under(z: f32) -> f32 {
    let half = MID_Z - RANGE_Z[0];
    RIDGE - SLAB - 0.1 - (RIDGE - EAVES) * (z - MID_Z).abs() / half
}

pub(super) fn draw(s: &mut Site) {
    VESTIBULE.build(&mut s.m);
    HALL.walls(&mut s.m);
    let [x0, x1, z0, z1] = HALL.wing;
    solid_box(&mut s.m, SANDSTONE, v(x0, 0., z0), v(x1, FLOOR, z1));
    let [a, b] = [
        v(HALL_X[0], FLOOR, HALL_Z[0]),
        v(HALL_X[1], FLOOR + 0.02, HALL_Z[1]),
    ];
    deco_box(&mut s.m, BOARDS, a, b);
    roof(s);
    trusses(s);
    gallery(s);
    bay(s);
    organ(s);
    furnish(s);
    lamps(s);
    rooms::ceiling(s, &VESTIBULE, [3, 3]);
    let lantern = v(-8.9, 3.9, -7.8);
    ring_light(s, lantern, 0.4, VESTIBULE.y[1]);
    s.m.hang_doors(OAK, true, DOORS, [-11.4, 1.], FLOOR);
    s.m.hang_doors(OAK, true, &[TERRACE_DOOR], [15.1, -1.], FLOOR);
    let hung = s.m.doors.len();
    for k in [hung - 2, hung - 1] {
        let door = s.m.doors[k];
        s.m.light_doorway(&door);
    }
    let arms = [
        (v(-10.9, FLOOR, -5.6), 0.),
        (v(-6.8, FLOOR, -5.6), PI),
        (v(-17.9, FLOOR, 7.8), 0.),
    ];
    for (at, yaw) in arms {
        let colours = Colours {
            cloth: CRIMSON,
            second: GILT,
            plume: [222, 216, 202],
        };
        knights::on_foot(s, Stand::new(at, yaw, 1.), colours);
    }
}

/// Two slopes of tiles over plaster, and the gable walls that close them.
fn roof(s: &mut Site) {
    let [x0, x1] = HALL_X;
    let rows = 14;
    for e in [-1., 1.] {
        let z = |t: f32, half: f32| MID_Z + e * half * (1. - t);
        let half = MID_Z - RANGE_Z[0];
        let top = |t: f32| EAVES + (RIDGE - EAVES) * t;
        let quad = |half: f32, y: &dyn Fn(f32) -> f32| {
            let p = |x: f32, t: f32| v(x, y(t), z(t, half));
            [p(x0, 0.), p(x1, 0.), p(x1, 1.), p(x0, 1.)]
        };
        let out = v(0., 1., e);
        face(s.m.part(TILES), &quad(half, &top), out);
        let half = HALL_Z[1] - MID_Z;
        face(s.m.part(PLASTER), &quad(half, &|t| under(z(t, half))), -out);
        for k in 0..rows {
            let [a, b] = [k, k + 1].map(|k| k as f32 / rows as f32);
            let [za, zb] = [z(a, half), z(b, half)];
            let (lo, hi) = (under(za), top(b));
            s.m.collide(
                v((x0 + x1) / 2., (lo + hi) / 2., (za + zb) / 2.),
                v(x1 - x0, hi - lo, (za - zb).abs()),
            );
        }
        // The common rafters.
        let n = s.steps(15, 7, 0);
        for k in 0..n {
            let x = x0 + (x1 - x0) * (k as f32 + 0.5) / n as f32;
            let p = |t: f32| v(x, under(z(t, half)) - 0.04, z(t, half));
            wire(s.m.part(TIMBER), p(0.), p(1.), 0.09);
        }
        for t in [0.33, 0.66] {
            let p = |x: f32| v(x, under(z(t, half)) - 0.12, z(t, half));
            wire(s.m.part(TIMBER), p(x0), p(x1), 0.16);
        }
    }
    let foot = EAVES - SLAB - 0.1;
    for (x, out) in [(x0, Vec3::X), (x1, -Vec3::X)] {
        let x = x + 0.02 * out.x;
        let gable = [
            v(x, foot, HALL_Z[0]),
            v(x, foot, HALL_Z[1]),
            v(x, under(HALL_Z[1]), HALL_Z[1]),
            v(x, under(MID_Z), MID_Z),
            v(x, under(HALL_Z[0]), HALL_Z[0]),
        ];
        face(s.m.part(PLASTER), &gable, out);
    }
}

/// Four trusses: rafters, a collar, a post on it, and arched braces down to corbels on the walls.
fn trusses(s: &mut Site) {
    let half = HALL_Z[1] - MID_Z;
    let bends = s.steps(7, 4, 0);
    for k in 0..4 {
        let x = HALL_X[0] + (HALL_X[1] - HALL_X[0]) * (k as f32 + 0.5) / 4.;
        let collar = 13.6;
        let reach = half * (1. - (collar - under(HALL_Z[1])) / (under(MID_Z) - under(HALL_Z[1])));
        let part = s.m.part(TIMBER);
        let bar = |b: &mut crate::geometry::Builder, p: Vec3, q: Vec3, r: f32| wire(b, p, q, r);
        bar(
            part,
            v(x, collar, MID_Z - reach),
            v(x, collar, MID_Z + reach),
            0.24,
        );
        bar(part, v(x, collar, MID_Z), v(x, under(MID_Z), MID_Z), 0.18);
        for e in [-1., 1.] {
            let foot = v(x, under(HALL_Z[1]) - 0.15, MID_Z + e * half);
            bar(part, foot, v(x, under(MID_Z) - 0.15, MID_Z), 0.24);
            // From a corbel low on the wall in a quarter round to the collar's middle.
            let arc = |t: f32| {
                let a = PI / 2. * t;
                v(
                    x,
                    8.2 + (collar - 8.35) * a.sin(),
                    MID_Z + e * (half - 0.12) * a.cos(),
                )
            };
            for j in 0..bends {
                let [a, b] = [j, j + 1].map(|j| arc(j as f32 / bends as f32));
                bar(part, a, b, 0.2);
            }
            let strut = v(x, collar, MID_Z + e * reach * 0.5);
            bar(part, strut, v(x, under(strut.z) - 0.1, strut.z), 0.12);
        }
    }
}

/// The gallery over the way in, on three arches.
fn gallery(s: &mut Site) {
    let [x0, x1] = HALL_X;
    let [lo, hi] = GALLERY;
    solid_box(
        &mut s.m,
        PLASTER,
        v(x0, lo, HALL_Z[0]),
        v(x1, hi, GALLERY_Z),
    );
    let front = south(s, GALLERY_Z);
    let bay = (x1 - x0) / 3.;
    for k in 0..3 {
        let x = x0 + bay * (k as f32 + 0.5);
        arch(s, PLASTER, front, [x, bay - 0.6, bay], [FLOOR, 5., lo], 0.6);
    }
    front.rib(s, TIMBER, [x0, x1], [lo, hi], 0.12);
    // The rail.
    let z = GALLERY_Z - 0.1;
    let y = hi + 1.05;
    for h in [0.1, 1.05] {
        wire(s.m.part(TIMBER), v(x0, hi + h, z), v(x1, hi + h, z), 0.08);
    }
    let n = s.steps(42, 14, 0);
    for k in 0..n {
        let x = x0 + (x1 - x0) * (k as f32 + 0.5) / n as f32;
        wire(s.m.part(TIMBER), v(x, hi, z), v(x, y, z), 0.045);
    }
    s.m.collide(v((x0 + x1) / 2., hi + 0.53, z), v(x1 - x0, 1.06, 0.1));
}

/// The bay window, as high as the walls.
fn bay(s: &mut Site) {
    tall_bay(s, [-16.4, -10.8], [FLOOR, 10.], 5);
    reveal(s, BAY);
}

/// Cast stone round the opening `[from, to, head]` in the range's south wall.
pub(super) fn reveal(s: &mut Site, [a, b, top]: [f32; 3]) {
    let [z0, z1] = [HALL_Z[1] - 0.04, RANGE_Z[1] + 0.02];
    for [x0, x1, y0, y1] in [
        [a - 0.02, a + 0.05, FLOOR, top],
        [b - 0.05, b + 0.02, FLOOR, top],
        [a, b, top - 0.05, top + 0.02],
    ] {
        deco_box(&mut s.m, TRIM, v(x0, y0, z0), v(x1, y1, z1));
    }
}

/// The hollow foot of a bay before the main range: three walls of glass, a floor and a ceiling.
pub(super) fn tall_bay(s: &mut Site, [a, b]: [f32; 2], [floor, top]: [f32; 2], up: usize) {
    const THICK: f32 = 0.4;
    let z = RANGE_Z[1];
    let ring = walls::bay_ring([a, b], z, 3.3);
    s.polygon(CAST, &ring, 0., floor);
    let g = Glazing {
        pane: LEADED,
        frame: CAST,
        lights: [2, up],
    };
    for (k, w) in ring.windows(2).enumerate() {
        let (p, q) = (w[0], w[1]);
        let inward = -(q - p).perp().normalize() * THICK;
        let by = inward / 2.;
        upright(s, CAST, [p + by, q + by], [floor, top], THICK);
        let wide = p.distance(q);
        let (glass, across) = if k == 1 {
            (wide - 0.5, 4)
        } else {
            (wide - 1.1, 2)
        };
        let g = Glazing {
            lights: [across, up],
            ..g
        };
        let y = [floor + 0.7, top - 0.5];
        let out = slant(s, p.into(), q.into());
        window(s, out, 0., glass, y, g);
        let into = slant(s, (q + inward).into(), (p + inward).into());
        window(s, into, 0., glass - 0.4, y, g.within());
    }
}

/// The organ's pipes over the western door, in three cases of dark wood.
fn organ(s: &mut Site) {
    let x = HALL_X[0];
    let wall = east(s, x);
    for (mid, wide, high) in [(1.9, 2., 2.4), (5.7, 3.2, 4.4), (9.5, 2., 2.4)] {
        let foot = 6.4;
        let u = [mid - wide / 2., mid + wide / 2.];
        wall.rib(s, TIMBER, u, [foot - 0.5, foot], 0.75);
        wall.rib(s, TIMBER, u, [foot - 0.9, foot - 0.5], 0.4);
        for e in u {
            wall.rib(
                s,
                TIMBER,
                [e - 0.1, e + 0.1],
                [foot, foot + high * 0.8],
                0.7,
            );
        }
        let n = s.steps((wide / 0.24) as usize, (wide / 0.5) as usize, 0);
        for k in 0..n {
            let t = 2. * (k as f32 + 0.5) / n as f32 - 1.;
            let z = mid + t * (wide / 2. - 0.16);
            let top = foot + high * (1. - 0.28 * t.abs());
            let r = 0.42 * wide / n as f32;
            let p = v2(x + 0.5, z);
            let line = [(0.4 * r, foot), (r, foot + 0.35), (r, top)];
            let n = s.steps(6, 4, 0);
            s.post(GILT, p, &line, n);
        }
    }
}

fn furnish(s: &mut Site) {
    let dado = [FLOOR, 3.1];
    let dark = [TIMBER, OAK];
    let [z0, z1] = HALL_Z;
    let w = east(s, HALL_X[0]);
    panels(s, w, [GALLERY_Z, OAK_WAY[0][0]], dado, dark);
    panels(s, w, [OAK_WAY[0][1], z1], dado, dark);
    let e = west(s, HALL_X[1]);
    panels(s, e, [ALLEY_Z[1], z1], dado, dark);
    panels(s, e, [GALLERY_Z, ALLEY_Z[0]], dado, dark);
    let back = north(s, z1);
    for u in [
        [HALL_X[0], BAY[0]],
        [BAY[1], TERRACE_DOOR[0]],
        [TERRACE_DOOR[1], HALL_X[1]],
    ] {
        panels(s, back, u, dado, dark);
    }
    panels(s, south(s, z0), [HALL_X[0], PORCH_WAY[0][0]], dado, dark);
    fireplace(s, e, 10.8, FLOOR, TRIM);
    // Portraits, by painters unknown.
    for (side, t) in [(w, 3.), (w, 8.5), (w, 12.2), (e, 8.6), (e, 13.2)] {
        portrait(s, side, t, 4.3);
    }
    // A long table with high-backed chairs.
    let at = v(-13.6, FLOOR, 12.2);
    table(s, at, [3.4, 1.1], TIMBER);
    for (x, e) in [
        (-1., -1.),
        (0., -1.),
        (1., -1.),
        (-1., 1.),
        (0., 1.),
        (1., 1.),
    ] {
        chair(s, at + v(x, 0., e * 1.), [0., -e], [TIMBER, CRIMSON]);
    }
    if !s.near() {
        return;
    }
    for (k, x) in [-16., -12.2, -8.4].into_iter().enumerate() {
        flag(s, v(x, 9.4, z1), -1., k);
        flag(s, v(x, 9.4, GALLERY_Z), 1., k + 1);
    }
}

/// A flag on a pole that slants out from the wall at `at`: the red ensign, the saltire, the union.
fn flag(s: &mut Site, at: Vec3, out: f32, kind: usize) {
    let tip = at + v(0., 0.9, out * 1.6);
    wire(s.m.part(GILT), at, tip, 0.035);
    let blue = [34, 52, 112];
    let white = [226, 222, 210];
    let red = [168, 34, 42];
    let field = [red, blue, blue][kind % 3];
    let (wide, long) = (1.3, 2.3);
    let p = |u: f32, h: f32| tip + v((u - 0.5) * wide, -0.1 - h * long, 0.);
    let quad = |s: &mut Site, c: Colour, q: [[f32; 2]; 4], off: f32| {
        for e in [-1., 1.] {
            let ring = q.map(|[u, h]| p(u, h) + Vec3::Z * e * off);
            face(s.m.part(c), &ring, Vec3::Z * e);
        }
    };
    quad(s, field, [[0., 0.], [1., 0.], [1., 1.], [0., 1.]], 0.01);
    let size = if kind.is_multiple_of(3) {
        [0.5, 0.5]
    } else {
        [1., 1.]
    };
    let mut bar = |c: Colour, a: [f32; 2], b: [f32; 2], w: f32, off: f32| {
        let [a, b] = [a, b].map(|q| v2(q[0] * size[0], q[1] * size[1]));
        let n = (b - a).perp().normalize() * w * size[0];
        let ring = [a - n, b - n, b + n, a + n].map(|q| {
            let q = q.clamp(Vec2::ZERO, Vec2::from(size));
            [q.x, q.y]
        });
        quad(s, c, ring, off);
    };
    if kind.is_multiple_of(3) {
        bar(blue, [0.5, 0.], [0.5, 1.], 0.5, 0.013);
    }
    bar(white, [0., 0.], [1., 1.], 0.09, 0.016);
    bar(white, [1., 0.], [0., 1.], 0.09, 0.017);
    if !kind.is_multiple_of(3) && kind % 3 == 1 {
        return;
    }
    bar(white, [0.5, 0.], [0.5, 1.], 0.15, 0.02);
    bar(white, [0., 0.5], [1., 0.5], 0.09, 0.021);
    bar(red, [0.5, 0.], [0.5, 1.], 0.09, 0.024);
    bar(red, [0., 0.5], [1., 0.5], 0.055, 0.025);
}

fn lamps(s: &mut Site) {
    let [x0, x1] = HALL_X;
    let [z0, z1] = HALL_Z;
    let whole = [x0 - 0.5, x1 + 0.5, z0 - 0.5, z1 + 0.5];
    for (x, z) in [(-15.4, 3.6), (-9., 3.6), (-15.4, 10.2), (-9., 10.2)] {
        let at = v(x, 7.4, z);
        ring_light(s, at, 0.75, under(z));
        lamp(s, 0.42, at + Vec3::Y * 0.4, 8., whole, [FLOOR, 17.6]);
    }
    lamp(
        s,
        0.5,
        v(-12.2, 4.4, -1.6),
        5.,
        [x0, x1, z0, GALLERY_Z],
        [FLOOR, GALLERY[0]],
    );
    lamp(
        s,
        0.7,
        v(-8.9, 4.2, -7.8),
        5.,
        [-11.6, -6.1, -11.3, z0],
        VESTIBULE.y,
    );
    let ring = [v(-16.3, FLOOR - 0.1, z1 - 0.1), v(-10.9, 10.1, 18.4)];
    daylight(s, 0.6, v(-13.6, 6.5, 16.6), 5., ring);
}
