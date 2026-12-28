//! The plains zebra, on the horse's frame ([`horses`]): an upright, striped mane without a
//! forelock, large round ears, a dark muzzle, smooth fetlocks, and a thin tail with a tuft. The
//! stripes are broad on the body and finer on the face and shins. It is modelled at a stallion's
//! size, about 1.37 m at the withers, facing +X; [`crate::roam`] walks its herds about.

use super::*;
use coat::{Coat, Pattern, Skin};
use horses::{NECK, face, nose};
use limbs::{Bone, Swing};
use timefly_core::fauna::modern::Animal;

pub const ZEBRA: usize = modern::BASE + Animal::Zebra as usize;

const HIDE: [u8; 3] = [238, 229, 205];
const INK: [u8; 3] = [32, 26, 24];
const HOOF: [u8; 3] = [62, 56, 52];
/// Where the stripes of the body turn to the rings of the legs (m).
const BELLY_M: f32 = 0.62;

/// How far (radians) its neck turns down to drink, and its head from where the neck takes it: it
/// reaches farther out than to graze.
const DRINKING: [f32; 2] = [1.641, -1.15];

fn striped(b: Builder, stripes: Pattern) -> Painted {
    let Painted(mesh, colour, _) = painted(b, HIDE);
    Painted(
        mesh,
        colour,
        Coat::new(stripes, BELLY_M).with_skin(Skin::Fur),
    )
}

/// The mane: a stiff brush along the crest, tallest over the middle of the neck.
fn mane() -> Builder {
    const TUFTS: usize = 40;
    let mut b = Builder::default();
    for i in 0..TUFTS {
        let t = i as f32 / (TUFTS - 1) as f32;
        let r = horses::ridge(t);
        let tall = 0.055 + 0.045 * (std::f32::consts::PI * (0.12 + 0.76 * t)).sin();
        let root = Vec3::new(r.x, r.y - 0.03, 0.);
        // Each tuft stands square to the neck.
        let tip = root + Vec3::new(-0.35, 0.94, 0.) * (tall + 0.03);
        taper(&mut b, root, tip, 0.038, 0.028);
        oval(&mut b, tip, Vec3::new(0.03, 0.022, 0.024));
    }
    b
}

pub fn model() -> Model {
    let [mut ears, mut tips, mut eyes, mut nostrils] = std::array::from_fn(|_| Builder::default());
    let mut legs = Vec::new();
    for side in [-1., 1.] {
        let root = face(0.01, 0.05, side * 0.055);
        let tip = NECK.poll + Vec3::new(0.02, 0.2, side * 0.085);
        let mid = root.lerp(tip, 0.55);
        taper(&mut ears, root, mid, 0.034, 0.05);
        oval(&mut ears, mid, Vec3::new(0.036, 0.052, 0.05));
        let dark = mid.lerp(tip, 0.55);
        taper(&mut ears, mid, dark, 0.047, 0.031);
        taper(&mut tips, dark, tip, 0.031, 0.008);
        oval(
            &mut eyes,
            face(0.13, 0.018, side * 0.078),
            Vec3::splat(0.022),
        );
        oval(
            &mut nostrils,
            face(0.525, -0.022, side * 0.045),
            Vec3::new(0.016, 0.012, 0.012),
        );
        legs.extend(horses::legs(side, false));
    }
    let dock = Vec3::new(-0.8, 1.2, 0.);
    let bend = Vec3::new(-0.9, 0.98, 0.);
    let end = Vec3::new(-0.92, 0.72, 0.);
    let (mut tail, mut tuft) = (Builder::default(), Builder::default());
    taper(&mut tail, dock, bend, 0.036, 0.026);
    oval(&mut tail, bend, Vec3::splat(0.026));
    taper(&mut tail, bend, end, 0.026, 0.02);
    oval(&mut tuft, end, Vec3::new(0.028, 0.05, 0.026));
    taper(
        &mut tuft,
        end,
        end + Vec3::new(0.005, -0.16, 0.),
        0.028,
        0.042,
    );
    taper(
        &mut tuft,
        end + Vec3::new(0.005, -0.16, 0.),
        end + Vec3::new(0.015, -0.36, 0.),
        0.042,
        0.008,
    );
    let head = Motion::Head(NECK.root, Style::Grazer);
    let ear = Motion::Ear(face(0.01, 0.05, 0.));
    let blink = Motion::Blink(face(0.13, 0.018, 0.).y);
    let swish = Motion::Swish(dock, false);
    let mut model = vec![
        (striped(horses::trunk(), Pattern::Zebra), Motion::Still),
        (striped(horses::neck(), Pattern::Zebra), Motion::Neck),
        (striped(mane(), Pattern::Zebra), Motion::Neck),
        (striped(horses::skull(), Pattern::FineZebra), head),
        (painted(horses::muzzle(), INK), head),
        (painted(nostrils, [14, 11, 10]), head),
        (painted(eyes, INK), blink),
        (striped(ears, Pattern::Plain), ear),
        (painted(tips, INK), ear),
        (striped(tail, Pattern::FineZebra), swish),
        (painted(tuft, INK), swish),
    ];
    for (limb, [flesh, shin, pastern, hoof]) in legs {
        let part = |bone| Motion::Leg(limb, bone);
        model.push((striped(flesh, Pattern::Zebra), part(Bone::Thigh)));
        model.push((striped(shin, Pattern::FineZebra), part(Bone::Shin)));
        model.push((striped(pastern, Pattern::FineZebra), part(Bone::Foot)));
        model.push((painted(hoof, HOOF), part(Bone::Foot)));
    }
    model
}

/// How far ahead of its middle a drinking zebra's lips are, level with its hooves (m).
pub const DRINKS_AT_M: f32 = 0.93;

/// The zebra with its mouth at the water before its feet. The neck and head dip together about
/// the root of the neck.
pub fn drinking() -> Model {
    let turned = roam::Neck {
        down: DRINKING,
        ..NECK
    };
    let [neck, head] = turned.bent(1.);
    debug_assert!(head.apply(nose()).x > 0.);
    model()
        .into_iter()
        .map(|(Painted(mesh, colour, coat), motion)| {
            let (swing, motion) = match motion {
                Motion::Neck => (neck, Motion::Drink(NECK.root, 0.)),
                Motion::Head(..) | Motion::Ear(_) | Motion::Blink(_) => {
                    (head, Motion::Drink(NECK.root, 0.))
                }
                Motion::Leg(..) => (Swing::REST, Motion::Still),
                other => (Swing::REST, other),
            };
            let place = Transform::from_translation(swing.shift).with_rotation(swing.turn);
            // The mesh's texture coordinates, which the stripes follow, stay as they were.
            (Painted(mesh.transformed_by(place), colour, coat), motion)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drinking_zebra_has_its_lips_at_the_water() {
        let turned = roam::Neck {
            down: DRINKING,
            ..NECK
        };
        let [_, head] = turned.bent(1.);
        let lips = head.apply(nose());
        assert!((lips.x - DRINKS_AT_M).abs() < 0.02, "{lips}");
        assert!(lips.y.abs() < 0.03, "{lips}");
    }

    #[test]
    fn it_stands_on_four_jointed_legs_in_stripes() {
        let model = model();
        assert_eq!(limbs::limbs(model.iter().map(|(_, m)| *m)).len(), 4);
        let striped = (model.iter())
            .filter(|(Painted(_, _, coat), _)| coat.pattern.code() == Pattern::Zebra.code());
        assert!(striped.count() >= 16);
        let (low, high) = model
            .iter()
            .filter_map(|(Painted(mesh, ..), _)| {
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()
            })
            .flatten()
            .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])));
        assert!(low.abs() < 0.03, "{low}");
        assert!((1.6..1.95).contains(&high), "{high}");
    }
}
