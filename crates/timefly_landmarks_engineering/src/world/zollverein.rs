//! Zollverein's shaft XII in Essen, by Fritz Schupp and Martin Kremmer: a coal mine laid out on two
//! axes, one leading to its winding tower and one to the boiler house, every hall a box of red
//! steel, brick and wired glass. It wound its first coal in 1932 and its last in December 1986, and
//! its halls are museums and studios now.
//!
//! The plans are the mapped ones. The winding tower's 55 m, the chimney's 106 m and the moving
//! stairs up to 24 m are published; the halls' heights are the builder's.
use super::*;

pub(super) const ID: &str = "zollverein-shaft-xii";

/// The middle of the pad, where the plans below have their own origin at the mapped point.
const MIDDLE: Vec2 = Vec2::new(17., 10.);
const TOWER: Vec2 = Vec2::new(-27.5, 31.);
const TOWER_M: f32 = 55.;
const CHIMNEY: Vec2 = Vec2::new(163., 78.);
const CHIMNEY_M: f32 = 106.25;
/// The foot and the head of the moving stairs, and how high they climb.
const STAIRS: [Vec2; 2] = [Vec2::new(-82., -28.), Vec2::new(-116., -75.)];
const STAIRS_M: f32 = 24.;
/// The paved yard's level, clear of the ground it covers.
const YARD_M: f32 = 0.6;

const WALL: Colour = [148, 74, 56];
const STEEL: Colour = [122, 52, 44];
const FRAME: Colour = [140, 58, 48];
const PANE: Colour = [128, 146, 146];
const ROOF: Colour = [74, 72, 72];
const PAVING: Colour = [150, 142, 132];
const LAWN: Colour = [112, 142, 78];
const TIMBER: Colour = [126, 108, 90];
const CONCRETE: Colour = [160, 156, 148];
const CABLE: Colour = [54, 54, 58];
const COAL: Colour = [44, 43, 46];
const ORANGE: Colour = [240, 106, 34];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Age {
    /// 1932 to 1986.
    Works,
    /// Shut, and its chimney gone.
    Shut,
    /// The Ruhr Museum in the washery, up its orange stairs.
    Museum,
}

impl Age {
    fn of(phase: &str) -> Option<Self> {
        Some(match phase {
            "works" => Self::Works,
            "shut" => Self::Shut,
            "museum" => Self::Museum,
            _ => return None,
        })
    }
}

/// How a hall is glazed.
#[derive(Clone, Copy)]
enum Glass {
    /// One long band, from one height to another.
    Band(f32, f32),
    /// Tall strips, this far apart (m).
    Tall(f32),
}

/// A hall: its plan `[x, x, z, z]` from the mapped point, its height, and its glass.
struct Hall([f32; 4], f32, Glass);

const HALLS: [Hall; 16] = [
    // The shaft hall under the tower, the hall beside it, and the tubs' way round to it.
    Hall([-35., -18., 15., 48.], 21., Glass::Tall(4.)),
    Hall([-18., 5., 14., 47.], 11., Glass::Band(6., 9.)),
    Hall([-33., 12., -22., 14.], 12., Glass::Band(7., 10.)),
    // The picking belts and the tipples.
    Hall([12., 47., -22., 8.], 17., Glass::Band(8., 15.)),
    Hall([-34., 43., -78., -57.], 22., Glass::Tall(8.)),
    // The washery, and the coking coal's bunker.
    Hall([-143., -51., -107., -75.], 38., Glass::Band(24., 28.)),
    Hall([-68., -51., -54., -32.], 36., Glass::Tall(6.)),
    // The two winding engines.
    Hall([-99., -69., 24., 37.], 13., Glass::Band(3., 11.)),
    Hall([14., 33., 24., 36.], 13., Glass::Band(3., 11.)),
    // Workshops, switches, transformers and the compressors.
    Hall([-7., 50., 50., 68.], 9., Glass::Band(3., 7.)),
    Hall([-6., 50., 81., 99.], 9., Glass::Band(3., 7.)),
    Hall([-77., -49., 54., 96.], 11., Glass::Band(6., 9.)),
    Hall([83., 107., 39., 61.], 14., Glass::Tall(4.)),
    Hall([75., 142., 14., 31.], 12., Glass::Band(4., 10.)),
    Hall([72., 107., 86., 106.], 12., Glass::Band(4., 10.)),
    // The boilers.
    Hall([107., 154., 52., 105.], 29., Glass::Tall(5.)),
];

/// The covered bridges the tubs and the coal ran over: `[x, x, z, z]` and `[floor, roof]`.
const BRIDGES: [([f32; 4], [f32; 2]); 8] = [
    ([-33., -23., -57., -22.], [5., 11.]),
    ([-14., 2., -57., -22.], [5., 11.]),
    ([20., 25., -57., -22.], [5., 11.]),
    ([-12., -5., -89., -78.], [12., 17.]),
    ([-51., -13., -94., -89.], [12., 17.]),
    ([-38., -35., -131., -94.], [9., 13.]),
    ([-51., -34., -61., -57.], [14., 19.]),
    ([-143., -136., -75., -45.], [16., 21.]),
];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    let age = Age::of(s.phase?)?;
    grounds(s, age);
    for hall in &HALLS {
        raise(s, hall);
    }
    for (plan, [lo, hi]) in BRIDGES {
        bridge(s, plan, lo, hi);
    }
    bridge(s, [-134., -68., -45., -38.], 16., 21.);
    winding_tower(s);
    cooling(s, Vec2::new(162.5, 138.), 17., 24.);
    cooling(s, Vec2::new(122.5, 138.5), 11., 19.);
    // The washery's upper storeys.
    boxed(s, WALL, [-128., -74., -101., -81.], 38., 43.);
    if age == Age::Works {
        chimney(s);
    }
    if age == Age::Museum {
        museum(s);
    }
    Some(())
}

/// `[x, z, length, width]` on the pad of a plan `[x, x, z, z]`.
fn plan([a, b, c, d]: [f32; 4]) -> [f32; 4] {
    [
        0.5 * (a + b) - MIDDLE.x,
        0.5 * (c + d) - MIDDLE.y,
        b - a,
        d - c,
    ]
}

fn boxed(s: &mut Site, c: Colour, p: [f32; 4], lo: f32, hi: f32) {
    s.block(c, plan(p), lo, hi);
}

/// The four sides of a plan on the pad: each a corner, the way along it, its length and the way out.
fn sides(p: [f32; 4]) -> [(Vec3, Vec3, f32, Vec3); 4] {
    let [x, z, l, w] = plan(p);
    [
        (Vec3::new(x - l / 2., 0., z + w / 2.), Vec3::X, l, Vec3::Z),
        (
            Vec3::new(x - l / 2., 0., z - w / 2.),
            Vec3::X,
            l,
            Vec3::NEG_Z,
        ),
        (Vec3::new(x + l / 2., 0., z - w / 2.), Vec3::Z, w, Vec3::X),
        (
            Vec3::new(x - l / 2., 0., z - w / 2.),
            Vec3::Z,
            w,
            Vec3::NEG_X,
        ),
    ]
}

/// A flat piece on a side, from `u` to `v` along it and between two heights, `proud` of the wall.
fn panel(
    s: &mut Site,
    c: Colour,
    (corner, along, _, out): (Vec3, Vec3, f32, Vec3),
    [u, v]: [f32; 2],
    [lo, hi]: [f32; 2],
    proud: f32,
) {
    let at = |u: f32, y: f32| corner + along * u + out * proud + Vec3::Y * y;
    face(
        s.m.part(c),
        &[at(u, lo), at(v, lo), at(v, hi), at(u, hi)],
        out,
    );
}

/// The steel frame on a side: rails every 2 m, as Schupp and Kremmer spaced them, and posts.
fn frame(s: &mut Site, side: (Vec3, Vec3, f32, Vec3), [lo, hi]: [f32; 2]) {
    if !s.near() {
        return;
    }
    let long = side.2;
    let step = if s.full() { 2. } else { 6. };
    let half = if s.full() { 0.1 } else { 0.16 };
    let rows = ((hi - lo) / step).round().max(1.);
    for k in 1..=rows as usize {
        let y = lo + (hi - lo) * k as f32 / rows - half;
        panel(s, STEEL, side, [0., long], [y - half, y + half], 0.1);
    }
    let bays = (long / (2.5 * step)).round().max(1.);
    for k in 0..=bays as usize {
        let u = (long * k as f32 / bays).clamp(half, long - half);
        panel(s, STEEL, side, [u - half, u + half], [lo, hi], 0.1);
    }
}

fn raise(s: &mut Site, &Hall(p, high, glass): &Hall) {
    boxed(s, WALL, p, -1., high);
    let [a, b, c, d] = p;
    boxed(
        s,
        ROOF,
        [a + 0.4, b - 0.4, c + 0.4, d - 0.4],
        high,
        high + 0.15,
    );
    for side in sides(p) {
        let long = side.2;
        s.with_finish(Finish::Glass, |s| match glass {
            Glass::Band(lo, hi) => panel(s, PANE, side, [1., long - 1.], [lo, hi], 0.05),
            Glass::Tall(gap) => {
                let gap = if s.near() { gap } else { 2. * gap };
                let n = (long / gap).floor().max(1.);
                for k in 0..n as usize {
                    let u = long * (k as f32 + 0.5) / n;
                    let half = 0.22 * gap;
                    panel(s, PANE, side, [u - half, u + half], [2.5, high - 2.], 0.05);
                }
            }
        });
        frame(s, side, [0., high]);
    }
}

fn bridge(s: &mut Site, p: [f32; 4], lo: f32, hi: f32) {
    boxed(s, WALL, p, lo, hi);
    let [a, b, c, d] = p;
    boxed(s, ROOF, [a + 0.2, b - 0.2, c + 0.2, d - 0.2], hi, hi + 0.15);
    for side in sides(p) {
        if side.2 > 5.5 {
            s.with_finish(Finish::Glass, |s| {
                panel(
                    s,
                    PANE,
                    side,
                    [0.6, side.2 - 0.6],
                    [lo + 1.8, hi - 1.4],
                    0.05,
                );
            });
        }
        frame(s, side, [lo, hi]);
    }
    // Its legs.
    let along_x = b - a > d - c;
    let (long, wide) = if along_x {
        (b - a, d - c)
    } else {
        (d - c, b - a)
    };
    let n = (long / 14.).ceil().max(1.) as usize;
    for k in 0..=n {
        let u = 0.6 + (long - 1.2) * k as f32 / n as f32;
        for v in [0.5, wide - 0.5] {
            let (x, z) = if along_x {
                (a + u, c + v)
            } else {
                (a + v, c + u)
            };
            boxed(s, STEEL, [x - 0.35, x + 0.35, z - 0.35, z + 0.35], -1., lo);
        }
    }
}

/// The winding tower: two pairs of box struts leaning together over the shaft, four wheels, and the
/// ropes down to the engine at each side.
fn winding_tower(s: &mut Site) {
    let c = TOWER - MIDDLE;
    let at = |x: f32, y: f32, z: f32| Vec3::new(c.x + x, y, c.y + z);
    let stage = 43.;
    for side in [-1., 1.] {
        for z in [-5.5, 5.5] {
            s.beam(FRAME, at(29. * side, -1., z), at(5. * side, stage, z), 1.05);
            // The upright beside the shaft.
            s.beam(FRAME, at(4.6 * side, 20., z), at(4.6 * side, stage, z), 0.6);
        }
        for t in [0.3f32, 0.55, 0.8] {
            let (x, y) = ((29. - 24. * t) * side, -1. + (stage + 1.) * t);
            s.beam(FRAME, at(x, y, -5.5), at(x, y, 5.5), 0.6);
        }
    }
    for y in [27., 35.] {
        for z in [-5.5, 5.5] {
            s.beam(FRAME, at(-4.6, y, z), at(4.6, y, z), 0.45);
        }
    }
    // The stage the wheels turn on, with a plate girder on each side.
    s.block(FRAME, [c.x, c.y, 24., 13.], stage, stage + 0.8);
    for z in [-6.2, 6.2] {
        s.block(FRAME, [c.x, c.y + z, 24., 0.6], stage + 0.8, stage + 3.2);
    }
    let hub = stage + 5.2;
    for x in [-6.3, 6.3] {
        for z in [-2.4, 2.4] {
            wheel(s, at(x, hub, z), 4.);
            for dz in [-1.1, 1.1] {
                s.block(
                    FRAME,
                    [c.x + x, c.y + z + dz, 1.2, 0.5],
                    stage + 0.8,
                    hub + 0.6,
                );
            }
            // Down the shaft, and away to the engine.
            let near = x - 3.6 * x.signum();
            wire(s.m.part(CABLE), at(near, hub, z), at(near, 21., z), 0.07);
            let far = at(43. * x.signum(), 12.6, 0.5 * z);
            wire(
                s.m.part(CABLE),
                at(x + 1.4 * x.signum(), hub + 3.6, z),
                far,
                0.07,
            );
        }
    }
    // The crane over the wheels.
    for x in [-10., 10.] {
        for z in [-5.6, 5.6] {
            s.beam(FRAME, at(x, stage + 3., z), at(x, TOWER_M - 0.4, z), 0.3);
        }
    }
    for z in [-5.6, 5.6] {
        s.beam(
            FRAME,
            at(-10., TOWER_M - 0.4, z),
            at(10., TOWER_M - 0.4, z),
            0.4,
        );
    }
}

/// A winding wheel, turning about z.
fn wheel(s: &mut Site, hub: Vec3, r: f32) {
    let n = s.steps(28, 14, 8);
    let rim = |i: usize| {
        let a = TAU * i as f32 / n as f32;
        hub + Vec3::new(r * a.cos(), r * a.sin(), 0.)
    };
    for i in 0..n {
        wire(s.m.part(CABLE), rim(i), rim(i + 1), 0.2);
    }
    if s.near() {
        for i in (0..n).step_by(n / 7) {
            wire(s.m.part(CABLE), hub, rim(i), 0.09);
        }
    }
    s.m.part(CABLE)
        .prism(hub - Vec3::Z * 1.2, hub + Vec3::Z * 1.2, 0.4);
    s.m.collide(hub, Vec3::new(2. * r, 2. * r, 0.8));
}

/// An eight-sided cooling tower of timber on concrete legs.
fn cooling(s: &mut Site, at: Vec2, r: f32, high: f32) {
    let ring = |r: f32| -> Vec<Vec2> {
        (0..8)
            .map(|i| at - MIDDLE + r * Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.))
            .collect()
    };
    s.polygon(CONCRETE, &ring(r + 1.), -1., 0.8);
    for p in ring(r - 0.6) {
        s.block(CONCRETE, [p.x, p.y, 0.9, 0.9], 0.8, 4.);
    }
    s.polygon(TIMBER, &ring(r), 4., 9.);
    s.polygon(TIMBER, &ring(0.72 * r), 9., high);
    s.polygon(CABLE, &ring(0.64 * r), high, high + 0.1);
}

/// The chimney behind the boilers, which the second axis looked up at.
fn chimney(s: &mut Site) {
    let c = (CHIMNEY - MIDDLE).to_array();
    s.turn(
        WALL,
        c,
        &[
            (5.2, -1.),
            (5.2, 5.),
            (4.6, 6.),
            (3.0, CHIMNEY_M - 1.5),
            (3.3, CHIMNEY_M - 1.2),
            (3.3, CHIMNEY_M),
        ],
    );
    s.turn(
        COAL,
        c,
        &[
            (2.6, CHIMNEY_M - 0.1),
            (2.6, CHIMNEY_M + 0.05),
            (0., CHIMNEY_M + 0.05),
        ],
    );
    for y in [40., 70., 98.] {
        let r = 4.66 - 0.0157 * (y - 6.);
        s.turn(
            STEEL,
            c,
            &[(r + 0.12, y), (r + 0.12, y + 0.6), (r, y + 0.7)],
        );
    }
}

/// The way up to the washery's museum: moving stairs in a glass tube lit orange.
fn museum(s: &mut Site) {
    let [foot, head] = STAIRS.map(|p| p - MIDDLE);
    let along = (head - foot).normalize();
    let side = along.perp();
    let at = |t: f32, out: f32, up: f32| {
        let p = foot.lerp(head, t) + side * out;
        Vec3::new(p.x, YARD_M + (STAIRS_M - YARD_M) * t + up, p.y)
    };
    let quad = |s: &mut Site, c: Colour, a: [f32; 2], b: [f32; 2], n: Vec3| {
        let ring = [
            at(0., a[0], a[1]),
            at(1., a[0], a[1]),
            at(1., b[0], b[1]),
            at(0., b[0], b[1]),
        ];
        face(s.m.part(c), &ring, n);
        face(s.m.part(c), &ring, -n);
    };
    let out = Vec3::new(side.x, 0., side.y);
    quad(s, ORANGE, [-2.4, 0.3], [2.4, 0.3], Vec3::Y);
    quad(s, STEEL, [-2.5, -0.5], [2.5, -0.5], Vec3::NEG_Y);
    for z in [-1., 1.] {
        quad(s, ORANGE, [2.5 * z, -0.5], [2.5 * z, 1.5], out * z);
        s.with_finish(Finish::Glass, |s| {
            quad(s, PANE, [2.5 * z, 1.5], [2.5 * z, 3.6], out * z);
        });
    }
    quad(s, STEEL, [-2.5, 3.6], [2.5, 3.6], Vec3::Y);
    if s.near() {
        for k in 0..=14 {
            let t = k as f32 / 14.;
            for z in [-2.55, 2.55] {
                wire(s.m.part(STEEL), at(t, z, -0.5), at(t, z, 3.6), 0.09);
            }
        }
        for t in [0.35f32, 0.68] {
            for z in [-1.8, 1.8] {
                let top = at(t, z, -0.4);
                s.beam(STEEL, top.with_y(-1.), top, 0.3);
            }
        }
    }
    for k in 0..16 {
        let t = (k as f32 + 0.5) / 16.;
        s.m.collide(at(t, 0., 1.5), Vec3::new(4.6, 5., 4.6));
    }
    // The glazed deck on the washery's roof.
    let deck = [-122., -84., -98., -84.];
    s.with_finish(Finish::Glass, |s| boxed(s, PANE, deck, 43., 46.));
    boxed(s, ROOF, [-123., -83., -99., -83.], 46., 46.4);
}

/// Paving, the lawn where the two axes meet, and what lies about.
fn grounds(s: &mut Site, age: Age) {
    boxed(s, PAVING, [-150., 175., -112., 112.], -1.2, YARD_M);
    for p in [
        [-44., -11., 54., 96.],
        [54., 68., 70., 80.],
        [-20., 70., 103., 111.],
    ] {
        boxed(s, LAWN, p, YARD_M, YARD_M + 0.1);
    }
    if age != Age::Works || !s.near() {
        return;
    }
    // Trucks of coal beside the washery.
    let y = YARD_M;
    for track in [-70., -66.] {
        for side in [-0.72, 0.72] {
            boxed(
                s,
                CABLE,
                [-134., -74., track + side - 0.05, track + side + 0.05],
                y,
                y + 0.2,
            );
        }
        for k in 0..6 {
            let x = -129. + 9.6 * k as f32;
            boxed(
                s,
                CABLE,
                [x - 3.9, x + 3.9, track - 1., track + 1.],
                y + 0.35,
                y + 1.,
            );
            boxed(
                s,
                STEEL,
                [x - 4.1, x + 4.1, track - 1.4, track + 1.4],
                y + 1.,
                y + 3.,
            );
            s.taper(
                COAL,
                plan([x - 3.8, x + 3.8, track - 1.2, track + 1.2]),
                y + 3.,
                y + 3.6,
                [4., 0.6],
            );
        }
    }
}

#[cfg(test)]
#[path = "zollverein_tests.rs"]
mod tests;
