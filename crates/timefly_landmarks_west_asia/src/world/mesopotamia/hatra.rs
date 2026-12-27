//! Hatra, the walled city of the sun god: vaults of dressed stone at the end of a great court.
//! `+x` is a little south of east, the way the vaults face.
use super::*;

const L: f32 = 442.;
const W: f32 = 325.;
/// The front of the great vaults, and the line it is centred on.
const FRONT: f32 = -151.;
const AXIS: f32 = 17.;

pub(super) fn sanctuary(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        court(s);
        vaults(s);
        sun(s);
        shrines(s);
        if s.phase == Some("ruin") {
            let n = s.steps(110, 50, 16);
            s.strewn(HONEY_WORN, [-130., AXIS, 60., 130.], 0., n, 2.6);
        }
    });
}

fn walled(s: &mut Site, at: [f32; 4], lo: f32, hi: f32) {
    match s.phase {
        Some("temples") => s.block(HONEY, at, lo, hi),
        Some("ruin") => s.broken(HONEY_WORN, at, lo, 0.42 * (hi - lo)),
        _ => s.broken(HONEY_WORN, at, lo, 0.62 * (hi - lo)),
    }
}

/// The wall round the court, and the inner one that cuts off the vaults.
fn court(s: &mut Site) {
    let h = 9.;
    let (x, z) = (0.5 * L - 1.5, 0.5 * W - 1.5);
    for side in [-1., 1.] {
        walled(s, [0., side * z, L, 3.], 0., h);
        for k in [-1., 1.] {
            let long = z - 7.;
            walled(s, [side * x, k * 0.5 * (z + 4.), 3., long], 0., h);
        }
        // The great gate on the east has two towers.
        s.block(HONEY_WORN, [x, side * 8.4, 9., 7.], 0., 11.);
        for k in [-1., 1.] {
            let mid = AXIS + k * 78.;
            let end = k * z;
            walled(s, [-80., 0.5 * (mid + end), 2.6, (end - mid).abs()], 0., h);
        }
        walled(s, [-80., AXIS + side * 46., 2.6, 50.], 0., h);
    }
    if s.near() {
        // Rooms along the inside of the wall.
        for side in [-1., 1.] {
            for i in 0..18 {
                let at = -190. + 22. * i as f32;
                walled(s, [at, side * (z - 8.), 1.2, 13.], 0., 6.);
            }
            walled(s, [0., side * (z - 14.6), 400., 1.2], 0., 5.);
        }
    }
    // Two gateways in the inner wall.
    for z in [AXIS - 18., AXIS + 18.] {
        s.door_frame(HONEY_WORN, Vec2::new(-80., z), true, 0., [4., 7.]);
    }
}

/// `[across from the axis, width, crown]` of each vault in the front, in order.
const VAULTS: [[f32; 3]; 8] = [
    [-45., 7., 9.],
    [-34.6, 7., 9.],
    [-21.4, 13.6, 20.],
    [-8., 7., 9.],
    [8., 7., 9.],
    [21.4, 13.6, 20.],
    [34.6, 7., 9.],
    [45., 7., 9.],
];

fn vaults(s: &mut Site) {
    let whole = s.phase == Some("temples");
    let c = if whole { HONEY } else { HONEY_WORN };
    let h = 23.;
    s.block(c, [FRONT - 16., AXIS, 40., 104.], 0., 1.);
    let phase = s.phase;
    let lost = |i: usize| s_lost(phase, i);
    let mut from = -51.;
    for (i, [u, wide, crown]) in VAULTS.into_iter().enumerate() {
        let deep = if wide > 10. { 32. } else { 14. };
        // The pier before this vault, and the wall that runs back from it.
        let to = u - 0.5 * wide;
        let up = if lost(i) || i > 0 && lost(i - 1) {
            9.
        } else {
            h
        };
        pier(s, c, [from, to], up);
        from = u + 0.5 * wide;
        // The front's arch.
        let line = {
            let mut line = vec![
                Vec2::new(-0.5 * wide, crown - 0.5 * wide),
                Vec2::new(-0.5 * wide, h),
                Vec2::new(0.5 * wide, h),
                Vec2::new(0.5 * wide, crown - 0.5 * wide),
            ];
            let n = s.steps(12, 8, 4);
            let r = 0.5 * wide - 0.02;
            line.extend((0..=n).map(|k| {
                Vec2::from_angle(PI * k as f32 / n as f32) * r + Vec2::Y * (crown - 0.5 * wide)
            }));
            line
        };
        if !lost(i) {
            let at = Vec3::new(FRONT - 1.4, 0., AXIS + u);
            s.pierced(c, at, Vec2::Y, &line, 2.8);
            let mid = Vec3::new(FRONT - 1.4, 0.5 * (crown + h), AXIS + u);
            s.m.collide(mid, Vec3::new(2.8, h - crown, wide));
        }
        // The hall behind: walls, back and barrel roof.
        let back = FRONT - deep;
        walled(
            s,
            [back, AXIS + u, 2., wide + 4.],
            1.,
            if wide > 10. { h } else { 12. },
        );
        if whole || s.phase == Some("restored") && wide > 10. && i == 2 {
            barrel(
                s,
                c,
                [back, FRONT - 2.8],
                AXIS + u,
                crown - 0.5 * wide,
                0.5 * wide,
            );
        }
    }
    pier(s, c, [from, 51.], if lost(7) { 9. } else { h });
    if whole {
        // Low rooms over the small vaults, then the roof's edge.
        s.block(c, [FRONT - 1.2, AXIS, 3., 102.], h, h + 1.6);
        s.block(ROOF, [FRONT - 9., AXIS, 13., 102.], h - 0.5, h);
    }
    if s.near() {
        for i in 0..14 {
            // Half columns up the piers, and faces set in the stone.
            let u = 7.6 * (i as f32 - 6.5);
            let near = VAULTS.iter().any(|[v, w, _]| (u - v).abs() < 0.5 * w + 0.6);
            if near {
                continue;
            }
            let p = Vec2::new(FRONT + 0.3, AXIS + u);
            s.order_column(c, Order::Corinthian, p, 1., [0.7, 15.], 1.);
        }
    }
}

/// Vaults whose front had fallen.
fn s_lost(phase: Option<&str>, i: usize) -> bool {
    match phase {
        Some("ruin") => matches!(i, 0 | 1 | 5 | 7),
        Some("restored") => i == 0,
        _ => false,
    }
}

fn pier(s: &mut Site, c: Colour, [a, b]: [f32; 2], h: f32) {
    let (mid, wide) = (AXIS + 0.5 * (a + b), b - a);
    s.block(c, [FRONT - 1.4, mid, 2.8, wide], 1., h);
    let deep = if (0.5 * (a + b)).abs() > 38. {
        12.
    } else {
        30.
    };
    walled(
        s,
        [FRONT - 2.8 - 0.5 * deep, mid, deep, wide.min(3.)],
        1.,
        13.,
    );
}

/// A round vault from `x0` to `x1` over the line `z`.
fn barrel(s: &mut Site, c: Colour, [x0, x1]: [f32; 2], z: f32, spring: f32, r: f32) {
    let n = s.steps(12, 8, 4);
    let ring = |r: f32| (0..=n).map(move |i| Vec2::from_angle(PI * i as f32 / n as f32) * r);
    let mut line: Vec<_> = ring(r + 1.2).collect();
    line.extend(ring(r).collect::<Vec<_>>().into_iter().rev());
    let at = Vec3::new(0.5 * (x0 + x1), spring, z);
    s.pierced(c, at, Vec2::Y, &line, x1 - x0);
    for side in [-1., 1.] {
        s.block(c, [at.x, z + side * (r + 0.6), x1 - x0, 1.2], 1., spring);
    }
    for i in 0..n {
        let a = Vec2::from_angle(PI * (i as f32 + 0.5) / n as f32) * (r + 0.6);
        let half = PI * (r + 1.2) / n as f32;
        s.m.collide(at + Vec3::new(0., a.y, a.x), Vec3::new(x1 - x0, half, half));
    }
}

/// The square house of the sun behind the vaults, a passage all round it.
fn sun(s: &mut Site) {
    let x = FRONT - 50.;
    let none = [0., 0.];
    let whole = s.phase == Some("temples");
    let c = if whole { HONEY } else { HONEY_WORN };
    let h = if s.phase == Some("ruin") { 8. } else { 13. };
    s.room(
        c,
        [x, AXIS, 31., 30.],
        2.,
        [0., h],
        [none, [3.6, 6.], none, none],
    );
    s.room(
        c,
        [x, AXIS, 19., 18.],
        2.4,
        [0., h],
        [none, [3.2, 6.], none, none],
    );
    if whole {
        s.block(ROOF, [x, AXIS, 31., 30.], h, h + 0.8);
        s.block(c, [x, AXIS, 19., 18.], h, h + 3.);
        s.teeth(c, [x, AXIS, 19., 18.], h + 3., 2.4);
        s.teeth(c, [x, AXIS, 31., 30.], h + 0.8, 2.4);
    }
}

/// The smaller temples out in the court.
fn shrines(s: &mut Site) {
    let whole = s.phase == Some("temples");
    let c = if whole { HONEY } else { HONEY_WORN };
    // Maran's, a Greek temple inside two rings of columns, looking at the vaults.
    s.placed(Vec2::new(-46., -26.), 0., |s| {
        s.block(c, [0., 0., 30., 20.], 0., 0.66);
        s.block(c, [0., 0., 27., 17.], 0.66, 2.4);
        let mut ring = Vec::new();
        for i in 0..8 {
            for z in [-7.6, 7.6] {
                ring.push(Vec2::new(3.55 * (i as f32 - 3.5), z));
            }
        }
        for i in 1..5 {
            for x in [-12.4, 12.4] {
                ring.push(Vec2::new(x, 3.04 * (i as f32 - 2.5)));
            }
        }
        for (i, p) in ring.into_iter().enumerate() {
            let share = match s.phase {
                Some("ruin") if spread(i) > 0.3 => 0.3,
                Some("restored") if spread(i) > 0.8 => 0.3,
                _ => 1.,
            };
            s.order_column(c, Order::Ionic, p, 2.4, [0.55, 8.], share);
        }
        let none = [0., 0.];
        let h = if whole { 10.4 } else { 6.4 };
        s.room(
            c,
            [0., 0., 17., 9.6],
            1.,
            [2.4, h],
            [[2.4, 3.6], none, none, none],
        );
        if s.phase != Some("ruin") {
            for side in [-1., 1.] {
                s.block(c, [0., side * 7.6, 26., 1.3], 10.4, 11.8);
                if whole {
                    s.block(c, [side * 12.4, 0., 1.3, 14.], 10.4, 11.8);
                }
            }
        }
        if whole {
            s.gable(CLAY_TILE, [0., 0., 27., 17.], 11.8, 3.2);
        }
    });
    // Smaller vaulted houses of other gods.
    for (x, z, l, w, h) in [
        (-119., -58., 14., 30., 11.),
        (-121., 78., 14., 22., 10.),
        (-50., -92., 12., 24., 9.),
        (-104., 104., 10., 22., 8.),
    ] {
        let none = [0., 0.];
        s.room(
            c,
            [x, z, l, w],
            1.4,
            [0., if whole { h } else { 0.7 * h }],
            [none, [0.4 * w, 0.6 * h], none, none],
        );
        if whole {
            s.block(ROOF, [x, z, l, w], h, h + 0.7);
        }
    }
    // An altar before the vaults.
    s.block(c, [-112., AXIS, 7., 7.], 0., 1.6);
}
