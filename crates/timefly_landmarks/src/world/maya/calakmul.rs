//! Calakmul: the great pyramid of the kings of the snake, with the plaza before it, and the lone
//! pyramid to its south-east. The city leans eleven degrees, and `+x` with it.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(24., 34.),
    yaw: 101.,
};

/// The buildings of the plaza: east, north, length, width, height, and the side their doors are on.
const PLAZA: [([f32; 2], [f32; 3], Side); 6] = [
    ([54., 97.], [28.7, 61.5, 9.], Side::West),
    ([-34., 123.], [23.9, 35.6, 8.], Side::East),
    ([-16., 39.], [17.4, 25.2, 4.], Side::North),
    ([18., 190.], [29.2, 25.6, 13.], Side::South),
    ([59., 197.], [18.5, 13.5, 4.], Side::South),
    ([125., -22.], [37.5, 44.4, 5.], Side::West),
];
/// Kings' stones in rows before the buildings: east and north.
const STONES: [[f32; 2]; 18] = [
    [-12., -8.],
    [-6., -9.],
    [0., -10.],
    [6., -11.],
    [12., -12.],
    [-28., -5.],
    [36., 118.],
    [35., 108.],
    [33., 98.],
    [31., 88.],
    [30., 78.],
    [-17., 113.],
    [-15., 123.],
    [-13., 133.],
    [-16., 58.],
    [-10., 57.],
    [14., 172.],
    [22., 170.],
];

pub(super) fn plaza(s: &mut Site) {
    let phase = s.phase;
    let wild = phase == Some("wild");
    let whole = matches!(phase, Some("first" | "whole"));
    let c = if wild {
        OVERGROWN
    } else if whole {
        CREAM
    } else {
        GREY_LIME
    };
    let mid = PLAN.at(-19., -73.);
    if phase == Some("first") {
        s.with_finish(Finish::Plaster, |s| first(s, mid));
        return;
    }
    s.with_finish(Finish::Stone, |s| {
        great(s, c, mid, whole, wild);
        for ([e, n], [l, w, h], front) in PLAZA {
            let p = PLAN.at(e, n);
            let at = [p.x, p.y, l, w];
            s.tiers(
                c,
                at,
                [0., h],
                if h > 6. { 5 } else { 2 },
                [0.62 * l, 0.62 * w],
            );
            let far = if matches!(front, Side::West | Side::East) {
                l
            } else {
                w
            };
            let head = p + front.out() * 0.31 * far;
            let across = 0.24 * (l + w - far) + 2.;
            s.flight(c, head, front, [0., h], [0.19 * far + 2., across]);
            let top = [p.x, p.y, 0.5 * l, 0.5 * w];
            if whole {
                s.temple(
                    STUCCO_RED,
                    top,
                    front,
                    [h, 6.],
                    if h > 12. { 3. } else { 0. },
                );
            } else if wild {
                s.taper(c, top, h, h + 2., [0.2 * l, 0.2 * w]);
            } else {
                s.temple_left(c, top, h, 1.7);
            }
        }
        let stone = if whole { CREAM } else { GREY_LIME };
        for (i, [e, n]) in STONES.into_iter().enumerate() {
            let p = PLAN.at(e, n);
            if !whole && i % 5 == 3 {
                s.block(stone, [p.x + 1.4, p.y, 2.8, 1.1], 0., 0.7);
            } else {
                s.stela(stone, p, [1.3, 0.6], 2.6 + 1.2 * spread(i));
            }
        }
    });
    if !whole {
        // The forest still stands in the plaza today.
        let [w, d] = [HALF.x, HALF.y];
        let n = if wild { 230 } else { 90 };
        s.forest([0., 0., 2. * w - 14., 2. * d - 14.], n, [13., 25.], |p| {
            let q = p - mid;
            let built = PLAZA.iter().any(|b| {
                let d = p - PLAN.at(b.0[0], b.0[1]);
                d.x.abs() < 0.5 * b.1[0] + 3. && d.y.abs() < 0.5 * b.1[1] + 3.
            });
            let clear = q.x.abs() > 62. || q.y.abs() > 62.;
            let front = q.x.abs() < 26. && q.y < 0.;
            (clear && !built && (wild || !front)).then_some(0.)
        });
    }
}

/// Half the length and width of the plaza that is drawn.
const HALF: Vec2 = Vec2::new(116., 172.);

/// The first pyramid: a wide platform with an arched passage and giant faces of stucco.
fn first(s: &mut Site, mid: Vec2) {
    let [x, z] = mid.to_array();
    s.tiers(STUCCO_RED, [x, z, 104., 96.], [0., 15.], 4, [92., 80.]);
    s.flight(
        CREAM,
        Vec2::new(x, z - 40.),
        Side::North,
        [0., 15.],
        [14., 16.],
    );
    for side in [-1., 1.] {
        // A face of a god, four metres high, on each side of the stair.
        let u = x + side * 20.;
        s.block(CREAM, [u, z - 48.4, 9., 2.4], 5., 9.);
        s.block(STUCCO_RED, [u, z - 49.8, 2., 1.], 5.8, 7.8);
        for e in [-2.6, 2.6] {
            s.block(STUCCO_RED, [u + e, z - 49.7, 1.6, 0.5], 7.2, 8.3);
        }
        s.temple(
            STUCCO_RED,
            [x + side * 26., z + 6., 16., 12.],
            Side::North,
            [15., 7.],
            0.,
        );
    }
    s.temple(
        STUCCO_RED,
        [x, z + 14., 22., 14.],
        Side::North,
        [15., 9.],
        3.,
    );
}

/// The pyramid as the kings of the snake left it: a mountain of steps with palaces on its shoulder.
fn great(s: &mut Site, c: Colour, mid: Vec2, whole: bool, wild: bool) {
    let [x, z] = mid.to_array();
    s.tiers(c, [x, z, 120., 120.], [0., 20.], 5, [96., 92.]);
    s.tiers(c, [x, z + 10., 78., 66.], [20., 43.], 6, [30., 22.]);
    // The front stands out in a broad stair with a tier of great masks at each side.
    s.tiers(c, [x, z - 42., 58., 34.], [0., 19.6], 5, [44., 20.]);
    s.flight(c, Vec2::new(x, z - 34.), Side::North, [0., 20.], [30., 22.]);
    s.flight(c, Vec2::new(x, z + 2.), Side::North, [20., 43.], [27., 14.]);
    for side in [-1., 1.] {
        for (v, y) in [(-58., 3.), (-54.8, 8.)] {
            let at = [x + side * 17., z + v, 7., 3.];
            if !wild {
                s.block(if whole { STUCCO_RED } else { c }, at, y, y + 3.6);
            }
        }
        // Palaces of many rooms along the shoulder.
        let shoulder = [x + side * 33., z - 34., 18., 9.];
        if whole {
            s.temple(STUCCO_RED, shoulder, Side::North, [20., 6.], 0.);
        } else if !wild {
            s.temple_left(c, shoulder, 19.4, 2.);
        }
    }
    let top = [x, z + 10., 22., 12.];
    if whole {
        s.temple(STUCCO_RED, top, Side::North, [43., 7.], 5.);
    } else if wild {
        s.taper(c, top, 43., 45., [8., 5.]);
    } else {
        s.block(c, [x, z + 10., 24., 15.], 43., 43.6);
        s.temple_left(c, top, 43.6, 0.9);
    }
}

/// The lone pyramid, a little higher over the forest because it stands on a rise.
pub(super) fn lone(s: &mut Site) {
    let phase = s.phase;
    let (whole, wild) = (phase == Some("whole"), phase == Some("wild"));
    let c = if wild {
        OVERGROWN
    } else if whole {
        CREAM
    } else {
        GREY_LIME
    };
    s.with_finish(Finish::Stone, |s| {
        s.tiers(c, [0., 0., 92., 84.], [0., 12.], 3, [76., 66.]);
        s.tiers(c, [4., 0., 68., 58.], [12., 44.], 8, [18., 16.]);
        s.flight(c, Vec2::new(-34., 0.), Side::West, [0., 12.], [12., 20.]);
        s.flight(c, Vec2::new(-4., 0.), Side::West, [12., 44.], [32., 12.]);
        let top = [4., 0., 12., 13.];
        match (whole, wild) {
            (true, _) => s.temple(STUCCO_RED, top, Side::West, [44., 6.], 4.),
            (_, true) => s.taper(c, top, 44., 47., [4., 4.]),
            _ => {
                s.block(c, [4., 0., 14., 14.6], 44., 45.);
                s.temple_left(c, top, 45., 2.);
            }
        }
        for (i, z) in [-15., -9., 9., 15.].into_iter().enumerate() {
            s.stela(
                if whole { CREAM } else { GREY_LIME },
                Vec2::new(-49., z),
                [1.3, 0.6],
                2.8 + 0.8 * spread(i + 3),
            );
        }
    });
    if wild {
        s.forest([0., 0., 104., 92.], 60, [12., 22.], |p| {
            (p.x.abs() > 47. || p.y.abs() > 43.).then_some(0.)
        });
    }
}
