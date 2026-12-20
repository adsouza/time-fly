//! Vessel geometry, generated in code from a type's kit ([`super::kits`], M5 plan Tasks 13 and
//! 20): the hull from its form (a planked or reed hull swept up at the ends, a square-ended junk,
//! a round quffa), the spars, cabins, deckhouses, funnels and paddle wheels as boxes and prisms,
//! and each mast's sail (square, battened lug, lateen) about the mast's axis, so the shell can
//! sway it.
//!
//! Local axes: `+x` toward the prow, `+y` up, `+z` to starboard; the waterline's centre at the
//! origin. Every part keeps within the hull's `±length / 2` and `±beam / 2` (a steering oar or a
//! yard may reach a little past the sides, as the real ones did), and the hull reaches the
//! draft below the water. Faces are flat-shaded, every triangle its own vertices.

use bevy::mesh::Indices;
use bevy::prelude::*;
use timefly_core::maritime::Hull;
use timefly_landmarks::geometry::Builder;

use super::kits::{DeckDetail, Ends, HullForm, Rig, VesselKit};

/// Rings along a long hull, stern to prow.
const HULL_RINGS: usize = 24;
/// Segments round a round hull, and its rings from the keel to the rim.
const BOWL_SIDES: usize = 16;
const BOWL_RINGS: usize = 3;
/// The hull's half-beam at `u` (−1 stern, 1 prow) as a share of the half-beam: full amidships,
/// drawing in toward the ends to `form.end_share`.
pub fn half_beam_share(form: &HullForm, u: f32) -> f32 {
    (1.0 - u.abs().powf(form.fineness))
        .max(0.0)
        .sqrt()
        .max(form.end_share)
}

/// The sheer (the hull's top edge) at `u` above the waterline (m): the deck amidships, rising
/// toward the prow and the stern by the form's rises.
pub fn sheer_m(form: &HullForm, u: f32) -> f32 {
    let rise = if u >= 0.0 {
        form.prow_rise_m
    } else {
        form.stern_rise_m
    };
    form.deck_m + rise * u.abs().powf(form.rise_power)
}

/// The bottom at `u` (m): flat at the draft amidships, curving up toward the waterline past
/// `form.flat_to` of the half-length.
pub fn bottom_m(form: &HullForm, u: f32, draft: f32) -> f32 {
    let t = ((u.abs() - form.flat_to) / (1.0 - form.flat_to).max(1e-3)).clamp(0.0, 1.0);
    -draft + (draft + 0.3 * form.deck_m.min(1.0)) * t * t
}

/// The hull (module docs) into `b`.
pub fn hull(b: &mut Builder, hull: &Hull, form: &HullForm) {
    match form.ends {
        Ends::Round => bowl(b, hull, form),
        Ends::Pointed | Ends::Square => long_hull(b, hull, form),
    }
}

/// A long hull: rings of four points (port sheer, port chine, starboard chine, starboard sheer)
/// from stern to prow, joined into the two sides and the bottom, closed at square ends by a
/// transom, with a deck between the sheers where they run level. Drawn two-sided.
fn long_hull(b: &mut Builder, hull: &Hull, form: &HullForm) {
    let (half_l, half_b, draft) = (
        hull.length_m as f32 / 2.0,
        hull.beam_m as f32 / 2.0,
        hull.draft_m as f32,
    );
    let ring_u = |k: usize| -1.0 + 2.0 * k as f32 / HULL_RINGS as f32;
    let mut points = Vec::new();
    for k in 0..=HULL_RINGS {
        let u = ring_u(k);
        let x = u * half_l;
        let w = half_b * half_beam_share(form, u);
        let (top, bottom) = (sheer_m(form, u), bottom_m(form, u, draft));
        points.extend([
            Vec3::new(x, top, -w),
            Vec3::new(x, bottom, -w * form.chine),
            Vec3::new(x, bottom, w * form.chine),
            Vec3::new(x, top, w),
        ]);
    }
    let mut tris = Vec::new();
    for k in 0..HULL_RINGS {
        let (a, c) = (4 * k, 4 * (k + 1));
        for s in 0..3 {
            tris.push([a + s, c + s, c + s + 1]);
            tris.push([a + s, c + s + 1, a + s + 1]);
        }
    }
    if form.ends == Ends::Square || form.end_share > 0.0 {
        for a in [0, 4 * HULL_RINGS] {
            tris.push([a, a + 1, a + 2]);
            tris.push([a, a + 2, a + 3]);
        }
    }
    b.add(&points, &tris);
    // Extend the deck through rising sheer so pointed bows and sterns are never hollow.
    let deck_target = form.deck_m - form.deck_drop_m;
    let deck: Vec<Vec3> = (0..=HULL_RINGS)
        .flat_map(|k| {
            let u = ring_u(k);
            let x = u * half_l;
            let w = half_b * half_beam_share(form, u);
            let (top, bottom) = (sheer_m(form, u), bottom_m(form, u, draft));
            let y = deck_target.max(bottom + 0.05).min(top - 0.02).max(bottom);
            let t = ((y - bottom) / (top - bottom).max(1e-4)).clamp(0.0, 1.0);
            let z = w * (form.chine + (1.0 - form.chine) * t) * 0.98;
            [Vec3::new(x, y, -z), Vec3::new(x, y, z)]
        })
        .collect();
    let deck_tris: Vec<[usize; 3]> = (0..HULL_RINGS)
        .flat_map(|k| {
            let a = 2 * k;
            [[a, a + 2, a + 3], [a, a + 3, a + 1]]
        })
        .collect();
    b.add(&deck, &deck_tris);
}

/// A round hull (the quffa): a bowl of [`BOWL_SIDES`] segments from the keel to a rim at the
/// deck's height, its widest at the rim, with a flat floor inside just under the rim.
fn bowl(b: &mut Builder, hull: &Hull, form: &HullForm) {
    let radius = (hull.length_m.min(hull.beam_m) / 2.0) as f32;
    let draft = hull.draft_m as f32;
    let mut points = vec![Vec3::new(0.0, -draft, 0.0)];
    for r in 1..=BOWL_RINGS {
        let t = r as f32 / BOWL_RINGS as f32;
        // A shallow bowl: wide at the bottom, rounding up to the rim.
        let ring_r = radius * (1.0 - (1.0 - t).powi(2) * 0.6);
        let y = -draft + (form.deck_m + draft) * t.powf(1.6);
        for s in 0..BOWL_SIDES {
            let a = std::f32::consts::TAU * s as f32 / BOWL_SIDES as f32;
            points.push(Vec3::new(ring_r * a.cos(), y, ring_r * a.sin()));
        }
    }
    let ring = |r: usize, s: usize| 1 + (r - 1) * BOWL_SIDES + s % BOWL_SIDES;
    let mut tris = Vec::new();
    for s in 0..BOWL_SIDES {
        tris.push([0, ring(1, s + 1), ring(1, s)]);
        for r in 1..BOWL_RINGS {
            tris.push([ring(r, s), ring(r, s + 1), ring(r + 1, s + 1)]);
            tris.push([ring(r, s), ring(r + 1, s + 1), ring(r + 1, s)]);
        }
    }
    // The floor.
    let floor_y = form.deck_m - form.deck_drop_m;
    let centre = points.len();
    points.push(Vec3::new(0.0, floor_y, 0.0));
    for s in 0..BOWL_SIDES {
        let a = std::f32::consts::TAU * s as f32 / BOWL_SIDES as f32;
        points.push(Vec3::new(
            0.95 * radius * a.cos(),
            floor_y,
            0.95 * radius * a.sin(),
        ));
    }
    for s in 0..BOWL_SIDES {
        tris.push([centre, centre + 1 + (s + 1) % BOWL_SIDES, centre + 1 + s]);
    }
    b.add(&points, &tris);
}

/// The sail of `rig` about its mast's axis (the local origin at the mast's foot on deck) into
/// `b`, its yard (and battens) with it.
pub fn sail(b: &mut Builder, rig: &Rig) {
    use std::f32::consts::PI;
    match *rig {
        Rig::None => {}
        Rig::Square {
            width_m,
            height_m,
            foot_m,
        } => {
            let w = width_m / 2.0;
            b.sheet(4, 6, |s, t| {
                let belly = 0.08 * width_m * (PI * s).sin() * (PI * t).sin();
                Vec3::new(0.15 + belly, foot_m + height_m * t, -w + width_m * s)
            });
            let top = foot_m + height_m + 0.08;
            b.cuboid(
                Vec3::new(0.15, top, 0.0),
                Vec3::new(0.16, 0.16, width_m + 0.4),
                Quat::IDENTITY,
            );
        }
        Rig::SquareStack {
            width_m,
            height_m,
            foot_m,
            courses,
        } => {
            // Courses one over another on their yards, each narrower than the one below.
            let mut foot = foot_m;
            for k in 0..courses {
                let narrow = 0.82f32.powi(k as i32);
                let course_h = height_m * if k == 0 { 1.0 } else { 0.85 };
                sail(
                    b,
                    &Rig::Square {
                        width_m: width_m * narrow,
                        height_m: course_h,
                        foot_m: foot,
                    },
                );
                foot += course_h + 0.3;
            }
        }
        Rig::Lug {
            width_m,
            height_m,
            foot_m,
            battens,
        } => {
            // Fore-and-aft along the hull, its luff a little ahead of the mast, its head peaked
            // up aft; flat between the battens.
            let fore = 0.25 * width_m;
            let corner = |s: f32, t: f32| {
                let x = fore - width_m * s;
                let peak = 0.25 * height_m * s * t;
                Vec3::new(x, foot_m + height_m * t + peak, 0.1)
            };
            b.sheet(battens.max(1) as usize, 2, corner);
            for k in 0..=battens.max(1) {
                let t = k as f32 / battens.max(1) as f32;
                b.prism(corner(0.0, t), corner(1.0, t), 0.06);
            }
        }
        Rig::Sloop { height_m: h } => {
            // Sheet the boom out and give each sail a shallow belly.
            let tack = Vec3::new(0., 0.11, 0.) * h;
            let clew = Vec3::new(-0.32, 0.11, 0.085) * h;
            b.prism(tack, clew, 0.004 * h);
            for (foot, head, corner) in [
                (tack, Vec3::Y * (0.98 * h), clew),
                (
                    Vec3::new(0.3, 0.035, 0.) * h,
                    Vec3::new(0.01, 0.83, 0.) * h,
                    Vec3::new(0.035, 0.09, 0.05) * h,
                ),
            ] {
                let belly = (foot + head + corner) / 3. + Vec3::Z * (0.025 * h);
                b.add(
                    &[foot, head, corner, belly],
                    &[[0, 1, 3], [1, 2, 3], [2, 0, 3]],
                );
            }
        }
        Rig::Gaff {
            height_m: h,
            boom_m,
            jib_m,
        } => {
            // The boom sheeted out a little, the gaff peaked up aft and twisted further out;
            // each sail with a shallow belly.
            let tack = Vec3::new(0., 0.1 * h, 0.);
            let clew = Vec3::new(-boom_m, 0.12 * h, 0.22 * boom_m);
            let throat = Vec3::new(0., 0.7 * h, 0.);
            let peak = Vec3::new(-0.85 * boom_m, 0.97 * h, 0.3 * boom_m);
            b.prism(tack, clew, 0.005 * h);
            b.prism(throat, peak, 0.004 * h);
            let belly = (tack + clew + throat + peak) / 4. + Vec3::Z * (0.03 * h);
            b.add(
                &[tack, throat, peak, clew, belly],
                &[[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]],
            );
            if jib_m > 0. {
                let foot = Vec3::new(jib_m, 0.04 * h, 0.);
                let head = Vec3::new(0.02 * h, 0.78 * h, 0.);
                let corner = Vec3::new(0.15 * jib_m, 0.1 * h, 0.12 * jib_m);
                let belly = (foot + head + corner) / 3. + Vec3::Z * (0.02 * h);
                b.add(
                    &[foot, head, corner, belly],
                    &[[0, 1, 3], [1, 2, 3], [2, 0, 3]],
                );
            }
        }
        Rig::Lateen {
            yard_m,
            foot_m,
            peak_m,
        } => {
            // A triangle under a long yard slung from low forward to high aft.
            let tack = Vec3::new(0.45 * yard_m, foot_m, 0.1);
            let peak = Vec3::new(-0.55 * yard_m, foot_m + peak_m, 0.1);
            let clew = Vec3::new(-0.35 * yard_m, foot_m, 0.1);
            b.add(&[tack, peak, clew], &[[0, 1, 2]]);
            b.prism(tack - (peak - tack) * 0.05, peak, 0.08);
        }
    }
}

/// What a kit draws (module docs), by colour: the body's parts as `(colour index, mesh)` (the
/// hull, spars, cabins, deckhouses and funnels, merged per colour) and each mast's sail with its
/// foot (local).
pub struct KitGeometry {
    pub body: Vec<(usize, Builder)>,
    pub sails: Vec<(Builder, Vec3)>,
    /// One oar (from its thole at the origin out along `+z` and down into the water) and where
    /// each one is pinned, with its side (−1 port, 1 starboard): drawn one by one so they row.
    pub oars: Option<(Builder, Vec<(Vec3, f32)>)>,
    /// The stern wheel about its axle (along `z` at the origin), its colour and its centre: it
    /// turns.
    pub wheel: Option<(Builder, usize, Vec3)>,
}

/// Paddles round a stern wheel.
const WHEEL_PADDLES: usize = 8;
/// A rope's radius in the rigging (m).
const ROPE_M: f32 = 0.04;

/// An oar of `length_m` from its thole (the origin) out to starboard and down into the water.
pub fn oar(length_m: f32) -> Builder {
    let mut b = Builder::default();
    let dir = Vec3::new(0.0, -0.55, 0.8).normalize();
    let along = Quat::from_rotation_arc(Vec3::Z, dir);
    // The loom (square, as cheap as a prism is not) and the blade, a board on its outer part.
    b.cuboid(
        dir * (length_m * 0.4),
        Vec3::new(0.09, 0.09, length_m * 0.8),
        along,
    );
    b.cuboid(
        dir * (length_m * 0.85),
        Vec3::new(0.04, 0.3, length_m * 0.3),
        along,
    );
    b
}

/// A stern wheel of `radius_m` and `width_m` about its axle (along `z` at the origin): its
/// hub, a rim each side and [`WHEEL_PADDLES`] paddle boards.
pub fn wheel(radius_m: f32, width_m: f32) -> Builder {
    let mut b = Builder::default();
    let half = Vec3::Z * (width_m / 2.0);
    b.prism(-half, half, radius_m * 0.2);
    for side in [-1.0, 1.0] {
        let at = half * side * 0.96;
        b.prism(at - Vec3::Z * 0.1, at + Vec3::Z * 0.1, radius_m);
    }
    for k in 0..WHEEL_PADDLES {
        let turn = Quat::from_rotation_z(std::f32::consts::TAU * k as f32 / WHEEL_PADDLES as f32);
        b.cuboid(
            turn * Vec3::new(0.0, radius_m * 0.62, 0.0),
            Vec3::new(0.12, radius_m * 0.76, width_m * 0.92),
            turn,
        );
    }
    b
}

/// The deck's detail: container stacks, a tanker's pipe runs, or a liner's windows.
fn deck_detail(body: &mut [Builder], kit: &VesselKit, (half_l, half_b): (f32, f32), deck: f32) {
    match kit.detail {
        DeckDetail::Plain => {}
        DeckDetail::Containers => {
            // Three tiers of grouped stacks with alleys between the bays.
            for bay in 0..9 {
                for row in 0..4 {
                    let tiers = 2 + (bay + row) % 2;
                    for tier in 0..tiers {
                        let colour = 2 + (bay * 3 + row + tier * 2) % 4;
                        body[colour].cuboid(
                            Vec3::new(
                                (-0.61 + bay as f32 * 0.165) * half_l,
                                deck + 2.2 + tier as f32 * 4.5,
                                (row as f32 - 1.5) * 0.44 * half_b,
                            ),
                            Vec3::new(half_l * 0.15, 4.4, half_b * 0.42),
                            Quat::IDENTITY,
                        );
                    }
                }
            }
        }
        DeckDetail::Pipes => {
            for z in [-0.32, 0., 0.32] {
                let offset = Vec3::new(0., deck + 1.2, z * half_b);
                body[2].prism(
                    offset - Vec3::X * half_l * 0.62,
                    offset + Vec3::X * half_l * 0.8,
                    0.65,
                );
            }
            for i in -2..=3 {
                let offset = Vec3::new(i as f32 * half_l * 0.22, deck + 2.3, 0.);
                body[2].prism(
                    offset - Vec3::Z * half_b * 0.78,
                    offset + Vec3::Z * half_b * 0.78,
                    0.46,
                );
            }
        }
        DeckDetail::Passenger { steam, cruise } => {
            let roof = kit.funnels[0].base_m;
            for side in [-1., 1.] {
                for i in -4..=4 {
                    let x = i as f32 * half_l * 0.12;
                    body[5].cuboid(
                        Vec3::new(x, deck + roof - 1.6, side * half_b * 0.86),
                        Vec3::new(half_l * 0.089, 1.55, half_b * 0.19),
                        Quat::IDENTITY,
                    );
                }
                // Flush, double-sided panes on the promenade's dark bands.
                for c in kit
                    .cabins
                    .iter()
                    .filter(|c| c.colour == if cruise { 6 } else { 3 })
                {
                    let count = if steam { 24 } else { 32 };
                    for i in 0..count {
                        if (i * 7 + (c.base_m as usize)).is_multiple_of(5) {
                            continue;
                        }
                        let u = (i as f32 + 0.5) / count as f32 * 2. - 1.;
                        let centre = Vec3::new(
                            (c.at + u * c.length_share) * half_l,
                            deck + c.base_m + 0.52,
                            side * (half_b * c.beam_share + 0.035),
                        );
                        let dx = Vec3::X * 0.62;
                        let dy = Vec3::Y * 0.36;
                        body[4].add(
                            &[
                                centre - dx - dy,
                                centre + dx - dy,
                                centre + dx + dy,
                                centre - dx + dy,
                            ],
                            &[[0, 1, 2], [0, 2, 3]],
                        );
                    }
                }
            }
        }
    }
}

/// The kit's geometry for `hull` (module docs).
pub fn kit_geometry(kit: &VesselKit, h: &Hull) -> KitGeometry {
    let colours = kit.colours.len();
    let mut body: Vec<Builder> = vec![Builder::default(); colours];
    let (half_l, half_b) = (h.length_m as f32 / 2.0, h.beam_m as f32 / 2.0);
    let deck = kit.form.deck_m;
    if kit.twin || kit.outrigger.is_some() {
        // A narrow hull (two, joined by a deck, for a double canoe; one, with a float on booms
        // to starboard, for an outrigger) inside the beam.
        let narrow = Hull {
            beam_m: h.beam_m * 0.32,
            ..*h
        };
        let mut one = Builder::default();
        hull(&mut one, &narrow, &kit.form);
        let offsets: &[f32] = if kit.twin { &[-0.66, 0.66] } else { &[-0.45] };
        for z in offsets {
            body[kit.hull_colour].append_shifted(&one, Vec3::Z * (z * half_b));
        }
        if kit.twin {
            body[kit.spar_colour].cuboid(
                Vec3::new(0.0, deck + 0.1, 0.0),
                Vec3::new(0.5 * h.length_m as f32, 0.2, 1.5 * half_b),
                Quat::IDENTITY,
            );
        }
    } else {
        hull(&mut body[kit.hull_colour], h, &kit.form);
    }
    // Banks of oars along the middle of the hull, pinned at the gunwale.
    let oars = kit.oars.as_ref().map(|oars| {
        let mut pins = Vec::new();
        for k in 0..oars.per_side {
            let u = -0.55 + 1.1 * (k as f32 + 0.5) / oars.per_side as f32;
            let w = half_b * half_beam_share(&kit.form, u);
            for side in [-1.0f32, 1.0] {
                pins.push((Vec3::new(u * half_l, sheer_m(&kit.form, u), side * w), side));
            }
        }
        (oar(oars.length_m), pins)
    });
    // An outrigger's float on booms to starboard.
    if let Some(float_colour) = kit.outrigger {
        let float_len = 0.6 * h.length_m as f32;
        let z = half_b * 0.85;
        body[float_colour].cuboid(
            Vec3::new(0.0, 0.1, z),
            Vec3::new(float_len, 0.35, 0.35),
            Quat::IDENTITY,
        );
        for x in [-0.2 * half_l, 0.2 * half_l] {
            body[float_colour].cuboid(
                Vec3::new(x, deck + 0.1, 0.2 * half_b),
                Vec3::new(0.15, 0.12, 1.3 * half_b),
                Quat::IDENTITY,
            );
        }
    }
    for c in &kit.cabins {
        let size = Vec3::new(
            c.length_share * h.length_m as f32,
            c.height_m,
            c.beam_share * h.beam_m as f32,
        );
        body[c.colour].cuboid(
            Vec3::new(
                c.at * half_l,
                deck - kit.form.deck_drop_m + c.base_m + size.y / 2.0,
                0.0,
            ),
            size,
            Quat::IDENTITY,
        );
    }
    deck_detail(&mut body, kit, (half_l, half_b), deck);
    for f in &kit.funnels {
        let foot = Vec3::new(f.at * half_l, deck + f.base_m, f.z_share * half_b);
        body[f.colour].prism(foot, foot + Vec3::Y * f.height_m, f.radius_m);
    }
    // A wheel of paddles across the stern.
    let wheel = kit.paddle_wheel.as_ref().map(|w| {
        let centre = Vec3::new(-half_l + w.radius_m, w.radius_m * 0.55, 0.0);
        (
            wheel(w.radius_m, 2.0 * w.width_share * half_b),
            w.colour,
            centre,
        )
    });
    let mut sails = Vec::new();
    let rigged: Vec<_> = kit
        .masts
        .iter()
        .filter(|m| m.rig != Rig::None)
        .map(|m| m.at)
        .collect();
    for m in &kit.masts {
        let foot = Vec3::new(m.at * half_l, deck, 0.0);
        let head = foot + Vec3::Y * m.height_m;
        body[kit.spar_colour].prism(foot, head, m.radius_m);
        let mut s = Builder::default();
        sail(&mut s, &m.rig);
        if !s.is_empty() {
            sails.push((s, foot));
        }
        if m.rig != Rig::None {
            rigging(&mut body[kit.spar_colour], kit, h, m, &rigged);
        }
    }
    if let Some(oar) = &kit.steering_oar {
        // Over the starboard quarter, raking down astern into the water.
        let top = Vec3::new(-0.35 * half_l, deck + 0.4, 0.8 * half_b);
        let blade = Vec3::new(-0.95 * half_l, -0.4, 0.85 * half_b);
        let len = top.distance(blade);
        let end = top + (blade - top) * (oar.length_share * h.length_m as f32 / len).min(1.0);
        body[kit.spar_colour].prism(top, end, 0.07);
    }
    KitGeometry {
        body: body
            .into_iter()
            .enumerate()
            .filter(|(_, b)| !b.is_empty())
            .collect(),
        sails,
        oars,
        wheel,
    }
}

/// A sailing mast's standing rigging into `b`: a shroud each side from near its head down to
/// the gunwale a little aft, a forestay to the prow (or to the deck short of the next mast
/// forward) and, on the aftmost mast, a backstay to the stern. `rigged` is every sailing
/// mast's place along the hull.
fn rigging(b: &mut Builder, kit: &VesselKit, h: &Hull, m: &super::kits::Mast, rigged: &[f32]) {
    let (half_l, half_b) = (h.length_m as f32 / 2.0, h.beam_m as f32 / 2.0);
    let form = &kit.form;
    let gunwale = |u: f32, side: f32| {
        let u = u.clamp(-0.95, 0.95);
        let w = if kit.twin || kit.outrigger.is_some() {
            half_b * 0.3
        } else {
            half_b * half_beam_share(form, u)
        };
        Vec3::new(u * half_l, sheer_m(form, u), side * w * 0.95)
    };
    let foot = Vec3::new(m.at * half_l, form.deck_m, 0.0);
    let head = foot + Vec3::Y * (m.height_m * 0.97);
    let hounds = foot + Vec3::Y * (m.height_m * 0.85);
    let aft = (m.at - 0.06).max(-0.95);
    for side in [-1.0, 1.0] {
        b.prism(hounds, gunwale(aft, side), ROPE_M);
    }
    let ahead = rigged
        .iter()
        .copied()
        .filter(|&a| a > m.at + 1e-3)
        .fold(f32::MAX, f32::min);
    let stay = if ahead == f32::MAX {
        gunwale(0.95, 0.0)
    } else {
        let u = m.at + 0.75 * (ahead - m.at);
        Vec3::new(u * half_l, sheer_m(form, u), 0.0)
    };
    b.prism(head, stay, ROPE_M);
    if rigged.iter().all(|&a| a >= m.at - 1e-3) {
        b.prism(head, gunwale(-0.92, 0.0), ROPE_M);
    }
}

/// The highest point of the kit's masts, funnels and cabins above the waterline, and its foot's
/// `x` (local): what the fly's mast capsule stands on.
pub fn tallest(kit: &VesselKit, h: &Hull) -> (f32, f32) {
    let half_l = h.length_m as f32 / 2.0;
    let deck = kit.form.deck_m;
    let mut best = (deck, 0.0);
    for m in &kit.masts {
        best = best.max_by_height((deck + m.height_m, m.at * half_l));
    }
    for f in &kit.funnels {
        best = best.max_by_height((deck + f.base_m + f.height_m, f.at * half_l));
    }
    for c in &kit.cabins {
        best = best.max_by_height((
            deck - kit.form.deck_drop_m + c.base_m + c.height_m,
            c.at * half_l,
        ));
    }
    best
}

trait ByHeight {
    fn max_by_height(self, other: Self) -> Self;
}

impl ByHeight for (f32, f32) {
    fn max_by_height(self, other: Self) -> Self {
        if other.0 > self.0 { other } else { self }
    }
}

/// Triangle counts, for the draw budget.
pub fn triangle_count(mesh: &Mesh) -> usize {
    match mesh.indices() {
        Some(Indices::U32(i)) => i.len() / 3,
        Some(Indices::U16(i)) => i.len() / 3,
        None => mesh.count_vertices() / 3,
    }
}
