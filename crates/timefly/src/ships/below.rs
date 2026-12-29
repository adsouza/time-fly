//! What of a ship is under the water, as the nymph sees it: a rounded bottom over the plain hull's
//! flat one ([`super::meshes::hull`]), in the paint or the timber it had, with its keel, its
//! rudder and its propellers where the ship had them. Drawn only from under the water
//! ([`crate::scene::UnderwaterOnly`]), so it costs nothing in the air.
//!
//! The axes are the hull's: `+x` toward the prow, `+y` up, the waterline at 0.

use bevy::prelude::*;
use timefly_core::maritime::Hull;
use timefly_landmarks::geometry::Builder;

use super::kits::{Ends, HullForm};
use super::meshes::{bottom_m, half_beam_share, sheer_m};
use super::timber::{Part, Timber};

/// What a ship's bottom is made of.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Make {
    /// Steel plates in red antifouling paint.
    Steel,
    /// Planks, oiled or tarred.
    Timber,
    /// A yacht's or a dinghy's smooth painted bottom.
    Painted,
}

/// What a type of ship has under the water.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Gear {
    pub make: Make,
    /// How far (m) the keel stands proud of the bottom.
    pub keel_m: f32,
    pub rudders: u32,
    pub screws: u32,
}

/// The gear of vessel type `type_id`; `None` for what has only its hull: canoes, rafts, reed and
/// skin boats.
pub fn gear(type_id: &str) -> Option<Gear> {
    let steel = |rudders, screws| Gear {
        make: Make::Steel,
        // Bilge and keel plates hardly show.
        keel_m: 0.0,
        rudders,
        screws,
    };
    let timber = |keel_m, rudders| Gear {
        make: Make::Timber,
        keel_m,
        rudders,
        screws: 0,
    };
    let painted = |keel_m| Gear {
        make: Make::Painted,
        keel_m,
        rudders: 1,
        screws: 0,
    };
    Some(match type_id {
        "steamship" | "oil-tanker" | "bulk-carrier" | "cargo-ship" | "motor-barge" => steel(1, 1),
        "mail-liner" | "ferry" | "river-cargo-ship" => steel(1, 2),
        "classic-cruise-ship" | "cruise-ship" | "expedition-ship" => steel(2, 2),
        // On three pods that steer it.
        "giant-cruise-ship" => steel(0, 3),
        "sailing-cruise-ship" => steel(1, 1),
        "express-liner" | "deco-liner" => steel(1, 4),
        // Its four propellers hang on pods that steer it.
        "atlantic-liner" => steel(0, 4),
        // The stern wheel drives it.
        "river-paddle-steamer" => timber(0.0, 2),
        // Steered by an oar over the side, before the rudder hung on the sternpost.
        "bronze-age-galley" | "bronze-age-merchant-ship" | "classical-galley" => timber(0.15, 0),
        "classical-merchantman" | "medieval-galley" => timber(0.25, 0),
        "norse-longship" | "norse-knarr" => timber(0.25, 0),
        "dhow" | "cog" | "caravel" => timber(0.3, 1),
        "european-sailing-ship" => timber(0.45, 1),
        // Flat-bottomed, with a great rudder let down below.
        "chinese-junk" | "european-river-barge" => timber(0.0, 1),
        "gaff-yacht" | "wooden-dinghy" | "sailing-dinghy" | "sailing-yacht" => painted(0.12),
        _ => return None,
    })
}

/// A ship's parts under the water.
#[derive(Clone)]
pub struct Below {
    pub hull: Mesh,
    /// The timber the hull is laid on, where it is of wood.
    pub timber: Option<Timber>,
    /// One propeller about its shaft (along `x` at the origin), and where each turns.
    pub screw: Option<(Mesh, Vec<Vec3>)>,
}

/// Stations along the bottom, and points round half a section.
const STATIONS: usize = 28;
const ROUND: usize = 5;
/// The skin lies this far (m) outside the plain hull.
const PROUD_M: f32 = 0.03;
/// It ends this far (m) above the waterline, out of sight behind the water's surface.
const ABOVE_M: f32 = 0.12;
/// The bottom's deepest line hangs below its corners by this share of the draft.
const ROUNDING: f32 = 0.10;
/// The width of a strake of planks or a row of plates (m), and how much it differs.
const COURSE_M: f32 = 0.9;

/// Linear colours.
const ANTIFOULING: Vec3 = Vec3::new(0.27, 0.050, 0.034);
const BOOT_TOP: Vec3 = Vec3::new(0.022, 0.024, 0.028);
const TARRED: Vec3 = Vec3::new(0.095, 0.060, 0.034);
const OILED: Vec3 = Vec3::new(0.150, 0.095, 0.052);
const YACHT: Vec3 = Vec3::new(0.030, 0.075, 0.140);
pub(super) const BRONZE: Vec3 = Vec3::new(0.36, 0.23, 0.085);
const ZINC: Vec3 = Vec3::new(0.17, 0.045, 0.032);

/// The half-width (m) of the plain hull at height `y` of station `u`: its sides run straight from
/// the sheer to the bottom's corner.
fn half_width(h: &Hull, form: &HullForm, u: f32, y: f32) -> f32 {
    let w = h.beam_m as f32 / 2.0 * half_beam_share(form, u);
    let (top, bottom) = (sheer_m(form, u), bottom_m(form, u, h.draft_m as f32));
    let t = ((y - bottom) / (top - bottom).max(1e-3)).clamp(0.0, 1.0);
    w * (form.chine + (1.0 - form.chine) * t)
}

/// The bottom's lowest point (m) at station `u`.
fn keel_line(h: &Hull, form: &HullForm, u: f32) -> f32 {
    let draft = h.draft_m as f32;
    let bottom = bottom_m(form, u, draft);
    bottom - ROUNDING * (-bottom).max(0.0)
}

/// The station nearest `u`, toward amidships, where the hull is in the water: posts sweep up out
/// of it well short of the ends. Without posts, `u` itself.
fn afloat(h: &Hull, form: &HullForm, u: f32) -> f32 {
    if form.posts_m.is_none() {
        return u;
    }
    steps(u, 0.0, 200)
        .into_iter()
        .find(|&v| keel_line(h, form, v) <= 0.0)
        .unwrap_or(0.0)
}

/// Half a section at station `u`, from the keel out and up to just over the waterline.
fn section(h: &Hull, form: &HullForm, u: f32) -> [Vec2; ROUND + 1] {
    let draft = h.draft_m as f32;
    let bottom = bottom_m(form, u, draft).min(0.0);
    let low = keel_line(h, form, u).min(0.0);
    let top = ABOVE_M.min(sheer_m(form, u));
    let corner = half_width(h, form, u, bottom) + PROUD_M;
    let bilge = bottom + 0.25 * (top - bottom);
    let side = half_width(h, form, u, bilge) + PROUD_M;
    [
        Vec2::new(0.0, low - PROUD_M),
        Vec2::new(0.55 * corner, low + 0.35 * (bottom - low) - PROUD_M),
        Vec2::new(corner, bottom - 0.2 * PROUD_M),
        // A little fuller than the plain hull's corner, so the bilge turns.
        Vec2::new(1.012 * side, bilge),
        Vec2::new(
            half_width(h, form, u, 0.5 * (bilge + top)) + PROUD_M,
            0.5 * (bilge + top),
        ),
        Vec2::new(half_width(h, form, u, top) + PROUD_M, top),
    ]
}

/// A thin upright plate between the heights `low` and `high` along `xs`, `thick` wide, about the
/// plane `z`.
fn plate(b: &mut Part, xs: &[f32], z: f32, thick: f32, span: impl Fn(f32) -> [f32; 2]) {
    let t = thick / 2.0;
    let points: Vec<Vec3> = xs
        .iter()
        .flat_map(|&x| {
            let [low, high] = span(x);
            [
                Vec3::new(x, low, z - t),
                Vec3::new(x, low, z + t),
                Vec3::new(x, high, z + t),
                Vec3::new(x, high, z - t),
            ]
        })
        .collect();
    let mut tris = Vec::new();
    for k in 0..xs.len() - 1 {
        let (a, c) = (4 * k, 4 * k + 4);
        for s in 0..4 {
            let n = (s + 1) % 4;
            tris.extend([[a + s, c + n, c + s], [a + s, a + n, c + n]]);
        }
    }
    let end = 4 * (xs.len() - 1);
    tris.extend([[0, 2, 1], [0, 3, 2]]);
    tris.extend([[end, end + 1, end + 2], [end, end + 2, end + 3]]);
    b.boarded(&points, &tris);
}

/// `n` numbers from `a` to `b`, both ends in.
fn steps(a: f32, b: f32, n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| a + (b - a) * i as f32 / (n - 1) as f32)
        .collect()
}

/// The skin of the bottom, its planks counted from the waterline down to the keel.
fn skin(h: &Hull, form: &HullForm) -> Part {
    let half_l = h.length_m as f32 / 2.0;
    let ring = 2 * ROUND + 1;
    let mut points = Vec::new();
    let mut down = Vec::new();
    for u in steps(afloat(h, form, -1.0), afloat(h, form, 1.0), STATIONS) {
        let half = section(h, form, u);
        let at = |p: Vec2, side: f32| Vec3::new(u * half_l, p.y, side * p.x);
        // Port waterline, down to the keel, and up to starboard.
        points.extend(half.iter().rev().map(|p| at(*p, -1.0)));
        points.extend(half[1..].iter().map(|p| at(*p, 1.0)));
        let mut depth = [0.0; ROUND + 1];
        for i in (0..ROUND).rev() {
            depth[i] = depth[i + 1] + half[i].distance(half[i + 1]);
        }
        down.extend(depth.iter().rev().chain(&depth[1..]).copied());
    }
    let mut tris = Vec::new();
    for k in 0..STATIONS - 1 {
        for s in 0..ring - 1 {
            let (a, c) = (ring * k + s, ring * (k + 1) + s);
            tris.extend([[a, c, c + 1], [a, c + 1, a + 1]]);
        }
    }
    let on = |i: usize| Vec2::new(points[i].x, down[i]);
    let laid: Vec<[Vec2; 3]> = tris.iter().map(|t: &[usize; 3]| t.map(on)).collect();
    let mut part = Part::default();
    part.add(&points, &tris, &laid);
    part
}

/// What drives and steers a ship, under its counter.
struct Stern {
    /// Where the rudder's post stands (m along the hull), and the rudder's length.
    post_x: f32,
    chord: f32,
    /// The propellers' radius (m) and where they turn.
    radius: f32,
    screws: Vec<Vec3>,
}

impl Stern {
    /// The propellers turn under the rising stern, far enough aft for their shafts to lie in open
    /// water, with the rudder behind them; a short stern takes smaller ones.
    fn new(h: &Hull, form: &HullForm, gear: &Gear) -> Stern {
        let (draft, half_l) = (h.draft_m as f32, h.length_m as f32 / 2.0);
        let chord = (0.42 * draft).min(0.05 * h.length_m as f32);
        let run_aft = (1.0 - form.flat_to) * half_l;
        // How far aft the bottom has risen to the height `y`.
        let risen_x = |y: f32| {
            let rise = (y / (1.0 + ROUNDING) + draft) / (draft + 0.3 * form.deck_m.min(1.0));
            -(form.flat_to * half_l + rise.clamp(0.0, 1.0).sqrt() * run_aft)
        };
        let aftmost = -half_l + 0.72 * chord;
        let usual = (-(form.flat_to * half_l + 0.80 * run_aft)).max(aftmost);
        let widest = (draft * if gear.screws == 1 { 0.33 } else { 0.24 }).min(4.5);
        let pairs = gear.screws.div_ceil(2);
        let place = |radius: f32| {
            let y = -0.95 * draft + radius;
            let behind = 0.30 * draft + 0.6 * radius;
            let ahead = (pairs as f32 - 1.0) * 3.2 * radius;
            let last = (usual + behind).min(risen_x(y + 0.2 * radius) - ahead);
            (last - behind, last, y)
        };
        let mut radius = widest;
        while gear.screws > 0 && place(radius).0 < aftmost && radius > 0.3 * widest {
            radius *= 0.95;
        }
        let (post_x, last, y) = place(radius);
        let beam = h.beam_m as f32 / 2.0;
        let screws = match gear.screws {
            0 => Vec::new(),
            1 => vec![Vec3::new(last, y, 0.0)],
            _ => (0..pairs)
                .flat_map(|pair| {
                    let out = if pair == 0 { 0.28 } else { 0.58 };
                    let x = last + pair as f32 * 3.2 * radius;
                    [-1.0, 1.0].map(|side| Vec3::new(x, y, side * out * beam))
                })
                .collect(),
        };
        Stern {
            post_x: if gear.screws > 0 {
                post_x.max(aftmost)
            } else {
                usual
            },
            chord,
            radius,
            screws,
        }
    }
}

/// A propeller of `radius` about `x`: `blades` twisted blades on a hub.
pub(super) fn screw(radius: f32, blades: u32) -> Builder {
    let mut b = Builder::default();
    let hub = 0.17 * radius;
    b.prism(Vec3::X * -hub, Vec3::X * hub, hub);
    b.prism(Vec3::X * -2.2 * hub, Vec3::X * -hub, 0.55 * hub);
    for k in 0..blades {
        let turn = Quat::from_rotation_x(std::f32::consts::TAU * k as f32 / blades as f32);
        // Out along +y, its chord turned from nearly fore-and-aft at the hub to nearly across.
        b.sheet(6, 4, |s, t| {
            let r = hub * 0.8 + (radius - hub * 0.8) * s;
            let chord = radius * 0.62 * (std::f32::consts::PI * (0.16 + 0.80 * s)).sin();
            let twist = (0.95 * radius / (std::f32::consts::TAU * r * 0.5)).atan();
            let across = (t - 0.5) * chord;
            turn * Vec3::new(across * twist.sin(), r, across * twist.cos())
        });
    }
    b
}

/// The keel, the deadwood that carries it aft under the rising stern, the rudders and the shafts.
fn fittings(h: &Hull, form: &HullForm, gear: &Gear, stern: &Stern) -> Part {
    let mut b = Part::default();
    let (draft, half_l) = (h.draft_m as f32, h.length_m as f32 / 2.0);
    let low = -draft * (1.0 + ROUNDING) - PROUD_M;
    let foot = low - gear.keel_m;
    let bottom = |x: f32| keel_line(h, form, x / half_l) + 0.05 * draft;
    let thick = (0.05 * draft).clamp(0.06, 0.7);
    if gear.keel_m > 0.0 || gear.screws == 1 {
        // From the rudder's post along the flat to the forefoot; a single propeller's aperture is
        // cut out of the deadwood.
        let clear = if gear.screws == 1 {
            stern.screws[0].x + 0.4 * draft
        } else {
            stern.post_x.max(half_l * afloat(h, form, -1.0))
        };
        let xs = steps(clear.min(0.0), form.flat_to * half_l, 14);
        plate(&mut b, &xs, 0.0, thick, |x| {
            [foot, bottom(x).max(foot + 0.01)]
        });
        let stem = afloat(h, form, 0.93);
        let xs = steps(form.flat_to * half_l, stem * half_l, 8);
        plate(&mut b, &xs, 0.0, thick, |x| {
            // The stem sweeps up from the forefoot.
            let t = ((x / half_l - form.flat_to) / (stem - form.flat_to)).clamp(0.0, 1.0);
            let high = bottom(x).max(foot + 0.01);
            [foot + (high - foot) * t * t, high]
        });
    }
    let chord = stern.chord;
    for k in 0..gear.rudders {
        let z = if gear.rudders == 1 {
            0.0
        } else {
            (k as f32 - 0.5) * 0.56 * h.beam_m as f32
        };
        let x = stern.post_x;
        let xs = steps(x - 0.72 * chord, x + 0.28 * chord, 4);
        plate(&mut b, &xs, z, 0.13 * chord, |_| {
            [-0.96 * draft, bottom(x).max(-0.5 * draft)]
        });
        b.spar(
            Vec3::new(x, -0.5 * draft, z),
            Vec3::new(x, 0.1, z),
            0.07 * chord,
        );
    }
    let radius = stern.radius;
    for &at in &stern.screws {
        // The shaft runs forward and up a little until it is inside the hull.
        let run = 0.10 * h.length_m as f32;
        let end = at + Vec3::new(run, 0.12 * draft, 0.0);
        b.spar(at, end, 0.10 * radius);
        if gear.screws > 1 {
            // A bracket holds it up.
            let top = Vec3::new(at.x + 0.9 * radius, 0.0, 0.7 * at.z);
            b.spar(at + Vec3::X * (0.9 * radius), top, 0.07 * radius);
        }
    }
    b
}

/// A cheap repeatable number in 0..1 for the course `(i, j)`.
pub(super) fn mottle(i: i32, j: i32) -> f32 {
    let h = (i as u32).wrapping_mul(0x9E37_79B9) ^ (j as u32).wrapping_mul(0x85EB_CA6B);
    ((h ^ (h >> 15)).wrapping_mul(0xC2B2_AE35) >> 20) as f32 / 4096.0
}

/// The colour of the bottom at `p`.
fn hull_colour(make: Make, draft: f32, p: Vec3) -> Vec3 {
    let course = mottle(
        (p.x / (6.0 * COURSE_M)).floor() as i32,
        (p.y / COURSE_M).floor() as i32,
    );
    match make {
        Make::Steel => {
            let paint = ANTIFOULING * (0.80 + 0.35 * course);
            let boot = ((p.y + 0.06 * draft) / (0.04 * draft)).clamp(0.0, 1.0);
            paint.lerp(BOOT_TOP, boot)
        }
        Make::Timber => TARRED.lerp(OILED, 0.3 + 0.4 * course),
        Make::Painted => YACHT * (0.95 + 0.1 * course),
    }
}

/// `b` smoothly shaded, each corner painted by its place.
pub(super) fn painted(b: &Builder, colour: impl Fn(Vec3) -> Vec3) -> Mesh {
    let mesh = b.smooth_mesh();
    let positions = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|p| p.as_float3())
        .expect("a built mesh has positions");
    let colours: Vec<[f32; 4]> = positions
        .iter()
        .map(|p| colour(Vec3::from_array(*p)).extend(1.0).to_array())
        .collect();
    mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
}

/// The parts under the water of a ship of `type_id` with this hull, built up of `strakes` if it is
/// a wooden one; `None` without any.
pub fn below(type_id: &str, h: &Hull, form: &HullForm, strakes: Timber) -> Option<Below> {
    let gear = gear(type_id).filter(|_| form.ends != Ends::Round)?;
    let draft = h.draft_m as f32;
    let timber = (gear.make == Make::Timber).then_some(strakes);
    let mesh = |part: &Part, colour: &dyn Fn(Vec3) -> Vec3| {
        let mesh = painted(part.shape(), colour);
        match timber {
            Some(timber) => part.on_timber(mesh, timber),
            None => mesh,
        }
    };
    let mut hull = mesh(&skin(h, form), &|p| hull_colour(gear.make, draft, p));
    let stern = Stern::new(h, form, &gear);
    let fittings = fittings(h, form, &gear, &stern);
    if !fittings.shape().is_empty() {
        let colour = match gear.make {
            Make::Steel => ZINC,
            Make::Timber => TARRED,
            Make::Painted => YACHT,
        };
        hull.merge(&mesh(&fittings, &|_| colour))
            .expect("the parts share their attributes");
    }
    let screw = (!stern.screws.is_empty()).then(|| {
        let blades = if gear.screws == 1 { 4 } else { 3 };
        let one = painted(&screw(stern.radius, blades), |_| BRONZE);
        (one, stern.screws)
    });
    Some(Below {
        hull,
        timber,
        screw,
    })
}

#[cfg(test)]
mod tests {
    use timefly_core::maritime::{VesselType, shipped_table};

    use super::super::kits::kit;
    use super::*;

    fn types() -> &'static [VesselType] {
        &shipped_table().types
    }

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        let p = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let p = p.as_float3().unwrap();
        p.iter().map(|p| Vec3::from_array(*p)).collect()
    }

    fn ships() -> impl Iterator<Item = (&'static str, Hull, HullForm, Below)> {
        types().iter().filter_map(|t| {
            let kit = kit(&t.id)?;
            let below = below(&t.id, &t.hull, &kit.form, kit.strakes)?;
            Some((t.id.as_str(), t.hull, kit.form, below))
        })
    }

    #[test]
    fn what_is_below_stays_below_and_within_the_ship() {
        let mut seen = 0;
        for (id, h, _, below) in ships() {
            seen += 1;
            let (l, b, d) = (h.length_m as f32, h.beam_m as f32, h.draft_m as f32);
            for p in points(&below.hull) {
                assert!(p.is_finite(), "{id}");
                assert!(p.x.abs() <= 0.5 * l + 0.01, "{id}: {p}");
                assert!(p.z.abs() <= 0.52 * b + 0.05, "{id}: {p}");
                assert!(p.y <= ABOVE_M + 1e-3, "{id}: {p}");
                assert!(p.y >= -1.25 * d - 0.5, "{id}: {p}");
            }
            // It covers the plain hull's bottom amidships.
            let lowest = points(&below.hull).iter().map(|p| p.y).fold(0.0, f32::min);
            assert!(lowest < -d, "{id}: {lowest}");
        }
        assert!(seen > 20, "{seen}");
    }

    /// A wooden bottom is planked as its sides are, and no other.
    #[test]
    fn wooden_bottoms_are_planked() {
        for (id, _, _, below) in ships() {
            let wooden = gear(id).unwrap().make == Make::Timber;
            assert_eq!(below.timber.is_some(), wooden, "{id}");
            let relief = below.hull.attribute(Mesh::ATTRIBUTE_TANGENT);
            assert_eq!(relief.is_some(), wooden, "{id}");
            if wooden {
                assert!(kit(id).unwrap().colours[0].wood.is_some(), "{id}");
            }
        }
    }

    #[test]
    fn the_skin_hides_the_plain_hull() {
        for (id, h, form, _) in ships() {
            for u in steps(-0.98, 0.98, 41) {
                let bottom = bottom_m(&form, u, h.draft_m as f32);
                if bottom >= 0.0 {
                    continue;
                }
                let corner = half_width(&h, &form, u, bottom);
                let s = section(&h, &form, u);
                assert!(s[2].x > corner && s[2].y < bottom, "{id} at {u}");
                assert!(s[0].y < bottom, "{id} at {u}");
                assert!(
                    s.windows(2).all(|w| w[0].y <= w[1].y + 1e-4),
                    "{id} at {u}: {s:?}"
                );
            }
        }
    }

    #[test]
    fn propellers_turn_in_the_open_water_under_the_stern() {
        for (id, h, form, below) in ships() {
            let Some((mesh, places)) = below.screw else {
                continue;
            };
            let reach = points(&mesh)
                .iter()
                .map(|p| p.yz().length())
                .fold(0.0, f32::max);
            for at in places {
                assert!(at.x < 0.0, "{id}: {at}");
                assert!(at.y + reach < 0.0, "{id} breaks the surface: {at} {reach}");
                assert!(
                    at.y - reach > -1.02 * h.draft_m as f32,
                    "{id}: {at} {reach}"
                );
                let hull = keel_line(&h, &form, at.x / (0.5 * h.length_m as f32));
                assert!(
                    at.y < hull,
                    "{id}: the shaft at {at} is inside the hull ({hull})"
                );
            }
        }
    }

    #[test]
    fn only_ships_that_had_one_have_a_rudder_or_a_propeller() {
        assert_eq!(gear("cargo-ship").unwrap().screws, 1);
        assert_eq!(gear("express-liner").unwrap().screws, 4);
        assert_eq!(gear("norse-longship").unwrap().rudders, 0);
        assert_eq!(gear("european-sailing-ship").unwrap().rudders, 1);
        assert_eq!(gear("kayak"), None);
        // Every type named here exists.
        for t in types() {
            let engine = kit(&t.id).is_some_and(|k| {
                k.masts
                    .iter()
                    .all(|m| m.rig == super::super::kits::Rig::None)
                    && !k.funnels.is_empty()
                    && k.paddle_wheel.is_none()
            });
            if engine {
                assert!(
                    gear(&t.id).is_some_and(|g| g.screws > 0),
                    "{} has no screw",
                    t.id
                );
            }
        }
    }
}
