//! Le Grand-Hornu: a coal mine laid out like a palace, with an oval court of arches where steam engines
//! were made. `+x` runs from the square court at the road to the far end of the oval, `+z` south.
use super::*;

const PALE: Colour = [206, 190, 158];
const GLASS: Colour = [86, 104, 112];
/// The oval court: its middle, and half of how long and how wide it is inside its arches.
const OVAL: [f32; 4] = [32., -1.6, 72., 44.7];
/// How deep the workshops round it are.
const DEEP: f32 = 11.;
/// The square court's ends along x and z.
const COURT: [f32; 4] = [-112., -46., -51., 52.];

#[derive(Clone, Copy, PartialEq)]
enum Now {
    Works,
    Ruin,
    Museum,
}

pub(super) fn works(s: &mut Site) {
    let now = match s.phase {
        Some("works") => Now::Works,
        Some("ruin") => Now::Ruin,
        _ => Now::Museum,
    };
    oval(s, now);
    square_court(s, now);
    engine_house(s, now);
    match now {
        Now::Works => {
            for (x, z) in [(66., 30.), (78., -28.), (-20., 47.)] {
                chimney(s, Vec2::new(x, z), 31.);
            }
            wheels(s);
        }
        Now::Ruin => {
            for i in 0..s.steps(26, 18, 8) {
                let a = 2.4 * i as f32;
                let r = 0.3 + 0.62 * ((i * 7 % 11) as f32 / 11.);
                let p = Vec2::new(OVAL[0] + r * 66. * a.cos(), OVAL[1] + r * 40. * a.sin());
                tree(s, p, 4. + (i % 5) as f32, i);
            }
        }
        Now::Museum => founder(s),
    }
}

/// A point `off` metres outside the oval's arches at `t` of the way round, and the way out there.
fn round(t: f32, off: f32) -> (Vec2, Vec2) {
    let (sin, cos) = (TAU * t).sin_cos();
    let [x, z, a, b] = OVAL;
    let out = Vec2::new(cos / a, sin / b).normalize();
    (Vec2::new(x + a * cos, z + b * sin) + out * off, out)
}

/// Whether the way through the oval leaves out this piece of the ring: at both ends of its long axis.
fn gap(t: f32) -> bool {
    !(0.02..0.98).contains(&t) || (t - 0.5).abs() < 0.028
}

fn oval(s: &mut Site, now: Now) {
    let n = s.steps(52, 52, 26);
    let turf = if now == Now::Works { COBBLES } else { TURF };
    let line: Vec<_> = (0..40).map(|i| round(i as f32 / 40., -3.).0).collect();
    s.polygon(turf, &line, 0., 0.64);
    let (eaves, ridge) = (7.2, 11.4);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        if gap(t) {
            continue;
        }
        let (a, _) = round(i as f32 / n as f32, 0.5 * DEEP);
        let (b, _) = round((i + 1) as f32 / n as f32, 0.5 * DEEP);
        let (mid, out) = round(t, 0.5 * DEEP);
        let long = a.distance(b) * 1.1;
        // In the ruin whole pieces of roof have gone, and some walls have half fallen.
        let fallen = now == Now::Ruin && i % 3 != 0;
        s.placed(mid, facing(-out), |s| {
            let low = if now == Now::Ruin && i % 7 == 4 {
                3.6
            } else {
                eaves
            };
            s.with_finish(Finish::Brick, |s| {
                if fallen {
                    for side in [-1., 1.] {
                        s.block(BRICK, [0., side * (0.5 * DEEP - 0.35), long, 0.7], 0., low);
                    }
                    s.block(BRICK, [0.5 * long - 0.4, 0., 0.6, DEEP - 1.], 0., 0.8 * low);
                } else {
                    s.block(BRICK, [0., 0., long, DEEP], 0., eaves);
                }
            });
            if !fallen {
                s.ridged(SLATE, [0., 0., long, DEEP + 0.8], eaves, ridge - eaves);
            }
            bay(s, 0.86 * long, low, now);
        });
    }
    // The gable walls beside the two ways in.
    for t in [0.022, 0.978, 0.47, 0.53] {
        let (p, out) = round(t, 0.5 * DEEP);
        s.placed(p, facing(-out), |s| {
            s.with_finish(Finish::Brick, |s| {
                s.block(BRICK, [0., 0., 2.6, DEEP + 1.], 0., eaves + 2.)
            });
            s.taper(
                PALE,
                [0., 0., 3., DEEP + 1.4],
                eaves + 2.,
                eaves + 3.4,
                [3., 1.],
            );
        });
    }
}

/// One bay to the court: a tall arch, a pillar and a round window over it.
fn bay(s: &mut Site, long: f32, eaves: f32, now: Now) {
    let z = 0.5 * DEEP + 0.03;
    let dark = if now == Now::Ruin { DARK } else { GLASS };
    let high = (eaves - 2.2).min(4.9);
    s.light(
        dark,
        Vec3::new(0., 0.3, z),
        Vec2::Y,
        [0.62 * long, high],
        true,
    );
    s.light(
        dark,
        Vec3::new(0., 1.6, -z),
        Vec2::NEG_Y,
        [0.46 * long, 3.],
        true,
    );
    if s.near() && eaves > 6. {
        s.block(PALE, [0., z, long * 1.16, 0.5], eaves - 0.6, eaves);
        s.block(PALE, [0.5 * long, z, 0.7, 0.5], 0., eaves - 0.6);
    }
}

/// Four low wings round the court at the road, with a gate in three arches.
fn square_court(s: &mut Site, now: Now) {
    let [x0, x1, z0, z1] = COURT;
    s.block(
        if now == Now::Works { COBBLES } else { TURF },
        [
            0.5 * (x0 + x1),
            0.5 * (z0 + z1),
            x1 - x0 - 22.,
            z1 - z0 - 22.,
        ],
        0.,
        0.64,
    );
    let (mx, mz) = (0.5 * (x0 + x1), 0.5 * (z0 + z1));
    let (l, w) = (x1 - x0, z1 - z0);
    let wing = |plan: [f32; 4]| Range {
        walls: Walls {
            wall: BRICK,
            trim: PALE,
            roof: SLATE,
            pane: if now == Now::Ruin { DARK } else { GLASS },
        },
        plan,
        foot: 0.,
        eaves: 6.8,
        ridge: 10.6,
        top: Top::Gable,
        rows: &[[1., 4.2]],
        wide: 2.4,
        bay: 4.4,
        arched: true,
        dormers: false,
        chimneys: 2,
    };
    for side in [-1., 1.] {
        wing([mx, mz + side * (0.5 * w - 5.6), l, 11.2]).build(s);
        // The wing at the road and the one to the oval leave a way through in the middle.
        for x in [x0 + 5.6, x1 - 5.6] {
            let long = 0.5 * w - 11.2 - 8.;
            wing([x, mz + side * (8. + 0.5 * long), 11.2, long]).build(s);
        }
    }
    for (x, out) in [(x0 + 5.6, -1.), (x1 - 5.6, 1.)] {
        gateway(s, Vec2::new(x, mz), out);
    }
}

/// Three arches to walk through under a gable of stone.
fn gateway(s: &mut Site, p: Vec2, out: f32) {
    s.placed(p, facing(Vec2::X * out), |s| {
        s.with_finish(Finish::Stone, |s| {
            for x in [-7., -2.6, 2.6, 7.] {
                s.block(PALE, [x, 0., 1.8, 11.8], 0., 5.6);
            }
            s.block(BRICK, [0., 0., 16.4, 11.6], 5.5, 8.2);
            s.block(PALE, [0., 0., 16.8, 12.2], 7.8, 8.4);
        });
        s.ridged(SLATE, [0., 0., 16.8, 12.], 8.4, 1.);
        for z in [-5.8, 5.8] {
            let line = [Vec2::new(-8.4, 0.), Vec2::new(8.4, 0.), Vec2::new(0., 4.)];
            s.pierced(PALE, Vec3::new(0., 8.4, z), Vec2::X, &line, 0.6);
            s.light(
                PANE,
                Vec3::new(0., 9., z * 1.06),
                Vec2::new(0., z.signum()),
                [1.8, 1.8],
                true,
            );
        }
        s.m.collide(Vec3::new(0., 9.8, 0.), Vec3::new(8.4, 2.8, 12.));
    });
}

/// The hall where the engines were put together, across the end of the oval, and the offices.
fn engine_house(s: &mut Site, now: Now) {
    let [x, z, a, _] = OVAL;
    let at = x + a - 14.;
    if now == Now::Ruin {
        // The hall's pillars and its vaults' feet, open to the sky.
        for i in 0..6 {
            for side in [-1., 1.] {
                let h = 5. + (i % 3) as f32;
                s.block(
                    PALE,
                    [at - 12. + 6. * i as f32, z + side * 6., 1.3, 1.3],
                    0.,
                    h,
                );
            }
        }
        return;
    }
    let hall = Range {
        walls: Walls {
            wall: BRICK,
            trim: PALE,
            roof: SLATE,
            pane: GLASS,
        },
        plan: [at, z, 22., 26.],
        foot: 0.,
        eaves: 11.,
        ridge: 15.,
        top: Top::Hip,
        rows: &[[1.2, 6.]],
        wide: 2.8,
        bay: 4.8,
        arched: true,
        dormers: false,
        chimneys: 0,
    };
    hall.build(s);
    s.block(PALE, [at, z, 5., 8.], 14.4, 17.);
    s.taper(SLATE, [at, z, 5.6, 8.6], 17., 19., [0.4, 3.]);
}

fn chimney(s: &mut Site, p: Vec2, h: f32) {
    s.block(PALE, [p.x, p.y, 4., 4.], 0., 4.);
    s.with_finish(Finish::Brick, |s| {
        s.post(
            BRICK_DARK,
            p,
            &[(1.5, 4.), (0.95, h - 1.)],
            s.steps(12, 8, 5),
        );
    });
    s.post(PALE, p, &[(1.3, h - 1.), (1.3, h)], s.steps(12, 8, 5));
}

/// Parts of engines waiting in the court.
fn wheels(s: &mut Site) {
    for i in 0..5 {
        let (x, z) = (4. + 9. * i as f32, -14. + 6. * (i % 3) as f32);
        s.block(OAK, [x, z, 4., 2.4], 0., 0.9);
        let part = s.m.part(IRON);
        part.prism(
            Vec3::new(x, 2.2, z - 0.35),
            Vec3::new(x, 2.2, z + 0.35),
            1.5,
        );
        s.m.collide(Vec3::new(x, 2.2, z), Vec3::new(3., 3., 0.8));
    }
}
const IRON: Colour = [84, 88, 92];

/// The statue of Henri De Gorge, who had it all built, in the middle of the grass.
fn founder(s: &mut Site) {
    let p = Vec2::new(OVAL[0], OVAL[1]);
    s.block(PALE, [p.x, p.y, 3.4, 3.4], 0.3, 1.);
    s.block(PALE, [p.x, p.y, 2., 2.], 1., 3.6);
    s.post(
        IRON,
        p,
        &[
            (0.5, 3.6),
            (0.36, 4.6),
            (0.46, 5.3),
            (0.14, 5.55),
            (0.2, 5.8),
            (0., 6.1),
        ],
        s.steps(8, 6, 5),
    );
}
