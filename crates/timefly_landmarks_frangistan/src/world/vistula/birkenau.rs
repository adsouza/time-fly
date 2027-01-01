//! The memorial at Birkenau, unveiled on 16 April 1967 between the ruins at the end of the railway line. It is
//! here only as it is today: grey stones, steps, and a row of plates with the same words in many languages.
use super::*;

const PALE_STONE: Colour = [152, 148, 140];
const DARK_STONE: Colour = [84, 82, 80];
const PLATE: Colour = [70, 74, 66];

pub(super) fn memorial(s: &mut Site) {
    s.block(PALE_STONE, [0., 0., 58., 74.], 0., LOW);
    for k in 0..4 {
        let k = k as f32;
        s.block(
            PALE_STONE,
            [-6. - k, 0., 38. - 2. * k, 64. - 3. * k],
            LOW,
            LOW + 0.18 * (k + 1.),
        );
    }
    let lo = LOW + 0.72;
    // A row of low blocks, like stone coffins, and a taller group in the middle.
    for (i, z) in bays(48., 11).enumerate() {
        for x in [-10., -13.6] {
            let h = [1.5, 2.1, 1.2, 1.8][(i + (x < -11.) as usize) % 4];
            if z.abs() > 7. {
                s.block(DARK_STONE, [x, z, 2.7, 3.2], lo, lo + h);
            }
        }
    }
    for (x, z, l, w, h) in [
        (-13., -3.6, 3., 3., 5.6),
        (-13., 0., 3., 3.4, 6.4),
        (-13., 3.8, 3., 3., 5.),
        (-9.8, -1.8, 2.4, 3., 3.6),
        (-9.8, 2., 2.4, 3., 3.),
    ] {
        s.taper(DARK_STONE, [x, z, l, w], lo, lo + h, [0.86 * l, 0.86 * w]);
    }
    s.block([28, 28, 30], [-9.6, 0., 0.8, 2.6], lo + 1.2, lo + 2.4);
    for z in bays(52., 23) {
        s.taper(PLATE, [8., z, 1.6, 1.5], LOW + 0.18, LOW + 0.6, [1., 1.4]);
    }
}
