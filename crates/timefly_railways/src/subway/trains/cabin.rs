//! What the fly meets of a car: a hollow box with a floor, a roof and ends, and sides that are open
//! where the doors are. The people and the seats in it are no hindrance.

use bevy_math::Vec3;
use timefly_core::transport::subway::trains::Stock;

use super::shape::{DOOR_M, SKIN_M, Shape};

/// How far (m) the driver's wall is from the front of a cab.
const CAB_M: f32 = 1.45;
/// The height (m) of its ceiling: the lowest, at its sides.
const CEILING_M: f32 = 2.08;
/// How thick (m) the floor, the roof and the ends are taken to be.
const THICK_M: f32 = 0.25;

/// A box in the car's own metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub centre: Vec3,
    pub half: Vec3,
}

impl Block {
    fn between(a: [f32; 3], b: [f32; 3]) -> Self {
        let (a, b) = (Vec3::from(a), Vec3::from(b));
        Self {
            centre: (a + b) / 2.0,
            half: (b - a) / 2.0,
        }
    }
}

/// The room in a car.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cabin {
    /// Its corners, inside the walls.
    pub low: Vec3,
    pub high: Vec3,
    side_m: f32,
    /// Where the car ends in front.
    front_m: f32,
    doors: &'static [f32],
    door_half_m: f32,
}

impl Cabin {
    /// The room of a car with a driver's cab in front, or of one between two others.
    pub fn of(stock: Stock, cab: bool) -> Self {
        let s = Shape::of(stock);
        let front = if cab { CAB_M } else { SKIN_M };
        let side = s.side_m - SKIN_M;
        Self {
            low: Vec3::new(SKIN_M - s.half_m, 0.0, -side),
            high: Vec3::new(s.half_m - front, CEILING_M, side),
            side_m: s.side_m,
            front_m: s.half_m,
            doors: s.doors,
            door_half_m: s.door_half_m,
        }
    }

    /// Whether `p` is in it, or in one of its doorways.
    pub fn holds(&self, p: Vec3) -> bool {
        let out = Vec3::new(0.0, 0.05, self.side_m - self.high.z);
        p.cmpge(self.low - out).all() && p.cmple(self.high + out).all()
    }

    /// The nearest place to `p` that is `clear` metres off its walls.
    pub fn keep(&self, p: Vec3, clear: f32) -> Vec3 {
        p.clamp(self.low + clear, self.high - clear)
    }

    /// The middles of its doorways on one `side` (1 its right, -1 its left), `out` metres before
    /// them.
    pub fn doorways(&self, side: f32, out: f32) -> impl Iterator<Item = Vec3> + use<> {
        let z = side * (self.side_m + out);
        let doors = self.doors.iter();
        doors.map(move |&x| Vec3::new(x, DOOR_M / 2.0, z))
    }

    /// Its floor, roof, ends and sides, with the doors of the side `open` (1 its right, -1 its
    /// left) gone.
    pub fn blocks(&self, open: Option<f32>) -> Vec<Block> {
        let (low, high, side) = (self.low, self.high, self.side_m);
        let mut all = vec![
            Block::between([low.x, -THICK_M, -side], [high.x, 0.0, side]),
            Block::between([low.x, high.y, -side], [high.x, high.y + THICK_M, side]),
            Block::between([low.x - THICK_M, 0.0, -side], [low.x, high.y, side]),
            // The driver's cab is shut.
            Block::between([high.x, 0.0, -side], [self.front_m + THICK_M, high.y, side]),
        ];
        for z in [1.0, -1.0] {
            let [near, far] = [high.z * z, side * z];
            let (near, far) = (near.min(far), near.max(far));
            let mut wall = |from: f32, to: f32, foot: f32| {
                if to > from {
                    all.push(Block::between([from, foot, near], [to, high.y, far]));
                }
            };
            if open != Some(z) {
                wall(low.x, high.x, 0.0);
                continue;
            }
            // As far apart as the leaves slide.
            let half = self.door_half_m * 0.97;
            let mut from = low.x;
            for door in self.doors {
                wall(from, door - half, 0.0);
                wall(door - half, door + half, DOOR_M);
                from = door + half;
            }
            wall(from, high.x, 0.0);
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn free(blocks: &[Block], p: Vec3) -> bool {
        const FLY_M: f32 = 0.1;
        blocks
            .iter()
            .all(|b| ((p - b.centre).abs() - b.half).max_element() > FLY_M)
    }

    #[test]
    fn a_car_is_open_only_at_its_doors() {
        for (stock, cab) in Stock::ALL.into_iter().flat_map(|s| [(s, false), (s, true)]) {
            let cabin = Cabin::of(stock, cab);
            let (shut, open) = (cabin.blocks(None), cabin.blocks(Some(1.0)));
            let across = |blocks: &[Block], x: f32, z: f32| {
                (0..=20).all(|i| free(blocks, Vec3::new(x, 1.0, z * i as f32 / 20.0)))
            };
            for &door in cabin.doors {
                assert!(across(&open, door, 2.5), "{stock:?} {door}");
                assert!(
                    cabin
                        .doorways(1.0, 0.1)
                        .any(|p| free(&open, p) && p.x == door)
                );
                assert!(!across(&open, door, -2.5) && !across(&shut, door, 2.5));
                assert!(!across(&open, door + 1.2, 2.5));
            }
            // From one end to the other there is nothing in the way.
            let [low, high] = [cabin.low, cabin.high].map(|c| c.x);
            for i in 1..40 {
                let x = low + (high - low) * i as f32 / 40.0;
                let p = Vec3::new(x, 1.0, 0.0);
                assert!(free(&shut, p) && cabin.holds(p));
            }
        }
    }

    #[test]
    fn a_fly_in_the_doorway_is_brought_in() {
        let cabin = Cabin::of(Stock::R160, false);
        let door = Vec3::new(cabin.doors[0], 1.0, cabin.side_m - 0.01);
        assert!(cabin.holds(door) && !cabin.holds(door + Vec3::Z * 0.1));
        let kept = cabin.keep(door, 0.12);
        assert!(free(&cabin.blocks(None), kept) && kept.distance(door) < 0.25);
    }
}
