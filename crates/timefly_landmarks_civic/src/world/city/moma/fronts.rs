//! The wings beside the building of 1939 that the fly sees only from outside.
use super::*;

const DARK_GLASS: Colour = [52, 60, 66];
/// Pelli's glass, in bands of a few greys and blues.
const BANDS: [Colour; 3] = [[96, 112, 124], [80, 98, 114], [112, 120, 124]];

/// Johnson's annex of 1951, a narrow front of glass and black steel.
pub(super) fn annex(s: &mut Site) {
    glazed(
        s,
        DARK_GLASS,
        STEELWORK,
        [22., 31.6, 0., 30.],
        [0., 24.],
        [2.4, 4.],
    );
}

/// Johnson's east wing of 1964: deep frames of dark steel, three bays wide, with rounded corners.
pub(super) fn east_wing(s: &mut Site) {
    const TOP: f32 = 31.3;
    let at = rect(EAST_WING);
    s.with_finish(Finish::Glass, |s| s.block(DARK_GLASS, at, 0., TOP));
    s.roofing(at, TOP);
    if !s.near() {
        return;
    }
    for (side, len) in Wall::sides(at, s.lod) {
        // The west side is against the building of 1939, but for its last few metres.
        if side.out.x < -0.5 {
            continue;
        }
        let n = if len > 20. { 7 } else { 3 };
        let bay = len / n as f32;
        let full = s.full();
        let part = s.m.part(STEELWORK);
        for k in 0..=n {
            let u = (len - 0.5) * (k as f32 / n as f32 - 0.5);
            side.rib(part, [u - 0.25, u + 0.25], [0., TOP], 0.45);
        }
        for k in 1..=6 {
            let y = 5.2 * k as f32;
            side.rib(
                part,
                [-len / 2., len / 2.],
                [y - 0.35, (y + 0.35).min(TOP)],
                0.4,
            );
        }
        if !full {
            continue;
        }
        // Quarter curves in the frames' corners.
        for k in 0..n {
            let u = len * ((k as f32 + 0.5) / n as f32 - 0.5);
            for floor in 0..6 {
                let mid = 5.2 * floor as f32 + 2.6;
                for (sx, sy) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                    let corner = side.point(u + sx * (bay / 2. - 0.2), mid + sy * 2.3, 0.36);
                    let along = side.point(u + sx * (bay / 2. - 1.1), mid + sy * 2.3, 0.36);
                    let up = side.point(u + sx * (bay / 2. - 0.2), mid + sy * 1.4, 0.36);
                    let bend = side.point(u + sx * (bay / 2. - 0.46), mid + sy * 2.04, 0.36);
                    let out = point(side.out, 0.);
                    face(part, &[corner, along, bend], out);
                    face(part, &[corner, bend, up], out);
                }
            }
        }
    }
}

/// Pelli's west wing of 1984, at the foot of the tower and beside it.
pub(super) fn west_wing(s: &mut Site) {
    let [_, _, _, z1] = TOWER;
    let at = [-20., TOWER[0], -4.3, z1];
    s.block(STEELWORK, rect(at), 0., 5.);
    for k in 0..5 {
        let y = 5. + 4. * k as f32;
        glazed(s, BANDS[k % 3], ALUMINIUM, at, [y, y + 4.], [1.6, 4.]);
    }
}
