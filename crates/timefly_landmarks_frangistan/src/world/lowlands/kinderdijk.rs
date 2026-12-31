//! The head of the two polders at Kinderdijk. Nineteen windmills lift the rain that falls on land lying
//! lower than the river into two long basins (they stand, and turn, on the land about here). From the
//! basins it had to be let out, and later pumped, over the dike: first through sluices, then by steam,
//! and now by three great screws. `+x` runs along the dike; `-z` is the river.
use super::*;

const WATER: Colour = [84, 106, 104];
const PANE: Colour = [72, 84, 92];
const TRIM: Colour = [226, 218, 198];
const CONCRETE: Colour = [172, 172, 166];
const SCREW: Colour = [66, 92, 122];
const SMIT: Vec2 = Vec2::new(-73., -30.);
const KOK: Vec2 = Vec2::new(23.5, -30.);
const WISBOOM: Vec2 = Vec2::new(66., 38.);

pub(super) fn head(s: &mut Site) {
    ground(s);
    let phase = s.phase;
    for x in [SMIT.x, KOK.x] {
        sluice(s, x);
    }
    if phase == Some("sluices") {
        return;
    }
    s.placed(WISBOOM, 0., steam_house);
    if phase == Some("steam") {
        s.placed(SMIT, 0., steam_house);
        s.post(
            BRICK,
            WISBOOM + Vec2::new(-19., 0.),
            &[(1.6, 0.6), (1.1, 28.)],
            s.steps(12, 8, 6),
        );
        s.post(
            BRICK,
            SMIT + Vec2::new(-19., 0.),
            &[(1.6, 0.6), (1.1, 28.)],
            s.steps(12, 8, 6),
        );
        return;
    }
    s.placed(SMIT, 0., screws);
    s.placed(KOK, 0., |s| {
        s.block(BRICK, [0., 0., 24., 13.], 0., 8.4);
        s.block(CONCRETE, [0., 0., 25., 14.], 8.4, 9.);
        s.lights(PANE, Vec3::new(0., 2., 6.5), Vec2::Y, [5., 4.4], [3., 5.]);
        s.lights(
            PANE,
            Vec3::new(0., 2., -6.5),
            Vec2::NEG_Y,
            [5., 4.4],
            [3., 5.],
        );
    });
}

/// The dike with its road, the basins behind it and the outer water before it.
fn ground(s: &mut Site) {
    s.block(TURF, [0., 0., 206., 110.], 0., 0.62);
    s.taper(TURF, [0., -34., 206., 22.], 0., 2., [206., 12.]);
    s.block(FLAGS, [0., -34., 206., 5.], 1.9, 2.1);
    s.with_finish(Finish::Glass, |s| {
        for x in [SMIT.x, KOK.x] {
            s.block(WATER, [x, 16., 24., 76.], 0., 0.8);
            s.block(WATER, [x, -49., 20., 11.], 0., 0.7);
        }
    });
    for x in [SMIT.x, KOK.x] {
        for side in [-1., 1.] {
            s.block(FLAGS, [x + side * 12.4, 16., 0.8, 76.], 0., 1.2);
        }
    }
}

/// Two pairs of oak doors that the river itself pushes shut when it stands high.
fn sluice(s: &mut Site, x: f32) {
    s.with_finish(Finish::Stone, |s| {
        for side in [-1., 1.] {
            s.block(BRICK, [x + side * 6., -34., 5., 21.], 0., 3.4);
            s.block(TRIM, [x + side * 6., -34., 5.4, 21.4], 3.4, 3.7);
        }
        s.block(BRICK, [x, -34., 2.4, 21.], 0., 3.4);
        s.block(TRIM, [x, -34., 17., 5.6], 3.5, 3.9);
    });
    for z in [-42.5, -25.5] {
        for u in [-2.4, 2.4] {
            s.block(OAK, [x + u, z, 2.6, 0.4], 0., 3.);
        }
    }
}

/// A long brick house with round-headed windows, built for steam in 1868.
fn steam_house(s: &mut Site) {
    s.block(BRICK, [0., 0., 30., 12.], 0., 7.4);
    s.block(TRIM, [0., 0., 30.4, 12.4], 6.9, 7.4);
    s.gabled(SLATE, [0., 0., 31., 13.], [7.4, 11.6]);
    for side in [-1., 1.] {
        for i in 0..6 {
            let at = Vec3::new(-12.5 + 5. * i as f32, 1.8, side * 6.);
            tracery(s, TRIM, at, Vec2::new(0., side), [2.2, 4.4]);
        }
    }
    s.block(BRICK, [9., 9.5, 9., 8.], 0., 5.);
    s.gabled(SLATE, [9., 9.5, 9.6, 8.6], [5., 7.6]);
}

/// The station of 1972: three screws, each as thick as a bus, turn in open troughs and push the water
/// uphill.
fn screws(s: &mut Site) {
    s.block(CONCRETE, [0., -7., 25., 8.], 0., 11.);
    s.lights(
        PANE,
        Vec3::new(0., 6., -11.),
        Vec2::NEG_Y,
        [6., 3.8],
        [3., 3.],
    );
    s.lights(PANE, Vec3::new(0., 7.4, -3.), Vec2::Y, [6., 3.8], [3., 2.4]);
    for x in [-9., -3., 3., 9.] {
        let w = 1.1;
        for k in 0..5 {
            let z = 13. - 3.4 * k as f32;
            s.block(CONCRETE, [x * 1.33, z, w, 3.5], 0., 2.8 + 1.1 * k as f32);
        }
    }
    for x in [-8., 0., 8.] {
        let (a, b) = (Vec3::new(x, 0.9, 14.), Vec3::new(x, 6.4, -3.));
        s.beam(SCREW, a, b, 0.7);
        blade(s, a, b);
        // The trough under it.
        let bed = [
            a + Vec3::new(-2.9, -0.3, 0.),
            a + Vec3::new(2.9, -0.3, 0.),
            b + Vec3::new(2.9, -1.6, 0.),
            b + Vec3::new(-2.9, -1.6, 0.),
        ];
        face(s.m.part(CONCRETE), &bed, Vec3::Y);
    }
}

fn blade(s: &mut Site, a: Vec3, b: Vec3) {
    if !s.near() {
        return;
    }
    let axis = (b - a).normalize();
    let up = axis.cross(Vec3::X).normalize();
    let turns = 5.;
    let n = if s.full() { 80 } else { 36 };
    let at = |i: usize, r: f32| {
        let t = i as f32 / n as f32;
        let q = TAU * turns * t;
        a.lerp(b, t) + (Vec3::X * q.cos() + up * q.sin()) * r
    };
    let part = s.m.part(SCREW);
    for i in 0..n {
        let quad = [at(i, 0.6), at(i, 2.1), at(i + 1, 2.1), at(i + 1, 0.6)];
        face(part, &quad, axis);
        face(part, &quad, -axis);
    }
}
