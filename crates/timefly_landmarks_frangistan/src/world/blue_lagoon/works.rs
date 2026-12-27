//! What is built on the lava: the spa and its hotels, low and dark; the power plant's pale
//! halls, coolers, separators and flues; pipes, boardwalks and the first changing shed.
use super::ground::{BURIED_M, Land, WATER_M};
use super::*;
use timefly_landmarks_kit::world::shared_site::FacadeWall as Wall;

const CREAM: Colour = [216, 212, 200];
const SHEET: Colour = [198, 199, 196];
const SLATE: Colour = [112, 113, 114];
const LOUVRE: Colour = [198, 186, 156];
const SLAT: Colour = [74, 71, 69];
const PITCH: Colour = [52, 51, 52];
const FAIR: Colour = [156, 153, 146];
const MOSSED: Colour = [100, 99, 73];
const SHINGLE: Colour = [117, 114, 107];
const DECK: Colour = [132, 113, 94];
const TREAD: Colour = [122, 114, 104];
const PANE: Colour = [62, 84, 96];
const BLUE: Colour = [50, 84, 142];
/// How far (m) a level floor stands over the ground it was set on.
const PLINTH_M: f32 = 0.3;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Spa,
    Retreat,
    Hotel,
    Lab,
    Hut,
    Hall,
    Cooler,
    Vault,
    Shed,
    Tank,
}

/// A surveyed building: outlines for the ones that bend, else a turned box
/// (`[x, z, length, width, degrees]`).
#[derive(Deserialize)]
pub(super) struct Building {
    kind: Kind,
    /// Whether it already stood in the first stage.
    early: bool,
    high: f32,
    #[serde(default, rename = "box")]
    plan: Option<[f32; 5]>,
    #[serde(default)]
    blocks: Vec<Vec<[f32; 2]>>,
}
#[derive(Deserialize)]
pub(super) struct Walk {
    /// `[x, z, 1 over water]`, every 4 m or so.
    at: Vec<[f32; 3]>,
}

/// A plan turned on the ground: `u` along its length, `v` across it.
#[derive(Clone, Copy)]
struct Plan {
    centre: Vec2,
    along: Vec2,
    half: Vec2,
    floor: f32,
}

impl Plan {
    fn new([x, z, l, w, turn]: [f32; 5], land: &Land) -> Self {
        let centre = Vec2::new(x, z);
        Plan {
            centre,
            along: Vec2::from_angle(turn.to_radians()),
            half: Vec2::new(l, w) / 2.,
            floor: land.height(centre) + PLINTH_M,
        }
    }
    fn at(&self, u: f32, v: f32, y: f32) -> Vec3 {
        point(
            self.centre + self.along * u + self.along.perp() * v,
            self.floor + y,
        )
    }
    fn outline(&self) -> Vec<Vec2> {
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(u, v)| self.at(u * self.half.x, v * self.half.y, 0.).xz())
            .to_vec()
    }
    /// A box in the plan's own directions; `lo` under the floor reaches the ground.
    fn slab(&self, s: &mut Site, c: Colour, [u, v, l, w]: [f32; 4], lo: f32, hi: f32) {
        let size = Vec3::new(l, hi - lo, w);
        let turn = Quat::from_rotation_y(-self.along.to_angle());
        let centre = self.at(u, v, (lo + hi) / 2.);
        s.m.part(c).cuboid(centre, size, turn);
    }
}

impl Building {
    /// Whether it is standing in the later stage or, if not `today`, in the first.
    pub(super) fn stands(&self, today: bool) -> bool {
        today || self.early
    }

    pub(super) fn raise(&self, s: &mut Site, land: &Land) {
        let Some(plan) = self.plan else {
            for block in &self.blocks {
                let outline: Vec<Vec2> = block.iter().map(|p| (*p).into()).collect();
                self.wing(s, land, &outline);
            }
            return;
        };
        let p = Plan::new(plan, land);
        match self.kind {
            Kind::Hall => self.hall(s, &p),
            Kind::Cooler => self.cooler(s, &p),
            Kind::Vault => self.vault(s, &p),
            Kind::Tank => self.tank(s, &p),
            _ => {
                p.slab(
                    s,
                    CREAM,
                    [0., 0., p.half.x * 2., p.half.y * 2.],
                    -p.floor,
                    self.high,
                );
                if s.near() {
                    p.slab(
                        s,
                        SHEET,
                        [0., 0., p.half.x * 2. + 0.5, p.half.y * 2. + 0.5],
                        self.high - 0.3,
                        self.high + 0.25,
                    );
                }
                prism_colliders(&mut s.m, &p.outline(), 0., p.floor + self.high);
            }
        }
    }

    /// One flat-roofed wing of the spa, a hotel or the laboratory, its floor level all through.
    fn wing(&self, s: &mut Site, land: &Land, outline: &[Vec2]) {
        let (wall, roof, glass) = match self.kind {
            Kind::Spa => (SLAT, SHINGLE, 0.72),
            Kind::Retreat => (FAIR, MOSSED, 0.6),
            Kind::Lab => (SLATE, SHEET, 0.5),
            Kind::Hut => (DECK, SHINGLE, 0.),
            _ => (PITCH, SLATE, 0.55),
        };
        let finish = if self.kind == Kind::Hut {
            Finish::Timber
        } else {
            Finish::Matte
        };
        let middle = outline.iter().sum::<Vec2>() / outline.len() as f32;
        let floor = if self.kind == Kind::Hut {
            land.height(middle).max(WATER_M) + PLINTH_M
        } else {
            WATER_M + 0.7 + PLINTH_M
        };
        let top = floor + self.high;
        for t in super::super::super::parts::triangulate(outline) {
            face(s.m.part(roof), &t.map(|i| point(outline[i], top)), Vec3::Y);
        }
        for w in Wall::round(outline, 0., top) {
            let previous = s.m.set_finish(finish);
            w.panel(&mut s.0, wall, [0., w.length], [0., top], 0.);
            s.m.set_finish(previous);
            if !s.near() {
                continue;
            }
            // A pale eave lines the roof; the glass below it runs wall to wall.
            w.panel(&mut s.0, FAIR, [0., w.length], [top - 0.45, top], 0.12);
            if glass > 0. && w.length > 5. {
                let storeys = (self.high / 3.6).round().max(1.);
                for k in 0..storeys as usize {
                    let y = floor + self.high * k as f32 / storeys;
                    let tall = self.high / storeys;
                    s.with_finish(Finish::Glass, |s| {
                        w.panel(
                            &mut s.0,
                            PANE,
                            [0.8, w.length - 0.8],
                            [y + tall * (0.86 - glass), y + tall * 0.86],
                            0.06,
                        )
                    });
                }
                w.piers(&mut s.0, wall, 3., 0.35, 0.3);
            }
        }
        prism_colliders(&mut s.m, outline, 0., top);
    }

    /// A generator hall: ribbed pale sheet, a low ridge along its length, tall glazing on a
    /// gable and doors on the other.
    fn hall(&self, s: &mut Site, p: &Plan) {
        let (l, w, high) = (p.half.x, p.half.y, self.high);
        let ridge = high + w * 0.24;
        for side in [-1., 1.] {
            let v = w * side;
            let out = p.at(0., side, 0.) - p.at(0., 0., 0.);
            let along = p.at(side, 0., 0.) - p.at(0., 0., 0.);
            let foot = -p.floor;
            face(
                s.m.part(CREAM),
                &[
                    p.at(-l, v, foot),
                    p.at(l, v, foot),
                    p.at(l, v, high),
                    p.at(-l, v, high),
                ],
                out,
            );
            let u = l * side;
            face(
                s.m.part(CREAM),
                &[
                    p.at(u, -w, foot),
                    p.at(u, w, foot),
                    p.at(u, w, high),
                    p.at(u, 0., ridge),
                    p.at(u, -w, high),
                ],
                along,
            );
            let eave = |u: f32| {
                [
                    p.at(u, v * 1.03, high - 0.03 * w * 0.24),
                    p.at(u, 0., ridge),
                ]
            };
            let ([a, b], [d, c]) = (eave(-l - 0.4), eave(l + 0.4));
            face(s.m.part(SHEET), &[a, b, c, d], Vec3::Y);
            if s.near() {
                let bays = (l * 2. / if s.full() { 5. } else { 12. }).round();
                for k in 0..=bays as usize {
                    let u = -l + 2. * l * k as f32 / bays;
                    p.slab(s, SHEET, [u, v, 0.45, 0.4], -p.floor, high - 0.2);
                }
            }
        }
        if s.near() {
            // The gable's window in the shape of the wall, and the doors at the far end.
            let off = l + 0.08;
            let (lo, span) = (high * 0.34, w * 0.72);
            let window = [
                p.at(off, -span, lo),
                p.at(off, span, lo),
                p.at(off, span, high * 0.9),
                p.at(off, 0., ridge * 0.93),
                p.at(off, -span, high * 0.9),
            ];
            let out = p.at(1., 0., 0.) - p.at(0., 0., 0.);
            s.with_finish(Finish::Glass, |s| face(s.m.part(BLUE), &window, out));
            for k in -2..=2 {
                p.slab(
                    s,
                    SHEET,
                    [l + 0.1, span * k as f32 / 2., 0.25, 0.3],
                    lo,
                    high * 0.9,
                );
            }
            p.slab(s, SLATE, [-l, 0., 0.3, 5.], 0., (high * 0.55).min(6.));
            p.slab(s, SLATE, [-l, w * 0.62, 0.3, 1.6], 0., 2.4);
        }
        prism_colliders(&mut s.m, &p.outline(), 0., p.floor + high + w * 0.12);
    }

    /// The condensers' long louvred cooler, with fans in rows on its roof.
    fn cooler(&self, s: &mut Site, p: &Plan) {
        let (l, w, high) = (p.half.x, p.half.y, self.high);
        p.slab(s, LOUVRE, [0., 0., l * 2., w * 2.], -p.floor, high);
        prism_colliders(&mut s.m, &p.outline(), 0., p.floor + high);
        if !s.near() {
            return;
        }
        for k in 0..5 {
            let y = high * (0.2 + 0.15 * k as f32);
            p.slab(
                s,
                SLATE,
                [0., 0., l * 2. + 0.12, w * 2. + 0.12],
                y,
                y + high * 0.06,
            );
        }
        let n = (l / w).round().max(2.) as usize;
        let sides = s.steps(12, 6, 4);
        for i in 0..n {
            for side in [-0.5, 0.5] {
                let u = -l + 2. * l * (i as f32 + 0.5) / n as f32;
                let r = (w * 0.38).min(l * 0.8 / n as f32);
                let at = p.at(u, w * side, 0.);
                let y = at.y + high;
                castles::round(
                    &mut s.m,
                    SHEET,
                    at.xz(),
                    &[
                        (r, y),
                        (r * 1.06, y + 1.6),
                        (r * 0.9, y + 1.6),
                        (r * 0.86, y + 1.1),
                        (0., y + 1.1),
                    ],
                    sides,
                );
            }
        }
    }

    /// A barrel-vaulted hall with two steam drums on its back.
    fn vault(&self, s: &mut Site, p: &Plan) {
        let (l, w, high) = (p.half.x, p.half.y, self.high);
        let n = s.steps(12, 8, 4);
        let spring = high - w;
        let ring: Vec<[f32; 2]> = (0..=n)
            .map(|k| {
                let a = PI * k as f32 / n as f32;
                [-w * a.cos(), spring + w * a.sin()]
            })
            .collect();
        for q in ring.windows(2) {
            let [[v0, y0], [v1, y1]] = [q[0], q[1]];
            let corners = [
                p.at(-l, v0, y0),
                p.at(l, v0, y0),
                p.at(l, v1, y1),
                p.at(-l, v1, y1),
            ];
            let out = p.at(0., v0 + v1, y0 + y1 - 2. * spring + 0.01) - p.at(0., 0., 0.);
            face(s.m.part(SHEET), &corners, out);
        }
        for side in [-1., 1.] {
            let mut gable: Vec<Vec3> = ring.iter().map(|q| p.at(l * side, q[0], q[1])).collect();
            gable.push(p.at(l * side, w, -p.floor));
            gable.insert(0, p.at(l * side, -w, -p.floor));
            face(
                s.m.part(CREAM),
                &gable,
                p.at(side, 0., 0.) - p.at(0., 0., 0.),
            );
            let v = w * side;
            let wall = [
                p.at(-l, v, -p.floor),
                p.at(l, v, -p.floor),
                p.at(l, v, spring),
                p.at(-l, v, spring),
            ];
            face(
                s.m.part(CREAM),
                &wall,
                p.at(0., side, 0.) - p.at(0., 0., 0.),
            );
        }
        if s.near() {
            for u in [-l * 0.35, l * 0.1] {
                let at = p.at(u, 0., high);
                let sides = s.steps(14, 8, 5);
                castles::round(
                    &mut s.m,
                    LOUVRE,
                    at.xz(),
                    &[(2., at.y - 1.), (2., at.y + 4.), (0., at.y + 4.6)],
                    sides,
                );
            }
        }
        prism_colliders(&mut s.m, &p.outline(), 0., p.floor + high * 0.85);
    }

    /// A steam separator: a white drum with a domed head and a steel gallery.
    fn tank(&self, s: &mut Site, p: &Plan) {
        let (c, y) = (p.centre, p.floor);
        let r = p.half.y.min(3.2);
        let high = self.high;
        s.turn(
            SHEET,
            c.into(),
            &[
                (r, 0.),
                (r, y + high * 0.8),
                (r * 0.7, y + high * 0.94),
                (0., y + high),
            ],
        );
        if s.near() {
            s.turn(
                SLATE,
                c.into(),
                &[
                    (r + 0.7, y + high * 0.55),
                    (r + 0.7, y + high * 0.55 + 0.25),
                    (r, y + high * 0.55 + 0.25),
                ],
            );
        }
        s.m.collide(
            point(c, (y + high) / 2.),
            Vec3::new(r * 2., y + high, r * 2.),
        );
    }
}

/// Pipes on low stands, pale all along. A line dives into the ground at its ends, and where
/// water has taken its ground or the lava has run out.
pub(super) fn pipes(s: &mut Site, land: &Land, lines: &[Vec<[f32; 2]>]) {
    const RISE_M: f32 = 1.1;
    const DEEP_M: f32 = RISE_M + 0.6;
    let on = |p: Vec2| point(p, land.height(p).max(WATER_M) + RISE_M);
    let carried = |p: Vec2| !land.wet(p) && land.height(p) > BURIED_M;
    for line in lines {
        let mut stops = vec![Vec2::from(line[0])];
        for ends in line.windows(2) {
            let [a, b] = [Vec2::from(ends[0]), Vec2::from(ends[1])];
            let spans = (a.distance(b) / 12.).ceil().max(1.) as usize;
            stops.extend((1..=spans).map(|k| a.lerp(b, k as f32 / spans as f32)));
        }
        for run in stops.split(|p| !carried(*p)).filter(|run| run.len() > 1) {
            for ends in run.windows(2) {
                wire(s.m.part(SHEET), on(ends[0]), on(ends[1]), 0.34);
            }
            for end in [run[0], run[run.len() - 1]] {
                wire(s.m.part(SHEET), on(end) - Vec3::Y * DEEP_M, on(end), 0.34);
            }
            if s.full() {
                for &p in run {
                    wire(s.m.part(SLATE), on(p) - Vec3::Y * DEEP_M, on(p), 0.16);
                }
            }
        }
    }
}

/// Footpaths trodden through the lava, and boardwalks where they cross the water.
pub(super) fn walks(s: &mut Site, land: &Land, walks: &[Walk]) {
    if !s.near() {
        return;
    }
    const HALF_M: f32 = 1.3;
    for walk in walks {
        for ends in walk.at.windows(2) {
            let [a, b] = [ends[0], ends[1]].map(|p| Vec2::new(p[0], p[1]));
            let Some(along) = (b - a).try_normalize() else {
                continue;
            };
            let side = along.perp() * HALF_M;
            let corners = [a - side, b - side, b + side, a + side];
            if ends.iter().any(|p| p[2] > 0.) {
                let y = WATER_M + 0.5;
                s.with_finish(Finish::Timber, |s| {
                    prism(s.m.part(DECK), &corners, WATER_M - 0.1, y, false)
                });
            } else {
                // The path keeps over the ground's highest corner across it.
                let lift = |p: Vec2| {
                    let y = [-1., 0., 1.].map(|k| land.height(p + side * k));
                    y.into_iter().fold(WATER_M, f32::max) + 0.12
                };
                let [y0, y1] = [lift(a), lift(b)];
                let top = [y0, y1, y1, y0];
                let quad: [Vec3; 4] = std::array::from_fn(|k| point(corners[k], top[k]));
                face(s.m.part(TREAD), &quad, Vec3::Y);
            }
        }
    }
}

/// The plant's tall steam flues, by the newest halls and the old ones.
pub(super) fn flues(s: &mut Site, land: &Land) {
    for ([x, z], high) in [
        ([-30., -95.], 30.),
        ([104., -58.], 27.),
        ([-6., 62.], 22.),
        ([26., 108.], 22.),
    ] {
        let foot = land.height(Vec2::new(x, z));
        s.turn(
            SHEET,
            [x, z],
            &[
                (1.5, 0.),
                (1.1, foot + 5.),
                (1.1, foot + high),
                (0.8, foot + high),
                (0.8, foot + high - 0.5),
            ],
        );
        let tall = foot + high;
        s.m.collide(Vec3::new(x, tall / 2., z), Vec3::new(2.4, tall, 2.4));
    }
}

/// The plain wooden changing shed of the first public baths, on the old lagoon's shore, with
/// its boarded landing.
pub(super) fn bath_house(s: &mut Site, land: &Land) {
    let p = Plan::new([-108., -50., 24., 7.5, 118.], land);
    let (l, w) = (p.half.x, p.half.y);
    s.with_finish(Finish::Timber, |s| {
        p.slab(s, DECK, [0., 0., l * 2., w * 2.], -p.floor, 2.9);
        p.slab(s, DECK, [0., -w - 4., l * 2., 8.], -p.floor, 0.1);
    });
    for side in [-1., 1.] {
        let roof = [
            p.at(-l - 0.5, w * side * 1.12, 2.7),
            p.at(l + 0.5, w * side * 1.12, 2.7),
            p.at(l + 0.5, 0., 4.4),
            p.at(-l - 0.5, 0., 4.4),
        ];
        face(s.m.part(SLATE), &roof, Vec3::Y);
        let gable = [
            p.at(l * side, -w, 2.9),
            p.at(l * side, w, 2.9),
            p.at(l * side, 0., 4.4),
        ];
        s.with_finish(Finish::Timber, |s| {
            face(
                s.m.part(DECK),
                &gable,
                p.at(side, 0., 0.) - p.at(0., 0., 0.),
            )
        });
    }
    prism_colliders(&mut s.m, &p.outline(), 0., p.floor + 3.4);
}
