//! The stock of furniture. Each piece is a small model built to a home's style: its woods,
//! cloths, pots and metal are the home's own, and its size varies a little from home to home.
//! A piece stands with its back at z = 0 and its front towards +z, its middle at x = 0.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy_math::{Quat, Vec2, Vec3};
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::world_parts::WorldPart;

use crate::broadcast::{FLAT_FROM_CE, Programme, keys};
pub(crate) use crate::parts::FLAME;
use crate::parts::{Flame, Perch, Table, To};
pub use crate::parts::{Glass, Piece, Spot};
use crate::patch::{
    Lamp, Patch, Surface as S, Tint, block, flat, mix, pillow, shade, skin, tint, turned,
};
use crate::style::{Dice, Style};

/// A piece, made.
#[derive(Clone, Debug, Default)]
pub struct Model {
    pub patches: Vec<Patch>,
    /// The flames of the fire in it, which are not among the patches.
    pub flames: Vec<Flame>,
    /// What the fly can't pass, as corners.
    pub solids: Vec<[Vec3; 2]>,
    pub lamp: Option<Lamp>,
    pub glass: Option<Glass>,
    /// The boxes it needs free, where the one round all of it is far too large.
    pub parts: Vec<[Vec3; 2]>,
    /// Where people can be at it.
    pub perches: Vec<Perch>,
}

impl Model {
    /// The box round it.
    pub fn bounds(&self) -> [Vec3; 2] {
        let points = self.patches.iter().flat_map(|p| p.at);
        points.fold([Vec3::INFINITY, Vec3::NEG_INFINITY], |[lo, hi], p| {
            [lo.min(p), hi.max(p)]
        })
    }
}

const WARM: Tint = [1.0, 0.62, 0.30];
pub(crate) const SOFT_WHITE: Tint = [1.0, 0.86, 0.68];

pub(crate) struct Maker<'a> {
    pub(crate) style: &'a Style,
    pub(crate) dice: Dice,
    pub(crate) out: Model,
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

impl Maker<'_> {
    pub(crate) fn block(&mut self, s: S, c: Tint, lo: [f32; 3], hi: [f32; 3]) {
        block(s, c, lo.into(), hi.into(), &mut self.out.patches);
    }

    /// A box `w` wide about the middle, from `y` up `h` and from `z` forward `d`.
    pub(crate) fn mid(&mut self, s: S, c: Tint, w: f32, [y, h]: [f32; 2], [z, d]: [f32; 2]) {
        self.block(s, c, [-w / 2.0, y, z], [w / 2.0, y + h, z + d]);
    }

    fn wood(&mut self, lo: [f32; 3], hi: [f32; 3]) {
        let c = self.style.wood;
        self.block(S::Wood, c, lo, hi);
    }

    pub(crate) fn turned(
        &mut self,
        s: S,
        c: Tint,
        foot: [f32; 3],
        sides: u32,
        profile: &[[f32; 2]],
    ) {
        turned(s, c, foot.into(), profile, sides, &mut self.out.patches);
    }

    /// Four legs `t` thick under a top `w` by `d` at height `h`, from `z` forward.
    pub(crate) fn legs(&mut self, c: Tint, w: f32, z: f32, d: f32, h: f32, t: f32) {
        for x in [-w / 2.0, w / 2.0 - t] {
            for z in [z, z + d - t] {
                self.block(S::Wood, c, [x, 0.0, z], [x + t, h, z + t]);
            }
        }
    }

    /// A top on four legs.
    pub(crate) fn table(&mut self, w: f32, d: f32, h: f32, z: f32) {
        let c = self.style.wood;
        self.legs(c, w - 0.08, z + 0.04, d - 0.08, h - 0.04, 0.06);
        self.mid(S::Wood, shade(c, 1.1), w, [h - 0.045, 0.045], [z, d]);
        self.solid(w, [h - 0.1, h], [z, z + d]);
    }

    pub(crate) fn solid(&mut self, w: f32, y: [f32; 2], z: [f32; 2]) {
        self.out
            .solids
            .push([v(-w / 2.0, y[0], z[0]), v(w / 2.0, y[1], z[1])]);
    }

    /// A place for someone who faces +z, their hips over (`x`, `z`).
    pub(crate) fn perch(&mut self, [x, z]: [f32; 2], to: To) {
        self.faces([x, z], Vec2::Y, to);
    }

    /// Likewise for one who faces -z, or any other way.
    pub(crate) fn faces(&mut self, [x, z]: [f32; 2], front: Vec2, to: To) {
        let at = v(x, 0.0, z);
        self.out.perches.push(Perch { at, front, to });
    }

    /// A place to lie, `long` from the pillow at `z` along the middle of what is at `x`, on a
    /// sheet `top` high under a cover `cover` over that.
    fn bed(&mut self, [x, top, z]: [f32; 3], long: f32, cover: f32, colour: Tint) {
        self.out.perches.push(Perch {
            at: v(x, top, z),
            front: Vec2::Y,
            to: To::Bed {
                long,
                cover,
                colour,
            },
        });
    }

    /// Everything made so far from the patch `from` on shines by itself.
    pub(crate) fn glow(&mut self, from: usize) {
        for p in &mut self.out.patches[from..] {
            p.glows = true;
        }
    }

    /// What is on television, from the corner `lo` to `hi` at `z`, facing +z.
    pub(crate) fn shows(&mut self, lo: [f32; 2], hi: [f32; 2], z: f32) {
        let programme = Programme::of(self.style.year, &mut self.dice);
        // A tube's light is bluish.
        let light = if programme == Programme::TimeFly {
            [1.25; 3]
        } else {
            [1.35, 1.5, 1.65]
        };
        self.screen(programme, light, [lo, hi], z);
    }

    /// A screen with a `programme` on it, as [`Self::shows`].
    fn screen(&mut self, programme: Programme, light: Tint, ends: [[f32; 2]; 2], z: f32) {
        let whole = [0.0, 0.0, 1.0, 1.0];
        self.picture(S::OnAir(programme), light, ends, z, whole);
        self.glow(self.out.patches.len() - 1);
    }

    /// A computer's keys at `y`, from one `x` and `z` to the other, for whoever faces -z: the part
    /// of their picture from one height to the other.
    fn keys(&mut self, [x, z]: [[f32; 2]; 2], y: f32, down: [f32; 2]) {
        let at = [[0, 1], [1, 1], [1, 0], [0, 0]];
        self.out.patches.push(Patch {
            surface: S::Keys,
            colour: [1.0; 3],
            glows: false,
            at: at.map(|[i, j]: [usize; 2]| v(x[i], y, z[j])),
            normal: [Vec3::Y; 4],
            uv: at.map(|[i, j]| Vec2::new(i as f32, down[j])),
        });
    }

    /// A picture from one corner to the other at `z`, facing +z: the part of `surface`'s texture
    /// from its left and top to its right and bottom.
    pub(crate) fn picture(
        &mut self,
        surface: S,
        colour: Tint,
        ends: [[f32; 2]; 2],
        z: f32,
        [left, top, right, bottom]: [f32; 4],
    ) {
        let at = [[0, 0], [1, 0], [1, 1], [0, 1]];
        let (across, down) = ([left, right], [bottom, top]);
        self.out.patches.push(Patch {
            surface,
            colour,
            glows: false,
            at: at.map(|[i, j]: [usize; 2]| v(ends[i][0], ends[j][1], z)),
            normal: [Vec3::Z; 4],
            uv: at.map(|[i, j]| Vec2::new(across[i], down[j])),
        });
    }

    /// A light at `at`: its fire's, if one was made before it.
    pub(crate) fn light(&mut self, at: [f32; 3], colour: Tint, power: f32) {
        self.out.lamp = Some(Lamp {
            at: at.into(),
            colour,
            power,
            burns: !self.out.flames.is_empty(),
        });
    }

    /// Logs with flames over them, `r` across, burning at `at`.
    pub(crate) fn fire(&mut self, at: [f32; 3], r: f32) {
        let [x, y, z] = at;
        let char = tint(0x2b1d15);
        self.block(
            S::Wood,
            char,
            [x - r, y, z - 0.05],
            [x + r, y + 0.09, z + 0.05],
        );
        self.block(
            S::Wood,
            char,
            [x - 0.05, y + 0.06, z - r * 0.8],
            [x + 0.05, y + 0.14, z + r * 0.8],
        );
        let flames = Flame::laid(at.into(), r, &mut self.dice);
        self.out.flames.extend(flames);
    }

    fn pot(&mut self, foot: [f32; 3], r: f32, h: f32, c: Tint) {
        self.turned(
            S::Plain,
            c,
            foot,
            10,
            &[
                [r * 0.5, 0.0],
                [r, h * 0.45],
                [r * 0.85, h * 0.75],
                [r * 0.45, h * 0.88],
                [r * 0.6, h],
            ],
        );
    }

    pub(crate) fn bowl(&mut self, foot: [f32; 3], r: f32, c: Tint) {
        self.turned(
            S::Plain,
            c,
            foot,
            10,
            &[
                [r * 0.4, 0.0],
                [r, r * 0.6],
                [r * 0.9, r * 0.6],
                [0.0, r * 0.25],
            ],
        );
    }

    fn cloth(&self, k: usize) -> Tint {
        self.style.cloth[k % 3]
    }

    /// Two or three plates and bowls about a table top.
    fn laid(&mut self, w: f32, d: f32, h: f32, z: f32) {
        let pot = self.style.pot;
        for k in 0..3 {
            let x = (k as f32 - 1.0) * w * 0.3 + self.dice.between(-0.04, 0.04);
            let z = z + d * self.dice.between(0.3, 0.7);
            self.bowl(
                [x, h, z],
                self.dice.clone().between(0.07, 0.12),
                shade(pot, 0.9 + 0.1 * k as f32),
            );
        }
    }

    /// A chair with its back towards -z, facing +z, at (`x`, `z`); turned round where `back`.
    pub(crate) fn chair(&mut self, x: f32, z: f32, back: bool, c: Tint) {
        let (s, t) = (0.42, 0.035);
        let at = z;
        for (dx, dz) in [(0.0, 0.0), (s - t, 0.0), (0.0, s - t), (s - t, s - t)] {
            let rear = (dz == 0.0) != back;
            let h = if rear { 0.92 } else { 0.44 };
            let (x0, z0) = (x - s / 2.0 + dx, at + dz);
            self.block(S::Wood, c, [x0, 0.0, z0], [x0 + t, h, z0 + t]);
        }
        self.block(
            S::Wood,
            c,
            [x - s / 2.0, 0.43, at],
            [x + s / 2.0, 0.47, at + s],
        );
        let z0 = if back { at + s - t } else { at };
        for y in [0.62, 0.8] {
            self.block(
                S::Wood,
                c,
                [x - s / 2.0, y, z0],
                [x + s / 2.0, y + 0.08, z0 + t],
            );
        }
        self.out
            .solids
            .push([v(x - s / 2.0, 0.0, at), v(x + s / 2.0, 0.5, at + s)]);
    }

    /// A pillow round `middle`, `half` its size, turned by `roll` in its own plane and then leant
    /// back by `lean` (radians) from upright.
    fn pillow(&mut self, c: Tint, middle: Vec3, roll: f32, lean: f32, half: Vec3) {
        let turn = Quat::from_rotation_x(-lean) * Quat::from_rotation_z(roll);
        let sides = [turn * Vec3::X, turn * Vec3::Y];
        pillow(S::Cloth, c, middle, sides, half, &mut self.out.patches);
    }

    /// A pillow against the back of a sofa or an armchair `w` wide: on a sofa between those who
    /// sit at its ends, and in an armchair a small one behind its sitter.
    fn throw_pillow(&mut self, w: f32, sofa: bool) {
        let (half, thick, free) = if sofa {
            (0.17, 0.075, (w / 2.0 - 0.86).max(0.0))
        } else {
            (0.14, 0.05, 0.06)
        };
        let x = self.dice.between(-free, free);
        let (roll, lean) = (self.dice.between(-0.14, 0.14), self.dice.between(0.18, 0.3));
        // Its foot on the seat, a little sunk in, and its back against the cushion behind it.
        let y = SOFA_M + half * lean.cos();
        let z = 0.355 + (half * lean.sin()).max(thick);
        let c = self.cloth(1);
        self.pillow(c, v(x, y, z), roll, lean, v(half, half, thick));
    }

    /// A mattress with its cover and pillows on a frame `h` high.
    fn bedding(&mut self, w: f32, long: f32, h: f32, pillows: u32) {
        let (sheet, cover) = (tint(0xe9e4d8), self.cloth(0));
        self.mid(S::Cloth, sheet, w - 0.04, [h, 0.16], [0.04, long - 0.08]);
        self.mid(
            S::Cloth,
            cover,
            w + 0.03,
            [h - 0.1, 0.29],
            [long * 0.32, long * 0.68 - 0.02],
        );
        for k in 0..pillows {
            let each = (w - 0.12) / pillows as f32;
            let x = -w / 2.0 + 0.06 + each * k as f32;
            // Sunk a little into the mattress, and its top where a head lies.
            self.pillow(
                shade(sheet, 1.05),
                v(x + each / 2.0, h + 0.2, 0.28),
                0.0,
                FRAC_PI_2,
                v(each / 2.0 - 0.02, 0.2, 0.07),
            );
        }
        for k in 0..pillows {
            let x = w * ((k as f32 + 0.5) / pillows as f32 - 0.5);
            self.bed([x, h + 0.16, 0.0], long, 0.03, cover);
        }
        self.solid(w, [0.0, h + 0.2], [0.0, long]);
    }

    fn books(&mut self, x: [f32; 2], y: f32, z: f32, deep: f32) {
        let mut at = x[0];
        while at < x[1] - 0.04 {
            let (t, h) = (
                self.dice.between(0.025, 0.055),
                self.dice.between(0.17, 0.25),
            );
            let hue = self.dice.pick(&[
                0x7a2b22, 0x274060, 0x36573f, 0xb59046, 0x4d3a5e, 0xd8cfba, 0x2c2c2e,
            ]);
            self.block(S::Plain, tint(hue), [at, y, z], [at + t, y + h, z + deep]);
            at += t + 0.004;
            if self.dice.chance(0.07) {
                at += 0.12;
            }
        }
    }

    /// An upright case of `w` by `h` by `d` with `shelves` in it, open to the front.
    pub(crate) fn case(&mut self, w: f32, h: f32, d: f32, shelves: u32) {
        let c = self.style.wood;
        for x in [-w / 2.0, w / 2.0 - 0.03] {
            self.block(S::Wood, c, [x, 0.0, 0.0], [x + 0.03, h, d]);
        }
        self.mid(S::Wood, shade(c, 0.6), w, [0.0, h], [0.0, 0.015]);
        for k in 0..=shelves {
            let y = 0.06 + k as f32 * (h - 0.09) / shelves as f32;
            self.mid(S::Wood, c, w, [y, 0.025], [0.0, d]);
        }
        self.solid(w, [0.0, h], [0.0, d]);
    }

    /// A box with doors or drawers drawn on its front as raised panels, `cols` by `rows`.
    pub(crate) fn cabinet(&mut self, c: Tint, w: f32, y: [f32; 2], d: f32, cols: u32, rows: u32) {
        let h = y[1] - y[0];
        self.mid(S::Wood, c, w, [y[0], h], [0.0, d]);
        let (pw, ph) = (w / cols as f32, h / rows as f32);
        for i in 0..cols {
            for j in 0..rows {
                let (x, y) = (-w / 2.0 + pw * i as f32, y[0] + ph * j as f32);
                self.block(
                    S::Wood,
                    shade(c, 1.12),
                    [x + 0.02, y + 0.02, d],
                    [x + pw - 0.02, y + ph - 0.02, d + 0.015],
                );
                let knob = [x + pw / 2.0 - 0.015, y + ph / 2.0 - 0.015, d + 0.015];
                let metal = self.style.metal;
                self.block(
                    S::Plain,
                    metal,
                    knob,
                    [knob[0] + 0.03, knob[1] + 0.03, d + 0.035],
                );
            }
        }
        self.solid(w, y, [0.0, d]);
    }

    /// A looking glass `w` by `h` with its foot at `y`, in a frame `t` wide.
    fn glass(&mut self, w: f32, y: f32, h: f32, t: f32, frame: Tint) {
        self.mid(
            S::Wood,
            frame,
            w + 2.0 * t,
            [y - t, h + 2.0 * t],
            [0.0, 0.025],
        );
        self.out.glass = Some(Glass {
            middle: v(0.0, y + h / 2.0, 0.032),
            front: Vec2::Y,
            size: Vec2::new(w, h),
        });
    }
}

fn after(m: &Maker, from: YearCe) -> bool {
    m.style.year >= from
}

/// A television on its cabinet, switched on: in 1950 a small round-cornered picture in a wooden
/// chest of its own, later a box with a game's knobs beside it, and since 2008 a flat screen.
fn television(m: &mut Maker) {
    if !after(m, YearCe(1960.0)) {
        return console(m);
    }
    m.cabinet(m.style.wood, 1.3, [0.05, 0.45], 0.42, 3, 1);
    let black = tint(0x141517);
    m.mid(S::Plain, black, 0.4, [0.45, 0.06], [0.1, 0.2]);
    m.light([0.0, 0.8, 0.9], [0.55, 0.7, 1.0], 0.2);
    if after(m, FLAT_FROM_CE) {
        m.mid(S::Plain, black, 1.1, [0.5, 0.63], [0.16, 0.04]);
        m.shows([-0.53, 0.522], [0.53, 1.118], 0.204);
        m.solid(1.3, [0.0, 1.13], [0.0, 0.45]);
        return;
    }
    let (z, deep) = (0.02, 0.4);
    let front = z + deep;
    m.shows([-0.27, 0.565], [0.27, 0.97], front + 0.008);
    // Black plastic took the place of wood.
    let wooden = !after(m, YearCe(1985.0));
    let (of, case) = if wooden {
        (S::Wood, shade(m.style.wood, 0.55))
    } else {
        (S::Plain, black)
    };
    m.mid(of, case, 0.66, [0.5, 0.52], [z, deep]);
    // A bright rim round the picture.
    let rim = tint(if wooden { 0xb4b1a8 } else { 0x3a3c42 });
    m.mid(S::Plain, rim, 0.6, [0.54, 0.455], [front, 0.005]);
    if wooden {
        knobs(m);
    } else {
        games_console(m);
    }
    m.solid(1.3, [0.0, 1.02], [0.0, 0.45]);
}

/// The box of a game of Pong beside the set: a knob for each player.
fn knobs(m: &mut Maker) {
    m.block(
        S::Plain,
        tint(0xe6dfcd),
        [0.4, 0.45, 0.16],
        [0.62, 0.5, 0.32],
    );
    for x in [0.45, 0.57] {
        m.turned(
            S::Plain,
            tint(0x141517),
            [x, 0.5, 0.24],
            8,
            &[[0.02, 0.0], [0.018, 0.025], [0.0, 0.025]],
        );
    }
}

/// A console of about 1990 beside the set, with the game in it and a pad for each player.
fn games_console(m: &mut Maker) {
    let (light, dark) = (tint(0xc9c7c2), tint(0x35363c));
    m.block(S::Plain, light, [0.36, 0.45, 0.1], [0.62, 0.5, 0.3]);
    m.block(S::Plain, dark, [0.36, 0.5, 0.1], [0.62, 0.506, 0.2]);
    let game = m.cloth(0);
    m.block(S::Plain, game, [0.43, 0.506, 0.14], [0.55, 0.55, 0.165]);
    for (x, z) in [(-0.6, 0.27), (0.42, 0.33)] {
        m.block(S::Plain, dark, [x, 0.45, z], [x + 0.13, 0.468, z + 0.06]);
        for (k, c) in [0xc8403a, 0xe0b83a].into_iter().enumerate() {
            let at = x + 0.085 + 0.02 * k as f32;
            m.block(
                S::Plain,
                tint(c),
                [at, 0.468, z + 0.025],
                [at + 0.012, 0.472, z + 0.037],
            );
        }
    }
}

/// A set of about 1950: its picture over the cloth of its loudspeaker, and rabbit ears on top.
fn console(m: &mut Maker) {
    let wood = m.style.wood;
    let (w, deep) = (0.64, 0.5);
    m.legs(wood, w - 0.04, 0.02, deep - 0.04, 0.08, 0.05);
    m.mid(S::Wood, wood, w, [0.08, 0.9], [0.0, deep]);
    m.mid(
        S::Wood,
        shade(wood, 1.15),
        w + 0.03,
        [0.98, 0.025],
        [0.0, deep + 0.015],
    );
    m.mid(S::Cloth, tint(0xb79a64), 0.5, [0.14, 0.28], [deep, 0.006]);
    m.mid(S::Plain, tint(0x17130f), 0.54, [0.53, 0.42], [deep, 0.006]);
    m.shows([-0.25, 0.555], [0.25, 0.93], deep + 0.01);
    let brass = m.style.metal;
    for x in [-0.12, -0.04, 0.04, 0.12] {
        m.block(
            S::Plain,
            brass,
            [x - 0.014, 0.463, deep],
            [x + 0.014, 0.491, deep + 0.025],
        );
    }
    m.mid(S::Plain, tint(0x201a16), 0.1, [1.005, 0.03], [0.2, 0.08]);
    for side in [-1.0, 1.0] {
        let (foot, tip) = (v(0.0, 1.03, 0.24), v(side * 0.26, 1.4, 0.2));
        let half = v(0.004, 0.0, 0.0);
        for quad in [
            [foot - half, foot + half, tip + half, tip - half],
            [foot + half, foot - half, tip - half, tip + half],
        ] {
            m.out.patches.push(flat(S::Plain, brass, quad, Vec2::ZERO));
        }
    }
    m.light([0.0, 0.8, 0.95], [0.75, 0.85, 1.0], 0.15);
    m.solid(w, [0.0, 1.01], [0.0, deep]);
}

/// Whether bathrooms there and then are fitted out in china and chrome rather than iron and
/// brass on boards.
fn fitted(m: &Maker) -> bool {
    after(m, YearCe(1955.0))
}

/// The piece, made in `style`, `seed` picking its size and details.
pub fn make(piece: Piece, style: &Style, seed: u32) -> Model {
    let mut m = Maker {
        style,
        dice: Dice::new(seed),
        out: Model::default(),
    };
    fires(piece, &mut m);
    beds(piece, &mut m);
    seats(piece, &mut m);
    tables(piece, &mut m);
    stores(piece, &mut m);
    vessels(piece, &mut m);
    works(piece, &mut m);
    hangings(piece, &mut m);
    washing(piece, &mut m);
    toilets(piece, &mut m);
    baths(piece, &mut m);
    linen(piece, &mut m);
    m.out
}

/// A stove on its hearth plate, its fire behind the glass of its door, and its pipe up and back
/// into the chimney in the wall.
fn wood_stove(m: &mut Maker) {
    /// Where its back and its front are, and its door's foot and top.
    const Z: [f32; 2] = [0.2, 0.6];
    const DOOR: [f32; 2] = [0.44, 0.92];
    let steel = tint(m.dice.pick(&[0x2a2a2d, 0x303034, 0x444446, 0xcfccc4]));
    let black = tint(0x161618);
    let (wide, high) = (m.dice.between(0.46, 0.56), m.dice.between(1.0, 1.16));
    let slate = tint(m.dice.pick(&[0x33363a, 0x8d9296, 0x4a4642]));
    m.mid(S::Plain, slate, wide + 0.5, [0.0, 0.015], [0.06, 0.95]);
    // The log store it stands on, and the chamber's back, sides, floor and top.
    m.mid(
        S::Plain,
        black,
        wide - 0.06,
        [0.015, 0.05],
        [Z[0] + 0.03, 0.34],
    );
    for side in [-1.0, 1.0] {
        let (a, b) = (side * wide / 2.0, side * (wide / 2.0 - 0.05));
        let (lo, hi) = (a.min(b), a.max(b));
        m.block(S::Plain, steel, [lo, 0.015, Z[0]], [hi, high, Z[1]]);
    }
    m.mid(
        S::Plain,
        black,
        wide - 0.1,
        [0.015, high - 0.015],
        [Z[0], 0.04],
    );
    let floor = DOOR[0] - 0.05;
    m.mid(
        S::Plain,
        steel,
        wide - 0.1,
        [floor, 0.05],
        [Z[0], Z[1] - Z[0]],
    );
    let over = high - DOOR[1];
    m.mid(
        S::Plain,
        steel,
        wide - 0.1,
        [DOOR[1], over],
        [Z[0], Z[1] - Z[0]],
    );
    m.mid(
        S::Plain,
        shade(steel, 0.8),
        wide + 0.03,
        [high, 0.02],
        [Z[0] - 0.01, 0.42],
    );
    // The door's handle.
    let grip = wide / 2.0 - 0.03;
    m.block(
        S::Plain,
        tint(0xb9bcc0),
        [grip - 0.01, 0.6, Z[1]],
        [grip + 0.01, 0.78, Z[1] + 0.03],
    );
    for (x, y) in [(-0.11, 0.07), (0.02, 0.07), (0.12, 0.08), (-0.04, 0.17)] {
        let bark = shade(tint(0x8a6a4a), m.dice.between(0.8, 1.15));
        m.block(
            S::Wood,
            bark,
            [x - 0.05, y, 0.26],
            [x + 0.05, y + 0.09, 0.56],
        );
    }
    m.fire([0.0, DOOR[0], 0.42], 0.17);
    m.light([0.0, 0.7, 0.95], FLAME, 0.8);
    // The pipe, and the plate where it meets the wall.
    let bend = 1.72;
    m.turned(
        S::Plain,
        black,
        [0.0, high + 0.02, 0.38],
        10,
        &[[0.07, 0.0], [0.07, bend - high], [0.0, bend - high]],
    );
    m.mid(S::Plain, black, 0.13, [bend - 0.13, 0.13], [0.0, 0.38]);
    m.mid(S::Plain, black, 0.21, [bend - 0.17, 0.21], [0.0, 0.01]);
    m.solid(wide, [0.0, high], [Z[0], Z[1]]);
    m.solid(0.14, [high, bend], [0.0, 0.45]);
}

fn fires(piece: Piece, m: &mut Maker) {
    let (metal, wood) = (m.style.metal, m.style.wood);
    let iron = tint(0x26262a);
    match piece {
        Piece::Hearth => {
            let r = m.dice.between(0.36, 0.5);
            for k in 0..9 {
                let a = Vec2::from_angle(k as f32 / 9.0 * TAU) * r;
                let (s, h) = (m.dice.between(0.09, 0.13), m.dice.between(0.1, 0.17));
                let c = shade(tint(0x7d766c), m.dice.between(0.75, 1.1));
                m.turned(
                    S::Plain,
                    c,
                    [a.x, 0.0, a.y],
                    6,
                    &[[s, 0.0], [s * 0.9, h * 0.7], [0.0, h]],
                );
            }
            m.fire([0.0, 0.0, 0.0], r * 0.62);
            m.light([0.0, 0.5, 0.0], FLAME, 0.85);
            m.solid(2.0 * r, [0.0, 0.3], [-r, r]);
            let far = r + 0.55;
            for way in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                let foot = way * -far;
                m.faces([foot.x, foot.y], way, To::Fire(Vec2::new(far, 0.42)));
            }
        }
        Piece::Brazier => {
            m.turned(
                S::Plain,
                metal,
                [0.0, 0.0, 0.0],
                12,
                &[
                    [0.2, 0.0],
                    [0.07, 0.08],
                    [0.07, 0.24],
                    [0.27, 0.38],
                    [0.24, 0.38],
                    [0.0, 0.33],
                ],
            );
            m.fire([0.0, 0.33, 0.0], 0.15);
            m.light([0.0, 0.6, 0.0], FLAME, 0.6);
            m.solid(0.5, [0.0, 0.45], [-0.25, 0.25]);
        }
        Piece::Fireplace => {
            let (w, stone) = (
                m.dice.between(1.3, 1.7),
                m.dice.pick(&[0xb9b2a5, 0xe6e2d8, 0x8d5a45, 0x3f3b3a]),
            );
            let (stone, soot) = (tint(stone), tint(0x1b1715));
            let breast = m.style.wall.1;
            m.mid(S::Plaster, breast, w + 0.1, [1.3, 0.95], [0.0, 0.28]);
            for side in [-1.0, 1.0] {
                let (a, b) = (side * w / 2.0, side * (w / 2.0 - 0.28));
                m.block(
                    S::Plaster,
                    stone,
                    [a.min(b), 0.0, 0.0],
                    [a.max(b), 1.16, 0.34],
                );
            }
            m.mid(S::Plaster, stone, w - 0.5, [0.86, 0.3], [0.0, 0.34]);
            m.mid(
                S::Plaster,
                shade(stone, 1.05),
                w + 0.2,
                [1.16, 0.06],
                [0.0, 0.42],
            );
            m.mid(S::Brick, soot, w - 0.56, [0.0, 0.86], [0.0, 0.03]);
            m.mid(S::Tiles, shade(stone, 0.6), w, [0.0, 0.03], [0.0, 0.62]);
            m.fire([0.0, 0.06, 0.17], 0.2);
            m.light([0.0, 0.5, 0.7], FLAME, 0.7);
            let pot = m.style.pot;
            m.pot([-w * 0.36, 1.22, 0.2], 0.08, 0.24, pot);
            m.pot([w * 0.36, 1.22, 0.2], 0.08, 0.24, pot);
            m.mid(S::Wood, wood, 0.26, [1.22, 0.24], [0.12, 0.12]);
            m.mid(S::Plain, tint(0xf0ead8), 0.16, [1.27, 0.15], [0.24, 0.005]);
            m.solid(w + 0.2, [0.0, 2.2], [0.0, 0.42]);
        }
        Piece::IronStove => {
            m.mid(S::Plain, iron, 0.5, [0.14, 0.6], [0.12, 0.42]);
            m.legs(iron, 0.46, 0.14, 0.38, 0.14, 0.05);
            m.mid(S::Plain, shade(iron, 1.4), 0.58, [0.74, 0.04], [0.08, 0.5]);
            m.turned(
                S::Plain,
                iron,
                [0.0, 0.78, 0.24],
                8,
                &[[0.07, 0.0], [0.07, 1.25]],
            );
            let from = m.out.patches.len();
            m.mid(S::Plain, [2.4, 0.7, 0.15], 0.24, [0.3, 0.1], [0.54, 0.01]);
            m.glow(from);
            m.light([0.0, 0.45, 0.8], FLAME, 0.3);
            m.solid(0.58, [0.0, 0.8], [0.0, 0.6]);
            // Beside its pipe, on the side of the pan.
            let pan = shade(iron, 1.7);
            m.pot([0.17, 0.78, 0.42], 0.1, 0.15, pan);
            m.faces([0.17, 0.88], Vec2::NEG_Y, To::Stove(v(0.46, 0.93, 0.0)));
        }
        Piece::WoodStove => wood_stove(m),
        Piece::GreatStove => {
            let white = tint(m.dice.pick(&[0xece7dc, 0xd9d4c8, 0xc9b79a]));
            // Its body round the mouth of the oven, and the soot within.
            const MOUTH: [[f32; 2]; 2] = [[0.31, 0.75], [0.85, 1.17]];
            let [[half, sill], [back, lintel]] = MOUTH;
            m.mid(S::Plaster, white, 1.7, [sill, lintel - sill], [0.0, back]);
            // In columns, so that the light on it is as smooth under the mouth as beside it.
            for (lo, hi) in [(-0.85, -half), (-half, half), (half, 0.85)] {
                m.block(S::Plaster, white, [lo, 0.0, 0.0], [hi, sill, 1.35]);
                m.block(S::Plaster, white, [lo, lintel, 0.0], [hi, 1.35, 1.35]);
                if hi - lo < 2.0 * half {
                    m.block(S::Plaster, white, [lo, sill, back], [hi, lintel, 1.35]);
                }
            }
            let soot = tint(0x2a211c);
            let (wide, high) = (2.0 * half, lintel - sill);
            m.mid(S::Plaster, soot, wide, [sill, high], [back, 0.01]);
            m.mid(S::Plaster, soot, wide, [sill, 0.01], [back, 0.48]);
            m.mid(S::Plaster, soot, wide, [lintel - 0.01, 0.01], [back, 0.48]);
            for x in [-half, half - 0.01] {
                m.block(S::Plaster, soot, [x, sill, back], [x + 0.01, lintel, 1.33]);
            }
            m.mid(S::Plaster, white, 0.8, [1.35, 0.85], [0.0, 0.7]);
            m.mid(S::Wood, wood, 1.8, [0.42, 0.05], [1.35, 0.32]);
            m.fire([0.0, 0.76, 1.12], 0.18);
            m.light([0.0, 0.95, 1.7], FLAME, 0.8);
            let cover = m.cloth(0);
            m.mid(S::Cloth, cover, 1.5, [1.35, 0.08], [0.72, 0.58]);
            m.solid(1.7, [0.0, 1.4], [0.0, 1.4]);
            m.faces([0.0, 1.98], Vec2::NEG_Y, To::Stove(v(0.62, 0.92, 0.0)));
        }
        Piece::ClayOven => {
            let clay = shade(m.style.pot, 0.95);
            m.turned(
                S::Plaster,
                clay,
                [0.0, 0.0, 0.48],
                12,
                &[
                    [0.46, 0.0],
                    [0.44, 0.3],
                    [0.32, 0.6],
                    [0.16, 0.74],
                    [0.1, 0.74],
                ],
            );
            m.mid(S::Plain, tint(0x1c1512), 0.26, [0.06, 0.24], [0.9, 0.03]);
            m.fire([0.0, 0.08, 0.98], 0.09);
            m.light([0.0, 0.4, 1.2], FLAME, 0.45);
            m.solid(0.8, [0.0, 0.75], [0.0, 0.95]);
            m.faces([0.0, 1.72], Vec2::NEG_Y, To::Fire(Vec2::new(0.76, 0.3)));
        }
        Piece::Range => {
            m.mid(S::Plain, iron, 1.1, [0.06, 0.8], [0.02, 0.58]);
            for x in [-0.36, 0.06] {
                m.block(
                    S::Plain,
                    shade(iron, 1.5),
                    [x, 0.2, 0.6],
                    [x + 0.32, 0.62, 0.62],
                );
            }
            m.mid(S::Plain, metal, 1.0, [0.72, 0.03], [0.62, 0.03]);
            m.turned(
                S::Plain,
                shade(iron, 1.2),
                [0.35, 0.86, 0.2],
                8,
                &[[0.08, 0.0], [0.08, 1.2]],
            );
            let pot = m.style.metal;
            m.pot([-0.2, 0.86, 0.3], 0.15, 0.24, pot);
            m.light([0.0, 0.5, 0.9], FLAME, 0.3);
            m.solid(1.1, [0.0, 0.9], [0.0, 0.62]);
            m.faces([-0.2, 0.86], Vec2::NEG_Y, To::Stove(v(0.56, 1.1, 0.0)));
        }
        Piece::LampStand => {
            m.turned(
                S::Plain,
                metal,
                [0.0, 0.0, 0.15],
                8,
                &[
                    [0.15, 0.0],
                    [0.03, 0.06],
                    [0.02, 1.1],
                    [0.1, 1.15],
                    [0.0, 1.16],
                ],
            );
            let from = m.out.patches.len();
            m.turned(
                S::Plain,
                [3.0, 1.4, 0.4],
                [0.05, 1.17, 0.15],
                5,
                &[[0.012, 0.0], [0.02, 0.03], [0.0, 0.09]],
            );
            m.glow(from);
            m.light([0.0, 1.3, 0.2], WARM, 0.45);
        }
        Piece::FloorLamp => {
            m.turned(
                S::Plain,
                metal,
                [0.0, 0.0, 0.2],
                10,
                &[[0.15, 0.0], [0.14, 0.03], [0.015, 0.04], [0.015, 1.4]],
            );
            let from = m.out.patches.len();
            m.turned(
                S::Cloth,
                [1.7, 1.35, 0.95],
                [0.0, 1.35, 0.2],
                12,
                &[[0.2, 0.0], [0.13, 0.28]],
            );
            m.glow(from);
            m.light([0.0, 1.45, 0.25], SOFT_WHITE, 0.7);
        }
        Piece::Pendant => {
            let drop = 0.45;
            m.turned(
                S::Plain,
                tint(0x333333),
                [0.0, -drop, 0.0],
                4,
                &[[0.008, 0.0], [0.008, drop]],
            );
            let shape = m.dice.pick(&[0, 1, 2]);
            let from = m.out.patches.len();
            let glass = [1.9, 1.6, 1.2];
            match shape {
                0 => m.turned(
                    S::Plain,
                    glass,
                    [0.0, -drop - 0.2, 0.0],
                    12,
                    &[[0.0, 0.0], [0.13, 0.08], [0.13, 0.15], [0.03, 0.22]],
                ),
                1 => m.turned(
                    S::Cloth,
                    glass,
                    [0.0, -drop - 0.22, 0.0],
                    14,
                    &[[0.24, 0.0], [0.16, 0.22]],
                ),
                _ => m.turned(
                    S::Plain,
                    glass,
                    [0.0, -drop - 0.12, 0.0],
                    12,
                    &[[0.2, 0.0], [0.05, 0.12]],
                ),
            }
            m.glow(from);
            m.light([0.0, -drop - 0.25, 0.0], SOFT_WHITE, 1.0);
        }
        Piece::Lantern => {
            m.turned(
                S::Plain,
                metal,
                [0.0, -0.5, 0.0],
                4,
                &[[0.006, 0.0], [0.006, 0.5]],
            );
            let from = m.out.patches.len();
            let paper = mix([1.6, 0.85, 0.35], [1.5, 1.2, 0.8], m.dice.roll());
            m.turned(
                S::Cloth,
                paper,
                [0.0, -0.8, 0.0],
                8,
                &[[0.06, 0.0], [0.14, 0.08], [0.14, 0.2], [0.05, 0.3]],
            );
            m.glow(from);
            m.light([0.0, -0.7, 0.0], WARM, 0.6);
        }
        Piece::Fan => {
            m.turned(
                S::Plain,
                metal,
                [0.0, -0.36, 0.0],
                8,
                &[[0.1, 0.0], [0.1, 0.1], [0.015, 0.12], [0.015, 0.36]],
            );
            for (a, b) in [
                ([-0.62, -0.32, -0.07], [-0.1, -0.305, 0.07]),
                ([0.1, -0.32, -0.07], [0.62, -0.305, 0.07]),
                ([-0.07, -0.32, -0.62], [0.07, -0.305, -0.1]),
                ([-0.07, -0.32, 0.1], [0.07, -0.305, 0.62]),
            ] {
                m.block(S::Wood, wood, a, b);
            }
            let from = m.out.patches.len();
            m.turned(
                S::Plain,
                [1.9, 1.7, 1.4],
                [0.0, -0.46, 0.0],
                10,
                &[[0.0, 0.0], [0.09, 0.05], [0.09, 0.1]],
            );
            m.glow(from);
            m.light([0.0, -0.55, 0.0], SOFT_WHITE, 0.9);
        }
        _ => {}
    }
}

fn beds(piece: Piece, m: &mut Maker) {
    let (wood, metal) = (m.style.wood, m.style.metal);
    match piece {
        Piece::Furs => {
            for k in 0..3 {
                let c = m.cloth(k);
                let (x, w) = (m.dice.between(-0.1, 0.1), m.dice.between(0.35, 0.45));
                let y = k as f32 * 0.05;
                m.block(
                    S::Cloth,
                    c,
                    [x - w, y, 0.05 + 0.08 * k as f32],
                    [x + w, y + 0.06, 1.75 - 0.12 * k as f32],
                );
            }
        }
        Piece::SleepingBench => {
            let w = m.dice.between(1.9, 2.3);
            m.mid(S::Boards, wood, w, [0.0, 0.42], [0.0, 1.0]);
            for k in 0..2 {
                let c = m.cloth(k);
                let x = -w / 2.0 + 0.1 + k as f32 * w * 0.5;
                m.block(S::Cloth, c, [x, 0.42, 0.06], [x + w * 0.42, 0.5, 0.94]);
            }
            m.solid(w, [0.0, 0.5], [0.0, 1.0]);
        }
        Piece::MatBed => {
            let (sheet, cover) = (tint(0xe8e2d2), m.cloth(0));
            m.mid(S::Cloth, sheet, 1.0, [0.0, 0.09], [0.05, 1.95]);
            m.mid(S::Cloth, cover, 1.1, [0.05, 0.1], [0.65, 1.3]);
            m.mid(S::Cloth, m.style.cloth[1], 0.42, [0.09, 0.09], [0.12, 0.24]);
            m.bed([0.0, 0.09, 0.0], 1.95, 0.06, cover);
        }
        Piece::Charpoy => {
            m.legs(wood, 0.95, 0.03, 1.85, 0.46, 0.07);
            for x in [-0.475, 0.415] {
                m.wood([x, 0.36, 0.03], [x + 0.06, 0.42, 1.88]);
            }
            m.mid(S::Matting, tint(0xc9b17c), 0.84, [0.38, 0.03], [0.05, 1.8]);
            let c = m.cloth(0);
            m.mid(S::Cloth, c, 0.84, [0.41, 0.05], [0.6, 1.25]);
            m.bed([0.0, 0.41, 0.0], 1.85, 0.05, c);
            m.solid(0.95, [0.3, 0.46], [0.0, 1.9]);
        }
        Piece::Couch => {
            // A dining couch: its raised end to one side, a low table before it.
            m.block(S::Wood, wood, [-0.95, 0.34, 0.05], [0.95, 0.44, 0.85]);
            m.legs(wood, 1.86, 0.08, 0.74, 0.36, 0.08);
            let (a, b) = (m.cloth(0), m.cloth(1));
            m.block(S::Cloth, a, [-0.93, 0.44, 0.07], [0.93, 0.56, 0.83]);
            m.block(S::Wood, wood, [0.89, 0.44, 0.05], [0.95, 0.85, 0.85]);
            m.block(S::Cloth, b, [0.62, 0.56, 0.12], [0.9, 0.78, 0.78]);
            m.solid(1.9, [0.0, 0.6], [0.0, 0.86]);
            let top = shade(wood, 1.15);
            m.turned(
                S::Wood,
                top,
                [-0.2, 0.0, 1.15],
                14,
                &[
                    [0.05, 0.0],
                    [0.04, 0.42],
                    [0.28, 0.44],
                    [0.28, 0.47],
                    [0.0, 0.47],
                ],
            );
            let pot = m.style.pot;
            m.bowl([-0.25, 0.47, 1.12], 0.1, pot);
            m.perch([0.38, 0.52], To::Sit(0.56));
        }
        Piece::BoxBed => {
            let c = wood;
            m.mid(S::Boards, c, 1.5, [0.0, 0.5], [0.0, 1.0]);
            m.mid(S::Boards, c, 1.5, [1.95, 0.08], [0.0, 1.05]);
            for (a, b) in [(-0.75, -0.7), (0.7, 0.75)] {
                m.block(S::Boards, c, [a, 0.5, 0.0], [b, 1.95, 1.0]);
            }
            let (cover, curtain) = (m.cloth(0), m.cloth(1));
            m.mid(S::Cloth, cover, 1.4, [0.5, 0.18], [0.03, 0.94]);
            m.block(S::Cloth, curtain, [-0.7, 0.5, 0.96], [-0.35, 1.95, 1.0]);
            m.block(S::Cloth, curtain, [0.45, 0.5, 0.96], [0.7, 1.95, 1.0]);
            m.solid(1.5, [0.0, 2.0], [0.0, 1.0]);
        }
        Piece::PlainBed => {
            let w = m.dice.between(0.95, 1.4);
            m.legs(wood, w, 0.0, 1.95, 0.5, 0.07);
            m.mid(S::Wood, wood, w, [0.28, 0.14], [0.0, 1.95]);
            m.mid(S::Wood, wood, w, [0.4, 0.5], [0.0, 0.04]);
            m.bedding(w, 1.95, 0.42, 1);
        }
        Piece::FourPoster => {
            let (w, long) = (1.55, 2.05);
            let curtain = m.cloth(1);
            for x in [-w / 2.0, w / 2.0 - 0.09] {
                for z in [0.0, long - 0.09] {
                    m.wood([x, 0.0, z], [x + 0.09, 2.05, z + 0.09]);
                }
                m.block(
                    S::Cloth,
                    curtain,
                    [x + 0.01, 0.4, 0.09],
                    [x + 0.08, 2.0, 0.5],
                );
            }
            m.mid(S::Cloth, curtain, w + 0.04, [1.9, 0.2], [0.0, long]);
            m.mid(S::Wood, wood, w, [0.3, 0.2], [0.0, long]);
            m.mid(S::Wood, wood, w, [0.5, 0.75], [0.0, 0.05]);
            m.bedding(w - 0.1, long, 0.5, 2);
            m.solid(w, [1.85, 2.1], [0.0, long]);
        }
        Piece::BrassBed => {
            let (w, long) = (1.4, 2.0);
            for (z, h) in [(0.0, 1.25), (long - 0.04, 0.9)] {
                for x in [-w / 2.0, w / 2.0 - 0.05] {
                    m.block(S::Plain, metal, [x, 0.0, z], [x + 0.05, h, z + 0.04]);
                }
                for k in 1..8 {
                    let x = -w / 2.0 + w * k as f32 / 8.0;
                    m.block(
                        S::Plain,
                        metal,
                        [x - 0.01, 0.4, z + 0.01],
                        [x + 0.01, h - 0.06, z + 0.03],
                    );
                }
                m.mid(S::Plain, metal, w, [h - 0.06, 0.04], [z, 0.04]);
            }
            m.bedding(w - 0.06, long, 0.5, 2);
        }
        Piece::ModernBed => {
            let w = m.dice.pick(&[0.95, 1.45, 1.6]);
            let head = m.cloth(2);
            m.mid(S::Wood, wood, w + 0.06, [0.1, 0.22], [0.02, 2.02]);
            m.mid(S::Cloth, head, w + 0.1, [0.1, 0.95], [0.0, 0.07]);
            m.bedding(w, 2.02, 0.32, if w > 1.0 { 2 } else { 1 });
            for x in [-w / 2.0 - 0.48, w / 2.0 + 0.08] {
                m.block(S::Wood, wood, [x, 0.1, 0.02], [x + 0.4, 0.5, 0.4]);
            }
            let from = m.out.patches.len();
            m.turned(
                S::Cloth,
                [1.6, 1.3, 0.9],
                [w / 2.0 + 0.28, 0.62, 0.2],
                10,
                &[[0.13, 0.0], [0.09, 0.18]],
            );
            m.glow(from);
            m.turned(
                S::Plain,
                metal,
                [w / 2.0 + 0.28, 0.5, 0.2],
                8,
                &[[0.05, 0.0], [0.02, 0.14]],
            );
            m.light([w / 2.0 + 0.28, 0.75, 0.3], SOFT_WHITE, 0.35);
        }
        Piece::Kang => {
            let w = m.dice.between(1.9, 2.4);
            m.mid(S::Brick, tint(0x9a8b76), w, [0.0, 0.55], [0.0, 1.6]);
            m.mid(S::Matting, tint(0xb9a26a), w, [0.55, 0.03], [0.0, 1.6]);
            let (a, b) = (m.cloth(0), m.cloth(1));
            m.block(S::Cloth, a, [-w / 2.0 + 0.1, 0.58, 0.1], [0.0, 0.78, 0.6]);
            m.block(
                S::Cloth,
                b,
                [-w / 2.0 + 0.14, 0.78, 0.14],
                [-0.04, 0.92, 0.56],
            );
            m.block(S::Wood, wood, [0.15, 0.78, 0.5], [0.75, 0.82, 1.0]);
            m.block(S::Wood, wood, [0.2, 0.58, 0.55], [0.7, 0.78, 0.95]);
            m.solid(w, [0.0, 0.6], [0.0, 1.6]);
            let table = Some(Table {
                top: 0.82,
                edge: 0.3,
            });
            m.faces([0.45, 1.3], Vec2::NEG_Y, To::Ground { seat: 0.58, table });
        }
        Piece::Hammock => {
            let c = m.cloth(0);
            let n = 8;
            let at = |k: i32| {
                let t = k as f32 / n as f32 * 2.0 - 1.0;
                (
                    t * 1.15,
                    0.62 + 0.55 * t * t,
                    0.32 * (1.0 - t * t).max(0.02).sqrt(),
                )
            };
            for k in 0..n {
                let ((x0, y0, w0), (x1, y1, w1)) = (at(k), at(k + 1));
                let quad = [v(x0, y0, w0), v(x1, y1, w1), v(x1, y1, -w1), v(x0, y0, -w0)];
                m.out
                    .patches
                    .push(flat(S::Cloth, c, quad, Vec2::new(x0, 0.0)));
                let [a, b, c2, d] = quad;
                m.out
                    .patches
                    .push(flat(S::Cloth, c, [d, c2, b, a], Vec2::new(x0, 0.0)));
            }
            for x in [-1.25, 1.15] {
                m.wood([x, 0.0, -0.05], [x + 0.1, 1.35, 0.05]);
            }
        }
        Piece::Cradle => {
            m.mid(S::Wood, wood, 0.5, [0.16, 0.3], [0.1, 0.9]);
            m.mid(S::Wood, wood, 0.62, [0.0, 0.16], [0.2, 0.06]);
            m.mid(S::Wood, wood, 0.62, [0.0, 0.16], [0.82, 0.06]);
            let c = m.cloth(1);
            m.mid(S::Cloth, c, 0.44, [0.42, 0.08], [0.14, 0.82]);
            m.solid(0.6, [0.0, 0.5], [0.1, 1.0]);
        }
        _ => {}
    }
}

fn seats(piece: Piece, m: &mut Maker) {
    let wood = m.style.wood;
    match piece {
        Piece::Stools => {
            for (x, z) in [(-0.3, 0.25), (0.28, 0.3)] {
                let h = m.dice.between(0.28, 0.42);
                m.turned(
                    S::Wood,
                    wood,
                    [x, 0.0, z],
                    10,
                    &[
                        [0.17, 0.0],
                        [0.1, h * 0.5],
                        [0.18, h - 0.03],
                        [0.18, h],
                        [0.0, h - 0.02],
                    ],
                );
                m.perch([x, z], To::Sit(h - 0.01));
            }
        }
        Piece::Bench => {
            let w = m.dice.between(1.3, 2.0);
            m.table(w, 0.34, 0.44, 0.02);
            for x in [-w / 4.0, w / 4.0] {
                m.perch([x, 0.2], To::Sit(0.44));
            }
        }
        Piece::Divan => {
            let w = m.dice.between(1.9, 2.8);
            m.mid(S::Boards, wood, w, [0.0, 0.28], [0.0, 0.78]);
            let (seat, back) = (m.cloth(0), m.cloth(1));
            m.mid(S::Carpet, seat, w, [0.28, 0.12], [0.0, 0.8]);
            let n = (w / 0.62) as u32;
            for k in 0..n {
                let each = w / n as f32;
                let x = -w / 2.0 + each * k as f32;
                let c = if k % 2 == 0 { back } else { m.style.cloth[2] };
                m.block(
                    S::Cloth,
                    c,
                    [x + 0.02, 0.4, 0.02],
                    [x + each - 0.02, 0.76, 0.2],
                );
            }
            m.solid(w, [0.0, 0.45], [0.0, 0.8]);
            for x in [-w / 4.0, w / 4.0] {
                m.perch([x, 0.36], To::Sit(0.4));
            }
        }
        Piece::Cushions => {
            for (k, (x, z)) in [(-0.62, 0.0), (0.62, 0.05), (0.0, 0.62), (0.0, -0.62)]
                .into_iter()
                .enumerate()
            {
                let c = m.cloth(k);
                let s = m.dice.between(0.22, 0.28);
                m.block(S::Cloth, c, [x - s, 0.0, z - s], [x + s, 0.09, z + s]);
                // They face each other across the middle.
                let front = -Vec2::new(x, z).normalize();
                let to = To::Ground {
                    seat: 0.09,
                    table: None,
                };
                m.faces([x, z], front, to);
            }
        }
        Piece::Settle => {
            m.mid(S::Boards, wood, 1.6, [0.0, 0.4], [0.02, 0.46]);
            m.mid(S::Boards, wood, 1.6, [0.4, 0.91], [0.0, 0.05]);
            for x in [-0.8, 0.75] {
                m.block(S::Wood, wood, [x, 0.4, 0.0], [x + 0.05, 0.85, 0.46]);
            }
            let c = m.cloth(0);
            m.mid(S::Cloth, c, 1.46, [0.4, 0.06], [0.06, 0.4]);
            m.solid(1.6, [0.0, 0.55], [0.0, 0.5]);
            for x in [-0.36, 0.36] {
                m.perch([x, 0.2], To::Sit(0.46));
            }
        }
        Piece::Armchair | Piece::Sofa => {
            let w = if piece == Piece::Sofa {
                m.dice.between(1.7, 2.1)
            } else {
                0.86
            };
            let c = m.cloth(0);
            let soft = shade(c, 1.12);
            m.mid(S::Cloth, c, w, [0.1, 0.18], [0.04, 0.8]);
            m.mid(S::Cloth, c, w, [0.28, 0.58], [0.04, 0.2]);
            for x in [-w / 2.0, w / 2.0 - 0.16] {
                m.block(S::Cloth, c, [x, 0.28, 0.04], [x + 0.16, 0.6, 0.84]);
            }
            let seats = ((w - 0.3) / 0.6).round().max(1.0);
            for k in 0..seats as u32 {
                let each = (w - 0.34) / seats;
                let x = -w / 2.0 + 0.17 + each * k as f32;
                m.block(
                    S::Cloth,
                    soft,
                    [x + 0.01, 0.28, 0.24],
                    [x + each - 0.01, SOFA_M, 0.86],
                );
                m.block(
                    S::Cloth,
                    soft,
                    [x + 0.01, SOFA_M, 0.2],
                    [x + each - 0.01, 0.84, 0.36],
                );
            }
            if piece == Piece::Sofa {
                // The third seat, if it has one, is for whoever lies down.
                for x in [-w / 2.0 + 0.47, w / 2.0 - 0.47] {
                    m.perch([x, 0.49], To::Sit(SOFA_M));
                }
            } else {
                m.perch([0.0, 0.49], To::Sit(SOFA_M));
            }
            m.legs(wood, w - 0.1, 0.1, 0.68, 0.1, 0.05);
            if m.dice.chance(0.6) {
                m.throw_pillow(w, piece == Piece::Sofa);
            }
            m.solid(w, [0.0, 0.55], [0.0, 0.86]);
            m.solid(w, [0.55, 0.88], [0.0, 0.26]);
        }
        _ => {}
    }
}

/// How high (m) the seats of sofas and armchairs are.
const SOFA_M: f32 = 0.42;

fn tables(piece: Piece, m: &mut Maker) {
    let (wood, pot, metal) = (m.style.wood, m.style.pot, m.style.metal);
    match piece {
        Piece::LowTable => {
            let (w, d) = (m.dice.between(0.75, 1.1), m.dice.between(0.55, 0.75));
            let h = 0.32;
            m.legs(wood, w - 0.06, -d / 2.0 + 0.03, d - 0.06, h, 0.05);
            m.mid(
                S::Wood,
                shade(wood, 1.12),
                w,
                [h - 0.03, 0.04],
                [-d / 2.0, d],
            );
            m.laid(w, d, h + 0.01, -d / 2.0);
            for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
                let (c, z) = (m.cloth(k), side * (d / 2.0 + 0.3));
                m.block(S::Cloth, c, [-0.25, 0.0, z - 0.24], [0.25, 0.06, z + 0.24]);
                let table = Some(Table {
                    top: h + 0.01,
                    edge: 0.3,
                });
                let to = To::Ground { seat: 0.06, table };
                m.faces([0.0, z], Vec2::Y * -side, to);
            }
            m.solid(w, [0.0, h + 0.05], [-d / 2.0, d / 2.0]);
        }
        Piece::TrayTable => {
            m.turned(
                S::Wood,
                wood,
                [0.0, 0.0, 0.0],
                8,
                &[[0.24, 0.0], [0.16, 0.18], [0.24, 0.34]],
            );
            m.turned(
                S::Plain,
                metal,
                [0.0, 0.34, 0.0],
                18,
                &[
                    [0.36, 0.0],
                    [0.42, 0.04],
                    [0.4, 0.04],
                    [0.36, 0.015],
                    [0.0, 0.015],
                ],
            );
            m.pot([0.05, 0.355, 0.02], 0.07, 0.22, shade(metal, 1.1));
            for a in [0.5_f32, 2.4, 4.3] {
                m.bowl([0.25 * a.cos(), 0.355, 0.25 * a.sin()], 0.05, pot);
            }
            m.solid(0.8, [0.0, 0.42], [-0.4, 0.4]);
            for way in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                let foot = way * -0.78;
                let table = Some(Table {
                    top: 0.38,
                    edge: 0.37,
                });
                m.faces([foot.x, foot.y], way, To::Ground { seat: 0.0, table });
            }
        }
        Piece::RoundTable => {
            let c = m.cloth(1);
            m.turned(
                S::Wood,
                wood,
                [0.0, 0.0, 0.0],
                8,
                &[[0.24, 0.0], [0.06, 0.08], [0.06, 0.7]],
            );
            m.turned(
                S::Cloth,
                c,
                [0.0, 0.5, 0.0],
                16,
                &[[0.52, 0.0], [0.5, 0.24], [0.0, 0.24]],
            );
            m.pot([0.0, 0.74, 0.0], 0.09, 0.22, pot);
            for (dx, dz) in [(-0.07, 0.0), (0.05, 0.05), (0.02, -0.06)] {
                let bloom = tint(m.dice.pick(&[0xd9574a, 0xf0c94a, 0xe9e4f0, 0xb05a9c]));
                m.turned(
                    S::Plain,
                    tint(0x4c7a3a),
                    [dx, 0.9, dz],
                    4,
                    &[[0.008, 0.0], [0.008, 0.2]],
                );
                m.turned(
                    S::Plain,
                    bloom,
                    [dx, 1.08, dz],
                    6,
                    &[[0.0, 0.0], [0.055, 0.04], [0.0, 0.08]],
                );
            }
            m.chair(-0.62, -0.2, false, wood);
            m.chair(0.66, -0.2, true, wood);
            m.perch([-0.62, 0.0], To::Sit(0.47));
            m.faces([0.66, 0.02], Vec2::NEG_Y, To::Sit(0.47));
            m.solid(1.0, [0.0, 0.78], [-0.5, 0.5]);
        }
        Piece::Trestle => {
            let w = m.dice.between(1.6, 2.2);
            m.mid(S::Boards, shade(wood, 1.1), w, [0.7, 0.05], [-0.36, 0.72]);
            for x in [-w * 0.36, w * 0.36] {
                m.block(S::Wood, wood, [x - 0.04, 0.0, -0.28], [x + 0.04, 0.7, 0.28]);
            }
            for z in [-0.82, 0.54] {
                m.mid(S::Boards, wood, w, [0.4, 0.05], [z, 0.28]);
                for x in [-w * 0.4, w * 0.4] {
                    m.block(
                        S::Wood,
                        wood,
                        [x - 0.03, 0.0, z + 0.03],
                        [x + 0.03, 0.4, z + 0.25],
                    );
                }
            }
            for (z, way) in [(-0.68, Vec2::Y), (0.68, Vec2::NEG_Y)] {
                for x in [-w / 4.0, w / 4.0] {
                    let table = Table {
                        top: 0.75,
                        edge: 0.32,
                    };
                    m.faces([x, z], way, To::Table { seat: 0.45, table });
                }
            }
            m.laid(w, 0.72, 0.75, -0.36);
            m.solid(w, [0.0, 0.8], [-0.36, 0.36]);
            m.solid(w, [0.0, 0.45], [-0.82, 0.82]);
        }
        Piece::Dining => {
            let w = m.dice.between(1.2, 1.8);
            m.table(w, 0.8, 0.75, -0.4);
            let c = shade(wood, 0.95);
            for x in [-w * 0.26, w * 0.26] {
                m.chair(x, -0.78, false, c);
                m.chair(x, 0.36, true, c);
                for (z, way) in [(-0.58, Vec2::Y), (0.58, Vec2::NEG_Y)] {
                    let table = Table {
                        top: 0.75,
                        edge: 0.18,
                    };
                    m.faces([x, z], way, To::Table { seat: 0.47, table });
                }
            }
            m.laid(w, 0.8, 0.75, -0.4);
        }
        Piece::SquareTable => {
            m.table(0.9, 0.9, 0.82, -0.45);
            m.chair(-0.76, -0.21, false, wood);
            m.chair(0.76, -0.21, false, wood);
            for x in [-0.76, 0.76] {
                m.perch([x, -0.01], To::Sit(0.47));
            }
            m.pot([0.0, 0.82, 0.0], 0.08, 0.16, pot);
            m.bowl([0.22, 0.82, 0.15], 0.05, pot);
            m.bowl([-0.22, 0.82, 0.12], 0.05, pot);
        }
        Piece::Desk => {
            let w = m.dice.between(1.1, 1.45);
            m.table(w, 0.62, 0.74, 0.02);
            m.block(
                S::Wood,
                wood,
                [w / 2.0 - 0.42, 0.1, 0.06],
                [w / 2.0 - 0.04, 0.7, 0.58],
            );
            m.chair(-0.15, 0.6, true, wood);
            let keys = match m.style.year.0 {
                y if y >= 2005.0 => Some(0.54),
                y if y >= 1984.0 => Some(0.32),
                _ => None,
            };
            let table = Table {
                top: 0.745,
                edge: 0.17,
            };
            let to = To::Desk {
                seat: 0.47,
                table,
                keys,
            };
            m.faces([-0.15, 0.82], Vec2::NEG_Y, to);
            let grey = tint(0xcfcabb);
            if after(m, YearCe(2005.0)) {
                m.block(
                    S::Plain,
                    tint(0x8f9296),
                    [-0.32, 0.745, 0.2],
                    [0.04, 0.76, 0.44],
                );
                m.block(
                    S::Plain,
                    tint(0x222428),
                    [-0.32, 0.76, 0.18],
                    [0.04, 0.99, 0.195],
                );
                let top = [[-0.316, 0.036], [0.203, 0.437]];
                m.keys(top, 0.7605, [0.0, keys::DECK]);
                let (lo, hi) = ([-0.3, 0.785], [0.02, 0.965]);
                m.screen(Programme::Laptop, [1.25; 3], [lo, hi], 0.1955);
            } else if after(m, YearCe(1984.0)) {
                m.block(S::Plain, grey, [-0.36, 0.75, 0.1], [0.04, 1.12, 0.48]);
                m.block(S::Plain, grey, [-0.38, 0.745, 0.5], [0.06, 0.775, 0.62]);
                m.keys([[-0.375, 0.055], [0.503, 0.617]], 0.7755, keys::KEYS);
                let (lo, hi) = ([-0.31, 0.83], [-0.01, 1.055]);
                let shown = m.dice.pick(&[Programme::Files, Programme::Table]);
                m.screen(shown, [1.1; 3], [lo, hi], 0.4805);
            } else {
                m.block(
                    S::Plain,
                    tint(0xefe8d5),
                    [-0.2, 0.745, 0.25],
                    [0.02, 0.76, 0.55],
                );
                m.block(
                    S::Plain,
                    tint(0x5a2b22),
                    [0.1, 0.745, 0.2],
                    [0.26, 0.79, 0.42],
                );
            }
        }
        _ => {}
    }
}

fn stores(piece: Piece, m: &mut Maker) {
    let (wood, pot, metal) = (m.style.wood, m.style.pot, m.style.metal);
    match piece {
        Piece::Chest => {
            let w = m.dice.between(0.85, 1.25);
            m.mid(S::Boards, wood, w, [0.04, 0.44], [0.02, 0.48]);
            m.mid(
                S::Boards,
                shade(wood, 1.12),
                w + 0.04,
                [0.48, 0.06],
                [0.0, 0.52],
            );
            for x in [-w * 0.32, w * 0.32] {
                m.block(
                    S::Plain,
                    shade(metal, 0.7),
                    [x - 0.025, 0.04, 0.5],
                    [x + 0.025, 0.5, 0.507],
                );
            }
            m.solid(w, [0.0, 0.54], [0.0, 0.52]);
        }
        Piece::Chests => {
            // A yurt's painted chests with the bedding folded on them.
            for (k, x) in [-0.52, 0.52].into_iter().enumerate() {
                let c = mix(wood, m.cloth(k), 0.45);
                m.block(S::Wood, c, [x - 0.5, 0.0, 0.02], [x + 0.5, 0.62, 0.5]);
                m.block(
                    S::Carpet,
                    m.style.metal,
                    [x - 0.44, 0.08, 0.5],
                    [x + 0.44, 0.54, 0.508],
                );
                for j in 0..3 {
                    let (c, y) = (m.cloth(k + j), 0.62 + 0.1 * j as f32);
                    m.block(S::Cloth, c, [x - 0.4, y, 0.06], [x + 0.4, y + 0.095, 0.46]);
                }
            }
            m.solid(2.0, [0.0, 0.92], [0.0, 0.52]);
        }
        Piece::Dresser => {
            m.cabinet(wood, 1.25, [0.06, 0.86], 0.46, 3, 2);
            m.mid(S::Wood, shade(wood, 1.1), 1.32, [0.86, 0.04], [0.0, 0.5]);
            m.mid(S::Boards, shade(wood, 0.8), 1.2, [0.9, 1.0], [0.0, 0.03]);
            for y in [1.2, 1.55, 1.88] {
                m.mid(S::Wood, wood, 1.24, [y, 0.025], [0.0, 0.2]);
            }
            for y in [1.225, 1.575] {
                for k in 0..5 {
                    let x = -0.48 + 0.24 * k as f32;
                    let blue = mix(pot, tint(0x3d5f94), 0.25 * m.dice.roll());
                    m.block(
                        S::Plain,
                        blue,
                        [x - 0.095, y, 0.05],
                        [x + 0.095, y + 0.2, 0.065],
                    );
                }
            }
            m.solid(1.3, [0.0, 1.95], [0.0, 0.35]);
        }
        Piece::Wardrobe => {
            let c = shade(wood, 1.05);
            m.cabinet(c, 1.15, [0.08, 1.95], 0.56, 2, 1);
            m.mid(S::Wood, wood, 1.24, [1.95, 0.08], [0.0, 0.62]);
        }
        Piece::Bookcase => {
            let (w, h) = (m.dice.between(0.8, 1.2), m.dice.between(1.6, 2.05));
            m.case(w, h, 0.28, 5);
            for k in 0..5 {
                let y = 0.085 + k as f32 * (h - 0.09) / 5.0;
                m.books([-w / 2.0 + 0.05, w / 2.0 - 0.04], y, 0.06, 0.16);
            }
        }
        Piece::Tansu => {
            m.cabinet(wood, 1.0, [0.0, 0.5], 0.42, 2, 2);
            m.cabinet(shade(wood, 1.06), 1.0, [0.5, 0.98], 0.42, 3, 2);
        }
        _ => {}
    }
}

fn vessels(piece: Piece, m: &mut Maker) {
    let (wood, pot, metal) = (m.style.wood, m.style.pot, m.style.metal);
    match piece {
        Piece::Jars => {
            for (x, z) in [(-0.34, 0.2), (0.0, 0.24), (0.33, 0.19)] {
                let (r, h) = (m.dice.between(0.12, 0.17), m.dice.between(0.36, 0.62));
                let c = shade(pot, m.dice.between(0.8, 1.1));
                m.pot([x, 0.0, z], r, h, c);
            }
            m.solid(0.95, [0.0, 0.5], [0.0, 0.4]);
        }
        Piece::BigJar => {
            let h = m.dice.between(0.8, 1.05);
            m.pot([0.0, 0.0, 0.36], 0.34, h, pot);
            m.solid(0.6, [0.0, h], [0.04, 0.66]);
        }
        Piece::Baskets => {
            for (x, z, r) in [(-0.28, 0.26, 0.22), (0.22, 0.24, 0.2), (0.02, 0.55, 0.14)] {
                let h = r * m.dice.between(1.1, 1.8);
                let c = shade(tint(0xb08a50), m.dice.between(0.75, 1.15));
                m.turned(
                    S::Matting,
                    c,
                    [x, 0.0, z],
                    10,
                    &[
                        [r * 0.75, 0.0],
                        [r, h * 0.6],
                        [r * 0.92, h],
                        [r * 0.8, h],
                        [0.0, h * 0.7],
                    ],
                );
            }
        }
        Piece::Sacks => {
            for (x, z) in [(-0.3, 0.26), (0.26, 0.28), (0.0, 0.62)] {
                let c = shade(tint(0xb49a70), m.dice.between(0.85, 1.1));
                m.turned(
                    S::Cloth,
                    c,
                    [x, 0.0, z],
                    9,
                    &[
                        [0.2, 0.0],
                        [0.25, 0.15],
                        [0.21, 0.48],
                        [0.06, 0.58],
                        [0.12, 0.68],
                        [0.0, 0.66],
                    ],
                );
            }
            m.solid(1.0, [0.0, 0.6], [0.0, 0.55]);
        }
        Piece::Barrel => {
            m.turned(
                S::Boards,
                wood,
                [0.0, 0.0, 0.34],
                12,
                &[
                    [0.24, 0.0],
                    [0.31, 0.42],
                    [0.24, 0.84],
                    [0.22, 0.84],
                    [0.0, 0.8],
                ],
            );
            for y in [0.14, 0.62] {
                m.turned(
                    S::Plain,
                    tint(0x3b3a3a),
                    [0.0, y, 0.34],
                    12,
                    &[[0.292, 0.0], [0.3, 0.05]],
                );
            }
            m.solid(0.58, [0.0, 0.85], [0.05, 0.63]);
        }
        Piece::ShelfOfPots => {
            m.case(1.0, 1.7, 0.32, 3);
            for k in 0..9 {
                let (i, j) = (k % 3, k / 3);
                let y = 0.085 + j as f32 * 0.537;
                let c = shade(pot, m.dice.between(0.75, 1.15));
                let (r, h) = (m.dice.between(0.08, 0.13), m.dice.between(0.16, 0.36));
                m.pot([-0.3 + 0.3 * i as f32, y, 0.17], r, h, c);
            }
        }
        Piece::KitchenUnits => {
            let w = m.dice.between(1.4, 2.6);
            let front = if after(m, YearCe(1960.0)) {
                m.dice
                    .pick(&[0xf1efe9, 0x7f9a94, 0xb98f5e, 0x39424a, 0xd8d2c2])
            } else {
                0xe7dfc9
            };
            m.cabinet(tint(front), w, [0.08, 0.86], 0.58, 4, 1);
            m.mid(S::Plain, tint(0x4b4a48), w, [0.86, 0.04], [0.0, 0.62]);
            // The hob, the sink and its tap.
            if after(m, YearCe(1975.0)) {
                m.block(
                    S::Plain,
                    tint(0x151517),
                    [-w / 2.0 + 0.1, 0.9, 0.08],
                    [-w / 2.0 + 0.66, 0.93, 0.54],
                );
            } else {
                // An enamelled cooker with four rings and an oven door.
                let (x, enamel) = (-w / 2.0 + 0.38, tint(0xf0ece0));
                m.block(
                    S::Plain,
                    enamel,
                    [x - 0.3, 0.03, 0.02],
                    [x + 0.3, 0.915, 0.62],
                );
                m.block(
                    S::Plain,
                    enamel,
                    [x - 0.3, 0.915, 0.02],
                    [x + 0.3, 1.1, 0.06],
                );
                m.block(
                    S::Plain,
                    tint(0x2a2a2c),
                    [x - 0.22, 0.3, 0.62],
                    [x + 0.22, 0.58, 0.63],
                );
                m.block(
                    S::Plain,
                    metal,
                    [x - 0.24, 0.66, 0.62],
                    [x + 0.24, 0.69, 0.66],
                );
                for (dx, z) in [(-0.13, 0.2), (0.13, 0.2), (-0.13, 0.45), (0.13, 0.45)] {
                    m.turned(
                        S::Plain,
                        tint(0x1c1c1e),
                        [x + dx, 0.915, z],
                        8,
                        &[[0.09, 0.0], [0.09, 0.015], [0.0, 0.015]],
                    );
                }
            }
            m.pot([-w / 2.0 + 0.25, 0.93, 0.2], 0.1, 0.16, shade(metal, 0.9));
            m.block(S::Plain, metal, [0.1, 0.9, 0.1], [0.66, 0.91, 0.52]);
            m.block(
                S::Plain,
                shade(metal, 0.45),
                [0.14, 0.91, 0.14],
                [0.62, 0.912, 0.48],
            );
            m.block(S::Plain, metal, [0.36, 0.9, 0.05], [0.39, 1.16, 0.08]);
            m.block(S::Plain, metal, [0.36, 1.13, 0.05], [0.39, 1.16, 0.26]);
            // Under a window there are no cupboards over it.
            if after(m, YearCe(1935.0)) && m.dice.chance(0.85) {
                let (tiles, c) = m.style.tiling.wall;
                m.mid(tiles, c, w, [0.9, 0.5], [0.0, 0.012]);
                m.cabinet(tint(front), w, [1.4, 2.0], 0.32, 4, 1);
            }
            m.solid(w, [0.0, 1.0], [0.0, 0.62]);
            m.faces(
                [-w / 2.0 + 0.3, 0.86],
                Vec2::NEG_Y,
                To::Stove(v(0.66, 1.06, -0.05)),
            );
        }
        Piece::Fridge => {
            let old = !after(m, YearCe(1975.0));
            let (h, c) = if old {
                (1.45, 0xeae5d6)
            } else {
                (1.78, m.dice.pick(&[0xf2f2f0, 0xb4b7ba, 0x2d2f33]))
            };
            let c = tint(c);
            m.mid(S::Plain, c, 0.62, [0.03, h], [0.02, 0.6]);
            m.mid(
                S::Plain,
                shade(c, 1.06),
                0.6,
                [0.05, h * 0.62],
                [0.62, 0.03],
            );
            m.mid(
                S::Plain,
                shade(c, 1.06),
                0.6,
                [0.07 + h * 0.62, h * 0.36 - 0.02],
                [0.62, 0.03],
            );
            m.block(
                S::Plain,
                metal,
                [0.22, h * 0.4, 0.65],
                [0.25, h * 0.6, 0.68],
            );
            m.solid(0.62, [0.0, h], [0.0, 0.66]);
        }
        _ => {}
    }
}

fn works(piece: Piece, m: &mut Maker) {
    let (wood, metal, pot) = (m.style.wood, m.style.metal, m.style.pot);
    match piece {
        Piece::Loom => {
            for x in [-0.7, 0.62] {
                m.wood([x, 0.0, 0.1], [x + 0.08, 1.75, 0.18]);
            }
            m.wood([-0.78, 1.65, 0.09], [0.78, 1.73, 0.19]);
            let (a, b) = (m.cloth(0), m.cloth(1));
            m.mid(
                S::Cloth,
                shade(tint(0xd8ccb0), 0.9),
                1.2,
                [0.3, 0.75],
                [0.13, 0.01],
            );
            m.mid(S::Carpet, a, 1.2, [1.05, 0.6], [0.12, 0.03]);
            m.mid(S::Cloth, b, 1.2, [1.0, 0.05], [0.12, 0.03]);
            for k in 0..7 {
                let x = -0.54 + 0.18 * k as f32;
                m.turned(
                    S::Plain,
                    pot,
                    [x, 0.2, 0.135],
                    6,
                    &[[0.03, 0.0], [0.045, 0.05], [0.02, 0.1]],
                );
            }
            m.solid(1.4, [0.0, 1.75], [0.05, 0.22]);
        }
        Piece::Quern => {
            let stone = tint(0x8b857b);
            m.block(S::Plaster, stone, [-0.22, 0.0, 0.15], [0.22, 0.13, 0.75]);
            m.block(
                S::Plaster,
                shade(stone, 1.15),
                [-0.26, 0.13, 0.4],
                [0.26, 0.2, 0.5],
            );
            m.bowl([0.45, 0.0, 0.4], 0.16, pot);
        }
        Piece::Mortar => {
            m.turned(
                S::Wood,
                wood,
                [0.0, 0.0, 0.3],
                10,
                &[
                    [0.17, 0.0],
                    [0.12, 0.2],
                    [0.22, 0.55],
                    [0.18, 0.55],
                    [0.0, 0.3],
                ],
            );
            m.turned(
                S::Wood,
                shade(wood, 1.2),
                [0.05, 0.35, 0.3],
                6,
                &[[0.04, 0.0], [0.025, 0.4], [0.04, 0.95], [0.0, 0.97]],
            );
        }
        Piece::Spears => {
            for k in 0..4 {
                let x = -0.24 + 0.16 * k as f32;
                m.block(S::Wood, wood, [x, 0.0, 0.05], [x + 0.025, 1.6, 0.075]);
                m.turned(
                    S::Plain,
                    tint(0x55524c),
                    [x + 0.012, 1.6, 0.062],
                    4,
                    &[[0.03, 0.0], [0.0, 0.16]],
                );
            }
        }
        Piece::Drum => {
            m.turned(
                S::Wood,
                wood,
                [0.0, 0.0, 0.26],
                12,
                &[[0.14, 0.0], [0.13, 0.3], [0.21, 0.62]],
            );
            m.turned(
                S::Plain,
                tint(0xdccaa4),
                [0.0, 0.62, 0.26],
                12,
                &[[0.21, 0.0], [0.0, 0.01]],
            );
        }
        Piece::Piano => {
            let c = tint(m.dice.pick(&[0x17120f, 0x3e2115, 0x55301b]));
            m.mid(S::Wood, c, 1.45, [0.0, 1.2], [0.0, 0.34]);
            m.mid(S::Wood, c, 1.45, [0.62, 0.1], [0.34, 0.26]);
            m.mid(S::Plain, tint(0xf1ecdf), 1.3, [0.72, 0.02], [0.36, 0.2]);
            for k in 0..22 {
                if ![2, 6, 9, 13, 16, 20].contains(&k) {
                    let x = -0.62 + 0.0565 * k as f32;
                    m.block(
                        S::Plain,
                        tint(0x111111),
                        [x, 0.74, 0.36],
                        [x + 0.028, 0.752, 0.48],
                    );
                }
            }
            for x in [-0.7, 0.62] {
                m.block(S::Wood, c, [x, 0.0, 0.5], [x + 0.08, 0.62, 0.58]);
            }
            m.mid(S::Wood, c, 0.7, [0.44, 0.06], [0.8, 0.3]);
            m.mid(S::Wood, c, 0.5, [0.0, 0.44], [0.9, 0.1]);
            m.solid(1.45, [0.0, 1.22], [0.0, 0.36]);
            m.solid(1.45, [0.0, 0.76], [0.0, 0.6]);
            let to = To::Piano {
                seat: 0.5,
                keys: Vec2::new(0.45, 0.75),
            };
            m.faces([0.0, 0.94], Vec2::NEG_Y, to);
        }
        Piece::LongClock => {
            m.mid(S::Wood, wood, 0.46, [0.0, 0.5], [0.0, 0.28]);
            m.mid(S::Wood, wood, 0.32, [0.5, 0.85], [0.02, 0.22]);
            m.mid(S::Wood, wood, 0.48, [1.35, 0.6], [0.0, 0.28]);
            m.mid(S::Plain, tint(0xefe6cc), 0.32, [1.45, 0.34], [0.28, 0.006]);
            m.block(
                S::Plain,
                tint(0x111111),
                [-0.01, 1.61, 0.286],
                [0.01, 1.76, 0.29],
            );
            m.block(
                S::Plain,
                tint(0x111111),
                [0.0, 1.61, 0.286],
                [0.1, 1.63, 0.29],
            );
            m.solid(0.46, [0.0, 1.95], [0.0, 0.28]);
        }
        Piece::Radio => {
            m.table(0.6, 0.42, 0.6, 0.02);
            m.mid(S::Wood, shade(wood, 1.15), 0.5, [0.6, 0.38], [0.06, 0.28]);
            m.mid(S::Cloth, tint(0xb79a64), 0.34, [0.74, 0.2], [0.34, 0.006]);
            let from = m.out.patches.len();
            m.mid(
                S::Plain,
                [1.4, 0.9, 0.35],
                0.26,
                [0.65, 0.05],
                [0.34, 0.006],
            );
            m.glow(from);
            m.solid(0.6, [0.0, 1.0], [0.0, 0.42]);
        }
        Piece::Television => television(m),
        Piece::Plant => {
            m.pot([0.0, 0.0, 0.26], 0.17, 0.32, pot);
            for k in 0..9 {
                let a = Vec2::from_angle(k as f32 * 2.4) * m.dice.between(0.16, 0.26);
                let (h, green) = (
                    m.dice.between(0.65, 1.15),
                    shade(tint(0x4d7a3c), m.dice.between(0.7, 1.2)),
                );
                let (foot, tip) = (v(0.0, 0.3, 0.26), v(a.x, h, 0.26 + a.y));
                let side = v(-a.y, 0.0, a.x).normalize_or(Vec3::X) * 0.05;
                let mid = foot.lerp(tip, 0.6) + Vec3::Y * 0.08;
                for quad in [
                    [foot, mid + side, tip, mid - side],
                    [foot, mid - side, tip, mid + side],
                ] {
                    m.out.patches.push(flat(S::Plain, green, quad, Vec2::ZERO));
                }
            }
        }
        Piece::Screen => {
            for k in 0..4 {
                let x = -0.9 + 0.45 * k as f32;
                let z = if k % 2 == 0 { 0.04 } else { 0.1 };
                m.wood([x, 0.0, z], [x + 0.44, 1.6, z + 0.03]);
                let c = mix(tint(0xe3d3a3), m.cloth(k), 0.2);
                m.block(
                    S::Flowers,
                    c,
                    [x + 0.03, 0.05, z + 0.03],
                    [x + 0.41, 1.55, z + 0.035],
                );
            }
            m.solid(1.8, [0.0, 1.6], [0.0, 0.16]);
        }
        _ => {}
    }
    let _ = metal;
}

fn hangings(piece: Piece, m: &mut Maker) {
    let (wood, metal) = (m.style.wood, m.style.metal);
    match piece {
        Piece::Rug => {
            let (w, d) = (m.dice.between(1.6, 2.4), m.dice.between(1.1, 1.6));
            let (a, b, c) = (m.cloth(0), m.cloth(1), m.cloth(2));
            for (inset, y, s, c) in [
                (0.0, 0.0, S::Cloth, b),
                (0.07, 0.003, S::Carpet, c),
                (0.2, 0.006, S::Carpet, a),
                (0.42, 0.009, S::Carpet, mix(a, b, 0.5)),
            ] {
                m.mid(
                    s,
                    c,
                    w - 2.0 * inset,
                    [y, 0.012],
                    [-d / 2.0 + inset, d - 2.0 * inset],
                );
            }
        }
        Piece::Mats => {
            let straw = tint(0xb7a066);
            for (k, x) in [-0.62, 0.62].into_iter().enumerate() {
                let c = shade(straw, m.dice.between(0.85, 1.1));
                m.block(
                    S::Matting,
                    c,
                    [x - 0.55, 0.0, -0.8],
                    [x + 0.55, 0.012 + 0.001 * k as f32, 0.8],
                );
            }
        }
        Piece::Picture => {
            let (w, h) = (m.dice.between(0.35, 0.8), m.dice.between(0.3, 0.55));
            m.mid(S::Wood, mix(wood, metal, 0.5), w, [0.0, h], [0.0, 0.03]);
            // Land, water and sky.
            let sky = mix(tint(0x9fc0d8), tint(0xe6c48c), m.dice.roll());
            let land = mix(tint(0x5d7a45), tint(0x94703f), m.dice.roll());
            m.mid(S::Plain, sky, w - 0.08, [0.04, h - 0.08], [0.03, 0.002]);
            m.mid(S::Plaster, land, w - 0.08, [0.04, h * 0.32], [0.032, 0.002]);
            let x = m.dice.between(-w * 0.25, w * 0.2);
            m.block(
                S::Plain,
                shade(land, 0.55),
                [x, h * 0.3, 0.034],
                [x + w * 0.12, h * 0.68, 0.036],
            );
        }
        Piece::Scroll => {
            m.mid(S::Plain, m.style.cloth[1], 0.46, [0.0, 1.05], [0.0, 0.01]);
            m.mid(S::Plain, tint(0xece2c6), 0.36, [0.14, 0.74], [0.01, 0.002]);
            let ink = tint(0x24211f);
            for (x, y, w, h) in [
                (-0.1, 0.3, 0.05, 0.42),
                (-0.06, 0.52, 0.16, 0.03),
                (0.02, 0.4, 0.1, 0.05),
                (0.09, 0.66, 0.05, 0.05),
            ] {
                m.block(S::Plain, ink, [x, y, 0.012], [x + w, y + h, 0.014]);
            }
            for y in [-0.02, 1.04] {
                m.mid(S::Wood, wood, 0.52, [y, 0.03], [0.0, 0.03]);
            }
        }
        Piece::Hanging => {
            // Herbs, gourds, cobs and pans on a pole.
            m.mid(S::Wood, wood, 0.95, [0.3, 0.03], [0.06, 0.03]);
            for k in 0..6 {
                let x = -0.4 + 0.16 * k as f32;
                let c = tint(m.dice.pick(&[0x7f8a4a, 0xc99b3a, 0xa6502c, 0x8d6b3f]));
                let h = m.dice.between(0.14, 0.28);
                m.turned(
                    S::Matting,
                    c,
                    [x, 0.3 - h, 0.075],
                    6,
                    &[[0.0, 0.0], [0.05, h * 0.3], [0.012, h]],
                );
            }
        }
        Piece::Icons => {
            m.mid(S::Wood, wood, 0.7, [0.0, 0.03], [0.0, 0.14]);
            for (x, w, h) in [(-0.2, 0.18, 0.24), (0.02, 0.22, 0.3), (0.24, 0.16, 0.22)] {
                m.block(
                    S::Plain,
                    metal,
                    [x - w / 2.0, 0.03, 0.02],
                    [x + w / 2.0, 0.03 + h, 0.04],
                );
                m.block(
                    S::Plain,
                    tint(0x6a3324),
                    [x - w * 0.25, 0.06, 0.04],
                    [x + w * 0.25, h * 0.75, 0.043],
                );
                m.block(
                    S::Plain,
                    tint(0xd9b27e),
                    [x - w * 0.12, h * 0.75, 0.04],
                    [x + w * 0.12, h * 0.95, 0.044],
                );
            }
            m.light([0.0, 0.1, 0.2], WARM, 0.12);
        }
        Piece::LookingGlass => {
            let (w, h) = (m.dice.between(0.4, 0.6), m.dice.between(0.55, 0.75));
            m.glass(w, 0.06, h, 0.05, mix(wood, metal, 0.6));
        }
        _ => {}
    }
}

/// Glazed white ware.
fn china() -> Tint {
    tint(0xf1f1ec)
}

/// What taps and pipes are of: brass before chrome.
fn chrome(m: &Maker) -> Tint {
    tint(if fitted(m) { 0xc4c8cc } else { 0xa98443 })
}

fn washing(piece: Piece, m: &mut Maker) {
    let (wood, pot) = (m.style.wood, m.style.pot);
    let china = china();
    let chrome = chrome(m);
    match piece {
        Piece::WashStand => {
            // Before pipes: a jug and a bowl on a stand, and the pot beneath.
            m.table(0.7, 0.42, 0.76, 0.02);
            m.bowl([0.0, 0.76, 0.24], 0.17, pot);
            m.pot([0.24, 0.76, 0.16], 0.07, 0.24, pot);
            m.pot([0.0, 0.0, 0.24], 0.13, 0.2, pot);
        }
        Piece::Basin => {
            if fitted(m) && m.dice.chance(0.55) {
                let c = m.dice.pick(&[0xf0efeb, 0x8d6b45, 0x51606a]);
                m.cabinet(tint(c), 0.8, [0.1, 0.78], 0.44, 2, 1);
                m.mid(S::Porcelain, china, 0.86, [0.78, 0.06], [0.0, 0.48]);
            } else {
                m.turned(
                    S::Porcelain,
                    china,
                    [0.0, 0.0, 0.2],
                    10,
                    &[[0.13, 0.0], [0.08, 0.08], [0.09, 0.62], [0.18, 0.72]],
                );
                m.mid(S::Porcelain, china, 0.6, [0.7, 0.14], [0.0, 0.46]);
            }
            m.turned(
                S::Porcelain,
                shade(china, 0.96),
                [0.0, 0.79, 0.25],
                10,
                &[[0.068, 0.0], [0.17, 0.102], [0.153, 0.102], [0.0, 0.0425]],
            );
            m.turned(
                S::Porcelain,
                shade(china, 0.8),
                [0.0, 0.838, 0.25],
                14,
                &[[0.165, 0.004], [0.0, 0.005]],
            );
            m.block(S::Plain, chrome, [-0.012, 0.84, 0.04], [0.012, 0.98, 0.064]);
            m.block(S::Plain, chrome, [-0.012, 0.96, 0.04], [0.012, 0.98, 0.18]);
            for x in [-0.1, 0.07] {
                m.block(S::Plain, chrome, [x, 0.84, 0.05], [x + 0.03, 0.89, 0.08]);
            }
            let (w, h) = (m.dice.between(0.5, 0.75), m.dice.between(0.65, 0.8));
            let frame = if fitted(m) { chrome } else { wood };
            m.glass(w, 1.1, h, 0.025, frame);
            let from = m.out.patches.len();
            m.mid(S::Plain, [1.8, 1.7, 1.5], 0.34, [1.98, 0.07], [0.0, 0.08]);
            m.glow(from);
            m.light([0.0, 1.95, 0.35], SOFT_WHITE, 0.55);
            m.solid(0.8, [0.0, 0.88], [0.0, 0.48]);
        }
        _ => {}
    }
}

/// An oval lid facing +z, `radii` across and high about `center`, `thick` with beveled edges.
fn oval_lid(m: &mut Maker, s: S, c: Tint, center: [f32; 3], [rx, ry]: [f32; 2], thick: f32) {
    const SIDES: u8 = 16;
    let [cx, cy, cz] = center;
    let half = thick / 2.0;
    let ring = |(scale, z): (f32, f32)| -> Vec<Vec3> {
        (0..SIDES)
            .map(|k| {
                let a = f32::from(k) / f32::from(SIDES) * TAU;
                v(cx + rx * scale * a.cos(), cy - ry * scale * a.sin(), cz + z)
            })
            .collect()
    };
    let rings: Vec<_> = [
        (0.0, -half),
        (0.9, -half),
        (1.0, -half + 0.004),
        (1.0, half - 0.004),
        (0.9, half),
        (0.0, half),
    ]
    .into_iter()
    .map(ring)
    .collect();
    skin(s, c, &rings, &mut m.out.patches);
}

fn toilets(piece: Piece, m: &mut Maker) {
    let (wood, metal, pot) = (m.style.wood, m.style.metal, m.style.pot);
    let china = china();
    let chrome = chrome(m);
    match piece {
        Piece::Toilet => {
            let z = if fitted(m) { 0.18 } else { 0.1 };
            m.turned(
                S::Porcelain,
                china,
                [0.0, 0.0, z + 0.27],
                14,
                &[
                    [0.13, 0.0],
                    [0.11, 0.12],
                    [0.2, 0.36],
                    [0.21, 0.39],
                    [0.15, 0.39],
                ],
            );
            m.turned(
                S::Porcelain,
                shade(china, 0.84),
                [0.0, 0.0, z + 0.27],
                14,
                &[[0.15, 0.39], [0.1, 0.24], [0.0, 0.22]],
            );
            m.turned(
                S::Porcelain,
                tint(0x7fa3a8),
                [0.0, 0.255, z + 0.27],
                14,
                &[[0.105, 0.0], [0.0, 0.002]],
            );
            m.mid(
                S::Porcelain,
                shade(china, 0.94),
                0.2,
                [0.0, 0.36],
                [0.02, z + 0.12],
            );
            let (stuff, seat) = if fitted(m) {
                (S::Porcelain, shade(china, 0.94))
            } else {
                (S::Wood, wood)
            };
            m.turned(
                stuff,
                seat,
                [0.0, 0.39, z + 0.27],
                14,
                &[[0.215, 0.0], [0.215, 0.025], [0.13, 0.025], [0.13, 0.0]],
            );
            for (x0, x1) in [(-0.09, -0.06), (0.06, 0.09)] {
                m.block(
                    S::Plain,
                    chrome,
                    [x0, 0.405, z + 0.03],
                    [x1, 0.425, z + 0.06],
                );
            }
            oval_lid(
                m,
                stuff,
                seat,
                [0.0, 0.585, z + 0.02],
                [0.185, 0.165],
                0.022,
            );
            if fitted(m) {
                m.mid(S::Porcelain, china, 0.42, [0.4, 0.37], [0.0, 0.17]);
                m.mid(
                    S::Porcelain,
                    shade(china, 0.85),
                    0.425,
                    [0.762, 0.008],
                    [0.0, 0.175],
                );
                m.mid(
                    S::Porcelain,
                    shade(china, 1.04),
                    0.44,
                    [0.77, 0.03],
                    [0.0, 0.19],
                );
                m.mid(S::Plain, chrome, 0.055, [0.80, 0.012], [0.068, 0.055]);
                m.block(
                    S::Plain,
                    chrome,
                    [-0.19, 0.705, 0.17],
                    [-0.16, 0.735, 0.185],
                );
                m.block(
                    S::Plain,
                    chrome,
                    [-0.18, 0.714, 0.185],
                    [-0.125, 0.728, 0.198],
                );
            } else {
                // The tank high on the wall, its pipe and its chain.
                m.mid(S::Wood, wood, 0.48, [1.75, 0.3], [0.0, 0.18]);
                m.mid(S::Plain, chrome, 0.04, [0.38, 1.38], [0.03, 0.04]);
                m.block(S::Plain, chrome, [0.2, 1.05, 0.1], [0.208, 1.78, 0.108]);
                m.block(
                    S::Porcelain,
                    china,
                    [0.185, 0.98, 0.085],
                    [0.223, 1.06, 0.123],
                );
            }
            let side = if m.dice.chance(0.5) { 1.0 } else { -1.0 };
            paper_holder(m, side * 0.35, 0.72);
            // The wall over it is free.
            m.out.parts.extend([
                [
                    v(-0.25, 0.0, 0.0),
                    v(0.25, if fitted(m) { 0.81 } else { 2.06 }, z + 0.5),
                ],
                [
                    v(side * 0.35 - 0.08, 0.5, 0.0),
                    v(side * 0.35 + 0.08, 0.8, 0.15),
                ],
            ]);
            m.solid(0.42, [0.0, 0.45], [0.0, z + 0.48]);
            m.solid(0.42, [0.45, 0.8], [0.0, z + 0.05]);
        }
        Piece::SquatToilet => {
            // A china pan let into a step, a tread for each foot, and a tap and jug or a tank.
            let step = tint(m.dice.pick(&[0xd9d9d2, 0xa9bdb8, 0xb9a58c]));
            m.mid(S::Tiles, step, 0.9, [0.0, 0.16], [0.02, 1.0]);
            m.mid(S::Porcelain, china, 0.44, [0.16, 0.015], [0.2, 0.66]);
            m.mid(
                S::Porcelain,
                shade(china, 0.55),
                0.17,
                [0.175, 0.003],
                [0.3, 0.46],
            );
            m.turned(
                S::Plain,
                tint(0x1d1f20),
                [0.0, 0.178, 0.4],
                10,
                &[[0.06, 0.001], [0.0, 0.002]],
            );
            m.mid(S::Porcelain, china, 0.2, [0.16, 0.13], [0.2, 0.07]);
            for x in [-0.2, 0.11] {
                for k in 0..4 {
                    let z = 0.48 + 0.06 * k as f32;
                    m.block(
                        S::Porcelain,
                        shade(china, 0.9),
                        [x, 0.175, z],
                        [x + 0.09, 0.187, z + 0.035],
                    );
                }
            }
            if after(m, YearCe(1930.0)) && m.dice.chance(0.6) {
                m.mid(S::Porcelain, china, 0.42, [1.5, 0.3], [0.0, 0.16]);
                m.mid(S::Plain, chrome, 0.035, [0.2, 1.3], [0.02, 0.035]);
            }
            let jug = if after(m, YearCe(1960.0)) {
                tint(m.dice.pick(&[0xc94a3a, 0x3a77b5, 0x4d9a5a]))
            } else {
                metal
            };
            m.block(S::Plain, chrome, [0.33, 0.5, 0.0], [0.36, 0.53, 0.12]);
            m.pot([0.34, 0.16, 0.14], 0.075, 0.18, jug);
            // Paper, where people don't wash with water instead.
            let paper = matches!(m.style.part, WorldPart::China | WorldPart::JapanKorea);
            if paper && after(m, YearCe(1950.0)) {
                paper_holder(m, -0.34, 0.8);
            }
            m.solid(0.9, [0.0, 0.18], [0.02, 1.02]);
        }
        Piece::Latrine => {
            // Before china: a slab with a slot over a drain, and a jar of water.
            let slab = tint(0x9c9080);
            m.mid(S::Plaster, slab, 0.8, [0.0, 0.18], [0.02, 0.85]);
            m.mid(S::Plain, tint(0x17130f), 0.14, [0.18, 0.003], [0.22, 0.42]);
            for x in [-0.27, 0.15] {
                m.block(
                    S::Plaster,
                    shade(slab, 1.15),
                    [x, 0.18, 0.3],
                    [x + 0.12, 0.215, 0.58],
                );
            }
            m.pot([0.52, 0.0, 0.2], 0.13, 0.36, pot);
            m.solid(0.8, [0.0, 0.2], [0.02, 0.87]);
        }
        _ => {}
    }
}

/// How high (m) the rod or the frame over a bathtub is.
const ROD_M: f32 = 1.96;

/// A curtain drawn aside to the stretch `x` of its rod, in folds, from `y` up, about `z`.
fn drawn_aside(m: &mut Maker, c: Tint, x: [f32; 2], y: [f32; 2], z: f32) {
    let folds = ((x[1] - x[0]) / 0.045).round().max(3.0);
    let each = (x[1] - x[0]) / folds;
    for k in 0..folds as u32 {
        let (at, near) = (x[0] + each * k as f32, k % 2 == 0);
        let (z, c) = if near {
            (z, c)
        } else {
            (z - 0.035, shade(c, 0.78))
        };
        m.block(
            S::Cloth,
            c,
            [at, y[0], z - 0.02],
            [at + each, y[1], z + 0.02],
        );
    }
    m.out
        .solids
        .push([v(x[0], y[0], z - 0.055), v(x[1], y[1], z + 0.02)]);
}

/// What keeps a shower's water in a bathtub `w` wide with its front rim at `z` and `rim` high: a
/// curtain that hides what is behind it, drawn aside on a rod, or, once homes had them, doors of
/// frosted glass that slide or swing, standing open. Either way at least half of the front is
/// free.
fn screen(m: &mut Maker, w: f32, z: f32, rim: f32, doors: bool) {
    let metal = chrome(m);
    let end = w / 2.0;
    if !doors || m.dice.chance(0.5) {
        // The rod goes back to the wall at both ends.
        m.mid(S::Plain, metal, w, [ROD_M, 0.022], [z, 0.022]);
        for x in [-end, end - 0.022] {
            m.block(
                S::Plain,
                metal,
                [x, ROD_M, 0.0],
                [x + 0.022, ROD_M + 0.022, z],
            );
        }
        let c = if m.dice.chance(0.5) {
            tint(0xece8de)
        } else {
            m.cloth(1)
        };
        let wide = w * m.dice.between(0.2, 0.28);
        let x = if m.dice.chance(0.5) {
            [-end, wide - end]
        } else {
            [end - wide, end]
        };
        // It hangs outside of the tub, clear of the floor.
        drawn_aside(m, c, x, [0.18, ROD_M], z + 0.055);
        m.out
            .parts
            .push([v(x[0], 0.0, z - 0.05), v(x[1], 2.0, z + 0.08)]);
        return;
    }
    m.out
        .parts
        .push([v(-end, 0.0, z - 0.05), v(end, 2.0, z + 0.01)]);
    let glass = tint(0xd9e6e4);
    let sliding = m.dice.chance(0.5);
    let top = if sliding { ROD_M } else { ROD_M - 0.05 };
    let pane = |m: &mut Maker, lo: [f32; 3], hi: [f32; 3]| {
        m.block(S::Frosted, glass, lo, hi);
        m.out.solids.push([lo.into(), hi.into()]);
    };
    if sliding {
        // Two panes on a track, one slid behind the other.
        for y in [rim, ROD_M] {
            m.mid(S::Plain, metal, w, [y, 0.025], [z - 0.045, 0.05]);
        }
        for x in [-end, end - 0.02] {
            m.block(
                S::Plain,
                metal,
                [x, rim, z - 0.045],
                [x + 0.02, ROD_M, z + 0.005],
            );
        }
        let far = -end + w * 0.48;
        for (x, z) in [(-end + 0.02, z - 0.035), (-end + 0.05, z - 0.012)] {
            pane(
                m,
                [x, rim + 0.025, z],
                [far + x + end - 0.02, top, z + 0.007],
            );
            // Its handle, a bar across it.
            m.block(
                S::Plain,
                metal,
                [x + 0.1, 1.2, z + 0.007],
                [far - 0.12, 1.22, z + 0.02],
            );
        }
    } else {
        // One pane stands fast by the taps, and the door beside it is swung in over the tub.
        let door = (z - 0.12).min(0.56);
        let fast = (w - door - 0.1).min(w * 0.42);
        pane(
            m,
            [end - fast, rim, z - 0.03],
            [end - 0.004, top, z - 0.022],
        );
        let x = -end + 0.03;
        pane(
            m,
            [x, rim + 0.02, z - 0.03 - door],
            [x + 0.008, top, z - 0.04],
        );
        m.block(
            S::Plain,
            metal,
            [-end, rim, z - 0.04],
            [-end + 0.025, top, z - 0.015],
        );
        for y in [rim + 0.2, top - 0.25] {
            m.block(
                S::Plain,
                metal,
                [x - 0.01, y, z - 0.09],
                [x + 0.018, y + 0.06, z - 0.03],
            );
        }
        m.block(
            S::Plain,
            metal,
            [x + 0.008, 1.1, z - door],
            [x + 0.03, 1.3, z - door + 0.02],
        );
    }
}

/// A ring of `sides` points `r` from the line along x through `y` and `z`, at `x` along it.
fn hoop([x, y, z]: [f32; 3], r: f32, sides: u8) -> Vec<Vec3> {
    let way = |k| Vec2::from_angle(f32::from(k) / f32::from(sides) * TAU) * r;
    let point = |p: Vec2| v(x, y + p.y, z + p.x);
    (0..sides).map(way).map(point).collect()
}

/// A roll of paper on a holder on the wall, its middle at `x` and `y`, with a sheet hanging.
fn paper_holder(m: &mut Maker, x: f32, y: f32) {
    const HALF_M: f32 = 0.05;
    const CORE_M: f32 = 0.02;
    let metal = shade(chrome(m), 0.85);
    let paper = tint(0xf6f4ee);
    // Some of it is used.
    let r = m.dice.between(0.036, 0.056);
    let z = 0.078;
    for side in [-1.0, 1.0] {
        let at = x + side * (HALF_M + 0.008);
        let (lo, hi) = (at - 0.003, at + 0.003);
        m.block(
            S::Plain,
            metal,
            [lo, y - 0.012, 0.004],
            [hi, y + 0.012, z + 0.012],
        );
    }
    let plate = HALF_M + 0.018;
    m.block(
        S::Plain,
        metal,
        [x - plate, y - 0.022, 0.0],
        [x + plate, y + 0.022, 0.006],
    );
    let bar = [-HALF_M - 0.008, HALF_M + 0.008].map(|dx| hoop([x + dx, y, z], 0.008, 8));
    skin(S::Plain, metal, &bar, &mut m.out.patches);
    // Round, and flat at its ends as far as the core, each its own skin to keep the edge sharp.
    let rings = |of: [(f32, f32); 2]| of.map(|(dx, r)| hoop([x + dx, y, z], r, 16));
    for (s, c, of) in [
        (S::Towelling, paper, [(-HALF_M, r), (HALF_M, r)]),
        (
            S::Towelling,
            shade(paper, 0.88),
            [(-HALF_M, CORE_M), (-HALF_M, r)],
        ),
        (
            S::Towelling,
            shade(paper, 0.88),
            [(HALF_M, r), (HALF_M, CORE_M)],
        ),
        (
            S::Plain,
            tint(0xa58a68),
            [(-HALF_M, 0.0), (-HALF_M, CORE_M)],
        ),
        (S::Plain, tint(0xa58a68), [(HALF_M, CORE_M), (HALF_M, 0.0)]),
    ] {
        skin(s, c, &rings(of), &mut m.out.patches);
    }
    let long = m.dice.between(0.07, 0.15);
    m.block(
        S::Towelling,
        paper,
        [x - HALF_M, y - long, z + r - 0.003],
        [x + HALF_M, y, z + r],
    );
    m.block(
        S::Towelling,
        shade(paper, 0.78),
        [x - HALF_M, y - long * 0.5 - 0.0015, z + r],
        [x + HALF_M, y - long * 0.5 + 0.0015, z + r + 0.001],
    );
}

/// What a towel hangs over: a bar along x through `y` and `z`, `r` thick with the towel's fold.
#[derive(Copy, Clone)]
struct Bar {
    y: f32,
    z: f32,
    r: f32,
}

/// A towel of colour `c` hung over `bar` between `x`'s ends, `front` long before it and `back`
/// behind, `thick`, with a woven border of `trim` over its hem.
fn towel(m: &mut Maker, bar: Bar, x: [f32; 2], [front, back]: [f32; 2], thick: f32, c: Tint) {
    let Bar { y, z, r } = bar;
    let wave = [m.dice.roll() * TAU, m.dice.between(9.0, 15.0)];
    // Down from the bar it hangs in soft folds, fuller towards its hem.
    let sway = |x: f32, down: f32| 0.012 * down / front * (x * wave[1] + wave[0]).sin();
    // Its middle line, from the front's hem up over the bar and down behind, and the way out.
    let line: Vec<(Vec2, Vec2)> = [1.0, 0.97, 0.7, 0.35, 0.0]
        .map(|t| (Vec2::new(r, -t * front), Vec2::X))
        .into_iter()
        .chain((1..6).map(|k| {
            let way = Vec2::from_angle(k as f32 / 6.0 * PI);
            (way * r, way)
        }))
        .chain([0.0, 0.5, 0.97, 1.0].map(|t| (Vec2::new(-r, -t * back), Vec2::NEG_X)))
        .collect();
    let last = line.len() - 1;
    let ring = |x: f32| -> Vec<Vec3> {
        let point = |k: usize, side: f32| {
            let (at, out) = line[k];
            // The hems are thinner, so they look rounded.
            let half = side * thick / 2.0 * if k == 0 || k == last { 0.45 } else { 1.0 };
            let p = at + out * half;
            let sway = if at.x > 0.0 && at.y < 0.0 {
                sway(x, -at.y)
            } else {
                0.0
            };
            v(x, y + p.y, z + p.x + sway.max(-0.4 * r))
        };
        let outside = (0..=last).map(|k| point(k, 1.0));
        outside
            .chain((0..=last).rev().map(|k| point(k, -1.0)))
            .collect()
    };
    const STEPS: u8 = 8;
    let rings: Vec<_> = (0..=STEPS)
        .map(|k| ring(x[0] + (x[1] - x[0]) * f32::from(k) / f32::from(STEPS)))
        .collect();
    skin(S::Towelling, c, &rings, &mut m.out.patches);
    // Its two edges, closed across.
    for (ring, way) in [(&rings[0], -1.0), (&rings[usize::from(STEPS)], 1.0)] {
        let sides = ring.len();
        for k in 0..last {
            let mut at = [
                ring[k],
                ring[k + 1],
                ring[sides - 2 - k],
                ring[sides - 1 - k],
            ];
            if way > 0.0 {
                at.reverse();
            }
            m.out.patches.push(flat(S::Towelling, c, at, Vec2::ZERO));
        }
    }
    // The border: flat woven, without loops, in two stripes.
    let trim = shade(c, if c[1] > 0.4 { 0.72 } else { 1.7 });
    for (up, high) in [(0.06, 0.022), (0.092, 0.007)] {
        for k in 0..STEPS {
            let at = |k: u8| x[0] + (x[1] - x[0]) * f32::from(k) / f32::from(STEPS);
            let (a, b) = (at(k), at(k + 1));
            let face = |x: f32, up: f32| {
                let down = front - up;
                let fold = sway(x, down).max(-0.4 * r);
                v(x, y - down, z + r + thick / 2.0 + fold + 0.0025)
            };
            let at = [
                face(a, up),
                face(b, up),
                face(b, up + high),
                face(a, up + high),
            ];
            m.out
                .patches
                .push(flat(S::Cloth, trim, at, Vec2::new(a, up)));
        }
    }
}

/// The colour of a home's towels.
fn towel_colour(m: &mut Maker) -> Tint {
    // White, with little else before the dyes and the fashions after the war.
    if !after(m, YearCe(1950.0)) {
        return tint(m.dice.pick(&[0xf0ede4, 0xf0ede4, 0xe6dcc6, 0xc9d3d6]));
    }
    tint(m.dice.pick(&[
        0xf2f0ea, 0xe9e0cf, 0x8fa89a, 0x3d566e, 0xb5654a, 0x8d8f92, 0xd9a441, 0xb98a95, 0x5f8f96,
    ]))
}

fn linen(piece: Piece, m: &mut Maker) {
    let metal = chrome(m);
    let c = towel_colour(m);
    match piece {
        Piece::TowelRack => {
            // A bath towel folded over a bar, and a smaller one beside it if there is room.
            let w = m.dice.between(0.42, 0.72);
            let bar = Bar {
                y: 0.72,
                z: 0.075,
                r: 0.02,
            };
            let rod = [-w / 2.0, w / 2.0].map(|x| hoop([x, bar.y, bar.z], 0.009, 8));
            skin(S::Plain, metal, &rod, &mut m.out.patches);
            for x in [-w / 2.0, w / 2.0 - 0.014] {
                let (lo, hi) = (bar.y - 0.014, bar.y + 0.014);
                m.block(
                    S::Plain,
                    metal,
                    [x, lo, 0.0],
                    [x + 0.014, hi, bar.z + 0.012],
                );
                m.block(
                    S::Plain,
                    metal,
                    [x - 0.012, lo - 0.014, 0.0],
                    [x + 0.026, hi + 0.014, 0.008],
                );
            }
            let (from, to) = (-w / 2.0 + 0.03, w / 2.0 - 0.03);
            let two = w > 0.55;
            let end = if two {
                from + 0.33
            } else {
                to.min(from + 0.42)
            };
            let long = m.dice.between(0.5, 0.62);
            towel(m, bar, [from, end], [long, long - 0.06], 0.02, c);
            if two {
                let other = if m.dice.chance(0.6) {
                    c
                } else {
                    towel_colour(m)
                };
                let long = m.dice.between(0.3, 0.38);
                towel(m, bar, [end + 0.025, to], [long, long - 0.04], 0.014, other);
            }
            m.solid(w, [bar.y - long, bar.y + 0.03], [0.0, 0.12]);
        }
        Piece::TowelRing => {
            // A hand towel through a ring by the basin.
            let bar = Bar {
                y: 0.36,
                z: 0.05,
                r: 0.012,
            };
            m.block(S::Plain, metal, [-0.02, 0.47, 0.0], [0.02, 0.51, 0.012]);
            m.block(S::Plain, metal, [-0.007, 0.483, 0.0], [0.007, 0.497, 0.055]);
            let hoops: Vec<_> = (0..=16)
                .map(|k| {
                    let out = Vec2::from_angle(k as f32 / 16.0 * TAU).extend(0.0);
                    let middle = v(0.0, 0.42, 0.05) + out * 0.072;
                    (0..6_u8)
                        .map(|j| Vec2::from_angle(f32::from(j) / 6.0 * TAU) * 0.004)
                        .map(|p| middle + out * p.x + Vec3::Z * p.y)
                        .collect()
                })
                .collect();
            skin(S::Plain, metal, &hoops, &mut m.out.patches);
            towel(m, bar, [-0.07, 0.07], [0.34, 0.3], 0.014, c);
        }
        _ => {}
    }
}

/// A bathtub of enamelled cast iron `w` long: rounded and sloping where one leans back, nearly
/// square at the taps, with a rolled rim, on four claw feet that hold a ball each.
fn claw_foot_tub(m: &mut Maker, w: f32, full: bool) {
    const MIDDLE_Z: f32 = 0.36;
    const HALF_M: f32 = 0.32;
    /// Points round each corner.
    const ARC: u8 = 5;
    // Its outline at the height `y`, `inset` from the rim's, and `lean` further in at the back.
    let ring = |[y, inset, lean]: [f32; 3]| -> Vec<Vec3> {
        let half = HALF_M - inset;
        let taps = (0.17 - inset * 0.4).min(half);
        let (back, front) = (-w / 2.0 + inset + lean, w / 2.0 - inset);
        [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .into_iter()
            .enumerate()
            .flat_map(|(quarter, (x, z))| {
                let r = if x > 0.0 { taps } else { half };
                let middle = [if x > 0.0 { front - r } else { back + r }, z * (half - r)];
                // The back is one half round, so its two corners share a point.
                (u8::from(quarter == 2)..ARC).map(move |k| {
                    let part = f32::from(k) / f32::from(ARC - 1);
                    let way = Vec2::from_angle((quarter as f32 + part) * FRAC_PI_2) * r;
                    v(middle[0] + way.x, y, MIDDLE_Z + middle[1] + way.y)
                })
            })
            .collect()
    };
    let rings = |profile: &[[f32; 3]]| profile.iter().map(|p| ring(*p)).collect::<Vec<_>>();
    // Painted outside, as often as not.
    let paints = [china(), china(), tint(0x2a2c2e), tint(0x37483f), m.cloth(0)];
    let paint = paints[(m.dice.roll() * paints.len() as f32) as usize % paints.len()];
    let outside = [
        [0.125, HALF_M, 0.1],
        [0.13, 0.2, 0.1],
        [0.165, 0.115, 0.08],
        [0.26, 0.075, 0.055],
        [0.5, 0.045, 0.01],
        [0.522, 0.03, 0.0],
    ];
    let inside = [
        [0.522, 0.03, 0.0],
        [0.521, 0.012, 0.0],
        [0.532, 0.0, 0.0],
        [0.55, 0.003, 0.0],
        [0.56, 0.018, 0.0],
        [0.554, 0.04, 0.0],
        [0.52, 0.054, 0.005],
        [0.3, 0.085, 0.055],
        [0.21, 0.125, 0.09],
        [0.18, 0.2, 0.1],
        [0.175, HALF_M, 0.1],
    ];
    skin(S::Porcelain, paint, &rings(&outside), &mut m.out.patches);
    skin(S::Porcelain, china(), &rings(&inside), &mut m.out.patches);
    if full {
        let top = [[0.38, 0.074, 0.037], [0.38, HALF_M, 0.037]];
        skin(S::Plain, tint(0x7fa3a8), &rings(&top), &mut m.out.patches);
    }
    let metal = chrome(m);
    for (x, z) in [(-w / 2.0 + 0.42, 1.0), (w / 2.0 - 0.24, 1.0)]
        .into_iter()
        .flat_map(|(x, z)| [(x, z), (x, -z)])
    {
        let out = Vec2::new(0.35 * x.signum(), z).normalize();
        claw_foot(m, metal, v(x, 0.0, MIDDLE_Z + z * 0.15), out);
    }
}

/// A cast foot standing out from `at` towards `out`: a bowed leg, and claws round a ball.
fn claw_foot(m: &mut Maker, c: Tint, at: Vec3, out: Vec2) {
    const BALL_M: f32 = 0.026;
    let round = |middle: Vec3, r: f32, sides: u8| -> Vec<Vec3> {
        let way = |k| Vec2::from_angle(f32::from(k) / f32::from(sides) * TAU) * r;
        let point = |p: Vec2| middle + v(p.x, 0.0, p.y);
        (0..sides).map(way).map(point).collect()
    };
    let off = |way: Vec2, far: f32, y: f32| at + v(way.x * far, y, way.y * far);
    let leg = [
        [0.052, 0.07, 0.018],
        [0.075, 0.058, 0.017],
        [0.105, 0.06, 0.024],
        [0.14, 0.068, 0.032],
        [0.18, 0.072, 0.034],
        [0.215, 0.078, 0.0],
    ]
    .map(|[y, far, r]| round(off(out, far, y), r, 8));
    skin(S::Plain, c, &leg, &mut m.out.patches);
    let foot = off(out, 0.08, 0.0);
    let ball = [0.0, 0.7, 1.0, 0.7, 0.0].map(|r| r * BALL_M);
    let ball: Vec<_> = (ball.into_iter().zip([0.0, 0.3, 1.0, 1.7, 2.0]))
        .map(|(r, y)| [r, y * BALL_M])
        .collect();
    m.turned(S::Plain, c, foot.into(), 8, &ball);
    for turn in [-0.9_f32, 0.0, 0.9] {
        let way = Vec2::from_angle(turn).rotate(out);
        // From the ankle down over the ball to the claw's point.
        let claw = [
            [0.004, 0.031, 0.0],
            [0.016, 0.031, 0.006],
            [0.034, 0.028, 0.009],
            [0.05, 0.014, 0.011],
            [0.062, 0.0, 0.0],
        ]
        .map(|[y, far, r]| round(foot + v(way.x * far, y, way.y * far), r, 5));
        skin(S::Plain, shade(c, 0.9), &claw, &mut m.out.patches);
    }
}

fn baths(piece: Piece, m: &mut Maker) {
    let metal = m.style.metal;
    let china = china();
    let water = tint(0x7fa3a8);
    let chrome = chrome(m);
    match piece {
        Piece::Bathtub => {
            let w = m.dice.between(1.38, 1.68);
            // Some homes keep an old one.
            let claws = !fitted(m) || m.dice.chance(0.12);
            let full = m.dice.chance(0.4);
            if claws {
                claw_foot_tub(m, w, full);
            } else {
                let (tiles, c) = m.style.tiling.wall;
                m.mid(tiles, c, w, [0.0, 0.52], [0.68, 0.04]);
                m.mid(S::Porcelain, china, w, [0.0, 0.1], [0.04, 0.64]);
                for (lo, hi) in [
                    ([-w / 2.0, 0.04], [w / 2.0, 0.1]),
                    ([-w / 2.0, 0.62], [w / 2.0, 0.68]),
                    ([-w / 2.0, 0.04], [-w / 2.0 + 0.07, 0.68]),
                    ([w / 2.0 - 0.07, 0.04], [w / 2.0, 0.68]),
                ] {
                    m.block(
                        S::Porcelain,
                        china,
                        [lo[0], 0.0, lo[1]],
                        [hi[0], 0.56, hi[1]],
                    );
                }
                if full {
                    m.mid(S::Plain, water, w - 0.14, [0.36, 0.004], [0.1, 0.52]);
                }
            }
            m.block(
                S::Plain,
                chrome,
                [w / 2.0 - 0.06, 0.56, 0.34],
                [w / 2.0 - 0.03, 0.74, 0.38],
            );
            m.block(
                S::Plain,
                chrome,
                [w / 2.0 - 0.2, 0.71, 0.345],
                [w / 2.0 - 0.03, 0.74, 0.375],
            );
            m.solid(w, [0.0, 0.58], [0.02, 0.7]);
            // Its shower: a pipe up the wall over the taps, and what keeps the water in.
            let x = w / 2.0 - 0.2;
            m.block(
                S::Plain,
                chrome,
                [x - 0.01, 0.74, 0.012],
                [x + 0.01, 1.9, 0.03],
            );
            m.block(
                S::Plain,
                chrome,
                [x - 0.01, 1.88, 0.012],
                [x + 0.01, 1.9, 0.26],
            );
            let rose = [[0.07, 0.0], [0.02, 0.05]];
            m.turned(S::Plain, chrome, [x, 1.83, 0.26], 10, &rose);
            screen(m, w, 0.65, 0.56, !claws);
            // Beside the curtain and the pipe there may be a window over the tub.
            m.out.parts.extend([
                [v(-w / 2.0, 0.0, 0.0), v(w / 2.0, 0.6, 0.73)],
                [v(x - 0.08, 0.0, 0.0), v(x + 0.08, 1.92, 0.34)],
            ]);
        }
        Piece::SoakingTub => {
            // Japan's deep tub, with its stool and pail for washing first.
            let modern = after(m, YearCe(1965.0));
            let (s, c) = if modern {
                (S::Porcelain, tint(0xa9c4cc))
            } else {
                (S::Boards, tint(0xb98d5a))
            };
            for (lo, hi) in [
                ([-0.55, 0.0], [0.55, 0.06]),
                ([-0.55, 0.74], [0.55, 0.8]),
                ([-0.55, 0.0], [-0.49, 0.8]),
                ([0.49, 0.0], [0.55, 0.8]),
            ] {
                m.block(s, c, [lo[0], 0.0, lo[1]], [hi[0], 0.68, hi[1]]);
            }
            m.mid(S::Plain, water, 0.98, [0.56, 0.004], [0.06, 0.68]);
            m.block(S::Wood, tint(0xc09a66), [0.7, 0.0, 0.3], [1.0, 0.22, 0.52]);
            m.turned(
                S::Boards,
                tint(0xc09a66),
                [0.86, 0.0, 0.75],
                10,
                &[[0.11, 0.0], [0.13, 0.2], [0.11, 0.2], [0.0, 0.05]],
            );
            m.solid(1.1, [0.0, 0.7], [0.0, 0.8]);
            if modern {
                screen(m, 1.1, 0.77, 0.68, true);
                m.out.parts.push([v(-1.0, 0.0, 0.0), v(1.0, 0.7, 0.88)]);
            }
        }
        Piece::Shower => {
            m.mid(S::Porcelain, china, 0.86, [0.0, 0.1], [0.0, 0.86]);
            let (tiles, c) = m.style.tiling.wall;
            m.mid(tiles, c, 0.86, [0.1, 1.95], [0.0, 0.012]);
            for x in [-0.43, 0.41] {
                m.block(S::Plain, chrome, [x, 0.1, 0.84], [x + 0.02, 2.0, 0.86]);
                m.block(S::Plain, chrome, [x, 1.98, 0.0], [x + 0.02, 2.0, 0.86]);
            }
            let curtain = m.cloth(1);
            m.block(S::Plain, chrome, [-0.43, 1.98, 0.84], [0.43, 2.0, 0.86]);
            drawn_aside(m, curtain, [-0.41, -0.1], [0.14, 1.97], 0.835);
            m.block(S::Plain, chrome, [-0.01, 0.95, 0.012], [0.01, 1.95, 0.03]);
            m.block(S::Plain, chrome, [-0.01, 1.93, 0.012], [0.01, 1.95, 0.24]);
            m.turned(
                S::Plain,
                chrome,
                [0.0, 1.88, 0.24],
                10,
                &[[0.08, 0.0], [0.02, 0.05]],
            );
            m.solid(0.86, [0.0, 0.12], [0.0, 0.86]);
        }
        Piece::BucketAndTap => {
            m.block(S::Plain, chrome, [-0.015, 0.0, 0.0], [0.015, 0.72, 0.03]);
            m.block(S::Plain, chrome, [-0.015, 0.69, 0.0], [0.015, 0.72, 0.14]);
            let c = if after(m, YearCe(1970.0)) {
                tint(m.dice.pick(&[0xc23f3a, 0x2f6fae, 0x3f8f5c, 0xd9a63a]))
            } else {
                metal
            };
            m.turned(
                S::Plain,
                c,
                [0.0, 0.0, 0.24],
                12,
                &[[0.13, 0.0], [0.17, 0.32], [0.155, 0.32], [0.12, 0.02]],
            );
            m.turned(
                S::Plain,
                water,
                [0.0, 0.24, 0.24],
                12,
                &[[0.155, 0.0], [0.0, 0.001]],
            );
            m.pot([0.3, 0.0, 0.2], 0.07, 0.13, c);
        }
        _ => {}
    }
}

/// What a home's bathroom has, if people of its place and year had one.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Plumbing {
    /// None indoors: a pot under the bed, or a latrine in the yard.
    None,
    /// A latrine and a place to pour water, off a court or a back room.
    Latrine,
    /// A squat toilet and a tap.
    Squat,
    /// A basin with its glass, a toilet with a seat, and a tub or a shower.
    Seat,
}

/// The plumbing of homes like this one. Flushing toilets and piped baths came into most town
/// homes of North America, Britain's dominions and northern Europe between the world wars, into
/// southern and eastern Europe after them, and elsewhere from the 1950s, there often as squat
/// toilets, which have been giving way to seats since the 1980s. Long before, the houses of the
/// Indus cities had bathing floors and latrines with drains, and those of the lands of Islam, of
/// China and of Japan latrines to squat over.
pub fn plumbing(style: &Style, seed: u32) -> Plumbing {
    use crate::style::Tradition as T;
    use WorldPart as P;
    let year = style.year;
    match style.tradition {
        T::MidCentury | T::Contemporary => new_plumbing(style, seed),
        T::Medina | T::China | T::Japan if year >= YearCe(1950.0) => Plumbing::Squat,
        T::Medina => Plumbing::Latrine,
        T::China | T::Japan if year >= YearCe(600.0) => Plumbing::Latrine,
        T::SouthAsia | T::Stilts | T::Africa | T::Adobe | T::Izba | T::Pacific
            if year >= YearCe(1970.0) =>
        {
            Plumbing::Squat
        }
        // The Indus cities, drawn as mud brick by its people's own kit.
        T::MudBrick if matches!(style.part, P::NorthIndia | P::SouthIndia | P::Bengal) => {
            Plumbing::Latrine
        }
        T::Classical => Plumbing::Latrine,
        _ => Plumbing::None,
    }
}

/// [`plumbing`] in a home of the last hundred years or so.
fn new_plumbing(style: &Style, seed: u32) -> Plumbing {
    use WorldPart as P;
    /// For where no latrine is left by the time homes are built so.
    const NEVER: f64 = f64::NEG_INFINITY;
    let year = style.year;
    // Until when they had latrines, and the share of homes with a seat from each year on: the
    // others have a squat toilet.
    let (latrines_until, seats): (f64, &[(f64, f32)]) = match style.part {
        P::NorthernEurope | P::NorthAmerica | P::Australia => {
            return if year >= YearCe(1918.0) {
                Plumbing::Seat
            } else {
                Plumbing::None
            };
        }
        // Squat toilets were common in France and round the Mediterranean till the 1970s.
        P::Mediterranean => (NEVER, &[(1918.0, 0.6), (1985.0, 1.0)]),
        P::China => (NEVER, &[(2000.0, 0.7)]),
        P::NorthIndia | P::Bengal | P::SouthIndia | P::Himalaya => (NEVER, &[(2000.0, 0.45)]),
        P::MiddleEast | P::Steppe => (NEVER, &[(1950.0, 0.2), (1985.0, 0.55)]),
        P::SoutheastAsia | P::IslandSoutheastAsia => (NEVER, &[(1950.0, 0.15), (1985.0, 0.6)]),
        P::JapanKorea => (1960.0, &[(1960.0, 0.25), (1985.0, 1.0)]),
        P::WestAfrica | P::SouthernAfrica => (1950.0, &[(1950.0, 0.6)]),
        P::EasternEurope => (1945.0, &[(1945.0, 1.0)]),
        _ => (1935.0, &[(1935.0, 1.0)]),
    };
    if year < YearCe(latrines_until) {
        return Plumbing::Latrine;
    }
    let share = seats.iter().rev().find(|(from, _)| year >= YearCe(*from));
    let drawn = Dice::new(seed ^ 0x6c8e_9cf5).roll();
    if drawn < share.map_or(0.0, |s| s.1) {
        Plumbing::Seat
    } else {
        Plumbing::Squat
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::{Place, Warmth, style};

    /// The tub `seed` makes in a North American home of `year`, and what is tiled there.
    fn tub(year: f64, seed: u32) -> (Model, S) {
        let place = Place {
            kit: "metro",
            form: "porch_house",
            part: WorldPart::NorthAmerica,
            lat_lon: [40.7, -74.0],
            year: YearCe(year),
            warmth: Warmth::Mild,
            flue: None,
        };
        let style = style(&place, seed);
        (make(Piece::Bathtub, &style, seed), style.tiling.wall.0)
    }

    /// A pillow leans on a sofa's back with its foot on the seat, beside whoever sits there.
    #[test]
    fn throw_pillows_leave_room_to_sit() {
        let place = Place {
            kit: "metro",
            form: "porch_house",
            part: WorldPart::NorthAmerica,
            lat_lon: [40.7, -74.0],
            year: YearCe(1991.0),
            warmth: Warmth::Mild,
            flue: None,
        };
        let mut found = 0;
        for seed in 0..60 {
            let style = style(&place, seed);
            let sofa = make(Piece::Sofa, &style, seed);
            // It has more patches than everything else, and comes last.
            let Some(from) = sofa.patches.len().checked_sub(128) else {
                continue;
            };
            found += 1;
            let points = || sofa.patches[from..].iter().flat_map(|p| p.at);
            assert!(
                sofa.patches[from..]
                    .iter()
                    .all(|p| p.colour == style.cloth[1])
            );
            let low = points().map(|p| p.y).fold(f32::MAX, f32::min);
            assert!((low - SOFA_M).abs() < 0.03, "{seed}: {low}");
            let back = points().map(|p| p.z).fold(f32::MAX, f32::min);
            assert!((back - 0.36).abs() < 0.03, "{seed}: {back}");
            for perch in &sofa.perches {
                assert!(points().all(|p| (p.x - perch.at.x).abs() > 0.18), "{seed}");
            }
        }
        assert!((25..50).contains(&found), "{found}");
    }

    /// Every tub before 1955, and a few kept since, stands on claw feet clear of the floor, with
    /// a rounded back; the others are boxed in with tiles.
    #[test]
    fn old_bathtubs_stand_on_claw_feet() {
        let mut kept = 0;
        for (year, seed) in [1929.0, 2026.0]
            .into_iter()
            .flat_map(|y| (0..60).map(move |s| (y, s)))
        {
            let (model, tiles) = tub(year, seed);
            if model.patches.iter().any(|p| p.surface == tiles) {
                assert!(year > 1955.0, "{year} {seed}");
                continue;
            }
            kept += u32::from(year > 1955.0);
            let enamel = || model.patches.iter().filter(|p| p.surface == S::Porcelain);
            let iron = || model.patches.iter().filter(|p| p.surface == S::Plain);
            let low = iron()
                .flat_map(|p| p.at)
                .map(|p| p.y)
                .fold(f32::MAX, f32::min);
            assert!(low.abs() < 1e-3, "{year} {seed}: {low}");
            let end = -model.solids[0][1].x;
            let body = || {
                enamel()
                    .flat_map(|p| p.at)
                    .filter(|p| (0.13..0.57).contains(&p.y))
            };
            assert!(body().all(|p| p.x > end - 1e-3 && p.z > 0.0 && p.z < 0.74));
            // Its back is round: nothing is in the corners there.
            assert!(!body().any(|p| p.x < end + 0.05 && (p.z - 0.36).abs() > 0.25));
            // Its feet end against its sides, not inside.
            let metal = tint(if year > 1955.0 { 0xc4c8cc } else { 0xa98443 });
            let feet = |p: &&Patch| p.colour == metal && p.at.iter().all(|q| q.y < 0.3);
            let mut tops = iron().filter(feet).flat_map(|p| p.at).filter(|p| p.y > 0.2);
            assert!(tops.all(|p| (p.z - 0.36).abs() > 0.2), "{year} {seed}");
            for p in &model.patches {
                let wound = (p.at[2] - p.at[0]).cross(p.at[3] - p.at[1]);
                assert!(p.normal.iter().all(|n| n.dot(wound) > 0.0), "{p:?}");
            }
        }
        assert!((3..20).contains(&kept), "{kept}");
    }

    /// Towels hang clear of the wall over their bar, their loops and their borders facing out,
    /// and a roll of paper is at every seat.
    #[test]
    fn towels_hang_on_their_racks_and_paper_by_the_seat() {
        let place = Place {
            kit: "metro",
            form: "porch_house",
            part: WorldPart::NorthAmerica,
            lat_lon: [40.7, -74.0],
            year: YearCe(1991.0),
            warmth: Warmth::Mild,
            flue: None,
        };
        for seed in 0..60 {
            let style = style(&place, seed);
            for piece in [Piece::TowelRack, Piece::TowelRing, Piece::Toilet] {
                let model = make(piece, &style, seed);
                let [lo, hi] = model.bounds();
                assert!(lo.z > -1e-4 && lo.y > -1e-3, "{piece:?} {seed}: {lo}");
                for p in &model.patches {
                    let wound = (p.at[2] - p.at[0]).cross(p.at[3] - p.at[1]);
                    assert!(
                        p.normal.iter().all(|n| n.dot(wound) > 0.0),
                        "{piece:?} {p:?}"
                    );
                }
                let of = |s: S| model.patches.iter().filter(move |p| p.surface == s);
                if piece == Piece::Toilet {
                    assert!(of(S::Porcelain).count() > 50, "{seed}");
                    let paper: Vec<_> = of(S::Towelling)
                        .filter(|p| p.colour == tint(0xf6f4ee))
                        .collect();
                    assert!(!paper.is_empty(), "{seed}");
                    assert!(
                        paper
                            .iter()
                            .flat_map(|p| p.at)
                            .all(|p| p.x.abs() > 0.26 && p.y > 0.5)
                    );
                } else {
                    assert!(hi.z < 0.16, "{piece:?} {seed}: {hi}");
                    assert!(of(S::Towelling).count() > 100 && of(S::Cloth).count() > 7);
                }
            }
        }
    }

    /// A bathtub has a curtain on a rod overhead or doors of frosted glass, those only once homes
    /// had them, and the fly gets in over its rim beside them.
    #[test]
    fn a_bathtub_has_a_curtain_drawn_aside_or_frosted_doors() {
        let (mut curtains, mut doors) = (0, 0);
        for (year, seed) in [1929.0, 1974.0, 2026.0]
            .into_iter()
            .flat_map(|y| (0..60).map(move |s| (y, s)))
        {
            let (model, _) = tub(year, seed);
            assert!(model.patches.iter().any(|p| p.surface == S::Porcelain));
            let high = |s: S| {
                let of = model.patches.iter().filter(|p| p.surface == s);
                of.flat_map(|p| p.at).any(|p| p.y > 1.8)
            };
            assert_ne!(high(S::Cloth), high(S::Frosted), "{year} {seed}");
            if high(S::Cloth) {
                curtains += 1;
            } else {
                assert!(year > 1950.0);
                doors += 1;
            }
            let half = model.bounds()[1].x;
            let free = |x: f32| {
                let p = v(x, 1.2, 0.65);
                !model
                    .solids
                    .iter()
                    .any(|[lo, hi]| p.cmpgt(*lo - 0.1).all() && p.cmplt(*hi + 0.1).all())
            };
            let open = (-20..=20).filter(|k| free(half * *k as f32 / 20.0)).count();
            assert!(open >= 14, "{year} {seed}: {open}");
        }
        assert!(curtains > 60 && doors > 30, "{curtains} {doors}");
    }
}
