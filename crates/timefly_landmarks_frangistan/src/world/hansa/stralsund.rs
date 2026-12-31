//! The old market of Stralsund: the town hall, whose brick face of about 1400 stands so far over its own
//! roof that the wind blows through it, and St Nicholas behind. `-z` is the market.
use super::*;

const HALL: Vec2 = Vec2::new(-49., 0.);
const WIDE: f32 = 30.;
const NORTH: f32 = -39.;
const GLAZED: Colour = [74, 62, 58];
const LOOK: Look = Look {
    stone: BRICK,
    inside: [214, 180, 148],
    roof: TILES,
    pane: PANE,
    glass: CLEAR,
    pointed: true,
    pictures: false,
};
const CHURCH: Church = Church {
    look: LOOK,
    west: -8.,
    bay: 7.2,
    bays: 7,
    cross: 0.,
    arm: 0.,
    wing: 0.,
    choir: 0,
    nave: 6.,
    side: 17.,
    chevet: 6.,
    arcade: 11.,
    aisle: 13.,
    sill: 17.,
    wall: 28.,
    vault: 28.6,
    ridge: 38.,
    facets: 5,
    chapel: 5.,
    flying: 1,
    gallery: false,
    outer: None,
};

pub(super) fn market(s: &mut Site) {
    let phase = s.phase;
    s.with_finish(Finish::Plaster, |s| {
        s.placed(Vec2::new(0., 1.), 0., |s| {
            CHURCH.build(s);
            towers(s, phase == Some("now") || phase == Some("stucco"));
        });
        s.placed(HALL, 0., |s| {
            wings(s);
            screen(s, phase == Some("stucco"));
        });
        // The small houses that lean on the church.
        let walls = Walls {
            wall: PLASTER,
            trim: SAND,
            roof: TILES,
            pane: PANE,
        };
        for (i, x) in [-24.5, -15., -6.].into_iter().enumerate() {
            let y = [[9., 15.], [8., 14.4], [9.6, 16.]][i];
            house(s, walls, [x, -32., 8., 11.], y);
        }
    });
}

fn towers(s: &mut Site, burnt: bool) {
    let x = CHURCH.west - 8.;
    s.block(BRICK, [x + 1., 0., 14., 12.], 0., 27.);
    s.taper(TILES, [x + 1., 0., 14., 12.4], 27., 37., [14., 0.3]);
    s.light(
        PANE,
        Vec3::new(x - 6., 8., 0.),
        Vec2::NEG_X,
        [6., 14.],
        true,
    );
    s.light(
        OAK,
        Vec3::new(x - 6., LOW, 0.),
        Vec2::NEG_X,
        [3., 5.6],
        true,
    );
    for side in [-1., 1.] {
        let p = Vec2::new(x, side * 12.6);
        let half = 7.;
        s.block(BRICK, [p.x, p.y, 14., 14.], 0., 58.);
        for i in 0..5 {
            let y = 9. + 10. * i as f32;
            s.block(GLAZED, [p.x, p.y, 14.3, 14.3], y - 1.1, y - 0.7);
            s.louvres(p, half, [3., 1.9, y, 7.], true);
        }
        match (burnt, side > 0.) {
            (false, _) => {
                for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                    let foot = point(p + out * half, 58.);
                    let across = point(out.perp() * half, 0.);
                    let tip = point(p + out * half, 66.);
                    face(
                        s.m.part(BRICK),
                        &[foot - across, foot + across, tip],
                        point(out, 0.),
                    );
                }
                s.steep(COPPER, p, [7.6, 58., 104.], 8);
            }
            // The southern tower got a curly hat after the fire of 1662; the money ran out for the other.
            (true, true) => {
                s.post(
                    COPPER,
                    p,
                    &[
                        (8.6, 58.),
                        (7.4, 62.),
                        (7., 66.),
                        (3.6, 71.),
                        (3., 73.),
                        (3., 80.),
                        (3.9, 81.),
                        (3.6, 84.),
                        (1.4, 87.),
                        (1.2, 92.),
                        (1.6, 93.),
                        (0.2, 97.),
                        (0., 103.),
                    ],
                    8,
                );
                for i in 0..8 {
                    let v = Vec2::from_angle(PI * (i as f32 + 0.5) / 4.);
                    s.light(DARK, point(p + v * 2.8, 74.), v, [1.2, 5.], false);
                }
            }
            (true, false) => {
                s.taper(TILES, [p.x, p.y, 14.6, 14.6], 58., 62.4, [1., 1.]);
            }
        }
    }
}

/// Two long houses with a narrow yard between them, and shops along both under round arches.
fn wings(s: &mut Site) {
    let walls = Walls {
        wall: BRICK,
        trim: BLACK_BRICK,
        roof: TILES,
        pane: PANE,
    };
    for side in [-1., 1.] {
        Range {
            walls,
            plan: [side * 9.6, 0.6, 10.8, 77.],
            foot: 0.,
            eaves: 12.6,
            ridge: 20.6,
            top: Top::Gable,
            rows: &[[1.2, 3.6], [7.2, 3.6]],
            wide: 1.8,
            bay: 5.4,
            arched: true,
            dormers: false,
            chimneys: 0,
        }
        .build(s);
    }
    for z in [-31., 2., 36.] {
        s.block(BRICK, [0., z, 8.6, 5.], 0., 12.);
        s.taper(TILES, [0., z, 8.8, 5.4], 12., 16., [8.8, 0.2]);
    }
}

/// The face: seven slim piers with pointed caps, and between them six bays of tall windows, round
/// holes with stars in them, and six gables. Plaster hid it all from the eighteenth century to 1881.
fn screen(s: &mut Site, stucco: bool) {
    let z = NORTH - 0.9;
    let [wall, line] = if stucco {
        [PLASTER, [214, 204, 180]]
    } else {
        [BRICK, GLAZED]
    };
    let bay = WIDE / 6.;
    let out = Vec2::NEG_Y;
    // The ground floor is open: a walk with six arches.
    for x in bays(WIDE, 6) {
        if s.near() {
            s.bay(
                wall,
                Vec2::new(x, z),
                0.,
                [bay - 1.1, 5., 6.4],
                [1.1, 1.4],
                true,
            );
        }
        s.light(DARK, Vec3::new(x, LOW, NORTH + 0.4), out, [2.4, 4.], true);
    }
    s.block(wall, [0., z, WIDE, 1.4], 6.4, 15.6);
    s.block(FLAGS, [0., z, WIDE, 3.], 0., LOW);
    let front = z - 0.7;
    for x in bays(WIDE, 6) {
        for u in [-1.05, 1.05] {
            let at = Vec3::new(x + u, 7.4, front);
            s.light(line, at - Vec3::Y * 0.2, out, [1.9, 6.4], true);
            s.light(PANE, at - Vec3::Z * 0.06, out, [1.4, 5.9], true);
        }
        upper(s, [x, z], [wall, line], bay);
    }
    for i in 0..=6 {
        let x = -0.5 * WIDE + bay * i as f32;
        let p = Vec2::new(x, z - 0.3);
        s.post(wall, p, &[(0.75, 0.), (0.7, 28.)], 8);
        s.post(line, p, &[(0.95, 27.6), (0.95, 28.2)], 8);
        s.steep(COPPER, p, [0.9, 28.2, 33.6], 8);
        for y in [6.4, 15.4, 22.2] {
            s.post(line, p, &[(0.84, y), (0.84, y + 0.4)], 8);
        }
    }
}

/// One bay over the windows: a row of shields, a great round hole with a star in it, and a gable.
fn upper(s: &mut Site, [x, z]: [f32; 2], [wall, line]: [Colour; 2], bay: f32) {
    let out = Vec2::NEG_Y;
    let n = s.steps(20, 12, 8);
    let mid = Vec3::new(x, 19.3, z);
    if s.near() {
        // A slab with a round hole that one can look through.
        let half = 0.5 * bay;
        let mut outline = vec![
            Vec2::new(-half, -3.7),
            Vec2::new(-half, 3.),
            Vec2::new(0., 8.6),
            Vec2::new(half, 3.),
            Vec2::new(half, -3.7),
        ];
        outline.push(Vec2::new(0.02, -3.7));
        outline.extend((0..=n).map(|i| {
            let a = -0.5 * PI + TAU * i as f32 / n as f32;
            Vec2::from_angle(a) * 1.55
        }));
        outline.push(Vec2::new(-0.02, -3.7));
        s.pierced(wall, mid, Vec2::X, &outline, 0.9);
        for i in 0..6 {
            let v = Vec2::from_angle(PI * (0.5 + i as f32 / 3.));
            let tip = mid + Vec3::new(v.x, v.y, 0.) * 1.5;
            s.rod(GOLD, mid, tip, 0.14);
        }
        s.medal(GOLD, mid - Vec3::Z * 0.2, out, 0.4);
        let shield = Vec3::new(x, 16.5, z - 0.5);
        for (k, u) in [-1.6, 0., 1.6].into_iter().enumerate() {
            let c = [[186, 60, 52], [226, 214, 186], [196, 158, 74]][k];
            s.light(c, shield + Vec3::X * u, out, [0.7, 0.9], false);
        }
    } else {
        s.block(wall, [x, z, bay, 0.9], 15.6, 22.3);
        s.taper(wall, [x, z, bay, 0.9], 22.3, 27.9, [0.1, 0.9]);
        s.medal([150, 172, 196], mid - Vec3::Z * 0.5, out, 1.5);
    }
    for (k, u) in [-1.3, 0., 1.3].into_iter().enumerate() {
        let h = if k == 1 { 3.4 } else { 1.8 };
        let at = Vec3::new(x + u, 22.2, z - 0.46);
        s.light(line, at, out, [0.8, h], true);
    }
}
