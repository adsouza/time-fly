//! The church of Saint Simeon, who lived for decades on top of a pillar: four halls round an
//! eight-sided yard with the pillar in the middle. `+x` is the way the altar lies, near east.
use super::*;

/// The yard's half width between its flat sides, a hall's half width, and the halls' far ends.
const YARD: f32 = 14.;
const HALL: f32 = 12.;
const END: f32 = 38.;
const EAST: f32 = 53.;

pub(super) fn church(s: &mut Site) {
    match s.phase {
        Some("church") => pillar(s),
        Some("scarred") => stump(s, 1.4),
        _ => stump(s, 2.6),
    }
    let whole = s.phase == Some("church");
    let fort = s.phase == Some("fort");
    let c = if whole { HONEY } else { HONEY_WORN };
    s.block(c, [0., 0., 2. * END, 2. * HALL], 0., 0.64);
    s.block(c, [0.5 * (END + EAST), 0., EAST - END, 2. * HALL], 0., 0.64);
    for side in [-1., 1.] {
        s.block(
            c,
            [0., side * 0.5 * (END + HALL), 2. * HALL, END - HALL],
            0.,
            0.64,
        );
    }
    s.with_finish(Finish::Stone, |s| {
        octagon(s, c, whole || fort);
        for i in 0..4 {
            let yaw = PI * 0.5 * i as f32;
            let end = if i == 0 { EAST } else { END };
            s.placed(Vec2::ZERO, yaw, |s| hall(s, c, i, end));
        }
        if fort {
            // Battlements and towers of the fort the Byzantines made of it.
            for (x, z) in [(EAST, 15.), (EAST, -15.), (-END, 15.), (-END, -15.)] {
                s.block(HONEY_WORN, [x - 3. * x.signum(), z, 8., 8.], 0., 17.);
                let at = [x - 3. * x.signum(), z, 8., 8.];
                s.teeth(HONEY_WORN, at, 17., 2.);
            }
        }
        if !whole && !fort {
            let more = if s.phase == Some("scarred") { 2 } else { 1 };
            let n = more * s.steps(24, 12, 5);
            s.strewn(HONEY_WORN, [-26., 0., 24., 40.], 0.6, n, 1.4);
            s.strewn(HONEY_WORN, [10., 26., 40., 22.], 0.3, n, 1.4);
            s.strewn(HONEY_WORN, [22., -26., 24., 24.], 0.3, n / 2, 1.4);
        }
    });
}

/// The saint's last and tallest pillar, about 18 m high.
fn pillar(s: &mut Site) {
    s.block(HONEY, [0., 0., 4.4, 4.4], 0., 1.6);
    let n = s.steps(16, 10, 6);
    s.post(HONEY, Vec2::ZERO, &[(1., 1.6), (0.9, 17.2)], n);
    s.block(HONEY, [0., 0., 2.8, 2.8], 17.2, 18.2);
}

fn stump(s: &mut Site, h: f32) {
    s.block(HONEY, [0., 0., 4.4, 4.4], 0., 1.3);
    let n = s.steps(14, 9, 6);
    // Pilgrims chipped away the rest of the pillar.
    let line = [(1.1, 1.3), (1.2, 0.5 * (1.3 + h) + 0.1), (0.6, 0.8 + h)];
    s.post(ASHLAR, Vec2::ZERO, &line, n);
}

/// Eight great arches, of which four lead into the halls.
fn octagon(s: &mut Site, c: Colour, whole: bool) {
    let side = 2. * YARD * (PI / 8.).tan();
    for i in 0..8 {
        let a = PI * 0.25 * i as f32;
        let p = Vec2::from_angle(a) * YARD;
        // The arch toward the west porch fell in the earthquake of 2023.
        if s.phase == Some("scarred") && i == 4 {
            continue;
        }
        s.placed(p, a + PI * 0.5, |s| {
            let top = if whole { 17.6 } else { 14.6 };
            s.bay(
                c,
                Vec2::ZERO,
                0.6,
                [side - 2.6, 12.6, top],
                [2.6, 1.5],
                false,
            );
            if s.full() {
                // A carved band follows the arch.
                let r = 0.5 * (side - 2.6);
                for k in 0..10 {
                    let at = |k: usize| Vec2::from_angle(PI * k as f32 / 10.) * (r + 0.4);
                    let [u, v] = [at(k), at(k + 1)].map(|q| Vec3::new(q.x, 12.6 - r + q.y, 0.));
                    for z in [-0.8, 0.8] {
                        s.rod(PATCH, u + Vec3::Z * z, v + Vec3::Z * z, 0.22);
                    }
                }
            }
        });
    }
    if s.phase == Some("church") {
        // Eight sides of timber and tile over the pillar.
        let r = YARD / (PI / 8.).cos() + 1.;
        let turn =
            |r: f32, y: f32, i: usize| point(Vec2::from_angle(PI * 0.25 * (i as f32 + 0.5)) * r, y);
        for i in 0..8 {
            let quad = [turn(r, 17.6, i), turn(r, 17.6, i + 1), Vec3::Y * 26.];
            face(s.m.part(CLAY_TILE), &quad, Vec3::Y);
            let under = quad.map(|p| p - Vec3::Y * 0.3);
            face(s.m.part(CLAY_TILE), &under, Vec3::NEG_Y);
        }
        for k in 0..5 {
            let size = 2. * (r - 3. * k as f32) * 0.86;
            let y = 17.9 + 1.7 * k as f32;
            s.m.collide(Vec3::new(0., y, 0.), Vec3::new(size, 1.6, size));
        }
    }
}

/// One hall, three aisles wide, from the yard out to `end` along `+x`.
fn hall(s: &mut Site, c: Colour, i: usize, end: f32) {
    let whole = s.phase == Some("church");
    // The altar's hall kept its roof while the fort stood.
    let roofed = whole || s.phase == Some("fort") && i == 0;
    let from = YARD + 1.;
    let (mid, long) = (0.5 * (from + end), end - from);
    let low = 7.6;
    let high = 13.6;
    let standing = |k: usize| roofed || spread(k + i * 13) < [0.8, 0.5, 0.35, 0.6][i];
    for side in [-1., 1.] {
        let z = side * (HALL - 0.45);
        // Outer walls with a round-headed window to each bay.
        let bays = (long / 4.6) as usize;
        for k in 0..bays {
            let wide = long / bays as f32;
            let p = Vec2::new(from + wide * (k as f32 + 0.5), z);
            if roofed || i == 0 || spread(k * 3 + i * 7 + 2) > 0.3 {
                let pierce = [1.5, 5.6, low];
                s.block(c, [p.x, z, wide, 0.9], 0.6, 2.8);
                s.bay(c, p, 2.8, pierce, [wide - 1.5, 0.9], false);
            } else {
                s.broken(c, [p.x, z, wide, 0.9], 0.6, 3.);
            }
            // The columns between the aisles, and the wall they carry.
            let q = Vec2::new(p.x, side * 5.6);
            if standing(k) {
                s.order_column(c, Order::Corinthian, q, 0.6, [0.36, 5.4], 1.);
                if roofed {
                    let up = [wide - 1.4, 11.8, high];
                    s.block(c, [q.x, q.y, wide, 0.8], 6., 9.4);
                    let at = Vec2::new(q.x, q.y);
                    s.bay(c, at, 9.4, up, [1.4, 0.8], false);
                }
            } else {
                s.order_column(c, Order::Corinthian, q, 0.6, [0.36, 5.4], 0.2);
            }
        }
        if roofed {
            // The aisle's lean-to roof.
            let (a, b) = (side * 12.4, side * 6.);
            let quad = [
                Vec3::new(from, low, a),
                Vec3::new(end, low, a),
                Vec3::new(end, 9.6, b),
                Vec3::new(from, 9.6, b),
            ];
            face(s.m.part(CLAY_TILE), &quad, Vec3::Y);
            face(
                s.m.part(TIMBER),
                &quad.map(|p| p - Vec3::Y * 0.3),
                Vec3::NEG_Y,
            );
            let at = Vec3::new(mid, 8.6, 0.5 * (a + b));
            s.m.collide(at, Vec3::new(long, 1.4, 6.4));
        }
    }
    if roofed {
        s.gable(CLAY_TILE, [mid, 0., long, 12.6], high, 4.2);
    }
    // The end wall: doors and windows, or the altar's three round ends.
    if i == 0 {
        for (z, r, h) in [(0., 5.2, 12.6), (-8.6, 2.6, 6.8), (8.6, 2.6, 6.8)] {
            let n = s.steps(10, 6, 3);
            for k in 0..n {
                let a = |k: usize| PI * (k as f32 / n as f32 - 0.5);
                let [p, q] = [a(k), a(k + 1)].map(|a| Vec2::new(end, z) + Vec2::from_angle(a) * r);
                segment(&mut s.m, c, p, q, 0.6, h, 0.8);
            }
            if roofed {
                let line = [(r + 0.4, h), (0.6 * r, h + 0.35 * r), (0., h + 0.5 * r)];
                s.post(CLAY_TILE, Vec2::new(end, z), &line, s.steps(16, 10, 6));
            }
            if s.near() {
                // Little columns up the outside, in two storeys.
                for k in 1..6 {
                    let a = PI * (k as f32 / 6. - 0.5);
                    let p = Vec2::new(end, z) + Vec2::from_angle(a) * (r + 0.65);
                    s.post(PATCH, p, &[(0.2, 0.6), (0.18, h - 0.4)], 5);
                }
            }
        }
        return;
    }
    let top = if roofed {
        high
    } else {
        [0., 9.4, 6.4, 10.6][i]
    };
    let last = [end - 0.5, 0., 1., 2. * HALL];
    // The south hall was the way in, through a porch with three gables.
    for side in [-1., 1.] {
        s.block(c, [last[0], side * 8.9, 1., 6.2], 0.6, low.min(top));
        s.block(c, [last[0], side * 4.2, 1., 3.2], 0.6, top);
        s.block(c, [last[0], side * 0.4, 1., 0.8], 0.6, top);
        s.block(c, [last[0], side * 1.7, 1., 1.8], 5., top);
    }
    if roofed {
        let gable = [
            Vec3::new(end, high, -6.3),
            Vec3::new(end, high, 6.3),
            Vec3::new(end, high + 4.2, 0.),
        ];
        face(s.m.part(c), &gable, Vec3::X);
    }
}
