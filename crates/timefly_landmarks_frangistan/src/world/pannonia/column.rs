//! Constantin Brâncuși's Endless Column of 1938 in Târgu Jiu: fifteen whole beads and two halves on one
//! steel post, in memory of the people who held the town in 1916.
use super::*;

const BRASS: Colour = [206, 160, 74];
/// The height of a bead, and half its width at the waist and at the belly.
const BEAD: f32 = 1.8;
const WAIST: f32 = 0.225;
const BELLY: f32 = 0.45;

pub(super) fn column(s: &mut Site) {
    s.polygon(GRASS, &round(30., 32), 0., 0.62);
    s.polygon(FLAGS, &round(9., 32), 0., LOW + 0.02);
    for v in SIDES {
        let p = v * 19.;
        let size = if v.x == 0. { [3., 21.] } else { [21., 3.] };
        s.block(FLAGS, [p.x, p.y, size[0], size[1]], 0., LOW + 0.02);
    }
    s.block(FLAGS, [0., 0., 4.4, 4.4], 0., 0.9);
    let first = 0.9 + 1.4;
    // The half bead at the foot stands on its belly's lower part and is wider at its ground.
    s.with_finish(Finish::PaintedSteel, |s| {
        s.taper(
            BRASS,
            [0., 0., 0.9, 0.9],
            0.9,
            first,
            [2. * WAIST, 2. * WAIST],
        );
        let half = 0.5 * BEAD;
        for i in 0..15 {
            let y = first + BEAD * i as f32;
            let [thin, fat] = [2. * WAIST, 2. * BELLY];
            s.taper(BRASS, [0., 0., thin, thin], y, y + half, [fat, fat]);
            s.taper(BRASS, [0., 0., fat, fat], y + half, y + BEAD, [thin, thin]);
        }
        let y = first + 15. * BEAD;
        s.taper(
            BRASS,
            [0., 0., 2. * WAIST, 2. * WAIST],
            y,
            y + half,
            [0.9, 0.9],
        );
    });
    for i in 0..10 {
        let a = std::f32::consts::TAU * (i as f32 + 0.5) / 10.;
        tree(s, 26. * Vec2::from_angle(a), 7. + (i % 3) as f32, i);
    }
}

fn round(r: f32, n: usize) -> Vec<Vec2> {
    let step = std::f32::consts::TAU / n as f32;
    (0..n)
        .map(|i| r * Vec2::from_angle(step * i as f32))
        .collect()
}
