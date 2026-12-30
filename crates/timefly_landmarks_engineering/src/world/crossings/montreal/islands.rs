//! The two bridges built for Expo 67: Concordia Bridge to Île Sainte-Hélène, and the bridge on to
//! Île Notre-Dame.
use super::*;

const STEEL: Colour = [170, 168, 158];

pub(super) fn concorde(s: &mut Site, ends: [f32; 2]) {
    // Three spans of 160 m between two of 103.7, haunched over the piers.
    const PIERS: [f32; 6] = [-343.7, -240., -80., 80., 240., 343.7];
    let line = Line([
        [-440., 0., ends[0]],
        [-355., 0., 12.5],
        [-240., 0., 16.],
        [0., 0., 18.],
        [240., 0., 16.],
        [355., 0., 12.5],
        [440., 0., ends[1]],
    ]);
    line.deck(s, STEEL, [28.6, 0.9], [-440., 440.]);
    for (i, w) in PIERS.windows(2).enumerate() {
        let [a, b] = [w[0], w[1]];
        let n = s.steps(12, 8, 4);
        let deep = |t: f32| {
            let near = if i == 0 {
                t
            } else if i == 4 {
                1. - t
            } else {
                (2. * t - 1.).abs()
            };
            3. + 4. * near * near
        };
        for z in SIDES {
            for j in 0..n {
                let [t, u] = [j, j + 1].map(|k| k as f32 / n as f32);
                let [p, q] =
                    [t, u].map(|t| line.at(a + (b - a) * t) + Vec3::new(0., -0.8, z * 7.6));
                s.girder(STEEL, 7.5, p, q, [p.y - deep(t), q.y - deep(u)]);
            }
        }
    }
    for x in &PIERS[1..5] {
        line.pier(s, CONCRETE, *x, [4., 21.], 7.6);
        s.block(CONCRETE, [*x, 0., 10., 32.], -5., 2.5);
    }
    for side in SIDES {
        let end = line.at(side * 343.7).y;
        let low = ends[usize::from(side > 0.)];
        let [mut a, mut b] = [
            Vec3::new(side * 343.7, end - 0.9, 0.),
            Vec3::new(side * 440., low - 0.9, 0.),
        ];
        if side < 0. {
            std::mem::swap(&mut a, &mut b);
        }
        // The walled ramp up from the island.
        s.girder(CONCRETE, 27., a, b, [-2., -2.]);
    }
}

pub(super) fn iles(s: &mut Site, ends: [f32; 2]) {
    const HALF: f32 = 143.6;
    let line = Line([
        [-HALF, 0., ends[0]],
        [-104.9, 0., 8.8],
        [0., 0., 10.],
        [104.9, 0., 8.8],
        [HALF, 0., ends[1]],
    ]);
    line.deck(s, CONCRETE, [28.7, 0.5], [-HALF, HALF]);
    let girders = line.stations(s, [-104.9, 104.9]);
    for w in girders.windows(2) {
        for z in [-11., -4., 4., 11.] {
            let [a, b] = [w[0], w[1]].map(|x| line.at(x) + Vec3::new(0., -0.5, z));
            s.girder(STEEL, 1.4, a, b, [a.y - 2.25, b.y - 2.25]);
        }
    }
    line.pier(s, CONCRETE, 0., [3.6, 27.], 2.75);
    for (side, end) in SIDES.into_iter().zip(ends) {
        let head = line.at(side * 104.9).y - 0.5;
        let mut pair = [
            Vec3::new(side * 102.9, head, 0.),
            Vec3::new(side * HALF, end - 0.5, 0.),
        ];
        pair.sort_by(|a, b| a.x.total_cmp(&b.x));
        s.girder(CONCRETE, 27., pair[0], pair[1], [-2., -2.]);
    }
}
