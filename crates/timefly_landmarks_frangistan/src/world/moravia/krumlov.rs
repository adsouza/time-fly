//! The tower of Český Krumlov's castle: painted all over by Bartoloměj Beránek in 1590, 54.5 m high, with
//! a gallery of 19 columns. The zero is the castle's yard, on a rock over the Vltava.
use super::*;

const STONE: Colour = [178, 166, 142];
const PINK: Colour = [222, 178, 152];
const CREAM: Colour = [236, 220, 188];
const GREEN: Colour = [132, 158, 132];
const RED: Colour = [164, 84, 66];

pub(super) fn castle(s: &mut Site) {
    let painted = s.phase != Some("first");
    let n = s.steps(28, 18, 12);
    s.with_finish(Finish::Stone, |s| {
        let rock = [
            Vec2::new(-26., -46.),
            Vec2::new(-4., -46.),
            Vec2::new(2., -16.),
            Vec2::new(14., -6.),
            Vec2::new(12., 12.),
            Vec2::new(-14., 20.),
            Vec2::new(-27., -16.),
        ];
        s.polygon(STONE, &rock, -8., LOW);
        if !painted {
            s.post(STONE, Vec2::ZERO, &[(6.2, 0.), (6., 23.)], n);
            crown(s, 6., 23.);
            let line = [
                Vec2::new(-22., -40.),
                Vec2::new(-6., -42.),
                Vec2::new(-3., -14.),
                Vec2::new(8., -4.),
                Vec2::new(8., 10.),
                Vec2::new(-14., 16.),
                Vec2::new(-24., -16.),
            ];
            ringed(s, STONE, &line, [0., 7.], 1.4, true);
            s.range([STONE, OAK], [-15., -28., 9., 18.], 8., 5.);
        }
    });
    if painted {
        s.with_finish(Finish::Plaster, |s| {
            hradek(s);
            drum(s, n);
        });
        top(s, n);
    }
}

/// Teeth round a round tower's top.
fn crown(s: &mut Site, r: f32, y: f32) {
    let n = s.steps(12, 12, 6);
    for i in 0..n {
        let v = Vec2::from_angle(TAU * i as f32 / n as f32);
        s.placed(v * (r - 0.4), v.to_angle(), |s| {
            s.block(STONE, [0., 0., 0.8, 1.5], y - 0.1, y + 1.6);
        });
    }
}

fn drum(s: &mut Site, n: usize) {
    let o = Vec2::ZERO;
    s.post(CREAM, o, &[(6.4, 0.), (6.1, 2.), (6., 24.)], n);
    for (y, h, c) in [
        (2., 0.6, PINK),
        (9., 0.8, GREEN),
        (16., 0.8, PINK),
        (22.4, 1.4, GREEN),
    ] {
        s.post(c, o, &[(6.16, y), (6.16, y + h)], n);
    }
    // Painted pillars, saints in shells and square stones: all of it only paint.
    for i in 0..10 {
        let a = TAU * i as f32 / 10.;
        let v = Vec2::from_angle(a);
        let u = Vec2::from_angle(a + TAU / 20.);
        for y in [3., 10.2, 17.2] {
            s.light(PINK, point(v * 6.06, y), v, [1.9, 4.8], false);
            let c = if i % 2 == 0 { GREEN } else { CREAM };
            s.light(c, point(v * 6.12, y + 0.4), v, [1.2, 3.8], false);
            s.square_pane(RED, point(u * 6.06, y - 0.2), u, [0.4, 5.2]);
        }
        if i % 5 == 0 {
            s.square_pane(PANE, point(v * 6.2, 12.4), v, [0.8, 1.4]);
        }
    }
    // The gallery stands out over the wall on 19 columns.
    s.post(PINK, o, &[(6., 23.6), (7.3, 24.6), (7.3, 25.6)], n);
    s.post(CREAM, o, &[(5., 25.), (5., 31.)], n);
    let k = 19;
    for i in 0..k {
        let v = Vec2::from_angle(TAU * i as f32 / k as f32);
        s.post(CREAM, v * 6.9, &[(0.24, 25.6), (0.2, 28.6)], 6);
        let u = Vec2::from_angle(TAU * (i as f32 + 0.5) / k as f32);
        if s.near() {
            s.light(GREEN, point(u * 5.02, 25.7), u, [0.9, 2.6], false);
        }
        // An arch from column to column.
        for t in [-0.32, 0.32] {
            let w = Vec2::from_angle(TAU * (i as f32 + 0.5 + t) / k as f32);
            s.placed(w * 6.9, w.to_angle(), |s| {
                s.block(CREAM, [0., 0., 0.4, 0.84], 28.3, 29.5);
            });
        }
    }
    s.post(PINK, o, &[(7.1, 29.3), (7.3, 30.2)], n);
}

/// The green roof with four little turrets, a lantern, and a bigger one over it.
fn top(s: &mut Site, n: usize) {
    let o = Vec2::ZERO;
    s.post(
        COPPER,
        o,
        &[(7.6, 30.2), (6.6, 32.), (5., 33.6), (4.6, 35.6), (3.4, 38.)],
        n,
    );
    s.post(CREAM, o, &[(2.6, 37.6), (2.6, 41.6)], 8);
    s.post(
        COPPER,
        o,
        &[
            (3.4, 41.4),
            (3.2, 43.),
            (1.4, 45.4),
            (1.2, 47.6),
            (1.7, 48.2),
            (0.5, 50.4),
            (0.08, 53.4),
        ],
        8,
    );
    s.post(GOLD, o, &[(0.05, 52.), (0.4, 52.6), (0.05, 53.2)], 6);
    s.beam(GOLD, point(o, 53.8), Vec3::new(1.3, 53.8, 0.), 0.24);
    s.rod(GOLD, point(o, 53.), point(o, 54.5), 0.06);
    for i in 0..8 {
        let v = Vec2::from_angle(TAU * i as f32 / 8.);
        s.light(DARK, point(v * 2.44, 38.4), v, [1., 2.6], false);
    }
    for i in 0..4 {
        let v = Vec2::from_angle(0.25 * PI * (2 * i + 1) as f32) * 5.4;
        s.post(CREAM, v, &[(0.8, 31.), (0.8, 34.4)], 8);
        s.steep(COPPER, v, [1.2, 34.4, 38.4], 8);
    }
}

/// The Little Castle under the tower, painted by the same hand.
fn hradek(s: &mut Site) {
    let wings: [([f32; 4], f32); 4] = [
        ([-15., -32., 11., 22.], 0.18),
        ([-18., -10., 11., 28.], -0.25),
        ([-8., 11., 24., 9.], -0.3),
        ([-3., -11., 9., 16.], -0.55),
    ];
    for (i, ([x, z, l, w], yaw)) in wings.into_iter().enumerate() {
        s.placed(Vec2::new(x, z), yaw, |s| {
            let top = [12., 13., 11., 10.][i];
            s.block(CREAM, [0., 0., l, w], 0., top);
            s.block(PINK, [0., 0., l + 0.4, w + 0.4], top - 0.8, top);
            s.ridged(RED, [0., 0., l + 0.8, w + 0.8], top, 6.);
            for side in [-1., 1.] {
                for (v, far, long) in [
                    (Vec2::new(side, 0.), 0.5 * l + 0.03, w),
                    (Vec2::new(0., side), 0.5 * w + 0.03, l),
                ] {
                    for u in bays(long - 1., ((long / 3.4) as usize).max(1)) {
                        for y in [2., 6.4] {
                            let p = v * far + v.perp() * u;
                            s.square_pane(GREEN, point(p, y - 0.3), v, [1.6, 2.6]);
                            s.square_pane(PANE, point(p + v * 0.06, y), v, [1., 1.8]);
                        }
                    }
                }
            }
        });
    }
}
