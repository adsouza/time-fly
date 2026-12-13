//! Steel arch bridges (landmark plan D5 "Engineering", Task 18): a two-hinged arch of two
//! trusses, deep at the bearings and shallow at the crown, with the deck hung from its bottom
//! chord where the arch rises over the road and carried on posts where it dips below; granite
//! pylons at each end, pierced at deck level by arched openings for the outer lanes; and
//! approach spans on granite piers running down to the streets (`arch_bridge`, the Sydney
//! Harbour Bridge).
//!
//! Model space as [`super::models`]: `+x` along the bridge from its first end to its second
//! (the entry's yaw), `+z` across, `+y` up from the water (the entry's fixed ground height).
//! Parameters are measured from the arch's centre; the model is centred on its whole length,
//! approaches included, as the suspension bridges are.
//!
//! A stage can show the bridge being built: the pylons risen to a share of their height, the
//! approach spans as bare piers, each half-arch built out to a share of its length from its
//! bearing (held back by tie-back cables, a creeper crane on its tip), and the deck not yet
//! hung.

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::bridges::{list, pair, ribbon, samples};
use super::models::{Lod, Model, num, text};
use super::parts::{block, face, slab, wire};
use crate::geometry::Builder;

/// The arch's, deck's and approach spans' paint: the bridge's grey.
pub(super) const BRIDGE_GREY: [u8; 3] = [128, 132, 134];
/// "Hell Gate Red", the Hell Gate Bridge's paint from its 1990s repainting.
const HELL_GATE_RED: [u8; 3] = [124, 44, 40];
/// The pylons', piers' and abutments' Moruya granite.
const GRANITE: [u8; 3] = [186, 177, 160];
/// The shadow inside a pylon's opening seen from far off.
const GRANITE_SHADOW: [u8; 3] = [70, 66, 60];
/// The roadways' surface.
const ROAD: [u8; 3] = [74, 74, 76];
/// The ballast under rail and tram tracks, and the rails.
const BALLAST: [u8; 3] = [108, 96, 84];
const RAILS: [u8; 3] = [58, 56, 54];
/// The creeper cranes riding the half-arches.
const CRANE: [u8; 3] = [64, 62, 60];

/// How far (m) the pylons, piers and skewbacks reach below the base, so that none floats over
/// a harbour bed or a street lower than the model assumes.
const FOOTING_M: f32 = 15.0;
/// The approach spans' depth (m) from the road to their underside.
const APPROACH_DEPTH_M: f32 = 6.0;
/// The approach piers' thickness along the bridge (m).
const PIER_M: f32 = 6.0;
/// A pylon's opening at deck level: its sides spring this high (m) over the road, its walls
/// either side are this thick (m), and its round head is in this many straight pieces a side.
const OPENING_M: f32 = 9.0;
const OPENING_WALL_M: f32 = 1.2;
const OPENING_PIECES: usize = 4;
/// A pylon's cornice and stepped top: the cornice's depth and overhang, the top tier's
/// height and inset (m).
const CORNICE_M: f32 = 1.5;
const CORNICE_OUT_M: f32 = 0.6;
const TOP_TIER_M: f32 = 4.5;
const TOP_INSET_M: f32 = 1.2;
/// The skewbacks under the bearings reach this far (m) in front of them and this high (m)
/// above them.
const SKEWBACK_M: Vec2 = Vec2::new(6.0, 3.0);
/// The deck and the approaches are cut into pieces of at most this length (m).
const SEGMENT_M: f32 = 10.0;
/// The deck's collider pieces are at most this long (m), and rise this far (m) over the road
/// for the parapets.
const DECK_COLLIDER_M: f32 = 50.0;
const PARAPET_M: f32 = 1.2;
/// A creeper crane's size (m): along the arch, high, and how far past the trusses it reaches
/// across; and its jib's length.
const CRANE_M: Vec3 = Vec3::new(14.0, 9.0, 2.0);
const JIB_M: f32 = 30.0;
/// The rails' gauge (m), each rail's width, and the two tracks' centres in from the lane's
/// middle.
const GAUGE_M: f32 = 1.435;
const RAIL_W_M: f32 = 0.25;
const TRACK_OFFSET_M: f32 = 2.0;

/// What an outer lane (outside the trusses) carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lane {
    Rail,
    Tram,
    Road,
}

impl Lane {
    fn parse(s: &str) -> Option<Lane> {
        match s {
            "rail" => Some(Lane::Rail),
            "tram" => Some(Lane::Tram),
            "road" => Some(Lane::Road),
            _ => None,
        }
    }
}

/// One arch bridge's dimensions (m, from the arch's centre) and its stage.
#[derive(Clone, Debug)]
struct Arch {
    /// The steel's paint.
    paint: [u8; 3],
    /// Half the span between the bearing pins.
    half: f32,
    /// The pins' height above the base.
    bearing: f32,
    /// The bottom and top chords' heights at the crown.
    bottom_crown: f32,
    top_crown: f32,
    /// The truss's depth at the bearings.
    end_depth: f32,
    /// The two trusses' planes across.
    trusses: [f32; 2],
    panels: usize,
    /// The chords' width across and depth.
    chord: Vec2,
    deck_w: f32,
    /// The road's surface over the arch span, above the base.
    road: f32,
    deck_depth: f32,
    /// Each pylon pair's centre along, from the arch's centre.
    pylon_x: f32,
    /// A pylon's size along, across and its height.
    pylon: Vec3,
    /// Each pylon's centre across, either side.
    pylon_z: f32,
    /// The streets at the two ends, from the arch's centre, and their heights above the base.
    ends: [f32; 2],
    street: [f32; 2],
    /// The approach spans each side.
    spans: [usize; 2],
    /// What the outer lanes carry, on the `-z` side and the `+z` side.
    outer: [Lane; 2],
    /// The share of each half-arch built out from its bearing.
    built: f32,
    /// Whether the deck over the arch span is hung, and the approach spans' decks laid.
    deck: bool,
    approach_decks: bool,
    /// The share of the pylons' height over the road that is built.
    pylon_share: f32,
    /// Added to every `x` so the model centres on its whole length.
    shift: f32,
}

fn share(params: &Map<String, Value>, key: &str) -> Option<f32> {
    match params.get(key) {
        None => Some(1.0),
        Some(v) => {
            let s = v.as_f64()? as f32;
            (0.0..=1.0).contains(&s).then_some(s)
        }
    }
}

fn yes(params: &Map<String, Value>, key: &str) -> Option<bool> {
    match params.get(key) {
        None => Some(true),
        Some(v) => v.as_bool(),
    }
}

// Track samples use the very same camber, model shift and approach grades
// as the mesh. Parse the injected parameters just once per railway build.
pub(crate) fn rail_profile(params: &Map<String, Value>) -> Option<impl Fn(f32) -> f32 + use<>> {
    let bridge = Arch::from_params(params)?;
    Some(move |x| bridge.road_at(x - bridge.shift))
}

impl Arch {
    fn from_params(params: &Map<String, Value>) -> Option<Arch> {
        let arch = list(params, "arch_m")?;
        let &[bearing, bottom_crown, top_crown, end_depth] = arch.as_slice() else {
            return None;
        };
        let pylon = list(params, "pylon_m")?;
        let &[pl, pw, ph] = pylon.as_slice() else {
            return None;
        };
        let spans = pair(params, "approach_spans")?;
        let outer = match params.get("outer_lanes") {
            None => [Lane::Rail, Lane::Road],
            Some(v) => {
                let a = v.as_array()?;
                let [l, r] = a.as_slice() else { return None };
                [Lane::parse(l.as_str()?)?, Lane::parse(r.as_str()?)?]
            }
        };
        let a = Arch {
            paint: match text(params, "paint") {
                None | Some("grey") => BRIDGE_GREY,
                Some("hell_gate_red") => HELL_GATE_RED,
                _ => return None,
            },
            half: num(params, "span_m")? / 2.0,
            bearing,
            bottom_crown,
            top_crown,
            end_depth,
            trusses: pair(params, "trusses_z")?,
            panels: num(params, "panels")? as usize,
            chord: Vec2::from(pair(params, "chord_m")?),
            deck_w: num(params, "deck_width_m")?,
            road: num(params, "road_m")?,
            deck_depth: num(params, "deck_depth_m")?,
            pylon_x: num(params, "pylon_x_m")?,
            pylon: Vec3::new(pl, pw, ph),
            pylon_z: num(params, "pylon_z_m")?,
            ends: pair(params, "ends_m")?,
            street: pair(params, "approach_end_m").unwrap_or([35.0, 45.0]),
            spans: [spans[0] as usize, spans[1] as usize],
            outer,
            built: share(params, "arch_built")?,
            deck: yes(params, "deck")?,
            approach_decks: match text(params, "approaches") {
                None | Some("decks") => true,
                Some("piers") => false,
                _ => return None,
            },
            pylon_share: share(params, "pylons_built")?,
            shift: 0.0,
        };
        let hw = a.deck_w / 2.0;
        let [z0, z1] = a.trusses;
        let valid = [
            a.half,
            a.chord.x,
            a.chord.y,
            a.deck_w,
            a.deck_depth,
            pl,
            pw,
            ph,
            end_depth,
        ]
        .iter()
        .all(|v| v.is_finite() && *v > 0.0)
            && (4..=80).contains(&a.panels)
            && a.panels.is_multiple_of(2)
            && bearing >= 0.0
            && bearing + end_depth < top_crown
            && bottom_crown + a.chord.y < top_crown
            // The road passes under the crown, and over the bearings.
            && a.road + PARAPET_M + a.chord.y < bottom_crown
            && a.road - a.deck_depth > bearing + SKEWBACK_M.y
            && z0 < 0.0
            && z1 > 0.0
            && -z0 + a.chord.x / 2.0 < hw
            && z1 + a.chord.x / 2.0 < hw
            // The pylons stand behind the bearings, outside the trusses, and over the opening.
            && a.pylon_x - pl / 2.0 > a.half
            && a.pylon_z - pw / 2.0 > z1.max(-z0)
            && pw > 2.0 * OPENING_WALL_M + 2.0
            && a.road + a.opening_top() + CORNICE_M + TOP_TIER_M < ph
            && a.ends.iter().all(|e| *e > a.pylon_x + pl / 2.0 + PIER_M)
            && spans.iter().all(|s| (1.0..=20.0).contains(s));
        if !valid {
            return None;
        }
        let mut a = a;
        a.shift = (a.ends[0] - a.ends[1]) / 2.0;
        Some(a)
    }

    /// How far along the bottom chord's parabola `x` lies: 1 at the crown, 0 at the bearings.
    fn rise(&self, x: f32) -> f32 {
        let u = x / self.half;
        1.0 - u * u
    }

    fn bottom(&self, x: f32) -> f32 {
        self.bearing + (self.bottom_crown - self.bearing) * self.rise(x)
    }

    fn top(&self, x: f32) -> f32 {
        let end = self.bearing + self.end_depth;
        end + (self.top_crown - end) * self.rise(x)
    }

    /// The panel points along the arch, bearing to bearing.
    fn panel_xs(&self) -> Vec<f32> {
        (0..=self.panels)
            .map(|i| -self.half + 2.0 * self.half * i as f32 / self.panels as f32)
            .collect()
    }

    /// Whether the panel from `x0` to `x1` is built out from its bearing.
    fn panel_built(&self, x0: f32, x1: f32) -> bool {
        let reach = self.built * self.half;
        x1 <= -self.half + reach + 1e-3 || x0 >= self.half - reach - 1e-3
    }

    /// The pylons' inner and outer faces along, from the arch's centre.
    fn pylon_faces(&self) -> (f32, f32) {
        (
            self.pylon_x - self.pylon.x / 2.0,
            self.pylon_x + self.pylon.x / 2.0,
        )
    }

    /// The street ends along, from the arch's centre.
    fn ends_x(&self) -> [f32; 2] {
        [-self.ends[0], self.ends[1]]
    }

    /// The road's surface at `x`: level over the arch span and through the pylons, then
    /// running straight down (or up) to the streets.
    fn road_at(&self, x: f32) -> f32 {
        let (_, outer) = self.pylon_faces();
        if x.abs() <= outer {
            return self.road;
        }
        let side = usize::from(x > 0.0);
        let t = (x.abs() - outer) / (self.ends[side] - outer);
        self.road + (self.street[side] - self.road) * t.min(1.0)
    }

    /// The pylon opening's half-width (the radius of its head), its centre across from the
    /// pylon's centre, and its head's top above the road.
    fn opening(&self) -> (f32, f32) {
        let r = (self.pylon.y - 2.0 * OPENING_WALL_M) / 2.0;
        (r, OPENING_M + r)
    }

    fn opening_top(&self) -> f32 {
        self.opening().1 + 1.0
    }

    /// How high the pylons stand at this stage.
    fn pylon_top(&self) -> f32 {
        self.road + self.pylon_share * (self.pylon.z - self.road)
    }

    /// The approach piers' places along, from the arch's centre.
    fn piers_x(&self) -> Vec<f32> {
        let (_, outer) = self.pylon_faces();
        let mut out = Vec::new();
        for (side, dir) in [(0, -1.0f32), (1, 1.0)] {
            let n = self.spans[side];
            for k in 1..n {
                out.push(dir * (outer + (self.ends[side] - outer) * k as f32 / n as f32));
            }
        }
        out
    }
}

/// A chord piece in the truss plane `z` from `p0` to `p1` (`(x, y)`), `size` wide across and
/// deep: its top, underside and sides.
fn chord_piece(b: &mut Builder, p0: Vec2, p1: Vec2, z: f32, size: Vec2) {
    let (zl, zr) = (z - size.x / 2.0, z + size.x / 2.0);
    let h = size.y / 2.0;
    let v = |p: Vec2, dy: f32, z: f32| Vec3::new(p.x, p.y + dy, z);
    face(
        b,
        &[v(p0, h, zl), v(p1, h, zl), v(p1, h, zr), v(p0, h, zr)],
        Vec3::Y,
    );
    face(
        b,
        &[v(p0, -h, zl), v(p1, -h, zl), v(p1, -h, zr), v(p0, -h, zr)],
        Vec3::NEG_Y,
    );
    face(
        b,
        &[v(p0, -h, zl), v(p1, -h, zl), v(p1, h, zl), v(p0, h, zl)],
        Vec3::NEG_Z,
    );
    face(
        b,
        &[v(p0, -h, zr), v(p1, -h, zr), v(p1, h, zr), v(p0, h, zr)],
        Vec3::Z,
    );
}

/// An arch bridge: `span_m` (between the bearing pins), `arch_m` `[bearing height, bottom
/// chord at the crown, top chord at the crown, truss depth at the bearings]`, `trusses_z`
/// (the two trusses' planes across), `panels` (even), `chord_m` `[width, depth]`,
/// `deck_width_m`, `road_m` (the road over the arch span), `deck_depth_m`, `pylon_x_m` (each
/// pylon pair's centre from the arch's centre), `pylon_m` `[along, across, height]`,
/// `pylon_z_m` (each pylon's centre across), `ends_m` (from the arch's centre to the streets,
/// first end then second), `approach_spans` `[first, second]`, `approach_end_m` (the streets'
/// heights; the shell sets them from the drawn ground) and `outer_lanes` (`rail`, `tram` or
/// `road`, on the `-z` and `+z` sides). For a bridge being built: `arch_built` (the share of
/// each half-arch built out), `deck` (false while the deck is not hung), `approaches`
/// (`decks`, or `piers` before the spans are laid) and `pylons_built` (the share of the
/// pylons' height over the road). `paint` is `grey` (the default) or `hell_gate_red`.
pub fn arch_bridge(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let a = Arch::from_params(params)?;
    let mut m = Model::default();
    arch(&mut m, &a, lod);
    pylons(&mut m, &a, lod);
    decks(&mut m, &a, lod);
    colliders(&mut m, &a);
    Some(m)
}

fn arch(m: &mut Model, a: &Arch, lod: Lod) {
    let s = a.shift;
    let xs = a.panel_xs();
    let paint = m.part(a.paint);
    let (web_r, brace_r) = match lod {
        Lod::Full => (0.45, 0.35),
        Lod::Mid => (0.6, 0.5),
        Lod::Far => (1.2, 0.0),
    };
    let point = |x: f32, y: f32, z: f32| Vec3::new(x + s, y, z);
    for &z in &a.trusses {
        for (i, w) in xs.windows(2).enumerate() {
            let (x0, x1) = (w[0], w[1]);
            if !a.panel_built(x0, x1) {
                continue;
            }
            for f in [Arch::bottom, Arch::top] {
                chord_piece(
                    paint,
                    Vec2::new(x0 + s, f(a, x0)),
                    Vec2::new(x1 + s, f(a, x1)),
                    z,
                    a.chord,
                );
            }
            // The verticals at the panel's outer point (the end post at a bearing) and, past
            // the crown, at its inner one.
            let outer_first = (x0 + x1) / 2.0 < 0.0;
            let mut posts = vec![if outer_first { x0 } else { x1 }];
            let crown = i + 1 == a.panels / 2 || i == a.panels / 2;
            if crown && outer_first {
                posts.push(x1);
            }
            for x in posts {
                let h = a.chord.y / 2.0;
                wire(
                    paint,
                    point(x, a.bottom(x) + h, z),
                    point(x, a.top(x) - h, z),
                    web_r,
                );
            }
            if lod == Lod::Far {
                continue;
            }
            // The diagonal, falling from the outer top towards the crown.
            let (from, to) = if outer_first { (x0, x1) } else { (x1, x0) };
            wire(
                paint,
                point(from, a.top(from), z),
                point(to, a.bottom(to), z),
                web_r,
            );
        }
    }
    // The bracing between the trusses: a strut across the top chords at each panel point,
    // and at full detail crossed diagonals over the top chords and under the bottom chords
    // where they clear the deck.
    let [z0, z1] = a.trusses;
    let clear = |x: f32| {
        a.bottom(x) - a.chord.y > a.road + OPENING_M
            || a.bottom(x) + a.chord.y < a.road - a.deck_depth
    };
    if lod != Lod::Far {
        for w in xs.windows(2) {
            let (x0, x1) = (w[0], w[1]);
            if !a.panel_built(x0, x1) {
                continue;
            }
            for x in [x0, x1] {
                wire(
                    paint,
                    point(x, a.top(x), z0),
                    point(x, a.top(x), z1),
                    brace_r,
                );
            }
            if lod != Lod::Full {
                continue;
            }
            for (za, zb) in [(z0, z1), (z1, z0)] {
                wire(
                    paint,
                    point(x0, a.top(x0), za),
                    point(x1, a.top(x1), zb),
                    brace_r,
                );
                if clear(x0) && clear(x1) {
                    wire(
                        paint,
                        point(x0, a.bottom(x0), za),
                        point(x1, a.bottom(x1), zb),
                        brace_r,
                    );
                }
            }
        }
    }
    // The hangers from the bottom chord down to the deck, and the posts up from it to the
    // deck where the arch dips below.
    if a.deck && lod != Lod::Far {
        for (x0, x1) in hangers(a) {
            for &z in &a.trusses {
                wire(paint, point(x0, x1.0, z), point(x0, x1.1, z), web_r * 0.8);
            }
        }
    }
    // While the arch is open: the tie-back cables holding each half to its pylon's base, and
    // a creeper crane on each half's tip.
    if a.built > 0.0 && a.built < 1.0 {
        let tip = xs
            .windows(2)
            .rev()
            .find(|w| w[1] <= 0.0 && a.panel_built(w[0], w[1]))
            .map(|w| w[1]);
        let (inner, _) = a.pylon_faces();
        let base_top = a.road - a.deck_depth;
        let cables = m.part(a.paint);
        for dir in [-1.0f32, 1.0] {
            let end = dir * a.half;
            for &z in &a.trusses {
                for dz in [-0.6f32, 0.6] {
                    wire(
                        cables,
                        point(end, a.top(end), z + dz),
                        point(dir * inner, base_top, z + dz),
                        0.35,
                    );
                }
            }
        }
        if let Some(t) = tip {
            let crane = m.part(CRANE);
            for x in [t, -t] {
                let inward = -x.signum();
                let y = a.top(x) + a.chord.y / 2.0;
                let back = x - inward * CRANE_M.x;
                block(
                    crane,
                    Vec3::new(back.min(x) + s, y, z0 - CRANE_M.z),
                    Vec3::new(back.max(x) + s, y + CRANE_M.y, z1 + CRANE_M.z),
                );
                wire(
                    crane,
                    point(x, y + CRANE_M.y, 0.0),
                    point(x + inward * JIB_M, y + CRANE_M.y + 0.4 * JIB_M, 0.0),
                    0.5,
                );
            }
        }
    }
}

/// The hangers and posts between the arch and the deck: each one's place along and its
/// bottom and top heights, at the panel points where the bottom chord is well clear of the
/// deck.
fn hangers(a: &Arch) -> Vec<(f32, (f32, f32))> {
    let xs = a.panel_xs();
    let mut out = Vec::new();
    for (i, &x) in xs.iter().enumerate().skip(1).take(a.panels - 1) {
        let built = xs[i - 1..=i + 1]
            .windows(2)
            .any(|p| a.panel_built(p[0], p[1]));
        if !built {
            continue;
        }
        let b = a.bottom(x);
        let h = a.chord.y / 2.0;
        if b - h > a.road + 1.0 {
            out.push((x, (a.road, b - h)));
        } else if b + h < a.road - a.deck_depth - 1.0 {
            out.push((x, (b + h, a.road - a.deck_depth)));
        }
    }
    out
}

/// A pylon's solid pieces over the road as boxes `(lo, hi)` (the walls beside its opening,
/// the body over it, the cornice and the stepped top), cut at the stage's height; `x` and `z`
/// are its centre, `x` already shifted.
fn pylon_boxes(a: &Arch, x: f32, z: f32) -> Vec<(Vec3, Vec3)> {
    let half = Vec2::new(a.pylon.x, a.pylon.y) / 2.0;
    let (r, head) = a.opening();
    let (road, h, top) = (a.road, a.pylon.z, a.pylon_top());
    let over = road + head + 1.0;
    let cornice = h - TOP_TIER_M - CORNICE_M;
    let mut out = vec![
        // The walls either side of the opening, up to its head.
        (
            Vec3::new(x - half.x, road, z - half.y),
            Vec3::new(x + half.x, over, z - r),
        ),
        (
            Vec3::new(x - half.x, road, z + r),
            Vec3::new(x + half.x, over, z + half.y),
        ),
        (
            Vec3::new(x - half.x, over, z - half.y),
            Vec3::new(x + half.x, cornice, z + half.y),
        ),
        (
            Vec3::new(
                x - half.x - CORNICE_OUT_M,
                cornice,
                z - half.y - CORNICE_OUT_M,
            ),
            Vec3::new(
                x + half.x + CORNICE_OUT_M,
                cornice + CORNICE_M,
                z + half.y + CORNICE_OUT_M,
            ),
        ),
        (
            Vec3::new(
                x - half.x + TOP_INSET_M,
                cornice + CORNICE_M,
                z - half.y + TOP_INSET_M,
            ),
            Vec3::new(x + half.x - TOP_INSET_M, h, z + half.y - TOP_INSET_M),
        ),
    ];
    out.retain_mut(|(lo, hi)| {
        hi.y = hi.y.min(top);
        hi.y > lo.y + 0.1
    });
    out
}

/// A pylon pair's bases under the deck and the skewbacks in front of them under the
/// bearings, as boxes `(lo, hi)`; `dir` is the end's side.
fn base_boxes(a: &Arch, dir: f32) -> Vec<(Vec3, Vec3)> {
    let s = a.shift;
    let (inner, outer) = a.pylon_faces();
    let w = a.pylon.y / 2.0;
    let under = a.road - a.deck_depth;
    let zl = a.trusses[1].max(-a.trusses[0]) - SKEWBACK_M.x / 2.0;
    let mut out = Vec::new();
    for side in [-1.0f32, 1.0] {
        let (z_in, z_out) = (side * (a.pylon_z - w), side * (a.pylon_z + w));
        let (xa, xb) = (dir * inner + s, dir * outer + s);
        out.push((
            Vec3::new(xa.min(xb), -FOOTING_M, z_in.min(z_out)),
            Vec3::new(xa.max(xb), under, z_in.max(z_out)),
        ));
        let (xa, xb) = (dir * (a.half - SKEWBACK_M.x) + s, dir * inner + s);
        let (za, zb) = (side * zl, z_out);
        out.push((
            Vec3::new(xa.min(xb), -FOOTING_M, za.min(zb)),
            Vec3::new(xa.max(xb), a.bearing + SKEWBACK_M.y, za.max(zb)),
        ));
    }
    out
}

fn pylons(m: &mut Model, a: &Arch, lod: Lod) {
    let s = a.shift;
    let g = m.part(GRANITE);
    for dir in [-1.0f32, 1.0] {
        for (lo, hi) in base_boxes(a, dir) {
            block(g, lo, hi);
        }
    }
    let (r, head) = a.opening();
    let spring = a.road + OPENING_M;
    let over = a.road + head + 1.0;
    let top = a.pylon_top();
    let half = Vec2::new(a.pylon.x, a.pylon.y) / 2.0;
    for dir in [-1.0f32, 1.0] {
        let x = dir * a.pylon_x + s;
        for side in [-1.0f32, 1.0] {
            let z = side * a.pylon_z;
            if lod == Lod::Far {
                if top > a.road + 0.1 {
                    block(
                        m.part(GRANITE),
                        Vec3::new(x - half.x, a.road, z - half.y),
                        Vec3::new(x + half.x, top, z + half.y),
                    );
                    let shade = m.part(GRANITE_SHADOW);
                    let head_top = (a.road + head).min(top);
                    for (fx, out) in [(x - half.x - 0.05, -1.0), (x + half.x + 0.05, 1.0)] {
                        face(
                            shade,
                            &[
                                Vec3::new(fx, a.road, z - r),
                                Vec3::new(fx, a.road, z + r),
                                Vec3::new(fx, head_top, z + r),
                                Vec3::new(fx, head_top, z - r),
                            ],
                            Vec3::new(out, 0.0, 0.0),
                        );
                    }
                }
                continue;
            }
            let g = m.part(GRANITE);
            for (lo, hi) in pylon_boxes(a, x, z) {
                block(g, lo, hi);
            }
            // The opening's round head, each quarter in a few straight pieces.
            if top < over {
                continue;
            }
            let arc: Vec<Vec2> = (0..=2 * OPENING_PIECES)
                .map(|k| {
                    let t = std::f32::consts::PI * k as f32 / (2 * OPENING_PIECES) as f32;
                    Vec2::new(z - r * t.cos(), spring + r * t.sin())
                })
                .collect();
            for seg in arc.windows(2) {
                slab(
                    g,
                    x - half.x,
                    x + half.x,
                    &[
                        seg[0],
                        seg[1],
                        Vec2::new(seg[1].x, over),
                        Vec2::new(seg[0].x, over),
                    ],
                );
            }
        }
    }
}

/// The deck pieces drawn at this stage, along from the arch's centre: the hung deck between
/// the pylons, and each approach from the pylons' inner faces to its street.
fn deck_runs(a: &Arch) -> Vec<(f32, f32, f32)> {
    let (inner, _) = a.pylon_faces();
    let [e0, e1] = a.ends_x();
    let mut out = Vec::new();
    if a.approach_decks {
        out.push((e0, -inner, APPROACH_DEPTH_M));
    }
    if a.deck {
        out.push((-inner, inner, a.deck_depth));
    }
    if a.approach_decks {
        out.push((inner, e1, APPROACH_DEPTH_M));
    }
    out
}

fn decks(m: &mut Model, a: &Arch, lod: Lod) {
    let s = a.shift;
    let hw = a.deck_w / 2.0;
    let road = |x: f32| a.road_at(x - s);
    for (from, to, depth) in deck_runs(a) {
        let xs: Vec<f32> = samples(from, to, SEGMENT_M).iter().map(|x| x + s).collect();
        ribbon(m.part(a.paint), &xs, 0.0, hw, road, |x| road(x) - depth);
        // The road's surface: the roadway between the trusses, and the outer lanes.
        let inner = a.trusses[1].max(-a.trusses[0]) - a.chord.x / 2.0;
        let strip = |b: &mut Builder, z0: f32, z1: f32, lift: f32| {
            for w in xs.windows(2) {
                let (x0, x1) = (w[0], w[1]);
                face(
                    b,
                    &[
                        Vec3::new(x0, road(x0) + lift, z0),
                        Vec3::new(x1, road(x1) + lift, z0),
                        Vec3::new(x1, road(x1) + lift, z1),
                        Vec3::new(x0, road(x0) + lift, z1),
                    ],
                    Vec3::Y,
                );
            }
        };
        if lod == Lod::Far {
            strip(m.part(ROAD), -hw + 0.4, hw - 0.4, 0.02);
            continue;
        }
        strip(m.part(ROAD), -inner, inner, 0.02);
        for (lane, sign) in a.outer.iter().zip([-1.0f32, 1.0]) {
            let (za, zb) = (sign * (inner + 0.6), sign * (hw - 0.4));
            let (z0, z1) = (za.min(zb), za.max(zb));
            if *lane == Lane::Road {
                strip(m.part(ROAD), z0, z1, 0.02);
                continue;
            }
            strip(m.part(BALLAST), z0, z1, 0.02);
            if lod != Lod::Full {
                continue;
            }
            let mid = (z0 + z1) / 2.0;
            let rails = m.part(RAILS);
            for track in [mid - TRACK_OFFSET_M, mid + TRACK_OFFSET_M] {
                for rail in [track - GAUGE_M / 2.0, track + GAUGE_M / 2.0] {
                    strip(rails, rail - RAIL_W_M / 2.0, rail + RAIL_W_M / 2.0, 0.12);
                }
            }
        }
    }
    // The approach piers, under laid spans or standing bare.
    let g = m.part(GRANITE);
    for (lo, hi) in pier_boxes(a) {
        block(g, lo, hi);
    }
}

/// The approach piers as boxes `(lo, hi)`, where the road stands clear of the ground.
fn pier_boxes(a: &Arch) -> Vec<(Vec3, Vec3)> {
    let s = a.shift;
    let hw = a.deck_w / 2.0;
    a.piers_x()
        .into_iter()
        .filter_map(|x| {
            let top = a.road_at(x) - APPROACH_DEPTH_M;
            (top > 1.0).then(|| {
                (
                    Vec3::new(x + s - PIER_M / 2.0, -FOOTING_M, -hw + 1.0),
                    Vec3::new(x + s + PIER_M / 2.0, top, hw - 1.0),
                )
            })
        })
        .collect()
}

/// The arch panel by panel (each truss's plane, and the bracing over the top chords), the
/// hangers, the pylons and their bases, the deck in pieces, the piers and the cranes.
fn colliders(m: &mut Model, a: &Arch) {
    let s = a.shift;
    let add = |m: &mut Model, lo: Vec3, hi: Vec3| m.collide((lo + hi) / 2.0, hi - lo);
    let h = a.chord.y / 2.0;
    let cw = a.chord.x / 2.0;
    let [z0, z1] = a.trusses;
    for w in a.panel_xs().windows(2) {
        let (x0, x1) = (w[0], w[1]);
        if !a.panel_built(x0, x1) {
            continue;
        }
        let lo = a.bottom(x0).min(a.bottom(x1)) - h;
        let hi = a.top(x0).max(a.top(x1)) + h;
        for z in [z0, z1] {
            add(
                m,
                Vec3::new(x0 + s, lo, z - cw),
                Vec3::new(x1 + s, hi, z + cw),
            );
        }
        let t_lo = a.top(x0).min(a.top(x1)) - h;
        add(
            m,
            Vec3::new(x0 + s, t_lo, z0 + cw),
            Vec3::new(x1 + s, hi, z1 - cw),
        );
    }
    if a.deck {
        for (x, (y0, y1)) in hangers(a) {
            for z in [z0, z1] {
                add(
                    m,
                    Vec3::new(x + s - 0.5, y0, z - 0.5),
                    Vec3::new(x + s + 0.5, y1, z + 0.5),
                );
            }
        }
    }
    for dir in [-1.0f32, 1.0] {
        for (lo, hi) in base_boxes(a, dir) {
            add(m, lo, hi);
        }
        for side in [-1.0f32, 1.0] {
            for (lo, hi) in pylon_boxes(a, dir * a.pylon_x + s, side * a.pylon_z) {
                add(m, lo, hi);
            }
        }
    }
    let hw = a.deck_w / 2.0;
    for (from, to, depth) in deck_runs(a) {
        for w in samples(from, to, DECK_COLLIDER_M).windows(2) {
            let (r0, r1) = (a.road_at(w[0]), a.road_at(w[1]));
            add(
                m,
                Vec3::new(w[0] + s, r0.min(r1) - depth, -hw),
                Vec3::new(w[1] + s, r0.max(r1) + PARAPET_M, hw),
            );
        }
    }
    for (lo, hi) in pier_boxes(a) {
        add(m, lo, hi);
    }
}

#[cfg(test)]
#[path = "arches_tests.rs"]
mod tests;
