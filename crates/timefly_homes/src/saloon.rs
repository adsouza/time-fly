//! The saloon of a town of the American West: one long room behind swinging half doors, the bar
//! down its left side before a looking glass and shelves of bottles, card tables down the right,
//! a stove and a piano at the back. It stands within the open walls of its form
//! (`timefly_settlement::meshes::frontier`), so nothing is cut for it, and it is lit and drawn as
//! the homes are ([`crate::build`]).
//!
//! Half doors were rarer than films have them, and most saloons had full doors to shut behind
//! them; every one has them here, with the full doors left out.

use bevy_math::{Vec2, Vec3};
use bevy_mesh::Mesh;
use timefly_core::settlement::architecture::Design;
use timefly_core::settlement::frontier_town::{FLOOR_M, FrontierLot};
use timefly_settlement::meshes::frontier::{SALOON_DOOR, SALOON_ROOM, SALOON_SIGN};

use crate::build::{Hour, INSET_M, Inside, Space, mesh, meshes};
use crate::facade::Rect;
use crate::furnish::{Furniture, Mirror};
use crate::layout::Role;
use crate::light::light;
use crate::patch::{
    Lamp, Patch, Solid, Stand, Surface as S, Tint, block, flat, mix, shade, tint, turned,
};
use crate::plan::{Gap, Home, Opening, Room, Run};
use crate::rooms::room;
use crate::stock::{Glass, Piece, make};
use crate::style::{Dice, Place, Style, style};

/// How far (m) the lining stands in from the building's walls, and from its front wall, whose
/// windows are set in it.
const LINING_M: f32 = 0.02;
const FRONT_M: f32 = 0.12;
/// The half doors' leaves (m): from the hinge to the free edge, their thickness, and their foot
/// and head over the floor.
pub const LEAF_M: [f32; 2] = [0.80, 0.035];
pub const LEAF_Y: [f32; 2] = [0.45, 1.5];

/// One of the two half doors, which hangs free and swings both ways.
#[derive(Clone, Debug)]
pub struct Leaf {
    /// Its hinge at its foot, in the building's axes.
    pub hinge: Vec3,
    /// The way it reaches from there when shut: 1 along x, or -1.
    pub towards: f32,
    /// It, about its hinge, reaching along x; lit by the sun, not here.
    pub mesh: Mesh,
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Where `back` metres from the front of the boardwalk is along the building's own z.
fn z_of(back: f32) -> f32 {
    let deep = FrontierLot::of(Design::Saloon).map_or(0.0, |l| l.depth_m as f32);
    deep / 2.0 - back
}

/// The room as a home of one, its door open and a window on each side of it.
fn plan(seed: u32) -> Home {
    let ([half], [front, back], ceiling) = SALOON_ROOM;
    let x = half - LINING_M;
    let (near, far) = (z_of(front) - FRONT_M, z_of(back) + LINING_M);
    let floor = FLOOR_M + LINING_M;
    let run = |a: [f32; 2], b: [f32; 2], openings| Run {
        a: a.into(),
        b: b.into(),
        thick: FRONT_M,
        side: None,
        openings,
    };
    let opening = |mid: f32, half: f32, y: [f32; 2], gap| Opening {
        rect: Rect {
            lo: Vec2::new(x + mid - half, y[0]),
            hi: Vec2::new(x + mid + half, y[1]),
        },
        gap,
    };
    let [door, head] = SALOON_DOOR;
    let shut = Gap::Window { open: false };
    let gaps = vec![
        opening(-2.6, 0.75, [floor + 0.75, floor + 2.15], shut),
        opening(
            0.0,
            door - 0.01,
            [floor, head - 0.01],
            Gap::Door { open: true },
        ),
        opening(2.6, 0.75, [floor + 0.75, floor + 2.15], shut),
    ];
    let corners = [[-x, far], [x, far], [x, near], [-x, near]];
    let walls = (0..4)
        .map(|k| {
            let own = if k == 2 { gaps.clone() } else { Vec::new() };
            run(corners[k], corners[(k + 1) % 4], own)
        })
        .collect();
    Home {
        rooms: vec![Room {
            role: Role::Saloon,
            storey: 0,
            y: [floor, ceiling - LINING_M],
            roof: Vec::new(),
            walls,
        }],
        stairs: Vec::new(),
        ways: Vec::new(),
        seed,
        flat: false,
    }
}

/// How it is done up: raw boards in the first years, wallpaper over panelling once the railway
/// brought it.
fn finish(place: &Place, seed: u32) -> Style {
    let mut s = style(place, seed);
    let mut dice = Dice::new(seed ^ 0x5a10_0b17);
    let early = place.year.0 < 1870.0;
    if early {
        s.wall = (S::Boards, shade(tint(0x9a7750), dice.between(0.85, 1.1)));
        s.dado = None;
    } else {
        let paper = dice.pick(&[0x8d3b36, 0x5b7360, 0xb08d52, 0x6b5a78]);
        let look = if dice.chance(0.6) {
            S::Flowers
        } else {
            S::Stripes
        };
        s.wall = (look, tint(paper));
        s.dado = Some((S::Boards, tint(0x5a3820)));
    }
    s.floor = (S::Boards, shade(tint(0x7a5a3c), dice.between(0.85, 1.05)));
    s.ceiling = (S::Boards, tint(if early { 0x8c6d4a } else { 0xcfc3a6 }));
    s.beams = early.then(|| tint(0x5d4329));
    s.wood = mix(tint(0x4a2817), tint(0x6d4022), dice.roll());
    s.metal = tint(0xc09a45);
    s
}

/// What is set out in the room so far.
struct Fitting<'a> {
    style: &'a Style,
    dice: Dice,
    floor: f32,
    patches: Vec<Patch>,
    out: Furniture,
}

impl Fitting<'_> {
    fn block(&mut self, s: S, c: Tint, lo: Vec3, hi: Vec3) {
        block(s, c, lo, hi, &mut self.patches);
    }

    fn turned(&mut self, s: S, c: Tint, foot: Vec3, sides: u32, profile: &[[f32; 2]]) {
        turned(s, c, foot, profile, sides, &mut self.patches);
    }

    fn solid(&mut self, lo: Vec3, hi: Vec3) {
        self.out.solids.push(Solid::between(lo, hi));
    }

    /// A piece of the homes' stock with the middle of its back at `at` on the floor.
    fn stock(&mut self, piece: Piece, at: [f32; 2], front: Vec2, up: f32) {
        let made = make(piece, self.style, self.dice.clone().pick(&[1, 7, 19, 40]));
        let stand = Stand {
            at: v(at[0], self.floor + up, at[1]),
            front,
        };
        self.patches.extend(made.patches.into_iter().map(|p| Patch {
            at: p.at.map(|c| stand.place(c)),
            normal: p.normal.map(|n| stand.turn(n)),
            ..p
        }));
        self.out
            .solids
            .extend(made.solids.iter().map(|[lo, hi]| Solid {
                centre: stand.place((*lo + *hi) / 2.0),
                half: (*hi - *lo) / 2.0,
                along: stand.right(),
            }));
        self.out.lamps.extend(made.lamp.map(|l| {
            let at = stand.place(l.at);
            (0, Lamp { at, ..l })
        }));
    }

    /// A bottle, `h` high.
    fn bottle(&mut self, foot: Vec3, h: f32) {
        let hue = self
            .dice
            .pick(&[0x5a3212, 0x2f4a2a, 0x8a5a1c, 0xb9a98a, 0x3a2413, 0x7a2a1c]);
        let r = 0.038;
        self.turned(
            S::Plain,
            tint(hue),
            foot,
            6,
            &[
                [r, 0.0],
                [r, h * 0.62],
                [r * 0.35, h * 0.76],
                [r * 0.35, h],
                [0.0, h],
            ],
        );
    }

    /// The bar with its brass rail, and behind it the shelves of bottles round the glass.
    fn bar(&mut self, wall: f32, z: [f32; 2]) {
        let (wood, y) = (self.style.wood, self.floor);
        let brass = self.style.metal;
        let (inner, front) = (wall + 1.35, wall + 1.95);
        self.block(S::Wood, wood, v(inner, y, z[0]), v(front, y + 1.04, z[1]));
        let top = shade(wood, 0.75);
        self.block(
            S::Wood,
            top,
            v(inner - 0.04, y + 1.04, z[0] - 0.06),
            v(front + 0.1, y + 1.1, z[1] + 0.06),
        );
        // Raised panels down the front, and the foot rail on its brackets.
        let panels = ((z[1] - z[0]) / 0.95).floor();
        let each = (z[1] - z[0]) / panels;
        for k in 0..panels as u32 {
            let from = z[0] + each * k as f32;
            self.block(
                S::Wood,
                shade(wood, 1.3),
                v(front, y + 0.24, from + 0.08),
                v(front + 0.025, y + 0.92, from + each - 0.08),
            );
            self.block(
                S::Plain,
                brass,
                v(front, y + 0.15, from + each / 2.0 - 0.015),
                v(front + 0.17, y + 0.18, from + each / 2.0 + 0.015),
            );
        }
        self.block(
            S::Plain,
            brass,
            v(front + 0.15, y + 0.17, z[0]),
            v(front + 0.2, y + 0.22, z[1]),
        );
        self.solid(
            v(inner - 0.04, y, z[0] - 0.06),
            v(front + 0.1, y + 1.1, z[1] + 0.06),
        );
        // Glasses and a bottle or two stand about on it.
        for k in 0..9 {
            let at = v(
                self.dice.between(inner + 0.1, front),
                y + 1.1,
                z[0] + (z[1] - z[0]) * (k as f32 + self.dice.roll()) / 9.0,
            );
            if self.dice.chance(0.3) {
                self.bottle(at, 0.29);
            } else {
                let glass = tint(0xc9d2cf);
                self.turned(
                    S::Plain,
                    glass,
                    at,
                    6,
                    &[[0.026, 0.0], [0.034, 0.09], [0.0, 0.05]],
                );
            }
        }
        self.back_bar(wall, [z[0] + 0.7, z[1] - 0.7]);
    }

    fn back_bar(&mut self, wall: f32, z: [f32; 2]) {
        let (wood, y) = (self.style.wood, self.floor);
        let (deep, mid) = (wall + 0.42, (z[0] + z[1]) / 2.0);
        self.block(S::Wood, wood, v(wall, y, z[0]), v(deep, y + 0.95, z[1]));
        self.block(
            S::Wood,
            shade(wood, 0.75),
            v(wall, y + 0.95, z[0] - 0.04),
            v(deep + 0.04, y + 1.0, z[1] + 0.04),
        );
        // Four columns under a cornice; the glass hangs between the middle two.
        let glass = 1.3;
        for at in [z[0], mid - glass - 0.14, mid + glass, z[1] - 0.14] {
            self.block(
                S::Wood,
                shade(wood, 1.2),
                v(wall, y + 1.0, at),
                v(wall + 0.2, y + 2.5, at + 0.14),
            );
        }
        self.block(
            S::Wood,
            wood,
            v(wall, y + 2.5, z[0] - 0.06),
            v(wall + 0.3, y + 2.72, z[1] + 0.06),
        );
        self.block(
            S::Wood,
            shade(wood, 0.6),
            v(wall, y + 1.0, z[0] + 0.05),
            v(wall + 0.02, y + 2.5, z[1] - 0.05),
        );
        self.out.mirrors.push(Mirror {
            glass: Glass {
                middle: v(wall + 0.05, y + 1.78, mid),
                front: Vec2::X,
                size: Vec2::new(2.0 * glass, 1.3),
            },
            room: 0,
        });
        let sides = [
            [z[0] + 0.16, mid - glass - 0.16],
            [mid + glass + 0.16, z[1] - 0.16],
        ];
        for [from, to] in sides {
            for k in 0..3 {
                let shelf = y + 1.0 + 0.46 * k as f32;
                if k > 0 {
                    self.block(
                        S::Wood,
                        wood,
                        v(wall, shelf - 0.025, from - 0.03),
                        v(wall + 0.19, shelf, to + 0.03),
                    );
                }
                let mut at = from + 0.06;
                while at < to - 0.04 {
                    let h = self.dice.between(0.24, 0.33);
                    self.bottle(v(wall + 0.11, shelf, at), h);
                    at += self.dice.between(0.1, 0.17);
                }
            }
        }
        self.solid(v(wall, y, z[0]), v(deep, y + 1.0, z[1]));
        self.solid(v(wall, y + 1.0, z[0]), v(wall + 0.2, y + 2.72, z[1]));
    }

    /// A chair at `at`, facing `front`.
    fn chair(&mut self, at: Vec2, front: Vec2) {
        let c = shade(self.style.wood, 1.25);
        let stand = Stand {
            at: v(at.x, self.floor, at.y),
            front,
        };
        let first = self.patches.len();
        let (h, t) = (0.21, 0.035);
        for (x, z) in [(-h, -h), (h - t, -h), (-h, h - t), (h - t, h - t)] {
            let up = if z < 0.0 { 0.9 } else { 0.44 };
            self.block(S::Wood, c, v(x, 0.0, z), v(x + t, up, z + t));
        }
        self.block(S::Wood, c, v(-h, 0.43, -h), v(h, 0.47, h));
        for y in [0.6, 0.79] {
            self.block(S::Wood, c, v(-h, y, -h), v(h, y + 0.1, -h + 0.025));
        }
        for p in &mut self.patches[first..] {
            p.at = p.at.map(|q| stand.place(q));
            p.normal = p.normal.map(|n| stand.turn(n));
        }
        self.out.solids.push(Solid {
            centre: stand.place(v(0.0, 0.25, 0.0)),
            half: v(h, 0.25, h),
            along: stand.right(),
        });
    }

    /// A round table under green baize, with a game of cards left on it.
    fn card_table(&mut self, at: Vec2) {
        let (wood, y) = (self.style.wood, self.floor);
        let foot = v(at.x, y, at.y);
        self.turned(
            S::Wood,
            wood,
            foot,
            8,
            &[[0.3, 0.0], [0.28, 0.05], [0.06, 0.1], [0.06, 0.7]],
        );
        self.turned(
            S::Wood,
            shade(wood, 1.2),
            foot,
            20,
            &[[0.0, 0.7], [0.58, 0.7], [0.58, 0.75], [0.52, 0.75]],
        );
        self.turned(
            S::Cloth,
            tint(0x2c5a3a),
            foot,
            20,
            &[[0.53, 0.752], [0.0, 0.752]],
        );
        self.solid(foot + v(-0.55, 0.65, -0.55), foot + v(0.55, 0.78, 0.55));
        self.solid(foot + v(-0.1, 0.0, -0.1), foot + v(0.1, 0.7, 0.1));
        let top = y + 0.754;
        let turn = self.dice.roll();
        for k in 0..4 {
            let way = Vec2::from_angle((k as f32 + turn) * std::f32::consts::FRAC_PI_2);
            // Some have pushed their chairs back.
            let out = self.dice.between(0.72, 1.0);
            self.chair(at + way * out, -way);
            let hand = at + way * 0.36;
            for c in 0..5 {
                let to = hand + way.perp() * (c as f32 - 2.0) * 0.045;
                self.card(v(to.x, top + 0.001 * c as f32, to.y), way);
            }
            let chips = at + way * 0.24 + way.perp() * 0.16;
            let hue = self.dice.pick(&[0xa32a22, 0x23406b, 0xe8e0cc]);
            let high = self.dice.between(0.015, 0.06);
            self.turned(
                S::Plain,
                tint(hue),
                v(chips.x, top, chips.y),
                8,
                &[[0.02, 0.0], [0.02, high], [0.0, high]],
            );
        }
        self.bottle(v(at.x + 0.05, top, at.y - 0.04), 0.29);
    }

    /// A playing card lying at `at`, its long side towards `way`: a white face, or a red back.
    fn card(&mut self, at: Vec3, way: Vec2) {
        let (a, b) = (way * 0.044, way.perp() * 0.031);
        let corner = |p: Vec2| at + v(p.x, 0.0, p.y);
        let hue = if self.dice.chance(0.5) {
            0xeee8d8
        } else {
            0x9c3028
        };
        // Up is against the clock from above.
        self.patches.push(flat(
            S::Plain,
            tint(hue),
            [corner(-a - b), corner(-a + b), corner(a + b), corner(a - b)],
            Vec2::ZERO,
        ));
    }

    /// An oil lamp with a tin shade, hung from the ceiling at `at`.
    fn lamp(&mut self, at: Vec2, ceiling: f32) {
        let y = ceiling - 1.05;
        let foot = v(at.x, y, at.y);
        self.turned(
            S::Plain,
            self.style.metal,
            foot,
            8,
            &[[0.0, 0.0], [0.08, 0.02], [0.09, 0.09], [0.03, 0.12]],
        );
        let from = self.patches.len();
        self.turned(
            S::Plain,
            [2.6, 1.7, 0.7],
            foot + Vec3::Y * 0.12,
            8,
            &[[0.03, 0.0], [0.05, 0.07], [0.025, 0.2]],
        );
        for p in &mut self.patches[from..] {
            p.glows = true;
        }
        let tin = tint(0x4d5a4a);
        self.turned(
            S::Plain,
            tin,
            foot,
            12,
            &[[0.26, 0.27], [0.05, 0.4], [0.0, 0.4]],
        );
        self.turned(
            S::Plain,
            tint(0xd8cdb0),
            foot,
            12,
            &[[0.05, 0.39], [0.255, 0.265]],
        );
        self.turned(
            S::Plain,
            tint(0x2b2b2b),
            foot,
            4,
            &[[0.008, 0.4], [0.008, 1.05]],
        );
        self.out.lamps.push((
            0,
            Lamp {
                at: foot + Vec3::Y * 0.1,
                colour: [1.0, 0.68, 0.36],
                power: 0.75,
            },
        ));
    }

    fn spittoon(&mut self, at: Vec2) {
        let foot = v(at.x, self.floor, at.y);
        let brass = self.style.metal;
        self.turned(
            S::Plain,
            brass,
            foot,
            10,
            &[
                [0.09, 0.0],
                [0.12, 0.08],
                [0.06, 0.15],
                [0.14, 0.21],
                [0.05, 0.16],
                [0.0, 0.1],
            ],
        );
    }
}

fn furnish(home: &Home, style: &Style) -> (Furniture, Vec<Patch>) {
    let r = &home.rooms[0];
    let b = r.bounds();
    let mut f = Fitting {
        style,
        dice: Dice::new(home.seed ^ 0x0ba2_2001),
        floor: r.y[0],
        patches: Vec::new(),
        out: Furniture::default(),
    };
    let bar = [b.lo.y + 4.2, b.hi.y - 2.2];
    f.bar(b.lo.x, bar);
    for at in [[1.6, 3.6], [2.5, 0.6], [1.5, -2.3]] {
        f.card_table(at.into());
    }
    f.stock(Piece::Piano, [2.2, b.lo.y], Vec2::Y, 0.0);
    f.stock(Piece::IronStove, [-0.6, b.lo.y + 0.05], Vec2::Y, 0.0);
    // Its pipe goes on up through the ceiling.
    f.turned(
        S::Plain,
        tint(0x26262a),
        v(-0.6, r.y[0] + 2.0, b.lo.y + 0.29),
        8,
        &[[0.07, 0.0], [0.07, r.y[1] - r.y[0] - 2.0]],
    );
    for (x, z) in [(-3.8, 0.0), (-3.1, 0.0), (-3.45, 0.62)] {
        f.stock(Piece::Barrel, [x, b.lo.y + z], Vec2::Y, 0.0);
    }
    for z in [2.0, -0.9, -4.6] {
        f.stock(Piece::Picture, [b.hi.x, z], Vec2::NEG_X, 1.45);
    }
    for at in [
        [0.9, 3.4],
        [0.9, -0.4],
        [0.9, -4.2],
        [-2.6, 1.6],
        [-2.6, -2.6],
    ] {
        f.lamp(at.into(), r.y[1]);
    }
    for z in [bar[0] + 1.2, bar[1] - 1.3] {
        f.spittoon(Vec2::new(b.lo.x + 2.45, z));
    }
    (f.out, f.patches)
}

/// The daylight in the front windows' panes, whose outside is painted on the wall.
fn panes(home: &Home, night: f32) -> Vec<Patch> {
    let runs = home.rooms[0].walls.iter();
    let gaps = runs.flat_map(|w| w.openings.iter().map(move |o| (w, o)));
    gaps.filter(|(_, o)| matches!(o.gap, Gap::Window { .. }))
        .map(|(w, o)| {
            let (lo, hi) = (o.rect.lo, o.rect.hi);
            let at = |u, y| w.at(u, y, w.thick - 0.01);
            let day = 1.0 - 0.97 * night;
            let sky = [0.95, 1.05, 1.1].map(|c| c * day);
            let quad = [
                at(lo.x, lo.y),
                at(hi.x, lo.y),
                at(hi.x, hi.y),
                at(lo.x, hi.y),
            ];
            Patch {
                glows: true,
                ..flat(S::Plain, sky, quad, Vec2::ZERO)
            }
        })
        .collect()
}

/// A box leaning in its own plane: from `x[0]` to `x[1]`, its foot and head at each end.
fn rail(x: [f32; 2], ends: [[f32; 2]; 2], z: [f32; 2], c: Tint, out: &mut Vec<Patch>) {
    let first = out.len();
    block(S::Plain, c, v(0.0, 0.0, z[0]), v(1.0, 1.0, z[1]), out);
    for p in &mut out[first..] {
        let at = p.at.map(|q| {
            let [lo, hi] = ends[usize::from(q.x > 0.5)];
            v(x[usize::from(q.x > 0.5)], lo + (hi - lo) * q.y, q.z)
        });
        *p = flat(S::Plain, c, at, Vec2::ZERO);
    }
}

/// A half door about its hinge, its foot at 0 and reaching along x: slats between two stiles,
/// under a rail that dips towards the middle of the doorway.
fn leaf(c: Tint) -> Vec<Patch> {
    let [w, t] = LEAF_M;
    let h = LEAF_Y[1] - LEAF_Y[0];
    let (z, stile) = ([-t / 2.0, t / 2.0], 0.085);
    let low = h - 0.14;
    let mut out = Vec::new();
    rail([0.0, stile], [[0.0, h], [0.0, h]], z, c, &mut out);
    rail([w - stile, w], [[0.0, low], [0.0, low]], z, c, &mut out);
    let inner = [stile, w - stile];
    rail(inner, [[0.0, 0.11]; 2], z, c, &mut out);
    rail(inner, [[0.47, 0.56]; 2], z, c, &mut out);
    rail(
        inner,
        [[h - 0.13, h - 0.01], [low - 0.1, low]],
        z,
        c,
        &mut out,
    );
    let slat = |y: f32, out: &mut Vec<Patch>| {
        let first = out.len();
        block(
            S::Plain,
            shade(c, 0.85),
            v(inner[0], y, -0.006),
            v(inner[1], y + 0.075, 0.006),
            out,
        );
        // Each leans, its head to the street.
        for p in &mut out[first..] {
            p.at =
                p.at.map(|q| q + Vec3::Z * ((q.y - y) / 0.075 - 0.5) * 0.024);
        }
    };
    for k in 0..6 {
        slat(0.115 + 0.059 * k as f32, &mut out);
    }
    for k in 0..4 {
        slat(0.565 + 0.059 * k as f32, &mut out);
    }
    out
}

/// A letter's strokes in a box one wide and one high: each from `y[0]` to `y[1]`, with its two
/// sides at its foot and at its head.
type Stroke = ([f32; 2], [f32; 2], [f32; 2]);

fn strokes(letter: char) -> Vec<Stroke> {
    // Heavy across and light up and down, as the wood type of the day was.
    let (t, u) = (0.23, 0.77);
    let bar = |y: [f32; 2]| (y, [0.0, 1.0], [0.0, 1.0]);
    let post = |x: [f32; 2], y: [f32; 2]| (y, x, x);
    let (left, right) = ([0.0, 0.2], [0.8, 1.0]);
    match letter {
        'S' => vec![
            bar([0.0, t]),
            bar([0.39, 0.61]),
            bar([u, 1.0]),
            post(right, [t, 0.39]),
            post(left, [0.61, u]),
        ],
        'A' => vec![
            ([0.0, 1.0], [0.0, 0.26], [0.36, 0.56]),
            ([0.0, 1.0], [0.74, 1.0], [0.44, 0.64]),
            ([0.22, 0.4], [0.2, 0.8], [0.2, 0.8]),
        ],
        'L' => vec![post(left, [t, 1.0]), bar([0.0, t])],
        'N' => vec![
            post(left, [0.0, 1.0]),
            post(right, [0.0, 1.0]),
            ([0.0, 1.0], [0.7, 0.98], [0.02, 0.3]),
        ],
        _ => vec![
            bar([0.0, t]),
            bar([u, 1.0]),
            post(left, [t, u]),
            post(right, [t, u]),
        ],
    }
}

/// `SALOON` in painted wooden letters on the board over the door.
fn sign() -> Vec<Patch> {
    let (word, wide, gap, high) = ("SALOON", 0.72, 0.2, 0.74);
    let c = tint(0xe9d9a6);
    let from = -(6.0 * wide + 5.0 * gap) / 2.0;
    let z = z_of(SALOON_SIGN.2) - 0.01;
    let foot = (SALOON_SIGN.1[0] + SALOON_SIGN.1[1] - high) / 2.0;
    let mut out = Vec::new();
    for (k, letter) in word.chars().enumerate() {
        let x0 = from + k as f32 * (wide + gap);
        // Strokes cross: each stands a little prouder than the last.
        for (n, (y, low, top)) in strokes(letter).into_iter().enumerate() {
            let first = out.len();
            block(S::Plain, c, Vec3::ZERO, Vec3::ONE, &mut out);
            for p in &mut out[first..] {
                let at = p.at.map(|q| {
                    let side = usize::from(q.x > 0.5);
                    let x = low[side] + (top[side] - low[side]) * q.y;
                    let deep = 0.04 + 0.003 * n as f32;
                    v(
                        x0 + x * wide,
                        foot + high * (y[0] + (y[1] - y[0]) * q.y),
                        z + deep * q.z,
                    )
                });
                *p = flat(S::Plain, c, at, Vec2::ZERO);
            }
        }
    }
    out
}

/// The saloon at `place` with its own form's `form`, made for `hour`.
pub fn inside(form: &Mesh, place: &Place, seed: u32, hour: Hour) -> Inside {
    let home = plan(seed);
    let style = finish(place, seed);
    let (furniture, own) = furnish(&home, &style);
    let mut patches = Vec::new();
    room(&home, 0, &style, &mut patches);
    patches.extend(own);
    patches.extend(panes(&home, hour.night));
    let patches: Vec<(usize, Patch)> = patches.into_iter().map(|p| (0, p)).collect();
    let lit = light(&home, &furniture, &patches, hour.night, hour.gain);
    let all: Vec<_> = patches.into_iter().map(|p| p.1).zip(lit).collect();
    let r = &home.rooms[0];
    let whole = r.bounds();
    let space = |plan| Space {
        role: r.role,
        plan,
        y: r.y,
    };
    let door = Dice::new(seed ^ 0x00d0_0125).pick(&[0x6b3f22, 0x8a5a30, 0x3f5a4a, 0x7a2f22]);
    let leaves = [1.0, -1.0].map(|towards: f32| {
        // The one is the other seen from behind, so that both lean their slats alike.
        let mut own = leaf(tint(door));
        if towards < 0.0 {
            for p in &mut own {
                let [a, b, c, d] = p.at.map(|q| v(-q.x, q.y, q.z));
                *p = flat(p.surface, p.colour, [b, a, d, c], Vec2::ZERO);
            }
        }
        Leaf {
            hinge: v(
                -towards * (SALOON_DOOR[0] - 0.02),
                r.y[0] + LEAF_Y[0],
                z_of(SALOON_ROOM.1[0]) + 0.07,
            ),
            towards,
            mesh: mesh(own.iter().map(|p| (p, [p.colour; 4]))),
        }
    });
    // From well inside, across the room and out at the street.
    let (up, door) = ((0.62 * (r.y[1] - r.y[0])).min(1.6), z_of(SALOON_ROOM.1[0]));
    let across = 0.15 * whole.size().x;
    let view = [
        v(across, r.y[0] + up, whole.mid().y * 1.28 - door * 0.28),
        v(-2.0 * across, r.y[0] + 0.7 * up, door),
    ];
    Inside {
        cut: form.clone(),
        meshes: meshes(&all),
        outside: Some(mesh(sign().iter().map(|p| (p, [p.colour; 4])))),
        mirrors: furniture
            .mirrors
            .iter()
            .map(|m| (*m, space(whole)))
            .collect(),
        spaces: vec![space(whole.grown(-INSET_M))],
        outer: Vec::new(),
        inner: furniture.solids,
        hollow: Vec::new(),
        before: Vec::new(),
        ways: Vec::new(),
        leaves: leaves.into(),
        fittings: Vec::new(),
        views: vec![(r.role, view)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_mesh::VertexAttributeValues;
    use timefly_core::deep_time::YearCe;
    use timefly_core::settlement::world_parts::WorldPart;

    const NOON: Hour = Hour {
        night: 0.0,
        gain: 1.0,
    };

    fn saloon(year: f64, seed: u32, hour: Hour) -> Inside {
        let place = Place {
            kit: "frontier-timber",
            form: "saloon",
            part: WorldPart::NorthAmerica,
            year: YearCe(year),
            lat_lon: [38.5, -106.0],
        };
        inside(
            &mesh(sign().iter().map(|p| (p, [p.colour; 4]))),
            &place,
            seed,
            hour,
        )
    }

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(p)) => p.iter().map(|p| Vec3::from(*p)).collect(),
            _ => panic!("no positions"),
        }
    }

    /// Everything stands in the room, whatever the seed.
    #[test]
    fn it_all_fits_within_the_saloons_walls() {
        let ([half], [front, back], ceiling) = SALOON_ROOM;
        for seed in 0..24 {
            let made = saloon(if seed % 2 == 0 { 1857.0 } else { 1900.0 }, seed, NOON);
            for p in made.meshes.iter().flat_map(|(_, m)| points(m)) {
                assert!(p.x.abs() <= half + 1e-3, "{p}");
                assert!(p.z <= z_of(front) + 1e-3 && p.z >= z_of(back) - 1e-3, "{p}");
                assert!(p.y >= FLOOR_M - 1e-3 && p.y <= ceiling + 1e-3, "{p}");
            }
            assert_eq!((made.mirrors.len(), made.leaves.len()), (1, 2));
        }
    }

    /// From the street through the half doors, down past the bar and the tables to the stove.
    #[test]
    fn the_fly_has_a_way_down_the_room() {
        for seed in 0..24 {
            let made = saloon(1900.0, seed, NOON);
            let way = [
                v(0.0, 2.0, 8.0),
                v(0.0, 2.0, 5.6),
                v(-0.9, 2.0, 4.6),
                v(-0.9, 2.0, -7.0),
            ];
            for pair in way.windows(2) {
                for k in 0..=50 {
                    let p = pair[0].lerp(pair[1], k as f32 / 50.0);
                    let met = made.inner.iter().find(|s| s.touches(p, 0.15));
                    assert!(met.is_none(), "{seed}: {p} meets {met:?}");
                }
            }
        }
    }

    /// The two leaves meet in the middle of the doorway, between the floor and its head.
    #[test]
    fn the_half_doors_fill_the_doorway_half_way() {
        let made = saloon(1900.0, 3, NOON);
        let [half, head] = SALOON_DOOR;
        let mut across = [f32::INFINITY, f32::NEG_INFINITY];
        for leaf in &made.leaves {
            let mut inner = f32::INFINITY;
            for p in points(&leaf.mesh) {
                let p = p + leaf.hinge;
                assert!(
                    p.x.abs() < half && p.y > FLOOR_M + 0.4 && p.y < head - 0.9,
                    "{p}"
                );
                across = [across[0].min(p.x), across[1].max(p.x)];
                inner = inner.min(-p.x * leaf.towards);
            }
            assert!((0.0..0.05).contains(&inner), "{inner}");
        }
        assert!(across[1] - across[0] > 2.0 * half - 0.1, "{across:?}");
    }

    #[test]
    fn the_sign_fills_its_board() {
        let (half, [foot, head], _) = SALOON_SIGN;
        let at: Vec<Vec3> = sign().iter().flat_map(|p| p.at).collect();
        let widest = at.iter().map(|p| p.x.abs()).fold(0.0, f32::max);
        assert!(widest < half - 0.1 && widest > half * 0.7, "{widest}");
        assert!(at.iter().all(|p| p.y > foot + 0.1 && p.y < head - 0.1));
    }

    /// The first towns' saloons are of bare boards; later ones are papered. The lamps burn on
    /// into the night when the windows are dark.
    #[test]
    fn it_is_done_up_for_its_year_and_lit_for_its_hour() {
        let has = |year, s| saloon(year, 5, NOON).meshes.iter().any(|m| m.0 == s);
        assert!(!has(1857.0, S::Flowers) && !has(1857.0, S::Stripes));
        assert!(has(1900.0, S::Flowers) || has(1900.0, S::Stripes));
        let bright = |night| {
            let made = saloon(1900.0, 5, Hour { night, gain: 1.0 });
            let mut sum = (0.0, 0);
            for (_, m) in &made.meshes {
                let Some(VertexAttributeValues::Float32x4(c)) = m.attribute(Mesh::ATTRIBUTE_COLOR)
                else {
                    panic!("no colours")
                };
                sum = c.iter().fold(sum, |(s, n), c| (s + c[1], n + 1));
            }
            sum.0 / sum.1 as f32
        };
        let (day, night) = (bright(0.0), bright(1.0));
        assert!(day > night && night > 0.2 * day, "{day} {night}");
    }
}
