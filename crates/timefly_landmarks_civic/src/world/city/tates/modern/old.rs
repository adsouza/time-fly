//! The first Bankside station: an engine house and a boiler house under long roofs, coal in heaps
//! by the river, and iron and brick stacks.
use super::*;

const STOCK_BRICK: Colour = [156, 122, 84];
const ROOF_SLATE: Colour = [92, 96, 98];
const COAL: Colour = [40, 39, 40];

pub(super) fn draw(s: &mut Site, age: Age) {
    // The engine house grew from 70 m to 129 m long, 15 m wide.
    let south = if age == Age::Stacks { 58. } else { 14. };
    shed(s, [22., 37., -56., south], [13., 5.]);
    shed(s, [2., 21., -40., 8.], [10., 5.]);
    if age == Age::Stacks {
        shed(s, [39., 64., -40., 50.], [21., 5.5]);
        for z in [-30., -14., 2., 18., 34.] {
            let stack = [(1.7, 24.), (1.5, 44.), (1.7, 44.4), (1.7, 45.4)];
            s.turn(STEELWORK, [51.5, z], &stack);
        }
    } else {
        shed(s, [39., 60., -40., 6.], [11., 5.]);
        for z in [-30., -14., 2.] {
            let stack = [(2.6, 0.), (2.4, 6.), (1.6, 43.), (2.1, 43.6), (2.1, 46.)];
            s.turn(STOCK_BRICK, [66.5, z], &stack);
        }
    }
    shed(s, [-60., -30., 20., 44.], [6., 3.5]);
    for [x, z, r] in [
        [-18., -46., 9.],
        [-36., -44., 7.5],
        [-20., -26., 7.],
        [-52., -47., 8.],
    ] {
        s.turn(
            COAL,
            [x, z],
            &[(r, STREET - 0.2), (0.5 * r, 0.34 * r), (0.4, 0.55 * r)],
        );
    }
}

/// A long shed `[x0, x1, z0, z1]` under one roof, its walls and its roof so high, with round-headed
/// windows between its piers.
fn shed(s: &mut Site, at: [f32; 4], [wall, rise]: [f32; 2]) {
    let [x, z, w, d] = rect(at);
    s.range([STOCK_BRICK, ROOF_SLATE], [x, z, w, d], wall, rise);
    let window = [(0.25 * wall, 0.78 * wall, Head::Round)];
    s.windows([SLIT, STOCK_BRICK], [x, z, w, d], &window, [5.2, 2.2]);
}
