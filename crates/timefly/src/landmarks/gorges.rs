//! Concrete gravity dams and ship lifts (landmark plan Task 24): the Three Gorges Dam across the
//! Yangtze with its spillway and powerhouses (`gravity_dam`), and the ship lift beside it
//! (`ship_lift`). Its ship locks are a [`super::locks`] flight.
//!
//! Model space as [`super::models`]: `+x` along the footprint, `+z` across it, `+y` up from the
//! entry's fixed ground height.
//!
//! - **A gravity dam** stands along `x` from `crest_m[0]` to `crest_m[1]`, its upstream face
//!   plumb at `z = 0` with the reservoir toward `+z`. Its section is a crest `crest_width_m`
//!   wide carried plumb for the top `CREST_PLUMB_M`, then a straight downstream face out to
//!   `base_width_m` at the riverbed (`y = 0`), and both faces carried plumb `footing_m` below
//!   it. The dam is split into sections along `x`: `solid` blocks; a `spillway` whose body
//!   stops at `spill_m` under a row of piers carrying the crest road, its radial gates between
//!   them and its deep outlets lower on the face; and a `powerhouse` with its penstocks down
//!   the face to a hall at the toe (`powerhouse_m`: `[depth, height]`).
//! - **A ship lift**: two lines of towers either side of a slot, `towers_m` `[length, width of
//!   each line, height]`, round a ship chamber `chamber_m` (`[length, width, depth]`) that
//!   hangs at `chamber_at_m`, under a machine hall across the top; the upper head reaches
//!   upstream along `+x` to the dam (`upper_head_m`: `[length, top]`).

use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::models::{Lod, Model};
use super::parts::{block, slab};

/// Weathered dam concrete; the downstream face a little darker with seepage.
const CONCRETE: [u8; 3] = [184, 182, 174];
const FACE: [u8; 3] = [166, 164, 156];
/// The crest road and the spillway's wetted chutes.
const ROAD: [u8; 3] = [92, 92, 94];
const CHUTE: [u8; 3] = [140, 140, 134];
/// The gates' and penstocks' steel, and the dark mouth of an outlet.
const STEEL: [u8; 3] = [72, 78, 84];
const VOID: [u8; 3] = [40, 42, 44];
/// The powerhouse halls' pale walls and grey roofs.
const HALL: [u8; 3] = [206, 204, 196];
const HALL_ROOF: [u8; 3] = [118, 124, 130];
/// The ship lift's machine hall.
const MACHINE: [u8; 3] = [214, 214, 208];

/// How far (m) the crest is carried plumb on the downstream side before the face slopes.
const CREST_PLUMB_M: f32 = 20.0;
/// A spillway pier's thickness (m), its gates' height (m) and how far upstream of the crest's
/// downstream edge they stand.
const PIER_M: f32 = 6.0;
const GATE_M: f32 = 17.0;
/// An outlet's mouth `[width, height]` (m) and its sill over the riverbed.
const OUTLET_M: [f32; 2] = [7.0, 9.0];
const OUTLET_SILL_M: f32 = 25.0;
/// A penstock's diameter (m) and the height (m) of its intake on the upstream face.
const PENSTOCK_M: f32 = 12.4;
const INTAKE_M: f32 = 45.0;
/// The most sections a dam may list.
const MAX_SECTIONS: usize = 40;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Solid,
    Spillway,
    Powerhouse,
}

/// A stretch of the dam along `x` from `from_m` to `to_m`: for a spillway, its `bays`; for a
/// powerhouse, its `units`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Section {
    from_m: f32,
    to_m: f32,
    kind: Kind,
    #[serde(default)]
    bays: u32,
    #[serde(default)]
    units: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Dam {
    height_m: f32,
    crest_width_m: f32,
    base_width_m: f32,
    #[serde(default)]
    footing_m: f32,
    /// Where (m) the upstream face stands across the footprint, which is centred on the dam
    /// and its powerhouses rather than on the face.
    #[serde(default)]
    face_z_m: f32,
    /// The spillway's crest over the riverbed (m).
    #[serde(default)]
    spill_m: Option<f32>,
    /// A powerhouse hall's `[depth, height]` (m) from the dam's toe.
    #[serde(default)]
    powerhouse_m: Option<[f32; 2]>,
    sections: Vec<Section>,
    /// The drawn ground's height at the footprint's two ends, which the shell adds to every
    /// fixed landmark's params. The dam stands on its own footing, so it goes unused, but
    /// refusing it would leave the dam undrawn in the game.
    #[serde(default, rename = "approach_end_m")]
    _approach_end_m: Option<[f32; 2]>,
}

impl Dam {
    fn from_params(params: &Map<String, Value>) -> Option<Dam> {
        let d: Dam = serde_json::from_value(Value::Object(params.clone())).ok()?;
        let has = |k| d.sections.iter().any(|s| s.kind == k);
        let ok = d.height_m > CREST_PLUMB_M
            && d.crest_width_m > 0.0
            && d.base_width_m > d.crest_width_m
            && d.footing_m >= 0.0
            && d.face_z_m.is_finite()
            && !d.sections.is_empty()
            && d.sections.len() <= MAX_SECTIONS
            && d.sections.iter().all(|s| {
                s.from_m.is_finite()
                    && s.to_m > s.from_m
                    && match s.kind {
                        Kind::Solid => true,
                        Kind::Spillway => {
                            s.bays >= 1 && (s.to_m - s.from_m) / s.bays as f32 > PIER_M + 2.0
                        }
                        Kind::Powerhouse => {
                            s.units >= 1 && (s.to_m - s.from_m) / s.units as f32 > PENSTOCK_M
                        }
                    }
            })
            && d.sections
                .windows(2)
                .all(|w| w[1].from_m >= w[0].to_m - 0.01)
            && (!has(Kind::Spillway)
                || d.spill_m
                    .is_some_and(|y| y > OUTLET_SILL_M + OUTLET_M[1] && y < d.height_m - GATE_M))
            && (!has(Kind::Powerhouse)
                || d.powerhouse_m
                    .is_some_and(|[w, h]| w > 0.0 && h > 0.0 && h < INTAKE_M));
        ok.then_some(d)
    }

    /// The model's `z` of a point `dz` across from the upstream face (negative: downstream).
    fn z(&self, dz: f32) -> f32 {
        self.face_z_m + dz
    }

    /// Where the downstream face stands at height `y`.
    fn face_z(&self, y: f32) -> f32 {
        let slope_top = self.height_m - CREST_PLUMB_M;
        if y >= slope_top {
            self.z(-self.crest_width_m)
        } else {
            let t = (slope_top - y.max(0.0)) / slope_top;
            self.z(-(self.crest_width_m + (self.base_width_m - self.crest_width_m) * t))
        }
    }

    /// The dam's section in `(z, y)` up to `top`, its downstream face as built.
    fn section(&self, top: f32) -> Vec<Vec2> {
        let (h, f) = (self.height_m, self.footing_m);
        let (up, crest, toe) = (
            self.z(0.0),
            self.z(-self.crest_width_m),
            self.z(-self.base_width_m),
        );
        let mut p = vec![Vec2::new(up, -f), Vec2::new(up, top)];
        if top > h - CREST_PLUMB_M {
            p.push(Vec2::new(crest, top));
            p.push(Vec2::new(crest, h - CREST_PLUMB_M));
        } else {
            p.push(Vec2::new(self.face_z(top), top));
        }
        p.push(Vec2::new(toe, 0.0));
        if f > 0.0 {
            p.push(Vec2::new(toe, -f));
        }
        p
    }
}

fn collide(m: &mut Model, lo: Vec3, hi: Vec3) {
    m.collide((lo + hi) / 2.0, hi - lo);
}

fn spillway(m: &mut Model, d: &Dam, s: &Section, lod: Lod) {
    let h = d.height_m;
    let ys = d.spill_m.expect("checked");
    // The body under the spill crest, its face the chute.
    slab(m.part(CHUTE), s.from_m, s.to_m, &d.section(ys));
    // The piers, the gates between them and the road over them.
    let bay = (s.to_m - s.from_m) / s.bays as f32;
    let pier: Vec<Vec2> = d
        .section(h)
        .into_iter()
        .filter(|p| p.y >= ys - 0.01)
        .chain([Vec2::new(d.face_z(ys), ys), Vec2::new(d.z(0.0), ys)])
        .collect();
    let gate_z = d.z(-0.5 * d.crest_width_m);
    for k in 0..=s.bays {
        let x = (s.from_m + bay * k as f32).clamp(s.from_m + PIER_M / 2.0, s.to_m - PIER_M / 2.0);
        slab(m.part(CONCRETE), x - PIER_M / 2.0, x + PIER_M / 2.0, &pier);
        if k < s.bays && lod != Lod::Far {
            let (x0, x1) = (x + PIER_M / 2.0, x + bay - PIER_M / 2.0);
            block(
                m.part(STEEL),
                Vec3::new(x0, ys, gate_z - 1.0),
                Vec3::new(x1, ys + GATE_M, gate_z + 1.0),
            );
            if lod == Lod::Full {
                // The deep outlet's mouth on the face below.
                let y = OUTLET_SILL_M;
                let z = d.face_z(y + OUTLET_M[1] / 2.0);
                let c = (x0 + x1) / 2.0;
                block(
                    m.part(VOID),
                    Vec3::new(c - OUTLET_M[0] / 2.0, y, z - 0.3),
                    Vec3::new(c + OUTLET_M[0] / 2.0, y + OUTLET_M[1], z + 0.3),
                );
            }
        }
    }
    let (up, crest) = (d.z(0.0), d.z(-d.crest_width_m));
    let road = [
        Vec2::new(up, h - 4.0),
        Vec2::new(up, h),
        Vec2::new(crest, h),
        Vec2::new(crest, h - 4.0),
    ];
    slab(m.part(ROAD), s.from_m, s.to_m, &road);
    collide(
        m,
        Vec3::new(s.from_m, 0.0, d.face_z(0.0)),
        Vec3::new(s.to_m, ys, up),
    );
    collide(m, Vec3::new(s.from_m, ys, crest), Vec3::new(s.to_m, h, up));
}

fn powerhouse(m: &mut Model, d: &Dam, s: &Section, lod: Lod) {
    let [depth, height] = d.powerhouse_m.expect("checked");
    let toe = d.z(-d.base_width_m);
    // The hall along the toe, its roof a little proud.
    block(
        m.part(HALL),
        Vec3::new(s.from_m, -d.footing_m.min(5.0), toe - depth),
        Vec3::new(s.to_m, height, toe + 0.5),
    );
    block(
        m.part(HALL_ROOF),
        Vec3::new(s.from_m - 0.5, height, toe - depth - 0.5),
        Vec3::new(s.to_m + 0.5, height + 1.0, toe + 0.5),
    );
    collide(
        m,
        Vec3::new(s.from_m, 0.0, toe - depth),
        Vec3::new(s.to_m, height + 1.0, toe),
    );
    if lod == Lod::Far {
        return;
    }
    // A penstock per unit, down the face from its intake to the hall's roof.
    let unit = (s.to_m - s.from_m) / s.units as f32;
    let (top, foot) = (
        Vec3::new(0.0, INTAKE_M, d.face_z(INTAKE_M)),
        Vec3::new(0.0, height + 1.0, d.face_z(height + 1.0)),
    );
    let along = foot - top;
    let rot = Quat::from_rotation_arc(Vec3::Y, along.normalize());
    for k in 0..s.units {
        let x = s.from_m + unit * (k as f32 + 0.5);
        let centre = Vec3::new(x, 0.0, 0.0) + (top + foot) / 2.0;
        // Half proud of the face.
        let out = Vec3::new(0.0, -along.z, along.y).normalize() * (PENSTOCK_M * 0.25);
        m.part(STEEL).cuboid(
            centre + out,
            Vec3::new(PENSTOCK_M, along.length(), PENSTOCK_M * 0.5),
            rot,
        );
    }
}

/// A gravity dam: see the module's notes.
pub fn gravity_dam(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let d = Dam::from_params(params)?;
    let mut m = Model::default();
    let h = d.height_m;
    for s in &d.sections {
        match s.kind {
            Kind::Spillway => spillway(&mut m, &d, s, lod),
            Kind::Solid | Kind::Powerhouse => {
                let section = d.section(h);
                slab(m.part(FACE), s.from_m, s.to_m, &section);
                // The crest road over it.
                let (up, crest) = (d.z(-0.5), d.z(0.5 - d.crest_width_m));
                let road = [
                    Vec2::new(up, h - 0.5),
                    Vec2::new(up, h + 0.2),
                    Vec2::new(crest, h + 0.2),
                    Vec2::new(crest, h - 0.5),
                ];
                slab(m.part(ROAD), s.from_m, s.to_m, &road);
                collide(
                    &mut m,
                    Vec3::new(s.from_m, 0.0, d.face_z(h / 2.0)),
                    Vec3::new(s.to_m, h, d.z(0.0)),
                );
                if s.kind == Kind::Powerhouse {
                    powerhouse(&mut m, &d, s, lod);
                }
            }
        }
    }
    // The upstream face, paler where it was cast fresh above the water.
    let (x0, x1) = (
        d.sections.first().expect("checked").from_m,
        d.sections.last().expect("checked").to_m,
    );
    block(
        m.part(CONCRETE),
        Vec3::new(x0, -d.footing_m, d.z(0.0)),
        Vec3::new(x1, h, d.z(0.3)),
    );
    Some(m)
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lift {
    towers_m: [f32; 3],
    chamber_m: [f32; 3],
    chamber_at_m: f32,
    #[serde(default)]
    upper_head_m: Option<[f32; 2]>,
    /// Added by the shell on fixed ground, as for the dam; unused here.
    #[serde(default, rename = "approach_end_m")]
    _approach_end_m: Option<[f32; 2]>,
}

/// A ship lift: see the module's notes.
pub fn ship_lift(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let l: Lift = serde_json::from_value(Value::Object(params.clone())).ok()?;
    let [len, wide, high] = l.towers_m;
    let [cl, cw, cd] = l.chamber_m;
    let ok = [len, wide, high, cl, cw, cd]
        .iter()
        .all(|v| v.is_finite() && *v > 0.0)
        && cl <= len + 20.0
        && l.chamber_at_m >= 0.0
        && l.chamber_at_m + cd < high
        && l.upper_head_m
            .is_none_or(|[a, t]| a > 0.0 && t > 0.0 && t < high);
    if !ok {
        return None;
    }
    let mut m = Model::default();
    let slot = cw / 2.0 + 2.0;
    let roof = 0.07 * high;
    for side in [-1.0f32, 1.0] {
        // Each line of towers, split along its length by a shaft for the counterweights.
        let (z0, z1) = if side > 0.0 {
            (slot, slot + wide)
        } else {
            (-slot - wide, -slot)
        };
        let gap = if lod == Lod::Far { 0.0 } else { 0.08 * len };
        for (a, b) in [(-len / 2.0, -gap / 2.0), (gap / 2.0, len / 2.0)] {
            if b - a > 0.1 {
                block(
                    m.part(CONCRETE),
                    Vec3::new(a, -2.0, z0),
                    Vec3::new(b, high - roof, z1),
                );
            }
        }
        collide(
            &mut m,
            Vec3::new(-len / 2.0, 0.0, z0),
            Vec3::new(len / 2.0, high, z1),
        );
    }
    // The machine hall bridging the towers.
    block(
        m.part(MACHINE),
        Vec3::new(-len / 2.0, high - roof, -slot - wide),
        Vec3::new(len / 2.0, high, slot + wide),
    );
    // The ship chamber, a steel tub hanging in the slot.
    let y = l.chamber_at_m;
    block(
        m.part(STEEL),
        Vec3::new(-cl / 2.0, y, -cw / 2.0),
        Vec3::new(cl / 2.0, y + cd, cw / 2.0),
    );
    collide(
        &mut m,
        Vec3::new(-cl / 2.0, y, -cw / 2.0),
        Vec3::new(cl / 2.0, y + cd, cw / 2.0),
    );
    if let Some([reach, top]) = l.upper_head_m {
        // The upper head: a walled aqueduct from the towers' upstream end to the dam.
        block(
            m.part(CONCRETE),
            Vec3::new(len / 2.0, 0.0, -cw / 2.0 - 4.0),
            Vec3::new(len / 2.0 + reach, top, cw / 2.0 + 4.0),
        );
        collide(
            &mut m,
            Vec3::new(len / 2.0, 0.0, -cw / 2.0 - 4.0),
            Vec3::new(len / 2.0 + reach, top, cw / 2.0 + 4.0),
        );
    }
    Some(m)
}

#[cfg(test)]
#[path = "gorges_tests.rs"]
mod tests;
