//! Medieval African mosques: Djinguereber in Timbuktu and the Great Mosque of Kilwa.
use super::*;

/// Sahelian mud plaster.
const MUD: Colour = [176, 132, 88];
/// Lime-plastered coral rag.
const CORAL: Colour = [208, 198, 176];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "djinguereber" => djinguereber(s),
        "kilwa-great-mosque" => kilwa(s),
        _ => return None,
    }
    Some(())
}

/// Djinguereber, built for Mansa Musa in 1327 and rebuilt from 1570: a roofed prayer hall of 25
/// rows of earthen piers facing east, open courts behind, and a tapering minaret bristling with
/// palm-wood beams. Model +x is east, −z north; about 58 × 70 m.
fn djinguereber(s: &mut Site) {
    s.block(MUD, [0., 0., 58., 70.], 0., 0.6);
    // Perimeter walls with buttress pilasters.
    for side in [-1., 1.] {
        s.block(
            MUD,
            [side * 28., 0., 2., 70.],
            0.,
            if side > 0. { 5.5 } else { 4.5 },
        );
        s.block(MUD, [0., side * 34., 54., 2.], 0., 4.5);
        if s.near() {
            for i in -7..=7 {
                s.taper(
                    MUD,
                    [i as f32 * 3.6, side * 35.3, 1.4, 1.2],
                    0.,
                    4.8,
                    [0.6, 0.6],
                );
            }
        }
    }
    // The prayer hall roof over the eastern half, on rows of piers.
    s.block(MUD, [13.5, 0., 27., 66.], 3.6, 4.6);
    let rows = s.steps(12, 6, 3);
    for i in 0..rows {
        let z = -30. + 60. * i as f32 / (rows - 1) as f32;
        for x in [2., 9., 16., 23.] {
            s.block(MUD, [x, z, 1.4, 1.4], 0.6, 3.6);
        }
    }
    // The mihrab tower on the east wall and the minaret to the north-east.
    s.taper(MUD, [28., 0., 4., 7.], 0., 9., [2., 3.5]);
    let (x, z, h) = (19., -27., 16.);
    s.taper(MUD, [x, z, 9., 9.], 4.6, h, [3.4, 3.4]);
    s.taper(MUD, [x, z, 3., 3.], h, h + 1.6, [0.6, 0.6]);
    if s.near() {
        for k in 0..6 {
            let t = k as f32 / 6.;
            let y = 6. + t * (h - 6.);
            let r = 5.4 - t * 2.9;
            for d in [-0.5, 0., 0.5] {
                s.rod(
                    DARK,
                    Vec3::new(x - r, y, z + r * d),
                    Vec3::new(x + r, y, z + r * d),
                    0.14,
                );
                s.rod(
                    DARK,
                    Vec3::new(x + r * d, y, z - r),
                    Vec3::new(x + r * d, y, z + r),
                    0.14,
                );
            }
        }
    }
}

/// The Great Mosque of Kilwa: a flat-roofed hall of 16 bays on nine pillars, about 16 × 12 m
/// (11th–12th centuries); al-Hasan ibn Sulaiman's extension south to the Great Dome over a room
/// about 4 m square (early 14th century, seen by Ibn Battuta in 1331); the collapse after 1333
/// that left only that dome; the southern hall of 30 bays under small domes and barrel vaults
/// (1421–1442); and the ruin once the northern roof fell in the 18th century. Model +x is east,
/// −z north towards the qibla.
fn kilwa(s: &mut Site) {
    let phase = s.phase.unwrap_or("hall");
    let north_roof = phase != "abandoned";
    let extension = phase == "great-dome";
    let domes = matches!(phase, "domes" | "abandoned");
    let great_dome = phase != "hall";
    s.block(CORAL, [0., 0., 22., 38.], 0., 0.6);
    // The northern hall, 16 bays round nine pillars.
    for side in [-1., 1.] {
        s.block(CORAL, [side * 8., -12., 0.8, 12.], 0., 4.2);
        s.block(CORAL, [0., -12. + side * 6., 16.8, 0.8], 0., 4.2);
    }
    for i in -1..=1 {
        for j in -1..=1 {
            let h = if north_roof { 3.8 } else { 1.4 };
            s.block(
                CORAL,
                [i as f32 * 4., -12. + j as f32 * 3., 0.5, 0.5],
                0.6,
                h,
            );
        }
    }
    if north_roof {
        s.block(PALE, [0., -12., 16.8, 12.8], 3.8, 4.3);
    }
    if extension || domes {
        // The southern walls.
        for side in [-1., 1.] {
            s.block(CORAL, [side * 9., 7., 0.8, 26.], 0., 4.2);
        }
        s.block(CORAL, [0., 19.6, 18.8, 0.8], 0., 4.2);
    }
    if extension {
        // The vaulted corridor towards the Great Dome.
        s.block(CORAL, [2., 8., 3.4, 20.], 0.6, 3.8);
    }
    if domes {
        // Five aisles of six bays: domes over the outer and central bays, barrel vaults between.
        let n = s.steps(6, 3, 2);
        for i in 0..5 {
            let x = -6.8 + 3.4 * i as f32;
            for j in 0..n {
                let z = -5.5 + 21. * (j as f32 + 0.5) / n as f32;
                s.block(CORAL, [x - 1.5, z, 0.45, 0.45], 0.6, 3.4);
                if i % 2 == 0 {
                    s.dome_on(PALE, [x, z], 3.4, 1.4, 1.1);
                } else {
                    s.block(PALE, [x, z, 3., 21. / n as f32], 3.4, 4.2);
                }
            }
        }
    }
    if great_dome {
        s.block(CORAL, [6., 15., 5., 5.], 0., 5.);
        s.dome_on(PALE, [6., 15.], 5., 2.4, 2.4);
    }
}
