//! Naumburg Cathedral, a church with an altar at each end and four towers. In the western choir stand
//! twelve people carved about 1250, Uta among them with her collar turned up. `+x` is the east.
use super::france::church::{Church, Look};
use super::*;

const STONE: Colour = [214, 198, 166];
const CLAY: Colour = [146, 92, 74];
/// The church's axis: the cloister is on its south side.
const AXIS: f32 = -12.;
const CHURCH: Church = Church {
    look: Look {
        stone: STONE,
        inside: [226, 214, 188],
        roof: CLAY,
        pane: PANE,
        glass: [[120, 148, 176], [196, 150, 92]],
        pointed: true,
        pictures: true,
    },
    west: -25.,
    bay: 6.8,
    bays: 6,
    cross: 10.,
    arm: 19.,
    wing: 0.,
    choir: 1,
    nave: 5.6,
    side: 12.6,
    chevet: 5.6,
    arcade: 8.6,
    aisle: 8.8,
    sill: 12.4,
    wall: 18.6,
    vault: 18.,
    ridge: 29.,
    facets: 0,
    chapel: 0.,
    flying: 0,
    gallery: false,
    outer: None,
};

pub(super) fn cathedral(s: &mut Site) {
    let phase = s.phase;
    s.with_finish(Finish::Stone, |s| {
        s.placed(Vec2::new(0., AXIS), 0., |s| {
            CHURCH.build(s);
            west_choir(s);
            east_choir(s, phase == Some("west"));
            for side in [-1., 1.] {
                west_tower(s, side, phase == Some("now"));
                east_tower(s, side, matches!(phase, Some("caps" | "now")));
            }
        });
        cloister(s);
    });
}

/// Tall windows between stepped piers, round the end of a choir.
fn round_end(s: &mut Site, p: Vec2, face: f32, [half, wall, tip]: [f32; 3]) {
    s.post(STONE, p, &[(half, 0.), (half, wall)], 8);
    s.steep(CLAY, p, [half + 0.6, wall, tip], 8);
    for k in [-1.5_f32, -0.5, 0.5, 1.5] {
        let v = Vec2::from_angle(0.25 * PI * k) * Vec2::new(face, 1.);
        let at = point(p + v * half * 0.924, 5.4);
        s.light(STONE, at - Vec3::Y * 0.3, v, [2.7, wall - 6.4], true);
        s.light(PANE, at + point(v * 0.05, 0.), v, [2.1, wall - 7.2], true);
    }
    for k in [-1_f32, 0., 1.] {
        let v = Vec2::from_angle(0.25 * PI * k) * Vec2::new(face, 1.);
        let q = p + v * (half + 0.7);
        s.placed(q, v.to_angle(), |s| {
            s.block(STONE, [0., 0., 2.2, 1.1], 0., wall - 3.);
            s.steep(STONE, Vec2::ZERO, [0.8, wall - 3., wall + 3.], 4);
        });
    }
}

fn west_choir(s: &mut Site) {
    let long = 11.;
    let x = CHURCH.west - 0.5 * long;
    s.block(STONE, [x, 0., long, 12.4], 0., 18.6);
    s.ridged(CLAY, [x, 0., long + 0.4, 13.4], 18.6, 9.6);
    round_end(s, Vec2::new(CHURCH.west - long, 0.), -1., [6.2, 18.6, 28.]);
}

fn east_choir(s: &mut Site, first: bool) {
    let e = CHURCH.stops()[2];
    if first {
        let n = s.steps(18, 12, 8);
        let p = Vec2::new(e, 0.);
        s.post(STONE, p, &[(5.2, 0.), (5.2, 12.)], n);
        s.post(CLAY, p, &[(5.7, 12.), (0., 16.4)], n);
        for a in [-0.8_f32, 0., 0.8] {
            let v = Vec2::from_angle(a);
            s.light(PANE, point(p + v * 5.2, 6.), v, [1.1, 3.], false);
        }
    } else {
        s.block(STONE, [e + 2., 0., 4., 12.6], 0., 18.6);
        round_end(s, Vec2::new(e + 4., 0.), 1., [6.3, 18.6, 28.]);
    }
}

fn west_tower(s: &mut Site, side: f32, done: bool) {
    let p = Vec2::new(CHURCH.west - 5., side * 12.);
    let half = 4.7;
    let w = 2. * half;
    // The northern one had grown by the fifteenth century; the southern had to wait until 1894.
    let top = match (done, side < 0.) {
        (true, _) => 46.,
        (_, true) => 38.,
        _ => 20.,
    };
    s.block(STONE, [p.x, p.y, w, w], 0., 20.);
    if top > 20. {
        s.post(STONE, p, &[(half * 1.04, 20.), (half * 1.04, top)], 8);
        for (i, y) in [21.6, 29.6, 37.6].into_iter().enumerate() {
            if y + 7. > top + 0.1 {
                break;
            }
            for k in 0..8 {
                let v = Vec2::from_angle(PI * (k as f32 + 0.5) / 4.);
                s.light(DARK, point(p + v * half * 0.96, y), v, [1.7, 5.6], i > 0);
            }
            s.post([226, 212, 180], p, &[(5.2, y - 1.), (5.2, y - 0.6)], 8);
        }
        // Little open turrets climb the corners.
        for k in 0..4 {
            let v = Vec2::from_angle(PI * (k as f32 + 0.5) / 2.);
            let q = p + v * 5.4;
            s.post(STONE, q, &[(1., 20.), (1., top - 3.)], 6);
            s.steep(STONE, q, [1.2, top - 3., top + 3.], 6);
        }
    }
    if done {
        for k in 0..4 {
            let v = radial(k, 4);
            s.light(STONE, point(p + v * half * 0.97, top), v, [3.4, 4.4], true);
        }
        s.steep(SLATE, p, [half + 0.4, top, top + 17.], 8);
        cross(s, p, top + 17., 1.4);
    } else {
        s.steep(
            CLAY,
            p,
            [half + 0.8, top, top + 7.],
            if top > 20. { 8 } else { 4 },
        );
    }
}

fn east_tower(s: &mut Site, side: f32, caps: bool) {
    let p = Vec2::new(CHURCH.stops()[1] + 2.4, side * 11.);
    let r = 4.2;
    s.block(STONE, [p.x, p.y, 8.4, 8.4], 0., 17.);
    let top = if caps { 37. } else { 30. };
    s.post(STONE, p, &[(r, 17.), (r, top)], 8);
    for y in [19., 25., 31.] {
        if y + 5. > top + 0.1 {
            break;
        }
        for k in 0..8 {
            let v = Vec2::from_angle(PI * (k as f32 + 0.5) / 4.);
            s.light(DARK, point(p + v * r * 0.93, y), v, [1.4, 3.4], false);
        }
        s.post(
            [226, 212, 180],
            p,
            &[(r + 0.3, y - 0.9), (r + 0.3, y - 0.5)],
            8,
        );
    }
    if caps {
        // Copper caps with lanterns, of 1713 and 1725.
        let cap = [
            (r + 0.5, top),
            (r + 0.1, top + 3.4),
            (2.6, top + 6.),
            (1.5, top + 7.),
        ];
        s.post(COPPER, p, &cap, 8);
        for k in 0..8 {
            let v = radial(k, 8) * 1.3;
            s.post(COPPER, p + v, &[(0.2, top + 7.), (0.2, top + 10.)], 4);
        }
        s.post(
            COPPER,
            p,
            &[
                (1.8, top + 10.),
                (1.2, top + 11.8),
                (0.3, top + 13.),
                (0.1, top + 17.),
            ],
            8,
        );
    } else {
        s.steep(CLAY, p, [r + 0.5, top, top + 8.], 8);
    }
}

/// The cloister on the south, and the small church of Saint Mary at its corner.
fn cloister(s: &mut Site) {
    let (x, z) = (-19., 24.);
    s.block(LAWN, [x, z, 24., 22.], 0., LOW);
    for (at, yaw, long) in [
        (Vec2::new(x, z - 14.), 0., 36.),
        (Vec2::new(x, z + 14.), 0., 36.),
        (Vec2::new(x - 15., z), 0.5 * PI, 24.),
        (Vec2::new(x + 15., z), 0.5 * PI, 24.),
    ] {
        s.placed(at, yaw, |s| {
            s.block(STONE, [0., 0., long, 6.], 0., 5.6);
            s.ridged(CLAY, [0., 0., long, 7.], 5.6, 3.6);
            for side in [-1., 1.] {
                for u in bays(long - 4., (long / 4.) as usize) {
                    let at = Vec3::new(u, LOW, side * 3.);
                    s.light(DARK, at, Vec2::new(0., side), [2.6, 3.8], true);
                }
            }
        });
    }
    s.placed(Vec2::new(5., 41.), 0.1, |s| {
        house(
            s,
            Walls {
                wall: PLASTER,
                trim: STONE,
                roof: CLAY,
                pane: PANE,
            },
            [0., 0., 30., 9.],
            [9., 17.],
        );
    });
    tree(s, Vec2::new(x, z), 12., 1);
}
