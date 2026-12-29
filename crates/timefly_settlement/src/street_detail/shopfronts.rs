//! Commercial streetfront placement, storefront frame/awning/window geometry, and textured fascia
//! signboard mesh batching.

use std::collections::{BTreeMap, HashMap};

use bevy_math::{DVec2, Vec3};
use bevy_mesh::Mesh;
use timefly_core::deep_time::YearCe;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::frame::FrameBasis;
use timefly_core::settlement::city::shopfronts::{
    PharmacyEmblem, SHOPFRONTS_FROM_CE, SOLE_MATES_COBBLER, SOLE_MATES_FISH, ShopEra, ShopProp,
    ShopRegions, ShopfrontSign, SignBadge, SignLanguage, allows_patio, pharmacy_emblem, pick_shop,
    shop, shop_badge, shop_region, shop_uv, shopfront_sign, sole_mates_partner,
};
use timefly_core::settlement::city::street_detail::sidewalks_in;
use timefly_geom::Builder;

use super::generic::{hash_at, wire_model};
use super::shop_props::prop_model;
use super::{CANAL_CLEAR_M, Ground, Piece, turn, v3, yaw};
use crate::street_signs::faces::Faces;

const FRAME: [u8; 3] = [44, 46, 50];
const STALL: [u8; 3] = [78, 74, 70];
const WARM_GLASS: [u8; 3] = [212, 198, 154];
const COOL_GLASS: [u8; 3] = [132, 158, 174];
const PANE_BAR: [u8; 3] = [226, 220, 204];
const AWNING_WHITE: [u8; 3] = [238, 234, 224];
const DOOR_WOOD: [u8; 3] = [84, 58, 40];
const BRASS: [u8; 3] = [208, 172, 68];
const GINGER_CAT: [u8; 3] = [208, 126, 52];
const CRACK_WHITE: [u8; 3] = [232, 238, 242];
const DRUM_RING: [u8; 3] = [194, 198, 204];
const STONE_PIER: [u8; 3] = [184, 168, 142];
const TIMBER: [u8; 3] = [104, 72, 46];
/// What is behind an open shopfront whose room is not drawn.
pub const ALCOVE_DARK: [u8; 3] = [34, 26, 22];
const COUNTER_TOP: [u8; 3] = [152, 134, 110];
const LINEN_NATURAL: [u8; 3] = [214, 200, 174];

const SALT_WALL: u32 = 0x540F_0001;
const SALT_PICK: u32 = 0x540F_0002;
const SALT_PATIO: u32 = 0x540F_0003;

/// Minimum sidewalk clearance (m) required to place outdoor restaurant patio seating.
pub const PATIO_MIN_SIDEWALK_M: f32 = 2.8;
const PATIO_MIN_BAY_WIDTH_M: f32 = 4.2;
const PATIO_CHANCE: f64 = 0.50;

/// One street-facing ground-floor building wall eligible for commercial retail bays.
#[derive(Copy, Clone, Debug)]
pub struct ShopWall {
    pub a: DVec2,
    pub b: DVec2,
    pub out: DVec2,
    pub base_y: f32,
    pub height: f32,
    pub commercial_chance: f64,
    pub sidewalk_m: f32,
}

fn hash_u64(p: DVec2, salt: u32) -> u64 {
    let x = p.x.round() as i64 as u64;
    let z = p.y.round() as i64 as u64;
    let mut h = x
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(z.wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .wrapping_add(u64::from(salt).wrapping_mul(0x94D0_49BB_1331_11EB));
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

fn nearest_pole_front(at: DVec2, out: DVec2, poles: &[Vec3]) -> Option<Vec3> {
    poles
        .iter()
        .copied()
        .filter_map(|p| {
            let p2 = DVec2::new(f64::from(p.x), f64::from(p.z));
            let rel = p2 - at;
            let d = rel.length();
            (d <= 22.0 && rel.dot(out) > 1.0).then_some((d, p))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, p)| p)
}

fn choose_bay_shops(
    wall_mid: DVec2,
    bays: usize,
    year: YearCe,
    lang: Option<SignLanguage>,
    region: ShopRegions,
) -> Vec<u16> {
    let mut out = Vec::with_capacity(bays);
    let mut i = 0;
    let mut prev = None;
    let allow_paired = lang.is_some_and(SignLanguage::has_sole_mates_pun);
    while i < bays {
        let salt = SALT_PICK.wrapping_add(i as u32 * 31);
        let h = hash_u64(wall_mid, salt);
        if allow_paired
            && i + 1 < bays
            && let Some(id) = pick_shop(year, region, h, true)
            && sole_mates_partner(id).is_some()
        {
            out.push(SOLE_MATES_FISH);
            out.push(SOLE_MATES_COBBLER);
            prev = Some(SOLE_MATES_COBBLER);
            i += 2;
            continue;
        }
        let mut id = pick_shop(year, region, h, false).unwrap_or(0);
        if prev == Some(id) {
            id =
                pick_shop(year, region, h.wrapping_add(0x9E37_79B9_7F4A_7C15), false).unwrap_or(id);
        }
        out.push(id);
        prev = Some(id);
        i += 1;
    }
    out
}

/// Places procedural `Piece::Shopfront` bays along eligible street-facing walls.
pub fn place_shopfronts(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    basis: &FrameBasis,
    walls: &[ShopWall],
    utility_poles: &[Vec3],
    year: YearCe,
) {
    if year < SHOPFRONTS_FROM_CE {
        return;
    }
    for w in walls {
        let len = w.a.distance(w.b);
        if len < 4.5 {
            continue;
        }
        let mid = (w.a + w.b) * 0.5;
        if ground.canal_within(mid + w.out * 1.0, CANAL_CLEAR_M) {
            continue;
        }
        let geo_mid = render_to_geo(basis.local_to_dir(mid.x, mid.y));
        let region = shop_region(geo_mid);
        let era = ShopEra::of(year, region);
        let open = era.is_open();
        let chance = if era == ShopEra::Ancient {
            w.commercial_chance * 0.7
        } else {
            w.commercial_chance
        };
        if hash_at(mid, SALT_WALL) >= chance {
            continue;
        }
        let lang = match shopfront_sign(geo_mid, year) {
            ShopfrontSign::Disabled => continue,
            ShopfrontSign::EmblemOnly => None,
            ShopfrontSign::Text(l) => Some(l),
        };
        let usable = len - 0.6;
        let bays = (usable / 5.2).floor().clamp(1.0, 6.0) as usize;
        let bay_w = usable / bays as f64;
        let axis = (w.b - w.a) / len;
        let ids = choose_bay_shops(mid, bays, year, lang, region);
        let height = if open {
            (w.height * 0.55).min(w.height - 0.30).clamp(2.5, 3.5)
        } else {
            (w.height * 0.45).clamp(3.1, 3.8)
        };
        let facing = yaw(w.out);
        let patio_room = sidewalks_in(year)
            && !open
            && w.sidewalk_m >= PATIO_MIN_SIDEWALK_M
            && bay_w as f32 >= PATIO_MIN_BAY_WIDTH_M;
        for (i, shop_id) in ids.into_iter().enumerate() {
            let t = 0.3 + (i as f64 + 0.5) * bay_w;
            let at_2d = w.a + axis * t + w.out * 0.04;
            let at_y = w.base_y.max(ground.ground(at_2d));
            let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(at_2d.x, at_2d.y)));
            let emblem = pharmacy_emblem(lat, lon, year);
            let wire_to = lang
                .filter(|&l| shop_badge(shop_id, l) == SignBadge::TelegraphWire)
                .and_then(|_| nearest_pole_front(at_2d, w.out, utility_poles));
            let patio = patio_room
                && allows_patio(shop_id)
                && !ground.canal_within(at_2d + w.out * 2.0, CANAL_CLEAR_M)
                && !escalator_by(ground, at_2d, axis * bay_w, w.out)
                && hash_at(at_2d, SALT_PATIO) < PATIO_CHANCE;
            pieces.push(Piece::Shopfront {
                at: v3(at_2d, at_y),
                facing,
                width: bay_w as f32,
                height,
                shop_id,
                lang,
                era,
                emblem,
                wire_to,
                patio,
            });
        }
    }
}

/// Whether an escalator runs through the room that a patio takes up before a `bay` whose front's
/// middle is `at`, its rail about 2 m `out`.
fn escalator_by(ground: &impl Ground, at: DVec2, bay: DVec2, out: DVec2) -> bool {
    [-0.5, -0.25, 0.0, 0.25, 0.5].iter().any(|&along| {
        [0.3, 1.1, 1.9]
            .iter()
            .any(|&off| ground.escalator_at(at + bay * along + out * off))
    })
}

/// Builds the 3D storefront architecture, awning, window gags, and exterior props for one bay.
#[allow(clippy::too_many_arguments)]
pub(super) fn shopfront_model(
    out: &mut HashMap<[u8; 3], Builder>,
    at: Vec3,
    facing: f32,
    width: f32,
    height: f32,
    shop_id: u16,
    lang: Option<SignLanguage>,
    era: ShopEra,
    emblem: PharmacyEmblem,
    wire_to: Option<Vec3>,
    patio: bool,
) {
    if era.is_open() {
        open_shopfront_model(out, at, facing, width, height, shop_id, era, emblem);
    } else {
        let badge = lang.map_or(SignBadge::None, |l| shop_badge(shop_id, l));
        modern_shopfront_model(
            out, at, facing, width, height, shop_id, era, badge, emblem, wire_to, patio,
        );
    }
}

/// How wide and how high (m) an open shopfront's opening is, from the pavement up.
pub fn front_opening(width: f32, height: f32) -> [f32; 2] {
    [(width - 0.56).max(1.2), (height - 0.56).max(1.8)]
}

/// The dark behind an open shopfront's opening, for where its room is not drawn: its middle, the
/// way it faces and its size, on the front of its wall.
pub fn dark_of(piece: &Piece) -> Option<(Vec3, f32, [f32; 2])> {
    let Piece::Shopfront {
        at,
        facing,
        width,
        height,
        era,
        ..
    } = *piece
    else {
        return None;
    };
    let [w, h] = front_opening(width, height);
    let middle = at + turn(facing) * Vec3::new(0.05, h / 2.0, 0.0);
    era.is_open().then_some((middle, facing, [w, h]))
}

#[allow(clippy::too_many_arguments)]
fn open_shopfront_model(
    out: &mut HashMap<[u8; 3], Builder>,
    at: Vec3,
    facing: f32,
    width: f32,
    height: f32,
    shop_id: u16,
    era: ShopEra,
    emblem: PharmacyEmblem,
) {
    let entry = shop(shop_id);
    let rot = turn(facing);
    let pt = |x: f32, y: f32, z: f32| at + rot * Vec3::new(x, y, z);
    let lintel_y = height - 0.34;
    let [open_w, open_h] = front_opening(width, height);
    // Flanking stone/plaster piers
    let piers = out.entry(STONE_PIER).or_default();
    for sz in [-width * 0.5 + 0.14, width * 0.5 - 0.14] {
        piers.cuboid(
            pt(0.03, height * 0.5, sz),
            Vec3::new(0.22, height, 0.28),
            rot,
        );
    }
    // Waist-high serving counter on -z side, walk-in doorway on +z side
    let counter_w = open_w * 0.62;
    let counter_z = -open_w * 0.5 + counter_w * 0.5;
    out.entry(STONE_PIER).or_default().cuboid(
        pt(0.20, 0.44, counter_z),
        Vec3::new(0.44, 0.88, counter_w),
        rot,
    );
    out.entry(COUNTER_TOP).or_default().cuboid(
        pt(0.24, 0.91, counter_z),
        Vec3::new(0.52, 0.08, counter_w + 0.06),
        rot,
    );
    // Heavy timber lintel beam across the top
    let timber = out.entry(TIMBER).or_default();
    timber.cuboid(pt(0.03, lintel_y, 0.0), Vec3::new(0.22, 0.44, width), rot);
    // Folded wooden shutter resting against the doorway jamb
    let shutter_z = open_w * 0.5 - 0.12;
    timber.cuboid(
        pt(0.18, open_h * 0.45, shutter_z),
        Vec3::new(0.08, open_h * 0.88, 0.26),
        rot,
    );
    // Woven cloth shade canopy + diagonal timber poles
    if let Some(cloth) = entry.awning {
        let canopy_y = (height - 0.72).max(2.05);
        let stripes = 5usize;
        let canopy_w = (width - 0.20).max(1.2);
        let sw = canopy_w / stripes as f32;
        let tilt = rot * bevy_math::Quat::from_rotation_z(-0.35);
        for i in 0..stripes {
            let sz = -canopy_w * 0.5 + (i as f32 + 0.5) * sw;
            let c = if i % 2 == 0 { cloth } else { LINEN_NATURAL };
            out.entry(c).or_default().cuboid(
                pt(0.58, canopy_y, sz),
                Vec3::new(1.15, 0.04, sw),
                tilt,
            );
        }
        let poles = out.entry(TIMBER).or_default();
        for sz in [-canopy_w * 0.46, canopy_w * 0.46] {
            poles.prism(
                pt(0.12, canopy_y - 0.42, sz),
                pt(1.06, canopy_y - 0.19, sz),
                0.025,
            );
        }
    }
    prop_model(
        out,
        at,
        facing,
        (width, height),
        entry.prop,
        era,
        emblem,
        SignBadge::None,
        false,
    );
}

#[allow(clippy::too_many_arguments)]
fn modern_shopfront_model(
    out: &mut HashMap<[u8; 3], Builder>,
    at: Vec3,
    facing: f32,
    width: f32,
    height: f32,
    shop_id: u16,
    era: ShopEra,
    badge: SignBadge,
    emblem: PharmacyEmblem,
    wire_to: Option<Vec3>,
    patio: bool,
) {
    let entry = shop(shop_id);
    let rot = turn(facing);
    let pt = |x: f32, y: f32, z: f32| at + rot * Vec3::new(x, y, z);
    let fascia_y = height - 0.36;
    let frame = out.entry(FRAME).or_default();
    // Side pilasters & fascia backing box
    for sz in [-width * 0.5 + 0.09, width * 0.5 - 0.09] {
        frame.cuboid(
            pt(0.06, height * 0.5, sz),
            Vec3::new(0.14, height, 0.18),
            rot,
        );
    }
    frame.cuboid(pt(0.09, fascia_y, 0.0), Vec3::new(0.16, 0.62, width), rot);
    // Stallriser under display window
    out.entry(STALL).or_default().cuboid(
        pt(0.05, 0.32, 0.0),
        Vec3::new(0.12, 0.64, width - 0.18),
        rot,
    );
    // Display window & doorway
    let door_z = width * 0.5 - 0.62;
    let win_w = (width - 1.48).max(0.8);
    let win_z = -0.45;
    let glass = if matches!(
        entry.prop,
        ShopProp::ClinicPulse | ShopProp::BankVault | ShopProp::LaundromatDrums
    ) {
        COOL_GLASS
    } else {
        WARM_GLASS
    };
    out.entry(glass)
        .or_default()
        .cuboid(pt(0.04, 1.48, win_z), Vec3::new(0.04, 1.62, win_w), rot);
    if era == ShopEra::Paned {
        // Glazing bars round panes the size a glassblower's disc was cut into.
        let bars = out.entry(PANE_BAR).or_default();
        let across = (win_w / 0.36).round().max(2.0) as i32;
        for k in 1..across {
            let z = win_z + win_w * (k as f32 / across as f32 - 0.5);
            bars.cuboid(pt(0.075, 1.48, z), Vec3::new(0.03, 1.62, 0.035), rot);
        }
        for k in 1..4 {
            let y = 0.67 + 1.62 * k as f32 / 4.0;
            bars.cuboid(pt(0.075, y, win_z), Vec3::new(0.03, 0.035, win_w), rot);
        }
    }
    out.entry(DOOR_WOOD).or_default().cuboid(
        pt(0.04, 1.12, door_z),
        Vec3::new(0.06, 2.24, 0.92),
        rot,
    );
    out.entry(BRASS).or_default().cuboid(
        pt(0.09, 1.05, door_z - 0.30),
        Vec3::new(0.04, 0.18, 0.04),
        rot,
    );
    // Striped fabric awning
    if let Some(awning) = entry.awning {
        let stripes = 5usize;
        let sw = (width - 0.12) / stripes as f32;
        let tilt = rot * bevy_math::Quat::from_rotation_z(-0.42);
        for i in 0..stripes {
            let sz = -(width - 0.12) * 0.5 + (i as f32 + 0.5) * sw;
            let c = if i % 2 == 0 { awning } else { AWNING_WHITE };
            out.entry(c)
                .or_default()
                .cuboid(pt(0.46, 2.38, sz), Vec3::new(0.95, 0.06, sw), tilt);
        }
    }
    // Window badges & laundromat porthole drums
    if badge == SignBadge::Cat {
        out.entry(GINGER_CAT).or_default().cuboid(
            pt(0.14, 0.72, win_z),
            Vec3::new(0.18, 0.16, 0.28),
            rot,
        );
    }
    if badge == SignBadge::CrackedGlass {
        let cracks = out.entry(CRACK_WHITE).or_default();
        for a in [0.4f32, 1.2, 2.1, -0.7, -1.8] {
            cracks.prism(
                pt(0.075, 1.48, win_z),
                pt(0.075, 1.48 + a.sin() * 0.55, win_z + a.cos() * 0.55),
                0.012,
            );
        }
    }
    if entry.prop == ShopProp::LaundromatDrums {
        let count = ((win_w / 0.72).floor() as usize).clamp(2, 4);
        for i in 0..count {
            let dz = win_z - win_w * 0.5 + (i as f32 + 0.5) * (win_w / count as f32);
            let c = pt(0.07, 1.05, dz);
            let n = rot * Vec3::X;
            out.entry(DRUM_RING)
                .or_default()
                .prism(c, c + n * 0.05, 0.24);
            let colour = match i % 3 {
                0 => [48, 122, 188],
                1 => [196, 78, 92],
                _ => [226, 222, 212],
            };
            out.entry(colour)
                .or_default()
                .prism(c + n * 0.04, c + n * 0.07, 0.17);
        }
    }
    prop_model(
        out,
        at,
        facing,
        (width, height),
        entry.prop,
        era,
        emblem,
        badge,
        patio,
    );
    if patio {
        super::shop_props::patio_model(out, at, facing, width, entry.awning, shop_id);
    }
    if let Some(pole_top) = wire_to {
        let eave = pt(0.18, height - 0.10, 0.0);
        wire_model(out, eave, pole_top, 0.42);
    }
}

/// Builds one outward-facing UV-mapped fascia signboard mesh per [`SignLanguage`] present in
/// `pieces`, in deterministic language order.
pub fn shopfront_signs_meshes(pieces: &[Piece], origin: DVec2) -> Vec<(SignLanguage, Mesh)> {
    let o = Vec3::new(origin.x as f32, 0.0, origin.y as f32);
    let mut batches = BTreeMap::<SignLanguage, Faces>::new();
    for piece in pieces {
        let Piece::Shopfront {
            at,
            facing,
            width,
            height,
            shop_id,
            lang: Some(lang),
            era,
            ..
        } = piece
        else {
            continue;
        };
        let batch = batches.entry(*lang).or_default();
        let rot = turn(*facing);
        let base_pt = *at - o;
        let pt = |x: f32, y: f32, z: f32| base_pt + rot * Vec3::new(x, y, z);
        let (x_front, hw, y_top, y_bot) = if era.is_open() {
            let y_mid = *height - 0.34;
            (
                0.145,
                (*width - 0.44).max(0.8) * 0.5,
                y_mid + 0.20,
                y_mid - 0.20,
            )
        } else {
            let y_mid = *height - 0.36;
            (
                0.185,
                (*width - 0.24).max(0.8) * 0.5,
                y_mid + 0.28,
                y_mid - 0.28,
            )
        };
        let corners = [
            pt(x_front, y_top, hw),
            pt(x_front, y_top, -hw),
            pt(x_front, y_bot, -hw),
            pt(x_front, y_bot, hw),
        ];
        batch.quad(corners, rot * Vec3::X, shop_uv(*shop_id));
    }
    batches
        .into_iter()
        .map(|(lang, faces)| (lang, faces.mesh()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::street_detail::model;
    use bevy_mesh::VertexAttributeValues;
    use timefly_core::settlement::city::shopfronts::SHOPS;

    struct Flat;
    impl Ground for Flat {
        fn ground(&self, _p: DVec2) -> f32 {
            0.0
        }
    }

    struct AllCanal;
    impl Ground for AllCanal {
        fn ground(&self, _p: DVec2) -> f32 {
            0.0
        }
        fn canal_within(&self, _p: DVec2, _reach_m: f64) -> bool {
            true
        }
    }

    /// An escalator climbs across the walls' way at `x` 6 to 7.4 m.
    struct Escalator;
    impl Ground for Escalator {
        fn ground(&self, _p: DVec2) -> f32 {
            0.0
        }
        fn escalator_at(&self, p: DVec2) -> bool {
            (6.0..7.4).contains(&p.x)
        }
    }

    #[test]
    fn every_shop_builds_non_empty_geometry_and_emblems() {
        let emblems = [
            PharmacyEmblem::GreenCross,
            PharmacyEmblem::RedApothekeA,
            PharmacyEmblem::RxBadge,
            PharmacyEmblem::EastAsiaKanji,
            PharmacyEmblem::MortarPestle,
        ];
        for (id, _) in SHOPS.iter().enumerate() {
            let emblem = emblems[id % emblems.len()];
            let p = Piece::Shopfront {
                at: Vec3::ZERO,
                facing: 0.0,
                width: 5.0,
                height: 3.4,
                shop_id: id as u16,
                lang: Some(SignLanguage::English),
                era: ShopEra::Modern,
                emblem,
                wire_to: Some(Vec3::new(8.0, 8.0, 0.0)),
                patio: false,
            };
            let built = model(&[p], DVec2::ZERO);
            assert!(!built.is_empty(), "shop {id} built empty geometry");
        }
    }

    #[test]
    fn sole_mates_only_spawns_as_an_adjacent_pair() {
        let basis = crate::test_support::flat_source_at(40.75, -73.99, 10.)
            .grid
            .spec
            .frame()
            .basis();
        let mut saw_pair = false;
        for row in 0..400 {
            let y = row as f64 * 17.0;
            let wall = ShopWall {
                a: DVec2::new(0.0, y),
                b: DVec2::new(16.0, y),
                out: DVec2::Y,
                base_y: 0.0,
                height: 10.0,
                commercial_chance: 1.0,
                sidewalk_m: 3.0,
            };
            let mut pieces = Vec::new();
            place_shopfronts(&mut pieces, &Flat, &basis, &[wall], &[], YearCe(2026.0));
            let ids: Vec<u16> = pieces
                .iter()
                .filter_map(|p| match p {
                    Piece::Shopfront { shop_id, .. } => Some(*shop_id),
                    _ => None,
                })
                .collect();
            for (i, &id) in ids.iter().enumerate() {
                if id == SOLE_MATES_FISH {
                    assert_eq!(ids.get(i + 1).copied(), Some(SOLE_MATES_COBBLER));
                    saw_pair = true;
                } else if id == SOLE_MATES_COBBLER {
                    assert_eq!(
                        i.checked_sub(1).and_then(|j| ids.get(j)).copied(),
                        Some(SOLE_MATES_FISH)
                    );
                }
            }
            // Single-bay wall never spawns either half alone
            let tiny = ShopWall {
                b: DVec2::new(5.0, y),
                ..wall
            };
            let mut single = Vec::new();
            place_shopfronts(&mut single, &Flat, &basis, &[tiny], &[], YearCe(2026.0));
            assert!(single.iter().all(|p| match p {
                Piece::Shopfront { shop_id, .. } => sole_mates_partner(*shop_id).is_none(),
                _ => true,
            }));
        }
        assert!(saw_pair, "expected at least one Sole Mates pair");
    }

    #[test]
    fn canal_walls_skip_shopfronts_and_signs_mesh_faces_outward() {
        let basis = crate::test_support::flat_source_at(40.75, -73.99, 10.)
            .grid
            .spec
            .frame()
            .basis();
        let wall = ShopWall {
            a: DVec2::ZERO,
            b: DVec2::new(12.0, 0.0),
            out: DVec2::Y,
            base_y: 0.0,
            height: 10.0,
            commercial_chance: 1.0,
            sidewalk_m: 3.0,
        };
        let mut wet = Vec::new();
        place_shopfronts(&mut wet, &AllCanal, &basis, &[wall], &[], YearCe(2026.0));
        assert!(wet.is_empty());

        let piece = Piece::Shopfront {
            at: Vec3::ZERO,
            facing: 0.0,
            width: 5.0,
            height: 3.4,
            shop_id: 0,
            lang: Some(SignLanguage::English),
            era: ShopEra::Modern,
            emblem: PharmacyEmblem::GreenCross,
            wire_to: None,
            patio: false,
        };
        let meshes = shopfront_signs_meshes(&[piece], DVec2::ZERO);
        assert_eq!(meshes.len(), 1);
        assert_eq!(meshes[0].0, SignLanguage::English);
        let mesh = &meshes[0].1;
        let Some(VertexAttributeValues::Float32x3(normals)) =
            mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("missing normals");
        };
        assert!(normals.iter().all(|n| n[0] > 0.99));
        let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("missing uvs");
        };
        assert!(
            uvs.iter()
                .all(|uv| (0.0..=1.0).contains(&uv[0]) && (0.0..=1.0).contains(&uv[1]))
        );
        assert_eq!(mesh.indices().unwrap().len(), 6);
    }

    #[test]
    fn pre_contact_skips_shopfronts_and_meshes_group_by_language() {
        let wall = ShopWall {
            a: DVec2::ZERO,
            b: DVec2::new(12.0, 0.0),
            out: DVec2::Y,
            base_y: 0.0,
            height: 10.0,
            commercial_chance: 1.0,
            sidewalk_m: 3.0,
        };
        let tenochtitlan = crate::test_support::flat_source_at(19.43, -99.13, 10.)
            .grid
            .spec
            .frame()
            .basis();
        let mut pre = Vec::new();
        place_shopfronts(&mut pre, &Flat, &tenochtitlan, &[wall], &[], YearCe(1450.0));
        assert!(pre.is_empty());

        let tokyo = crate::test_support::flat_source_at(35.68, 139.77, 10.)
            .grid
            .spec
            .frame()
            .basis();
        let mut jp = Vec::new();
        place_shopfronts(&mut jp, &Flat, &tokyo, &[wall], &[], YearCe(2026.0));
        assert!(!jp.is_empty());
        assert!(jp.iter().all(|p| match p {
            Piece::Shopfront { lang, .. } => *lang == Some(SignLanguage::Japanese),
            _ => false,
        }));
        let jp_meshes = shopfront_signs_meshes(&jp, DVec2::ZERO);
        assert_eq!(jp_meshes.len(), 1);
        assert_eq!(jp_meshes[0].0, SignLanguage::Japanese);

        let mixed = [
            Piece::Shopfront {
                at: Vec3::ZERO,
                facing: 0.0,
                width: 5.0,
                height: 3.4,
                shop_id: 0,
                lang: Some(SignLanguage::Arabic),
                era: ShopEra::Modern,
                emblem: PharmacyEmblem::GreenCross,
                wire_to: None,
                patio: false,
            },
            Piece::Shopfront {
                at: Vec3::new(6.0, 0.0, 0.0),
                facing: 0.0,
                width: 5.0,
                height: 3.4,
                shop_id: 1,
                lang: Some(SignLanguage::French),
                era: ShopEra::Modern,
                emblem: PharmacyEmblem::GreenCross,
                wire_to: None,
                patio: false,
            },
        ];
        let grouped = shopfront_signs_meshes(&mixed, DVec2::ZERO);
        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped[0].0, SignLanguage::French);
        assert_eq!(grouped[1].0, SignLanguage::Arabic);
    }

    #[test]
    fn non_english_walls_skip_sole_mates_and_buzz_kill_fly_prop() {
        let paris = crate::test_support::flat_source_at(48.85, 2.35, 10.)
            .grid
            .spec
            .frame()
            .basis();
        for row in 0..400 {
            let y = row as f64 * 17.0;
            let wall = ShopWall {
                a: DVec2::new(0.0, y),
                b: DVec2::new(16.0, y),
                out: DVec2::Y,
                base_y: 0.0,
                height: 10.0,
                commercial_chance: 1.0,
                sidewalk_m: 3.0,
            };
            let mut pieces = Vec::new();
            place_shopfronts(&mut pieces, &Flat, &paris, &[wall], &[], YearCe(2026.0));
            for p in pieces {
                if let Piece::Shopfront { shop_id, lang, .. } = p {
                    assert_eq!(lang, Some(SignLanguage::French));
                    assert!(
                        sole_mates_partner(shop_id).is_none(),
                        "unexpected Sole Mates shop {shop_id} on French wall"
                    );
                }
            }
        }

        let buzz_kill = SHOPS.iter().position(|s| s.name == "Buzz Kill").unwrap() as u16;
        let vertex_count = |lang: SignLanguage| -> usize {
            let p = Piece::Shopfront {
                at: Vec3::ZERO,
                facing: 0.0,
                width: 5.0,
                height: 3.4,
                shop_id: buzz_kill,
                lang: Some(lang),
                era: ShopEra::Modern,
                emblem: PharmacyEmblem::GreenCross,
                wire_to: None,
                patio: false,
            };
            model(&[p], DVec2::ZERO)
                .values()
                .map(|b| b.positions().len())
                .sum()
        };
        assert!(
            vertex_count(SignLanguage::English) > vertex_count(SignLanguage::French),
            "expected English Buzz Kill to include the 3D fly prop"
        );
    }

    #[test]
    fn sole_mates_pair_spawns_in_pun_languages_and_skips_others() {
        let check_city = |city: &str, lat: f64, lon: f64, expected_lang: SignLanguage| {
            let basis = crate::test_support::flat_source_at(lat, lon, 10.)
                .grid
                .spec
                .frame()
                .basis();
            let mut saw_pair = false;
            for row in 0..400 {
                let y = row as f64 * 17.0;
                let wall = ShopWall {
                    a: DVec2::new(0.0, y),
                    b: DVec2::new(16.0, y),
                    out: DVec2::Y,
                    base_y: 0.0,
                    height: 10.0,
                    commercial_chance: 1.0,
                    sidewalk_m: 3.0,
                };
                let mut pieces = Vec::new();
                place_shopfronts(&mut pieces, &Flat, &basis, &[wall], &[], YearCe(2026.0));
                let ids: Vec<u16> = pieces
                    .iter()
                    .filter_map(|p| match p {
                        Piece::Shopfront { shop_id, lang, .. } => {
                            assert_eq!(*lang, Some(expected_lang), "{city}");
                            Some(*shop_id)
                        }
                        _ => None,
                    })
                    .collect();
                for (i, &id) in ids.iter().enumerate() {
                    if id == SOLE_MATES_FISH {
                        assert_eq!(ids.get(i + 1).copied(), Some(SOLE_MATES_COBBLER), "{city}");
                        saw_pair = true;
                    } else if id == SOLE_MATES_COBBLER {
                        assert_eq!(
                            i.checked_sub(1).and_then(|j| ids.get(j)).copied(),
                            Some(SOLE_MATES_FISH),
                            "{city}"
                        );
                    }
                }
            }
            assert_eq!(
                saw_pair,
                expected_lang.has_sole_mates_pun(),
                "unexpected Sole Mates pair presence for {city} ({expected_lang:?})"
            );
        };

        check_city("Berlin", 52.52, 13.40, SignLanguage::German);
        check_city("Amsterdam", 52.37, 4.90, SignLanguage::Dutch);
        check_city("Rome", 41.90, 12.50, SignLanguage::Italian);
        check_city("Lisbon", 38.72, -9.14, SignLanguage::Portuguese);
        check_city("Madrid", 40.42, -3.70, SignLanguage::Spanish);
        check_city("Tokyo", 35.68, 139.76, SignLanguage::Japanese);
    }

    #[test]
    fn placed_shopfronts_respect_regional_archetype_restrictions() {
        let tokyo = crate::test_support::flat_source_at(35.68, 139.77, 10.)
            .grid
            .spec
            .frame()
            .basis();
        let nyc = crate::test_support::flat_source_at(40.75, -73.99, 10.)
            .grid
            .spec
            .frame()
            .basis();
        let find_id = |name: &str| SHOPS.iter().position(|s| s.name == name).unwrap() as u16;
        let deli = find_id("Cat-on-the-Counter Deli");
        let oxxo = find_id("Oxxo-moron");
        let kirana = find_id("Kirana & Co. (Est. Tomorrow)");
        let family = find_id("Family Martians");

        for row in 0..300 {
            let y = row as f64 * 17.0;
            let wall = ShopWall {
                a: DVec2::new(0.0, y),
                b: DVec2::new(26.0, y),
                out: DVec2::Y,
                base_y: 0.0,
                height: 10.0,
                commercial_chance: 1.0,
                sidewalk_m: 3.0,
            };
            let mut jp = Vec::new();
            place_shopfronts(&mut jp, &Flat, &tokyo, &[wall], &[], YearCe(2026.0));
            for p in jp {
                if let Piece::Shopfront { shop_id, .. } = p {
                    assert!(
                        ![deli, oxxo, kirana].contains(&shop_id),
                        "unexpected non-East-Asian shop {:?} in Tokyo",
                        shop(shop_id).name
                    );
                }
            }
            let mut na = Vec::new();
            place_shopfronts(&mut na, &Flat, &nyc, &[wall], &[], YearCe(2026.0));
            for p in na {
                if let Piece::Shopfront { shop_id, .. } = p {
                    assert!(
                        ![kirana, oxxo, family].contains(&shop_id),
                        "unexpected non-North-American shop {:?} in New York",
                        shop(shop_id).name
                    );
                }
            }
        }
    }

    #[test]
    fn ancient_cities_place_open_fronted_stalls_and_classical_signs() {
        use timefly_core::settlement::city::shopfronts::{ANCIENT_SHOP_END, ANCIENT_SHOP_START};
        let walls: Vec<ShopWall> = (0..12)
            .map(|row| {
                let y = row as f64 * 17.0;
                ShopWall {
                    a: DVec2::new(0.0, y),
                    b: DVec2::new(14.0, y),
                    out: DVec2::Y,
                    base_y: 0.0,
                    height: 6.0,
                    commercial_chance: 1.0,
                    sidewalk_m: 3.0,
                }
            })
            .collect();
        let place_at = |lat: f64, lon: f64, year: f64| {
            let basis = crate::test_support::flat_source_at(lat, lon, 10.)
                .grid
                .spec
                .frame()
                .basis();
            let mut pieces = Vec::new();
            place_shopfronts(&mut pieces, &Flat, &basis, &walls, &[], YearCe(year));
            pieces
        };

        let uruk = place_at(31.32, 45.64, -2500.0);
        assert!(!uruk.is_empty());
        assert!(uruk.iter().all(|p| match p {
            Piece::Shopfront { lang, era, .. } => era.is_open() && lang.is_none(),
            _ => false,
        }));
        assert!(shopfront_signs_meshes(&uruk, DVec2::ZERO).is_empty());
        assert!(!model(&uruk, DVec2::ZERO).is_empty());

        for (label, lat, lon, year, want) in [
            ("Rome 100", 41.90, 12.50, 100.0, SignLanguage::Latin),
            (
                "Chang'an 700",
                34.27,
                108.94,
                700.0,
                SignLanguage::ChineseTraditional,
            ),
            ("Baghdad 800", 33.31, 44.36, 800.0, SignLanguage::Arabic),
            (
                "Varanasi 1026",
                25.32,
                83.00,
                1026.0,
                SignLanguage::Sanskrit,
            ),
        ] {
            let pieces = place_at(lat, lon, year);
            assert!(!pieces.is_empty(), "{label} placed no stalls");
            assert!(
                pieces.iter().all(|p| match p {
                    Piece::Shopfront { lang, era, .. } => era.is_open() && *lang == Some(want),
                    _ => false,
                }),
                "{label} unexpected lang/ancient"
            );
            let meshes = shopfront_signs_meshes(&pieces, DVec2::ZERO);
            assert_eq!(meshes.len(), 1, "{label}");
            assert_eq!(meshes[0].0, want, "{label}");
        }

        let teotihuacan = place_at(19.69, -98.84, 300.0);
        assert!(teotihuacan.is_empty());

        for id in ANCIENT_SHOP_START..ANCIENT_SHOP_END {
            for lang in [None, Some(SignLanguage::Latin)] {
                let p = Piece::Shopfront {
                    at: Vec3::ZERO,
                    facing: 0.0,
                    width: 5.0,
                    height: 3.0,
                    shop_id: id as u16,
                    lang,
                    era: ShopEra::Ancient,
                    emblem: PharmacyEmblem::MortarPestle,
                    wire_to: None,
                    patio: false,
                };
                assert!(
                    !model(&[p], DVec2::ZERO).is_empty(),
                    "ancient shop {id} ({lang:?}) built empty geometry"
                );
            }
        }
    }

    #[test]
    fn bank_atm_bezel_only_appears_in_modern_era() {
        let bank_id = SHOPS
            .iter()
            .position(|s| s.prop == ShopProp::BankVault)
            .unwrap() as u16;
        let verts = |era: ShopEra| -> usize {
            let p = Piece::Shopfront {
                at: Vec3::ZERO,
                facing: 0.0,
                width: 5.0,
                height: 3.4,
                shop_id: bank_id,
                lang: Some(SignLanguage::English),
                era,
                emblem: PharmacyEmblem::GreenCross,
                wire_to: None,
                patio: false,
            };
            model(&[p], DVec2::ZERO)
                .values()
                .map(|b| b.positions().len())
                .sum()
        };
        assert!(
            verts(ShopEra::Modern) > verts(ShopEra::Historic),
            "expected Modern bank to include the 1970+ ATM bezel"
        );
    }

    #[test]
    fn expanded_restaurants_build_geometry_and_respect_regions() {
        use timefly_core::settlement::city::shopfronts::{ANCIENT_SHOP_END, ShopRegions};
        for id in ANCIENT_SHOP_END..SHOPS.len() {
            let p = Piece::Shopfront {
                at: Vec3::ZERO,
                facing: 0.0,
                width: 5.0,
                height: 3.4,
                shop_id: id as u16,
                lang: Some(SignLanguage::English),
                era: ShopEra::Modern,
                emblem: PharmacyEmblem::GreenCross,
                wire_to: None,
                patio: false,
            };
            assert!(
                !model(&[p], DVec2::ZERO).is_empty(),
                "restaurant {id} ({:?}) built empty geometry",
                shop(id as u16).name
            );
        }
        let find = |name: &str| SHOPS.iter().find(|s| s.name == name).unwrap();
        assert_eq!(
            find("All-Night Chrome Diner").regions,
            ShopRegions::NORTH_AMERICA
        );
        assert_eq!(find("Edo Sushi Counter").regions, ShopRegions::EAST_ASIA);
        let jollof = find("Jollof & Suya Kitchen").regions;
        assert!(jollof.contains(ShopRegions::SUB_SAHARAN_AFRICA));
        assert!(jollof.contains(ShopRegions::FRANGISTAN));
        assert!(jollof.contains(ShopRegions::NORTH_AMERICA));
        assert!(!jollof.contains(ShopRegions::EAST_ASIA));
    }

    #[test]
    fn restaurant_patios_only_spawn_on_wide_sidewalks_for_eligible_restaurants() {
        let paris = crate::test_support::flat_source_at(48.85, 2.35, 10.)
            .grid
            .spec
            .frame()
            .basis();
        let walls = |sidewalk_m: f32| -> Vec<ShopWall> {
            (0..250)
                .map(|row| ShopWall {
                    a: DVec2::new(0.0, row as f64 * 17.0),
                    b: DVec2::new(22.0, row as f64 * 17.0),
                    out: DVec2::Y,
                    base_y: 0.0,
                    height: 10.0,
                    commercial_chance: 1.0,
                    sidewalk_m,
                })
                .collect()
        };
        let mut wide = Vec::new();
        place_shopfronts(&mut wide, &Flat, &paris, &walls(3.4), &[], YearCe(2026.0));
        let mut saw_patio = false;
        let mut saw_no_patio = false;
        for p in &wide {
            if let Piece::Shopfront { shop_id, patio, .. } = *p {
                if patio {
                    assert!(
                        allows_patio(shop_id),
                        "non-eligible shop {:?} got a patio",
                        shop(shop_id).name
                    );
                    saw_patio = true;
                } else if allows_patio(shop_id) {
                    saw_no_patio = true;
                }
            }
        }
        assert!(saw_patio, "expected some eligible shops to get patios");
        assert!(
            saw_no_patio,
            "expected not every eligible shop to get a patio"
        );

        // The shop behind an escalator keeps its front and has no tables; the others keep theirs.
        let mut beside = Vec::new();
        place_shopfronts(
            &mut beside,
            &Escalator,
            &paris,
            &walls(3.4),
            &[],
            YearCe(2026.0),
        );
        assert_eq!(beside.len(), wide.len());
        let mut cleared = 0;
        for (p, q) in wide.iter().zip(&beside) {
            let (
                Piece::Shopfront {
                    at, width, patio, ..
                },
                Piece::Shopfront { patio: kept, .. },
            ) = (p, q)
            else {
                continue;
            };
            let over = at.x - width / 2.0 < 7.4 && at.x + width / 2.0 > 6.0;
            assert_eq!(*kept, *patio && !over, "{at}");
            cleared += usize::from(*patio && over);
        }
        assert!(cleared > 0, "expected a patio in an escalator's way");

        for (label, sw, year) in [
            ("narrow sidewalk", 2.2, 2026.0),
            ("pre-sidewalk 1750", 3.4, 1750.0),
            ("ancient 100", 3.4, 100.0),
        ] {
            let mut out = Vec::new();
            place_shopfronts(&mut out, &Flat, &paris, &walls(sw), &[], YearCe(year));
            assert!(
                out.iter().all(|p| match p {
                    Piece::Shopfront { patio, .. } => !patio,
                    _ => true,
                }),
                "unexpected patio for {label}"
            );
        }

        let verts = |shop_id: u16, patio: bool| -> usize {
            let p = Piece::Shopfront {
                at: Vec3::ZERO,
                facing: 0.0,
                width: 5.0,
                height: 3.4,
                shop_id,
                lang: Some(SignLanguage::English),
                era: ShopEra::Modern,
                emblem: PharmacyEmblem::GreenCross,
                wire_to: None,
                patio,
            };
            model(&[p], DVec2::ZERO)
                .values()
                .map(|b| b.positions().len())
                .sum()
        };
        for name in ["Corner Bistro & Brasserie", "Slice of Heaven"] {
            let id = SHOPS.iter().position(|s| s.name == name).unwrap() as u16;
            assert!(
                verts(id, true) > verts(id, false),
                "expected patio geometry for {name}"
            );
            let mut patio_only = HashMap::new();
            super::super::shop_props::patio_model(
                &mut patio_only,
                Vec3::ZERO,
                0.0,
                5.0,
                shop(id).awning,
                id,
            );
            assert!(!patio_only.is_empty());
            for b in patio_only.values() {
                for pos in b.positions() {
                    assert!(pos[0] <= 2.05, "{name} patio vertex x={} too far", pos[0]);
                    assert!(pos[1] <= 2.30, "{name} patio vertex y={} too high", pos[1]);
                    if pos[2] > 5.0 * 0.5 - 1.10 {
                        assert!(pos[0] <= 0.25, "{name} patio blocks doorway at {:?}", pos);
                    }
                }
            }
        }
    }
}
