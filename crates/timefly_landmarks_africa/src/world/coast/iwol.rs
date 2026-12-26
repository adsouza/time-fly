//! Iwol, a village of the Bedik on a hill in the far south-east of Senegal. They went up there to be
//! safe and stayed. In the middle stands a baobab 23 m round.
//!
//! `+x` is east, `+z` south. The village stands on the hill as the region draws it.
use super::iwol_plan::{HOUSES, LIE};
use super::*;

const MUD: Colour = [172, 124, 88];
const STONES: Colour = [140, 118, 100];

pub(super) fn village(s: &mut Site) {
    let early = s.phase == Some("early");
    baobab(
        s,
        point(Vec2::ZERO, LIE.at(Vec2::ZERO) - 0.6),
        21.,
        3.6,
        true,
    );
    s.with_finish(Finish::Plaster, |s| {
        for (i, row) in HOUSES.iter().enumerate() {
            let [x, z, r] = [row[0], row[1], row[2]].map(|v| 0.1 * f32::from(v));
            let p = Vec2::new(x, z);
            if p.length() < 9. || early && (i % 3 != 0 || row[3] == 0) {
                continue;
            }
            // The floor stands on stones where the hill falls away.
            let lo = LIE.at(p);
            let under = (0..6)
                .map(|k| LIE.at(p + radial(k, 6) * r))
                .fold(lo, f32::min);
            if row[3] == 0 {
                square(s, p, [lo, under], r, i);
            } else if r < 1.6 {
                granary(s, p, lo, r);
            } else {
                round(s, p, [lo, under], r, i);
            }
        }
        // Mango and cotton trees among the houses.
        for i in 0..9 {
            let p = radial(i * 4, 9) * (24. + 44. * spread(i * 3));
            if HOUSES
                .iter()
                .all(|h| p.distance(0.1 * Vec2::new(f32::from(h[0]), f32::from(h[1]))) > 4.5)
            {
                s.tree(p, LIE.at(p) - 0.3, 7. + 4. * spread(i));
            }
        }
    });
}

/// A round house: the map's outline is the edge of its straw.
fn round(s: &mut Site, p: Vec2, [lo, under]: [f32; 2], r: f32, seed: usize) {
    let wall = 0.74 * r;
    let n = s.steps(12, 8, 5);
    s.post(
        STONES,
        p,
        &[(wall + 0.25, under - 0.3), (wall + 0.2, lo + 0.25)],
        n,
    );
    s.post(MUD, p, &[(wall, lo + 0.2), (wall, lo + 2.)], n);
    let (eaves, peak) = (lo + 1.75, lo + 1.75 + 1.25 * r);
    let c = if seed.is_multiple_of(3) {
        STRAW_DARK
    } else {
        STRAW
    };
    s.post(
        c,
        p,
        &[(r, eaves), (0.52 * r, eaves + 0.62 * r), (0., peak)],
        n,
    );
    if s.near() {
        let way = Vec2::from_angle(6.3 * spread(seed * 7));
        s.panel(SHADE, p + way * wall * 0.98, way, [0.8, 1.45], lo + 0.25);
        s.post(STRAW_DARK, p, &[(0.2, peak - 0.25), (0.16, peak + 0.35)], 5);
    }
}

/// A store for grain on legs.
fn granary(s: &mut Site, p: Vec2, lo: f32, r: f32) {
    let n = s.steps(9, 6, 4);
    if s.near() {
        for k in 0..4 {
            let q = p + radial(k, 4) * 0.55 * r;
            s.block(WOOD, [q.x, q.y, 0.18, 0.18], lo - 0.5, lo + 0.75);
        }
    }
    s.post(
        MUD,
        p,
        &[
            (0.6 * r, lo + 0.7),
            (0.74 * r, lo + 1.3),
            (0.7 * r, lo + 2.3),
        ],
        n,
    );
    s.post(STRAW, p, &[(r, lo + 2.15), (0., lo + 2.2 + 1.2 * r)], n);
}

/// A house with corners, under a sheet of tin: the newest ones.
fn square(s: &mut Site, p: Vec2, [lo, under]: [f32; 2], r: f32, seed: usize) {
    let side = 1.35 * r;
    s.placed(p, 0.5 * spread(seed), |s| {
        s.block(MUD, [0., 0., side, side], under - 0.3, lo + 2.5);
        s.taper(
            [164, 156, 150],
            [0., 0., side + 0.5, side + 0.5],
            lo + 2.5,
            lo + 3.4,
            [side + 0.4, 0.1],
        );
        s.panel(
            SHADE,
            Vec2::new(0., 0.5 * side),
            Vec2::Y,
            [0.8, 1.7],
            lo + 0.1,
        );
    });
}
