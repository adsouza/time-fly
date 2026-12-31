//! Two forts near Seoul: the north gate of Hwaseong, with a wall like an arm round it, and the
//! command post at the top of Namhansanseong. `+z` is outward at the gate, and south at the post.
use super::east_asia::Look;
use super::*;
pub(super) use timefly_landmarks_kit::world::korea::{BLOCKS, BRICKS, rampart, vault};

const GRANITE: Colour = [190, 184, 170];
const LIME: Colour = [226, 218, 200];
const SAND: Colour = [188, 172, 140];
const TURFED: Colour = [106, 122, 68];
const PAINTED: Look = Look {
    post: [142, 62, 48],
    wall: [92, 122, 102],
    tile: [86, 88, 90],
};

/// How high the gate's stone base is.
const BASE: f32 = 9.;

pub(super) fn north_gate(s: &mut Site) {
    let state = s.phase.unwrap_or("now");
    s.block(SAND, [0., 0., 96., 64.], 0., LOW);
    let z = -9.;
    // The base, and the way through it.
    for side in [-1., 1.] {
        s.block(BLOCKS, [side * 11.8, z, 17.6, 15.], 0., LOW + BASE);
    }
    s.block(BLOCKS, [0., z, 6.4, 15.], LOW + 6.2, LOW + BASE);
    vault(s, Vec2::new(0., z), [3., 6.6, 15.]);
    for (from, to) in [(44., 20.), (-20., -44.)] {
        rampart(s, [Vec2::new(from, z), Vec2::new(to, z)], 6., 6.);
    }
    for side in [-1., 1.] {
        // A square tower stands out from the wall on each hand.
        s.block(BLOCKS, [side * 34., z + 8., 9., 13.], 0., LOW + 6.6);
        s.block(BRICKS, [side * 34., z + 14., 9., 0.8], LOW + 6.5, LOW + 8.1);
    }
    barbican(s, z + 7.5);
    if state == "broken" {
        // A bomb took the wooden part, in the war of 1950.
        s.charred([0., z, 24., 9.], LOW + BASE);
        return;
    }
    for (u, v, l, w) in [
        (0., -7.1, 40., 0.8),
        (0., 7.1, 40., 0.8),
        (-19.8, 0., 0.8, 14.),
        (19.8, 0., 0.8, 14.),
    ] {
        s.block(BRICKS, [u, z + v, l, w], LOW + BASE - 0.1, LOW + BASE + 1.4);
    }
    gatehouse(s, Vec2::new(0., z), LOW + BASE);
}

/// The half-moon wall of brick that makes an enemy turn his side to the gate.
fn barbican(s: &mut Site, z: f32) {
    let n = 14;
    let r = 17.;
    let at = |i: usize| {
        Vec2::new(0., z) + Vec2::from_angle(PI * i as f32 / n as f32) * Vec2::new(r, 19.)
    };
    for i in 0..n {
        let ring = [at(i), at(i + 1)];
        let gate = i == n / 2 || i + 1 == n / 2;
        let lo = if gate { LOW + 5.4 } else { 0. };
        s.walling(BRICKS, ring, 3.2, [lo, LOW + 7.4]);
        let out = 0.5 * (ring[0] + ring[1]) - Vec2::new(0., z);
        let out = out.normalize() * 1.3;
        let teeth = [
            ring[0].lerp(ring[1], 0.15) + out,
            ring[0].lerp(ring[1], 0.85) + out,
        ];
        s.walling(BRICKS, teeth, 0.6, [LOW + 7.3, LOW + 8.7]);
    }
}

/// Two storeys of posts under two roofs, like the gates of Seoul.
fn gatehouse(s: &mut Site, p: Vec2, lo: f32) {
    let mut y = lo;
    for (i, (l, w, tall)) in [(26., 9.4, 4.4), (22., 6.6, 3.2)].into_iter().enumerate() {
        for a in 0..=5 {
            for b in [-1., 1.] {
                let q = p + Vec2::new(l * (a as f32 / 5. - 0.5), 0.5 * b * w);
                s.post(
                    PAINTED.post,
                    q,
                    &[(0.36, y - 0.2), (0.32, y + tall)],
                    s.steps(8, 6, 4),
                );
            }
        }
        s.block(
            PAINTED.wall,
            [p.x, p.y, l, w],
            y + tall - 0.5,
            y + tall + 0.8,
        );
        s.block(
            PAINTED.post,
            [p.x, p.y, l + 1.6, w + 1.6],
            y + tall + 0.7,
            y + tall + 1.3,
        );
        if i == 1 {
            s.block(
                PAINTED.wall,
                [p.x, p.y, l - 0.4, w - 0.4],
                y - 0.4,
                y + tall,
            );
        }
        let half = 0.5 * Vec2::new(l, w) + 3.;
        let ridge = half.x - half.y;
        let rise = if i == 0 { 2.6 } else { 4. };
        s.swept_roof(TILE, p, half, ridge, [y + tall + 1.3, rise]);
        if i == 1 {
            s.ridge(LIME, p, ridge, y + tall + 1.3 + rise, 0.8);
        }
        y += tall + 3.;
    }
}

pub(super) fn command_post(s: &mut Site) {
    s.block(SAND, [0., 0., 60., 52.], 0., LOW);
    s.block(TURFED, [0., -19., 60., 14.], 0., LOW + 0.2);
    // The fort's own wall goes by at the back, which is the edge of the hill.
    rampart(s, [Vec2::new(-28., -22.), Vec2::new(28., -22.)], 2.6, 4.);
    s.block(GRANITE, [0., 0., 24., 19.], 0., LOW + 1.5);
    s.climb(
        GRANITE,
        Vec3::new(0., LOW, 12.4),
        Vec3::new(0., LOW + 1.5, 9.4),
        5.,
        0.,
    );
    let lo = LOW + 1.5;
    for a in 0..=5 {
        for b in 0..=3 {
            if (a % 5 == 0) || (b % 3 == 0) {
                let q = Vec2::new(3.5 * a as f32 - 8.75, 4. * b as f32 - 6.);
                s.post(
                    PAINTED.post,
                    q,
                    &[(0.36, lo - 0.1), (0.3, lo + 3.8)],
                    s.steps(8, 6, 4),
                );
            }
        }
    }
    s.block([134, 108, 80], [0., 0., 12., 8.], lo - 0.1, lo + 0.7);
    s.block(PAINTED.wall, [0., 0., 17.6, 12.2], lo + 3.4, lo + 4.4);
    let half = Vec2::new(11.8, 9.);
    let two = s.phase != Some("one");
    let rise = if two { 2.6 } else { 5. };
    s.swept_roof(TILE, Vec2::ZERO, half, 4., [lo + 4.6, rise]);
    if two {
        let y = lo + 6.4;
        s.block(PAINTED.wall, [0., 0., 10.6, 6.4], y - 0.6, y + 2.8);
        for a in 0..=3 {
            for b in [-1., 1.] {
                s.block(
                    PAINTED.post,
                    [3.5 * a as f32 - 5.25, 3.24 * b, 0.4, 0.3],
                    y - 0.4,
                    y + 2.8,
                );
            }
        }
        s.swept_roof(TILE, Vec2::ZERO, Vec2::new(7.8, 5.6), 2.8, [y + 2.9, 3.6]);
        s.ridge(LIME, Vec2::ZERO, 2.8, y + 6.5, 0.7);
    } else {
        s.ridge(LIME, Vec2::ZERO, 4., lo + 9.6, 0.7);
    }
    s.walled_yard([0., 2., 46., 36.], 2., 7.);
    s.pines(Vec2::new(27., 23.), 34, [8., 12.], |p| {
        (p.x.abs() > 25. || p.y < -17.5)
            .then_some(LOW)
            .filter(|_| p.y > -20.)
    });
}
