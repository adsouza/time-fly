//! The fringing reef south of Aqaba. The model stands on the sea: `+x` runs west, out from the
//! beach, and `+z` north along it. Seen from the air the reef is a pale shelf with coral heads
//! just breaking the surface, then a sharp blue edge. The *Cedar Pride* lies beyond it, too deep
//! to see, under its buoy (`timefly_core::landmarks::wrecks`).
use super::*;

const SHALLOW: Colour = [104, 176, 170];
const PALE_SAND: Colour = [196, 206, 170];
const CORALS: [Colour; 5] = [
    [176, 112, 88],
    [196, 156, 92],
    [134, 96, 120],
    [122, 132, 88],
    [212, 140, 122],
];
/// The top of the shallows over the sea.
const TOP: f32 = 0.22;

/// How far out the reef's edge lies at `z`: it runs in and out in spurs and grooves.
fn edge(z: f32) -> f32 {
    -18. + 5. * (z * 0.09).sin() + 3. * (z * 0.31 + 1.).sin() + 1.4 * (z * 0.83).sin()
}

pub(super) fn reef(s: &mut Site) {
    let n = s.steps(72, 36, 14);
    let line = |inset: f32| -> Vec<Vec2> {
        let at = |i: usize| -54. + 108. * i as f32 / n as f32;
        let outer = (0..=n).map(|i| Vec2::new(edge(at(i)) - inset, at(i)));
        let shore = (0..=n)
            .rev()
            .map(|i| Vec2::new(-96. + 2. * (0.05 * at(i)).sin(), at(i)));
        outer.chain(shore).collect()
    };
    let (whole, sand) = (line(0.), line(13.));
    prism(s.m.part(SHALLOW), &whole, -3., TOP, true);
    prism(s.m.part(PALE_SAND), &sand, -3., TOP + 0.05, true);
    s.m.collide(Vec3::new(-59., -1.4, 0.), Vec3::new(74., 3.2, 108.));
    corals(s);
    if s.phase == Some("wreck") {
        buoys(s);
        jetty(s);
    }
}

/// Heads, plates and branching thickets, crowded at the edge and scattered behind it.
fn corals(s: &mut Site) {
    let solid = s.m.colliders.len();
    for i in 0..s.steps(460, 220, 60) {
        let (a, b, k) = (spread(i * 3 + 1), spread(i * 5 + 2), spread(i * 7 + 4));
        let z = 104. * (a - 0.5);
        let back = 34. * b * b * b.sqrt();
        let p = Vec2::new(edge(z) - 1.2 - back, z);
        let r = 0.5 + 1.3 * k;
        let c = CORALS[i % 5];
        let hi = TOP + 0.12 + 0.2 * k;
        match i % 3 {
            // A round head with a flat dead top, worn level by the lowest tides.
            0 => s.roundel(
                c,
                p.into(),
                &[(r, -0.6), (r, 0.), (0.7 * r, hi), (0., hi + 0.02)],
            ),
            1 => s.roundel(
                c,
                p.into(),
                &[(0.3 * r, -0.6), (1.2 * r, hi - 0.08), (1.1 * r, hi)],
            ),
            _ => {
                for j in 0..s.steps(5, 3, 1) {
                    let q = p + radial(j, 5) * 0.55 * r;
                    s.roundel(
                        c,
                        q.into(),
                        &[(0.3 * r, -0.6), (0.2 * r, hi), (0., hi + 0.1)],
                    );
                }
            }
        }
    }
    // Too low to bump into.
    s.m.colliders.truncate(solid);
}

fn buoys(s: &mut Site) {
    // Over the wreck, and three small ones that keep boats' anchors off the coral.
    let wreck = [76., 0.];
    s.roundel(
        [222, 92, 44],
        wreck,
        &[(0.5, -0.4), (1.05, 0.3), (0.95, 0.9), (0.2, 1.3)],
    );
    let foot = Vec3::new(76., 1.2, 0.);
    s.beam(METAL, foot, foot + Vec3::Y * 1.3, 0.05);
    s.block([222, 92, 44], [76., 0., 0.7, 0.06], 1.9, 2.4);
    for z in [-36., 2., 38.] {
        let p = [edge(z) + 9., z];
        s.roundel([236, 232, 220], p, &[(0.3, -0.3), (0.55, 0.2), (0., 0.75)]);
    }
}

/// A light jetty, so that swimmers can reach deep water without treading on the reef.
fn jetty(s: &mut Site) {
    let z = 22.;
    let end = edge(z) + 7.;
    let long = end + 97.;
    s.block([176, 152, 116], [end - 0.5 * long, z, long, 2.2], 1.2, 1.4);
    s.block([176, 152, 116], [end - 2., z, 4., 6.], 1.2, 1.42);
    let n = (long / 6.) as usize;
    for i in 0..=n {
        for side in [-0.9, 0.9] {
            let p = Vec2::new(end - 0.4 - i as f32 * 6., z + side);
            s.beam(METAL, point(p, -3.), point(p, 2.3), 0.09);
        }
    }
    for side in [-0.9, 0.9] {
        s.beam(
            METAL,
            Vec3::new(end - long, 2.3, z + side),
            Vec3::new(end - 4., 2.3, z + side),
            0.05,
        );
    }
}
