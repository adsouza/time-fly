//! Holašovice, a village green with 23 farms round it. Every farm turns two gables and a gate to the pond,
//! and in the 19th century the masons were allowed to do what they liked with them. `+x` is east.
use super::*;

/// Where each farm meets the green on the east side and the west side: its middle and its width.
const EAST: [[f32; 2]; 9] = [
    [-98., 22.],
    [-71., 24.],
    [-45., 23.],
    [-22., 22.],
    [2., 24.],
    [26., 22.],
    [50., 24.],
    [75., 23.],
    [103., 24.],
];
const WEST: [[f32; 2]; 8] = [
    [-90., 24.],
    [-63., 24.],
    [-37., 24.],
    [-11., 24.],
    [16., 24.],
    [42., 23.],
    [68., 24.],
    [97., 24.],
];
const PAINT: [[Colour; 2]; 6] = [
    [[240, 232, 208], [226, 182, 110]],
    [[250, 246, 236], [176, 196, 152]],
    [[238, 214, 172], [252, 248, 236]],
    [[248, 242, 226], [204, 146, 116]],
    [[222, 226, 206], [250, 248, 238]],
    [[250, 240, 214], [150, 172, 186]],
];

pub(super) fn village(s: &mut Site) {
    let timber = s.phase == Some("timber");
    s.block([130, 162, 90], [-6., 0., 50., 196.], 0., LOW);
    for x in [-32., 21.] {
        s.block([176, 164, 140], [x, 0., 6., 216.], 0., LOW + 0.02);
    }
    for (row, east) in [(&EAST[..], true), (&WEST[..], false)] {
        for (i, &[z, wide]) in row.iter().enumerate() {
            let x = if east { 30. } else { -43. };
            let out = if east { Vec2::NEG_X } else { Vec2::X };
            s.placed(Vec2::new(x, z), out.to_angle() - FRAC_PI_2, |s| {
                if timber {
                    old_farm(s, wide, i);
                } else {
                    farm(s, wide, i + if east { 0 } else { 2 });
                }
            });
        }
    }
    pond(s);
    s.with_finish(Finish::Plaster, |s| {
        chapel(s);
        forge(s, timber);
    });
    for i in 0..11 {
        let z = -88. + 17.6 * i as f32;
        for x in [-25., 14.] {
            if (z + 16.).abs() > 9. {
                tree(s, Vec2::new(x, z), 8. + (i % 3) as f32, i % 2);
            }
        }
    }
}

/// `+z` looks at the green, and the yard runs back to `-z`.
fn farm(s: &mut Site, wide: f32, i: usize) {
    let [wall, trim] = PAINT[i % PAINT.len()];
    let w = 8.4;
    s.with_finish(Finish::Plaster, |s| {
        for side in [-1., 1.] {
            let x = side * 0.5 * (wide - w);
            let deep = if side < 0. { 40. } else { 30. };
            s.block(wall, [x, -0.5 * deep, w, deep], 0., 4.6);
            s.taper(
                TILES,
                [x, -0.5 * deep - 0.3, w + 0.5, deep - 0.6],
                4.6,
                9.2,
                [0.2, deep - 0.6],
            );
            let at = Vec3::new(x, 4.4, -0.2);
            curly(s, trim, at, Vec2::Y, [0.5 * w + 0.2, 6.2]);
            // The painted part inside the curls.
            curly(
                s,
                wall,
                at + Vec3::new(0., 0.3, 0.12),
                Vec2::Y,
                [0.42 * w, 5.2],
            );
            s.block(trim, [x, 0.12, w + 0.3, 0.5], 4.2, 4.6);
            for u in [-2.2, 2.2] {
                let p = Vec3::new(x + u, 1.5, 0.04);
                s.square_pane(trim, p - Vec3::Y * 0.3, Vec2::Y, [1.8, 2.4]);
                s.square_pane(PANE, p + Vec3::Z * 0.06, Vec2::Y, [1.1, 1.6]);
                s.square_pane(
                    trim,
                    Vec3::new(x + 1.72 * u, LOW, 0.05),
                    Vec2::Y,
                    [0.4, 3.5],
                );
            }
            for u in [-1.1, 1.1] {
                s.light(
                    DARK,
                    Vec3::new(x + u, 5.8, 0.46),
                    Vec2::Y,
                    [0.7, 1.1],
                    false,
                );
            }
            let year = Vec3::new(x, 8., 0.46);
            s.medal(
                if i.is_multiple_of(2) { GOLD } else { trim },
                year,
                Vec2::Y,
                0.42,
            );
        }
        // A big arch for the cart between them, and a small one for people.
        let gap = wide - 2. * w;
        s.block(wall, [0., -0.4, gap, 0.8], 0., 4.4);
        s.block(TILES, [0., -0.4, gap, 1.4], 4.4, 4.7);
        s.light(trim, Vec3::new(0.6, LOW, 0.03), Vec2::Y, [3.6, 3.6], false);
        s.light(
            [92, 70, 50],
            Vec3::new(0.6, LOW, 0.1),
            Vec2::Y,
            [2.9, 3.2],
            false,
        );
        s.light(
            [92, 70, 50],
            Vec3::new(-0.5 * gap + 0.7, LOW, 0.1),
            Vec2::Y,
            [0.9, 2.2],
            false,
        );
    });
    // The barn across the end of the yard.
    s.range([[176, 156, 124], TILES], [0., -45., wide, 9.], 5., 4.6);
}

/// Before the masons came: log houses with shingles.
fn old_farm(s: &mut Site, wide: f32, i: usize) {
    const LOGS: Colour = [120, 92, 66];
    const SHINGLE: Colour = [128, 112, 94];
    s.with_finish(Finish::Timber, |s| {
        for side in [-1., 1.] {
            let w = 7.4;
            let x = side * 0.5 * (wide - w);
            let deep = if side < 0. { 34. } else { 22. };
            s.block(LOGS, [x, -0.5 * deep, w, deep], 0., 3.2);
            s.taper(
                SHINGLE,
                [x, -0.5 * deep, w + 1.2, deep + 0.8],
                3.2,
                8.4,
                [0.2, deep + 0.6],
            );
            for u in [-1.8, 1.8] {
                s.square_pane(PANE, Vec3::new(x + u, 1.2, 0.04), Vec2::Y, [0.7, 0.9]);
            }
            if side < 0. && i.is_multiple_of(3) {
                smoke(s, [204, 202, 198], Vec3::new(x, 8., -10.), 6.);
            }
        }
        let gap = wide - 14.8;
        s.strip(
            LOGS,
            [Vec2::new(-0.5 * gap, -0.3), Vec2::new(0.5 * gap, -0.3)],
            [0., 2.4],
            0.2,
        );
        s.range([LOGS, SHINGLE], [0., -40., wide, 8.], 4., 5.);
    });
}

fn pond(s: &mut Site) {
    let line = [
        Vec2::new(-12., 22.),
        Vec2::new(-5., 10.),
        Vec2::new(-4., 1.),
        Vec2::new(-7., -3.),
        Vec2::new(-15., -4.),
        Vec2::new(-20., 1.),
        Vec2::new(-21., 19.),
        Vec2::new(-18., 23.),
    ];
    s.polygon(WATER, &line, 0., LOW + 0.08);
    s.with_finish(Finish::Stone, |s| {
        for i in 0..line.len() {
            let ends = [line[i], line[(i + 1) % line.len()]];
            s.strip([156, 150, 138], ends, [0., LOW + 0.3], 0.6);
        }
    });
}

/// The chapel of St John of Nepomuk, 1755, shaped a bit like a bell.
fn chapel(s: &mut Site) {
    let p = Vec2::new(-4., 40.);
    s.block([246, 236, 206], [p.x, p.y, 6.4, 8.4], 0., 5.4);
    s.block([252, 248, 238], [p.x, p.y, 7., 9.], 5., 5.5);
    s.taper(TILES, [p.x, p.y, 7.2, 9.2], 5.5, 8.6, [2., 4.]);
    curly(
        s,
        [252, 248, 238],
        Vec3::new(p.x, 5.4, p.y + 4.1),
        Vec2::Y,
        [3.3, 3.6],
    );
    s.block([246, 236, 206], [p.x, p.y + 1., 1.8, 1.8], 8., 11.);
    let cap = [
        (1.5, 11.),
        (1.3, 12.),
        (0.5, 12.8),
        (0.6, 13.4),
        (0.05, 14.6),
    ];
    s.post(COPPER, p + Vec2::Y, &cap, 8);
    cross(s, p + Vec2::Y, 14.4, 1.1);
    s.light(
        OAK,
        Vec3::new(p.x, LOW, p.y + 4.24),
        Vec2::Y,
        [1.6, 3.],
        false,
    );
    for side in [-1., 1.] {
        let at = Vec3::new(p.x + side * 3.24, 1.8, p.y);
        s.light(PANE, at, Vec2::new(side, 0.), [1.2, 2.6], false);
    }
}

/// The smith's place stood in the middle of the green, so that a fire couldn't reach the farms.
fn forge(s: &mut Site, timber: bool) {
    let c = if timber { OAK } else { [244, 236, 214] };
    s.placed(Vec2::new(-12., -20.), 0.16, |s| {
        s.range([c, TILES], [0., 0., 13., 7.], 3.2, 3.8);
        s.block([150, 96, 76], [3., 0., 1.2, 1.2], 5., 8.6);
        smoke(s, [170, 168, 166], Vec3::new(3., 8.4, 0.), 7.);
    });
}
