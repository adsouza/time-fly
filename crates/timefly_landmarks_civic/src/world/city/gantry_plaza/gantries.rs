//! The gantries of the Long Island Rail Road's float bridges at Hunters Point.
//!
//! Freight cars crossed the harbour on barges. A gantry over the river end of each bridge held it
//! at the height of the barge's deck. Plans come from OpenStreetMap outlines (via Overture Maps);
//! the heights are read off photographs against the plans.
use super::letters::Lettering;
use super::*;

/// The plate girders, a shade off the lattice's steel: a model draws one finish a colour.
const PLATES: Colour = [52, 60, 68];
const SHED: Colour = [36, 40, 45];
const PANES: Colour = [112, 128, 134];
const PALE_EDGE: Colour = [236, 226, 208];
const LETTERS: Colour = [214, 84, 52];
const PLANKS: Colour = [122, 104, 84];
const GRANITE: Colour = [168, 158, 148];
/// The girder's foot and head, the shed's eaves and its ridge (m over the wharf).
const GIRDER: [f32; 2] = [8.1, 11.2];
const EAVES: f32 = 12.6;
const RIDGE: f32 = 13.6;
/// How far a leg reaches along the gantry (m).
const LEG: f32 = 3.4;

/// What the gantries are for.
#[derive(Clone, Copy, PartialEq)]
enum Use {
    /// Holding float bridges for the car floats.
    Bridges,
    /// Nothing: the bridges are gone and the yard is closed.
    Idle,
    /// Standing in a park.
    Park,
}

fn used(phase: Option<&str>) -> Option<Use> {
    Some(match phase? {
        "bridges" => Use::Bridges,
        "idle" => Use::Idle,
        "park" => Use::Park,
        _ => return None,
    })
}

/// One gantry: where its middle stands, how long and how deep it is (m), and its word.
struct Gantry {
    x: f32,
    z: f32,
    long: f32,
    deep: f32,
    word: &'static str,
}

/// The northern pair: two gantries with a cabin and a footbridge between them.
pub(super) fn north(s: &mut Site) -> Option<()> {
    let now = used(s.phase)?;
    let pair = [(-11.35, "LONG"), (11.35, "ISLAND")].map(|(x, word)| Gantry {
        x,
        z: 0.,
        long: 14.9,
        deep: 4.1,
        word,
    });
    wharf(s, now, &pair);
    pair.iter().for_each(|g| g.draw(s));
    cabin(s, [0., 0.6, 7.2, 3.6], [3.6, 6.6]);
    // The footbridge, its railings, and the stair down to the cabin.
    s.block(STEEL, [0., 0., 8., 1.4], 10.9, 11.1);
    s.beam(
        STEEL,
        Vec3::new(-3.4, 10.9, -1.2),
        Vec3::new(2.6, 6.6, -1.2),
        0.22,
    );
    if s.near() {
        railing(s, [-3.9, 3.9], 0.7, 11.1);
        railing(s, [-3.9, 3.9], -0.7, 11.1);
        for x in [-0.8, 0.8] {
            s.rod(STEEL, Vec3::new(x, 11.1, 0.), Vec3::new(0., 13.4, 0.), 0.07);
        }
    }
    Some(())
}

/// The southern pair, end to end, with its cabin on the river side.
pub(super) fn south(s: &mut Site) -> Option<()> {
    let now = used(s.phase)?;
    let pair = [(-7.2, "LONG"), (7.45, "ISLAND")].map(|(x, word)| Gantry {
        x,
        z: 0.,
        long: 14.5,
        deep: 2.8,
        word,
    });
    wharf(s, now, &pair);
    pair.iter().for_each(|g| g.draw(s));
    cabin(s, [0.1, 2.7, 5.6, 2.4], [3.2, 6.2]);
    Some(())
}

impl Gantry {
    fn draw(&self, s: &mut Site) {
        for side in [-1., 1.] {
            self.leg(s, side);
        }
        self.top(s);
        self.letter(s);
        self.hangers(s);
    }

    /// A lattice tower of four posts at one end.
    fn leg(&self, s: &mut Site, side: f32) {
        let head = GIRDER[0];
        let mid = self.x + side * (self.long - LEG) / 2.;
        if !s.near() {
            s.block(STEEL, [mid, self.z, LEG * 0.6, self.deep * 0.7], 0., head);
            return;
        }
        let half = Vec2::new(LEG, self.deep) / 2. - 0.17;
        let post = |i: usize| {
            let (u, v) = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)][i % 4];
            Vec2::new(mid + u * half.x, self.z + v * half.y)
        };
        let panels = s.steps(4, 2, 1);
        for i in 0..4 {
            let (p, q) = (post(i), post(i + 1));
            s.beam(STEEL, point(p, 0.), point(p, head), 0.17);
            for k in 0..panels {
                let [lo, hi] = [k, k + 1].map(|k| head * k as f32 / panels as f32);
                for (a, b) in [(p, q), (q, p)] {
                    s.rod(STEEL, point(a, lo), point(b, hi), 0.07);
                }
                s.rod(STEEL, point(p, hi), point(q, hi), 0.09);
            }
            s.block(GRANITE, [p.x, p.y, 0.8, 0.8], 0., 0.35);
        }
        // A knee brace under the girder.
        let knee = mid - side * LEG / 2.;
        for z in [-half.y, half.y] {
            s.rod(
                STEEL,
                Vec3::new(knee, head - 1.9, self.z + z),
                Vec3::new(knee - side * 1.9, head, self.z + z),
                0.1,
            );
        }
    }

    /// The plate girders, the winding gear's shed on them, and its vents.
    fn top(&self, s: &mut Site) {
        let (x, z, l, w) = (self.x, self.z, self.long, self.deep);
        let shed = l - 1.6;
        let deck = GIRDER[0] + 0.5;
        // The girders' ends slope in over the legs.
        let plate = [
            (-l / 2., GIRDER[0]),
            (l / 2., GIRDER[0]),
            (l / 2., deck),
            (shed / 2., GIRDER[1]),
            (-shed / 2., GIRDER[1]),
            (-l / 2., deck),
        ]
        .map(|(dx, y)| Vec2::new(x + dx, y));
        s.with_finish(Finish::PaintedSteel, |s| {
            for side in [-1., 1.] {
                let mid = z + side * (w / 2. - 0.1);
                castles::section(&mut s.m, PLATES, &plate, mid - 0.1, mid + 0.1);
                s.m.collide(
                    Vec3::new(x, (GIRDER[0] + GIRDER[1]) / 2., mid),
                    Vec3::new(shed, GIRDER[1] - GIRDER[0], 0.3),
                );
            }
        });
        s.block(STEEL, [x, z, l, w - 0.4], GIRDER[0], deck);
        s.block(SHED, [x, z, shed, w - 0.02], GIRDER[1] - 0.2, EAVES);
        s.taper(
            SHED,
            [x, z, shed + 0.3, w + 0.3],
            EAVES,
            RIDGE,
            [shed + 0.3, 0.1],
        );
        for vent in [-0.38, -0.14, 0.12, 0.36] {
            s.roundel(
                SHED,
                [x + vent * shed, z],
                &[(0.16, RIDGE - 0.2), (0.16, RIDGE + 1.)],
            );
        }
        if !s.near() {
            return;
        }
        // Stiffeners on the girder's landward face, and the shed's small windows.
        let ribs = s.steps(11, 6, 1);
        for i in 0..=ribs {
            let rib = x + shed * (i as f32 / ribs as f32 - 0.5);
            s.block(
                STEEL,
                [rib, z - w / 2. - 0.05, 0.1, 0.12],
                GIRDER[0],
                GIRDER[1],
            );
        }
        for i in [-1., 0., 1.] {
            s.block(
                PANES,
                [x + i * shed * 0.36, z - w / 2., 0.9, 0.08],
                11.5,
                12.4,
            );
        }
    }

    /// Its word on the river side, across girder and shed: red on a pale outline.
    fn letter(&self, s: &mut Site) {
        let pitch = (self.long - 2.2) / self.word.len() as f32;
        let mut lettering = Lettering {
            colour: PALE_EDGE,
            size: [(pitch - 1.1).min(1.5), 2.6],
            pitch,
            stroke: 0.36,
        };
        let front = self.z + self.deep / 2.;
        lettering.paint(s, self.word, [self.x, 9.2, front + 0.05]);
        lettering.colour = LETTERS;
        lettering.stroke = 0.24;
        lettering.paint(s, self.word, [self.x, 9.2, front + 0.12]);
    }

    /// The links that held the bridge, under their sheaves: one set at mid-span and one by
    /// each leg.
    fn hangers(&self, s: &mut Site) {
        let near_leg = self.long / 2. - LEG - 0.5;
        for x in [-near_leg, 0., near_leg] {
            let x = self.x + x;
            s.block(STEEL, [x, self.z, 0.5, 1.], GIRDER[0] - 1.9, GIRDER[0]);
            for dz in [-0.35, 0.35] {
                s.beam(
                    STEEL,
                    Vec3::new(x, 0.9, self.z + dz),
                    Vec3::new(x, GIRDER[0] - 1.9, self.z + dz),
                    0.1,
                );
            }
        }
    }
}

/// A control cabin of corrugated iron on lattice legs.
fn cabin(s: &mut Site, [x, z, l, w]: [f32; 4], [floor, eaves]: [f32; 2]) {
    s.block(SHED, [x, z, l, w], floor, eaves);
    s.taper(
        SHED,
        [x, z, l + 0.5, w + 0.5],
        eaves,
        eaves + 0.8,
        [l + 0.5, 0.1],
    );
    for u in [-1., 1.] {
        for v in [-1., 1.] {
            let foot = Vec3::new(x + u * l * 0.32, 0., z + v * w * 0.36);
            s.beam(STEEL, foot, foot + Vec3::Y * floor, 0.14);
            if s.near() {
                let across = Vec3::new(-2. * u * l * 0.32, floor, 0.);
                s.rod(STEEL, foot, foot + across, 0.07);
            }
        }
    }
    if s.near() {
        for u in [-0.3, 0.3] {
            s.block(
                PANES,
                [x + u * l, z, 1.1, w + 0.1],
                floor + 1.1,
                eaves - 0.6,
            );
        }
    }
}

/// A handrail along `x` at `z`, standing on `y`.
fn railing(s: &mut Site, [from, to]: [f32; 2], z: f32, y: f32) {
    let posts = ((to - from) / 1.9).ceil() as usize;
    for i in 0..=posts {
        let x = from + (to - from) * i as f32 / posts as f32;
        s.rod(STEEL, Vec3::new(x, y, z), Vec3::new(x, y + 1.05, z), 0.04);
    }
    for h in [0.55, 1.05] {
        s.rod(
            STEEL,
            Vec3::new(from, y + h, z),
            Vec3::new(to, y + h, z),
            0.04,
        );
    }
}

/// The wharf under a pair: float bridges with their rails in their working years, a paved
/// promenade with granite posts in the park.
fn wharf(s: &mut Site, now: Use, pair: &[Gantry; 2]) {
    let (front, back) = (pair[0].deep / 2. + 1.2, -14.);
    let ends = pair.each_ref().map(|g| g.long / 2.);
    let [from, to] = [pair[0].x - ends[0] - 0.8, pair[1].x + ends[1] + 0.8];
    let slab = |s: &mut Site, colour, [x0, x1]: [f32; 2], [z0, z1]: [f32; 2], top: f32| {
        s.block(
            colour,
            [(x0 + x1) / 2., (z0 + z1) / 2., x1 - x0, z1 - z0],
            -3.5,
            top,
        );
    };
    let paving = if now == Use::Park { GRANITE } else { PLANKS };
    // The slips stay open at the gantries' feet, behind a bulkhead.
    let gaps = pair
        .each_ref()
        .map(|g| [g.x - g.long / 2. + LEG, g.x + g.long / 2. - LEG]);
    slab(s, paving, [from, to], [back, -pair[0].deep / 2. - 0.6], 0.1);
    for [x0, x1] in [
        [from, gaps[0][0]],
        [gaps[0][1], gaps[1][0]],
        [gaps[1][1], to],
    ] {
        slab(s, PLANKS, [x0, x1], [-pair[0].deep / 2. - 0.6, front], 0.1);
    }
    match now {
        Use::Bridges => gaps.iter().for_each(|gap| float_bridge(s, *gap, front)),
        Use::Idle => {}
        Use::Park if s.near() => {
            let line = -pair[0].deep / 2. - 1.;
            railing(s, [from, to], line, 0.1);
            for x in [from, gaps[0][0], gaps[0][1], gaps[1][0], gaps[1][1], to] {
                s.block(GRANITE, [x, line, 0.7, 0.7], 0.1, 1.35);
            }
        }
        Use::Park => {}
    }
}

/// A float bridge: a planked deck between girders, two tracks wide, down to the barges.
fn float_bridge(s: &mut Site, [x0, x1]: [f32; 2], front: f32) {
    let (x, wide) = ((x0 + x1) / 2., x1 - x0 - 0.5);
    let [land, river] = [-14., front];
    let (long, mid) = (river - land, (river + land) / 2.);
    s.block(PLANKS, [x, mid, wide, long], -0.4, 0.2);
    for side in [-1., 1.] {
        s.block(
            STEEL,
            [x + side * (wide / 2. - 0.2), mid, 0.4, long],
            0.2,
            1.1,
        );
    }
    if s.near() {
        for track in [-1.75, 1.75] {
            for rail in [-0.72, 0.72] {
                s.block(METAL, [x + track + rail, mid, 0.08, long], 0.2, 0.36);
            }
        }
    }
}
