//! Commercial streetfront placement, storefront frame/awning/window geometry, and textured fascia
//! signboard mesh batching.

use std::collections::{BTreeMap, HashMap};

use bevy_asset::RenderAssetUsages;
use bevy_math::{DVec2, Vec3};
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};
use timefly_core::deep_time::YearCe;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::frame::FrameBasis;
use timefly_core::settlement::city::shopfronts::{
    PharmacyEmblem, SHOPFRONTS_FROM_CE, SOLE_MATES_COBBLER, SOLE_MATES_FISH, ShopProp, ShopRegions,
    SignBadge, SignLanguage, pharmacy_emblem, pick_shop, shop, shop_badge, shop_region, shop_uv,
    sign_language, sole_mates_partner,
};
use timefly_geom::Builder;

use super::generic::{hash_at, wire_model};
use super::shop_props::prop_model;
use super::{CANAL_CLEAR_M, Ground, Piece, turn, v3, yaw};

const FRAME: [u8; 3] = [44, 46, 50];
const STALL: [u8; 3] = [78, 74, 70];
const WARM_GLASS: [u8; 3] = [212, 198, 154];
const COOL_GLASS: [u8; 3] = [132, 158, 174];
const AWNING_WHITE: [u8; 3] = [238, 234, 224];
const DOOR_WOOD: [u8; 3] = [84, 58, 40];
const BRASS: [u8; 3] = [208, 172, 68];
const GINGER_CAT: [u8; 3] = [208, 126, 52];
const CRACK_WHITE: [u8; 3] = [232, 238, 242];
const DRUM_RING: [u8; 3] = [194, 198, 204];

const SALT_WALL: u32 = 0x540F_0001;
const SALT_PICK: u32 = 0x540F_0002;

/// One street-facing ground-floor building wall eligible for commercial retail bays.
#[derive(Copy, Clone, Debug)]
pub struct ShopWall {
    pub a: DVec2,
    pub b: DVec2,
    pub out: DVec2,
    pub base_y: f32,
    pub height: f32,
    pub commercial_chance: f64,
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
    lang: SignLanguage,
    region: ShopRegions,
) -> Vec<u16> {
    let mut out = Vec::with_capacity(bays);
    let mut i = 0;
    let mut prev = None;
    let allow_paired = lang.has_sole_mates_pun();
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
        if hash_at(mid, SALT_WALL) >= w.commercial_chance {
            continue;
        }
        let geo_mid = render_to_geo(basis.local_to_dir(mid.x, mid.y));
        let Some(lang) = sign_language(geo_mid, year) else {
            continue;
        };
        let region = shop_region(geo_mid);
        let usable = len - 0.6;
        let bays = (usable / 5.2).floor().clamp(1.0, 6.0) as usize;
        let bay_w = usable / bays as f64;
        let axis = (w.b - w.a) / len;
        let ids = choose_bay_shops(mid, bays, year, lang, region);
        let height = (w.height * 0.45).clamp(3.1, 3.8);
        let facing = yaw(w.out);
        for (i, shop_id) in ids.into_iter().enumerate() {
            let t = 0.3 + (i as f64 + 0.5) * bay_w;
            let at_2d = w.a + axis * t + w.out * 0.04;
            let at_y = w.base_y.max(ground.ground(at_2d));
            let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(at_2d.x, at_2d.y)));
            let emblem = pharmacy_emblem(lat, lon, year);
            let wire_to = (shop_badge(shop_id, lang) == SignBadge::TelegraphWire)
                .then(|| nearest_pole_front(at_2d, w.out, utility_poles))
                .flatten();
            pieces.push(Piece::Shopfront {
                at: v3(at_2d, at_y),
                facing,
                width: bay_w as f32,
                height,
                shop_id,
                lang,
                emblem,
                wire_to,
            });
        }
    }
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
    lang: SignLanguage,
    emblem: PharmacyEmblem,
    wire_to: Option<Vec3>,
) {
    let entry = shop(shop_id);
    let badge = shop_badge(shop_id, lang);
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
    prop_model(out, at, facing, (width, height), entry.prop, emblem, badge);
    if let Some(pole_top) = wire_to {
        let eave = pt(0.18, height - 0.10, 0.0);
        wire_model(out, eave, pole_top, 0.42);
    }
}

#[derive(Default)]
struct SignMeshBatch {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

/// Builds one outward-facing UV-mapped fascia signboard mesh per [`SignLanguage`] present in
/// `pieces`, in deterministic language order.
pub fn shopfront_signs_meshes(pieces: &[Piece], origin: DVec2) -> Vec<(SignLanguage, Mesh)> {
    let o = Vec3::new(origin.x as f32, 0.0, origin.y as f32);
    let mut batches = BTreeMap::<SignLanguage, SignMeshBatch>::new();
    for piece in pieces {
        let Piece::Shopfront {
            at,
            facing,
            width,
            height,
            shop_id,
            lang,
            ..
        } = piece
        else {
            continue;
        };
        let batch = batches.entry(*lang).or_default();
        let rot = turn(*facing);
        let base_pt = *at - o;
        let pt = |x: f32, y: f32, z: f32| (base_pt + rot * Vec3::new(x, y, z)).to_array();
        let n = (rot * Vec3::X).to_array();
        let hw = (*width - 0.24).max(0.8) * 0.5;
        let y_mid = *height - 0.36;
        let (y_top, y_bot) = (y_mid + 0.28, y_mid - 0.28);
        let (uv0, uv1) = shop_uv(*shop_id);
        let base = batch.positions.len() as u32;
        batch.positions.extend([
            pt(0.185, y_top, hw),
            pt(0.185, y_top, -hw),
            pt(0.185, y_bot, -hw),
            pt(0.185, y_bot, hw),
        ]);
        batch.normals.extend([n, n, n, n]);
        batch.uvs.extend([
            [uv0[0], uv0[1]],
            [uv1[0], uv0[1]],
            [uv1[0], uv1[1]],
            [uv0[0], uv1[1]],
        ]);
        batch
            .indices
            .extend([base, base + 3, base + 2, base, base + 2, base + 1]);
    }
    batches
        .into_iter()
        .map(|(lang, batch)| {
            let mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, batch.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, batch.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, batch.uvs)
            .with_inserted_indices(Indices::U32(batch.indices));
            (lang, mesh)
        })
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
                lang: SignLanguage::English,
                emblem,
                wire_to: Some(Vec3::new(8.0, 8.0, 0.0)),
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
            lang: SignLanguage::English,
            emblem: PharmacyEmblem::GreenCross,
            wire_to: None,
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
            Piece::Shopfront { lang, .. } => *lang == SignLanguage::Japanese,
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
                lang: SignLanguage::Arabic,
                emblem: PharmacyEmblem::GreenCross,
                wire_to: None,
            },
            Piece::Shopfront {
                at: Vec3::new(6.0, 0.0, 0.0),
                facing: 0.0,
                width: 5.0,
                height: 3.4,
                shop_id: 1,
                lang: SignLanguage::French,
                emblem: PharmacyEmblem::GreenCross,
                wire_to: None,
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
            };
            let mut pieces = Vec::new();
            place_shopfronts(&mut pieces, &Flat, &paris, &[wall], &[], YearCe(2026.0));
            for p in pieces {
                if let Piece::Shopfront { shop_id, lang, .. } = p {
                    assert_eq!(lang, SignLanguage::French);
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
                lang,
                emblem: PharmacyEmblem::GreenCross,
                wire_to: None,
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
                };
                let mut pieces = Vec::new();
                place_shopfronts(&mut pieces, &Flat, &basis, &[wall], &[], YearCe(2026.0));
                let ids: Vec<u16> = pieces
                    .iter()
                    .filter_map(|p| match p {
                        Piece::Shopfront { shop_id, lang, .. } => {
                            assert_eq!(*lang, expected_lang, "{city}");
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
}
