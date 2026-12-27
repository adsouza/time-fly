//! The Veresk Bridge on the railway over the Alborz, 1936: 66 m of plain stone and cement arch
//! over a gorge, with no steel in it. The deck runs along `x`; heights are from the stream.
use super::masonry::NIGHT;
use super::mining::rails;
use super::*;

const DECK: f32 = 110.;
const HALF: f32 = 56.2;
const PALE_STONE: Colour = [176, 168, 150];

pub(super) fn bridge(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        // The great arch, thin at the crown.
        let span = [66., DECK - 5., DECK - 1.];
        s.bay(PALE_STONE, Vec2::ZERO, 71., span, [4., 7.4], false);
        for side in [-1., 1.] {
            s.taper(
                PALE_STONE,
                [side * 35.5, 0., 9., 9.4],
                48.,
                DECK - 1.,
                [5., 7.4],
            );
            // Four little arches on each bank carry the deck to it.
            for i in 0..3 {
                let x = side * (41. + 5.4 * i as f32);
                let small = [4., DECK - 4., DECK - 1.];
                s.bay(
                    PALE_STONE,
                    Vec2::new(x, 0.),
                    DECK - 14.,
                    small,
                    [1.4, 6.6],
                    false,
                );
                s.block(
                    PALE_STONE,
                    [x + side * 2.6, 0., 1.6, 6.6],
                    62. + 11. * i as f32,
                    DECK - 1.,
                );
            }
        }
        s.block(PALE_STONE, [0., 0., 2. * HALF, 7.8], DECK - 1., DECK);
        for z in [-3.6, 3.6] {
            s.block(PALE_STONE, [0., z, 2. * HALF, 0.4], DECK, DECK + 1.1);
        }
        // Holes over the arch's shoulders, to save stone.
        if s.near() {
            for x in [-26., -21., 21., 26.] {
                for z in [-1., 1.] {
                    s.panel(
                        NIGHT,
                        Vec2::new(x, z * 3.72),
                        Vec2::new(0., z),
                        [2.8, 7.],
                        97.,
                    );
                }
            }
        }
    });
    if s.near() {
        rails(s, [-HALF, HALF], 0., |_| DECK + 0.15);
    }
}
