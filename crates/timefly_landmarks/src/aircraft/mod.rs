//! Military aircraft, standing on a museum's deck or in the air: a swept body, flat surfaces for
//! the wings and tail, tapers for the intakes and tanks, and rotors for a helicopter.
//!
//! An airframe stands on its wheels at `y = 0` with its nose along `+x` and its left wing along
//! `-z`. Sizes are the published ones; the sections between them are read off photographs.
pub(crate) mod aeroplanes;
mod aloft;
pub(crate) mod helicopters;

pub use aloft::{Aloft, Spinner, aloft};

use crate::castles::Colour;
use crate::geometry::{Builder, oval, profile, taper};
use crate::models::{Lod, Model};
use crate::parts::{face, wire};
use crate::prelude::*;
use std::f32::consts::TAU;

const DARK: Colour = [49, 53, 55];

/// Which of a machine's paints a part wears.
#[derive(Clone, Copy)]
pub(crate) enum Ink {
    Skin,
    Trim,
    Nose,
    /// The same on every machine: a canopy, a tyre, a jet pipe.
    Own(Colour),
}

/// A machine's paints: its skin, its trim and its nose.
pub(crate) type Paint = [Colour; 3];

impl Ink {
    fn of(self, paint: &Paint) -> Colour {
        match self {
            Ink::Skin => paint[0],
            Ink::Trim => paint[1],
            Ink::Nose => paint[2],
            Ink::Own(c) => c,
        }
    }
}

pub(crate) const CANOPY: Ink = Ink::Own([44, 58, 66]);
pub(crate) const PIPE: Ink = Ink::Own([62, 60, 58]);
const TYRE: Colour = [40, 41, 42];
const LEG: Colour = [206, 208, 206];

/// A wing, a tailplane or a fin.
pub(crate) struct Panel {
    pub ink: Ink,
    /// Its leading and trailing edges' `x`, its height and its `z`, at the root and at the tip.
    pub root: [f32; 4],
    pub tip: [f32; 4],
    pub thick: f32,
    /// Whether the other side has one like it.
    pub pair: bool,
    /// Where it folds (`z`) and how far (degrees), on a machine parked with its wings folded.
    pub fold: Option<[f32; 2]>,
}

pub(crate) const fn wing(ink: Ink, root: [f32; 4], tip: [f32; 4], thick: f32) -> Panel {
    Panel {
        ink,
        root,
        tip,
        thick,
        pair: true,
        fold: None,
    }
}
pub(crate) const fn folding(
    ink: Ink,
    root: [f32; 4],
    tip: [f32; 4],
    thick: f32,
    fold: [f32; 2],
) -> Panel {
    Panel {
        ink,
        root,
        tip,
        thick,
        pair: true,
        fold: Some(fold),
    }
}
pub(crate) const fn fin(ink: Ink, root: [f32; 3], tip: [f32; 3], thick: f32) -> Panel {
    Panel {
        ink,
        root: [root[0], root[1], root[2], 0.],
        tip: [tip[0], tip[1], tip[2], 0.],
        thick,
        pair: false,
        fold: None,
    }
}

/// A tapered barrel: an intake, a tank, a nacelle, a jet pipe.
pub(crate) struct Pod {
    pub ink: Ink,
    pub ends: [[f32; 3]; 2],
    pub radii: [f32; 2],
    pub pair: bool,
}
pub(crate) const fn pod(ink: Ink, a: [f32; 3], b: [f32; 3], radii: [f32; 2]) -> Pod {
    Pod {
        ink,
        ends: [a, b],
        radii,
        pair: false,
    }
}
pub(crate) const fn pods(ink: Ink, a: [f32; 3], b: [f32; 3], radii: [f32; 2]) -> Pod {
    Pod {
        ink,
        ends: [a, b],
        radii,
        pair: true,
    }
}

/// An egg: a canopy, a radome, a blister. Its centre and its radii.
pub(crate) struct Egg(pub Ink, pub [f32; 3], pub [f32; 3]);

/// Blades turning in the level about an upright shaft.
pub(crate) struct Rotor {
    pub hub: [f32; 3],
    /// How far the shaft comes down from the hub.
    pub shaft: f32,
    /// Each blade's bearing from the nose (degrees), length and droop at the tip.
    pub blades: &'static [[f32; 3]],
    pub chord: f32,
    pub tips: Ink,
}

/// Blades turning upright beside the tail, or a propeller across the nose.
pub(crate) struct Screw {
    pub hub: [f32; 3],
    pub radius: f32,
    pub blades: usize,
    pub facing: Facing,
}
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Facing {
    Side,
    Ahead,
}

pub(crate) enum Gear {
    /// Each wheel's `x`, `z` (its fellow stands across from it), radius, and the height its leg
    /// reaches.
    Wheels(&'static [[f32; 4]]),
    /// A pair of skids: where they begin and end, how far out they lie and how high the belly is.
    Skids([f32; 4]),
}

pub(crate) struct Airframe {
    /// The body's lengths, each in its paint: `[x, centre height, half-height, half-width]`.
    pub body: &'static [(Ink, &'static [[f32; 4]])],
    pub panels: &'static [Panel],
    pub pods: &'static [Pod],
    pub eggs: &'static [Egg],
    /// Doors and cabin windows, as boxes `[x, y, half length, half height, half width]`.
    pub panes: &'static [(Ink, [f32; 5])],
    pub rotors: &'static [Rotor],
    pub screws: &'static [Screw],
    pub gear: Gear,
}

/// An airframe where it stands.
pub(crate) struct Parked {
    pub craft: &'static Airframe,
    /// Its middle and the bearing of its nose (degrees, from `+x` toward `+z`).
    pub at: [f32; 2],
    pub yaw: f32,
    pub paint: Paint,
    pub folded: bool,
}

/// The airframe alone, on the ground at the origin.
pub(crate) fn build(p: &Parked, lod: Lod) -> Model {
    let mut d = Draw {
        m: Model::default(),
        lod,
        paint: p.paint,
    };
    d.body(p.craft);
    for panel in p.craft.panels {
        d.panel(panel, p.folded);
    }
    d.rotors(p.craft);
    if lod != Lod::Far {
        d.fittings(p.craft);
    }
    if lod == Lod::Full {
        d.gear(&p.craft.gear);
        d.screws(p.craft);
    }
    d.m
}

struct Draw {
    m: Model,
    lod: Lod,
    paint: Paint,
}

fn sides(pair: bool) -> &'static [f32] {
    if pair { &[1., -1.] } else { &[1.] }
}

impl Draw {
    fn body(&mut self, craft: &Airframe) {
        for (ink, sections) in craft.body {
            let c = ink.of(&self.paint);
            if self.lod == Lod::Far {
                let (first, last) = (sections[0], sections[sections.len() - 1]);
                let r = sections.iter().map(|s| s[3]).fold(0., f32::max);
                wire(
                    self.m.part(c),
                    Vec3::new(first[0], first[1], 0.),
                    Vec3::new(last[0], last[1], 0.),
                    r,
                );
            } else {
                profile(self.m.round_part(c), sections, 0.);
            }
            for pair in sections.windows(2) {
                let [a, b] = [pair[0], pair[1]];
                let (h, w) = (a[2].max(b[2]), a[3].max(b[3]));
                let y = (a[1] + b[1]) / 2.;
                self.m.collide(
                    Vec3::new((a[0] + b[0]) / 2., y, 0.),
                    Vec3::new((b[0] - a[0]).abs(), 1.8 * h, 1.8 * w).max(Vec3::splat(0.05)),
                );
            }
        }
    }

    fn panel(&mut self, p: &Panel, folded: bool) {
        let c = p.ink.of(&self.paint);
        for &side in sides(p.pair) {
            let mirror = |[le, te, y, z]: [f32; 4]| [le, te, y, z * side];
            match p.fold.filter(|_| folded) {
                None => self.surface(c, mirror(p.root), mirror(p.tip), p.thick, 0.4),
                Some([at, turn]) => {
                    let t = (at - p.root[3]) / (p.tip[3] - p.root[3]);
                    let joint: [f32; 4] =
                        std::array::from_fn(|i| p.root[i] + (p.tip[i] - p.root[i]) * t);
                    let rest = p.tip[3] - at;
                    let (s, k) = turn.to_radians().sin_cos();
                    let tip = [p.tip[0], p.tip[1], joint[2] + rest * s, at + rest * k];
                    self.surface(c, mirror(p.root), mirror(joint), p.thick, 0.8);
                    self.surface(c, mirror(joint), mirror(tip), p.thick * 0.8, 0.5);
                }
            }
        }
    }

    /// A flat surface between two chords, `thin` times as thick at its tip.
    fn surface(&mut self, c: Colour, root: [f32; 4], tip: [f32; 4], thick: f32, thin: f32) {
        let ends = |[le, te, y, z]: [f32; 4]| [Vec3::new(le, y, z), Vec3::new(te, y, z)];
        let ([a, b], [d, e]) = (ends(root), ends(tip));
        let span = (d + e - a - b) / 2.;
        let up = Vec3::X.cross(span.with_x(0.)).normalize_or(Vec3::Y);
        let (h, k) = (up * thick / 2., up * thick * thin / 2.);
        let b0 = self.m.part(c);
        face(b0, &[a + h, b + h, e + k, d + k], up);
        face(b0, &[a - h, b - h, e - k, d - k], -up);
        face(b0, &[a + h, a - h, d - k, d + k], Vec3::X);
        face(b0, &[b + h, b - h, e - k, e + k], Vec3::NEG_X);
        face(b0, &[d + k, d - k, e - k, e + k], span);
        let n = (span.with_x(0.).length() / 1.5).ceil().max(1.) as usize;
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let (le, te) = (a.lerp(d, t), b.lerp(e, t));
            let size = Vec3::new((le.x - te.x).abs(), 0., 0.) + span.with_x(0.).abs() / n as f32;
            self.m
                .collide((le + te) / 2., size.max(Vec3::splat(thick.max(0.12))));
        }
    }

    fn fittings(&mut self, craft: &Airframe) {
        for p in craft.pods {
            let c = p.ink.of(&self.paint);
            for &side in sides(p.pair) {
                let [a, b] = p.ends.map(|[x, y, z]| Vec3::new(x, y, z * side));
                taper(self.m.round_part(c), a, b, p.radii[0], p.radii[1]);
                let r = p.radii[0].max(p.radii[1]);
                self.m
                    .collide((a + b) / 2., (b - a).abs().max(Vec3::splat(1.7 * r)));
            }
        }
        for Egg(ink, at, radii) in craft.eggs {
            let c = ink.of(&self.paint);
            oval(self.m.round_part(c), (*at).into(), (*radii).into());
            self.m.collide((*at).into(), Vec3::from(*radii) * 1.7);
        }
        for (ink, [x, y, l, h, w]) in craft.panes {
            let c = ink.of(&self.paint);
            self.m.part(c).cuboid(
                Vec3::new(*x, *y, 0.),
                2. * Vec3::new(*l, *h, *w),
                Quat::IDENTITY,
            );
        }
    }

    fn gear(&mut self, gear: &Gear) {
        match gear {
            Gear::Wheels(wheels) => {
                for &[x, z, r, top] in *wheels {
                    for &side in sides(z > 0.) {
                        let z = z * side;
                        let axle = Vec3::new(x, r, z);
                        let across = Vec3::Z * (0.3 * r).max(0.08);
                        self.m.part(TYRE).prism(axle - across, axle + across, r);
                        wire(self.m.part(LEG), axle, Vec3::new(x, top, z * 0.9), 0.07);
                        self.m.collide(
                            Vec3::new(x, top / 2., z),
                            Vec3::new(2. * r, top, 2. * across.z),
                        );
                    }
                }
            }
            &Gear::Skids([x0, x1, z, belly]) => {
                for side in [1., -1.] {
                    let z = z * side;
                    let part = self.m.part(DARK);
                    wire(part, Vec3::new(x0, 0.08, z), Vec3::new(x1, 0.08, z), 0.07);
                    for t in [0.25, 0.75] {
                        let x = x0 + (x1 - x0) * t;
                        wire(
                            part,
                            Vec3::new(x, 0.08, z),
                            Vec3::new(x, belly, z * 0.45),
                            0.06,
                        );
                    }
                    self.m.collide(
                        Vec3::new((x0 + x1) / 2., 0.1, z),
                        Vec3::new((x1 - x0).abs(), 0.2, 0.2),
                    );
                }
            }
        }
    }

    fn rotors(&mut self, craft: &Airframe) {
        for r in craft.rotors {
            let hub = Vec3::from(r.hub);
            let foot = hub - Vec3::Y * r.shaft;
            if self.lod == Lod::Full {
                self.m.part(DARK).prism(foot, hub + Vec3::Y * 0.12, 0.16);
                oval(self.m.part(DARK), hub, Vec3::new(0.45, 0.14, 0.45));
            }
            self.m
                .collide((foot + hub) / 2., Vec3::new(0.5, r.shaft.max(0.2), 0.5));
            for &[bearing, long, droop] in r.blades {
                let way = Vec2::from_angle(bearing.to_radians());
                let to = |t: f32| hub + (way * (long * t)).extend(-droop * t * t).xzy();
                let across = (way.perp() * r.chord / 2.).extend(0.).xzy();
                for (from, till, ink) in [
                    (0., 0.5, Ink::Own(DARK)),
                    (0.5, 0.93, Ink::Own(DARK)),
                    (0.93, 1., r.tips),
                ] {
                    blade(
                        self.m.part(ink.of(&self.paint)),
                        [to(from), to(till)],
                        across,
                    );
                }
                for i in 0..5 {
                    let (a, b) = (to(i as f32 / 5.), to((i + 1) as f32 / 5.));
                    self.m
                        .collide((a + b) / 2., (b - a).abs() + Vec3::splat(0.1));
                }
            }
        }
    }

    fn screws(&mut self, craft: &Airframe) {
        for s in craft.screws {
            self.screw(s);
        }
    }

    fn screw(&mut self, s: &Screw) {
        let hub = Vec3::from(s.hub);
        let (u, axis) = match s.facing {
            Facing::Side => (Vec3::X, Vec3::Z),
            Facing::Ahead => (Vec3::Z, Vec3::X),
        };
        let part = self.m.part(DARK);
        part.prism(hub - axis * 0.12, hub + axis * 0.12, 0.14);
        for i in 0..s.blades {
            let (sin, cos) = (TAU * (i as f32 + 0.15) / s.blades as f32).sin_cos();
            let way = u * cos + Vec3::Y * sin;
            let across = way.cross(axis) * (0.07 * s.radius + 0.04);
            let edge = axis * 0.03;
            let tip = hub + way * s.radius;
            for out in [edge, -edge] {
                face(
                    part,
                    &[
                        hub - across + out,
                        hub + across + out,
                        tip + across + out,
                        tip - across + out,
                    ],
                    out,
                );
            }
        }
        self.m
            .collide(hub, (u + Vec3::Y) * 1.5 * s.radius + axis * 0.15);
    }
}

/// A length of rotor blade: seen from above, from below and along its edges.
fn blade(b: &mut Builder, [from, to]: [Vec3; 2], across: Vec3) {
    let h = Vec3::Y * 0.03;
    for up in [h, -h] {
        face(
            b,
            &[
                from - across + up,
                from + across + up,
                to + across + up,
                to - across + up,
            ],
            up,
        );
    }
    for edge in [across, -across] {
        face(
            b,
            &[
                from + edge + h,
                from + edge - h,
                to + edge - h,
                to + edge + h,
            ],
            edge,
        );
    }
}
