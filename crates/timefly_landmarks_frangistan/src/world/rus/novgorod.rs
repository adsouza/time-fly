//! Saint Sophia of Novgorod: a high plain church of rough stone, five domes close together and a sixth on the
//! stairs. `+x` is where its three apses look, south-east.
use super::*;

const ROUGH: Colour = [198, 164, 140];

pub(super) fn sophia(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let wall = if phase == "brick" { ROUGH } else { WHITE };
    let roof = LEAD;
    let two = [wall, roof];
    s.block(
        if phase == "now" { FLAGS } else { EARTH },
        [0., 0., 48., 54.],
        0.,
        0.62,
    );
    // The galleries round it, two floors high, then the tall middle.
    s.block(wall, [-1., 0., 29., 39.], 0., 13.);
    s.taper(roof, [-1., 0., 29.8, 39.8], 12.9, 14.6, [22., 26.]);
    s.block(wall, [1.5, 0., 21., 22.], 12.8, 19.);
    for v in SIDES {
        let (half, n) = if v.x != 0. { (10.5, 3) } else { (11., 3) };
        let c = Vec2::new(1.5, 0.);
        let side = (if v.x != 0. { 11. } else { 10.5 }) * v.perp();
        scallops(
            s,
            two,
            [c + half * v - side, c + half * v + side],
            v,
            19.,
            n,
            half,
        );
    }
    for (a, b, v) in [
        (Vec2::new(-15.5, 19.5), Vec2::new(13.5, 19.5), Vec2::Y),
        (Vec2::new(13.5, -19.5), Vec2::new(-15.5, -19.5), Vec2::NEG_Y),
        (Vec2::new(-15.5, -19.5), Vec2::new(-15.5, 19.5), Vec2::NEG_X),
    ] {
        strips(s, wall, [a, b], v, [0., 12.8], 5);
        for i in 0..5 {
            let p = a.lerp(b, (i as f32 + 0.5) / 5.);
            s.light(DARK, point(p, 3.), v, [0.9, 2.6], false);
        }
    }
    apses(
        s,
        two,
        13.,
        &[(-7.6, 3., 11.6), (0., 4.2, 15.), (7.6, 3., 11.6)],
    );
    s.block(roof, [12., 0., 3., 20.], 12.8, 13.2);
    // The domes, and the one over the stairs.
    let gold = if phase == "now" { GOLD } else { LEAD };
    let mid = Vec2::new(1.5, 0.);
    let top = drum(s, [wall, gold], mid, 3.7, [19., 29.4], Cap::Helmet);
    for (x, z) in [(-5., -6.4), (-5., 6.4), (8., -6.4), (8., 6.4)] {
        drum(s, two, Vec2::new(x, z), 2.4, [18.6, 25.6], Cap::Helmet);
    }
    let stair = Vec2::new(-12., 15.6);
    s.block(wall, [stair.x, stair.y, 7.4, 7.4], 12., 19.4);
    drum(s, two, stair, 2.5, [19.3, 24.], Cap::Helmet);
    if phase != "brick" {
        // The stone pigeon that sits on the highest cross.
        s.block(LEAD, [mid.x, mid.y, 0.3, 0.7], top + 2.3, top + 2.65);
    }
    // The bronze door in the west.
    s.block(wall, [-16.4, 0., 2., 7.], 0., 8.4);
    s.light(
        if phase == "brick" { OAK } else { IRON },
        Vec3::new(-17.42, LOW, 0.),
        Vec2::NEG_X,
        [2.6, 5.],
        false,
    );
}
