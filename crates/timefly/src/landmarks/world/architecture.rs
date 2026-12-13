//! Civic buildings and museums.
use super::*;

pub(super) fn cctv_headquarters(s: &mut Site) {
    // A folded loop in two planes. The upper elbow turns the other way from the podium.
    let a = Vec3::new(-65., 0., 47.);
    let b = Vec3::new(66., 0., -52.);
    let u = Vec3::new(-44., 234., 47.);
    let v = Vec3::new(66., 211., -30.);
    s.block(GLASS, [-3., -52., 171., 48.], 0., 28.);
    s.block(GLASS, [-65., 0., 48., 114.], 0., 28.);
    for (lo, hi) in [(a, u), (b, v)] {
        s.loft(GLASS, lo, hi, Vec2::splat(48.));
        for side in [-1., 1.] {
            for normal in [Vec3::X, Vec3::Z] {
                let span = Vec3::new(normal.z, 0., normal.x);
                let n = s.steps(14, 7, 2);
                for j in 0..n {
                    let edge = |t| lo.lerp(hi, t as f32 / n as f32) + normal * 24.15 * side;
                    let (p, q) = (edge(j), edge(j + 1));
                    s.rod(METAL, p - span * 24., q + span * 24., 0.55);
                    if s.near() {
                        s.rod(METAL, p + span * 24., q - span * 24., 0.55);
                    }
                }
            }
        }
    }
    s.block(GLASS, [12., 47., 110., 48.], 186., 234.);
    s.block(GLASS, [66., 16., 48., 110.], 166., 211.);
    s.block(METAL, [66., 47., 48., 48.], 211., 234.);
    for i in 0..s.steps(10, 5, 2) {
        let count = s.steps(10, 5, 2) as f32;
        for z in [22.8, 71.2] {
            s.rod(
                METAL,
                Vec3::new(-44. + 110. * i as f32 / count, 186., z),
                Vec3::new(-44. + 110. * (i + 1) as f32 / count, 234., z),
                0.6,
            );
        }
    }
}
pub(super) fn tjibaou_centre(s: &mut Site) {
    s.block(BRICK, [0., -6., 252., 5.], 0., 5.);
    for (x, h) in [
        (-113., 20.),
        (-90., 28.),
        (-66., 22.),
        (-43., 20.),
        (-11., 22.),
        (12., 28.),
        (37., 20.),
        (69., 22.),
        (92., 28.),
        (116., 20.),
    ] {
        let z = 11. + x * x * 0.00045;
        s.block(PALE, [x, (-6. + z) / 2., 12., 6. + z], 0., 6.);
        s.turn(DARK, [x, z], &[(7., 0.), (7., h * 0.48), (5., h * 0.66)]);
        let ribs = s.steps(26, 15, 9);
        let node = |i: usize, t: f32| {
            let a = -0.75 + 4.65 * i as f32 / ribs as f32;
            let r = 6.8 + 2. * (t * PI).sin() - t * 1.5;
            point(
                Vec2::new(x, z) + Vec2::from_angle(a) * r,
                h * t * (0.88 + 0.12 * a.sin()),
            )
        };
        for i in 0..=ribs {
            let n = s.steps(7, 4, 2);
            for j in 0..n {
                let t = j as f32 / n as f32;
                s.rod(
                    [179, 112, 64],
                    node(i, t),
                    node(i, (j + 1) as f32 / n as f32),
                    if s.full() { 0.34 } else { 0.45 },
                );
                if i < ribs && j > 0 {
                    s.rod(BRICK, node(i, t), node(i + 1, t), 0.19);
                }
            }
        }
    }
}
