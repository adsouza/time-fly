//! Sindhudurg, the fort that Shivaji built on a rock in the sea off Malvan: a wall that follows
//! the islet's edge, with a gate hidden between two bastions. `+x` runs east; 0 is the sea.
use super::levant_kit::acre::palm;
use super::maya::Plan;
use super::*;

const POOL: Colour = [70, 116, 108];
const SHADE: Colour = [48, 34, 32];
use crate::parts::prism_colliders_in_rows;

const PLAN: Plan = Plan {
    mid: Vec2::new(-166., -20.),
    yaw: 90.,
};
const ROCK: Colour = [104, 90, 80];
const LATERITE: Colour = [128, 88, 70];
const SCRUB: Colour = [122, 138, 78];
/// The ground inside, the wall's top, and how thick the wall is.
const GROUND: f32 = 3.;
const TOP: f32 = GROUND + 9.1;
const THICK: f32 = 3.7;

/// The islet's shore on the survey.
const ISLET: [[f32; 2]; 114] = [
    [-168., 117.],
    [-152., 146.],
    [-140., 148.],
    [-142., 153.],
    [-134., 161.],
    [-137., 191.],
    [-158., 205.],
    [-151., 220.],
    [-177., 238.],
    [-189., 238.],
    [-193., 273.],
    [-211., 286.],
    [-209., 324.],
    [-189., 346.],
    [-194., 357.],
    [-182., 351.],
    [-127., 348.],
    [-101., 356.],
    [-47., 303.],
    [-38., 305.],
    [-39., 295.],
    [3., 257.],
    [11., 258.],
    [10., 249.],
    [58., 205.],
    [69., 208.],
    [55., 186.],
    [56., 152.],
    [51., 144.],
    [69., 143.],
    [75., 128.],
    [85., 132.],
    [95., 115.],
    [89., 102.],
    [77., 104.],
    [61., 83.],
    [48., 58.],
    [49., 46.],
    [40., 46.],
    [10., 21.],
    [4., 10.],
    [10., 2.],
    [5., -4.],
    [-5., 0.],
    [-10., -28.],
    [-10., -54.],
    [2., -93.],
    [8., -91.],
    [13., -98.],
    [7., -108.],
    [15., -135.],
    [60., -166.],
    [55., -173.],
    [60., -265.],
    [50., -271.],
    [44., -264.],
    [24., -261.],
    [2., -267.],
    [-4., -335.],
    [10., -353.],
    [-1., -354.],
    [-16., -366.],
    [-22., -381.],
    [-58., -387.],
    [-64., -396.],
    [-73., -394.],
    [-71., -385.],
    [-85., -359.],
    [-118., -342.],
    [-126., -343.],
    [-126., -326.],
    [-163., -293.],
    [-176., -291.],
    [-173., -283.],
    [-190., -261.],
    [-199., -259.],
    [-198., -247.],
    [-218., -230.],
    [-217., -207.],
    [-243., -205.],
    [-253., -187.],
    [-326., -182.],
    [-340., -192.],
    [-335., -222.],
    [-403., -226.],
    [-427., -185.],
    [-413., -177.],
    [-414., -153.],
    [-426., -151.],
    [-423., -141.],
    [-407., -143.],
    [-380., -126.],
    [-357., -152.],
    [-330., -135.],
    [-329., -122.],
    [-344., -100.],
    [-331., -76.],
    [-342., -63.],
    [-334., -54.],
    [-338., -31.],
    [-334., -26.],
    [-317., -25.],
    [-312., -16.],
    [-334., 26.],
    [-333., 36.],
    [-304., 51.],
    [-294., 92.],
    [-274., 91.],
    [-265., 97.],
    [-269., 109.],
    [-252., 114.],
    [-248., 107.],
    [-224., 112.],
    [-218., 121.],
];
/// The line of the wall, a little way in from it.
const WALL: [[f32; 2]; 41] = [
    [-326., -174.],
    [-339., -160.],
    [-322., -135.],
    [-332., -97.],
    [-323., -77.],
    [-327., -45.],
    [-304., -16.],
    [-320., 34.],
    [-297., 47.],
    [-284., 78.],
    [-252., 98.],
    [-201., 114.],
    [-163., 111.],
    [-126., 158.],
    [-130., 194.],
    [-149., 229.],
    [-177., 249.],
    [-198., 294.],
    [-200., 322.],
    [-177., 343.],
    [-103., 342.],
    [49., 200.],
    [43., 143.],
    [61., 131.],
    [70., 110.],
    [38., 56.],
    [-11., 5.],
    [-18., -28.],
    [-18., -56.],
    [8., -138.],
    [47., -171.],
    [50., -247.],
    [-4., -262.],
    [-11., -350.],
    [-31., -372.],
    [-60., -378.],
    [-164., -282.],
    [-206., -225.],
    [-212., -201.],
    [-235., -198.],
    [-251., -180.],
];

pub(super) fn fort(s: &mut Site) {
    let old = s.phase == Some("now");
    let p = PLAN;
    land(s, &ISLET, ROCK, [0., 1.6]);
    land(s, &WALL, SCRUB, [1.6, GROUND]);
    ramparts(s, old);
    gate(s);
    temples(s);
    houses(s, old);
    for (e, n) in [(-132., -6.), (-172., 6.), (-150., -28.)] {
        // Wells of sweet water, in the middle of the salt sea.
        let q = p.at(e, n);
        s.round_wall(LATERITE, q, [2.6, 0.5], [GROUND, GROUND + 1.], 0., 0.1);
        s.post(POOL, q, &[(2.1, GROUND), (2.1, GROUND + 0.12)], 10);
    }
    let n = s.steps(110, 70, 34);
    let mut left = n;
    for i in 0..4 * n {
        let e = -166. + 480. * (spread(i * 17 + 3) - 0.5);
        let q = -20. + 700. * (spread(i * 31 + 5) - 0.5);
        if left == 0 || !inside(&WALL, Vec2::new(e, q), 14.) || crowded(Vec2::new(e, q)) {
            continue;
        }
        left -= 1;
        palm(s, p.at(e, q), GROUND, 9. + 5. * spread(i));
    }
}

fn land(s: &mut Site, outline: &[[f32; 2]], c: Colour, [lo, hi]: [f32; 2]) {
    let line: Vec<_> = outline.iter().map(|q| PLAN.at(q[0], q[1])).collect();
    prism(s.m.part(c), &line, lo, hi, true);
    prism_colliders_in_rows(&mut s.m, &line, lo, hi, 40);
}

/// Whether `p` lies inside `outline` and at least `off` from its edge.
fn inside(outline: &[[f32; 2]], p: Vec2, off: f32) -> bool {
    let mut odd = false;
    for (i, a) in outline.iter().enumerate() {
        let b = Vec2::from(outline[(i + 1) % outline.len()]);
        let a = Vec2::from(*a);
        let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
        if p.distance(a.lerp(b, t)) < off {
            return false;
        }
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y) {
            odd = !odd;
        }
    }
    odd
}

fn crowded(p: Vec2) -> bool {
    HOUSES
        .iter()
        .any(|h| p.distance(Vec2::new(h[0], h[1])) < 12.)
}

/// The wall round the islet, with a round bastion at each bend. It is left open at the gate.
fn ramparts(s: &mut Site, old: bool) {
    let n = WALL.len();
    let at = |i: usize| PLAN.at(WALL[i % n][0], WALL[i % n][1]);
    for (i, corner) in WALL.iter().enumerate() {
        let (mut a, b) = (at(i), at(i + 1));
        if *corner == GATE[0] {
            a = a.lerp(b, 0.64);
            s.strip(LATERITE, [at(i), at(i).lerp(b, 0.4)], [1., TOP], THICK);
        }
        // The sea has thrown down a stretch or two.
        let low = old && matches!(i, 7 | 28 | 35);
        let hi = if low { TOP - 4. } else { TOP };
        s.strip(LATERITE, [a, b], [1., hi], THICK);
        let out = (b - a).normalize().perp();
        // The outline runs clockwise on the map, so the sea is on its left.
        let edge = out * (0.5 * THICK - 0.5);
        if !low {
            s.merlons(LATERITE, [a + edge, b + edge], TOP, 3.6, [2.4, 1.5, 0.9]);
        }
        let r = 6.2 + 1.6 * spread(i * 5);
        let line = [(1.1 * r, 1.), (r, TOP), (r, TOP + 0.05)];
        s.post(LATERITE, at(i), &line, s.steps(14, 9, 6));
        if s.near() {
            s.bow(
                LATERITE,
                at(i),
                [r - 0.5, 0.9],
                [0., TAU],
                9,
                [TOP, TOP + 1.3],
            );
        }
    }
    for i in [3, 12, 19, 25, 31, 38] {
        // Stairs up to the wall walk, on the land side.
        let (a, b) = (at(i), at(i + 1));
        let way = (b - a).normalize();
        let mid = 0.5 * (a + b) - way.perp() * (0.5 * THICK + 1.2);
        s.placed(mid, way.to_angle(), |s| {
            s.climb(
                LATERITE,
                Vec3::new(-9., GROUND, 0.),
                Vec3::new(5., TOP, 0.),
                2.4,
                GROUND,
            );
        });
    }
}

/// The two ends of the stretch of wall that has the gate in it.
const GATE: [[f32; 2]; 2] = [[49., 200.], [43., 143.]];

/// The way in winds between two bastions, so that from the sea there seems to be no gate at all.
fn gate(s: &mut Site) {
    let p = PLAN;
    let (a, b) = (p.at(49., 200.), p.at(43., 143.));
    let way = (b - a).normalize();
    let out = way.perp();
    let mid = a.lerp(b, 0.52);
    for (along, off, r) in [(-9.6, 1., 7.4), (10., 7., 8.4)] {
        let q = mid + way * along + out * off;
        let line = [(1.08 * r, 0.6), (r, TOP + 1.2), (r, TOP + 1.3)];
        s.post(LATERITE, q, &line, s.steps(20, 12, 7));
        if s.near() {
            let y = [TOP + 1.3, TOP + 2.7];
            s.bow(LATERITE, q, [r - 0.5, 0.9], [0., TAU], 12, y);
        }
    }
    s.placed(mid - out * 1.5, out.to_angle(), |s| {
        s.gateway(
            LATERITE,
            Vec2::ZERO,
            [1.6, TOP],
            [15., 5.],
            &[[0., 3.4, 4.8]],
        );
    });
    let pier = [p.at(50., 160.), p.at(79., 205.)];
    s.strip(ROCK, pier, [0., 1.7], 5.);
}

fn temples(s: &mut Site) {
    let p = PLAN;
    // Shivaji's own temple, where his statue wears a boatman's cap.
    let q = p.at(-154., -7.);
    s.block(LATERITE, [q.x, q.y, 11., 17.], GROUND, GROUND + 0.8);
    let white = [234, 226, 208];
    let y = GROUND + 0.8;
    s.room(
        white,
        [q.x, q.y, 9., 14.],
        0.6,
        [y, y + 4.],
        [[0., 0.], [0., 0.], [2., 3.], [2., 3.]],
    );
    s.taper(BRICK, [q.x, q.y, 10.8, 15.8], y + 4., y + 7., [0.6, 7.]);
    s.block(LATERITE, [q.x, q.y + 4., 2., 1.6], y, y + 0.9);
    s.figure([70, 60, 54], Vec2::new(q.x, q.y + 4.), y + 0.9, 2.);
    for (e, n) in [(-160., 94.), (-117., -17.)] {
        let q = p.at(e, n);
        s.block(white, [q.x, q.y, 7., 6.], GROUND, GROUND + 3.6);
        let y = GROUND + 3.6;
        let dome = [(2.4, y), (2.6, y + 1.4), (1.6, y + 3.2), (0., y + 4.8)];
        s.post(white, q, &dome, s.steps(10, 8, 5));
        s.niche(
            SHADE,
            Vec3::new(q.x, GROUND, q.y + 3.02),
            Vec2::Y,
            [1.4, 2.4],
        );
    }
}

/// The families that still live inside: the middle of each house, its length and its breadth.
const HOUSES: [[f32; 4]; 13] = [
    [-132., 30., 13., 8.],
    [-78., 76., 8., 11.],
    [-140., 47., 13., 8.],
    [-158., -35., 9., 13.],
    [-84., -240., 12., 12.],
    [-167., -18., 9., 6.],
    [-107., 20., 9., 12.],
    [-195., -6., 9., 11.],
    [-188., 50., 13., 16.],
    [-180., 22., 9., 9.],
    [-140., -158., 9., 8.],
    [-180., -205., 18., 9.],
    [-154., -7., 14., 20.],
];

fn houses(s: &mut Site, old: bool) {
    for (i, [e, n, l, w]) in HOUSES[..12].iter().copied().enumerate() {
        let q = PLAN.at(e, n);
        let wall = if i % 3 == 0 {
            [214, 200, 176]
        } else {
            LATERITE
        };
        let c = if old { BRICK } else { [150, 124, 78] };
        let y = GROUND + 3.;
        s.block(wall, [q.x, q.y, l - 2., w - 2.], GROUND, y);
        if l > w {
            s.taper(c, [q.x, q.y, l, w], y - 0.4, y + 2.4, [l - 0.6, 0.2]);
        } else {
            s.taper(c, [q.x, q.y, l, w], y - 0.4, y + 2.4, [0.2, w - 0.6]);
        }
        s.niche(
            SHADE,
            Vec3::new(q.x, GROUND, q.y + 0.5 * w - 0.98),
            Vec2::Y,
            [1.2, 2.1],
        );
    }
}
