//! The marquee over the pavement, and the tall sign on its steel tower.
use super::letters::Hand;
use super::*;
use front::{FRONT, HALF, TOP};

/// The marquee: its left and right ends, how far out it reaches, its underside and its top (m).
const ENDS: [f32; 2] = [-HALF, 0.2];
const OUT: f32 = 20.55;
const UNDER: f32 = 4.2;
const DECK: f32 = 6.3;
/// The tall sign: where it stands along the front, its edges off it, its foot and head (m).
const BLADE: f32 = -3.75;
const BLADE_Z: [f32; 2] = [FRONT + 1.05, FRONT + 2.85];
const BLADE_Y: [f32; 2] = [11., 21.7];

const CREAM: Colour = [240, 222, 172];
const YELLOW: Colour = [240, 204, 112];
const PANEL: Colour = [244, 243, 236];
const SCREEN: Colour = [30, 34, 62];
const BULB: Colour = [255, 238, 184];
const TUBE: Colour = [124, 132, 240];
const INK: Colour = [24, 24, 26];

/// The three faces of the marquee, each with its length: its two ends and its front.
fn faces(lod: Lod) -> [(Wall, f32); 3] {
    let [l, r] = ENDS;
    let z = 0.5 * (FRONT + OUT);
    [
        (Wall::new([l, z], [-1., 0.], lod), OUT - FRONT),
        (Wall::new([r, z], [1., 0.], lod), OUT - FRONT),
        (Wall::new([0.5 * (l + r), OUT], [0., 1.], lod), r - l),
    ]
}

pub(super) fn marquee(s: &mut Site, look: Look) {
    let [l, r] = ENDS;
    let plan = [0.5 * (l + r), 0.5 * (FRONT + OUT), r - l, OUT - FRONT];
    let inset = [plan[0], plan[1], plan[2] - 0.3, plan[3] - 0.3];
    s.block(METAL, inset, UNDER + 0.05, DECK - 0.05);
    let (panel, ink) = match look {
        Look::Lights => (SCREEN, PANEL),
        _ => (PANEL, INK),
    };
    for (k, (wall, long)) in faces(s.lod).into_iter().enumerate() {
        let half = 0.5 * long;
        let whole = [-half + 0.15, half - 0.15];
        wall.bar(s.m.part(METAL), whole, [UNDER, UNDER + 0.3], [-0.2, 0.]);
        wall.bar(s.m.part(METAL), whole, [DECK - 0.22, DECK], [-0.2, 0.]);
        let field = [-half + 0.35, half - 0.35];
        wall.bar(
            s.m.part(panel),
            field,
            [UNDER + 0.3, DECK - 0.22],
            [-0.2, -0.06],
        );
        if s.near() {
            for y in [UNDER + 0.12, DECK - 0.14] {
                wall.bar(s.m.part(TUBE), whole, [y, y + 0.05], [-0.02, 0.03]);
            }
            bill(s, wall, ink);
        }
        if k < 2 {
            crest(s, wall, if k == 0 { 1. } else { -1. });
        }
    }
    if s.near() {
        soffit(s, plan);
    }
}

/// Wednesday's bill, as it has read since 1934.
fn bill(s: &mut Site, wall: Wall, ink: Colour) {
    let turn = masonry::facing(wall.out);
    let hand = super::super::letters::Lettering {
        colour: ink,
        size: [0.32, 0.5],
        pitch: 0.47,
        stroke: 0.045,
    };
    s.placed(wall.at, turn, |s| {
        hand.paint(s, "AMATEUR", [0., 5.42, -0.03]);
        hand.paint(s, "NIGHT", [0., 4.68, -0.03]);
    });
}

/// The name in red on a cream board with a rounded top, over an end of the marquee. It stands at
/// the end nearest the street, which lies on the `street` side.
fn crest(s: &mut Site, wall: Wall, street: f32) {
    let mid = street * 0.95;
    let half = 2.4;
    let foot = DECK - 0.02;
    let high = 1.15;
    let r = 0.45;
    let n = s.steps(4, 2, 1);
    let mut line = vec![Vec2::new(-half, 0.), Vec2::new(half, 0.)];
    for (x, from) in [(half - r, 0.), (r - half, 0.5 * PI)] {
        line.extend((0..=n).map(|i| {
            let a = from + 0.5 * PI * i as f32 / n as f32;
            Vec2::new(x, high - r) + r * Vec2::from_angle(a)
        }));
    }
    let at = |p: &Vec2, d: f32| wall.point(mid + p.x, foot + p.y, d);
    for (d, out) in [(-0.1, 1.), (-0.4, -1.)] {
        let board: Vec<Vec3> = line.iter().map(|p| at(p, d)).collect();
        face(s.m.part(CREAM), &board, point(wall.out, 0.) * out);
    }
    let middle = at(&Vec2::new(0., 0.5 * high), -0.25);
    for (i, p) in line.iter().enumerate() {
        let q = &line[(i + 1) % line.len()];
        let rim = [at(p, -0.1), at(q, -0.1), at(q, -0.4), at(p, -0.4)];
        let out = 0.5 * (rim[0] + rim[1]) - middle;
        face(s.m.part(METAL), &rim, out);
    }
    let along = Vec2::new(wall.out.y, -wall.out.x) * mid;
    let centre = wall.at + along - wall.out * 0.25;
    let size = Vec3::new(0.3, high, 2. * half);
    s.m.collide(point(centre, foot + 0.5 * high), size);
    let hand = Hand {
        size: Vec2::new(0.56, 0.74),
        step: Vec2::new(0.77, 0.),
        stroke: 0.15,
    };
    hand.write(s, wall, Vec2::new(mid - 2.5 * 0.77, foot + 0.2), -0.07);
}

/// Rows of bulbs under the marquee.
fn soffit(s: &mut Site, [x, z, w, d]: [f32; 4]) {
    let (across, deep) = (s.steps(16, 6, 1), s.steps(12, 5, 1));
    for u in bays(w - 0.8, across) {
        for v in bays(d - 0.8, deep) {
            let r = if s.full() { 0.05 } else { 0.1 };
            let at = Vec3::new(x + u, UNDER, z + v);
            let bulb = [[-r, -r], [r, -r], [r, r], [-r, r]].map(|[a, b]| at + Vec3::new(a, 0., b));
            face(s.m.part(BULB), &bulb, Vec3::NEG_Y);
        }
    }
}

/// The name from top to bottom on both sides of a board that stands out over the pavement, held
/// by a tower of angle irons on the roof.
pub(super) fn tall_sign(s: &mut Site) {
    let [z0, z1] = BLADE_Z;
    let [y0, y1] = BLADE_Y;
    let (z, wide) = (0.5 * (z0 + z1), z1 - z0);
    s.block(PANEL, [BLADE, z, 0.42, wide], y0, y1);
    let hand = Hand {
        size: Vec2::new(1.05, 1.3),
        step: Vec2::new(0., -1.74),
        stroke: 0.28,
    };
    for side in [-1., 1.] {
        let wall = Wall::new([BLADE + side * 0.21, z], [side, 0.], s.lod);
        let half = 0.5 * wide - 0.06;
        wall.rib(
            s.m.part(YELLOW),
            [-half, half],
            [y0 + 0.06, y1 - 0.06],
            0.05,
        );
        hand.write(s, wall, Vec2::new(0., y1 - 0.35 - 1.3), 0.09);
    }
    tower(s);
}

fn tower(s: &mut Site) {
    let (x, z) = (BLADE, FRONT - 3.2);
    let (half, foot, head) = (1.5, TOP - 1.5, 20.4);
    let corners = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]]
        .map(|[u, v]| Vec3::new(x + u * half, 0., z + v * half));
    for c in corners {
        s.beam(STEEL, c.with_y(foot), c.with_y(head), 0.08);
    }
    let stays = [13.2, 15.8, 18.2, 20.6];
    for y in stays {
        // Arms from the tower, or the wall below it, to the board.
        let back = if y < TOP { FRONT } else { z + half };
        s.rod(
            STEEL,
            Vec3::new(x, y, back),
            Vec3::new(x, y, BLADE_Z[0]),
            0.07,
        );
    }
    if !s.near() {
        return;
    }
    let floors = s.steps(3, 2, 1);
    let rise = (head - foot) / floors as f32;
    for k in 0..floors {
        let (lo, hi) = (foot + rise * k as f32, foot + rise * (k + 1) as f32);
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            s.rod(STEEL, a.with_y(hi), b.with_y(hi), 0.06);
            s.rod(STEEL, a.with_y(lo), b.with_y(hi), 0.05);
            s.rod(STEEL, b.with_y(lo), a.with_y(hi), 0.05);
        }
    }
    let tip = Vec3::new(x, head + 0.9, z);
    for c in corners {
        s.rod(STEEL, c.with_y(head), tip, 0.05);
    }
    // A strut below, from the wall to the board's foot.
    s.rod(
        STEEL,
        Vec3::new(BLADE, 8.2, FRONT),
        Vec3::new(BLADE, BLADE_Y[0], BLADE_Z[0] + 0.5),
        0.06,
    );
}
