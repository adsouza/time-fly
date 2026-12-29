//! A castle-like US armory, generic to the armories' table (`timefly_core::landmarks::armories`).
//!
//! After the railway strikes of 1877 the states built their militias such armories in the middle of
//! the cities, to look as if a mob could not take them. They share one plan: a head house of offices
//! and company rooms on the street, with battlements, slits for rifles and towers, a gate wide enough
//! for a column of fours, and behind it a drill hall under one great roof. The table gives each its
//! size, its masonry and its own towers.
//!
//! `+x` runs from the back of the drill hall out to the street, so the front faces `+x`, and the left
//! end of the front as seen from the street is at `+z`.
use super::*;
use timefly_core::landmarks::params::armory::{
    Armory, ArmoryMasonry, ArmoryTower, DrillHallRoof, TowerPlan,
};

const PANE: Colour = [44, 52, 58];
const SHADE: Colour = [36, 32, 30];
const IRON: Colour = [58, 58, 60];
const ROOFING: Colour = [92, 92, 92];
const STAFF: Colour = [206, 206, 200];
const FLAG: [Colour; 3] = [[178, 34, 52], [240, 240, 236], [48, 54, 104]];

/// A floor of the head house, and the wall over its windows up to the parapet's top (m).
const FLOOR: f32 = 4.4;
const PARAPET: f32 = 2.4;
/// How far a corbelled wall top stands out (m).
const CORBEL: f32 = 0.4;
/// The teeth of a battlement: their height, width and thickness (m).
const TEETH: [f32; 3] = [1.1, 1.2, 0.5];
const STAFF_M: f32 = 7.;

type Skin = (Colour, Finish);

/// What the walls are laid in: the rough stone of their foot, the wall over it and its trim.
struct Fabric {
    foot: Skin,
    wall: Skin,
    trim: Skin,
}

fn fabric(m: ArmoryMasonry) -> Fabric {
    let stone = |c: Colour| (c, Finish::Stone);
    let brick = |c: Colour| (c, Finish::Brick);
    let (foot, wall, trim) = match m {
        ArmoryMasonry::Brownstone => (
            stone([126, 78, 62]),
            brick([156, 80, 60]),
            stone([112, 68, 54]),
        ),
        ArmoryMasonry::Red => (
            stone([150, 142, 128]),
            brick([164, 78, 58]),
            stone([188, 178, 158]),
        ),
        ArmoryMasonry::Buff => (
            stone([150, 134, 108]),
            brick([196, 162, 112]),
            stone([176, 158, 126]),
        ),
        ArmoryMasonry::Grey => (
            stone([134, 132, 126]),
            stone([158, 155, 147]),
            stone([178, 175, 166]),
        ),
        ArmoryMasonry::Sandstone => (
            stone([128, 74, 60]),
            stone([150, 88, 70]),
            stone([170, 108, 88]),
        ),
    };
    Fabric { foot, wall, trim }
}

/// One armory's plan, in model space.
struct Plan<'a> {
    p: &'a Armory,
    f: Fabric,
    /// The head house: its middle and its size.
    head: [f32; 4],
    /// The top of the head house's rough stone foot, and of its parapet.
    foot: f32,
    top: f32,
    /// The width of the bay round the gate.
    bay: f32,
}

impl<'a> Plan<'a> {
    fn of(p: &'a Armory) -> Self {
        let [depth, wide] = p.size_m;
        // The walls stand back from the edges, so that the towers stand out from them.
        let lip = (0.05 * wide).clamp(0.9, 2.2);
        let head_m = p.head_m.min(depth) - lip;
        let top = 1.2 + FLOOR * f32::from(p.floors) + PARAPET;
        Self {
            p,
            f: fabric(p.masonry),
            head: [
                0.5 * depth - lip - 0.5 * head_m,
                0.,
                head_m,
                wide - 2. * lip,
            ],
            foot: 0.3 * top,
            top,
            bay: (0.2 * wide).clamp(6.5, 13.),
        }
    }

    /// Where the head house's front stands.
    fn front(&self) -> f32 {
        self.head[0] + 0.5 * self.head[2]
    }

    /// Where a share of the front, -1 at its left end, lies across the model.
    fn across(&self, share: f32) -> f32 {
        -0.5 * share * self.head[3]
    }

    fn lay(s: &mut Site, (c, finish): Skin, f: impl FnOnce(&mut Site, Colour)) {
        s.with_finish(finish, |s| f(s, c));
    }

    /// Where a tower's middle stands: its outer sides touch the footprint's edge.
    fn place(&self, &ArmoryTower(_, along, back, half, _): &ArmoryTower) -> Vec2 {
        let [depth, wide] = self.p.size_m;
        // The corbelled top stands out over the tower's foot.
        let r = half + CORBEL + 0.05;
        Vec2::new(
            (0.5 * depth - r) + (2. * r - depth) * back,
            -along * (0.5 * wide - r),
        )
    }

    fn block(&self, s: &mut Site, skin: &Skin, at: [f32; 4], lo: f32, hi: f32) {
        Self::lay(s, *skin, |s, c| s.block(c, at, lo, hi));
    }

    /// The machicolated parapet round a wall top: a corbelled band over a row of slots, with teeth.
    fn parapet(&self, s: &mut Site, wall: Wall, len: f32, top: f32) {
        if !s.near() {
            return;
        }
        let band = top - 0.62 * PARAPET;
        Self::lay(s, self.f.wall, |s, c| {
            let part = s.m.part(c);
            let ends = [-0.5 * len - CORBEL, 0.5 * len + CORBEL];
            wall.bar(part, ends, [band, top], [0., CORBEL]);
            let n = (len / (2. * TEETH[1])).round().max(1.) as usize;
            for u in bays(len, n) {
                let tooth = [u - 0.5 * TEETH[1], u + 0.5 * TEETH[1]];
                wall.bar(
                    part,
                    tooth,
                    [top, top + TEETH[0]],
                    [CORBEL - TEETH[2], CORBEL],
                );
            }
        });
        if s.full() {
            let n = (len / 1.5).round().max(1.) as usize;
            let part = s.m.part(SHADE);
            for u in bays(len, n) {
                let slot = Opening::new(u, 0.6, band - 1.3, band - 0.02, Head::Round);
                wall.pane(part, slot, 0.06);
            }
        }
    }

    /// The four walls' parapets of a box.
    fn crown(&self, s: &mut Site, rect: [f32; 4], top: f32) {
        for (wall, len) in Wall::sides(rect, s.lod) {
            self.parapet(s, wall, len, top);
        }
    }

    /// A slit for a rifle, framed in the trim's stone.
    fn slit(&self, s: &mut Site, wall: Wall, u: f32, y: f32) {
        let slit = Opening::new(u, 0.45, y, y + 1.9, Head::Flat);
        Self::lay(s, self.f.trim, |s, trim| {
            s.window([SHADE, trim], wall, slit)
        });
    }

    /// The head house's walls, floors of windows and battlements.
    fn head_house(&self, s: &mut Site) {
        let [x, z, l, w] = self.head;
        self.block(s, &self.f.wall, self.head, 0., self.top);
        let foot = [x, z, l + 0.4, w + 0.4];
        self.block(s, &self.f.foot, foot, 0., self.foot);
        Self::lay(s, self.f.trim, |s, c| {
            s.course(c, foot, [self.foot - 0.1, self.foot + 0.35], 0.12);
        });
        s.course(
            ROOFING,
            [x, z, l - 1.2, w - 1.2],
            [self.top - 0.1, self.top + 0.06],
            0.,
        );
        self.crown(s, self.head, self.top);
        for (i, (wall, len)) in Wall::sides(self.head, s.lod).into_iter().enumerate() {
            // The back wall rises from the drill hall's roof.
            if i != 3 {
                self.floors(s, wall, len);
            }
        }
    }

    /// Whether `u` along the wall lies behind a tower or the gate's bay, or by the wall's end.
    fn hidden(&self, wall: Wall, u: f32, len: f32) -> bool {
        let q = wall.point(u, 0., 0.).xz();
        let gate = Vec2::new(self.front(), self.across(self.p.gate));
        let behind = |t: &ArmoryTower| self.place(t).distance(q) < 1.15 * t.3 + 1.;
        0.5 * len - u.abs() < 1.
            || (wall.out.x > 0.5 && q.distance(gate) < 0.5 * self.bay + 1.)
            || self.p.towers.iter().any(behind)
    }

    /// The windows of the head house on one wall: slits in the foot, tall windows above and round
    /// heads at the top.
    fn floors(&self, s: &mut Site, wall: Wall, len: f32) {
        if !s.near() {
            return;
        }
        let n = (len / 3.6).round().max(1.) as usize;
        let stories = usize::from(self.p.floors);
        for u in bays(len, n).filter(|&u| !self.hidden(wall, u, len)) {
            self.slit(
                s,
                Wall {
                    at: wall.at + wall.out * 0.2,
                    ..wall
                },
                u,
                1.5,
            );
            for i in 1..stories {
                let y = 1.4 + FLOOR * i as f32;
                if y < self.foot + 0.6 {
                    self.slit(
                        s,
                        Wall {
                            at: wall.at + wall.out * 0.2,
                            ..wall
                        },
                        u,
                        y - 0.6,
                    );
                    continue;
                }
                let head = if i + 1 == stories {
                    Head::Round
                } else {
                    Head::Flat
                };
                let window = Opening::new(u, 1.3, y, y + 2.5, head);
                Self::lay(s, self.f.trim, |s, c| s.window([PANE, c], wall, window));
            }
        }
    }

    /// The gate: a great arch in a bay that stands forward, under its own battlements or a gable.
    fn gate(&self, s: &mut Site) {
        let deep = 0.75;
        let z = self.across(self.p.gate);
        let rect = [self.front() + 0.5 * deep - 0.5, z, deep + 1., self.bay];
        let top = self.top + if self.p.gable { 0. } else { 1.3 };
        self.block(s, &self.f.wall, rect, 0., top);
        let foot = [rect[0] + 0.08, z, rect[2] + 0.16, self.bay + 0.3];
        self.block(s, &self.f.foot, foot, 0., self.foot);
        self.crown(s, rect, top);
        let wall = Wall::new([self.front() + deep, z], [1., 0.], s.lod);
        let w = 0.62 * self.bay;
        let high = (0.6 * self.top).min(0.5 * w + 4.2);
        let arch = Opening::new(0., w, 0.02, high, Head::Round);
        // The arch is drawn at every distance: it is what the front is known by.
        let ring = (0.17 * w).clamp(0.7, 1.4);
        Self::lay(s, self.f.trim, |s, c| {
            wall.frame(s.m.part(c), arch, ring, 0.42);
        });
        wall.pane(s.m.part(SHADE), arch, 0.24);
        self.portcullis(s, wall, w, high);
        self.over_gate(s, wall, high + ring);
        if self.p.gable {
            self.gate_gable(s, z, top);
        }
    }

    /// The iron grille in the head of the gate's arch, half let down.
    fn portcullis(&self, s: &mut Site, wall: Wall, w: f32, high: f32) {
        if !s.full() {
            return;
        }
        let part = s.m.part(IRON);
        let spring = high - 0.5 * w;
        let n = (w / 0.6) as usize;
        for u in bays(w, n) {
            let up = spring + (0.25 * w * w - u * u).max(0.).sqrt();
            wall.bar(part, [u - 0.05, u + 0.05], [0.55 * high, up], [0.26, 0.36]);
        }
        for k in 0..4 {
            let y = 0.58 * high + 0.8 * k as f32;
            let half = if y < spring {
                0.5 * w
            } else {
                (0.25 * w * w - (y - spring).powi(2)).max(0.).sqrt()
            };
            wall.bar(part, [-half, half], [y, y + 0.1], [0.26, 0.38]);
        }
    }

    /// Three tall windows together over the gate.
    fn over_gate(&self, s: &mut Site, wall: Wall, from: f32) {
        let [lo, hi] = [from + 1., self.top - PARAPET - 0.9];
        if hi - lo < 1.4 {
            return;
        }
        let lo = lo.max(hi - 3.2);
        for u in [-1.9, 0., 1.9] {
            let window = Opening::new(u, 1.2, lo, hi, Head::Round);
            Self::lay(s, self.f.trim, |s, c| s.window([PANE, c], wall, window));
        }
    }

    /// A steep gable over the gate, between two stone finials.
    fn gate_gable(&self, s: &mut Site, z: f32, y: f32) {
        let rise = 0.62 * self.bay;
        let x = self.front() - 0.4;
        let half = 0.5 * self.bay;
        let gable =
            |half: f32, y: f32, rise: f32| [[-half, y], [half, y], [0., y + rise]].map(Vec2::from);
        Self::lay(s, self.f.wall, |s, c| {
            along(s, c, [x, z], &gable(half, y, rise), 2.2);
        });
        Self::lay(s, self.f.trim, |s, c| {
            along(
                s,
                c,
                [x - 0.2, z],
                &gable(half + 0.4, y + 0.3, rise + 0.5),
                1.2,
            );
            for side in [-1., 1.] {
                let p = [x + 0.7, z + side * half];
                s.roundel(
                    c,
                    p,
                    &[(0.7, y), (0.7, y + 3.), (0.95, y + 3.4), (0., y + 4.4)],
                );
            }
        });
        s.m.collide(
            Vec3::new(x, y + 0.3 * rise, z),
            Vec3::new(2.2, 0.6 * rise, 1.3 * half),
        );
    }

    /// The drill hall: long walls between buttresses, under one roof along its longer side.
    fn drill_hall(&self, s: &mut Site) {
        if self.p.hall <= 0. {
            return;
        }
        let back = -0.5 * self.p.size_m[0] + 0.3;
        let deep = self.head[0] - 0.5 * self.head[2] - back;
        let wide = self.p.hall * self.head[3];
        if deep < 6. {
            return;
        }
        let at = Vec2::new(back + 0.5 * deep, 0.);
        if deep >= 0.8 * wide {
            // Its ridge runs back from the street.
            s.placed(at, 0.5 * PI, |s| self.shed(s, wide, deep));
        } else {
            s.placed(at, 0., |s| self.shed(s, deep, wide));
        }
    }

    /// The hall about the origin, its roof `span` wide across `x` and `long` along `z`.
    fn shed(&self, s: &mut Site, span: f32, long: f32) {
        let eaves = (0.62 * self.top).min(5. + 0.09 * span);
        let [w, l] = [span - 1.2, long];
        self.block(s, &self.f.wall, [0., 0., w, l], 0., eaves);
        self.block(s, &self.f.foot, [0., 0., w + 0.3, l + 0.1], 0., 0.3 * eaves);
        self.bays_of_hall(s, w, l, eaves);
        let roof = match self.p.roof {
            DrillHallRoof::Flat => {
                let deck = [0., 0., w - 1., l - 1.];
                s.course(ROOFING, deck, [eaves - 0.1, eaves + 0.06], 0.);
                self.crown(s, [0., 0., w, l], eaves);
                return;
            }
            DrillHallRoof::Gable => {
                vec![
                    Vec2::new(-0.5 * w, eaves),
                    Vec2::new(0.5 * w, eaves),
                    Vec2::new(0., eaves + (0.26 * w).min(11.)),
                ]
            }
            DrillHallRoof::Vault => {
                let rise = (0.27 * w).min(21.);
                vault(w, eaves, rise, s.steps(18, 12, 6))
            }
        };
        castles::section(&mut s.m, ROOFING, &roof, -0.5 * l + 0.7, 0.5 * l - 0.7);
        // The end walls rise past the roof as gables, coped in stone.
        let coping = |grow: f32| -> Vec<Vec2> {
            let grown = |p: &Vec2| Vec2::new(p.x, p.y + if p.y > eaves { grow } else { 0. });
            roof.iter().map(grown).collect()
        };
        for end in [-1., 1.] {
            let z = |a: f32, b: f32| {
                let [a, b] = [end * (0.5 * l - a), end * (0.5 * l - b)];
                [a.min(b), a.max(b)]
            };
            let [z0, z1] = z(0.7, 0.);
            Self::lay(s, self.f.wall, |s, c| {
                castles::section(&mut s.m, c, &coping(0.7), z0, z1);
            });
            let [z0, z1] = z(0.6, 0.1);
            Self::lay(s, self.f.trim, |s, c| {
                castles::section(&mut s.m, c, &coping(1.), z0, z1);
            });
            self.end_window(s, end * 0.5 * l, [w, eaves]);
        }
        roof_colliders(s, &roof, l);
        self.skylight(s, &roof, [w, l]);
    }

    /// The buttresses down both sides of the hall and the windows between them.
    fn bays_of_hall(&self, s: &mut Site, w: f32, l: f32, eaves: f32) {
        if !s.near() {
            return;
        }
        let n = (l / 6.5).round().max(2.) as usize;
        for side in [-1., 1.] {
            Self::lay(s, self.f.wall, |s, c| {
                for i in 0..=n {
                    let z = (l - 1.) * (i as f32 / n as f32 - 0.5);
                    let foot = [side * 0.5 * w, z, 1.1, 1.];
                    s.taper(c, foot, 0., eaves + 0.4, [0.7, 1.]);
                }
            });
            let wall = Wall::new([side * 0.5 * w, 0.], [side, 0.], s.lod);
            for u in bays(l - 1., n) {
                let window = Opening::new(u, 2., 0.42 * eaves, eaves - 0.9, Head::Round);
                Self::lay(s, self.f.trim, |s, c| s.window([PANE, c], wall, window));
            }
        }
    }

    /// The great round window high in an end wall.
    fn end_window(&self, s: &mut Site, z: f32, [w, eaves]: [f32; 2]) {
        let wall = Wall::new([0., z], [0., z.signum()], s.lod);
        let wide = 0.3 * w;
        let window = Opening::new(0., wide, eaves, eaves + 0.62 * wide, Head::Round);
        Self::lay(s, self.f.trim, |s, c| s.window([PANE, c], wall, window));
        if s.full() {
            let part = s.m.part(IRON);
            for u in bays(wide, 5).skip(1).step_by(2) {
                wall.bar(
                    part,
                    [u - 0.1, u + 0.1],
                    [eaves, eaves + 0.5 * wide],
                    [0.05, 0.2],
                );
            }
        }
    }

    /// The glazed lantern along the roof's crown, which lit the drill floor.
    fn skylight(&self, s: &mut Site, roof: &[Vec2], [w, l]: [f32; 2]) {
        if !s.near() || w < 18. {
            return;
        }
        let crown = roof.iter().map(|p| p.y).fold(0., f32::max);
        let at = [0., 0., 0.13 * w, 0.8 * l];
        s.block(PANE, at, crown - 1.6, crown + 0.7);
        let cap = [0., 0., 0.13 * w + 0.6, 0.8 * l + 0.6];
        s.taper(ROOFING, cap, crown + 0.7, crown + 1.5, [0.3, 0.8 * l]);
    }

    /// One tower: a rough battered foot, its shaft with slits, and a corbelled crown.
    fn tower(&self, s: &mut Site, t: &ArmoryTower) {
        let &ArmoryTower(plan, along, back, half, high) = t;
        let p = self.place(t);
        if plan == TowerPlan::Square {
            return self.square_tower(s, t, p);
        }
        let n = match plan {
            TowerPlan::Octagon => 8,
            _ => s.steps(26, 16, 10),
        };
        let crown = high - PARAPET;
        Self::lay(s, self.f.wall, |s, c| {
            let slim = 0.94 * half;
            let out = half + CORBEL;
            s.post(
                c,
                p,
                &[
                    (0.98 * half, 0.),
                    (slim, crown - 0.4),
                    (out, crown + 0.6),
                    (out, high),
                ],
                n,
            );
            let lod = s.lod;
            let teeth = (PI * out / TEETH[1]).round().max(5.) as usize;
            if s.near() {
                let part = s.m.part(c);
                for i in 0..teeth {
                    let wall = Wall::round(p, out, TAU * i as f32 / teeth as f32, lod);
                    let m = 0.5 * TEETH[1];
                    wall.bar(part, [-m, m], [high, high + TEETH[0]], [-TEETH[2], 0.02]);
                }
            }
        });
        let foot = self.foot.min(0.4 * high);
        Self::lay(s, self.f.foot, |s, c| {
            s.post(c, p, &[(1.06 * half, 0.), (1.02 * half, foot)], n);
        });
        Self::lay(s, self.f.trim, |s, c| {
            if s.near() {
                let r = 1.05 * half;
                for y in [foot, 0.5 * (foot + crown)] {
                    s.post(c, p, &[(r, y), (r, y + 0.4)], n);
                }
            }
        });
        if s.full() {
            let lod = s.lod;
            let slots = (TAU * half / 1.3).round() as usize;
            let part = s.m.part(SHADE);
            for i in 0..slots {
                let wall = Wall::round(p, 0.95 * half, TAU * i as f32 / slots as f32, lod);
                let slot = Opening::new(0., 0.5, crown - 1.9, crown - 0.5, Head::Round);
                wall.pane(part, slot, 0.08);
            }
        }
        for a in outward(along, back) {
            // An octagon's flat sides lie between its corners.
            let (a, r) = match plan {
                TowerPlan::Octagon => (a + PI / 8., half * (PI / 8.).cos()),
                _ => (a, half),
            };
            self.slits(s, Wall::round(p, r, a, s.lod), foot, crown);
        }
    }

    fn square_tower(&self, s: &mut Site, t: &ArmoryTower, p: Vec2) {
        let &ArmoryTower(_, along, back, half, high) = t;
        let side = 2. * half;
        let rect = [p.x, p.y, side, side];
        let foot = self.foot.min(0.4 * high);
        self.block(s, &self.f.wall, rect, 0., high);
        let grown = [p.x, p.y, side + 0.5, side + 0.5];
        self.block(s, &self.f.foot, grown, 0., foot);
        Self::lay(s, self.f.trim, |s, c| {
            for y in [foot, 0.5 * (foot + high)] {
                s.course(c, rect, [y, y + 0.4], 0.32);
            }
        });
        s.course(ROOFING, rect, [high - 0.1, high + 0.06], -0.3);
        self.crown(s, rect, high);
        for a in outward(along, back) {
            self.slits(s, Wall::round(p, half, a, s.lod), foot, high - PARAPET);
        }
    }

    /// A column of slits up one side of a tower.
    fn slits(&self, s: &mut Site, wall: Wall, foot: f32, crown: f32) {
        if !s.near() {
            return;
        }
        self.slit(
            s,
            Wall {
                at: wall.at + wall.out * 0.25,
                ..wall
            },
            0.,
            0.45 * foot,
        );
        let n = ((crown - 2.4 - foot) / 4.6).max(0.) as usize;
        for i in 0..n {
            let y = foot + 1.4 + 4.6 * i as f32;
            self.slit(s, wall, 0., y);
        }
    }

    /// The flag over the tallest tower, or over the gate where there is none.
    fn flag(&self, s: &mut Site) {
        if !s.near() {
            return;
        }
        let tallest = self.p.towers.iter().max_by(|a, b| a.4.total_cmp(&b.4));
        let (p, y) = tallest.map_or(
            (Vec2::new(self.head[0], self.across(self.p.gate)), self.top),
            |t| (self.place(t), t.4),
        );
        let top = y + STAFF_M;
        s.beam(STAFF, point(p, y - 0.1), point(p, top), 0.09);
        // It flies to the left of the front in the west wind, a little slack.
        let cloth = |u: f32, v: f32| {
            let wave = 0.3 * u * (7. * u).sin();
            Vec3::new(
                p.x + wave,
                top - 0.2 - 2. * v - 0.3 * u * u,
                p.y + 0.1 + 3.4 * u,
            )
        };
        let folds = s.steps(6, 2, 1);
        let mut sheet = |c: Colour, [u1, v0, v1]: [f32; 3], lift: f32| {
            let part = s.m.part(c);
            for i in 0..folds {
                let [a, b] = [i, i + 1].map(|k| u1 * k as f32 / folds as f32);
                for out in [Vec3::X, Vec3::NEG_X] {
                    let ring =
                        [(a, v0), (b, v0), (b, v1), (a, v1)].map(|(u, v)| cloth(u, v) + lift * out);
                    face(part, &ring, out);
                }
            }
        };
        let stripe = |k: usize| k as f32 / 13.;
        for k in 0..13 {
            sheet(FLAG[k % 2], [1., stripe(k), stripe(k + 1)], 0.01);
        }
        sheet(FLAG[2], [0.4, 0., stripe(7)], 0.03);
    }
}

/// The bearings (from `+x` toward `+z`) that a tower's slits look along: the street, and past the
/// ends of the front.
fn outward(along: f32, back: f32) -> Vec<f32> {
    let mut to = Vec::new();
    if back < 0.5 {
        to.push(0.);
    }
    if along < -0.6 {
        to.push(0.5 * PI);
    }
    if along > 0.6 {
        to.push(-0.5 * PI);
    }
    if back > 0.8 {
        to.push(PI);
    }
    to
}

/// The outline `(across, up)` of a segmental vault of `n` flats, from its springing round over its
/// crown.
fn vault(w: f32, eaves: f32, rise: f32, n: usize) -> Vec<Vec2> {
    let r = (0.25 * w * w + rise * rise) / (2. * rise);
    let half = (0.5 * w / r).asin();
    (0..=n)
        .map(|i| {
            let a = half * (1. - 2. * i as f32 / n as f32);
            Vec2::new(r * a.sin(), eaves + rise - r + r * a.cos())
        })
        .collect()
}

/// A solid of the outline `(across, up)` that runs `long` along `x` about `at`, without a box to hit.
fn along(s: &mut Site, c: Colour, at: [f32; 2], outline: &[Vec2], long: f32) {
    s.placed(at.into(), 0.5 * PI, |s| {
        castles::section(&mut s.m, c, outline, -0.5 * long, 0.5 * long);
    });
}

/// Boxes under a roof, one on another, so the fly can skim it.
fn roof_colliders(s: &mut Site, roof: &[Vec2], long: f32) {
    let lo = roof[0].y;
    let hi = roof.iter().map(|p| p.y).fold(lo, f32::max);
    let half_at = |y: f32| {
        let mut half = 0_f32;
        for (p, q) in roof.iter().zip(roof.iter().cycle().skip(1)) {
            if (p.y - y) * (q.y - y) <= 0. && (p.y - q.y).abs() > 1e-3 {
                half = half.max(p.lerp(*q, (y - p.y) / (q.y - p.y)).x.abs());
            }
        }
        half
    };
    let n = 5;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| lo + (hi - lo) * k as f32 / n as f32);
        let mid = 0.5 * (a + b);
        s.m.collide(
            Vec3::new(0., mid, 0.),
            Vec3::new(2. * half_at(mid), b - a, long),
        );
    }
}

/// Draws the armory `p`.
pub(super) fn draw(s: &mut Site, p: &Armory) {
    let plan = Plan::of(p);
    plan.drill_hall(s);
    plan.head_house(s);
    plan.gate(s);
    for t in &p.towers {
        plan.tower(s, t);
    }
    plan.flag(s);
}

#[cfg(test)]
#[path = "armory_tests.rs"]
mod tests;
