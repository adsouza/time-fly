//! Who is in the park on a fine day: people on the walks, runners in their lanes, two teams on the
//! field, tennis players, and families about the carousel.
use super::central_park::figures::person;
use super::*;

const COATS: [Colour; 7] = [
    [204, 62, 56],
    [58, 104, 172],
    [236, 196, 78],
    [82, 142, 90],
    [226, 130, 66],
    [226, 220, 210],
    [118, 76, 142],
];
const LEGS: [Colour; 3] = [[52, 58, 82], [92, 84, 74], [44, 44, 50]];

/// Those who walk or stand, as `[x, z, bearing]`.
const WALKERS: [[f32; 3]; 20] = [
    [-196., -40., 1.5],
    [-197., -38.6, 1.5],
    [-150., -34., 0.1],
    [-90., -33.4, 3.1],
    [-40., -34.6, 0.],
    [6., -12., 0.8],
    [66., 40., 1.6],
    [67.4, 40.4, 1.6],
    [100., -56., 0.9],
    [120., -33., 4.],
    [150., 2., 0.9],
    [151.2, 1., 0.9],
    [176., -36., 2.],
    [182., -30., 5.],
    [178., -28., 3.6],
    [126., 52., 0.4],
    [128., 88., 0.],
    [234., 30., 1.4],
    [-216., 34., 1.5],
    [-285., -14., 0.],
];

/// Those about the carousel, as `[distance, bearing from its middle]`.
const FAMILIES: [[f32; 2]; 7] = [
    [9.4, 0.4],
    [9.9, 0.55],
    [9.2, 1.7],
    [9.8, 2.6],
    [10.3, 2.75],
    [9.5, 4.1],
    [10., 5.4],
];

fn dress(i: usize) -> [Colour; 2] {
    [COATS[i % COATS.len()], LEGS[i % LEGS.len()]]
}

pub(super) fn draw(s: &mut Site) {
    if !s.full() {
        return;
    }
    for (i, [x, z, way]) in WALKERS.into_iter().enumerate() {
        let foot = if x < -208. { COURTS_M } else { LAWN_M } + 0.1;
        person(&mut s.0, Vec2::new(x, z), foot, way, dress(i));
    }
    if s.phase == Some("carousel") {
        for (i, [r, a]) in FAMILIES.into_iter().enumerate() {
            let p = Vec2::from(carousel::AT) + r * Vec2::from_angle(a);
            person(&mut s.0, p, LAWN_M + 0.08, a + PI, dress(i + 3));
        }
    }
    for i in 0..9 {
        let (p, way) = track::on_lane(31.4 + 1.22 * (i % 6) as f32, 0.105 * i as f32);
        runner(s, p, LAWN_M + 0.12, way, dress(2 * i + 1));
    }
    let [x0, x1, z0, z1] = track::FIELD;
    for i in 0..16 {
        let at = Vec2::new(0.2 + 0.6 * chance(i), 0.12 + 0.76 * chance(3 * i + 1));
        let p = Vec2::new(x0, z0) + at * Vec2::new(x1 - x0, z1 - z0);
        let team = [COATS[i % 2], LEGS[2]];
        runner(s, p, LAWN_M + 0.2, TAU * chance(i + 9), team);
    }
    for (i, [x, z]) in [[-264., -4.], [-229., 11.5]].into_iter().enumerate() {
        for side in [-1., 1.] {
            let p = Vec2::new(x + 10.5 * side, z - 1.6 * side);
            let way = if side > 0. { PI } else { 0. };
            runner(s, p, COURTS_M + 0.15, way, [CHALK, COATS[i]]);
        }
    }
}

/// Someone at a run: one leg ahead, the other kicked up behind, and their arms bent.
fn runner(s: &mut Site, at: Vec2, foot: f32, way: f32, [shirt, shorts]: [Colour; 2]) {
    const SKINS: [Colour; 4] = [
        [232, 190, 158],
        [196, 148, 112],
        [140, 98, 70],
        [98, 68, 50],
    ];
    let skin = SKINS[(at.x.abs() * 3. + at.y.abs() * 7.) as usize % SKINS.len()];
    s.placed(at, way, |s| {
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, foot + y, z);
        for (z, knee, sole) in [
            (-0.09, [0.3, 0.56], [0.28, 0.06]),
            (0.09, [-0.06, 0.46], [-0.42, 0.5]),
        ] {
            s.rod(shorts, p(0., 0.88, z), p(knee[0], knee[1], z), 0.085);
            s.rod(skin, p(knee[0], knee[1], z), p(sole[0], sole[1], z), 0.06);
        }
        s.rod(shirt, p(0., 0.84, 0.), p(0.12, 1.42, 0.), 0.17);
        for (z, back, hand) in [(-0.22, -0.12, [-0.2, 1.08]), (0.22, 0.12, [0.38, 1.22])] {
            let elbow = p(back, 1.12, 1.2 * z);
            s.rod(skin, p(0.1, 1.38, z), elbow, 0.05);
            s.rod(skin, elbow, p(hand[0], hand[1], z), 0.045);
        }
        s.roundel(
            skin,
            [0.16, 0.],
            &[
                (0.06, foot + 1.46),
                (0.12, foot + 1.56),
                (0.12, foot + 1.68),
                (0., foot + 1.76),
            ],
        );
        s.roundel(
            [28, 24, 24],
            [0.13, 0.],
            &[(0.125, foot + 1.65), (0.13, foot + 1.72), (0., foot + 1.82)],
        );
    });
}
