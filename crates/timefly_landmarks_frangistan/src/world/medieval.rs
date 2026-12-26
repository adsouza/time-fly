//! Monuments of the medieval stops (1200, 1350 and 1450 CE): Timur's mosque and tomb in
//! Samarkand, Mansa Musa's mosque in Timbuktu, the coral Great Mosque of Kilwa and the
//! Mustansiriya college on the Tigris. Builder's sizes from the sources in `landmarks.json`;
//! the plans are schematic.
use super::*;
use castles::GOLD;

const LAPIS: Colour = [33, 66, 122];
const TURQUOISE: Colour = [46, 160, 170];
/// Timurid buff brick.
const BUFF: Colour = [196, 160, 112];
/// Sahelian mud plaster.
const MUD: Colour = [176, 132, 88];
/// Lime-plastered coral rag.
const CORAL: Colour = [208, 198, 176];
/// Baghdad's yellow baked brick.
const YELLOW_BRICK: Colour = [194, 160, 110];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "bibi-khanym" => bibi_khanym(s),
        "gur-e-amir" => gur_e_amir(s),
        "djinguereber" => djinguereber(s),
        "kilwa-great-mosque" => kilwa(s),
        "mustansiriya" => mustansiriya(s),
        _ => return None,
    }
    Some(())
}

/// A ribbed melon dome from its springing `y`, widest just above it.
fn melon(s: &mut Site, c: Colour, p: [f32; 2], y: f32, r: f32, h: f32) {
    let profile = [
        (r * 0.86, y),
        (r, y + h * 0.28),
        (r * 0.94, y + h * 0.52),
        (r * 0.68, y + h * 0.76),
        (r * 0.26, y + h * 0.93),
        (0., y + h),
    ];
    s.turn(c, p, &profile);
    if s.near() {
        let n = s.steps(32, 16, 8);
        for i in 0..n {
            let rib = profile.map(|(rr, yy)| point(Vec2::from(p) + radial(i, n) * rr * 1.02, yy));
            for pair in rib.windows(2) {
                s.rod(TURQUOISE, pair[0], pair[1], 0.22);
            }
        }
    }
    s.roundel(GOLD, p, &[(0.3, y + h), (0., y + h + 1.6)]);
}

/// A pishtak: an arched portal screen `w` wide, `d` deep and `h` high whose arch opens towards
/// `front` (+1 or −1 along z). `arch` is false once the arch has fallen.
pub(super) fn pishtak(s: &mut Site, [x, z]: [f32; 2], [w, d, h]: [f32; 3], front: f32, arch: bool) {
    let pier = w * 0.24;
    let gap = w - 2. * pier;
    for side in [-1., 1.] {
        s.block(BUFF, [x + side * (w - pier) * 0.5, z, pier, d], 0., h);
        s.block(
            LAPIS,
            [
                x + side * (gap * 0.5 + 0.4),
                z + front * (d * 0.5 + 0.05),
                0.8,
                0.1,
            ],
            1.,
            h * 0.95,
        );
    }
    s.block(
        BUFF,
        [x, z - front * d * 0.3, gap, d * 0.4],
        0.,
        h * if arch { 1. } else { 0.55 },
    );
    if arch {
        s.block(BUFF, [x, z + front * d * 0.2, gap, d * 0.6], h * 0.74, h);
        s.block(
            TURQUOISE,
            [x, z + front * (d * 0.5 + 0.05), w, 0.1],
            h * 0.92,
            h,
        );
    }
}

/// A tapering tower with glazed bands.
fn timurid_minaret(s: &mut Site, p: [f32; 2], r: f32, top: f32) {
    s.turn(
        BUFF,
        p,
        &[
            (r, 0.),
            (r * 0.7, top - 1.5),
            (r * 0.95, top - 0.8),
            (r * 0.9, top),
        ],
    );
    if s.near() {
        for k in [0.3, 0.55, 0.8] {
            let y = top * k;
            let rr = r * (1. - 0.3 * k) + 0.05;
            s.roundel(TURQUOISE, p, &[(rr, y), (rr, y + 1.2)]);
        }
    }
}

/// Bibi-Khanym, 1399–1404: a court 78 × 64 m inside galleries on 400 marble columns, the 35 m
/// parade portal at the north-east end and the dome over the mihrab opposite, about 40 m high,
/// with two smaller domed halls facing across the court. Model z runs from the portal (−z) to
/// the sanctuary (+z), 167 m by 109 m.
fn bibi_khanym(s: &mut Site) {
    let phase = s.phase.unwrap_or("timurid");
    let galleries = phase == "timurid";
    let ruin = phase == "ruin";
    s.block(PALE, [0., 0., 109., 167.], 0., 0.6);
    // Outer walls, each long side broken by the side halls.
    for side in [-1., 1.] {
        s.block(
            BUFF,
            [side * 53., 0., 3., 160.],
            0.,
            if galleries { 9. } else { 4. },
        );
        s.block(
            BUFF,
            [side * 30., -81.5, 48., 4.],
            0.,
            if galleries { 9. } else { 4. },
        );
    }
    if galleries {
        // Covered galleries round the court: roofs on columns, open beneath.
        for side in [-1., 1.] {
            s.block(BUFF, [side * 42.5, 4., 19., 128.], 7.2, 8.4);
            for z in -6..=6 {
                s.block(PALE, [side * 33.6, z as f32 * 9.8 + 4., 1., 1.], 0.6, 7.2);
            }
        }
        s.block(BUFF, [0., -48., 66., 14.], 7.2, 8.4);
        for x in -3..=3 {
            s.block(PALE, [x as f32 * 9.5, -41.5, 1., 1.], 0.6, 7.2);
        }
    }
    // Parade portal and its unfinished flanking towers.
    pishtak(s, [0., -79.], [46., 12., 35.], -1., !ruin);
    for x in [-26., 26.] {
        timurid_minaret(s, [x, -79.], 4.2, if ruin { 24. } else { 34. });
    }
    // The sanctuary: a cube, its own pishtak towards the court, a drum and the great dome.
    s.block(BUFF, [0., 62., 44., 38.], 0., 24.);
    pishtak(s, [0., 40.], [40., 8., 38.], -1., !ruin);
    s.turn(LAPIS, [0., 64.], &[(14., 24.), (14., 29.)]);
    if ruin {
        // The dome broke open above its haunch.
        s.turn(
            TURQUOISE,
            [0., 64.],
            &[(14., 29.), (15.5, 33.), (14.5, 36.)],
        );
    } else {
        melon(s, TURQUOISE, [0., 64.], 29., 16., 13.);
    }
    // The two smaller domed halls across the court.
    for side in [-1., 1.] {
        let x = side * 38.;
        s.block(BUFF, [x, 4., 22., 24.], 0., 16.);
        pishtak(s, [side * 26., 4.], [18., 4., 20.], 0., !ruin);
        s.turn(LAPIS, [x + side * 2., 4.], &[(8., 16.), (8., 19.)]);
        if !ruin || side > 0. {
            melon(s, TURQUOISE, [x + side * 2., 4.], 19., 9., 9.);
        }
    }
    // The four corner minarets.
    for x in [-52., 52.] {
        for z in [-80., 80.] {
            timurid_minaret(s, [x, z], 2.6, if ruin { 12. } else { 30. });
        }
    }
}

/// Gur-e-Amir, 1403–1404: an octagonal tomb under a fluted dome 15 m across on a tall drum, at
/// the south end of a walled court about 68 × 47 m with minarets at its corners, Muhammad
/// Sultan's madrasa and khanqah facing across the court and the gate to the north. Model −z is
/// north.
fn gur_e_amir(s: &mut Site) {
    let complex = s.phase.unwrap_or("timurid") == "timurid";
    let c = [0., 18.];
    s.block(PALE, [0., 0., 48., 70.], 0., 0.6);
    let octagon: Vec<Vec2> = (0..8)
        .map(|i| Vec2::from(c) + Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.) * 11.)
        .collect();
    s.polygon(BUFF, &octagon, 0., 16.);
    s.turn(LAPIS, c, &[(6.6, 16.), (6.6, 25.), (7., 26.)]);
    melon(s, TURQUOISE, c, 26., 7.8, 10.);
    pishtak(s, [0., 6.], [14., 4., 21.], -1., true);
    // The court's walls, gate to the north.
    for side in [-1., 1.] {
        s.block(BUFF, [side * 23., -2., 2., 64.], 0., 5.);
        s.block(BUFF, [side * 14.5, -34., 17., 2.], 0., 5.);
    }
    s.block(BUFF, [0., 30., 44., 2.], 0., 5.);
    pishtak(s, [0., -33.], [12., 3., 14.], -1., true);
    for (x, z) in [(-22., -33.), (22., -33.), (-22., 29.), (22., 29.)] {
        let standing = complex || z < 0.;
        timurid_minaret(s, [x, z], 1.8, if standing { 24. } else { 8. });
    }
    if complex {
        for side in [-1., 1.] {
            s.block(BUFF, [side * 15., -16., 12., 22.], 0., 9.);
        }
        s.turn(LAPIS, [15., -16.], &[(4.5, 9.), (4.5, 11.)]);
        s.dome_on(TURQUOISE, [15., -16.], 11., 4.5, 4.5);
    }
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

/// The Mustansiriya, opened 6 April 1233: a two-storey college about 106 × 50 m round a long
/// court, its portal on the north-east front and its river front on the Tigris, an iwan rising
/// in the middle of each short side. Model x runs along the river, −z towards the street.
fn mustansiriya(s: &mut Site) {
    let decayed = s.phase == Some("decayed");
    s.block(PALE, [0., 0., 106., 50.], 0., 0.6);
    let top = if decayed { 6. } else { 11. };
    for side in [-1., 1.] {
        // Long ranges, the river side whole, the street side upper storey lost in decay.
        let h = if side > 0. { 11. } else { top };
        s.block(YELLOW_BRICK, [0., side * 19., 106., 12.], 0., h);
        // Short ranges and their iwans.
        s.block(YELLOW_BRICK, [side * 42., 0., 22., 26.], 0., top);
        s.block(
            YELLOW_BRICK,
            [side * 33., 0., 4., 14.],
            0.,
            if decayed { 10. } else { 14. },
        );
        s.block(DARK, [side * 30.95, 0., 0.1, 8.], 0.6, 9.);
    }
    // The street portal and the prayer hall's portal opposite it across the court.
    s.block(
        YELLOW_BRICK,
        [0., -25.5, 16., 2.],
        0.,
        if decayed { 9. } else { 15. },
    );
    s.block(DARK, [0., -26.55, 5., 0.1], 0.6, 6.);
    s.block(YELLOW_BRICK, [0., 13.5, 16., 1.], 0., 13.);
    if s.near() {
        // Two storeys of arches on the court's long faces.
        for side in [-1., 1.] {
            for i in -5..=5 {
                let x = i as f32 * 5.2;
                s.block(DARK, [x, side * 12.95, 3., 0.1], 1., 4.6);
                if side > 0. || !decayed {
                    s.block(DARK, [x, side * 12.95, 3., 0.1], 6.2, 9.8);
                }
            }
        }
    }
}
