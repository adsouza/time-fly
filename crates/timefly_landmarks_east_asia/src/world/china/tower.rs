//! Two towers under Mount Song: the oldest pagoda in China, and the tower that measured the year.
use super::super::anatolia::arch;
use super::*;

const PALE_BRICK: Colour = [198, 176, 134];
const WORN: Colour = [178, 156, 118];
const EARTH: Colour = [170, 152, 118];

const SIDES: usize = 12;

/// Songyue: twelve sides, one tall storey and fifteen roofs packed close, in the curve of a corn
/// cob. `+z` is south.
pub(super) fn songyue(s: &mut Site) {
    s.block(EARTH, [0., 0., 56., 56.], 0., LOW);
    s.block(GREY_BRICK, [0., 0., 15., 15.], 0., LOW + 0.85);
    let o = Vec2::ZERO;
    let y = LOW + 0.85;
    s.placed(o, PI / SIDES as f32, |s| cob(s, y));
    for i in 0..12 {
        let p = radial(i, 12) * 21. + 3. * Vec2::new(spread(i), spread(i + 5));
        if p.y < 12. {
            s.old_pine(p, LOW - 0.1, 7. + 4. * spread(i), i);
        }
    }
}

/// The tower itself from `y` up, with a corner on `+x`.
fn cob(s: &mut Site, y: f32) {
    let o = Vec2::ZERO;
    // The foot is plain. The storey over it has a post at every corner.
    let r = 5.3;
    let foot = [
        (r, y),
        (r, y + 3.6),
        (r + 0.5, y + 3.9),
        (r + 0.4, y + 4.3),
        (r - 0.1, y + 4.5),
    ];
    s.post(PALE_BRICK, o, &foot, SIDES);
    s.post(
        PALE_BRICK,
        o,
        &[(r - 0.1, y + 4.5), (r - 0.2, y + 8.6)],
        SIDES,
    );
    if s.near() {
        for i in 0..SIDES {
            let way = radial(2 * i + 1, 2 * SIDES);
            let side = Vec2::from_angle(way.to_angle() - PI / SIDES as f32) * (r - 0.05);
            s.post(WORN, side, &[(0.3, y + 4.5), (0.26, y + 8.4)], 6);
            let face_at = way * (r * (PI / SIDES as f32).cos() - 0.1);
            let main = i % 3 == 2;
            let at = |h: f32, d: f32| point(face_at + way * d, y + h);
            if main {
                // A door on each of the four sides goes up through both.
                s.relief(SHADE, at(0.1, 0.14), way, &arch(1.5, 2.9, false, 6), 0.08);
                s.relief(SHADE, at(4.6, -0.1), way, &arch(1.4, 2.7, false, 6), 0.08);
                s.relief(WORN, at(7.1, 0.), way, &arch(1.9, 0.9, true, 4), 0.14);
            } else {
                // A little pagoda in relief, with a lion at its foot.
                let tower = [
                    Vec2::new(-0.75, 0.),
                    Vec2::new(0.75, 0.),
                    Vec2::new(0.7, 2.6),
                    Vec2::new(0.85, 2.8),
                    Vec2::new(0.3, 3.2),
                    Vec2::new(0., 3.8),
                    Vec2::new(-0.3, 3.2),
                    Vec2::new(-0.85, 2.8),
                    Vec2::new(-0.7, 2.6),
                ];
                s.relief(WORN, at(4.6, -0.12), way, &tower, 0.26);
                s.relief(SHADE, at(5.3, 0.13), way, &arch(0.6, 1.2, false, 4), 0.05);
            }
        }
    }
    // Fifteen roofs of stepped brick, each nearer the last.
    let mut lo = y + 8.6;
    let n = 15;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let r = 5.1 * (1. - 0.62 * t.powf(2.1)) - 0.25 * t;
        let next = 5.1 * (1. - 0.62 * (t + 1. / n as f32).powf(2.1)) - 0.25 * t;
        let h = 1.95 - 0.85 * t;
        let over = 0.78 - 0.3 * t;
        let line = [
            (r - 0.1, lo),
            (r + 0.35 * over, lo + 0.2 * h),
            (r + over, lo + 0.38 * h),
            (r + over, lo + 0.46 * h),
            (next - 0.05, lo + 0.74 * h),
            (next - 0.05, lo + h),
        ];
        let line = if s.near() {
            &line[..]
        } else {
            &[line[0], line[2], line[4], line[5]]
        };
        s.post(PALE_BRICK, o, line, SIDES);
        if s.full() {
            for k in 0..SIDES {
                let way = radial(2 * k + 1, 2 * SIDES);
                let p = way * (next * 0.966 - 0.03);
                let at = point(p, lo + 0.78 * h);
                s.relief(SHADE, at, way, &arch(0.4, 0.2 * h, false, 3), 0.06);
            }
        }
        lo += h;
    }
    let tip = [
        (1.7, lo),
        (1.3, lo + 0.5),
        (1.5, lo + 1.),
        (0.8, lo + 1.5),
        (0.95, lo + 2.2),
        (0.6, lo + 3.4),
        (0.35, lo + 3.7),
        (0., lo + 4.75),
    ];
    s.post(GREY_BRICK, o, &tip, 12);
}

/// Gaocheng: a brick tower 9.46 m high with a slot down its north face, and a stone ruler laid
/// along the ground to catch the shadow of a bar at noon. `+x` is north.
pub(super) fn observatory(s: &mut Site) {
    let rooms = s.phase != Some("bare");
    s.block(EARTH, [0., 0., 92., 44.], 0., LOW);
    let c = -11.;
    let y = LOW;
    let top = y + 9.46;
    tower_body(s, c, [y, top]);
    // The ruler: thirty-six stones with two water channels to keep it level.
    let a = c + 6.;
    let long = 31.19;
    for i in 0..s.steps(36, 12, 4) {
        let n = s.steps(36, 12, 4) as f32;
        let x = a + long * (i as f32 + 0.5) / n;
        s.block(GRANITE, [x, 0., long / n - 0.05, 0.53], 0., y + 0.6);
    }
    s.block(SHADE, [a + 0.5 * long, 0., long, 0.3], 0., y + 0.61);
    s.block(
        GREY_BRICK,
        [a + 0.5 * long + 1., 0., long, 1.7],
        0.,
        y + 0.14,
    );
    // The bar across the slot, whose shadow it is.
    s.beam(
        METAL,
        Vec3::new(c + 3.9, top + 0.4, -1.4),
        Vec3::new(c + 3.9, top + 0.4, 1.4),
        0.09,
    );
    for side in [-1., 1.] {
        if rooms {
            let p = Vec2::new(c + 1.2, side * 2.5);
            s.block(GREY_BRICK, [p.x, p.y, 3., 2.4], top, top + 2.1);
            s.block(SHADE, [p.x + 1.5, p.y, 0.06, 0.9], top + 0.4, top + 1.5);
            s.swept_roof(GREY_TILE, p, Vec2::new(2., 1.6), 0.5, [top + 2.1, 0.96]);
        } else {
            s.block(GREY_BRICK, [c + 3.9, side * 1.6, 0.7, 0.7], top, top + 0.8);
        }
    }
    if !rooms {
        // A mast stands up to the height the rooms have now.
        s.beam(
            TIMBER,
            Vec3::new(c, top, 0.),
            Vec3::new(c, top + 3.06, 0.),
            0.1,
        );
    }
    // The Duke of Zhou's hall to the south, his stone gnomon before it, and the walls.
    s.placed(Vec2::new(-33., 0.), 0.5 * PI, |s| {
        s.block(GREY_BRICK, [0., 0., 12., 9.], 0., LOW + 0.6);
        s.hall(TEMPLE, [0., 0., 9.6, 6.4], LOW + 0.6, 3, [3., 2.4]);
    });
    s.taper(GRANITE, [-41., 0., 1.7, 1.9], 0., y + 1.9, [0.9, 0.9]);
    s.block(GRANITE, [-41., 0., 0.44, 0.44], y + 1.9, y + 3.9);
    for side in [-1., 1.] {
        s.block(GREY_BRICK, [0., side * 21., 90., 0.7], 0., 2.8);
        for i in 0..6 {
            let p = Vec2::new(15. * i as f32 - 36., side * 16.);
            s.old_pine(p, LOW - 0.1, 7. + 3. * spread(i), i);
        }
    }
}

/// The tower: walls that lean in, stairs that wind up both sides from the north, and the slot.
fn tower_body(s: &mut Site, c: f32, [lo, top]: [f32; 2]) {
    let h = top - lo;
    // Its half width at a height, and the slot's half width.
    let half = |y: f32| 5.9 - 1.75 * (y - lo) / h;
    let slot = 1.1;
    let n = s.steps(9, 5, 3);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| lo + h * k as f32 / n as f32);
        let (ha, hb) = (half(a), half(b));
        // The back of the tower, then the two sides of the slot.
        s.taper(
            PALE_BRICK,
            [c - 0.5, 0., 2. * ha - 1., 2. * ha],
            a,
            b,
            [2. * hb - 1., 2. * hb],
        );
        for side in [-1., 1.] {
            let z = side * 0.5 * (ha + slot);
            s.taper(
                PALE_BRICK,
                [c + ha - 0.7, z, 1.4, ha - slot],
                a,
                b,
                [1.4 - 0.36, hb - slot],
            );
        }
    }
    s.block(
        GREY_BRICK,
        [c - 0.6, 0., 2. * half(top) - 0.8, 2. * half(top) + 0.3],
        top - 0.3,
        top,
    );
    for side in [-1., 1.] {
        // Up the north face to its corner, along the side, and in at the back.
        let z = side * 7.;
        let turn = lo + 3.2;
        let end = top - 1.6;
        s.climb(
            GREY_BRICK,
            Vec3::new(c + 6.7, lo, side * 2.),
            Vec3::new(c + 6.7, turn, side * 6.4),
            1.7,
            0.,
        );
        s.block(GREY_BRICK, [c + 6.6, z, 2., 2.4], 0., turn);
        s.climb(
            GREY_BRICK,
            Vec3::new(c + 5.6, turn, z),
            Vec3::new(c - 6.8, end, z),
            2.,
            0.,
        );
        s.block(GREY_BRICK, [c - 7.4, side * 4., 2., 8.], 0., end);
        for k in 0..s.steps(9, 9, 4) {
            let t = (k as f32 + 0.5) / s.steps(9, 9, 4) as f32;
            let x = c + 5.6 - 12.4 * t;
            let y = turn + (end - turn) * t;
            s.block(
                PALE_BRICK,
                [x, side * 7.95, 12.4 / s.steps(9, 9, 4) as f32, 0.3],
                y - 0.6,
                y + 1.05,
            );
        }
    }
    s.climb(
        GREY_BRICK,
        Vec3::new(c - 7.4, top - 1.6, 0.),
        Vec3::new(c - 4.4, top, 0.),
        2.,
        lo,
    );
}
