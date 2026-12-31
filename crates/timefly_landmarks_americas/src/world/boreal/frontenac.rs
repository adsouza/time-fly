//! The Château Frontenac. It's a hotel. The railway built it, so that people would have somewhere to go
//! on the railway. `+x` is along the cliff, downriver; `+z` is the river's side, nearly.
use super::*;

const BRICK: Colour = [190, 138, 108];
const STONE: Colour = [170, 166, 158];
const COPPER: Colour = [112, 152, 134];

/// One wing: grey stone below, brick above and a roof you could ski on, from `a` to `b`.
fn wing(s: &mut Site, [a, b]: [Vec2; 2], wide: f32, eaves: f32, rise: f32) {
    let run = b - a;
    let long = run.length() + 0.6 * wide;
    s.placed(0.5 * (a + b), run.y.atan2(run.x), |s| {
        s.block(STONE, [0., 0., long + 0.6, wide + 0.6], 0., 5.);
        s.block(BRICK, [0., 0., long, wide], 4.9, eaves);
        s.block(STONE, [0., 0., long + 0.8, wide + 0.8], eaves - 0.5, eaves);
        s.hipped(
            COPPER,
            [0., 0., long + 1., wide + 1.],
            [eaves - 0.1, eaves + rise],
        );
        rows(s, [long, wide], eaves);
        let n = (long / 12.).max(1.) as usize;
        for side in [-1., 1.] {
            for i in 0..n {
                let x = long * ((i as f32 + 0.5) / n as f32 - 0.5);
                dormer(s, Vec2::new(x, side * (0.5 * wide - 1.)), side, eaves);
            }
        }
        for i in 0..n.min(3) {
            let x = 0.7 * long * ((i as f32 + 0.5) / n.min(3) as f32 - 0.5);
            s.block(
                BRICK,
                [x + 3., 1.6, 1.6, 2.6],
                eaves + 0.4 * rise,
                eaves + 1.16 * rise,
            );
        }
    });
}

/// Windows round a box, floor over floor.
fn rows(s: &mut Site, [long, wide]: [f32; 2], eaves: f32) {
    let step = s.steps(1, 1, 2);
    let floors = ((eaves - 6.) / 3.6) as usize;
    for f in (0..=floors).step_by(step) {
        let y = 2. + 3.6 * f as f32;
        for (k, v) in SIDES.into_iter().enumerate() {
            let (run, off) = if k % 2 == 0 {
                (wide, 0.5 * long)
            } else {
                (long, 0.5 * wide)
            };
            let n = ((run - 2.) / if s.near() { 4. } else { 8. }).max(1.) as usize;
            let out = if f == 0 { 0.36 } else { 0.03 };
            for i in 0..n {
                let t = (run - 2.) * ((i as f32 + 0.5) / n as f32 - 0.5);
                pane(
                    s,
                    PANE,
                    point(v * (off + out) + v.perp() * t, y),
                    v,
                    [1.3, 2.],
                );
            }
        }
    }
}

fn dormer(s: &mut Site, p: Vec2, side: f32, eaves: f32) {
    if !s.near() {
        return;
    }
    s.block(BRICK, [p.x, p.y, 3., 2.], eaves - 0.2, eaves + 3.2);
    s.taper(
        COPPER,
        [p.x, p.y, 3.4, 2.4],
        eaves + 3.1,
        eaves + 6.4,
        [0.2, 0.2],
    );
    pane(
        s,
        PANE,
        point(p + Vec2::new(0., side * 1.03), eaves + 0.7),
        Vec2::new(0., side),
        [1.3, 1.9],
    );
}

/// A round tower with a pointed hat.
fn round(s: &mut Site, p: Vec2, r: f32, eaves: f32, rise: f32) {
    let n = s.steps(20, 14, 8);
    s.post(STONE, p, &[(r + 0.3, 0.), (r + 0.3, 5.)], n);
    s.post(
        BRICK,
        p,
        &[
            (r, 4.9),
            (r, eaves - 1.4),
            (r + 0.7, eaves - 0.4),
            (r + 0.7, eaves),
        ],
        n,
    );
    s.post(
        COPPER,
        p,
        &[
            (r + 1., eaves - 0.1),
            (0.52 * r, eaves + 0.5 * rise),
            (0., eaves + rise),
        ],
        n,
    );
    if s.near() {
        for f in 0..((eaves - 5.) / 3.6) as usize {
            for k in 0..8 {
                let v = Vec2::from_angle(0.25 * PI * k as f32);
                pane(
                    s,
                    PANE,
                    point(p + (r + 0.1) * v, 5.6 + 3.6 * f as f32),
                    v,
                    [1.2, 1.9],
                );
            }
        }
    }
}

pub(super) fn hotel(s: &mut Site) {
    let phase = s.phase.unwrap_or("tower");
    terrace(s, phase);
    if phase == "haldimand" {
        // A long plain house for the governor, which was only ever used for parties.
        s.block(STONE, [16., 0., 16., 58.], 0., 10.4);
        s.hipped([120, 122, 124], [16., 0., 17., 59.], [10.3, 15.4]);
        for i in 0..11 {
            for (y, h) in [(1.2, 2.4), (6., 2.)] {
                for side in [-1., 1.] {
                    sash(
                        s,
                        LIME,
                        Vec3::new(16. + 8.03 * side, y, -26. + 5.2 * i as f32),
                        Vec2::new(side, 0.),
                        [1.3, h],
                    );
                }
            }
        }
        for z in [-18., 0., 18.] {
            s.block(STONE, [16., z, 2., 3.], 12., 17.4);
        }
        folk(s, &[(34., 10.), (35., 12.), (30., -14.), (4., 6.)], 0.63);
        return;
    }
    // The first bit: a horseshoe, with a fat tower at the corner that looks down the river.
    wing(
        s,
        [Vec2::new(24., -36.), Vec2::new(54., -36.)],
        15.,
        24.,
        12.,
    );
    wing(
        s,
        [Vec2::new(54., -34.), Vec2::new(70., -12.)],
        14.,
        24.,
        12.,
    );
    round(s, Vec2::new(71., -8.), 7.5, 28., 17.);
    wing(s, [Vec2::new(68., 2.), Vec2::new(57., 26.)], 13., 22., 11.);
    wing(s, [Vec2::new(50., 28.), Vec2::new(14., 30.)], 14., 24., 12.);
    round(s, Vec2::new(22., -43.), 4., 27., 11.);
    round(s, Vec2::new(56., 33.), 4.4, 25., 11.);
    if phase == "tower" {
        wing(
            s,
            [Vec2::new(-36., -30.), Vec2::new(16., -34.)],
            16.,
            27.,
            12.,
        );
        wing(
            s,
            [Vec2::new(-58., -16.), Vec2::new(-56., 32.)],
            24.,
            24.,
            12.,
        );
        wing(s, [Vec2::new(-46., 34.), Vec2::new(8., 31.)], 15., 26., 12.);
        middle(s);
    }
    folk(
        s,
        &[
            (30., 42.),
            (31., 43.),
            (44., 44.),
            (60., 41.),
            (2., 42.),
            (76., 20.),
        ],
        0.63,
    );
}

/// The big one in the middle. It's what you see from everywhere, and they added it thirty years late.
fn middle(s: &mut Site) {
    let p = Vec2::new(14., -4.);
    s.placed(p, 0., |s| {
        s.block(STONE, [0., 0., 26.6, 30.6], 0., 5.);
        s.block(BRICK, [0., 0., 26., 30.], 4.9, 54.);
        s.block(STONE, [0., 0., 27.4, 31.4], 52.8, 54.);
        rows(s, [26., 30.], 53.);
        s.taper(COPPER, [0., 0., 27., 31.], 53.9, 74., [6., 16.]);
        s.block(COPPER, [0., 0., 6.4, 16.4], 73.8, 75.);
        for z in [-7., 7.] {
            s.post(COPPER, Vec2::new(0., z), &[(0.5, 74.9), (0., 79.)], 6);
        }
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                let q = Vec2::new(13. * x, 15. * z);
                s.post(
                    BRICK,
                    q,
                    &[(0.6, 40.), (2.6, 44.), (2.6, 56.)],
                    s.steps(12, 8, 6),
                );
                s.post(COPPER, q, &[(3., 55.9), (0., 65.)], s.steps(12, 8, 6));
            }
        }
        for v in SIDES {
            let c = v * Vec2::new(12., 14.);
            let l = v.perp().abs() * 7. + v.abs() * 4.;
            s.block(BRICK, [c.x, c.y, l.x, l.y], 53.8, 60.);
            s.taper(
                COPPER,
                [c.x, c.y, l.x + 0.6, l.y + 0.6],
                59.9,
                67.,
                [0.3, 0.3],
            );
            for t in [-1.7, 1.7] {
                pane(
                    s,
                    PANE,
                    point(c + 2.03 * v + t * v.perp(), 55.4),
                    v,
                    [1.6, 3.2],
                );
            }
        }
    });
}

/// The boardwalk along the edge, with lamps and a view.
fn terrace(s: &mut Site, phase: &str) {
    s.block([176, 160, 136], [10., 44., 150., 14.], 0., 0.62);
    let n = s.steps(26, 13, 6);
    for i in 0..n {
        let a = Vec3::new(-64. + 148. * i as f32 / n as f32, 1.7, 50.4);
        s.rod([74, 92, 84], a, a + Vec3::X * 148. / n as f32, 0.06);
        s.rod([74, 92, 84], a - Vec3::Y * 1.1, a, 0.06);
    }
    if phase != "haldimand" {
        for i in 0..3 {
            let x = -40. + 50. * i as f32;
            for k in 0..6 {
                let v = Vec2::from_angle(PI * k as f32 / 3.);
                s.block(
                    [74, 92, 84],
                    [x + 2.4 * v.x, 46. + 2.4 * v.y, 0.2, 0.2],
                    0.6,
                    3.6,
                );
            }
            s.post(
                [92, 136, 112],
                Vec2::new(x, 46.),
                &[(3.2, 3.5), (1.4, 4.7), (0., 6.)],
                s.steps(12, 8, 6),
            );
        }
    }
}
