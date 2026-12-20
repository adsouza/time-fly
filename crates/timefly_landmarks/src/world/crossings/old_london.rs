//! Old London Bridge (1209–1832), focused on the inhabited 1526 Tudor crossing.
//!
//! Model frame: `+x` runs north from Southwark (`-140`) to the City (`+140`), `+z`
//! runs east/downstream (the side projecting the Chapel of St Thomas), `+y` is
//! height above the Thames water datum (`y = 0`). The cobbled street deck sits at
//! `y = 9.0` m with a continuous unobstructed fly-through corridor down the middle
//! (`|z| <= 2.15`, `y ∈ [9.25, 14.8]`), passing beneath the Southwark Gate, the
//! Drawbridge Gate Tower, and four cross-bridge timbered galleries.
use super::*;

const STONE_ASHLAR: Colour = [146, 136, 118];
const STONE_MOSS: Colour = [98, 108, 82];
const STONE_TRIM: Colour = [194, 184, 162];
const STARLING_TIMBER: Colour = [76, 56, 38];
const STARLING_FILL: Colour = [118, 108, 92];
const COBBLE: Colour = [122, 114, 103];
const PLASTER_CREAM: Colour = [214, 201, 172];
const PLASTER_OCHRE: Colour = [196, 171, 130];
const TIMBER_CLAD: Colour = [164, 140, 106];
const TUDOR_BRICK: Colour = [132, 74, 58];
const ROOF_CLAY: Colour = [138, 60, 40];
const ROOF_DARK_CLAY: Colour = [100, 50, 38];
const ROOF_LEAD: Colour = [72, 84, 98];
const TIMBER_FRAME: Colour = [68, 46, 30];
const WINDOW_DARK: Colour = [40, 44, 50];

const DECK_Y: f32 = 9.0;
const MAX_Z_FOOTPRINT: f32 = 13.75;

#[derive(Clone, Copy)]
struct HouseSpec {
    x0: f32,
    x1: f32,
    side: f32,
    eaves: f32,
    ridge_h: f32,
    river_base: f32,
    wall: Colour,
    upper_wall: Colour,
    roof: Colour,
    gable_faces_river: bool,
    chimney: bool,
    dormer: bool,
}

#[derive(Clone, Copy)]
struct RowConfig {
    x0: f32,
    x1: f32,
    seed: usize,
    taller: f32,
    skip_x_below: f32,
    side_filter: Option<f32>,
}

pub(super) fn build(s: &mut Site) {
    let street = s.phase == Some("street");
    let wide = street || s.phase == Some("great-arch");
    let width = if street { 14.0 } else { 11.0 };

    draw_substructure(s, street, wide, width);
    if street {
        draw_street_parapets(s);
        return;
    }

    draw_southwark_gate(s);
    draw_drawbridge_tower(s);
    draw_chapel(s);
    draw_all_houses(s, wide);
    draw_all_galleries(s);
    draw_open_breaks(s, wide);
}

fn finish_of(c: Colour) -> Finish {
    match c {
        STONE_ASHLAR | STONE_MOSS | STONE_TRIM | STARLING_FILL | COBBLE | PALE => Finish::Stone,
        TUDOR_BRICK => Finish::Brick,
        PLASTER_CREAM => Finish::Whitewash,
        PLASTER_OCHRE => Finish::Plaster,
        TIMBER_CLAD | TIMBER_FRAME | STARLING_TIMBER | OAK => Finish::Timber,
        ROOF_CLAY | ROOF_DARK_CLAY => Finish::RoofTile,
        GLASS => Finish::Glass,
        _ => Finish::Matte,
    }
}

fn block_t(s: &mut Site, c: Colour, rect: [f32; 4], lo: f32, hi: f32) {
    s.with_finish(finish_of(c), |s| s.block(c, rect, lo, hi));
}

fn taper_t(s: &mut Site, c: Colour, rect: [f32; 4], lo: f32, hi: f32, cap: [f32; 2]) {
    s.with_finish(finish_of(c), |s| s.taper(c, rect, lo, hi, cap));
}

fn polygon_t(s: &mut Site, c: Colour, outline: &[Vec2], lo: f32, hi: f32) {
    s.with_finish(finish_of(c), |s| s.polygon(c, outline, lo, hi));
}

fn roundel_t(s: &mut Site, c: Colour, p: [f32; 2], profile: &[(f32, f32)]) {
    s.with_finish(finish_of(c), |s| s.roundel(c, p, profile));
}

fn beam_t(s: &mut Site, c: Colour, a: Vec3, b: Vec3, r: f32) {
    s.with_finish(finish_of(c), |s| s.beam(c, a, b, r));
}

fn rod_t(s: &mut Site, c: Colour, a: Vec3, b: Vec3, r: f32) {
    s.with_finish(finish_of(c), |s| s.rod(c, a, b, r));
}

fn decor_box(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, hi: f32) {
    if l <= 0.0 || w <= 0.0 || hi <= lo {
        return;
    }
    s.with_finish(finish_of(c), |s| {
        s.m.part(c).cuboid(
            Vec3::new(x, (lo + hi) * 0.5, z),
            Vec3::new(l, hi - lo, w),
            Quat::IDENTITY,
        );
    });
}

fn hex_outline(x: f32, half_x: f32, half_z: f32, neg_tip_z: f32, pos_tip_z: f32) -> [Vec2; 6] {
    [
        Vec2::new(x - half_x, -half_z),
        Vec2::new(x, neg_tip_z),
        Vec2::new(x + half_x, -half_z),
        Vec2::new(x + half_x, half_z),
        Vec2::new(x, pos_tip_z),
        Vec2::new(x - half_x, half_z),
    ]
}

fn draw_roof_slab(
    s: &mut Site,
    c: Colour,
    top: [Vec3; 4],
    thick: Vec3,
    out_top: Vec3,
    out_eave: Vec3,
) {
    let bot = top.map(|p| p - thick);
    s.with_finish(finish_of(c), |s| {
        let part = s.m.part(c);
        face(part, &top, out_top);
        face(part, &[bot[0], bot[3], bot[2], bot[1]], -out_top);
        // Eave edge (top[2] -> top[3])
        face(part, &[top[2], top[3], bot[3], bot[2]], out_eave);
        // Side gable verge edges
        let verge_a = (top[0] - top[1]).normalize_or(Vec3::X);
        face(part, &[top[0], bot[0], bot[3], top[3]], verge_a);
        face(part, &[top[1], top[2], bot[2], bot[1]], -verge_a);
    });
}

fn draw_gable_roof(
    s: &mut Site,
    roof: Colour,
    wall: Colour,
    [x, z, l, w]: [f32; 4],
    eaves: f32,
    ridge: f32,
    ridge_along_x: bool,
) {
    let hx = l * 0.5;
    let hz = w * 0.5;
    let thick = Vec3::Y * 0.24;
    let oh_eave = 0.20;
    let oh_verge = 0.16;

    if ridge_along_x {
        let slope = (ridge - eaves) / hz.max(0.5);
        s.with_finish(finish_of(wall), |s| {
            let wp = s.m.part(wall);
            for sx in SIDES {
                let ex = x + sx * hx;
                face(
                    wp,
                    &[
                        Vec3::new(ex, eaves, z - hz),
                        Vec3::new(ex, eaves, z + hz),
                        Vec3::new(ex, ridge, z),
                    ],
                    Vec3::X * sx,
                );
            }
        });
        let vx0 = x - hx - oh_verge;
        let vx1 = x + hx + oh_verge;
        for sz in SIDES {
            let ez = (z + sz * (hz + oh_eave)).clamp(-MAX_Z_FOOTPRINT, MAX_Z_FOOTPRINT);
            let actual_oh = (ez - z).abs() - hz;
            let ey = eaves - slope * actual_oh.max(0.0);
            let top = [
                Vec3::new(vx0, ridge, z),
                Vec3::new(vx1, ridge, z),
                Vec3::new(vx1, ey, ez),
                Vec3::new(vx0, ey, ez),
            ];
            let out_top = Vec3::new(0.0, hz, sz * (ridge - eaves));
            draw_roof_slab(s, roof, top, thick, out_top, Vec3::Z * sz);
        }
        decor_box(
            s,
            roof,
            [x, z, l + 2.0 * oh_verge, 0.36],
            ridge - 0.12,
            ridge + 0.18,
        );
    } else {
        let slope = (ridge - eaves) / hx.max(0.5);
        let z0 = (z - hz).max(-MAX_Z_FOOTPRINT);
        let z1 = (z + hz).min(MAX_Z_FOOTPRINT);
        s.with_finish(finish_of(wall), |s| {
            let wp = s.m.part(wall);
            for (ez, sz) in [(z0, -1.0), (z1, 1.0)] {
                face(
                    wp,
                    &[
                        Vec3::new(x - hx, eaves, ez),
                        Vec3::new(x + hx, eaves, ez),
                        Vec3::new(x, ridge, ez),
                    ],
                    Vec3::Z * sz,
                );
            }
        });
        let vz0 = (z0 - oh_verge).max(-MAX_Z_FOOTPRINT);
        let vz1 = (z1 + oh_verge).min(MAX_Z_FOOTPRINT);
        for sx in SIDES {
            let ex = x + sx * (hx + oh_eave);
            let ey = eaves - slope * oh_eave;
            let top = [
                Vec3::new(x, ridge, vz0),
                Vec3::new(x, ridge, vz1),
                Vec3::new(ex, ey, vz1),
                Vec3::new(ex, ey, vz0),
            ];
            let out_top = Vec3::new(sx * (ridge - eaves), hx, 0.0);
            draw_roof_slab(s, roof, top, thick, out_top, Vec3::X * sx);
        }
        decor_box(
            s,
            roof,
            [x, (vz0 + vz1) * 0.5, 0.36, vz1 - vz0],
            ridge - 0.12,
            ridge + 0.18,
        );
    }

    // Attic collision slices matching the roof prism without overhanging the street.
    let slices = 3;
    let dy = (ridge - eaves) / slices as f32;
    for i in 0..slices {
        let t = (i as f32 + 0.5) / slices as f32;
        let sl = if ridge_along_x {
            l
        } else {
            (l * (1.0 - t)).max(0.4)
        };
        let sw = if ridge_along_x {
            (w * (1.0 - t)).max(0.4)
        } else {
            w
        };
        s.m.collide(
            Vec3::new(x, eaves + (i as f32 + 0.5) * dy, z),
            Vec3::new(sl, dy, sw),
        );
    }
}

fn pointed_arch_bay(s: &mut Site, x_mid: f32, l: f32, w: f32, spring: f32, rise: f32, top: f32) {
    let inv_sqrt3 = 1.0 / 3.0_f32.sqrt();
    s.with_finish(Finish::Stone, |s| {
        s.voussoirs(STONE_ASHLAR, w, s.steps(14, 10, 6), |t| {
            let u = 2.0 * t - 1.0;
            let s_abs = u.abs();
            let y_norm = (4.0 - (1.0 + s_abs).powi(2)).max(0.0).sqrt() * inv_sqrt3;
            (
                Vec3::new(x_mid + u * l * 0.5, top, 0.0),
                spring + rise * y_norm,
            )
        });
    });
}

fn draw_starling(s: &mut Site, x: f32, chapel_pier: bool) {
    let (half_x, half_z, neg_tip, pos_tip) = if chapel_pier {
        (5.4, 8.4, -12.8, 13.9)
    } else {
        (4.2, 7.8, -13.2, 13.2)
    };
    let outer = hex_outline(x, half_x, half_z, neg_tip, pos_tip);
    polygon_t(s, STARLING_TIMBER, &outer, -4.0, 2.0);
    if !s.near() {
        return;
    }
    let inner = hex_outline(x, half_x - 0.45, half_z - 0.4, neg_tip + 0.9, pos_tip - 0.9);
    s.with_finish(Finish::Stone, |s| {
        prism(s.m.part(STARLING_FILL), &inner, 2.0, 2.2, false);
    });
    if s.full() {
        for dz in [-6.5, -3.2, 3.2, 6.5] {
            let z = dz + if chapel_pier && dz > 0.0 { 1.4 } else { 0.0 };
            decor_box(s, TIMBER_FRAME, [x, z, half_x * 1.72, 0.36], 2.15, 2.36);
        }
        decor_box(
            s,
            TIMBER_FRAME,
            [
                x,
                (neg_tip + pos_tip) * 0.5,
                0.34,
                (pos_tip - neg_tip) * 0.86,
            ],
            2.15,
            2.34,
        );
    }
}

fn draw_normal_pier(s: &mut Site, x: f32, width: f32) {
    draw_starling(s, x, false);
    let moss = hex_outline(x, 3.1, 5.5, -8.0, 8.0);
    polygon_t(s, STONE_MOSS, &moss, 1.9, 3.2);
    let shaft = hex_outline(x, 2.8, 5.5, -7.6, 7.6);
    polygon_t(s, STONE_ASHLAR, &shaft, 3.2, 6.2);
    for sz in SIDES {
        taper_t(s, STONE_TRIM, [x, sz * 6.4, 5.2, 2.4], 6.2, 7.0, [1.6, 0.4]);
    }
    block_t(s, STONE_ASHLAR, [x, 0.0, 5.2, width], 6.0, DECK_Y);
}

fn draw_chapel_pier(s: &mut Site, x: f32, wide: bool) {
    draw_starling(s, x, true);
    // Normal cutwater pier beneath the roadway so flanking pointed arches stay open.
    let moss_main = hex_outline(x, 3.1, 2.8, -8.0, 2.8);
    polygon_t(s, STONE_MOSS, &moss_main, 1.9, 3.2);
    let shaft_main = hex_outline(x, 2.8, 3.0, -7.6, 3.0);
    polygon_t(s, STONE_ASHLAR, &shaft_main, 3.2, 6.2);
    taper_t(s, STONE_TRIM, [x, -6.5, 5.2, 2.4], 6.2, 7.0, [1.6, 0.4]);
    block_t(s, STONE_ASHLAR, [x, 0.0, 5.2, 11.0], 6.0, DECK_Y);

    // Enlarged downstream undercroft projecting east to carry the Chapel of St Thomas.
    let left_x = if wide { x - 2.8 } else { x - 8.5 };
    let moss = [
        Vec2::new(left_x, 2.8),
        Vec2::new(x + 8.5, 2.8),
        Vec2::new(x + 8.5, 11.4),
        Vec2::new(x, 13.7),
        Vec2::new(left_x, 11.4),
    ];
    polygon_t(s, STONE_MOSS, &moss, 1.9, 3.4);
    let inner_x = if wide { x - 2.6 } else { x - 8.2 };
    let body = [
        Vec2::new(inner_x, 3.0),
        Vec2::new(x + 8.2, 3.0),
        Vec2::new(x + 8.2, 11.2),
        Vec2::new(x, 13.4),
        Vec2::new(inner_x, 11.2),
    ];
    polygon_t(s, STONE_ASHLAR, &body, 3.4, DECK_Y);
    if wide {
        // Corbelled downstream shelf supporting the Chapel's south-west corner past the Great Arch.
        block_t(s, STONE_ASHLAR, [x - 5.6, 8.6, 6.0, 5.4], 7.4, DECK_Y);
    }
    decor_box(
        s,
        STONE_TRIM,
        [
            (inner_x + x + 8.2) * 0.5,
            8.2,
            (x + 8.2 - inner_x) + 0.6,
            10.6,
        ],
        8.65,
        9.02,
    );
    if s.full() {
        for (ex, sx) in [(inner_x - 0.06, -1.0), (x + 8.26, 1.0)] {
            for z in [6.8, 9.4] {
                decor_box(s, STONE_TRIM, [ex, z, 0.25, 1.3], 4.8, 6.9);
                decor_box(s, WINDOW_DARK, [ex + sx * 0.08, z, 0.14, 0.8], 5.1, 6.6);
            }
        }
        decor_box(s, STONE_TRIM, [x, 12.6, 1.5, 0.4], 4.8, 7.0);
        decor_box(s, WINDOW_DARK, [x, 12.76, 0.9, 0.18], 5.1, 6.7);
    }
}

fn draw_drawbridge(s: &mut Site, x_mid: f32) {
    block_t(s, OAK, [x_mid, 0.0, 9.2, 8.6], 8.4, DECK_Y);
    decor_box(s, TIMBER_FRAME, [x_mid, 0.0, 9.0, 8.4], 7.8, 8.4);
    for sz in SIDES {
        let z = sz * 4.1;
        block_t(s, TIMBER_FRAME, [x_mid, z, 9.0, 0.42], DECK_Y, 10.2);
        if s.near() {
            // Balance beam extending south from the Drawbridge Gate Tower upper chamber.
            let root = Vec3::new(-56.0, 21.0, sz * 3.4);
            let tip = Vec3::new(-67.0, 18.8, sz * 3.4);
            beam_t(s, TIMBER_FRAME, root, tip, 0.28);
            rod_t(s, IRON, tip, Vec3::new(-67.0, 9.1, sz * 3.4), 0.09);
            decor_box(s, TIMBER_FRAME, [x_mid - 4.3, z, 0.46, 0.52], 9.0, 10.45);
            decor_box(s, TIMBER_FRAME, [x_mid + 4.3, z, 0.46, 0.52], 9.0, 10.45);
        }
    }
    if s.full() {
        for k in 0..5 {
            let bx = x_mid - 3.6 + k as f32 * 1.8;
            decor_box(s, TIMBER_FRAME, [bx, 0.0, 0.34, 8.8], 7.65, 7.85);
        }
    }
}

fn draw_substructure(s: &mut Site, street: bool, wide: bool, width: f32) {
    for i in 0..=20 {
        let x = (i as f32 - 10.0) * 14.0;
        if wide && i == 10 {
            continue;
        }
        if i == 0 || i == 20 {
            block_t(s, STONE_ASHLAR, [x, 0.0, 9.0, width + 1.4], -4.0, DECK_Y);
        } else if i == 11 && !street {
            draw_chapel_pier(s, x, wide);
        } else {
            draw_normal_pier(s, x, width);
        }
        if i == 20 {
            break;
        }
        if i == 5 && !street {
            draw_drawbridge(s, x + 7.0);
        } else if i == 9 && wide {
            // Great Arch replaces Pier 10 and spans 28 m centre-to-centre.
            pointed_arch_bay(s, x + 14.0, 22.8, width, 3.0, 5.1, DECK_Y);
        } else if wide && i == 10 {
            continue;
        } else {
            pointed_arch_bay(s, x + 7.0, 9.2, width, 3.0, 4.8, DECK_Y);
        }
    }
    if street {
        decor_box(s, COBBLE, [0.0, 0.0, 286.0, 12.6], 8.92, 9.03);
    } else {
        // Leave the oak drawbridge planks exposed across x ∈ [-67.6, -58.4].
        decor_box(s, COBBLE, [-105.3, 0.0, 75.4, 5.2], 8.92, 9.03);
        decor_box(s, COBBLE, [42.3, 0.0, 201.4, 5.2], 8.92, 9.03);
    }
}

fn draw_street_parapets(s: &mut Site) {
    for i in 0..=20 {
        let x = (i as f32 - 10.0) * 14.0;
        for z in [-6.8, 6.8] {
            if i < 20 {
                block_t(s, STONE_TRIM, [x + 7.0, z, 14.0, 0.55], DECK_Y, 10.2);
                decor_box(s, STONE_ASHLAR, [x + 7.0, z, 14.0, 0.72], 10.1, 10.32);
            }
            if i % 3 == 0 {
                roundel_t(
                    s,
                    STONE_ASHLAR,
                    [x, z],
                    &[(1.7, 8.0), (1.7, 12.0), (0.3, 13.0)],
                );
            }
        }
    }
}

fn draw_southwark_gate(s: &mut Site) {
    let cx = -126.0;
    for sz in SIDES {
        let z = sz * 5.4;
        block_t(s, STONE_ASHLAR, [cx, z, 10.0, 5.6], DECK_Y, 23.2);
        decor_box(s, STONE_TRIM, [cx, z, 10.4, 6.0], 22.75, 23.3);
        decor_box(s, STONE_TRIM, [cx, z, 10.25, 5.85], 15.6, 16.0);
        if s.near() {
            for dx in [-4.0, -1.3, 1.3, 4.0] {
                decor_box(s, STONE_ASHLAR, [cx + dx, sz * 7.85, 1.6, 0.7], 23.3, 24.4);
                decor_box(s, STONE_ASHLAR, [cx + dx, sz * 2.95, 1.6, 0.7], 23.3, 24.4);
            }
            for ex in [cx - 5.05, cx + 5.05] {
                decor_box(s, WINDOW_DARK, [ex, z, 0.16, 0.55], 12.2, 14.6);
                decor_box(s, WINDOW_DARK, [ex, z, 0.16, 0.75], 17.8, 20.4);
            }
            for dx in [-2.6, 2.6] {
                decor_box(s, WINDOW_DARK, [cx + dx, sz * 8.24, 0.75, 0.16], 18.0, 20.5);
                decor_box(s, WINDOW_DARK, [cx + dx, sz * 8.24, 0.55, 0.16], 12.4, 14.8);
            }
        }
    }
    // Central vaulted gate arch spanning overhead; portal y = 9.0..15.6 stays wide open.
    block_t(s, STONE_ASHLAR, [cx, 0.0, 10.0, 5.4], 16.0, 22.8);
    decor_box(s, STONE_TRIM, [cx, 0.0, 10.35, 5.5], 22.4, 23.0);
    for ex in [cx - 5.08, cx + 5.08] {
        decor_box(s, STONE_TRIM, [ex, 0.0, 0.34, 5.4], 15.6, 16.25);
        decor_box(s, TIMBER_FRAME, [ex, 0.0, 0.22, 4.9], 15.5, 15.85);
        if s.near() {
            decor_box(s, WINDOW_DARK, [ex, 0.0, 0.18, 1.4], 17.6, 20.6);
            decor_box(s, STONE_TRIM, [ex, 0.0, 0.22, 1.75], 20.55, 20.9);
        }
    }
    if s.near() {
        for dx in [-3.4, 0.0, 3.4] {
            for sz in SIDES {
                decor_box(s, STONE_ASHLAR, [cx + dx, sz * 2.2, 1.6, 0.7], 23.0, 24.1);
            }
        }
    }
}

fn draw_drawbridge_tower(s: &mut Site) {
    let cx = -50.0;
    for sz in SIDES {
        let z = sz * 5.5;
        block_t(s, STONE_ASHLAR, [cx, z, 12.0, 5.8], DECK_Y, 20.0);
        decor_box(s, STONE_TRIM, [cx, z, 12.4, 6.2], 19.7, 20.2);
        // Jettied Tudor upper guard storey.
        block_t(s, PLASTER_CREAM, [cx, sz * 5.65, 12.4, 6.3], 20.0, 27.0);
        decor_box(s, TIMBER_FRAME, [cx, sz * 5.65, 12.6, 6.45], 23.3, 23.7);
        decor_box(s, TIMBER_FRAME, [cx, sz * 5.65, 12.6, 6.45], 26.75, 27.15);
    }
    // Central chamber above the flyable drawbridge portal (y = 9.0..15.8 clear).
    block_t(s, STONE_ASHLAR, [cx, 0.0, 12.0, 5.4], 16.2, 20.0);
    block_t(s, PLASTER_CREAM, [cx, 0.0, 12.4, 5.6], 20.0, 27.0);
    decor_box(s, STONE_TRIM, [cx, 0.0, 12.3, 5.5], 15.8, 16.35);
    draw_gable_roof(
        s,
        ROOF_LEAD,
        PLASTER_CREAM,
        [cx, 0.0, 12.0, 17.0],
        27.0,
        29.8,
        true,
    );

    if s.near() {
        for dx in [-4.5, -1.5, 1.5, 4.5] {
            for sz in SIDES {
                // Lower stone tower recessed lancet slits.
                decor_box(s, WINDOW_DARK, [cx + dx, sz * 8.42, 0.72, 0.16], 11.8, 14.6);
                decor_box(s, WINDOW_DARK, [cx + dx, sz * 8.42, 0.72, 0.16], 16.4, 18.6);
                // Upper Tudor storey mullioned windows.
                decor_box(s, WINDOW_DARK, [cx + dx, sz * 8.83, 1.15, 0.16], 21.0, 22.8);
                decor_box(s, WINDOW_DARK, [cx + dx, sz * 8.83, 1.15, 0.16], 24.4, 26.2);
            }
        }
        // Horizontal stone mid-band across the lower stone tower faces.
        decor_box(s, STONE_TRIM, [cx, 0.0, 12.25, 17.05], 15.2, 15.65);
        for ex in [cx - 6.22, cx + 6.22] {
            for z in [-5.8, -2.8, 0.0, 2.8, 5.8] {
                decor_box(s, WINDOW_DARK, [ex, z, 0.16, 1.2], 21.0, 22.8);
                decor_box(s, WINDOW_DARK, [ex, z, 0.16, 1.2], 24.4, 26.2);
            }
        }
        // Four corner turrets with lead ogee cupolas and gilded finials.
        for dx in [-5.2, 5.2] {
            for sz in SIDES {
                let tx = cx + dx;
                let tz = sz * 7.8;
                roundel_t(s, STONE_TRIM, [tx, tz], &[(1.35, 18.5), (1.35, 27.2)]);
                roundel_t(
                    s,
                    ROOF_LEAD,
                    [tx, tz],
                    &[(1.5, 27.2), (1.28, 28.6), (0.68, 29.8), (0.12, 30.8)],
                );
                decor_box(s, GOLD, [tx, tz, 0.22, 0.22], 30.8, 31.6);
            }
        }
    }
    if s.full() {
        for dx in [-5.9, -2.0, 2.0, 5.9] {
            decor_box(s, TIMBER_FRAME, [cx + dx, -8.82, 0.28, 0.22], 20.0, 27.0);
            decor_box(s, TIMBER_FRAME, [cx + dx, 8.82, 0.28, 0.22], 20.0, 27.0);
        }
        // South-facing parapet pikes (historically displayed on the Drawbridge Gate).
        for k in 0..7 {
            let z = -6.0 + k as f32 * 2.0;
            rod_t(
                s,
                IRON,
                Vec3::new(-56.0, 27.4, z),
                Vec3::new(-56.25, 30.2, z),
                0.06,
            );
        }
    }
}

fn draw_chapel(s: &mut Site) {
    let cx = 14.0;
    let cz = 7.2;
    // Perpendicular Gothic nave; inner west face at z = 3.0 widens the chapel forecourt.
    block_t(s, STONE_ASHLAR, [cx, cz, 17.6, 8.4], DECK_Y, 22.0);
    // Polygonal 3-sided east sanctuary apse projecting downstream.
    let apse = [
        Vec2::new(8.5, 11.4),
        Vec2::new(19.5, 11.4),
        Vec2::new(17.5, 13.2),
        Vec2::new(10.5, 13.2),
    ];
    polygon_t(s, STONE_ASHLAR, &apse, DECK_Y, 21.4);
    taper_t(s, ROOF_LEAD, [cx, 12.1, 10.6, 2.4], 21.4, 25.4, [4.6, 0.5]);

    draw_gable_roof(
        s,
        ROOF_LEAD,
        STONE_ASHLAR,
        [cx, cz, 17.6, 8.4],
        22.0,
        26.6,
        false,
    );

    // Slender Gothic bell-turret / flèche spire drawn at ALL LODs (exact top_m = 33.0 m).
    roundel_t(s, STONE_TRIM, [9.5, cz], &[(1.55, 24.5), (1.45, 27.4)]);
    roundel_t(s, DARK, [9.5, cz], &[(1.18, 27.4), (1.18, 29.2)]);
    roundel_t(
        s,
        ROOF_LEAD,
        [9.5, cz],
        &[(1.45, 29.2), (0.72, 31.0), (0.10, 32.6)],
    );
    decor_box(s, GOLD, [9.5, cz, 0.20, 0.20], 32.6, 33.0);

    if !s.near() {
        return;
    }
    // Pale stone parapet cornice around the Chapel nave walls.
    decor_box(s, STONE_TRIM, [cx, cz, 18.0, 8.85], 21.6, 22.1);
    decor_box(s, STONE_TRIM, [cx, 12.2, 11.1, 2.3], 21.0, 21.45);
    // Tall arched Gothic lancet windows on east apse and flanks.
    for x in [9.4_f32, 14.0, 18.6] {
        let wz = if (x - 14.0).abs() < 1.0 { 13.26 } else { 12.6 };
        decor_box(s, STONE_TRIM, [x, wz, 2.15, 0.34], 11.6, 20.3);
        decor_box(s, GLASS, [x, wz + 0.1, 1.45, 0.2], 12.1, 19.7);
        decor_box(s, STONE_TRIM, [x, wz + 0.16, 0.18, 0.18], 12.1, 19.7);
    }
    for sx in SIDES {
        for z in [5.2, 8.8] {
            let ex = cx + sx * 8.85;
            decor_box(s, STONE_TRIM, [ex, z, 0.28, 1.9], 12.0, 20.0);
            decor_box(s, GLASS, [ex + sx * 0.08, z, 0.18, 1.25], 12.4, 19.6);
        }
    }
    // West portal & lancet facing the bridge roadway forecourt.
    decor_box(s, STONE_TRIM, [cx, 2.94, 3.0, 0.28], 9.0, 13.4);
    decor_box(s, TIMBER_FRAME, [cx, 2.86, 2.1, 0.18], 9.0, 12.6);
    decor_box(s, STONE_TRIM, [cx, 2.94, 2.2, 0.26], 14.4, 20.2);
    decor_box(s, GLASS, [cx, 2.86, 1.5, 0.18], 14.8, 19.8);

    if s.full() {
        for dx in [-8.7, -3.5, 3.5, 8.7] {
            for z in [3.3, 11.2] {
                decor_box(s, STONE_TRIM, [cx + dx, z, 0.9, 1.05], DECK_Y, 21.6);
                decor_box(s, STONE_TRIM, [cx + dx, z, 0.65, 0.65], 21.6, 23.2);
            }
        }
        for ex in [10.4, 17.6] {
            decor_box(s, STONE_TRIM, [ex, 13.15, 0.75, 0.75], DECK_Y, 21.2);
            decor_box(s, STONE_TRIM, [ex, 13.15, 0.5, 0.5], 21.2, 22.8);
        }
        // Subtle leaded window tracery crossbars on west and east windows.
        decor_box(s, STONE_TRIM, [cx, 2.81, 1.6, 0.16], 17.1, 17.4);
        decor_box(s, STONE_TRIM, [cx, 13.38, 1.45, 0.16], 16.0, 16.3);
        decor_box(s, GOLD, [9.5, cz, 0.75, 0.12], 32.72, 32.86);
    }
}

fn house_palette(idx: usize) -> (Colour, Colour, Colour) {
    let walls = [PLASTER_CREAM, PLASTER_OCHRE, TIMBER_CLAD, TUDOR_BRICK];
    let roofs = [ROOF_CLAY, ROOF_DARK_CLAY, ROOF_CLAY];
    let w = walls[idx % walls.len()];
    // Keep ground floor unified or timber-toned instead of stark orange-over-cream stripes.
    let ground = if idx.is_multiple_of(4) {
        TIMBER_CLAD
    } else {
        w
    };
    (ground, w, roofs[idx % roofs.len()])
}

fn draw_house_windows(
    s: &mut Site,
    spec: &HouseSpec,
    lo: f32,
    hi: f32,
    river_z: f32,
    street_z: f32,
) {
    let cx = (spec.x0 + spec.x1) * 0.5;
    let l = spec.x1 - spec.x0;
    let count = if l >= 6.8 { 3 } else { 2 };
    let wy0 = lo + 0.75;
    let wy1 = (hi - 0.65).max(wy0 + 1.0);
    for k in 0..count {
        let wx = spec.x0 + l * (k as f32 + 0.5) / count as f32;
        decor_box(
            s,
            WINDOW_DARK,
            [wx, river_z + spec.side * 0.06, 0.95, 0.14],
            wy0,
            wy1,
        );
        decor_box(
            s,
            WINDOW_DARK,
            [wx, street_z - spec.side * 0.06, 0.9, 0.14],
            wy0,
            wy1,
        );
        if s.full() {
            decor_box(
                s,
                TIMBER_FRAME,
                [wx, river_z + spec.side * 0.11, 1.15, 0.16],
                wy0 - 0.16,
                wy0,
            );
            decor_box(
                s,
                TIMBER_FRAME,
                [wx, street_z - spec.side * 0.11, 1.08, 0.16],
                wy0 - 0.16,
                wy0,
            );
        }
    }
    if s.full() {
        for dx in [-l * 0.48, 0.0, l * 0.48] {
            decor_box(
                s,
                TIMBER_FRAME,
                [cx + dx, river_z + spec.side * 0.05, 0.24, 0.14],
                lo,
                hi,
            );
            decor_box(
                s,
                TIMBER_FRAME,
                [cx + dx, street_z - spec.side * 0.05, 0.22, 0.14],
                lo,
                hi,
            );
        }
    }
}

fn draw_house(s: &mut Site, spec: HouseSpec) {
    let cx = (spec.x0 + spec.x1) * 0.5;
    let l = spec.x1 - spec.x0;
    let side = spec.side;
    let river_top = (spec.river_base + 0.85).min(8.4);

    if !s.near() {
        let z_in = side * 2.55;
        let z_out = side * river_top;
        let z_mid = (z_in + z_out) * 0.5;
        let w = (z_out - z_in).abs();
        block_t(s, spec.wall, [cx, z_mid, l, w], DECK_Y, spec.eaves);
        draw_gable_roof(
            s,
            spec.roof,
            spec.upper_wall,
            [cx, z_mid, l, w],
            spec.eaves,
            spec.eaves + spec.ridge_h,
            !spec.gable_faces_river,
        );
        return;
    }

    // Cantilevered struts supporting the riverward overhang from the stone spandrel.
    let strut_z = side * (spec.river_base - 0.3);
    let strut_xs: &[f32] = if l >= 6.8 {
        &[-l * 0.36, 0.0, l * 0.36]
    } else {
        &[-l * 0.34, l * 0.34]
    };
    for &dx in strut_xs {
        let a = Vec3::new(cx + dx, 8.9, strut_z);
        let b = Vec3::new(cx + dx, 6.1, side * 5.3);
        if s.full() {
            beam_t(s, TIMBER_FRAME, a, b, 0.27);
        } else {
            rod_t(s, TIMBER_FRAME, a, b, 0.26);
        }
    }
    let plate_z = side * (5.3 + spec.river_base) * 0.5;
    decor_box(
        s,
        TIMBER_FRAME,
        [cx, plate_z, l, (spec.river_base - 5.3).max(0.5)],
        8.65,
        9.0,
    );

    // Ground floor (inner face at |z| = 2.6, keeping street corridor spacious).
    let g_in = 2.6;
    let g_w = spec.river_base - g_in;
    let g_mid = side * (g_in + g_w * 0.5);
    block_t(s, spec.wall, [cx, g_mid, l, g_w], DECK_Y, 12.6);
    decor_box(s, WINDOW_DARK, [cx, side * 2.57, l * 0.66, 0.14], 9.1, 11.6);
    decor_box(
        s,
        TIMBER_FRAME,
        [cx, side * 2.54, l * 0.96, 0.22],
        11.6,
        12.0,
    );
    if s.full() {
        // Timber mullions on street shopfronts and ground-floor framing on the river face.
        for dx in [-l * 0.16, l * 0.16] {
            decor_box(
                s,
                TIMBER_FRAME,
                [cx + dx, side * 2.52, 0.16, 0.18],
                9.1,
                11.6,
            );
        }
        decor_box(
            s,
            TIMBER_FRAME,
            [cx, side * 2.52, l * 0.68, 0.18],
            10.6,
            10.82,
        );
        for dx in [-l * 0.46, l * 0.46] {
            decor_box(
                s,
                TIMBER_FRAME,
                [cx + dx, side * (spec.river_base + 0.05), 0.24, 0.14],
                DECK_Y,
                12.6,
            );
        }
        decor_box(
            s,
            WINDOW_DARK,
            [cx, side * (spec.river_base + 0.06), 1.05, 0.14],
            9.9,
            11.8,
        );
    }

    // Middle and top jettied storeys.
    let mid_y = 12.6 + (spec.eaves - 12.6) * 0.52;
    let m_in = 2.42;
    let m_out = (spec.river_base + 0.45).min(8.15);
    let m_w = m_out - m_in;
    block_t(
        s,
        spec.upper_wall,
        [cx, side * (m_in + m_w * 0.5), l, m_w],
        12.6,
        mid_y,
    );
    decor_box(
        s,
        TIMBER_FRAME,
        [cx, side * (m_in + m_w * 0.5), l + 0.08, m_w + 0.2],
        12.5,
        12.85,
    );
    draw_house_windows(s, &spec, 12.85, mid_y - 0.15, side * m_out, side * m_in);

    let t_in = 2.32;
    let t_w = river_top - t_in;
    let t_mid = side * (t_in + t_w * 0.5);
    block_t(s, spec.upper_wall, [cx, t_mid, l, t_w], mid_y, spec.eaves);
    decor_box(
        s,
        TIMBER_FRAME,
        [cx, t_mid, l + 0.08, t_w + 0.2],
        mid_y - 0.15,
        mid_y + 0.2,
    );
    draw_house_windows(
        s,
        &spec,
        mid_y + 0.2,
        spec.eaves - 0.1,
        side * river_top,
        side * t_in,
    );

    let ridge = spec.eaves + spec.ridge_h;
    draw_gable_roof(
        s,
        spec.roof,
        spec.upper_wall,
        [cx, t_mid, l, t_w],
        spec.eaves,
        ridge,
        !spec.gable_faces_river,
    );

    if s.full() && spec.dormer && !spec.gable_faces_river {
        let dz = side * (river_top - 0.7);
        decor_box(
            s,
            spec.upper_wall,
            [cx, dz, 1.9, 1.6],
            spec.eaves + 0.2,
            spec.eaves + 1.9,
        );
        decor_box(
            s,
            WINDOW_DARK,
            [cx, dz + side * 0.82, 0.95, 0.14],
            spec.eaves + 0.45,
            spec.eaves + 1.65,
        );
        decor_box(
            s,
            spec.roof,
            [cx, dz, 2.2, 1.85],
            spec.eaves + 1.9,
            spec.eaves + 2.35,
        );
    }

    if spec.chimney {
        let ch_x = cx + side * l * 0.22;
        let ch_z = side * (river_top - 1.6);
        let ch_top = ridge + 1.8 + ((cx.abs() as usize) % 3) as f32 * 0.45;
        decor_box(
            s,
            TUDOR_BRICK,
            [ch_x, ch_z, 0.95, 0.95],
            spec.eaves + 0.5,
            ch_top,
        );
        decor_box(
            s,
            STONE_TRIM,
            [ch_x, ch_z, 1.22, 1.22],
            ch_top - 0.28,
            ch_top + 0.08,
        );
    }
}

fn emit_row(s: &mut Site, cfg: RowConfig) {
    let mut x = cfg.x0;
    let mut k = cfg.seed;
    while x < cfg.x1 - 3.5 {
        let w = (5.8 + ((k * 17 + 5) % 23) as f32 * 0.1).min(cfg.x1 - x);
        let next_x = x + w;
        if x >= cfg.skip_x_below {
            for side in SIDES {
                if cfg.side_filter.is_some_and(|f| (f - side).abs() > 0.1) {
                    continue;
                }
                let h_idx = k * 3 + usize::from(side > 0.0);
                let (wall, upper_wall, roof) = house_palette(h_idx);
                let eaves = 17.0 + cfg.taller + ((h_idx * 7) % 5) as f32 * 0.95;
                let ridge_h = 3.5 + ((h_idx * 11) % 4) as f32 * 0.35;
                let river_base = 6.9 + ((h_idx * 5) % 4) as f32 * 0.22;
                let gable_faces_river = h_idx % 4 != 1;
                draw_house(
                    s,
                    HouseSpec {
                        x0: x + 0.08,
                        x1: next_x - 0.08,
                        side,
                        eaves,
                        ridge_h,
                        river_base,
                        wall,
                        upper_wall,
                        roof,
                        gable_faces_river,
                        chimney: h_idx % 5 < 3,
                        dormer: !gable_faces_river,
                    },
                );
            }
        }
        x = next_x;
        k += 1;
    }
}

fn draw_all_houses(s: &mut Site, wide: bool) {
    // South approach houses: covers (-136, 12, 4) for the stage-loss test.
    for side in SIDES {
        let (wall, upper_wall, roof) = house_palette(usize::from(side > 0.0));
        draw_house(
            s,
            HouseSpec {
                x0: -139.5,
                x1: -131.5,
                side,
                eaves: 18.2,
                ridge_h: 3.9,
                river_base: 7.5,
                wall,
                upper_wall,
                roof,
                gable_faces_river: true,
                chimney: true,
                dormer: false,
            },
        );
    }
    emit_row(
        s,
        RowConfig {
            x0: -120.5,
            x1: -72.0,
            seed: 2,
            taller: 0.0,
            skip_x_below: -200.0,
            side_filter: None,
        },
    );
    emit_row(
        s,
        RowConfig {
            x0: -43.5,
            x1: -12.0,
            seed: 11,
            taller: 0.5,
            skip_x_below: -200.0,
            side_filter: None,
        },
    );
    emit_row(
        s,
        RowConfig {
            x0: -2.0,
            x1: 25.0,
            seed: 19,
            taller: 0.6,
            skip_x_below: if wide { 14.0 } else { -200.0 },
            side_filter: Some(-1.0),
        },
    );
    emit_row(
        s,
        RowConfig {
            x0: 25.5,
            x1: 74.0,
            seed: 27,
            taller: 0.8,
            skip_x_below: -200.0,
            side_filter: None,
        },
    );
    emit_row(
        s,
        RowConfig {
            x0: 82.5,
            x1: 138.5,
            seed: 37,
            taller: 1.5,
            skip_x_below: -200.0,
            side_filter: None,
        },
    );
}

fn draw_cross_bridge_gallery(s: &mut Site, x0: f32, x1: f32, eaves: f32, turrets: bool) {
    let cx = (x0 + x1) * 0.5;
    let l = x1 - x0;
    let soffit = 15.6;
    block_t(s, PLASTER_CREAM, [cx, 0.0, l, 5.2], soffit, eaves);
    draw_gable_roof(
        s,
        ROOF_CLAY,
        PLASTER_CREAM,
        [cx, 0.0, l, 5.2],
        eaves,
        eaves + 3.6,
        false,
    );

    if !s.near() {
        return;
    }
    decor_box(
        s,
        TIMBER_FRAME,
        [cx, 0.0, l + 0.14, 5.34],
        soffit - 0.1,
        soffit + 0.25,
    );
    decor_box(
        s,
        TIMBER_FRAME,
        [cx, 0.0, l + 0.14, 5.34],
        eaves - 0.25,
        eaves + 0.08,
    );
    for ex in [x0 - 0.05, x1 + 0.05] {
        for z in [-1.45, 0.0, 1.45] {
            decor_box(
                s,
                WINDOW_DARK,
                [ex, z, 0.14, 0.95],
                soffit + 1.1,
                eaves - 0.9,
            );
        }
        if s.full() {
            for z in [-2.25, -0.72, 0.72, 2.25] {
                decor_box(s, TIMBER_FRAME, [ex, z, 0.16, 0.22], soffit, eaves);
            }
        }
    }
    // Visual-only angled oak knee braces beneath the gallery soffit.
    for ex in [x0 + 0.6, x1 - 0.6] {
        for sz in SIDES {
            rod_t(
                s,
                TIMBER_FRAME,
                Vec3::new(ex, soffit - 1.0, sz * 2.55),
                Vec3::new(ex, soffit + 0.05, sz * 1.95),
                0.15,
            );
        }
    }
    if turrets {
        for dx in [-l * 0.42, l * 0.42] {
            for sz in SIDES {
                let tx = cx + dx;
                let tz = sz * 2.4;
                roundel_t(
                    s,
                    STONE_TRIM,
                    [tx, tz],
                    &[(0.85, eaves - 0.5), (0.85, eaves + 1.6)],
                );
                roundel_t(
                    s,
                    ROOF_LEAD,
                    [tx, tz],
                    &[(0.95, eaves + 1.6), (0.5, eaves + 2.8), (0.1, eaves + 3.6)],
                );
            }
        }
    }
}

fn draw_all_galleries(s: &mut Site) {
    draw_cross_bridge_gallery(s, -96.5, -89.5, 22.0, false);
    draw_cross_bridge_gallery(s, -29.0, -22.0, 22.4, false);
    draw_cross_bridge_gallery(s, 52.0, 59.5, 22.8, false);
    draw_cross_bridge_gallery(s, 111.0, 119.5, 23.2, true);
}

fn draw_open_parapet(s: &mut Site, x0: f32, x1: f32, side: f32) {
    let cx = (x0 + x1) * 0.5;
    let l = x1 - x0;
    let z = side * 5.25;
    block_t(s, STONE_ASHLAR, [cx, z, l, 0.55], DECK_Y, 10.35);
    decor_box(s, STONE_TRIM, [cx, z, l + 0.1, 0.72], 10.25, 10.5);
}

fn draw_open_breaks(s: &mut Site, wide: bool) {
    // Mid-bridge open viewing break (widened around Great Arch in 1759 phase).
    let east_end = 4.0;
    let west_start = -12.0;
    let west_end = if wide { 14.0 } else { -2.0 };
    draw_open_parapet(s, west_start, east_end, 1.0);
    draw_open_parapet(s, west_start, west_end, -1.0);
    // North open viewing break matching Samuel Scott's painting.
    draw_open_parapet(s, 74.0, 82.0, 1.0);
    draw_open_parapet(s, 74.0, 82.0, -1.0);
}
