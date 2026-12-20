//! Historic Yazd monuments and badgirs (ranks 941–947):
//! Dowlat Abad Garden's 33.8 m octagonal windcatcher, Shesh Badgir Ab Anbar,
//! Jameh Mosque of Yazd, Amir Chakhmaq Complex, Fahadan badgir quarter with
//! Ziya'iyya Madrasa, the Zoroastrian Towers of Silence, and Yazd Atash Behram.
use super::*;

const KAHGEL: Colour = [198, 166, 124];
const KAHGEL_DARK: Colour = [168, 136, 98];
const KAHGEL_LIGHT: Colour = [214, 188, 146];
const BRICK_BUFF: Colour = [184, 142, 98];
const BRICK_BAKED: Colour = [162, 112, 74];
const STONE_PALE: Colour = [196, 188, 170];
const STONE_HILL: Colour = [148, 126, 98];
const PLASTER_CREAM: Colour = [232, 224, 206];
const TIMBER_POLE: Colour = [108, 76, 48];
const TURQUOISE: Colour = [36, 152, 162];
const COBALT: Colour = [28, 76, 148];
const POOL_BLUE: Colour = [38, 132, 148];
const CYPRESS: Colour = [44, 78, 42];
const GARDEN_LAWN: Colour = [82, 118, 62];
const GOLD_RELIEF: Colour = [196, 158, 68];
const VENT_DARK: Colour = [34, 28, 22];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "dowlat-abad-garden" => dowlat_abad_garden(s),
        "shesh-badgir-ab-anbar" => shesh_badgir_ab_anbar(s),
        "jameh-mosque-yazd" => jameh_mosque_yazd(s),
        "amir-chakhmaq-complex" => amir_chakhmaq_complex(s),
        "fahadan-badgir-quarter" => fahadan_badgir_quarter(s),
        "yazd-towers-of-silence" => yazd_towers_of_silence(s),
        "yazd-atash-behram" => yazd_atash_behram(s),
        _ => return None,
    }
    Some(())
}

const PAD_Y: f32 = 0.65;

fn finish_of(c: Colour) -> Finish {
    match c {
        KAHGEL | KAHGEL_DARK | KAHGEL_LIGHT => Finish::Plaster,
        BRICK_BUFF | BRICK_BAKED => Finish::Brick,
        STONE_PALE | STONE_HILL | PALE => Finish::Stone,
        TIMBER_POLE => Finish::Timber,
        PLASTER_CREAM => Finish::Whitewash,
        _ => Finish::Matte,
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

fn beam_t(s: &mut Site, c: Colour, a: Vec3, b: Vec3, r: f32) {
    s.with_finish(finish_of(c), |s| s.beam(c, a, b, r));
}

/// Draw a small Persian cypress tree with a slender trunk and tapered conical crown.
fn cypress(s: &mut Site, [x, z]: [f32; 2], y: f32, h: f32) {
    let r = (h * 0.14).clamp(0.7, 1.8);
    let sides = s.steps(8, 6, 4);
    round_t(
        s,
        TIMBER_POLE,
        [x, z],
        &[(r * 0.18, y), (r * 0.14, y + h * 0.24)],
        sides,
    );
    round_t(
        s,
        CYPRESS,
        [x, z],
        &[
            (r * 0.45, y + h * 0.18),
            (r, y + h * 0.36),
            (r * 0.78, y + h * 0.66),
            (r * 0.36, y + h * 0.88),
            (0.0, y + h),
        ],
        sides,
    );
}

/// Rectangular Persian reflecting pool with dressed stone basin curb.
fn pool(s: &mut Site, [x, z, l, w]: [f32; 4], base: f32) {
    block_t(s, STONE_PALE, [x, z, l + 1.6, w + 1.6], base, base + 0.35);
    block_t(s, POOL_BLUE, [x, z, l, w], base + 0.15, base + 0.42);
}

/// Tapering octagonal adobe badgir with radial brick louvers, timber scaffolding poles,
/// dark recessed wind shafts, and a stepped Yazdi brick cornice crown.
fn octagonal_badgir(s: &mut Site, centre: [f32; 2], base_y: f32, top_y: f32, base_r: f32) {
    let [cx, cz] = centre;
    let h = top_y - base_y;
    let shaft_top = base_y + h * 0.62;
    let vent_top = base_y + h * 0.90;
    let collar_r = base_r * 0.90;
    let vent_r = base_r * 0.86;
    let core_r = vent_r * 0.64;

    // Battered octagonal kahgel shaft and base brick plinth.
    round_t(
        s,
        BRICK_BUFF,
        centre,
        &[(base_r * 1.07, base_y), (base_r * 1.03, base_y + h * 0.08)],
        8,
    );
    round_t(
        s,
        KAHGEL,
        centre,
        &[(base_r, base_y + h * 0.06), (vent_r * 0.98, shaft_top)],
        8,
    );
    // Stringcourses and radial projecting timber scaffolding poles.
    if s.near() {
        for f in [0.30, 0.56] {
            let y = base_y + h * f;
            let r = base_r * (1.0 - 0.14 * f);
            round_t(
                s,
                BRICK_BAKED,
                centre,
                &[(r * 1.06, y), (r * 1.06, y + 0.35)],
                8,
            );
            let rows = if s.full() { 2 } else { 1 };
            for row in 0..rows {
                let py = y + 0.9 + row as f32 * 2.2;
                if py < shaft_top - 0.8 {
                    for i in 0..4 {
                        let d = radial(i, 4);
                        let p0 = point(Vec2::new(cx, cz) - d * (r * 1.18), py);
                        let p1 = point(Vec2::new(cx, cz) + d * (r * 1.18), py);
                        beam_t(s, TIMBER_POLE, p0, p1, 0.10);
                    }
                }
            }
        }
    }
    // Collar molding beneath the wind gallery.
    round_t(
        s,
        BRICK_BUFF,
        centre,
        &[
            (collar_r * 1.08, shaft_top - 0.2),
            (collar_r * 1.08, shaft_top + 0.45),
        ],
        8,
    );
    // Recessed dark core creating deep shadows behind the open louver slots.
    round_t(
        s,
        VENT_DARK,
        centre,
        &[(core_r, shaft_top), (core_r, vent_top)],
        8,
    );
    // Eight corner piers framing the wind-catching faces, plus intermediate louver fins.
    for i in 0..8 {
        let a0 = i as f32 * TAU / 8.0;
        let d = Vec2::from_angle(a0);
        let p = Vec2::new(cx, cz) + d * (vent_r * 0.93);
        let pier_w = (base_r * 0.18).max(0.32);
        block_t(
            s,
            KAHGEL_LIGHT,
            [p.x, p.y, pier_w, pier_w],
            shaft_top,
            vent_top,
        );

        if s.near() {
            let a1 = (i + 1) as f32 * TAU / 8.0;
            let fins = s.steps(2, 1, 0);
            for k in 1..=fins {
                let t = k as f32 / (fins + 1) as f32;
                let df = Vec2::from_angle(a0 + (a1 - a0) * t);
                let pf = Vec2::new(cx, cz) + df * (vent_r * 0.86);
                let fin_w = (base_r * 0.10).max(0.18);
                block_t(
                    s,
                    BRICK_BUFF,
                    [pf.x, pf.y, fin_w, fin_w],
                    shaft_top + 0.15,
                    vent_top - 0.15,
                );
            }
            // Stepped pointed lintel band bridging each opening at the top.
            let mid = Vec2::from_angle((a0 + a1) * 0.5);
            let pm = Vec2::new(cx, cz) + mid * (vent_r * 0.88);
            let span = (base_r * 0.42).max(0.65);
            block_t(
                s,
                BRICK_BAKED,
                [pm.x, pm.y, span, span],
                vent_top - h * 0.04,
                vent_top,
            );
        }
    }
    // Overhanging stepped Yazdi crown reaching exactly `top_y`.
    round_t(
        s,
        BRICK_BUFF,
        centre,
        &[
            (vent_r * 1.14, vent_top - 0.1),
            (vent_r * 1.14, base_y + h * 0.945),
        ],
        8,
    );
    round_t(
        s,
        KAHGEL_LIGHT,
        centre,
        &[(vent_r * 1.02, base_y + h * 0.94), (vent_r * 0.90, top_y)],
        8,
    );
}

struct RectBadgirSpec {
    centre: [f32; 2],
    length: f32,
    width: f32,
    base_y: f32,
    top_y: f32,
    double_tier: bool,
}

/// Rectangular Yazdi badgir (2- or 4-sided) with vertical brick louver fins, projecting
/// timber scaffolding beams, dark recessed wind shafts, and an overhanging stepped cornice.
fn rectangular_badgir(s: &mut Site, spec: RectBadgirSpec) {
    let [cx, cz] = spec.centre;
    let (l, w) = (spec.length, spec.width);
    let h = spec.top_y - spec.base_y;
    let shaft_top = spec.base_y + h * if spec.double_tier { 0.46 } else { 0.58 };
    let vent_top = spec.base_y + h * 0.90;

    taper_t(
        s,
        KAHGEL,
        [cx, cz, l, w],
        spec.base_y,
        shaft_top,
        [l * 0.92, w * 0.92],
    );
    if s.near() {
        let rows = if s.full() { 2 } else { 1 };
        for r in 0..rows {
            let py = spec.base_y + h * (0.20 + 0.15 * r as f32);
            if py < shaft_top - 0.5 {
                let d = w * 0.62;
                for side in [-1.0, 1.0] {
                    beam_t(
                        s,
                        TIMBER_POLE,
                        Vec3::new(cx + side * l * 0.25, py, cz - d),
                        Vec3::new(cx + side * l * 0.25, py, cz + d),
                        0.09,
                    );
                }
            }
        }
    }
    // Lower collar band.
    block_t(
        s,
        BRICK_BUFF,
        [cx, cz, l * 0.98, w * 0.98],
        shaft_top - 0.2,
        shaft_top + 0.35,
    );

    if spec.double_tier {
        let mid_y = spec.base_y + h * 0.69;
        draw_rect_gallery(s, [cx, cz, l * 0.92, w * 0.92], shaft_top, mid_y);
        block_t(
            s,
            BRICK_BAKED,
            [cx, cz, l * 0.96, w * 0.96],
            mid_y - 0.15,
            mid_y + 0.35,
        );
        draw_rect_gallery(s, [cx, cz, l * 0.84, w * 0.84], mid_y + 0.2, vent_top);
    } else {
        draw_rect_gallery(s, [cx, cz, l * 0.92, w * 0.92], shaft_top, vent_top);
    }

    // Two-tiered stepped cornice crown.
    block_t(
        s,
        BRICK_BUFF,
        [cx, cz, l * 1.06, w * 1.06],
        vent_top - 0.1,
        spec.base_y + h * 0.95,
    );
    block_t(
        s,
        KAHGEL_LIGHT,
        [cx, cz, l * 0.96, w * 0.96],
        spec.base_y + h * 0.945,
        spec.top_y,
    );
}

fn draw_rect_gallery(s: &mut Site, [cx, cz, l, w]: [f32; 4], y0: f32, y1: f32) {
    block_t(s, VENT_DARK, [cx, cz, l * 0.72, w * 0.68], y0, y1);
    let pw = (w * 0.18).max(0.32);
    for sx in [-1.0, 1.0] {
        for sz in [-1.0, 1.0] {
            block_t(
                s,
                KAHGEL_LIGHT,
                [cx + sx * (l - pw) * 0.5, cz + sz * (w - pw) * 0.5, pw, pw],
                y0,
                y1,
            );
        }
    }
    let fins = s.steps(4, 2, 1);
    for k in 1..=fins {
        let t = k as f32 / (fins + 1) as f32 - 0.5;
        let x = cx + t * (l - pw * 1.4);
        let fw = (l / (fins as f32 * 4.2)).clamp(0.18, 0.34);
        for sz in [-1.0, 1.0] {
            block_t(
                s,
                BRICK_BUFF,
                [x, cz + sz * (w * 0.43), fw, w * 0.14],
                y0 + 0.1,
                y1 - 0.1,
            );
        }
    }
    // Pointed arch lintel frieze across gallery head.
    block_t(
        s,
        BRICK_BAKED,
        [cx, cz, l * 0.98, w * 0.98],
        y1 - (y1 - y0) * 0.14,
        y1,
    );
}

/// Traditional single-directional (*yek-tarafeh*) vaulted desert windcatcher hood.
fn curved_badgir(s: &mut Site, [cx, cz]: [f32; 2], base_y: f32, top_y: f32, span: f32) {
    let h = top_y - base_y;
    let body_top = base_y + h * 0.66;
    block_t(s, KAHGEL, [cx, cz, span, span * 0.78], base_y, body_top);
    block_t(
        s,
        VENT_DARK,
        [cx + span * 0.36, cz, span * 0.22, span * 0.58],
        body_top - 0.4,
        top_y - 0.6,
    );
    // Curved vaulted adobe hood opening toward +x.
    let segs = s.steps(6, 4, 2);
    for i in 0..segs {
        let t = i as f32 / segs as f32;
        let u = (i + 1) as f32 / segs as f32;
        let y0 = body_top + (top_y - body_top) * t.sin();
        let y1 = body_top + (top_y - body_top) * u.sin();
        let x0 = cx - span * 0.5 + span * 0.85 * t * t;
        block_t(
            s,
            KAHGEL_LIGHT,
            [x0 + span * 0.12, cz, span * 0.28, span * 0.78],
            y0.min(y1) - 0.25,
            y1.max(body_top + 0.4),
        );
    }
    block_t(
        s,
        BRICK_BUFF,
        [cx, cz, span * 1.04, span * 0.84],
        top_y - 0.4,
        top_y,
    );
}

/// Mud-brick garden perimeter wall with corner watch-turrets.
fn adobe_wall(s: &mut Site, [cx, cz, l, w]: [f32; 4], y: f32, h: f32) {
    let t = 1.6;
    for sz in [-1.0, 1.0] {
        block_t(
            s,
            KAHGEL_DARK,
            [cx, cz + sz * (w - t) * 0.5, l, t],
            y,
            y + h,
        );
        block_t(
            s,
            BRICK_BUFF,
            [cx, cz + sz * (w - t) * 0.5, l + 0.3, t + 0.4],
            y + h - 0.35,
            y + h + 0.25,
        );
    }
    for sx in [-1.0, 1.0] {
        block_t(
            s,
            KAHGEL_DARK,
            [cx + sx * (l - t) * 0.5, cz, t, w],
            y,
            y + h,
        );
        block_t(
            s,
            BRICK_BUFF,
            [cx + sx * (l - t) * 0.5, cz, t + 0.4, w + 0.3],
            y + h - 0.35,
            y + h + 0.25,
        );
    }
    for sx in [-1.0, 1.0] {
        for sz in [-1.0, 1.0] {
            round_t(
                s,
                KAHGEL,
                [cx + sx * (l * 0.5 - 1.2), cz + sz * (w * 0.5 - 1.2)],
                &[(2.8, y), (2.3, y + h + 1.4), (2.5, y + h + 1.9)],
                8,
            );
        }
    }
}

/// Tall tapering Persian brick minaret with turquoise glaze rings and dual balconies.
fn persian_minaret(s: &mut Site, centre: [f32; 2], base_y: f32, top_y: f32, base_r: f32) {
    let h = top_y - base_y;
    let sides = s.steps(24, 14, 8);
    round_t(
        s,
        BRICK_BUFF,
        centre,
        &[
            (base_r * 1.15, base_y),
            (base_r, base_y + h * 0.08),
            (base_r * 0.62, base_y + h * 0.72),
            (base_r * 0.46, base_y + h * 0.90),
        ],
        sides,
    );
    // Decorative turquoise and cobalt mosaic glaze bands.
    for f in [0.22, 0.44, 0.66, 0.82] {
        let r = base_r * (1.0 - 0.48 * f);
        let y = base_y + h * f;
        let col = if ((f * 10.0) as usize).is_multiple_of(2) {
            TURQUOISE
        } else {
            COBALT
        };
        round_t(s, col, centre, &[(r * 1.05, y), (r * 1.05, y + 1.6)], sides);
    }
    // Dual corbelled *ma'zaneh* balconies.
    for f in [0.72, 0.88] {
        let r = base_r * (1.0 - 0.48 * f);
        let y = base_y + h * f;
        round_t(
            s,
            BRICK_BAKED,
            centre,
            &[(r * 0.95, y - 0.9), (r * 1.38, y), (r * 1.38, y + 0.9)],
            sides,
        );
    }
    round_t(
        s,
        TURQUOISE,
        centre,
        &[
            (base_r * 0.56, base_y + h * 0.89),
            (base_r * 0.16, top_y - 1.2),
            (0.0, top_y),
        ],
        sides,
    );
}

/// Rank 935: Dowlat Abad Garden — Hasht-Behesht pavilion & the world's tallest adobe badgir (33.8 m).
pub(super) fn dowlat_abad_garden(s: &mut Site) {
    let restored = s.phase.is_none();
    // Garden ground & mud-brick perimeter walls (260 m x 120 m; +x = North).
    block_t(s, KAHGEL_DARK, [0.0, 0.0, 256.0, 116.0], 0.0, PAD_Y);
    for sz in [-1.0, 1.0] {
        block_t(
            s,
            GARDEN_LAWN,
            [8.0, sz * 31.0, 198.0, 38.0],
            PAD_Y - 0.05,
            PAD_Y + 0.25,
        );
    }
    adobe_wall(s, [0.0, 0.0, 252.0, 112.0], PAD_Y, 4.6);

    // Long axial reflecting pool leading north from the summer pavilion (~186 m within footprint).
    let pool_c = if restored { POOL_BLUE } else { KAHGEL_LIGHT };
    block_t(s, STONE_PALE, [12.0, 0.0, 188.0, 15.0], PAD_Y, PAD_Y + 0.35);
    block_t(
        s,
        pool_c,
        [12.0, 0.0, 185.0, 12.6],
        PAD_Y + 0.15,
        PAD_Y + 0.42,
    );
    // Flanking stone promenades and Persian cypress avenues.
    for sz in [-1.0, 1.0] {
        block_t(
            s,
            STONE_PALE,
            [12.0, sz * 10.6, 190.0, 4.2],
            PAD_Y,
            PAD_Y + 0.22,
        );
        let count = s.steps(10, 6, 4);
        for i in 0..count {
            let x = -72.0 + i as f32 * (166.0 / (count - 1).max(1) as f32);
            cypress(s, [x, sz * 15.5], PAD_Y, 10.5 + (i % 3) as f32 * 1.4);
            if s.near() {
                cypress(s, [x, sz * 34.0], PAD_Y, 8.8 + ((i + 1) % 3) as f32 * 1.3);
            }
        }
    }

    // Northern Sardar entrance gateway and Talar hall (+x end).
    block_t(s, KAHGEL, [116.0, 0.0, 14.0, 40.0], PAD_Y, 8.2);
    block_t(s, BRICK_BUFF, [116.0, 0.0, 15.0, 41.0], 7.8, 8.8);
    block_t(s, VENT_DARK, [109.2, 0.0, 1.2, 11.0], PAD_Y + 0.2, 6.4);
    block_t(s, KAHGEL_LIGHT, [116.0, 0.0, 16.0, 16.0], 8.6, 11.6);

    // Southern Hasht-Behesht octagonal summer pavilion (x = -96).
    let px = -96.0;
    round_t(s, STONE_PALE, [px, 0.0], &[(16.5, PAD_Y), (15.8, 1.8)], 8);
    round_t(s, KAHGEL_LIGHT, [px, 0.0], &[(14.2, 1.6), (13.8, 10.2)], 8);
    // Pointed iwans and recessed stained-glass orosi window alcoves facing the pool.
    for i in 0..8 {
        let d = radial(i, 8);
        let p = Vec2::new(px, 0.0) + d * 13.5;
        block_t(s, BRICK_BUFF, [p.x, p.y, 2.4, 5.2], 2.0, 9.2);
        let wcol = if i % 2 == 0 { TURQUOISE } else { VENT_DARK };
        block_t(s, wcol, [p.x, p.y, 1.8, 3.6], 2.4, 8.2);
    }
    // Raised octagonal upper gallery and turquoise-accented lantern drum.
    round_t(s, BRICK_BUFF, [px, 0.0], &[(14.6, 10.0), (14.6, 10.8)], 8);
    round_t(s, KAHGEL, [px, 0.0], &[(10.2, 10.6), (9.6, 13.4)], 8);
    round_t(s, TURQUOISE, [px, 0.0], &[(10.0, 12.8), (10.0, 13.5)], 8);
    if s.near() {
        // Fore-basin pool directly inside the northern pavilion porch.
        pool(s, [px + 18.0, 0.0, 7.0, 14.0], PAD_Y);
    }
    // The iconic 33.8 m octagonal adobe windcatcher rising from the pavilion core.
    octagonal_badgir(s, [px, 0.0], 13.2, 33.8, 4.4);
}

/// Rank 936: Shesh Badgir Ab Anbar — cistern dome with 3 (1834) or 6 (1865) octagonal badgirs.
pub(super) fn shesh_badgir_ab_anbar(s: &mut Site) {
    let six = s.phase != Some("three");
    block_t(s, KAHGEL_DARK, [0.0, 0.0, 54.0, 54.0], 0.0, PAD_Y);
    block_t(s, STONE_PALE, [0.0, 0.0, 48.0, 48.0], PAD_Y, PAD_Y + 0.28);

    // Egg-shaped mud-brick and baked-brick cistern dome.
    round_t(s, BRICK_BUFF, [0.0, 0.0], &[(12.2, PAD_Y), (11.6, 2.2)], 16);
    turn_t(
        s,
        KAHGEL,
        [0.0, 0.0],
        &[
            (11.4, 2.0),
            (10.8, 4.4),
            (9.2, 6.9),
            (6.4, 9.0),
            (3.0, 10.3),
            (0.0, 10.8),
        ],
    );

    // Twin opposing barrel-vaulted *pashir* stair portals (north and south).
    for sx in [-1.0, 1.0] {
        block_t(s, KAHGEL_LIGHT, [sx * 16.5, 0.0, 11.0, 7.6], PAD_Y, 5.2);
        block_t(s, BRICK_BUFF, [sx * 21.8, 0.0, 1.8, 8.2], PAD_Y, 6.4);
        block_t(s, VENT_DARK, [sx * 22.1, 0.0, 0.8, 4.6], PAD_Y + 0.2, 4.8);
    }

    // Three original 1834 octagonal badgirs (120° apart), expanded to six in 1865.
    let angles: &[f32] = if six {
        &[0.0, 60.0, 120.0, 180.0, 240.0, 300.0]
    } else {
        &[0.0, 120.0, 240.0]
    };
    for &deg in angles {
        let a = deg.to_radians();
        let px = a.sin() * 18.2;
        let pz = a.cos() * 18.2;
        octagonal_badgir(s, [px, pz], PAD_Y, 16.5, 2.35);
    }
}

/// Rank 937: Jameh Mosque of Yazd — Kakuyid (1119), Muzaffarid (1365), and Safavid twin 52 m minarets (1550).
pub(super) fn jameh_mosque_yazd(s: &mut Site) {
    let kakuyid = s.phase == Some("kakuyid");
    let has_minarets = s.phase.is_none();
    block_t(s, STONE_PALE, [0.0, 0.0, 108.0, 86.0], 0.0, PAD_Y);

    // Outer brick arcade walls framing the four-iwan courtyard.
    let wall_h = if kakuyid { 8.5 } else { 11.0 };
    for sz in [-1.0, 1.0] {
        block_t(s, BRICK_BUFF, [2.0, sz * 32.0, 92.0, 14.0], PAD_Y, wall_h);
    }
    block_t(s, BRICK_BUFF, [-42.0, 0.0, 14.0, 78.0], PAD_Y, wall_h);

    if kakuyid {
        // Early Kakuyid brick prayer hall and low dome on the Sassanid fire-temple site.
        block_t(s, KAHGEL, [34.0, 0.0, 24.0, 56.0], PAD_Y, 9.8);
        turn_t(
            s,
            BRICK_BAKED,
            [34.0, 0.0],
            &[(9.0, 9.6), (8.2, 12.6), (4.6, 14.4), (0.0, 15.0)],
        );
        return;
    }

    // Muzaffarid courtyard *howz* pool and four-iwan wings.
    pool(s, [-8.0, 0.0, 44.0, 20.0], PAD_Y);
    for sz in [-1.0, 1.0] {
        block_t(s, BRICK_BAKED, [-8.0, sz * 23.0, 16.0, 9.0], PAD_Y, 15.5);
        block_t(s, TURQUOISE, [-8.0, sz * 23.0, 16.8, 9.4], 15.0, 15.9);
        block_t(
            s,
            VENT_DARK,
            [-8.0, sz * 18.6, 11.0, 1.0],
            PAD_Y + 0.2,
            12.5,
        );
    }
    // Southwest sanctuary block, deep qibla iwan, and cobalt/turquoise bulbous dome (28 m).
    block_t(s, BRICK_BUFF, [34.0, 0.0, 28.0, 68.0], PAD_Y, 14.5);
    block_t(s, COBALT, [20.0, 0.0, 8.0, 22.0], PAD_Y, 22.0);
    block_t(s, VENT_DARK, [16.2, 0.0, 1.6, 15.0], PAD_Y + 0.2, 17.5);
    block_t(s, TURQUOISE, [34.0, 0.0, 24.0, 24.0], 14.2, 18.0);
    turn_t(
        s,
        TURQUOISE,
        [34.0, 0.0],
        &[
            (10.8, 17.8),
            (11.4, 20.8),
            (9.8, 24.0),
            (5.8, 26.5),
            (0.8, 27.6),
            (0.0, 28.0),
        ],
    );
    // Flanking mud-brick badgirs ventilating the side *shabestan* prayer halls.
    for sz in [-1.0, 1.0] {
        rectangular_badgir(
            s,
            RectBadgirSpec {
                centre: [32.0, sz * 28.0],
                length: 5.0,
                width: 3.4,
                base_y: 14.2,
                top_y: 22.8,
                double_tier: false,
            },
        );
    }
    // Soaring eastern entrance *pishtaq* (-x end).
    block_t(s, COBALT, [-46.0, 0.0, 9.0, 28.0], PAD_Y, 26.0);
    block_t(s, TURQUOISE, [-46.0, 0.0, 9.6, 29.0], 25.0, 26.5);
    block_t(s, VENT_DARK, [-50.2, 0.0, 1.4, 15.5], PAD_Y + 0.2, 20.5);

    if has_minarets {
        for sz in [-1.0, 1.0] {
            persian_minaret(s, [-46.0, sz * 11.5], 24.0, 52.0, 2.3);
        }
    }
}

/// Rank 938: Amir Chakhmaq Complex — Timurid mosque & Setti Fatemeh badgirs (1438),
/// Qajar 3-storey Tekyeh façade (1830), and formal square pool (1955).
pub(super) fn amir_chakhmaq_complex(s: &mut Site) {
    let timurid = s.phase == Some("timurid");
    let has_pool = s.phase.is_none();
    block_t(s, STONE_PALE, [0.0, 0.0, 114.0, 94.0], 0.0, PAD_Y);

    // North caravanserai arcade wing (-z).
    block_t(s, KAHGEL, [-4.0, -38.0, 88.0, 12.0], PAD_Y, 7.6);
    block_t(s, BRICK_BUFF, [-4.0, -38.0, 89.0, 12.8], 7.2, 7.9);

    // Amir Chakhmaq Mosque on the south side (+z).
    block_t(s, BRICK_BUFF, [-4.0, 30.0, 48.0, 26.0], PAD_Y, 9.8);
    block_t(s, COBALT, [-4.0, 17.5, 18.0, 4.0], PAD_Y, 13.5);
    turn_t(
        s,
        TURQUOISE,
        [-4.0, 31.0],
        &[
            (8.6, 9.6),
            (9.0, 11.8),
            (7.2, 14.2),
            (3.4, 15.6),
            (0.0, 16.0),
        ],
    );

    // Setti Fatemeh Ab Anbar (northeast corner) with cistern dome and twin Yazdi badgirs.
    round_t(
        s,
        KAHGEL,
        [42.0, -31.0],
        &[(8.8, PAD_Y), (7.4, 5.2), (3.2, 7.8), (0.0, 8.6)],
        12,
    );
    for sz in [-40.0, -22.0] {
        rectangular_badgir(
            s,
            RectBadgirSpec {
                centre: [44.0, sz],
                length: 4.4,
                width: 3.0,
                base_y: PAD_Y,
                top_y: 15.2,
                double_tier: false,
            },
        );
    }

    if timurid {
        return;
    }

    // Iconic Qajar 3-storey symmetrical Tekyeh façade on the east side (+x), facing west.
    block_t(s, BRICK_BAKED, [36.0, 0.0, 12.0, 56.0], PAD_Y, 15.8);
    block_t(s, BRICK_BUFF, [36.0, 0.0, 13.0, 36.0], PAD_Y, 18.5);
    block_t(s, COBALT, [36.0, 0.0, 13.4, 19.0], PAD_Y, 21.2);
    // Tiered recessed pointed alcoves across all three storeys.
    for tier in 0..3 {
        let y0 = 1.4 + tier as f32 * 4.8;
        let y1 = y0 + 3.6;
        for j in -3..=3 {
            if j == 0 && tier == 2 {
                continue;
            }
            block_t(s, VENT_DARK, [29.8, j as f32 * 7.2, 1.0, 4.4], y0, y1);
        }
    }
    // Twin slender minarets rising to 28.0 m atop the central portal.
    for sz in [-7.2, 7.2] {
        persian_minaret(s, [36.0, sz], 19.5, 28.0, 1.65);
    }

    if has_pool {
        pool(s, [-14.0, 0.0, 52.0, 18.0], PAD_Y);
        round_t(
            s,
            STONE_PALE,
            [-14.0, 0.0],
            &[(2.4, PAD_Y + 0.35), (1.2, 1.8)],
            12,
        );
    }
}

/// Rank 939: Fahadan Badgir Quarter — Ziya'iyya Madrasa ("Alexander's Prison", 1234)
/// and Qajar courtyard mansions with multi-directional badgirs (1869).
pub(super) fn fahadan_badgir_quarter(s: &mut Site) {
    let qajar = s.phase.is_none();
    block_t(s, KAHGEL_DARK, [0.0, 0.0, 90.0, 80.0], 0.0, PAD_Y);

    // Ziya'iyya Madrasa (southwest quadrant) with its famous 18.0 m mud-brick dome.
    block_t(s, KAHGEL, [-20.0, -16.0, 34.0, 32.0], PAD_Y, 8.2);
    block_t(s, VENT_DARK, [-20.0, -16.0, 14.0, 12.0], 7.0, 8.35);
    turn_t(
        s,
        KAHGEL_LIGHT,
        [-20.0, -16.0],
        &[
            (9.8, 8.0),
            (9.2, 11.4),
            (7.0, 14.6),
            (3.6, 17.0),
            (0.0, 18.0),
        ],
    );
    // Vaulted *sabat* covered mud-brick alleyways linking neighbouring houses.
    block_t(s, KAHGEL, [2.0, -18.0, 12.0, 26.0], 4.2, 7.2);
    block_t(s, KAHGEL, [14.0, 6.0, 28.0, 9.0], 4.2, 7.2);
    // Early single-directional curved badgir and two-directional badgir.
    curved_badgir(s, [-14.0, 16.0], 7.2, 14.4, 5.2);
    rectangular_badgir(
        s,
        RectBadgirSpec {
            centre: [18.0, -24.0],
            length: 5.4,
            width: 3.4,
            base_y: 7.0,
            top_y: 15.6,
            double_tier: false,
        },
    );

    if !qajar {
        block_t(s, KAHGEL_LIGHT, [22.0, 16.0, 32.0, 28.0], PAD_Y, 6.8);
        return;
    }

    // Qajar Khan-e Lari style courtyard mansion with sunken pool, cypresses, and paired badgirs.
    let (mx, mz) = (21.0, 17.0);
    block_t(s, KAHGEL_LIGHT, [mx, mz, 38.0, 34.0], PAD_Y, 7.4);
    block_t(s, STONE_PALE, [mx, mz, 22.0, 18.0], 6.4, 7.55);
    pool(s, [mx, mz, 14.0, 7.6], 7.35);
    cypress(s, [mx - 7.5, mz - 6.0], 7.35, 11.2);
    cypress(s, [mx + 7.5, mz + 6.0], 7.35, 10.6);
    // Grand 19.5 m double-tier four-directional Yazdi badgir overlooking the courtyard.
    rectangular_badgir(
        s,
        RectBadgirSpec {
            centre: [mx + 14.0, mz - 12.0],
            length: 6.4,
            width: 4.8,
            base_y: 7.2,
            top_y: 19.5,
            double_tier: true,
        },
    );
    octagonal_badgir(s, [mx - 14.0, mz + 11.0], 7.2, 16.2, 2.1);
}

/// Single Zoroastrian circular *dakhma* atop an arid desert hillock, keeping its central
/// ossuary well open and hollow.
fn dakhma_hill(s: &mut Site, centre: [f32; 2], peak_y: f32) {
    // Stepped arid stone hillock plateau.
    round_t(
        s,
        STONE_HILL,
        centre,
        &[(52.0, 0.0), (42.0, 8.5), (30.0, 15.8), (22.0, 18.2)],
        16,
    );
    // Outer battered dry-stone enclosure wall keeping the interior hollow.
    ring_t(s, KAHGEL_DARK, centre, [14.8, 17.8], 18.0, peak_y);
    // Concentric sloped stone exposure ring surrounding the hollow central ossuary pit.
    ring_t(s, STONE_PALE, centre, [5.4, 14.8], 18.0, 19.6);
    ring_t(s, BRICK_BUFF, centre, [4.6, 5.6], 18.0, 19.2);
}

/// Rank 940: Yazd Towers of Silence — older eastern dakhma (1650) and western 1856 dakhma,
/// joined by the adobe *kheileh* compound and cistern badgir in the saddle.
pub(super) fn yazd_towers_of_silence(s: &mut Site) {
    let both = s.phase != Some("single");
    block_t(s, STONE_HILL, [0.0, 0.0, 256.0, 136.0], 0.0, PAD_Y);

    // Eastern older dakhma always stands.
    dakhma_hill(s, [76.0, 0.0], 24.0);
    if both {
        dakhma_hill(s, [-76.0, 0.0], 24.0);
    }

    // Adobe *kheileh* funerary pavilions and small cistern badgir in the saddle.
    block_t(s, KAHGEL, [0.0, -18.0, 26.0, 18.0], PAD_Y, 5.8);
    block_t(s, KAHGEL_LIGHT, [-8.0, 22.0, 20.0, 14.0], PAD_Y, 5.2);
    round_t(
        s,
        KAHGEL,
        [18.0, 18.0],
        &[(6.5, PAD_Y), (4.8, 4.4), (0.0, 6.2)],
        12,
    );
    rectangular_badgir(
        s,
        RectBadgirSpec {
            centre: [25.0, 18.0],
            length: 3.4,
            width: 2.6,
            base_y: PAD_Y,
            top_y: 11.4,
            double_tier: false,
        },
    );
}

/// Rank 941: Yazd Atash Behram (1934) — Neo-Achaemenid Zoroastrian Fire Temple with
/// fluted colonnaded portico, golden Faravahar relief, circular pool, and cypress garden.
pub(super) fn yazd_atash_behram(s: &mut Site) {
    block_t(s, KAHGEL_DARK, [0.0, 0.0, 74.0, 62.0], 0.0, PAD_Y);
    block_t(s, GARDEN_LAWN, [0.0, 0.0, 68.0, 56.0], PAD_Y, PAD_Y + 0.2);
    adobe_wall(s, [0.0, 0.0, 70.0, 58.0], PAD_Y, 3.2);

    // Circular turquoise reflecting pool in front (-x = north).
    round_t(
        s,
        STONE_PALE,
        [-14.0, 0.0],
        &[(11.5, PAD_Y), (11.5, 1.15)],
        24,
    );
    round_t(
        s,
        POOL_BLUE,
        [-14.0, 0.0],
        &[(10.2, PAD_Y + 0.1), (10.2, 1.25)],
        24,
    );

    // Flanking cypress trees framing the approach.
    for sz in [-18.0, -13.0, 13.0, 18.0] {
        cypress(s, [-14.0, sz], PAD_Y, 9.6);
        cypress(s, [8.0, sz * 1.15], PAD_Y, 10.4);
    }

    // Neo-Achaemenid temple sanctuary plinth and cream-plastered hall (+x = south).
    let tx = 14.0;
    block_t(s, STONE_PALE, [tx, 0.0, 26.0, 32.0], PAD_Y, 2.2);
    block_t(s, PLASTER_CREAM, [tx + 3.0, 0.0, 18.0, 26.0], 2.0, 10.2);
    block_t(s, STONE_PALE, [tx, 0.0, 24.0, 28.0], 10.0, 11.1);
    // Colonnaded front entrance portico with bull-capital inspired plinths.
    for sz in [-8.4, -3.2, 3.2, 8.4] {
        round_t(
            s,
            STONE_PALE,
            [tx - 9.0, sz],
            &[(1.15, 2.0), (0.85, 2.8), (0.72, 9.6), (1.05, 10.1)],
            12,
        );
    }
    block_t(s, VENT_DARK, [tx - 5.9, 0.0, 0.8, 5.2], 2.2, 7.6);
    // Pediment and golden Faravahar relief crowning the north façade.
    taper_t(
        s,
        PLASTER_CREAM,
        [tx - 7.8, 0.0, 4.6, 18.0],
        10.8,
        12.5,
        [4.6, 8.0],
    );
    block_t(s, GOLD_RELIEF, [tx - 10.2, 0.0, 0.7, 7.2], 10.4, 11.8);
    round_t(
        s,
        GOLD_RELIEF,
        [tx - 10.3, 0.0],
        &[(1.1, 10.4), (1.1, 11.9)],
        8,
    );
}
