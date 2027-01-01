//! St Michael's at Dębno, a church of larch and fir from the second half of the 15th century, joined without
//! nails. The tower got its overhanging top in 1601. `+x` is east.
use super::*;

pub(super) fn church(s: &mut Site) {
    let old = s.phase == Some("first");
    s.block(GRASS, [0., 0., 44., 32.], 0., LOW);
    s.with_finish(Finish::Planking, |s| {
        // The nave and the narrower choir share one steep roof.
        log_room(s, LOGS, [-0.5, 0., 8.4, 8.4], 5.6);
        log_room(s, LOGS, [6.8, 0., 6.4, 6.2], 5.6);
        s.taper(SHINGLE, [3., 0., 15.8, 9.4], 5.4, 12.4, [13.4, 0.2]);
        // Low roofs lean on the walls all round, over a walk for people who came too early.
        for z in [-1., 1.] {
            lean(s, [-0.6, z * 5.2, 9.4, 2.4], z);
        }
        lean(s, [7., 4.2, 6., 2.2], 1.);
        log_room(s, LOGS, [6.6, -4.6, 5., 3.2], 3.);
        s.taper(SHINGLE, [6.6, -4.4, 5.8, 4.2], 3., 5.2, [5.8, 0.2]);
        tower(s, old);
        let p = Vec2::new(4., 0.);
        s.post(
            SHINGLE,
            p,
            &[(0.7, 11.8), (0.6, 14.), (0.9, 14.2), (0.1, 16.8)],
            8,
        );
        cross(s, p, 16.8, 1.2);
    });
    for (x, y) in [(-1.6, 3.2), (1.6, 3.2), (6.8, 3.2)] {
        let z = if x > 5. { 3.16 } else { 4.26 };
        s.light(PANE, Vec3::new(x, y, z), Vec2::Y, [0.8, 1.5], false);
    }
    s.light(
        OAK,
        Vec3::new(-14.2, LOW, 0.),
        Vec2::NEG_X,
        [1.6, 2.5],
        true,
    );
    let [x, z] = [19., 13.5];
    fence(
        s,
        &[[-x, 2.], [-x, z], [x, z], [x, -z], [-x, -z], [-x, -2.]].map(Vec2::from),
    );
    for (i, (x, z)) in [(-14., -10.), (13., 10.), (15., -9.), (-13., 11.)]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::new(x, z), 13. + i as f32, i % 2);
    }
}

fn lean(s: &mut Site, [x, z, l, w]: [f32; 4], side: f32) {
    let inner = z - side * 0.5 * w;
    let outer = z + side * 0.5 * w;
    let quad = [
        Vec3::new(x - 0.5 * l, 4., inner),
        Vec3::new(x + 0.5 * l, 4., inner),
        Vec3::new(x + 0.5 * l, 2.5, outer),
        Vec3::new(x - 0.5 * l, 2.5, outer),
    ];
    face(s.m.part(SHINGLE), &quad, Vec3::new(0., 1., 0.4 * side));
    face(s.m.part(SHINGLE), &quad, Vec3::new(0., -1., -0.4 * side));
    for u in bays(l, 5) {
        s.block(OAK, [x + u, outer - 0.15 * side, 0.2, 0.2], 0., 2.6);
    }
}

/// The walls lean in, and the room for the bells hangs out over them.
fn tower(s: &mut Site, old: bool) {
    let x = -8.4;
    s.block(LOGS, [x, 0., 9.6, 9.], 0., 2.6);
    s.taper(SHINGLE, [x, 0., 10.6, 10.], 2.6, 4., [6.4, 6.4]);
    s.taper(SHINGLE, [x, 0., 6.6, 6.6], 3.6, 12.6, [5., 5.]);
    if old {
        s.taper(SHINGLE, [x, 0., 6., 6.], 12.6, 18.5, [0.2, 0.2]);
        cross(s, Vec2::new(x, 0.), 18.4, 1.2);
        return;
    }
    s.block(LOGS, [x, 0., 6.4, 6.4], 12.4, 15.4);
    for v in SIDES {
        for u in [-1.6, 0., 1.6] {
            let at = Vec2::new(x, 0.) + v * 3.24 + v.perp() * u;
            s.light(DARK, point(at, 13.2), v, [0.8, 1.4], false);
        }
    }
    s.taper(SHINGLE, [x, 0., 7.4, 7.4], 15.4, 17., [4.6, 4.6]);
    s.steep(SHINGLE, Vec2::new(x, 0.), [2.8, 16.8, 25.], 8);
    cross(s, Vec2::new(x, 0.), 24.8, 1.4);
}
