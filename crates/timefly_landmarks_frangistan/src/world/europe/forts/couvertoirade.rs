//! La Couvertoirade on the bare Larzac: a castle that the Templars built, a wall that the Hospitallers
//! put round the village in 1439, and houses that lean on it. Drawn from the map: `+x` is east.
use super::*;

const LIME: Colour = [204, 194, 166];
const GREY: Colour = [178, 170, 148];
const LAUZE: Colour = [150, 144, 128];
const TILE: Colour = [176, 116, 86];
const LANE: Colour = [190, 180, 154];
/// How high the wall's walk stands.
const WALK: f32 = 8.;

/// The wall, once round, from the north gate.
const WALL: [[f32; 2]; 25] = [
    [-15., -58.],
    [-21., -56.],
    [-45., -56.],
    [-48., -53.],
    [-53., -34.],
    [-63., -10.],
    [-69., -1.],
    [-61., 4.],
    [-41., 21.],
    [-34., 31.],
    [-23., 36.],
    [-6., 54.],
    [0., 60.],
    [12., 54.],
    [35., 44.],
    [48., 38.],
    [62., 38.],
    [68., 28.],
    [69., 12.],
    [70., -6.],
    [64., -28.],
    [52., -45.],
    [41., -53.],
    [17., -62.],
    [8., -57.],
];
/// Its round towers.
const TOWERS: [[f32; 2]; 5] = [
    [-48., -54.],
    [-66., -2.],
    [-33., 33.],
    [64., 36.],
    [17., -60.],
];
/// The north gate and the south one: the middle and how it lies.
const GATES: [[f32; 3]; 2] = [[-18., -56., 0.], [2., 59., -0.44]];

/// The houses: the middle, the long side's turn in degrees, and the two sides.
const HOUSES: [[f32; 5]; 80] = [
    [-63., -4., -66., 11.6, 8.9],
    [-58., -13., -69., 7.2, 6.1],
    [-54., -18., -159., 8.6, 5.7],
    [-52., -25., -69., 10.0, 8.2],
    [-51., 2., -54., 12.8, 8.0],
    [-49., -31., -174., 9.3, 4.6],
    [-47., -8., -144., 6.6, 3.8],
    [-45., -54., -60., 6.0, 6.0],
    [-44., -3., -129., 4.8, 4.8],
    [-43., -51., 0., 7.5, 5.8],
    [-43., -19., -57., 10.7, 5.3],
    [-41., 17., -138., 6.3, 5.4],
    [-40., -13., -54., 9.2, 5.5],
    [-39., 6., -123., 8.6, 8.6],
    [-38., -36., -177., 14.4, 6.7],
    [-36., -43., -177., 12.6, 7.7],
    [-36., 13., -33., 8.9, 5.4],
    [-35., -10., -54., 6.4, 4.6],
    [-33., -50., -3., 9.4, 8.5],
    [-33., 20., -42., 11.2, 8.0],
    [-33., 26., -120., 8.0, 7.2],
    [-32., -7., -39., 7.5, 4.7],
    [-30., -15., -51., 7.5, 6.5],
    [-29., -2., -33., 7.0, 5.0],
    [-26., 2., -30., 9.5, 4.7],
    [-25., 29., -42., 10.6, 7.7],
    [-23., -44., -87., 6.0, 5.0],
    [-23., -35., -90., 10.5, 5.7],
    [-23., 6., -27., 8.1, 4.1],
    [-22., -6., -30., 8.7, 4.8],
    [-19., 9., -24., 10.7, 5.3],
    [-18., 0., -117., 8.7, 6.1],
    [-18., 36., -135., 10.1, 7.5],
    [-17., -37., -90., 16.5, 7.0],
    [-17., 13., -18., 9.6, 3.8],
    [-16., -26., -24., 7.6, 4.7],
    [-15., 18., -15., 9.2, 5.5],
    [-13., -3., -105., 10.3, 6.0],
    [-13., 24., -15., 7.7, 6.7],
    [-11., 42., -48., 7.7, 6.7],
    [-8., -53., -174., 12.8, 7.2],
    [-8., -26., -114., 7.2, 3.2],
    [-8., -18., -27., 11.6, 5.8],
    [-8., -7., -102., 6.7, 5.8],
    [-7., -46., -78., 5.9, 4.9],
    [-7., 14., -102., 8.1, 7.3],
    [-6., -33., -117., 11.6, 5.3],
    [-5., 22., -12., 7.2, 7.2],
    [-5., 34., -111., 7.7, 4.8],
    [-4., 50., -138., 12.9, 5.5],
    [-3., -45., -78., 5.8, 4.8],
    [-1., -5., -93., 11.0, 6.4],
    [1., -20., -117., 13.4, 5.0],
    [2., 40., -111., 7.7, 5.2],
    [5., -24., -9., 5.9, 3.9],
    [7., -48., -84., 14.6, 12.1],
    [7., -17., -108., 7.8, 5.9],
    [7., 52., -111., 6.2, 6.2],
    [11., 2., -108., 6.6, 5.6],
    [13., -28., -99., 9.1, 7.5],
    [14., 49., -111., 7.7, 6.7],
    [18., -26., -99., 8.7, 5.2],
    [18., -8., -24., 7.5, 5.6],
    [18., 12., -27., 7.3, 6.4],
    [19., -49., -81., 19.2, 14.4],
    [21., 3., -18., 5.9, 4.9],
    [22., 23., -108., 14.1, 7.5],
    [24., -10., -105., 6.5, 4.6],
    [25., -19., -9., 6.7, 5.8],
    [25., 43., -24., 16.4, 9.1],
    [28., -45., -111., 8.3, 6.6],
    [29., -11., -6., 7.1, 6.2],
    [30., -5., -6., 5.5, 4.6],
    [31., 11., -90., 7.7, 6.7],
    [33., 5., -81., 5.9, 4.9],
    [33., 29., -27., 9.6, 5.6],
    [34., -35., -87., 5.6, 3.7],
    [38., -56., -153., 4.9, 4.1],
    [39., -35., -90., 5.5, 5.5],
    [42., -17., -177., 9.5, 8.6],
];

pub(super) fn village(s: &mut Site) {
    let walled = s.phase != Some("castle");
    s.block(LANE, [0., 0., 132., 106.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        castle(s, walled);
        church(s);
        if walled {
            wall(s);
        }
    });
    for (i, house) in HOUSES.into_iter().enumerate() {
        // Before the wall only the lanes under the castle were built up.
        let [x, z, ..] = house;
        if walled || (Vec2::new(x, z) - Vec2::new(40., 0.)).length() < 34. {
            cottage(s, house, i);
        }
    }
}

/// A house of stone under thick stone slates, some with an outside stair to the door over the sheep.
fn cottage(s: &mut Site, [x, z, turn, l, w]: [f32; 5], i: usize) {
    s.placed(Vec2::new(x, z), turn.to_radians(), |s| {
        let high = 4.6 + 0.8 * (i * 7 % 4) as f32;
        let c = if i.is_multiple_of(3) { GREY } else { LIME };
        s.block(c, [0., 0., l, w], 0., high);
        let roof = if i % 4 == 1 { TILE } else { LAUZE };
        s.ridged(roof, [0., 0., l + 0.5, w + 0.5], high, 0.36 * w);
        if !s.near() {
            return;
        }
        s.block(GREY, [0.32 * l, 0., 0.8, 0.8], high, high + 0.36 * w + 1.1);
        for side in [-1., 1.] {
            let out = Vec2::new(0., side);
            let z = 0.5 * w * side;
            s.light(
                OAK,
                Vec3::new(-0.22 * l, LOW, z),
                out,
                [1.3, 2.1],
                i.is_multiple_of(2),
            );
            for k in 0..2 {
                let x = l * (0.1 + 0.24 * k as f32);
                s.light(
                    DARK,
                    Vec3::new(x - 0.12 * l, high - 1.6, z),
                    out,
                    [0.7, 1.],
                    false,
                );
            }
        }
        if i % 6 == 2 && l > 8. {
            for k in 0..s.steps(6, 4, 0) {
                let t = k as f32 / s.steps(6, 4, 1) as f32;
                s.block(
                    GREY,
                    [-0.4 * l + 0.5 * l * t, 0.5 * w + 0.5, 0.1 * l, 1.],
                    0.,
                    0.9 + 1.8 * t,
                );
            }
        }
    });
}

/// The castle: a tall plain block on the highest rock, which lost its two top floors later.
fn castle(s: &mut Site, old: bool) {
    s.block(GREY, [58., 6., 34., 52.], 0., 3.4);
    s.placed(Vec2::new(64., 5.), 0.31, |s| {
        let top = 3.4 + if s.phase == Some("now") { 12.6 } else { 19.6 };
        s.block(LIME, [0., 0., 11., 20.], 0., top);
        s.block(LIME, [-8., 5., 6., 9.], 0., 9.4);
        for side in [-1., 1.] {
            s.block(GREY, [side * 5.4, -9.4, 1.6, 1.8], 0., top - 1.);
            s.block(GREY, [side * 5.4, 9.4, 1.6, 1.8], 0., top - 1.);
            for (i, y) in [7.4, 11.8, 16.2].into_iter().enumerate() {
                for k in 0..3 {
                    if y + 2. < top {
                        let at = Vec3::new(side * 5.5, y, 5. * (k as f32 - 1.) + (i % 2) as f32);
                        s.light(DARK, at, Vec2::X * side, [0.7, 1.7], i > 0);
                    }
                }
            }
        }
        if s.phase == Some("now") {
            s.block(GREY, [-3., -6., 4.8, 7.6], top, top + 1.5);
        } else {
            for i in 0..s.steps(7, 7, 0) {
                for side in [-1., 1.] {
                    s.block(
                        LIME,
                        [side * 5., -9. + 3. * i as f32, 1., 1.5],
                        top,
                        top + 1.2,
                    );
                }
            }
        }
    });
    if old {
        s.block(GREY, [46., 18., 6., 1.4], 3.3, 6.2);
    }
}

/// The church beside it, with a square tower that also kept watch.
fn church(s: &mut Site) {
    s.placed(Vec2::new(58., -31.), -0.26, |s| {
        s.block(LIME, [0., 0., 25., 8.6], 0., 11.);
        s.ridged(LAUZE, [0., 0., 25.6, 9.4], 11., 3.4);
        s.block(LIME, [-8.6, 0., 6.4, 7.4], 0., 17.6);
        s.taper(LAUZE, [-8.6, 0., 7., 8.], 17.6, 19.2, [0.4, 0.4]);
        for side in [-1., 1.] {
            let out = Vec2::new(0., side);
            for i in 0..4 {
                let x = -3.4 + 4.4 * i as f32;
                s.block(GREY, [x + 2.2, side * 4.7, 1.1, 1.3], 0., 9.);
                s.light(DARK, Vec3::new(x, 5.4, side * 4.3), out, [0.8, 2.8], true);
            }
            s.light(
                DARK,
                Vec3::new(-8.6, 13.4, side * 3.7),
                out,
                [1.6, 2.6],
                true,
            );
        }
        s.light(
            OAK,
            Vec3::new(-12.5, LOW + 2.7, 0.),
            Vec2::NEG_X,
            [1.7, 3.],
            true,
        );
    });
    // Gravestones with a round head, as the Hospitallers cut them.
    for i in 0..s.steps(10, 6, 0) {
        let p = Vec2::new(58. + 3. * (i % 4) as f32, -21. + 2.6 * (i / 4) as f32);
        s.block(GREY, [p.x, p.y, 0.34, 0.26], 3.3, 4.2);
        s.rod(
            GREY,
            point(p, 4.4) - Vec3::Z * 0.12,
            point(p, 4.4) + Vec3::Z * 0.12,
            0.38,
        );
    }
}

fn wall(s: &mut Site) {
    for i in 0..WALL.len() {
        let (a, b) = (Vec2::from(WALL[i]), Vec2::from(WALL[(i + 1) % WALL.len()]));
        let (mid, way) = (0.5 * (a + b), b - a);
        // The gates stand in two of the runs, and leave their own gaps.
        if GATES
            .iter()
            .any(|g| mid.distance(Vec2::new(g[0], g[1])) < 4.5)
        {
            continue;
        }
        let long = way.length() + 0.9;
        s.placed(mid, way.to_angle(), |s| {
            s.block(LIME, [0., 0., long, 1.7], 0., WALK);
            // The parapet stands on the outside.
            s.block(LIME, [0., -0.6, long, 0.5], WALK, WALK + 1.7);
            for k in 0..s.steps((long / 4.) as usize, 0, 0) {
                let x = -0.5 * long + 4. * (k as f32 + 0.6);
                s.light(
                    DARK,
                    Vec3::new(x, WALK + 0.4, -0.86),
                    Vec2::NEG_Y,
                    [0.14, 0.9],
                    false,
                );
                s.light(
                    DARK,
                    Vec3::new(x, 3.4, -0.86),
                    Vec2::NEG_Y,
                    [0.14, 1.2],
                    false,
                );
            }
        });
    }
    for [x, z] in TOWERS {
        let n = s.steps(16, 10, 7);
        s.post(
            LIME,
            Vec2::new(x, z),
            &[(4.2, 0.), (3.8, 1.4), (3.7, 12.6), (4., 12.9), (4., 14.6)],
            n,
        );
        let out = Vec2::new(x, z).normalize();
        for y in [4., 8.6] {
            s.light(
                DARK,
                point(Vec2::new(x, z) + out * 3.8, y),
                out,
                [0.18, 1.3],
                false,
            );
        }
    }
    for (i, [x, z, turn]) in GATES.into_iter().enumerate() {
        s.placed(Vec2::new(x, z), turn, |s| {
            gate(s, if i == 0 { 16.4 } else { 12.4 })
        });
    }
}

/// A square gate tower on a pointed arch that anybody can walk (or fly) through.
fn gate(s: &mut Site, top: f32) {
    for side in [-1., 1.] {
        s.block(LIME, [side * 2.7, 0., 2.4, 6.], 0., 4.6);
        s.block(LIME, [side * 5., 0., 2.8, 1.7], 0., WALK);
        for z in [-1., 1.] {
            let web = [
                Vec3::new(side * 1.6, 3.1, z * 3.02),
                Vec3::new(side * 1.6, 4.65, z * 3.02),
                Vec3::new(0., 4.65, z * 3.02),
            ];
            face(s.m.part(LIME), &web, Vec3::Z * z);
        }
    }
    s.block(LIME, [0., 0., 7.8, 6.], 4.6, top);
    s.taper(LAUZE, [0., 0., 8.4, 6.6], top, top + 1.7, [3., 0.4]);
    for out in [Vec2::Y, Vec2::NEG_Y] {
        s.light(DARK, point(out * 3., 8.), out, [1.3, 1.8], false);
        s.light(
            DARK,
            point(out * 3. + Vec2::X * 2., top - 3.4),
            out,
            [0.7, 1.1],
            false,
        );
        for x in [-0.9, 0.9] {
            s.block(GREY, [x, out.y * 3.3, 0.4, 0.8], top - 5.4, top - 4.2);
        }
    }
}
