//! The great mosque of Bolgar, on the Volga: a square forest of columns with a tower at each corner and a
//! minaret by the door, which fell down in 1841 and is back. `+x` is along the wall towards Mecca's left.
use super::*;

const LIME: Colour = [220, 212, 190];
const WORN: Colour = [196, 188, 166];

pub(super) fn mosque(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let whole = phase == "first";
    s.block(
        if whole { STONE } else { GRASS },
        [0., 0., 62., 66.],
        0.,
        0.62,
    );
    let door = -17.;
    if whole {
        s.block(LIME, [0., 0., 34., 34.], 0., 7.4);
        s.taper(SHAKES, [0., 0., 35.4, 35.4], 7.3, 11., [16., 16.]);
        for v in SIDES {
            for t in bays(34., 6) {
                s.light(
                    DARK,
                    point(17. * v + t * v.perp(), 2.6),
                    v,
                    [1.1, 2.8],
                    true,
                );
            }
        }
        s.block(LIME, [0., door - 1., 8., 3.], 0., 9.);
        s.light(
            CREAM,
            Vec3::new(0., LOW, door - 2.52),
            Vec2::NEG_Y,
            [5., 7.],
            true,
        );
        s.light(
            DARK,
            Vec3::new(0., LOW, door - 2.6),
            Vec2::NEG_Y,
            [2.4, 4.2],
            true,
        );
    } else {
        // What is left: the wall's foot, and the columns' feet in rows.
        for v in SIDES {
            let c = 16.4 * v;
            let size = if v.x != 0. { [1.2, 34.] } else { [34., 1.2] };
            s.broken(WORN, [c.x, c.y, size[0], size[1]], 0., 2.6);
        }
        s.block(STONE, [0., 0., 31.6, 31.6], 0.5, 0.7);
        for x in bays(32., 6) {
            for z in bays(32., 6) {
                s.block(LIME, [x, z, 1.3, 1.3], 0.6, 1.1);
                if ((x + 2. * z).abs() as usize).is_multiple_of(3) {
                    s.post(
                        WORN,
                        Vec2::new(x, z),
                        &[(0.42, 1.), (0.4, 2.8), (0., 2.8)],
                        8,
                    );
                }
            }
        }
    }
    if phase != "first" {
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                let p = 18.4 * Vec2::new(x, z);
                let top = if whole { 9.4 } else { 3.4 };
                s.block(
                    if whole { LIME } else { WORN },
                    [p.x, p.y, 6.6, 6.6],
                    0.,
                    2.4,
                );
                s.post(
                    if whole { LIME } else { WORN },
                    p,
                    &[(3.4, 2.3), (3.2, top), (0., top)],
                    8,
                );
                if whole {
                    s.post(SHAKES, p, &[(3.7, top - 0.1), (0., top + 4.)], 8);
                }
            }
        }
    }
    let m = Vec2::new(-5.8, door - 5.4);
    if phase == "fallen" {
        s.block(WORN, [m.x, m.y, 5., 5.], 0., 1.8);
        s.strewn(WORN, [m.x - 3., m.y - 5., 20., 14.], 0.6, 34, 1.3);
        return;
    }
    minaret(s, m);
    if phase == "now" {
        for (i, p) in [(-26., -28.), (26., 26.), (-26., 24.)].iter().enumerate() {
            tree(s, Vec2::from(*p), 7., i);
        }
    }
}

/// Twenty-four metres: a square foot, eight sides, a round shaft with a balcony, and a lid.
fn minaret(s: &mut Site, p: Vec2) {
    s.block(LIME, [p.x, p.y, 5., 5.], 0., 5.6);
    s.post(LIME, p, &[(3.4, 5.5), (2.2, 7.4)], 8);
    let n = s.steps(16, 10, 8);
    s.post(
        LIME,
        p,
        &[(2.1, 7.3), (1.7, 16.4), (2.3, 17.), (2.3, 17.3), (0., 17.3)],
        n,
    );
    s.with_finish(Finish::Matte, |s| {
        s.post(IRON, p, &[(2.3, 17.2), (2.3, 18.2), (2.2, 18.2)], n);
    });
    s.post(LIME, p, &[(1.2, 17.2), (1.1, 20.6)], n);
    s.post(SHAKES, p, &[(1.5, 20.4), (0., 23.)], n);
    s.post(GOLD, p, &[(0.12, 22.8), (0.12, 24.)], 6);
    s.light(
        DARK,
        Vec3::new(p.x, LOW, p.y - 2.52),
        Vec2::NEG_Y,
        [1.1, 2.4],
        true,
    );
}
