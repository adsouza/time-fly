//! The five gold domes. Each is eight-sided and shaped like a pear: a broad bulb over its eaves,
//! a lantern with arched niches, a small bulb, a gilt ball and a cross.
use super::*;

/// A bulb's outline, as shares of its widest radius and its height.
const BULB: [(f32, f32); 11] = [
    (0.98, 0.),
    (0.88, 0.1),
    (0.86, 0.17),
    (0.93, 0.27),
    (1., 0.4),
    (0.99, 0.52),
    (0.92, 0.66),
    (0.77, 0.8),
    (0.59, 0.9),
    (0.44, 0.96),
    (0.38, 1.),
];

/// One dome: the heights of its eaves and of the heads of its bulb, lantern, small bulb, neck and
/// ball and of its cross, and the radii of its bulbs and lantern.
struct Dome {
    at: Vec2,
    y: [f32; 7],
    bulb: [f32; 2],
    lantern: f32,
    /// Where the eaves' soffit meets the wall under it.
    wall: f32,
    /// Whether light shows through its niches.
    lit: bool,
}

pub(super) fn draw(s: &mut Site) {
    for yaw in SIDES {
        let out = Vec2::from_angle(yaw).rotate(Vec2::Y);
        let dome = Dome {
            at: out * TOWER,
            y: [EAVES, 20.7, 23.2, 25.6, 26.6, 27.6, 29.9],
            bulb: [3.55, 1.4],
            lantern: 1.25,
            wall: ROUND[0],
            lit: false,
        };
        dome.draw(s, EAVES);
    }
    let great = Dome {
        at: Vec2::ZERO,
        y: [GREAT_EAVES, 25.8, 29.3, 32.6, 34., 35.4, 37.6],
        bulb: [5.8, 2.2],
        lantern: 2.05,
        wall: DRUM[0],
        lit: true,
    };
    great.draw(s, CROWN);
    if s.near() {
        // The great dome is hollow up to its crown, and the drum shows its own windows.
        let mut y = GREAT_EAVES;
        while y < CROWN - 0.1 {
            let top = (y + 0.6).min(CROWN);
            let r = [inside::dome((y + top) / 2.), great.radius((y + top) / 2.)];
            ring(&mut s.m, Vec2::ZERO, [0., TAU], 16, r, [y, top]);
            y = top;
        }
        for i in 0..8 {
            let out = radial(2 * i + 1, 16);
            let p = Panel::wall(point(out * DRUM[0], 16.), point(out, 0.));
            window(&mut s.m, &p, [0.65, 2.1]);
        }
    }
}

/// `line` of shares, `r` wide and from `lo` to `hi`.
fn swell([lo, hi]: [f32; 2], r: f32, every: usize) -> Vec<(f32, f32)> {
    let last = BULB.len() - 1;
    let kept = BULB.iter().enumerate();
    kept.filter(|(i, _)| i % every == 0 || *i == last)
        .map(|(_, (w, t))| (w * r, lo + (hi - lo) * t))
        .collect()
}

impl Dome {
    /// The bulb's radius at `y`, across its flats.
    fn radius(&self, y: f32) -> f32 {
        let line = swell([self.y[0], self.y[1]], self.bulb[0], 1);
        let w = line.windows(2).find(|w| y <= w[1].1);
        let [(r0, y0), (r1, y1)] = w.map_or([line[10]; 2], |w| [w[0], w[1]]);
        let t = (y - y0) / (y1 - y0).max(1e-3);
        (r0 + (r1 - r0) * t) * (PI / 8.).cos()
    }

    /// Draw it, solid from `solid` up.
    fn draw(&self, s: &mut Site, solid: f32) {
        let [eaves, bulb, lantern, small, neck, ball, tip] = self.y;
        let every = s.steps(1, 2, 3);
        let c = self.at;
        let m = &mut s.m;
        let r = self.bulb[0];
        // The eaves' soffit, its edge, and the gutter behind the gold.
        let lip = [
            (self.wall - 0.05, eaves - 0.55),
            (0.96 * r, eaves - 0.3),
            (1.04 * r, eaves - 0.3),
            (1.04 * r, eaves + 0.02),
            (0.9 * r, eaves + 0.02),
        ];
        lathe_sides(m.part(EAVE), c, &lip, 8, 0.);
        let great = swell([eaves, bulb], r, every);
        lathe_sides(m.part(GILT), c, &great, 8, 0.);
        let w = self.lantern;
        let post = [
            (w, bulb - 0.15),
            (w, lantern - 0.3),
            (1.14 * w, lantern - 0.22),
            (1.14 * w, lantern),
            (0.8 * w, lantern),
        ];
        lathe_sides(m.part(STUCCO), c, &post, 8, 0.);
        let little = swell([lantern, small], self.bulb[1], every);
        lathe_sides(m.part(GILT), c, &little, 8, 0.);
        let k = self.bulb[1] / 1.4;
        let n = s.steps(8, 6, 4);
        let stalk = [(0.42 * k, small - 0.1), (0.34 * k, neck)];
        lathe_sides(s.m.part(STUCCO), c, &stalk, n, 0.);
        let high = ball - neck;
        let orb = [
            (0.36 * k, neck),
            (0.56 * k, neck + 0.08 * high),
            (0.36 * k, neck + 0.22 * high),
            (0.52 * k, neck + 0.42 * high),
            (0.3 * k, neck + 0.66 * high),
            (0.1 * k, neck + 0.84 * high),
            (0., ball),
        ];
        lathe_sides(s.m.part(GILT), c, &orb, n, 0.);
        let mut whole: Vec<(f32, f32)> = great.into_iter().filter(|p| p.1 >= solid).collect();
        whole.insert(0, (self.radius(solid), solid));
        whole.extend([(w, bulb), (w, lantern)]);
        whole.extend(little);
        whole.extend([(0.4 * k, neck), (0.5 * k, ball)]);
        round_colliders(&mut s.m, c, &whole);
        let r = 0.05 * k;
        s.beam(GILT, point(c, ball - 0.2), point(c, tip), r);
        let long = tip - ball;
        for (t, half) in [(0.62, 0.3), (0.84, 0.15)] {
            let arm = Vec3::X * half * long;
            let at = point(c, ball + t * long);
            s.beam(GILT, at - arm, at + arm, r);
        }
        if s.near() {
            self.niches(s);
        }
    }

    /// An arched niche in each side of the lantern.
    fn niches(&self, s: &mut Site) {
        let (lo, hi) = (self.y[1] + 0.25, self.y[2] - 0.5);
        let wide = 0.42 * self.lantern;
        for i in 0..8 {
            let out = radial(2 * i + 1, 16);
            let at = self.at + out * self.lantern * (PI / 8.).cos();
            let p = Panel::wall(point(at, lo), point(out, 0.));
            p.paint(
                &mut s.m,
                TRIM,
                0.02,
                &arched(wide + 0.14, hi - lo + 0.07, 5),
            );
            let dark = if self.lit { PANES } else { HOLLOW };
            p.paint(&mut s.m, dark, 0.05, &arched(wide, hi - lo, 5));
            if self.lit && s.full() {
                icons::saint(&mut s.m, &p.placed(v2(0., 0.1), 0.8 * (hi - lo)), i, 0.06);
            }
        }
    }
}
