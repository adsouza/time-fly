//! Wynn (2005) and Encore (2008): two crescents of bronze glass, banded in cream at every floor
//! (<https://en.wikipedia.org/wiki/Wynn_Las_Vegas>,
//! <https://en.wikipedia.org/wiki/Encore_Las_Vegas>).
use super::plans::Plan;
use super::*;

const BRONZE: Colour = [112, 72, 48];
/// Bronze that isn't glass.
const COPING: Colour = [104, 70, 50];
const STRIPE: Colour = [206, 180, 146];
const PINE: Colour = [52, 80, 50];
const LAWN: Colour = [74, 104, 58];
const POOL: Colour = [28, 96, 104];

/// A crescent on its outline: a stripe between every two floors, and a taller crown.
fn crescent(s: &mut Site, ring: &[Vec2], top: f32) {
    let crown = top - 8.;
    let floors = s.steps(48, 24, 12);
    let step = (crown - 10.) / floors as f32;
    s.with_finish(Finish::Glass, |s| s.raised(BRONZE, ring, [0., crown]));
    for i in 0..floors {
        let y = 10. + step * i as f32;
        s.band_on(STRIPE, ring, [y, y + 0.24 * step], 0.25);
    }
    s.raised(COPING, ring, [crown, top]);
    s.band_on(STRIPE, ring, [crown, crown + 1.4], 0.7);
    s.band_on(STRIPE, ring, [top - 1.2, top], 0.7);
}

pub(super) fn wynn(s: &mut Site) {
    crescent(s, &Plan::of("wynn").ring("tower"), 187.);
    for [x, z, w, d] in [[52., -10., 70., 150.], [-58., 40., 44., 90.]] {
        s.masonry(STRIPE, [x, z, w, d], 0., 15.);
        s.block(COPING, [x, z, w + 1.4, d + 1.4], 14.4, 16.);
    }
    // The wooded hill between the towers and the boulevard, and the lake behind it.
    let hill = [-66., -50.];
    s.turn(LAWN, hill, &[(26., 0.), (21., 9.), (12., 17.), (0., 21.)]);
    if s.near() {
        for i in 0..s.steps(46, 22, 0) {
            let a = i as f32 * 2.399_963;
            let r = 23. * ((i as f32 + 0.5) / 46.).sqrt();
            let p = Vec2::from(hill) + Vec2::from_angle(a) * r;
            let y = 21. * (1. - r / 27.);
            s.turn(
                PINE,
                [p.x, p.y],
                &[(0.3, y - 3.), (2.4, y + 2.), (1.7, y + 6.), (0., y + 11.)],
            );
        }
    }
    let lake = (0..20)
        .map(|i| Vec2::new(-33., -78.) + radial(i, 20) * Vec2::new(11., 15.))
        .collect::<Vec<_>>();
    s.lake_on(POOL, &lake, 0.62);
}

pub(super) fn encore(s: &mut Site) {
    crescent(s, &Plan::of("encore").ring("tower"), 192.);
    s.masonry(STRIPE, [-32., 34., 76., 46.], 0., 14.);
    s.block(COPING, [-32., 34., 77.4, 47.4], 13.4, 15.);
}
