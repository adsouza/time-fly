//! The passenger car house of the Baltimore and Ohio at Mount Clare (1884): a drum of 22 sides,
//! 245 feet across, under a slate roof in two tiers.
use super::*;

const SIDES: usize = 22;
/// 245 feet across the corners, and 135 feet to the top.
const RADIUS: f32 = 37.3;
const TOP: f32 = 41.1;
const EAVES: f32 = 9.6;
const ROOF: Colour = [96, 102, 110];

pub(super) fn draw(s: &mut Site) {
    let n = if s.near() { SIDES } else { SIDES / 2 };
    let mut tier =
        |c: Colour, profile: &[(f32, f32)]| castles::round(&mut s.m, c, Vec2::ZERO, profile, n);
    tier(TOWN_BRICK, &[(RADIUS - 0.7, 0.), (RADIUS - 0.7, EAVES)]);
    tier(
        ROOF,
        &[(RADIUS, EAVES), (RADIUS, EAVES + 0.4), (16.4, 21.5)],
    );
    tier(MARBLE, &[(15., 21.), (15., 27.)]);
    tier(ROOF, &[(16., 27.), (16., 27.3), (4.8, 33.4)]);
    tier(MARBLE, &[(4.2, 33.), (4.2, 36.6)]);
    tier(ROOF, &[(4.9, 36.6), (3.2, 38.8), (0., 40.)]);
    s.beam(METAL, Vec3::Y * 39.6, Vec3::Y * TOP, 0.12);
    if !s.near() {
        return;
    }
    // Each side has a tall round-headed window between brick piers, and lights above.
    for i in 0..SIDES {
        let out = (radial(i, SIDES) + radial(i + 1, SIDES)).normalize();
        let side = out.perp();
        let mut pane = |c: Colour, r: f32, half: f32, foot: f32, spring: f32, arch: f32| {
            let q = out * r;
            let bends = 6;
            let mut ring = vec![point(q - side * half, foot), point(q + side * half, foot)];
            ring.extend((0..=bends).map(|k| {
                let t = PI * k as f32 / bends as f32;
                point(q + side * half * t.cos(), spring + arch * t.sin())
            }));
            face(s.m.part(c), &ring, point(out, 0.));
        };
        let flat = (PI / SIDES as f32).cos();
        let wall = (RADIUS - 0.7) * flat + 0.06;
        pane(MARBLE, wall, 2.3, 1.3, 5.9, 2.1);
        pane(DARK, wall + 0.05, 1.9, 1.6, 5.9, 1.75);
        for u in [-1., 1.] {
            let q = 15. * flat + 0.06;
            let half = 0.72;
            let part = s.m.part(DARK);
            let ring = [(-half, 22.8), (half, 22.8), (half, 26.), (-half, 26.)]
                .map(|(t, y)| point(out * q + side * (u + t), y));
            face(part, &ring, point(out, 0.));
        }
        let pier = radial(i, SIDES) * (RADIUS - 0.45);
        s.roundel(TOWN_BRICK, pier.into(), &[(0.6, 0.), (0.6, EAVES)]);
    }
    for i in 0..SIDES {
        let mid = radial(2 * i + 1, 2 * SIDES);
        let half = radial(2 * i + 1, 2 * SIDES).perp() * 0.35;
        let q = mid * (4.2 * (PI / SIDES as f32).cos() + 0.05);
        let ring =
            [(-1., 34.2), (1., 34.2), (1., 36.2), (-1., 36.2)].map(|(t, y)| point(q + half * t, y));
        face(s.m.part(DARK), &ring, point(mid, 0.));
    }
}
