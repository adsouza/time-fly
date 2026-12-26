//! Quirigua: the longest plaza of the Maya, with the tallest stones they ever raised, and the
//! kings' court at its south end. `+x` runs east and `+z` south.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(-7.5, 168.5),
    yaw: 90.,
};
const SANDSTONE: Colour = [178, 136, 110];
/// The carved stones of the plaza from north to south, with their heights above the grass.
const STONES: [([f32; 2], f32); 9] = [
    ([-32., 398.], 4.),
    ([-23., 403.], 4.),
    ([3., 403.], 6.),
    ([7., 336.], 7.3),
    ([-1., 325.], 7.6),
    ([-57., 195.], 3.4),
    ([-6., 158.], 3.5),
    ([-6., 129.], 4.),
    ([22., 130.], 5.),
];
const BEASTS: [([f32; 2], f32); 3] = [([-8., 319.], 2.), ([-20., 51.], 2.), ([-29., 45.], 1.8)];
/// Long mounds down the eastern side: easts and norths.
const EASTERN: [[f32; 4]; 7] = [
    [76., 82., 281., 316.],
    [76., 84., 236., 273.],
    [78., 96., 196., 226.],
    [80., 87., 155., 177.],
    [67., 79., 118., 142.],
    [86., 104., 329., 363.],
    [98., 105., 388., 413.],
];

pub(super) fn city(s: &mut Site) {
    let phase = s.phase;
    let wild = phase == Some("wild");
    let whole = matches!(phase, Some("early" | "court"));
    let c = if wild {
        OVERGROWN
    } else if whole {
        CREAM
    } else {
        GREY_LIME
    };
    s.with_finish(Finish::Stone, |s| {
        palace(s, c, phase == Some("early"), whole, wild);
        if phase != Some("early") {
            mounds(s, c, whole, wild);
        }
        stones(s, whole, wild);
    });
    if matches!(phase, Some("roofs")) {
        for ([e, n], h) in STONES.into_iter().chain(BEASTS) {
            let p = PLAN.at(e, n);
            let lo = h + if h < 3. { 1.8 } else { 0.8 };
            s.shelter([p.x, p.y, 7.4, 6.4], [0., lo, 2.4]);
        }
    }
    if wild {
        let all = PLAN.span([-118., 104.], [-100., 436.]);
        s.forest(all, 170, [13., 27.], |p| {
            let [x, z, ..] = PLAN.span([-60., 52.], [-104., 72.]);
            let on_hill = (p.x - x).abs() < 60. && (p.y - z).abs() < 90.;
            (!on_hill).then_some(0.)
        });
        let court = PLAN.span([-6., 40.], [-66., -22.]);
        s.forest(court, 9, [12., 20.], |_| Some(1.4));
    }
}

/// The court of the kings, on its platform at the river's side.
fn palace(s: &mut Site, c: Colour, early: bool, whole: bool, wild: bool) {
    let k = if early { 0.6 } else { 1. };
    let range = |s: &mut Site, e: [f32; 2], n: [f32; 2], h: f32| {
        let at = PLAN.span(e, n);
        s.tiers(c, at, [0., h * k], 4, [at[2] - 8., at[3] - 8.]);
    };
    s.block(c, PLAN.span([-14., 46.], [-74., -14.]), 0., 1.4);
    range(s, [-54., -8.], [-76., 2.], 6.2);
    range(s, [-54., 48.], [-20., 12.], 7.);
    range(s, [32., 50.], [-74., -14.], 6.4);
    range(s, [-28., 52.], [-104., -72.], 8.);
    // Seats of steps toward the plaza, and down into the court.
    if !early {
        let [x, z, ..] = PLAN.span([-92., -6.], [6., 22.]);
        s.climb(
            c,
            Vec3::new(x, 0., z - 8.),
            Vec3::new(x, 6., z + 8.),
            84.,
            0.,
        );
    }
    for (head, side, wide) in [
        ([17., -20.], Side::South, 40.),
        ([-8., -44.], Side::East, 40.),
        ([16., -72.], Side::North, 34.),
    ] {
        let p = PLAN.at(head[0], head[1]);
        s.flight(c, p, side, [1.4, 6. * k], [7., wide]);
    }
    let houses = [
        ([-8., 14.], [-14., 2.], 7., Side::South),
        ([16., 47.], [-96., -83.], 8., Side::North),
        ([-28., -16.], [-70., -52.], 6.2, Side::East),
        ([-48., -36.], [-36., -18.], 6.2, Side::East),
        ([36., 46.], [-56., -30.], 6.4, Side::West),
    ];
    for (e, n, lo, front) in houses {
        let at = PLAN.span(e, n);
        let lo = lo * k;
        if wild {
            s.taper(c, at, lo, lo + 2.8, [0.5 * at[2], 0.5 * at[3]]);
        } else if whole {
            s.temple(STUCCO_RED, at, front, [lo, 6.], 0.);
        } else {
            s.temple_left(c, at, lo, 2.1);
        }
    }
}

/// The plaza's other buildings: a great mound by the court, a ball court and the northern platform.
fn mounds(s: &mut Site, c: Colour, whole: bool, wild: bool) {
    let hill = |s: &mut Site, e: [f32; 2], n: [f32; 2], h: f32, k: usize| {
        let at = PLAN.span(e, n);
        s.tiers(
            c,
            at,
            [0., h],
            k,
            [(at[2] - 2. * h).max(3.), (at[3] - 2. * h).max(3.)],
        );
    };
    hill(s, [-8., 46.], [16., 68.], 5., 3);
    hill(s, [6., 28.], [14., 44.], 9., 5);
    hill(s, [-93., -55.], [92., 128.], 8., 5);
    hill(s, [-44., 38.], [419., 440.], 7., 5);
    hill(s, [-124., -100.], [-2., 56.], 3., 2);
    for [e0, e1, n0, n1] in EASTERN {
        hill(s, [e0, e1], [n0, n1], 2.4, 2);
    }
    // The low platform of the northern stones.
    let mut floor = PLAN.span([-58., 42.], [318., 403.]);
    floor[3] = 85.;
    s.block(if wild { OVERGROWN } else { GRASS }, floor, 0., 0.62);
    // The ball court lies east and west.
    for (n, up) in [([22., 31.], -1.), ([37., 47.], 1.)] {
        let [x, z, l, w] = PLAN.span([-68., -45.], n);
        s.taper(c, [x, z, l, w], 0., 2.6, [l - 2., w - 4.]);
        if whole {
            s.temple(
                STUCCO_RED,
                [x, z, l - 5., w - 4.6],
                if up > 0. { Side::South } else { Side::North },
                [2.6, 4.6],
                0.,
            );
        }
    }
    if whole {
        let at = PLAN.span([-22., 16.], [424., 435.]);
        s.temple(STUCCO_RED, at, Side::South, [7., 6.], 0.);
    }
}

fn stones(s: &mut Site, whole: bool, wild: bool) {
    if whole {
        // Before the great stones: two small ones of the first kings.
        for ([e, n], h) in [([-30., 60.], 2.7), ([-50., 75.], 2.)] {
            s.stela(SANDSTONE, PLAN.at(e, n), [0.9, 0.7], h);
        }
        return;
    }
    for (i, ([e, n], h)) in STONES.into_iter().enumerate() {
        let p = PLAN.at(e, n);
        if wild && i == 4 {
            // The tallest leaned far over among the trees.
            s.beam(
                SANDSTONE,
                point(p, 0.),
                point(p + Vec2::new(2.4, 0.), h - 0.4),
                0.62,
            );
            continue;
        }
        s.stela(SANDSTONE, p, [1.35, 1.15], h);
    }
    for ([e, n], h) in BEASTS {
        s.beast(SANDSTONE, PLAN.at(e, n), 1.8, h);
    }
}
