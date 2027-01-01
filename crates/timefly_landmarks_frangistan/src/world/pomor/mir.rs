//! Mir Castle in Belarus: a square of brick with a tower at each corner and a fifth for the gate, no two the
//! same, with white patterns pressed into the red. `+x` is towards the village, `+z` south.
use super::*;

const PLASTER: Colour = [232, 224, 206];

/// A tower: its middle, half its foot, how high its square part and its eight-sided part go.
const TOWERS: [(f32, f32, f32, f32, f32); 5] = [
    (35., -43., 6., 12., 25.),
    (35., 18., 6., 12.6, 24.),
    (-36., 20., 6., 11.4, 25.),
    (-34., -41., 6., 12., 24.6),
    (-37., -10., 5.6, 15., 24.),
];

pub(super) fn castle(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(GRASS, [0., -12., 104., 96.], 0., 0.62);
    let ruin = phase == "ruin";
    s.block(
        if ruin { GRASS } else { FLAGS },
        [0., -12., 58., 62.],
        0.,
        LOW + 0.02,
    );
    // Walls three metres thick between the towers.
    let c = Vec2::new(0., -11.5);
    for v in SIDES {
        let (half, long) = if v.x != 0. { (32., 66.) } else { (33., 64.) };
        let p = c + half * v;
        let size = if v.x != 0. { [3., long] } else { [long, 3.] };
        let whole = !ruin || v == Vec2::X;
        if whole {
            s.block(BRICK, [p.x, p.y, size[0], size[1]], 0., 12.);
            s.gabled(TILES, [p.x, p.y, size[0] + 0.8, size[1]], [11.9, 13.8]);
        } else {
            s.broken(BRICK, [p.x, p.y, size[0], size[1]], 0., 10.);
        }
        for (i, t) in bays(long - 12., 6).enumerate() {
            let q = p + 1.52 * v + t * v.perp();
            s.light(PLASTER, point(q, 3.4), v, [3.4, 4.6], false);
            if i % 2 == 0 {
                s.square_pane(DARK, point(q + 0.08 * v, 5.4), v, [0.7, 1.]);
            }
        }
    }
    for (i, t) in TOWERS.into_iter().enumerate() {
        tower(s, t, i, ruin);
    }
    if phase == "walls" {
        for i in 0..5 {
            s.placed(
                Vec2::new(-14. + 8. * i as f32, -30. + 9. * (i % 3) as f32),
                0.4 * i as f32,
                |s| {
                    s.block(LOG, [0., 0., 7., 5.], 0., 3.2);
                    s.gabled(SHAKES, [0., 0., 8., 6.2], [3.1, 6.]);
                },
            );
        }
        return;
    }
    // The palace of three floors along the north and the east.
    for [x, z, l, w] in [[1., -34., 58., 17.], [22., -6., 17., 40.]] {
        let v = if l > w { Vec2::Y } else { Vec2::NEG_X };
        if ruin {
            s.rooms_broken(BRICK, [x, z, l, w], 1.2, 11.);
            continue;
        }
        s.block(PLASTER, [x, z, l, w], 0., 14.);
        s.gabled(TILES, [x, z, l + 1., w + 1.], [13.9, 22.]);
        let half = if l > w { 0.5 * w } else { 0.5 * l };
        for t in bays(l.max(w), 9) {
            for y in [1.8, 6.2, 10.4] {
                let p = Vec2::new(x, z) + half * v + t * v.perp();
                s.square_pane(STONE, point(p, y - 0.25), v, [1.9, 2.9]);
                s.square_pane(PANE, point(p + 0.05 * v, y), v, [1.3, 2.3]);
            }
        }
    }
    if ruin {
        s.strewn(BRICK, [0., -10., 40., 40.], 0.6, 40, 1.2);
        for i in 0..5 {
            tree(
                s,
                Vec2::new(-20. + 9. * i as f32, -4. + 8. * (i % 2) as f32),
                6.,
                i,
            );
        }
        return;
    }
    // The pond, and the chapel's trees.
    for (i, p) in [
        (-46., 32.),
        (46., 30.),
        (46., -14.),
        (-47., -52.),
        (4., 32.),
        (22., 32.),
    ]
    .into_iter()
    .enumerate()
    {
        tree(s, Vec2::from(p), 8. + (i % 3) as f32, i);
    }
}

fn tower(s: &mut Site, (x, z, half, square, top): (f32, f32, f32, f32, f32), i: usize, ruin: bool) {
    let p = Vec2::new(x, z);
    s.block(BRICK, [x, z, 2. * half, 2. * half], 0., square);
    let r = 1.06 * half;
    s.post(BRICK, p, &[(r, square - 0.1), (r, top), (0., top)], 8);
    // Bands of white shapes: arches, slits and squares, a different set on each.
    for v in SIDES {
        for (row, y) in [2.4, 6., 9.].into_iter().enumerate() {
            let n = 2 + (i + row) % 3;
            for t in bays(1.8 * half, n) {
                let at = point(p + half * v + t * v.perp(), y);
                let size = [1.1 * half / n as f32, 2.2];
                if (i + row).is_multiple_of(2) {
                    s.light(PLASTER, at, v, size, false);
                } else {
                    s.square_pane(PLASTER, at, v, [size[0], 1.7]);
                }
            }
        }
    }
    for k in 0..8 {
        let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (k as f32 + 0.5));
        let at = p + 0.925 * r * v;
        for (row, y) in [0.06, 0.4, 0.7].into_iter().enumerate() {
            let y = square + y * (top - square) + 0.4;
            s.light(
                PLASTER,
                point(at, y),
                v,
                [0.44 * half, 2.6],
                (i + row) % 2 == 1,
            );
            if (row + k) % 2 == 0 {
                s.light(
                    DARK,
                    point(at + 0.05 * v, y + 0.4),
                    v,
                    [0.16 * half, 1.5],
                    false,
                );
            }
        }
    }
    s.post(
        PLASTER,
        p,
        &[(1.03 * r, top - 0.9), (1.05 * r, top - 0.5), (r, top - 0.4)],
        8,
    );
    if ruin {
        s.post(
            BRICK,
            p,
            &[(0.7 * r, top), (0.4 * r, top + 1.2), (0., top + 1.2)],
            8,
        );
        return;
    }
    let high = [9., 7.6, 8.2, 9.4, 11.][i];
    s.post(
        TILES,
        p,
        &[
            (1.12 * r, top - 0.1),
            (0.86 * r, top + 0.4 * high),
            (0.1, top + high),
        ],
        8,
    );
    s.beam(
        LEAD,
        point(p, top + high - 0.2),
        point(p, top + high + 1.8),
        0.16,
    );
    if i == 4 {
        // The gate, and the wooden bridge up to it.
        s.light(
            PLASTER,
            Vec3::new(x - half, LOW, z),
            Vec2::NEG_X,
            [4.8, 5.4],
            false,
        );
        s.light(
            DARK,
            Vec3::new(x - half - 0.06, LOW, z),
            Vec2::NEG_X,
            [3.6, 4.6],
            false,
        );
    }
}
