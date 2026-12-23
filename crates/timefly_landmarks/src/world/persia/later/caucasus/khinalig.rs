//! Khinalig, high in the Caucasus, on a hill so steep that one family's roof is the next one's
//! yard. The people have a language of their own that nobody else speaks.
//!
//! `+x` is east, `+z` south. The houses stand on the ground as the land draws it.
use super::khinalig_houses::HOUSES;
use super::khinalig_houses::LIE;
use super::*;

const STONES: Colour = [160, 142, 112];
const STONES_DARK: Colour = [138, 120, 94];
const EARTH_ROOF: Colour = [148, 130, 92];
const WHITEN: Colour = [222, 214, 196];
const TIN: Colour = [150, 158, 160];
const POLE: Colour = [108, 80, 54];
const DUNG: Colour = [96, 76, 52];

/// How deep in the village `p` is: 1 at the crest, 0 at its edge.
fn within(p: Vec2) -> f32 {
    1. - (p / Vec2::new(82., 138.)).length()
}

pub(super) fn village(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let reach = if stage == "early" { 0.45 } else { 0. };
    let mut taken: Vec<Vec2> = Vec::new();
    s.with_finish(Finish::Stone, |s| {
        for (i, h) in HOUSES.iter().enumerate() {
            let v = h.map(f32::from);
            let p = Vec2::new(v[0], v[1]) * 0.1;
            if within(p) < reach || near_mosque(p) {
                continue;
            }
            taken.push(p);
            house(s, p, v[4].to_radians(), [0.1 * v[2], 0.1 * v[3]], i, stage);
        }
        // Steps of houses between them, along the hill, where the map has not drawn them all.
        for row in 0..15 {
            for k in 0..26 {
                let seed = 100 + row * 31 + k;
                let p = Vec2::new(
                    -80. + 11.4 * row as f32,
                    -138. + 11. * k as f32 + 5. * (row % 2) as f32,
                );
                let shut = taken.iter().any(|q| q.distance(p) < 10.6);
                if within(p) < reach.max(0.04) || shut || near_mosque(p) || spread(seed * 3) < 0.13
                {
                    continue;
                }
                let size = [7.4 + 1.8 * spread(seed), 8.6 + 2. * spread(seed * 5)];
                house(s, p, 0.16 * (spread(seed * 7) - 0.5), size, seed, stage);
            }
        }
        mosque(s);
    });
}

/// The mosque's place near the crest.
const MOSQUE: Vec2 = Vec2::new(2., 34.);

fn near_mosque(p: Vec2) -> bool {
    p.distance(MOSQUE) < 13.
}

fn house(s: &mut Site, p: Vec2, turn: f32, [l, w]: [f32; 2], seed: usize, stage: &str) {
    let y = LIE.at(p);
    let c = match seed % 7 {
        0 | 3 => WHITEN,
        1 | 5 => STONES_DARK,
        _ => STONES,
    };
    let tin = stage == "now" && spread(seed * 13) < 0.3;
    let top = y + 3.4 + 2.4 * spread(seed * 11);
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., l, w], y - 7., top);
        s.block(
            if tin { TIN } else { EARTH_ROOF },
            [0., 0., l + 0.7, w + 0.7],
            top,
            top + 0.4,
        );
        if tin {
            s.taper(
                TIN,
                [0., 0., l + 0.7, w + 0.7],
                top + 0.4,
                top + 1.9,
                [0.2, w - 3.],
            );
        }
        if !s.near() {
            return;
        }
        for (i, out) in WAYS.into_iter().enumerate() {
            let (far, long) = if i % 2 == 0 { (l, w) } else { (w, l) };
            for u in [-0.25, 0.25] {
                let at = out * 0.5 * far + out.perp() * u * long;
                pane(s, NIGHT, point(at, top - 2.), out, [0.9, 1.1]);
            }
        }
        // Beam ends along the eaves, a heap of dung bricks for the winter, a chimney.
        if s.full() {
            for i in 0..5 {
                let z = w * ((i as f32 + 0.5) / 5. - 0.5);
                s.block(POLE, [0., z, l + 1.1, 0.16], top - 0.2, top);
            }
        }
        if !tin && seed.is_multiple_of(3) {
            s.taper(
                DUNG,
                [0.2 * l, 0.2 * w, 2., 1.5],
                top + 0.4,
                top + 1.6,
                [0.9, 0.5],
            );
        }
        s.block(STONES_DARK, [-0.28 * l, -0.2 * w, 0.7, 0.7], top, top + 1.4);
    });
}

/// The old mosque on the top, with a short round minaret.
fn mosque(s: &mut Site) {
    let y = LIE.at(MOSQUE);
    s.placed(MOSQUE, 0.1, |s| {
        s.block(STONES, [0., 0., 12., 10.], y - 7., y + 5.6);
        s.block(EARTH_ROOF, [0., 0., 12.8, 10.8], y + 5.6, y + 6.);
        for z in [-3., 0., 3.] {
            s.panel(NIGHT, Vec2::new(-6., z), Vec2::NEG_X, [1.1, 2.2], y + 2.4);
            s.panel(NIGHT, Vec2::new(6., z), Vec2::X, [1.1, 2.2], y + 2.4);
        }
        let q = Vec2::new(4., -3.4);
        s.post(
            STONES_DARK,
            q,
            &[
                (1.6, y + 6.),
                (1.3, y + 13.),
                (1.6, y + 13.2),
                (1.6, y + 13.8),
            ],
            s.steps(14, 9, 6),
        );
        belfry(s, [STONES, TIN], q, [1.2, y + 13.8, y + 16., y + 18.4], 6);
    });
}
