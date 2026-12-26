//! Copan: the kings' hill of temples over the river, the ball court, and the great plaza with its
//! carved stones. `+x` runs east and `+z` south.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(-25., 143.5),
    yaw: 90.,
};
/// The floors of the western and the eastern court.
const WEST: f32 = 9.;
const EAST: f32 = 12.;
/// The carved stones, and their heights.
const STONES: [([f32; 2], f32); 9] = [
    ([-49.8, 374.6], 3.6),
    ([-52.8, 340.6], 3.7),
    ([-34.8, 341.6], 3.5),
    ([-70.8, 337.6], 3.5),
    ([-68.8, 327.6], 3.3),
    ([-59.8, 326.6], 3.6),
    ([-34.8, 314.6], 3.8),
    ([-25.8, 312.6], 3.4),
    ([-58.8, 255.6], 3.6),
];
/// The stone houses south of the hill: easts and norths.
const HOUSES: [[f32; 4]; 9] = [
    [-63., -43., -76., -58.],
    [-78., -60., -102., -72.],
    [-50., -24., -110., -92.],
    [-14., -4., -140., -98.],
    [15., 25., -124., -102.],
    [0., 14., -111., -104.],
    [26., 56., -97., -81.],
    [58., 72., -80., -56.],
    [32., 58., -124., -112.],
];

pub(super) fn city(s: &mut Site) {
    match s.phase {
        Some("early") => founders(s),
        Some("rosalila") => s.with_finish(Finish::Stone, |s| {
            hill(s, Look::Rosalila);
            square(s, Look::Rosalila);
        }),
        Some("court") => s.with_finish(Finish::Stone, |s| {
            hill(s, Look::Whole);
            square(s, Look::Whole);
        }),
        Some("wild") => {
            hill(s, Look::Wild);
            square(s, Look::Wild);
            let all = PLAN.span([-140., 90.], [-120., 405.]);
            s.forest(all, 150, [11., 24.], height);
        }
        phase => s.with_finish(Finish::Stone, |s| {
            let look = if phase == Some("now") {
                Look::Dug
            } else {
                Look::Bare
            };
            hill(s, look);
            square(s, look);
            if look == Look::Dug {
                // The great trees the diggers left standing.
                for (i, [e, n]) in [
                    [-84., 134.],
                    [-100., 246.],
                    [40., 250.],
                    [-120., 140.],
                    [56., 330.],
                ]
                .into_iter()
                .enumerate()
                {
                    s.tree(PLAN.at(e, n), 0., 17. + 6. * spread(i + 3));
                }
            }
        }),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Rosalila,
    Whole,
    Bare,
    Wild,
    Dug,
}

impl Look {
    fn stone(self) -> Colour {
        match self {
            Look::Rosalila | Look::Whole => CREAM,
            Look::Wild => OVERGROWN,
            Look::Bare | Look::Dug => TUFF,
        }
    }

    fn whole(self) -> bool {
        matches!(self, Look::Rosalila | Look::Whole)
    }
}

/// How high the ground stands under a tree, or nothing where the slopes are too steep for one.
fn height(p: Vec2) -> Option<f32> {
    let flat = |e: [f32; 2], n: [f32; 2]| {
        let [x, z, l, w] = PLAN.span(e, n);
        (p.x - x).abs() < 0.5 * l && (p.y - z).abs() < 0.5 * w
    };
    if flat([-68., -20.], [2., 72.]) {
        Some(WEST)
    } else if flat([30., 56.], [52., 92.]) {
        Some(EAST)
    } else if flat([-88., -14.], [80., 100.]) {
        Some(15.)
    } else if flat([-98., 92.], [-56., 192.]) || flat([-54., 12.], [174., 246.]) {
        None
    } else {
        Some(0.)
    }
}

/// The first king's red temple and the clay houses about it.
fn founders(s: &mut Site) {
    let mid = PLAN.span([8., 28.], [20., 34.]);
    s.with_finish(Finish::Plaster, |s| {
        s.tiers(STUCCO_RED, mid, [0., 3.2], 2, [16., 10.]);
        let [x, z, ..] = mid;
        s.flight(CREAM, Vec2::new(x - 7., z), Side::West, [0., 3.2], [6., 5.]);
        s.temple(STUCCO_RED, [x, z, 12., 7.], Side::West, [3.2, 6.], 0.);
        let north = PLAN.span([0., 14.], [66., 80.]);
        s.tiers(CREAM, north, [0., 2.2], 2, [11., 11.]);
        s.temple(
            STUCCO_RED,
            [north[0], north[1], 9., 8.],
            Side::South,
            [2.2, 5.],
            0.,
        );
    });
    for (i, [e, n]) in [
        [-30., 40.],
        [-44., 22.],
        [-20., 4.],
        [44., 44.],
        [50., 16.],
        [-38., 70.],
        [-60., 50.],
        [30., -14.],
        [-6., -24.],
        [-56., 0.],
    ]
    .into_iter()
    .enumerate()
    {
        let p = PLAN.at(e, n);
        let long = 6. + 3. * spread(i + 2);
        s.block(EARTH, [p.x, p.y, long + 1.6, 5.6], 0., 0.65);
        s.room(
            CREAM,
            [p.x, p.y, long, 4.],
            0.4,
            [0.65, 2.7],
            [[0., 0.], [0., 0.], [0., 0.], [1.2, 1.8]],
        );
        s.thatched([p.x, p.y, long + 1.4, 5.4], [2.6, 2.6]);
    }
}

/// The great platform and all that stands on it.
fn hill(s: &mut Site, look: Look) {
    let c = look.stone();
    let red = if look.whole() { STUCCO_RED } else { c };
    let solid = |s: &mut Site, e: [f32; 2], n: [f32; 2], lo: f32, hi: f32, k: usize| {
        let at = PLAN.span(e, n);
        let step = 0.45 * (hi - lo);
        s.tiers(c, at, [lo, hi], k, [at[2] - step, at[3] - step]);
    };
    // The floors of the courts, on the fill of four centuries.
    solid(s, [-92., -8.], [-52., 78.], 0., WEST, 3);
    solid(s, [-10., 80.], [-52., 140.], 0., EAST, 4);
    if matches!(look, Look::Bare | Look::Dug) {
        // Grass over the floors of the courts.
        s.block(
            GRASS,
            PLAN.span([-68., -20.], [-12., 74.]),
            WEST,
            WEST + 0.12,
        );
        s.block(GRASS, PLAN.span([28., 56.], [48., 100.]), EAST, EAST + 0.12);
    }
    // Round the courts: the south range, the house of mats' side, the east and the west.
    solid(s, [-84., 74.], [-50., -14.], WEST, EAST + 1.4, 2);
    solid(s, [-78., -42.], [17., 48.], WEST, 14.5, 3);
    solid(s, [52., 74.], [-12., 46.], EAST, 15.6, 3);
    solid(s, [4., 27.], [52., 108.], EAST, 16.4, 3);
    solid(s, [16., 86.], [102., 146.], EAST - 6., 17., 4);

    eleven(s, look);
    sixteen(s, look);
    stairway(s, look);

    // The temple whose door was the mouth of a mountain, north of the eastern court.
    let [x, z, ..] = PLAN.span([33., 64.], [112., 130.]);
    s.flight(
        c,
        Vec2::new(x, z + 11.),
        Side::South,
        [EAST, 17.],
        [9., 14.],
    );
    match look {
        Look::Rosalila => {}
        Look::Whole => {
            s.block(CREAM, [x, z, 32., 19.], 17., 18.4);
            s.temple(STUCCO_RED, [x, z, 28., 13.], Side::South, [18.4, 8.], 0.);
        }
        Look::Wild => s.taper(c, [x, z, 30., 17.], 17., 20.6, [18., 7.]),
        _ => s.temple_left(c, [x, z, 28., 13.], 17., 2.4),
    }
    // Small temples on the south and east ranges.
    for ([e0, e1], [n0, n1], lo, front) in [
        ([54., 70.], [12., 40.], 15.6, Side::West),
        ([56., 70.], [-10., 4.], 15.6, Side::West),
        ([14., 32.], [-42., -28.], 13.4, Side::North),
        ([-72., -50.], [24., 42.], 14.5, Side::East),
    ] {
        let at = PLAN.span([e0, e1], [n0, n1]);
        if look.whole() {
            s.temple(red, at, front, [lo, 6.4], 0.);
        } else if look != Look::Wild {
            s.temple_left(c, at, lo, 1.8);
        }
    }
    for (i, [e0, e1, n0, n1]) in HOUSES.into_iter().enumerate() {
        let at = PLAN.span([e0, e1], [n0, n1]);
        let [x, z, l, w] = at;
        if look == Look::Rosalila && i > 4 {
            continue;
        }
        let top = if look == Look::Wild { 2.6 } else { 2. };
        s.taper(c, at, 0., top, [l - 1.4, w - 1.4]);
        let inner = [x, z, l - 3.4, w - 3.4];
        if look.whole() {
            let front = if l > w { Side::South } else { Side::East };
            s.temple(red, inner, front, [2., 5.2], 0.);
        } else if look != Look::Wild {
            s.temple_left(c, inner, 2., 1.6);
        }
    }
}

/// The temple the sixteenth king built over his forefather's tomb, above the plaza's south end.
fn eleven(s: &mut Site, look: Look) {
    let c = look.stone();
    let at = PLAN.span([-94., 8.], [76., 110.]);
    s.tiers(c, at, [0., 15.], 5, [100., 30.]);
    let [x, z, ..] = PLAN.span([-94., 8.], [106., 132.]);
    // Steps the whole width of the hill, where a crowd could sit.
    s.climb(
        c,
        Vec3::new(x, 0., z + -12.),
        Vec3::new(x, 14.6, z + 12.),
        98.,
        0.,
    );
    let [x, z, l, w] = PLAN.span([-62., -14.], [79., 101.]);
    if look == Look::Wild {
        s.taper(c, [x, z, l, w], 15., 21., [26., 8.]);
    } else if !look.whole() {
        s.tiers(c, [x, z, l, w], [15., 18.], 2, [l - 4., w - 4.]);
        s.temple_left(c, [x, z, l - 10., w - 7.], 18., 3.);
    }
}

/// The tallest pyramid, which grew over the first king's grave.
fn sixteen(s: &mut Site, look: Look) {
    let c = look.stone();
    let [x, z, l, w] = PLAN.span([-10., 46.], [-1., 50.]);
    let top = match look {
        Look::Rosalila => 13.,
        Look::Whole => 24.,
        _ => 29.,
    };
    if look == Look::Rosalila {
        // Rosalila: three storeys of red stucco, with the sun's great faces.
        s.tiers(CREAM, [x, z, 34., 28.], [WEST, top], 2, [28., 20.]);
        s.flight(
            CREAM,
            Vec2::new(x - 13., z),
            Side::West,
            [WEST, top],
            [6., 8.],
        );
        s.temple(STUCCO_RED, [x, z, 18.5, 12.5], Side::West, [top, 6.6], 0.);
        s.block(STUCCO_RED, [x, z, 13., 9.], top + 6.6, top + 10.2);
        s.block(STUCCO_RED, [x, z, 8., 3.], top + 10.2, top + 12.9);
        for side in [-1., 1.] {
            for u in [-5., 0., 5.] {
                let at = Vec3::new(x + u, top + 5.2, z + side * 6.4);
                s.block(CREAM, [at.x, at.z, 2.6, 0.9], at.y - 1.1, at.y + 1.1);
            }
        }
        return;
    }
    s.tiers(c, [x, z, l, w], [WEST, top], 7, [16., 13.]);
    s.flight(c, Vec2::new(x - 7., z), Side::West, [WEST, top], [23., 14.]);
    match look {
        Look::Whole => s.temple(STUCCO_RED, [x, z, 13., 10.], Side::West, [top, 6.], 3.),
        Look::Wild => s.taper(c, [x, z, 15., 12.], top, top + 2., [5., 4.]),
        _ => s.temple_left(c, [x, z, 13., 10.], top, 1.4),
    }
}

/// The pyramid with the longest writing of the Maya up its western stair.
fn stairway(s: &mut Site, look: Look) {
    let c = look.stone();
    let [x, z, l, w] = PLAN.span([0., 54.], [132., 187.]);
    let top = if look == Look::Rosalila { 9. } else { 17. };
    s.tiers(c, [x, z, l, w], [0., top], 6, [26., 24.]);
    let head = Vec2::new(x - 11., z);
    s.flight(c, head, Side::West, [0., top], [20., 10.]);
    let glyphs = if look == Look::Wild { c } else { GREY_LIME };
    if look != Look::Rosalila {
        for side in [-1., 1.] {
            let a = Vec2::new(head.x - 20., z + side * 6.);
            s.climb(
                glyphs,
                point(a, 0.9),
                point(head + Vec2::Y * side * 6., top + 0.9),
                1.6,
                0.,
            );
        }
        if look != Look::Wild && s.near() {
            // A lord sits on every twelfth step.
            for i in 0..5 {
                let t = (i as f32 + 0.7) / 5.4;
                let lo = top * t + 0.4;
                s.figure(glyphs, Vec2::new(head.x - 20. * (1. - t), z), lo, 1.9);
            }
        }
    }
    match look {
        Look::Rosalila | Look::Whole => {
            s.temple(STUCCO_RED, [x, z, 18., 14.], Side::West, [top, 8.], 0.);
        }
        Look::Wild => s.taper(c, [x, z, 22., 18.], top, top + 2.5, [8., 6.]),
        Look::Bare => s.temple_left(c, [x, z, 18., 14.], top, 2.),
        Look::Dug => {
            s.temple_left(c, [x, z, 18., 14.], top, 1.);
            // A cloth roof keeps the rain off the writing.
            let (lo, hi) = (3.6, top + 3.6);
            let (a, b) = (head.x - 21., head.x + 1.);
            for side in [-1., 1.] {
                let v = z + side * 8.2;
                for (u, y) in [(a, lo), (b, hi)] {
                    let foot = if u == a { 0. } else { top };
                    s.beam(TIMBER, Vec3::new(u, foot, v), Vec3::new(u, y, v), 0.12);
                }
            }
            let quad = [(a, lo, -8.4), (a, lo, 8.4), (b, hi, 8.4), (b, hi, -8.4)]
                .map(|(u, y, v)| Vec3::new(u, y, z + v));
            for up in [Vec3::Y, Vec3::NEG_Y] {
                face(s.m.part(LIMEWASH), &quad, up);
            }
        }
    }
}

/// The great plaza: seats of steps round it, the ball court, a small pyramid and the kings' stones.
fn square(s: &mut Site, look: Look) {
    let c = look.stone();
    let steps = |s: &mut Site, e: [f32; 2], n: [f32; 2], h: f32| {
        let at = PLAN.span(e, n);
        s.tiers(
            c,
            at,
            [0., h],
            4,
            [(at[2] - 10.).max(5.), (at[3] - 10.).max(5.)],
        );
    };
    if look != Look::Rosalila {
        steps(s, [-131., -113.], [299., 390.], 4.2);
        steps(s, [-128., -4.], [391., 407.], 4.2);
        steps(s, [-17., 0.], [308., 392.], 4.2);
        steps(s, [-8., 26.], [301., 309.], 3.);
        steps(s, [-126., -106.], [200., 262.], 3.4);
        // The pyramid in the middle, with a stair on each side.
        let [x, z, ..] = PLAN.span([-72., -50.], [287., 310.]);
        s.tiers(c, [x, z, 21., 21.], [0., 6.6], 5, [8., 8.]);
        for side in [Side::West, Side::East, Side::North, Side::South] {
            let head = Vec2::new(x, z) + side.out() * 3.8;
            s.flight(c, head, side, [0., 6.6], [7.4, 4.]);
        }
    }
    // The ball court: two sloping benches with a house on each bank.
    let early = look == Look::Rosalila;
    for (i, (e, inner)) in [([-49., -21.], 1.), ([-11., 10.], -1.)]
        .into_iter()
        .enumerate()
    {
        let n = if i == 0 { [178., 210.] } else { [180., 210.] };
        let [x, z, l, w] = PLAN.span(e, n);
        let h = if early { 2.6 } else { 4.4 };
        s.taper(c, [x - inner * 3., z, l - 6., w], 0., h, [l - 8., w - 2.]);
        // The slope the ball ran on, toward the alley.
        let foot = x + inner * 0.5 * l;
        let profile = [
            Vec2::new(-7., 0.),
            Vec2::new(0., 0.),
            Vec2::new(0., 0.7),
            Vec2::new(-7., 0.7 + 0.5 * h),
        ]
        .map(|p| Vec2::new(inner * p.x, p.y));
        s.pierced(c, Vec3::new(foot, 0., z), Vec2::X, &profile, w - 2.);
        for k in 0..3 {
            let t = (k as f32 + 0.5) / 3.;
            s.m.collide(
                Vec3::new(foot - inner * 7. * t, 0.25 * h * t + 0.3, z),
                Vec3::new(2.4, 0.5 * h * t + 0.7, w - 2.),
            );
        }
        let house = [x - inner * 4., z, 11., w - 6.];
        match look {
            Look::Wild => s.taper(c, house, h, h + 1.6, [4., 12.]),
            Look::Bare | Look::Dug => s.temple_left(c, house, h, 1.7),
            _ => {
                let front = if inner > 0. { Side::East } else { Side::West };
                s.temple(STUCCO_RED, house, front, [h, 5.6], 0.);
                if s.near() {
                    // Scarlet macaws of stone over the doors.
                    for v in [-9., 0., 9.] {
                        let u = house[0] + inner * 5.8;
                        s.block(CREAM, [u, z + v, 0.7, 1.8], h + 1.9, h + 3.);
                    }
                }
            }
        }
    }
    if look == Look::Rosalila {
        return;
    }
    let at = PLAN.span([-34., 6.], [225., 243.]);
    s.tiers(c, at, [0., 3.], 3, [30., 10.]);
    let stone = if look.whole() { STUCCO_RED } else { GREY_LIME };
    for (i, ([e, n], h)) in STONES.into_iter().enumerate() {
        let p = PLAN.at(e, n);
        if look == Look::Bare && i % 4 == 1 || look == Look::Wild && i % 3 == 0 {
            // Some lie where they fell.
            s.block(stone, [p.x + 1.6, p.y, h, 1.], 0., 0.8);
            continue;
        }
        s.stela(stone, p, [1.15, 0.95], h);
        s.post(
            stone,
            p + Vec2::new(0., 2.6),
            &[(0.75, 0.), (0.85, 0.35), (0.7, 0.75)],
            s.steps(10, 8, 6),
        );
    }
}
