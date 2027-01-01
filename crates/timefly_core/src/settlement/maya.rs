//! The Maya's towns (Tony, 2026-12-27, on Tikal in 520 CE: "a mix of 2 different types of
//! building. Are both of them representative of Mayan civilization at that time?"). Its houses
//! came from one table for all of Mesoamerica and the Andes ([`super::variety`]), so four in ten
//! were flat-roofed blocks round an inner court: Teotihuacan's apartment compounds, or the
//! Andes' kancha.
//!
//! A Maya family built separate houses, each under its own roof, round an open patio (Becker
//! 1982; Haviland's excavations at Tikal, Penn Museum's *Expedition*): of poles or wattle and
//! daub under thatch, on low platforms with plastered floors ([`Design::MayaHouse`]), a kitchen
//! hut on the bare ground behind. A few, more toward the centre, were long ranges of rooms in
//! plastered masonry under stone vaults ([`Design::MayaRange`]). The patio groups stood apart
//! among their gardens, on no street grid, and here and there round a plastered plaza with a
//! temple and a ball court.
//!
//! How often each kind stands is art direction, not a survey.

use super::layout::house_height;
use super::model::Design;
use super::model::seed_unit_at;
use super::model::{
    Building, FORM_HOUSE, FORM_STEPPED, Layout, MATERIAL_MONUMENT, MATERIAL_MUD_BRICK,
    MATERIAL_REED, MATERIAL_STONE, OrientedRect, Path,
};
use super::model::{CivicGround, Surface};
use super::{Site, SiteOrigin, Style};
use crate::deep_time::YearsBp;
use crate::geo::{GeoDir, geo_to_latlon};

/// The Maya's lands (south, north, west, east): the lowlands from Palenque and Comalcalco to
/// Copán, Yucatán, and the highlands of Chiapas and Guatemala.
const LANDS: [f64; 4] = [13.6, 22.0, -93.4, -86.5];

/// Whether a recorded city's district of `style` at `geo` is laid as patio groups
/// ([`patio_district`]) rather than as streets of blocks: a plaza town in the Maya's lands, until
/// the Spanish towns' style takes over there.
pub fn lays_patios(style: Style, geo: GeoDir) -> bool {
    let (lat, lon) = geo_to_latlon(geo);
    let [south, north, west, east] = LANDS;
    style == Style::Plaza && (south..=north).contains(&lat) && (west..=east).contains(&lon)
}

/// Whether a recorded city's district of `style` at `geo` and `age` is homesteads or patio
/// groups on open ground, not streets of blocks: Africa's ([`super::africa::lays_compounds`])
/// and the Maya's ([`lays_patios`]).
pub fn lays_no_streets(style: Style, geo: GeoDir, age: YearsBp) -> bool {
    super::africa::lays_compounds(style, geo, age) || lays_patios(style, geo)
}

/// Whether `site` is a city district of patio groups.
pub fn patios(site: &Site) -> bool {
    matches!(site.origin, SiteOrigin::Fabric(d) if d.homesteads) && site.style == Style::Plaza
}

/// Whether the patio district laid as `out` has a plaza: its temple's plot comes first, then
/// its ball court's.
pub fn has_plaza(out: &Layout) -> bool {
    out.buildings
        .first()
        .is_some_and(|b| b.form == FORM_STEPPED)
}

const STREAM_ORDER: u32 = 111;
const STREAM_GROUP: u32 = 112;
const STREAM_HOUSE: u32 = 113;
const STREAM_PLAZA: u32 = 114;

/// The spacing of the patio groups (m).
const PITCH_M: f64 = 36.0;
/// How far every other row of groups is set off, each way (a share of the pitch).
const STAGGER: f64 = 0.12;
/// The most of the lots that are built: the rest are gardens.
const MOST_BUILT: f64 = 0.92;
/// Between a patio's edge and the houses' platforms (m), and round a whole group.
const GAP_M: f64 = 0.5;

/// Half a patio's side (m): a family's, and a noble one's.
const PATIO_HALF_M: [[f64; 2]; 2] = [[4.8, 5.8], [8.0, 9.0]];
/// The most a group is turned from the district's axes (radians), a family's and a noble one's.
const TURN: [f64; 2] = [0.1, 0.03];
/// A thatched house's half length and half depth (m), its platform with it, and its height.
const HOUSE_LONG_M: [f64; 2] = [3.4, 4.7];
const HOUSE_DEEP_M: [f64; 2] = [2.4, 2.8];
const HOUSE_HEIGHT_M: [f32; 2] = [4.6, 5.8];
/// The share of the thatched houses with walls of bare poles, standing on the ground itself
/// (Becker 1982), and the platform they go without (m).
const POLE_SHARE: f64 = 0.2;
const PLATFORM_M: f32 = 0.5;
/// A kitchen hut's half sides (m) and height.
const HUT_HALF_M: [f64; 2] = [1.9, 1.6];
const HUT_HEIGHT_M: f32 = 3.0;
/// How far a hut stands off its patio's corner (m), so its thatch clears the houses' own.
const HUT_GAP_M: f64 = 1.6;
/// A masonry range's half depth (m) and height; it is nearly as long as its patio.
const RANGE_DEEP_M: [f64; 2] = [2.8, 3.2];
const RANGE_HEIGHT_M: [f32; 2] = [5.2, 6.4];
/// The share of groups with masonry ranges, at the city's edge and at its centre.
const NOBLE_SHARE: [f64; 2] = [0.03, 0.2];
/// The share of a family's groups with a kitchen hut.
const HUT_SHARE: f64 = 0.7;

/// Half the plaza's side (m), its temple's and its ball court's half sides.
const PLAZA_HALF_M: f64 = 17.0;
const TEMPLE_HALF_M: f64 = 9.0;
const COURT_HALF_M: [f64; 2] = [6.0, 11.0];
/// Half the side of the ground a plaza and its buildings take (m).
const PLAZA_REACH_M: f64 = PLAZA_HALF_M + 2.0 * COURT_HALF_M[1] + 2.0;
/// The coreness from which every district has a plaza, and the share of the outer ones that do.
const PLAZA_CORE: u8 = 128;
const OUTER_PLAZAS: f64 = 0.4;

fn lerp([lo, hi]: [f64; 2], t: f64) -> f64 {
    lo + (hi - lo) * t
}

/// A district's own frame (east and south of its middle, turned with its city).
pub struct Ground<B, T> {
    /// Half its side (m).
    pub half_m: f64,
    /// Its coreness (255 the city's centre, 1 its edge).
    pub core: u8,
    /// Whether a point is built ground.
    pub built_at: B,
    /// Turns a point into the site's frame.
    pub to_site: T,
}

/// A group's middle in its district's frame, and its turn there.
#[derive(Copy, Clone)]
struct Group {
    at: [f64; 2],
    turn: f64,
}

impl<B: Fn(f64, f64) -> bool, T: Fn(f64, f64) -> [f64; 2]> Ground<B, T> {
    /// Whether the square `reach` either side of `[u, v]` is all built ground of the district.
    fn clear(&self, [u, v]: [f64; 2], reach: f64) -> bool {
        // Closer together than the footprint's cells.
        let n = (reach / 20.0).ceil() as i32;
        let step = |k: i32| f64::from(k) * reach / f64::from(n);
        (-n..=n).all(|i| (-n..=n).all(|j| (self.built_at)(u + step(i), v + step(j))))
    }

    /// The point `[x, y]` of `group` in the site's frame.
    fn point(&self, group: Group, [x, y]: [f64; 2]) -> [f64; 2] {
        let (s, c) = group.turn.sin_cos();
        (self.to_site)(group.at[0] + x * c - y * s, group.at[1] + x * s + y * c)
    }

    /// A plot of `group` at `at`, its front toward the group's middle along the axis it stands
    /// off on the most.
    fn plot(&self, group: Group, at: [f64; 2], half: [f64; 2]) -> OrientedRect {
        let front = if at[0].abs() > at[1].abs() {
            [at[0] - at[0].signum(), at[1]]
        } else {
            [at[0], at[1] - at[1].signum()]
        };
        let (centre, front) = (self.point(group, at), self.point(group, front));
        OrientedRect {
            centre,
            half,
            yaw: (front[0] - centre[0]).atan2(front[1] - centre[1]),
        }
    }

    /// The plastered square `half` either side of `group`'s middle.
    fn floor(&self, group: Group, half: f64) -> CivicGround {
        CivicGround {
            rect: self.plot(group, [0.0, 0.0], [half, half]),
            surface: Surface::Plaster,
            verge_m: 0.0,
            marks: None,
        }
    }
}

/// How far (m) from its middle a group of patio half `patio` and houses `deep` in half depth
/// reaches, turned by `turn`.
fn reach(patio: f64, deep: f64, turn: f64) -> f64 {
    let (s, c) = turn.abs().sin_cos();
    (patio + GAP_M + 2.0 * deep) * (c + s)
}

/// The four sides a patio's houses stand on.
const SIDES: [[f64; 2]; 4] = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];

/// A recorded Maya city's district: up to `n` buildings in patio groups over its built ground, the
/// lots taken in a seeded order until they are all housed; no street blocks and no block boxes.
/// Its plaza, where it has one ([`has_plaza`]), comes first.
pub fn patio_district<B, T>(site: &Site, n: usize, ground: &Ground<B, T>) -> Layout
where
    B: Fn(f64, f64) -> bool,
    T: Fn(f64, f64) -> [f64; 2],
{
    let unit = |stream: u32, k: u64| seed_unit_at(site.seed, stream, k);
    let half = ground.half_m;
    let lots = (2.0 * half / PITCH_M).floor().max(1.0) as i64;
    let pitch = 2.0 * half / lots as f64;
    let mut order: Vec<(f64, u64, [f64; 2])> = (0..lots * lots)
        .map(|k| {
            let (i, j) = (k % lots, k / lots);
            let shift = if j % 2 == 0 { -STAGGER } else { STAGGER };
            let middle = [
                -half + (i as f64 + 0.5 + shift) * pitch,
                -half + (j as f64 + 0.5) * pitch,
            ];
            (unit(STREAM_ORDER, k as u64), k as u64, middle)
        })
        .filter(|&(_, _, [u, v])| (ground.built_at)(u, v))
        .collect();
    let mut out = Layout::default();
    let plaza = plaza_at(site, ground, &order).filter(|_| n >= 12);
    if let Some(at) = plaza {
        lay_plaza(ground, at, &mut out);
        let keep = PLAZA_REACH_M + pitch / 2.0;
        order.retain(|&(_, _, [u, v])| (u - at[0]).abs() >= keep || (v - at[1]).abs() >= keep);
    }
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    order.truncate((order.len() as f64 * MOST_BUILT).ceil() as usize);
    for (_, lot, middle) in order {
        let left = n.saturating_sub(out.buildings.len());
        if left == 0 {
            break;
        }
        lay_group(site, ground, lot, middle, pitch, left, &mut out);
    }
    out
}

/// The middle of the lot nearest the district's middle that has room for a plaza, if the
/// district has one.
fn plaza_at<B, T>(
    site: &Site,
    ground: &Ground<B, T>,
    lots: &[(f64, u64, [f64; 2])],
) -> Option<[f64; 2]>
where
    B: Fn(f64, f64) -> bool,
    T: Fn(f64, f64) -> [f64; 2],
{
    let has = ground.core >= PLAZA_CORE || seed_unit_at(site.seed, STREAM_PLAZA, 0) < OUTER_PLAZAS;
    has.then_some(())?;
    lots.iter()
        .map(|&(_, _, at)| at)
        .filter(|&at| ground.clear(at, PLAZA_REACH_M))
        .min_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1])))
}

/// Lays a plaza at `at`: its plastered floor, the temple's plot on its east side, the ball
/// court's on its north and two masonry ranges on the others. [`super::architecture`] raises the
/// temple and the ball court of their century; before it the plots hold a stepped platform and
/// a range.
fn lay_plaza<B, T>(ground: &Ground<B, T>, at: [f64; 2], out: &mut Layout)
where
    B: Fn(f64, f64) -> bool,
    T: Fn(f64, f64) -> [f64; 2],
{
    let group = Group { at, turn: 0.0 };
    let edge = PLAZA_HALF_M + 1.0;
    let mut stand = |at: [f64; 2], half: [f64; 2], height_m, form, material| {
        out.buildings.push(Building {
            footprint: ground.plot(group, at, half),
            height_m,
            form,
            material,
        });
    };
    stand(
        [edge + TEMPLE_HALF_M, 0.0],
        [TEMPLE_HALF_M; 2],
        13.0,
        FORM_STEPPED,
        MATERIAL_MONUMENT,
    );
    // Its alley runs from front to back, out from the plaza.
    let range = Design::MayaRange.form();
    stand(
        [0.0, -edge - COURT_HALF_M[1]],
        COURT_HALF_M,
        4.0,
        range,
        MATERIAL_STONE,
    );
    let ranges = [0.8 * PLAZA_HALF_M, RANGE_DEEP_M[1]];
    for side in [[-1.0, 0.0], [0.0, 1.0]] {
        let off = edge + ranges[1];
        stand(
            [side[0] * off, side[1] * off],
            ranges,
            RANGE_HEIGHT_M[1],
            range,
            MATERIAL_STONE,
        );
    }
    out.grounds.push(ground.floor(group, PLAZA_HALF_M));
}

/// Lays lot `lot`'s patio group round its `middle`, at most `left` buildings, where its ground is
/// built: a noble family's masonry ranges now and then, more toward the centre, else a family's
/// thatched houses.
fn lay_group<B, T>(
    site: &Site,
    ground: &Ground<B, T>,
    lot: u64,
    middle: [f64; 2],
    pitch: f64,
    left: usize,
    out: &mut Layout,
) where
    B: Fn(f64, f64) -> bool,
    T: Fn(f64, f64) -> [f64; 2],
{
    let draw = |k: u64| seed_unit_at(site.seed, STREAM_GROUP, 16 * lot + k);
    // Where a group `wide` in reach stands in its lot and its district, if it fits.
    let place = |wide: f64| {
        let room = (pitch / 2.0 - GAP_M - wide).max(0.0);
        let edge = ground.half_m - GAP_M - wide;
        let along = |m: f64, k: u64| {
            let (lo, hi) = ((m - room).max(-edge), (m + room).min(edge));
            (lo <= hi).then(|| lerp([lo, hi], draw(k)))
        };
        let at = [along(middle[0], 0)?, along(middle[1], 1)?];
        ground.clear(at, wide).then_some(at)
    };
    let noble_share = lerp(NOBLE_SHARE, f64::from(ground.core) / 255.0);
    let kinds: &[usize] = if draw(2) < noble_share { &[1, 0] } else { &[0] };
    let found = kinds.iter().find_map(|&noble| {
        let patio = lerp(PATIO_HALF_M[noble], draw(3));
        let turn = TURN[noble] * (2.0 * draw(4) - 1.0);
        let deep = [HOUSE_DEEP_M, RANGE_DEEP_M][noble][1];
        let at = place(reach(patio, deep, turn))?;
        Some((noble == 1, patio, Group { at, turn }))
    });
    let Some((noble, patio, group)) = found else {
        return;
    };
    // Two to four of the sides, from a seeded one round; a noble patio is closed on three or four.
    let sides = if noble {
        3 + usize::from(draw(5) < 0.5)
    } else {
        2 + (3.0 * draw(5)) as usize
    }
    .min(left);
    let first = (4.0 * draw(6)) as usize;
    let ranges = if noble { 2 } else { 0 };
    for k in 0..sides {
        let side = SIDES[(first + k) % 4];
        let own = |a: u64| seed_unit_at(site.seed, STREAM_HOUSE, 32 * lot + 4 * k as u64 + a);
        let building = if k < ranges {
            let half = [
                lerp([0.8, 0.98], own(0)) * patio,
                lerp(RANGE_DEEP_M, own(1)),
            ];
            let height = house_height(RANGE_HEIGHT_M, own(2));
            (half, height, Design::MayaRange.form(), MATERIAL_STONE)
        } else {
            let half = [lerp(HOUSE_LONG_M, own(0)), lerp(HOUSE_DEEP_M, own(1))];
            let height = house_height(HOUSE_HEIGHT_M, own(2));
            if own(3) < POLE_SHARE {
                (half, height - PLATFORM_M, FORM_HOUSE, MATERIAL_REED)
            } else {
                (half, height, Design::MayaHouse.form(), MATERIAL_MUD_BRICK)
            }
        };
        let (half, height_m, form, material) = building;
        let off = patio + GAP_M + half[1];
        out.buildings.push(Building {
            footprint: ground.plot(group, [side[0] * off, side[1] * off], half),
            height_m,
            form,
            material,
        });
    }
    // The kitchen, on the bare ground off a corner of the patio.
    if !noble && sides < left && draw(7) < HUT_SHARE {
        let off = patio + HUT_GAP_M + HUT_HALF_M[0];
        let corner = SIDES[first];
        let at = [off * (corner[0] - corner[1]), off * (corner[0] + corner[1])];
        out.buildings.push(Building {
            footprint: ground.plot(group, at, HUT_HALF_M),
            height_m: HUT_HEIGHT_M,
            form: FORM_HOUSE,
            material: MATERIAL_REED,
        });
    }
    out.grounds.push(ground.floor(group, patio));
    // The way in, by the corner across from the kitchen.
    let corner = SIDES[(first + 2) % 4];
    let way = [corner[0] - corner[1], corner[0] + corner[1]];
    let far = patio + GAP_M + HOUSE_DEEP_M[1];
    out.paths.push(Path {
        points: vec![
            ground.point(group, [0.0, 0.0]),
            ground.point(group, [far * way[0], far * way[1]]),
        ],
        width_m: 1.5,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::settlement::architecture::regional_layout;
    use crate::settlement::city::FabricDistrict as District;
    use crate::settlement::{KitId, Setting, Tier};

    const TIKAL: [f64; 2] = [17.222, -89.624];

    /// A district of a Maya city: five cells of 100 m a side, `mask` of them built.
    fn site(mask: u32, core: u8, per_ha: f32, seed: u32) -> Site {
        let d = District {
            mask,
            core,
            cell_m: 100.0,
            turn: 0.3,
            per_ha,
            main: Surface::Plaster,
            lanes: Surface::Earth,
            temple: None,
            bazaars: 0,
            port: false,
            carthage: false,
            atlas: None,
            play: None,
            hospital: None,
            school: None,
            worship: None,
            station: None,
            water_tower: false,
            homesteads: true,
            compact: false,
            town: None,
        };
        Site {
            origin: SiteOrigin::Fabric(d),
            tier: Tier::Town,
            kit: KitId(0),
            centre: geo_to_render(latlon_to_geo(TIKAL[0], TIKAL[1])),
            seed,
            buildings: d.houses_wanted(Style::Plaza).round() as u32,
            city: false,
            farming: false,
            platform_top_m: None,
            setting: Setting::OPEN,
            style: Style::Plaza,
            room_m: None,
        }
    }

    fn overlap(a: &OrientedRect, b: &OrientedRect) -> bool {
        let part = |r: &OrientedRect| {
            let (s, c) = r.yaw.sin_cos();
            (r.centre.into(), bevy_math::DVec2::new(c, -s), r.half.into())
        };
        crate::works::rects_overlap(part(a), part(b))
    }

    const FULL: u32 = (1 << 25) - 1;

    fn count(out: &Layout, design: Design) -> usize {
        out.buildings
            .iter()
            .filter(|b| b.form == design.form())
            .count()
    }

    #[test]
    fn the_mayas_plaza_towns_lay_patios_and_their_neighbours_do_not() {
        for (what, lat, lon) in [
            ("Tikal", 17.222, -89.624),
            ("Palenque", 17.484, -92.046),
            ("Copan", 14.838, -89.142),
            ("Mayapan", 20.629, -89.461),
            ("Kaminaljuyu", 14.633, -90.549),
        ] {
            let at = latlon_to_geo(lat, lon);
            assert!(lays_patios(Style::Plaza, at), "{what}");
            assert!(!lays_patios(Style::Colonial, at), "{what}");
        }
        for (what, lat, lon) in [
            ("Teotihuacan", 19.692, -98.844),
            ("Monte Alban", 17.044, -96.768),
            ("Cusco", -13.517, -71.979),
            ("Cahokia", 38.655, -90.062),
        ] {
            assert!(
                !lays_patios(Style::Plaza, latlon_to_geo(lat, lon)),
                "{what}"
            );
        }
    }

    /// Tikal in 520 CE (Tony, 2026-12-27): thatched houses mostly, a few masonry ranges, a temple
    /// and a ball court on a plaza, and none of central Mexico's courtyard blocks.
    #[test]
    fn a_maya_district_is_thatch_round_patios_with_a_few_masonry_ranges() {
        use crate::settlement::layout::FORM_COURTYARD_HOUSE;
        for seed in 0..20 {
            let s = site(FULL, 200, 45.0, seed);
            let out = regional_layout(&s, YearsBp::of_year(520));
            assert!(out.masses.is_empty() && out.street_blocks.is_empty());
            let wanted = f64::from(s.buildings);
            let n = out.buildings.len() as f64;
            assert!((0.9 * wanted..=wanted).contains(&n), "{n} of {wanted}");
            assert_eq!(out.buildings[0].form, Design::Maya.form());
            assert_eq!(out.buildings[1].form, Design::BallCourt.form());
            assert!(
                out.buildings.iter().all(|b| b.form != FORM_COURTYARD_HOUSE),
                "{seed}"
            );
            let ranges = count(&out, Design::MayaRange) as f64 / n;
            assert!((0.02..0.25).contains(&ranges), "{seed}: {ranges}");
            let thatch = count(&out, Design::MayaHouse) as f64 / n;
            assert!((0.4..0.72).contains(&thatch), "{seed}: {thatch}");
        }
    }

    /// Every house stands on built ground, clear of the others and of the patios, and faces a
    /// patio.
    #[test]
    fn houses_stand_apart_and_face_their_patio() {
        // The two western columns of cells and the whole square, thin and crowded.
        let west = (0..5).map(|j| 0b11 << (5 * j)).sum::<u32>();
        for (mask, per_ha) in [(west, 45.0), (FULL, 45.0), (FULL, 150.0)] {
            let s = site(mask, 220, per_ha, 7);
            let SiteOrigin::Fabric(d) = s.origin else {
                panic!("a city's district");
            };
            let out = regional_layout(&s, YearsBp::of_year(520));
            assert!(out.buildings.len() > 40);
            let (sin, cos) = f64::from(d.turn).sin_cos();
            for (i, a) in out.buildings.iter().enumerate() {
                for [x, z] in a.footprint.corners() {
                    let (u, v) = (x * cos - z * sin, x * sin + z * cos);
                    assert!(d.built_at(u, v), "{a:?} at {u} {v}");
                }
                for b in &out.buildings[i + 1..] {
                    assert!(!overlap(&a.footprint, &b.footprint), "{a:?} {b:?}");
                }
                for g in &out.grounds {
                    assert!(!overlap(&a.footprint, &g.rect), "{a:?} {g:?}");
                }
                if [Design::MayaHouse, Design::MayaRange]
                    .contains(&Design::from_form(a.form).unwrap_or(Design::Maya))
                {
                    let ([x, z], (sin, cos)) = (a.footprint.centre, a.footprint.yaw.sin_cos());
                    let step = a.footprint.half[1] + 3.0;
                    let door = [x + step * sin, z + step * cos];
                    assert!(
                        out.grounds
                            .iter()
                            .any(|g| g.rect.contains(door[0], door[1], 0.0)),
                        "{a:?} faces no patio"
                    );
                }
            }
        }
    }

    /// A district without a plaza raises no temple in a family's house, and before the temples'
    /// own date the plaza has a plain stepped platform.
    #[test]
    fn temples_stand_only_on_plazas() {
        let mut without = 0;
        for seed in 0..30 {
            let s = site(FULL, 10, 45.0, seed);
            let out = regional_layout(&s, YearsBp::of_year(520));
            let temples = count(&out, Design::Maya);
            let plaza = out.grounds.iter().any(|g| g.rect.half[0] == PLAZA_HALF_M);
            assert_eq!(temples, usize::from(plaza), "{seed}");
            assert_eq!(count(&out, Design::BallCourt), temples, "{seed}");
            without += usize::from(!plaza);
        }
        assert!((8..=26).contains(&without), "{without} of 30");
        let early = regional_layout(&site(FULL, 220, 45.0, 1), YearsBp::of_year(-200));
        assert_eq!(early.buildings[0].form, FORM_STEPPED);
        assert_eq!(count(&early, Design::Maya), 0);
    }
}
