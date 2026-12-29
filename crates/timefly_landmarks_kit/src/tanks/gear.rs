//! A tank's running gear: its tracks, wheels and rollers on one side, drawn at each step of a
//! track link's way round, so that it rolls when the steps are shown one after another.
use super::Tint;
use crate::castles::Colour;
use crate::geometry::Builder;
use crate::models::Model;
use crate::parts::face;
use crate::prelude::*;
use std::f32::consts::TAU;

/// How many steps the gear is drawn at ([`Gear::draw`]) before it looks the same again.
pub const STEPS: usize = 8;
/// One link in this many is caked in dry mud. It shows the track running where plain links, all
/// alike, would blur.
const MUDDY: usize = 4;
const LINK: Colour = [58, 55, 50];
const MUD: Colour = [104, 91, 70];
const TYRE: Colour = [38, 38, 38];
const STEEL: Colour = [82, 80, 74];
/// How thick (m) a track is.
const THICK: f32 = 0.09;

/// The running gear of a side, about the middle of its track on the ground.
pub struct Gear {
    /// The road wheels: how far ahead each axle is, and their radius.
    pub wheels: &'static [f32],
    pub radius: f32,
    /// The wheels at the track's front and back ends: ahead, up, radius.
    pub ends: [[f32; 3]; 2],
    /// Whether the front one drives the track.
    pub front_drive: bool,
    /// Rollers under the track's upper run: how far ahead, how high and their radius.
    pub rollers: (&'static [f32], f32, f32),
    /// More rounds that the track is stretched over: ahead, up, radius.
    pub shape: &'static [[f32; 3]],
    /// The width of the track, and the length of one link.
    pub track: f32,
    pub link: f32,
    /// Whether a plate fills the space between the track's runs, as on the first tanks.
    pub plated: bool,
}

/// The track as it lies: points round it, evenly spaced, each with the way the track runs there.
struct Belt {
    points: Vec<(Vec2, Vec2)>,
    link: f32,
}

impl Gear {
    /// The rounds the track lies on.
    fn rounds(&self) -> impl Iterator<Item = [f32; 3]> + '_ {
        let y = self.radius + THICK;
        let road = self.wheels.iter().map(move |&x| [x, y, self.radius]);
        road.chain(self.ends).chain(self.shape.iter().copied())
    }

    /// The outline of the rounds, each grown by `by` (m), counterclockwise seen from the right
    /// side with the front to the right.
    fn outline(&self, by: f32) -> Vec<Vec2> {
        const SIDES: usize = 40;
        let mut points: Vec<Vec2> = (self.rounds())
            .flat_map(|[x, y, r]| {
                (0..SIDES).map(move |k| {
                    Vec2::new(x, y) + Vec2::from_angle(TAU * k as f32 / SIDES as f32) * (r + by)
                })
            })
            .collect();
        points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
        let half = |points: &mut dyn Iterator<Item = Vec2>| {
            let mut out: Vec<Vec2> = Vec::new();
            for p in points {
                while let [.., a, b] = out[..]
                    && (b - a).perp_dot(p - a) <= 0.
                {
                    out.pop();
                }
                out.push(p);
            }
            out.pop();
            out
        };
        let mut ring = half(&mut points.iter().copied());
        ring.extend(half(&mut points.iter().rev().copied()));
        ring
    }

    /// The links' middles when the track has run `t` of the way until it looks the same again.
    fn belt(&self, t: f32) -> Belt {
        let ring = self.outline(THICK / 2.);
        let next = |i: usize| ring[(i + 1) % ring.len()];
        let length: f32 = (0..ring.len()).map(|i| ring[i].distance(next(i))).sum();
        let groups = (length / (self.link * MUDDY as f32)).round();
        let count = groups as usize * MUDDY;
        let link = length / count as f32;
        // The lower run goes back as the tank goes ahead: against the outline's order.
        let gone = t * link * MUDDY as f32;
        let points = (0..count)
            .map(|k| {
                let mut left = (k as f32 * link - gone).rem_euclid(length);
                let mut i = 0;
                while left > ring[i].distance(next(i)) && i + 1 < ring.len() {
                    left -= ring[i].distance(next(i));
                    i += 1;
                }
                let way = (next(i) - ring[i]).normalize();
                (ring[i] + way * left, way)
            })
            .collect();
        Belt { points, link }
    }

    /// How far (m) the tank goes until the gear looks the same again.
    pub fn period_m(&self) -> f32 {
        self.belt(0.).link * MUDDY as f32
    }

    /// The gear of the right side (`side` 1) or the left (-1), its track's middle `out` (m) from
    /// the tank's, at `step` of [`STEPS`].
    pub fn draw(&self, m: &mut Model, skin: Tint, side: f32, out: f32, step: usize) {
        let t = step as f32 / STEPS as f32;
        let at = |p: Vec2, z: f32| Vec3::new(p.x, p.y, side * (out + z));
        let belt = self.belt(t);
        let half = self.track / 2.;
        for (k, &(p, way)) in belt.points.iter().enumerate() {
            let muddy = k % MUDDY == 0;
            let b = m.part(if muddy { MUD } else { LINK });
            let turn = Quat::from_rotation_z(way.to_angle());
            let size = Vec3::new(0.88 * belt.link, THICK * 0.6, 2. * half);
            b.cuboid(at(p, 0.), size, turn);
            // The cleat stands outward.
            let cleat = p - way.perp() * THICK * 0.4;
            let size = Vec3::new(0.24 * belt.link, THICK * 0.45, 1.9 * half);
            b.cuboid(at(cleat, 0.), size, turn);
        }
        let period = belt.link * MUDDY as f32;
        let mut wheel = |[x, y, r]: [f32; 3], kind: Wheel| {
            Disc {
                at: at(Vec2::new(x, y), 0.),
                r,
                half: half * 0.8,
                side,
                // How often its pattern repeats round it, so that it too looks the same again.
                repeats: (TAU * r / period).round().max(1.) as usize,
                turned: t,
            }
            .draw(m, kind, skin);
        };
        for &x in self.wheels {
            wheel([x, self.radius + THICK, self.radius], Wheel::Road);
        }
        let [front, back] = self.ends;
        let (drive, idle) = if self.front_drive {
            (front, back)
        } else {
            (back, front)
        };
        wheel(drive, Wheel::Sprocket);
        wheel(idle, Wheel::Road);
        let (rollers, y, r) = self.rollers;
        for &x in rollers {
            wheel([x, y, r], Wheel::Roller);
        }
        if self.plated {
            let ring = self.outline(-0.14);
            for z in [-half * 0.9, half * 0.9] {
                let plate: Vec<Vec3> = ring.iter().map(|p| at(*p, z)).collect();
                face(m.part(skin.0), &plate, Vec3::Z * side * z.signum());
            }
        }
    }

    /// The outermost points of the track, for its box.
    pub fn reach(&self) -> [Vec2; 2] {
        let ring = self.outline(THICK);
        let lo = ring.iter().copied().reduce(Vec2::min).unwrap_or_default();
        [
            lo,
            ring.iter().copied().reduce(Vec2::max).unwrap_or_default(),
        ]
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Wheel {
    Road,
    Sprocket,
    Roller,
}

/// A wheel on an axle across the tank.
struct Disc {
    at: Vec3,
    r: f32,
    half: f32,
    side: f32,
    repeats: usize,
    /// How far it has turned toward looking the same again.
    turned: f32,
}

impl Disc {
    fn point(&self, a: f32, r: f32, z: f32) -> Vec3 {
        // Rolling ahead turns the top forward: clockwise seen from the right.
        let a = a - TAU * self.turned / self.repeats as f32;
        self.at + Vec3::new(r * a.cos(), r * a.sin(), self.side * z)
    }

    /// A band round the axle from one radius and depth to another.
    fn band(&self, b: &mut Builder, [r0, z0]: [f32; 2], [r1, z1]: [f32; 2], sides: usize) {
        for k in 0..sides {
            let [a, c] = [k, k + 1].map(|k| TAU * k as f32 / sides as f32);
            let corners = [
                self.point(a, r0, z0),
                self.point(c, r0, z0),
                self.point(c, r1, z1),
                self.point(a, r1, z1),
            ];
            let middle = corners.iter().sum::<Vec3>() / 4.;
            let radial = (middle - self.at).with_z(0.).normalize_or_zero();
            let run = Vec2::new(r1 - r0, z1 - z0);
            // A tread faces out from the axle (or in, where it runs back), a side away from the
            // tank.
            let up = if run.x == 0. { run.y } else { run.y.abs() };
            let out = radial * up + Vec3::Z * self.side * run.x.abs();
            face(b, &corners, out);
        }
    }

    fn draw(&self, m: &mut Model, kind: Wheel, skin: Tint) {
        let (r, h) = (self.r, self.half);
        if kind == Wheel::Roller {
            self.band(m.part(TYRE), [r, -h], [r, h], 10);
            self.band(m.part(skin.0), [0.02, h], [r, h], 10);
            return;
        }
        let tread = if kind == Wheel::Road {
            0.82 * r
        } else {
            0.8 * r
        };
        let rim = if kind == Wheel::Road { TYRE } else { STEEL };
        let b = m.part(rim);
        self.band(b, [r, -h], [r, h], 20);
        self.band(b, [tread, h], [r, h], 20);
        let b = m.part(skin.0);
        self.band(b, [tread, h], [tread, h - 0.07], 20);
        self.band(b, [0.42 * r, h - 0.01], [tread, h - 0.07], 20);
        self.band(b, [0.02, h + 0.03], [0.42 * r, h - 0.01], 12);
        // Holes between the spokes, or a sprocket's teeth.
        let count = if self.repeats <= 3 { 6 } else { self.repeats };
        for k in 0..count {
            let a = TAU * k as f32 / count as f32;
            let w = 0.28 * TAU / count as f32;
            let hole = [(-w, 0.5), (w, 0.5), (w, 0.72), (-w, 0.72)]
                .map(|(da, f)| self.point(a + da, f * r, h - 0.012 - 0.1 * (f - 0.42)));
            face(m.part([24, 24, 23]), &hole, Vec3::Z * self.side);
        }
        if kind == Wheel::Sprocket {
            let teeth = self.repeats * MUDDY;
            let b = m.part(STEEL);
            for k in 0..teeth {
                let a = TAU * k as f32 / teeth as f32;
                let w = 0.2 * TAU / teeth as f32;
                let tooth = [(-w, 0.98), (w, 0.98), (0.4 * w, 1.13), (-0.4 * w, 1.13)]
                    .map(|(da, f)| self.point(a + da, f * r, h * 0.86));
                face(b, &tooth, Vec3::Z * self.side);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tanks::art;
    use timefly_core::transport::tanks::Tank;

    #[test]
    fn a_track_closes_round_its_wheels_and_touches_the_ground() {
        for class in Tank::all() {
            let gear = &art::of(class).gear;
            for t in [0., 0.37, 0.99] {
                let belt = gear.belt(t);
                assert_eq!(belt.points.len() % MUDDY, 0, "{class:?}");
                assert!((0.8..1.25).contains(&(belt.link / gear.link)), "{class:?}");
                let n = belt.points.len();
                for i in 0..n {
                    let gap = belt.points[i].0.distance(belt.points[(i + 1) % n].0);
                    assert!(
                        gap < 1.02 * belt.link && gap > 0.6 * belt.link,
                        "{class:?} {gap}"
                    );
                }
            }
            let [lo, _] = gear.reach();
            assert!((0. ..0.02).contains(&(lo.y + 0.001)), "{class:?} {}", lo.y);
        }
    }

    /// After the last step the gear looks as it did at the first, and the links on the ground
    /// stay where they are while the tank rolls over them.
    #[test]
    fn the_track_lies_still_on_the_ground_as_the_tank_rolls() {
        for class in Tank::all() {
            let gear = &art::of(class).gear;
            let step = gear.period_m() / STEPS as f32;
            let down = |t: f32| {
                let belt = gear.belt(t);
                let low = belt
                    .points
                    .iter()
                    .filter(|(p, _)| p.y < THICK * 0.7 && p.x.abs() < 1.);
                low.map(|(p, _)| p.x).collect::<Vec<_>>()
            };
            let (now, then) = (down(0.), down(1. / STEPS as f32));
            for x in now.iter().filter(|x| x.abs() < 0.6) {
                let near = then.iter().map(|y| (y + step - x).abs()).fold(1., f32::min);
                assert!(near < 0.01, "{class:?}: {near}");
            }
        }
    }
}
