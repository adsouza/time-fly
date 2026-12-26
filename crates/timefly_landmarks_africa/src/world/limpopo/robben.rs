//! The Maximum Security Prison on Robben Island, built in the 1960s by the people locked up in it, of
//! blue stone they cut from the island's quarry. Low blocks stand round closed courts; four more lie
//! behind a double fence.
//!
//! `+x` runs east-north-east along the blocks, `+z` south-south-east.
use super::*;

const STONE: Colour = [122, 128, 134];
const PLASTER: Colour = [206, 202, 190];
const ROOF: Colour = [176, 174, 168];
const YARD: Colour = [196, 188, 170];
const WIRE: Colour = [150, 152, 152];
const GREEN: Colour = [84, 116, 92];
const EAVES: f32 = 3.4;

/// The long low buildings: `[x, z, along x, along z]`.
const BLOCKS: [[f32; 4]; 21] = [
    // Round the three courts: kitchens and halls, and the row of single cells on the west.
    [64., -1., 9., 98.],
    [63., 72., 9., 30.],
    [96.5, -16., 12., 62.],
    [80., -51.5, 24., 9.],
    [80., -30.5, 24., 10.],
    [80., -4., 24., 5.],
    [80., 49.5, 24., 11.],
    [110., -10., 13., 38.],
    [106., 38., 9., 31.],
    // The four blocks behind, each like a letter H.
    [26., -62., 47., 9.],
    [26., -40., 47., 8.],
    [26.5, -50.5, 14., 13.],
    [-11., -18.5, 47., 9.],
    [-11., 4.5, 47., 9.],
    [-11.5, -7., 14., 14.],
    [-50.5, 26., 47., 8.],
    [-50.5, 49., 47., 9.],
    [-50., 37., 15., 14.],
    [-49.5, -63.5, 47., 9.],
    [-49.5, -40., 47., 8.],
    [-49.5, -51.5, 15., 15.],
];

/// The middle of the ground the model stands on.
const MID: Vec2 = Vec2::new(0., -8.);

pub(super) fn prison(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        for (i, b) in BLOCKS.into_iter().enumerate() {
            block(s, shift(b), i);
        }
        cells_yard(s);
        gate(s);
    });
    for p in [
        [118., 65.],
        [-128., -80.],
        [-128., 58.],
        [6., -80.],
        [52., 60.],
    ] {
        tower(s, Vec2::from(p) + MID);
    }
    fence(s);
    if s.phase == Some("now") {
        garden(s);
    }
}

fn shift([x, z, l, w]: [f32; 4]) -> [f32; 4] {
    [x + MID.x, z + MID.y, l, w]
}

/// A block one floor high: stone walls, small barred windows in a row, and a low sheet roof.
fn block(s: &mut Site, at @ [x, z, l, w]: [f32; 4], i: usize) {
    s.block(STONE, at, 0., EAVES);
    let ridge = if l > w { [l, 0.2] } else { [0.2, w] };
    s.taper(ROOF, [x, z, l + 0.7, w + 0.7], EAVES, EAVES + 1.5, ridge);
    if !s.near() {
        return;
    }
    let (long, half, along) = if l > w {
        (l, 0.5 * w, Vec2::X)
    } else {
        (w, 0.5 * l, Vec2::Y)
    };
    let n = (long / s.steps(2, 5, 9) as f32 / 1.5) as usize;
    for side in [-1., 1.] {
        for k in 0..n {
            let u = long * ((k as f32 + 0.5) / n as f32 - 0.5);
            let p = Vec2::new(x, z) + along * u + along.perp() * side * (half + 0.03);
            if BLOCKS.iter().enumerate().any(|(j, &b)| {
                let [bx, bz, bl, bw] = shift(b);
                j != i && (p.x - bx).abs() < 0.5 * bl + 0.3 && (p.y - bz).abs() < 0.5 * bw + 0.3
            }) {
                continue;
            }
            let out = along.perp() * side;
            pane(s, DUSK, point(p, 2.2), out, [0.95, 0.95]);
            if s.full() {
                let q = p + out * 0.06;
                s.rod(PLASTER, point(q, 1.72), point(q, 2.68), 0.03);
            }
        }
    }
}

/// The yard beside the single cells, where the men broke stones: a high wall round pale ground,
/// and the bed at its end where Nelson Mandela grew tomatoes.
fn cells_yard(s: &mut Site) {
    let line = [[59., -36.], [59., 26.], [51., 26.], [51., 58.]];
    for w in line.windows(2) {
        let [a, b] = [w[0], w[1]].map(|p| Vec2::from(p) + MID - Vec2::X * 8.);
        segment(&mut s.m, STONE, a, b, 0., 5., 0.6);
    }
    let [x, z] = [55.2, -8.];
    s.block(YARD, shift([x, z, 8., 56.]), 0., LOW);
    s.block(STONE, shift([55.2, -36., 8.6, 0.6]), 0., 5.);
    for (at, l, w) in [([80., 29.5], 21., 27.), ([80., -16.], 21., 18.)] {
        s.block(YARD, shift([at[0], at[1], l, w]), 0., LOW);
    }
    for i in 0..s.steps(9, 5, 0) {
        let z = 10. + 1.4 * i as f32 + MID.y;
        s.block(
            GREEN,
            [57.8 + MID.x, z, 1.1, 0.7],
            LOW,
            LOW + 0.5 + 0.4 * spread(i),
        );
    }
}

/// The front gate by the offices.
fn gate(s: &mut Site) {
    let p = Vec2::new(114., 40.) + MID;
    s.block(PLASTER, [p.x, p.y, 1., 9.], 0., 4.4);
    pane(
        s,
        GREEN,
        Vec3::new(p.x + 0.55, 1.6, p.y),
        Vec2::X,
        [3.4, 3.1],
    );
}

/// A watchtower: a room with windows all round on a stalk of concrete.
fn tower(s: &mut Site, p: Vec2) {
    s.block(PLASTER, [p.x, p.y, 2., 2.], 0., 6.4);
    s.block(PLASTER, [p.x, p.y, 3.8, 3.8], 6.4, 7.4);
    s.block([92, 112, 122], [p.x, p.y, 3.4, 3.4], 7.4, 8.6);
    s.taper(ROOF, [p.x, p.y, 4.4, 4.4], 8.6, 9.3, [1., 1.]);
}

/// Two fences of wire, a few metres apart.
fn fence(s: &mut Site) {
    for out in [0., 4.] {
        let (l, r, u, d) = (-128. - out, 6. + out, -80. - out, 60. + out);
        let line = [[r, -40. - 40.], [r, u], [l, u], [l, d], [48., d]];
        for w in line.windows(2) {
            let (a, b) = (Vec2::from(w[0]) + MID, Vec2::from(w[1]) + MID);
            let n = (a.distance(b) / s.steps(4, 9, 30) as f32).max(1.) as usize;
            for k in 0..=n {
                let p = a.lerp(b, k as f32 / n as f32);
                s.rod(WIRE, point(p, 0.), point(p, 3.6), 0.07);
            }
            if s.near() {
                for i in 0..s.steps(6, 3, 0) {
                    let y = 3.4 - 0.55 * i as f32;
                    s.rod(WIRE, point(a, y), point(b, y), 0.025);
                }
            }
        }
    }
}

/// Grass has come up in the big field between the blocks.
fn garden(s: &mut Site) {
    for i in 0..10 {
        let p = Vec2::new(24. - 11. * spread(i), 14. + 4. * i as f32) + MID;
        s.tree(p, 0., 2.6 + 1.6 * spread(i * 3));
    }
}
