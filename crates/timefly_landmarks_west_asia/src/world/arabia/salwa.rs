//! Salwa Palace in At-Turaif, the seat of the first Saudi state: seven palaces of mud brick grown
//! together on a cliff over the Wadi Hanifah from the 1760s, broken by an Ottoman army in 1818, and
//! now a museum among the ruins.
//!
//! `+x` is north, `+z` east, over the palms of the wadi. The plan follows the map.
use super::salwa_units::UNITS;
use super::*;

const NAJD: Colour = [190, 152, 108];
const NAJD_OLD: Colour = [176, 142, 102];
/// The first is today's visitor centre; the ones from the fourth on this list are roofed museums.
const CENTRE: usize = 0;
const ROOFED: [usize; 5] = [3, 4, 6, 8, 12];

pub(super) fn palace(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    s.block(DUST, [0., 0., 150., 176.], 0., LOW);
    for (i, unit) in UNITS.iter().enumerate() {
        let line: Vec<Vec2> = unit.iter().map(|&p| Vec2::from(p)).collect();
        if i == CENTRE {
            if stage == "now" {
                s.polygon([206, 186, 152], &line, 0., 4.2);
            }
            continue;
        }
        let high = 7. + 9. * spread(i * 7 + 3) + if i == 1 || i == 2 { 5. } else { 0. };
        match stage {
            "palace" => standing(s, &line, high, i),
            "now" if ROOFED.contains(&i) => standing(s, &line, 0.62 * high, i),
            _ => ruin(s, &line, high, i),
        }
    }
    if stage != "sacked" {
        for (x, z) in [(6., 21.), (-31., -16.)] {
            round_tower(s, Vec2::new(x, z));
        }
    }
    for i in 0..s.steps(18, 10, 0) {
        let p = Vec2::new(-66. + 7.6 * i as f32, 82. + 4. * spread(i));
        palm(s, p, 0.3, 6. + 3. * spread(i * 5));
    }
}

/// A palace with its crown of points and rows of small three-cornered openings.
fn standing(s: &mut Site, line: &[Vec2], high: f32, seed: usize) {
    s.polygon(NAJD, line, 0., high);
    each_wall(line, |a, b, out| {
        let long = a.distance(b);
        let way = (b - a) / long;
        if long < 3. {
            return;
        }
        parapet(s, [a, b], high);
        if !s.near() {
            return;
        }
        let n = (long / 2.6) as usize;
        let rows = (high / 4.2) as usize;
        for r in 0..rows {
            let y = high - 2.3 - 4. * r as f32;
            for i in 0..n {
                let p = a + way * long * ((i as f32 + 0.5) / n as f32);
                if s.full() {
                    let at = |u: f32, v: f32| point(p + way * u + out * 0.06, y + v);
                    let tri = [at(-0.3, 0.), at(0.3, 0.), at(0., 0.62)];
                    face(s.m.part(NIGHT), &tri, point(out, 0.));
                }
            }
            s.pencil([a, b], out, y - 0.6);
        }
        if seed.is_multiple_of(3) && long > 10. {
            s.panel(TIMBER, a.lerp(b, 0.5), out, [2.4, 3.4], LOW);
        }
    });
}

/// Calls `f` with each side of the outline and its way out.
fn each_wall(line: &[Vec2], mut f: impl FnMut(Vec2, Vec2, Vec2)) {
    let area: f32 = (0..line.len())
        .map(|i| line[i].perp_dot(line[(i + 1) % line.len()]))
        .sum();
    for i in 0..line.len() {
        let (a, b) = (line[i], line[(i + 1) % line.len()]);
        let out = -(b - a).normalize_or_zero().perp() * area.signum();
        f(a, b, out);
    }
}

fn parapet(s: &mut Site, [a, b]: [Vec2; 2], y: f32) {
    let way = b - a;
    let long = way.length();
    s.placed(0.5 * (a + b), way.y.atan2(way.x), |s| {
        s.block(NAJD, [0., 0., long, 0.5], y, y + 0.7);
        for i in 0..s.steps((long / 1.7) as usize, (long / 3.4) as usize, 0) {
            let gap = if s.full() { 1.7 } else { 3.4 };
            let x = gap * (i as f32 + 0.5) - 0.5 * long;
            s.taper(GYPSUM, [x, 0., 0.8, 0.4], y + 0.7, y + 1.5, [0.16, 0.3]);
        }
    });
}

/// Walls gone to stumps, highest at the corners.
fn ruin(s: &mut Site, line: &[Vec2], high: f32, seed: usize) {
    s.polygon(NAJD_OLD, line, 0., 1.);
    let mut i = 0;
    each_wall(line, |a, b, _| {
        i += 1;
        let deep = (b - a).normalize_or_zero().perp() * 0.;
        if a.distance(b) > 2. {
            let h = [0.16 * high, 0.68 * high];
            worn_wall(s, NAJD_OLD, [a + deep, b + deep], 1.1, h, seed * 5 + i);
        }
    });
    // Rooms inside.
    let mid = line.iter().sum::<Vec2>() / line.len() as f32;
    for (k, &start) in line.iter().enumerate() {
        if k % 2 == 0 {
            let a = start.lerp(mid, 0.12);
            worn_wall(s, NAJD_OLD, [a, mid], 0.8, [1.4, 0.4 * high], seed * 11 + k);
        }
    }
}

fn round_tower(s: &mut Site, p: Vec2) {
    let n = s.steps(16, 10, 6);
    s.post(
        NAJD,
        p,
        &[(4.2, 0.), (3.2, 15.), (3.4, 15.2), (3.3, 16.2)],
        n,
    );
    for i in 0..s.steps(12, 0, 0) {
        let at = p + Vec2::from_angle(TAU * i as f32 / 12.) * 3.;
        s.post(GYPSUM, at, &[(0.4, 16.2), (0., 17.1)], 4);
    }
}

impl Site<'_> {
    /// A thin ledge of mud along a wall from `a` to `b`.
    fn pencil(&mut self, [a, b]: [Vec2; 2], out: Vec2, y: f32) {
        let way = b - a;
        self.placed(0.5 * (a + b) + out * 0.02, way.y.atan2(way.x), |s| {
            s.block(NAJD_OLD, [0., 0., way.length(), 0.2], y, y + 0.14);
        });
    }
}
