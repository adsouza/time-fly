//! Forth's double cantilevers and Millau's continuous cable-stayed deck.
use super::models::{Finish, Lod, Model};
use super::parts::{battered, block, face, lathe, solid, wire};
use crate::geometry::taper;
use crate::prelude::*;

const RED: [u8; 3] = [153, 64, 48];
const GRANITE: [u8; 3] = [168, 155, 141];
const STEEL: [u8; 3] = [178, 188, 193];
const ROAD: [u8; 3] = [74, 79, 83];

/// Boxes follow individual members, leaving the space beneath the bridge open.
fn member(m: &mut Model, colour: [u8; 3], a: Vec3, b: Vec3, r: f32) {
    taper(m.part(colour), a, b, r, r);
    let n = ((b - a).length() / 20.).ceil() as usize;
    for k in 0..n {
        let lo = a.lerp(b, k as f32 / n as f32);
        let hi = a.lerp(b, (k + 1) as f32 / n as f32);
        m.collide((lo + hi) / 2., (hi - lo).abs() + Vec3::splat(1.6 * r));
    }
}

/// Three paired cantilevers on four granite cylinders each. The lower compression
/// tubes sweep up from their bearings toward the ends of the arms at track level.
pub fn forth(lod: Lod) -> Option<Model> {
    let mut m = Model::default();
    let (south, north) = (-1250., 1250.);
    let y = 49.;
    solid(
        &mut m,
        [92, 85, 81],
        Vec3::new(0., y, 0.),
        Vec3::new(north - south, 4., 10.4),
    );
    if lod != Lod::Far {
        let rails = m.part(STEEL);
        for z in [-3.2, -1.77, 1.77, 3.2] {
            block(
                rails,
                Vec3::new(south, y + 2., z),
                Vec3::new(north, y + 2.35, z + 0.18),
            );
        }
    }
    for (centre, base) in [(-269., 20.), (305., 40.), (878., 20.)] {
        for s in [-1., 1.] {
            for z in [-1., 1.] {
                let foot = Vec3::new(centre + s * base, 12., z * 19.);
                let summit = Vec3::new(centre + s * base, 119., z * 7.);
                lathe(
                    m.part(GRANITE),
                    foot.xz(),
                    &[(8., -8.), (7.8, 10.), (7., 13.)],
                    if lod == Lod::Far { 10 } else { 16 },
                    0.,
                );
                m.collide(Vec3::new(foot.x, 2.5, foot.z), Vec3::new(15., 21., 15.));
                member(&mut m, RED, foot, summit, 2.5);
                let end = Vec3::new(centre + s * (base + 207.), y + 4., z * 6.);
                member(&mut m, RED, summit, end + Vec3::Y * 5., 2.);
                let lower = |t: f32| foot.lerp(end, t) - Vec3::Y * (27. * t * (1. - t));
                let upper = |t: f32| summit.lerp(end + Vec3::Y * 5., t);
                let n = if lod == Lod::Far { 4 } else { 8 };
                for k in 0..n {
                    let a = k as f32 / n as f32;
                    let b = (k + 1) as f32 / n as f32;
                    member(&mut m, RED, lower(a), lower(b), 2.8 - a);
                    if k % 2 == 0 {
                        member(&mut m, RED, lower(a), upper(b), 1.35);
                    } else {
                        member(&mut m, RED, upper(a), lower(b), 1.35);
                    }
                }
                wire(
                    m.part(RED),
                    summit,
                    Vec3::new(centre - s * base, 12., z * 19.),
                    1.4,
                );
                wire(
                    m.part(RED),
                    summit,
                    Vec3::new(centre + s * base, 119., -z * 7.),
                    1.3,
                );
            }
        }
    }
    for x in (-1210..-490).step_by(51).chain((1130..1250).step_by(50)) {
        solid(
            &mut m,
            GRANITE,
            Vec3::new(x as f32, 19., 0.),
            Vec3::new(5., 57., 14.),
        );
    }
    Some(m)
}

/// The A75 rises toward the south at a 3.025% grade; its shallow curve has
/// approximately 20 km radius. Seven Y-shaped pylons straddle the steel box girder.
pub fn millau(lod: Lod) -> Option<Model> {
    let mut m = Model::default();
    let h = |x: f32| 265. + 0.03025 * x;
    let z = |x: f32| (1230. * 1230. - x * x) / 40000.;
    let n = if lod == Lod::Far { 30 } else { 80 };
    for i in 0..n {
        let a = -1230. + 2460. * i as f32 / n as f32;
        let b = -1230. + 2460. * (i + 1) as f32 / n as f32;
        let at = |x: f32, w: f32, dy: f32| Vec3::new(x, h(x) + dy, z(x) + w);
        let deck = m.finished_part(Finish::Asphalt, ROAD);
        face(
            deck,
            &[
                at(a, -16., 0.),
                at(b, -16., 0.),
                at(b, 16., 0.),
                at(a, 16., 0.),
            ],
            Vec3::Y,
        );
        let side = m.part(STEEL);
        for s in [-1., 1.] {
            face(
                side,
                &[
                    at(a, 16. * s, 0.),
                    at(b, 16. * s, 0.),
                    at(b, 9. * s, -4.2),
                    at(a, 9. * s, -4.2),
                ],
                Vec3::Z * s,
            );
            if lod != Lod::Far {
                wire(side, at(a, 15.8 * s, 1.7), at(b, 15.8 * s, 1.7), 0.6);
            }
        }
        face(
            side,
            &[
                at(a, -9., -4.2),
                at(b, -9., -4.2),
                at(b, 9., -4.2),
                at(a, 9., -4.2),
            ],
            Vec3::NEG_Y,
        );
        m.collide(at((a + b) / 2., 0., -1.25), Vec3::new(b - a, 6., 32.));
    }
    for j in -3..=3 {
        let x = j as f32 * 342.;
        let deck = h(x);
        let mid = Vec2::new(x, z(x));
        // The valley floor and slopes hide the downstream ends of the foundations.
        battered(
            &mut m,
            GRANITE,
            mid,
            (-52., Vec2::new(22., 26.)),
            (deck - 87., Vec2::new(16., 19.)),
        );
        for sign in [-1., 1.] {
            let a = Vec3::new(x + sign * 3., deck - 87., mid.y);
            let b = Vec3::new(x + sign * 9., deck - 3., mid.y);
            member(&mut m, GRANITE, a, b, 5.2);
            member(
                &mut m,
                STEEL,
                b + Vec3::Y * 3.,
                Vec3::new(x, deck + 40., mid.y),
                3.5,
            );
        }
        member(
            &mut m,
            STEEL,
            Vec3::new(x, deck + 36., mid.y),
            Vec3::new(x, deck + 87., mid.y),
            3.1,
        );
        let stride = if lod == Lod::Far { 2 } else { 1 };
        for k in (0..11).step_by(stride) {
            for sign in [-1., 1.] {
                let at = x + sign * (39. + 12. * k as f32);
                wire(
                    m.part(STEEL),
                    Vec3::new(x, deck + 42. + k as f32 * 4.2, mid.y),
                    Vec3::new(at, h(at) + 0.8, z(at)),
                    if lod == Lod::Full { 0.22 } else { 0.85 },
                );
            }
        }
    }
    Some(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid_at(model: &Model, p: Vec3) -> bool {
        model
            .colliders
            .iter()
            .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.)
    }

    #[test]
    fn a_ship_can_sail_under_the_suspended_forth_span() {
        let model = forth(Lod::Full).unwrap();
        assert!(solid_at(&model, Vec3::new(15., 49., 0.)));
        assert!(!solid_at(&model, Vec3::new(15., 18., 0.)));
    }

    #[test]
    fn millau_deck_climbs_toward_the_south_and_clears_the_tarn() {
        let model = millau(Lod::Full).unwrap();
        assert!(solid_at(&model, Vec3::new(-1220., 228., 0.)));
        assert!(solid_at(&model, Vec3::new(1220., 301., 0.)));
        assert!(!solid_at(&model, Vec3::new(-514., 120., 30.)));
    }
}
