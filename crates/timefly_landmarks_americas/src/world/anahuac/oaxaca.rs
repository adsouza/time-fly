//! Two towns of the valley of Oaxaca: Mitla's courts, their walls laid with mosaics of cut stone,
//! and Yagul's palace of six courts above its ball court.
use super::*;

/// Mitla's `+x` runs along the bearing of 102 degrees, and Yagul's along 115.
const MITLA: Plan = Plan {
    mid: Vec2::new(-2., -42.),
    yaw: 102.,
};
const YAGUL: Plan = Plan {
    mid: Vec2::new(-24., -48.),
    yaw: 115.,
};
const RED: Colour = [158, 54, 42];
const TUFF: Colour = [206, 192, 158];

/// How much of a hall stands.
#[derive(Clone, Copy, PartialEq)]
enum State {
    Whole,
    Roofless,
    Low,
}

pub(super) fn mitla(s: &mut Site) {
    let state = match s.phase {
        Some("whole") => State::Whole,
        _ => State::Roofless,
    };
    // The court of columns: its great hall on the north, with a small court of rooms behind.
    s.placed(MITLA.at(27., 3.5), 0., |s| {
        hall(s, state, [45.6, 10.6], 3);
        if s.full() || state == State::Roofless {
            for i in 0..6 {
                let p = Vec2::new(6. * (i as f32 - 2.5), 0.);
                s.post(TUFF, p, &[(0.5, 2.), (0.42, 5.8)], s.steps(12, 8, 5));
            }
        }
    });
    s.placed(MITLA.at(31., 20.5), 0., |s| {
        let [l, w] = [21., 19.5];
        s.taper(TUFF, [0., 0., l + 1.6, w + 1.6], 0., 2., [l + 0.4, w + 0.4]);
        for (at, turn, long) in [
            ([0., 7.2], 0., l),
            ([0., -7.2], PI, l),
            ([-8., 0.], -0.5 * PI, 9.6),
            ([8., 0.], 0.5 * PI, 9.6),
        ] {
            s.placed(at.into(), turn, |s| cell(s, state, [long, 4.6]));
        }
    });
    let halls = [
        ([46.5, -28.], [35., 5.6], 0.5 * PI),
        ([-4., -18.5], [35., 7.], -0.5 * PI),
        // The court of tombs.
        ([-26., -49.8], [34.6, 9.], 0.),
        ([-2.5, -85.], [54., 9.], 0.5 * PI),
        ([-34., -101.], [36., 7.], PI),
    ];
    for (i, ([e, n], size, turn)) in halls.into_iter().enumerate() {
        // The east and west halls of the first court are nearly gone.
        let left = if state == State::Whole || i >= 2 {
            state
        } else {
            State::Low
        };
        s.placed(MITLA.at(e, n), turn, |s| hall(s, left, size, 1));
    }
    let p = MITLA.at(19., -44.);
    s.block(TUFF, [p.x, p.y, 44., 3.4], 0., 1.1);
    let p = MITLA.at(24., -24.5);
    s.block(TUFF, [p.x, p.y, 8.2, 7.], 0., 1.2);
}

/// A long hall on a platform, `[l, w]` within its walls' outer faces, its doors toward `+z`.
fn hall(s: &mut Site, state: State, [l, w]: [f32; 2], doors: usize) {
    s.taper(TUFF, [0., 0., l + 3., w + 3.], 0., 2., [l + 1., w + 1.]);
    let foot = Vec3::new(0., 0., 0.5 * w + 4.4);
    s.climb(
        TUFF,
        foot,
        Vec3::new(0., 2., 0.5 * w + 0.5),
        12_f32.min(0.4 * l),
        0.,
    );
    if state == State::Low {
        s.rooms_left(TUFF, [0., 0., l, w], [2, 1], 1.1, [2., 0.8]);
        return;
    }
    let top = 6.4;
    let open: Vec<[f32; 3]> = (0..doors)
        .map(|i| [3.6 * (i as f32 - 0.5 * (doors as f32 - 1.)), 2.1, 2.5])
        .collect();
    s.gateway(
        TUFF,
        Vec2::new(0., 0.5 * w - 0.7),
        [2., top],
        [l, 1.4],
        &open,
    );
    s.block(TUFF, [0., 0.7 - 0.5 * w, l, 1.4], 2., top);
    for side in [-1., 1.] {
        s.block(TUFF, [side * (0.5 * l - 0.7), 0., 1.4, w - 2.8], 2., top);
    }
    let clear = 1.8 * doors as f32 + 1.2;
    let ends = [-0.5 * l + 0.8, 0.5 * l - 0.8];
    let front = Vec3::new(0., 2., 0.5 * w);
    for span in [[ends[0], -clear], [clear, ends[1]]] {
        frets(s, state, front, Vec2::Y, span);
    }
    frets(s, state, Vec3::new(0., 2., -0.5 * w), Vec2::NEG_Y, ends);
    for side in [-1., 1.] {
        let out = Vec2::X * side;
        frets(
            s,
            state,
            Vec3::new(side * 0.5 * l, 2., 0.),
            out,
            [0.8 - 0.5 * w, 0.5 * w - 0.8],
        );
    }
    roof(s, state, [l, w]);
}

/// The rooms about the small court behind: narrow, with a door toward `+z`.
fn cell(s: &mut Site, state: State, [l, w]: [f32; 2]) {
    let doors = [[0.; 2], [0.; 2], [0.; 2], [1.7, 2.2]];
    s.room(TUFF, [0., 0., l, w], 0.9, [2., 6.3], doors);
    let ends = [-0.5 * l + 0.4, 0.5 * l - 0.4];
    frets(s, state, Vec3::new(0., 2., -0.5 * w), Vec2::NEG_Y, ends);
    roof(s, state, [l, w]);
}

fn roof(s: &mut Site, state: State, [l, w]: [f32; 2]) {
    if state == State::Whole {
        s.block(RED, [0., 0., l + 0.7, w + 0.7], 6.4, 6.9);
        s.block(CREAM, [0., 0., l, w], 6.9, 7.2);
    }
}

/// Three bands of stepped frets along a wall that looks along `out`, in panels framed by plain
/// stone, from `a` to `b` along it.
fn frets(s: &mut Site, state: State, at: Vec3, out: Vec2, [a, b]: [f32; 2]) {
    let ground = if state == State::Whole { RED } else { SHADOWED };
    let panels = ((b - a) / 5.2).round().max(1.);
    let wide = (b - a) / panels;
    for i in 0..panels as usize {
        for j in 0..3 {
            let u = a + wide * i as f32 + 0.3;
            let y = 0.45 + 1.3 * j as f32;
            let end = u + wide - 0.6;
            let lie = |d: f32| at + point(out * d, 0.);
            s.patch(ground, lie(0.02), out, [u, end], [y, y + 1.]);
            if !s.full() {
                continue;
            }
            let units = ((end - u) / 1.1).floor().max(1.);
            let unit = (end - u) / units;
            for k in 0..units as usize {
                let v = u + unit * k as f32;
                let q = 0.2 * unit;
                // A stair of three steps, and the hook that turns back over it.
                for n in 0..3 {
                    let n = n as f32;
                    let step = [v + q * n, v + q * (n + 1.)];
                    s.patch(CREAM, lie(0.05), out, step, [y, y + 0.22 * (n + 1.)]);
                }
                s.patch(
                    CREAM,
                    lie(0.05),
                    out,
                    [v + 4. * q, v + 4.6 * q],
                    [y, y + 0.92],
                );
                s.patch(
                    CREAM,
                    lie(0.05),
                    out,
                    [v + q, v + 4. * q],
                    [y + 0.8, y + 0.92],
                );
            }
        }
    }
}

const SHADOWED: Colour = [150, 128, 98];

/// Yagul's mounds: east, north, length, width and height.
const MOUNDS: [([f32; 2], [f32; 3]); 4] = [
    ([-22., -102.], [30., 35., 5.]),
    ([24., -85.], [32., 19., 4.]),
    ([39., -120.], [26., 42., 4.6]),
    ([3., -134.], [31., 15., 3.6]),
];

pub(super) fn yagul(s: &mut Site) {
    let (palace, wall) = match s.phase {
        Some("early") => (None, CREAM),
        Some("whole") => (Some(State::Whole), CREAM),
        Some("ruined") => (Some(State::Low), GREY),
        _ => (Some(State::Roofless), GREY),
    };
    court(s, wall);
    for ([e, n], [l, w, h]) in MOUNDS {
        let p = YAGUL.at(e, n);
        if wall == GREY {
            s.taper(THORN, [p.x, p.y, l, w], 0., h, [0.5 * l, 0.5 * w]);
            continue;
        }
        s.taper(wall, [p.x, p.y, l, w], 0., 0.5 * h, [l - 2., w - 2.]);
        s.taper(
            wall,
            [p.x, p.y, l - 7., w - 5.],
            0.5 * h,
            h,
            [l - 9., w - 7.],
        );
        s.room(
            RED,
            [p.x, p.y, l - 14., (w - 10.).min(16.)],
            0.7,
            [h, h + 3.2],
            [[1.6, 2.2]; 4],
        );
        s.block(
            CREAM,
            [p.x, p.y, l - 13., (w - 9.).min(17.)],
            h + 3.2,
            h + 3.7,
        );
    }
    let p = YAGUL.at(16., -112.);
    s.block(wall, [p.x, p.y, 5., 5.], 0., 0.9);
    let Some(state) = palace else { return };
    let whole = state == State::Whole;
    let left = if whole {
        0.
    } else if state == State::Low {
        2.2
    } else {
        1.3
    };
    let ranges = |s: &mut Site, at: [f32; 4], deep: f32| {
        s.block(wall, at, 0., 0.7);
        if whole {
            s.yard_house(RED, at, deep, [0.7, 4.4]);
            return;
        }
        // The four ranges, open to the sky.
        let [x, z, l, w] = at;
        for side in [-1., 1.] {
            let z = z + side * 0.5 * (w - deep);
            s.rooms_left(GREY, [x, z, l, deep], [3, 1], 0.8, [0.7, left]);
            let x = x + side * 0.5 * (l - deep);
            s.rooms_left(
                GREY,
                [x, at[1], deep, w - 2. * deep],
                [1, 2],
                0.8,
                [0.7, left],
            );
        }
    };
    let mid = YAGUL.at(-10., 14.);
    for i in 0..6 {
        let x = mid.x + 21.2 * ((i % 3) as f32 - 1.);
        let z = mid.y + 27. * ((i / 3) as f32 - 0.5);
        ranges(s, [x, z, 20.6, 26.4], 4.6);
    }
    // The council's hall over its own court, with a street of mosaics behind it.
    s.placed(YAGUL.at(-60., -7.), 0., |s| {
        hall(s, state, [42., 8.4], 3);
    });
    let q = YAGUL.at(-79., -34.);
    for (x, z, l, w) in [(-20., 0., 7., 30.), (19.6, 0., 7., 30.), (0., 17., 40., 4.)] {
        let at = [q.x + x, q.y + z, l, w];
        s.taper(wall, at, 0., 1.8, [l - 1.2, w - 1.2]);
    }
}

/// The ball court: an alley 6 m wide and 47 m long between two sloping banks, wider at its ends.
fn court(s: &mut Site, c: Colour) {
    s.placed(YAGUL.at(-23., -58.5), -5_f32.to_radians(), |s| {
        for side in [-1., 1.] {
            s.taper(c, [0., side * 5.6, 30., 5.2], 0., 1.8, [30., 2.2]);
            s.block(c, [0., side * 10.4, 30., 5.6], 0., 2.7);
            s.block(c, [side * 24.4, 0., 2., 26.], 0., 1.8);
            for end in [-1., 1.] {
                s.block(c, [end * 19.2, side * 12., 8.4, 2.], 0., 1.8);
            }
        }
    });
}
