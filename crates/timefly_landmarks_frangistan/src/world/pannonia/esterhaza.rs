//! Eszterháza: a hunting lodge that Prince Nikolaus made into a palace in the shape of a horseshoe, where
//! Haydn wrote music for thirty years. `+x` is south, the garden's side; the gate is at the other end.
use super::*;

const OCHRE: Colour = [232, 206, 142];
const SLATE: Colour = [142, 92, 74];

pub(super) fn palace(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(GRASS, [4., 0., 166., 118.], 0., 0.62);
    main_house(s, phase == "lodge");
    if phase == "lodge" {
        s.block(GRAVEL, [10., 0., 60., 12.], 0., LOW + 0.03);
        return;
    }
    s.block(GRAVEL, [4., 0., 78., 72.], 0., LOW + 0.02);
    for side in [-1., 1.] {
        // The straight wing, the block that stands out sideways, and the long arm.
        range(s, [9., side * 44.5, 84., 13.6], [10.6, 5.], 20);
        range(s, [-14., side * 74., 12., 48.], [6.4, 3.6], 11);
        if phase == "now" {
            quarter(s, side);
        }
    }
    if phase == "now" {
        gate(s);
        fountain(s);
    }
    for side in [-1., 1.] {
        for i in 0..5 {
            let p = Vec2::new(18. + 14. * i as f32, side * 55.6);
            s.steep(HEDGE, p, [1.3, LOW, 5.4], 8);
        }
    }
}

const GRAVEL: Colour = [204, 190, 158];
const HEDGE: Colour = [66, 98, 62];

/// A wing of yellow walls with white strips between its windows and a hipped roof with windows in it.
fn range(s: &mut Site, [x, z, l, w]: [f32; 4], [top, rise]: [f32; 2], n: usize) {
    s.block(OCHRE, [x, z, l, w], 0., top);
    s.block(LIME, [x, z, l + 0.7, w + 0.7], top - 0.6, top);
    let cap = if l > w {
        [l - w, 0.6 * w - 3.]
    } else {
        [0.6 * l - 3., w - l]
    };
    s.taper(SLATE, [x, z, l + 0.8, w + 0.8], top, top + rise, cap);
    if !s.near() {
        return;
    }
    let floors = if top > 8. { 2 } else { 1 };
    for v in SIDES {
        let [long, half] = if v.x == 0. {
            [l, 0.5 * w]
        } else {
            [w, 0.5 * l]
        };
        let n = if long == l.max(w) { n } else { 3 };
        let mid = Vec2::new(x, z) + v * (half + 0.05);
        for (i, u) in bays(long - 0.6, n).enumerate() {
            let at = mid + v.perp() * u;
            for f in 0..floors {
                let y = 1.5 + 4.6 * f as f32;
                s.square_pane(LIME, point(at, y - 0.2), v, [1.8, 3.2]);
                s.square_pane(PANE, point(at + v * 0.05, y), v, [1.2, 2.7]);
            }
            if i > 0 {
                let q = at - v.perp() * 0.5 * (long - 0.6) / n as f32;
                s.square_pane(LIME, point(q, LOW), v, [0.5, top - 1.2]);
            }
        }
    }
}

/// The house in the middle: three floors, a hall above them on the roof, and a double stair to the yard.
fn main_house(s: &mut Site, lodge: bool) {
    if lodge {
        range(s, [61., 0., 18., 34.], [10., 6.], 7);
        s.light(OAK, Vec3::new(51.9, LOW, 0.), Vec2::NEG_X, [2., 3.4], false);
        return;
    }
    range(s, [58., 0., 26., 50.], [11.6, 3.4], 11);
    let x = 58.;
    s.block(OCHRE, [x, 0., 27.6, 20.], 0., 14.6);
    s.block(LIME, [x, 0., 28.4, 20.8], 13.8, 14.8);
    for side in [-1., 1.] {
        let v = Vec2::new(side, 0.);
        let face = x + side * 13.86;
        for u in bays(18., 5) {
            for (y, h) in [(1.4, 3.), (6., 4.4), (11.4, 1.6)] {
                s.square_pane(LIME, Vec3::new(face, y - 0.2, u), v, [2., h + 0.4]);
                s.square_pane(PANE, Vec3::new(face + side * 0.05, y, u), v, [1.4, h]);
            }
        }
        for u in bays(20., 6) {
            let q = Vec2::new(face, u * 1.12);
            s.block(LIME, [q.x, q.y, 0.7, 0.8], 0., 13.8);
        }
        // Urns and trophies along the edge of the roof.
        for u in bays(20., 6) {
            let q = Vec2::new(face - side * 0.4, u * 1.1);
            s.post(LIME, q, &[(0.4, 14.8), (0.5, 15.4), (0.2, 16.4)], 8);
        }
    }
    // The room on the roof, from which you can see the whole park.
    s.block(OCHRE, [x, 0., 15., 14.], 14.6, 20.);
    s.block(LIME, [x, 0., 15.8, 14.8], 19.4, 20.2);
    s.taper(SLATE, [x, 0., 15.8, 14.8], 20.2, 23.8, [6., 5.]);
    for v in SIDES {
        let half = if v.x == 0. { 7.05 } else { 7.55 };
        for u in [-4., 0., 4.] {
            s.light(
                PANE,
                point(Vec2::new(x, 0.) + v * half + v.perp() * u, 15.8),
                v,
                [1.6, 3.],
                false,
            );
        }
    }
    stair(s, 44.2);
}

/// Two stairs curve up from the yard to a balcony on columns.
fn stair(s: &mut Site, face: f32) {
    let top = 5.4;
    s.block(LIME, [face - 2.2, 0., 4.4, 9.], top - 0.4, top);
    for u in [-4., -1.6, 1.6, 4.] {
        s.post(
            LIME,
            Vec2::new(face - 4., u),
            &[(0.4, 0.), (0.36, top - 0.4)],
            8,
        );
    }
    for u in bays(9., 12) {
        s.block(DARK, [face - 4.3, u, 0.1, 0.1], top, top + 1.);
    }
    s.block(GOLD, [face - 4.3, 0., 0.14, 9.], top + 1., top + 1.12);
    let n = 12;
    for side in [-1., 1.] {
        for i in 0..n {
            let t = i as f32 / n as f32;
            let a = t * 0.5 * std::f32::consts::PI;
            let p = Vec2::new(
                face - 2.4 - 6. * a.sin() * 0.9,
                side * (4.6 + 6.6 * (1. - a.cos()) + 3. * t),
            );
            let y = top * (1. - t);
            s.block(LIME, [p.x, p.y, 3., 1.7], 0., y.max(LOW + 0.2));
        }
    }
    s.light(
        OAK,
        Vec3::new(face - 0.1, LOW, 0.),
        Vec2::NEG_X,
        [2.4, 4.],
        false,
    );
}

/// The low wing that swings round in a quarter circle from the straight one to the gate.
fn quarter(s: &mut Site, side: f32) {
    let c = Vec2::new(-33., side * 7.);
    let n = 8;
    let [inner, outer] = [32., 43.];
    let at = |i: usize, r: f32| {
        let a = 0.5 * std::f32::consts::PI * i as f32 / n as f32;
        c + r * Vec2::new(-a.sin(), side * a.cos())
    };
    for i in 0..n {
        let line = [
            at(i, inner),
            at(i + 1, inner),
            at(i + 1, outer),
            at(i, outer),
        ];
        s.polygon(OCHRE, &line, 0., 5.8);
        let eaves = [
            at(i, inner - 0.3),
            at(i + 1, inner - 0.3),
            at(i + 1, outer + 0.3),
            at(i, outer + 0.3),
        ];
        s.polygon(LIME, &eaves, 5.4, 5.9);
        for (k, half) in [0.3, 1.7, 3.1].iter().enumerate() {
            let y = 5.9 + 0.8 * k as f32;
            let r = [inner + half, outer - half];
            let ring = [at(i, r[0]), at(i + 1, r[0]), at(i + 1, r[1]), at(i, r[1])];
            s.polygon(SLATE, &ring, y, y + 0.8);
        }
        let mid = 0.5 * (at(i, inner) + at(i + 1, inner));
        let v = (c - mid).normalize();
        for u in [-1.6, 1.6] {
            let p = mid + v * 0.05 + v.perp() * u;
            s.light(LIME, point(p, LOW), v, [2.2, 4.4], false);
            s.light(PANE, point(p + v * 0.05, LOW + 0.2), v, [1.7, 3.9], false);
        }
    }
}

/// The famous gate: curls of iron between two stone posts.
fn gate(s: &mut Site) {
    let x = -76.;
    for u in [-6., -2.6, 2.6, 6.] {
        s.block(LIME, [x, u, 1.3, 1.3], 0., 5.6);
        s.post(
            LIME,
            Vec2::new(x, u),
            &[(0.8, 5.6), (0.5, 6.4), (0.7, 7.), (0.1, 8.)],
            8,
        );
    }
    s.with_finish(Finish::PaintedSteel, |s| {
        for i in 0..=36 {
            let u = -6. + i as f32 / 3.;
            let high = if u.abs() < 2.6 {
                4.6 + 1.6 * (1. - (u / 2.6).powi(2))
            } else {
                3.8
            };
            s.block(DARK, [x, u, 0.09, 0.09], LOW, high);
        }
        for y in [1.3, 3.7] {
            s.block(DARK, [x, 0., 0.12, 12.], y, y + 0.14);
        }
        for i in 0..14 {
            let a = std::f32::consts::PI * (i as f32 + 0.5) / 14.;
            let u = 2.4 * a.cos();
            let y = 4.4 + 2. * a.sin();
            s.medal(GOLD, Vec3::new(x - 0.06, y, u), Vec2::NEG_X, 0.24);
        }
    });
}

fn fountain(s: &mut Site) {
    let p = Vec2::new(-20., 0.);
    s.post(LIME, p, &[(9., 0.), (9., 1.1)], 24);
    s.with_finish(Finish::Pond, |s| {
        s.post(WATER, p, &[(8.3, 0.9), (8.3, 1.16)], 24);
    });
    s.boulder([150, 142, 128], p, 1., 1.6);
    s.figure(LIME, p, 2.4, 2.);
}
