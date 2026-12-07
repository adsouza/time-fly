//! A single tapered spiral from tail to neck, with markings on the surface
//! itself so adjacent coils and patches have no overlapping shells.
use super::*;
use Vec3 as V;
use std::f32::consts::{FRAC_PI_2, TAU};

const STEPS: usize = 108;
const SIDES: usize = 12;
fn spine(t: f32) -> (V, f32) {
    let angle = (t - 1.) * 2.12 * TAU - FRAC_PI_2;
    let (s, c) = angle.sin_cos();
    let r = 0.562 - 0.436 * t;
    let radius =
        0.005 + 0.092 * (t / 0.21).clamp(0., 1.) - 0.052 * ((t - 0.67) / 0.33).clamp(0., 1.);
    let rise = ((t - 0.76) / 0.24).clamp(0., 1.);
    let height = radius * 0.91 + 0.307 * rise * rise * (3. - 2. * rise);
    (V::new(r * c, height, r * s), radius)
}

fn ring(i: usize) -> [V; SIDES] {
    let t = i as f32 / STEPS as f32;
    let (centre, radius) = spine(t);
    let axis = (spine(t + 0.001).0 - spine(t - 0.001).0).normalize();
    let side = axis.cross(V::Y).normalize();
    let up = side.cross(axis);
    std::array::from_fn(|j| {
        let (s, c) = (TAU * j as f32 / SIDES as f32).sin_cos();
        centre + (up * (c * 0.91) + side * s) * radius
    })
}

pub(super) fn model(boa: bool) -> Model {
    let [
        mut base,
        mut patches,
        mut belly,
        mut accent,
        mut head,
        mut ink,
        mut iris,
        mut tongue,
    ] = std::array::from_fn(|_| Builder::default());
    let mut a = ring(0);
    for i in 0..STEPS {
        let b = ring(i + 1);
        for j in 0..SIDES {
            let k = (j + 1) % SIDES;
            let flank = j.min(SIDES - 1 - j);
            // Narrow-waisted saddles on the boa, staggered dark blotches on the python.
            let band = (i + if !boa && j >= SIDES / 2 { 2 } else { 0 }) % 7;
            let layer = if flank >= 4 {
                &mut belly
            } else if boa && i < 24 && band < 4 {
                &mut accent
            } else if boa && band <= [1, 3, 4, 1][flank]
                || !boa && (band + flank) % 7 < [4, 3, 2, 4][flank]
            {
                &mut patches
            } else if !boa && flank == 1 && band == 4 {
                &mut accent
            } else {
                &mut base
            };
            layer.add(&[a[j], a[k], b[k], b[j]], &[[0, 1, 2], [0, 2, 3]]);
        }
        a = b;
    }
    let pivot = spine(1.).0;
    let p = |x, y, z| pivot + V::new(x, y, z);
    oval(&mut head, p(0., 0., 0.), V::splat(0.048));
    let sections = [
        (-0.02, 0.037, 0.04),
        (0.055, 0.06, 0.092),
        (0.127, 0.051, 0.069),
        (0.199, 0.033, 0.048),
        (0.211, 0.021, 0.035),
    ];
    let rings = sections.map(|(x, h, w)| [pivot.x + x, pivot.y, h, w]);
    profile(&mut head, &rings, pivot.z);
    for d in [-1., 1.] {
        taper(
            &mut ink,
            p(0.034, 0.019, 0.081 * d),
            p(0.139, 0.016, 0.061 * d),
            0.012,
            0.008,
        );
        oval(&mut iris, p(0.129, 0.026, 0.059 * d), V::splat(0.016));
        oval(
            &mut ink,
            p(0.134, 0.027, 0.072 * d),
            V::new(0.004, 0.012, 0.005),
        );
        oval(&mut ink, p(0.196, 0.024, 0.025 * d), V::splat(0.006));
        taper(
            &mut tongue,
            p(0.161, -0.009, 0.),
            p(0.206, -0.013, d * 0.019),
            0.004,
            0.001,
        );
    }
    // The fork rests inside the snout and slides forward with the turned head.
    taper(
        &mut tongue,
        p(0.09, -0.009, 0.),
        p(0.163, -0.009, 0.),
        0.005,
        0.004,
    );
    let coat = if boa { [187, 143, 103] } else { [180, 144, 67] };
    let dark = if boa { [91, 53, 39] } else { [62, 54, 34] };
    let look = Motion::Head(pivot, Style::Snake);
    vec![
        (painted(base, coat), Motion::Still),
        (painted(patches, dark), Motion::Still),
        (painted(belly, [233, 210, 162]), Motion::Still),
        (
            painted(accent, if boa { [153, 58, 35] } else { [241, 201, 119] }),
            Motion::Still,
        ),
        (painted(head, coat), look),
        (painted(ink, [30, 22, 18]), look),
        (painted(iris, [240, 166, 54]), look),
        (painted(tongue, [156, 39, 59]), Motion::Tongue),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use modern::Animal::{Boa, Python};
    use timefly_core::{region::biome::BiomeClass::*, vegetation::continent::Continent::*};
    #[test]
    fn tropical_constrictor_ranges() {
        let find = |age, c, lat, lon, b, h| {
            (0..120)
                .filter_map(|seed| modern::years::choose(age, c, lat, lon, b, h, seed))
                .find(|s| matches!(s, Boa | Python))
        };
        for (c, lat, lon, s) in [
            (Americas, -4., -62., Boa),
            (Americas, 10., -84., Boa),
            (Africa, 1., 23., Python),
            (Eurasia, 16., 99., Python),
            (Australia, -13., 132., Python),
        ] {
            for age in [0., 5000., 21000.] {
                assert_eq!(find(age, c, lat, lon, TropicalRainforest, 120.), Some(s));
                assert_eq!(find(age, c, lat, lon, MonsoonSavanna, 380.), Some(s));
            }
            assert_eq!(find(50000., c, lat, lon, TropicalRainforest, 150.), None);
            assert_eq!(find(0., c, lat, lon, Alpine, 3200.), None);
            assert_eq!(find(0., c, lat, lon, TropicalRainforest, 2400.), None);
            assert_eq!(find(0., c, lat, lon, Steppe, 120.), None);
        }
        assert_eq!(find(0., Americas, 26., -81., MonsoonSavanna, 5.), None);
        assert_eq!(find(0., Africa, -20., 57.5, TropicalRainforest, 200.), None);
    }
    #[test]
    fn coils_sit_on_ground_and_clear_the_head() {
        for i in 0..=STEPS {
            for p in ring(i) {
                assert!(p.y >= -0.001 && p.xz().length() < 0.65, "{i} {p:?}");
            }
        }
        assert!(spine(1.).0.y > 0.3);
    }
}
