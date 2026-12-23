//! The Kaiyuan temple in Quanzhou, and its two pagodas: first of wood, then of granite cut to
//! look like wood, the tallest pair of stone pagodas there is. `+x` is east.
use super::super::super::anatolia::arch;
use super::*;

const PAVING: Colour = [182, 168, 146];
const RED_TILE: Colour = [176, 84, 58];
const RED_BRICK: Colour = [178, 92, 68];
const STONE_GREY: Colour = [186, 178, 162];
const SIDES: usize = 8;
const LOOK: Look = Look {
    post: [140, 62, 48],
    wall: RED_BRICK,
    tile: RED_TILE,
};

pub(super) fn temple(s: &mut Site) {
    s.block(PAVING, [0., 0., 242., 142.], 0., LOW);
    s.block([112, 126, 74], [-66., -8., 86., 100.], 0., LOW + 0.1);
    s.block([112, 126, 74], [80., 0., 66., 50.], 0., LOW + 0.1);
    let wood = s.phase == Some("wood");
    for (p, high) in [(Vec2::new(-104., 6.), 44.06), (Vec2::new(104., 39.), 48.24)] {
        if wood {
            timber_pagoda(s, p, high - 4.);
        } else {
            stone_pagoda(s, p, high);
        }
    }
    // The Hall of Mahavira on its terrace, which people call the hall of a hundred pillars.
    s.block(STONE, [11., -41., 50., 46.], 0., LOW + 1.4);
    s.climb(
        STONE,
        Vec3::new(11., LOW, -14.),
        Vec3::new(11., LOW + 1.4, -18.),
        14.,
        0.,
    );
    s.hall(LOOK, [11., -44., 40., 28.], LOW + 1.4, 9, [6.4, 8.]);
    s.hall(LOOK, [13., 55., 26., 12.], LOW + 0.3, 5, [4.6, 4.4]);
    // Galleries down both sides of the court.
    for (x, z, long) in [(-14_f32, 0., 100.), (37., -10., 104.)] {
        s.block(
            RED_BRICK,
            [x + (x - 11.).signum() * 2.6, z, 0.5, long],
            LOW - 0.5,
            LOW + 3.6,
        );
        s.placed(Vec2::new(x, z), 0.5 * PI, |s| {
            s.with_finish(Finish::RoofTile, |s| {
                s.gable(RED_TILE, [0., 0., long, 7.4], LOW + 3.6, 1.9);
            });
            for i in 0..s.steps(22, 14, 7) {
                let n = s.steps(22, 14, 7) as f32;
                let u = long * ((i as f32 + 0.5) / n - 0.5);
                let v = 2.8 * (x - 11.).signum();
                s.block(LOOK.post, [u, v, 0.4, 0.4], LOW - 0.5, LOW + 3.6);
            }
        });
    }
    // Banyans, and small stone towers, in the court.
    for k in 0..4 {
        for x in [0., 23.] {
            let z = -4. + 14. * k as f32;
            s.tree(Vec2::new(x, z), LOW - 0.1, 13.);
            let p = Vec2::new(x + if x < 5. { 5. } else { -5. }, z + 6.);
            s.block(STONE_GREY, [p.x, p.y, 1.6, 1.6], 0., LOW + 1.8);
            s.post(
                STONE_GREY,
                p,
                &[
                    (0.7, LOW + 1.8),
                    (0.5, LOW + 3.2),
                    (0.8, LOW + 3.4),
                    (0., LOW + 5.),
                ],
                6,
            );
        }
    }
    s.trees(Vec2::new(118., 68.), 150, LOW, |p| {
        let near = p
            .distance(Vec2::new(-104., 6.))
            .min(p.distance(Vec2::new(104., 39.)));
        near > 18. && (p.x < -24. || p.x > 48.)
    });
}

fn side_way(k: usize) -> Vec2 {
    Vec2::from_angle((k as f32 + 0.5) * TAU / SIDES as f32)
}

/// Five storeys of granite, each with a gallery, a door on four sides and carved guardians.
fn stone_pagoda(s: &mut Site, p: Vec2, high: f32) {
    s.placed(p, PI / 8., |s| {
        let o = Vec2::ZERO;
        s.post(STONE_GREY, o, &[(11.6, 0.), (11.6, LOW + 1.4)], SIDES);
        let mut y = LOW + 1.4;
        let spire = 0.2 * high;
        let storey = (high - spire - 1.4) / 5.;
        for i in 0..5 {
            let r = 8. - 0.62 * i as f32;
            let h = storey * (1.12 - 0.06 * i as f32);
            s.post(STONE_GREY, o, &[(r, y), (r, y + 0.72 * h)], SIDES);
            for k in 0..SIDES {
                let way = side_way(k);
                let at = point(way * r * (PI / 8.).cos(), y);
                if k % 2 == i % 2 {
                    s.relief(SHADE, at, way, &arch(1.5, 0.42 * h, false, 4), 0.1);
                } else if s.near() {
                    s.relief([150, 142, 126], at, way, &arch(1.7, 0.4 * h, false, 4), 0.1);
                }
                if s.near() {
                    for u in [-1., 1.] {
                        let q = way * (r * (PI / 8.).cos() + 0.15) + way.perp() * u * 1.9;
                        s.block([168, 158, 138], [q.x, q.y, 0.7, 0.7], y + 0.2, y + 0.4 * h);
                    }
                    let corner = radial(k, SIDES) * (r + 0.1);
                    s.post(STONE_GREY, corner, &[(0.4, y), (0.36, y + 0.72 * h)], 6);
                }
            }
            // Stone brackets, stone eaves, and the next gallery on top of them.
            s.post(
                STONE_GREY,
                o,
                &[(r + 0.5, y + 0.66 * h), (r + 1.5, y + 0.76 * h)],
                SIDES,
            );
            let eaves = [
                (r + 2.6, y + 0.76 * h),
                (r + 2.6, y + 0.8 * h),
                (r + 0.5, y + 0.96 * h),
            ];
            s.post([164, 150, 128], o, &eaves, SIDES);
            y += h;
            if i < 4 {
                s.post(
                    STONE_GREY,
                    o,
                    &[(r + 0.5, y - 0.1 * h), (r + 0.5, y)],
                    SIDES,
                );
                if s.near() {
                    s.rail(o, r + 0.35, y);
                }
            }
        }
        let foot = y - 0.4;
        let tip = LOW + high;
        let line = [(6.2, foot), (3., foot + 2.2), (0.9, foot + 3.4)];
        s.post([164, 150, 128], o, &line, SIDES);
        let mast = [
            (0.9, foot + 3.3),
            (0.5, foot + 4.),
            (0.9, foot + 4.8),
            (0.3, tip - 1.6),
        ];
        s.post(GILDED, o, &mast, s.steps(8, 6, 5));
        s.post(
            GILDED,
            o,
            &[(0.2, tip - 1.7), (0.55, tip - 0.9), (0., tip)],
            s.steps(8, 6, 5),
        );
        if s.near() {
            for k in 0..SIDES {
                let end = point(radial(k, SIDES) * 7.6, foot - 0.4);
                s.rod(SHADE, Vec3::Y * (tip - 1.5), end, 0.06);
            }
        }
    });
}

/// The same tower when it was of wood, storey on storey of deep tiled eaves.
fn timber_pagoda(s: &mut Site, p: Vec2, high: f32) {
    s.placed(p, PI / 8., |s| {
        let o = Vec2::ZERO;
        s.post(STONE, o, &[(11., 0.), (11., LOW + 1.2)], SIDES);
        let mut y = LOW + 1.2;
        let storey = (high - 9.) / 7.;
        for i in 0..7 {
            let r = 7.2 - 0.5 * i as f32;
            s.post(LIME, o, &[(r - 0.9, y), (r - 0.9, y + 0.8 * storey)], SIDES);
            for k in 0..SIDES {
                let q = radial(k, SIDES) * r;
                s.post(
                    LOOK.post,
                    q,
                    &[(0.3, y), (0.26, y + 0.72 * storey)],
                    s.steps(6, 5, 4),
                );
                if s.near() && k % 2 == 0 {
                    let way = side_way(k);
                    let at = point(way * (r - 0.9) * (PI / 8.).cos(), y);
                    let door = [[-0.9, 0.], [0.9, 0.], [0.9, 2.4], [-0.9, 2.4]];
                    s.relief(LOOK.post, at, way, &door.map(Vec2::from), 0.08);
                }
            }
            let roof = [
                (r + 0.4, y + 0.66 * storey),
                (r + 2.6, y + 0.72 * storey),
                (r + 2.5, y + 0.78 * storey),
                (r - 0.6, y + storey),
            ];
            s.with_finish(Finish::RoofTile, |s| s.post(GREY_TILE, o, &roof, SIDES));
            y += storey;
        }
        let cap = [(4.6, y - 0.4), (1., y + 2.4)];
        s.with_finish(Finish::RoofTile, |s| s.post(GREY_TILE, o, &cap, SIDES));
        let mast = [
            (0.6, y + 2.3),
            (0.9, y + 3.6),
            (0.3, y + 5.),
            (0., LOW + high),
        ];
        s.post(GILDED, o, &mast, s.steps(8, 6, 5));
    });
}

impl Site<'_> {
    /// A stone rail round the eight sides of a gallery.
    fn rail(&mut self, o: Vec2, r: f32, y: f32) {
        for k in 0..SIDES {
            let [a, b] = [k, k + 1].map(|k| o + radial(k, SIDES) * r);
            self.walling(STONE_GREY, [a, b], 0.14, [y + 0.75, y + 0.95]);
            self.block(STONE_GREY, [a.x, a.y, 0.24, 0.24], y - 0.1, y + 1.);
        }
    }
}
