//! French forts and fortified towns: Neuf-Brisach, Quéribus, and La Couvertoirade.
use super::*;

const OAK: Colour = [96, 70, 48];
const SLATE: Colour = [94, 100, 112];
const TURF: Colour = [112, 134, 78];
use timefly_landmarks_kit::world::france_range::{Range, Top, Walls};

mod brisach;
mod couvertoirade;
mod queribus;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "neuf-brisach" => brisach::town(s),
        "queribus-castle" => queribus::castle(s),
        "la-couvertoirade" => couvertoirade::village(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::blocked;

    fn way(id: &str, phase: &str, points: &[[f32; 3]]) {
        let m = super::super::build(id, Some(phase), None, Lod::Full).expect(id);
        for leg in points.windows(2) {
            let hit = blocked(&m, leg[0].into(), leg[1].into());
            assert_eq!(hit, None, "{id} {phase}");
        }
    }

    #[test]
    fn the_fly_goes_in_at_the_keep_of_queribus_and_round_its_pillar() {
        for phase in ["royal", "ruin", "now"] {
            way(
                "queribus-castle",
                phase,
                &[
                    [-4., 25., 0.],
                    [-16., 25., 0.],
                    [-18., 25., 3.],
                    [-24., 25., 3.],
                    [-24., 25., -3.],
                ],
            );
        }
    }

    #[test]
    fn the_gates_of_la_couvertoirade_are_open() {
        for phase in ["walled", "now"] {
            way(
                "la-couvertoirade",
                phase,
                &[[-18., 2.2, -66.], [-18., 2.2, -48.]],
            );
        }
    }
}
