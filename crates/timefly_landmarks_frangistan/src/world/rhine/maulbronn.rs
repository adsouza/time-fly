//! Maulbronn: a whole monastery of grey friars as they left it, church, cloister, halls, barns and wall.
//! They had no towers and no paint, and their first masons to know the pointed arch built its porch.
//! `+x` is the altar, and the cloister lies on the north, `-z`.
use super::*;

const STONE: Colour = [200, 172, 130];
const LOOK: Look = Look {
    stone: STONE,
    inside: [218, 200, 164],
    roof: TILES,
    pane: PANE,
    glass: CLEAR,
    pointed: false,
    pictures: false,
};
const CHURCH: Church = Church {
    look: LOOK,
    west: -40.,
    bay: 5.2,
    bays: 10,
    cross: 9.,
    arm: 15.,
    wing: 0.,
    choir: 2,
    nave: 4.8,
    side: 10.4,
    chevet: 4.8,
    arcade: 6.4,
    aisle: 7.4,
    sill: 11.4,
    wall: 16.4,
    vault: 16.6,
    ridge: 23.4,
    facets: 0,
    chapel: 0.,
    flying: 0,
    gallery: false,
    outer: None,
};
const WALLS: Walls = Walls {
    wall: STONE,
    trim: [216, 192, 152],
    roof: TILES,
    pane: PANE,
};
/// The cloister: its middle and how far its outer walls are from it.
const COURT: Vec2 = Vec2::new(-8., -31.);
const HALF: f32 = 20.;

pub(super) fn abbey(s: &mut Site) {
    let late = s.phase == Some("school");
    s.with_finish(Finish::Stone, |s| {
        CHURCH.build(s);
        paradise(s);
        gable(s);
        turret(s);
        great_window(s, late);
        cloister(s);
        fountain(s, late);
        ranges(s);
    });
    yard(s, late);
}

/// The porch called Paradise, of about 1220: rows of round arches that spring from rings of thin shafts.
fn paradise(s: &mut Site) {
    let x = CHURCH.west - 5.2;
    s.block(FLAGS, [x, 0., 8.4, 22.], 0., LOW);
    s.block(STONE, [x, 0., 8.4, 22.], 7.6, 8.6);
    s.taper(TILES, [x + 0.4, 0., 9., 22.6], 8.6, 12., [0.6, 22.]);
    for i in 0..3 {
        let z = 7. * (i as f32 - 1.);
        s.placed(Vec2::new(x - 3.7, z), 0.5 * PI, |s| {
            let wide = if i == 1 { 3.4 } else { 4.4 };
            s.bay(
                STONE,
                Vec2::ZERO,
                0.,
                [wide, 5.8, 7.6],
                [7. - wide, 1.],
                false,
            );
        });
        for u in if s.near() { [-2.4, 2.4] } else { [0., 0.] } {
            if u != 0. {
                let p = Vec2::new(x - 4.4, z + u);
                s.post(
                    tone(STONE, 18),
                    p,
                    &[(0.2, 0.5), (0.16, 0.9), (0.16, 3.9), (0.3, 4.3)],
                    8,
                );
            }
        }
    }
    for side in [-1., 1.] {
        s.block(STONE, [x, side * 10.5, 8.4, 1.], 0., 7.6);
        let at = Vec3::new(x, 2.4, side * 11.);
        s.light(PANE, at, Vec2::new(0., side), [3.4, 3.8], false);
    }
    // The old doors of 1178, with iron scrolls on them.
    shut(s, LOOK, Vec2::new(CHURCH.west - 1.05, 0.), [2.8, 4.6]);
}

/// The plain west wall over the porch, with a round window.
fn gable(s: &mut Site) {
    let c = &CHURCH;
    let x = c.west - 0.5;
    s.block(STONE, [x, 0., 1., 2. * c.side], 5., c.aisle);
    s.block(STONE, [x, 0., 1., 2. * c.nave + 1.3], 0., c.wall);
    s.roof_end(STONE, x, c.nave + 0.6, [c.wall, c.ridge], 1.);
    for z in [-1.8, 1.8] {
        s.light(
            PANE,
            Vec3::new(x - 0.5, 12.4, z),
            Vec2::NEG_X,
            [1.2, 3.2],
            false,
        );
    }
    s.medal(PANE, Vec3::new(x - 0.56, 18.6, 0.), Vec2::NEG_X, 1.);
}

/// The friars allowed themselves one small spire for a bell.
fn turret(s: &mut Site) {
    let x = CHURCH.stops()[0] + 4.5;
    s.post(OAK, Vec2::new(x, 0.), &[(1.7, 22.), (1.7, 27.)], 8);
    s.steep(SLATE, Vec2::new(x, 0.), [2.1, 27., 41.], 8);
    cross(s, Vec2::new(x, 0.), 41., 1.6);
}

/// The big Gothic window that was let into the flat east wall.
fn great_window(s: &mut Site, late: bool) {
    let x = CHURCH.stops()[2] + 0.72;
    if late || s.phase == Some("gothic") {
        s.light(
            tone(STONE, 14),
            Vec3::new(x, 4.4, 0.),
            Vec2::X,
            [6., 11.],
            true,
        );
        s.light(
            PANE,
            Vec3::new(x + 0.06, 4.8, 0.),
            Vec2::X,
            [5.2, 10.2],
            true,
        );
        for z in [-1.3, 0., 1.3] {
            let at = Vec3::new(x + 0.16, 4.8, z);
            s.rod(STONE, at, at + Vec3::Y * 7., 0.1);
        }
    }
}

fn cloister(s: &mut Site) {
    s.block(TURF, [COURT.x, COURT.y, 30., 30.], 0., LOW);
    for (out, along) in [
        (Vec2::Y, Vec2::X),
        (Vec2::NEG_Y, Vec2::X),
        (Vec2::X, Vec2::Y),
        (Vec2::NEG_X, Vec2::Y),
    ] {
        let mid = COURT + out * (HALF - 2.4);
        let span = |l: f32, w: f32| {
            if along == Vec2::X {
                [mid.x, mid.y, l, w]
            } else {
                [mid.x, mid.y, w, l]
            }
        };
        s.block(FLAGS, span(2. * HALF, 4.8), 0., LOW);
        s.block(STONE, span(2. * HALF, 4.8), 5., 5.8);
        let cap = if along == Vec2::X {
            [36., 0.6]
        } else {
            [0.6, 36.]
        };
        s.taper(TILES, span(2. * HALF + 0.4, 5.4), 5.8, 8.2, cap);
        for i in 0..7 {
            let u = 4.3 * (i as f32 - 3.);
            let p = COURT + out * (HALF - 4.9) + along * u;
            s.placed(p, facing(-out), |s| {
                s.bay(STONE, Vec2::ZERO, 0., [2.9, 4.2, 5.], [1.4, 0.7], true);
                if s.full() {
                    s.rod(STONE, Vec3::new(0., LOW, 0.), Vec3::new(0., 3.2, 0.), 0.09);
                }
            });
        }
    }
}

/// The house over the well where the monks washed before meals: nine sides of tracery with three bowls
/// inside, and since 1611 an upper floor of timber on it.
fn fountain(s: &mut Site, late: bool) {
    if s.phase == Some("friars") {
        return;
    }
    let p = COURT + Vec2::new(0., -11.);
    s.post(FLAGS, p, &[(4.6, 0.), (4.6, LOW)], 9);
    for i in 0..9 {
        let v = Vec2::from_angle(2. * PI * (i as f32 + 0.5) / 9.);
        s.placed(p + v * 4.2, facing(v), |s| {
            s.bay(STONE, Vec2::ZERO, 0., [2.2, 4.6, 5.4], [0.8, 0.5], true);
        });
    }
    for (r, y) in [(1.9, 1.2), (1.2, 2.2), (0.7, 3.)] {
        s.post(
            STONE,
            p,
            &[(0.3, LOW), (0.3, y - 0.3), (r, y), (r, y + 0.14)],
            s.steps(14, 9, 6),
        );
    }
    s.post(STONE, p, &[(4.6, 5.4), (4.6, 5.9)], 9);
    if late {
        s.post(PLASTER, p, &[(4.8, 5.9), (4.8, 9.)], 9);
        for i in 0..9 {
            let v = Vec2::from_angle(2. * PI * (i as f32 + 0.5) / 9.);
            timbers(s, point(p + v * 4.8 * (PI / 9.).cos(), 5.9), v, [3.2, 3.1]);
        }
        s.steep(TILES, p, [5.3, 9., 17.], 9);
    } else {
        s.steep(TILES, p, [5., 5.9, 10.], 9);
    }
}

/// The halls round the cloister: for the lay brothers on the west, for the monks on the north, and
/// the chapter's on the east.
fn ranges(s: &mut Site) {
    let long = Range {
        walls: WALLS,
        plan: [COURT.x - HALF - 6., COURT.y - 4., 12., 58.],
        foot: 0.,
        eaves: 9.6,
        ridge: 18.,
        top: Top::Gable,
        rows: &[[1.8, 2.4], [6., 2.]],
        wide: 1.4,
        bay: 5.2,
        arched: true,
        dormers: false,
        chimneys: 0,
    };
    long.build(s);
    Range {
        plan: [COURT.x + HALF + 6., COURT.y - 3., 12., 46.],
        ..long
    }
    .build(s);
    // The monks' dining hall stands with its end to the cloister.
    Range {
        plan: [COURT.x, COURT.y - HALF - 14., 12., 28.],
        eaves: 11.4,
        ridge: 19.4,
        rows: &[[3., 6.]],
        ..long
    }
    .build(s);
    for x in [-14., 14.] {
        Range {
            plan: [COURT.x + x, COURT.y - HALF - 6., 10., 11.],
            eaves: 7.4,
            ridge: 13.,
            rows: &[[2., 2.6]],
            ..long
        }
        .build(s);
    }
}

/// The working yard before the church: mill, barns and houses, half of them timber, and the wall.
fn yard(s: &mut Site, late: bool) {
    let timber = Walls {
        wall: PLASTER,
        ..WALLS
    };
    for (plan, eaves, ridge, wood) in [
        ([-78., 30., 30., 12.], 8., 16., true),
        ([-104., 8., 13., 28.], 9., 18., false),
        ([-104., -30., 12., 26.], 8., 16., true),
        ([-74., -52., 34., 13.], 9., 18., false),
    ] {
        house(
            s,
            if wood && late { timber } else { WALLS },
            plan,
            [eaves, ridge],
        );
        if wood && late {
            let [x, z, l, w] = plan;
            for side in [-1., 1.] {
                timbers(
                    s,
                    Vec3::new(x, 4., z + side * 0.5 * w),
                    Vec2::new(0., side),
                    [l, 3.9],
                );
                timbers(
                    s,
                    Vec3::new(x + side * 0.5 * l, 4., z),
                    Vec2::new(side, 0.),
                    [w, 3.9],
                );
            }
        }
    }
    for (i, [x, z]) in [[-72., 2.], [-84., -12.], [-66., -22.], [-88., 14.]]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::new(x, z), 13., i);
    }
}
