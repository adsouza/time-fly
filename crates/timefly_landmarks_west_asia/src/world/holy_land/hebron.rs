//! The enclosure over the Cave of the Patriarchs in Hebron. `+x` runs south-east along it and `+z`
//! south-west.
use super::*;

const HERODIAN: Colour = [206, 188, 150];
const MAMLUK: Colour = [222, 206, 172];
const LEAD: Colour = [150, 152, 152];
/// Half the wall's length and width outside, its thickness and height.
const HALF: Vec2 = Vec2::new(29.64, 17.);
const THICK: f32 = 2.68;
const TOP: f32 = 16.;
/// The hill inside the wall was filled to a floor some way above the street.
const FLOOR: f32 = 4.;

pub(super) fn enclosure(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        wall(s);
        if s.phase == Some("walls") {
            // Six monuments, for three couples, in a court open to the sky.
            for i in 0..6 {
                let p = Vec2::new(-18. + 18. * (i % 3) as f32, if i < 3 { -5. } else { 5. });
                tomb(s, p, 3.4);
            }
            return;
        }
        prayer_hall(s);
        yards(s);
        if s.phase != Some("church") {
            battlements(s);
            for p in [Vec2::new(-27.2, 14.6), Vec2::new(27.2, -14.6)] {
                minaret(s, p);
            }
            stairs(s);
        }
        if s.phase == Some("now") {
            jawli(s);
        }
    });
}

/// Great drafted stones, plain below and with shallow pilasters above, and no mortar.
fn wall(s: &mut Site) {
    let floor = [2. * HALF.x - 2. * THICK, 2. * HALF.y - 2. * THICK];
    s.block(PATCH, [0., 0., floor[0], floor[1]], 0., FLOOR);
    let ring = |s: &mut Site, out: f32, t: f32, lo: f32, hi: f32| {
        let (l, w) = (2. * (HALF.x + out), 2. * (HALF.y + out));
        for side in [-1., 1.] {
            s.block(HERODIAN, [0., side * 0.5 * (w - t), l, t], lo, hi);
            s.block(HERODIAN, [side * 0.5 * (l - t), 0., t, w - 2. * t], lo, hi);
        }
    };
    ring(s, 0., THICK, 0., 7.6);
    ring(s, -0.26, THICK - 0.26, 7.6, TOP - 1.1);
    ring(s, 0., THICK, TOP - 1.1, TOP);
    if !s.near() {
        return;
    }
    // Sixteen pilasters on each long side and eight on each short one.
    for (n, long, way) in [(16, HALF.x, Vec2::Y), (8, HALF.y, Vec2::X)] {
        for i in 0..n {
            let u = 2. * long * ((i as f32 + 0.5) / n as f32 - 0.5);
            for side in [-1., 1.] {
                let at = if way == Vec2::Y {
                    [u, side * (HALF.y - 0.2), 1.1, 0.4]
                } else {
                    [side * (HALF.x - 0.2), u, 0.4, 1.1]
                };
                s.block(HERODIAN, at, 7.6, TOP - 1.1);
            }
        }
    }
    if s.full() {
        // Joints between the lower courses.
        for i in 1..6 {
            let y = 1.25 * i as f32;
            for side in [-1., 1.] {
                s.block(
                    HONEY_WORN,
                    [0., side * HALF.y, 2. * HALF.x - 0.2, 0.05],
                    y,
                    y + 0.07,
                );
                s.block(
                    HONEY_WORN,
                    [side * HALF.x, 0., 0.05, 2. * HALF.y - 0.2],
                    y,
                    y + 0.07,
                );
            }
        }
    }
}

/// A gabled stone chest, as large as a small room.
fn tomb(s: &mut Site, p: Vec2, l: f32) {
    s.block(MAMLUK, [p.x, p.y, l, 0.55 * l], FLOOR, FLOOR + 1.7);
    s.gable(MAMLUK, [p.x, p.y, 1.06 * l, 0.6 * l], FLOOR + 1.7, 0.9);
}

/// The hall across the south-east end, first a church and then a mosque.
fn prayer_hall(s: &mut Site) {
    let (x0, x1) = (4., HALF.x - THICK);
    let mid = 0.5 * (x0 + x1);
    let w = 2. * (HALF.y - THICK);
    let late = s.phase != Some("church");
    for side in [-1., 1.] {
        s.block(
            MAMLUK,
            [x0 + 0.5, side * 0.5 * (0.5 * w + 1.4), 1., 0.5 * w - 1.4],
            FLOOR,
            13.6,
        );
    }
    s.block(MAMLUK, [x0 + 0.5, 0., 1., 2.8], FLOOR + 4., 13.6);
    let n = s.steps(12, 8, 5);
    for x in [11.6, 19.4] {
        for z in [-5., 5.] {
            s.post(
                MAMLUK,
                Vec2::new(x, z),
                &[(0.95, FLOOR), (0.75, FLOOR + 1.), (0.75, 12.4), (1.2, 13.6)],
                n,
            );
        }
    }
    // Low roofs over the aisles and a gable over the nave.
    for side in [-1., 1.] {
        s.block(
            LEAD,
            [mid, side * 0.5 * (5.4 + 0.5 * w), x1 - x0, 0.5 * w - 5.4],
            13.6,
            14.4,
        );
        s.block(MAMLUK, [mid, side * 5.2, x1 - x0, 0.8], 13.6, 17.6);
        for i in 0..s.steps(3, 3, 0) {
            let at = Vec3::new(8. + 7.7 * i as f32, 14.9, side * 5.6);
            s.relief(DARK, at, Vec2::Y * side, &arch(1.3, 2.2, late, 4), 0.05);
        }
    }
    for x in [x0 + 0.5, x1 - 0.5] {
        s.block(MAMLUK, [x, 0., 1., 9.6], 13.6, 17.6);
    }
    let c = if late { LEAD } else { CLAY_TILE };
    s.gable(c, [mid, 0., x1 - x0 + 0.4, 11.8], 17.6, 2.8);
    for z in [-6.5, 6.5] {
        tomb(s, Vec2::new(15.5, z), 3.6);
    }
    if late {
        // The carved wooden pulpit beside the niche.
        s.climb(
            TIMBER,
            Vec3::new(20., FLOOR, 2.6),
            Vec3::new(25., FLOOR + 3.2, 2.6),
            1.1,
            FLOOR,
        );
        s.block(TIMBER, [25.4, 2.6, 1., 1.2], FLOOR + 3.2, FLOOR + 5.6);
        let niche = Vec3::new(x1, FLOOR, 0.);
        s.relief(DARK, niche, Vec2::NEG_X, &arch(1.8, 3.6, true, 5), 0.08);
    }
}

/// The open yard in the middle and the rooms round the other tombs.
fn yards(s: &mut Site) {
    for z in [-9.2, 9.2] {
        s.block(MAMLUK, [-1.6, z, 9.6, 9.4], FLOOR, 13.);
        s.block(ROOF, [-1.6, z, 9.2, 9.], 13., 13.2);
        s.dome_on(LEAD, [-1.6, z], 13., 3.4, 2.6);
    }
    s.block(MAMLUK, [-19.6, -9.6, 14., 8.4], FLOOR, 12.);
    s.block(MAMLUK, [-19.6, 9.6, 14., 8.4], FLOOR, 12.);
    for z in [-9.6, 9.6] {
        s.block(ROOF, [-19.6, z, 13.4, 7.8], 12., 12.2);
        s.dome_on(LEAD, [-19.6, z], 12., 3., 2.4);
        for x in [-23., -19.6, -16.2] {
            let at = Vec3::new(x, FLOOR, z - z.signum() * 4.2);
            s.relief(
                DARK,
                at,
                Vec2::Y * -z.signum(),
                &arch(1.8, 4., true, 4),
                0.06,
            );
        }
    }
}

/// Battlements put on the old wall under Saladin.
fn battlements(s: &mut Site) {
    let (l, w) = (2. * HALF.x, 2. * HALF.y);
    for side in [-1., 1.] {
        s.block(MAMLUK, [0., side * (HALF.y - 0.5), l, 1.], TOP, TOP + 2.);
        s.block(
            MAMLUK,
            [side * (HALF.x - 0.5), 0., 1., w - 2.],
            TOP,
            TOP + 2.,
        );
    }
    s.teeth(MAMLUK, [0., 0., l, w], TOP + 2., 2.2);
}

fn minaret(s: &mut Site, p: Vec2) {
    let at = |k: f32| [p.x, p.y, k, k];
    s.block(MAMLUK, at(4.6), 0., 25.);
    s.block(MAMLUK, at(5.4), 25., 25.8);
    s.block(MAMLUK, at(3.8), 25.8, 31.6);
    s.block(MAMLUK, at(4.4), 31.6, 32.2);
    let n = s.steps(12, 8, 6);
    s.post(MAMLUK, p, &[(1.5, 32.2), (1.5, 34.2)], n);
    s.cupola(LEAD, p, 34.2, 1.7, 1.9);
    if s.near() {
        for way in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            s.relief(
                DARK,
                point(p + way * 2.3, 20.),
                way,
                &arch(1., 2.4, true, 3),
                0.05,
            );
            s.relief(
                DARK,
                point(p + way * 1.9, 27.),
                way,
                &arch(1.4, 3., true, 3),
                0.05,
            );
        }
    }
}

/// Long stairs climb along the outside to the doors.
fn stairs(s: &mut Site) {
    let z = HALF.y + 2.;
    s.climb(
        PATCH,
        Vec3::new(-25., 0., z),
        Vec3::new(-6., FLOOR, z),
        3.6,
        0.,
    );
    s.block(PATCH, [2., z, 16., 3.6], 0., FLOOR);
    s.block(MAMLUK, [2., z + 1.9, 16., 0.4], FLOOR, FLOOR + 1.1);
    let door = Vec3::new(6., FLOOR, HALF.y);
    s.relief(DARK, door, Vec2::Y, &arch(2., 3.2, true, 5), 0.08);
}

/// The Jawli mosque built against the north-east wall, 1318 to 1320, with its dome.
fn jawli(s: &mut Site) {
    let at = [6., -HALF.y - 7.4, 40., 14.6];
    s.block(MAMLUK, at, 0., 11.4);
    s.block(ROOF, [at[0], at[1], 39.2, 13.8], 11.4, 11.6);
    s.teeth(MAMLUK, at, 11.4, 2.4);
    let n = s.steps(16, 10, 8);
    s.post(MAMLUK, Vec2::new(6., at[1]), &[(4.2, 11.4), (4.2, 14.)], n);
    s.dome_on([70, 118, 86], [6., at[1]], 14., 4.4, 4.2);
    for i in 0..s.steps(8, 8, 0) {
        let x = -11. + 4.86 * i as f32;
        let face = Vec3::new(x, 4.6, at[1] - 7.3);
        s.relief(DARK, face, Vec2::NEG_Y, &arch(1.3, 2.8, true, 4), 0.05);
    }
}
