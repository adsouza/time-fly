use super::*;
use crate::doors::MAX_LAMPS;
use crate::guggenheim::{ROTUNDA, manhattan};

#[test]
fn every_picture_hangs_once_facing_the_atrium_the_right_way_round() {
    let m = manhattan(Lod::Full, 41.15, true);
    let hung: Vec<_> = m.paintings.iter().map(|p| p.picture).collect();
    assert_eq!(hung, SHOW.map(|(name, _)| name));
    assert!(m.lamps.len() <= MAX_LAMPS, "{}", m.lamps.len());
    for p in &m.paintings {
        // The canvas, then its title: each its top left, top right, bottom left, bottom right.
        assert_eq!(p.corners.len(), 8, "{}", p.picture);
        for q in p.corners.chunks(4) {
            let inward = Vec3::new(ROTUNDA.x - q[0].at.x, 0.0, ROTUNDA.y - q[0].at.z);
            assert!(q[0].out.dot(inward.normalize()) > 0.9, "{}", p.picture);
            let right = (q[1].at - q[0].at).normalize();
            assert!(right.distance(Vec3::Y.cross(q[0].out).normalize()) < 1e-3);
            assert!(q[0].at.y > q[2].at.y && q[0].uv.y < q[2].uv.y);
        }
        for t in &p.triangles {
            let [a, b, c] = t.map(|k| p.corners[k as usize]);
            assert!((b.at - a.at).cross(c.at - a.at).dot(a.out) > 0.0);
        }
    }
    assert!(manhattan(Lod::Mid, 41.15, true).paintings.is_empty());
}

#[test]
fn the_pictures_stand_clear_of_the_wall_the_ramps_and_each_other() {
    let mut last: Option<(Vec3, f32)> = None;
    for (i, &(name, aspect)) in SHOW.iter().enumerate() {
        let h = hook(ROTUNDA, i);
        let s = size(aspect);
        let turn = (i as f32 + 0.5) * TURNS / SHOW.len() as f32;
        let bow = s.x * s.x / (8.0 * (outer(h.at.y) - WALL_M));
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            // The canvas itself stays in front of the plaster.
            let on = h.at
                + h.right * x * 0.5 * s.x
                + h.up * y * 0.5 * s.y
                + h.out * (bow + DEPTH_M - 0.03);
            let r = on.xz().distance(ROTUNDA);
            assert!(r < outer(on.y) - WALL_M - 0.02, "{name}: {r} at {}", on.y);
            // Its frame stands over the ramp, and under the ribbon windows of the turn.
            let along = turn - x * 0.5 * s.x / (TAU * r);
            let rail = if y < 0.0 { PLATE * s.y } else { RAIL_M };
            let over = on.y - ramp_top(along) + y * rail;
            assert!((0.2..2.85).contains(&over), "{name}: {over} m up");
        }
        if let Some((at, half)) = last {
            let gap = at.distance(h.at) - half - 0.5 * s.x - 2.0 * RAIL_M;
            assert!(gap > 1.0, "{name} hangs {gap} m from the last");
        }
        last = Some((h.at, 0.5 * s.x));
    }
}
