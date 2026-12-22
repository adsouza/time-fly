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
                (-262., 0., 34., 95.),
                (-194., 72., 37., 161.),
                (-71., 90., 46., 188.),
                (58., 67., 26., 133.),
                (180., 99., 45., 167.),
                (-124., -81., 24., 153.),
                (-3., -99., 34., 164.),
                (131., -79., 21., 135.),
                (247., 48., 19., 89.),
                (230., -42., 17., 78.),
            ],
            &[
                (-241., -211., -1., 12., 21., 13.),
                (-208., -202., 0., 10., 15., 11.),
                (-196., -145., 2., 12., 7.9, 24.),
                (-129., -66., -2., 11., 6.4, 61.),
                (-44., -7., 0., 12., 4.5, 55.),
                (7., 53., 5., 11., 3.3, 57.),
                (76., 113., -3., 11., 1.9, 57.),
                (148., 211., 2., 12., -0.25, 60.),
                (217., 245., 5., 11., -0.45, 20.),
                (246., 259., -4., 10., -0.45, 17.),
            ],
        ),
        "huanglong" => (
            &[
                (-129., 7., 25., 60.),
                (-56., 0., 17., 153.),
                (-118., -60., 23., 156.),
                (-65., 110., 22., 143.),
                (18., -94., 12., 125.),
                (81., 80., 7., 105.),
            ],
            &[
                (-115., -85., 6., 12., 14.2, 12.),
                (-87., -28., 0., 54., 10.4, 16.),
                (-23., 15., 0., 64., 6., 32.),
                (20., 50., 0., 58., 2.7, 28.),
                (64., 88., 5., 36., -0.4, 27.),
                (89., 126., 2., 12., -0.4, 22.),
            ],
        ),
        "pamukkale" => (
            &[
                (-135., 6., 41., 72.),
                (-72., 0., 32., 183.),
                (-135., -76., 35., 193.),
                (-126., 82., 36., 178.),
                (-5., 119., 12., 142.),
                (31., -92., 8., 138.),
            ],
            &[
                (-122., -94., 4., 11., 29., 13.),
                (-94., -56., 0., 72., 24., 16.),
                (-46., -26., 0., 86., 19., 32.),
                (-15., 2., 0., 80., 13., 31.),
                (13., 26., 0., 76., 8., 32.),
                (40., 54., 5., 64., 4., 27.),
                (65., 94., 0., 49., -0.5, 28.),
                (94., 133., 0., 16., -0.4, 25.),
            ],
        ),
        "plitvice" => (
            &[
                (-259., -29., 41., 146.),
                (-217., 59., 45., 152.),
                (-158., -11., 38., 139.),
                (-59., 0., 31., 128.),
                (-100., -70., 38., 146.),
                (-76., 67., 39., 154.),
                (51., -86., 24., 130.),
                (78., 86., 19., 138.),
            ],
            &[
                (-281., -229., -5., 37., 28., 18.),
                (-229., -172., 5., 42., 28., 19.),
                (-171., -111., -4., 32., 27., 28.),
                (-109., -22., 0., 32., 21., 38.),
                (-13., -4., 0., 31., 16., 24.),
                (7., 17., 0., 28., 1., 14.),
                (18., 52., -2., 25., -0.5, 17.),
                (58., 115., -5., 21., -0.5, 27.),
                (115., 151., 1., 15., -0.4, 23.),
                (154., 176., -9., 12., -0.4, 17.),
            ],
        ),
        "pink-terrace" => (
            &[
                (-95., -6., 37., 58.),
                (-37., 0., 28., 114.),
                (-75., 27., 35., 129.),
                (-31., -78., 21., 118.),
                (9., 69., 13., 114.),
            ],
            &[
                (-85., -60., -4., 13., 25.8, 14.),
                (-61., -35., -2., 26., 20., 14.),
                (-23., -12., 0., 32., 15., 20.),
                (-4., 6., 0., 38., 9., 17.),
                (15., 26., 0., 43., 5., 16.),
                (38., 110., 0., 57., -0.5, 18.),
            ],
        ),
        "white-terrace" => (
            &[
                (-155., 0., 43., 73.),
                (-66., 0., 32., 170.),
                (-136., -46., 42., 172.),
                (-71., 92., 32., 161.),
                (-23., -110., 21., 151.),
                (51., 130., 10., 110.),
            ],
            &[
                (-146., -106., 1., 17., 30.6, 14.),
                (-111., -69., 0., 43., 24., 17.),
                (-56., -42., 6., 59., 19., 25.),
                (-31., -13., 8., 68., 14., 24.),
                (1., 24., 0., 76., 8., 28.),
                (35., 52., 0., 80., 4.5, 23.),
                (66., 169., 0., 97., -0.5, 29.),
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Each terraced spring's channel runs downhill in one line from its head pool to its foot:
    /// every cut starts where or after the one above it starts, ends past it and lies no higher,
    /// with a hill on both sides of the run.
    #[test]
    fn a_valleys_channels_step_down_in_order() {
        for id in [
            "millpu",
            "huanglong",
            "pamukkale",
            "plitvice",
            "pink-terrace",
            "white-terrace",
        ] {
            let (hills, channels) = valley(id);
            assert!(hills.len() >= 5 && channels.len() >= 5, "{id}");
            for &(start, end, across, half, _, shoulder) in channels {
                assert!(start < end && end - start < 150.0, "{id}: {start} to {end}");
                assert!(across.abs() < 10.0 && half > 0.0 && shoulder > 0.0, "{id}");
            }
            for w in channels.windows(2) {
                assert!(w[1].0 > w[0].0 - 1e-9 || w[1].1 > w[0].1, "{id}: {w:?}");
                assert!(w[1].1 > w[0].1, "{id}: {w:?}");
                assert!(w[1].0 - w[0].1 < 40.0, "{id}: a gap between {w:?}");
                assert!(w[1].4 <= w[0].4 || w[1].4 < 0.0, "{id}: {w:?} climbs");
            }
            for side in [-1.0, 1.0] {
                assert!(hills.iter().any(|h| h.1 * side > 40.0), "{id}");
            }
            // The hills stand behind and beside the head, the highest ground upstream.
            assert!(hills.iter().any(|h| h.0 < -90.0), "{id}");
        }
        assert!(valley("elsewhere").0.is_empty());
    }
}
