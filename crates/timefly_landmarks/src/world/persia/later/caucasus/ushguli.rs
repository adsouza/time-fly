//! Chazhashi, one of the four hamlets of Ushguli, among the highest villages of Europe. Every
//! family built a tower beside its house, against avalanches, raiders and the neighbours.
//!
//! `+x` is east, `+z` south. The houses stand on the ground as the land draws it.
use super::ushguli_houses::HOUSES;
use super::ushguli_houses::LIE;
use super::*;

const SLATE: Colour = [134, 130, 120];
const SLATE_DARK: Colour = [104, 102, 98];
const PALE_SLATE: Colour = [158, 150, 134];
const LARCH: Colour = [110, 84, 58];

pub(super) fn village(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let first = stage == "first";
    s.with_finish(Finish::Stone, |s| {
        for (i, h) in HOUSES.iter().enumerate() {
            let v = h.map(f32::from);
            let p = Vec2::new(v[0], v[1]) * 0.1;
            let [l, w] = [0.1 * v[2], 0.1 * v[3]];
            let y = LIE.at(p);
            let slim = l * w < 47. && l.max(w) < 1.65 * l.min(w);
            if first && !slim && spread(i * 7) < 0.4 {
                continue;
            }
            s.placed(p, v[4].to_radians(), |s| {
                if slim {
                    tower(s, y, 0.5 * (l + w), i);
                } else if stage == "now" && spread(i * 11) < 0.16 {
                    s.room(
                        SLATE,
                        [0., 0., l, w],
                        0.8,
                        [y - 5., y + 2. + 2. * spread(i)],
                        [[0.; 2]; 4],
                    );
                } else {
                    house(s, y, [l, w], i);
                }
            });
        }
        // Queen Tamar's castle on the rock above the hamlet.
        let p = Vec2::new(60., 20.);
        let y = LIE.at(p);
        for [x, z] in [[52., 14.], [66., 26.]] {
            s.placed(Vec2::new(x, z), 0.3, |s| tower(s, y, 6., 3));
        }
    });
}

/// Four or five floors that draw in as they rise, and a crown that stands out on little arches.
fn tower(s: &mut Site, y: f32, side: f32, seed: usize) {
    let c = if seed.is_multiple_of(3) {
        PALE_SLATE
    } else {
        SLATE
    };
    let side = side.clamp(4.8, 6.6);
    let h = 17. + 5. * spread(seed * 5);
    let top = 0.72 * side;
    s.taper(c, [0., 0., side, side], y - 5., y + h, [top, top]);
    let wide = top + 1.1;
    s.block(c, [0., 0., wide, wide], y + h + 0.8, y + h + 3.4);
    for out in WAYS {
        for u in [-0.33, 0., 0.33] {
            let q = out * (0.5 * wide - 0.3) + out.perp() * u * wide;
            s.block(SLATE_DARK, [q.x, q.y, 0.5, 0.5], y + h - 0.2, y + h + 0.8);
            if s.near() && u != 0. {
                s.panel(
                    NIGHT,
                    out * 0.5 * wide + out.perp() * 0.7 * u * wide,
                    out,
                    [0.6, 1.3],
                    y + h + 1.3,
                );
            }
        }
        if s.near() {
            for k in 1..4 {
                let t = k as f32 / 4.;
                let at = out * (0.5 * (side + (top - side) * (t * h + 5.) / (h + 5.)) + 0.02);
                pane(s, NIGHT, point(at, y + t * h), out, [0.4, 0.9]);
            }
        }
    }
    saddle(s, SLATE_DARK, [0., 0., wide, wide], y + h + 3.4, 1.7);
}

/// A house of two floors: beasts and people below, hay above.
fn house(s: &mut Site, y: f32, [l, w]: [f32; 2], seed: usize) {
    let c = if seed.is_multiple_of(4) {
        PALE_SLATE
    } else {
        SLATE
    };
    let top = y + 5.6 + 1.6 * spread(seed * 3);
    s.block(c, [0., 0., l, w], y - 5., top);
    if l >= w {
        saddle(s, SLATE_DARK, [0., 0., l, w], top, 0.24 * w);
    } else {
        s.placed(Vec2::ZERO, 0.5 * PI, |s| {
            saddle(s, SLATE_DARK, [0., 0., w, l], top, 0.24 * l)
        });
    }
    if !s.near() {
        return;
    }
    for (i, out) in WAYS.into_iter().enumerate() {
        let (far, long) = if i % 2 == 0 { (l, w) } else { (w, l) };
        let n = (long / 4.).floor() as usize;
        for k in 0..n {
            let u = long * ((k as f32 + 0.5) / n as f32 - 0.5);
            let at = out * 0.5 * far + out.perp() * u;
            pane(s, NIGHT, point(at, top - 2.), out, [0.7, 0.8]);
        }
    }
    s.block(
        LARCH,
        [0., 0.5 * w + 0.6, 0.7 * l, 1.2],
        top - 2.8,
        top - 2.6,
    );
}
