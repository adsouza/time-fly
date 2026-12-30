//! Things made to be used, which the museum has shown as art since its Machine Art of 1934.
use super::*;

const STEEL: Colour = [158, 164, 168];
const BEECH: Colour = [120, 72, 44];
const BALLS: usize = 12;
const CANE: Colour = [196, 166, 112];

/// A white block to stand something on. Returns the middle of its top.
fn block(s: &mut Site, at: Vec3, [wide, high]: [f32; 2]) -> Vec3 {
    let half = v(wide / 2., 0., wide / 2.);
    let top = at + Vec3::Y * high;
    solid_box(&mut s.m, LINING, at - half, top + half);
    s.m.collide(top + Vec3::Y * 0.5, v(wide * 0.7, 1., wide * 0.7));
    top
}

/// A ball bearing of steel, set on edge.
pub(super) fn bearing(s: &mut Site, at: Vec3) {
    let c = block(s, at, [0.9, 1.1]) + Vec3::Y * 0.42;
    let n = s.steps(28, 14, 0);
    let rim = |a: f32, r: f32, z: f32| c + v(r * a.cos(), r * a.sin(), z);
    let b = s.m.part(STEEL);
    for [r0, r1] in [[0.32, 0.42], [0.14, 0.22]] {
        for k in 0..n {
            let [p, q] = [k, k + 1].map(|k| TAU * k as f32 / n as f32);
            let mid = (p + q) / 2.;
            let out = v(mid.cos(), mid.sin(), 0.);
            for (r, way) in [(r1, out), (r0, -out)] {
                let quad = [
                    rim(p, r, -0.1),
                    rim(q, r, -0.1),
                    rim(q, r, 0.1),
                    rim(p, r, 0.1),
                ];
                face(b, &quad, way);
            }
            for z in [-0.1, 0.1] {
                let quad = [rim(p, r0, z), rim(q, r0, z), rim(q, r1, z), rim(p, r1, z)];
                face(b, &quad, Vec3::Z * z);
            }
        }
    }
    let st = Stand::new(Vec3::ZERO, 0., 1.);
    let sides = s.steps(8, 5, 0);
    let b = s.m.part(ALUMINIUM);
    for k in 0..BALLS {
        let p = rim(TAU * k as f32 / BALLS as f32, 0.27, 0.);
        let ball = [-1_f32, -0.6, 0., 0.6, 1.].map(|z| {
            let r = 0.055 * (1. - z * z).sqrt().max(0.05);
            (p + Vec3::Z * 0.055 * z, r, r)
        });
        tube(b, &st, &ball, sides);
    }
}

/// A chair of bent beech with a seat of cane, of the kind made since 1859.
pub(super) fn chair(s: &mut Site, at: Vec3) {
    let top = block(s, at, [1.3, 0.4]);
    let st = Stand::new(top, 0.7, 1.1);
    let n = s.steps(6, 4, 0);
    let seat: Vec<Vec3> = (0..12)
        .map(|k| {
            st.put(
                v(0., 0.46, 0.)
                    + 0.21
                        * v(
                            (TAU * k as f32 / 12.).cos(),
                            0.,
                            (TAU * k as f32 / 12.).sin(),
                        ),
            )
        })
        .collect();
    face(s.m.part(CANE), &seat, Vec3::Y);
    let under: Vec<Vec3> = seat.iter().map(|p| p - Vec3::Y * 0.02).collect();
    face(s.m.part(CANE), &under, Vec3::NEG_Y);
    let b = s.m.part(BEECH);
    let ring = |r: f32, y: f32| -> Vec<Vec3> {
        (0..=12)
            .map(|k| {
                v(
                    r * (TAU * k as f32 / 12.).cos(),
                    y,
                    r * (TAU * k as f32 / 12.).sin(),
                )
            })
            .collect()
    };
    limb(b, &st, &ring(0.215, 0.45), &[0.02; 13], n);
    limb(b, &st, &ring(0.15, 0.2), &[0.01; 13], n);
    for z in [-0.14, 0.14] {
        let leg = [
            v(0.15, 0.45, z),
            v(0.17, 0.25, z * 1.1),
            v(0.22, 0., z * 1.25),
        ];
        limb(b, &st, &leg, &[0.017, 0.015, 0.012], n);
    }
    // One long rod makes the back legs and the back, and a second one the loop inside it.
    for (wide, high, foot) in [(0.17, 0.9, 0.), (0.1, 0.8, 0.46)] {
        let half: Vec<Vec3> = [
            (1., foot),
            (0.98, 0.46),
            (1., 0.66),
            (0.86, 0.9),
            (0.45, 1.),
        ]
        .iter()
        .map(|&(w, t)| {
            let y = if t < 0.5 {
                t
            } else {
                0.46 + (high - 0.46) * (t - 0.46) / 0.54
            };
            v(-0.19 - 0.12 * (y - 0.46_f32).abs(), y, w * wide)
        })
        .collect();
        let mut rod = half.clone();
        rod.extend(half.iter().rev().map(|p| p.with_z(-p.z)));
        limb(b, &st, &rod, &vec![0.016; rod.len()], n);
    }
}

/// A propeller of three blades, stood on end.
pub(super) fn propeller(s: &mut Site, at: Vec3) {
    let c = block(s, at, [1.1, 0.7]) + Vec3::Y * 1.05;
    let st = Stand::new(c, 0.5, 1.);
    let n = s.steps(8, 5, 0);
    let b = s.m.part(ALUMINIUM);
    let hub = [
        (v(-0.16, 0., 0.), 0.05, 0.05),
        (v(-0.1, 0., 0.), 0.14, 0.14),
        (v(0.08, 0., 0.), 0.14, 0.14),
        (v(0.24, 0., 0.), 0.02, 0.02),
    ];
    tube(b, &st, &hub, n);
    for k in 0..3 {
        let a = TAU * k as f32 / 3. + PI / 2.;
        let out = v(0., a.sin(), a.cos());
        let blade = [
            (0.1, 0.05),
            (0.35, 0.13),
            (0.7, 0.16),
            (0.98, 0.09),
            (1.08, 0.02),
        ]
        .map(|(r, w)| (out * r, 0.035, w));
        tube(b, &st, &blade, n);
    }
    let stem = [c - Vec3::Y * 1.05, c - Vec3::Y * 0.1];
    s.rod(STEELWORK, stem[0], stem[1], 0.03);
}
