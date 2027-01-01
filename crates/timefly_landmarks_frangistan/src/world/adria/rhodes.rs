//! The Palace of the Grand Master in Rhodes: a square castle round a court, whose gate stands between two
//! towers like horseshoes. It blew up in 1856, and what stands now was built by 1940. `+x` is east, `+z` south.
use super::*;

const WALL: Colour = [206, 184, 142];
const TRIM: Colour = [186, 164, 124];
/// The outside of the palace, as the map has it.
const LINE: [[f32; 2]; 10] = [
    [40., 14.],
    [40., -56.],
    [25., -56.],
    [25., -50.],
    [-3., -50.],
    [-3., -62.],
    [-42., -63.],
    [-44., -41.],
    [-46., 13.],
    [-4., 14.],
];
const YARD: [f32; 4] = [0., -20., 50., 30.];

pub(super) fn palace(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(FLAGS, [-2., 0., 104., 100.], 0., 0.62);
    s.placed(Vec2::new(0., 22.), 0., |s| {
        if phase == "ruin" {
            ruin(s);
            return;
        }
        let new = phase == "now";
        let line = LINE.map(Vec2::from);
        wings(s, new);
        s.with_finish(Finish::Stone, |s| {
            ringed(s, WALL, &line, [15.6, 17.4], 1.1, true);
        });
        gate(s, new);
        for (at, hi) in [
            ([33.5, 8., 13., 13.], 22.),
            ([32.6, -50., 14.8, 12.], 21.),
            ([-36., -55., 13., 15.], 25.),
            ([-39., 6., 14., 14.], 21.),
        ] {
            s.with_finish(Finish::Stone, |s| keep(s, WALL, at, [0., hi]));
            let [x, z, l, w] = at;
            for v in SIDES {
                let half = if v.x == 0. { 0.5 * w } else { 0.5 * l };
                let p = Vec2::new(x, z) + v * (half + 0.05);
                s.light(DARK, point(p, hi - 4.), v, [0.9, 2.], false);
            }
        }
        yard(s, new);
    });
}

/// Four wings round the court, with rows of windows.
fn wings(s: &mut Site, new: bool) {
    let [x, z, l, w] = YARD;
    let (e, west) = (x + 0.5 * l, x - 0.5 * l);
    let (south, north) = (z + 0.5 * w, z - 0.5 * w);
    s.with_finish(Finish::Stone, |s| {
        s.block(WALL, [0.5 * (e + 40.), -18., 40. - e, 64.], 0., 15.7);
        s.block(WALL, [0.5 * (west - 45.), -25., west + 45., 77.], 0., 15.7);
        s.block(
            WALL,
            [x, 0.5 * (south + 14.), l + 1., 14. - south],
            0.,
            15.7,
        );
        s.block(
            WALL,
            [x, 0.5 * (north - 50.), l + 1., north + 50.],
            0.,
            15.7,
        );
    });
    let rows: &[[f32; 2]] = if new {
        &[[10.2, 2.6], [4., 1.2]]
    } else {
        &[[10.6, 1.8]]
    };
    let gap = if new { 5. } else { 8. };
    let walls = [
        ([40.06, -42.], [40.06, 0.], Vec2::X),
        ([-46., 0.], [-44.3, -40.], Vec2::NEG_X),
        ([-30., 14.06], [-6., 14.06], Vec2::Y),
        ([13., 14.06], [26., 14.06], Vec2::Y),
        ([-1., -50.06], [24., -50.06], Vec2::NEG_Y),
    ];
    for (a, b, v) in walls {
        let [a, b] = [Vec2::from(a), Vec2::from(b)];
        let n = (a.distance(b) / gap) as usize;
        panes(s, [a, b], v, rows, n.max(2), 1.5);
    }
}

/// Two towers with round fronts, and a tall pointed door between them.
fn gate(s: &mut Site, new: bool) {
    let hi = 23.;
    s.with_finish(Finish::Stone, |s| {
        for x in [-1.6, 9.6] {
            let p = Vec2::new(x, 16.);
            s.block(WALL, [x, 12.6, 7.2, 7.], 0., hi);
            s.post(
                WALL,
                p,
                &[(3.8, 0.), (3.6, 6.), (3.6, hi)],
                s.steps(18, 12, 8),
            );
            s.post(
                TRIM,
                p,
                &[(3.6, hi - 1.8), (4.2, hi - 0.9), (4.2, hi)],
                s.steps(18, 12, 8),
            );
            let n = s.steps(10, 6, 0);
            for i in 0..n {
                let v = Vec2::from_angle(std::f32::consts::TAU * i as f32 / n as f32);
                let q = p + 3.8 * v;
                s.block(WALL, [q.x, q.y, 1.1, 1.1], hi - 0.05, hi + 1.3);
            }
        }
        s.block(WALL, [4., 13., 6., 6.], 0., 19.);
        for u in [-2., 0., 2.] {
            s.block(WALL, [4. + u, 15.4, 1., 0.9], 18.9, 20.3);
        }
    });
    let at = Vec3::new(4., LOW, 16.06);
    s.light(TRIM, at, Vec2::Y, [3.6, 6.4], true);
    s.light(OAK, at + 0.06 * Vec3::Z, Vec2::Y, [2.6, 5.4], true);
    if new {
        s.square_pane(PALE, Vec3::new(4., 10., 16.06), Vec2::Y, [1.8, 2.2]);
    }
}

/// The court: arches below, a wide outside stair, and round holes over the grain stores.
fn yard(s: &mut Site, new: bool) {
    let [x, z, l, w] = YARD;
    for (side, v) in [(-1., Vec2::Y), (1., Vec2::NEG_Y)] {
        for u in bays(l - 4., 9) {
            let at = Vec3::new(x + u, LOW, z + side * (0.5 * w - 0.06));
            s.light(DARK, at, v, [3.2, 5.2], false);
            s.light(PANE, at + 8.6 * Vec3::Y, v, [1.6, 2.8], false);
        }
    }
    for (side, v) in [(-1., Vec2::X), (1., Vec2::NEG_X)] {
        for u in bays(w - 4., 5) {
            let at = Vec3::new(x + side * (0.5 * l - 0.06), LOW, z + u);
            s.light(DARK, at, v, [3.2, 5.2], false);
            s.light(PANE, at + 8.6 * Vec3::Y, v, [1.6, 2.8], false);
        }
    }
    let n = s.steps(14, 7, 3);
    for i in 0..n {
        let y = LOW + 7.2 * (i + 1) as f32 / n as f32;
        let deep = 14. / n as f32;
        s.block(
            TRIM,
            [21., z - 12. + deep * i as f32, 5., deep + 0.02],
            0.,
            y,
        );
    }
    if new {
        for k in 0..6 {
            let p = Vec2::new(-16. + 5.6 * k as f32, z + 5.);
            s.post(PALE, p, &[(1., LOW), (1., LOW + 0.9)], 10);
            s.post(DARK, p, &[(0.8, LOW + 0.88), (0.01, LOW + 0.92)], 10);
        }
    }
}

/// After the explosion of 1856: the ground floor, some of the towers, and fallen stone.
fn ruin(s: &mut Site) {
    let line = LINE.map(Vec2::from);
    let high = [7., 4., 5.5, 3., 6., 8., 5., 9., 6., 8.];
    s.with_finish(Finish::Stone, |s| {
        for i in 0..line.len() {
            let [a, b] = [line[i], line[(i + 1) % line.len()]];
            let n = ((a.distance(b) / 9.) as usize).max(1);
            for k in 0..n {
                let [p, q] = [k, k + 1].map(|j| a.lerp(b, j as f32 / n as f32));
                let y = high[(i + 3 * k) % high.len()] + 0.7 * (k % 3) as f32;
                s.strip(WALL, [p, q], [0., y], 1.6);
            }
        }
        for x in [-1.6, 9.6] {
            s.post(
                WALL,
                Vec2::new(x, 16.),
                &[(3.8, 0.), (3.6, 6.), (3.6, 13. + 0.3 * x)],
                12,
            );
        }
        s.block(WALL, [4., 13., 5., 5.], 0., 9.);
        let [x, z, l, w] = YARD;
        for (i, u) in bays(l, 8).enumerate() {
            s.block(
                WALL,
                [x + u, z - 0.5 * w, l / 8., 1.4],
                0.,
                [6.5, 6.5, 3., 5.][i % 4],
            );
            s.block(
                WALL,
                [x + u, z + 0.5 * w, l / 8., 1.4],
                0.,
                [5., 6.5, 6.5, 2.][i % 4],
            );
        }
        s.block(WALL, [-36., -55., 12., 14.], 0., 12.);
    });
    s.light(DARK, Vec3::new(4., LOW, 15.56), Vec2::Y, [2.6, 5.4], true);
    s.strewn(TRIM, [-2., -20., 70., 56.], 0.5, 60, 1.6);
    for i in 0..6 {
        let p = [
            (12., -14.),
            (-20., -30.),
            (30., -30.),
            (-34., -8.),
            (6., -44.),
            (-10., 4.),
        ][i];
        s.boulder(SCRUB, Vec2::from(p), 0.5, 1.8);
    }
}
