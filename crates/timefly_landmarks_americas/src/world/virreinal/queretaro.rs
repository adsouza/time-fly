//! The aqueduct of Querétaro: 74 arches to bring water to a town where people were getting ill. The marquis
//! who paid for most of it is said to have done it for a nun. `+x` runs north-east, towards the spring.
use super::*;

const STONE_PINK: Colour = [196, 158, 138];
const PALE_STONE: Colour = [214, 186, 166];
/// The water's height over the middle of the ground, and how far down the piers go to find the ground.
const HIGH: f32 = 24.;
const DEEP: f32 = -17.;

pub(super) fn aqueduct(s: &mut Site) {
    let n = 74;
    let step = 17.3;
    let from = -0.5 * n as f32 * step;
    let [pier, thick] = [4., 4.2];
    let r = 0.5 * (step - pier);
    for i in 0..=n {
        let x = from + step * i as f32;
        s.block(STONE_PINK, [x, 0., pier, thick], DEEP, HIGH - r - 1.4);
        s.block(
            PALE_STONE,
            [x, 0., pier + 0.6, thick + 0.6],
            HIGH - r - 1.7,
            HIGH - r - 1.2,
        );
        if s.near() {
            s.taper(
                STONE_PINK,
                [x, 0., pier + 0.8, thick + 1.6],
                DEEP,
                HIGH - r - 8.,
                [pier, thick],
            );
        }
        if i < n {
            s.arch_bay(
                STONE_PINK,
                [x + 0.5 * step, 0., step - pier, thick],
                HIGH - r - 1.4,
                r,
                HIGH,
            );
            s.block(STONE_PINK, [x, 0., pier, thick], HIGH - r - 1.4, HIGH);
        }
    }
    s.block(
        STONE_PINK,
        [from + step * n as f32, 0., pier, thick],
        HIGH - r - 1.4,
        HIGH,
    );
    let long = n as f32 * step + pier;
    s.block(
        PALE_STONE,
        [0., 0., long, thick + 0.5],
        HIGH - 0.1,
        HIGH + 0.5,
    );
    for side in [-1., 1.] {
        s.block(
            STONE_PINK,
            [0., side * 1.5, long, 0.9],
            HIGH + 0.4,
            HIGH + 1.7,
        );
    }
    s.block(WATER, [0., 0., long, 2.2], HIGH + 0.4, HIGH + 1.1);
}
