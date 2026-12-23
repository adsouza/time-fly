//! Felix Romuliana at Gamzigrad, the walled palace that the emperor Galerius named for his mother.
//! `+x` runs north and `+z` east.
use super::*;

const TALL: f32 = 10.;
const TOWER: f32 = 20.;
const BANDS: [Colour; 2] = [PATCH, BRICK];

pub(super) fn palace(s: &mut Site) {
    let plan = &PLANS.gamzigrad;
    let phase = s.phase;
    let whole = matches!(phase, Some("palace" | "church"));
    let n = plan.wall.len();
    // The walls, 3.6 m thick, with gates on the west and the east.
    for i in 0..n {
        let (a, b) = (plan.wall[i], plan.wall[(i + 1) % n]);
        let way = (b - a).normalize();
        let gate = matches!(i, 0 | 3) && a.distance(b) > 100.;
        if gate {
            let mid = a.lerp(b, 0.45);
            curtain(s, a, mid - way * 2.4, whole);
            curtain(s, mid + way * 2.4, b, whole);
            if whole {
                segment(
                    &mut s.m,
                    PATCH,
                    mid - way * 2.6,
                    mid + way * 2.6,
                    5.,
                    TALL,
                    3.6,
                );
            }
        } else {
            curtain(s, a, b, whole);
        }
    }
    for (i, &[x, z, r]) in plan.towers.iter().enumerate() {
        tower(s, i, Vec2::new(x, z), r, whole);
    }
    match phase {
        Some("palace") => {
            temple(s, Vec2::new(-34.9, 6.5), [23., 15.], 9.6);
            temple(s, Vec2::new(68., 15.), [16., 9.], 6.6);
            halls(s);
        }
        Some("church") => {
            // Half the palace was a village by now, with a church in its great hall.
            church(s);
            s.houses([-20., -10., 120., 130.], 0., 15., 3.6, |p| {
                p.y > 0. || p.x < -20.
            });
            base(s, 1.4);
        }
        _ => {
            base(s, 1.);
            let c = if phase == Some("wild") { SCRUB } else { WORN };
            if phase != Some("wild") {
                dug(s, c);
            }
            let n = s.steps(50, 24, 10);
            for i in 0..n {
                let p = Vec2::new(
                    170. * (spread(i * 3 + 1) - 0.5),
                    170. * (spread(i * 7 + 4) - 0.5),
                );
                if phase == Some("wild") {
                    let r = 1.2 + 1.8 * spread(i);
                    s.roundel(SCRUB, p.into(), &[(r, 0.), (0.8 * r, r), (0., 1.4 * r)]);
                }
            }
        }
    }
}

/// A stretch of wall: bands of stone and brick with a walk on top, or what is left of it.
fn curtain(s: &mut Site, a: Vec2, b: Vec2, whole: bool) {
    s.with_finish(Finish::Stone, |s| {
        if whole {
            let n = s.steps(5, 2, 1);
            for k in 0..n {
                let h = TALL / n as f32;
                let y = h * k as f32;
                // Brick shows as a thin band at the top of each course.
                segment(&mut s.m, BANDS[0], a, b, y, y + 0.8 * h, 3.6);
                segment(&mut s.m, BANDS[1], a, b, y + 0.8 * h, y + h, 3.62);
            }
            return;
        }
        let long = a.distance(b);
        let n = (long / [6., 12., 30.][s.steps(0, 1, 2)]).ceil().max(1.) as usize;
        for i in 0..n {
            let at = |k: usize| a.lerp(b, k as f32 / n as f32);
            let seed = i + (a.x.abs() + a.y.abs()) as usize;
            let hi = 1.4 + 2.4 * spread(seed);
            let c = if i % 2 == 0 { WORN } else { WORN_BRICK };
            segment(&mut s.m, c, at(i), at(i + 1), 0., hi, 3.6);
        }
    });
}

/// A tower of ten sides or so, hollow, with a tiled roof; or its stump.
fn tower(s: &mut Site, i: usize, p: Vec2, r: f32, whole: bool) {
    let n = s.steps(16, 12, 8);
    s.with_finish(Finish::Stone, |s| {
        let hi = if whole {
            TOWER
        } else if i == 5 {
            9.
        } else {
            2. + 4.2 * spread(i * 3 + 2)
        };
        let c = if whole { PATCH } else { WORN };
        s.bow(c, p, [r - 1.8, 3.6], [0., TAU], n, [0., hi]);
        if whole {
            for k in 0..3 {
                let y = 4.8 * (k as f32 + 1.);
                s.bow(BRICK, p, [r - 1.8, 3.7], [0., TAU], n, [y, y + 0.6]);
            }
            if s.near() {
                let out = p.normalize();
                for y in [6.4, 11.4, 16.] {
                    for a in [-0.9_f32, 0., 0.9] {
                        let out = Vec2::from_angle(a).rotate(out);
                        let line = arch(1.8, 2.6, false, s.steps(4, 2, 1));
                        let at = point(p + out * (r + 0.02), y);
                        s.relief(DARK, at, out, &line, 0.08);
                    }
                }
            }
        }
    });
    if whole {
        s.with_finish(Finish::RoofTile, |s| {
            let line = [(r + 0.6, TOWER), (0.4, TOWER + 4.6), (0., TOWER + 4.8)];
            castles::round(&mut s.m, CLAY_TILE, p, &line, n);
        });
    }
}

/// A temple on a high base with four columns before it, facing east.
fn temple(s: &mut Site, p: Vec2, [l, w]: [f32; 2], tall: f32) {
    s.placed(p, 0.5 * PI, |s| {
        s.with_finish(Finish::Stone, |s| {
            s.block(PATCH, [0., 0., l, w], 0., 3.4);
            s.climb(
                MARBLE,
                Vec3::new(0.5 * l + 4.2, 0., 0.),
                Vec3::new(0.5 * l, 3.4, 0.),
                0.8 * w,
                0.,
            );
            let deep = 0.62 * l;
            let x = -0.5 * (l - deep) + 0.3;
            let top = 3.4 + tall;
            s.room(
                MARBLE,
                [x, 0., deep, w - 1.2],
                0.9,
                [3.4, top],
                [NONE, [0.24 * w, 0.7 * tall], NONE, NONE],
            );
            for i in 0..4 {
                let z = (w - 2.) * (i as f32 / 3. - 0.5);
                let p = Vec2::new(0.5 * l - 1., z);
                let size = [0.055 * tall, tall];
                s.order_column(MARBLE, Order::Corinthian, p, 3.4, size, 1.);
            }
            s.block(MARBLE, [0., 0., l - 0.4, w - 0.4], top, top + 1.4);
            s.gable(MARBLE, [0., 0., l - 0.4, w - 0.4], top + 1.4, 0.2 * w);
        });
        s.with_finish(Finish::RoofTile, |s| {
            let top = 3.4 + tall + 1.4;
            s.tiles([0., 0., l + 0.4, w + 0.6], top, 0.2 * w);
        });
    });
}

/// The bases of the two temples, stripped of their marble.
fn base(s: &mut Site, share: f32) {
    for (p, l, w, h) in [
        (Vec2::new(-34.9, 6.5), 17., 23., 4.2),
        (Vec2::new(68., 15.), 9., 16., 2.4),
    ] {
        s.with_finish(Finish::Stone, |s| {
            s.taper(WORN, [p.x, p.y, l, w], 0., h * share, [0.72 * l, 0.8 * w]);
            for i in 0..5 {
                let q = p + Vec2::new(0.62 * l, w * (0.2 * i as f32 - 0.4));
                s.stump(MARBLE, q, 0., [0.5, 6.], 0.1 + 0.2 * spread(i + 4));
            }
        });
    }
}

/// The emperor's rooms in the north-west: a hall with a round end, a throne room, baths and
/// courts of columns.
fn halls(s: &mut Site) {
    for (x, z, l, w, h, along) in [
        (30., -34., 24., 11., 9., true),
        (52., -46., 14., 26., 8., false),
        (74., -30., 13., 30., 7.6, false),
        (57., -16., 18., 9., 6.6, true),
        (20., -58., 34., 9., 6., true),
        (84., -58., 14., 18., 6., false),
        (34., -8., 11., 22., 6.6, false),
    ] {
        s.block(PLASTER, [x, z, l, w], 0., h);
        s.with_finish(Finish::RoofTile, |s| {
            let over = [x, z, l + 1., w + 1.];
            if along {
                s.gable(CLAY_TILE, over, h, 0.2 * w);
            } else {
                s.gable_along(CLAY_TILE, over, h, 0.2 * l);
            }
        });
        if s.near() {
            let line = arch(1.3, 2.4, false, s.steps(4, 2, 1));
            let n = (w / 4.) as usize;
            for i in 0..n {
                let v = z + 4. * (i as f32 - 0.5 * (n - 1) as f32);
                let at = Vec3::new(x - 0.5 * l, 0.44 * h, v);
                s.relief(DARK, at, Vec2::NEG_X, &line, 0.05);
            }
        }
    }
    // The court of columns and its fountain.
    for i in 0..7 {
        for (x, z) in [(46., -28. + 3. * i as f32), (64., -28. + 3. * i as f32)] {
            s.smooth_column(MARBLE, Vec2::new(x, z), 0., [0.28, 4.2]);
        }
    }
    s.block(MARBLE, [55., -27., 5., 5.], 0., 0.8);
    s.block(WATER, [55., -27., 4., 4.], 0.8, 0.82);
}

const WATER: Colour = [70, 116, 132];

/// The church of the sixth century, laid in the emperor's hall.
fn church(s: &mut Site) {
    s.placed(Vec2::new(34., -30.), 0.5 * PI, |s| {
        Church {
            at: [0., 0., 28., 16.],
            nave: 7.4,
            columns: 6,
            column: [0.28, 3.6],
            eaves: [4., 8.],
            door: [1.8, 3.],
            apse: 3.2,
            walls: PLASTER,
        }
        .lay(s);
    });
}

/// The walls of the palace, as the diggers left them.
fn dug(s: &mut Site, c: Colour) {
    s.with_finish(Finish::Stone, |s| {
        for (i, line) in PLANS.gamzigrad.rooms.iter().enumerate() {
            for (k, w) in line.windows(2).enumerate() {
                if w[0].distance(w[1]) < 0.5 {
                    continue;
                }
                let hi = 0.8 + 1.1 * spread(i * 5 + k);
                segment(&mut s.m, c, w[0], w[1], 0., hi, 0.9);
            }
        }
        // Columns put up again round the court.
        for (x, z) in [(20., -14.), (20., -20.), (34., -14.), (34., -20.)] {
            s.smooth_column(MARBLE, Vec2::new(x, z), 0., [0.28, 4.2]);
        }
    });
}
