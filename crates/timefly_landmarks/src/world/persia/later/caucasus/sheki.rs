//! The summer palace of the khans of Sheki, one room deep, with a front made of windows: small
//! pieces of coloured glass held in a net of wood with no nail and no glue.
//!
//! `+z` is the front, a little west of south.
use super::*;

const WALLS: Colour = [222, 204, 170];
const BRICK_RED: Colour = [176, 110, 80];
const SKY: Colour = [70, 116, 158];
const ROSE: Colour = [186, 82, 72];
const OCHRE: Colour = [206, 160, 82];
const WOOD: Colour = [122, 80, 50];
const ROOF_CLAY: Colour = [160, 88, 62];
const HALF: Vec2 = Vec2::new(16., 4.6);
const FLOOR: [f32; 2] = [0.9, 5.2];
const EAVES: f32 = 9.4;

pub(super) fn palace(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    s.block(TURF, [0., 0., 48., 56.], 0., LOW);
    s.block(FLAGS, [0., 9.4, 42., 8.], 0., LOW + 0.05);
    let [l, w] = (2. * HALF).to_array();
    s.block(BRICK_RED, [0., 0., l + 0.6, w + 0.6], 0., FLOOR[0]);
    // The front steps back in two tall niches.
    s.block(WALLS, [0., -1., l, w - 2.], FLOOR[0], EAVES);
    for (x, wide) in [(0., 10.4), (-13.2, 5.6), (13.2, 5.6)] {
        s.block(WALLS, [x, HALF.y - 1., wide, 2.], FLOOR[0], EAVES);
    }
    for x in [-7.8, 7.8] {
        niche(s, x);
    }
    front(s);
    back(s);
    s.block(WOOD, [0., 0., l + 3.4, w + 3.4], EAVES, EAVES + 0.3);
    hip(s, ROOF_CLAY, [0., 0., l + 2.6, w + 2.6], EAVES + 0.3, 3.2);
    garden(s, stage);
}

/// A niche two floors high, with a balcony half way and a white and gold honeycomb over each part.
fn niche(s: &mut Site, x: f32) {
    let z = HALF.y - 2.;
    s.block(OCHRE, [x, z + 0.9, 5., 1.7], FLOOR[1] - 0.5, FLOOR[1]);
    for lo in FLOOR {
        s.panel(WOOD, Vec2::new(x, z), Vec2::Y, [1.7, 2.7], lo);
        if s.near() {
            for i in 0..3 {
                let t = i as f32;
                let y = lo + 3. + 0.32 * t;
                let c = if i % 2 == 0 { [238, 232, 214] } else { OCHRE };
                s.block(c, [x, z + 0.2 + 0.28 * t, 5.2, 0.4 + 0.56 * t], y, y + 0.32);
            }
            for u in [-1.7, 1.7] {
                s.panel(SKY, Vec2::new(x + u, z), Vec2::Y, [1.1, 2.4], lo + 0.3);
            }
        }
    }
    let y = FLOOR[1];
    s.block(WOOD, [x, HALF.y - 0.1, 5.2, 0.1], y + 0.8, y + 0.9);
    for i in 0..s.steps(13, 7, 0) {
        let n = s.steps(13, 7, 1);
        let u = x + 5. * ((i as f32 + 0.5) / n as f32 - 0.5);
        s.block(WOOD, [u, HALF.y - 0.1, 0.07, 0.07], y, y + 0.8);
    }
}

/// The great windows and the painted panels between them.
fn front(s: &mut Site) {
    for (k, lo) in FLOOR.into_iter().enumerate() {
        window(s, Vec2::new(0., HALF.y), [8.6, 3.3], 5, lo + 0.3);
        for x in [-13.2, 13.2] {
            window(s, Vec2::new(x, HALF.y), [3.7, 3.1], 2, lo + 0.3);
        }
        if !s.near() {
            continue;
        }
        for (i, x) in [-15.6, -10.8, -4.75, 4.75, 10.8, 15.6]
            .into_iter()
            .enumerate()
        {
            let c = [SKY, ROSE, OCHRE][(i + k) % 3];
            pane(s, c, Vec3::new(x, lo + 0.4, HALF.y), Vec2::Y, [0.6, 3.]);
            pane(
                s,
                WALLS,
                Vec3::new(x, lo + 1.2, HALF.y + 0.03),
                Vec2::Y,
                [0.3, 1.2],
            );
        }
        s.block(BRICK_RED, [0., HALF.y + 0.05, 10.4, 0.12], lo - 0.24, lo);
        // A belt of hunters and horsemen runs between the floors.
        for i in 0..s.steps(20, 10, 0) {
            let n = s.steps(20, 10, 1);
            let u = 10. * ((i as f32 + 0.5) / n as f32 - 0.5);
            let c = [ROSE, SKY, OCHRE, BRICK_RED][i % 4];
            pane(s, c, Vec3::new(u, lo + 3.72, HALF.y), Vec2::Y, [0.3, 0.3]);
        }
    }
}

/// A window of coloured glass in `n` leaves about `at`, over a dark net of wood.
fn window(s: &mut Site, at: Vec2, [wide, high]: [f32; 2], n: usize, lo: f32) {
    pane(s, WOOD, point(at, lo), Vec2::Y, [wide, high]);
    let cells = s.steps(4, 2, 1);
    let rows = s.steps(5, 3, 1);
    let leaf = wide / n as f32;
    let glass = [[196, 58, 52], [58, 104, 176], [226, 182, 70], [66, 142, 96]];
    for i in 0..n {
        for a in 0..cells {
            for b in 0..rows {
                let u = at.x + leaf * (i as f32 + (a as f32 + 0.5) / cells as f32) - 0.5 * wide;
                let y = lo + high * (b as f32 + 0.12) / rows as f32;
                let size = [0.7 * leaf / cells as f32, 0.78 * high / rows as f32];
                let c = glass[(a + 2 * b + i) % 4];
                pane(s, c, Vec3::new(u, y, at.y + 0.04), Vec2::Y, size);
            }
        }
    }
}

fn back(s: &mut Site) {
    if !s.near() {
        return;
    }
    for lo in FLOOR {
        for i in 0..6 {
            let x = -13. + 5.2 * i as f32;
            s.panel(
                NIGHT,
                Vec2::new(x, -HALF.y),
                Vec2::NEG_Y,
                [1., 1.9],
                lo + 1.,
            );
        }
    }
}

/// Two plane trees as old as the palace or older, a round pool, roses.
fn garden(s: &mut Site, stage: &str) {
    let n = s.steps(20, 12, 8);
    s.post(
        PALE,
        Vec2::new(-0.9, 15.2),
        &[(2.6, 0.), (2.6, LOW + 0.4)],
        n,
    );
    s.post(
        [96, 146, 158],
        Vec2::new(-0.9, 15.2),
        &[(2.2, LOW + 0.38), (2.2, LOW + 0.45)],
        n,
    );
    let grown = if stage == "now" { 1. } else { 0.72 };
    for p in [[10.4, 15.6], [-13.6, 15.8]] {
        plane_tree(s, p.into(), 25. * grown);
    }
    for i in 0..s.steps(18, 10, 4) {
        let p = Vec2::new(-20. + 40. * spread(i * 3), 21. + 5. * spread(i * 5 + 1));
        s.cupola(if i % 3 == 0 { ROSE } else { LEAF }, p, LOW, 0.8, 0.9);
    }
    for i in 0..4 {
        s.tree(
            Vec2::new(-18. + 12. * i as f32, -19. - 3. * spread(i)),
            LOW,
            11. + 4. * spread(i * 3),
        );
    }
}

fn plane_tree(s: &mut Site, p: Vec2, h: f32) {
    let bark = [150, 140, 116];
    s.post(
        bark,
        p,
        &[(0.05 * h, 0.), (0.034 * h, 0.12 * h), (0.028 * h, 0.45 * h)],
        s.steps(9, 6, 5),
    );
    for i in 0..5 {
        let way = Vec2::from_angle(1.26 * i as f32 + p.x);
        let out = p + way * 0.17 * h;
        s.beam(bark, point(p, 0.34 * h), point(out, 0.6 * h), 0.011 * h);
        let r = 0.15 * h;
        let y = 0.52 * h + 0.05 * h * spread(i);
        let crown = [
            (0.4 * r, y),
            (r, y + 0.7 * r),
            (0.8 * r, y + 1.6 * r),
            (0., y + 2.2 * r),
        ];
        s.post(LEAF, out, &crown, s.steps(9, 7, 5));
    }
    let crown = [(0.08 * h, 0.6 * h), (0.17 * h, 0.76 * h), (0., h)];
    s.post(LEAF, p, &crown, s.steps(9, 7, 5));
}
