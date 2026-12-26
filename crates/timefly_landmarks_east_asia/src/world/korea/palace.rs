//! Changdeokgung's throne hall, Injeongjeon: two roofs over one high room, a court with a stone to
//! show each lord where to stand, and galleries round it. `+z` is the way in, from the south.
use super::*;

/// The hall's place in the model.
const AT: [f32; 4] = [0., -28., 24., 17.];

pub(super) fn throne_hall(s: &mut Site) {
    s.block(SAND, [0., 0., 88., 118.], 0., LOW);
    let burnt = s.phase == Some("burnt");
    // Two terraces of granite, with stairs in the middle and at the ends.
    s.block(GRANITE, [0., -28., 44., 37.], 0., LOW + 1.1);
    s.block(GRANITE, [0., -28., 35., 28.], 0., LOW + 2.2);
    for (x, w) in [(0., 6.), (-14., 2.6), (14., 2.6)] {
        s.climb(
            GRANITE,
            Vec3::new(x, LOW, -6.4),
            Vec3::new(x, LOW + 1.1, -9.5),
            w,
            0.,
        );
        s.climb(
            GRANITE,
            Vec3::new(x, LOW + 1.1, -11.4),
            Vec3::new(x, LOW + 2.2, -14.),
            w,
            0.,
        );
    }
    // The king's way, a step higher than everybody else's.
    s.block(GRANITE, [0., 21., 7., 55.], 0., LOW + 0.14);
    s.block(GRANITE, [0., 21., 2.6, 55.], 0., LOW + 0.26);
    for i in 0..12 {
        for side in [-1., 1.] {
            let z = -2. + 3.4 * i as f32;
            s.block(GRANITE, [side * 6., z, 0.5, 0.3], 0., LOW + 1.1);
        }
    }
    let lo = LOW + 2.2;
    if burnt {
        s.charred(AT, lo);
        for (x, z, l, w) in [(-38., 0., 7., 96.), (38., 0., 7., 96.), (0., 53., 70., 8.)] {
            s.block([96, 88, 78], [x, z, l, w], 0., LOW + 0.15);
            s.block(GRANITE, [x, z, 0.8 * l, 0.02 * w + 0.6], 0., LOW + 1.4);
        }
        return;
    }
    s.block(GRANITE, [0., -28., 26., 19.], lo - 0.2, lo + 0.4);
    double_hall(s, lo + 0.4);
    for side in [-1., 1.] {
        s.placed(Vec2::new(side * 38., 0.), side * 0.5 * PI, |s| {
            s.gallery(PAINTED, [0., 0., 98., 7.6], LOW + 0.2, 4.);
        });
        s.placed(Vec2::new(side * 24., 52.), PI, |s| {
            s.gallery(PAINTED, [0., 0., 26., 7.], LOW + 0.2, 4.);
        });
    }
    s.block(GRANITE, [0., 52., 20., 12.], 0., LOW + 0.9);
    s.hall(PAINTED, [0., 52., 15., 7.6], LOW + 0.9, 3, [4.8, 4.6]);
    s.tiled_wall([Vec2::new(-38., -50.), Vec2::new(38., -50.)], 3.4);
}

/// The hall itself. From outside it has two storeys; inside, the throne has all of the height.
fn double_hall(s: &mut Site, lo: f32) {
    let [x, z, l, w] = AT;
    let tall = 5.2;
    s.hall(PAINTED, AT, lo, 5, [tall, 3.4]);
    let y = lo + 8.2;
    let (l, w) = (0.76 * l, 0.68 * w);
    s.block(PAINTED.wall, [x, z, l, w], y - 0.8, y + 2.6);
    if s.near() {
        for i in 0..=8 {
            for v in [-1., 1.] {
                let u = l * (i as f32 / 8. - 0.5);
                s.block(
                    PAINTED.post,
                    [x + u, z + v * 0.5 * w, 0.4, 0.3],
                    y - 0.6,
                    y + 2.6,
                );
            }
        }
    }
    s.block(PAINTED.post, [x, z, l + 1.2, w + 1.2], y + 2.4, y + 3.3);
    let half = 0.5 * Vec2::new(l, w) + 3.;
    let ridge = half.x - 0.8 * half.y;
    let p = Vec2::new(x, z);
    s.swept_roof(TILE, p, half, ridge, [y + 3.3, 4.4]);
    // A ridge plastered white, with the plum flowers of the last kings.
    s.ridge(LIME, p, ridge, y + 7.7, 0.8);
}
