//! The bare rock of Central Park ([`timefly_core::landmarks::park_ground`]), over the hills the
//! region lays on the park's pad.

use crate::prelude::*;
use timefly_core::landmarks::park_ground::{ROCK_STEP_M, ROCKS, Rocks, hill_m, sides_m};
use timefly_landmarks_kit::EMBED_M;
use timefly_landmarks_kit::crag::{SCHIST, crag, rough};

use super::models::{Lod, Model};
use super::parts::face;

/// The fly bounces off rock that stands at least this far (m) over the grass; lower, the ground
/// itself stops it.
const SOLID_M: f32 = 0.45;
/// How rough it is, next to a freshly broken cliff: the ice wore the park's rocks smooth.
const WORN: f32 = 0.4;
/// How much (m) the tops of one box's cells may differ.
const LEVEL_M: f32 = 0.5;
/// The rock under Balto, from corner to corner: the statue brings its own.
const BALTO_S: [[f32; 2]; 2] = [[-1449.0, 262.0], [-1435.0, 290.0]];

/// Draws every rock. Far off they are too small to see.
pub(super) fn lay(m: &mut Model, lod: Lod) {
    if lod == Lod::Far {
        return;
    }
    let rocks = &*ROCKS;
    for at in rocks.cells() {
        let Some(quad) = quad(rocks, at).filter(|quad| !balto_s(quad)) else {
            continue;
        };
        if lod == Lod::Full {
            crag(m, &quad, free(rocks, at));
        } else {
            let mid = 0.5 * (quad[0] + quad[2]);
            face(
                m.part(SCHIST[usize::from(rough(mid) > 0.15)]),
                &quad,
                Vec3::Y,
            );
        }
    }
    sides(m, rocks);
    if lod == Lod::Full {
        solid(m, rocks);
    }
}

/// The sides of the rocks where the ground of a sight is cut into their hill.
fn sides(m: &mut Model, rocks: &Rocks) {
    for at in rocks.cells() {
        let Some(top) = quad(rocks, at) else {
            continue;
        };
        let mid = 0.25 * top.iter().sum::<Vec3>();
        let deep = Vec3::Y * sides_m([mid.x, mid.z]);
        if deep.y == 0.0 {
            continue;
        }
        let [i, j] = at.map(i32::from);
        for (k, beside) in [[i, j - 1], [i + 1, j], [i, j + 1], [i - 1, j]]
            .into_iter()
            .enumerate()
        {
            if rocks.is_rock(beside.map(|n| n.max(0) as u16)) {
                continue;
            }
            let [a, b] = [top[k], top[(k + 1) % 4]];
            let out = (0.5 * (a + b) - mid).with_y(0.0);
            let grey = SCHIST[usize::from(rough(a) > 0.15)];
            face(m.part(grey), &[a, b, b - deep, a - deep], out);
        }
    }
}

fn balto_s(quad: &[Vec3; 4]) -> bool {
    let mid = 0.5 * (quad[0] + quad[2]);
    let [[x0, z0], [x1, z1]] = BALTO_S;
    (x0..x1).contains(&mid.x) && (z0..z1).contains(&mid.z)
}

/// A cell's corners in the park's model, which sinks into the ground as every landmark's.
fn quad(rocks: &Rocks, at: [u16; 2]) -> Option<[Vec3; 4]> {
    let up = Vec3::Y * EMBED_M as f32;
    rocks.quad(at).map(|quad| quad.map(|p| p + up))
}

/// How free each corner of a cell is to move: only with rock all round it.
fn free(rocks: &Rocks, [i, j]: [u16; 2]) -> [f32; 4] {
    [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]].map(|[i, j]| {
        let round = [[0, 0], [1, 0], [0, 1], [1, 1]];
        let all = round
            .into_iter()
            .all(|[a, b]| i >= a && j >= b && rocks.is_rock([i - a, j - b]));
        WORN * f32::from(u8::from(all))
    })
}

/// Boxes under the rocks, each as long across the park as they stay near one height.
fn solid(m: &mut Model, rocks: &Rocks) {
    struct Run {
        from: [u16; 2],
        to: u16,
        low: f32,
        high: f32,
    }
    let close = |m: &mut Model, run: Run| {
        let at = |[i, j]: [u16; 2]| {
            quad(rocks, [i, j])
                .map(|q| q[0].with_y(0.0))
                .unwrap_or_default()
        };
        let long = f32::from(run.to - run.from[1] + 1) * ROCK_STEP_M;
        let size = Vec3::new(ROCK_STEP_M, run.high - run.low, long);
        let foot = at(run.from).with_y(run.low);
        m.collide(foot + 0.5 * size, size);
    };
    let mut open: Option<Run> = None;
    for at in rocks.cells() {
        let Some(quad) = quad(rocks, at) else {
            continue;
        };
        let mid = 0.25 * quad.iter().sum::<Vec3>();
        let ground = hill_m([mid.x, mid.z]) - sides_m([mid.x, mid.z]);
        let stands = mid.y - EMBED_M as f32 - ground > SOLID_M && !balto_s(&quad);
        if let Some(run) = &mut open
            && stands
            && run.from[0] == at[0]
            && run.to + 1 == at[1]
            && (run.high - mid.y).abs() < LEVEL_M
        {
            run.to = at[1];
            run.low = run.low.min(ground - 1.0);
            continue;
        }
        if let Some(run) = open.take() {
            close(m, run);
        }
        open = stands.then_some(Run {
            from: at,
            to: at[1],
            low: ground - 1.0,
            high: mid.y,
        });
    }
    if let Some(run) = open {
        close(m, run);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rocks_look_up_and_stop_the_fly_no_higher_than_they_are_drawn() {
        let mut m = Model::default();
        lay(&mut m, Lod::Full);
        assert!(m.colliders.len() < 4_000, "{}", m.colliders.len());
        let tall = m.colliders.iter().map(|c| c.centre.y + c.half.y);
        let drawn = m.triangles().flatten().map(|p| p.y).fold(0.0, f32::max);
        assert!(tall.fold(0.0, f32::max) <= drawn);
        for t in m.triangles() {
            assert!((t[1] - t[0]).cross(t[2] - t[0]).y >= 0.0, "{t:?}");
        }
        let mut far = Model::default();
        lay(&mut far, Lod::Far);
        assert_eq!(far.triangles().count(), 0);
    }
}
