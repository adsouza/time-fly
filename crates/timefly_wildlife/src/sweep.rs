//! Tails and other round things that bend up and down.

use bevy_math::prelude::*;
use timefly_geom::Builder;

const SIDES: usize = 10;

/// Sweeps an ellipse through `sections` in the plane at `z`: each gives its middle's x and y, its
/// radius in the plane, across the way it goes, and its radius along z. The ends are closed.
pub fn sweep(b: &mut Builder, sections: &[[f32; 4]], z: f32) {
    let middle = |i: usize| Vec2::new(sections[i][0], sections[i][1]);
    let last = sections.len() - 1;
    let ring = |i: usize| {
        let along = middle((i + 1).min(last)) - middle(i.saturating_sub(1));
        let across = along.normalize_or(Vec2::X).perp();
        let [x, y, r, w] = sections[i];
        std::array::from_fn::<_, SIDES, _>(|k| {
            let (s, c) = (std::f32::consts::TAU * k as f32 / SIDES as f32).sin_cos();
            Vec3::new(x + across.x * r * c, y + across.y * r * c, z + w * s)
        })
    };
    for i in 0..last {
        let (a, b2) = (ring(i), ring(i + 1));
        for k in 0..SIDES {
            let j = (k + 1) % SIDES;
            b.add(&[a[k], a[j], b2[j], b2[k]], &[[0, 1, 2], [0, 2, 3]]);
        }
    }
    let (start, end) = (ring(0), ring(last));
    for k in 1..SIDES - 1 {
        b.add(
            &[start[0], start[k + 1], start[k], end[0], end[k], end[k + 1]],
            &[[0, 1, 2], [3, 4, 5]],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bent_tube_faces_out_all_the_way() {
        // Forward, up, and back over itself, as a squirrel's tail goes.
        let bend = [[0., 0.], [1., 0.2], [1.6, 1.], [1.2, 1.8], [0.3, 2.]];
        let sections = bend.map(|[x, y]| [x, y, 0.2, 0.3]);
        let mut b = Builder::default();
        sweep(&mut b, &sections, 0.5);
        let volume: f32 = b.faces().map(|[p, q, r]| p.dot(q.cross(r)) / 6.).sum();
        assert!(volume > 0.4, "{volume}");
        for [p, q, r] in b.faces() {
            let centre = (p + q + r) / 3.;
            let nearest = (0..=40)
                .map(|k| {
                    let t = k as f32 / 10.;
                    let i = (t as usize).min(3);
                    let (a, b) = (Vec2::from(bend[i]), Vec2::from(bend[i + 1]));
                    a.lerp(b, t - i as f32).extend(0.5)
                })
                .min_by(|a, b| a.distance(centre).total_cmp(&b.distance(centre)))
                .unwrap();
            assert!((q - p).cross(r - p).dot(centre - nearest) > -1e-4);
        }
    }
}
