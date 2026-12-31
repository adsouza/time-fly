use super::Line;
use crate::landmarks::parts::wire;
use crate::scene::obstacles::mobile::Body;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use timefly_core::{
    flight::obstacles::Obstacle,
    transport::aerial::{STATION_HALF_M, heading},
};
use timefly_landmarks::geometry::{Builder, coloured_mesh};

const STEEL: [u8; 3] = [117, 131, 139];
const DARK: [u8; 3] = [44, 51, 57];
const TRIM: [u8; 3] = [225, 226, 215];

struct Support {
    top: Vec3,
    foot: f32,
    station: bool,
    yaw: Quat,
}

fn sag(length: f32) -> f32 {
    (length * 0.023).min(48.)
}

fn drop_at(sag: f32, t: f32) -> f32 {
    4. * sag * t * (1. - t)
}

// Lift both ends of a span enough for the hanging cabin to clear the terrain.
// Later spans can only raise a shared support, so a single pass suffices.
fn fit(line: Line, points: &[DVec2], ground: impl Fn(DVec2) -> f32) -> Vec<Support> {
    let mut supports: Vec<_> = points
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let dir = heading(points, i);
            let yaw = Quat::from_rotation_y(dir.x.atan2(dir.y) as f32);
            let foot = ground(p);
            let height = line.points[i][8];
            let h = if height == 0 { 13. } else { f32::from(height) };
            let q = (p - points[0]).as_vec2();
            Support {
                top: Vec3::new(q.x, foot + h, q.y),
                foot,
                station: line.station(i),
                yaw,
            }
        })
        .collect();
    for (i, pair) in points.windows(2).enumerate() {
        let length = pair[0].distance(pair[1]) as f32;
        let steps = (length / 12.).ceil() as usize;
        let mut raise = 0f32;
        for k in 1..steps {
            let t = k as f32 / steps as f32;
            let y = supports[i].top.y.lerp(supports[i + 1].top.y, t) - drop_at(sag(length), t);
            let floor = ground(pair[0].lerp(pair[1], f64::from(t)));
            raise = raise.max(floor + 11. - y);
        }
        supports[i].top.y += raise;
        supports[i + 1].top.y += raise;
    }
    supports
}

#[derive(Default)]
struct Structure {
    steel: Builder,
    rope: Builder,
    concrete: Builder,
    paint: Builder,
    /// The line's first point (region-local), which the drawn parts are placed from.
    origin: DVec2,
    /// What the fly hits (region-local).
    solids: Vec<Obstacle>,
}

impl Structure {
    /// A solid `size` across, centred `middle` from the line's first point.
    fn solid(&mut self, middle: Vec3, size: Vec3, turn: Quat) {
        self.solids.push(Obstacle::OrientedBox {
            centre_m: middle.as_dvec3() + DVec3::new(self.origin.x, 0., self.origin.y),
            half_m: size * 0.5,
            yaw: turn.to_euler(EulerRot::YXZ).0,
        });
    }

    fn support(&mut self, s: &Support, half: f32) {
        let q = s.yaw;
        let top = s.top;
        let height = top.y - s.foot;
        let at = |x, y, z| top + q * Vec3::new(x, y, z);
        let width = 2. * half + 5.;
        if s.station {
            // Open-ended platform with a deep fascia and an overhanging roof.
            let length = 2. * STATION_HALF_M as f32;
            self.concrete
                .cuboid(at(0., -5.8, 0.), Vec3::new(width, 1., 18.), q);
            self.solid(at(0., -5.8, 0.), Vec3::new(width, 1., 18.), q);
            self.steel
                .cuboid(at(0., 1.5, 0.), Vec3::new(width + 1., 0.7, length), q);
            self.solid(at(0., 1.24, 0.), Vec3::new(width + 1., 1.22, length), q);
            self.paint
                .cuboid(at(0., 0.9, 0.), Vec3::new(width + 0.8, 0.55, 18.8), q);
            for side in [-1., 1.] {
                for z in [-6., 0., 6.] {
                    let post = at(side * (half + 1.9), -height * 0.5, z);
                    let size = Vec3::new(0.8, height + 4., 0.8);
                    self.concrete.cuboid(post, size, q);
                    self.solid(post, size, q);
                }
            }
        } else {
            self.concrete
                .cuboid(at(0., -height, 0.), Vec3::new(3., 4., 3.), q);
            self.solid(at(0., -height, 0.), Vec3::new(3., 4., 3.), q);
            if height > 36. {
                // Tapered, cross-braced legs on high towers.
                let panels = (height / 6.).ceil() as usize;
                let leg = |i: usize, side: f32| {
                    let t = i as f32 / panels as f32;
                    at(side * (0.65 + 1.7 * t), 0.5 - height * t, 0.)
                };
                for side in [-1., 1.] {
                    self.steel.prism(leg(0, side), leg(panels, side), 0.38);
                    for i in 0..panels {
                        self.steel.prism(leg(i, side), leg(i + 1, -side), 0.15);
                    }
                }
                // The bracing leaves no gap the fly fits through: one box a panel, as wide as
                // the legs stand there.
                for i in 0..panels {
                    let (top, foot) = (leg(i, 1.), leg(i + 1, 1.));
                    let out = foot - s.top;
                    let wide = 2. * (out.xz().length() + 0.38);
                    let mid = Vec3::new(s.top.x, (top.y + foot.y) * 0.5, s.top.z);
                    self.solid(mid, Vec3::new(wide, top.y - foot.y, 0.76), q);
                }
            } else {
                self.steel.prism(at(0., -height, 0.), at(0., 0.5, 0.), 0.65);
                let mast = Vec3::new(1.3, height + 0.5, 1.3);
                self.solid(at(0., 0.25 - height * 0.5, 0.), mast, q);
            }
            self.steel
                .cuboid(at(0., 0.55, 0.), Vec3::new(half * 2. + 2., 0.65, 1.), q);
            self.solid(at(0., 0.55, 0.), Vec3::new(half * 2. + 2., 0.65, 1.), q);
            for x in [-half, half] {
                self.steel
                    .prism(at(0., -2., 0.), at(x * 0.8, 0.5, 0.), 0.18);
                self.rope
                    .cuboid(at(x, 0.18, 0.), Vec3::new(0.55, 0.36, 2.6), q);
            }
        }
    }
}

/// A line's fixed parts, from its first point: its supports' and ropes' mesh, the supports as
/// the fly hits them (region-local; the thin ropes it passes), and the two runs the cabins hang from.
pub(super) struct Built {
    pub(super) mesh: Mesh,
    pub(super) solids: Vec<Obstacle>,
    pub(super) wires: Vec<[Vec3; 2]>,
}

pub(super) fn build(line: Line, points: &[DVec2], ground: impl Fn(DVec2) -> f32) -> Built {
    let supports = fit(line, points, ground);
    let half = line.half_gauge_m() as f32;
    let mut m = Structure {
        origin: points[0],
        ..default()
    };
    let mut wires: Vec<[Vec3; 2]> = Vec::new();
    for (i, s) in supports.iter().enumerate() {
        m.support(s, half);
        let pair = |s: &Support| [-half, half].map(|x| s.top + s.yaw * Vec3::X * x);
        if i == 0 {
            wires.push(pair(s));
            continue;
        }
        let before = &supports[i - 1];
        let a = pair(before);
        let b = pair(s);
        let dip = sag(before.top.xz().distance(s.top.xz()));
        let steps = (dip.sqrt() * 3.).ceil().max(3.) as usize;
        for j in 1..=steps {
            let t = j as f32 / steps as f32;
            let next = std::array::from_fn(|k| a[k].lerp(b[k], t) - Vec3::Y * drop_at(dip, t));
            for (&p, &q) in wires.last().unwrap().iter().zip(&next) {
                wire(&mut m.rope, p, q, if line.tram { 0.14 } else { 0.095 });
            }
            wires.push(next);
        }
    }
    Built {
        mesh: coloured_mesh([
            (m.steel, STEEL),
            (m.rope, DARK),
            (m.concrete, [188, 182, 165]),
            (m.paint, line.colour),
        ]),
        solids: m.solids,
        wires,
    }
}

/// A cabin as the fly hits it: the slim hanger, and the body under it.
pub(super) fn cabin_body(cabin: &Mesh) -> Body {
    Body::grouped::<2>(cabin, |p| usize::from(p.y < CABIN_TOP_M))
}

/// A cabin's roof is just under this (m below its grip).
const CABIN_TOP_M: f32 = -1.78;

// The local origin is the grip. Keep the body vertical even on steep spans.
pub(super) fn cabin(line: Line) -> Mesh {
    let (w, l) = if line.tram { (3.1, 7.6) } else { (2.25, 2.45) };
    let (mut body, mut glass, mut trim, mut gear) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let block = |b: &mut Builder, y, size| b.cuboid(Vec3::Y * y, size, Quat::IDENTITY);
    block(&mut gear, 0., Vec3::new(0.28, 0.24, 1.3));
    for z in [-0.28, 0.28] {
        gear.prism(Vec3::Z * z, Vec3::new(0., -1.85, z * l * 0.35), 0.085);
    }
    block(&mut trim, -1.88, Vec3::new(w + 0.08, 0.19, l + 0.08));
    block(&mut body, -2.09, Vec3::new(w, 0.25, l));
    block(&mut glass, -2.84, Vec3::new(w - 0.06, 1.28, l - 0.06));
    block(&mut body, -3.87, Vec3::new(w, 0.83, l));
    block(&mut gear, -4.34, Vec3::new(w - 0.23, 0.15, l - 0.24));
    let panes = if line.tram { 5 } else { 2 };
    for i in 0..=panes {
        let z = (l - 0.12) * (i as f32 / panes as f32 - 0.5);
        trim.cuboid(
            Vec3::new(0., -2.84, z),
            Vec3::new(w, 1.32, 0.09),
            Quat::IDENTITY,
        );
    }
    coloured_mesh([
        (body, line.colour),
        (glass, [38, 74, 94]),
        (trim, TRIM),
        (gear, DARK),
    ])
}
