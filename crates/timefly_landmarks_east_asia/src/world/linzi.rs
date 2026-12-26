//! Historic Linzi monuments of the Qi capital (ranks 1075–1076): the Huangong terrace palace
//! in the Small City and the Jixia Academy outside its west gate.
use super::*;

const RAMMED_EARTH: Colour = [170, 142, 100];
const EARTH_DARK: Colour = [132, 108, 76];
const TIMBER: Colour = [126, 58, 42];
const ROOF_TILE: Colour = [86, 84, 80];
const LOESS: Colour = [184, 162, 120];
const GRASS: Colour = [118, 128, 78];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "linzi-huangongtai" => huangongtai(s),
        "linzi-jixia-academy" => jixia_academy(s),
        _ => return None,
    }
    Some(())
}

/// A tiled hall: walls of plastered rammed earth, red columns, a hipped tile roof.
fn hall(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32, h: f32) {
    s.block(EARTH_DARK, [x, z, l - 2., w - 2.], y, y + h);
    s.with_finish(Finish::Timber, |s| {
        if s.near() {
            s.colonnade(TIMBER, [x, z - (w * 0.5 - 0.8), l - 1.], y, y + h, 8, 0.6);
            s.colonnade(TIMBER, [x, z + (w * 0.5 - 0.8), l - 1.], y, y + h, 8, 0.6);
        }
    });
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(
            ROOF_TILE,
            [x, z, l + 1., w + 1.],
            y + h,
            y + h + w * 0.35,
            [l * 0.6, 0.6],
        )
    });
}

fn huangongtai(s: &mut Site) {
    s.block(LOESS, [0., 0., 106., 94.], 0., 0.6);
    match s.phase {
        Some("ruin") => {
            // The eroded platform, still 14 m high, grassed over.
            s.taper(RAMMED_EARTH, [0., 0., 86., 70.], 0.6, 12., [40., 30.]);
            s.taper(GRASS, [0., 0., 40., 30.], 12., 14., [24., 18.]);
        }
        _ => {
            // Stepped rammed-earth terrace carrying the hall of the Qi kings.
            s.taper(RAMMED_EARTH, [0., 0., 86., 70.], 0.6, 7., [74., 58.]);
            s.taper(RAMMED_EARTH, [0., 0., 70., 54.], 7., 14., [56., 40.]);
            hall(s, [0., 0., 44., 26.], 14., 6.5);
            s.stairs([0., -42., 10., 16.], 0.6, 7.);
            for (x, z) in [(-40., -38.), (40., -38.)] {
                hall(s, [x, z, 16., 10.], 0.6, 4.);
            }
        }
    }
}

fn jixia_academy(s: &mut Site) {
    s.block(LOESS, [0., 0., 156., 116.], 0., 0.6);
    let courts: [(f32, f32, f32, f32); 4] = [
        (-40., -26., 56., 40.),
        (30., -26., 56., 40.),
        (-40., 30., 56., 40.),
        (30., 30., 56., 40.),
    ];
    match s.phase {
        Some("ruin") => {
            for &(x, z, l, w) in &courts {
                s.block(EARTH_DARK, [x, z, l * 0.6, w * 0.4], 0.6, 1.4);
            }
        }
        _ => {
            // Lecture halls and lodgings round courts, granted to the scholars by King Xuan.
            for &(x, z, l, w) in &courts {
                s.block(RAMMED_EARTH, [x, z, l, w], 0.6, 1.2);
                hall(s, [x, z - w * 0.25, l * 0.7, w * 0.3], 1.2, 4.2);
                hall(s, [x, z + w * 0.3, l * 0.5, w * 0.22], 1.2, 3.6);
            }
        }
    }
}
