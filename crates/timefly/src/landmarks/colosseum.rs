//! The Flavian amphitheatre (landmark plan Task 23): Rome's Colosseum as built, as the 1349
//! earthquake left it, and as the buttresses and the excavations of the nineteenth century
//! changed it (`colosseum`).
//!
//! Model space as [`super::models`]: `+x` along the entry's yaw (the long axis), `+z` across
//! it, `+y` up from the footprint's graded ground.
//!
//! Every ring of the building is a curve parallel to the outer face, an ellipse of half axes
//! `outer_m`: a point `d` metres in from the face at the share `f` of the way round (by length,
//! from the `+x` end towards `+z`) is [`Oval::at`]. The outer face is cut into `bays` equal
//! bays, each an arch on every arcaded storey and a panel of the attic. Inside:
//!
//! - **The cavea:** the seats' profile `cavea_m` as `[d, y]` pairs from the arena's edge out to
//!   the outer wall's back, in marble, or stripped to the brick vaults and the radial walls
//!   between them once the stone was robbed.
//! - **The inner rings:** the arcades `rings_m` (`[d, thickness]`) that carried the seats, drawn
//!   only where a ruin has lost the outer wall in front of them, standing to `ruin_tops_m`.
//! - **The arena:** sand, the earth that filled it in the Middle Ages, or the walls of the
//!   hypogeum under it once dug out, with the part of its floor rebuilt over them.
//! - **The ruin:** the outer wall standing only between the bays `standing`, Stern's sloping
//!   and Valadier's stepped brick buttresses at its ends, and the Stations of the Cross round
//!   the arena from 1750 to 1874.

use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::models::{GROUND_TOP_M, Lod, Model, jitter};
use super::parts::{block, face, prism, wire};
use crate::geometry::Builder;

/// Travertine as built, and weathered.
const TRAVERTINE: [u8; 3] = [212, 198, 168];
const WEATHERED: [u8; 3] = [186, 172, 146];
/// The shadow in an arch.
const VOID: [u8; 3] = [62, 56, 50];
/// Marble seats.
const MARBLE: [u8; 3] = [226, 222, 210];
/// The brick and concrete of the vaults and the radial walls, and of the buttresses.
const BRICK: [u8; 3] = [166, 112, 84];
const BUTTRESS: [u8; 3] = [176, 122, 92];
/// Rubble and tufa where a wall broke off.
const RUBBLE: [u8; 3] = [150, 136, 112];
/// The arena's sand, the earth that buried it, and the hypogeum's floor.
const SAND: [u8; 3] = [206, 182, 132];
const EARTH: [u8; 3] = [132, 128, 92];
const PIT: [u8; 3] = [112, 100, 82];
/// The rebuilt arena floor (2000), and the portico's tiles.
const DECK: [u8; 3] = [150, 114, 78];
const TILES: [u8; 3] = [160, 94, 70];
/// The velarium's masts.
const MAST: [u8; 3] = [110, 90, 66];

/// How far (m) walls reach below the ground.
const FOOTING_M: f32 = 1.0;
/// The riser (m) of a seat step drawn close up.
const STEP_M: f32 = 0.9;
/// The hypogeum's walls (m over the ground they are drawn from), their spacing and thickness.
const PIT_WALL_M: f32 = 3.5;
const PIT_ROW_M: f32 = 3.6;
const PIT_THICK_M: f32 = 0.9;
/// The most bays an amphitheatre may have.
const MAX_BAYS: usize = 160;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Seats {
    #[default]
    Marble,
    Stripped,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Arena {
    Sand,
    Earth,
    Hypogeum,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Style {
    /// Stern's 1807 spur: one brick slope from the wall's top to the ground.
    Sloped,
    /// Valadier's 1827 buttress: the arcade rebuilt in brick, a storey lower each bay.
    Stepped,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Buttress {
    /// The bay (a share of `bays`) where the standing wall ends, and how many bays the
    /// buttress runs on from it: forwards round the oval if positive, back if negative.
    at_bay: f32,
    bays: f32,
    style: Style,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Amphitheatre {
    outer_m: [f32; 2],
    bays: usize,
    /// The arcaded storeys' heights, then the attic's (m).
    storeys_m: Vec<f32>,
    wall_m: f32,
    cavea_m: Vec<[f32; 2]>,
    #[serde(default)]
    rings_m: Vec<[f32; 2]>,
    /// The bays `[from, to]` (going forwards, wrapping) where the outer wall still stands.
    #[serde(default)]
    standing: Option<[f32; 2]>,
    #[serde(default)]
    ruin_tops_m: Vec<f32>,
    #[serde(default)]
    seats: Seats,
    arena: Arena,
    /// The rebuilt floor's reach along the arena `[from, to]` (m of `x`).
    #[serde(default)]
    floor_x_m: Option<[f32; 2]>,
    #[serde(default)]
    buttresses: Vec<Buttress>,
    #[serde(default)]
    stations: bool,
    #[serde(default)]
    masts: bool,
}

impl Amphitheatre {
    fn from_params(params: &Map<String, Value>) -> Option<Self> {
        let a: Self = serde_json::from_value(Value::Object(params.clone())).ok()?;
        let ok = |v: f32| v.is_finite() && v > 0.0;
        let [ox, oz] = a.outer_m;
        let arena_d = a.cavea_m.first()?[0];
        let sane = ok(ox)
            && ok(oz)
            && (8..=MAX_BAYS).contains(&a.bays)
            && a.storeys_m.len() >= 2
            && a.storeys_m.iter().all(|&h| ok(h))
            && ok(a.wall_m)
            && a.cavea_m.len() >= 2
            && a.cavea_m.iter().all(|p| p.iter().all(|v| v.is_finite()))
            // Out from the arena, never back in; the arena keeps some width.
            && a.cavea_m.windows(2).all(|w| w[1][0] <= w[0][0])
            && arena_d < oz.min(ox) - 5.0
            && a.cavea_m.last()?[0] >= a.wall_m
            && a.rings_m.iter().all(|&[d, t]| ok(d) && ok(t) && d + t < arena_d)
            && a.ruin_tops_m.iter().all(|&h| h.is_finite() && h >= 0.0)
            && a.standing.is_none_or(|[s, e]| {
                [s, e].iter().all(|v| v.is_finite() && *v >= 0.0 && *v <= a.bays as f32)
            })
            && a.buttresses.iter().all(|b| {
                b.at_bay.is_finite() && b.bays.is_finite() && b.bays.abs() <= 6.0
            })
            && a.floor_x_m.is_none_or(|[x0, x1]| x0 < x1);
        sane.then_some(a)
    }

    fn height(&self) -> f32 {
        self.storeys_m.iter().sum()
    }

    fn arena_d(&self) -> f32 {
        self.cavea_m[0][0]
    }

    /// Whether the outer wall stands at the share `f` of the way round.
    fn stands(&self, f: f32) -> bool {
        let Some([s, e]) = self.standing else {
            return true;
        };
        let b = f.rem_euclid(1.0) * self.bays as f32;
        if s <= e {
            (s..=e).contains(&b)
        } else {
            b >= s || b <= e
        }
    }
}

/// The outer face's oval, measured by length round it.
struct Oval {
    half: Vec2,
    /// The parameter `t` at each of `TABLE` equal steps of length.
    ts: Vec<f32>,
}

const TABLE: usize = 1024;

impl Oval {
    fn new(half: Vec2) -> Self {
        // Length along the ellipse by fine steps of t, then inverted.
        let n = 8 * TABLE;
        let speed = |t: f32| (half.x * t.sin()).hypot(half.y * t.cos());
        let mut acc = vec![0.0f32; n + 1];
        for i in 0..n {
            let (t0, t1) = (
                std::f32::consts::TAU * i as f32 / n as f32,
                std::f32::consts::TAU * (i + 1) as f32 / n as f32,
            );
            acc[i + 1] = acc[i] + speed((t0 + t1) / 2.0) * (t1 - t0);
        }
        let total = acc[n];
        let mut ts = Vec::with_capacity(TABLE + 1);
        let mut j = 0;
        for k in 0..=TABLE {
            let want = total * k as f32 / TABLE as f32;
            while j < n && acc[j + 1] < want {
                j += 1;
            }
            let span = (acc[(j + 1).min(n)] - acc[j]).max(1e-6);
            let u = ((want - acc[j]) / span).clamp(0.0, 1.0);
            ts.push(std::f32::consts::TAU * (j as f32 + u) / n as f32);
        }
        Self { half, ts }
    }

    fn t(&self, f: f32) -> f32 {
        let f = f.rem_euclid(1.0) * TABLE as f32;
        let i = (f.floor() as usize).min(TABLE - 1);
        let u = f - i as f32;
        self.ts[i] + (self.ts[i + 1] - self.ts[i]) * u
    }

    /// The outward normal at the share `f` of the way round.
    fn normal(&self, f: f32) -> Vec2 {
        let t = self.t(f);
        Vec2::new(self.half.y * t.cos(), self.half.x * t.sin()).normalize()
    }

    /// The point `d` metres in from the outer face at the share `f` of the way round.
    fn at(&self, f: f32, d: f32) -> Vec2 {
        let t = self.t(f);
        Vec2::new(self.half.x * t.cos(), self.half.y * t.sin()) - self.normal(f) * d
    }
}

fn v3(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

fn out3(n: Vec2) -> Vec3 {
    Vec3::new(n.x, 0.0, n.y)
}

/// A unit noise in `[0, 1)` from an index.
fn unit(i: u32, salt: u32) -> f32 {
    let h = (i.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B))
        .wrapping_mul(0xC2B2_AE35)
        .rotate_left(15)
        .wrapping_mul(0x27D4_EB2F);
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// A wall between the rings `d0` (its outer face) and `d1` (its back) from the share `f0` to
/// `f1` in `segs` pieces, from the footing up to `top(f)`: its back, its top, its two ends and
/// (unless `face_out` is false) its outer face.
#[allow(clippy::too_many_arguments)]
fn wall_run(
    b: &mut Builder,
    o: &Oval,
    f0: f32,
    f1: f32,
    segs: usize,
    d0: f32,
    d1: f32,
    top: &dyn Fn(f32) -> f32,
    face_out: bool,
) {
    wall_run_from(b, o, f0, f1, segs, [d0, d1], top, face_out, -FOOTING_M);
}

/// [`wall_run`] with its back drawn only from `back_from` up: the part the seats leave in view.
#[allow(clippy::too_many_arguments)]
fn wall_run_from(
    b: &mut Builder,
    o: &Oval,
    f0: f32,
    f1: f32,
    segs: usize,
    [d0, d1]: [f32; 2],
    top: &dyn Fn(f32) -> f32,
    face_out: bool,
    back_from: f32,
) {
    let segs = segs.max(1);
    let f = |i: usize| f0 + (f1 - f0) * i as f32 / segs as f32;
    for i in 0..segs {
        let (fa, fb) = (f(i), f(i + 1));
        let (ha, hb) = (top(fa), top(fb));
        let (oa, ob, ia, ib) = (o.at(fa, d0), o.at(fb, d0), o.at(fa, d1), o.at(fb, d1));
        let n = out3(o.normal((fa + fb) / 2.0));
        if face_out {
            face(
                b,
                &[
                    v3(oa, -FOOTING_M),
                    v3(ob, -FOOTING_M),
                    v3(ob, hb),
                    v3(oa, ha),
                ],
                n,
            );
        }
        face(
            b,
            &[
                v3(ia, back_from.min(hb)),
                v3(ib, back_from.min(hb)),
                v3(ib, hb),
                v3(ia, ha),
            ],
            -n,
        );
        face(
            b,
            &[v3(oa, ha), v3(ob, hb), v3(ib, hb), v3(ia, ha)],
            Vec3::Y,
        );
    }
    let tangent = |fx: f32| {
        let p = o.at(fx + 1e-3, d0) - o.at(fx - 1e-3, d0);
        out3(p.normalize_or_zero())
    };
    let (sign0, sign1) = if f1 >= f0 { (-1.0, 1.0) } else { (1.0, -1.0) };
    for (fx, sign) in [(f0, sign0), (f1, sign1)] {
        let h = top(fx);
        let (p, q) = (o.at(fx, d0), o.at(fx, d1));
        face(
            b,
            &[v3(p, -FOOTING_M), v3(q, -FOOTING_M), v3(q, h), v3(p, h)],
            tangent(fx) * sign,
        );
    }
}

/// One arched bay of a storey on the ring `d`, from the share `fa` to `fb`: piers and spandrel
/// in `stone`, the opening in shadow set back with its jambs, and close up a half-column at
/// each side and the cornice over it. A storey cut short (by a ruin or a buttress) is plain
/// wall up to `top`.
#[allow(clippy::too_many_arguments)]
fn arch_bay(
    m: &mut Model,
    o: &Oval,
    fa: f32,
    fb: f32,
    d: f32,
    y0: f32,
    y1: f32,
    top: f32,
    stone: [u8; 3],
    lod: Lod,
) {
    let (p, q) = (o.at(fa, d), o.at(fb, d));
    let n2 = o.normal((fa + fb) / 2.0);
    let n = out3(n2);
    let along = q - p;
    let full = top >= y1 - 0.05;
    let y1 = y1.min(top);
    if y1 <= y0 {
        return;
    }
    if !full {
        face(
            m.part(stone),
            &[v3(p, y0), v3(q, y0), v3(q, y1), v3(p, y1)],
            n,
        );
        return;
    }
    let (j0, j1) = (p + along * 0.19, p + along * 0.81);
    let spring = y0 + 0.62 * (y1 - y0);
    let crown = y0 + 0.86 * (y1 - y0);
    let half = (j1 - j0).length() / 2.0;
    let mid = (j0 + j1) / 2.0;
    let dir = (j1 - j0).normalize_or_zero();
    let arc = |k: usize, segs: usize| {
        let a = std::f32::consts::PI * k as f32 / segs as f32;
        (
            mid - dir * half * a.cos(),
            spring + (crown - spring) * a.sin(),
        )
    };
    let segs = if lod == Lod::Full { 6 } else { 2 };
    let b = m.part(stone);
    face(b, &[v3(p, y0), v3(j0, y0), v3(j0, y1), v3(p, y1)], n);
    face(b, &[v3(j1, y0), v3(q, y0), v3(q, y1), v3(j1, y1)], n);
    // The spandrel: the wall over the arch, a fan from its top edge down to the curve.
    for k in 0..segs {
        let (a0, ya) = arc(k, segs);
        let (a1, yb) = arc(k + 1, segs);
        let up = |pt: Vec2| v3(pt, y1);
        let top_at = |pt: Vec2| up(pt);
        face(b, &[v3(a0, ya), v3(a1, yb), top_at(a1), top_at(a0)], n);
    }
    // The opening: its back in shadow, a metre and a half in, and its jambs and soffit.
    let back = -n2 * 1.5;
    let void = m.part(VOID);
    let mut outline = vec![v3(j0 + back, y0), v3(j1 + back, y0)];
    for k in (0..=segs).rev() {
        let (a, y) = arc(k, segs);
        outline.push(v3(a + back, y));
    }
    face(void, &outline, n);
    let jamb = m.part(jitter(stone, 5, 14));
    let tangent = out3(dir);
    face(
        jamb,
        &[
            v3(j0, y0),
            v3(j0 + back, y0),
            v3(j0 + back, spring),
            v3(j0, spring),
        ],
        tangent,
    );
    face(
        jamb,
        &[
            v3(j1, y0),
            v3(j1 + back, y0),
            v3(j1 + back, spring),
            v3(j1, spring),
        ],
        -tangent,
    );
    for k in 0..segs {
        let (a0, ya) = arc(k, segs);
        let (a1, yb) = arc(k + 1, segs);
        let towards = v3(mid, spring) - v3((a0 + a1) / 2.0, (ya + yb) / 2.0);
        face(
            jamb,
            &[v3(a0, ya), v3(a1, yb), v3(a1 + back, yb), v3(a0 + back, ya)],
            towards,
        );
    }
    if lod == Lod::Full {
        // Half-columns between the arches, and the cornice.
        let b = m.part(stone);
        let col = |c: Vec2, b: &mut Builder| {
            let c0 = c + n2 * 0.35;
            prism_column(b, c0, n2, along.normalize_or_zero(), y0, y1 - 0.9, 0.45);
        };
        col(p + along * 0.06, b);
        col(p + along * 0.94, b);
        cornice(b, p, q, n2, y1 - 0.9, y1, 0.55);
    } else if lod == Lod::Mid {
        cornice(m.part(stone), p, q, n2, y1 - 0.8, y1, 0.4);
    }
}

/// A squared half-column standing out from the face: three faces from `y0` to `y1`.
fn prism_column(b: &mut Builder, c: Vec2, n: Vec2, along: Vec2, y0: f32, y1: f32, w: f32) {
    let (l, r) = (c - along * w, c + along * w);
    let (lb, rb) = (l - n * 0.35, r - n * 0.35);
    face(b, &[v3(l, y0), v3(r, y0), v3(r, y1), v3(l, y1)], out3(n));
    face(
        b,
        &[v3(lb, y0), v3(l, y0), v3(l, y1), v3(lb, y1)],
        out3(-along),
    );
    face(
        b,
        &[v3(r, y0), v3(rb, y0), v3(rb, y1), v3(r, y1)],
        out3(along),
    );
}

/// A ledge along a chord from `p` to `q`, standing `out` metres proud from `y0` to `y1`.
fn cornice(b: &mut Builder, p: Vec2, q: Vec2, n: Vec2, y0: f32, y1: f32, out: f32) {
    let (po, qo) = (p + n * out, q + n * out);
    face(
        b,
        &[v3(po, y0), v3(qo, y0), v3(qo, y1), v3(po, y1)],
        out3(n),
    );
    face(b, &[v3(p, y1), v3(q, y1), v3(qo, y1), v3(po, y1)], Vec3::Y);
    face(b, &[v3(p, y0), v3(q, y0), v3(qo, y0), v3(po, y0)], -Vec3::Y);
}

/// The attic's panel over one bay: wall, a window in every other bay and pilasters close up.
#[allow(clippy::too_many_arguments)]
fn attic_bay(
    m: &mut Model,
    o: &Oval,
    k: usize,
    fa: f32,
    fb: f32,
    y0: f32,
    y1: f32,
    stone: [u8; 3],
    lod: Lod,
) {
    let (p, q) = (o.at(fa, 0.0), o.at(fb, 0.0));
    let n2 = o.normal((fa + fb) / 2.0);
    let n = out3(n2);
    face(
        m.part(stone),
        &[v3(p, y0), v3(q, y0), v3(q, y1), v3(p, y1)],
        n,
    );
    if lod == Lod::Far {
        return;
    }
    let along = q - p;
    if k.is_multiple_of(2) {
        let (w0, w1) = (p + along * 0.38 + n2 * 0.05, p + along * 0.62 + n2 * 0.05);
        let (h0, h1) = (y0 + 0.35 * (y1 - y0), y0 + 0.6 * (y1 - y0));
        face(
            m.part(VOID),
            &[v3(w0, h0), v3(w1, h0), v3(w1, h1), v3(w0, h1)],
            n,
        );
    }
    if lod == Lod::Full {
        let b = m.part(stone);
        prism_column(
            b,
            p + along * 0.06 + n2 * 0.3,
            n2,
            along.normalize_or_zero(),
            y0,
            y1 - 1.2,
            0.4,
        );
        cornice(b, p, q, n2, y1 - 1.2, y1, 0.7);
    }
}

/// The outer wall from the share `f0` to `f1`: its back and top as a wall, its face arcaded.
fn outer_wall(m: &mut Model, a: &Amphitheatre, o: &Oval, f0: f32, f1: f32, lod: Lod) {
    let n = a.bays;
    let stone = if a.standing.is_some() {
        WEATHERED
    } else {
        TRAVERTINE
    };
    let h = a.height();
    let (k0, k1) = (
        (f0 * n as f32).round() as i64,
        (f1 * n as f32).round() as i64,
    );
    let segs = match lod {
        Lod::Full | Lod::Mid => (k1 - k0) as usize,
        Lod::Far => ((k1 - k0) as usize).div_ceil(2),
    };
    // The back shows only above the seats that lean on it.
    let seats_top = a.cavea_m.last().map_or(0.0, |p| p[1]);
    let back_from = match a.seats {
        Seats::Marble => seats_top,
        Seats::Stripped => seats_top * 0.5,
    };
    wall_run_from(
        m.part(stone),
        o,
        f0,
        f1,
        segs,
        [0.0, a.wall_m],
        &|_| h,
        lod == Lod::Far,
        back_from,
    );
    if lod == Lod::Far {
        return;
    }
    let arcaded = &a.storeys_m[..a.storeys_m.len() - 1];
    for k in k0..k1 {
        let (fa, fb) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        let mut y = -FOOTING_M;
        for (s, &sh) in arcaded.iter().enumerate() {
            let y1 = if s == 0 { sh } else { y + sh };
            arch_bay(m, o, fa, fb, 0.0, y, y1, h, stone, lod);
            y = y1;
        }
        attic_bay(
            m,
            o,
            k.rem_euclid(n as i64) as usize,
            fa,
            fb,
            y,
            h,
            stone,
            lod,
        );
        if a.masts {
            let c = o.at((fa + fb) / 2.0, 0.3);
            wire(m.part(MAST), v3(c, h - 3.0), v3(c, h + 7.0), 0.22);
        }
    }
}

/// The runs `[f0, f1]` (shares round the oval, `f1 > f0`) where `stands` holds, in `steps`.
fn runs(steps: usize, stands: impl Fn(f32) -> bool) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = Vec::new();
    let mut start: Option<usize> = None;
    for k in 0..=steps {
        let on = k < steps && stands((k as f32 + 0.5) / steps as f32);
        match (on, start) {
            (true, None) => start = Some(k),
            (false, Some(s)) => {
                out.push([s as f32 / steps as f32, k as f32 / steps as f32]);
                start = None;
            }
            _ => {}
        }
    }
    // A run through the start joins the one ending at the end.
    if out.len() > 1 && out[0][0] == 0.0 && out.last().is_some_and(|r| r[1] == 1.0) {
        let first = out.remove(0);
        out.last_mut().expect("two runs")[1] = 1.0 + first[1];
    }
    out
}

/// The seats' profile `[d, y]` at the share `f`, as a ruin has it: dropped where the stone was
/// robbed, cut off at the inner ring where the outer wall is gone and below that ring's top.
fn profile(a: &Amphitheatre, f: f32, k: u32) -> Vec<[f32; 2]> {
    if a.seats == Seats::Marble {
        return a.cavea_m.clone();
    }
    let drop = 1.2 + 2.0 * unit(k, 7);
    let mut p: Vec<[f32; 2]> = a
        .cavea_m
        .iter()
        .map(|&[d, y]| {
            [
                d,
                if d >= a.arena_d() - 0.1 {
                    y
                } else {
                    (y - drop).max(y * 0.5)
                },
            ]
        })
        .collect();
    if !a.stands(f) {
        // Out to the innermost ring that still stands, and no higher than it.
        if let Some((i, &[d, t])) = a.rings_m.iter().enumerate().next_back() {
            let cut = d + t;
            let cap = ruin_top(a, f, i, k);
            p.retain(|q| q[0] >= cut);
            if p.last().is_some_and(|q| q[0] > cut) {
                p.push([cut, p.last().expect("kept a point")[1]]);
            }
            for q in &mut p {
                q[1] = q[1].min(cap - 0.5).max(0.5);
            }
        }
    }
    p
}

/// The top (m) of the inner ring `i` at the share `f` where a ruin lost the wall in front:
/// rising towards the standing wall's ends, ragged bay by bay.
fn ruin_top(a: &Amphitheatre, f: f32, i: usize, k: u32) -> f32 {
    let base = a.ruin_tops_m.get(i).copied().unwrap_or(0.0);
    if base <= 0.0 {
        return 0.0;
    }
    let Some([s, e]) = a.standing else {
        return base;
    };
    let n = a.bays as f32;
    let b = f.rem_euclid(1.0) * n;
    let gap = |x: f32| {
        let d = (b - x).rem_euclid(n);
        d.min(n - d)
    };
    let near = gap(s).min(gap(e));
    let rise = (1.0 - near / 4.0).max(0.0) * 0.35 * a.height();
    (base + rise + (unit(k, 11 + i as u32) - 0.5) * 6.0).clamp(1.0, a.height() * 0.8)
}

/// The cavea: seats bay by bay (stepped close up), or the stripped vaults and radial walls.
fn cavea(m: &mut Model, a: &Amphitheatre, o: &Oval, lod: Lod) {
    let n = a.bays;
    let per = match lod {
        Lod::Full => 1,
        Lod::Mid => 2,
        Lod::Far => 4,
    };
    let colour = match a.seats {
        Seats::Marble => MARBLE,
        Seats::Stripped => BRICK,
    };
    for k in (0..n).step_by(per) {
        let (fa, fb) = (k as f32 / n as f32, ((k + per).min(n)) as f32 / n as f32);
        let p = profile(a, (fa + fb) / 2.0, k as u32);
        let b = m.part(colour);
        let inward = -out3(o.normal((fa + fb) / 2.0));
        for w in p.windows(2) {
            let ([d0, y0], [d1, y1]) = (w[0], w[1]);
            let stepped = lod == Lod::Full && a.seats == Seats::Marble && y1 - y0 > STEP_M;
            let steps = if stepped {
                ((y1 - y0) / STEP_M).ceil() as usize
            } else {
                1
            };
            for s in 0..steps {
                let u0 = s as f32 / steps as f32;
                let u1 = (s + 1) as f32 / steps as f32;
                let (da, db) = (d0 + (d1 - d0) * u0, d0 + (d1 - d0) * u1);
                let (ya, yb) = (y0 + (y1 - y0) * u0, y0 + (y1 - y0) * u1);
                let quad = |b: &mut Builder, dp: f32, yp: f32, dq: f32, yq: f32| {
                    if (dp - dq).abs() < 1e-3 && (yp - yq).abs() < 1e-3 {
                        return;
                    }
                    face(
                        b,
                        &[
                            v3(o.at(fa, dp), yp),
                            v3(o.at(fb, dp), yp),
                            v3(o.at(fb, dq), yq),
                            v3(o.at(fa, dq), yq),
                        ],
                        inward + Vec3::Y,
                    );
                };
                if stepped {
                    quad(b, da, ya, da, yb);
                    quad(b, da, yb, db, yb);
                } else {
                    quad(b, da, ya, db, yb);
                }
            }
        }
        // The cut end where the seats stop short of the outer wall, down to the ground.
        if let (Some(&[d, y]), Some(&[d_full, _])) = (p.last(), a.cavea_m.last())
            && d > d_full + 0.1
        {
            face(
                m.part(RUBBLE),
                &[
                    v3(o.at(fa, d), 0.0),
                    v3(o.at(fb, d), 0.0),
                    v3(o.at(fb, d), y),
                    v3(o.at(fa, d), y),
                ],
                -inward,
            );
        }
    }
    // The radial walls standing proud of the stripped vaults.
    if a.seats == Seats::Stripped && lod != Lod::Far {
        let every = if lod == Lod::Full { 1 } else { 2 };
        for k in (0..n).step_by(every) {
            let f = k as f32 / n as f32;
            let p = profile(a, f + 0.5 / n as f32, k as u32);
            let tangent = (o.at(f + 1e-3, 0.0) - o.at(f - 1e-3, 0.0)).normalize_or_zero();
            let b = m.part(jitter(BRICK, k as u32, 10));
            for w in p.windows(2) {
                let ([d0, y0], [d1, y1]) = (w[0], w[1]);
                if (d0 - d1).abs() < 0.5 {
                    continue;
                }
                let (pa, pb) = (o.at(f, d0), o.at(f, d1));
                let poly = [v3(pa, 0.0), v3(pb, 0.0), v3(pb, y1 + 0.8), v3(pa, y0 + 0.8)];
                let off = out3(tangent) * 0.45;
                let fwd: Vec<Vec3> = poly.iter().map(|q| *q + off).collect();
                let bwd: Vec<Vec3> = poly.iter().map(|q| *q - off).collect();
                face(b, &fwd, out3(tangent));
                face(b, &bwd, -out3(tangent));
                face(b, &[bwd[3], bwd[2], fwd[2], fwd[3]], Vec3::Y);
            }
        }
    }
    // The podium: the arena's wall, up to the first seats.
    let podium = a.cavea_m[0][1];
    let colour = if a.seats == Seats::Marble {
        MARBLE
    } else {
        RUBBLE
    };
    let segs = match lod {
        Lod::Full => n,
        Lod::Mid => n / 2,
        Lod::Far => n / 4,
    };
    let d = a.arena_d();
    wall_run(
        m.part(colour),
        o,
        0.0,
        1.0,
        segs.max(8),
        d - 1.0,
        d,
        &|_| podium,
        false,
    );
}

/// The inner rings where a ruin lost the outer wall: arcaded walls standing ragged.
fn inner_rings(m: &mut Model, a: &Amphitheatre, o: &Oval, lod: Lod) {
    let n = a.bays;
    for (i, &[d, t]) in a.rings_m.iter().enumerate() {
        for k in 0..n {
            let (fa, fb) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            if a.stands((fa + fb) / 2.0) {
                continue;
            }
            let top = ruin_top(a, (fa + fb) / 2.0, i, k as u32);
            if top <= 0.0 {
                continue;
            }
            let b = m.part(WEATHERED);
            wall_run(b, o, fa, fb, 1, d, d + t, &|_| top, lod == Lod::Far);
            if lod != Lod::Far {
                let mut y = -FOOTING_M;
                for (s, &sh) in a.storeys_m[..a.storeys_m.len() - 1].iter().enumerate() {
                    let y1 = if s == 0 { sh } else { y + sh };
                    if y >= top {
                        break;
                    }
                    arch_bay(m, o, fa, fb, d, y, y1, top, WEATHERED, lod);
                    y = y1;
                }
            }
        }
    }
}

/// The buttresses at the standing wall's ends, from the outer face back to the inner ring.
fn buttresses(m: &mut Model, a: &Amphitheatre, o: &Oval, lod: Lod) {
    let n = a.bays as f32;
    let h = a.height();
    let depth = a.rings_m.last().map_or(a.wall_m * 3.0, |&[d, t]| d + t);
    for b in &a.buttresses {
        let (f0, f1) = (b.at_bay / n, (b.at_bay + b.bays) / n);
        let len = b.bays.abs();
        match b.style {
            Style::Sloped => {
                let top = move |f: f32| h * (1.0 - ((f - f0) / (f1 - f0)).clamp(0.0, 1.0)).max(0.0);
                wall_run(
                    m.part(BUTTRESS),
                    o,
                    f0,
                    f1,
                    (len * 3.0).ceil() as usize,
                    0.0,
                    depth,
                    &|f| top(f).max(0.3),
                    true,
                );
            }
            Style::Stepped => {
                let steps = len.ceil() as usize;
                for s in 0..steps {
                    let ua = s as f32 / steps as f32;
                    let ub = (s + 1) as f32 / steps as f32;
                    let (fa, fb) = (f0 + (f1 - f0) * ua, f0 + (f1 - f0) * ub);
                    let top = h * (1.0 - 0.28 * (s + 1) as f32).max(0.15);
                    wall_run(
                        m.part(BUTTRESS),
                        o,
                        fa,
                        fb,
                        1,
                        0.0,
                        depth,
                        &|_| top,
                        lod == Lod::Far,
                    );
                    if lod != Lod::Far {
                        let (lo, hi) = if fa < fb { (fa, fb) } else { (fb, fa) };
                        let mut y = -FOOTING_M;
                        for (k, &sh) in a.storeys_m[..a.storeys_m.len() - 1].iter().enumerate() {
                            let y1 = if k == 0 { sh } else { y + sh };
                            if y >= top {
                                break;
                            }
                            arch_bay(m, o, lo, hi, 0.0, y, y1, top, BUTTRESS, lod);
                            y = y1;
                        }
                    }
                }
            }
        }
    }
}

/// The arena: its floor, or the hypogeum's walls, and the Stations of the Cross.
fn arena(m: &mut Model, a: &Amphitheatre, o: &Oval, lod: Lod) {
    let d = a.arena_d();
    let segs = match lod {
        Lod::Full => 96,
        Lod::Mid => 48,
        Lod::Far => 24,
    };
    let ring: Vec<Vec2> = (0..segs).map(|i| o.at(i as f32 / segs as f32, d)).collect();
    let (colour, y) = match a.arena {
        Arena::Sand => (SAND, GROUND_TOP_M),
        Arena::Earth => (EARTH, 1.2),
        Arena::Hypogeum => (PIT, GROUND_TOP_M),
    };
    fan(m.part(colour), &ring, y);
    let half = Vec2::new(a.outer_m[0] - d, a.outer_m[1] - d);
    if a.arena == Arena::Hypogeum {
        hypogeum(m, a, o, half, lod);
        if let Some([x0, x1]) = a.floor_x_m {
            let deck: Vec<Vec2> = ring
                .iter()
                .map(|p| Vec2::new(p.x.clamp(x0, x1), p.y))
                .collect();
            let top = PIT_WALL_M + 0.2;
            fan(m.part(DECK), &deck, top);
            // Its edge over the open pit.
            for x in [x0, x1] {
                if x.abs() >= half.x - 0.5 {
                    continue;
                }
                let z = half.y * (1.0 - (x / half.x).powi(2)).max(0.0).sqrt();
                let side = if x == x0 { -Vec3::X } else { Vec3::X };
                face(
                    m.part(DECK),
                    &[
                        Vec3::new(x, 0.0, -z),
                        Vec3::new(x, 0.0, z),
                        Vec3::new(x, top, z),
                        Vec3::new(x, top, -z),
                    ],
                    side,
                );
            }
        }
    }
    if a.stations && lod != Lod::Far {
        stations(m, o, d, y, lod);
    }
}

/// A flat convex outline at the height `y`, facing up.
fn fan(b: &mut Builder, ring: &[Vec2], y: f32) {
    let c = ring.iter().copied().sum::<Vec2>() / ring.len() as f32;
    let mut pts = vec![v3(c, y)];
    pts.extend(ring.iter().map(|p| v3(*p, y)));
    let k = ring.len();
    let tris: Vec<[usize; 3]> = (0..k).map(|i| [0, 1 + (i + 1) % k, 1 + i]).collect();
    // Wound to face up whichever way the ring runs.
    let n = (pts[2] - pts[0]).cross(pts[1] - pts[0]);
    if n.y >= 0.0 {
        b.add(&pts, &tris);
    } else {
        let flipped: Vec<[usize; 3]> = tris.iter().map(|&[a, b, c]| [a, c, b]).collect();
        b.add(&pts, &flipped);
    }
}

/// The hypogeum: long walls either side of the central gallery, the rings round them and, close
/// up, the cross walls of the cells between.
fn hypogeum(m: &mut Model, a: &Amphitheatre, o: &Oval, half: Vec2, lod: Lod) {
    let b = m.part(jitter(BRICK, 3, 8));
    let reach = |z: f32, inset: f32| {
        let (ax, az) = (half.x - inset, half.y - inset);
        if z.abs() >= az {
            0.0
        } else {
            ax * (1.0 - (z / az).powi(2)).sqrt()
        }
    };
    let rows = ((half.y - 4.0) / PIT_ROW_M).floor() as i32;
    let mut lines = Vec::new();
    for r in 0..=rows {
        let z = 1.6 + PIT_ROW_M * r as f32;
        for z in [z, -z] {
            let x = reach(z, 4.0);
            if x > 2.0 {
                block(
                    b,
                    Vec3::new(-x, -FOOTING_M, z - PIT_THICK_M / 2.0),
                    Vec3::new(x, PIT_WALL_M, z + PIT_THICK_M / 2.0),
                );
                lines.push(z);
            }
        }
    }
    let segs = match lod {
        Lod::Full => a.bays,
        _ => a.bays / 2,
    };
    let d = a.arena_d();
    for inset in [3.0, 0.5] {
        wall_run(
            b,
            o,
            0.0,
            1.0,
            segs,
            d + inset,
            d + inset + PIT_THICK_M,
            &|_| PIT_WALL_M,
            true,
        );
    }
    if lod == Lod::Full {
        lines.sort_by(f32::total_cmp);
        for w in lines.windows(2) {
            let (z0, z1) = (w[0], w[1]);
            if z1 - z0 > PIT_ROW_M + 0.5 {
                continue;
            }
            let x = reach(z0.abs().max(z1.abs()), 4.0);
            let mut cx = -x + 4.5;
            while cx < x - 1.0 {
                block(
                    b,
                    Vec3::new(cx - PIT_THICK_M / 2.0, -FOOTING_M, z0),
                    Vec3::new(cx + PIT_THICK_M / 2.0, PIT_WALL_M - 0.4, z1),
                );
                cx += 4.5;
            }
        }
    }
}

/// The fourteen Stations of the Cross round the arena's edge, and the cross at its middle.
fn stations(m: &mut Model, o: &Oval, d: f32, y: f32, lod: Lod) {
    for i in 0..14 {
        let f = (i as f32 + 0.5) / 14.0;
        let c = o.at(f, d + 2.5);
        let n = o.normal(f);
        let t = Vec2::new(-n.y, n.x);
        let (w, dp, h) = (1.4, 0.9, 3.2);
        let corners = [
            c - t * w - n * dp,
            c + t * w - n * dp,
            c + t * w + n * dp,
            c - t * w + n * dp,
        ];
        prism(m.part(MARBLE), &corners, y, y + h, false);
        if lod == Lod::Full {
            let ridge = [c - t * w, c + t * w];
            let tiles = m.part(TILES);
            let top = y + h + 1.0;
            face(
                tiles,
                &[
                    v3(corners[0], y + h),
                    v3(corners[1], y + h),
                    v3(ridge[1], top),
                    v3(ridge[0], top),
                ],
                -out3(n) + Vec3::Y,
            );
            face(
                tiles,
                &[
                    v3(corners[3], y + h),
                    v3(corners[2], y + h),
                    v3(ridge[1], top),
                    v3(ridge[0], top),
                ],
                out3(n) + Vec3::Y,
            );
        }
    }
    // The cross on its stepped base.
    let b = m.part(MARBLE);
    for (s, r) in [(0.0f32, 3.0f32), (0.6, 2.2), (1.2, 1.4)] {
        block(
            b,
            Vec3::new(-r, y + s - 0.5, -r),
            Vec3::new(r, y + s + 0.6, r),
        );
    }
    let wood = m.part(MAST);
    block(
        wood,
        Vec3::new(-0.2, y + 1.8, -0.2),
        Vec3::new(0.2, y + 8.0, 0.2),
    );
    block(
        wood,
        Vec3::new(-0.2, y + 6.2, -1.4),
        Vec3::new(0.2, y + 6.6, 1.4),
    );
}

/// The portico over the top seats: its tiled roof sloping in from the attic and, close up,
/// its columns.
fn portico(m: &mut Model, a: &Amphitheatre, o: &Oval, lod: Lod) {
    let Some(&[d_top, y_top]) = a.cavea_m.last() else {
        return;
    };
    let front = a.cavea_m[a.cavea_m.len() - 2][0];
    let h = a.height();
    let (y_back, y_front) = (h - 2.5, y_top + 3.5);
    let n = a.bays;
    let per = if lod == Lod::Full { 1 } else { 2 };
    for k in (0..n).step_by(per) {
        let (fa, fb) = (k as f32 / n as f32, ((k + per).min(n)) as f32 / n as f32);
        let q = [
            v3(o.at(fa, d_top), y_back),
            v3(o.at(fb, d_top), y_back),
            v3(o.at(fb, front), y_front),
            v3(o.at(fa, front), y_front),
        ];
        let tiles = m.part(TILES);
        tiles.add(&q, &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]]);
        if lod == Lod::Full {
            let c = o.at(fa, front);
            m.part(TRAVERTINE).prism(v3(c, y_top), v3(c, y_front), 0.35);
        }
    }
}

/// Colliders: the outer wall and the inner rings bay by bay, and the seats in three bands; the
/// arena stays open.
fn colliders(m: &mut Model, a: &Amphitheatre, o: &Oval) {
    let n = a.bays;
    let boxed = |m: &mut Model, pts: &[Vec2], y0: f32, y1: f32| {
        let lo = pts.iter().copied().reduce(Vec2::min).expect("points");
        let hi = pts.iter().copied().reduce(Vec2::max).expect("points");
        let (lo3, hi3) = (Vec3::new(lo.x, y0, lo.y), Vec3::new(hi.x, y1, hi.y));
        m.collide((lo3 + hi3) / 2.0, hi3 - lo3);
    };
    for k in 0..n {
        let (fa, fb) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        let f = (fa + fb) / 2.0;
        if a.stands(f) {
            let pts = [
                o.at(fa, 0.0),
                o.at(fb, 0.0),
                o.at(fa, a.wall_m),
                o.at(fb, a.wall_m),
            ];
            boxed(m, &pts, 0.0, a.height());
        }
        if !a.stands(f) {
            for (i, &[d, t]) in a.rings_m.iter().enumerate() {
                let top = ruin_top(a, f, i, k as u32);
                if top > 0.0 {
                    let pts = [o.at(fa, d), o.at(fb, d), o.at(fa, d + t), o.at(fb, d + t)];
                    boxed(m, &pts, 0.0, top);
                }
            }
        }
    }
    // The seats in three bands, two bays to a box.
    for k in (0..n).step_by(2) {
        let (fa, fb) = (k as f32 / n as f32, ((k + 2).min(n)) as f32 / n as f32);
        let p = profile(a, (fa + fb) / 2.0, k as u32);
        let (d_in, d_out) = (p[0][0], p.last().expect("profile")[0]);
        for band in 0..3 {
            let (u0, u1) = (band as f32 / 3.0, (band + 1) as f32 / 3.0);
            let (da, db) = (d_in + (d_out - d_in) * u0, d_in + (d_out - d_in) * u1);
            let top = p
                .iter()
                .filter(|q| q[0] <= da + 0.01 && q[0] >= db - 0.01)
                .map(|q| q[1])
                .fold(height_at(&p, db), f32::max);
            if top > 0.5 {
                let pts = [o.at(fa, da), o.at(fb, da), o.at(fa, db), o.at(fb, db)];
                boxed(m, &pts, 0.0, top);
            }
        }
    }
}

/// The seats' height at `d` along a profile (running out from the arena), between its points.
fn height_at(p: &[[f32; 2]], d: f32) -> f32 {
    for w in p.windows(2) {
        let ([d0, y0], [d1, y1]) = (w[0], w[1]);
        if d <= d0 && d >= d1 {
            let span = d0 - d1;
            return if span < 1e-3 {
                y0.max(y1)
            } else {
                y0 + (y1 - y0) * (d0 - d) / span
            };
        }
    }
    p.last().map_or(0.0, |q| q[1])
}

/// The amphitheatre for `params` (module docs), or `None` if they don't describe one.
pub fn colosseum(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let a = Amphitheatre::from_params(params)?;
    let o = Oval::new(Vec2::from(a.outer_m));
    let mut m = Model::default();
    let standing = runs(a.bays, |f| a.stands(f));
    for [f0, f1] in &standing {
        outer_wall(&mut m, &a, &o, *f0, *f1, lod);
    }
    cavea(&mut m, &a, &o, lod);
    if a.standing.is_some() {
        inner_rings(&mut m, &a, &o, lod);
    }
    if a.seats == Seats::Marble && lod != Lod::Far {
        portico(&mut m, &a, &o, lod);
    }
    buttresses(&mut m, &a, &o, lod);
    arena(&mut m, &a, &o, lod);
    colliders(&mut m, &a, &o);
    Some(m)
}

#[cfg(test)]
#[path = "colosseum_tests.rs"]
mod tests;
