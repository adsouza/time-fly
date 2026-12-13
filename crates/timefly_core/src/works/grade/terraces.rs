//! Local valley relief for the terraced pools. The regional elevation grid
//! spans hundreds of metres per texel here. Use the same finer ground as the
//! renderer, the flight floor, vegetation and paths.
use super::{Field, GroundFeature, Placed, Wet, dry_radius};
use crate::region::ground_feature::GroundShape;

// Model metres relative to the low end of the pools. Hills are (along,
// across, rise, radius). Each channel is (start, end, centre across,
// half-width, floor, shoulder). The rounded cuts overlap as they descend.
type Hill = (f64, f64, f32, f64);
type Channel = (f64, f64, f64, f32, f32, f32);

fn valley(id: &str) -> (&'static [Hill], &'static [Channel]) {
    match id {
        "millpu" => (
            &[
                (-192., 63., 57., 142.),
                (-65., 87., 72., 161.),
                (57., 48., 41., 120.),
                (178., 83., 59., 145.),
                (-122., -58., 37., 129.),
                (6., -88., 45., 152.),
                (120., -54., 29., 112.),
            ],
            &[
                (-222., -92., 2., 14., 6., 43.),
                (-100., -15., -2., 14., 4., 38.),
                (-22., 69., 4., 14., 2., 47.),
                (64., 147., -2., 14., 0.6, 36.),
                (141., 216., 2., 13., -0.6, 44.),
            ],
        ),
        "huanglong" => (
            &[
                (-52., 0., 22., 136.),
                (-99., -45., 32., 121.),
                (-48., 87., 35., 115.),
                (20., -74., 19., 101.),
                (68., 55., 14., 84.),
            ],
            &[
                (-87., -28., 0., 54., 10., 32.),
                (-24., 15., 0., 64., 5.5, 25.),
                (18., 50., 0., 58., 2.3, 21.),
                (60., 88., 5., 36., -0.5, 20.),
            ],
        ),
        "pamukkale" => (
            &[
                (-62., 0., 36., 177.),
                (-115., -72., 47., 165.),
                (-97., 68., 51., 153.),
                (-4., 97., 24., 115.),
                (20., -87., 19., 108.),
            ],
            &[
                (-94., -56., 0., 72., 24., 33.),
                (-46., -26., 0., 86., 19., 24.),
                (-15., 2., 0., 80., 13., 22.),
                (13., 26., 0., 76., 8., 24.),
                (40., 54., 5., 64., 4., 22.),
                (65., 94., 0., 49., -0.5, 23.),
            ],
        ),
        "plitvice" => (
            &[
                (-58., 0., 37., 126.),
                (-94., -46., 47., 127.),
                (-63., 55., 53., 122.),
                (36., -62., 34., 102.),
                (72., 54., 27., 108.),
            ],
            &[
                (-109., -22., 0., 32., 25., 31.),
                (-13., -4., 0., 31., 16., 16.),
                (7., 17., 0., 28., 1., 10.),
                (18., 52., -2., 25., -0.5, 10.),
                (58., 115., -5., 21., -0.5, 18.),
            ],
        ),
        "pink-terrace" => (
            &[
                (-37., 0., 32., 94.),
                (-68., 22., 45., 108.),
                (-21., -54., 26., 92.),
                (5., 54., 19., 84.),
            ],
            &[
                (-61., -35., -2., 26., 20., 22.),
                (-23., -12., 0., 32., 15., 20.),
                (-4., 6., 0., 38., 9., 17.),
                (15., 26., 0., 43., 5., 16.),
                (38., 62., 0., 55., -0.5, 18.),
            ],
        ),
        "white-terrace" => (
            &[
                (-66., 0., 39., 155.),
                (-122., -25., 49., 141.),
                (-59., 78., 39., 132.),
                (-17., -86., 33., 126.),
                (51., 103., 15., 90.),
            ],
            &[
                (-111., -69., 0., 43., 24., 34.),
                (-56., -42., 6., 59., 19., 25.),
                (-31., -13., 8., 68., 14., 24.),
                (1., 24., 0., 76., 8., 28.),
                (35., 52., 0., 80., 4.5, 23.),
                (66., 109., 0., 95., -0.5, 29.),
            ],
        ),
        _ => (&[], &[]),
    }
}

pub(super) fn grade(
    out: &mut Vec<GroundFeature>,
    site: &Placed,
    mut base: GroundFeature,
    f: &Field,
    wet: Wet,
) {
    let (hills, channels) = valley(&site.entry.id);
    let GroundShape::Pad {
        yaw_rad,
        half_width_m,
        shoulder_m,
    } = base.shape
    else {
        return;
    };
    // A Bank is lit with the landscape and evaluated before the carved
    // channels. Building pads would flatten everything again at the end.
    base.shape = GroundShape::Bank {
        yaw_rad,
        half_width_m,
        shoulder_m,
    };
    out.push(base);
    for &(x, z, rise, radius) in hills {
        let at = site.point(x, z);
        if let Some(r) = dry_radius(f, at, radius, wet) {
            out.push(GroundFeature::knob(
                at.as_vec2().to_array(),
                r as f32,
                base.elevation_m + rise,
            ));
        }
    }
    for &(a, b, z, half_width_m, floor, shoulder_m) in channels {
        // Longitudinal cuts for the stream, transverse ones for broad shelves.
        let along = ((b - a) * 0.5) as f32;
        let (half_span_m, radius, angle) = if along > half_width_m {
            (along, half_width_m, yaw_rad)
        } else {
            (half_width_m, along, yaw_rad + std::f32::consts::FRAC_PI_2)
        };
        out.push(GroundFeature {
            centre: site.point((a + b) * 0.5, z).as_vec2().to_array(),
            half_span_m,
            elevation_m: base.elevation_m + floor,
            shape: GroundShape::Bed {
                yaw_rad: angle,
                half_width_m: radius,
                shoulder_m,
            },
        });
    }
}
