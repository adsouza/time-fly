//! The Hall of Ocean Life: the blue whale over a dim blue floor, and lit windows under and over
//! the balcony. The whale has hung there since 1969.
use super::*;

const DEEP_BLUE: Colour = [44, 74, 108];
const FLOOR: Colour = [30, 46, 66];
const SEA: Colour = [74, 146, 178];
const SAND: Colour = [150, 136, 100];
const FISH: [Colour; 3] = [[206, 170, 70], [176, 186, 190], [190, 92, 66]];
const FLOOR_Y: f32 = 0.6;
const CEILING: f32 = 17.;

const HALL: Hall = Hall {
    wing: [21., 60., 4., 48.],
    hall: [22., 59., 5., 47.],
    y: [FLOOR_Y, CEILING],
    top: 18.5,
    ways: [&[], &[], &[[24., 29., 9.]], &[]],
    foot: LEVEL,
    stone: COURT,
    lining: DEEP_BLUE,
    paving: FLOOR,
};
pub(super) const WHALE: Vec3 = Vec3::new(40.5, 11., 26.);
const BALCONY_DEEP: f32 = 5.;

pub(super) fn draw(s: &mut Site) {
    HALL.build(&mut s.m);
    halls::ledge(&mut s.m, HALL.hall, BALCONY_DEEP, LEVEL, DEEP_BLUE);
    creatures::whale(s, Stand::new(WHALE, 0., 1.));
    let [x0, x1, z0, z1] = HALL.hall;
    let mid = v2((x0 + x1) / 2., (z0 + z1) / 2.);
    let lod = s.lod;
    let walls = [
        (Wall::new([mid.x, z0], [0., 1.], lod), x1 - x0),
        (Wall::new([mid.x, z1], [0., -1.], lod), x1 - x0),
        (Wall::new([x0, mid.y], [1., 0.], lod), z1 - z0),
        (Wall::new([x1, mid.y], [-1., 0.], lod), z1 - z0),
    ];
    for (k, (wall, len)) in walls.into_iter().enumerate() {
        for (j, u) in crate::world::facade::bays(len, 5).enumerate() {
            sea(s, wall, u, [5.6, 2.7, FLOOR_Y + 0.5], k * 5 + j);
            // The way in from the Northwest Coast Hall breaks the balcony's row.
            let way = k == 2 && (24. - 4. ..29. + 4.).contains(&(mid.y + u));
            if !way {
                sea(s, wall, u, [4.6, 2.8, LEVEL + 0.8], k * 5 + j + 2);
            }
        }
    }
    // The great panes of sky light in the ceiling.
    for z in [15., 26., 37.] {
        for x in [28., 36.5, 45., 53.] {
            let (lo, hi) = (
                v(x - 3., CEILING - 0.12, z - 3.4),
                v(x + 3., CEILING - 0.05, z + 3.4),
            );
            deco_box(&mut s.m, SEA, lo, hi);
        }
    }
    let room = HALL.room();
    let blue = Vec3::new(0.16, 0.36, 0.66);
    for x in [29., 40.5, 52.] {
        for z in [13., 39.] {
            s.m.light_in(blue, v(x, 14.6, z), 15., room);
        }
        s.m.light_in(blue * 0.9, v(x, 3.4, 26.), 13., room);
    }
}

/// A window into the sea: weed, sand and fish.
fn sea(s: &mut Site, wall: Wall, u: f32, [w, h, foot]: [f32; 3], seed: usize) {
    let (half, top) = (w / 2., foot + h);
    let o = Opening::new(u, w, foot, top, Head::Flat);
    wall.pane(s.m.part(SEA), o, 0.03);
    let b = s.m.part(BRONZE);
    let t = 0.14;
    for x in [u - half - t, u + half] {
        wall.bar(b, [x, x + t], [foot - t, top + t], [0., 0.5]);
    }
    for y in [foot - t, top] {
        wall.bar(b, [u - half, u + half], [y, y + t], [0., 0.5]);
    }
    if !s.full() {
        return;
    }
    let across = [u - half, u + half];
    wall.bar(s.m.part(SAND), across, [foot, foot + 0.3], [0.03, 0.4]);
    for k in 0..7 {
        let f = ((k * 37 + seed * 53) % 100) as f32 / 100.;
        let g = ((k * 61 + seed * 29) % 100) as f32 / 100.;
        let (x, y) = (u + (f - 0.5) * (w - 1.2), foot + 0.6 + g * (h - 1.));
        let long = 0.2 + 0.25 * ((k + seed) % 3) as f32;
        let way = if (k + seed).is_multiple_of(2) {
            1.
        } else {
            -1.
        };
        let at = |a: f32, y1: f32| wall.point(x + way * a * long, y + y1 * long, 0.2);
        let body = [
            at(0.6, 0.),
            at(0.1, 0.26),
            at(-0.5, 0.05),
            at(-0.5, -0.05),
            at(0.1, -0.24),
        ];
        let tail = [at(-0.45, 0.), at(-0.75, 0.24), at(-0.75, -0.24)];
        let b = s.m.part(FISH[(k + seed) % 3]);
        for side in [&body[..], &tail[..]] {
            face(b, side, point(wall.out, 0.));
        }
    }
}
