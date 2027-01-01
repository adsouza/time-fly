//! Aasivissuit, "the great summer camp": every summer whole families walked here from the sea to hunt caribou
//! together. Rows of stone people frightened the animals the way the hunters wanted. `+x` is the east.
use super::*;

const ROCK: Colour = [150, 144, 136];
const SKIN: Colour = [186, 158, 120];
const HIDE: Colour = [134, 104, 78];
const TENTS: [[f32; 2]; 7] = [
    [-34., 12.],
    [-26., 20.],
    [-38., 24.],
    [-22., 8.],
    [-30., 32.],
    [-46., 14.],
    [-18., 28.],
];

pub(super) fn camp(s: &mut Site) {
    let used = s.phase == Some("summer");
    cairns(s);
    for (i, p) in TENTS.into_iter().enumerate() {
        s.placed(p.into(), 0.7 * i as f32, |s| {
            // The ring of stones that held the tent down is all that's left.
            let n = s.steps(13, 9, 6);
            for k in 1..n {
                let v = Vec2::from_angle(TAU * k as f32 / n as f32);
                s.boulder(ROCK, 2.5 * v, 0.3, 0.42 + 0.1 * (k % 3) as f32);
            }
            if used {
                tent(s);
            }
        });
    }
    // The hunters' screens, and boxes of stone to keep the meat in.
    for z in [-7., 0., 7.] {
        s.placed(Vec2::new(4., z), 0., |s| {
            for k in 0..7 {
                let v = Vec2::from_angle(PI * (k as f32 / 6. - 0.5) * 0.8);
                s.boulder(ROCK, 2.4 * v, 0.3, 0.6 + 0.1 * (k % 2) as f32);
            }
            if used {
                s.figure(HIDE, Vec2::new(0.4, 0.), 0.6, 1.2);
                s.rod(OAK, Vec3::new(1., 0.8, -0.8), Vec3::new(1., 2., 0.), 0.04);
                s.rod(OAK, Vec3::new(1., 2., 0.), Vec3::new(1., 0.8, 0.8), 0.04);
            }
        });
    }
    for (x, z) in [(-12., 18.), (-14., 36.), (-40., 36.)] {
        s.placed(Vec2::new(x, z), 0.4 * x, |s| {
            s.rooms_broken(ROCK, [0., 0., 2.6, 2.], 0.5, 1.2);
            if used {
                s.block(ROCK, [0., 0., 2.7, 2.1], 1.2, 1.45);
            }
        });
    }
    if used {
        summer(s);
    } else {
        // Moss, and the small birches that don't come up to your knee.
        for i in 0..s.steps(22, 12, 0) {
            let v = Vec2::from_angle(2.4 * i as f32) * (6. + 2. * i as f32);
            s.post(
                [[128, 122, 68], [156, 104, 62]][i % 2],
                v,
                &[(0.7, 0.4), (0.8, 0.8), (0., 1.1)],
                6,
            );
        }
        folk(s, &[(-8., 24.), (-9.4, 25.)], 0.62);
        for (i, p) in [(26., 4.), (30., -2.), (35., 5.)].into_iter().enumerate() {
            caribou(s, p.into(), 0.6 * i as f32);
        }
    }
}

/// Two rows of piled stones, each with a head, that come together where the hunters hid.
fn cairns(s: &mut Site) {
    let n = s.steps(15, 11, 7);
    for side in [-1., 1.] {
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let p = Vec2::new(10. + 68. * t, side * (10. + 30. * t + 2. * (5. * t).sin()));
            s.placed(p, 0.8 * i as f32, |s| {
                let k = 1. + 0.12 * ((i * 3) % 4) as f32;
                s.block(ROCK, [0., 0., 0.8 * k, 0.6 * k], 0., 0.6 + 0.5 * k);
                s.block(
                    tone(ROCK, -14),
                    [0.05, 0., 0.6 * k, 0.5 * k],
                    0.55 + 0.5 * k,
                    0.6 + 0.95 * k,
                );
                s.block(
                    ROCK,
                    [0., 0.04, 1.1 * k, 0.4 * k],
                    0.55 + 0.95 * k,
                    0.6 + 1.15 * k,
                );
                s.block(
                    tone(ROCK, 10),
                    [0., 0., 0.36 * k, 0.34 * k],
                    0.55 + 1.15 * k,
                    0.6 + 1.5 * k,
                );
            });
        }
    }
}

/// A tent of caribou skins, high in front and low behind.
fn tent(s: &mut Site) {
    let front = Vec3::new(1.7, 3., 0.);
    let back = Vec3::new(-2.1, 1.2, 0.);
    for side in [-1., 1.] {
        let [a, b] = [
            Vec3::new(1.7, 0.5, 1.7 * side),
            Vec3::new(-2.1, 0.5, 1.3 * side),
        ];
        face(
            s.m.part(SKIN),
            &[a, b, back, front],
            Vec3::new(0., 0.6, side),
        );
        s.rod(OAK, a, front + (front - a) * 0.12, 0.05);
    }
    let [l, r] = [-1., 1.].map(|k| Vec3::new(1.7, 0.5, 1.7 * k));
    face(s.m.part(tone(SKIN, -30)), &[l, r, front], Vec3::X);
    let [l, r] = [-1., 1.].map(|k| Vec3::new(-2.1, 0.5, 1.3 * k));
    face(s.m.part(SKIN), &[l, r, back], Vec3::NEG_X);
    s.m.collide(Vec3::new(0., 1.2, 0.), Vec3::new(3.4, 1.6, 1.8));
}

fn summer(s: &mut Site) {
    // Skins pegged out to dry, meat on a line, and a fire.
    for (i, (x, z)) in [(-28., 4.), (-25., 2.), (-33., 3.), (-42., 6.)]
        .into_iter()
        .enumerate()
    {
        s.placed(Vec2::new(x, z), 0.5 * i as f32, |s| {
            s.block([204, 178, 142], [0., 0., 1.8, 1.3], 0.5, 0.68);
        });
    }
    let [a, b] = [Vec3::new(-24., 2.4, 14.), Vec3::new(-16., 2.4, 15.)];
    for p in [a, b] {
        s.rod(OAK, p.with_y(0.4), p, 0.06);
    }
    s.rod(OAK, a, b, 0.03);
    for i in 0..s.steps(9, 5, 0) {
        let p = a.lerp(b, (i as f32 + 0.5) / 9.);
        s.block([146, 58, 48], [p.x, p.z, 0.4, 0.08], 1.5, 2.36);
    }
    s.post(
        [226, 128, 52],
        Vec2::new(-31., 16.),
        &[(0.5, 0.6), (0.3, 1.), (0., 1.6)],
        6,
    );
    folk(
        s,
        &[
            (-29.6, 16.4),
            (-32., 17.),
            (-31., 14.4),
            (-20., 13.),
            (-36., 18.),
            (-27., 26.),
        ],
        0.62,
    );
    // The beaters, who run behind and howl like wolves.
    folk(s, &[(76., -14.), (78., -4.), (77., 6.), (75., 16.)], 0.62);
    for i in 0..11 {
        let p = Vec2::new(26. + 3.6 * i as f32, -9. + 4.2 * ((i * 3) % 5) as f32);
        caribou(s, p, PI + 0.1 * (i % 3) as f32);
    }
}

fn caribou(s: &mut Site, p: Vec2, turn: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        let g = 0.6;
        s.block(HIDE, [0., 0., 1.6, 0.6], g + 0.75, g + 1.35);
        s.block([222, 212, 194], [0.75, 0., 0.5, 0.5], g + 0.9, g + 1.6);
        s.block(HIDE, [1.15, 0., 0.6, 0.3], g + 1.35, g + 1.65);
        for (x, z) in [(-0.6, -0.2), (0.6, -0.2), (-0.6, 0.2), (0.6, 0.2)] {
            s.block(HIDE, [x, z, 0.14, 0.14], g, g + 0.8);
        }
        for side in [-1., 1.] {
            let a = Vec3::new(1., g + 1.6, 0.1 * side);
            let b = a + Vec3::new(-0.5, 0.6, 0.35 * side);
            let c = b + Vec3::new(0.5, 0.6, 0.05 * side);
            s.beam([200, 184, 152], a, b, 0.06);
            s.beam([200, 184, 152], b, c, 0.05);
        }
    });
}
