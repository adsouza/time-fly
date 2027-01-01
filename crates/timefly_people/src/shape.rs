//! Shapes that people are put together from.
use std::f32::consts::{PI, TAU};

use bevy_math::prelude::*;

use super::look::Build;
use super::paint::{Layers, Rgb, Surface, mix};
use timefly_core::culture::hominins::Hominin;
use timefly_geom::Builder;

/// A ball or an egg with `rings` from top to bottom.
pub fn ball(b: &mut Builder, centre: Vec3, radii: Vec3, [rings, sides]: [usize; 2]) {
    b.sheet(rings, sides, |u, v| {
        let (s, c) = (TAU * u).sin_cos();
        let (out, up) = (PI * v).sin_cos();
        centre + radii * Vec3::new(out * c, up, out * s)
    });
}

/// A round thing about an upright axis through `foot`: rings of `[radius, height]` from the top
/// down, `long` times as deep as they are broad.
pub fn lathe(b: &mut Builder, foot: Vec3, rings: &[[f32; 2]], long: f32, sides: usize) {
    b.sheet(rings.len() - 1, sides, |u, v| {
        let [r, y] = rings[(v * (rings.len() - 1) as f32).round() as usize];
        let (s, c) = (TAU * u).sin_cos();
        foot + Vec3::new(r * c * long, y, r * s)
    });
}

/// A bent round rod through `points` with their radii.
pub fn cord(b: &mut Builder, points: &[(Vec3, f32)], sides: usize) {
    let last = points.len() - 1;
    let way = |i: usize| (points[(i + 1).min(last)].0 - points[i.saturating_sub(1)].0).normalize();
    // Each ring's side is the last one's, carried along the bend.
    let mut side = way(0).any_orthonormal_vector();
    let rings: Vec<Vec<Vec3>> = (0..=last)
        .map(|i| {
            let on = way(i);
            side = side.reject_from_normalized(on).normalize_or(side);
            let up = on.cross(side);
            let (at, r) = points[i];
            (0..sides)
                .map(|k| {
                    let (s, c) = (TAU * k as f32 / sides as f32).sin_cos();
                    at + r * (c * side + s * up)
                })
                .collect()
        })
        .collect();
    for pair in rings.windows(2) {
        for k in 0..sides {
            let n = (k + 1) % sides;
            let quad = [pair[0][k], pair[0][n], pair[1][n], pair[1][k]];
            b.add(&quad, &[[0, 1, 2], [0, 2, 3]]);
        }
    }
    for k in 0..sides {
        let n = (k + 1) % sides;
        b.add(&[points[0].0, rings[0][n], rings[0][k]], &[[0, 1, 2]]);
        b.add(
            &[points[last].0, rings[last][k], rings[last][n]],
            &[[0, 1, 2]],
        );
    }
}

/// A limb of someone: two bones that meet at a joint which bends toward `bend`.
#[derive(Clone, Copy, Debug)]
pub struct Limb {
    pub from: Vec3,
    pub to: Vec3,
    /// How far, and which way, the joint is off the straight line (m).
    pub bend: Vec3,
    /// How thick (m) it is at its root, its joint and its end.
    pub thick: [f32; 3],
}

impl Limb {
    /// Where it is a `share` of its way along, rounded at the joint.
    pub fn at(&self, share: f32) -> Vec3 {
        let joint = self.from.midpoint(self.to) + self.bend;
        let straight = |t: f32| {
            if t < 0.5 {
                self.from.lerp(joint, 2.0 * t)
            } else {
                joint.lerp(self.to, 2.0 * t - 1.0)
            }
        };
        let reach = 0.09_f32.min(share).min(1.0 - share).max(0.0);
        (straight(share - reach) + 2.0 * straight(share) + straight(share + reach)) / 4.0
    }

    fn thick_at(&self, share: f32) -> f32 {
        let [a, b, c] = self.thick;
        if share < 0.5 {
            a + (b - a) * 2.0 * share
        } else {
            b + (c - b) * (2.0 * share - 1.0)
        }
    }

    /// Its stretch between two shares of it, `more` thicker (m).
    pub fn draw(&self, b: &mut Builder, [from, to]: [f32; 2], more: f32) {
        let steps = ((to - from) * 8.0).ceil().max(1.0);
        let mut points: Vec<(Vec3, f32)> = Vec::new();
        // A round shoulder or hip rather than a sawn-off end, in one piece with the limb.
        if from == 0.0 {
            let (end, thick) = (self.at(0.0), self.thick_at(0.0) + more);
            let back = (end - self.at(0.05)).normalize_or(Vec3::Y);
            points.extend([85.0_f32, 55.0, 25.0].map(|turn| {
                let (sin, cos) = turn.to_radians().sin_cos();
                (end + back * thick * sin, thick * cos)
            }));
        }
        points.extend((0..=steps as usize).map(|k| {
            let share = from + (to - from) * k as f32 / steps;
            (self.at(share), self.thick_at(share) + more)
        }));
        cord(b, &points, 9);
    }
}

/// What an arm wears: a sleeve of a cloth that covers a share of it, or none at 0.
#[derive(Clone, Copy, Debug)]
pub struct Sleeve {
    pub cloth: (Surface, Rgb),
    pub share: f32,
    /// The fur round its end.
    pub fur: Option<Rgb>,
    /// How much (m) stouter than cloth it makes an arm.
    pub bulk: f32,
    /// The pelt that hangs over its top.
    pub pelt: Option<Rgb>,
}

/// An arm in its `sleeve`, with its hand.
pub fn arm(l: &mut Layers, limb: &Limb, sleeve: Sleeve, skin: Rgb) {
    arm_between(l, limb, sleeve, skin, [0.0, 1.0]);
    hand(l, limb.to, limb.to - limb.at(0.8), skin);
}

/// An arm between two shares of it.
pub fn arm_between(l: &mut Layers, limb: &Limb, sleeve: Sleeve, skin: Rgb, [from, to]: [f32; 2]) {
    let stretch = |b: &mut Builder, [a, z]: [f32; 2], more: f32| {
        let (a, z) = (a.max(from), z.min(to));
        if z - a > 1e-3 {
            limb.draw(b, [a, z], more);
        }
    };
    if let Some(pelt) = sleeve.pelt {
        let over = l.on(super::figure::FUR, pelt);
        stretch(over, [0.0, 0.31], sleeve.bulk + 0.021);
    }
    if sleeve.share <= 0.0 {
        stretch(l.on(Surface::Skin, skin), [0.0, 1.0], -0.006);
        return;
    }
    let share = sleeve.share.clamp(0.05, 0.93);
    let (surface, cloth) = sleeve.cloth;
    stretch(l.on(surface, cloth), [0.0, share], sleeve.bulk);
    if let Some(fur) = sleeve.fur {
        let cuff = l.on(super::figure::FUR, fur);
        stretch(cuff, [share - 0.09, share], sleeve.bulk + 0.014);
    } else if surface != super::figure::FUR {
        // The cuff, a little wider and darker, as a plastic figure's is moulded.
        let cuff = l.of(mix(cloth, [0, 0, 0], 0.18));
        stretch(cuff, [share - 0.05, share], sleeve.bulk + 0.006);
    }
    let bare = l.on(Surface::Skin, skin);
    stretch(bare, [share - 0.02, 1.0], -0.006);
}

/// A plump cartoon hand at `at`, its fingers curled round what it holds, its wrist behind it.
pub fn hand(l: &mut Layers, at: Vec3, way: Vec3, skin: Rgb) {
    let way = way.normalize_or(Vec3::X);
    let bare = l.on(Surface::Skin, skin);
    ball(bare, at, Vec3::new(0.05, 0.044, 0.044), [5, 9]);
    let thumb = at + way * 0.012 + Vec3::Y * 0.036;
    ball(bare, thumb, Vec3::new(0.018, 0.024, 0.018), [4, 6]);
}

/// A body as broad as a toy's, from `hips` up to the foot of the neck.
#[derive(Clone, Copy, Debug)]
pub struct Torso {
    pub hips: Vec3,
    pub neck: Vec3,
    /// Half its depth and breadth at the hips, the waist, the chest and the shoulders.
    pub half: [[f32; 2]; 4],
    /// How far the chest stands out before it (m).
    pub bust: f32,
    /// How far the belly does (m), if a baby is in it.
    pub belly: f32,
    /// How large it is, of a grown-up's.
    pub size: f32,
}

/// How many corners it has round it.
const SIDES: usize = 14;
/// How far up it the middle of what is printed on a shirt is, and how far (m) off the cloth.
const PRINT_AT: f32 = 0.68;
const PRINT_M: f32 = 0.0025;

/// Where a picture is printed: on the chest or on the back, and over how much (m) that is worn on
/// top of the shirt.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Print {
    pub back: bool,
    pub over: f32,
}
/// How far up it (0 to 1) each of [`Torso::half`] is.
const AT: [f32; 4] = [0.0, 0.34, 0.66, 0.86];

fn scale_torso_for_hominin(kind: Hominin, half: &mut [[f32; 2]; 4]) {
    match kind {
        Hominin::Sapiens => {}
        Hominin::Neanderthal => {
            for h in half.iter_mut() {
                h[0] *= 1.22;
                h[1] *= 1.16;
            }
        }
        Hominin::Denisovan => {
            for h in half.iter_mut() {
                h[0] *= 1.14;
                h[1] *= 1.18;
            }
        }
        Hominin::Erectus => {
            for h in half.iter_mut() {
                h[0] *= 1.06;
                h[1] *= 1.05;
            }
        }
        Hominin::Floresiensis => {
            for h in half.iter_mut() {
                h[0] *= 1.08;
                h[1] *= 1.08;
            }
        }
        Hominin::Australopithecus => {
            // Narrower shoulders over wider lower ribcage/hips.
            let scales = [(1.08, 1.16), (1.16, 1.18), (1.02, 1.0), (0.90, 0.88)];
            for (h, (d, b)) in half.iter_mut().zip(scales) {
                h[0] *= d;
                h[1] *= b;
            }
        }
    }
}

impl Torso {
    /// Someone of this build, `size` times as large as a grown-up.
    pub fn new(hips: Vec3, neck: Vec3, size: f32, build: Build) -> Self {
        Self::of(hips, neck, size, build, Hominin::Sapiens)
    }

    /// Someone of this build and hominin lineage, `size` times as large as a grown-up.
    pub fn of(hips: Vec3, neck: Vec3, size: f32, build: Build, kind: Hominin) -> Self {
        let (mut half, bust) = match build {
            // Broadest at the shoulders.
            Build::Man => (
                [[0.12, 0.15], [0.124, 0.153], [0.138, 0.195], [0.102, 0.184]],
                0.0,
            ),
            // A narrow waist over broad hips.
            Build::Woman => (
                [[0.132, 0.18], [0.1, 0.12], [0.114, 0.148], [0.086, 0.14]],
                0.042,
            ),
            Build::Child => (
                [
                    [0.125, 0.16],
                    [0.128, 0.162],
                    [0.122, 0.168],
                    [0.095, 0.158],
                ],
                0.0,
            ),
        };
        scale_torso_for_hominin(kind, &mut half);
        Torso {
            hips,
            neck,
            half: half.map(|h| h.map(|m| m * size)),
            bust: bust * size,
            belly: 0.0,
            size,
        }
    }

    /// Half its depth and breadth a `share` of the way up.
    fn half_at(&self, share: f32) -> [f32; 2] {
        let last = AT.len() - 1;
        if share >= AT[last] {
            let round = 1.0 - ((share - AT[last]) / (1.0 - AT[last])).powi(2) * 0.72;
            return self.half[last].map(|k| k * round);
        }
        let k = (1..last).rev().find(|k| share >= AT[*k]).unwrap_or(0);
        let t = (share - AT[k]) / (AT[k + 1] - AT[k]);
        let t = t * t * (3.0 - 2.0 * t);
        [0, 1].map(|i| self.half[k][i] + (self.half[k + 1][i] - self.half[k][i]) * t)
    }

    /// How far the chest stands out a `share` of the way up, `ahead` (0 to 1) of the side.
    fn bust_at(&self, share: f32, ahead: f32) -> f32 {
        let up = (share - 0.63) / if share < 0.63 { 0.12 } else { 0.17 };
        self.bust * (-up * up).exp() * ahead.max(0.0).powf(0.8)
    }

    /// The same with a baby in it.
    pub fn expecting(self) -> Self {
        Torso {
            belly: 0.16 * self.size,
            ..self
        }
    }

    /// How far the belly stands out there: as round as a ball, highest at the navel.
    fn belly_at(&self, share: f32, ahead: f32) -> f32 {
        let up = (share - 0.31) / if share < 0.31 { 0.18 } else { 0.2 };
        self.belly * (-up * up).exp() * ahead.max(0.0).powf(1.2)
    }

    /// A point of the ring around it a `share` of the way up, `u` of the way round from the front
    /// to the right, `more` stouter (m) and `open` of the way out from the middle.
    fn ring(&self, share: f32, u: f32, more: f32, open: f32) -> Vec3 {
        let [deep, broad] = self.half_at(share).map(|h| (h + more) * open);
        let (s, c) = (TAU * u).sin_cos();
        // Between an oval and a box.
        let square = |v: f32| v.signum() * v.abs().powf(0.72);
        self.hips.lerp(self.neck, share)
            + Vec3::new(
                deep * square(c) + open * (self.bust_at(share, c) + self.belly_at(share, c)),
                0.0,
                broad * square(s),
            )
    }

    /// A point about it a `share` of the way up, `turn` of the way round from the front to the
    /// right: `more` (m) off it before and behind, and so `broad` (m) to either side.
    pub(super) fn about(&self, share: f32, turn: f32, more: f32, broad: f32) -> Vec3 {
        let [_, own] = self.half_at(share.min(1.0));
        let (s, _) = (TAU * turn).sin_cos();
        let wide = Vec3::Z * (broad - own - more) * s.signum() * s.abs().powf(0.72);
        let over = (self.neck - self.hips) * (share - share.min(1.0));
        self.ring(share.min(1.0), turn, more, 1.0) + wide + over
    }

    /// A point on it a `share` of the way up, `u` of the way round from the front to the right.
    pub fn on(&self, share: f32, u: f32) -> Vec3 {
        self.ring(share, u, 0.0, 1.0)
    }

    /// The same, `more` (m) off it.
    pub(super) fn off(&self, share: f32, u: f32, more: f32) -> Vec3 {
        self.ring(share, u, more, 1.0)
    }

    /// How many rows its stretch between two shares is drawn in.
    fn rows([from, to]: [f32; 2]) -> usize {
        ((to - from) * 9.0).ceil().max(1.0) as usize
    }

    /// Its stretch between two shares of its height, `more` stouter (m).
    pub fn draw(&self, b: &mut Builder, [from, to]: [f32; 2], more: f32) {
        let rows = Self::rows([from, to]);
        let ring = |share: f32, u: f32, open: f32| self.ring(share, u, more, open);
        b.sheet(rows, SIDES, |u, v| ring(to + (from - to) * v, u, 1.0));
        // What is under the skin of the rest needs no lids.
        if more > 0.0 || to == 1.0 {
            b.sheet(1, SIDES, |u, v| ring(to, u, v));
        }
        if more > 0.0 {
            b.sheet(1, SIDES, |u, v| ring(from, u, 1.0 - v));
        }
    }

    /// A picture on what is drawn over the `stretch`, as near to that as a print is.
    pub fn print(&self, l: &mut Layers, paint: (Surface, Rgb), stretch: [f32; 2], on: Print) {
        let [from, to] = stretch;
        let rows = Self::rows(stretch) as f32;
        let tall = self.neck.distance(self.hips);
        let half = (0.5 * self.half_at(PRINT_AT)[1]).min(0.2 * tall);
        let [low, high] = [-1.0, 1.0].map(|way| PRINT_AT + way * half / tall);
        // A row of its own wherever the trunk has one.
        let mut shares = vec![high];
        let own = (0..=rows as usize)
            .rev()
            .map(|k| from + (to - from) * k as f32 / rows);
        shares.extend(own.filter(|s| (low + 0.01..high - 0.01).contains(s)));
        shares.push(low);
        // On the flat faces between the trunk's corners, not on the round they stand for.
        let over = on.over;
        let (ahead, middle) = if on.back { (-1.0, 0.5) } else { (1.0, 0.0) };
        let on = |share: f32, z: f32| {
            let row = ((share - from) / (to - from) * rows).clamp(0.0, rows);
            let below = row.floor().min(rows - 1.0);
            let corner = |k: f32, u: f32| self.ring(from + (to - from) * k / rows, u, over, 1.0);
            let up = |u: f32| corner(below, u).lerp(corner(below + 1.0, u), row - below);
            let side = up(middle + ahead * z.signum() / SIDES as f32);
            let mid = up(middle);
            mid.lerp(side, (z / (side.z - mid.z)).abs()) + Vec3::X * ahead * PRINT_M
        };
        l.combed(paint, [shares.len() - 1, 4], |across, row| {
            let share = shares[row];
            let down = (high - share) / (high - low);
            // On the chest its right is the wearer's left.
            let z = ahead * half * (2.0 * across - 1.0);
            (on(share, z), Vec2::new(1.0 - across, down))
        });
    }

    /// Where the shoulder on `side` is (1 the right).
    pub fn shoulder(&self, side: f32) -> Vec3 {
        let [_, broad] = self.half_at(0.82);
        self.hips.lerp(self.neck, 0.84) + Vec3::Z * side * broad * 0.94
    }
}
