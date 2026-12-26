//! Çatalhöyük (Konya plain) monuments (ranks 1097–1098): the East Mound's packed mud-brick
//! houses, entered through their roofs, growing into a 20 m tell, with the excavation shelters
//! of today, and the Chalcolithic West Mound.
use super::*;

const MUD_BRICK: Colour = [176, 150, 112];
const MUD_DARK: Colour = [138, 114, 84];
const PLASTER: Colour = [222, 212, 190];
const TELL: Colour = [168, 150, 112];
const PLAIN: Colour = [154, 146, 104];
const SHELTER: Colour = [200, 200, 196];
const TIMBER: Colour = [104, 80, 56];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "catalhoyuk-east-mound" => east_mound(s),
        "catalhoyuk-west-mound" => west_mound(s),
        _ => return None,
    }
    Some(())
}

/// Houses packed wall to wall over a mound's top: no streets, entered by ladders through
/// their roofs, their roofs at slightly different heights.
fn houses(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32, n: usize) {
    let (dx, dz) = (l / n as f32, w / n as f32);
    for i in 0..n {
        for j in 0..n {
            let hx = x - l * 0.5 + dx * (i as f32 + 0.5);
            let hz = z - w * 0.5 + dz * (j as f32 + 0.5);
            let rise = 2.6 + ((i * 7 + j * 3) % 4) as f32 * 0.3;
            let c = if (i + j) % 2 == 0 { MUD_BRICK } else { PLASTER };
            s.block(c, [hx, hz, dx - 0.2, dz - 0.2], y, y + rise);
            if s.full() && (i + j) % 3 == 0 {
                s.block(TIMBER, [hx, hz, 0.5, 0.5], y + rise, y + rise + 1.0);
            }
        }
    }
}

fn east_mound(s: &mut Site) {
    // The mound runs long north-west to south-east across the old course of the Çarşamba.
    s.block(PLAIN, [0., 0., 450., 280.], 0., 0.6);
    let mound = match s.phase {
        Some("early") => 4.,
        Some("middle") => 11.,
        _ => 20.,
    };
    s.taper(TELL, [0., 0., 440., 270.], 0.6, mound, [300., 170.]);
    match s.phase {
        Some("early") | Some("middle") => {
            let n = s.steps(14, 7, 3);
            houses(s, [0., 0., 280., 150.], mound, n);
        }
        Some("shelters") => {
            // The South and North shelters over the excavation areas.
            s.with_finish(Finish::Stone, |s| {
                s.block(MUD_DARK, [-30., 30., 36., 36.], mound - 2., mound);
                s.block(MUD_DARK, [50., -20., 30., 30.], mound - 2., mound);
            });
            s.block(SHELTER, [-30., 30., 44., 44.], mound + 5., mound + 6.);
            s.block(SHELTER, [50., -20., 38., 38.], mound + 5., mound + 6.);
            if s.near() {
                for (x, z) in [(-51., 9.), (-9., 9.), (-51., 51.), (-9., 51.)] {
                    s.block(TIMBER, [x, z, 0.6, 0.6], mound, mound + 5.);
                }
            }
        }
        _ => {}
    }
}

fn west_mound(s: &mut Site) {
    s.block(PLAIN, [0., 0., 280., 280.], 0., 0.6);
    let mound = if matches!(s.phase, Some("mound")) {
        7.5
    } else {
        5.
    };
    s.taper(TELL, [0., 0., 270., 270.], 0.6, mound, [180., 180.]);
    if !matches!(s.phase, Some("mound")) {
        let n = s.steps(10, 5, 2);
        houses(s, [0., 0., 170., 170.], mound, n);
    }
}
