//! Ireland's castles, and the churches on the Rock of Cashel: Bunratty with its folk park, Blarney
//! and Trim.
use super::*;

/// Grey limestone fresh from the mason, the same stone once it is old, and its dressed edges.
const NEW: Colour = [182, 176, 160];
const OLD: Colour = [152, 149, 138];
const DRESSED: Colour = [200, 195, 180];
const IVY: Colour = [70, 98, 54];
const SLATE: Colour = [88, 94, 106];
const SHINGLE: Colour = [122, 98, 74];
const LEAD: Colour = [126, 134, 142];
const OAK: Colour = [104, 74, 50];
const LIMEWASH: Colour = [236, 230, 214];
const LAWN: Colour = [82, 93, 48];
const STRAW: Colour = [196, 168, 104];

mod blarney;
mod bunratty;
mod cashel;
mod folk_park;
mod trim;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "bunratty-castle" => bunratty::castle(s),
        "bunratty-folk-park" => folk_park::village(s),
        "blarney-castle" => blarney::castle(s),
        "trim-castle" => trim::castle(s),
        "rock-of-cashel" => cashel::rock(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A wall from `a` to `b` with openings right through it, each `u` along from the wall's middle.
pub(super) struct Pierced {
    pub line: [Vec2; 2],
    pub thick: f32,
    pub y: [f32; 2],
}

impl Pierced {
    pub fn build(&self, s: &mut Site, c: Colour, holes: &[Opening]) {
        let [a, b] = self.line;
        let long = a.distance(b);
        let way = (b - a) / long;
        let mid = 0.5 * (a + b);
        let on = |u: f32| mid + way * u;
        let [lo, hi] = self.y;
        let strip = |s: &mut Site, u: [f32; 2], y: [f32; 2]| {
            if u[1] - u[0] > 0.02 && y[1] - y[0] > 0.02 {
                s.strip(c, [on(u[0]), on(u[1])], y, self.thick);
            }
        };
        if !s.near() || holes.is_empty() {
            strip(s, [-0.5 * long, 0.5 * long], self.y);
            return;
        }
        let mut from = -0.5 * long;
        for o in holes {
            let [left, right] = [o.u - 0.5 * o.w, o.u + 0.5 * o.w];
            let crown = o.hi + 0.02;
            strip(s, [from, left], self.y);
            strip(s, [left, right], [lo, o.lo]);
            strip(s, [left, right], [crown, hi]);
            let half = 0.5 * self.thick;
            for (out, side) in [(-way.perp(), -1.), (way.perp(), 1.)] {
                let wall = Wall {
                    at: mid + out * half,
                    out,
                    lod: s.lod,
                };
                // `u` runs to the right of someone who looks at the face, so it turns round with it.
                let seen = Opening::new(side * o.u, o.w, o.lo, o.hi, o.head);
                wall.arch(s.m.part(c), seen, [o.w, crown], [-half, 0.]);
            }
            from = right;
        }
        strip(s, [from, 0.5 * long], self.y);
    }
}

/// Irish battlements: every tooth is a small stair of two steps.
fn stepped(s: &mut Site, c: Colour, line: [Vec2; 2], y: f32, rise: f32) {
    let gap = 1.9 * rise;
    s.merlons(c, line, y, gap, [0.66 * gap, 0.55 * rise, 0.6]);
    if s.near() {
        s.merlons(
            c,
            line,
            y + 0.55 * rise,
            gap,
            [0.32 * gap, 0.45 * rise, 0.6],
        );
    }
}

/// [`stepped`] round the four sides of a tower.
fn crown(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], y: f32, rise: f32) {
    let (a, b) = (0.5 * l - 0.3, 0.5 * w - 0.3);
    let corner = |i: f32, k: f32| Vec2::new(x + i * a, z + k * b);
    let ring = [
        corner(-1., -1.),
        corner(1., -1.),
        corner(1., 1.),
        corner(-1., 1.),
    ];
    for i in 0..4 {
        stepped(s, c, [ring[i], ring[(i + 1) % 4]], y, rise);
    }
}

/// Ivy on a wall between `u`, from its foot up to about `high`: tallest in the middle.
fn ivy(s: &mut Site, wall: Wall, [from, to]: [f32; 2], [lo, high]: [f32; 2]) {
    let n = s.steps(12, 6, 3);
    let wide = (to - from) / n as f32;
    let seed = (from.abs() * 3. + high) as usize;
    for i in 0..n {
        let u = from + wide * i as f32;
        let swell = (PI * (i as f32 + 0.5) / n as f32).sin();
        let top = lo + (high - lo) * (0.25 + 0.6 * swell + 0.18 * spread(i * 7 + seed));
        let mid = lo + (top - lo) * (0.4 + 0.3 * spread(i * 3 + seed));
        let proud = 0.2 + 0.2 * spread(i * 5 + 2);
        let part = s.m.part(IVY);
        wall.rib(part, [u, u + 1.02 * wide], [lo, top], proud);
        wall.rib(
            part,
            [u + 0.1 * wide, u + 0.9 * wide],
            [lo, mid],
            proud + 0.25,
        );
    }
}

/// A pole with a banner that flies along `way`.
fn banner(s: &mut Site, c: Colour, foot: Vec3, high: f32, way: Vec2) {
    s.rod(OAK, foot, foot + Vec3::Y * high, 0.09);
    let along = point(way, 0.);
    let top = foot + Vec3::Y * (high - 0.1);
    let cloth = [
        top,
        top + along * 2.6 - Vec3::Y * 0.25,
        top + along * 2.6 - Vec3::Y * 1.5,
        top - Vec3::Y * 1.4,
    ];
    let side = point(way.perp(), 0.);
    face(s.m.part(c), &cloth, side);
    face(s.m.part(c), &cloth, -side);
}

impl Site<'_> {
    /// A roof that comes to a point over a round tower.
    fn cone_roof(&mut self, c: Colour, p: Vec2, r: f32, [lo, hi]: [f32; 2]) {
        let n = self.steps(16, 10, 6);
        let mid = 0.5 * (lo + hi);
        self.post(c, p, &[(r, lo), (0.5 * r, mid), (0., hi)], n);
    }
}

/// How far `p` lies outside the ring of points `edge` (m); below nought inside it.
fn beyond(edge: &[Vec2], p: Vec2) -> f32 {
    let (mut near, mut inside) = (f32::MAX, false);
    for (i, &a) in edge.iter().enumerate() {
        let b = edge[(i + 1) % edge.len()];
        let way = b - a;
        let t = ((p - a).dot(way) / way.length_squared()).clamp(0., 1.);
        near = near.min(p.distance(a + way * t));
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / way.y * way.x {
            inside = !inside;
        }
    }
    if inside { -near } else { near }
}

/// Rough ground made of a few waves of different lengths, between about -1 and 1.
fn rough(p: Vec2) -> f32 {
    let wave = |k: f32, a: f32, o: f32| (k * p.dot(Vec2::from_angle(a)) + o).sin();
    0.4 * wave(0.21, 0.3, 1.) + 0.35 * wave(0.37, 1.9, 2.) + 0.25 * wave(0.83, 4.1, 0.4)
}

/// A hill over a floor `half` each way: grass where it is gentle, bare stone where it is steep.
fn hill(s: &mut Site, half: Vec2, cell: f32, height: impl Fn(Vec2) -> f32) {
    const CRAG: [Colour; 2] = [[172, 168, 154], [148, 145, 133]];
    let cells = [2. * half.x / cell, 2. * half.y / cell].map(|n| n.ceil() as usize);
    s.land(half, cells, &height, |p, steep| {
        if height(p) < -0.6 {
            None
        } else if steep > 0.52 {
            Some(CRAG[usize::from(rough(1.7 * p) > 0.1)])
        } else {
            Some(LAWN)
        }
    });
    s.heap(half, 4., |p| height(p).max(0.));
}

#[cfg(test)]
mod tests {
    use super::super::tests::at;
    use super::*;

    /// Whether a fly can go straight from one point to another.
    fn open(m: &Model, a: Vec3, b: Vec3) -> bool {
        let n = (a.distance(b) / 0.4).ceil() as usize;
        (0..=n).all(|i| {
            let p = a.lerp(b, i as f32 / n as f32);
            !m.colliders.iter().any(|c| c.hits(p, 0.1))
        })
    }

    /// From under the tower of Cashel's cathedral to the far end of its choir, and on through that.
    const TOWER: Vec3 = Vec3::new(10.6, 14., 11.);
    const CHOIR: Vec3 = Vec3::new(43., 14., 11.);
    const TOWN: Vec3 = Vec3::new(50., 14., 11.);

    #[test]
    fn a_fly_can_go_up_the_roofless_cathedral_but_not_through_its_walls() {
        let today = at("rock-of-cashel", 2026);
        assert!(open(&today, TOWER, CHOIR), "along the choir");
        assert!(open(&today, CHOIR, CHOIR + Vec3::Y * 30.), "out at the top");
        assert!(!open(&today, CHOIR, TOWN), "through the east end");
        // While it had its roof, the inside was one dark solid.
        let whole = at("rock-of-cashel", 1600);
        assert!(!open(&whole, TOWER, CHOIR));
    }

    #[test]
    fn the_tall_cross_stands_at_1900_and_is_a_stump_today() {
        let arm = Vec3::new(36., 12. + 5.3, -15.);
        let stood = |year| {
            !open(
                &at("rock-of-cashel", year),
                arm - Vec3::X * 2.,
                arm + Vec3::X * 2.,
            )
        };
        assert_eq!([1857, 1900, 2026].map(stood), [false, true, false]);
    }

    #[test]
    fn a_walls_openings_go_through_it_where_they_are_drawn() {
        for line in [
            [[0., 0.], [10., 0.]],
            [[10., 0.], [0., 0.]],
            [[0., 0.], [0., 10.]],
        ] {
            let line = line.map(Vec2::from);
            let mut s = Site::new(Lod::Full, None, false);
            let wall = Pierced {
                line,
                thick: 1.,
                y: [0., 6.],
            };
            wall.build(&mut s, NEW, &[Opening::new(3., 1.4, 1., 4., Head::Pointed)]);
            let way = (line[1] - line[0]) / 10.;
            let through = |u: f32| {
                let p = 0.5 * (line[0] + line[1]) + way * u;
                let across = way.perp() * 2.;
                open(&s.m, point(p - across, 2.), point(p + across, 2.))
            };
            assert_eq!([-3., 0., 3.].map(through), [false, false, true], "{line:?}");
        }
    }
}
