//! The American Wing's court of 1980: sculpture under a roof of glass on the park, before the
//! marble front of a bank that stood on Wall Street.
use super::*;
use crate::parts::lathe_sides;

/// The court, and the corridor from it to the Temple of Dendur.
const COURT: [f32; 4] = [54.4, 88., -56., -15.4];
const TOP: f32 = 20.5;
const TO_TEMPLE: Hall = Hall {
    wing: [92., 120., -23., -17.],
    hall: [92., 118.8, -22., -17.7],
    y: [LEVEL, 10.4],
    top: 12.,
    ways: [&[], &[[115.4, 118.4, 9.]], &[], &[]],
    foot: LEVEL,
    stone: LIMESTONE,
    lining: PLASTER,
    paving: FLOORING,
};

pub(super) fn draw(s: &mut Site) {
    TO_TEMPLE.build(&mut s.m);
    shell(s);
    bank(s);
    sculpture(s);
    let [x0, x1, z0, z1] = COURT;
    let room = [
        v(x0 - 0.1, LEVEL - 0.1, z0 - 0.1),
        v(x1 + 4.1, TOP + 2., z1 + 0.1),
    ];
    for x in [61., 71., 81.] {
        for z in [-48., -36., -24.] {
            daylight(s, 0.6, v(x, 16., z), 15., room);
        }
    }
    // Under the balconies.
    for z in [-48., -36., -24.] {
        lamp(s, 0.42, v(x0 + 1.9, 9.8, z), 8., room);
    }
    for x in [97., 106., 115.] {
        lamp(
            s,
            0.5,
            v(x, 9.6, -20.),
            9.,
            TO_TEMPLE.room_and([0., 0., 0., 1.7]),
        );
    }
}

/// The floor, the walls to the museum's other halls, the balcony, and the glass on the park.
fn shell(s: &mut Site) {
    let [x0, x1, z0, z1] = COURT;
    let m = &mut s.m;
    solid_box(m, LIMESTONE, v(53., 0., -57.), v(92., LEVEL, -14.));
    deco_box(m, FLOORING, v(x0, LEVEL, z0), v(92., LEVEL + 0.02, z1));
    let y = [LEVEL, TOP];
    wall(
        m,
        PLASTER,
        false,
        [-57., -14.],
        [53., x0],
        y,
        &[[-23., -18.4, 9.]],
    );
    wall(
        m,
        PLASTER,
        true,
        [x0, 92.],
        [z1, -14.],
        y,
        &[[72., 76.4, 9.4]],
    );
    // The bank stands before the wing's rooms; the corridor passes beside it.
    solid_box(m, PLASTER, v(x1, LEVEL, -57.), v(92., TOP, -23.4));
    wall(
        m,
        PLASTER,
        false,
        [-23.4, z1],
        [91.2, 92.],
        y,
        &[[-22., -17.7, 9.]],
    );
    // Two balconies along the wall to the south.
    for y in [10.6, 15.] {
        solid_box(m, LINING, v(x0, y, -54.), v(x0 + 3.4, y + 0.4, -17.6));
        solid_box(
            m,
            STEEL,
            v(x0 + 3.3, y + 0.4, -54.),
            v(x0 + 3.4, y + 1.4, -17.6),
        );
    }
    for z in [-54., -45., -36., -27., -17.8] {
        solid_box(
            m,
            LINING,
            v(x0 + 3., LEVEL, z - 0.2),
            v(x0 + 3.4, 15., z + 0.2),
        );
    }
    // The wall on the park and the roof, a net of steel that slopes up from the park side.
    let foot = |x: f32, y: f32| v(x, y, z0 - 0.4);
    net(s, [16, 7], 0.06, |u, t| {
        foot(x0 + (92. - x0) * u, LEVEL + (17. - LEVEL) * t)
    });
    net(s, [16, 14], 0.07, |u, t| {
        v(
            x0 + (92. - x0) * u,
            17. + 3.4 * (t * 3.).min(1.),
            z0 - 0.4 + (z1 - z0 + 0.4) * t,
        )
    });
    for x in [x0, 63.8, 73.2, 82.6, 92.] {
        let (a, b, c) = (
            foot(x, LEVEL),
            foot(x, 17.),
            v(x, 20.4, z0 - 0.4 + (z1 - z0) / 3.),
        );
        for (p, q) in [(a, b), (b, c), (c, v(x, 20.4, z1))] {
            s.m.part(MARBLE).prism(p, q, 0.22);
        }
    }
    let mid = (x0 + 92.) / 2.;
    let size = 92. - x0;
    s.m.collide(foot(mid, 11.), v(size, 12.4, 0.4));
    s.m.collide(v(mid, 20.7, (z0 + z1) / 2.), v(size, 0.5, z1 - z0));
    s.m.collide(v(mid, 19.2, z0 + 1.6), v(size, 3., 4.));
    // The park's green beyond the glass is the game's own.
}

/// The front of the Branch Bank of the United States, 1824, in Tuckahoe marble.
fn bank(s: &mut Site) {
    let x = COURT[1];
    let front = Wall::new([x, -40.], [-1., 0.], s.lod);
    let half = 9.4;
    front.rib(s.m.part(MARBLE), [-half, half], [LEVEL, 16.4], 0.5);
    let part = s.m.part(TRIM);
    front.rib(part, [-half - 0.2, half + 0.2], [15.2, 15.9], 1.);
    front.rib(part, [-half, half], [9.6, 9.9], 0.7);
    front.gable(s.m.part(MARBLE), [0., 9.8], [15.9, 2.3], 0.9);
    let near = Wall::new([x - 0.5, -40.], [-1., 0.], s.lod);
    for u in [-7.6, -5.4, 5.4, 7.6] {
        s.window(
            [PANE, MARBLE],
            near,
            Opening::new(u, 1.2, 6.2, 8.8, Head::Flat),
        );
        s.window(
            [PANE, MARBLE],
            near,
            Opening::new(u, 1.2, 11., 14., Head::Flat),
        );
    }
    for u in [-2.6, 0., 2.6] {
        s.window(
            [PANE, MARBLE],
            near,
            Opening::new(u, 1.3, 11., 14., Head::Flat),
        );
        let door = Opening::new(u, 1.7, LEVEL, 8.9, Head::Round);
        s.window([PANE, MARBLE], near, door);
    }
    // Four half columns from the string course to the eaves.
    let n = s.steps(10, 6, 0);
    for u in [-3.9, -1.3, 1.3, 3.9] {
        let c = near.point(u, 0., 0.1).xz();
        let shaft = [(0.36, 9.9), (0.3, 14.4), (0.48, 15.2)];
        lathe_sides(s.m.round_part(MARBLE), c, &shaft, n, 0.);
    }
    s.m.collide(v(x - 0.4, 11., -40.), v(1.2, 12., 19.));
}

/// The gilded Diana from the first Madison Square Garden's tower, marble figures, lamps of
/// bronze, a pool and beds of green.
fn sculpture(s: &mut Site) {
    let y = LEVEL;
    plinth(s, BLACK, [69.2, 71.2, -37., -35.], y, 1.4);
    diana(s, v(70.2, y + 1.4, -36.));
    for (k, (x, z)) in [
        (63., -48.),
        (63., -27.),
        (78., -50.),
        (79., -29.),
        (66., -21.),
        (83.6, -47.),
    ]
    .into_iter()
    .enumerate()
    {
        plinth(s, TRIM, [x - 0.5, x + 0.5, z - 0.5, z + 0.5], y, 1.);
        let c = if k % 3 == 2 { BRONZE } else { MARBLE };
        statue(s, c, v(x, y + 1., z), 1.3 * k as f32, 1.9);
    }
    // The pool, and the beds round the bank's steps.
    plinth(s, TRIM, [62.4, 65.8, -41., -33.], y, 0.45);
    s.with_finish(Finish::Pond, |s| {
        let b = s.m.part([58, 84, 90]);
        let pool = [
            v(62.7, y + 0.48, -40.7),
            v(65.5, y + 0.48, -40.7),
            v(65.5, y + 0.48, -33.3),
            v(62.7, y + 0.48, -33.3),
        ];
        face(b, &pool, Vec3::Y);
    });
    for z in [[-49., -44.], [-36., -31.]] {
        plinth(s, TRIM, [84.4, 86.8, z[0], z[1]], y, 0.5);
        if s.full() {
            for k in 0..14 {
                let at = v(
                    84.8 + 0.5 * (k % 4) as f32,
                    y + 0.5,
                    z[0] + 0.4 + 0.32 * k as f32,
                );
                let half = v(0.3, 0.35, 0.3);
                crate::parts::block(s.m.part([64, 92, 56]), at - half, at + half * 1.2);
            }
        }
    }
    for (x, z) in [(76., -44.6), (76., -35.4)] {
        let post = [
            (0.45, y),
            (0.3, y + 0.5),
            (0.1, y + 0.9),
            (0.08, y + 3.6),
            (0.02, y + 4.4),
        ];
        lathe_sides(s.m.round_part([62, 84, 74]), v2(x, z), &post, 8, 0.);
        for k in 0..5 {
            let d = point(Vec2::from_angle(TAU * k as f32 / 5.), 0.) * 0.5;
            let c = v(x, y + 3.9, z) + d;
            let ball = [(0.03, c.y - 0.16), (0.16, c.y), (0.03, c.y + 0.16)];
            lathe_sides(s.m.round_part([222, 212, 184]), c.xz(), &ball, 7, 0.);
        }
        s.m.collide(v(x, y + 2.2, z), v(0.6, 4.4, 0.6));
    }
}

/// Diana on the toes of one foot with her bow drawn.
fn diana(s: &mut Site, at: Vec3) {
    let st = Stand::new(at, PI, 3.4);
    let n = s.steps(8, 5, 0);
    let ball = [(0.05, at.y), (0.4, at.y + 0.3), (0.05, at.y + 0.62)];
    lathe_sides(s.m.round_part(GILT), at.xz(), &ball, 10, 0.);
    let b = s.m.part(GILT);
    let up = v(0., 0.18, 0.);
    limb(
        b,
        &st,
        &[up, up + v(-0.01, 0.24, 0.), up + v(0., 0.44, 0.03)],
        &[0.022, 0.034, 0.05],
        n,
    );
    let back = [
        up + v(0., 0.44, -0.04),
        up + v(-0.04, 0.24, -0.05),
        up + v(-0.24, 0.16, -0.05),
    ];
    limb(b, &st, &back, &[0.05, 0.034, 0.02], n);
    let body = [
        (up + v(0., 0.41, 0.), 0.075, 0.055),
        (up + v(0.01, 0.54, 0.), 0.058, 0.045),
        (up + v(0.02, 0.68, 0.), 0.082, 0.058),
        (up + v(0.02, 0.76, 0.), 0.03, 0.03),
    ];
    tube(b, &st, &body, n);
    let head = [
        (up + v(0.02, 0.75, 0.), 0.025, 0.025),
        (up + v(0.03, 0.82, 0.), 0.038, 0.046),
        (up + v(0.02, 0.89, 0.), 0.012, 0.015),
    ];
    tube(b, &st, &head, n);
    let hand = up + v(0.42, 0.75, 0.02);
    limb(
        b,
        &st,
        &[up + v(0.03, 0.72, 0.07), up + v(0.22, 0.73, 0.05), hand],
        &[0.024, 0.02, 0.013],
        n,
    );
    limb(
        b,
        &st,
        &[
            up + v(0.01, 0.72, -0.07),
            up + v(-0.16, 0.74, -0.12),
            up + v(0.02, 0.74, -0.03),
        ],
        &[0.024, 0.02, 0.013],
        n,
    );
    for k in 0..8 {
        let bow = |k: usize| {
            let a = PI * (k as f32 / 8. - 0.5);
            st.put(hand + v(0.14 * a.cos() - 0.14, 0.3 * a.sin(), 0.))
        };
        crate::parts::wire(b, bow(k), bow(k + 1), 0.02);
    }
    s.m.collide(at + Vec3::Y * 2., v(1.6, 4., 0.9));
}
