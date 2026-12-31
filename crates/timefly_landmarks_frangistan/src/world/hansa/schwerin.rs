//! Schwerin castle on its island between two lakes: five wings round a court, built as a duke's castle in
//! the sixteenth century and dressed up from 1845 to 1857 with fifteen towers, a hundred stone points
//! and a golden dome. The town is to the north-west.
use super::*;

const PALE: Colour = [226, 208, 170];
const CLAY: Colour = [190, 112, 84];
/// Each wing's middle line and its width.
const WINGS: [([Vec2; 2], f32); 6] = [
    ([Vec2::new(-28., -17.), Vec2::new(-12., -30.)], 20.),
    ([Vec2::new(-14., -28.), Vec2::new(30., -23.)], 19.),
    ([Vec2::new(34., -30.), Vec2::new(31., 16.)], 18.),
    ([Vec2::new(33., 11.), Vec2::new(-5., 38.)], 17.),
    ([Vec2::new(-2., 40.), Vec2::new(-36., 20.)], 18.),
    ([Vec2::new(-35., 23.), Vec2::new(-28., -20.)], 18.),
];
const CITY: Vec2 = Vec2::new(-0.63, -0.776);

pub(super) fn castle(s: &mut Site) {
    let new = s.phase == Some("now");
    s.block(COBBLES, [2., 2., 40., 34.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        for (i, (line, wide)) in WINGS.into_iter().enumerate() {
            wing(s, line, wide, new, i);
        }
        chapel(s, new);
        if new {
            towers(s);
            portal(s);
        } else {
            old_towers(s);
        }
    });
    if new {
        gardens(s);
    }
}

fn wing(s: &mut Site, [a, b]: [Vec2; 2], wide: f32, new: bool, i: usize) {
    let long = a.distance(b);
    let mid = 0.5 * (a + b);
    let low = if i.is_multiple_of(2) { 1.2 } else { 0. };
    let walls = Walls {
        wall: if new { PALE } else { [204, 132, 100] },
        trim: if new { [236, 224, 196] } else { PLASTER },
        roof: if new { SLATE } else { TILES },
        pane: PANE,
    };
    s.placed(mid, (b - a).to_angle(), |s| {
        Range {
            walls,
            plan: [0., 0., long, wide],
            foot: 0.,
            eaves: if new { 20. - low } else { 13. - low },
            ridge: if new { 31. - low } else { 23. - low },
            top: if new { Top::Mansard } else { Top::Gable },
            rows: if new {
                &[[2., 3.], [7.2, 3.6], [12.6, 3.2], [16.6, 1.8]]
            } else {
                &[[2., 2.4], [6., 2.4], [9.4, 1.8]]
            },
            wide: 1.6,
            bay: 4.4,
            arched: true,
            dormers: new,
            chimneys: 4,
        }
        .build(s);
        for side in [-1., 1.] {
            gables(s, [long, side * 0.5 * wide], new, low);
        }
    });
}

/// Gables of baked clay with half circles along their edges, as Johann Albrecht had them made in 1553.
fn gables(s: &mut Site, [long, z]: [f32; 2], new: bool, low: f32) {
    if !s.near() {
        return;
    }
    let lo = if new { 20. } else { 13. } - low;
    let n = ((long / 13.) as usize).max(1);
    let side = z.signum();
    let c = if new { PALE } else { CLAY };
    for x in bays(long, n) {
        for (k, w) in [7., 4.8, 2.6].into_iter().enumerate() {
            let y = lo + 2.4 * k as f32;
            s.block(c, [x, z - side * 0.4, w, 1.], y, y + 2.4);
            s.block(CLAY, [x, z - side * 0.4, w + 0.4, 1.3], y + 2.1, y + 2.4);
            let at = Vec3::new(x, y + 0.4, z + side * 0.12);
            s.light(PANE, at, Vec2::new(0., side), [0.2 * w + 0.4, 1.4], false);
            for u in [-0.5, 0.5] {
                let p = Vec2::new(x + u * w, z - side * 0.4);
                s.steep(CLAY, p, [0.3, y + 2.4, y + 4.2], 4);
            }
        }
        s.medal(
            CLAY,
            Vec3::new(x, lo + 7.3, z + side * 0.1),
            Vec2::new(0., side),
            1.1,
        );
    }
}

fn round(s: &mut Site, p: Vec2, r: f32, [wall, tip]: [f32; 2]) {
    let n = s.steps(18, 12, 8);
    s.post(PALE, p, &[(r + 0.4, 0.), (r, 2.4), (r, wall)], n);
    s.post(CLAY, p, &[(r + 0.7, wall - 1.6), (r + 0.7, wall)], n);
    s.steep(SLATE, p, [r + 1., wall, tip], n);
    s.post(GOLD, p, &[(0.24, tip - 0.8), (0.1, tip + 2.)], 5);
    for y in [4., 10., 16., 22., 28., 34., 40.] {
        if y + 5. > wall {
            break;
        }
        for i in 0..s.steps(8, 6, 0) {
            let v = radial(i, s.steps(8, 6, 1));
            s.light(PANE, point(p + v * r, y), v, [1.3, 2.8], false);
        }
    }
}

fn towers(s: &mut Site) {
    for (p, r, y) in [
        (Vec2::new(-36., -26.), 7., [30., 46.]),
        (Vec2::new(-18., -41.), 6.6, [30., 46.]),
        (Vec2::new(-46., 23.), 6., [27., 41.]),
        (Vec2::new(-6., 50.), 6.2, [33., 49.]),
        (Vec2::new(33., 18.), 6.6, [28., 40.]),
        (Vec2::new(45., -16.), 3.6, [26., 36.]),
        (Vec2::new(34., -34.), 4., [27., 38.]),
        (Vec2::new(-18., 8.), 2.8, [28., 37.]),
        (Vec2::new(24., -13.), 2.6, [30., 41.]),
    ] {
        round(s, p, r, y);
    }
    // The main tower, over the lake: slim, then eight open sides, then a point.
    let p = Vec2::new(39., 4.);
    let n = s.steps(16, 12, 8);
    s.post(PALE, p, &[(4.6, 0.), (4.4, 46.)], n);
    s.post(CLAY, p, &[(5.2, 44.6), (5.2, 46.4)], n);
    s.post(PALE, p, &[(3.4, 46.4), (3.4, 54.)], 8);
    for i in 0..8 {
        let v = Vec2::from_angle(PI * (i as f32 + 0.5) / 4.);
        s.light(DARK, point(p + v * 3.16, 47.6), v, [1.5, 5.], false);
        s.steep(PALE, p + radial(i, 8) * 4.5, [0.5, 46.4, 50.6], 4);
    }
    s.steep(SLATE, p, [3.9, 54., 73.], 8);
    s.post(GOLD, p, &[(0.3, 72.4), (0.12, 75.)], 5);
    for y in [6., 14., 22., 30., 38.] {
        for i in 0..s.steps(6, 4, 0) {
            let v = radial(i, 6);
            s.light(PANE, point(p + v * 4.5, y), v, [1.1, 3.], false);
        }
    }
}

/// The gate to the town: Prince Niklot on his horse in a great arch, and the golden dome over him with
/// Saint Michael on its top.
fn portal(s: &mut Site) {
    let mid = Vec2::new(-26., -32.);
    s.placed(mid, facing(CITY), |s| {
        s.block(PALE, [0., -4., 15., 14.], 0., 30.);
        s.block(CLAY, [0., -4., 15.8, 14.8], 29., 30.4);
        let f = 3.02;
        s.light(CLAY, Vec3::new(0., 12., f), Vec2::Y, [9.4, 14.6], false);
        s.light(
            DARK,
            Vec3::new(0., 12.4, f + 0.08),
            Vec2::Y,
            [7.8, 13.4],
            false,
        );
        s.light(CLAY, Vec3::new(0., LOW, f), Vec2::Y, [5.6, 8.], false);
        s.light(
            DARK,
            Vec3::new(0., LOW, f + 0.08),
            Vec2::Y,
            [4.2, 7.],
            false,
        );
        s.block(CLAY, [0., 4.4, 8., 3.], 10.4, 12.2);
        niklot(s);
        for x in [-7.2, 7.2] {
            s.steep(PALE, Vec2::new(x, 2.6), [0.9, 30.4, 37.], 4);
        }
        // The dome has four sides that swell outward.
        let line = [
            (6.6, 30.4),
            (7., 33.),
            (6.6, 36.6),
            (5., 40.4),
            (2.6, 43.6),
            (1.4, 44.6),
        ];
        let p = Vec2::new(0., -4.);
        s.post(GOLD, p, &line, 8);
        for i in 0..8 {
            let v = radial(i, 8);
            for w in line.windows(2) {
                let [a, b] = [w[0], w[1]];
                s.rod(
                    [236, 214, 150],
                    point(p + v * a.0, a.1),
                    point(p + v * b.0, b.1),
                    0.16,
                );
            }
        }
        s.post(PALE, p, &[(1.3, 44.4), (1.3, 48.)], 8);
        s.post(GOLD, p, &[(1.8, 48.), (1., 49.6), (0.2, 50.6)], 8);
        let at = point(p, 50.4);
        s.beam(GOLD, at, at + Vec3::Y * 2.6, 0.34);
        s.beam(
            GOLD,
            at + Vec3::new(-0.9, 0.4, 0.4),
            at + Vec3::new(0.9, 3.4, 0.4),
            0.08,
        );
        for side in [-1., 1.] {
            s.beam(
                GOLD,
                at + Vec3::Y * 2.,
                at + Vec3::new(side * 1.3, 3.1, -0.4),
                0.2,
            );
        }
    });
}

/// The last prince of the Obotrites, five metres high, with his spear.
fn niklot(s: &mut Site) {
    const STONE: Colour = [198, 188, 164];
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, 12.2 + y, 4.4 + z);
    s.beam(STONE, at(-1.4, 2.2, 0.), at(1.2, 2.5, 0.), 0.66);
    s.beam(STONE, at(1.2, 2.6, 0.), at(1.9, 3.9, 0.), 0.36);
    s.beam(STONE, at(1.9, 3.9, 0.), at(2.7, 3.5, 0.), 0.26);
    for (x, z) in [(-1.3, -0.4), (-1.3, 0.4), (1., -0.4), (1.2, 0.4)] {
        s.beam(STONE, at(x, 2., z), at(x, 0., z), 0.17);
    }
    s.beam(STONE, at(-0.2, 2.8, 0.), at(-0.2, 4.6, 0.), 0.44);
    s.beam(STONE, at(-0.2, 4.7, 0.), at(-0.2, 5.4, 0.), 0.26);
    s.rod(STONE, at(0.6, 1.4, 0.7), at(0.1, 6.6, 0.7), 0.08);
}

/// The court chapel of 1563 on the north side; its tall Gothic choir is Zwirner's, of 1855.
fn chapel(s: &mut Site, new: bool) {
    let p = Vec2::new(22., -44.);
    if !new {
        return;
    }
    s.block(PALE, [p.x, p.y, 13., 18.], 0., 23.);
    s.ridged(SLATE, [p.x, p.y, 13.8, 18.6], 23., 9.);
    let end = p - Vec2::Y * 9.;
    s.post(PALE, end, &[(6.4, 0.), (6.4, 23.)], 8);
    s.steep(SLATE, end, [7., 23., 32.], 8);
    for (i, a) in [0.75_f32, 1., 1.25].into_iter().enumerate() {
        let v = Vec2::from_angle(-PI * a + 0.5 * PI);
        let v = Vec2::new(v.x, -v.y.abs()).normalize();
        let v = if i == 1 { Vec2::NEG_Y } else { v };
        s.light(PANE, point(end + v * 6., 7.), v, [2.6, 13.], true);
    }
    for side in [-1., 1.] {
        for z in [-4., 2.] {
            let at = Vec3::new(p.x + side * 6.5, 7., p.y + z);
            s.light(PANE, at, Vec2::new(side, 0.), [2.4, 12.], true);
        }
    }
    // An onion of copper over open arches, with golden lilies and a cross.
    let q = Vec2::new(16., -32.);
    s.post(PALE, q, &[(2.8, 0.), (2.8, 36.)], 8);
    for i in 0..8 {
        let v = Vec2::from_angle(PI * (i as f32 + 0.5) / 4.);
        s.light(DARK, point(q + v * 2.6, 30.8), v, [1.2, 4.], false);
    }
    s.post(
        COPPER,
        q,
        &[(3.2, 36.), (3.9, 38.), (3.4, 40.2), (1.4, 42.4), (0.3, 45.)],
        8,
    );
    cross(s, q, 45., 2.4);
}

/// Before 1845: a round corner tower or two with caps like bells, and a stair tower in the court.
fn old_towers(s: &mut Site) {
    for (p, r, wall) in [
        (Vec2::new(-36., -26.), 6.4, 15.),
        (Vec2::new(-18., 8.), 3., 21.),
        (Vec2::new(24., -13.), 2.8, 22.),
        (Vec2::new(33., 18.), 5.6, 14.),
    ] {
        let n = s.steps(16, 10, 8);
        s.post(CLAY, p, &[(r, 0.), (r, wall)], n);
        s.post(
            COPPER,
            p,
            &[
                (r + 0.6, wall),
                (r + 0.4, wall + 2.),
                (0.5 * r, wall + 4.4),
                (0.42 * r, wall + 7.),
                (0., wall + 11.),
            ],
            n,
        );
    }
}

/// Beds and clipped trees on the terrace toward the lake.
fn gardens(s: &mut Site) {
    for (i, p) in [
        Vec2::new(12., 46.),
        Vec2::new(22., 42.),
        Vec2::new(32., 36.),
        Vec2::new(-30., 44.),
        Vec2::new(-40., 40.),
    ]
    .into_iter()
    .enumerate()
    {
        tree(s, p, 6. + (i % 3) as f32, i);
    }
}
