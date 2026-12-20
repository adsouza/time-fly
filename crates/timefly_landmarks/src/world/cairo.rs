//! Historic Cairo monuments (ranks 948–957):
//! Citadel of Saladin & Mosque of Muhammad Ali, Mosque-Madrasa of Sultan Hassan & Al-Rifa'i,
//! Al-Azhar Mosque, Qalawun Complex / Bayn al-Qasrayn, Bab al-Futuh & Al-Hakim Mosque,
//! Bab Zuwayla & Al-Mu'ayyad Mosque, Mosque of Amr ibn al-As, Babylon Fortress & Hanging Church,
//! Northern Cemetery (Sultan Qaytbay & Faraj ibn Barquq), and the Egyptian Museum at Tahrir.
use super::*;

const LIME_CREAM: Colour = [214, 198, 166];
const LIME_WARM: Colour = [196, 174, 138];
const LIME_DARK: Colour = [164, 142, 110];
const ABLAQ_OCHRE: Colour = [178, 132, 86];
const ABLAQ_DARK: Colour = [98, 72, 54];
const ALABASTER: Colour = [228, 222, 206];
const BRICK_ROMAN: Colour = [168, 96, 68];
const BRICK_PINK: Colour = [196, 128, 108];
const DOME_LEAD: Colour = [128, 136, 142];
const DOME_STONE: Colour = [198, 182, 148];
const DOME_GOLD: Colour = [198, 164, 76];
const WHITE_PLASTER: Colour = [234, 228, 214];
const TIMBER_DARK: Colour = [96, 68, 44];
const LAWN_GREEN: Colour = [78, 118, 62];
const POOL_TEAL: Colour = [44, 132, 146];
const SHADOW_ARCH: Colour = [96, 80, 62];

const PAD_Y: f32 = 0.65;

fn finish_of(c: Colour) -> Finish {
    match c {
        LIME_CREAM | LIME_WARM | LIME_DARK | ABLAQ_OCHRE | ABLAQ_DARK | ALABASTER | DOME_STONE => {
            Finish::Stone
        }
        BRICK_ROMAN | BRICK_PINK => Finish::Brick,
        WHITE_PLASTER => Finish::Whitewash,
        TIMBER_DARK => Finish::Timber,
        DOME_LEAD | DOME_GOLD => Finish::Matte,
        _ => Finish::Plaster,
    }
}

fn block_t(s: &mut Site, c: Colour, rect: [f32; 4], lo: f32, hi: f32) {
    s.with_finish(finish_of(c), |s| s.block(c, rect, lo, hi));
}

fn taper_t(s: &mut Site, c: Colour, rect: [f32; 4], lo: f32, hi: f32, cap: [f32; 2]) {
    s.with_finish(finish_of(c), |s| s.taper(c, rect, lo, hi, cap));
}

fn round_t(s: &mut Site, c: Colour, centre: [f32; 2], profile: &[(f32, f32)], sides: usize) {
    s.with_finish(finish_of(c), |s| {
        castles::round(&mut s.m, c, centre.into(), profile, sides);
    });
}

fn turn_t(s: &mut Site, c: Colour, centre: [f32; 2], profile: &[(f32, f32)]) {
    s.with_finish(finish_of(c), |s| s.turn(c, centre, profile));
}

fn ring_t(s: &mut Site, c: Colour, centre: [f32; 2], radii: [f32; 2], lo: f32, hi: f32) {
    s.with_finish(finish_of(c), |s| s.ring(c, centre.into(), radii, lo, hi));
}

/// Striped Cairene *ablaq* masonry wall (alternating ochre/cream limestone bands).
fn ablaq_wall(s: &mut Site, rect: [f32; 4], lo: f32, hi: f32, bands: usize) {
    let n = bands.max(1);
    let step = (hi - lo) / n as f32;
    for i in 0..n {
        let c = if i.is_multiple_of(2) {
            LIME_CREAM
        } else {
            ABLAQ_OCHRE
        };
        let y0 = lo + i as f32 * step;
        block_t(s, c, rect, y0, y0 + step);
    }
}

/// High-drum pointed Mamluk stone dome with finial.
fn mamluk_dome(s: &mut Site, c: Colour, centre: [f32; 2], radius: f32, base_y: f32, height: f32) {
    let drum_h = height * 0.28;
    round_t(
        s,
        LIME_CREAM,
        centre,
        &[
            (radius * 1.02, base_y),
            (radius * 1.02, base_y + drum_h),
            (radius * 0.94, base_y + drum_h + 0.6),
        ],
        16,
    );
    let d0 = base_y + drum_h;
    let dh = height * 0.62;
    turn_t(
        s,
        c,
        centre,
        &[
            (radius * 0.96, d0),
            (radius * 1.04, d0 + dh * 0.25),
            (radius * 0.92, d0 + dh * 0.56),
            (radius * 0.58, d0 + dh * 0.80),
            (radius * 0.22, d0 + dh * 0.95),
            (0.0, d0 + dh),
        ],
    );
    turn_t(
        s,
        DOME_GOLD,
        centre,
        &[
            (radius * 0.08, d0 + dh - 0.2),
            (radius * 0.14, d0 + dh + 0.8),
            (radius * 0.05, d0 + dh + 2.0),
            (0.0, d0 + dh + height * 0.14),
        ],
    );
}

/// Three-tiered Cairene Mamluk minaret (square base, octagonal shaft, lantern pavilion, mabkhara/bulb).
fn mamluk_minaret(s: &mut Site, centre: [f32; 2], base_y: f32, total_h: f32, width: f32) {
    let y1 = base_y + total_h * 0.34;
    let y2 = base_y + total_h * 0.68;
    let y3 = base_y + total_h * 0.84;
    let y4 = base_y + total_h;
    block_t(
        s,
        LIME_WARM,
        [centre[0], centre[1], width, width],
        base_y,
        y1,
    );
    block_t(
        s,
        ABLAQ_OCHRE,
        [centre[0], centre[1], width * 1.08, width * 1.08],
        y1 - 0.8,
        y1 + 0.5,
    );
    round_t(
        s,
        LIME_CREAM,
        centre,
        &[(width * 0.44, y1), (width * 0.38, y2)],
        8,
    );
    round_t(
        s,
        ABLAQ_OCHRE,
        centre,
        &[(width * 0.48, y2 - 0.7), (width * 0.48, y2 + 0.6)],
        8,
    );
    round_t(
        s,
        LIME_CREAM,
        centre,
        &[(width * 0.28, y2 + 0.4), (width * 0.26, y3)],
        8,
    );
    turn_t(
        s,
        DOME_STONE,
        centre,
        &[
            (width * 0.30, y3),
            (width * 0.34, y3 + (y4 - y3) * 0.30),
            (width * 0.16, y3 + (y4 - y3) * 0.68),
            (0.0, y4 - 1.2),
        ],
    );
    turn_t(
        s,
        DOME_GOLD,
        centre,
        &[(0.32, y4 - 1.4), (0.45, y4 - 0.8), (0.0, y4 + 0.6)],
    );
}

/// Slender Ottoman pencil minaret (as on the Mosque of Muhammad Ali).
fn ottoman_pencil_minaret(s: &mut Site, centre: [f32; 2], base_y: f32, total_h: f32, r: f32) {
    let y1 = base_y + total_h * 0.20;
    let y2 = base_y + total_h * 0.78;
    let y3 = base_y + total_h;
    block_t(
        s,
        ALABASTER,
        [centre[0], centre[1], r * 2.5, r * 2.5],
        base_y,
        y1,
    );
    round_t(s, ALABASTER, centre, &[(r * 1.12, y1), (r * 0.90, y2)], 12);
    for frac in [0.46_f32, 0.70] {
        let by = base_y + total_h * frac;
        ring_t(s, LIME_DARK, centre, [r * 0.9, r * 1.45], by, by + 1.1);
    }
    turn_t(
        s,
        DOME_LEAD,
        centre,
        &[
            (r * 0.96, y2),
            (r * 0.42, (y2 + y3) * 0.52),
            (0.0, y3 - 1.6),
        ],
    );
    turn_t(
        s,
        DOME_GOLD,
        centre,
        &[(0.28, y3 - 1.8), (0.42, y3 - 1.0), (0.0, y3 + 0.4)],
    );
}

/// Rounded Fatimid cut-stone gate tower flanking a recessed archway.
fn fatimid_gate_tower(s: &mut Site, centre: [f32; 2], r: f32, lo: f32, hi: f32) {
    round_t(
        s,
        LIME_WARM,
        centre,
        &[(r * 1.06, lo), (r * 1.02, lo + 3.0), (r * 0.96, hi)],
        12,
    );
    ring_t(
        s,
        LIME_DARK,
        centre,
        [r * 0.72, r * 1.08],
        hi - 1.8,
        hi + 1.0,
    );
}

/// Dispatches the ten historic Cairo landmarks from `world::fallback`.
pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "cairo-citadel" => cairo_citadel(s),
        "sultan-hassan-rifai" => sultan_hassan_rifai(s),
        "al-azhar-mosque" => al_azhar_mosque(s),
        "qalawun-bayn-al-qasrayn" => qalawun_bayn_al_qasrayn(s),
        "bab-al-futuh-al-hakim" => bab_al_futuh_al_hakim(s),
        "bab-zuwayla-muayyad" => bab_zuwayla_muayyad(s),
        "mosque-of-amr-fustat" => mosque_of_amr_fustat(s),
        "babylon-fortress-old-cairo" => babylon_fortress_old_cairo(s),
        "cairo-northern-cemetery-qaytbay" => cairo_northern_cemetery_qaytbay(s),
        "egyptian-museum-tahrir" => egyptian_museum_tahrir(s),
        _ => return None,
    }
    Some(())
}

/// Citadel of Saladin & Mosque of Muhammad Ali (footprint 240 × 220 m).
fn cairo_citadel(s: &mut Site) {
    let phase = s.phase.unwrap_or("ottoman");
    // Stepped Muqattam spur plinth and Ayyubid curtain walls (1176+).
    block_t(s, LIME_DARK, [0.0, 0.0, 224.0, 200.0], 0.0, 6.0);
    block_t(s, LIME_WARM, [0.0, 0.0, 210.0, 184.0], 6.0, 13.0);
    for (x, z, w, d) in [
        (0.0, -88.0, 206.0, 9.0),
        (0.0, 88.0, 206.0, 9.0),
        (-100.0, 0.0, 9.0, 178.0),
        (100.0, 0.0, 9.0, 178.0),
    ] {
        block_t(s, LIME_CREAM, [x, z, w, d], 12.0, 23.0);
    }
    for (x, z) in [(-98.0, -86.0), (98.0, -86.0), (-98.0, 86.0), (98.0, 86.0)] {
        fatimid_gate_tower(s, [x, z], 11.5, 6.0, 27.0);
    }
    if phase == "ayyubid" {
        block_t(s, LIME_WARM, [0.0, 10.0, 86.0, 62.0], 13.0, 24.0);
        return;
    }
    // 1318 Mamluk Mosque of Al-Nasir Muhammad (courtyard + green dome + two minarets).
    block_t(s, LIME_CREAM, [44.0, -28.0, 58.0, 54.0], 13.0, 22.0);
    block_t(s, SHADOW_ARCH, [44.0, -28.0, 32.0, 28.0], 19.5, 22.2);
    mamluk_dome(s, POOL_TEAL, [44.0, -44.0], 8.0, 22.0, 14.0);
    mamluk_minaret(s, [20.0, -10.0], 13.0, 38.0, 5.8);
    if phase == "mamluk" {
        return;
    }
    // 1848 Mosque of Muhammad Ali: soaring alabaster hall, great lead dome, 82 m twin pencil minarets.
    block_t(s, ALABASTER, [-24.0, 12.0, 66.0, 66.0], 13.0, 32.0);
    for (dx, dz) in [(-18.0, 12.0), (18.0, 12.0), (0.0, -6.0), (0.0, 30.0)] {
        round_t(
            s,
            DOME_LEAD,
            [-24.0 + dx, 12.0 + dz],
            &[(11.5, 31.0), (9.0, 38.0), (0.0, 42.5)],
            12,
        );
    }
    round_t(
        s,
        ALABASTER,
        [-24.0, 12.0],
        &[(14.2, 31.5), (14.2, 41.0)],
        16,
    );
    turn_t(
        s,
        DOME_LEAD,
        [-24.0, 12.0],
        &[
            (14.0, 41.0),
            (13.2, 48.0),
            (9.2, 56.0),
            (3.6, 61.5),
            (0.0, 63.5),
        ],
    );
    turn_t(
        s,
        DOME_GOLD,
        [-24.0, 12.0],
        &[(0.7, 63.0), (1.1, 64.5), (0.0, 68.5)],
    );
    // Twin Ottoman pencil minarets reaching ~95 m above the spur base (82 m above terrace).
    ottoman_pencil_minaret(s, [-52.0, -18.0], 13.0, 82.0, 2.8);
    ottoman_pencil_minaret(s, [4.0, -18.0], 13.0, 82.0, 2.8);
    // Forecourt west of the prayer hall.
    block_t(s, ALABASTER, [-24.0, -40.0, 56.0, 36.0], 13.0, 20.0);
    block_t(s, SHADOW_ARCH, [-24.0, -40.0, 40.0, 22.0], 18.0, 20.2);
}

/// Mosque-Madrasa of Sultan Hassan (1356) & Al-Rifa'i Mosque (1912) (footprint 210 × 150 m).
fn sultan_hassan_rifai(s: &mut Site) {
    let phase = s.phase.unwrap_or("both");
    // Sultan Hassan (south/west massive stone cruciform block).
    ablaq_wall(s, [-34.0, 0.0, 68.0, 126.0], 0.0, 34.0, 7);
    // Open cruciform sahn courtyard recessed inside the roof mass.
    block_t(s, SHADOW_ARCH, [-34.0, -8.0, 32.0, 34.0], 29.0, 34.2);
    // Monumental northeast pishtaq entrance portal.
    ablaq_wall(s, [-8.0, 56.0, 22.0, 16.0], 0.0, 38.0, 6);
    // Flanking 55 m mausoleum dome on qibla side.
    mamluk_dome(s, DOME_STONE, [-34.0, -52.0], 13.5, 34.0, 26.0);
    // Iconic 81.6 m southern minaret + shorter companion minaret.
    mamluk_minaret(s, [-60.0, -54.0], 0.0, 81.6, 8.2);
    mamluk_minaret(s, [-8.0, -54.0], 0.0, 62.0, 6.8);
    if phase == "hassan" {
        return;
    }
    // 1912 Al-Rifa'i Mosque mirroring Sultan Hassan across the narrow ceremonial street.
    ablaq_wall(s, [48.0, 0.0, 64.0, 114.0], 0.0, 27.0, 5);
    mamluk_dome(s, LIME_CREAM, [48.0, -32.0], 11.0, 27.0, 21.0);
    mamluk_minaret(s, [74.0, 42.0], 0.0, 60.0, 6.4);
    mamluk_minaret(s, [74.0, -42.0], 0.0, 60.0, 6.4);
}

/// Al-Azhar Mosque (972 Fatimid core → 1510 Mamluk minarets & expansions; footprint 115 × 105 m).
fn al_azhar_mosque(s: &mut Site) {
    let phase = s.phase.unwrap_or("mamluk");
    block_t(s, WHITE_PLASTER, [0.0, 0.0, 96.0, 86.0], 0.0, PAD_Y + 0.4);
    // Fatimid hypostyle prayer hall and arcaded courtyard perimeter.
    for (x, z, w, d) in [
        (0.0, -28.0, 88.0, 26.0),
        (0.0, 32.0, 88.0, 12.0),
        (-38.0, 4.0, 12.0, 52.0),
        (38.0, 4.0, 12.0, 52.0),
    ] {
        block_t(s, WHITE_PLASTER, [x, z, w, d], PAD_Y, 10.5);
    }
    mamluk_dome(s, DOME_STONE, [0.0, -28.0], 6.5, 10.5, 11.0);
    if phase == "fatimid" {
        return;
    }
    // Qaytbay (1469) & double-headed al-Ghuri (1510) Mamluk minarets + expanded wings.
    mamluk_minaret(s, [-34.0, 30.0], PAD_Y, 48.0, 6.0);
    mamluk_minaret(s, [-14.0, 32.0], PAD_Y, 52.0, 6.2);
    // Al-Ghuri distinctive twin finial crown.
    block_t(s, LIME_CREAM, [-14.0, 32.0, 5.2, 2.2], 46.5, 51.0);
    mamluk_minaret(s, [22.0, -34.0], PAD_Y, 42.0, 5.4);
    mamluk_dome(s, DOME_STONE, [32.0, 28.0], 5.5, 10.5, 10.0);
}

/// Qalawun Complex & Bayn al-Qasrayn royal streetscape (footprint 130 × 100 m).
fn qalawun_bayn_al_qasrayn(s: &mut Site) {
    let phase = s.phase.unwrap_or("barquq");
    // Qalawun mausoleum & madrasa (1285).
    ablaq_wall(s, [-34.0, 0.0, 42.0, 74.0], 0.0, 21.0, 5);
    mamluk_dome(s, DOME_STONE, [-34.0, -18.0], 9.5, 21.0, 17.5);
    mamluk_minaret(s, [-18.0, 26.0], 0.0, 56.0, 6.8);
    if phase == "qalawun" {
        return;
    }
    // Al-Nasir Muhammad (1304) & Sultan Barquq (1386) flanking the royal avenue.
    ablaq_wall(s, [10.0, -4.0, 32.0, 70.0], 0.0, 20.0, 5);
    mamluk_minaret(s, [0.0, 24.0], 0.0, 52.0, 5.8);
    ablaq_wall(s, [44.0, 2.0, 30.0, 68.0], 0.0, 22.0, 5);
    mamluk_dome(s, DOME_STONE, [44.0, -18.0], 7.8, 22.0, 14.5);
    mamluk_minaret(s, [34.0, 28.0], 0.0, 54.0, 5.8);
}

/// Al-Hakim Mosque (1013) & Bab al-Futuh Fatimid stone gate (1087) (footprint 140 × 120 m).
fn bab_al_futuh_al_hakim(s: &mut Site) {
    let phase = s.phase.unwrap_or("walled");
    // Al-Hakim Mosque enclosure (north side of Bab al-Futuh).
    for (x, z, w, d) in [
        (0.0, -10.0, 112.0, 20.0),
        (0.0, 40.0, 112.0, 10.0),
        (-50.0, 16.0, 12.0, 52.0),
        (50.0, 16.0, 12.0, 52.0),
    ] {
        block_t(s, LIME_CREAM, [x, z, w, d], 0.0, 11.5);
    }
    // Distinctive trapezoidal stone salients of Al-Hakim's minarets.
    taper_t(
        s,
        LIME_WARM,
        [-50.0, 40.0, 22.0, 22.0],
        0.0,
        15.5,
        [15.0, 15.0],
    );
    taper_t(
        s,
        LIME_WARM,
        [50.0, 40.0, 22.0, 22.0],
        0.0,
        15.5,
        [15.0, 15.0],
    );
    mamluk_minaret(s, [-50.0, 40.0], 15.5, 24.0, 6.4);
    mamluk_minaret(s, [50.0, 40.0], 15.5, 24.0, 6.4);
    if phase == "hakim" {
        return;
    }
    // Bab al-Futuh Fatimid stone twin-towered gate (1087).
    fatimid_gate_tower(s, [-14.0, -44.0], 8.5, 0.0, 22.0);
    fatimid_gate_tower(s, [14.0, -44.0], 8.5, 0.0, 22.0);
    block_t(s, LIME_WARM, [0.0, -44.0, 16.0, 12.0], 11.5, 20.0);
    block_t(s, SHADOW_ARCH, [0.0, -44.0, 10.0, 12.4], 0.0, 11.5);
}

/// Bab Zuwayla southern Fatimid gate (1092) & Al-Mu'ayyad Mosque (1420) (footprint 100 × 90 m).
fn bab_zuwayla_muayyad(s: &mut Site) {
    let phase = s.phase.unwrap_or("muayyad");
    // Twin massive semi-circular Fatimid gate towers + central arch passage.
    fatimid_gate_tower(s, [-15.0, 0.0], 9.0, 0.0, 23.0);
    fatimid_gate_tower(s, [15.0, 0.0], 9.0, 0.0, 23.0);
    block_t(s, LIME_WARM, [0.0, 0.0, 16.0, 14.0], 12.5, 21.0);
    block_t(s, SHADOW_ARCH, [0.0, 0.0, 11.0, 14.5], 0.0, 12.5);
    if phase == "fatimid" {
        return;
    }
    // 1420 Al-Mu'ayyad twin soaring Mamluk minarets planted directly atop the gate towers.
    mamluk_minaret(s, [-15.0, 0.0], 23.0, 44.0, 6.2);
    mamluk_minaret(s, [15.0, 0.0], 23.0, 44.0, 6.2);
    ablaq_wall(s, [-34.0, -18.0, 28.0, 44.0], 0.0, 17.5, 4);
    mamluk_dome(s, DOME_STONE, [-34.0, -28.0], 7.0, 17.5, 13.0);
}

/// Mosque of Amr ibn al-As, Fustat (642 → 827 expanded courtyard; footprint 130 × 125 m).
fn mosque_of_amr_fustat(s: &mut Site) {
    let phase = s.phase.unwrap_or("expanded");
    if phase == "early" {
        block_t(s, LIME_WARM, [0.0, 0.0, 42.0, 30.0], 0.0, 6.8);
        return;
    }
    block_t(s, LIME_CREAM, [0.0, 0.0, 112.0, 108.0], 0.0, PAD_Y);
    for (x, z, w, d) in [
        (0.0, -34.0, 104.0, 32.0),
        (0.0, 40.0, 104.0, 14.0),
        (-44.0, 6.0, 16.0, 56.0),
        (44.0, 6.0, 16.0, 56.0),
    ] {
        block_t(s, LIME_CREAM, [x, z, w, d], PAD_Y, 9.5);
    }
    mamluk_minaret(s, [44.0, 38.0], PAD_Y, 34.0, 5.2);
    mamluk_minaret(s, [-44.0, -36.0], PAD_Y, 32.0, 4.8);
}

/// Babylon Fortress (100 CE Roman river gate) & Coptic Hanging Church (690 CE) (footprint 140 × 110 m).
fn babylon_fortress_old_cairo(s: &mut Site) {
    let phase = s.phase.unwrap_or("coptic");
    // Roman banded brick-and-limestone fortress wall and twin circular water-gate towers.
    for i in 0..5usize {
        let c = if i.is_multiple_of(2) {
            LIME_WARM
        } else {
            BRICK_ROMAN
        };
        let y0 = i as f32 * 2.8;
        block_t(s, c, [0.0, 26.0, 118.0, 10.0], y0, y0 + 2.8);
        block_t(s, c, [-54.0, 0.0, 10.0, 62.0], y0, y0 + 2.8);
    }
    round_t(
        s,
        BRICK_ROMAN,
        [-22.0, -14.0],
        &[(14.5, 0.0), (14.2, 16.0)],
        16,
    );
    round_t(
        s,
        LIME_WARM,
        [22.0, -14.0],
        &[(14.5, 0.0), (14.2, 16.0)],
        16,
    );
    ring_t(s, LIME_CREAM, [-22.0, -14.0], [11.5, 14.8], 14.5, 16.8);
    ring_t(s, LIME_CREAM, [22.0, -14.0], [11.5, 14.8], 14.5, 16.8);
    if phase == "roman" {
        return;
    }
    // 690 CE Hanging Church (El-Muallaqa) suspended above the southern bastion gate.
    block_t(s, WHITE_PLASTER, [0.0, 24.0, 44.0, 24.0], 14.0, 25.0);
    for dx in [-10.0_f32, 0.0, 10.0] {
        turn_t(
            s,
            DOME_STONE,
            [dx, 24.0],
            &[(4.8, 25.0), (4.6, 28.5), (2.2, 31.5), (0.0, 32.5)],
        );
    }
    // Twin Coptic bell towers framing the nave.
    block_t(s, WHITE_PLASTER, [-18.0, 32.0, 5.5, 5.5], 24.0, 35.0);
    block_t(s, WHITE_PLASTER, [18.0, 32.0, 5.5, 5.5], 24.0, 35.0);
    // Church of St. George circular rotunda crowning the northern Roman tower.
    round_t(
        s,
        WHITE_PLASTER,
        [22.0, -14.0],
        &[(11.2, 16.0), (11.2, 26.5)],
        16,
    );
    turn_t(
        s,
        BRICK_ROMAN,
        [22.0, -14.0],
        &[(11.5, 26.5), (9.2, 32.0), (4.2, 35.5), (0.0, 37.0)],
    );
}

/// Northern Cemetery: Faraj ibn Barquq (1411) & Sultan Qaytbay (1474) (footprint 180 × 150 m).
fn cairo_northern_cemetery_qaytbay(s: &mut Site) {
    let phase = s.phase.unwrap_or("qaytbay");
    // Khanqah of Faraj ibn Barquq with twin ribbed stone domes and twin minarets.
    ablaq_wall(s, [-42.0, 0.0, 68.0, 72.0], 0.0, 15.0, 4);
    mamluk_dome(s, DOME_STONE, [-56.0, -16.0], 9.2, 15.0, 19.0);
    mamluk_dome(s, DOME_STONE, [-28.0, -16.0], 9.2, 15.0, 19.0);
    mamluk_minaret(s, [-70.0, 26.0], 0.0, 48.0, 5.6);
    mamluk_minaret(s, [-14.0, 26.0], 0.0, 48.0, 5.6);
    if phase == "barquq" {
        return;
    }
    // 1474 Sultan Qaytbay carved star-dome funerary complex.
    ablaq_wall(s, [44.0, 8.0, 46.0, 48.0], 0.0, 16.5, 4);
    mamluk_dome(s, LIME_CREAM, [44.0, -2.0], 8.0, 16.5, 19.5);
    mamluk_minaret(s, [62.0, 26.0], 0.0, 46.0, 5.2);
}

/// Egyptian Museum at Tahrir Square (1902 Beaux-Arts pink-terracotta landmark; footprint 160 × 135 m).
fn egyptian_museum_tahrir(s: &mut Site) {
    // Formal front garden & lotus reflecting pool (seated cleanly above pad datum).
    block_t(s, LAWN_GREEN, [0.0, 36.0, 148.0, 48.0], PAD_Y, PAD_Y + 0.25);
    block_t(s, POOL_TEAL, [0.0, 38.0, 48.0, 24.0], PAD_Y, PAD_Y + 0.35);
    // Main terracotta-pink neoclassical wings + corner pavilions.
    block_t(s, BRICK_PINK, [0.0, -16.0, 134.0, 68.0], 0.0, 17.5);
    for dx in [-58.0_f32, 58.0] {
        block_t(s, BRICK_PINK, [dx, -16.0, 26.0, 74.0], 0.0, 20.5);
    }
    // Grand central arched entrance portico.
    block_t(s, LIME_CREAM, [0.0, 20.0, 34.0, 10.0], 0.0, 21.0);
    block_t(s, SHADOW_ARCH, [0.0, 22.0, 18.0, 7.0], 0.0, 15.0);
    // Central neoclassical domed rotunda.
    round_t(
        s,
        BRICK_PINK,
        [0.0, -14.0],
        &[(16.5, 17.5), (16.5, 25.0)],
        16,
    );
    turn_t(
        s,
        LIME_CREAM,
        [0.0, -14.0],
        &[(16.0, 25.0), (12.8, 31.5), (6.0, 35.5), (0.0, 37.0)],
    );
}
