//! The helicopter that hangs in the great hall: a two-seater of 1945 with a bubble for a cabin and
//! a tail of bare tubes, which looks a good deal like a dragonfly.
use super::*;

const GREEN: Colour = [116, 150, 92];
const TUBES: Colour = [126, 132, 128];
const ENGINE: Colour = [66, 68, 70];
const BLADES: Colour = [168, 140, 92];

/// The machine with its rotor's hub at `hub`, its nose toward the street.
pub(super) fn draw(s: &mut Site, hub: Vec3) {
    let st = Stand::new(hub - Vec3::Y * 2.7, PI / 2., 1.);
    let n = s.steps(14, 8, 0);
    if n == 0 {
        return;
    }
    let tint = [150, 176, 178];
    s.with_finish(Finish::Glass, |s| {
        let b = s.m.part(tint);
        let bubble: Vec<_> = (0..=n / 2)
            .map(|k| {
                let a = PI * k as f32 / (n / 2) as f32;
                (
                    v(1.35 - 0.78 * a.cos(), 1.05, 0.),
                    0.78 * a.sin().max(0.02),
                    0.74 * a.sin().max(0.02),
                )
            })
            .collect();
        tube(b, &st, &bubble, n);
    });
    let b = s.m.part(GREEN);
    // The floor of the cabin, the seat's back and the tanks like two saddlebags.
    let floor = [
        (v(0.4, 0.42, 0.), 0.2, 0.5),
        (v(1.1, 0.34, 0.), 0.14, 0.56),
        (v(1.85, 0.5, 0.), 0.05, 0.2),
    ];
    tube(b, &st, &floor, n);
    for z in [-0.62, 0.62] {
        let tank = [
            (v(-0.5, 1.85, z), 0.04, 0.04),
            (v(-0.4, 1.85, z), 0.26, 0.26),
            (v(0.4, 1.85, z), 0.26, 0.26),
            (v(0.5, 1.85, z), 0.04, 0.04),
        ];
        tube(b, &st, &tank, n);
    }
    let engine = s.m.part(ENGINE);
    let block = [
        (v(-0.1, 0.5, 0.), 0.3, 0.34),
        (v(-0.1, 1.2, 0.), 0.36, 0.4),
        (v(-0.1, 1.6, 0.), 0.2, 0.2),
        (v(-0.02, 2.7, 0.), 0.06, 0.06),
    ];
    tube(engine, &st, &block, n.min(8));
    // The tail: three long tubes that meet, with hoops and braces between them.
    let t = s.m.part(TUBES);
    let corner = |k: usize, i: usize| {
        let f = i as f32 / 7.;
        let (y, z) = [(1.5, 0.34), (1.5, -0.34), (0.75, 0.)][k];
        v(-0.4 - 5.9 * f, y + (1.75 - y) * f, z * (1. - 0.85 * f))
    };
    let mut rod = |a: Vec3, b: Vec3, r: f32| limb(t, &st, &[a, b], &[r, r], 4);
    for k in 0..3 {
        rod(corner(k, 0), corner(k, 7), 0.035);
        for i in 0..7 {
            rod(corner(k, i), corner((k + 1) % 3, i), 0.018);
            rod(corner(k, i), corner((k + 1) % 3, i + 1), 0.018);
        }
    }
    // The skids.
    for z in [-0.95, 0.95] {
        rod(v(-1.1, 0., z), v(1.7, 0., z), 0.04);
        rod(v(1.7, 0., z), v(1.95, 0.16, z), 0.04);
        for x in [-0.5, 1.1] {
            rod(v(x, 0., z), v(x * 0.7, 0.55, z * 0.4), 0.035);
        }
    }
    let tail = v(-6.3, 1.75, 0.16);
    rod(tail - v(0.5, 0.65, 0.), tail + v(0.5, 0.65, 0.), 0.05);
    rod(v(-6.3, 1.5, 0.), v(-6.9, 0.9, 0.), 0.03);
    // The rotor across the machine, with the bar that steadies it, and the wires it hangs by.
    let wood = s.m.part(BLADES);
    let turn = Vec2::from_angle(0.5);
    let out = v(turn.x, 0., turn.y);
    let over = v(-out.z, 0., out.x);
    for sign in [-1., 1.] {
        let (p, q) = (out * 0.3 * sign, out * 4.9 * sign);
        let quad = [
            p - over * 0.17,
            q - over * 0.17,
            q + over * 0.17,
            p + over * 0.17,
        ];
        for (dy, up) in [(2.74, Vec3::Y), (2.7, Vec3::NEG_Y)] {
            let at = quad.map(|p| st.put(p + Vec3::Y * dy));
            face(wood, &at, up);
        }
    }
    s.beam(
        TUBES,
        st.put(v(0., 2.55, 0.) - over * 1.2),
        st.put(v(0., 2.55, 0.) + over * 1.2),
        0.03,
    );
    for x in [-3., 1.] {
        let p = st.put(v(x, 1.7, 0.));
        s.beam(TUBES, p, p.with_y(36.9), 0.012);
    }
    s.m.collide(st.put(v(0.4, 1.3, 0.)), v(1.9, 2.8, 3.6));
    s.m.collide(st.put(v(-4., 1.4, 0.)), v(0.7, 1.2, 5.2));
}
