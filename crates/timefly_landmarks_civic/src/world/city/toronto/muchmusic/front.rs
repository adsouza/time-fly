//! The Gothic fronts of terracotta: tall bays of three lights between piers, which run up through
//! a parapet that steps up over each middle light.
use super::*;

/// What a bay has at the street.
#[derive(Clone, Copy)]
pub(super) enum Ground {
    /// Three lights like those over them, on a high base.
    Office,
    /// One pane from the pavement up, that slides away for a show, under a sign.
    Shop(Option<&'static str>),
    /// An arched door.
    Door,
}

/// How far the piers and the shafts between the lights stand out, and half a pier's breadth.
const PIER_OUT: f32 = 0.45;
const SHAFT_OUT: f32 = 0.24;
const HALF_PIER: f32 = 0.62;
const HALF_SHAFT: f32 = 0.12;
/// The windows of the third, fourth and fifth floors.
const UPPER: [[f32; 2]; 3] = [[10.9, 13.1], [14.2, 16.3], [17.4, 19.4]];
const SECOND: [f32; 2] = [6.1, 9.4];

/// One bay's lights along its front, and the shafts between them.
struct Bay {
    lights: [[f32; 2]; 3],
    shafts: [f32; 2],
}

impl Bay {
    fn new(from: f32, to: f32) -> Self {
        let [a, b] = [from + HALF_PIER, to - HALF_PIER];
        let shafts = [a + (b - a) * 0.28, b - (b - a) * 0.28];
        Self {
            lights: [
                [a, shafts[0] - HALF_SHAFT],
                [shafts[0] + HALF_SHAFT, shafts[1] - HALF_SHAFT],
                [shafts[1] + HALF_SHAFT, b],
            ],
            shafts,
        }
    }
    fn whole(&self) -> [f32; 2] {
        [self.lights[0][0], self.lights[2][1]]
    }
}

/// A front of five floors in `bays` bays.
pub(super) fn tall_front(
    s: &mut Site,
    wall: &Front,
    bays: usize,
    ground: impl Fn(usize) -> Ground,
) {
    wall.quad(s, TERRACOTTA, [0., wall.long], [0., ROOF], 0.03);
    let wide = wall.long / bays as f32;
    for i in 0..bays {
        let bay = Bay::new(wide * i as f32, wide * (i + 1) as f32);
        for floor in UPPER {
            lights(s, wall, &bay, floor, GREY_FRAME);
        }
        second_floor(s, wall, &bay);
        street_floor(s, wall, &bay, ground(i));
        parapet(s, wall, &bay);
        if s.near() {
            for [lo, hi] in [[13.2, 14.1], [16.4, 17.3], [19.5, 20.3]] {
                spandrel(s, wall, &bay, [lo, hi]);
            }
            for at in bay.shafts {
                shaft(s, wall, at, [STRING, 21.6]);
            }
        }
    }
    piers(s, wall, bays, 22.1);
    string_course(s, wall);
}

/// The wing of three floors on Richmond Street, which stops at the string course.
pub(super) fn low_front(s: &mut Site, wall: &Front, bays: usize) {
    wall.quad(s, TERRACOTTA, [0., wall.long], [0., LOW_ROOF], 0.03);
    let wide = wall.long / bays as f32;
    for i in 0..bays {
        let bay = Bay::new(wide * i as f32, wide * (i + 1) as f32);
        second_floor(s, wall, &bay);
        street_floor(s, wall, &bay, Ground::Office);
    }
    piers(s, wall, bays, 11.9);
    string_course(s, wall);
    wall.block(
        s,
        TERRACOTTA,
        [0., wall.long],
        [-0.3, 0.12],
        [LOW_ROOF - 0.4, 11.5],
    );
}

/// The panes of one floor, each with a rail across its middle.
fn lights(s: &mut Site, wall: &Front, bay: &Bay, [lo, hi]: [f32; 2], frame: Colour) {
    if s.lod == Lod::Far {
        s.skin(GLASS, |s, c| wall.quad(s, c, bay.whole(), [lo, hi], 0.06));
        return;
    }
    for [a, b] in bay.lights {
        wall.quad(s, frame, [a, b], [lo, hi], 0.05);
        let pane = [a + 0.07, b - 0.07];
        let mid = lo + (hi - lo) * 0.45;
        for y in [[lo + 0.07, mid - 0.04], [mid + 0.04, hi - 0.07]] {
            s.skin(GLASS, |s, c| wall.quad(s, c, pane, y, 0.08));
        }
    }
}

/// The second floor: taller lights in red frames between slim shafts, over a band of tracery.
fn second_floor(s: &mut Site, wall: &Front, bay: &Bay) {
    lights(s, wall, bay, SECOND, RED_FRAME);
    if !s.near() {
        return;
    }
    for at in bay.shafts {
        wall.block(s, TERRACOTTA, [at - 0.14, at + 0.14], [0., 0.2], SECOND);
    }
    let [a, b] = bay.whole();
    wall.quad(s, TRACERY, [a, b], [5.2, 6.], 0.06);
    if s.full() {
        // Its foils: pale rings, a boss in every other one.
        let n = 7;
        for i in 0..n {
            let mid = a + (b - a) * (i as f32 + 0.5) / n as f32;
            ring(s, wall, [mid, 5.6], [0.2, 0.3], i % 2 == 0);
        }
    }
}

/// The street floor of one bay.
fn street_floor(s: &mut Site, wall: &Front, bay: &Bay, ground: Ground) {
    let whole = bay.whole();
    match ground {
        Ground::Office => {
            lights(s, wall, bay, [1.9, 4.9], RED_FRAME);
            if s.near() {
                for at in bay.shafts {
                    wall.block(s, TERRACOTTA, [at - 0.14, at + 0.14], [0., 0.2], [1.7, 4.9]);
                }
                wall.block(s, TERRACOTTA, whole, [0., 0.3], [0., 1.7]);
                // The cellar's windows.
                for [a, b] in bay.lights {
                    wall.quad(s, BLACK, [a + 0.1, b - 0.1], [0.75, 1.35], 0.33);
                }
            }
        }
        Ground::Shop(word) => {
            wall.quad(s, WHITE, whole, [0.6, 4.9], 0.05);
            let [a, b] = [whole[0] + 0.12, whole[1] - 0.12];
            for y in [[0.75, 1.9], [2., 3.45]] {
                s.skin(GLASS, |s, c| wall.quad(s, c, [a, b], y, 0.09));
            }
            match word {
                Some(word) => sign(s, wall, (a + b) / 2., word),
                None => s.skin(GLASS, |s, c| wall.quad(s, c, [a, b], [3.55, 4.8], 0.09)),
            }
        }
        Ground::Door => door(s, wall, whole),
    }
}

/// The sign over a window: black letters on white.
fn sign(s: &mut Site, wall: &Front, mid: f32, word: &str) {
    if !s.near() {
        return;
    }
    let mut paint = Site::new(s.lod, None, false);
    let letters = Lettering {
        colour: BLACK,
        size: [0.55, 0.8],
        pitch: 0.92,
        stroke: 0.11,
    };
    letters.paint(&mut paint, word, [0., 3.78, 0.]);
    s.m.extend_tipped(paint.0.m, |p| point(wall.at(mid + p.x, 0.08), p.y));
}

/// A door in a deep pointed arch with a label over it.
fn door(s: &mut Site, wall: &Front, [a, b]: [f32; 2]) {
    let mid = (a + b) / 2.;
    wall.quad(s, TERRACOTTA, [a, b], [0., 5.], 0.05);
    for (half, top, colour, off) in [
        (1.75, 4.95, TRACERY, 0.08),
        (1.5, 4.7, TERRACOTTA, 0.11),
        (1.2, 4.4, BLACK, 0.14),
    ] {
        let run = [mid - half, mid + half];
        wall.arch(s, colour, run, [0.55, top], half * 0.9, off);
    }
    if s.near() {
        let leaf = |x: f32| [mid + x, mid + x + 0.95];
        for x in [-1.02, 0.07] {
            wall.quad(s, RED_FRAME, leaf(x), [0.55, 2.9], 0.17);
            let pane = leaf(x).map(|v| v.clamp(mid - 0.9, mid + 0.9));
            s.skin(GLASS, |s, c| wall.quad(s, c, pane, [1.5, 2.7], 0.2));
        }
        wall.block(s, YARD, [a, b], [0., 0.9], [0., 0.58]);
    }
}

/// The band under a floor: a star in a ring under the middle light, and blind arches beside it.
fn spandrel(s: &mut Site, wall: &Front, bay: &Bay, [lo, hi]: [f32; 2]) {
    let mid = |[a, b]: [f32; 2]| (a + b) / 2.;
    if !s.full() {
        return;
    }
    let y = (lo + hi) / 2.;
    let [a, b] = bay.lights[1];
    for edge in [lo + 0.02, hi - 0.08] {
        wall.quad(s, TRACERY, bay.whole(), [edge, edge + 0.06], 0.06);
    }
    ring(s, wall, [mid([a, b]), y], [0.25, 0.32], true);
    for side in [0, 2] {
        let [a, b] = bay.lights[side];
        for i in 0..3 {
            let at = a + (b - a) * (i as f32 + 0.5) / 3.;
            wall.arch(
                s,
                TRACERY,
                [at - 0.09, at + 0.09],
                [lo + 0.14, hi - 0.16],
                0.09,
                0.06,
            );
        }
    }
}

/// A flat ring on a wall about `[along, y]`, with a star of four points in it.
fn ring(s: &mut Site, wall: &Front, [along, y]: [f32; 2], [near, far]: [f32; 2], star: bool) {
    const N: usize = 10;
    let place = |t: f32, r: f32, off: f32| {
        let (sin, cos) = (TAU * t).sin_cos();
        point(wall.at(along + r * cos, off), y + r * sin)
    };
    let out = point(wall.out(), 0.);
    // Pale on the dark band of the second floor, dark on the pale ones over it.
    let colour = if y < STRING { TERRACOTTA } else { TRACERY };
    let b = s.m.part(colour);
    for k in 0..N {
        let [t, u] = [k, k + 1].map(|k| k as f32 / N as f32);
        let corners = [
            place(t, near, 0.09),
            place(u, near, 0.09),
            place(u, far, 0.09),
            place(t, far, 0.09),
        ];
        face(b, &corners, out);
    }
    if star {
        for k in 0..4 {
            let t = k as f32 / 4.;
            let corners = [
                place(t, near * 0.85, 0.09),
                place(t + 0.125, near * 0.3, 0.09),
                place(t, 0., 0.09),
                place(t - 0.125, near * 0.3, 0.09),
            ];
            face(b, &corners, out);
        }
    }
}

/// A slim shaft that rises between the lights to a leafy finial over the parapet.
fn shaft(s: &mut Site, wall: &Front, at: f32, [lo, hi]: [f32; 2]) {
    let run = [at - HALF_SHAFT, at + HALF_SHAFT];
    wall.block(s, TERRACOTTA, run, [0., SHAFT_OUT], [lo, hi]);
    // Too slim to bump into.
    let boxes = s.m.colliders.len();
    let foot = point(wall.at(at, SHAFT_OUT / 2.), hi);
    let c = [foot.x, foot.z];
    if s.full() {
        let leaves = [
            (0.09, 0.),
            (0.17, 0.12),
            (0.08, 0.24),
            (0.15, 0.38),
            (0.07, 0.5),
        ];
        let mut profile: Vec<_> = leaves.map(|(r, y)| (r, hi + y)).into();
        profile.extend([(0.1, hi + 0.62), (0., hi + 0.95)]);
        s.roundel(TERRACOTTA, c, &profile);
    } else {
        s.roundel(TERRACOTTA, c, &[(0.13, hi), (0., hi + 0.95)]);
    }
    s.m.colliders.truncate(boxes);
}

/// The parapet over a bay, a step higher over its middle light.
fn parapet(s: &mut Site, wall: &Front, bay: &Bay) {
    let [a, b] = bay.whole();
    let deep = [-0.4, 0.1];
    let low = [ROOF - 0.1, 20.75];
    wall.block(s, TERRACOTTA, [a, b], deep, low);
    let [c, d] = [bay.shafts[0] - 0.45, bay.shafts[1] + 0.45];
    wall.block(s, TERRACOTTA, [c, d], deep, [20.7, 21.4]);
    if s.full() {
        let n = 6;
        for i in 0..n {
            let at = c + 0.2 + (d - c - 0.4) * (i as f32 + 0.5) / n as f32;
            wall.arch(s, TRACERY, [at - 0.09, at + 0.09], [20.5, 21.2], 0.09, 0.13);
        }
    }
}

/// The piers between the bays and at both ends, each with a dark cap and a panel on its head.
fn piers(s: &mut Site, wall: &Front, bays: usize, top: f32) {
    let wide = wall.long / bays as f32;
    for i in 0..=bays {
        let mid = wide * i as f32;
        // The end ones turn the corner.
        let run = if i == 0 {
            [-PIER_OUT, HALF_PIER * 1.6]
        } else if i == bays {
            [wall.long - HALF_PIER * 1.6, wall.long + PIER_OUT]
        } else {
            [mid - HALF_PIER, mid + HALF_PIER]
        };
        wall.block(s, TERRACOTTA, run, [-0.4, PIER_OUT], [0., top]);
        wall.solid(s, run, [0., PIER_OUT], [0., top]);
        if !s.near() {
            continue;
        }
        wall.block(s, CAP, run, [-0.5, PIER_OUT + 0.06], [top, top + 0.4]);
        let base = [run[0] - 0.08, run[1] + 0.08];
        wall.block(s, TERRACOTTA, base, [0., PIER_OUT + 0.1], [0., 1.2]);
        if s.full() && top > ROOF {
            let mid = (run[0] + run[1]) / 2.;
            for x in [-0.28, 0., 0.28] {
                let at = [mid + x - 0.1, mid + x + 0.1];
                wall.arch(s, TRACERY, at, [20.6, 21.8], 0.1, PIER_OUT + 0.02);
            }
            // The open book over the second floor.
            ring(s, wall, [mid, 9.], [0.3, 0.4], true);
        }
    }
}

/// The moulding over the second floor.
fn string_course(s: &mut Site, wall: &Front) {
    let run = [-0.5, wall.long + 0.5];
    if s.near() {
        wall.block(
            s,
            TERRACOTTA,
            run,
            [0., 0.34],
            [STRING - 0.55, STRING - 0.3],
        );
    }
    wall.block(
        s,
        TERRACOTTA,
        run,
        [0., PIER_OUT + 0.1],
        [STRING - 0.3, STRING],
    );
}
