//! Acre: the Hospitallers' fortress, under the Ottoman citadel, and al-Jazzar's mosque.
use super::*;

const KURKAR: Colour = [204, 178, 130];
const KURKAR_WORN: Colour = [178, 154, 112];
const FACED: Colour = [222, 208, 176];
const NONE: [f32; 2] = [0., 0.];

/// The fortress. `+x` runs a little north of east and `+z` south, toward the refectory. The great
/// halls' floors lie some 4 m under today's streets, which the model leaves out.
pub(super) fn fortress(s: &mut Site) {
    match s.phase {
        Some("fortress") => s.with_finish(Finish::Stone, |s| {
            halls(s, KURKAR);
            upper(s);
        }),
        Some("ruin") => s.with_finish(Finish::Stone, ruin),
        _ => s.with_finish(Finish::Stone, citadel),
    }
}

/// The ground floor round its court: ten halls on the north, the hall of pillars on the south,
/// a great hall on the east and the latrines on the north-west.
fn halls(s: &mut Site, c: Colour) {
    let gate = [3.4, 5.];
    // Ten vaults side by side, 10 m high, open to the court.
    for i in 0..10 {
        let x = -40.5 + 9. * i as f32;
        s.room(
            c,
            [x, -34., 9., 34.],
            1.3,
            [0., 10.],
            [NONE, NONE, NONE, gate],
        );
    }
    s.block(c, [0., -51.6, 90., 2.2], 0., 11.);
    // The refectory, its vaults on three great round piers.
    let hall = [-12.3, 33., 44., 22.];
    s.room(c, hall, 2., [0., 11.], [gate, gate, gate, NONE]);
    let n = s.steps(16, 10, 6);
    for i in 0..3 {
        let p = Vec2::new(-23.3 + 11. * i as f32, 33.);
        s.post(c, p, &[(1.7, 0.), (1.5, 0.8), (1.5, 6.), (3.4, 10.6)], n);
    }
    // Vaults, drawn as flat ceilings.
    for (at, y) in [
        ([0., -34., 88., 32.], 9.95),
        ([-12.3, 33., 41., 19.], 10.95),
        ([36., 6., 15., 41.], 10.95),
        ([-37., 4., 13., 33.], 9.95),
    ] {
        s.block(c, at, y - 0.6, y);
    }
    // The long hall on the east, and the latrine tower.
    s.room(
        c,
        [36., 6., 18., 44.],
        2.,
        [0., 11.],
        [gate, NONE, NONE, NONE],
    );
    s.room(
        c,
        [-37., 4., 16., 36.],
        2.,
        [0., 10.],
        [NONE, gate, NONE, NONE],
    );
    s.block(c, [-49., -30., 8., 22.], 0., 14.);
    arcade(s, c);
    s.block(PATCH, [0., 0., 50., 32.], 0., 0.62);
}

/// Pointed arches round the court, and the broad stair up to the next floor.
fn arcade(s: &mut Site, c: Colour) {
    for i in 0..6 {
        let x = -20.5 + 8.2 * i as f32;
        for z in [-14.6, 18.6] {
            let p = Vec2::new(x, z);
            s.bay(c, p, 0., [5.8, 6.4, 8.], [2.4, 1.6], true);
        }
    }
    for x in [-26., 26.] {
        s.placed(Vec2::new(x, 2.), 0.5 * PI, |s| {
            for i in 0..4 {
                let p = Vec2::new(-12.3 + 8.2 * i as f32, 0.);
                s.bay(c, p, 0., [5.8, 6.4, 8.], [2.4, 1.6], true);
            }
        });
    }
    s.climb(
        c,
        Vec3::new(20., 0.62, 10.),
        Vec3::new(20., 8., -6.),
        5.,
        0.,
    );
}

/// The floors above, long gone: halls, a chapel and a tower at each corner.
fn upper(s: &mut Site) {
    let c = KURKAR;
    for (at, lo, h) in [
        ([0., -34., 90., 36.], 10., 9.),
        ([-12.3, 33., 44., 22.], 11., 7.),
        ([36., 6., 18., 44.], 11., 8.),
        ([-37., 4., 16., 36.], 10., 8.),
    ] {
        let [x, z, l, w] = at;
        s.block(c, at, lo, lo + h);
        s.block(ROOF, [x, z, l - 1., w - 1.], lo + h, lo + h + 0.2);
        s.teeth(c, at, lo + h, 2.6);
        if s.near() {
            let n = (l / 7.) as usize;
            for i in 0..n {
                let u = x + l * ((i as f32 + 0.5) / n as f32 - 0.5);
                for side in [-1., 1.] {
                    let p = Vec3::new(u, lo + 0.35 * h, z + side * 0.5 * w);
                    s.relief(DARK, p, Vec2::Y * side, &arch(1.2, 2.8, true, 3), 0.06);
                }
            }
        }
    }
    for (x, z) in [(-46., -45.), (46., -45.), (44., 32.), (-43., 30.)] {
        let at = [x, z, 14., 14.];
        s.block(c, at, 0., 26.);
        s.teeth(c, at, 26., 2.6);
        s.block(ROOF, [x, z, 12.6, 12.6], 26., 26.2);
    }
}

/// After 1291: roofless halls half full of their own stones.
fn ruin(s: &mut Site) {
    let c = KURKAR_WORN;
    for i in 0..=10 {
        s.broken(c, [-45. + 9. * i as f32, -34., 2., 34.], 0., 5.);
    }
    s.broken(c, [0., -51.6, 90., 2.2], 0., 7.);
    s.broken(c, [0., -17.6, 90., 1.6], 0., 3.4);
    for (at, n) in [
        ([-12.3, 33., 44., 22.], [1, 1]),
        ([36., 6., 18., 44.], [1, 2]),
        ([-37., 4., 16., 36.], [1, 2]),
    ] {
        s.rooms_left(c, at, n, 2., [0., 5.]);
    }
    for i in 0..3 {
        let p = Vec2::new(-23.3 + 11. * i as f32, 33.);
        s.post(
            c,
            p,
            &[(1.6, 0.), (1.5, 4.4 + i as f32)],
            s.steps(16, 10, 6),
        );
    }
    s.rooms_left(c, [46., -45., 14., 14.], [1, 1], 2.4, [0., 8.]);
    s.block(c, [46., -51., 5., 2.4], 0., 13.);
    let n = s.steps(150, 60, 18);
    s.strewn(c, [0., -4., 104., 92.], 0., n, 2.6);
}

/// The Ottoman citadel on top of the old halls, with the Treasury Tower; since the digging the
/// court is open again down to the knights' floor.
fn citadel(s: &mut Site) {
    let dug = s.phase == Some("dug");
    if dug {
        halls(s, KURKAR);
    } else {
        for at in [
            [0., -34., 90., 36.],
            [-12.3, 33., 44., 22.],
            [36., 6., 18., 44.],
            [-37., 4., 16., 36.],
        ] {
            s.block(KURKAR_WORN, at, 0., 10.);
        }
        // Al-Jazzar's men filled the lower floor with earth: a garden court lies on it.
        s.block(EARTH, [0., 3., 56., 38.], 0., 6.);
        for i in 0..6 {
            let p = Vec2::new(-20. + 8. * i as f32, 3. + 9. * (spread(i) - 0.5));
            s.tree(p, 6., 6.);
        }
    }
    for (at, lo, h) in [
        ([4., -40., 82., 24.], 10., 12.),
        ([36., 8., 17., 38.], 10., 10.),
        ([-38., 2., 14., 34.], 10., 8.),
    ] {
        let [x, z, l, w] = at;
        s.block(FACED, at, lo, lo + h);
        s.block(ROOF, [x, z, l - 1., w - 1.], lo + h, lo + h + 0.2);
        for side in [-1., 1.] {
            s.block(
                FACED,
                [x, z + side * 0.5 * (w - 0.6), l, 0.6],
                lo + h,
                lo + h + 1.1,
            );
            s.block(
                FACED,
                [x + side * 0.5 * (l - 0.6), z, 0.6, w],
                lo + h,
                lo + h + 1.1,
            );
        }
        if s.near() {
            let n = (l / 5.) as usize;
            for i in 0..n {
                let u = x + l * ((i as f32 + 0.5) / n as f32 - 0.5);
                for (side, y) in [(-1., 2.), (1., 2.), (-1., 6.4), (1., 6.4)] {
                    let p = Vec3::new(u, lo + y, z + side * 0.5 * w);
                    s.relief(DARK, p, Vec2::Y * side, &arch(1.2, 2.2, false, 3), 0.05);
                }
            }
        }
    }
    let tower = [42., -46., 18., 16.];
    s.block(FACED, tower, 0., 30.);
    s.block(ROOF, [42., -46., 16.6, 14.6], 30., 30.2);
    s.teeth(FACED, tower, 30., 2.8);
    for x in [37., 42., 47.] {
        for y in [16., 23.] {
            let p = Vec3::new(x, y, -54.);
            s.relief(DARK, p, Vec2::NEG_Y, &arch(1.3, 2.6, false, 3), 0.05);
        }
    }
}

const DOME: Colour = [92, 146, 116];
const LIMED: Colour = [232, 228, 214];
const STRIPE: Colour = [188, 142, 108];

/// Al-Jazzar's mosque of 1782 in its garden court. `+x` runs east and `+z` south, to the niche.
pub(super) fn mosque(s: &mut Site) {
    let late = s.phase == Some("green");
    s.block(PATCH, [0., 0., 57., 53.], 0., 1.2);
    s.with_finish(Finish::Stone, |s| {
        // Rooms for students behind vaulted walks on three sides.
        for x in [-26., 26.] {
            s.block(KURKAR, [x, 0., 6., 54.], 0., 5.6);
            s.block(ROOF, [x, 0., 5.4, 53.4], 5.6, 5.8);
        }
        s.block(KURKAR, [0., -24.2, 46., 5.6], 0., 5.6);
        s.block(ROOF, [0., -24.2, 46., 5.], 5.6, 5.8);
        walks(s);
        hall(s);
        // The tombs of al-Jazzar and his heir, by the west side.
        s.block(KURKAR, [-15.6, 6., 6.6, 9.], 1.2, 5.6);
        for z in [3.8, 8.2] {
            s.dome_on(LIMED, [-15.6, z], 5.6, 1.9, 1.5);
        }
        // The gate, up steps from the street, and the fountain beside it.
        s.block(KURKAR, [24., -24., 9., 6.], 0., 8.);
        let gate = Vec3::new(24., 1.2, -27.);
        s.relief(DARK, gate, Vec2::NEG_Y, &arch(2.6, 4.4, false, 5), 0.06);
    });
    let c = if late { DOME } else { LIMED };
    let n = s.steps(28, 16, 9);
    s.post(LIMED, Vec2::new(0., 8.), &[(8.4, 13.4), (8.4, 16.2)], n);
    s.dome_on(c, [0., 8.], 16.2, 8.2, 7.4);
    s.post(METAL, Vec2::new(0., 8.), &[(0.2, 23.4), (0.05, 25.6)], 5);
    minaret(s, c);
    // The fountain house and a sundial's garden of palms.
    for i in 0..6 {
        let p = Vec2::new(12., -9.) + radial(i, 6) * 2.6;
        s.post(MARBLE, p, &[(0.2, 1.2), (0.16, 4.)], 6);
    }
    s.post(LIMED, Vec2::new(12., -9.), &[(3.2, 4.), (3.2, 4.4)], 6);
    s.cupola(c, Vec2::new(12., -9.), 4.4, 2.8, 1.8);
    if late {
        s.block(MARBLE, [17., -26.7, 4.4, 1.2], 0., 5.);
        s.cupola(DOME, Vec2::new(17., -25.4), 5., 1.9, 1.3);
    }
    for (i, (x, z)) in [
        (-14., -10.),
        (-6., -13.),
        (4., -14.),
        (-17., -3.),
        (15., 1.),
    ]
    .into_iter()
    .enumerate()
    {
        palm(s, Vec2::new(x, z), 1.2, 8. + 2.4 * spread(i));
    }
}

fn walks(s: &mut Site) {
    let n = s.steps(8, 6, 4);
    for i in 0..9 {
        let u = -20. + 5. * i as f32;
        for (p, turned) in [
            (Vec2::new(u, -18.4), false),
            (Vec2::new(-20., u), true),
            (Vec2::new(20., u), true),
        ] {
            s.post(
                MARBLE,
                p,
                &[(0.34, 1.2), (0.26, 1.5), (0.26, 4.), (0.42, 4.5)],
                n,
            );
            let (l, w) = if turned { (3.4, 5.2) } else { (5.2, 3.4) };
            let mid = p + if turned {
                Vec2::X * 1.5 * p.x.signum()
            } else {
                Vec2::NEG_Y * 1.5
            };
            s.block(KURKAR, [mid.x, mid.y, l, w], 4.5, 5.2);
            s.cupola(LIMED, mid, 5.2, 1.5, 1.);
        }
    }
}

/// The square hall, striped in marble, behind a porch of five domes.
fn hall(s: &mut Site) {
    let at = [0., 8., 21., 21.];
    s.room(KURKAR, at, 1.4, [1.2, 13.4], [NONE, NONE, [2.8, 4.6], NONE]);
    s.block(LIMED, [0., 8., 21.6, 21.6], 13.4, 14.);
    for i in 0..s.steps(4, 2, 1) {
        let y = 3. + 2.6 * i as f32;
        for side in [-1., 1.] {
            s.block(STRIPE, [side * 10.5, 8., 0.1, 21.], y, y + 0.9);
        }
        s.block(STRIPE, [0., 18.5, 21., 0.1], y, y + 0.9);
    }
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let p = Vec2::new(9.2 * x, 8. + 9.2 * z);
        s.post(LIMED, p, &[(1.3, 14.), (1.3, 16.4)], 8);
        s.cupola(LIMED, p, 16.4, 1.4, 1.2);
    }
    for i in 0..s.steps(4, 4, 0) {
        let u = -7.2 + 4.8 * i as f32;
        for (p, way) in [
            (Vec2::new(10.5, 8. + u), Vec2::X),
            (Vec2::new(-10.5, 8. + u), Vec2::NEG_X),
            (Vec2::new(u, 18.5), Vec2::Y),
        ] {
            for y in [3., 8.4] {
                s.relief(DARK, point(p, y), way, &arch(1.4, 2.8, false, 4), 0.14);
            }
        }
    }
    let n = s.steps(10, 7, 5);
    for i in 0..6 {
        let p = Vec2::new(-10.5 + 4.2 * i as f32, -6.4);
        s.post(
            MARBLE,
            p,
            &[(0.45, 1.2), (0.34, 1.7), (0.3, 5.8), (0.55, 6.6)],
            n,
        );
    }
    s.block(LIMED, [0., -4.5, 22., 4.6], 6.6, 7.8);
    for i in 0..5 {
        s.cupola(LIMED, Vec2::new(-8.4 + 4.2 * i as f32, -4.5), 7.8, 1.9, 1.5);
    }
}

/// A pencil of a minaret at the hall's north-west corner, 124 steps to its gallery.
fn minaret(s: &mut Site, c: Colour) {
    let p = Vec2::new(-12.6, -1.6);
    s.block(KURKAR, [p.x, p.y, 4., 4.], 1.2, 12.);
    let n = s.steps(14, 9, 6);
    let line = [
        (1.9, 12.),
        (1.35, 13.6),
        (1.25, 28.),
        (2., 29.4),
        (2., 30.4),
    ];
    s.post(LIMED, p, &line, n);
    s.post(LIMED, p, &[(0.95, 30.4), (0.9, 34.6)], n);
    s.post(c, p, &[(1.15, 34.6), (0., 40.)], n);
}

/// A date palm: a bare stem under a head of long leaves.
pub(in crate::world) fn palm(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let foot = point(p, lo);
    let head = foot + Vec3::new(0.3, h, 0.2);
    s.beam(TIMBER, foot, head, 0.17);
    let n = s.steps(11, 7, 5);
    for i in 0..n {
        let way = radial(i, n);
        let (mid, tip) = (head + point(way * 1.4, 0.7), head + point(way * 2.9, -0.9));
        let side = point(way.perp(), 0.) * 0.34;
        for up in [Vec3::Y, Vec3::NEG_Y] {
            face(
                s.m.part(LEAF),
                &[head - side, head + side, mid + side, mid - side],
                up,
            );
            face(s.m.part(LEAF), &[mid - side, mid + side, tip], up);
        }
    }
    s.m.collide(head, Vec3::new(2.6, 1.2, 2.6));
}
