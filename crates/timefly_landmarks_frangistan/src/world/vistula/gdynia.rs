//! The insurance building in Gdynia, built in 1935 and 1936 when the whole town was about ten years old: a low
//! part that ends in a round corner like a ship's bridge, and a taller one behind. `+x` is east.
use super::*;

const PALE_WALL: Colour = [232, 224, 204];
const BLACK: Colour = [44, 44, 48];
const EDGE: Colour = [206, 198, 178];

pub(super) fn office(s: &mut Site) {
    s.block(FLAGS, [0., -10., 70., 42.], 0., LOW);
    s.with_finish(Finish::Matte, |s| {
        // The low part, five floors, along the main street.
        let round = Vec2::new(21.4, -7.6);
        let low = [-4.3, -8.8, 51.4, 15.6];
        layers(s, low, 18.6);
        s.post(BLACK, round, &[(8.2, 0.), (8.2, 4.4)], 28);
        s.post(PALE_WALL, round, &[(8.5, 4.4), (8.5, 19.4)], 28);
        s.post(EDGE, round, &[(8.8, 19.), (8.8, 19.6)], 28);
        let n = s.steps(26, 18, 10);
        for y in [5.4, 8.9, 12.4, 15.9] {
            for i in 0..n {
                let v = Vec2::from_angle(-FRAC_PI_2 + PI * (i as f32 + 0.5) / n as f32);
                s.square_pane(
                    PANE,
                    point(round + v * 8.56, y),
                    v,
                    [0.96 * PI * 8.5 / n as f32, 1.9],
                );
            }
        }
        for i in 0..7 {
            let v = Vec2::from_angle(-1.3 + 0.433 * i as f32);
            s.square_pane(PANE, point(round + v * 8.26, 1.), v, [2.4, 2.8]);
        }
        // The tall part, seven floors, and its own half-round end.
        let tall = [15.6, -17.6, 14.6, 20.];
        layers(s, tall, 25.8);
        let p = Vec2::new(20.6, -21.);
        s.post(PALE_WALL, p, &[(4.6, 4.4), (4.6, 27.4)], 20);
        s.post(EDGE, p, &[(4.9, 27.), (4.9, 27.6)], 20);
        for i in 0..7 {
            let v = Vec2::from_angle(-1.35 + 0.45 * i as f32);
            for k in 0..6 {
                let at = p + v * 4.66;
                s.square_pane(PANE, point(at, 5.4 + 3.5 * k as f32), v, [1.7, 1.9]);
            }
        }
        s.post(DARK, Vec2::new(15., -16.), &[(0.18, 25.8), (0.08, 37.)], 6);
    });
}

/// Black stone below, pale stone above, and windows in long stripes.
fn layers(s: &mut Site, [x, z, l, w]: [f32; 4], top: f32) {
    s.block(BLACK, [x, z, l - 0.6, w - 0.6], 0., 4.4);
    s.block(PALE_WALL, [x, z, l, w], 4.4, top);
    s.block(EDGE, [x, z, l + 0.5, w + 0.5], top - 0.3, top + 0.3);
    let floors = ((top - 4.6) / 3.5).round() as usize;
    let o = Vec2::new(x, z);
    for v in SIDES {
        let [far, long] = if v.x == 0. { [w, l] } else { [l, w] };
        let p = o + v * (0.5 * far + 0.05);
        for f in 0..floors {
            let y = 5.4 + 3.5 * f as f32;
            s.square_pane(PANE, point(p, y), v, [long - 1.6, 1.9]);
            for u in bays(long - 1.6, (long / 2.4) as usize) {
                let q = p + v * 0.05 + v.perp() * u;
                s.square_pane(PALE_WALL, point(q, y), v, [0.3, 1.9]);
            }
        }
        let q = p - v * 0.3;
        for u in bays(long - 2., (long / 4.) as usize) {
            s.square_pane(PANE, point(q + v.perp() * u, 1.), v, [2.8, 2.7]);
        }
    }
}
