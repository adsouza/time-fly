//! The hammer mill at Frohnau in the Ore Mountains: three hammers on tree trunks, lifted by a water wheel. It
//! stands for all the mines and forges of those hills. `+x` is north; the stream comes from the east, `-z`.
use super::*;

const SHINGLE: Colour = [104, 96, 90];
const TIMBER: Colour = [84, 62, 48];
const IRON: Colour = [70, 72, 78];
const GLOW: Colour = [240, 132, 52];
const STONE: Colour = [172, 160, 144];

pub(super) fn forge(s: &mut Site) {
    let kept = s.phase == Some("now");
    s.placed(Vec2::new(15., 0.), 0., |s| {
        s.with_finish(Finish::Plaster, mill);
        hammers(s);
        wheel(s);
        smoke(
            s,
            [142, 138, 134],
            Vec3::new(-2., 13., -8.),
            if kept { 7. } else { 15. },
        );
    });
    if s.phase != Some("forge") {
        s.with_finish(Finish::Plaster, |s| manor(s, Vec2::new(-20., -6.)));
    }
    if kept {
        for i in 0..3 {
            tree(s, Vec2::new(-3., -14. + 13. * i as f32), 9. + i as f32, i);
        }
        s.block(SAND, [-6., 0., 5., 30.], 0., LOW);
    }
}

/// White walls under a very big roof of wooden shingles. One side is open here, to show the hammers.
fn mill(s: &mut Site) {
    s.block(STONE, [0., 0., 17., 13.], 0., LOW);
    s.block(PLASTER, [0., 6., 17., 1.], 0., 4.4);
    s.block(PLASTER, [8., 0., 1., 13.], 0., 4.4);
    for x in [-8., -3., 3.] {
        s.block(TIMBER, [x, -6., 0.5, 0.5], 0., 4.4);
    }
    for z in [-3.8, 0., 3.8] {
        s.block(TIMBER, [-8., z, 0.5, 0.5], 0., 4.4);
    }
    s.block(TIMBER, [0., 0., 17.4, 13.4], 4.4, 4.7);
    s.ridged(SHINGLE, [0., 0., 18.6, 15.6], 4.7, 9.);
    // The smaller house for the coal and the iron, built against it.
    s.block(PLASTER, [2.4, -10., 9., 7.], 0., 4.);
    s.placed(Vec2::new(2.4, -10.), 0.5 * PI, |s| {
        s.ridged(SHINGLE, [0., 0., 8., 10.4], 4., 6.);
    });
    s.block(STONE, [-2., -8., 1.8, 1.8], 3.4, 13.);
    for x in [-5., 0., 5.] {
        s.square_pane(PANE, Vec3::new(x, 1.8, 6.5), Vec2::Y, [1.1, 1.2]);
        s.block(SHINGLE, [x, 4.6, 1.4, 2.4], 7., 8.4);
        s.square_pane(PANE, Vec3::new(x, 7.3, 5.84), Vec2::Y, [0.9, 0.7]);
    }
}

/// Three iron heads of 100, 200 and 250 kilograms on long shafts, over their anvils, and the fire.
fn hammers(s: &mut Site) {
    let y = LOW + 1.1;
    s.beam(TIMBER, Vec3::new(-6., y, 3.4), Vec3::new(6.6, y, 3.4), 0.55);
    for (i, x) in [-5., -1.6, 1.8].into_iter().enumerate() {
        let size = 0.5 + 0.12 * i as f32;
        let up = [0.9, 0.2, 0.5][i];
        let head = Vec3::new(x, y + up, -1.4);
        s.beam([128, 98, 70], Vec3::new(x, y, 3.), head, 0.2);
        s.block(IRON, [x, -1.4, size, size], head.y - 0.8, head.y + 0.5);
        s.block(TIMBER, [x, -1.4, 1.3, 1.3], 0., LOW + 0.3);
        s.block(IRON, [x, -1.4, 0.6, 0.6], LOW + 0.3, y - 0.6);
        for z in [0.6, 1.6] {
            s.block(TIMBER, [x + 0.6, z, 0.3, 0.3], 0., 4.4);
        }
        for k in 0..4 {
            let v = radial(k, 4) * 0.8;
            s.block(IRON, [x + v.x, 3.4 + v.y, 0.4, 0.2], y - 0.1, y + 0.1);
        }
    }
    s.block(STONE, [6., -2.6, 2.6, 3.], 0., 1.8);
    s.post(
        GLOW,
        Vec2::new(6., -2.6),
        &[(0.9, 1.8), (0.5, 2.2), (0., 2.7)],
        6,
    );
    s.block(STONE, [6., -2.6, 2.8, 3.2], 3.2, 4.4);
    if s.near() {
        for (x, z) in [(-3.4, -3.), (3.8, -1.)] {
            s.figure([92, 76, 62], Vec2::new(x, z), LOW, 1.75);
        }
    }
}

/// The wheel hangs at the end wall, and a wooden channel brings the stream in over it.
fn wheel(s: &mut Site) {
    let x = 9.9;
    let hub = Vec3::new(x, 2.4, 3.4);
    let n = s.steps(16, 12, 8);
    let r = 2.;
    for dx in [-0.6, 0.6] {
        for i in 0..n {
            let at = |i: usize| {
                let v = radial(i % n, n) * r;
                hub + Vec3::new(dx, v.y, v.x)
            };
            s.beam(TIMBER, at(i), at(i + 1), 0.13);
            if i % 4 == 0 {
                s.beam(TIMBER, hub + Vec3::X * dx, at(i), 0.09);
            }
        }
    }
    for i in 0..n {
        let v = radial(i, n) * (r - 0.1);
        let at = hub + Vec3::new(0., v.y, v.x);
        s.beam(TIMBER, at - Vec3::X * 0.6, at + Vec3::X * 0.6, 0.14);
    }
    s.beam(TIMBER, hub - Vec3::X * 2., hub + Vec3::X * 1.1, 0.24);
    s.block(TIMBER, [x, -6.6, 1.4, 18.], 4.5, 4.7);
    for dx in [-0.65, 0.65] {
        s.block(TIMBER, [x + dx, -6.6, 0.12, 18.], 4.7, 5.2);
    }
    s.block(WATER, [x, -6.6, 1.2, 18.], 4.7, 4.96);
    for z in [-14., -9., -4.] {
        s.block(TIMBER, [x, z, 0.3, 0.3], 0., 4.5);
    }
    s.block([206, 222, 228], [x, 5.2, 1., 0.3], LOW, 3.8);
    s.block(WATER, [x, 8., 2., 9.], 0., LOW);
}

/// The hammer master's house: stone below, black and white timber above, a tall roof with two rows of
/// windows. The boards of the bed inside are famous.
fn manor(s: &mut Site, at: Vec2) {
    s.placed(at, 0.5 * PI, |s| {
        let [l, w] = [24., 12.];
        s.block(PLASTER, [0., 0., l, w], 0., 3.6);
        s.block(WHITE, [0., 0., l + 0.3, w + 0.3], 3.6, 6.8);
        s.ridged(SHINGLE, [0., 0., l + 1., w + 1.4], 6.8, 8.6);
        windows(s, [0., 0., l, w], &[[1.2, 1.5]], 7, 1.1);
        s.block([150, 94, 74], [3., 0., 1., 1.], 14., 17.);
        if !s.near() {
            return;
        }
        for side in [-1., 1.] {
            let z = side * (0.5 * w + 0.17);
            for i in 0..=14 {
                let x = 0.5 * l * (i as f32 / 7. - 1.);
                let foot = Vec3::new(x, 3.6, z);
                s.beam(TIMBER, foot, foot + Vec3::Y * 3.2, 0.11);
                if i < 14 && i % 2 == 0 {
                    let at = Vec3::new(x + l / 28., 4.7, z);
                    s.square_pane(PANE, at, Vec2::new(0., side), [0.9, 1.3]);
                } else if i < 14 {
                    let to = foot + Vec3::new(l / 14., 3.2, 0.);
                    s.beam(TIMBER, foot, to, 0.09);
                }
            }
            for y in [3.6, 4.6, 6.8] {
                let a = Vec3::new(-0.5 * l, y, z);
                s.beam(TIMBER, a, a + Vec3::X * l, 0.11);
            }
            for x in bays(l - 4., 4) {
                let q = side * 4.4;
                s.block(SHINGLE, [x, q, 1.6, 2.6], 8.2, 9.8);
                s.square_pane(
                    PANE,
                    Vec3::new(x, 8.5, q + side * 1.34),
                    Vec2::new(0., side),
                    [1., 0.8],
                );
            }
        }
        s.square_pane(OAK, Vec3::new(0., LOW, 6.02), Vec2::Y, [1.6, 2.4]);
    });
}
