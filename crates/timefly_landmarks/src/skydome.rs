//! SkyDome's roof (Toronto, 1989), drawn apart from the ground under it so that it can open: Tony,
//! 2026-12-22, "make the retractable dome of the SkyDome actually retract when the fly approaches
//! so it can fly into it & down to the field".
//!
//! Four panels, as built: the half dome at the north end stands still, the two arches slide north
//! to stack over it, and the south half dome turns half round the ground to nest inside the stack.
//! The game opens it in [`TRIGGER`]'s time, not the twenty minutes the real one takes.
//!
//! Model space as [`super::stadium`]: `+x` toward centre field, which is the north end. Each panel
//! is a shell on the outline the ground's wall follows, a metre or two over the next it passes.

use crate::prelude::*;
use timefly_core::landmarks::params::modern::Stadium;

use super::models::{Collider, Lod, Model};
use super::moving::Trigger;
use crate::geometry::Builder;

/// The venue whose roof this is.
pub const VENUE: &str = "toronto-skydome";
/// When the roof opens: in nine seconds, for a fly within 900 m of the ground's middle.
pub const TRIGGER: Trigger = Trigger {
    at: Vec2::ZERO,
    height: None,
    opens_m: 900.0,
    closes_m: 1_200.0,
    seconds: 9.0,
};

const MEMBRANE: [u8; 3] = [232, 232, 228];
const UNDERSIDE: [u8; 3] = [168, 172, 176];
const TRUSS: [u8; 3] = [120, 124, 128];
/// Where the arches meet the half domes, and how far the stack reaches in from the half domes'
/// edge, as shares of the ground's half length.
const SEAM: f32 = 0.42;
const STACK_FROM: f32 = 0.45;
/// The roof's feet (m), on the ring over the stands' wall.
pub const EAVE_M: f32 = 46.0;
/// The depth (m) of an arch's edge truss.
const EDGE_M: f32 = 3.5;

/// One of the roof's four panels.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Panel {
    /// The north half dome, which stands still.
    Fixed,
    /// The arch beside it, the highest of the four.
    North,
    /// The arch beyond, which slides in under the first.
    Middle,
    /// The south half dome, which turns.
    South,
}

pub const PANELS: [Panel; 4] = [Panel::Fixed, Panel::North, Panel::Middle, Panel::South];

/// The share of its way a panel has gone while the roof is `open`, over the stretch
/// `[from, to]` of the opening, starting and stopping gently.
fn way(open: f32, [from, to]: [f32; 2]) -> f32 {
    let t = ((open - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The roof's measures, from the stage's own.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Roof {
    half: Vec2,
    top_m: f32,
    power: f32,
}

impl Roof {
    /// SkyDome's roof, or `None` for any other stadium.
    pub fn of(p: &Stadium) -> Option<Roof> {
        (p.venue == VENUE).then(|| Roof {
            half: Vec2::new(p.length_m, p.width_m) / 2.0,
            top_m: p.height_m.unwrap_or(86.0),
            power: p.outline_power.unwrap_or(2.67),
        })
    }

    /// Where `panel` stands with the roof `open` (0 closed to 1), in the ground's model space: the
    /// middle two slide back first, then the south one rides round its track.
    pub fn pose(&self, panel: Panel, open: f32) -> (Vec3, Quat) {
        let slide = |from: f32, stretch| {
            let x = (STACK_FROM - from) * self.half.x * way(open, stretch);
            (Vec3::X * x, Quat::IDENTITY)
        };
        match panel {
            Panel::Fixed => (Vec3::ZERO, Quat::IDENTITY),
            Panel::North => slide(0.0, [0.0, 0.42]),
            Panel::Middle => slide(-SEAM, [0.05, 0.5]),
            Panel::South => (
                Vec3::ZERO,
                Quat::from_rotation_y(std::f32::consts::PI * way(open, [0.5, 1.0])),
            ),
        }
    }

    /// `panel`'s reach along the ground (shares of the half length) with the roof closed, and how
    /// far (m) its shell stands under the highest panel's.
    fn span(panel: Panel) -> ([f32; 2], f32) {
        match panel {
            Panel::Fixed => ([SEAM, 1.0], 3.6),
            Panel::North => ([0.0, SEAM], 0.0),
            Panel::Middle => ([-SEAM, 0.0], 1.8),
            Panel::South => ([-1.0, -SEAM], 5.4),
        }
    }

    /// How far along the ground (a share of its half length) `u` (0 to 1) of `panel`'s span
    /// lies: in shorter steps toward a half dome's end, where the wall turns across it.
    fn along(panel: Panel, u: f32) -> f32 {
        let round = |u: f32| (std::f32::consts::FRAC_PI_2 * u).sin();
        let ([from, to], _) = Self::span(panel);
        match panel {
            Panel::Fixed => from + (to - from) * round(u),
            Panel::South => to + (from - to) * round(1.0 - u),
            Panel::North | Panel::Middle => from + (to - from) * u,
        }
    }

    /// A point of `panel`'s shell, `u` (0 to 1) along its span and `v` (-1 to 1) across it.
    fn point(&self, panel: Panel, u: f32, v: f32) -> Vec3 {
        let (_, under) = Self::span(panel);
        let x = Self::along(panel, u);
        // The ground's outline, a superellipse, and the ridge: level over the arches, falling
        // to the wall over the half domes.
        let reach = (1.0 - x.abs().powf(self.power))
            .max(0.0)
            .powf(self.power.recip());
        let fall = ((x.abs() - SEAM) / (1.0 - SEAM)).max(0.0);
        // Nested shells part by less at their feet than at their crowns.
        let eave = EAVE_M + 0.45 * (5.4 - under);
        let ridge = (self.top_m - under - eave) * (1.0 - fall * fall).max(0.0).sqrt();
        // Even steps round the arch, not across it, keep its steep feet round.
        let (across, rise) = (std::f32::consts::FRAC_PI_2 * v).sin_cos();
        Vec3::new(
            x * self.half.x,
            eave + ridge * rise.max(0.0),
            across * reach * self.half.y,
        )
    }

    /// `panel`'s mesh, where it stands with the roof closed.
    pub fn panel(&self, panel: Panel, lod: Lod) -> Model {
        let (along, across) = match lod {
            Lod::Full => (8, 24),
            Lod::Mid => (4, 12),
            Lod::Far => (2, 6),
        };
        let at = |i: usize, j: usize| {
            self.point(
                panel,
                i as f32 / along as f32,
                2.0 * j as f32 / across as f32 - 1.0,
            )
        };
        let mut m = Model::default();
        let shell = |b: &mut Builder, drop: f32, up: bool| {
            for i in 0..along {
                for j in 0..across {
                    let p = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)]
                        .map(|p| p - Vec3::Y * drop);
                    let order = if up {
                        [[0, 1, 2], [0, 2, 3]]
                    } else {
                        [[0, 2, 1], [0, 3, 2]]
                    };
                    for t in order {
                        // A half dome's end closes to a point: skip its empty triangles.
                        let [a, b_, c] = t.map(|i| p[i]);
                        if (b_ - a).cross(c - a).length() > 1e-3 {
                            b.add(&[a, b_, c], &[[0, 1, 2]]);
                        }
                    }
                }
            }
        };
        shell(m.round_part(MEMBRANE), 0.0, true);
        shell(m.round_part(UNDERSIDE), 0.9, false);
        // The edge trusses, seen as deep bands where the panels step down from one another.
        let ends: &[usize] = match panel {
            Panel::Fixed => &[0],
            Panel::South => &[along],
            Panel::North | Panel::Middle => &[0, along],
        };
        let b = m.part(TRUSS);
        for &i in ends {
            for j in 0..across {
                let (p, q) = (at(i, j), at(i, j + 1));
                let deep = |v: Vec3| v.with_y((v.y - EDGE_M).max(EAVE_M - 1.0));
                b.add(
                    &[p, q, deep(q), deep(p)],
                    &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]],
                );
            }
        }
        if lod == Lod::Full {
            // The purlins under the membrane, and the seams between its sheets.
            for i in (0..=along).step_by(2) {
                for j in 0..across {
                    let (p, q) = (at(i, j) - Vec3::Y * 1.2, at(i, j + 1) - Vec3::Y * 1.2);
                    if p.distance(q) > 0.1 {
                        b.prism(p, q, 0.35);
                    }
                }
            }
        }
        m
    }

    /// The panels' boxes with the roof `open`, thin enough to fly through where it has.
    pub fn colliders(&self, open: f32) -> Vec<Collider> {
        const ALONG: usize = 3;
        const ACROSS: usize = 8;
        let mut out = Vec::with_capacity(PANELS.len() * ALONG * ACROSS);
        for panel in PANELS {
            let (offset, turn) = self.pose(panel, open);
            let at = |i: usize, j: usize| {
                let v = 2.0 * j as f32 / ACROSS as f32 - 1.0;
                offset + turn * self.point(panel, i as f32 / ALONG as f32, v)
            };
            for i in 0..ALONG {
                for j in 0..ACROSS {
                    let p = [at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)];
                    let lo = p.into_iter().fold(Vec3::INFINITY, Vec3::min) - Vec3::Y * 1.2;
                    let hi = p.into_iter().fold(Vec3::NEG_INFINITY, Vec3::max);
                    out.push(Collider {
                        shell: None,
                        yaw: 0.0,
                        centre: (lo + hi) / 2.0,
                        half: (hi - lo) / 2.0,
                    });
                }
            }
        }
        out
    }

    /// The whole roof closed, with its boxes: for a model drawn in one piece.
    pub fn closed(&self, lod: Lod) -> Model {
        let mut m = Model::default();
        for panel in PANELS {
            m.extend(self.panel(panel, lod));
        }
        m.colliders = self.colliders(0.0);
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::landmarks::{params::Params, table::shipped};

    fn skydome() -> Stadium {
        let entry = shipped()
            .entries
            .iter()
            .find(|e| e.id == VENUE)
            .expect("SkyDome's entry");
        match &entry.stages[0].params {
            Params::Stadium(p) => p.clone(),
            other => panic!("not a stadium: {other:?}"),
        }
    }

    fn blocked(boxes: &[Collider], p: Vec3) -> bool {
        boxes
            .iter()
            .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.0)
    }

    /// Whether a fly falling straight from over the roof to the field at `(x, z)` meets a box.
    fn meets(boxes: &[Collider], x: f32, z: f32) -> bool {
        (4..100).any(|y| blocked(boxes, Vec3::new(x, y as f32, z)))
    }

    #[test]
    fn the_closed_roof_covers_the_field_and_the_open_one_lets_the_fly_down_to_it() {
        let p = skydome();
        let roof = Roof::of(&p).unwrap();
        let ground = crate::stadium::open_ground(&p, Lod::Full).unwrap();
        // Home plate, the mound, second base and left field.
        for (x, z) in [(-48.0, 0.0), (-30.0, 0.0), (-10.0, 0.0), (10.0, -30.0)] {
            assert!(meets(&roof.colliders(0.0), x, z), "closed over {x} {z}");
            assert!(!meets(&roof.colliders(1.0), x, z), "open over {x} {z}");
            assert!(
                !meets(&ground.colliders, x, z),
                "the ground's own at {x} {z}"
            );
        }
        // The stack stands over the north stands.
        assert!(meets(&roof.colliders(1.0), 70.0, 0.0));
    }

    #[test]
    fn the_panels_stack_over_the_north_end_without_crossing() {
        let roof = Roof::of(&skydome()).unwrap();
        let top_at = |panel: Panel, x: f32| {
            let (offset, turn) = roof.pose(panel, 1.0);
            let local = (turn.inverse() * (Vec3::X * x * roof.half.x - offset)).x / roof.half.x;
            let near = |u: &f32| (Roof::along(panel, *u) - local).abs();
            let u = (0..=1_000)
                .map(|k| k as f32 / 1_000.0)
                .min_by(|a, b| near(a).total_cmp(&near(b)))
                .unwrap();
            assert!(near(&u) < 2e-3, "{panel:?} doesn't reach {x}");
            roof.point(panel, u, 0.0).y
        };
        for x in [0.46, 0.6, 0.75, 0.86] {
            let [fixed, north, middle, south] = PANELS.map(|p| top_at(p, x));
            assert!(north > middle && middle > fixed && fixed > south, "at {x}");
        }
    }

    #[test]
    fn other_stadiums_have_no_moving_roof() {
        let mut p = skydome();
        p.venue = "tokyo-dome".into();
        assert!(Roof::of(&p).is_none());
    }
}
