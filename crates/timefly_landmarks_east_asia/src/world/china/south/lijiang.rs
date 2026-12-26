//! Black Dragon Pool above Lijiang: the Pavilion to Catch the Moon, on an island you could jump
//! across, and a white bridge with five arches. `+x` runs along the bridge, to the
//! east-south-east; `+z` looks south, down the valley.
use super::*;

const LAWN: Colour = [104, 126, 72];
const MARBLE: Colour = [224, 220, 208];
const HALF: Vec2 = Vec2::new(86., 60.);
/// Where the pavilion's island is.
const ISLE: Vec2 = Vec2::new(-27., -14.);
/// The pond's shore. North is up the page, which is `-z`.
const SHORE: [[f32; 2]; 16] = [
    [-78., -46.],
    [-40., -54.],
    [-18., -46.],
    [-8., -34.],
    [6., -30.],
    [16., -38.],
    [34., -34.],
    [50., -12.],
    [57., 10.],
    [56., 36.],
    [44., 52.],
    [8., 55.],
    [-22., 50.],
    [-38., 40.],
    [-46., 14.],
    [-80., 4.],
];

pub(super) fn pool(s: &mut Site) {
    s.block(LAWN, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW - 0.02);
    let ring = SHORE.map(Vec2::from);
    s.pond(&ring, LOW + 0.02);
    // The west bank runs out into the water as far as the bridge.
    let bank = [
        [-50., 8.],
        [-30., 6.],
        [-15., 12.],
        [-15., 23.],
        [-32., 27.],
        [-50., 26.],
    ];
    s.polygon(LAWN, &bank.map(Vec2::from), 0., LOW + 0.55);
    let bridge = [Vec2::new(-18., 17.), Vec2::new(59., 17.)];
    s.humped_bridge(MARBLE, bridge, 4.6, 5, [LOW, 3.2]);
    let isle = Vec2::splat(10.);
    s.block(
        STONE,
        [ISLE.x, ISLE.y, 2. * isle.x, 2. * isle.y],
        0.,
        LOW + 1.4,
    );
    if s.near() {
        for i in 0..8 {
            for (a, b) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.)] {
                let u = 2.6 * i as f32 - 9.1;
                let p = ISLE + Vec2::new(a, b) * 9.6 + Vec2::new(b, a) * u;
                s.block(MARBLE, [p.x, p.y, 0.3, 0.3], LOW + 1.4, LOW + 2.6);
            }
        }
    }
    // A flat bridge to the shore, where the opera stage is.
    let way = [ISLE + Vec2::new(9., -6.), Vec2::new(-4., -36.)];
    s.walling(STONE, way, 2.6, [LOW + 0.2, LOW + 1.3]);
    if s.phase == Some("pavilion") {
        pavilion(s);
    } else {
        // Only the stone floor it stands on.
        s.block(STONE, [ISLE.x, ISLE.y, 12., 12.], LOW + 1.3, LOW + 1.8);
    }
    s.trees(HALF - 3., 90, LOW, |p| {
        !inside(&ring, p) && shore(&ring, p) > 3. && p.distance(Vec2::new(59., 17.)) > 6.
    });
    for (i, p) in [[-40., 12.], [-34., 22.], [-24., 23.]]
        .into_iter()
        .enumerate()
    {
        s.tree(p.into(), LOW + 0.4, 7. + i as f32);
    }
}

/// Three floors, each with eaves that fly up at the corners.
fn pavilion(s: &mut Site) {
    let look = Look {
        post: [150, 50, 40],
        wall: [120, 66, 48],
        tile: [92, 90, 86],
    };
    s.block(STONE, [ISLE.x, ISLE.y, 14., 14.], LOW + 1.3, LOW + 1.9);
    let mut y = LOW + 1.9;
    for (i, (w, h)) in [(9.4, 4.2), (7.6, 3.6), (5.8, 3.2)].into_iter().enumerate() {
        let core = w - 2.6;
        s.block(look.wall, [ISLE.x, ISLE.y, core, core], y, y + h);
        if s.near() {
            for k in 0..12 {
                let (side, u) = (k / 3, (k % 3) as f32 - 1.);
                let way = radial(side, 4);
                let p = ISLE + 0.5 * w * way + way.perp() * u * 0.5 * w;
                s.post(look.post, p, &[(0.2, y), (0.18, y + h)], s.steps(7, 5, 4));
            }
            for side in 0..4 {
                let way = radial(side, 4);
                let at = point(ISLE + way * 0.5 * core, y + 0.2);
                let door = [[-1.4, 0.], [1.4, 0.], [1.4, 0.74 * h], [-1.4, 0.74 * h]];
                s.relief(LIME, at, way, &door.map(Vec2::from), 0.08);
            }
        }
        s.block(
            GILDED,
            [ISLE.x, ISLE.y, w + 0.4, w + 0.4],
            y + h - 0.3,
            y + h + 0.1,
        );
        let half = Vec2::splat(0.5 * w + 1.9);
        let rise = if i == 2 { 4.2 } else { 2.2 };
        s.swept_roof(look.tile, ISLE, half, 0.3, [y + h, rise]);
        y += h + 1.1;
    }
    let tip = [(0.3, y + 2.4), (0.7, y + 3.4), (0.2, y + 4.2), (0., y + 5.)];
    s.post(GILDED, ISLE, &tip, s.steps(9, 7, 5));
}
