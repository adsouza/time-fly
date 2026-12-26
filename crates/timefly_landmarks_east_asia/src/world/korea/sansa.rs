//! Beopjusa in the Songni mountains: the Hall of Eight Pictures, the only old wooden pagoda Korea
//! has left, and the Buddha next door that keeps changing colour. `+z` is the way in.
use super::*;

const BRONZE: Colour = [92, 116, 104];
const CEMENT: Colour = [176, 174, 166];
const GOLD: Colour = [214, 172, 76];

pub(super) fn palsangjeon(s: &mut Site) {
    s.block(SAND, [0., 0., 150., 84.], 0., LOW);
    s.block(TURFED, [-58., 0., 30., 84.], 0., LOW + 0.1);
    s.block(TURFED, [66., 0., 18., 84.], 0., LOW + 0.1);
    // It was built askew to everything round it.
    s.placed(Vec2::new(24., 0.), 0.37, |s| pagoda(s, Vec2::ZERO));
    match s.phase {
        Some("cement") => buddha(s, CEMENT),
        Some("bronze") => buddha(s, BRONZE),
        Some("gold") => buddha(s, GOLD),
        _ => {}
    }
    for (x, z) in [(46., -24.), (2., -28.)] {
        s.block(GRANITE, [x, z, 16., 11.], 0., LOW + 0.8);
        s.hall(PAINTED, [x, z, 12., 7.4], LOW + 0.8, 3, [3.6, 3.6]);
    }
    for i in 0..s.steps(70, 45, 20) {
        let p = (Vec2::new(spread(i * 17 + 5), spread(i * 29 + 11)) - 0.5) * Vec2::new(144., 78.);
        if p.x > 58. || p.x < -46. || p.y < -36. {
            s.tree(p, LOW - 0.1, 7. + 4. * spread(i));
        }
    }
}

/// Five roofs, each a good deal smaller than the one below, round one mast.
fn pagoda(s: &mut Site, p: Vec2) {
    s.block(GRANITE, [p.x, p.y, 15.4, 15.4], 0., LOW + 1.5);
    for side in 0..4 {
        let way = radial(side, 4);
        let (foot, head) = (p + way * 10.4, p + way * 7.6);
        s.climb(GRANITE, point(foot, LOW), point(head, LOW + 1.5), 2.6, 0.);
    }
    let mut y = LOW + 1.5;
    let storeys = [(10.8, 3.4), (8.9, 1.9), (7., 1.7), (4.8, 1.6), (2.6, 1.5)];
    for (i, (w, tall)) in storeys.into_iter().enumerate() {
        s.block(
            PAINTED.wall,
            [p.x, p.y, w - 0.3, w - 0.3],
            y - 0.5,
            y + tall,
        );
        for side in 0..4 {
            let way = radial(side, 4);
            let bays = 5 - i;
            for k in 0..=bays {
                let u = w * (k as f32 / bays as f32 - 0.5);
                let q = p + way * 0.5 * w + way.perp() * u;
                s.block(PAINTED.post, [q.x, q.y, 0.36, 0.36], y - 0.4, y + tall);
            }
            if i == 0 {
                let door = [[-0.9, 0.], [0.9, 0.], [0.9, 2.5], [-0.9, 2.5]].map(Vec2::from);
                s.relief(
                    SHADE,
                    point(p + way * (0.5 * w - 0.12), y),
                    way,
                    &door,
                    0.08,
                );
            }
        }
        s.block(
            PAINTED.post,
            [p.x, p.y, w + 0.8, w + 0.8],
            y + tall - 0.1,
            y + tall + 0.5,
        );
        let half = Vec2::splat(0.5 * w + 2.1);
        let rise = if i == 4 { 2.6 } else { 2. };
        s.swept_roof(TILE, p, half, 0.2, [y + tall + 0.5, rise]);
        y += tall + 1.9;
    }
    let line = [
        (0.8, y + 0.2),
        (0.4, y + 1.),
        (0.8, y + 1.6),
        (0.3, y + 2.),
        (0.6, y + 2.6),
        (0., y + 4.),
    ];
    s.post([112, 106, 92], p, &line, s.steps(9, 7, 5));
}

/// The standing Buddha of the age to come, 33 m with its base.
fn buddha(s: &mut Site, c: Colour) {
    let p = Vec2::new(-26., 0.);
    s.block(GRANITE, [p.x, p.y, 26., 26.], 0., LOW + 2.);
    // The cement one was four metres lower.
    let lo = LOW + if c == CEMENT { 3.6 } else { 7.6 };
    s.post(GRANITE, p, &[(10., LOW + 1.9), (9.4, lo)], 8);
    s.climb(
        GRANITE,
        Vec3::new(p.x, LOW, 17.),
        Vec3::new(p.x, LOW + 2., 12.8),
        7.,
        0.,
    );
    let n = s.steps(20, 14, 9);
    s.post(c, p, &[(5., lo), (5.4, lo + 0.7), (4.4, lo + 1.5)], n);
    // A robe down to the feet, shoulders, neck and head.
    let robe = [
        (3.6, lo + 1.4),
        (3.3, lo + 6.),
        (3., lo + 11.),
        (3.5, lo + 16.),
        (3.3, lo + 18.4),
        (1.3, lo + 19.4),
        (1.2, lo + 20.),
        (1.9, lo + 21.2),
        (1.9, lo + 22.8),
        (1.4, lo + 24.),
        (0.8, lo + 24.6),
        (0., lo + 25.4),
    ];
    s.post(c, p, &robe, n);
    // One hand up: don't be afraid. The other down.
    let right = Vec3::new(p.x - 3.4, lo + 17., p.y + 0.4);
    let elbow = Vec3::new(p.x - 4., lo + 12.6, p.y + 1.4);
    s.beam(c, right, elbow, 0.95);
    s.beam(c, elbow, Vec3::new(p.x - 3.4, lo + 16., p.y + 4.4), 0.7);
    let left = Vec3::new(p.x + 3.4, lo + 17., p.y + 0.4);
    let elbow = Vec3::new(p.x + 4., lo + 12., p.y + 0.8);
    s.beam(c, left, elbow, 0.95);
    s.beam(c, elbow, Vec3::new(p.x + 3.6, lo + 8.6, p.y + 2.8), 0.7);
}
