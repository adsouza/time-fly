//! France's borders: forts, a lighthouse, a port that lasted ten months, the hills that coal left,
//! and an arch for people who were never found.
use super::palaces::range::{Range, Top, Walls};
use super::*;

mod arromanches;
mod brisach;
mod cordouan;
mod couvertoirade;
mod loos;
mod queribus;
mod thiepval;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "neuf-brisach" => brisach::town(s),
        "queribus-castle" => queribus::castle(s),
        "arromanches-mulberry" => arromanches::harbour(s),
        "thiepval-memorial" => thiepval::arch(s),
        "cordouan-lighthouse" => cordouan::light(s),
        "loos-slag-heaps" => loos::heaps(s),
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
        let m = super::super::super::build(id, Some(phase), None, Lod::Full).expect(id);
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

    #[test]
    fn the_great_arch_at_thiepval_is_open_both_ways() {
        way(
            "thiepval-memorial",
            "now",
            &[[0., 14., 40.], [0., 14., -40.]],
        );
        way("thiepval-memorial", "now", &[[40., 8., 0.], [-40., 8., 0.]]);
    }
}
