//! Figures made of round limbs: people, animals and knights, each in its own frame with `+x`
//! forward, `+y` up and `+z` to its right.
use super::*;
use crate::geometry::Builder;

/// Where an animal stands, the way it faces (from `+x` toward `+z`) and its size.
#[derive(Copy, Clone)]
pub struct Stand {
    pub at: Vec3,
    pub yaw: f32,
    pub size: f32,
}

impl Stand {
    pub fn new(at: Vec3, yaw: f32, size: f32) -> Self {
        Self { at, yaw, size }
    }

    pub fn put(&self, p: Vec3) -> Vec3 {
        self.at + Quat::from_rotation_y(-self.yaw) * (p * self.size)
    }
}

/// A round of `n` sides along `path`: each point with its half width and half height.
pub fn tube(b: &mut Builder, st: &Stand, path: &[(Vec3, f32, f32)], n: usize) {
    // Each ring's sideways turns no more than the path does, or an upright limb would twist.
    let mut side = Vec3::ZERO;
    let mut rings: Vec<Vec<Vec3>> = Vec::new();
    for (k, &(p, wide, high)) in path.iter().enumerate() {
        let way = path[(k + 1).min(path.len() - 1)].0 - path[k.saturating_sub(1)].0;
        let way = way.normalize_or(Vec3::X);
        let level = way.cross(Vec3::Y);
        side = if k > 0 {
            side.reject_from_normalized(way)
        } else if level.length() > 0.3 {
            level
        } else {
            Vec3::Z.reject_from_normalized(way)
        }
        .normalize_or(Vec3::Z);
        let up = side.cross(way);
        let ring = (0..n).map(|i| {
            let (sin, cos) = (TAU * i as f32 / n as f32).sin_cos();
            st.put(p + side * (cos * wide) + up * (sin * high))
        });
        rings.push(ring.collect());
    }
    for (k, pair) in rings.windows(2).enumerate() {
        let mid = st.put((path[k].0 + path[k + 1].0) / 2.);
        for i in 0..n {
            let j = (i + 1) % n;
            let quad = [pair[0][i], pair[0][j], pair[1][j], pair[1][i]];
            let out = (quad[0] + quad[1] + quad[2] + quad[3]) / 4. - mid;
            for tri in [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]] {
                face(b, &tri, out);
            }
        }
    }
    let ends = [(0, 1), (path.len() - 1, path.len() - 2)];
    for (end, next) in ends {
        face(b, &rings[end], st.put(path[end].0) - st.put(path[next].0));
    }
}

/// A limb of even thickness at each joint.
pub fn limb(b: &mut Builder, st: &Stand, joints: &[Vec3], r: &[f32], n: usize) {
    let path: Vec<_> = joints.iter().zip(r).map(|(p, r)| (*p, *r, *r)).collect();
    tube(b, st, &path, n);
}
