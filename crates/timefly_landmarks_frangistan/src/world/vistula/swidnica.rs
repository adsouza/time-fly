//! The Church of Peace at Świdnica, 1656 to 1657. The emperor let the Protestants have one church, if they
//! used only wood, loam and straw, and finished in a year. 7,500 people fit in it. `+x` is west to east.
use super::*;

const LIME: Colour = [234, 226, 206];
const BEAM: Colour = [62, 48, 40];
const ROOF: Colour = [116, 78, 60];

pub(super) fn church(s: &mut Site) {
    s.block(GRASS, [0., 0., 72., 52.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        for (at, top, rise) in [
            // The long hall and the one across it.
            ([0., 0., 44., 20.], 15., 8.5),
            ([-1., 0., 19., 30.5], 15., 8.5),
        ] {
            timbered(s, at, top);
            gabled_roof(s, at, top, rise);
        }
        // Lower rooms were added all round: a sacristy, a hall for the dead, one for weddings.
        for (at, top, rise) in [
            ([-25., 0., 8., 13.], 8., 5.),
            ([25., 0., 8., 13.], 8., 5.),
            ([-3., 18.4, 13., 8.], 8., 4.5),
            ([-3., -17.6, 12., 6.6], 8., 4.5),
            ([-15., 12.4, 10., 6.], 7., 3.),
            ([14., 12.4, 12., 6.], 7., 3.),
            ([-15., -12.4, 10., 6.], 7., 3.),
            ([14., -12.4, 12., 6.], 7., 3.),
        ] {
            timbered(s, at, top);
            s.ridged(ROOF, [at[0], at[1], at[2] + 1., at[3] + 1.], top, rise);
        }
    });
    s.post(
        ROOF,
        Vec2::new(-1., 0.),
        &[(1.4, 22.8), (1.2, 25.4), (1.8, 25.6), (0.1, 29.)],
        8,
    );
    for (at, out) in [
        (Vec3::new(-3., LOW, 22.5), Vec2::Y),
        (Vec3::new(29.1, LOW, 0.), Vec2::X),
        (Vec3::new(-29.1, LOW, 0.), Vec2::NEG_X),
    ] {
        s.square_pane(OAK, at, out, [2.6, 3.6]);
    }
    graves(s);
    for (x, z, h) in [
        (-32., -20., 13.),
        (30., -21., 12.),
        (-31., 21., 11.),
        (31., 20., 14.),
    ] {
        tree(s, Vec2::new(x, z), h, (h as usize) % 2);
    }
}

fn gabled_roof(s: &mut Site, [x, z, l, w]: [f32; 4], top: f32, rise: f32) {
    let ends = if l > w {
        [l + 0.8, 0.3]
    } else {
        [0.3, w + 0.8]
    };
    s.taper(ROOF, [x, z, l + 0.9, w + 1.2], top, top + rise, ends);
}

/// White loam between black beams, with small windows in rows: one row for every gallery inside.
fn timbered(s: &mut Site, [x, z, l, w]: [f32; 4], top: f32) {
    s.block(LIME, [x, z, l, w], 0., top);
    let o = Vec2::new(x, z);
    let floors = (top / 3.6).round() as usize;
    for v in SIDES {
        let [far, long] = if v.x == 0. { [w, l] } else { [l, w] };
        let mid = o + v * (0.5 * far + 0.02);
        let half = v.perp() * 0.5 * long;
        let n = (long / 2.2).round() as usize;
        for f in 0..floors {
            let lo = top * f as f32 / floors as f32;
            let hi = top * (f + 1) as f32 / floors as f32;
            timbers(s, BEAM, [mid - half, mid + half], v, [lo.max(LOW), hi], n);
            let gap = v * 0.06;
            let sill = lo + 1.;
            let k = (n / 2).max(1);
            panes(
                s,
                [mid - half + gap, mid + half + gap],
                v,
                &[[sill, 1.5]],
                k,
                1.1,
            );
        }
    }
}

/// Old stones stand crooked in the long grass round the church.
fn graves(s: &mut Site) {
    if !s.near() {
        return;
    }
    for i in 0..26 {
        let a = 2.4 * i as f32;
        let p = Vec2::new(33. * a.cos(), 23.5 * a.sin());
        let h = 0.9 + 0.4 * (i % 3) as f32;
        s.block([150, 146, 134], [p.x, p.y, 0.3, 0.8], LOW - 0.1, LOW + h);
    }
}
