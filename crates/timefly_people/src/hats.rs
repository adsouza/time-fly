//! Hats of every age, to fit a big head.
use std::f32::consts::{PI, TAU};

use bevy_math::prelude::*;

use super::figure::FUR;
use super::hair::ease;
use super::look::Look;
use super::paint::{Layers, Rgb, Surface, mix};
use super::shape::{ball, cord, lathe};
use super::skull::{Skull, high};
use timefly_geom::Builder;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Hat {
    #[default]
    Bare,
    /// A cowl round the head and neck.
    Hood,
    /// The hood of a parka, with a ruff of fur round the face.
    Parka,
    /// A round cap of fur.
    Pelt,
    /// Its brim turned up on three sides.
    Tricorn,
    Topper,
    /// A flat cap.
    Cap,
    Turban,
    Skullcap,
    /// A wide cone of straw or palm leaf.
    Cone,
    Fez,
    /// A round crown on a brim that is this many centimetres out from the head.
    Wide(u8),
    /// Flat and of straw.
    Boater,
    /// A dented crown on a brim, as men wore to the 1950s.
    Fedora,
    /// A bell, down over the ears.
    Cloche,
    /// Knitted.
    Knit,
    /// A cap with a long peak.
    Peak,
    /// A batter's hard hat, down over both ears.
    Helmet,
    /// The same with a cage before the face, as a catcher and an umpire have.
    Mask,
    /// A rubber cap to swim in, tight on the skull.
    Bathing,
    /// A cyclist's: ribs of foam with air between them.
    CycleHelmet,
}

/// How high on the skull most hats' edges are.
const EDGE: f32 = 0.5;

impl Hat {
    /// Whether no hair shows from under it.
    pub fn covers_hair(self) -> bool {
        matches!(self, Hat::Hood | Hat::Parka)
    }

    /// Where the hair comes out from under it on the skull, whose crown is 1.
    pub fn edge(self) -> Option<f32> {
        match self {
            Hat::Bare | Hat::Hood | Hat::Parka => None,
            Hat::Skullcap => Some(0.72),
            Hat::Cloche => Some(0.3),
            Hat::Knit | Hat::Pelt => Some(0.4),
            Hat::Bathing => Some(0.34),
            _ => Some(EDGE),
        }
    }
}

/// A hat in its colours.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Headgear {
    pub hat: Hat,
    pub colour: Rgb,
    /// Its ribbon's, tassel's or cuff's.
    pub band: Rgb,
}

impl Headgear {
    pub const BARE: Headgear = Headgear {
        hat: Hat::Bare,
        colour: [0; 3],
        band: [0; 3],
    };

    /// A hat with a band that is a darker shade of it.
    pub fn new(hat: Hat, colour: Rgb) -> Self {
        Headgear {
            hat,
            colour,
            band: mix(colour, [20, 16, 16], 0.55),
        }
    }

    pub fn banded(self, band: Rgb) -> Self {
        Headgear { band, ..self }
    }
}

/// How a hat sits on a head: where its edge is, its breadth there and how much deeper it is.
struct Fit {
    foot: Vec3,
    /// Half its breadth (m).
    r: f32,
    long: f32,
    sides: usize,
}

impl Fit {
    fn new(skull: &Skull, at: f32, far: bool) -> Self {
        let side = skull.at(PI / 2.0, at, 0.007);
        let (ahead, behind) = (skull.at(0.0, at, 0.007).x, skull.at(PI, at, 0.007).x);
        Fit {
            foot: Vec3::new((ahead + behind) / 2.0, side.y, 0.0),
            r: side.z,
            long: (ahead - behind) / 2.0 / side.z,
            sides: if far { 9 } else { 18 },
        }
    }

    /// A round shape, its rings `[out from the head's side, over the edge]` (m).
    fn turned(&self, b: &mut Builder, rings: &[[f32; 2]]) {
        let rings: Vec<[f32; 2]> = rings
            .iter()
            .map(|[out, y]| [(self.r + out).max(0.0), *y])
            .collect();
        lathe(b, self.foot, &rings, self.long, self.sides);
    }

    /// As [`Self::turned`] in fur that lies from the crown down.
    fn combed(&self, l: &mut Layers, colour: Rgb, rings: &[[f32; 2]]) {
        let mut down = 0.0;
        let along: Vec<f32> = (0..rings.len())
            .map(|k| {
                let [a, b] = [rings[k.saturating_sub(1)], rings[k]].map(|[out, y]| {
                    // The crown is a point.
                    Vec2::new((self.r + out).max(0.0), y)
                });
                down += a.distance(b);
                down
            })
            .collect();
        l.combed((FUR, colour), [rings.len() - 1, self.sides], |across, k| {
            let [out, y] = rings[k];
            let r = (self.r + out).max(0.0);
            let (s, c) = (TAU * across).sin_cos();
            let at = self.foot + Vec3::new(r * c * self.long, y, r * s);
            // Six repeats of the strands round it.
            (at, Vec2::new(6.0 * across, along[k] / 0.16))
        });
    }

    /// A band round it between two heights.
    fn ribbon(&self, l: &mut Layers, colour: Rgb, [low, top]: [f32; 2], [a, b]: [f32; 2]) {
        self.turned(l.of(colour), &[[b - 0.01, top], [b, top], [a, low]]);
    }

    /// A brim's rim out from the head, whose height is its own at every turn.
    fn brim(&self, b: &mut Builder, wide: f32, rise: impl Fn(f32) -> f32) {
        let at = |u: f32, out: f32, y: f32| {
            let (s, c) = (TAU * u).sin_cos();
            let r = self.r - 0.012 + (wide + 0.012) * out;
            let up = rise(TAU * u) * out * out;
            self.foot + Vec3::new(r * c * self.long, y + up, r * s)
        };
        b.sheet(2, self.sides, |u, v| at(u, v, 0.008));
        b.sheet(1, self.sides, |u, v| at(u, 1.0, 0.008 - 0.012 * v));
        b.sheet(2, self.sides, |u, v| at(u, 1.0 - v, -0.004));
    }

    /// A stiff peak ahead, `long` (m).
    fn peak(&self, b: &mut Builder, long: f32) {
        let at = |across: f32, out: f32, y: f32| {
            let round = 1.05 * across;
            let rim = Vec3::new(self.r * self.long * round.cos(), 0.0, self.r * round.sin());
            let reach = long * (1.0 - across.abs().powi(3)) * out;
            self.foot + rim + Vec3::new(reach, y - 0.22 * reach - 0.012 * across * across, 0.0)
        };
        let across = |u: f32| 2.0 * u - 1.0;
        b.sheet(2, 10, |u, v| at(across(u), v, 0.009));
        b.sheet(1, 10, |u, v| at(across(u), 1.0, 0.009 - 0.008 * v));
        b.sheet(2, 10, |u, v| at(across(u), 1.0 - v, 0.001));
    }
}

pub fn draw(l: &mut Layers, worn: Headgear, look: &Look) {
    let skull = Skull::new(look.face);
    let Some(edge) = worn.hat.edge() else {
        if worn.hat.covers_hair() {
            hood(l, &skull, worn.colour);
        }
        if worn.hat == Hat::Parka {
            ruff(l, &skull, worn.band);
        }
        return;
    };
    let fit = Fit::new(&skull, edge, l.is_far());
    let (colour, band) = (worn.colour, worn.band);
    match worn.hat {
        Hat::Bare | Hat::Hood | Hat::Parka => {}
        Hat::Pelt => {
            let rise = high(1.0) - fit.foot.y + 0.034;
            let cap = [
                [-1.0, rise],
                [-0.07, rise - 0.01],
                [-0.012, rise - 0.045],
                [0.016, 0.05],
                [0.022, 0.02],
                [0.012, -0.004],
                [-0.006, 0.0],
            ];
            fit.combed(l, colour, &cap);
        }
        Hat::Tricorn => {
            fit.turned(l.of(colour), &dome(0.092));
            // Up behind and at both sides ahead.
            let rise = |round: f32| 0.05 + 0.034 * (3.0 * (round - PI / 3.0)).cos();
            fit.brim(l.of(colour), 0.062, rise);
            fit.ribbon(l, band, [0.008, 0.02], [0.004, 0.003]);
        }
        Hat::Topper => {
            let crown = [
                [-1.0, 0.18],
                [0.003, 0.178],
                [0.006, 0.17],
                [-0.004, 0.08],
                [0.002, 0.0],
            ];
            fit.turned(l.of(colour), &crown);
            fit.brim(l.of(colour), 0.046, |round| 0.022 * round.sin().powi(2));
            fit.ribbon(l, band, [0.006, 0.036], [0.006, 0.004]);
        }
        Hat::Cap => {
            let crown = [
                [-1.0, 0.082],
                [-0.05, 0.08],
                [0.004, 0.064],
                [0.022, 0.036],
                [0.016, 0.012],
                [0.0, -0.002],
            ];
            fit.turned(l.of(colour), &crown);
            fit.peak(l.of(band), 0.045);
            ball(
                l.of(band),
                fit.foot + Vec3::Y * 0.083,
                Vec3::new(0.012, 0.007, 0.012),
                [4, 8],
            );
        }
        Hat::Turban => turban(l, &fit, colour, band),
        Hat::Skullcap => {
            let rise = high(1.0) - fit.foot.y + 0.012;
            let crown = [
                [-1.0, rise],
                [-0.05, rise - 0.004],
                [-0.012, rise * 0.62],
                [0.004, 0.012],
                [0.002, -0.006],
            ];
            fit.turned(l.of(colour), &crown);
            fit.ribbon(l, band, [-0.004, 0.012], [0.006, 0.006]);
        }
        Hat::Cone => {
            let straw = l.of(colour);
            let cone = [
                [-1.0, 0.128],
                [-0.08, 0.112],
                [0.03, 0.052],
                [0.122, -0.006],
                [0.12, -0.012],
                [0.02, 0.036],
                [-0.02, 0.05],
            ];
            fit.turned(straw, &cone);
        }
        Hat::Fez => {
            let crown = [
                [-1.0, 0.118],
                [-0.03, 0.117],
                [-0.026, 0.112],
                [0.003, 0.0],
                [0.0, -0.004],
            ];
            fit.turned(l.of(colour), &crown);
            let top = fit.foot + Vec3::Y * 0.12;
            let over = top + Vec3::new(-0.09, -0.002, 0.03);
            let tassel = [
                (top, 0.004),
                (over, 0.004),
                (over + Vec3::new(-0.012, -0.06, 0.004), 0.009),
            ];
            cord(l.of(band), &tassel, 6);
        }
        Hat::Wide(cm) => {
            fit.turned(l.of(colour), &dome(0.09));
            let wide = f32::from(cm) / 100.0;
            fit.brim(l.of(colour), wide, |round| {
                0.12 * wide * (0.4 + round.sin().powi(2))
            });
            fit.ribbon(l, band, [0.008, 0.03], [0.005, 0.003]);
        }
        Hat::Boater => {
            let crown = [[-1.0, 0.076], [-0.004, 0.075], [0.002, 0.071], [0.004, 0.0]];
            fit.turned(l.of(colour), &crown);
            fit.brim(l.of(colour), 0.072, |_| 0.0);
            fit.ribbon(l, band, [0.008, 0.042], [0.007, 0.006]);
        }
        Hat::Fedora => {
            fedora(l, &fit, colour);
            fit.brim(l.of(colour), 0.058, |round| {
                0.02 * round.sin().powi(2) - 0.012 * round.cos()
            });
            fit.ribbon(l, band, [0.008, 0.032], [0.007, 0.004]);
        }
        Hat::Cloche => {
            let rise = high(1.0) - fit.foot.y + 0.02;
            let bell = [
                [-1.0, rise],
                [-0.045, rise - 0.008],
                [-0.006, rise - 0.045],
                [0.008, 0.05],
                [0.012, 0.016],
                [0.034, -0.006],
                [0.03, -0.01],
                [0.0, 0.01],
            ];
            fit.turned(l.of(colour), &bell);
            fit.ribbon(l, band, [0.022, 0.052], [0.014, 0.011]);
        }
        Hat::Knit => {
            let rise = high(1.0) - fit.foot.y + 0.03;
            let cap = [
                [-1.0, rise],
                [-0.06, rise - 0.012],
                [-0.016, rise - 0.05],
                [0.004, 0.03],
            ];
            fit.turned(l.of(colour), &cap);
            let cuff = [
                [0.0, 0.042],
                [0.011, 0.038],
                [0.013, 0.006],
                [0.004, -0.002],
                [-0.006, 0.0],
            ];
            fit.turned(l.of(band), &cuff);
            let bobble = fit.foot + Vec3::Y * (rise + 0.012);
            ball(
                l.on(Surface::Coils, band),
                bobble,
                Vec3::splat(0.026),
                [6, 9],
            );
        }
        Hat::Bathing => {
            let rubber = l.of(colour);
            let rows = if fit.sides < 18 { 4 } else { 8 };
            rubber.sheet(rows, fit.sides, |u, v| {
                skull.at(TAU * u, 1.0 + (edge - 1.0) * v * v, 0.014)
            });
            fit.ribbon(l, band, [-0.006, 0.014], [0.011, 0.012]);
        }
        Hat::Peak => {
            fit.turned(l.of(colour), &dome(0.086));
            fit.peak(l.of(band), 0.085);
        }
        Hat::CycleHelmet => cycle_helmet(l, &fit, colour, band),
        Hat::Helmet => {
            helmet(l, &skull, &fit, colour);
            fit.peak(l.on(Surface::Plain, band), 0.062);
        }
        Hat::Mask => {
            helmet(l, &skull, &fit, colour);
            cage(l, &skull, band);
        }
    }
}

/// Ribs from the brow over to the back, a dark shell under them, and a band round it all.
fn cycle_helmet(l: &mut Layers, fit: &Fit, colour: Rgb, dark: Rgb) {
    let half = Vec3::new(fit.r * fit.long + 0.024, 0.118, fit.r + 0.014);
    let foot = fit.foot - Vec3::Y * 0.004;
    // How far it is over its edge `x` along and `z` across it (-1 to 1).
    let over = |x: f32, z: f32, size: f32| {
        let up = (1.0 - x * x - z * z).max(0.0).sqrt();
        foot + Vec3::new(x, up, z) * half * size
    };
    let rib = |[from, to]: [f32; 2], size: f32| {
        move |u: f32, v: f32| {
            let z = from + (to - from) * u;
            let end = (1.0 - z * z).max(0.0).sqrt();
            over(end * (PI * v).cos(), z, size)
        }
    };
    let [rows, _] = l.grid([10, 4]);
    let shell = l.on(Surface::Plain, dark);
    shell.sheet(rows, 6, rib([1.0, -1.0], 0.95));
    let foam = l.on(Surface::Plain, colour);
    for k in -2_i8..=2 {
        let middle = 0.36 * f32::from(k);
        foam.sheet(rows, 2, rib([middle + 0.12, middle - 0.12], 1.0));
    }
    let rim = [
        [0.004, 0.034],
        [0.018, 0.03],
        [0.018, -0.004],
        [0.0, -0.006],
    ];
    let rim = rim.map(|[out, y]| [out, y - 0.004]);
    Fit {
        foot: fit.foot,
        r: fit.r,
        long: fit.long * 1.03,
        sides: fit.sides,
    }
    .turned(foam, &rim);
}

/// A round crown this high.
fn dome(high: f32) -> [[f32; 2]; 7] {
    [
        [-1.0, high],
        [-0.075, high * 0.985],
        [-0.042, high * 0.9],
        [-0.016, high * 0.7],
        [-0.002, high * 0.42],
        [0.003, high * 0.14],
        [0.002, 0.0],
    ]
}

/// A hard shell over the crown and the ears.
fn helmet(l: &mut Layers, skull: &Skull, fit: &Fit, colour: Rgb) {
    let [rows, cols] = l.grid([4, 8]);
    let shell = l.on(Surface::Plain, colour);
    let crown = dome(0.094).map(|[out, y]| [if out > -1.0 { out + 0.014 } else { out }, y]);
    fit.turned(shell, &crown);
    fit.turned(shell, &[[0.016, 0.004], [0.002, -0.004]]);
    for side in [-1.0, 1.0] {
        // From the temple back round the ear, rounded off below.
        let at = |u: f32, v: f32| {
            let low = 0.78 * (1.0 - (2.0 * u - 1.0).powi(4));
            skull.at(side * (1.05 + 1.15 * u), 0.52 - low * v, 0.026)
        };
        if side > 0.0 {
            shell.sheet(rows, cols, |u, v| at(1.0 - u, v));
        } else {
            shell.sheet(rows, cols, at);
        }
    }
}

/// Bars and a padded rim before the face.
fn cage(l: &mut Layers, skull: &Skull, colour: Rgb) {
    let [n, sides] = l.grid([12, 6]);
    let at = |round: f32, up: f32| skull.at(round, up, 0.05 - 0.012 * round.abs());
    let bar = |ends: [[f32; 2]; 2], n: usize| -> Vec<(Vec3, f32)> {
        let [a, b] = ends;
        let along = |k: usize| k as f32 / n as f32;
        (0..=n)
            .map(|k| {
                at(
                    a[0] + (b[0] - a[0]) * along(k),
                    a[1] + (b[1] - a[1]) * along(k),
                )
            })
            .map(|p| (p, 0.0052))
            .collect()
    };
    let steel = l.on(Surface::Plain, mix(colour, [150, 150, 156], 0.5));
    for up in [0.34, -0.12, -0.36, -0.6] {
        cord(steel, &bar([[-1.0, up], [1.0, up]], n), sides);
    }
    for round in [-0.62, 0.0, 0.62] {
        let top = if round == 0.0 { -0.12 } else { 0.5 };
        cord(steel, &bar([[round, top], [round, -0.72]], n / 2), sides);
    }
    let rim: Vec<(Vec3, f32)> = (0..=2 * n)
        .map(|k| {
            let (s, c) = (TAU * k as f32 / (2 * n) as f32).sin_cos();
            (at(1.08 * s, -0.1 + 0.62 * c), 0.013)
        })
        .collect();
    cord(l.of(colour), &rim, sides);
}

/// A crown pinched ahead and dented along the top.
fn fedora(l: &mut Layers, fit: &Fit, colour: Rgb) {
    let rings: [[f32; 2]; 6] = [
        [0.0, 0.086],
        [0.45, 0.094],
        [0.8, 0.104],
        [0.92, 0.096],
        [0.99, 0.04],
        [1.03, 0.0],
    ];
    l.of(colour).sheet(rings.len() - 1, fit.sides, |u, v| {
        let [r, y] = rings[(v * 5.0).round() as usize];
        let (s, c) = (TAU * u).sin_cos();
        let pinch = 1.0 - 0.3 * ease(0.03, 0.1, y) * ease(0.2, 1.0, c);
        let r = r * fit.r;
        fit.foot + Vec3::new(r * c * fit.long, y, r * s * pinch)
    });
}

/// Cloth wound round and round, each turn across the last.
fn turban(l: &mut Layers, fit: &Fit, colour: Rgb, band: Rgb) {
    let crown = [[-1.0, 0.122], [-0.07, 0.114], [-0.026, 0.09], [0.0, 0.02]];
    fit.turned(l.of(mix(colour, band, 0.2)), &crown);
    let rings = if l.is_far() { 3 } else { 5 };
    for (k, (out, y, tilt)) in [
        (0.012, 0.012, 0.016),
        (0.016, 0.034, -0.022),
        (0.006, 0.058, 0.02),
        (-0.016, 0.078, -0.014),
    ]
    .into_iter()
    .enumerate()
    {
        let shade = mix(colour, [0, 0, 0], 0.05 * (k % 2) as f32);
        l.of(shade).sheet(rings, fit.sides, |u, v| {
            let (s, c) = (TAU * u).sin_cos();
            let (over, side) = (TAU * v).sin_cos();
            // Crossing over the brow.
            let up = y + tilt * c;
            let r = fit.r + out + 0.02 * side;
            fit.foot + Vec3::new(r * c * fit.long, up - 0.02 * over, r * s)
        });
    }
}

/// A place on a cowl over `skull`: `round` from ahead, a `share` of the way from the crown down to
/// its hem, and `off` the head (m).
fn cowl(skull: &Skull, round: f32, share: f32, off: f32) -> Vec3 {
    // Open round the face.
    let open = 1.0 - ease(0.5, 0.95, round.abs());
    let hem = -0.95 + 1.55 * open;
    let up = 1.0 + (hem - 1.0) * share.powf(1.4);
    let mut p = skull.at(round, up, off);
    let low = ease(0.7, 1.0, share) * (1.0 - open);
    p.y -= 0.055 * low;
    let out = Vec3::new(round.cos(), 0.0, round.sin());
    p + out * 0.075 * low
}

/// Long fur along the edge of a hood, from under the chin round the face and back.
fn ruff(l: &mut Layers, skull: &Skull, colour: Rgb) {
    let steps = if l.is_far() { 4 } else { 9 };
    let edge = (-steps..=steps).map(|k| {
        let aside = k as f32 / steps as f32;
        let (round, thick) = (0.93 * aside, 0.04 - 0.01 * aside * aside);
        (cowl(skull, round, 1.0, 0.036), thick)
    });
    let chin = skull.at(0.0, -0.95, 0.0) + Vec3::new(0.06, -0.045, 0.0);
    let ring: Vec<(Vec3, f32)> = std::iter::once((chin - Vec3::Z * 0.02, 0.024))
        .chain(edge)
        .chain([(chin + Vec3::Z * 0.02, 0.024)])
        .collect();
    let sides = if l.is_far() { 4 } else { 8 };
    cord(l.on(FUR, colour), &ring, sides);
}

/// A cowl: over the crown, round the face and down on the shoulders.
fn hood(l: &mut Layers, skull: &Skull, colour: Rgb) {
    let point = |round: f32, share: f32, off: f32| cowl(skull, round, share, off);
    let (down, about) = if l.is_far() { (6, 16) } else { (8, 22) };
    let cloth = l.of(colour);
    let round = |u: f32| TAU * u - PI;
    cloth.sheet(down, about, |u, v| point(round(u), v, 0.034));
    cloth.sheet(1, about, |u, v| point(round(u), 1.0, 0.034 - 0.024 * v));
}
