//! The Jameh Mosque of Isfahan: twelve centuries of roofs round one court. A mosque of mud brick
//! was made bigger under the caliphs of Baghdad, two viziers who couldn't stand each other put a
//! dome at each end, and after a fire in 1121 the court got the four porches that every mosque
//! from here to India has copied.
//!
//! `-z` is the way to Mecca, `+x` runs to the north-west. The outline is the mapped one.
use super::*;

/// The middle of the court, and half its size.
const COURT: Vec2 = Vec2::new(6., -12.);
const OPEN: Vec2 = Vec2::new(24., 29.);
const ROOF: f32 = 7.4;
/// The two domes on the court's long axis.
const NIZAM: Vec2 = Vec2::new(6., -73.);
const TAJ: Vec2 = Vec2::new(6., 73.);

pub(super) fn mosque(s: &mut Site) {
    let stage = match s.phase {
        Some("first") => return hall(s, [COURT.x, COURT.y - 4., 52., 90.], [15., 26.]),
        Some("halls") => 0,
        Some("domes") => 1,
        Some("iwans") => 2,
        _ => 3,
    };
    if stage < 2 {
        hall(s, [COURT.x, COURT.y - 9., 88., 128.], [27., 35.]);
    } else {
        ranges(s);
    }
    if stage > 0 {
        s.with_finish(Finish::Brick, |s| {
            dome(s, NIZAM, [19., 15., 7.9, 30.]);
            dome(s, TAJ, [12.5, 11., 5.4, 20.]);
        });
    }
    if stage > 1 {
        porches(s, stage > 2);
    }
    let fountain = COURT + Vec2::new(0., 4.);
    s.block(FLAGS, [fountain.x, fountain.y, 9., 9.], 0., LOW + 0.5);
    s.block(WATER, [fountain.x, fountain.y, 7.6, 7.6], 0., LOW + 0.56);
}

/// A flat roof of beams and mud over rows of pillars, open in the middle.
fn hall(s: &mut Site, [x, z, l, w]: [f32; 4], [half, deep]: [f32; 2]) {
    let shut = [x, z, 2. * half, 2. * deep];
    s.block(FLAGS, [x, z, l, w], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        s.room(
            MUD,
            [x, z, l, w],
            1.3,
            [0., 5.6],
            [[3., 3.6], [3., 3.6], [0., 0.], [3.6, 4.]],
        );
        s.slab_round(PLASTER, [x, z, l - 2., w - 2.], &[shut], 4.9, 5.5);
    });
    // Pillars of brick, thicker than they needed to be.
    let gap = 4.6;
    let n = [l, w].map(|v| ((v - 3.) / gap) as i32);
    let sides = s.steps(8, 5, 0);
    for i in 0..=n[0] {
        for k in 0..=n[1] {
            let p = Vec2::new(
                x + gap * (i as f32 - 0.5 * n[0] as f32),
                z + gap * (k as f32 - 0.5 * n[1] as f32),
            );
            let away = (p - Vec2::new(x, z)).abs() - Vec2::new(half, deep);
            let first = away.max_element() < gap && away.max_element() > 0.4;
            let deeper = away.max_element() < 3. * gap && s.full();
            if sides > 0 && away.max_element() > 0.4 && (first || deeper) {
                s.post(FIRED, p, &[(0.62, LOW), (0.62, 4.9)], sides);
            }
        }
    }
    if !s.near() {
        let [a, b] = [0.5 * (l - 2.6), 0.5 * (w - 2.6)];
        for side in [-1., 1.] {
            let across = 0.5 * (a + half);
            s.block(
                NIGHT,
                [x + side * across, z, a - half - 0.6, 2. * b],
                LOW,
                4.9,
            );
            let along = 0.5 * (b + deep);
            s.block(
                NIGHT,
                [x, z + side * along, 2. * half, b - deep - 0.6],
                LOW,
                4.9,
            );
        }
    }
}

/// The low brick halls that grew round the court, a dome over every bay.
fn ranges(s: &mut Site) {
    let v = |p: [f32; 2]| Vec2::from(p);
    let (west, east) = (COURT.x + OPEN.x, COURT.x - OPEN.x);
    let (south, north) = (COURT.y - OPEN.y, COURT.y + OPEN.y);
    s.block(FLAGS, [COURT.x, COURT.y, 2. * OPEN.x, 2. * OPEN.y], 0., LOW);
    let blocks: [&[[f32; 2]]; 4] = [
        &[
            [-53., -85.5],
            [71., -86.5],
            [73.5, -27.],
            [73., south],
            [COURT.x + 7.6, south],
            [COURT.x + 7.6, south - 14.],
            [COURT.x - 7.6, south - 14.],
            [COURT.x - 7.6, south],
            [-65., south],
            [-61., -54.5],
        ],
        &[
            [west, south],
            [73., south],
            [70., 3.5],
            [66., north],
            [west, north],
            [west, COURT.y + 5.8],
            [west + 12., COURT.y + 5.8],
            [west + 12., COURT.y - 5.8],
            [west, COURT.y - 5.8],
        ],
        &[
            [-65., south],
            [east, south],
            [east, COURT.y - 5.8],
            [east - 12., COURT.y - 5.8],
            [east - 12., COURT.y + 5.8],
            [east, COURT.y + 5.8],
            [east, north],
            [-62., north],
            [-73., -9.],
            [-73., -23.],
        ],
        &[
            [-62., north],
            [COURT.x - 5.3, north],
            [COURT.x - 5.3, north + 18.],
            [COURT.x + 5.3, north + 18.],
            [COURT.x + 5.3, north],
            [66., north],
            [60., 41.],
            [36., 47.],
            [31., 65.],
            [18., 70.],
            [18., 79.],
            [-6., 79.],
            [-8., 78.],
            [-18., 62.],
            [-33., 55.],
            [-34., 45.],
            [-61., 42.],
        ],
    ];
    s.with_finish(Finish::Brick, |s| {
        for line in blocks {
            let line: Vec<_> = line.iter().map(|&p| v(p)).collect();
            s.polygon(BUFF, &line, 0., ROOF);
        }
        let high = |p: Vec2| {
            let off = (p - COURT).abs() - OPEN;
            off.max_element() < 3.
                || p.distance(NIZAM) < 15.
                || p.distance(TAJ) < 12.
                || (off.x < -9. && off.y < 21.)
                || (off.y < -20. && off.x < 14.)
        };
        for part in [
            [9., -64., 124., 42.],
            [50., COURT.y, 34., 58.],
            [-42., COURT.y, 44., 58.],
            [2., 29., 116., 22.],
            [0., 52., 60., 22.],
        ] {
            s.cupolas(WORN, part, ROOF, 6.2, high);
        }
        // Two floors of arches round the court.
        for side in [-1., 1.] {
            for x in [west + 1.5, east - 1.5] {
                let (z, w) = (0.5 * (OPEN.y + 7.), OPEN.y - 7.);
                s.block(BUFF, [x, COURT.y + side * z, 3., w], ROOF, 10.4);
            }
            for z in [south - 1.5, north + 1.5] {
                let (x, l) = (0.5 * (OPEN.x + 12.), OPEN.x - 6.);
                s.block(BUFF, [COURT.x + side * x, z, l, 3.], ROOF, 10.4);
            }
        }
    });
    if !s.near() {
        return;
    }
    let corner = |x: f32, z: f32| COURT + Vec2::new(x * OPEN.x, z * OPEN.y);
    for (a, b, out, n) in [
        (corner(1., -1.), corner(1., 1.), Vec2::NEG_X, 6),
        (corner(-1., -1.), corner(-1., 1.), Vec2::X, 6),
        (corner(-1., -1.), corner(1., -1.), Vec2::Y, 4),
        (corner(-1., 1.), corner(1., 1.), Vec2::NEG_Y, 4),
    ] {
        // Up to the porch in the middle, on each side of it.
        let (mid, way) = (0.5 * (a + b), (b - a).normalize());
        let clear = if out.y > 0. { 10.4 } else { 8. };
        for (a, b) in [(a, mid - way * clear), (mid + way * clear, b)] {
            for lo in [LOW, 5.7] {
                s.blind(COBALT, [a, b], out, n, [lo, 3.1, 4.2]);
                let (a, b) = (a + 0.08 * out, b + 0.08 * out);
                s.blind(NIGHT, [a, b], out, n, [lo, 2.3, 3.5]);
            }
        }
    }
}

/// A square of brick, a ring that turns it into a circle, and a dome.
fn dome(s: &mut Site, p: Vec2, [side, square, r, top]: [f32; 4]) {
    s.block(BUFF, [p.x, p.y, side, side], 0., square);
    let ring = square + 0.16 * (top - square);
    let n = s.steps(16, 8, 8);
    s.post(BUFF, p, &[(1.2 * r, square), (1.12 * r, ring)], n);
    s.onion(FIRED, p, ring, [1.02 * r, top - ring], 0.03);
    if s.near() {
        let y = square - 4.4;
        for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            let at = p + out * 0.5 * side;
            let along = out.perp() * 0.42 * side;
            s.blind(
                NIGHT,
                [at - along, at + along],
                out,
                3,
                [y, 0.17 * side, 3.4],
            );
        }
    }
}

/// The four porches, that before the great dome the highest.
fn porches(s: &mut Site, tiled: bool) {
    let (frame, back) = if tiled {
        (TURQUOISE, COBALT)
    } else {
        (CREAM, FIRED)
    };
    let porch = |out: Vec2, wide: f32, top: f32, deep: f32| Iwan {
        at: COURT - out * (OPEN - 0.7) * out.abs(),
        out,
        wide,
        crown: 0.8 * top,
        top,
        pier: 0.42 * wide,
        deep,
        frame,
        back,
    };
    for [x, z, l, w] in [
        [0., -36., 15.2, 14.],
        [0., 38., 10.6, 18.],
        [0., 0., 72., 11.6],
    ] {
        s.block(FLAGS, [COURT.x + x, COURT.y + z, l, w], 0., LOW - 0.02);
    }
    s.with_finish(Finish::Brick, |s| {
        s.iwan(BUFF, porch(Vec2::Y, 14.5, 21., 15.));
        s.iwan(BUFF, porch(Vec2::NEG_Y, 10., 16.5, 19.));
        s.iwan(BUFF, porch(Vec2::X, 11., 17., 13.));
        s.iwan(BUFF, porch(Vec2::NEG_X, 11., 17., 13.));
        if !tiled {
            return;
        }
        for side in [-1., 1.] {
            let p = COURT + Vec2::new(side * 9.3, -OPEN.y - 1.6);
            s.spire(BUFF, TURQUOISE, p, [21., 15., 1.5]);
        }
        // A little pulpit on the west porch, for the call to prayer.
        let p = Vec2::new(COURT.x + OPEN.x + 5., COURT.y);
        s.block(TIMBER, [p.x, p.y, 4., 4.], 17., 19.6);
        s.taper(TIMBER, [p.x, p.y, 5., 5.], 19.6, 21.6, [0.2, 0.2]);
    });
}
