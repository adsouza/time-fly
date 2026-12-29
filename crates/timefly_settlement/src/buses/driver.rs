//! The people who drive the carts, carriages and horse buses, seated with the reins in their hands,
//! in the clothes of their land and time.
use super::*;

use timefly_core::transport::buses::carts::Garb;
use timefly_geom::oval;

#[derive(Copy, Clone, PartialEq)]
enum Hat {
    Bare,
    Hood,
    Tricorn,
    Topper,
    Cap,
    Turban,
    Skullcap,
    /// A cone of straw.
    Cone,
    Fez,
    /// Its brim's radius (m).
    Wide(f32),
}

struct Dress {
    coat: [u8; 3],
    legs: [u8; 3],
    /// Whether the coat falls over the knees.
    robe: bool,
    shoes: [u8; 3],
    skin: [u8; 3],
    hair: [u8; 3],
    beard: bool,
    hat: (Hat, [u8; 3]),
}

const PALE: [u8; 3] = [222, 176, 142];
const OLIVE: [u8; 3] = [196, 144, 104];
const BROWN: [u8; 3] = [132, 88, 58];
const DARK: [u8; 3] = [32, 26, 24];
const LEATHER: [u8; 3] = [58, 40, 28];

fn dress(garb: Garb) -> Dress {
    let made = |coat, legs, skin, hat| Dress {
        coat,
        legs,
        robe: false,
        shoes: LEATHER,
        skin,
        hair: DARK,
        beard: false,
        hat,
    };
    match garb {
        Garb::Tunic => Dress {
            hair: [96, 66, 40],
            beard: true,
            ..made([116, 84, 52], [84, 80, 66], PALE, (Hat::Hood, [86, 98, 70]))
        },
        Garb::Tricorn => Dress {
            hair: [104, 74, 48],
            ..made([94, 66, 44], [186, 174, 146], PALE, (Hat::Tricorn, DARK))
        },
        Garb::Topper => Dress {
            hair: [92, 64, 44],
            beard: true,
            ..made(
                [58, 60, 74],
                [104, 98, 90],
                PALE,
                (Hat::Topper, [30, 30, 34]),
            )
        },
        Garb::Cap => Dress {
            hair: [86, 62, 44],
            ..made([88, 82, 72], [62, 62, 66], PALE, (Hat::Cap, [104, 94, 78]))
        },
        Garb::Wrap => Dress {
            shoes: BROWN,
            ..made(BROWN, [226, 218, 198], BROWN, (Hat::Bare, DARK))
        },
        Garb::Kurta => Dress {
            robe: true,
            shoes: BROWN,
            beard: true,
            ..made(
                [232, 226, 210],
                [224, 218, 202],
                BROWN,
                (Hat::Turban, [196, 74, 44]),
            )
        },
        Garb::Gown => Dress {
            robe: true,
            shoes: DARK,
            ..made(
                [58, 82, 124],
                [52, 70, 104],
                [214, 168, 124],
                (Hat::Skullcap, DARK),
            )
        },
        Garb::Kasa => made(
            [44, 60, 98],
            [206, 158, 118],
            [212, 164, 122],
            (Hat::Cone, [206, 178, 116]),
        ),
        Garb::Turban => Dress {
            robe: true,
            beard: true,
            ..made(
                [140, 54, 50],
                [92, 80, 116],
                OLIVE,
                (Hat::Turban, [236, 230, 214]),
            )
        },
        Garb::Fez => made(
            [70, 66, 92],
            [206, 196, 174],
            OLIVE,
            (Hat::Fez, [168, 34, 34]),
        ),
        Garb::Straw => made(
            [236, 230, 214],
            [226, 218, 200],
            [168, 116, 78],
            (Hat::Wide(0.27), [220, 196, 138]),
        ),
        Garb::Slouch => Dress {
            hair: [120, 86, 54],
            beard: true,
            ..made(
                [112, 86, 58],
                [96, 90, 78],
                PALE,
                (Hat::Wide(0.22), [128, 106, 78]),
            )
        },
    }
}

/// The driver of `kind`, where they sit in its body's place. `None` for a bus with an engine.
pub fn driver(kind: Kind, garb: Garb) -> Option<Parts> {
    let body = wheels::body(kind)?;
    let mut shapes = Shapes::default();
    seated(&mut shapes, body.seat.into(), &dress(garb));
    Some(shapes.round_parts())
}

/// How the driver of a three-wheeler looks.
pub(super) struct Rider {
    pub shirt: [u8; 3],
    pub trousers: [u8; 3],
    pub skin: [u8; 3],
    pub cap: Option<[u8; 3]>,
}

/// A driver whose hips are at `seat`, with their hands on the bars before them.
pub(super) fn ride(shapes: &mut Shapes, seat: Vec3, rider: &Rider) {
    let dress = Dress {
        coat: rider.shirt,
        legs: rider.trousers,
        robe: false,
        shoes: DARK,
        skin: rider.skin,
        hair: DARK,
        beard: false,
        hat: rider.cap.map_or((Hat::Bare, DARK), |c| (Hat::Cap, c)),
    };
    seated(shapes, seat, &dress);
}

/// A figure whose hips are at `seat`, looking ahead.
fn seated(shapes: &mut Shapes, seat: Vec3, dress: &Dress) {
    let v = |x: f32, y: f32, z: f32| seat + Vec3::new(x, y, z);
    let shins = if dress.robe { dress.coat } else { dress.legs };
    for z in [-1.0, 1.0] {
        let (knee, ankle) = (v(0.42, 0.1, 0.13 * z), v(0.44, -0.33, 0.13 * z));
        let legs = shapes.fixed(shins);
        taper(legs, v(0.02, 0.09, 0.1 * z), knee, 0.1, 0.07);
        taper(legs, knee, ankle, 0.068, 0.048);
        oval(
            shapes.fixed(dress.shoes),
            v(0.5, -0.37, 0.13 * z),
            Vec3::new(0.13, 0.05, 0.05),
        );
        let sleeve = shapes.fixed(dress.coat);
        let (elbow, wrist) = (v(0.1, 0.27, 0.27 * z), v(0.34, 0.28, 0.11 * z));
        taper(sleeve, v(0.03, 0.52, 0.19 * z), elbow, 0.068, 0.054);
        taper(sleeve, elbow, wrist, 0.052, 0.04);
        oval(
            shapes.fixed(dress.skin),
            v(0.38, 0.28, 0.1 * z),
            Vec3::splat(0.045),
        );
    }
    let coat = shapes.fixed(dress.coat);
    if dress.robe {
        taper(coat, v(0.0, 0.08, 0.0), v(0.43, 0.07, 0.0), 0.16, 0.14);
        taper(coat, v(0.43, 0.1, 0.0), v(0.45, -0.28, 0.0), 0.15, 0.17);
    }
    // The body, broader than it is deep.
    let chest = |b: &mut Builder, y: f32, r: [f32; 3]| oval(b, v(0.02, y, 0.0), Vec3::from(r));
    chest(coat, 0.14, [0.15, 0.17, 0.18]);
    chest(coat, 0.33, [0.13, 0.27, 0.185]);
    chest(coat, 0.49, [0.105, 0.11, 0.215]);
    head(shapes, v(0.05, 0.745, 0.0), dress);
}

fn head(shapes: &mut Shapes, middle: Vec3, dress: &Dress) {
    let v = |x: f32, y: f32, z: f32| middle + Vec3::new(x, y, z);
    let skin = shapes.fixed(dress.skin);
    taper(skin, v(-0.02, -0.22, 0.0), v(0.0, -0.06, 0.0), 0.062, 0.054);
    oval(skin, middle, Vec3::new(0.092, 0.115, 0.078));
    oval(skin, v(0.095, -0.015, 0.0), Vec3::new(0.018, 0.025, 0.014));
    let hair = shapes.fixed(dress.hair);
    oval(hair, v(-0.024, 0.028, 0.0), Vec3::new(0.088, 0.105, 0.084));
    if dress.beard {
        oval(hair, v(0.045, -0.085, 0.0), Vec3::new(0.055, 0.055, 0.06));
    }
    let (hat, colour) = dress.hat;
    let felt = shapes.fixed(colour);
    let brim = |b: &mut Builder, y: f32, out: f32| {
        taper(
            b,
            v(-0.01, y, 0.0),
            v(-0.01, y + 0.015, 0.0),
            out,
            out - 0.004,
        );
    };
    match hat {
        Hat::Bare => {}
        Hat::Hood => {
            oval(felt, v(-0.035, 0.03, 0.0), Vec3::new(0.1, 0.125, 0.1));
            taper(felt, v(-0.02, -0.13, 0.0), v(-0.02, -0.22, 0.0), 0.12, 0.19);
        }
        Hat::Tricorn => {
            // Three sides of the brim turned up against the crown.
            oval(felt, v(-0.01, 0.09, 0.0), Vec3::new(0.095, 0.075, 0.09));
            let corners = [0.0f32, 1.0, 2.0].map(|k| {
                let (s, c) = (std::f32::consts::TAU * k / 3.0).sin_cos();
                v(0.2 * c - 0.01, 0.075, 0.2 * s)
            });
            for k in 0..3 {
                let (a, b) = (corners[k], corners[(k + 1) % 3]);
                let up = (a + b) * 0.5 + Vec3::Y * 0.09;
                felt.add(&[a, b, up], &[[0, 1, 2], [0, 2, 1]]);
                taper(felt, a, b, 0.02, 0.02);
            }
        }
        Hat::Topper => {
            brim(felt, 0.055, 0.15);
            taper(felt, v(-0.01, 0.06, 0.0), v(-0.015, 0.25, 0.0), 0.092, 0.1);
        }
        Hat::Cap => {
            oval(felt, v(-0.01, 0.075, 0.0), Vec3::new(0.115, 0.055, 0.105));
            oval(felt, v(0.1, 0.05, 0.0), Vec3::new(0.06, 0.012, 0.07));
        }
        Hat::Turban => {
            oval(felt, v(-0.015, 0.075, 0.0), Vec3::new(0.125, 0.07, 0.12));
            oval(felt, v(-0.015, 0.12, 0.0), Vec3::new(0.095, 0.06, 0.09));
        }
        Hat::Skullcap => oval(felt, v(-0.012, 0.065, 0.0), Vec3::new(0.096, 0.08, 0.09)),
        Hat::Cone => taper(felt, v(0.0, 0.035, 0.0), v(0.0, 0.21, 0.0), 0.25, 0.012),
        Hat::Fez => taper(
            felt,
            v(-0.012, 0.055, 0.0),
            v(-0.015, 0.185, 0.0),
            0.09,
            0.07,
        ),
        Hat::Wide(out) => {
            brim(felt, 0.055, out);
            oval(felt, v(-0.01, 0.075, 0.0), Vec3::new(0.095, 0.095, 0.088));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::points;
    use super::*;

    #[test]
    fn a_driver_sits_on_everything_that_animals_draw() {
        for kind in Kind::every() {
            let driver = driver(kind, Garb::Cap);
            assert_eq!(driver.is_some(), kind.is_drawn(), "{kind:?}");
            let Some(driver) = driver else { continue };
            let seat = Vec3::from(wheels::body(kind).unwrap().seat);
            let all: Vec<Vec3> = driver.iter().flat_map(|(_, m)| points(m)).collect();
            let high = all.iter().map(|p| p.y).fold(0.0, f32::max);
            assert!((high - seat.y - 0.89).abs() < 0.12, "{kind:?} {high}");
            // Not on the ground, nor out over the kerb.
            let low = all.iter().map(|p| p.y).fold(9.0, f32::min);
            assert!(low > 0.3, "{kind:?} {low}");
            assert!(all.iter().all(|p| p.z.abs() < 1.5), "{kind:?}");
        }
    }

    #[test]
    fn no_two_lands_dress_their_drivers_alike() {
        let look = |garb| {
            let parts = driver(Kind::Cart(Cart::Cab), garb).unwrap();
            let paints: Vec<Paint> = parts.iter().map(|p| p.0).collect();
            format!("{paints:?}")
        };
        let garbs = [
            Garb::Tunic,
            Garb::Tricorn,
            Garb::Topper,
            Garb::Cap,
            Garb::Wrap,
            Garb::Kurta,
            Garb::Gown,
            Garb::Kasa,
            Garb::Turban,
            Garb::Fez,
            Garb::Straw,
            Garb::Slouch,
        ];
        let looks: std::collections::HashSet<String> = garbs.into_iter().map(look).collect();
        assert_eq!(looks.len(), garbs.len());
    }
}
