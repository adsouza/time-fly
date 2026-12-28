//! Where bales, stooks and haycocks lie on a cut field: in lines, as the baler or the reapers
//! went, a little out of true.
use super::{Holding, Left};
use crate::landuse::parcels::unit_hash;
use bevy_math::{DVec2, Vec3};

/// The most lying on one field: more are set further apart.
const MOST: f64 = 220.0;
/// How near (m) to a field's edge anything lies.
const EDGE_M: f64 = 2.5;

const SEED_ALONG: u32 = 0xba_1e01;
const SEED_ACROSS: u32 = 0xba_1e02;
const SEED_TURN: u32 = 0xba_1e03;
const SEED_MISSING: u32 = 0xba_1e04;
const SEED_CORNER: u32 = 0xba_1e05;

/// One bale (or stook, or cock) on its field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bale {
    /// Along and across the field from its middle (m).
    pub at: DVec2,
    /// How high (m) its underside is over the ground: 0 but in a stack.
    pub up: f32,
    /// Its long side's (a round one's axis') turn from the field's rows toward its across axis.
    pub turn: f32,
    /// Its own number, for its looks.
    pub seed: u32,
}

impl Left {
    /// Length, height and width (m): of a round bale, the way it is wide and its diameter.
    pub fn size(self) -> Vec3 {
        let [length, height, width] = match self {
            Left::Stook => [1.9, 1.35, 1.3],
            Left::Shock => [1.7, 2.3, 1.7],
            Left::Haycock => [2.5, 1.6, 2.5],
            Left::Small => [0.92, 0.36, 0.46],
            Left::Round => [1.2, 1.5, 1.5],
            Left::Big => [2.4, 0.9, 1.2],
            Left::Wrapped => [1.2, 1.25, 1.25],
        };
        Vec3::new(length, height, width)
    }

    /// How far (m) apart along a line and from line to line, and by how much (radians) one may
    /// be out of true.
    fn spacing(self) -> (f64, f64, f32) {
        match self {
            Left::Stook => (9., 11., 0.25),
            Left::Shock => (9., 9., 3.),
            Left::Haycock => (10., 11., 3.),
            Left::Small => (9., 6.5, 0.4),
            Left::Round => (26., 17., 0.35),
            Left::Big => (34., 17., 0.08),
            Left::Wrapped => (24., 17., 0.35),
        }
    }
}

fn hashed(key: [i32; 2], cell: [i32; 2], seed: u32) -> f32 {
    let mixed = [
        key[0].wrapping_mul(7_919).wrapping_add(cell[0]),
        key[1].wrapping_mul(7_907).wrapping_add(cell[1]),
    ];
    unit_hash(mixed, seed)
}

/// What lies on the field of this `key` and half size `half` (m). Beside a farm, the first small
/// or big square bales stand in a stack in one corner, ready to be carted.
pub fn lying(left: Left, key: [i32; 2], half: DVec2, holding: Holding) -> Vec<Bale> {
    let (mut along, mut across, loose) = left.spacing();
    let room = (half - EDGE_M).max(DVec2::ZERO) * 2.;
    let crowd = (room.x * room.y / (along * across) / MOST).sqrt().max(1.);
    along *= crowd;
    across *= crowd;
    let mut bales = Vec::new();
    let stack = (holding == Holding::Farm).then(|| stack(left, key, half));
    let stacked = stack.iter().flatten().flatten().copied();
    let near_stack = |at: DVec2| stacked.clone().any(|b| b.at.distance(at) < 6.);
    let lines = (room.y / across) as i32;
    let each = (room.x / along) as i32;
    for line in 0..lines {
        for i in 0..each {
            let cell = [i, line];
            // Some have been carted already.
            if hashed(key, cell, SEED_MISSING) < 0.08 {
                continue;
            }
            // Lines don't start level with one another.
            let start = f64::from(hashed(key, [-1, line], SEED_ALONG)) * 0.5;
            let jog = f64::from(hashed(key, cell, SEED_ALONG)) * 0.35;
            let sway = (f64::from(hashed(key, cell, SEED_ACROSS)) - 0.5) * 0.12;
            let at = DVec2::new(
                (f64::from(i) + start + jog) * along - room.x / 2.,
                (f64::from(line) + 0.5 + sway) * across - room.y / 2.,
            );
            if near_stack(at) {
                continue;
            }
            let turn = (hashed(key, cell, SEED_TURN) - 0.5) * 2. * loose;
            bales.push(Bale {
                at,
                up: 0.,
                turn,
                seed: bales.len() as u32,
            });
        }
    }
    bales.extend(stacked);
    bales
}

/// The stack in one corner of a farm's field: how many bales long, deep and high.
fn stack(left: Left, key: [i32; 2], half: DVec2) -> Option<Vec<Bale>> {
    let [long, deep, high] = match left {
        Left::Small => [6, 5, 5],
        Left::Big => [4, 2, 4],
        _ => return None,
    };
    let size = left.size().as_dvec3() + 0.02;
    let corner = |k| hashed(key, [k, -7], SEED_CORNER) < 0.5;
    let way = DVec2::new(
        if corner(0) { 1. } else { -1. },
        if corner(1) { 1. } else { -1. },
    );
    let out = DVec2::new(size.x * f64::from(long), size.z * f64::from(deep)) / 2.;
    let middle = (half - EDGE_M - 1. - out) * way;
    if (half - out * 2.).min_element() < 8. {
        return None;
    }
    let mut bales = Vec::new();
    for y in 0..high {
        for x in 0..long {
            for z in 0..deep {
                // The top row is half gone.
                if y == high - 1 && x >= long / 2 {
                    continue;
                }
                let cell = [x + 40 * y, z];
                let slip = (hashed(key, cell, SEED_ALONG) - 0.5) * 0.08;
                let at = DVec2::new(
                    (f64::from(x) + 0.5) * size.x + f64::from(slip),
                    (f64::from(z) + 0.5) * size.z,
                );
                bales.push(Bale {
                    at: middle - out + at,
                    up: (f64::from(y) * size.y) as f32,
                    turn: 0.,
                    seed: (y * 97 + x * 13 + z) as u32,
                });
            }
        }
    }
    Some(bales)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARCEL: DVec2 = DVec2::new(44., 24.);
    const STRIP: DVec2 = DVec2::new(187., 65.);

    #[test]
    fn bales_lie_on_their_field_and_apart() {
        for left in Left::ALL {
            for (half, holding) in [(PARCEL, Holding::Parcel), (STRIP, Holding::Farm)] {
                let bales = lying(left, [31, -8], half, holding);
                assert!((4..400).contains(&bales.len()), "{left:?}: {}", bales.len());
                let least = f64::from(left.size().x.max(left.size().z));
                for (i, a) in bales.iter().enumerate() {
                    assert!((half - a.at.abs()).min_element() > 0.6, "{left:?} {a:?}");
                    if a.up > 0. {
                        continue;
                    }
                    for b in &bales[..i] {
                        let near = a.at.distance(b.at);
                        assert!(
                            near > least || holding == Holding::Farm && near > 0.4,
                            "{left:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_farms_square_bales_are_stacked_in_a_corner() {
        for (left, holding, stacked) in [
            (Left::Small, Holding::Farm, true),
            (Left::Big, Holding::Farm, true),
            (Left::Round, Holding::Farm, false),
            (Left::Small, Holding::Parcel, false),
        ] {
            let bales = lying(left, [5, 9], STRIP, holding);
            assert_eq!(bales.iter().any(|b| b.up > 0.), stacked, "{left:?}");
        }
        // Every bale up in the stack rests on another.
        let bales = lying(Left::Big, [5, 9], STRIP, Holding::Farm);
        let size = Left::Big.size();
        for b in bales.iter().filter(|b| b.up > 0.) {
            let under = |a: &&Bale| (b.up - a.up - size.y).abs() < 0.03;
            assert!(
                bales
                    .iter()
                    .filter(under)
                    .any(|a| a.at.distance(b.at) < 0.2)
            );
        }
    }

    #[test]
    fn each_field_has_its_own_lay() {
        let of = |key| lying(Left::Round, key, PARCEL, Holding::Parcel);
        assert_eq!(of([1, 2]), of([1, 2]));
        assert_ne!(of([1, 2]), of([2, 2]));
    }
}
