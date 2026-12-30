//! The Carousel in its brick house of 1951, and the wooden pavilion that turned before it, with a
//! mule and a horse walking round under its floor.
use super::figures::horse;
use super::*;

const BRICK: Colour = [146, 74, 56];
const LIME: Colour = [212, 202, 180];
const SLATE: Colour = [84, 92, 96];
const COPPER: Colour = [96, 122, 108];
const CREAM: Colour = [232, 220, 188];
const FLOOR: Colour = [150, 116, 80];
const GOLD: Colour = [214, 172, 78];
const RED: Colour = [172, 56, 48];
const PAVING: Colour = [138, 132, 126];

pub(super) fn carousel(s: &mut Site) {
    let old = s.phase == Some("pavilion");
    s.with_finish(Finish::Asphalt, |s| {
        s.ring(PAVING, Vec2::ZERO, [0., 15.5], 0., GROUND + 0.05)
    });
    if old {
        pavilion(s);
    } else {
        brick_house(s);
    }
    ride(s, if old { 6.2 } else { 7.4 });
}

fn eight(r: f32) -> Vec<Vec2> {
    (0..8).map(|k| radial(k, 8) * r).collect()
}

/// Eight bays of banded brick, open to the ride, under two tiers of slate and a lantern.
fn brick_house(s: &mut Site) {
    let y = GROUND;
    // One of its eight sides looks straight up the park, turned as the survey has it.
    s.placed(Vec2::ZERO, (-7_f32).to_radians(), |s| {
        s.with_finish(Finish::Stone, |s| {
            s.polygon(PAVING, &eight(11.6), 0., y + 0.12)
        });
        for k in 0..8 {
            let [a, b] = [radial(k, 8) * 11.6, radial(k + 1, 8) * 11.6];
            for (p, q) in [(a, a.lerp(b, 0.2)), (b.lerp(a, 0.2), b)] {
                for band in 0..7 {
                    let c = if band % 2 == 0 { BRICK } else { LIME };
                    let lo = y + 0.46 * band as f32;
                    let finish = if band % 2 == 0 {
                        Finish::Brick
                    } else {
                        Finish::Stone
                    };
                    s.with_finish(finish, |s| s.strip(c, [p, q], [lo, lo + 0.46], 0.6));
                }
            }
            s.strip(LIME, [a, b], [y + 3.2, y + 3.6], 0.66);
            if s.near() {
                // The grilles that shut the bays at night stand folded at each pier.
                for t in [0.22, 0.78] {
                    let p = a.lerp(b, t);
                    s.rod(SLATE, point(p, y), point(p, y + 3.2), 0.06);
                }
            }
        }
        let roof = |s: &mut Site, c: Colour, [r0, y0]: [f32; 2], [r1, y1]: [f32; 2]| {
            for k in 0..8 {
                let quad = [
                    point(radial(k, 8) * r0, y0),
                    point(radial(k + 1, 8) * r0, y0),
                    point(radial(k + 1, 8) * r1, y1),
                    point(radial(k, 8) * r1, y1),
                ];
                face(s.m.part(c), &quad, Vec3::Y);
                face(s.m.part(c), &quad, Vec3::NEG_Y);
                let mid = 0.25 * quad.iter().sum::<Vec3>();
                s.m.collide(
                    mid,
                    Vec3::new(0.5 * (r0 - r1) + 2., y1 - y0, 0.5 * (r0 - r1) + 2.),
                );
            }
        };
        roof(s, SLATE, [12.6, y + 3.5], [4.8, y + 5.7]);
        s.polygon(CREAM, &eight(4.8), y + 5.7, y + 6.6);
        roof(s, SLATE, [5.4, y + 6.55], [1.1, y + 7.8]);
        s.polygon(CREAM, &eight(0.95), y + 7.7, y + 9.);
        s.polygon(COPPER, &eight(1.2), y + 9., y + 9.15);
    });
    s.roundel(
        COPPER,
        [0., 0.],
        &[
            (1., y + 9.15),
            (0.7, y + 9.7),
            (0.1, y + 10.1),
            (0.06, y + 10.9),
            (0., y + 11.),
        ],
    );
}

/// The first pavilion: open wooden posts under a striped cone.
fn pavilion(s: &mut Site) {
    let y = GROUND;
    for k in 0..12 {
        let p = radial(k, 12) * 8.4;
        s.beam(CREAM, point(p, y), point(p, y + 3.3), 0.12);
        if s.near() {
            let q = radial(k + 1, 12) * 8.4;
            s.strip(RED, [p, q], [y + 2.95, y + 3.3], 0.1);
        }
    }
    let n = 24;
    for k in 0..n {
        let c = if k % 2 == 0 { CREAM } else { RED };
        let line = [[9.2, y + 3.25], [5., y + 5.2], [0.2, y + 7.4]];
        for w in line.windows(2) {
            let [a, b] = [radial(k, n), radial(k + 1, n)];
            let quad = [
                point(a * w[0][0], w[0][1]),
                point(b * w[0][0], w[0][1]),
                point(b * w[1][0], w[1][1]),
                point(a * w[1][0], w[1][1]),
            ];
            face(s.m.part(c), &quad, Vec3::Y);
            face(s.m.part(CREAM), &quad, Vec3::NEG_Y);
            s.m.collide(0.25 * quad.iter().sum::<Vec3>(), Vec3::new(2., 1.4, 2.));
        }
    }
    s.beam(GOLD, Vec3::Y * (y + 7.3), Vec3::Y * (y + 9.), 0.07);
}

/// The ride: its floor, the painted drum in its middle, and its horses in rows of three.
fn ride(s: &mut Site, r: f32) {
    let y = GROUND + 0.12;
    s.with_finish(Finish::Planking, |s| {
        s.ring(FLOOR, Vec2::ZERO, [2.2, r], y, y + 0.28)
    });
    s.turn(
        CREAM,
        [0., 0.],
        &[
            (2.2, y),
            (2.2, y + 2.7),
            (r - 0.3, y + 2.8),
            (r - 0.3, y + 3.05),
            (0., y + 3.1),
        ],
    );
    if s.near() {
        for k in 0..10 {
            let wall = Wall::round(Vec2::ZERO, 2.2, TAU * k as f32 / 10., s.lod);
            let c = [GOLD, [70, 112, 142], RED, [88, 130, 86], [196, 120, 60]][k % 5];
            wall.pane(
                s.m.part(c),
                Opening::new(0., 0.9, y + 0.5, y + 2.4, Head::Round),
                0.03,
            );
        }
    }
    let rounds = s.steps(16, 10, 6);
    let rows: &[f32] = if s.near() { &[0.52, 0.71, 0.9] } else { &[0.8] };
    let coats: [Colour; 6] = [
        [228, 218, 200],
        [122, 82, 52],
        [58, 48, 44],
        [196, 160, 112],
        [168, 170, 172],
        [150, 96, 58],
    ];
    for i in 0..rounds {
        for (k, share) in rows.iter().enumerate() {
            let a = TAU * (i as f32 + 0.33 * k as f32) / rounds as f32;
            let at = Vec2::from_angle(a) * share * r;
            let lift = 0.42 + 0.26 * (a * 5. + 2. * k as f32).sin();
            let foot = y + 0.28 + lift;
            s.rod(GOLD, point(at, y + 0.28), point(at, y + 2.8), 0.035);
            let coat = coats[(i * 5 + k * 2) % coats.len()];
            let saddle = [RED, GOLD, [62, 96, 140]][(i + k) % 3];
            s.placed(at, a + 0.5 * PI, |s| {
                horse(s, Vec2::ZERO, foot, 0.72, [coat, saddle])
            });
        }
    }
    s.m.light(
        Vec3::new(0., y + 2.6, 4.),
        9.,
        [Vec3::new(-r, y, -r), Vec3::new(r, y + 3., r)],
    );
}
