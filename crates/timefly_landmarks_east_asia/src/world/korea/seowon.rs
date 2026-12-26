//! Byeongsan, a school for scholars where the river turns under a cliff like a folding screen: a
//! long pavilion with no walls, so that the lesson is the view. `+z` looks at the river, to the
//! south-south-east.
use super::*;

const FLOOR: Colour = [146, 112, 80];

pub(super) fn school(s: &mut Site) {
    s.block(TURFED, [0., 0., 84., 104.], 0., LOW);
    s.block(SAND, [0., -4., 36., 60.], 0., LOW + 0.1);
    // The hill is cut in shelves, and each building stands on its own.
    s.block(GRANITE, [0., -26., 40., 48.], 0., LOW + 1.8);
    s.block(GRANITE, [0., -40., 40., 20.], 0., LOW + 3.4);
    let lo = LOW + 1.8;
    pavilion(s, 6.);
    s.block(GRANITE, [0., -20., 19., 9.], 0., lo + 0.9);
    lecture_hall(s, lo + 0.9);
    // Rooms for the older boys on the east, and for the younger ones on the west.
    for side in [-1., 1.] {
        s.placed(Vec2::new(side * 13.4, -8.), side * 0.5 * PI, |s| {
            s.block(GRANITE, [0., 0., 11.6, 5.4], 0., lo + 0.5);
            s.hall(PLAIN, [0., 0., 10., 3.6], lo + 0.5, 4, [2.4, 1.9]);
        });
    }
    // The shrine at the back, behind three red doors.
    s.block(GRANITE, [6., -43., 10., 6.4], 0., LOW + 3.9);
    s.hall(PAINTED, [6., -43., 7.4, 4.4], LOW + 3.9, 3, [2.8, 2.4]);
    s.walled_yard([0., -14., 42., 72.], 1.9, 5.);
    s.hall(PLAIN, [0., 22., 6.4, 3.], LOW + 0.2, 3, [2.7, 1.8]);
    s.climb(
        GRANITE,
        Vec3::new(0., LOW, 1.),
        Vec3::new(0., lo, -2.4),
        3.,
        0.,
    );
    // Crape myrtles, pink for a hundred days.
    for (i, p) in [
        [-15., 27.],
        [14., 28.],
        [-10., -37.],
        [-4., -44.],
        [17., -40.],
        [25., 24.],
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::from(p);
        let y = if p.y < -30. { LOW + 3.3 } else { LOW - 0.1 };
        let h = 4. + spread(i);
        s.post([164, 132, 108], p, &[(0.22, y), (0.16, y + 0.5 * h)], 5);
        let crown = [(0.6, y + 0.4 * h), (2.1, y + 0.7 * h), (0., y + h)];
        s.post([206, 104, 134], p, &crown, s.steps(8, 6, 5));
    }
    s.pines(Vec2::new(38., 48.), 70, [8., 12.], |p| {
        (p.x.abs() > 25. || p.y < -51.).then_some(LOW)
    });
    // Sand by the river.
    s.block([206, 194, 162], [0., 44., 84., 15.], 0., LOW + 0.06);
}

/// Mandaeru, seven bays of nothing but posts, floor and roof, over the way in.
fn pavilion(s: &mut Site, z: f32) {
    let (l, w) = (20.6, 5.);
    let floor = LOW + 2.7;
    for i in 0..=7 {
        for v in [-1., 0., 1.] {
            let p = Vec2::new(l * (i as f32 / 7. - 0.5), z + 0.5 * v * w);
            // Below, the trunks are left as crooked as they grew.
            let lean = 0.18 * (spread(i * 3 + 7) - 0.5);
            let foot = point(p + Vec2::splat(lean), 0.);
            s.beam(PLAIN.post, foot, point(p, floor), 0.26);
            if v != 0. {
                s.post(
                    PLAIN.post,
                    p,
                    &[(0.2, floor), (0.18, floor + 2.5)],
                    s.steps(7, 5, 4),
                );
            }
        }
    }
    s.block(FLOOR, [0., z, l + 1.4, w + 1.4], floor - 0.25, floor);
    for v in [-1., 1.] {
        s.block(
            FLOOR,
            [0., z + 0.5 * v * (w + 1.3), l + 1.4, 0.12],
            floor + 0.4,
            floor + 0.55,
        );
    }
    for u in [-1., 1.] {
        s.block(
            FLOOR,
            [0.5 * u * (l + 1.3), z, 0.12, w + 1.4],
            floor + 0.4,
            floor + 0.55,
        );
    }
    s.block(
        PLAIN.post,
        [0., z, l + 0.4, w + 0.4],
        floor + 2.4,
        floor + 2.8,
    );
    let half = Vec2::new(0.5 * l + 1.6, 0.5 * w + 1.7);
    let p = Vec2::new(0., z);
    s.swept_roof(TILE, p, half, half.x - 2.6, [floor + 2.8, 2.3]);
    s.ridge(LIME, p, half.x - 2.6, floor + 5.1, 0.4);
}

/// The lecture hall: a room at each end, and a wooden floor between them, open to the front.
fn lecture_hall(s: &mut Site, lo: f32) {
    let z = -20.;
    for side in [-1., 1.] {
        s.block(PLAIN.wall, [side * 6.2, z, 3.8, 5.6], lo - 0.1, lo + 2.9);
        s.block(
            PLAIN.post,
            [side * 6.2, z + 2.84, 1.6, 0.1],
            lo + 0.4,
            lo + 2.3,
        );
    }
    s.block(PLAIN.wall, [0., z - 2.7, 8.8, 0.24], lo, lo + 2.9);
    s.block(FLOOR, [0., z, 8.8, 5.6], lo - 0.1, lo + 0.5);
    for i in 0..=5 {
        let x = 3.24 * i as f32 - 8.1;
        s.block(PLAIN.post, [x, z + 2.8, 0.36, 0.36], lo - 0.1, lo + 2.9);
    }
    s.block(PLAIN.post, [0., z, 16.6, 6.2], lo + 2.8, lo + 3.2);
    let p = Vec2::new(0., z);
    s.swept_roof(TILE, p, Vec2::new(10., 4.8), 6.4, [lo + 3.2, 3.]);
    s.ridge(LIME, p, 6.4, lo + 6.2, 0.5);
}
