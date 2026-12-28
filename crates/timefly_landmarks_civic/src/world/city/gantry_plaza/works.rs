//! The bottling works on the river, with the sign along the edge of its roof.
//!
//! The two halls are squared up from the city's aerial photograph of 1996, where the sign's
//! struts show along the river front; their heights and windows are estimates.
use super::sign::{self, Bottle};
use super::*;

const WALLS: Colour = [178, 142, 112];
const ROOF: Colour = [206, 200, 184];
const PANES: Colour = [98, 116, 122];
/// The river hall's roof, and the long hall's behind it (m).
const FRONT: f32 = 12.;
const BACK: f32 = 9.;

pub(super) fn draw(s: &mut Site) -> Option<()> {
    let bottle = match s.phase? {
        "embossed" => Bottle::Embossed,
        "swirled" => Bottle::Swirled,
        _ => return None,
    };
    hall(s, [-13.5, 25.5, 92., 42.], FRONT, 3);
    hall(s, [0., -21., 129., 51.], BACK, 2);
    // The long hall's raised roof, glazed along its sides.
    s.block(ROOF, [-17., -14., 94., 17.], BACK, BACK + 3.);
    if s.near() {
        for z in [-22.56, -5.44] {
            s.block(PANES, [-17., z, 92., 0.1], BACK + 0.8, BACK + 2.4);
        }
    }
    // Roof vents.
    if s.near() {
        for i in 0..8 {
            let [x, z] = [-48. + 10. * i as f32, 18. + 9. * (i % 3) as f32];
            s.block(STEEL, [x, z, 2.2, 1.6], FRONT, FRONT + 1.4);
        }
    }
    s.set_down([-22.6, 45.4], 0., |s| {
        let foot = FRONT + 3.4;
        sign::draw(s, foot, bottle);
        // Its legs, and the struts that brace them against the wind off the river.
        let bays = s.steps(12, 6, 3);
        for i in 0..=bays {
            let x = 22.4 * (2. * i as f32 / bays as f32 - 1.);
            let head = Vec3::new(x, foot + 8., -2.2);
            s.beam(
                STEEL,
                Vec3::new(x, FRONT, -2.2),
                Vec3::new(x, foot, -2.2),
                0.14,
            );
            s.beam(STEEL, Vec3::new(x, FRONT, -10.), head, 0.12);
        }
    });
    Some(())
}

/// A flat-roofed factory hall with bands of steel windows on `floors` floors.
fn hall(s: &mut Site, [x, z, l, w]: [f32; 4], top: f32, floors: usize) {
    s.with_finish(Finish::Brick, |s| s.block(WALLS, [x, z, l, w], 0., top));
    s.block(ROOF, [x, z, l - 0.8, w - 0.8], top, top + 0.1);
    if !s.near() {
        return;
    }
    let storey = top / floors as f32;
    let bays = (l / 7.6).round();
    for floor in 0..floors {
        let sill = storey * floor as f32;
        for i in 0..bays as usize {
            let bay = x + l * ((i as f32 + 0.5) / bays - 0.5);
            for side in [-1., 1.] {
                let wall = z + side * (w / 2. + 0.04);
                s.block(
                    PANES,
                    [bay, wall, 5.4, 0.1],
                    sill + 1.1,
                    sill + storey - 0.7,
                );
            }
        }
    }
}
