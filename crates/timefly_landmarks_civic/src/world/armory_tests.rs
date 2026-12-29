use super::*;
use timefly_core::landmarks::armories;
use timefly_core::landmarks::params::Params;

const LODS: [Lod; 3] = [Lod::Full, Lod::Mid, Lod::Far];

/// Every armory of the shipped table.
fn shipped() -> Vec<(String, Armory)> {
    let armory = |r: &armories::Row| match &armories::entry(r).stages[0].params {
        Params::Armory(p) => (r.id.clone(), p.clone()),
        _ => panic!("an armory"),
    };
    let rows = armories::parse(armories::shipped_text()).unwrap();
    rows.iter().map(armory).collect()
}

fn blocked(m: &Model, p: Vec3) -> bool {
    m.colliders.iter().any(|c| {
        let d = p - c.centre;
        let flat = Vec2::from_angle(c.yaw).rotate(d.xz());
        flat.x.abs() <= c.half.x && d.y.abs() <= c.half.y && flat.y.abs() <= c.half.z
    })
}

#[test]
fn every_armory_stays_on_its_own_ground_and_reaches_its_towers_tops() {
    for (id, p) in shipped() {
        let [depth, wide] = p.size_m;
        let tallest = p.towers.iter().map(|t| t.height_m).fold(0., f32::max);
        for lod in LODS {
            let m = crate::world::armory(&p, lod);
            let mut high = 0_f32;
            for v in m.triangles().flatten() {
                assert!(v.is_finite(), "{id}");
                let inside = v.x.abs() <= 0.5 * depth + 0.3 && v.z.abs() <= 0.5 * wide + 0.3;
                // The flag flies out over the street.
                assert!(inside || v.y > tallest, "{id} {lod:?} {v}");
                assert!(v.y >= -0.01, "{id} {lod:?} {v}");
                high = high.max(v.y);
            }
            assert!(
                (tallest..tallest.max(45.) + 9.).contains(&high),
                "{id} {high}"
            );
        }
    }
}

#[test]
fn an_armory_is_cheap_and_cheaper_from_afar() {
    for (id, p) in shipped() {
        let [full, mid, far] = LODS.map(|lod| crate::world::armory(&p, lod).triangles().count());
        assert!(full <= 24_000 && far <= 2_000, "{id}: {full} {mid} {far}");
        assert!(far < mid && mid < full, "{id}: {full} {mid} {far}");
    }
}

/// Neither the head house, the drill hall nor a tower can be flown through, and the air over the
/// street is free.
#[test]
fn walls_roofs_and_towers_are_solid() {
    for (id, p) in shipped() {
        let m = crate::world::armory(&p, Lod::Full);
        let plan = Plan::of(&p);
        assert!(blocked(&m, Vec3::new(plan.head[0], 3., 0.)), "{id}");
        for t in &p.towers {
            let at = plan.place(t);
            assert!(blocked(&m, point(at, t.height_m - 1.5)), "{id} {t:?}");
        }
        // Some have lost their hall, or have a head house over the whole ground.
        let hall = plan.head[0] - 0.5 * plan.head[2] - 5.;
        if p.hall > 0. && hall > 1. - 0.5 * p.size_m[0] {
            assert!(blocked(&m, Vec3::new(hall, 3., 0.)), "{id}");
        }
        let street = Vec3::new(0.5 * p.size_m[0] + 1., 3., 0.);
        assert!(!blocked(&m, street), "{id}");
    }
}

/// The left end of the front, as seen from the street, is toward `+z`.
#[test]
fn a_tower_stands_at_the_end_the_table_names() {
    let (_, p) = shipped()
        .into_iter()
        .find(|(id, _)| id == "nyc-twenty-third-regiment")
        .unwrap();
    let tall = p.towers.iter().find(|t| t.height_m > 35.).unwrap();
    assert_eq!(tall.at[0], -1.);
    let at = Plan::of(&p).place(tall);
    assert!(
        at.x > 0.4 * p.size_m[0] && at.y > 0.4 * p.size_m[1] - tall.half_m,
        "{at}"
    );
}

fn tower<'a>(id: &str, rows: &'a [(String, Armory)], i: usize) -> &'a ArmoryTower {
    &rows.iter().find(|r| r.0 == id).unwrap().1.towers[i]
}

/// The gate opens through the foot of a square tower that stands over it, and beside any other.
#[test]
fn a_gate_opens_through_the_tower_over_it() {
    let rows = shipped();
    let gated = |id: &str| {
        let p = &rows.iter().find(|r| r.0 == id).unwrap().1;
        Plan::of(p).gate_tower().copied()
    };
    for id in ["providence", "rochester", "newburgh"] {
        assert_eq!(gated(id).as_ref(), Some(tower(id, &rows, 0)), "{id}");
    }
    assert_eq!(gated("frederick"), None);
    assert_eq!(gated("somerville"), None);
}

/// A turret corbelled out of a wall leaves the street under it free.
#[test]
fn a_hanging_turret_starts_at_its_own_height() {
    let rows = shipped();
    let (_, p) = rows.iter().find(|r| r.0 == "paterson").unwrap();
    let t = tower("paterson", &rows, 0);
    assert!(t.from_m > 5.);
    let m = crate::world::armory(p, Lod::Full);
    let out = Plan::of(p).place(t) + Vec2::new(0.7, 0.7) * 0.9 * t.half_m;
    assert!(blocked(&m, point(out, t.height_m - 3.)));
    assert!(!blocked(&m, point(out, 2.)));
}

/// Providence has the same head house at both ends of its drill hall.
#[test]
fn a_twin_head_house_closes_the_far_end() {
    let rows = shipped();
    let (_, p) = rows.iter().find(|r| r.0 == "providence").unwrap();
    assert!(p.twin);
    let m = crate::world::armory(p, Lod::Full);
    let t = tower("providence", &rows, 0);
    let at = Plan::of(p).place(t);
    for end in [at, -at] {
        assert!(blocked(&m, point(end, t.height_m - 1.)), "{end}");
    }
}
