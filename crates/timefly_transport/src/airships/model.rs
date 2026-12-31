//! Airship models: +X is the nose, +Y up, the origin on the hull's axis amidships.
use crate::airports::panel;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
use timefly_core::aviation::airships::{AirshipFrame, Drive, Fins, Hull};
use timefly_landmarks::geometry::{Builder, coloured_mesh, profile};

const DARK: [u8; 3] = [38, 44, 50];
const METAL: [u8; 3] = [160, 166, 170];

/// The hull's outline: its radius along its length.
#[derive(Clone, Copy)]
pub(super) struct Outline {
    length: f32,
    radius: f32,
    /// Where the hull reaches its full width and where it starts to narrow (shares of the
    /// length from the nose).
    full: [f32; 2],
    /// How blunt the tail is: 1 a cone's near-straight sides, less a rounder end.
    tail: f32,
}

impl Outline {
    pub(super) fn of(frame: &AirshipFrame) -> Outline {
        let (full, tail) = match (frame.hull, frame.drive) {
            // The first zeppelin was a pencil: parallel sides between two short points.
            (Hull::Framed(_), Drive::Brackets) => ([0.1, 0.9], 0.6),
            (Hull::Framed(_), _) => ([0.22, 0.52], 0.72),
            (Hull::Smooth, _) => ([0.36, 0.42], 0.6),
        };
        Outline {
            length: frame.length as f32,
            radius: frame.diameter as f32 / 2.,
            full,
            tail,
        }
    }

    /// The x of the point `t` of the way from nose to tail.
    pub(super) fn x(&self, t: f32) -> f32 {
        (0.5 - t) * self.length
    }

    /// The hull's radius `t` of the way from nose to tail.
    pub(super) fn radius(&self, t: f32) -> f32 {
        let [a, b] = self.full;
        let share = if t < a {
            let u = (a - t) / a;
            (1. - u * u).max(0.).sqrt()
        } else if t > b {
            let u = (t - b) / (1. - b);
            (1. - u * u).max(0.).powf(self.tail)
        } else {
            1.
        };
        self.radius * share
    }
}

/// The point at `angle` round a circle of `r` across the hull: 0 up, turning to starboard.
fn round(x: f32, r: f32, angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    Vec3::new(x, r * c, r * s)
}

/// The hull's skin, its colours in the vertices. Smooth hulls shade round; framed ones show
/// their long girders as creases.
fn skin(frame: &AirshipFrame, accent: Option<[u8; 3]>) -> Mesh {
    const RINGS: usize = 48;
    let outline = Outline::of(frame);
    let (sides, framed) = match frame.hull {
        Hull::Smooth => (32, false),
        Hull::Framed(n) => (usize::from(n), true),
    };
    let linear = |[r, g, b]: [u8; 3]| Color::srgb_u8(r, g, b).to_linear().to_f32_array();
    let (body, trim) = (linear(frame.body), linear(accent.unwrap_or(frame.body)));
    // Rings crowd towards the two ends, where the outline bends most.
    let along = |i: usize| 0.5 - 0.5 * (PI * i as f32 / RINGS as f32).cos();
    let slope = |t: f32| {
        let (a, b) = ((t - 0.004).max(0.), (t + 0.004).min(1.));
        (outline.radius(b) - outline.radius(a)) / ((b - a) * outline.length)
    };
    let (mut positions, mut normals, mut colours) = (vec![], vec![], vec![]);
    for i in 0..RINGS {
        let t = [along(i), along(i + 1)];
        for k in 0..sides {
            let angle = [k, k + 1].map(|k| TAU * k as f32 / sides as f32);
            let middle = (angle[0] + angle[1]) / 2.;
            let corner = |(e, j): (usize, usize)| {
                let p = round(outline.x(t[e]), outline.radius(t[e]), angle[j]);
                let facing = if framed { middle } else { angle[j] };
                let n = (round(0., 1., facing) + Vec3::X * slope(t[e])).normalize();
                (p, n)
            };
            // A stripe along each flank.
            let striped = (0.16..0.8).contains(&t[0]) && middle.cos().abs() < 0.16;
            let colour = if striped { trim } else { body };
            for c in [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)] {
                let (p, n) = corner(c);
                positions.push(p.to_array());
                normals.push(n.to_array());
                colours.push(colour);
            }
        }
    }
    let uv = vec![[0.0f32; 2]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
}

/// An airship's parts, by paint.
#[derive(Default)]
struct Parts {
    body: Builder,
    trim: Builder,
    dark: Builder,
    metal: Builder,
}

/// A rounded cabin `size` (long, high, wide) hung with its roof at `top`, its windows round it.
fn cabin(parts: &mut Parts, top: Vec3, size: Vec3) {
    let (l, h, w) = (size.x, size.y / 2., size.z / 2.);
    let y = top.y - h;
    let ring = |x: f32, s: f32| [top.x + x * l, y + (1. - s) * h * 0.5, h * s, w * s];
    profile(
        &mut parts.body,
        &[
            ring(0.5, 0.35),
            ring(0.4, 0.86),
            ring(0.22, 1.),
            ring(-0.3, 1.),
            ring(-0.5, 0.45),
        ],
        top.z,
    );
    profile(
        &mut parts.dark,
        &[
            [top.x + 0.44 * l, y + 0.18 * h, 0.3 * h, 0.78 * w],
            [top.x + 0.36 * l, y + 0.18 * h, 0.34 * h, 1.02 * w],
            [top.x - 0.26 * l, y + 0.18 * h, 0.34 * h, 1.03 * w],
        ],
        top.z,
    );
}

/// The tail fins, each with its rudder or elevator in the trim's paint.
fn fins(parts: &mut Parts, frame: &AirshipFrame, outline: &Outline) {
    let (l, r) = (outline.length, outline.radius);
    let angles: &[f32] = match frame.fins {
        Fins::Rudders => &[],
        Fins::Cross => &[0., FRAC_PI_2, PI, 3. * FRAC_PI_2],
        Fins::Diagonal => &[FRAC_PI_4, 3. * FRAC_PI_4, 5. * FRAC_PI_4, 7. * FRAC_PI_4],
        Fins::Three => &[0., TAU / 3., 2. * TAU / 3.],
    };
    let framed = matches!(frame.hull, Hull::Framed(_));
    // Zeppelins' fins were long and low, blimps' short and tall.
    let (from, chord, reach) = if framed {
        (0.8, 0.13, 1.02)
    } else {
        (0.79, 0.14, 1.12)
    };
    for &angle in angles {
        let across = Vec3::X.cross(round(0., 1., angle));
        let x = outline.x(from);
        let root = round(x, 0.72 * outline.radius(from + chord * 0.6), angle);
        let tip = round(x - 0.45 * chord * l, reach * r, angle);
        let chords = (chord * l, 0.55 * chord * l);
        let thick = (0.035 * r).max(0.12);
        panel(&mut parts.body, root, tip, chords, thick, across);
        let hinge = |p: Vec3, c: f32| p - Vec3::X * (c - 0.02 * l * 0.2);
        let flap = 0.035 * l;
        panel(
            &mut parts.trim,
            hinge(root.lerp(tip, 0.3), chords.0 * 0.86),
            hinge(tip, chords.1),
            (flap, flap * 0.8),
            thick * 0.8,
            across,
        );
    }
}

/// An open keel under the hull, its rigging, and a rudder: the pilot rode a saddle on it.
fn keel(parts: &mut Parts, outline: &Outline) {
    let r = outline.radius;
    let y = -r - 2.6;
    let half = 4.7;
    for (dy, z) in [(0.45, 0.), (0., -0.3), (0., 0.3)] {
        parts.metal.prism(
            Vec3::new(-half, y + dy * 0.4, z * 0.3),
            Vec3::new(0., y + dy, z),
            0.05,
        );
        parts.metal.prism(
            Vec3::new(0., y + dy, z),
            Vec3::new(half, y + dy * 0.4, z * 0.3),
            0.05,
        );
    }
    for i in -4..=4 {
        let x = i as f32 * half / 4.;
        let t = 0.5 - x * 1.9 / outline.length;
        for side in [-1., 1.] {
            parts.dark.prism(
                Vec3::new(x, y + 0.2, 0.),
                round(outline.x(t), outline.radius(t) * 0.98, PI - side * 1.1),
                0.018,
            );
        }
    }
    // The engine, the saddle and a basket of ballast.
    parts.dark.cuboid(
        Vec3::new(1.6, y + 0.55, 0.),
        Vec3::new(0.7, 0.55, 0.45),
        Quat::IDENTITY,
    );
    parts.trim.cuboid(
        Vec3::new(0.1, y + 0.75, 0.),
        Vec3::new(0.4, 0.12, 0.28),
        Quat::IDENTITY,
    );
    let post = Vec3::new(-0.47 * outline.length, -0.9 * r, 0.);
    parts.dark.prism(post, post + Vec3::Y * 0.9 * r, 0.04);
    panel(
        &mut parts.body,
        post,
        post + Vec3::Y * 0.8 * r,
        (2.2, 1.6),
        0.06,
        Vec3::Z,
    );
}

/// One propeller, facing ahead: its hub and its radius (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hub {
    pub(super) at: Vec3,
    pub(super) radius: f32,
}

/// An engine pod with its propeller behind (or ahead, for a `tractor`), held off the hull by
/// a strut to `mount`.
fn pod(parts: &mut Parts, at: Vec3, (long, wide): (f32, f32), mount: Vec3, tractor: bool) -> Vec3 {
    profile(
        &mut parts.metal,
        &[
            [at.x + long / 2., at.y, 0.3 * wide, 0.3 * wide],
            [at.x + long * 0.3, at.y, wide / 2., wide / 2.],
            [at.x - long * 0.2, at.y, wide / 2., wide / 2.],
            [at.x - long / 2., at.y, 0.15 * wide, 0.15 * wide],
        ],
        at.z,
    );
    parts.dark.prism(at, mount, (0.09 * wide).max(0.06));
    at + Vec3::X * if tractor { 1. } else { -1. } * (long / 2. + 0.15)
}

/// The gondolas, engines and rigging. Gives the propellers' hubs.
fn machinery(parts: &mut Parts, frame: &AirshipFrame, outline: &Outline) -> Vec<Hub> {
    let (l, r) = (outline.length, outline.radius);
    // The hull's skin at `t`, `angle` round, `out` metres off it.
    let off = |t: f32, angle: f32, out: f32| round(outline.x(t), outline.radius(t) + out, angle);
    let mut hubs = vec![];
    match frame.drive {
        Drive::Keel => {
            keel(parts, outline);
            hubs.push(Hub {
                at: Vec3::new(4.95, -r - 2.4, 0.),
                radius: 2.,
            });
        }
        Drive::Brackets => {
            for t in [0.27, 0.73] {
                let top = off(t, PI, 1.6);
                parts.metal.cuboid(
                    top - Vec3::Y * 0.5,
                    Vec3::new(6.2, 1.1, 1.8),
                    Quat::IDENTITY,
                );
                for x in [-2.6, 2.6] {
                    for z in [-0.8, 0.8] {
                        let foot = top + Vec3::new(x, 0., z);
                        parts.dark.prism(foot, foot + Vec3::Y * 2.2, 0.07);
                    }
                }
                for side in [-1., 1.] {
                    let at = off(t, side * 0.62 * PI, 1.1);
                    parts.dark.prism(at, off(t, side * 0.62 * PI, -0.5), 0.1);
                    parts.dark.prism(at, top + Vec3::Z * side * 0.8, 0.06);
                    hubs.push(Hub { at, radius: 0.6 });
                }
            }
            // The walkway slung between the gondolas, and small rudders fore and aft.
            let y = -r - 1.7;
            parts.dark.prism(
                Vec3::new(outline.x(0.27), y, 0.),
                Vec3::new(outline.x(0.73), y, 0.),
                0.18,
            );
            for (t, side) in [(0.09, 0.), (0.95, 1.), (0.95, -1.)] {
                let root = off(t, if side == 0. { PI } else { side * FRAC_PI_2 }, -0.4);
                let tip = root + if side == 0. { -Vec3::Y } else { Vec3::Z * side } * 2.6;
                panel(
                    &mut parts.trim,
                    root,
                    tip,
                    (3.4, 3.0),
                    0.12,
                    Vec3::X.cross(tip - root).normalize(),
                );
            }
        }
        Drive::Cars => {
            // The control car faired in under the bow, the passengers' cabin behind it.
            let t = 0.19;
            let top = Vec3::new(outline.x(t), -outline.radius(t) * 0.955, 0.);
            cabin(
                parts,
                top,
                Vec3::new(0.125 * l, 0.145 * r * 2., 0.2 * r * 2.),
            );
            let size = (0.036 * l, 0.085 * r * 2.);
            for (t, angle) in [
                (0.42, 0.68 * PI),
                (0.42, 1.32 * PI),
                (0.58, 0.74 * PI),
                (0.58, 1.26 * PI),
                (0.72, PI),
            ] {
                let at = off(t, angle, 0.16 * r);
                let hub = pod(parts, at, size, off(t, angle, -0.05 * r), false);
                hubs.push(Hub {
                    at: hub,
                    radius: 1.7,
                });
            }
        }
        Drive::Gondola => {
            let t = 0.42;
            let size = Vec3::new(0.115 * l + 0.8, 0.017 * l + 1.45, 0.013 * l + 0.95);
            let top = Vec3::new(outline.x(t), -outline.radius(t) + 0.25, 0.);
            cabin(parts, top, size);
            let modern = frame.fins == Fins::Diagonal;
            for side in [-1., 1.] {
                let out = size.z / 2. + 0.3 + if modern { 1.5 } else { 1.1 };
                let at = top + Vec3::new(-0.3 * size.x, -0.45 * size.y, side * out);
                let mount = top + Vec3::new(-0.3 * size.x, -0.4 * size.y, side * 0.4 * size.z);
                let hub = pod(parts, at, (1.9, 0.85), mount, modern);
                hubs.push(Hub {
                    at: hub,
                    radius: 0.95,
                });
            }
            // The landing wheel, and handling lines from the nose.
            let foot = top - Vec3::Y * (size.y + 0.55) - Vec3::X * 0.12 * size.x;
            parts.dark.prism(foot + Vec3::Y * 0.7, foot, 0.08);
            parts
                .dark
                .prism(foot - Vec3::Z * 0.12, foot + Vec3::Z * 0.12, 0.32);
            for side in [-1., 1.] {
                let nose = off(0.04, PI - side * 0.7, 0.);
                parts
                    .dark
                    .prism(nose, nose - Vec3::Y * 0.55 * r - Vec3::X * 1.5, 0.03);
            }
        }
        Drive::HullAndTail => {
            let t = 0.36;
            let top = Vec3::new(outline.x(t), -outline.radius(t) + 0.3, 0.);
            cabin(parts, top, Vec3::new(10.7, 2.8, 2.3));
            for side in [-1., 1.] {
                let angle = side * 0.58 * PI;
                let at = off(0.42, angle, 1.5);
                let hub = pod(parts, at, (2.4, 1.), off(0.42, angle, -0.3), true);
                hubs.push(Hub {
                    at: hub,
                    radius: 1.35,
                });
            }
            let tail = Vec3::new(outline.x(1.) - 0.3, 0., 0.);
            let hub = pod(parts, tail, (2.2, 1.3), tail + Vec3::X * 2., false);
            hubs.push(Hub {
                at: hub,
                radius: 1.35,
            });
        }
        Drive::Rows => {
            let t = 0.26;
            let top = Vec3::new(outline.x(t), -outline.radius(t) + 0.35, 0.);
            cabin(parts, top, Vec3::new(10.7, 2.8, 2.3));
            for side in [-1., 1.] {
                for t in [0.3, 0.4, 0.5, 0.6, 0.7] {
                    let angle = side * 0.6 * PI;
                    let at = off(t, angle, 1.2);
                    let hub = pod(parts, at, (1.5, 0.7), off(t, angle, -0.3), true);
                    hubs.push(Hub {
                        at: hub,
                        radius: 1.,
                    });
                }
                // Two more behind the stern.
                let at = Vec3::new(outline.x(1.) - 0.9, 0., side * 1.4);
                let hub = pod(parts, at, (1.5, 0.7), at.with_z(0.) + Vec3::X * 2.5, false);
                hubs.push(Hub {
                    at: hub,
                    radius: 1.,
                });
            }
        }
    }
    hubs
}

/// An airship's model in one mesh, and its propellers' hubs.
pub(super) fn airship(frame: &AirshipFrame, accent: Option<[u8; 3]>) -> (Mesh, Vec<Hub>) {
    let outline = Outline::of(frame);
    let mut parts = Parts::default();
    fins(&mut parts, frame, &outline);
    let hubs = machinery(&mut parts, frame, &outline);
    let mut mesh = skin(frame, accent);
    let rest = coloured_mesh([
        (parts.body, frame.body),
        (parts.trim, accent.unwrap_or(frame.body)),
        (parts.dark, DARK),
        (parts.metal, METAL),
    ]);
    mesh.merge(&rest).expect("the parts share attributes");
    (mesh, hubs)
}

/// The hull as the fly hits it: boxes turned three ways about each stretch of its length, a
/// little inside its skin.
pub(super) fn solid_stretches(frame: &AirshipFrame) -> Vec<(Vec3, Vec<Vec3>)> {
    let outline = Outline::of(frame);
    // Short stretches: a box can't follow the outline within one.
    let n = (outline.length / 6.).ceil() as usize;
    (0..n)
        .map(|i| {
            let [a, b] = [i, i + 1].map(|i| i as f32 / n as f32);
            let r = outline.radius(a).min(outline.radius(b)).max(0.3);
            let half = outline.length / n as f32 / 2.;
            let boxes = [(0.94, 0.34), (0.8, 0.6), (0.6, 0.8), (0.34, 0.94)]
                .map(|(y, z)| Vec3::new(half, y * r, z * r))
                .to_vec();
            (Vec3::X * outline.x((a + b) / 2.), boxes)
        })
        .collect()
}
