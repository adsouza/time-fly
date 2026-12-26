use super::*;
use crate::interiors::probe::{blocked, hits};

fn chapel(phase: &str, lod: Lod) -> Model {
    super::super::build("rome-sistine-chapel", Some(phase), None, lod).expect("the chapel")
}

const PHASES: [&str; 4] = ["walls", "ceiling", "judgment", "entrance"];

#[test]
fn the_fly_comes_in_by_the_entrance_and_flies_down_the_hall() {
    for phase in PHASES {
        for lod in [Lod::Full, Lod::Mid] {
            let m = chapel(phase, lod);
            let y = FLOOR_M + 2.5;
            let (out, altar) = (Vec3::new(30., y, 0.), Vec3::new(-15., y, 0.));
            assert_eq!(blocked(&m, out, altar), None, "{phase} {lod:?}");
            let up = Vec3::new(-15., FLOOR_M + CROWN_M - 0.6, 0.);
            assert_eq!(blocked(&m, altar, up), None, "{phase} {lod:?}");
            assert_eq!(
                blocked(&m, up, up.with_x(16.)),
                None,
                "under the vault, {phase} {lod:?}"
            );
        }
        let far = chapel(phase, Lod::Far);
        assert!(hits(&far.colliders, Vec3::Y * (FLOOR_M + 5.), 0.1));
    }
}

#[test]
fn the_shell_has_no_gaps() {
    for phase in PHASES {
        let m = chapel(phase, Lod::Full);
        let within = |p: Vec3| hits(&m.colliders, p, 0.1);
        for i in 0..80 {
            let x = (2. * i as f32 / 79. - 1.) * (HALF_X - 0.1);
            for k in 0..60 {
                let y = FLOOR_M + 0.3 + (LID_M + 1.) * k as f32 / 60.;
                for z in [-HALF_Z - 1.2, HALF_Z + 1.2] {
                    assert!(within(Vec3::new(x, y, z)), "{phase} side {x} {y}");
                }
            }
            for k in 0..30 {
                let z = (2. * k as f32 / 29. - 1.) * (HALF_Z - 0.1);
                assert!(within(Vec3::new(x, FLOOR_M + LID_M - 0.2, z)), "{x} {z}");
                assert!(within(Vec3::new(x, FLOOR_M - 0.2, z)), "{x} {z}");
            }
        }
    }
}

#[test]
fn the_vault_springs_over_the_windows_and_crowns_at_the_published_height() {
    assert!((vault_m(Vec2::ZERO) - 20.7).abs() < 1e-3);
    for i in 0..BAYS {
        let lunette = vault_m(Vec2::new(bay(i), HALF_Z));
        assert!((lunette - LUNETTE_M).abs() < 0.01, "{lunette}");
        let foot = vault_m(Vec2::new(bay(i) + 0.5 * BAY_M, HALF_Z));
        assert!(foot < HEADS_M, "{foot}");
    }
    for x in 0..=40 {
        for z in 0..=20 {
            let p = Vec2::new(x as f32 / 40. * HALF_X, z as f32 / 20. * HALF_Z);
            let y = vault_m(p);
            assert!((SPRING_M..=CROWN_M).contains(&y));
            assert!((y - vault_m(-p)).abs() < 1e-4, "the same all round");
        }
    }
}

#[test]
fn the_last_judgment_closes_the_altar_walls_windows() {
    let open = |phase: &str| {
        let m = chapel(phase, Lod::Full);
        // Just inside the plaster, before the pane.
        let p = Vec3::new(-HALF_X - 0.5, FLOOR_M + 12., PAIR_M);
        !hits(&m.colliders, p, 0.1)
    };
    assert_eq!(PHASES.map(open), [true, true, false, false]);
}

#[test]
fn the_ceilings_photograph_lies_on_the_vault_it_was_taken_of() {
    // Read off the photograph (1766 by 4000 pixels): two spandrels' tips and a window's head.
    let tip = HALF_Z - WEB_M;
    for (x, z, [across, down]) in [
        (3.35, tip, [535., 1645.]),
        (-3.35, -tip, [1255., 2275.]),
        (-10.06, tip, [553., 2908.]),
    ] {
        let p = Vec2::new(x, z);
        let at = ceiling_uv(Vec3::new(x, vault_m(p), z)) * Vec2::new(1766., 4000.);
        let off = at.distance(Vec2::new(across, down));
        assert!(off < 30., "{p}: {at} is {off} pixels out");
    }
    let head = ceiling_uv(Vec3::new(bay(2), HEADS_M, HALF_Z)) * Vec2::new(1766., 4000.);
    assert!(head.distance(Vec2::new(75., 2360.)) < 40., "{head}");
}

#[test]
fn every_picture_faces_the_hall_the_right_way_round() {
    let m = chapel("entrance", Lod::Full);
    assert_eq!(m.paintings.len(), 12 + 2 + 1 + 1 + 12);
    let edge = Vec2::new(HALF_X, HALF_Z) + 0.05;
    for p in &m.paintings {
        for c in &p.corners {
            assert!(c.at.xz().abs().cmple(edge).all(), "{} {c:?}", p.picture);
            let inward = c.out.y < -0.01 || c.out.dot(c.at.with_y(0.)) < 0.;
            assert!(inward, "{} {c:?}", p.picture);
        }
        if let [a, b, ..] = p.corners[..]
            && p.corners.len() == 4
        {
            let right = -a.out.cross(Vec3::Y);
            assert!(
                (b.at - a.at).normalize().distance(right) < 1e-4,
                "{}",
                p.picture
            );
        }
    }
}

#[test]
fn the_ceilings_every_facet_shows_from_below() {
    let m = chapel("ceiling", Lod::Full);
    let vault = m
        .paintings
        .iter()
        .find(|p| p.corners.len() > 1000)
        .expect("the vault's picture");
    for t in &vault.triangles {
        let [a, b, c] = t.map(|k| vault.corners[k as usize].at);
        assert!((b - a).cross(c - a).y <= 0., "{a} {b} {c}");
    }
}
