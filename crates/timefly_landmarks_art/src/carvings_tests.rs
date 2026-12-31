use super::*;
use crate::models::Collider;
use crate::models::ShippedJson;
use serde_json::{Map, Value};
use timefly_core::deep_time::CalendarYear;

/// [`super::cliff_niches`] from JSON params, `None` where they don't parse.
fn cliff_niches(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::cliff_niches(&t, lod)
}

/// [`super::summit_heads`] from JSON params, `None` where they don't parse.
fn summit_heads(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::summit_heads(&t, lod)
}

/// The shipped stage of `id` from `year`.
fn stage(id: &str, year: i32) -> Map<String, Value> {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == id)
        .unwrap_or_else(|| panic!("{id}"))
        .stages
        .iter()
        .find(|s| s.from == CalendarYear(year))
        .unwrap_or_else(|| panic!("{id} {year}"))
        .json()
}

fn inside(c: &Collider, p: Vec3) -> bool {
    ((p - c.centre).abs() - c.half).max_element() <= 0.0
}

fn hits(m: &Model, p: Vec3) -> bool {
    m.colliders.iter().any(|c| inside(c, p))
}

fn within_footprint(id: &str, m: &Model) {
    let entry = timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == id)
        .unwrap();
    let [l, w] = entry.footprint.rect;
    for q in m.triangles().flatten() {
        assert!(f64::from(q.x.abs()) <= l / 2.0 + 0.5, "{id}: {q}");
        assert!(f64::from(q.z.abs()) <= w / 2.0 + 0.5, "{id}: {q}");
    }
}

#[test]
fn the_buddhas_stand_in_their_niches_until_2001_and_the_niches_stay_open() {
    let p = stage("bamiyan-buddhas", 618);
    let cliff = crate::models::from_json(&p)
        .and_then(|(t, _)| Cliff::from_params(&t))
        .unwrap();
    assert_eq!(cliff.niches.len(), 2);
    let f = cliff.facing;
    let m = cliff_niches(&p, Lod::Full).unwrap();
    within_footprint("bamiyan-buddhas", &m);
    for n in &cliff.niches {
        // The figure fills its niche up to its head; above it the rock closes over the arch.
        let body = Vec3::new(n.x, 0.5 * n.figure_h, (-n.depth + 0.5) * f);
        assert!(hits(&m, body), "figure at {}", n.x);
        assert!(hits(&m, Vec3::new(n.x, n.height + 2.0, -f)));
        // In front of the figure, the niche is open air.
        assert!(!hits(&m, Vec3::new(n.x, 0.5 * n.figure_h, 1.0 * f)));
    }
    // Beside the niches, the cliff is solid.
    assert!(hits(&m, Vec3::new(0.0, 30.0, -10.0 * f)));
    assert!(m.colliders.len() < 200);
    // In 2001 the figures go: the niche is open to its back wall over the rubble.
    let gone = stage("bamiyan-buddhas", 2001);
    let m = cliff_niches(&gone, Lod::Full).unwrap();
    for n in &cliff.niches {
        assert!(!hits(
            &m,
            Vec3::new(n.x, 0.5 * n.figure_h, (-n.depth + 1.0) * f)
        ));
        assert!(
            hits(&m, Vec3::new(n.x, 1.0, (-n.depth + 1.0) * f)),
            "rubble"
        );
    }
}

#[test]
fn before_the_western_buddha_its_niche_is_solid_cliff() {
    let p = stage("bamiyan-buddhas", 570);
    let cliff = crate::models::from_json(&p)
        .and_then(|(t, _)| Cliff::from_params(&t))
        .unwrap();
    let m = cliff_niches(&p, Lod::Mid).unwrap();
    let west = &cliff.niches[0];
    assert_eq!(west.figure, Figure::Uncut);
    assert!(hits(&m, Vec3::new(west.x, 20.0, -3.0 * cliff.facing)));
    // Faced figures stand out further at the head than faceless ones.
    let reach = |year: i32| {
        let m = cliff_niches(&stage("bamiyan-buddhas", year), Lod::Full).unwrap();
        let east = &cliff.niches[1];
        m.triangles()
            .flatten()
            .filter(|q| {
                (q.x - east.x).abs() < 1.0
                    && q.y > 0.89 * east.figure_h
                    && q.y < 0.95 * east.figure_h
            })
            .map(|q| q.z * cliff.facing)
            .fold(f32::MIN, f32::max)
    };
    assert!(reach(618) > reach(1000) + 1.0);
}

#[test]
fn rushmore_s_heads_grow_from_rough_masses_to_shaded_faces() {
    let finished = stage("mount-rushmore", 1941);
    let crag = crate::models::from_json(&finished)
        .and_then(|(t, _)| Crag::from_params(&t))
        .unwrap();
    assert_eq!(crag.heads.len(), 4);
    let ms = &crag.massif;
    let f = crag.facing;
    let m = summit_heads(&finished, Lod::Full).unwrap();
    within_footprint("mount-rushmore", &m);
    // How far the carving stands out of the face along a head's middle, above its chin.
    let nose = |m: &Model, h: &Head| {
        m.triangles()
            .flatten()
            .filter(|q| (q.x - h.x).abs() < 1.5 && q.y > h.chin + 0.3 * h.size)
            .map(|q| q.z * f - ms.face_z(q.x, q.y))
            .fold(f32::MIN, f32::max)
    };
    for h in &crag.heads {
        // Each head stands well out of the face, and its face stops the fly.
        assert!(
            nose(&m, h) > 0.4 * h.size,
            "head at {}: {}",
            h.x,
            nose(&m, h)
        );
        let p = Vec3::new(h.x, h.chin + 0.5 * h.size, ms.face_z(h.x, h.chin) + 1.0);
        assert!(hits(&m, Vec3::new(p.x, p.y, p.z * f)), "head at {}", h.x);
    }
    // The finished heads are pale, shaded in their hollows, so they read in any light.
    let colours: Vec<[u8; 3]> = m.meshes().into_iter().map(|(c, _)| c).collect();
    for c in [HEAD_LIGHT, HEAD_SHADOW, CUT_GRANITE] {
        assert!(colours.contains(&c), "{c:?}");
    }
    // In 1927 only Washington is begun, as a rough mass standing less far out; Lincoln is
    // plain rock.
    let early = stage("mount-rushmore", 1927);
    let m27 = summit_heads(&early, Lod::Full).unwrap();
    let w = &crag.heads[0];
    assert!(
        nose(&m, w) > nose(&m27, w) + 1.0,
        "{} {}",
        nose(&m, w),
        nose(&m27, w)
    );
    let lincoln = &crag.heads[3];
    assert!(nose(&m27, lincoln) < nose(&m, lincoln) - 6.0);
    let colours: Vec<[u8; 3]> = m27.meshes().into_iter().map(|(c, _)| c).collect();
    assert!(!colours.contains(&HEAD_LIGHT));
}

#[test]
fn bad_parameters_build_nothing() {
    let p = stage("bamiyan-buddhas", 618);
    for (key, value) in [
        ("face", serde_json::json!("up")),
        ("figures", serde_json::json!(["faced"])),
        ("figures", serde_json::json!(["faced", "melted"])),
        ("robes", serde_json::json!(["carmine", "plaid"])),
        (
            "niches_m",
            serde_json::json!([[0.0, 24.0, 58.0, 7.0], [5.0, 17.0, 40.0, 6.0]]),
        ),
        (
            "niches_m",
            serde_json::json!([[-411.3, 24.0, 120.0, 7.0], [411.3, 17.0, 40.0, 6.0]]),
        ),
        ("figures_m", serde_json::json!([70.0, 38.0])),
        ("cliff_m", serde_json::json!([1300.0, 120.0])),
    ] {
        let mut q = p.clone();
        q.insert(key.into(), value);
        assert!(cliff_niches(&q, Lod::Full).is_none(), "{key}");
    }
    let p = stage("mount-rushmore", 1941);
    for (key, value) in [
        ("carved", serde_json::json!([1.0, 1.0, 1.0])),
        ("carved", serde_json::json!([1.0, 1.0, 1.0, 2.0])),
        ("likeness", serde_json::json!(["washington"])),
        ("talus_m", serde_json::json!(-1.0)),
        ("heads_m", serde_json::json!([[0.0, 100.0, 18.0, 0.0, 0.0]])),
        (
            "knobs_m",
            serde_json::json!([[0.0, -70.0, 400.0, 120.0, 118.0]]),
        ),
        ("knobs_m", serde_json::json!([])),
    ] {
        let mut q = p.clone();
        q.insert(key.into(), value);
        assert!(summit_heads(&q, Lod::Full).is_none(), "{key}");
    }
}

#[test]
fn rushmore_s_mountain_is_knobs_of_granite_cut_into_an_escarpment() {
    let p = stage("mount-rushmore", 1941);
    let crag = crate::models::from_json(&p)
        .and_then(|(t, _)| Crag::from_params(&t))
        .unwrap();
    let ms = &crag.massif;
    let f = crag.facing;
    let m = summit_heads(&p, Lod::Mid).unwrap();
    within_footprint("mount-rushmore", &m);
    // Weathered granite in its tones, fresh-cut granite on the face, the talus, and scrub and
    // pines on the ledges.
    let colours: Vec<[u8; 3]> = m.meshes().into_iter().map(|(c, _)| c).collect();
    for c in [
        GRANITE_DARK,
        GRANITE,
        GRANITE_LIGHT,
        CUT_GRANITE,
        TALUS,
        SCRUB,
        PINES,
    ] {
        assert!(colours.contains(&c), "{c:?}");
    }
    // The foot meets the drawn ground under the base all round; the summit stands over the
    // heads.
    let (lo, hi) = m
        .triangles()
        .flatten()
        .fold((f32::MAX, f32::MIN), |(a, b), q| (a.min(q.y), b.max(q.y)));
    assert!((lo + ms.skirt).abs() < 0.5, "{lo}");
    let crowns = crag
        .heads
        .iter()
        .map(|h| h.chin + h.size)
        .fold(0.0, f32::max);
    assert!(hi > crowns, "{hi} {crowns}");
    // The skyline is knobbly: along the ridge the height rises and falls several times.
    let ridge: Vec<f32> = (0..=52)
        .map(|i| {
            let x = -ms.half + 2.0 * ms.half * i as f32 / 52.0;
            (0..=30)
                .map(|k| ms.height(x, -ms.back + (ms.back + ms.front) * k as f32 / 30.0))
                .fold(f32::MIN, f32::max)
        })
        .collect();
    let peaks = ridge
        .windows(3)
        .filter(|w| w[1] > w[0] && w[1] > w[2])
        .count();
    assert!(peaks >= 3, "{peaks} peaks: {ridge:?}");
    // The escarpment leans back: halfway up it stands behind its foot, and the rock behind
    // it stops the fly while the air in front of it doesn't.
    let x = crag.heads[1].x + 30.0;
    assert!(ms.face_z(x, 50.0) < ms.foot_z(x) - 5.0);
    assert!(hits(&m, Vec3::new(x, 50.0, (ms.face_z(x, 50.0) - 6.0) * f)));
    assert!(!hits(
        &m,
        Vec3::new(x, 50.0, (ms.face_z(x, 50.0) + 12.0) * f)
    ));
    assert!(m.colliders.len() < 450, "{} colliders", m.colliders.len());
    // The face runs flat across the carving and stops short of the ends, where the knobs keep
    // their own shapes.
    assert!(ms.face_top(0.0) > crowns);
    assert!(ms.face_top(ms.face_half + 60.0) < 1.0);
    assert!(ms.height(ms.half * 0.98, 0.0) < 0.0);
}

#[test]
fn no_painted_field_reaches_under_rushmore_s_foot() {
    // A wild precinct round the hill keeps fields and houses off its foot (Tony, 2026-12-09:
    // cropland showed partly under the mountain) and its pine forest on (an open precinct
    // painted a bare khaki square round it). The works grade clears the land use a texel past
    // the precinct, so even the bilinear paint lays no parcel inside it.
    use timefly_core::landmarks::PrecinctGround;
    let e = timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "mount-rushmore")
        .expect("the Mount Rushmore entry");
    let p = e.precinct.as_ref().expect("a precinct round the mountain");
    assert_eq!(p.ground, PrecinctGround::Wild);
    assert_eq!(p.anchor, e.anchor);
    assert_eq!(p.yaw_deg, e.yaw_deg);
    for k in 0..2 {
        assert!(
            p.rect[k] >= e.footprint.rect[k] + 2.0 * 150.0,
            "{:?}",
            p.rect
        );
    }
}

#[test]
fn rushmore_s_cleared_ground_lies_under_its_granite() {
    // The footprint holds the whole massif down to its skirt, but only its middle is cleared
    // (no tree, and no clearing in the paint): the rest keeps the land's pines (2026-12-09
    // renders: the whole footprint read as a bare, straight-edged pad round the foot). Every
    // stage's rock stands at least 55 m over the skirt's floor along the cleared ground's edge,
    // so the granite hides it from every side.
    let e = timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "mount-rushmore")
        .expect("the Mount Rushmore entry");
    let [l, w] = e.footprint.cleared();
    assert!(l < e.footprint.rect[0] / 2.0 && w < e.footprint.rect[1] / 2.0);
    let (hl, hw) = ((l / 2.0) as f32, (w / 2.0) as f32);
    for s in &e.stages {
        let crag = crate::models::from_json(&s.json())
            .and_then(|(t, _)| Crag::from_params(&t))
            .unwrap();
        let ms = &crag.massif;
        for i in 0..=20 {
            let t = -1.0 + i as f32 / 10.0;
            for (x, z) in [(t * hl, -hw), (t * hl, hw), (-hl, t * hw), (hl, t * hw)] {
                let h = ms.height(x, z * crag.facing);
                assert!(h >= 55.0 - ms.skirt, "{}: {h} at {x} {z}", s.from);
            }
        }
    }
}
