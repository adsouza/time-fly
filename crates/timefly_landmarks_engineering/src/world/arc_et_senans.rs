//! The Royal Saltworks at Arc-et-Senans: half a circle of workshops round the director's house, with
//! the gate at the top of the curve (`+z`).
use super::*;

const OAK: Colour = [96, 70, 48];
const TURF: Colour = [112, 134, 78];

const WALLS: Walls = Walls {
    wall: [218, 202, 166],
    trim: [200, 182, 144],
    roof: [146, 88, 66],
    pane: [70, 66, 62],
};
/// Where the director's house and the two salt houses stand.
const LINE: f32 = -66.;

pub(super) fn works(s: &mut Site) {
    s.block(TURF, [0., 0., 292., 190.], 0., LOW);
    let sand = [206, 194, 164];
    let n = s.steps(28, 18, 10);
    // The half circle of the drive, and the way from the gate.
    for i in 0..n {
        let a = PI * (i as f32 + 0.5) / n as f32;
        let p = Vec2::new(0., LINE) + Vec2::from_angle(a) * 112.;
        s.placed(p, a + 0.5 * PI, |s| {
            s.block(
                sand,
                [0., 0., 116. * PI / n as f32, 8.],
                LOW - 0.1,
                LOW + 0.05,
            )
        });
    }
    s.block(sand, [0., 14., 9., 130.], LOW - 0.1, LOW + 0.04);
    s.block(sand, [0., LINE + 22., 244., 9.], LOW - 0.1, LOW + 0.06);
    director(s);
    for side in [-1., 1.] {
        salt(s, side * 68.);
        workshop(s, Vec2::new(side * 126., LINE + 1.), 0., [15., 17.]);
        for a in [0.42_f32, 1.02] {
            let p = Vec2::new(0., LINE) + Vec2::new(side * a.cos(), a.sin()) * 134.;
            workshop(
                s,
                p,
                Vec2::new(side * a.cos(), a.sin()).to_angle() - 0.5 * PI,
                [56., 15.],
            );
        }
    }
    gatehouse(s);
}

fn workshop(s: &mut Site, p: Vec2, turn: f32, [l, w]: [f32; 2]) {
    s.placed(p, turn, |s| {
        let r = Range {
            walls: WALLS,
            plan: [0., 0., l, w],
            foot: 0.,
            eaves: 6.,
            ridge: 13.,
            top: Top::Hip,
            rows: &[[1., 2.8]],
            wide: 1.5,
            bay: 5.,
            arched: true,
            dormers: false,
            chimneys: 3,
        };
        r.build(s);
        if l > 20. {
            Range {
                plan: [0., 0., 14., w + 3.],
                eaves: 8.4,
                ridge: 15.,
                rows: &[[1., 4.2]],
                bay: 6.,
                wide: 2.6,
                chimneys: 0,
                ..r
            }
            .build(s);
        }
    });
}

/// The director's house: six columns with every other stone square, a gable with a round eye, and a
/// lookout on the roof.
fn director(s: &mut Site) {
    let z = LINE;
    Range {
        walls: WALLS,
        plan: [0., z, 30., 27.],
        foot: 0.,
        eaves: 14.6,
        ridge: 20.,
        top: Top::Hip,
        rows: &[[2.6, 3.2], [8.6, 2.8]],
        wide: 1.5,
        bay: 4.6,
        arched: false,
        dormers: false,
        chimneys: 0,
    }
    .build(s);
    s.block(WALLS.wall, [0., z, 7.6, 7.6], 18., 25.);
    s.louvres(Vec2::new(0., z), 3.8, [1., 2.6, 20., 3.4], false);
    s.steep(WALLS.roof, Vec2::new(0., z), [5.6, 25., 28.6], 4);
    let front = z + 17.4;
    for i in 0..8 {
        let t = i as f32 / 8.;
        s.block(
            WALLS.trim,
            [0., front + 4. - 0.5 * i as f32, 22., 1.4],
            0.,
            0.8 + 1.8 * t,
        );
    }
    for i in 0..6 {
        let p = Vec2::new((i as f32 - 2.5) * 4.1, front);
        ringed(s, p, 2.4, 12.8);
    }
    s.block(WALLS.trim, [0., front - 1.2, 24., 5.2], 12.8, 14.8);
    let gable = [Vec2::new(-12.4, 0.), Vec2::new(12.4, 0.), Vec2::new(0., 6.)];
    s.pierced(
        WALLS.wall,
        Vec3::new(0., 14.8, front - 1.),
        Vec2::X,
        &gable,
        5.,
    );
    s.m.collide(Vec3::new(0., 16.4, front - 1.), Vec3::new(14., 3., 5.));
    s.medal(DARK, Vec3::new(0., 17., front + 1.52), Vec2::Y, 1.2);
    s.light(
        DARK,
        Vec3::new(0., 2.6, z + 13.5),
        Vec2::Y,
        [2.6, 5.],
        false,
    );
}

/// A column whose drums are round and square by turns.
fn ringed(s: &mut Site, p: Vec2, lo: f32, hi: f32) {
    let n = if s.near() { 9 } else { 1 };
    let high = (hi - lo) / n as f32;
    for k in 0..n {
        let y = lo + high * k as f32;
        if k % 2 == 0 && s.near() {
            s.block(WALLS.trim, [p.x, p.y, 1.9, 1.9], y, y + high);
        } else {
            s.post(
                WALLS.trim,
                p,
                &[(0.85, y), (0.85, y + high)],
                s.steps(12, 8, 5),
            );
        }
    }
}

/// One of the two halls where brine was boiled day and night.
fn salt(s: &mut Site, x: f32) {
    let r = Range {
        walls: WALLS,
        plan: [x, LINE, 80., 28.],
        foot: 0.,
        eaves: 6.4,
        ridge: 20.,
        top: Top::Hip,
        rows: &[[1., 3.2]],
        wide: 1.8,
        bay: 6.6,
        arched: true,
        dormers: false,
        chimneys: 0,
    };
    if s.phase == Some("broken") {
        // Blown up in 1926: the roof has gone.
        for z in [-1., 1.] {
            s.block(WALLS.wall, [x, LINE + z * 13.4, 80., 1.2], 0., 5.4);
            s.block(WALLS.wall, [x + z * 39.4, LINE, 1.2, 27.], 0., 6.6);
        }
        for i in 0..s.steps(14, 9, 4) {
            let p = Vec2::new(
                x - 32. + (i * 23 % 64) as f32,
                LINE - 8. + (i * 7 % 17) as f32,
            );
            s.post(WALLS.trim, p, &[(2.4, LOW), (1.4, 1.5), (0., 2.2)], 6);
        }
        return;
    }
    r.build(s);
    Range {
        plan: [x, LINE, 17., 32.],
        eaves: 9.,
        ridge: 20.5,
        rows: &[[1., 5.]],
        bay: 8.,
        wide: 3.4,
        ..r
    }
    .build(s);
    if s.phase == Some("salt") {
        for i in 0..4 {
            // The steam came out through slits in the roof.
            let p = Vec2::new(x - 27. + 18. * i as f32, LINE);
            s.block(OAK, [p.x, p.y, 6., 3.], 18.6, 21.4);
            for k in 0..4 {
                let t = k as f32;
                let q = p + Vec2::new(1.6 * t, 0.7 * t);
                let y = 22. + 3.6 * t;
                s.post(
                    [226, 228, 228],
                    q,
                    &[
                        (0., y - 1.6),
                        (1.8 + 0.5 * t, y),
                        (1.6 + 0.4 * t, y + 1.4),
                        (0., y + 2.8),
                    ],
                    7,
                );
            }
        }
    }
}

/// The gate: eight fat columns before a cave of rough rock, with stone water running out of stone jars.
fn gatehouse(s: &mut Site) {
    let z = LINE + 140.;
    let r = Range {
        walls: WALLS,
        plan: [0., z, 0., 15.],
        foot: 0.,
        eaves: 7.4,
        ridge: 14.,
        top: Top::Hip,
        rows: &[[2., 2.4]],
        wide: 1.3,
        bay: 5.,
        arched: false,
        dormers: false,
        chimneys: 2,
    };
    for side in [-1., 1.] {
        Range {
            plan: [side * 25., z, 28., 13.],
            ..r
        }
        .build(s);
        s.block(WALLS.wall, [side * 8.4, z - 3.6, 6., 9.], 0., 9.);
    }
    s.block(WALLS.wall, [0., z, 24., 16.], 6.4, 11.);
    s.taper(WALLS.roof, [0., z, 24.6, 16.6], 11., 16.4, [10., 0.4]);
    s.block([150, 138, 112], [0., z - 3.6, 12., 9.], 5.4, 6.6);
    let rock = [158, 146, 118];
    for i in 0..s.steps(16, 10, 0) {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let y = 0.7 + 0.72 * (i / 2) as f32;
        let p = Vec2::new(
            side * (5. - 0.16 * (i / 2) as f32),
            z + 0.4 - (i % 3) as f32 * 0.5,
        );
        s.post(rock, p, &[(0.5, y - 0.6), (1.1, y), (0.6, y + 0.7)], 5);
    }
    for i in 0..4 {
        for side in [-1., 1.] {
            let p = Vec2::new(side * (2.4 + 2.9 * i as f32), z + 7.2);
            s.post(
                WALLS.trim,
                p,
                &[(0.92, LOW), (0.8, 6.), (1.1, 6.4)],
                s.steps(12, 8, 5),
            );
        }
    }
    for side in [-1., 1.] {
        for k in 0..4 {
            let at = Vec3::new(side * (16. + 6. * k as f32), 1.6, z + 6.6);
            s.medal(DARK, at + Vec3::Z * 0.02, Vec2::Y, 0.7);
        }
    }
}
