//! Sangiran: a gully in a worn-down dome of old mud and sand, where the bones of Java's first
//! people wash out. `+x` runs east. The beds are cut in steps, the oldest at the bottom.
use super::*;

const HALF: Vec2 = Vec2::new(44., 34.);
/// From the bottom: blue-black clay, white diatom earth, hard conglomerate, yellow river sand,
/// grey tuff and the brown soil on top.
const BEDS: [(Colour, f32); 6] = [
    ([84, 88, 92], 2.6),
    ([204, 200, 186], 3.6),
    ([128, 108, 88], 4.6),
    ([198, 164, 106], 8.6),
    ([164, 156, 144], 10.2),
    ([142, 108, 76], 12.2),
];

pub(super) fn beds(s: &mut Site) {
    let now = s.phase == Some("now");
    s.block([84, 88, 92], [0., 0., 88., 68.], 0., LOW);
    // Each bed is a horseshoe round the gully, further back the higher it lies.
    let n = s.steps(28, 18, 10);
    let mut lo = 0.4;
    for (i, (c, hi)) in BEDS.into_iter().enumerate() {
        let back = 2.3 * i as f32;
        let edge = |u: f32| {
            let x = 12. - back
                + (0.9 * spread((u * 40.) as usize + i * 7) + 1.4 * (9. * u + i as f32).sin());
            let z = 11. + 0.8 * back + 1.6 * (7. * u + 1.7 * i as f32).sin();
            (x, z)
        };
        for k in 0..n {
            let (a, b) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            let mid = 0.5 * (a + b);
            // The two banks, and the head of the gully to the west.
            for side in [-1., 1.] {
                let (_, z) = edge(mid + 3. * side);
                let x = -HALF.x + 2. * HALF.x * mid;
                let deep = HALF.y - z;
                let at = [x, side * (z + 0.5 * deep), 2. * HALF.x / n as f32, deep];
                s.block(c, at, lo, hi);
            }
            let (x, _) = edge(mid);
            let z = -HALF.y + 2. * HALF.y * mid;
            let end = x - 34.;
            let at = [
                0.5 * (end - HALF.x),
                z,
                end + HALF.x,
                2. * HALF.y / n as f32,
            ];
            if z.abs() < 24. {
                s.block(c, at, lo, hi - 0.02);
                // And the far end, to the east.
                let deep = 13.5 - back;
                s.block(c, [HALF.x - 0.5 * deep, z, deep, at[3]], lo, hi - 0.02);
            }
        }
        lo = hi - 0.1;
    }
    dig(s, now);
    for i in 0..s.steps(18, 12, 6) {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let p = Vec2::new(-40. + 4.7 * i as f32, side * (29.6 + 2. * spread(i)));
        s.tree(p, 11.8, if i == 0 { 11. } else { 4. + 6. * spread(i * 3) });
    }
}

/// The dig: a stair of square pits up the bank, a shelter of bamboo or steel, and the finds.
fn dig(s: &mut Site, now: bool) {
    let (post, roof): (Colour, Colour) = if now {
        ([120, 124, 126], [196, 196, 190])
    } else {
        ([176, 150, 96], [160, 136, 92])
    };
    for i in 0..4 {
        let x = -6. + 6. * i as f32;
        let z = 5.6 + 0.6 * i as f32;
        s.block([110, 96, 80], [x, z, 5., 4.], 0.4, 1.1 + 0.3 * i as f32);
    }
    for x in [-8., 0., 8.] {
        for z in [2.6, 9.4] {
            s.block(post, [x, z, 0.22, 0.22], 0.4, 5.6);
        }
    }
    s.gable(roof, [0., 6., 19., 8.6], 5.6, 1.7);
    // The skull cap and the long bones, on a plank table.
    s.block(TIMBER, [-14., -3., 3.4, 1.4], 1.3, 1.44);
    for x in [-15.4, -12.6] {
        s.block(TIMBER, [x, -3., 0.16, 1.2], 0.4, 1.3);
    }
    let bone: Colour = [92, 70, 54];
    s.cupola(bone, Vec2::new(-14.8, -3.), 1.44, 0.2, 0.2);
    for i in 0..s.steps(4, 2, 0) {
        let z = -3.4 + 0.26 * i as f32;
        s.rod(
            bone,
            Vec3::new(-14., 1.5, z),
            Vec3::new(-13.1, 1.5, z),
            0.05,
        );
    }
    if now {
        // Handrails and a boarded walk for visitors.
        s.block(TIMBER, [12., -4., 62., 2.2], 0.6, 1.);
        for z in [-5., -3.] {
            s.beam(post, Vec3::new(-18., 2., z), Vec3::new(26., 2., z), 0.05);
            for i in 0..s.steps(16, 8, 0) {
                let x = -18. + 2.9 * i as f32;
                s.block(post, [x, z, 0.09, 0.09], 0.9, 2.);
            }
        }
    }
}
