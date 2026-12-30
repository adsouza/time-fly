//! The tree class's builders: broadleaf, conifer, palm, tree fern, ginkgo, giant clubmoss,
//! giant horsetail and *Prototaxites*. Each variant's layout (trunk, lobes, tiers, fronds) is
//! drawn once from its seed and shared by both LODs, so the low mesh stands where the full one
//! did.

pub(super) mod fruit;
pub(super) mod regional;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::OnceLock;

use bevy::prelude::*;
use timefly_core::vegetation::kinds::{PLANT_VARIANTS, PlantKind};

use super::PlantVariantMeshes;
use super::build::{Normals, PlantBuilder, Rng, Tube, arc, frond, heading, pinnate};
use super::low;
use crate::plants::material::{LEAF_CANOPY, LEAF_CHERRY, LEAF_JACARANDA, PlantPart};
use crate::scene::PlantLod;

/// Bark's sway on a tree: none at the base, rising with the square of the height (a trunk
/// bends near its top), `top` at the top.
fn bark_sway(top: f32) -> impl Fn(Vec3) -> f32 {
    move |p: Vec3| top * p.y.clamp(0.0, 1.0).powf(1.5)
}

/// A trunk's spine from the ground to `top`, bowed sideways by `bow` (share of its length) in
/// horizontal direction `bow_dir`, in `n` segments.
fn trunk_spine(top: Vec3, bow: f32, bow_dir: Vec3, n: usize) -> Vec<Vec3> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            top * t + bow_dir * (bow * top.y * (PI * t).sin())
        })
        .collect()
}

/// Radii along a trunk of `n` segments: `base` at the ground (with a flare below the first
/// ring), narrowing to `tip`.
fn trunk_radii(base: f32, tip: f32, flare: f32, n: usize) -> Vec<f32> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let r = base + (tip - base) * t.powf(0.8);
            if i == 0 { r * (1.0 + flare) } else { r }
        })
        .collect()
}

/// The middle of a branch from `from` to `to`, rising through a midpoint lifted by `lift`.
fn branch_spine(from: Vec3, to: Vec3, lift: f32) -> [Vec3; 3] {
    [from, (from + to) / 2.0 + Vec3::Y * lift, to]
}

/// A five-sided branch from `from` to `to`, rising through a midpoint lifted by `lift`,
/// `radius.0` to `radius.1` across, its bark swaying `sway` at the top.
fn branch(b: &mut PlantBuilder, from: Vec3, to: Vec3, lift: f32, radius: (f32, f32), sway: f32) {
    let spine = branch_spine(from, to, lift).to_vec();
    let (r0, r1) = radius;
    let radius = vec![r0, (r0 + r1) / 2.0, r1];
    b.tube(
        PlantPart::Bark,
        &Tube::along(spine, radius, 5, bark_sway(sway)),
        |_, _| 1.0,
    );
}

/// A crown's leafy lobe: its centre and radius.
#[derive(Copy, Clone, Debug)]
struct Lobe {
    centre: Vec3,
    radius: f32,
}

fn leaf_sample(rng: &mut Rng, lobe: Lobe, size: f32) -> (Vec3, Vec3, f32, f32) {
    let mut d = rng.direction();
    d.y = d.y.abs() * 0.8 + d.y * 0.2;
    let centre = lobe.centre + d * lobe.radius * rng.range(0.35, 1.0);
    let facing = (d + rng.direction() * 0.6).normalize_or(Vec3::Y);
    let half = lobe.radius * size * rng.range(0.8, 1.15);
    (centre, facing, half, rng.range(0., TAU))
}

/// The leaf cards on a limb, and half their width as a share of its leaves' reach.
const BROADLEAF_CARDS: usize = 14;
const BROADLEAF_CARD: f32 = 0.72;
/// Rest positions of the full-detail leaf cards, shared by all browsers.
pub fn browse_leaves(kind: PlantKind, variant: usize) -> &'static [Vec3] {
    use super::PLANT_VARIANTS;
    use std::sync::OnceLock;
    static LEAVES: [[OnceLock<Vec<Vec3>>; PLANT_VARIANTS]; 2] =
        [const { [const { OnceLock::new() }; PLANT_VARIANTS] }; 2];
    let acacia = kind == PlantKind::Acacia;
    LEAVES[usize::from(acacia)][variant].get_or_init(|| {
        // Read the final, height-normalised cards so a browser's muzzle
        // reaches the rendered leaf even on a very flat umbrella crown.
        let mesh = if acacia {
            regional::woodland(kind, variant, PlantLod::Full)
        } else {
            broadleaf(variant, PlantLod::Full)
        };
        let foliage = mesh.foliage.unwrap();
        let mut leaves: Vec<Vec3> = foliage
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|q| (Vec3::from(q[0]) + Vec3::from(q[2])) * 0.5)
            .collect();
        leaves.sort_by(|a, b| b.xz().length_squared().total_cmp(&a.xz().length_squared()));
        leaves
    })
}

/// Leaf cards scattered over `lobe`: their centres inside it, facing roughly out of the
/// crown whose envelope is `(centre, radii)`, shaded as that ellipsoid; each `size` of the
/// lobe's radius, swaying `sway.0 + sway.1 × height`.
fn leaf_clump(
    b: &mut PlantBuilder,
    rng: &mut Rng,
    lobe: Lobe,
    cards: usize,
    (crown, extent): (Vec3, Vec3),
    size: f32,
    sway: (f32, f32),
) {
    for _ in 0..cards {
        let (centre, facing, half, spin) = leaf_sample(rng, lobe, size);
        let out = (centre - crown) / extent;
        let normal = (out.normalize_or(Vec3::Y) + Vec3::Y * 0.35).normalize();

        let w = sway.0 + sway.1 * centre.y.clamp(0.0, 1.0);
        b.leaf_card(centre, facing, spin, Vec2::splat(half), normal, w);
    }
}

/// The lobes' envelope: the centre and radii of the ellipsoid holding them.
fn envelope(lobes: &[Lobe]) -> (Vec3, Vec3) {
    let lo = lobes
        .iter()
        .map(|l| l.centre - Vec3::splat(l.radius))
        .fold(Vec3::MAX, Vec3::min);
    let hi = lobes
        .iter()
        .map(|l| l.centre + Vec3::splat(l.radius))
        .fold(Vec3::MIN, Vec3::max);
    ((lo + hi) / 2.0, (hi - lo) / 2.0)
}

// --- Broadleaf -------------------------------------------------------------------------------

/// The sway of a broadleaf tree's bark at its top, how far its limbs are lifted in the middle,
/// and their radius from the trunk to the end.
const BROADLEAF_SWAY: f32 = 0.45;
const BROADLEAF_LIFT: f32 = 0.03;
const BROADLEAF_LIMB_R: (f32, f32) = (0.018, 0.007);

/// A broadleaf tree's layout.
struct Broadleaf {
    trunk_top: Vec3,
    bow: f32,
    bow_dir: Vec3,
    base_r: f32,
    lobes: Vec<Lobe>,
    /// Where each lobe's branch leaves the trunk.
    forks: Vec<Vec3>,
}

impl Broadleaf {
    /// The trunk's spine and radii.
    fn trunk(&self) -> (Vec<Vec3>, Vec<f32>) {
        (
            trunk_spine(self.trunk_top, self.bow, self.bow_dir, 4),
            trunk_radii(self.base_r, self.base_r * 0.55, 0.35, 4),
        )
    }
}

/// A broadleaf crown's trunk height, its middle's height, its radius and half its depth, its lean
/// and how many limbs carry it.
type Crown = (f32, f32, f32, f32, f32, usize);
/// Round (oak), tall oval (beech), broad and leaning (spreading).
const BROADLEAF_CROWNS: [Crown; 3] = [
    (0.42, 0.64, 0.36, 0.30, 0.0, 5),
    (0.38, 0.62, 0.25, 0.36, 0.0, 6),
    (0.42, 0.68, 0.42, 0.26, 0.09, 6),
];
/// A cherry forks low and spreads as wide as it is tall: a dome, a vase, an old leaning tree.
const CHERRY_CROWNS: [Crown; 3] = [
    (0.26, 0.62, 0.48, 0.28, 0.0, 7),
    (0.3, 0.64, 0.4, 0.32, 0.0, 6),
    (0.24, 0.62, 0.54, 0.24, 0.08, 7),
];
/// A jacaranda's limbs rise from a bare trunk to an open umbrella.
const JACARANDA_CROWNS: [Crown; 3] = [
    (0.36, 0.7, 0.5, 0.24, 0.0, 6),
    (0.4, 0.7, 0.42, 0.27, 0.05, 6),
    (0.32, 0.68, 0.55, 0.22, 0.08, 7),
];

fn broadleaf_layout(kind: PlantKind, v: usize) -> Broadleaf {
    // The vines hang on the plain tree.
    let (kind, crowns) = match kind {
        PlantKind::CherryTree => (kind, CHERRY_CROWNS),
        PlantKind::Jacaranda => (kind, JACARANDA_CROWNS),
        _ => fruit::crowns(kind).map_or((PlantKind::BroadleafTree, BROADLEAF_CROWNS), |crowns| {
            (kind, crowns)
        }),
    };
    let mut rng = Rng::new(kind, v);
    let (trunk_h, centre_y, radius, height, lean, count) = crowns[v];
    let lean_dir = heading(rng.range(0.0, TAU));
    let trunk_top = Vec3::new(0.0, trunk_h, 0.0) + lean_dir * lean;
    let centre = Vec3::new(0.0, centre_y, 0.0) + lean_dir * (lean * 1.3);
    let turn = rng.range(0.0, TAU);
    let mut lobes = Vec::with_capacity(count + 1);
    let mut forks = Vec::with_capacity(count + 1);
    for k in 0..count {
        let a = turn + TAU * (k as f32 + rng.range(-0.25, 0.25)) / count as f32;
        let up = rng.range(-0.35, 0.55);
        let d = heading(a) * (1.0 - up.abs() * 0.5);
        let c = centre + Vec3::new(d.x * radius * 0.58, up * height * 0.6, d.z * radius * 0.58);
        lobes.push(Lobe {
            centre: c,
            radius: radius * rng.range(0.42, 0.55),
        });
        let fork_y = trunk_h * rng.range(0.85, 1.05);
        forks.push(Vec3::new(0.0, fork_y, 0.0) + lean_dir * (lean * fork_y / trunk_h));
    }
    // A crowning lobe on top.
    lobes.push(Lobe {
        centre: centre + Vec3::Y * height * 0.55,
        radius: radius * 0.5,
    });
    forks.push(trunk_top);
    Broadleaf {
        trunk_top,
        bow: rng.range(0.02, 0.06),
        bow_dir: heading(rng.range(0.0, TAU)),
        base_r: 0.045,
        lobes,
        forks,
    }
}

pub(super) fn broadleaf(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    broadleaf_canopy(PlantKind::BroadleafTree, v, lod)
}

/// A tree in flower: a cherry, most of its leaf cards blossom and from afar all of them, or a
/// jacaranda before its leaves come.
pub(super) fn in_flower(kind: PlantKind) -> fn(usize, PlantLod) -> PlantVariantMeshes {
    match kind {
        PlantKind::Jacaranda => |v, lod| broadleaf_canopy(PlantKind::Jacaranda, v, lod),
        _ => |v, lod| broadleaf_canopy(PlantKind::CherryTree, v, lod),
    }
}

pub(super) fn vine_tree(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    broadleaf_canopy(PlantKind::VineTree, v, lod)
}

fn broadleaf_tone(kind: PlantKind) -> f32 {
    match kind {
        PlantKind::CherryTree => LEAF_CHERRY,
        PlantKind::Jacaranda => LEAF_JACARANDA,
        _ => fruit::leaves(kind).unwrap_or(LEAF_CANOPY),
    }
}

fn broadleaf_canopy(kind: PlantKind, v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let l = broadleaf_layout(kind, v);
    let tone = broadleaf_tone(kind);
    let (crown, extent) = envelope(&l.lobes);
    match lod {
        PlantLod::Full | PlantLod::Mid => broadleaf_near(kind, v, lod).finish(),
        PlantLod::Low => {
            let mut b = PlantBuilder::new(Normals::OutOfAxis);
            b.leaf_tone(tone);
            low::trunk(
                &mut b,
                l.trunk_top,
                l.base_r,
                l.base_r * 0.6,
                bark_sway(0.45),
            );
            low::dome_crown(&mut b, crown, extent, |y| 0.1 + 0.45 * y);
            b.finish()
        }
    }
}

/// The tree as it is up close, before it is made one unit tall.
fn broadleaf_near(kind: PlantKind, v: usize, lod: PlantLod) -> PlantBuilder {
    let l = broadleaf_layout(kind, v);
    let tone = broadleaf_tone(kind);
    let (crown, extent) = envelope(&l.lobes);
    let mut b = PlantBuilder::detailed(lod);
    b.leaf_tone(tone);
    let mut rng = Rng::new(PlantKind::BroadleafTree, v + 16);
    let (spine, radii) = l.trunk();
    let (cards, size) = fruit::cards(kind);
    b.tube(
        PlantPart::Bark,
        &Tube::along(spine, radii, 7, bark_sway(BROADLEAF_SWAY)),
        |_, _| 1.0,
    );
    for (lobe, fork) in l.lobes.iter().zip(&l.forks) {
        branch(
            &mut b,
            *fork,
            lobe.centre,
            BROADLEAF_LIFT,
            BROADLEAF_LIMB_R,
            BROADLEAF_SWAY,
        );
        leaf_clump(
            &mut b,
            &mut rng,
            *lobe,
            cards,
            (crown, extent),
            size,
            (0.1, 0.45),
        );
    }
    fruit::hang(&mut b, &l, (kind, v), lod);
    // Lianas are too fine to see past the full mesh's range.
    if kind == PlantKind::VineTree && lod == PlantLod::Full {
        regional::vines(&mut b, &l, v);
    }
    b
}

// --- Conifer ---------------------------------------------------------------------------------

/// One of a conifer's skirts: where it leaves the trunk, its reach and its droop.
#[derive(Copy, Clone, Debug)]
struct Tier {
    top: Vec3,
    reach: f32,
    droop: f32,
    phase: f32,
}

struct Conifer {
    trunk_top: Vec3,
    base_r: f32,
    tiers: Vec<Tier>,
    sides: usize,
}

fn conifer_layout(v: usize) -> Conifer {
    let mut rng = Rng::new(PlantKind::ConiferTree, v);
    let mut tiers = Vec::new();
    match v {
        // A spruce: a narrow cone of eight drooping skirts down to near the ground.
        0 => {
            for k in 0..8 {
                let t = k as f32 / 7.0;
                let y = 0.2 + 0.72 * t;
                tiers.push(Tier {
                    top: Vec3::new(0.0, y, 0.0),
                    reach: 0.2 * (1.0 - t * 0.85) * rng.range(0.9, 1.1),
                    droop: 0.17 * (1.0 - t * 0.5),
                    phase: rng.range(0.0, TAU),
                });
            }
        }
        // A pine: a tall bare trunk, a few broad flat pads high up, set off the axis.
        1 => {
            for k in 0..5 {
                let t = k as f32 / 4.0;
                let y = 0.6 + 0.33 * t;
                let off = heading(rng.range(0.0, TAU)) * rng.range(0.02, 0.07) * (1.0 - t);
                tiers.push(Tier {
                    top: Vec3::new(off.x, y, off.z),
                    reach: (0.17 - 0.08 * t) * rng.range(0.85, 1.15),
                    droop: 0.06,
                    phase: rng.range(0.0, TAU),
                });
            }
        }
        // A fir: broad sweeping skirts, a little lean.
        _ => {
            let lean = heading(rng.range(0.0, TAU)) * 0.03;
            for k in 0..7 {
                let t = k as f32 / 6.0;
                let y = 0.15 + 0.76 * t;
                tiers.push(Tier {
                    top: Vec3::new(0.0, y, 0.0) + lean * t,
                    reach: 0.27 * (1.0 - t * 0.8) * rng.range(0.9, 1.1),
                    droop: 0.2 * (1.0 - t * 0.4),
                    phase: rng.range(0.0, TAU),
                });
            }
        }
    }
    // No skirt's rim reaches the ground.
    for t in &mut tiers {
        t.droop = t.droop.min(t.top.y - 0.03);
    }
    let top = tiers.last().unwrap().top;
    Conifer {
        trunk_top: Vec3::new(top.x, top.y + 0.08, top.z),
        base_r: 0.032,
        tiers,
        sides: [10, 9, 11][v],
    }
}

pub(super) fn conifer(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let l = conifer_layout(v);
    // Foliage sways a little more than the trunk beside it, but never at the ground.
    let foliage_sway = |p: Vec3| (0.08 + 0.42 * p.y.clamp(0.0, 1.0)) * (p.y / 0.05).clamp(0.0, 1.0);
    match lod {
        PlantLod::Full | PlantLod::Mid => {
            let mut b = PlantBuilder::detailed(lod);
            let mut rng = Rng::new(PlantKind::ConiferTree, v + 16);
            let spine = trunk_spine(l.trunk_top, 0.0, Vec3::X, 4);
            let radii = trunk_radii(l.base_r, 0.006, 0.3, 4);
            b.tube(
                PlantPart::Bark,
                &Tube::along(spine, radii, 6, bark_sway(0.4)),
                |_, _| 1.0,
            );
            for tier in &l.tiers {
                // A skirt: from the trunk down and out, its rim toothed.
                if tier.top.xz().length() > 1e-3 {
                    let foot = Vec3::new(0.0, tier.top.y - 0.04, 0.0);
                    branch(&mut b, foot, tier.top, 0.0, (0.012, 0.006), 0.4);
                }
                let spine = vec![
                    tier.top,
                    tier.top - Vec3::Y * (tier.droop * 0.4),
                    tier.top - Vec3::Y * tier.droop,
                ];
                let radius = vec![0.0, tier.reach * 0.6, tier.reach];
                let teeth: Vec<f32> = (0..l.sides).map(|_| rng.range(0.85, 1.12)).collect();
                b.tube(
                    PlantPart::Leaf,
                    &Tube::along(spine, radius, l.sides, foliage_sway).phase(tier.phase),
                    |ring, side| match ring {
                        2 if side % 2 == 1 => 0.72 * teeth[side],
                        2 => teeth[side],
                        _ => 0.92 + 0.16 * teeth[side] - 0.08,
                    },
                );
            }
            // The leader: a short spike above the top skirt.
            let top = l.tiers.last().unwrap().top;
            let spine = vec![top - Vec3::Y * 0.02, l.trunk_top];
            b.tube(
                PlantPart::Leaf,
                &Tube::along(spine, vec![0.025, 0.0], 5, foliage_sway),
                |_, _| 1.0,
            );
            b.finish()
        }
        PlantLod::Low => {
            let mut b = PlantBuilder::new(Normals::OutOfAxis);
            low::trunk(
                &mut b,
                l.trunk_top * 0.6,
                l.base_r,
                l.base_r * 0.6,
                bark_sway(0.4),
            );
            // Three stacked crossed triangles, each holding a third of the skirts.
            let n = l.tiers.len();
            for g in 0..3 {
                let group = &l.tiers[g * n / 3..((g + 1) * n / 3).max(g * n / 3 + 1)];
                let base = group
                    .iter()
                    .map(|t| t.top.y - t.droop)
                    .fold(f32::MAX, f32::min);
                let reach = group
                    .iter()
                    .map(|t| t.reach + t.top.xz().length())
                    .fold(0.0, f32::max);
                let apex = if g == 2 {
                    l.trunk_top.y
                } else {
                    group.last().unwrap().top.y + 0.05
                };
                let turn = l.tiers[0].phase;
                for k in 0..2 {
                    let right = heading(turn + FRAC_PI_2 * k as f32);
                    low::upright(
                        &mut b,
                        PlantPart::Leaf,
                        false,
                        right,
                        &[(base, reach), (apex, 0.0)],
                        |y| 0.08 + 0.42 * y,
                    );
                }
            }
            b.finish()
        }
    }
}

// --- Palms and tree ferns --------------------------------------------------------------------

/// A frond in a crown: its heading, how steeply it leaves, how far it bends over, its length.
#[derive(Copy, Clone, Debug)]
struct Frond {
    heading: f32,
    rise: f32,
    droop: f32,
    length: f32,
}

/// A trunk crowned with fronds (palms, tree ferns, seed ferns, cycads).
struct Crowned {
    trunk: Vec<Vec3>,
    radii: Vec<f32>,
    fronds: Vec<Frond>,
    width: f32,
    fold: f32,
    segments: usize,
    gap: f32,
}

impl Crowned {
    fn top(&self) -> Vec3 {
        *self.trunk.last().unwrap()
    }

    fn frond_spine(&self, f: &Frond, segments: usize) -> Vec<Vec3> {
        arc(
            self.top(),
            heading(f.heading),
            f.length,
            f.rise,
            f.droop,
            segments,
        )
    }

    /// The full mesh: the trunk (ringed or shaggy by `shape`) and every frond.
    fn full(
        &self,
        lod: PlantLod,
        bark_top: f32,
        sway: (f32, f32),
        shape: impl Fn(usize, usize) -> f32,
    ) -> PlantVariantMeshes {
        self.build(lod, bark_top, sway, shape).finish()
    }

    /// [`Crowned::full`], to be added to.
    fn build(
        &self,
        lod: PlantLod,
        bark_top: f32,
        sway: (f32, f32),
        shape: impl Fn(usize, usize) -> f32,
    ) -> PlantBuilder {
        let mut b = PlantBuilder::detailed(lod);
        b.tube(
            PlantPart::Bark,
            &Tube::along(
                self.trunk.clone(),
                self.radii.clone(),
                7,
                bark_sway(bark_top),
            ),
            shape,
        );
        for f in &self.fronds {
            let spine = self.frond_spine(f, self.segments);
            let (w, gap) = (self.width, self.gap);
            b.ribbon(
                PlantPart::Frond,
                &frond(spine, |i, t| pinnate(t, i, w, gap), sway, self.fold),
            );
        }
        b
    }

    /// The low mesh: a three-sided trunk and up to `count` fronds as bent diamonds.
    fn low(&self, count: usize, bark_top: f32, sway: (f32, f32)) -> PlantVariantMeshes {
        let mut b = PlantBuilder::new(Normals::OutOfAxis);
        let r = self.radii[0];
        low::trunk(
            &mut b,
            self.top(),
            r,
            *self.radii.last().unwrap(),
            bark_sway(bark_top),
        );
        let step = self.fronds.len() as f32 / count as f32;
        for k in 0..count.min(self.fronds.len()) {
            let f = &self.fronds[(k as f32 * step) as usize];
            let spine = self.frond_spine(f, 2);
            let w = self.width * 1.1;
            b.ribbon(
                PlantPart::Frond,
                &frond(spine, |i, _| if i == 1 { w } else { 0.0 }, sway, 0.0),
            );
        }
        b.finish()
    }
}

/// Fronds round a crown: `count`, evenly turned with jitter, each from `rise` and `droop`
/// ranges, `length` long (±10%).
fn crown_fronds(
    rng: &mut Rng,
    count: usize,
    rise: (f32, f32),
    droop: (f32, f32),
    length: f32,
) -> Vec<Frond> {
    let turn = rng.range(0.0, TAU);
    (0..count)
        .map(|k| Frond {
            heading: turn + TAU * (k as f32 + rng.range(-0.2, 0.2)) / count as f32,
            rise: rng.range(rise.0, rise.1),
            droop: rng.range(droop.0, droop.1),
            length: length * rng.range(0.9, 1.1),
        })
        .collect()
}

fn palm_layout(v: usize) -> Crowned {
    let mut rng = Rng::new(PlantKind::Palm, v);
    // A curving coconut, a straight royal palm, a short stout date palm.
    let (height, bow, base_r, tip_r, count, length, segments) = [
        (0.8, 0.2, 0.03, 0.022, 11, 0.42, 10),
        (0.84, 0.03, 0.034, 0.03, 10, 0.34, 10),
        (0.6, 0.06, 0.05, 0.042, 14, 0.38, 8),
    ][v];
    let bow_dir = heading(rng.range(0.0, TAU));
    let segs = 7;
    let trunk: Vec<Vec3> = (0..=segs)
        .map(|i| {
            let t = i as f32 / segs as f32;
            Vec3::Y * (height * t) + bow_dir * (bow * height * t * t)
        })
        .collect();
    let radii = (0..=segs)
        .map(|i| {
            let t = i as f32 / segs as f32;
            let r = base_r + (tip_r - base_r) * t;
            if i == 0 { r * 1.4 } else { r }
        })
        .collect();
    let fronds = crown_fronds(&mut rng, count, (0.45, 0.95), (1.7, 2.5), length);
    Crowned {
        trunk,
        radii,
        fronds,
        width: 0.06,
        fold: 0.45,
        segments,
        gap: 0.5,
    }
}

/// Fruit hangs on the outside of the curved coconut palm, clear of its
/// bowed trunk. Royal and date palms have different crowns and no coconuts.
pub(crate) fn coconut_socket(variant: usize, height: f32) -> Option<(Vec3, f32)> {
    if variant != 0 {
        return None;
    }
    let layout = palm_layout(variant);
    let top = layout.top();
    let outward = Vec3::new(top.x, 0., top.z).normalize();
    let radius = layout.radii.last().copied()? * height;
    Some((
        top * height + outward * (radius + 0.098) - Vec3::Y * 0.115,
        bark_sway(0.5)(top),
    ))
}

/// A date palm: stouter, stiffer and closer in the crown than the wild palms, amber bunches
/// bowed under it on their stalks.
fn date_palm_layout(v: usize) -> Crowned {
    let mut rng = Rng::new(PlantKind::DatePalm, v);
    let (height, bow, count, length) = [
        (0.62, 0.05, 12, 0.38),
        (0.68, 0.02, 12, 0.33),
        (0.56, 0.1, 12, 0.42),
    ][v];
    let bow_dir = heading(rng.range(0.0, TAU));
    let segs = 6;
    let at = |i: usize| i as f32 / segs as f32;
    let trunk = (0..=segs)
        .map(|i| Vec3::Y * (height * at(i)) + bow_dir * (bow * height * at(i) * at(i)))
        .collect();
    let radii = (0..=segs)
        .map(|i| (0.036 - 0.006 * at(i)) * if i == 0 { 1.4 } else { 1.0 })
        .collect();
    let fronds = crown_fronds(&mut rng, count, (0.6, 1.15), (1.6, 2.3), length);
    Crowned {
        trunk,
        radii,
        fronds,
        width: 0.055,
        fold: 0.45,
        segments: 7,
        gap: 0.5,
    }
}

/// The bunches' colours (linear), a kind of date to each palm: amber, red and yellow.
const DATES: [[f32; 3]; 3] = [[0.62, 0.17, 0.012], [0.42, 0.045, 0.015], [0.8, 0.4, 0.02]];
/// How far down a bunch each ring is, and its share of the half width.
type Rings = &'static [(f32, f32)];
const DATE_STALK: [f32; 3] = [0.85, 0.42, 0.04];

pub(super) fn date_palm(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let l = date_palm_layout(v);
    let sway = (0.4, 0.75);
    if lod == PlantLod::Low {
        return l.low(8, 0.5, sway);
    }
    // The old fronds' stubs stand out of the trunk.
    let mut b = l.build(lod, 0.5, sway, |ring, side| {
        if (ring + side) % 2 == 1 { 1.12 } else { 0.96 }
    });
    let hang = |p: Vec3| bark_sway(0.5)(p);
    let mut rng = Rng::new(PlantKind::DatePalm, v + 16);
    for k in 0..7 {
        let out = heading(TAU * (k as f32 + rng.range(-0.25, 0.25)) / 7.0);
        let bend = l.top() + out * 0.09 + Vec3::Y * 0.015;
        let head = l.top() + out * rng.range(0.11, 0.13) - Vec3::Y * 0.035;
        if lod == PlantLod::Full {
            b.paint(DATE_STALK);
            for (from, to) in [(l.top(), bend), (bend, head)] {
                b.strap(from, to, 0.006, hang);
            }
        }
        let long = rng.range(0.13, 0.17);
        // A broom of strings, where it is seen from close by: light ones between dark.
        let rings: Rings = &[
            (0.0, 0.0),
            (0.14, 0.5),
            (0.5, 0.88),
            (0.92, 1.0),
            (1.0, 0.0),
        ];
        let bunches: &[(Rings, usize, f32)] = if lod == PlantLod::Full {
            &[(rings, 5, 1.0), (rings, 5, 0.5)]
        } else {
            &[(&[(0.0, 0.0), (0.7, 1.1), (1.0, 0.0)], 4, 0.85)]
        };
        for (n, (rings, sides, shade)) in bunches.iter().enumerate() {
            b.paint(DATES[v].map(|c| c * shade));
            let turn = TAU * n as f32 / (2 * sides) as f32;
            let spine = rings.iter().map(|r| head - Vec3::Y * (long * r.0));
            let radii = rings.iter().map(|r| 0.034 * r.1).collect();
            let bunch = Tube::along(spine.collect(), radii, *sides, hang).phase(turn);
            b.tube(PlantPart::Painted, &bunch, |_, _| 1.0);
        }
    }
    b.finish()
}

pub(super) fn palm(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let l = palm_layout(v);
    match lod {
        // A ringed trunk: every other ring a little proud.
        PlantLod::Full | PlantLod::Mid => l.full(lod, 0.5, (0.4, 0.75), |ring, _| {
            if ring % 2 == 1 { 1.08 } else { 1.0 }
        }),
        PlantLod::Low => l.low(8, 0.5, (0.4, 0.75)),
    }
}

fn tree_fern_layout(v: usize) -> Crowned {
    let mut rng = Rng::new(PlantKind::TreeFern, v);
    let (height, bow, count, length) = [
        (0.72, 0.02, 12, 0.42),
        (0.66, 0.1, 10, 0.5),
        (0.55, 0.04, 14, 0.4),
    ][v];
    let bow_dir = heading(rng.range(0.0, TAU));
    let segs = 5;
    let trunk: Vec<Vec3> = (0..=segs)
        .map(|i| {
            let t = i as f32 / segs as f32;
            Vec3::Y * (height * t) + bow_dir * (bow * height * (PI * t * 0.8).sin())
        })
        .collect();
    let radii = (0..=segs)
        .map(|i| {
            let t = i as f32 / segs as f32;
            0.045 - 0.012 * t + if i == 0 { 0.02 } else { 0.0 }
        })
        .collect();
    let fronds = crown_fronds(&mut rng, count, (0.7, 1.1), (2.0, 2.6), length);
    Crowned {
        trunk,
        radii,
        fronds,
        width: 0.075,
        fold: 0.2,
        segments: 9,
        gap: 0.55,
    }
}

pub(super) fn tree_fern(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let l = tree_fern_layout(v);
    match lod {
        // A shaggy trunk of old frond bases.
        PlantLod::Full | PlantLod::Mid => {
            let mut rng = Rng::new(PlantKind::TreeFern, v + 16);
            let shag: Vec<f32> = (0..64).map(|_| rng.range(0.9, 1.15)).collect();
            l.full(lod, 0.35, (0.35, 0.8), |ring, side| {
                shag[(ring * 7 + side) % 64]
            })
        }
        PlantLod::Low => l.low(8, 0.35, (0.35, 0.8)),
    }
}

// --- Ginkgo and giant clubmoss: branches ending in leafy clumps ------------------------------

/// A branched tree: a trunk to `trunk_top`, branches from forks to tips, leafy lobes at the
/// tips.
struct Branched {
    trunk_top: Vec3,
    base_r: f32,
    flare: f32,
    branches: Vec<(Vec3, Vec3, f32)>,
    lobes: Vec<Lobe>,
}

impl Branched {
    fn full(
        &self,
        lod: PlantLod,
        kind: PlantKind,
        v: usize,
        cards: usize,
        size: f32,
    ) -> PlantVariantMeshes {
        let mut b = PlantBuilder::detailed(lod);
        let mut rng = Rng::new(kind, v + 16);
        let spine = trunk_spine(self.trunk_top, 0.02, heading(1.0 + v as f32), 5);
        let radii = trunk_radii(self.base_r, self.base_r * 0.45, self.flare, 5);
        b.tube(
            PlantPart::Bark,
            &Tube::along(spine, radii, 7, bark_sway(0.4)),
            |_, _| 1.0,
        );
        for &(from, to, r) in &self.branches {
            branch(&mut b, from, to, 0.01, (r, r * 0.45), 0.4);
        }
        let crown = envelope(&self.lobes);
        for lobe in &self.lobes {
            leaf_clump(&mut b, &mut rng, *lobe, cards, crown, size, (0.1, 0.4));
        }
        b.finish()
    }

    fn low(&self, flat: bool) -> PlantVariantMeshes {
        let mut b = PlantBuilder::new(Normals::OutOfAxis);
        low::trunk(
            &mut b,
            self.trunk_top,
            self.base_r,
            self.base_r * 0.5,
            bark_sway(0.4),
        );
        let (crown, extent) = envelope(&self.lobes);
        low::blob_crown(&mut b, crown, extent, if flat { 3 } else { 2 }, flat, |y| {
            0.1 + 0.4 * y
        });
        b.finish()
    }
}

fn ginkgo_layout(v: usize) -> Branched {
    let mut rng = Rng::new(PlantKind::Ginkgo, v);
    // Young and conical; mature, broad and irregular; leaning with a few long limbs.
    let (trunk_h, first, count, reach, lean) = [
        (0.92, 0.3, 7, 0.2, 0.0),
        (0.62, 0.35, 5, 0.3, 0.0),
        (0.7, 0.3, 5, 0.26, 0.07),
    ][v];
    let lean_dir = heading(rng.range(0.0, TAU));
    let trunk_top = Vec3::Y * trunk_h + lean_dir * lean;
    let mut branches = Vec::new();
    let mut lobes = Vec::new();
    let turn = rng.range(0.0, TAU);
    for k in 0..count {
        let t = k as f32 / (count - 1) as f32;
        let y = first + (trunk_h - 0.05 - first) * t;
        let from = Vec3::Y * y + lean_dir * (lean * y / trunk_h);
        // Ascending limbs, shorter toward the top on the young tree.
        let length = reach
            * if v == 0 {
                1.0 - 0.6 * t
            } else {
                rng.range(0.7, 1.1)
            };
        let dir = heading(turn + k as f32 * 2.4 + rng.range(-0.3, 0.3));
        let to = from + dir * length + Vec3::Y * (length * rng.range(0.6, 1.0));
        branches.push((from, to, 0.016 * (1.0 - 0.4 * t)));
        lobes.push(Lobe {
            centre: to,
            radius: 0.11 + 0.05 * (1.0 - t),
        });
    }
    lobes.push(Lobe {
        centre: trunk_top + Vec3::Y * 0.04,
        radius: 0.11,
    });
    Branched {
        trunk_top,
        base_r: 0.04,
        flare: 0.25,
        branches,
        lobes,
    }
}

pub(super) fn ginkgo(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let l = ginkgo_layout(v);
    match lod {
        PlantLod::Full | PlantLod::Mid => l.full(lod, PlantKind::Ginkgo, v, 9, 0.75),
        PlantLod::Low => l.low(true),
    }
}

fn clubmoss_layout(v: usize) -> Branched {
    let mut rng = Rng::new(PlantKind::GiantClubmoss, v);
    // A young unbranched pole with a leafy top; a mature tree forking three times into a
    // dome; a wider two-fork crown.
    let (trunk_h, levels, spread) = [(0.9, 0, 0.0), (0.74, 3, 0.11), (0.78, 2, 0.16)][v];
    let trunk_top = Vec3::Y * trunk_h;
    let mut branches = Vec::new();
    let mut tips = vec![(trunk_top, heading(rng.range(0.0, TAU)), spread)];
    for level in 0..levels {
        let mut next = Vec::new();
        for &(from, dir, length) in &tips {
            // Each tip forks in two, at right angles to the last fork.
            let side = Vec3::new(-dir.z, 0.0, dir.x);
            for s in [-1.0f32, 1.0] {
                let d = (dir * 0.3 + side * s).normalize();
                let to = from + d * length + Vec3::Y * (length * rng.range(0.5, 0.9));
                branches.push((from, to, 0.02 * 0.7f32.powi(level)));
                next.push((to, d, length * 0.7));
            }
        }
        tips = next;
    }
    let lobes = tips
        .iter()
        .map(|&(at, _, _)| Lobe {
            centre: at + Vec3::Y * 0.03,
            radius: if levels == 0 { 0.13 } else { 0.1 },
        })
        .collect();
    Branched {
        trunk_top,
        base_r: 0.05,
        flare: 0.6,
        branches,
        lobes,
    }
}

pub(super) fn giant_clubmoss(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let l = clubmoss_layout(v);
    match lod {
        PlantLod::Full | PlantLod::Mid => {
            let cards = if v == 0 { 16 } else { 6 };
            l.full(lod, PlantKind::GiantClubmoss, v, cards, 0.85)
        }
        PlantLod::Low => l.low(v != 0),
    }
}

// --- Giant horsetail -------------------------------------------------------------------------

/// A jointed stem with whorls of needle branchlets at its nodes.
struct Horsetail {
    stems: Vec<(Vec<Vec3>, f32)>,
    /// (node, branchlet length, branchlet count).
    whorls: Vec<(Vec3, f32, usize)>,
}

fn horsetail_layout(v: usize) -> Horsetail {
    let mut rng = Rng::new(PlantKind::GiantHorsetail, v);
    let stem = |base: Vec3, top: Vec3, n: usize| -> Vec<Vec3> {
        (0..=n)
            .map(|i| base + (top - base) * (i as f32 / n as f32))
            .collect()
    };
    let mut stems = Vec::new();
    let mut whorls = Vec::new();
    match v {
        // A tall bottle-brush *Calamites*.
        0 => {
            stems.push((stem(Vec3::ZERO, Vec3::Y * 0.96, 8), 0.03));
            for k in 0..7 {
                let t = k as f32 / 6.0;
                whorls.push((Vec3::Y * (0.28 + 0.62 * t), 0.17 - 0.1 * t, 6));
            }
        }
        // A candelabra: two side stems from low on the main one.
        1 => {
            stems.push((stem(Vec3::ZERO, Vec3::Y * 0.95, 6), 0.03));
            for s in 0..2 {
                let d = heading(rng.range(0.0, TAU) + PI * s as f32);
                let base = Vec3::Y * 0.25;
                let top = base + d * 0.18 + Vec3::Y * 0.5;
                stems.push((stem(base, top, 4), 0.018));
                for k in 0..3 {
                    let t = (k + 1) as f32 / 3.0;
                    whorls.push((base + (top - base) * t, 0.08 - 0.03 * t, 5));
                }
            }
            for k in 0..4 {
                let t = k as f32 / 3.0;
                whorls.push((Vec3::Y * (0.45 + 0.45 * t), 0.13 - 0.07 * t, 5));
            }
        }
        // A short dense *Equisetites*: many whorls of many needles.
        _ => {
            stems.push((stem(Vec3::ZERO, Vec3::Y * 0.94, 6), 0.035));
            for k in 0..8 {
                let t = k as f32 / 7.0;
                whorls.push((Vec3::Y * (0.18 + 0.72 * t), 0.2 - 0.12 * t, 8));
            }
        }
    }
    Horsetail { stems, whorls }
}

pub(super) fn giant_horsetail(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let l = horsetail_layout(v);
    let leaf_sway = |y: f32| 0.1 + 0.45 * y;
    match lod {
        PlantLod::Full | PlantLod::Mid => {
            let mut b = PlantBuilder::detailed(lod);
            let mut rng = Rng::new(PlantKind::GiantHorsetail, v + 16);
            for (spine, r) in &l.stems {
                let n = spine.len();
                let radius: Vec<f32> = (0..n)
                    .map(|i| r * (1.0 - 0.35 * i as f32 / (n - 1) as f32))
                    .collect();
                // Swollen nodes at every other ring.
                b.tube(
                    PlantPart::Bark,
                    &Tube::along(spine.clone(), radius, 6, bark_sway(0.45)).top(1.5),
                    |ring, _| if ring % 2 == 0 { 1.12 } else { 1.0 },
                );
            }
            // The middle mesh: half the leaves in a whorl, wider.
            let (share, wide) = if lod == PlantLod::Mid {
                (2, 1.7)
            } else {
                (1, 1.0)
            };
            for &(node, length, count) in &l.whorls {
                let turn = rng.range(0.0, TAU);
                let count = count.div_ceil(share);
                for k in 0..count {
                    let dir = heading(turn + TAU * k as f32 / count as f32);
                    let spine = arc(
                        node,
                        dir,
                        length,
                        rng.range(0.4, 0.7),
                        rng.range(0.2, 0.6),
                        2,
                    );
                    let sway = (leaf_sway(node.y), leaf_sway(node.y) + 0.15);
                    b.ribbon(
                        PlantPart::Leaf,
                        &frond(spine, |_, t| wide * 0.026 * (1.0 - 0.7 * t), sway, 0.0),
                    );
                }
            }
            b.finish()
        }
        PlantLod::Low => {
            let mut b = PlantBuilder::new(Normals::OutOfAxis);
            let (spine, r) = &l.stems[0];
            low::trunk(&mut b, *spine.last().unwrap(), *r, r * 0.6, bark_sway(0.45));
            // The whorls' outline as a crossed spindle.
            // The whorls as a feathery column: a tall painted clump on crossed cards (the
            // needles' outline is too sparse for a filled spindle).
            let reach = l
                .whorls
                .iter()
                .map(|(node, length, _)| node.xz().length() + length)
                .fold(0.0f32, f32::max);
            let low_y = l.whorls.iter().map(|w| w.0.y).fold(f32::MAX, f32::min);
            let top = spine.last().unwrap().y;
            let centre = Vec3::Y * ((low_y + top) / 2.0);
            let extent = Vec3::new(reach * 0.7, (top - low_y) / 2.0 * 0.9, reach * 0.7);
            low::blob_crown(&mut b, centre, extent, 2, false, leaf_sway);
            b.finish()
        }
    }
}

// --- Prototaxites ----------------------------------------------------------------------------

/// *Prototaxites*: a tall pale fungal column, rounded at the top.
struct Column {
    spine: Vec<Vec3>,
    radius: Vec<f32>,
    /// A second, shorter lobe at the top (a forked column).
    fork: Option<(Vec<Vec3>, Vec<f32>)>,
}

fn prototaxites_layout(v: usize) -> Column {
    let mut rng = Rng::new(PlantKind::Prototaxites, v);
    let lean = heading(rng.range(0.0, TAU));
    let profile = |n: usize, r: f32, bulge: f32| -> Vec<f32> {
        (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                let body = r * (1.0 - 0.15 * t + bulge * (PI * t).sin());
                // Rounded at the top: the last rings close in.
                if i == n {
                    body * 0.45
                } else if i == n - 1 {
                    body * 0.85
                } else {
                    body
                }
            })
            .collect()
    };
    match v {
        0 => Column {
            spine: (0..=7).map(|i| Vec3::Y * (0.95 * i as f32 / 7.0)).collect(),
            radius: profile(7, 0.1, 0.0),
            fork: None,
        },
        1 => Column {
            spine: (0..=7)
                .map(|i| {
                    let t = i as f32 / 7.0;
                    Vec3::Y * (0.95 * t) + lean * (0.08 * t * t)
                })
                .collect(),
            radius: profile(7, 0.09, 0.15),
            fork: None,
        },
        _ => {
            let top = Vec3::Y * 0.75;
            let fork_top = top + lean * 0.1 + Vec3::Y * 0.12;
            Column {
                spine: (0..=7)
                    .map(|i| Vec3::Y * (0.95 * i as f32 / 7.0) + lean * (-0.03 * i as f32 / 7.0))
                    .collect(),
                radius: profile(7, 0.11, 0.05),
                fork: Some((
                    vec![top - lean * 0.02, (top + fork_top) / 2.0, fork_top],
                    vec![0.06, 0.05, 0.025],
                )),
            }
        }
    }
}

pub(super) fn prototaxites(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let l = prototaxites_layout(v);
    let sway = |p: Vec3| 0.2 * p.y.clamp(0.0, 1.0).powf(1.5);
    match lod {
        PlantLod::Full | PlantLod::Mid => {
            let mut b = PlantBuilder::detailed(lod);
            let mut rng = Rng::new(PlantKind::Prototaxites, v + 16);
            let lumps: Vec<f32> = (0..128).map(|_| rng.range(0.94, 1.06)).collect();
            b.tube(
                PlantPart::Cap,
                &Tube::along(l.spine.clone(), l.radius.clone(), 10, sway).top(0.8),
                |ring, side| lumps[(ring * 10 + side) % 128],
            );
            if let Some((spine, radius)) = &l.fork {
                b.tube(
                    PlantPart::Cap,
                    &Tube::along(spine.clone(), radius.clone(), 8, sway).top(0.9),
                    |_, _| 1.0,
                );
            }
            b.finish()
        }
        PlantLod::Low => {
            let mut b = PlantBuilder::new(Normals::OutOfAxis);
            let n = l.spine.len() - 1;
            let spine = vec![
                l.spine[0],
                l.spine[n - 1],
                l.spine[n] + (l.spine[n] - l.spine[n - 1]) * 0.6,
            ];
            b.tube(
                PlantPart::Cap,
                &Tube::along(spine, vec![l.radius[0], l.radius[n - 1], 0.0], 4, sway).phase(0.4),
                |_, _| 1.0,
            );
            b.finish()
        }
    }
}

/// A limb of a tree that can be climbed ([`climb`]), in mesh units.
#[derive(Clone, Copy, Debug)]
pub struct Limb {
    /// The middle of its wood, from the trunk to the heart of its leaves.
    pub wood: [Vec3; 3],
    /// Its radius at the trunk and at its end.
    pub radius: [f32; 2],
    /// The radius of the leaves round its end.
    pub leaves: f32,
}

/// The wood of a tree that can be climbed, in mesh units.
#[derive(Clone, Debug)]
pub struct Climb {
    /// The middle of the trunk and its radius, from the ground up.
    pub trunk: Vec<(Vec3, f32)>,
    pub limbs: Vec<Limb>,
}

impl Climb {
    /// How much the wind moves the wood at `p` ([`crate::plants::material::sway_offset`]'s
    /// weight).
    pub fn sway(p: Vec3) -> f32 {
        bark_sway(BROADLEAF_SWAY)(p)
    }
}

/// The trunk and limbs of `kind`'s mesh `variant`, if it is a tree with wide limbs.
pub fn climb(kind: PlantKind, variant: usize) -> Option<Climb> {
    if !matches!(kind, PlantKind::BroadleafTree | PlantKind::VineTree) {
        return None;
    }
    let l = broadleaf_layout(kind, variant);
    // The drawn tree is made one unit tall once its leaves are on.
    static SCALES: [[OnceLock<f32>; PLANT_VARIANTS]; 2] =
        [const { [const { OnceLock::new() }; PLANT_VARIANTS] }; 2];
    let known = &SCALES[usize::from(kind == PlantKind::VineTree)][variant];
    let scale = *known.get_or_init(|| {
        let tree = broadleaf_near(kind, variant, PlantLod::Full);
        tree.top().recip()
    });
    let (spine, radii) = l.trunk();
    let limbs = l.lobes.iter().zip(&l.forks);
    let limbs = limbs.map(|(lobe, fork)| Limb {
        wood: branch_spine(*fork, lobe.centre, BROADLEAF_LIFT).map(|p| p * scale),
        radius: <[f32; 2]>::from(BROADLEAF_LIMB_R).map(|r| r * scale),
        leaves: lobe.radius * scale,
    });
    let trunk = spine.into_iter().zip(radii);
    Some(Climb {
        trunk: trunk.map(|(p, r)| (p * scale, r * scale)).collect(),
        limbs: limbs.collect(),
    })
}

/// How far up a tree of any kind the leaves over its trunk end, of its height: only a conifer's
/// bare tip stands higher.
pub const LEAVES_END: f32 = 0.92;

/// Centre and sway weight of a trunk ring below the leafy crown, in mesh units.
pub fn perch_ring(kind: PlantKind, variant: usize) -> Option<(Vec3, f32)> {
    let (ring, sway) = match kind {
        PlantKind::BroadleafTree | PlantKind::VineTree => {
            let l = broadleaf_layout(kind, variant);
            (l.trunk().0[2], BROADLEAF_SWAY)
        }
        PlantKind::ConiferTree if variant == 1 => (conifer_layout(variant).trunk_top * 0.25, 0.4),
        PlantKind::ButtressTree => {
            let l = regional::buttress_layout(variant);
            (trunk_spine(l.trunk_top, l.bow, l.bow_dir, 4)[2], 0.4)
        }
        _ => return None,
    };
    Some((ring, bark_sway(sway)(ring)))
}
