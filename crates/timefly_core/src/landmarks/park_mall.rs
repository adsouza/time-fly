//! The American elms of Central Park's Mall: two rows down each side of the walk, whose crowns meet
//! over it.

use bevy_math::{Rot2, Vec2};

/// The Mall's own frame in the park's: its origin (Bethesda's fountain) and how far (degrees) it is
/// turned from the park's axes.
const AT: Vec2 = Vec2::new(-1012.0, 60.0);
const TURN_DEG: f32 = -12.7;
/// The rows, across the walk; the outer pair stops at the concert ground.
const ROWS_M: [f32; 4] = [-25.0, -10.8, 10.0, 24.3];
const CONCERT_M: f32 = -232.0;
const FROM_M: f32 = -501.0;
const STEP_M: f32 = 12.2;
const PER_ROW: usize = 32;
/// The bandshell stands on the concert ground's far side, and the bandstand before it on the near one.
const STAGE_M: [f32; 2] = [-198.0, -160.0];
/// How much broader their crowns are than those of the park's other trees.
pub const CROWN: f32 = 1.6;

/// Where they stand (`[x, z]`, m), in the park's model space, in an order in which every n-th is a
/// fair sample.
pub fn elms() -> impl Iterator<Item = [f32; 2]> {
    const COUNT: usize = ROWS_M.len() * PER_ROW;
    // 37 shares no factor with the count, so this goes once to each.
    let places = (0..COUNT).map(|i| i * 37 % COUNT);
    places.filter_map(|i| {
        let (row, k) = (i % ROWS_M.len(), i / ROWS_M.len());
        // No two rows of real trees are quite in step.
        let x = FROM_M + STEP_M * (k as f32 + [0.0, 0.3, 0.1, 0.4][row]);
        let inner = (1..3).contains(&row);
        let open = x > CONCERT_M && (inner || (STAGE_M[0]..STAGE_M[1]).contains(&x));
        (!open).then(|| {
            let at = Rot2::degrees(TURN_DEG) * Vec2::new(x, ROWS_M[row]);
            (AT + at).into()
        })
    })
}

/// Whether a place in the park lies in the elms' rows, where no other tree stands.
pub fn is_elm([x, z]: [f32; 2]) -> bool {
    let p = Rot2::degrees(-TURN_DEG) * (Vec2::new(x, z) - AT);
    (FROM_M - 1.0..-111.0).contains(&p.x) && p.y.abs() < 26.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::landmarks::park_trees::TreeMap;

    #[test]
    fn the_elms_line_the_walk_and_no_other_tree_stands_among_them() {
        let elms: Vec<[f32; 2]> = elms().collect();
        assert!((90..110).contains(&elms.len()), "{}", elms.len());
        assert!(elms.iter().all(|&at| is_elm(at)));
        let among = TreeMap::CentralPark.trees().filter(|&at| is_elm(at));
        assert_eq!(among.count(), elms.len());
    }
}
