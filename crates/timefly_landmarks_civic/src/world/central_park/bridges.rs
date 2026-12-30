//! The two bridges everyone photographs: Bow Bridge over the Lake and Gapstow Bridge over the Pond.
//!
//! Each is laid out from the middle of its span: `+x` along the way over it, heights from the bed of
//! the water. The ground round them is the park's own; only a hand's breadth of the bed under the
//! middle is the landmark's.
use super::figures::clump;
use super::stonework::Rake;
use super::*;

const IRON: Colour = [222, 212, 188];
const RUSTY: Colour = [172, 158, 134];
const SCHIST: Colour = [128, 120, 108];
const RING: Colour = [150, 142, 128];
const PLANKS: Colour = [118, 92, 70];
const GRAVEL: Colour = [168, 156, 134];
const IVY: Colour = [84, 104, 56];

/// A bridge of one arch, in metres over the water's bed.
struct Span {
    /// How far from its middle the arch springs, and the bridge ends.
    spring: f32,
    end: f32,
    half_width: f32,
    /// The way over it at the crown and at the ends, and the arch's underside at both.
    deck: [f32; 2],
    under: [f32; 2],
    /// The arch's curve: a half ellipse at 0.5, a parabola at 1.
    curve: f32,
}

impl Span {
    fn deck_m(&self, x: f32) -> f32 {
        let t = x / self.end;
        self.deck[0] + (self.deck[1] - self.deck[0]) * t * t
    }
    fn under_m(&self, x: f32) -> f32 {
        let t = (x / self.spring).abs();
        if t >= 1. {
            return 0.;
        }
        self.under[1] + (self.under[0] - self.under[1]) * (1. - t * t).powf(self.curve)
    }
    /// The points along it where its curves are cut: closer where the arch is steep.
    fn cuts(&self, s: &Site) -> Vec<f32> {
        let n = s.steps(14, 8, 4) as i32;
        let arch = (-n..=n).map(|i| self.spring * (0.5 * PI * i as f32 / n as f32).sin());
        let mut cuts = vec![-self.end];
        cuts.extend(arch);
        cuts.push(self.end);
        cuts
    }

    /// The arch: its two faces, its underside and the way over it.
    fn draw(&self, s: &mut Site, side: Colour, below: Colour) {
        let w = self.half_width;
        for pair in self.cuts(s).windows(2) {
            let [a, b] = [pair[0], pair[1]];
            // The abutments stand just outside the springing.
            let nudge = 1e-3 * (b - a);
            let [u0, u1] = [self.under_m(a + nudge), self.under_m(b - nudge)];
            let [d0, d1] = [self.deck_m(a), self.deck_m(b)];
            for z in [-w, w] {
                let quad = [[a, u0], [b, u1], [b, d1], [a, d0]].map(|[x, y]| Vec3::new(x, y, z));
                face(s.m.part(side), &quad, Vec3::Z * z);
            }
            let across = |[x, y]: [f32; 2]| [Vec3::new(x, y, -w), Vec3::new(x, y, w)];
            for (y, c, out) in [([d0, d1], side, Vec3::Y), ([u0, u1], below, Vec3::NEG_Y)] {
                let ([p, q], [r, t]) = (across([a, y[0]]), across([b, y[1]]));
                face(s.m.part(c), &[p, q, t, r], out);
            }
            let [low, high] = [u0.min(u1), 0.5 * (d0 + d1)];
            let mid = Vec3::new(0.5 * (a + b), 0.5 * (low + high), 0.);
            s.m.collide(mid, Vec3::new(b - a, high - low, 2. * w));
        }
        for x in [-self.spring, self.spring] {
            let quad = [[-w, 0.], [w, 0.], [w, self.under[1]], [-w, self.under[1]]];
            let quad = quad.map(|[z, y]| Vec3::new(x, y, z));
            face(s.m.part(side), &quad, Vec3::NEG_X * x);
        }
    }

    /// A band along the bridge that keeps to its curve: `z` across it and `y` over the deck.
    fn band(&self, s: &mut Site, c: Colour, z: [f32; 2], y: [f32; 2]) {
        for pair in self.cuts(s).windows(2) {
            let mid = 0.5 * (pair[0] + pair[1]);
            let lift = self.deck_m(mid);
            let slope = (self.deck_m(pair[1]) - self.deck_m(pair[0])) / (pair[1] - pair[0]);
            let part = s.m.part(c);
            let at = |i: usize, y: f32, z: f32| {
                Vec3::new(pair[i], lift + slope * (pair[i] - mid) + y, z)
            };
            for (z, out) in [(z[0], Vec3::NEG_Z), (z[1], Vec3::Z)] {
                face(
                    part,
                    &[
                        at(0, y[0], z),
                        at(1, y[0], z),
                        at(1, y[1], z),
                        at(0, y[1], z),
                    ],
                    out,
                );
            }
            for (y, out) in [(y[0], Vec3::NEG_Y), (y[1], Vec3::Y)] {
                face(
                    part,
                    &[
                        at(0, y, z[0]),
                        at(1, y, z[0]),
                        at(1, y, z[1]),
                        at(0, y, z[1]),
                    ],
                    out,
                );
            }
        }
    }

    /// Keeps the fly from going through a railing `high` over the deck.
    fn rail_collides(&self, s: &mut Site, high: f32) {
        for z in [-self.half_width, self.half_width] {
            for i in 0..12 {
                let x = self.end * ((i as f32 + 0.5) / 6. - 1.);
                let mid = Vec3::new(x, self.deck_m(x) + 0.5 * high, z * 0.97);
                s.m.collide(mid, Vec3::new(self.end / 6., high, 0.2));
            }
        }
    }

    /// The banks that carry the way down from both ends of the bridge to the ground, which is `down`
    /// high at `far` from the middle.
    fn banks(&self, s: &mut Site, c: Colour, far: [f32; 2], down: [f32; 2]) {
        let w = self.half_width - 0.3;
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            let [near, far] = [side * self.end, side * far[i]];
            let [high, low] = [self.deck_m(self.end), down[i]];
            let (x, top) = if side < 0. {
                ([far, near], [low, high])
            } else {
                ([near, far], [high, low])
            };
            let z = [-w, w];
            Rake {
                x,
                z,
                foot: 0.,
                top,
            }
            .draw(s, c);
            for z in [-w, w] {
                let out = z.signum();
                let edge = |x: f32, y: f32| Vec3::new(x, y - 0.04, z);
                let toe = |x: f32, y: f32| Vec3::new(x, 0.3, z + out * 1.6 * y);
                let quad = [
                    edge(near, high),
                    edge(far, low),
                    toe(far, low),
                    toe(near, high),
                ];
                face(s.m.part(TURF), &quad, Vec3::new(0., 1., out));
                let end = [edge(near, high), toe(near, high), Vec3::new(near, 0., z)];
                face(s.m.part(TURF), &end, Vec3::NEG_X * side);
            }
        }
    }
}

/// Bow Bridge: cast iron painted cream, in one low curve like an archer's bow, with eight great urns
/// on its piers.
pub(super) fn bow(s: &mut Site) {
    /// The Lake's surface over the bed.
    const LAKE: f32 = 2.3;
    let span = Span {
        curve: 1.,
        spring: 13.3,
        end: 21.6,
        half_width: 2.35,
        deck: [LAKE + 3.45, LAKE + 2.35],
        under: [LAKE + 2.7, LAKE + 0.75],
    };
    let iron = if s.phase == Some("bare") { RUSTY } else { IRON };
    let shade = [150, 142, 122];
    s.with_finish(Finish::PaintedSteel, |s| span.draw(s, iron, shade));
    let w = span.half_width;
    s.with_finish(Finish::Planking, |s| {
        span.band(s, PLANKS, [-w + 0.3, w - 0.3], [-0.05, 0.04]);
    });
    for z in [-w, w] {
        let out = z.signum();
        let ribs = |from: f32, to: f32| {
            [
                (z - out * from).min(z + out * to),
                (z - out * from).max(z + out * to),
            ]
        };
        // The mouldings along its face and the rails over them.
        span.band(s, iron, ribs(0., 0.14), [-0.42, -0.02]);
        span.band(s, iron, ribs(0.12, 0.1), [0.04, 0.16]);
        span.band(s, iron, ribs(0.14, 0.12), [0.88, 1.02]);
        if s.full() {
            hoops(s, &span, iron, z);
            spandrels(s, &span, [iron, shade], z);
        } else {
            span.band(s, shade, ribs(0.02, 0.02), [0.16, 0.88]);
        }
    }
    span.rail_collides(s, 1.);
    let urns = matches!(s.phase, Some("new" | "urns"));
    for x in [-20.9, -14.3, 14.3, 20.9] {
        for z in [-w - 0.1, w + 0.1] {
            let deck = span.deck_m(x);
            let stone = [186, 170, 142];
            s.with_finish(Finish::Stone, |s| {
                s.block(stone, [x, z, 1.3, 0.9], 0., deck - 0.4)
            });
            s.block(iron, [x, z, 1., 0.72], deck - 0.4, deck + 1.1);
            s.block(iron, [x, z, 1.2, 0.9], deck + 1.1, deck + 1.22);
            if urns {
                let y = deck + 1.22;
                let bowl = [
                    (0.3, y),
                    (0.14, y + 0.25),
                    (0.42, y + 0.5),
                    (0.62, y + 0.72),
                    (0.56, y + 0.78),
                ];
                s.roundel(iron, [x, z], &bowl);
                s.roundel(
                    [88, 122, 60],
                    [x, z],
                    &[(0.55, y + 0.76), (0.42, y + 1.05), (0., y + 1.2)],
                );
            }
        }
    }
    span.banks(s, GRAVEL, [30., 31.], [LAKE + 1.7, LAKE + 1.8]);
}

/// The interlocked rings of a railing.
fn hoops(s: &mut Site, span: &Span, c: Colour, z: f32) {
    let n = (2. * span.end / 0.62) as usize;
    let part = s.m.part(c);
    for x in bays(2. * span.end - 0.3, n) {
        let mid = Vec3::new(x, span.deck_m(x) + 0.52, z);
        for k in 0..8 {
            let at = |k: usize, r: f32| {
                let d = radial(k, 8) * r;
                mid + Vec3::new(d.x, d.y, 0.)
            };
            let quad = [at(k, 0.39), at(k + 1, 0.39), at(k + 1, 0.29), at(k, 0.29)];
            face(part, &quad, Vec3::Z);
            face(part, &quad, Vec3::NEG_Z);
        }
    }
}

/// The ironwork between the arch and the way over it: sunk panels that shorten toward the crown.
fn spandrels(s: &mut Site, span: &Span, [iron, shade]: [Colour; 2], z: f32) {
    let out = z.signum();
    for i in 0..18 {
        let x = span.spring * ((i as f32 + 0.5) / 9. - 1.);
        let half = 0.42 * span.spring / 9.;
        let foot = span.under_m(x.abs() + half).max(span.under[1]) + 0.22;
        let head = span.deck_m(x.abs() + half) - 0.5;
        if head - foot < 0.12 {
            continue;
        }
        let wall = Wall::new([x, z], [0., out], s.lod);
        let panel = Opening::new(0., 2. * half, foot, head, Head::Flat);
        wall.pane(s.m.part(shade), panel, 0.02);
        let r = 0.5 * (head - foot).min(2. * half) - 0.05;
        let ring = Opening::new(
            0.,
            2. * r,
            0.5 * (foot + head) - r,
            0.5 * (foot + head) + r,
            Head::Round,
        );
        wall.frame(s.m.part(iron), ring, 0.07, 0.05);
    }
    // The rib along the arch's edge.
    for pair in span.cuts(s).windows(2) {
        let [a, b] = [
            pair[0].max(-span.spring + 0.01),
            pair[1].min(span.spring - 0.01),
        ];
        if b - a < 0.05 {
            continue;
        }
        let at = |x: f32, up: f32| Vec3::new(x, span.under_m(x) + up, z + 0.12 * out);
        let quad = [at(a, 0.), at(b, 0.), at(b, 0.2), at(a, 0.2)];
        face(s.m.part(iron), &quad, Vec3::Z * out);
    }
}

/// Gapstow Bridge: rough schist over the Pond since 1896, and before it a bridge of wood with an iron
/// railing.
pub(super) fn gapstow(s: &mut Site) {
    /// The Pond's surface over the bed.
    const POND: f32 = 1.8;
    let timber = s.phase == Some("timber");
    let span = Span {
        curve: 0.5,
        spring: 7.,
        end: 11.6,
        half_width: 3.,
        deck: [POND + 4.3, POND + 3.4],
        under: if timber {
            [POND + 3.75, POND + 2.]
        } else {
            [POND + 3.35, POND + 0.1]
        },
    };
    let w = span.half_width;
    if timber {
        s.with_finish(Finish::Timber, |s| span.draw(s, PLANKS, [96, 76, 58]));
        for z in [-w + 0.1, w - 0.1] {
            for y in [[0.42, 0.5], [0.98, 1.08]] {
                span.band(s, IRON, [z - 0.05, z + 0.05], y);
            }
            for x in bays(2. * span.end, s.steps(24, 12, 6)) {
                let foot = Vec3::new(x, span.deck_m(x), z);
                s.rod(IRON, foot, foot + 1.05 * Vec3::Y, 0.04);
            }
        }
    } else {
        s.with_finish(Finish::Stone, |s| {
            span.draw(s, SCHIST, [96, 90, 82]);
            for z in [-w + 0.25, w - 0.25] {
                span.band(s, SCHIST, [z - 0.25, z + 0.25], [-0.1, 0.95]);
                span.band(s, RING, [z - 0.3, z + 0.3], [0.95, 1.07]);
            }
        });
        if s.near() {
            voussoirs(s, &span);
        }
        if s.full() {
            for out in [-1., 1.] {
                ivy(s, &span, out);
            }
        }
        // A boulder ends each parapet.
        for x in [-span.end + 0.4, span.end - 0.4] {
            for z in [-w + 0.1, w - 0.1] {
                clump(s, SCHIST, Vec2::new(x, z), span.deck_m(x) - 0.3, [1.0, 2.1]);
            }
        }
    }
    span.rail_collides(s, 1.);
    s.with_finish(Finish::Asphalt, |s| {
        if !timber {
            span.band(s, [138, 132, 124], [-w + 0.5, w - 0.5], [-0.05, 0.04]);
        }
    });
    span.banks(s, GRAVEL, [25., 27.], [POND + 1.5, POND + 3.7]);
}

/// A mat of ivy over the face on the side `out`, from the parapet down to an uneven edge: leaves
/// that hang from the wall and stand off it at their tips.
fn ivy(s: &mut Site, span: &Span, out: f32) {
    let greens = [IVY, [112, 134, 58], [70, 92, 48]];
    let z = out * (span.half_width + 0.06);
    let across = 0.42;
    let n = (2. * (span.end - 1.5) / across) as usize;
    for i in 0..n {
        let x = (i as f32 - 0.5 * n as f32) * across;
        let ragged = (1.3 * x + out).sin() + 0.7 * (2.9 * x + 1.).sin() + 0.3 * (7.1 * x).sin();
        let top = span.deck_m(x) + 0.75 + 0.12 * (5.3 * x).sin();
        let foot = (top - 1.1 - 0.9 * ragged).max(span.under_m(x) - 0.2);
        for k in 0..((top - foot).max(0.) / 0.3) as usize {
            let at = |dx: f32, dy: f32, off: f32| {
                let x = x + dx + if k % 2 == 0 { 0. } else { 0.5 * across };
                Vec3::new(x, top - 0.3 * k as f32 + dy, z + out * off)
            };
            let leaf = [
                at(-0.28, -0.1, 0.03),
                at(0., -0.58, 0.16),
                at(0.28, -0.1, 0.03),
                at(0., 0.08, 0.),
            ];
            let c = greens[(i * 7 + k * 5 + i / 3) % 3];
            face(s.m.part(c), &leaf, Vec3::new(0., 0.3, out));
        }
    }
}

/// The long stones that ring the arch.
fn voussoirs(s: &mut Site, span: &Span) {
    let n = s.steps(26, 14, 8);
    for i in 0..n {
        // The arch rises as a half ellipse.
        let at = |k: f32, r: f32| {
            let a = PI * k / n as f32;
            let rise = span.under[0] - span.under[1];
            let p = Vec2::new(-a.cos(), a.sin());
            Vec2::new(p.x * (span.spring + r), span.under[1] + p.y * (rise + r))
        };
        let [a, b] = [i as f32 + 0.06, i as f32 + 0.94];
        let long = 0.72 + 0.12 * (i % 3) as f32;
        for z in [-span.half_width - 0.05, span.half_width + 0.05] {
            let quad = [at(a, 0.), at(b, 0.), at(b, long), at(a, long)];
            let quad = quad.map(|p| Vec3::new(p.x, p.y.min(span.deck_m(p.x)), z));
            face(s.m.part(RING), &quad, Vec3::Z * z);
        }
    }
}
