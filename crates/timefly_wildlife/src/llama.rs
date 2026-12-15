//! Andean herds and their occasional short-range spit display.
use super::*;
use Vec3 as V;
pub const MOUTH: V = V::new(0.945, 1.458, 0.);
const NECK: V = V::new(0.583, 1.53, 0.);
pub fn model() -> Model {
    let (mut fleece, mut socks, mut feet) =
        (Builder::default(), Builder::default(), Builder::default());
    let (mut face, mut muzzle, mut eyes, mut jaw) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    oval(
        &mut fleece,
        V::new(0., 0.835, 0.),
        V::new(0.625, 0.328, 0.267),
    );
    for x in [-0.402, 0.386] {
        oval(&mut fleece, V::new(x, 0.84, 0.), V::new(0.24, 0.335, 0.262));
        for d in [-1., 1.] {
            let z = d * 0.148;
            let knee = V::new(x + if x < 0. { -0.077 } else { 0.024 }, 0.328, z);
            let ankle = V::new(x, 0.077, z);
            taper(&mut fleece, V::new(x, 0.81, z), knee, 0.147, 0.061);
            taper(&mut socks, knee, ankle, 0.066, 0.039);
            oval(
                &mut feet,
                ankle + V::new(0.024, -0.036, 0.),
                V::new(0.083, 0.042, 0.052),
            );
        }
    }
    taper(
        &mut fleece,
        V::new(-0.51, 1.03, 0.),
        V::new(-0.724, 0.803, 0.),
        0.1,
        0.038,
    );
    taper(&mut fleece, V::new(0.362, 0.867, 0.), NECK, 0.229, 0.113);
    oval(&mut fleece, NECK, V::splat(0.12));
    oval(
        &mut face,
        V::new(0.662, 1.553, 0.),
        V::new(0.166, 0.138, 0.126),
    );
    oval(
        &mut muzzle,
        V::new(0.824, 1.508, 0.),
        V::new(0.134, 0.063, 0.084),
    );
    oval(
        &mut jaw,
        V::new(0.816, 1.443, 0.),
        V::new(0.122, 0.037, 0.072),
    );
    for d in [-1., 1.] {
        // Curved, inward-pointing ears with dark inner fur.
        let root = V::new(0.596, 1.63, d * 0.073);
        let bend = V::new(0.55, 1.756, d * 0.128);
        let tip = V::new(0.595, 1.865, d * 0.096);
        taper(&mut face, root, bend, 0.034, 0.045);
        taper(&mut face, bend, tip, 0.045, 0.009);
        taper(
            &mut muzzle,
            root + V::X * 0.03,
            bend + V::X * 0.039,
            0.013,
            0.02,
        );
        taper(
            &mut muzzle,
            bend + V::X * 0.039,
            tip + V::X * 0.009,
            0.02,
            0.003,
        );
        oval(&mut eyes, V::new(0.738, 1.578, d * 0.107), V::splat(0.024));
        oval(&mut muzzle, V::new(0.94, 1.52, d * 0.036), V::splat(0.015));
    }
    let mut spray = Builder::default();
    oval(&mut spray, V::ZERO, V::new(0.057, 0.031, 0.032));
    for (x, y, z, r) in [
        (-0.085, 0.012, 0.026, 0.019),
        (-0.122, -0.024, -0.023, 0.013),
        (-0.17, 0.008, 0.004, 0.009),
    ] {
        oval(&mut spray, V::new(x, y, z), V::splat(r));
    }
    let cream = [237, 218, 181];
    let brown = [139, 84, 52];
    let dark = [43, 32, 27];
    let head = Motion::Head(NECK, Style::Grazer);
    vec![
        (painted(fleece, cream), Motion::Still),
        (painted(socks, brown), Motion::Still),
        (painted(feet, dark), Motion::Still),
        (painted(face, brown), head),
        (painted(muzzle, [203, 158, 113]), head),
        (painted(eyes, dark), Motion::Blink(1.578)),
        (
            painted(jaw, cream),
            Motion::Jaw(V::new(0.73, 1.466, 0.), 0.32),
        ),
        (painted(spray, [213, 225, 173]), Motion::Spit),
    ]
}

pub fn spits(seed: u32) -> bool {
    herds::mix(seed ^ 0x1af57e02).is_multiple_of(3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{region::biome::BiomeClass::*, vegetation::continent::Continent::Americas};
    #[test]
    fn llama_range() {
        let llama = Some(modern::Animal::Llama);
        let pick = |age, lon, b, h| modern::years::choose(age, Americas, -15., lon, b, h, 0);
        assert_eq!(pick(6000., -70., Steppe, 3800.), llama);
        assert_ne!(pick(7000., -70., Steppe, 3800.), llama);
        assert_ne!(pick(0., -70., Steppe, 350.), llama);
        assert_ne!(pick(0., -70., IceCap, 3800.), llama);
        assert_ne!(pick(0., -53., Alpine, 3800.), llama);
    }
}
