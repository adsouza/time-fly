//! Landmark generators (landmark plan D5, B4): each stage's `model` and `params` become a mesh
//! in three levels of detail and the boxes the fly bounces off.
//!
//! Model space: `+x` along the footprint's length axis, `+z` across it (the region frame's
//! [`timefly_core::landmarks::Placed::point`] `across`), `+y` up from the footprint's base.
//! Colours are per part, generated, with no image files (O16); each colour draws as its own mesh
//! and material ([`Model::meshes`]).

use bevy::prelude::*;
use serde_json::{Map, Value};
use timefly_core::deep_time::CalendarYear;

use crate::geometry::Builder;

/// A level of detail (plan D5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Lod {
    /// Close-up parts, within [`FULL_RANGE_M`].
    Full,
    /// Massing and the major parts, within [`MID_RANGE_M`].
    Mid,
    /// The silhouette, out to [`far_range_m`].
    Far,
}

/// The lowest top (m) of a surface a model lays over its ground (water, paving, a lawn, an
/// arena floor). A landmark on a pad is seated [`super::EMBED_M`] (0.3 m) below the drawn ground,
/// so a surface lower than that lies under the pad, and one just over it fights the pad for the
/// depth test at range: Angkor's moat water at 0.3 m drew as bare pad from 800 m (2026-12-10).
/// The World Trade Center's pools found the same margin first.
pub const GROUND_TOP_M: f32 = 0.55;

/// Full detail within this distance (m) of the footprint.
pub const FULL_RANGE_M: f64 = 900.0;
/// Mid detail within this distance (m).
pub const MID_RANGE_M: f64 = 4_000.0;

/// How far (m) a landmark of longest side `size_m` draws its far tier (plan D9): to
/// 150 times its size, at least the mid range and at most 60 km.
pub fn far_range_m(size_m: f64) -> f64 {
    (size_m * 150.0).clamp(MID_RANGE_M, 60_000.0)
}

/// The tier to draw at distance `d` (m) from the footprint, if any.
pub fn lod_at(d: f64, size_m: f64) -> Option<Lod> {
    if d <= FULL_RANGE_M {
        Some(Lod::Full)
    } else if d <= MID_RANGE_M {
        Some(Lod::Mid)
    } else if d <= far_range_m(size_m) {
        Some(Lod::Far)
    } else {
        None
    }
}

/// A box the fly bounces off, in model space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Collider {
    /// Rotation around +Y in the model frame, in Bevy radians.
    pub yaw: f32,
    pub centre: Vec3,
    pub half: Vec3,
}

/// One generated model: its coloured parts and its colliders.
#[derive(Default)]
pub struct Model {
    /// Each part's builder, colour, and whether it is smooth shaded.
    parts: Vec<(Builder, [u8; 3], bool)>,
    pub colliders: Vec<Collider>,
}

impl Model {
    pub(super) fn part(&mut self, colour: [u8; 3]) -> &mut Builder {
        self.parts.push((Builder::default(), colour, false));
        &mut self.parts.last_mut().expect("just pushed").0
    }

    /// A part shaded smooth across its facets (a carved or drifted surface), keeping creases
    /// sharper than 70°.
    pub(super) fn smooth_part(&mut self, colour: [u8; 3]) -> &mut Builder {
        self.parts.push((Builder::default(), colour, true));
        &mut self.parts.last_mut().expect("just pushed").0
    }

    /// Take in `other`'s parts and colliders.
    pub(super) fn extend(&mut self, other: Model) {
        self.parts.extend(other.parts);
        self.colliders.extend(other.colliders);
    }

    /// Take in `other`'s parts and colliders turned by `yaw` (radians, from `+x` toward `+z`)
    /// about `about` in the ground plane. Keep each box in its own axes.
    pub(super) fn extend_turned(&mut self, other: Model, about: Vec2, yaw: f32) {
        let (sin, cos) = yaw.sin_cos();
        let turn = |p: Vec3| {
            let d = Vec2::new(p.x, p.z) - about;
            Vec3::new(
                about.x + d.x * cos - d.y * sin,
                p.y,
                about.y + d.x * sin + d.y * cos,
            )
        };
        for (b, colour, smooth) in other.parts {
            let mut t = Builder::default();
            t.append_with(&b, turn);
            self.parts.push((t, colour, smooth));
        }
        for c in other.colliders {
            // The model's +x toward +z is negative yaw about Bevy's +Y.
            self.colliders.push(Collider {
                centre: turn(c.centre),
                yaw: c.yaw - yaw,
                half: c.half,
            });
        }
    }

    /// Batch flat, matching materials before converting a compound's parts into GPU meshes.
    pub(super) fn batch_flat_parts(&mut self) {
        let mut combined = Vec::<(Builder, [u8; 3], bool)>::new();
        for (builder, colour, smooth) in self.parts.drain(..) {
            if !smooth
                && let Some((dest, _, _)) =
                    combined.iter_mut().find(|(_, c, s)| *c == colour && !*s)
            {
                dest.append_shifted(&builder, Vec3::ZERO);
            } else {
                combined.push((builder, colour, smooth));
            }
        }
        self.parts = combined;
    }

    pub(super) fn collide(&mut self, centre: Vec3, size: Vec3) {
        self.colliders.push(Collider {
            yaw: 0.,
            centre,
            half: size / 2.0,
        });
    }

    /// Every part's triangles, in model space, for checks.
    pub fn triangles(&self) -> impl Iterator<Item = [Vec3; 3]> + '_ {
        // The flat mesh lists each triangle's three corners in order; the builder's own
        // positions are shared, indexed vertices.
        self.parts.iter().flat_map(|(b, _, _)| {
            let mesh = b.mesh();
            match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) => p
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|c| c.map(Vec3::from))
                    .collect::<Vec<_>>(),
                _ => Vec::new(),
            }
        })
    }

    /// The parts as meshes, flat shaded unless made smooth, one per colour (sRGB), in the order
    /// the colours first appear. Each colour draws with its own material, whose emissive keeps the shade floor
    /// the boats, birds and settlements keep: faces turned from the sun are not black.
    pub fn meshes(&self) -> Vec<([u8; 3], Mesh)> {
        let mut out: Vec<([u8; 3], Mesh)> = Vec::new();
        for (b, colour, smooth) in &self.parts {
            if b.is_empty() {
                continue;
            }
            let m = if *smooth {
                // The flat meshes carry no second UV set: drop it so the two merge.
                let mut m = b.smooth_mesh();
                m.remove_attribute(Mesh::ATTRIBUTE_UV_1);
                m
            } else {
                b.mesh()
            };
            match out.iter_mut().find(|(c, _)| c == colour) {
                Some((_, o)) => o.merge(&m).expect("landmark parts share attributes"),
                None => out.push((*colour, m)),
            }
        }
        out
    }
}

/// A frustum of a square pyramid's ring between half-sizes `s0` at `y0` and `s1` at `y1`,
/// centred on the axis: four quads facing out.
fn ring(b: &mut Builder, y0: f32, y1: f32, s0: Vec2, s1: Vec2) {
    let corners = |y: f32, s: Vec2| {
        [
            Vec3::new(-s.x, y, -s.y),
            Vec3::new(s.x, y, -s.y),
            Vec3::new(s.x, y, s.y),
            Vec3::new(-s.x, y, s.y),
        ]
    };
    let (lo, hi) = (corners(y0, s0), corners(y1, s1));
    for k in 0..4 {
        let j = (k + 1) % 4;
        b.add(&[lo[k], lo[j], hi[j], hi[k]], &[[0, 2, 1], [0, 3, 2]]);
    }
}

/// A flat square of half-size `s` at height `y`, facing up (or down where `up` is false).
fn cap(b: &mut Builder, y: f32, s: Vec2, up: bool) {
    let p = [
        Vec3::new(-s.x, y, -s.y),
        Vec3::new(s.x, y, -s.y),
        Vec3::new(s.x, y, s.y),
        Vec3::new(-s.x, y, s.y),
    ];
    if up {
        b.add(&p, &[[0, 2, 1], [0, 3, 2]]);
    } else {
        b.add(&p, &[[0, 1, 2], [0, 2, 3]]);
    }
}

pub(super) fn num(params: &Map<String, Value>, key: &str) -> Option<f32> {
    params.get(key).and_then(Value::as_f64).map(|v| v as f32)
}

pub(super) fn text<'a>(params: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    params.get(key).and_then(Value::as_str)
}

fn flag(params: &Map<String, Value>, key: &str) -> bool {
    params.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// A colour jittered by up to ±`amount` per channel, from `seed`.
pub(super) fn jitter([r, g, b]: [u8; 3], seed: u32, amount: i32) -> [u8; 3] {
    let h = seed.wrapping_mul(0x9E37_79B9).rotate_left(13) ^ 0x85EB_CA6B;
    let d = (h % (2 * amount as u32 + 1)) as i32 - amount;
    [r, g, b].map(|c| (i32::from(c) + d).clamp(0, 255) as u8)
}

/// Dressed Tura limestone, the pyramids' casing.
const CASING: [u8; 3] = [226, 214, 186];
/// The weathered core blocks.
const CORE: [u8; 3] = [184, 162, 126];
/// Aswan granite.
const GRANITE: [u8; 3] = [148, 92, 80];
/// Wind-blown sand, matched to the desert ground it drifts from as drawn in sun (the 2026-12-08
/// renders found [216, 186, 134] read paler than the ground beside it).
const SAND: [u8; 3] = [200, 163, 101];
/// The Sphinx's yellow limestone.
const SPHINX_STONE: [u8; 3] = [158, 134, 100];
/// The Sphinx's head and nemes: the harder, paler upper bed.
const SPHINX_HEAD: [u8; 3] = [190, 172, 136];
/// The paws and the lower body's casing blocks, restored in later stone.
const SPHINX_PAWS: [u8; 3] = [148, 124, 92];

/// The generator for `model`, or `None` for a model this build doesn't know.
pub fn build(model: &str, params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    match model {
        "pyramid" => pyramid(params, lod),
        "channel_terminal" => super::channel_terminals::build(params, lod),
        "european_monument" => super::european_castles::build(params, lod),
        "surveyed_mound" => super::surveyed_mound::build(params, lod),
        "pudong_waterfront" => super::pudong_waterfront::build(params, lod),
        "terraced_water" => compact(super::terraces::build(text(params, "site")?, lod)?),
        "semuc_champey" => compact(super::semuc::pools(lod)),
        "carthage" => compact(super::carthage::build(params, lod)?),
        "cultural_site" => super::cultural_sites::build(params, lod),
        "sphinx" => sphinx(params, lod),
        "stone_circle" => super::stones::stone_circle(params, lod),
        "stadium" => super::stadium::stadium(params, lod),
        "arch_bridge" => super::arches::arch_bridge(params, lod),
        "suspension_bridge" => super::bridges::suspension_bridge(params, lod),
        "cantilever_bridge" => super::cantilevers::cantilever_bridge(params, lod),
        "bascule_bridge" => super::bascules::bascule_bridge(params, lod),
        "cliff_niches" => super::carvings::cliff_niches(params, lod),
        "moai_row" => super::moai::moai_row(params, lod),
        "summit_heads" => super::carvings::summit_heads(params, lod),
        "rock_temple" => super::temples::rock_temple(params, lod),
        "lock_flight" => super::locks::lock_flight(params, lod),
        "liberty" => super::statues::liberty(params, lod),
        "setback_tower" => super::towers::setback_tower(params, lod),
        "footprint_blocks" => super::blocks::footprint_blocks(params, lod),
        "shell_house" => super::shells::shell_house(params, lod),
        "park" => super::park::park(params, lod),
        super::london_eye::MODEL => Some(super::london_eye::build(lod)),
        "lattice_tower" => super::lattice::lattice_tower(params, lod),
        "abbey_mount" => super::abbey::abbey_mount(params, lod),
        "causeway" => super::causeways::causeway(params, lod),
        "dam" => super::dams::dam(params, lod),
        "mughal" => super::mughal::mughal(params, lod),
        "khmer_temple" => super::khmer::khmer_temple(params, lod),
        "colosseum" => super::colosseum::colosseum(params, lod),
        "st_peters" => super::basilica::st_peters(params, lod),
        "terraces" => super::inca::terraces(params, lod),
        "sagrada_familia" => super::gaudi::sagrada_familia(params, lod),
        "pueblo_great_house" => super::earthworks::pueblo(params, lod),
        "poverty_point" => super::earthworks::poverty_point(params, lod),
        "talud_tablero" => super::mesoamerica::talud_tablero(params, lod),
        "gravity_dam" => super::gorges::gravity_dam(params, lod),
        "ship_lift" => super::gorges::ship_lift(params, lod),
        "rock_citadel" => super::sinhala::rock_citadel(params, lod),
        "palace_halls" => super::imperial::palace_halls(params, lod),
        "temple_field" => super::pagan::temple_field(params, lod),
        "river_monument" => super::river_temples::build(params, lod),
        "fortified_halls" => super::castles::build(params, lod),
        "stepped_earthwork" => super::ancient_monuments::build(params, lod),
        "nubian_cemetery" => super::nubian::cemetery(params, lod),
        "roman_milecastle" => super::milecastle::build(params, lod),
        "sultanahmet_precinct" => super::sultanahmet::build(params, lod),
        "stone_monument" => super::stone_monuments::build(params, lod),
        "historic_sanctuary" => super::historic_sanctuaries::build(params, lod),
        "historic_precinct" => super::precincts::precinct(params, lod),
        "surveyed_landscape" => super::landscapes::landscape(params, lod),
        "potala_palace" => super::tibetan::palace(params, lod),
        "pillar_enclosures" => super::enclosures::enclosures(params, lod),
        "doric_temple" => super::doric::temple(params, lod),
        "forth_bridge" => super::modern_spans::forth(lod),
        "millau_viaduct" => super::modern_spans::millau(lod),
        "unity_statue" => super::modern_spans::unity(lod),
        "lujiazui-tower" => super::lujiazui::tower(params, lod),
        "westminster" => super::engineering::westminster(params, lod),
        "chrysler" => compact(super::city_towers::chrysler(lod, flag(params, "completed"))),
        "petronas" => compact(super::city_towers::petronas(lod)),
        "cn_tower" => compact(super::city_towers::cn(lod)),
        "taipei_101" => compact(super::city_towers::taipei(lod)),
        "tokyo_skytree" => compact(super::city_towers::skytree(lod)),
        "daibutsu" => compact(super::modern_sites::daibutsu(
            flag(params, "nara"),
            num(params, "hall_width_m")?,
            flag(params, "damaged"),
            lod,
        )),
        "ponte_vecchio" => compact(super::modern_sites::ponte(
            flag(params, "timber"),
            flag(params, "corridor"),
            lod,
        )),
        "neuschwanstein" => compact(super::modern_sites::castle(
            CalendarYear(params.get("year")?.as_i64()? as i32),
            lod,
        )),
        "marina_bay_sands" => compact(super::modern_sites::sands(lod)),
        "guggenheim_ny" => compact(super::guggenheim::manhattan(
            lod,
            num(params, "annex_m")?,
            flag(params, "lobby"),
        )),
        "guggenheim_abu_dhabi" => compact(super::guggenheim::abu_dhabi(lod)),
        "reflector" => super::engineering::reflector(params, lod),
        "open_pit" => super::engineering::open_pit(params, lod),
        "national_mall" => super::engineering::mall(params, lod),
        "reclaimed_shores" => super::engineering::shores(params, lod),
        "kansai_terminal" => super::engineering::terminal(lod),
        "etoile" => super::engineering::etoile(params, lod),
        "monks_mound" => super::kofun::monks_mound(params, lod),
        "kofun" => super::kofun::kofun(params, lod),
        "formal_garden" => super::baroque::formal_garden(params, lod),
        "cliff_buddha" => super::buddha::cliff_buddha(params, lod),
        "summit_statue" => super::redeemer::summit_statue(params, lod),
        "surveyed_parts" => super::domes::surveyed_parts(params, lod),
        "world_site" => compact(super::world::build(
            text(params, "site")?,
            text(params, "phase"),
            super::bridges::pair(params, "approach_end_m"),
            lod,
        )?),
        _ => None,
    }
}

/// Combine the repeated material colours of a compound into a single mesh per colour.
fn compact(mut model: Model) -> Option<Model> {
    model.batch_flat_parts();
    (!model.parts.is_empty()).then_some(model)
}

/// A square pyramid (Giza): `base_m`, `height_m` (as it stands at this stage), `casing` one of
/// `smooth`, `stripped` (stepped core), `cap` (casing left near the apex, Khafre) or
/// `granite_base` (Menkaure's granite lower courses); `gash` cuts the north face (Menkaure, 1196).
fn pyramid(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let base = num(params, "base_m")?;
    let height = num(params, "height_m")?;
    let casing = text(params, "casing").unwrap_or("smooth");
    let mut m = Model::default();
    let half = base / 2.0;
    if casing == "steps" {
        step_pyramid(
            &mut m,
            half,
            height,
            num(params, "steps").unwrap_or(4.0),
            lod,
        );
        pyramid_colliders(&mut m, |y| half * (1.0 - y / height), height);
        return Some(m);
    }
    // The faces keep the built slope (Khufu about 51.8°), so a lowered top leaves a platform.
    let slope = match casing {
        "smooth" | "granite_base" if !flag(params, "gash") => half / height,
        _ => half / (height * 1.06),
    };
    let size_at = |y: f32| (half - y * slope).max(0.0);
    let granite_top = if casing == "granite_base" {
        0.17 * height
    } else {
        0.0
    };
    let cap_from = if casing == "cap" {
        0.78 * height
    } else {
        height
    };
    let stepped = matches!(casing, "stripped" | "cap") || flag(params, "gash");
    let top = size_at(height);
    if lod == Lod::Far || !stepped {
        // Smooth faces: granite below, then the casing to the apex or the platform.
        if granite_top > 0.0 {
            ring(
                m.part(GRANITE),
                0.0,
                granite_top,
                Vec2::splat(half),
                Vec2::splat(size_at(granite_top)),
            );
        }
        let colour = if stepped { CORE } else { CASING };
        let b = m.part(colour);
        ring(
            b,
            granite_top,
            height,
            Vec2::splat(size_at(granite_top)),
            Vec2::splat(top),
        );
        if top > 0.0 {
            cap(b, height, Vec2::splat(top), true);
        }
    } else {
        // Stepped core: one course a metre close up, five a step at mid range.
        let course = if lod == Lod::Full { 1.0 } else { 5.0 };
        let inset = 1.6;
        let mut y = 0.0;
        let mut i = 0u32;
        while y < cap_from - 1e-3 {
            let next = (y + course).min(cap_from);
            let s = Vec2::splat((size_at(y) - if y < granite_top { 0.0 } else { inset }).max(0.5));
            let s_next = Vec2::splat((size_at(next) - inset).max(0.5));
            let colour = if y < granite_top {
                jitter(GRANITE, i, 6)
            } else {
                jitter(CORE, i, 9)
            };
            let b = m.part(colour);
            ring(b, y, next, s, s);
            if next < cap_from - 1e-3 || casing != "cap" {
                ring(b, next, next, s, s_next.min(s));
            }
            y = next;
            i += 1;
        }
        if casing == "cap" {
            let b = m.part(CASING);
            ring(
                b,
                cap_from,
                height,
                Vec2::splat(size_at(cap_from) - 0.4),
                Vec2::splat(top),
            );
            if top > 0.0 {
                cap(b, height, Vec2::splat(top), true);
            }
        } else {
            cap(
                m.part(jitter(CORE, i, 9)),
                cap_from,
                Vec2::splat((size_at(cap_from) - inset).max(0.5)),
                true,
            );
        }
        if flag(params, "gash") {
            // Al-Aziz Uthman's 1196 cut: a vertical scar down the north (-x) face.
            let b = m.part([168, 140, 100]);
            let depth = 6.0;
            b.cuboid(
                Vec3::new(-half * 0.55, height * 0.32, 0.0),
                Vec3::new(depth, height * 0.5, base * 0.12),
                Quat::IDENTITY,
            );
        }
    }
    cap(m.part(CORE), 0.0, Vec2::splat(half), false);
    pyramid_colliders(&mut m, size_at, height);
    Some(m)
}

/// A step pyramid of `steps` platforms (Giza's G3-b and G3-c), each a vertical tier whose outer
/// edge follows the line from the base to the apex; smooth faces in the far tier.
fn step_pyramid(m: &mut Model, half: f32, height: f32, steps: f32, lod: Lod) {
    let n = steps.round().max(1.0) as u32;
    let b = m.part(CORE);
    if lod == Lod::Far {
        ring(b, 0.0, height, Vec2::splat(half), Vec2::ZERO);
        cap(b, 0.0, Vec2::splat(half), false);
        return;
    }
    let rise = height / n as f32;
    for k in 0..n {
        let (y0, y1) = (k as f32 * rise, (k + 1) as f32 * rise);
        // Tier k stands at the slope line's width halfway up it.
        let s = Vec2::splat(half * (1.0 - (k as f32 + 0.5) / n as f32));
        let above = Vec2::splat(half * (1.0 - (k as f32 + 1.5) / n as f32)).max(Vec2::ZERO);
        ring(b, y0, y1, s, s);
        if k + 1 < n {
            ring(b, y1, y1, s, above);
        } else {
            cap(b, y1, s, true);
        }
    }
    // The ground course out to the full base, and the underside.
    ring(
        b,
        0.0,
        0.0,
        Vec2::splat(half),
        Vec2::splat(half * (1.0 - 0.5 / n as f32)),
    );
    cap(b, 0.0, Vec2::splat(half), false);
}

/// Colliders for a pyramid whose half-size at height `y` is `half_at(y)`: horizontal slices, so
/// the fly climbs the faces step by step.
fn pyramid_colliders(m: &mut Model, half_at: impl Fn(f32) -> f32, height: f32) {
    let slices = 16;
    for k in 0..slices {
        let (y0, y1) = (
            height * k as f32 / slices as f32,
            height * (k + 1) as f32 / slices as f32,
        );
        let s = 2.0 * half_at(0.5 * (y0 + y1));
        m.collide(
            Vec3::new(0.0, 0.5 * (y0 + y1), 0.0),
            Vec3::new(s, y1 - y0, s),
        );
    }
}

/// The Great Sphinx, generated in code (plan B4; no openly licensed scan is used yet): a
/// crouching lion `length_m` long (head towards `+x`), `height_m` to the top of the head,
/// `width_m` across the haunches; `sand` one of `clear`, `front` (paws dug out), `shoulders`;
/// `nose` whether it still has one; `roman_stair` the stair before the paws.
fn sphinx(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let length = num(params, "length_m")?;
    let height = num(params, "height_m")?;
    let width = num(params, "width_m")?;
    let mut m = Model::default();
    let x0 = -length / 2.0;
    let at = |t: f32| x0 + t * length;
    let w = 0.5 * width;
    // The lion's body, rump to chest: elliptical sections sunk a third below the ground, so the
    // flanks stand near vertical where they meet it. The rounded haunch at the rear, a waist
    // drawn in behind the ribs, and the deeper chest and shoulders under the head give the
    // lion's line from the side. `[t along, top / height, half-width / w]`.
    let body: [[f32; 3]; 11] = [
        [0.0, 0.16, 0.36],
        [0.015, 0.34, 0.74],
        [0.045, 0.47, 0.92],
        [0.11, 0.54, 1.0],
        [0.2, 0.5, 0.94],
        [0.33, 0.43, 0.74],
        [0.46, 0.45, 0.76],
        [0.58, 0.55, 0.9],
        [0.68, 0.63, 0.98],
        [0.76, 0.6, 0.88],
        [0.8, 0.46, 0.7],
    ];
    let sections: Vec<[f32; 4]> = body
        .iter()
        .map(|&[t, top, half]| {
            let top = top * height;
            [at(t), 0.35 * top, 0.65 * top, half * w]
        })
        .collect();
    let sections = if lod == Lod::Far {
        vec![
            sections[0],
            sections[3],
            sections[5],
            sections[8],
            sections[10],
        ]
    } else {
        sections
    };
    crate::geometry::profile(m.smooth_part(SPHINX_STONE), &sections, 0.0);
    if lod != Lod::Far {
        // The hind legs folded along the lower flanks: the thigh swelling out of the haunch, and
        // the shin and paw lying forward along the ground beside the waist, so the haunch reads
        // from the side. `[t along, centre / height, vertical radius / height, half-thickness / w]`.
        let thigh = [
            [0.02, 0.16, 0.08, 0.08],
            [0.07, 0.2, 0.24, 0.17],
            [0.15, 0.19, 0.26, 0.19],
            [0.23, 0.12, 0.15, 0.14],
            [0.3, 0.05, 0.06, 0.08],
        ];
        let shin = [
            [0.2, 0.04, 0.05, 0.09],
            [0.3, 0.045, 0.06, 0.1],
            [0.4, 0.035, 0.05, 0.09],
            [0.44, 0.02, 0.02, 0.05],
        ];
        for side in [-1.0, 1.0] {
            for (limb, z) in [(&thigh[..], 0.97), (&shin[..], 0.86)] {
                let sections: Vec<[f32; 4]> = limb
                    .iter()
                    .map(|&[t, y, r, half]| [at(t), y * height, r * height, half * w])
                    .collect();
                crate::geometry::profile(m.smooth_part(SPHINX_STONE), &sections, side * z * w);
            }
        }
    }
    // The head under the nemes, and the neck below it: the harder, paler bed (Member III).
    let head_x = at(0.76);
    {
        let b = m.part(SPHINX_HEAD);
        // The neck, and the nemes flaring out over the shoulders behind the head.
        b.cuboid(
            Vec3::new(head_x, 0.62 * height, 0.0),
            Vec3::new(0.08 * length, 0.24 * height, 0.28 * width),
            Quat::IDENTITY,
        );
        crate::geometry::profile(
            b,
            &[
                [
                    head_x - 0.06 * length,
                    0.66 * height,
                    0.06 * height,
                    0.24 * width,
                ],
                [
                    head_x - 0.035 * length,
                    0.78 * height,
                    0.16 * height,
                    0.24 * width,
                ],
                [
                    head_x + 0.01 * length,
                    0.83 * height,
                    0.17 * height,
                    0.22 * width,
                ],
                [
                    head_x + 0.045 * length,
                    0.81 * height,
                    0.15 * height,
                    0.17 * width,
                ],
            ],
            0.0,
        );
    }
    if lod != Lod::Far {
        // Forelegs and paws, stretched forward (refaced in later stone, a shade darker).
        let b = m.part(SPHINX_PAWS);
        for side in [-1.0, 1.0] {
            b.cuboid(
                Vec3::new(at(0.9), 0.1 * height, side * 0.24 * width),
                Vec3::new(0.24 * length, 0.2 * height, 0.2 * width),
                Quat::IDENTITY,
            );
        }
        // The nemes' lappets either side of the face.
        let b = m.part(SPHINX_HEAD);
        for side in [-1.0, 1.0] {
            b.cuboid(
                Vec3::new(head_x + 0.035 * length, 0.66 * height, side * 0.19 * width),
                Vec3::new(0.03 * length, 0.26 * height, 0.06 * width),
                Quat::IDENTITY,
            );
        }
        // The face, and the nose where it survives.
        let face_x = head_x + 0.055 * length;
        b.cuboid(
            Vec3::new(face_x, 0.78 * height, 0.0),
            Vec3::new(0.012 * length, 0.2 * height, 0.2 * width),
            Quat::IDENTITY,
        );
        if flag(params, "nose") {
            b.cuboid(
                Vec3::new(face_x + 0.012 * length, 0.76 * height, 0.0),
                Vec3::new(0.015 * length, 0.06 * height, 0.05 * width),
                Quat::IDENTITY,
            );
        }
        if flag(params, "roman_stair") {
            let s = m.part([186, 160, 120]);
            for k in 0..6 {
                s.cuboid(
                    Vec3::new(
                        length / 2.0 + 6.0 + k as f32 * 1.5,
                        0.25 + k as f32 * 0.5,
                        0.0,
                    ),
                    Vec3::new(1.5, 0.5 + k as f32 * 1.0, 12.0),
                    Quat::IDENTITY,
                );
            }
        }
    }
    let body_h = 0.5 * height;
    // Sand banked against it: to the shoulders over the whole body, or the rear only once the
    // front was dug out.
    match text(params, "sand").unwrap_or("clear") {
        "shoulders" => sand(&mut m, x0 - 8.0, length / 2.0 + 8.0, 0.75 * height, width),
        "front" => sand(&mut m, x0 - 8.0, x0 + 0.62 * length, 0.75 * height, width),
        _ => {}
    }
    m.collide(
        Vec3::new(x0 + 0.4 * length, 0.4 * body_h, 0.0),
        Vec3::new(0.8 * length, 0.8 * body_h, width),
    );
    m.collide(
        Vec3::new(x0 + 0.74 * length, 0.5 * (body_h + height), 0.0),
        Vec3::new(0.14 * length, height - body_h, 0.45 * width),
    );
    m.collide(
        Vec3::new(x0 + 0.9 * length, 0.12 * height, 0.0),
        Vec3::new(0.24 * length, 0.24 * height, 0.7 * width),
    );
    Some(m)
}

/// A drift of sand from `x0` to `x1`, `depth` deep at the body, sloping out on every side.
fn sand(m: &mut Model, x0: f32, x1: f32, depth: f32, width: f32) {
    // A rounded drift: elliptical sections sunk well below the ground, so the top is a low dome
    // and the flanks run out into the desert; the ends taper over `spread`.
    let spread = 1.6 * depth;
    let half = 0.5 * width + 6.0 + spread;
    let (sink, radius) = (0.9 * depth, 1.9 * depth);
    let section = |x: f32, share: f32| [x, -sink * share, radius * share, half * share.sqrt()];
    let sections = [
        section(x0 - spread, 0.2),
        section(x0, 0.85),
        section(x0 + 0.25 * (x1 - x0), 1.0),
        section(x1 - 0.25 * (x1 - x0), 1.0),
        section(x1, 0.85),
        section(x1 + spread, 0.2),
    ];
    crate::geometry::profile(m.smooth_part(SAND), &sections, 0.0);
    let mid = Vec3::new(0.5 * (x0 + x1), 0.0, 0.0);
    m.collide(
        mid + Vec3::Y * depth / 2.0,
        Vec3::new(x1 - x0, depth, width + 12.0),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::landmarks::table::shipped;

    /// The signed volume of a closed, outward-wound triangle soup.
    fn volume(m: &Model) -> f32 {
        m.triangles().map(|[a, b, c]| a.dot(b.cross(c)) / 6.0).sum()
    }

    #[test]
    fn every_shipped_stage_builds_at_every_lod() {
        for e in &shipped().entries {
            // A moved stage is never drawn at its old footprint.
            let drawn = e.stages.iter().filter(|s| s.state.has_footprint());
            for s in drawn {
                for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                    let m = build(&s.model, &s.params, lod)
                        .unwrap_or_else(|| panic!("{} {} {lod:?}", e.id, s.model));
                    assert!(m.triangles().all(|t| t.iter().all(|p| p.is_finite())));
                    assert!(volume(&m) > 0.0, "{} {} {lod:?}", e.id, s.from);
                    // A surveyed turf mesh supplies its own triangle-interpolated flight floor.
                    if s.model != "surveyed_mound" {
                        assert!(!m.colliders.is_empty(), "{} {} {lod:?}", e.id, s.from);
                    }
                    let meshes = m.meshes();
                    assert!(!meshes.is_empty());
                    assert!(meshes.iter().all(|(_, mesh)| mesh.count_vertices() > 0));
                    // One mesh per colour.
                    for (i, (c, _)) in meshes.iter().enumerate() {
                        assert!(meshes[..i].iter().all(|(d, _)| d != c));
                    }
                }
            }
        }
    }

    #[test]
    fn every_fixed_stage_builds_with_its_street_ends() {
        // On fixed ground the shell adds `approach_end_m` (the drawn ground's height at the
        // footprint's two ends) to the stage's params before it builds, so a generator that
        // refuses unknown params draws nothing in the game though it builds in the tests above.
        let mut refused = Vec::new();
        for e in &shipped().entries {
            if e.ground.kind != timefly_core::landmarks::GroundKind::Fixed {
                continue;
            }
            for s in e.stages.iter() {
                if !s.state.has_footprint() {
                    continue;
                }
                let mut params = s.params.clone();
                params.insert("approach_end_m".into(), serde_json::json!([0.5, 12.0]));
                if build(&s.model, &params, Lod::Full).is_none() {
                    refused.push(format!("{} {} {}", e.id, s.model, s.from));
                }
            }
        }
        assert!(refused.is_empty(), "{refused:#?}");
    }

    #[test]
    fn surfaces_over_a_pad_clear_the_seat() {
        // The seat sinks a pad's landmark EMBED_M below the ground, so a level surface laid
        // just over its base (water, paving, a lawn) lies under the pad or fights it at range.
        assert!(f64::from(GROUND_TOP_M) >= crate::landmarks::EMBED_M + 0.25 - 1e-6);
        let mut low = Vec::new();
        for e in &shipped().entries {
            if e.ground.kind != timefly_core::landmarks::GroundKind::Pad {
                continue;
            }
            for s in e.stages.iter() {
                if !s.state.has_footprint() {
                    continue;
                }
                // The outer turf of a surveyed mound blends continuously into its seat.
                if s.model == "surveyed_mound" {
                    continue;
                }
                let Some(m) = build(&s.model, &s.params, Lod::Mid) else {
                    continue;
                };
                let area: f32 = m
                    .triangles()
                    .filter(|[a, b, c]| {
                        // Level and facing up: a laid surface, not a hill's gentle flank.
                        let up = (b - a).cross(c - a).y > 0.0;
                        let level = (a.y - b.y).abs().max((a.y - c.y).abs()) < 1e-3;
                        up && level && a.y > 0.01 && a.y < GROUND_TOP_M - 1e-3
                    })
                    .map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0)
                    .sum();
                if area > 25.0 {
                    low.push(format!("{} {} ({area:.0} m²)", e.id, s.from));
                }
            }
        }
        assert!(low.is_empty(), "{low:#?}");
    }

    #[test]
    fn a_step_pyramid_climbs_in_its_platforms() {
        let mut p = Map::new();
        p.insert("base_m".into(), 31.24.into());
        p.insert("height_m".into(), 21.2.into());
        p.insert("casing".into(), "steps".into());
        p.insert("steps".into(), 4.into());
        let m = build("pyramid", &p, Lod::Full).unwrap();
        // Horizontal faces at the ground, the three ledges and the top.
        let mut ledges: Vec<i32> = m
            .triangles()
            .filter(|[a, b, c]| (b - a).cross(c - a).normalize().y > 0.99)
            .map(|[a, _, _]| (a.y * 10.0).round() as i32)
            .collect();
        ledges.sort_unstable();
        ledges.dedup();
        assert_eq!(ledges, [0, 53, 106, 159, 212]);
        // Inside the slope line: never wider than the base, the top tier an eighth of it.
        let widest = m
            .triangles()
            .flatten()
            .map(|v| v.x.abs())
            .fold(0.0, f32::max);
        assert!((widest - 15.62).abs() < 0.01);
        assert!(volume(&m) > 0.0);
    }

    #[test]
    fn a_smooth_pyramid_has_the_volume_of_a_pyramid() {
        let mut p = Map::new();
        p.insert("base_m".into(), 230.3.into());
        p.insert("height_m".into(), 146.6.into());
        p.insert("casing".into(), "smooth".into());
        let m = build("pyramid", &p, Lod::Full).unwrap();
        let expected = 230.3f32 * 230.3 * 146.6 / 3.0;
        assert!((volume(&m) / expected - 1.0).abs() < 1e-3, "{}", volume(&m));
    }

    #[test]
    fn the_stripped_core_steps_and_stays_inside_the_casing() {
        let khufu = shipped()
            .entries
            .iter()
            .find(|e| e.id == "giza-khufu")
            .unwrap();
        let [smooth, stripped] = [0, 1].map(|i| &khufu.stages[i]);
        let a = build(&smooth.model, &smooth.params, Lod::Full).unwrap();
        let b = build(&stripped.model, &stripped.params, Lod::Full).unwrap();
        assert!(volume(&b) < volume(&a));
        let top = |m: &Model| m.triangles().flatten().map(|p| p.y).fold(0.0, f32::max);
        assert!((top(&a) - 146.6).abs() < 0.01);
        assert!((top(&b) - 138.5).abs() < 0.01);
        // About one riser a metre, four quads each.
        assert!(b.triangles().count() > 4 * 2 * 130);
        let far = build(&stripped.model, &stripped.params, Lod::Far).unwrap();
        assert!(far.triangles().count() < 20);
    }

    #[test]
    fn the_sphinx_shows_its_stages() {
        let sphinx = shipped()
            .entries
            .iter()
            .find(|e| e.id == "giza-sphinx")
            .unwrap();
        let tris = |i: usize| {
            let s = &sphinx.stages[i];
            build(&s.model, &s.params, Lod::Full)
                .unwrap()
                .triangles()
                .count()
        };
        let by_sand = |sand: &str| {
            sphinx
                .stages
                .iter()
                .position(|s| s.params.get("sand").and_then(Value::as_str) == Some(sand))
                .unwrap()
        };
        // Sand adds a drift; the clear stage has none.
        assert!(tris(by_sand("shoulders")) > tris(by_sand("clear")));
    }

    #[test]
    fn tiers_follow_distance() {
        assert_eq!(lod_at(10.0, 230.0), Some(Lod::Full));
        assert_eq!(lod_at(2_000.0, 230.0), Some(Lod::Mid));
        assert_eq!(lod_at(20_000.0, 230.0), Some(Lod::Far));
        assert_eq!(lod_at(40_000.0, 230.0), None);
        assert_eq!(lod_at(5_000.0, 20.0), None);
    }

    #[test]
    fn unknown_models_build_nothing() {
        assert!(build("no-such-model", &Map::new(), Lod::Full).is_none());
    }
}
