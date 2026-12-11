//! The stepped wings on Marpo Ri. Each wing starts inside the ridge, with its
//! roof at its own level. Yaw follows the long front, +x east and +z downhill.
use super::models::{Lod, Model, text};
use super::parts::{battered, solid};
use bevy::prelude::*;
use serde_json::{Map, Value};

const WHITE: [u8; 3] = [225, 213, 192];
const RED: [u8; 3] = [153, 66, 47];
const FRIEZE: [u8; 3] = [99, 54, 47];

fn wing(m: &mut Model, centre: Vec2, plan: Vec2, roof: f32, colour: [u8; 3], lod: Lod) {
    let upper = plan - Vec2::splat(4.);
    battered(m, colour, centre, (-9., plan), (roof, upper));
    solid(
        m,
        FRIEZE,
        Vec3::new(centre.x, roof + 0.8, centre.y),
        Vec3::new(upper.x + 1.4, 1.6, upper.y + 1.4),
    );
    if lod != Lod::Full {
        return;
    }
    // Rows of recessed dark windows on the south facade, following its batter.
    let b = m.part([53, 47, 42]);
    let count = (upper.x / 5.) as i32;
    let mut y = roof - 3.;
    while y > 6. {
        let edge = plan.lerp(upper, (y + 9.) / (roof + 9.)) * 0.5;
        for i in 0..count {
            let x = centre.x + ((i as f32 + 0.5) / count as f32 - 0.5) * upper.x;
            b.cuboid(
                Vec3::new(x, y, centre.y + edge.y),
                Vec3::new(2., 2.3, 0.28),
                Quat::IDENTITY,
            );
        }
        y -= 4.8;
    }
}

pub fn palace(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let red = match text(params, "phase")? {
        "white" => false,
        "red" => true,
        _ => return None,
    };
    let mut m = Model::default();
    // The eastern residence rises behind the sun court. Three wings leave the court open.
    for (x, z, l, w, h) in [
        (118., -5., 78., 49., 69.),
        (149., 17., 28., 36., 48.),
        (78., 18., 24., 41., 54.),
        (110., 42., 92., 16., 37.),
        (-108., 0., 105., 48., 84.),
        (-160., 12., 38., 34., 74.),
    ] {
        wing(&mut m, Vec2::new(x, z), Vec2::new(l, w), h, WHITE, lod);
    }
    let court = Vec3::new(110., 18., 19.);
    solid(&mut m, [194, 157, 108], court, Vec3::new(59., 36., 30.));
    if red {
        wing(
            &mut m,
            Vec2::new(-13., -2.),
            Vec2::new(118., 66.),
            83.,
            RED,
            lod,
        );
        wing(
            &mut m,
            Vec2::new(-12., -10.),
            Vec2::new(86., 44.),
            94.,
            RED,
            lod,
        );
        for (x, z, w) in [
            (-42., -13., 20.),
            (-15., -18., 19.),
            (13., -11., 21.),
            (-16., 1., 15.),
        ] {
            let c = Vec2::new(x, z);
            let size = Vec2::new(w, 12.);
            solid(
                &mut m,
                [148, 91, 50],
                Vec3::new(x, 98., z),
                Vec3::new(w - 3., 6., 9.),
            );
            battered(
                &mut m,
                [213, 166, 67],
                c,
                (101., size),
                (106., size * Vec2::new(0.65, 0.12)),
            );
        }
    }
    // Switchbacks of the ceremonial approach, descending the front of the hill.
    for i in 0..4 {
        let z = 53. + i as f32 * 7.;
        for j in 0..16 {
            let t = (j as f32 + 0.5) / 16.;
            let x = 58. + if i % 2 == 0 { t } else { 1. - t } * 38.;
            let top = 33. - 7. * (i as f32 + t);
            solid(
                &mut m,
                WHITE,
                Vec3::new(x, (top - 8.) / 2., z),
                Vec3::new(2.4, top + 8., 6.),
            );
        }
    }
    Some(m)
}
