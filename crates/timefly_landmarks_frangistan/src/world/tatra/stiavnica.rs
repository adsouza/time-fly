//! The New Castle at Banská Štiavnica, 1564 to 1571: a white watch tower with six floors. Trumpeters stood
//! at the top, looked out for the Ottoman army and blew the quarter hours. `+x` is south-east.
use super::*;

const LIME: Colour = [238, 232, 216];
const EDGE: Colour = [196, 184, 160];
const HALF: f32 = 6.1;
const EAVES: f32 = 21.;

pub(super) fn tower(s: &mut Site) {
    let all = s.phase == Some("now");
    s.block(GRASS, [0., 0., 38., 38.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        s.block(LIME, [0., 0., 2. * HALF, 2. * HALF], 0., EAVES);
        s.block(
            EDGE,
            [0., 0., 2. * HALF + 0.5, 2. * HALF + 0.5],
            EAVES - 0.5,
            EAVES,
        );
        // Two of the round corners are as old as the tower. The other two came in the 17th century.
        for (x, z, old) in [
            (-1., -1., false),
            (1., -1., true),
            (1., 1., false),
            (-1., 1., true),
        ] {
            if old || all {
                corner(s, Vec2::new(x, z) * (HALF + 0.3));
            }
        }
        for v in SIDES {
            for (i, y) in [4., 7.4, 10.8, 14.2].into_iter().enumerate() {
                let u = if i % 2 == 0 { 0. } else { 1.4 };
                let at = v * (HALF + 0.05) + v.perp() * u;
                s.square_pane(EDGE, point(at, y - 0.15), v, [1.1, 1.5]);
                s.square_pane(PANE, point(at + v * 0.05, y), v, [0.7, 1.2]);
            }
            for u in [-2., 0., 2.] {
                let at = v * (HALF + 0.05) + v.perp() * u;
                s.square_pane(PANE, point(at, 18.), v, [1., 1.6]);
            }
        }
        s.light(
            EDGE,
            Vec3::new(HALF + 0.05, LOW, 0.),
            Vec2::X,
            [2.6, 3.6],
            false,
        );
        s.light(
            OAK,
            Vec3::new(HALF + 0.12, LOW, 0.),
            Vec2::X,
            [1.8, 3.],
            false,
        );
    });
    let w = 2. * HALF + 1.4;
    s.taper(SHINGLE, [0., 0., w, w], EAVES, EAVES + 6.4, [3.4, 3.4]);
    s.block(OAK, [0., 0., 2.6, 2.6], EAVES + 6.2, EAVES + 8.6);
    for v in SIDES {
        s.light(DARK, point(v * 1.34, EAVES + 6.8), v, [1.3, 1.5], false);
    }
    s.steep(SHINGLE, Vec2::ZERO, [2.4, EAVES + 8.6, EAVES + 13.4], 8);
    s.post(
        GOLD,
        Vec2::ZERO,
        &[(0.1, EAVES + 13.), (0.35, EAVES + 13.5), (0.1, EAVES + 14.)],
        6,
    );
    if s.near() {
        // The man with the trumpet leans out of the top.
        let at = Vec3::new(1.5, EAVES + 7.6, 0.4);
        s.beam(GOLD, at, at + Vec3::new(1.1, 0.25, 0.), 0.07);
        s.beam(
            GOLD,
            at + Vec3::new(1.1, 0.25, 0.),
            at + Vec3::new(1.3, 0.3, 0.),
            0.2,
        );
    }
    for (i, (x, z)) in [(-15., -14.), (15., -14.), (-15., 14.)]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::new(x, z), 9. + i as f32, i % 2);
    }
}

fn corner(s: &mut Site, p: Vec2) {
    s.post(LIME, p, &[(3.3, 0.), (3., 3.), (3., EAVES - 3.)], 14);
    s.post(EDGE, p, &[(3.25, EAVES - 3.4), (3.25, EAVES - 2.9)], 14);
    s.steep(SHINGLE, p, [3.5, EAVES - 2.9, EAVES + 4.], 14);
    let v = p.normalize();
    for (i, y) in [3.6, 8., 12.4, 15.6].into_iter().enumerate() {
        let out = Vec2::from_angle(v.to_angle() + if i % 2 == 0 { 0.5 } else { -0.5 });
        s.square_pane(DARK, point(p + out * 3.02, y), out, [0.8, 0.9]);
    }
}
