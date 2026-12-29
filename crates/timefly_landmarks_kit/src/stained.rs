//! Stained glass: pointed windows of leaded lights under traceried heads, and rose windows. Each
//! is laid out flat, as [`crate::ornament`]'s panels are: small panes of coloured glass
//! ([`Finish::Stained`]) over black lead and the stone of the tracery, a few centimetres proud of
//! a solid wall. A church lays one set on the inside of its wall and another on the outside, for
//! glass looks nothing alike from the two: aglow with the day from within, dull from without.

use std::f32::consts::{PI, TAU};

use crate::prelude::*;

use super::models::{Finish, Lod, Look, Model, Side};
use super::ornament::Panel;
use super::parts::face;

type Colour = [u8; 3];

/// The lead between the panes, and the iron bars that hold them.
const LEAD: Colour = [30, 30, 34];
/// How far each layer of a window stands over the one behind it (m).
const LAYER_M: f32 = 0.012;

/// The colours of one window's glass.
#[derive(Clone, Copy, Debug)]
pub struct Glass {
    /// The grounds behind the pictures, one light's and the next's.
    pub fields: [Colour; 2],
    /// The strips round each.
    pub borders: [Colour; 2],
    /// The grounds of the round and square pictures set in them.
    pub medals: [Colour; 2],
    /// The robes of the figures in the pictures, and their faces.
    pub robes: [Colour; 3],
    pub faces: Colour,
    pub halo: Colour,
}

const BLUE: Colour = [18, 40, 158];
const RUBY: Colour = [160, 12, 30];
const SKY: Colour = [70, 122, 200];
const GOLD: Colour = [214, 146, 34];
const GREEN: Colour = [30, 112, 70];
const VIOLET: Colour = [92, 38, 132];
const PEARL: Colour = [208, 190, 152];
const GRISAILLE: Colour = [186, 194, 182];

/// Paris in the 1240s: deep blue and ruby, with a little of everything else.
pub const PARIS: Glass = Glass {
    fields: [BLUE, RUBY],
    borders: [RUBY, BLUE],
    medals: [RUBY, BLUE],
    robes: [GREEN, SKY, GOLD],
    faces: PEARL,
    halo: GOLD,
};
/// Notre-Dame's north rose: blue and violet round its prophets.
pub const NORTH_ROSE: Glass = Glass {
    fields: [BLUE, VIOLET],
    borders: [RUBY, SKY],
    medals: [SKY, BLUE],
    robes: [RUBY, PEARL, GREEN],
    faces: PEARL,
    halo: GOLD,
};
/// Its south rose, which faces the sun: mostly red.
pub const SOUTH_ROSE: Glass = Glass {
    fields: [RUBY, VIOLET],
    borders: [BLUE, GOLD],
    medals: [BLUE, RUBY],
    robes: [GOLD, SKY, PEARL],
    faces: PEARL,
    halo: GOLD,
};
/// Pale painted glass that lets the light in, as the canons of the eighteenth century and the
/// restorers of the nineteenth had it, in a coloured border.
pub const PALE_GLASS: Glass = Glass {
    fields: [GRISAILLE, GRISAILLE],
    borders: [SKY, GOLD],
    medals: [PEARL, GRISAILLE],
    robes: [GRISAILLE, PEARL, GRISAILLE],
    faces: PEARL,
    halo: GOLD,
};

/// The outline of a pointed light `wide` across and `high` to its point, its foot at `foot`: the
/// arch's two arcs are struck from each other's springing. `n` chords to an arc.
pub fn pointed(foot: Vec2, [wide, high]: [f32; 2], n: usize) -> Vec<Vec2> {
    let half = 0.5 * wide;
    let spring = high - rise(wide);
    let arc = (0..=2 * n).map(|k| {
        let up = |a: f32| Vec2::new(wide * a.cos() - half, spring + wide * a.sin());
        let a = PI / 3.0 * (k.min(2 * n - k) as f32 / n as f32);
        let p = up(a);
        if k <= n { p } else { Vec2::new(-p.x, p.y) }
    });
    [Vec2::new(-half, 0.0), Vec2::new(half, 0.0)]
        .into_iter()
        .chain(arc)
        .map(|p| foot + p)
        .collect()
}

/// How far the point of an arch `wide` across stands over its springing.
pub fn rise(wide: f32) -> f32 {
    0.5 * 3.0_f32.sqrt() * wide
}

fn disc(c: Vec2, r: f32, n: usize) -> Vec<Vec2> {
    (0..n)
        .map(|k| c + Vec2::from_angle(TAU * (k as f32 + 0.5) / n as f32) * r)
        .collect()
}

/// Stained glass on the way to a model: its panes, gathered so that each colour is one part.
pub struct Stained {
    side: Side,
    lod: Lod,
    stone: Colour,
    glass: Glass,
    panes: Vec<(Look, Vec<Vec3>, Vec3)>,
}

impl Stained {
    /// Windows seen from `side`, whose tracery is of `stone`: from inside, dark against the light.
    pub fn new(side: Side, lod: Lod, stone: Colour, glass: Glass) -> Self {
        Self {
            side,
            lod,
            stone,
            glass,
            panes: Vec::new(),
        }
    }

    /// The windows that follow are of other glass.
    pub fn of(&mut self, glass: Glass) -> &mut Self {
        self.glass = glass;
        self
    }

    fn lay(&mut self, panel: &Panel, look: Look, layer: usize, outline: &[Vec2]) {
        let out = panel.right.cross(panel.up).normalize();
        let lift = out * (LAYER_M * layer as f32);
        let ring = outline.iter().map(|&p| panel.point(p) + lift).collect();
        self.panes.push((look, ring, out));
    }

    /// A pane of `colour` in `layer`, convex.
    fn pane(&mut self, panel: &Panel, colour: Colour, layer: usize, outline: &[Vec2]) {
        let colour = colour.map(|c| (f32::from(c) * self.side.daylit()) as u8);
        let finish = Finish::Stained(self.side);
        self.lay(panel, Look { colour, finish }, layer, outline);
    }

    fn matte(&mut self, panel: &Panel, colour: Colour, layer: usize, outline: &[Vec2]) {
        self.lay(panel, Look::matte(colour), layer, outline);
    }

    fn by_lod(&self, full: usize, mid: usize, far: usize) -> usize {
        match self.lod {
            Lod::Full => full,
            Lod::Mid => mid,
            Lod::Far => far,
        }
    }

    /// A window of `lights` lights (a power of two) under a head of tracery, its sill's middle at
    /// `sill`: each pair of lights shares an arch with a round light in its head.
    pub fn window(&mut self, sill: &Panel, [wide, high]: [f32; 2], lights: usize) {
        let arcs = self.by_lod(6, 4, 2);
        let whole = pointed(Vec2::ZERO, [wide, high], arcs);
        if self.lod == Lod::Far {
            self.pane(sill, self.glass.fields[0], 1, &whole);
            return;
        }
        self.matte(sill, self.stone, 1, &whole);
        self.bay(sill, 0.0, [wide, high - rise(wide)], lights, 0);
    }

    /// The lights of the arch `wide` across that springs `spring` up, about `x`, the first of them
    /// the window's number `first`.
    fn bay(&mut self, sill: &Panel, x: f32, [wide, spring]: [f32; 2], lights: usize, first: usize) {
        let bar = 0.05 * wide.min(1.6) + 0.02;
        if lights < 2 {
            let size = [wide - 2.0 * bar, spring + rise(wide) - 2.5 * bar];
            self.light(sill, Vec2::new(x, bar), size, first);
            return;
        }
        // The round light touches the arch and the two lights under it.
        let c = Vec2::new(x, spring + 0.559 * wide);
        self.roundel(sill, c, 0.25 * wide - bar, first);
        for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
            let half = [0.5 * wide, spring];
            let next = first + k * lights / 2;
            self.bay(sill, x + 0.25 * s * wide, half, lights / 2, next);
        }
    }

    /// One light: a border round a coloured ground, with a stack of pictures up it.
    fn light(&mut self, sill: &Panel, foot: Vec2, [wide, high]: [f32; 2], number: usize) {
        let full = self.lod == Lod::Full;
        let arcs = self.by_lod(4, 2, 1);
        let g = self.glass;
        let inset = |by: f32| {
            let foot = foot + Vec2::Y * by;
            pointed(foot, [wide - 2.0 * by, high - 2.5 * by], arcs)
        };
        self.pane(sill, g.borders[number % 2], 2, &inset(0.0));
        if full {
            self.matte(sill, LEAD, 3, &inset(0.09 * wide));
        }
        self.pane(sill, g.fields[number % 2], 4, &inset(0.12 * wide));
        let r = 0.31 * wide;
        let top = high - rise(wide) + 0.25 * wide;
        let rows = (top / (2.35 * r)).floor().max(1.0);
        let pitch = top / rows;
        for row in 0..rows as usize {
            let c = foot + Vec2::Y * ((row as f32 + 0.5) * pitch + 0.06 * wide);
            self.picture(sill, c, r, row + number);
            if full && row > 0 {
                let bar = Vec2::new(0.38 * wide, 0.012);
                let mid = c - Vec2::Y * (0.5 * pitch);
                self.matte(sill, LEAD, 5, &quad(mid, bar));
                for s in [-1.0f32, 1.0] {
                    let leaf = disc(mid + Vec2::X * (s * 0.27 * wide), 0.07 * wide, 4);
                    self.pane(sill, g.robes[(row + number) % 3], 6, &leaf);
                }
                let boss = disc(mid, 0.09 * wide, 4);
                self.pane(sill, g.medals[(row + number) % 2], 6, &boss);
            }
        }
    }

    /// A picture `r` in radius: a figure or two on a ground of its own, in a round, a square or a
    /// pointed frame by turns.
    fn picture(&mut self, panel: &Panel, c: Vec2, r: f32, number: usize) {
        let g = self.glass;
        let sides = [10, 4, 8][number % 3];
        if self.lod != Lod::Full {
            self.pane(panel, g.medals[number % 2], 5, &disc(c, r, 4));
            return;
        }
        self.matte(panel, LEAD, 5, &disc(c, 1.12 * r, sides));
        self.pane(panel, g.medals[number % 2], 6, &disc(c, r, sides));
        let two = number % 2 == 1;
        let places: &[f32] = if two { &[-0.36, 0.36] } else { &[0.0] };
        for (k, &x) in places.iter().enumerate() {
            let at = |u: f32, v: f32| c + r * Vec2::new(x + u, v);
            let w = if two { 0.24 } else { 0.36 };
            // A cloak over a tunic, a halo and a face.
            for (s, robe) in [(-1.0f32, number + k), (1.0, number + k + 1)] {
                let half = [
                    at(0.0, -0.66),
                    at(s * w, -0.6),
                    at(s * 0.55 * w, 0.2),
                    at(0.0, 0.26),
                ];
                self.pane(panel, g.robes[robe % 3], 7, &half);
            }
            self.pane(panel, g.halo, 7, &disc(at(0.0, 0.42), 0.19 * r, 5));
            self.pane(panel, g.faces, 8, &disc(at(0.0, 0.4), 0.11 * r, 4));
        }
    }

    /// A round light in a window's head: a flower of six petals.
    fn roundel(&mut self, panel: &Panel, c: Vec2, r: f32, number: usize) {
        let g = self.glass;
        self.pane(
            panel,
            g.borders[number % 2],
            2,
            &disc(c, r, self.by_lod(14, 8, 6)),
        );
        if self.lod != Lod::Full {
            self.pane(panel, g.fields[number % 2], 3, &disc(c, 0.75 * r, 8));
            return;
        }
        self.matte(panel, LEAD, 3, &disc(c, 0.9 * r, 16));
        for k in 0..6 {
            let at = c + Vec2::from_angle(TAU * k as f32 / 6.0) * 0.57 * r;
            self.pane(panel, g.fields[(k + number) % 2], 4, &disc(at, 0.27 * r, 8));
        }
        self.pane(panel, g.medals[0], 4, &disc(c, 0.26 * r, 8));
    }

    /// A rose window `r` in radius about `middle`: `petals` lights round its eye and twice as many
    /// round those, between spokes of stone. Its spokes lean by `sweep` (radians from eye to rim),
    /// as flames do.
    pub fn rose(&mut self, middle: &Panel, r: f32, petals: usize, sweep: f32) {
        let g = self.glass;
        if self.lod == Lod::Far {
            self.matte(middle, self.stone, 1, &disc(Vec2::ZERO, r, 12));
            self.pane(middle, g.fields[0], 2, &disc(Vec2::ZERO, 0.9 * r, 12));
            return;
        }
        self.matte(
            middle,
            self.stone,
            1,
            &disc(Vec2::ZERO, r, self.by_lod(40, 24, 12)),
        );
        self.roundel(middle, Vec2::ZERO, 0.15 * r, 0);
        for (ring, n, [r0, r1]) in [(0, petals, [0.18, 0.55]), (1, 2 * petals, [0.58, 0.94])] {
            for k in 0..n {
                let turn = TAU * (k as f32 + 0.5 * ring as f32) / n as f32;
                self.petal(
                    middle,
                    turn,
                    [r0 * r, r1 * r],
                    PI / n as f32,
                    sweep,
                    k + ring,
                );
            }
        }
    }

    /// One light of a rose, from `r0` to `r1` about the bearing `turn`, within `half` of it.
    fn petal(
        &mut self,
        middle: &Panel,
        turn: f32,
        [r0, r1]: [f32; 2],
        half: f32,
        sweep: f32,
        number: usize,
    ) {
        let g = self.glass;
        // A point `t` of the way out and `u` of the half width across, `by` metres in from the edge.
        let at = |t: f32, u: f32, by: f32| {
            let radius = r0 + by + (r1 - r0 - 2.0 * by) * t;
            let across = (radius * half - 0.014 * r1 - by).max(0.02) * u;
            let lean = sweep * (radius - r0) / r1;
            Vec2::from_angle(turn + lean).rotate(Vec2::new(radius, across))
        };
        let light = |by: f32| {
            [
                at(0.0, -1.0, by),
                at(0.72, -1.0, by),
                at(0.93, -0.6, by),
                at(1.0, 0.0, by),
                at(0.93, 0.6, by),
                at(0.72, 1.0, by),
                at(0.0, 1.0, by),
            ]
        };
        let rim = 0.02 * r1;
        self.pane(middle, g.borders[number % 2], 2, &light(0.0));
        if self.lod == Lod::Full {
            self.matte(middle, LEAD, 3, &light(0.7 * rim));
        }
        self.pane(middle, g.fields[number % 2], 4, &light(rim));
        let wide = 0.62 * (r1 * half - 0.03 * r1);
        let c = at(0.66, 0.0, 0.0);
        // The pictures of a rose stand upright in the frame of the petal they fill.
        let own = Panel {
            at: middle.point(c),
            right: middle.right * c.y / c.length() - middle.up * c.x / c.length(),
            up: middle.right * c.x / c.length() + middle.up * c.y / c.length(),
        };
        self.picture(
            &own,
            Vec2::ZERO,
            wide.min(0.3 * (r1 - r0)),
            3 * number + number / 2,
        );
        if self.lod == Lod::Full {
            let boss = disc(at(0.2, 0.0, 0.0), 0.06 * (r1 - r0), 6);
            self.pane(middle, g.robes[number % 3], 5, &boss);
        }
    }

    /// Hang it all in `m`.
    pub fn draw(self, m: &mut Model) {
        let mut looks: Vec<Look> = Vec::new();
        for (look, ..) in &self.panes {
            if !looks.contains(look) {
                looks.push(*look);
            }
        }
        for look in looks {
            let part = m.finished_part(look.finish, look.colour);
            for (_, ring, out) in self.panes.iter().filter(|p| p.0 == look) {
                face(part, ring, *out);
            }
        }
    }
}

fn quad(c: Vec2, half: Vec2) -> [Vec2; 4] {
    [
        c - half,
        c + Vec2::new(half.x, -half.y),
        c + half,
        c + Vec2::new(-half.x, half.y),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALL: Panel = Panel {
        at: Vec3::ZERO,
        right: Vec3::X,
        up: Vec3::Y,
    };

    fn drawn(lod: Lod, f: impl FnOnce(&mut Stained)) -> Model {
        let mut s = Stained::new(Side::Inside, lod, [200, 190, 170], PARIS);
        f(&mut s);
        let mut m = Model::default();
        s.draw(&mut m);
        m
    }

    #[test]
    fn a_window_stays_in_its_arch_and_looks_out_of_the_wall() {
        for (lod, lights) in [(Lod::Full, 4), (Lod::Mid, 2), (Lod::Far, 1)] {
            let m = drawn(lod, |s| s.window(&WALL, [4.8, 15.0], lights));
            let spring = 15.0 - rise(4.8);
            for t in m.triangles() {
                assert!((t[1] - t[0]).cross(t[2] - t[0]).z > 0.0, "{lod:?}: {t:?}");
                for p in t {
                    assert!(p.x.abs() < 2.401 && p.y > -1e-3, "{lod:?}: {p}");
                    let far = Vec2::new(p.x.abs() + 2.4, (p.y - spring).max(0.0)).length();
                    assert!(far < 4.81, "{lod:?}: {p} is out of the arch");
                    assert!((0.0..0.1).contains(&p.z), "{lod:?}: {p}");
                }
            }
        }
    }

    #[test]
    fn a_rose_fills_its_circle_with_many_colours() {
        for sweep in [0.0, 0.5] {
            let m = drawn(Lod::Full, |s| s.rose(&WALL, 5.0, 16, sweep));
            let mut reach = 0.0f32;
            for t in m.triangles() {
                assert!((t[1] - t[0]).cross(t[2] - t[0]).z > -1e-4, "{t:?}");
                reach = t.iter().fold(reach, |r, p| r.max(p.xy().length()));
            }
            assert!((reach - 5.0).abs() < 1e-3, "{reach}");
            let stained = Finish::Stained(Side::Inside);
            let looks = m.looks();
            let colours = looks.iter().filter(|(l, _)| l.finish == stained).count();
            assert!(colours >= 6, "{colours}");
        }
    }

    #[test]
    fn less_is_drawn_farther_off() {
        let count = |lod| {
            let m = drawn(lod, |s| {
                s.window(&WALL, [4.8, 15.0], 4);
                s.rose(&WALL, 5.0, 12, 0.0);
            });
            m.triangles().count()
        };
        let [full, mid, far] = [Lod::Full, Lod::Mid, Lod::Far].map(count);
        assert!(
            full < 4_000 && 2 * mid < full && 10 * far < mid,
            "{full} {mid} {far}"
        );
    }
}
