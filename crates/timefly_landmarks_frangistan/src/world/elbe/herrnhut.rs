//! The church hall at Herrnhut, white inside and out, with no pulpit and no pictures. From this village the
//! Moravians went to Greenland, the Caribbean and Labrador. `+x` runs along the hall.
use super::*;

const ROOF: Colour = [138, 92, 74];
const TRIM: Colour = [214, 204, 182];
/// The hall: its plan and the top of its walls.
const HALL: [f32; 4] = [0., -8., 35., 18.];
const WALL: f32 = 11.;

pub(super) fn hall(s: &mut Site) {
    let ruin = s.phase == Some("ruined");
    s.block(COBBLES, [0., 9., 13., 15.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        body(s, ruin);
        for side in [-1., 1.] {
            wing(s, side, ruin);
        }
        if !ruin {
            turret(s);
        }
    });
    if ruin {
        s.strewn(
            [186, 172, 150],
            [0., 9., 14., 14.],
            0.,
            s.steps(24, 14, 8),
            1.1,
        );
    } else {
        for i in 0..4 {
            let p = Vec2::new(-15. + 10. * i as f32, -20.6);
            tree(s, p, 8. + (i % 2) as f32, i);
        }
    }
}

fn body(s: &mut Site, ruin: bool) {
    let [x, z, l, w] = HALL;
    let top = if ruin { 9.4 } else { WALL };
    let wall = if ruin { [206, 190, 166] } else { WHITE };
    s.block(wall, HALL, 0., top);
    s.block(TRIM, [x, z, l + 0.3, w + 0.3], 0., 1.);
    if ruin {
        burnt(s, wall, HALL, top);
    } else {
        s.block(TRIM, [x, z, l + 0.8, w + 0.8], WALL - 0.4, WALL + 0.1);
        // The roof has a steep skirt with a low hip over it.
        s.taper(
            ROOF,
            [x, z, l + 1., w + 1.],
            WALL,
            WALL + 5.4,
            [l - 4., w - 4.],
        );
        s.taper(
            ROOF,
            [x, z, l - 4., w - 4.],
            WALL + 5.4,
            WALL + 9.,
            [l - 16., 0.1],
        );
    }
    for side in [-1., 1.] {
        for u in bays(l - 2., 7) {
            let at = Vec3::new(x + u, 2.2, z + side * 0.5 * w);
            let out = Vec2::new(0., side);
            if side > 0. && u.abs() > 8. {
                continue;
            }
            let high = if ruin { 5.4 } else { 7.2 };
            s.light(TRIM, at - Vec3::Y * 0.2, out, [2.6, high + 0.6], false);
            let c = if ruin { DARK } else { PANE };
            s.light(c, at + point(out * 0.05, 0.), out, [2., high], false);
            if s.near() && !ruin {
                let bar = at + point(out * 0.1, 0.);
                s.square_pane(WHITE, bar, out, [0.12, high - 0.4]);
                for y in [1.8, 3.6, 5.4] {
                    s.square_pane(WHITE, bar + Vec3::Y * y, out, [1.9, 0.12]);
                }
            }
        }
        for y in [2.2, 6.6] {
            for v in [-5., 0., 5.] {
                let at = Vec3::new(x + side * 0.5 * l, y, z + v);
                let c = if ruin { DARK } else { PANE };
                s.square_pane(c, at, Vec2::new(side, 0.), [1.4, 2.4]);
            }
        }
    }
    // A door for the sisters and a door for the brothers.
    if !ruin {
        for x in [-14.2, 14.2] {
            s.block(TRIM, [x, z - 0.5 * w - 0.2, 2.2, 0.5], 0., 3.4);
            s.square_pane(
                OAK,
                Vec3::new(x, LOW, z - 0.5 * w - 0.46),
                Vec2::NEG_Y,
                [1.5, 2.5],
            );
        }
    }
}

fn wing(s: &mut Site, side: f32, ruin: bool) {
    let plan = [side * 12.6, 9., 9.6, 17.];
    let [x, z, l, w] = plan;
    let top = if ruin { 6. } else { 7. };
    s.block(if ruin { [206, 190, 166] } else { WHITE }, plan, 0., top);
    s.placed(Vec2::new(x, z), 0.5 * PI, |s| {
        let plan = [0., 0., w, l];
        windows(s, plan, &[[1.4, 1.6], [4.4, 1.5]], 5, 1.1);
        if ruin {
            burnt(s, [206, 190, 166], plan, top);
        } else {
            s.taper(
                ROOF,
                [0., 0., w + 0.8, l + 0.8],
                top,
                top + 5.6,
                [w - 7., 0.1],
            );
        }
    });
}

/// A small tower of wood on the middle of the roof, with a clock and one bell.
fn turret(s: &mut Site) {
    let p = Vec2::new(HALL[0], HALL[1]);
    let y = WALL + 7.4;
    s.block(WHITE, [p.x, p.y, 4.4, 4.4], y, y + 4.6);
    for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        s.medal(DARK, point(p + v * 2.24, y + 3.), v, 1.);
        s.medal(WHITE, point(p + v * 2.28, y + 3.), v, 0.8);
    }
    s.post(ROOF, p, &[(3.2, y + 4.6), (2., y + 5.8)], 8);
    for i in 0..8 {
        s.post(
            WHITE,
            p + radial(i, 8) * 1.6,
            &[(0.2, y + 5.8), (0.2, y + 8.4)],
            4,
        );
    }
    s.post(
        [176, 142, 76],
        p,
        &[(0.7, y + 6.4), (0.4, y + 7.4), (0., y + 7.8)],
        8,
    );
    s.post(
        COPPER,
        p,
        &[
            (2.3, y + 8.4),
            (1.7, y + 9.8),
            (0.5, y + 11.),
            (0.1, y + 13.6),
        ],
        8,
    );
    s.post(
        GOLD,
        p,
        &[(0., y + 13.), (0.4, y + 13.6), (0., y + 14.2)],
        6,
    );
}
