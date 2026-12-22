//! Bartholdi's figure, carved ([`crate::sculpt`]) in metres from her feet: `+x` the way she faces,
//! `+y` up, `+z` to her right. The National Park Service's measures: 46.05 m to the torch's tip,
//! 33.86 m to the top of her head, the head 5.26 m by 3.05 m, the nose 1.37 m, an eye 0.76 m and
//! the mouth 0.91 m wide, the right arm 12.8 m, the waist 10.67 m, the tablet 7.19 by 4.14 by
//! 0.61 m. She strides forward over broken chains in a stola to her feet, a mantle slung from her
//! left shoulder across to her right hip.

use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

use super::*;
use crate::geometry::taper;
use crate::parts::lathe;
use crate::sculpt::{Carving, carve, egg, limb, melt, surface};

/// The height the carving is made at.
const HEIGHT_M: f32 = 46.0;
/// The torch: its axis, the grip's foot, the balcony and the flame's foot.
const TORCH: Vec2 = Vec2::new(1.3, 6.3);
const GRIP_Y: f32 = 35.4;
const BALCONY_Y: f32 = 41.0;
/// The crown's band, and how far it leans back.
const CROWN: Vec3 = Vec3::new(0.05, 32.55, 0.0);

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// `y` read off `table`'s `(at, value)` rows, eased between them.
fn along<const N: usize>(table: [(f32, f32); N], y: f32) -> f32 {
    let k = table.partition_point(|r| r.0 <= y).clamp(1, N - 1);
    let ((a, p), (b, q)) = (table[k - 1], table[k]);
    let t = ((y - a) / (b - a)).clamp(0.0, 1.0);
    p + (q - p) * t * t * (3.0 - 2.0 * t)
}

/// A pleat's section: broad round ridges and narrow deep valleys, 0 to 1.
fn pleat(t: f32) -> f32 {
    ((0.5 * t).sin().powi(2) + 0.012).powf(0.3)
}

/// The gown, the mantle over it, the shoulders and the bare neck.
fn robe(p: Vec3) -> f32 {
    let y = p.y;
    let depth = along(
        [
            (0.0, 5.0),
            (4.0, 4.4),
            (11.0, 3.9),
            (18.0, 3.4),
            (22.0, 3.2),
            (26.0, 2.2),
        ],
        y,
    );
    let width = along(
        [
            (0.0, 5.3),
            (6.0, 4.9),
            (13.0, 4.9),
            (19.0, 4.7),
            (23.5, 4.8),
            (26.5, 2.6),
        ],
        y,
    );
    let body = egg(v(p.x, 0.0, p.z), Vec3::ZERO, v(depth, 1.0, width));
    let body = body.max(-y).max(y - 26.4);
    // The right knee, bent forward under the cloth, and the shoulders.
    let knee = limb(p, v(0.8, 16.0, 2.1), v(3.0, 9.0, 2.4), [2.4, 1.9]);
    let shin = limb(p, v(3.0, 9.0, 2.4), v(1.4, 1.5, 2.6), [1.9, 1.9]);
    let shoulders = limb(p, v(-0.2, 24.5, -3.3), v(-0.2, 24.5, 3.3), [1.9, 1.9]);
    // The mantle lies high on her shoulders, up to the foot of the neck.
    let side = v(p.x, y, p.z.abs());
    let slope = limb(side, v(-0.45, 26.5, 0.7), v(-0.3, 25.2, 3.4), [1.35, 1.6]);
    let shoulders = melt(shoulders, slope, 0.8);
    let bust = egg(p, v(1.7, 22.3, 0.0), v(1.9, 2.1, 3.0));
    let solid = melt(
        melt(body, knee.min(shin), 2.0),
        melt(shoulders, bust, 1.5),
        1.6,
    );
    // The gown falls in upright pleats; the mantle's folds run from the left shoulder down to
    // the right hip, and it stands off the gown to a hem from the right hip to the left shin.
    let turn = p.z.atan2(p.x);
    let gown = 0.5
        * pleat(turn * 13.0 + 0.5 * (0.35 * y).sin())
        * along([(0.0, 1.0), (14.0, 0.8), (24.0, 0.25), (27.0, 0.0)], y);
    let hem = 9.0 + 0.95 * p.z + 0.5 * (turn * 5.0).sin();
    let over = ((y - hem) / 0.7).clamp(0.0, 1.0) * along([(0.0, 1.0), (23.0, 1.0), (26.0, 0.0)], y);
    let sling = y + 1.15 * p.z + 0.35 * p.x + 0.9 * (0.5 * p.z).sin();
    let slung = 0.35 + 0.6 * pleat(sling * 1.35);
    // Round the neck its folds hang in loops.
    let loops = 0.35 + 0.4 * pleat(2.6 * p.distance(v(0.4, 27.6, 0.9)));
    let chest = along([(19.5, 0.0), (22.0, 1.0)], y) * along([(-1.0, 0.0), (1.0, 1.0)], p.x);
    let mantle = slung + (loops - slung) * chest;
    let dressed = solid - gown * (1.0 - over) - mantle * over + 0.25;
    // The right foot's heel lifts behind; the left foot stands forward out of the hem.
    let left = egg(p, v(4.5, 0.35, -1.9), v(1.5, 0.55, 0.75));
    let right = limb(p, v(-4.4, 1.5, 2.0), v(-3.0, 0.3, 2.2), [0.7, 0.6]);
    melt(dressed, neck(p), 0.4).min(left).min(right)
}

/// The left arm in its sleeve, bent to carry the tablet, the mantle falling from the forearm.
fn left_arm(p: Vec3) -> f32 {
    let elbow = v(-0.3, 18.9, -5.5);
    let upper = limb(p, v(-0.2, 24.2, -4.1), elbow, [1.75, 1.6]);
    let fore = limb(p, elbow, v(2.9, 18.6, -5.6), [1.45, 0.75]);
    let hand = egg(p, v(3.5, 18.7, -5.5), v(0.95, 0.55, 0.5));
    let fall = limb(p, v(0.6, 17.6, -5.4), v(0.2, 8.5, -4.9), [1.5, 1.0]);
    let fold = 0.3 * pleat(p.x * 4.2 + 0.3 * p.y);
    melt(melt(upper, fore, 0.7), fall - fold + 0.15, 0.6).min(hand)
}

/// The raised right arm: the sleeve slipped to the shoulder, the bare arm, the fist round the
/// torch.
fn right_arm(p: Vec3) -> f32 {
    let (shoulder, elbow) = (v(-0.2, 24.6, 3.9), v(-0.1, 30.8, 5.9));
    let wrist = v(1.0, 36.0, 6.35);
    let bare = melt(
        limb(p, shoulder, elbow, [1.75, 1.3]),
        limb(p, elbow, wrist, [1.35, 0.85]),
        0.6,
    );
    let slipped = limb(p, shoulder, v(-0.15, 28.4, 5.1), [2.3, 1.75]);
    let sleeve = slipped - 0.28 * pleat(3.2 * p.y - 2.0 * p.z);
    let grip = v(TORCH.x, 0.0, TORCH.y);
    let palm = egg(p, grip + v(-0.45, 37.4, 0.0), v(0.85, 1.35, 0.95));
    let mut fist = melt(bare, palm, 0.6);
    for k in 0..4 {
        // Four fingers round the front of the handle, the thumb over them.
        let y = 36.55 + 0.52 * k as f32;
        let round = |a: f32| grip + v(0.72 * a.cos(), y, 0.72 * a.sin());
        for [a, b] in [[-2.2, -1.1], [-1.1, 0.0], [0.0, 1.0]] {
            fist = melt(fist, limb(p, round(a), round(b), [0.27, 0.25]), 0.08);
        }
    }
    let thumb = limb(
        p,
        grip + v(-0.2, 38.2, 0.85),
        grip + v(0.65, 38.75, 0.25),
        [0.32, 0.26],
    );
    melt(melt(fist, thumb, 0.12), sleeve + 0.12, 0.4)
}

/// The bare neck, which the robe's carving and the head's share.
fn neck(p: Vec3) -> f32 {
    limb(p, v(-0.35, 25.4, 0.0), v(-0.05, 29.4, 0.0), [1.75, 1.2])
}

/// The head: a long classical face under hair parted in the middle and drawn back to a knot.
fn head(p: Vec3) -> f32 {
    let side = v(p.x, p.y, p.z.abs());
    let skull = egg(p, v(0.05, 31.35, 0.0), v(1.7, 2.45, 1.42));
    let jaw = egg(p, v(0.4, 30.0, 0.0), v(1.24, 1.35, 1.12));
    let chin = egg(p, v(1.3, 28.98, 0.0), v(0.42, 0.36, 0.5));
    let cheek = egg(side, v(1.05, 30.45, 0.62), v(0.5, 0.55, 0.45));
    let mut face = melt(melt(skull, jaw, 0.7), melt(chin, cheek, 0.2), 0.45);
    let socket = egg(side, v(1.82, 31.1, 0.56), v(0.42, 0.24, 0.42));
    face = carve(face, socket, 0.12);
    let ball = egg(side, v(1.2, 31.06, 0.56), v(0.4, 0.27, 0.36));
    let lid = limb(
        side,
        v(1.56, 31.22, 0.28),
        v(1.4, 31.16, 0.88),
        [0.07, 0.06],
    );
    let brow = limb(side, v(1.62, 31.46, 0.2), v(1.3, 31.46, 1.0), [0.14, 0.09]);
    let nose = limb(p, v(1.64, 31.45, 0.0), v(2.0, 30.32, 0.0), [0.14, 0.2]);
    let wing = egg(side, v(1.8, 30.26, 0.18), v(0.2, 0.15, 0.16));
    face = melt(
        face.min(ball),
        melt(brow, melt(nose, wing, 0.1), 0.15),
        0.12,
    )
    .min(lid);
    let upper = limb(
        side,
        v(1.68, 29.83, 0.0),
        v(1.44, 29.76, 0.42),
        [0.17, 0.07],
    );
    let lower = limb(
        side,
        v(1.64, 29.57, 0.0),
        v(1.42, 29.68, 0.36),
        [0.19, 0.07],
    );
    face = melt(face, upper, 0.06).min(melt(face, lower, 0.06));
    // The hair, in waves back from the parting, leaves the face bare.
    let waves = 0.2 * pleat(3.4 * p.y + 2.6 * p.x - 1.2 * side.z);
    let mass = egg(p, v(-0.35, 31.45, 0.0), v(2.0, 2.5, 1.86)) - waves + 0.08;
    let bare = egg(p, v(2.1, 30.2, 0.0), v(1.7, 2.1, 1.16));
    let hair = carve(mass, bare, 0.1).max(29.5 - 0.35 * p.x - p.y);
    let knot = egg(p, v(-2.0, 30.4, 0.0), v(0.85, 0.75, 0.85)) - 0.6 * waves;
    melt(melt(face, neck(p), 0.3), melt(hair, knot, 0.3), 0.05)
}

/// The figure's carvings at `lod`: the robe with the left arm, the raised arm, and the head, each
/// in cells as fine as its detail.
fn carvings(lod: Lod) -> &'static [Carving; 3] {
    static KEPT: [OnceLock<[Carving; 3]>; 3] = [const { OnceLock::new() }; 3];
    let (slot, [robe_m, arm_m, head_m]) = match lod {
        Lod::Full => (0, [0.34, 0.2, 0.11]),
        Lod::Mid => (1, [0.9, 0.55, 0.36]),
        Lod::Far => (2, [1.6, 1.3, 0.9]),
    };
    KEPT[slot].get_or_init(|| {
        [
            surface(
                |p| melt(robe(p), left_arm(p), 0.5),
                v(-7.4, -1.7, -8.6),
                v(7.4, 27.6, 7.6),
                robe_m,
            ),
            surface(right_arm, v(-3.6, 21.6, 0.6), v(4.2, 41.0, 9.0), arm_m),
            surface(head, v(-4.0, 25.2, -3.2), v(3.6, 35.0, 3.2), head_m),
        ]
    })
}

/// The robed figure, `height` from her feet on the pedestal at `base` to the torch's tip.
pub(super) fn build(
    m: &mut Model,
    base: f32,
    height: f32,
    copper: [u8; 3],
    flame: [u8; 3],
    lod: Lod,
) {
    let s = height / HEIGHT_M;
    let place = |p: Vec3| p * s + Vec3::Y * base;
    let mut put = |colour: [u8; 3], smooth: bool, made: &Builder| {
        let part = if smooth {
            m.smooth_part(colour)
        } else {
            m.part(colour)
        };
        part.append_with(made, place);
    };
    let mut body = Builder::default();
    for c in carvings(lod) {
        body.add(&c.points, &c.triangles);
    }
    put(copper, true, &body);
    let mut round = Builder::default();
    torch(&mut round, lod);
    put(copper, true, &round);
    let mut fire = Builder::default();
    flames(&mut fire, lod);
    put(flame, true, &fire);
    let mut flat = Builder::default();
    let mut dark = Builder::default();
    crown(&mut flat, &mut dark, lod);
    tablet(&mut flat, &mut dark, lod);
    if lod == Lod::Full {
        chains(&mut flat);
    }
    put(copper, false, &flat);
    put(shaded(copper), false, &dark);
}

/// The metal in shadow: the crown's windows and the tablet's letters.
fn shaded(copper: [u8; 3]) -> [u8; 3] {
    copper.map(|c| (f32::from(c) * 0.42) as u8)
}

/// The torch below its flame: the handle through her fist, the cup, and the balcony round it
/// with its parapet.
fn torch(b: &mut Builder, lod: Lod) {
    let n = match lod {
        Lod::Full => 20,
        Lod::Mid => 12,
        Lod::Far => 6,
    };
    let y = BALCONY_Y;
    let profile = [
        (0.12, GRIP_Y),
        (0.42, GRIP_Y + 0.35),
        (0.36, GRIP_Y + 0.8),
        (0.5, 39.3),
        (0.8, 39.5),
        (0.62, 39.8),
        (1.0, 40.5),
        (1.85, y - 0.15),
        (1.95, y),
        (1.95, y + 0.75),
        (1.8, y + 0.75),
        (1.8, y + 0.05),
        (1.15, y + 0.05),
        (1.2, y + 0.9),
        (1.0, y + 1.0),
    ];
    lathe(b, TORCH, &profile, n, 0.0);
}

/// The flame, a twisted tongue.
fn flames(b: &mut Builder, lod: Lod) {
    let (rows, n) = match lod {
        Lod::Full => (14, 24),
        Lod::Mid => (7, 12),
        Lod::Far => (4, 6),
    };
    let foot = BALCONY_Y + 0.9;
    let at = |i: usize, k: usize| {
        let t = i as f32 / rows as f32;
        let a = TAU * k as f32 / n as f32;
        let r = along([(0.0, 0.95), (0.25, 1.4), (0.6, 0.85), (1.0, 0.02)], t);
        let lick = 1.0 + 0.2 * (3.0 * a + 5.0 * t).cos() * (1.0 - t);
        let sway = 0.3 * (PI * t).sin();
        v(
            TORCH.x + r * lick * a.cos() - sway,
            foot + t * (HEIGHT_M - foot),
            TORCH.y + r * lick * a.sin(),
        )
    };
    for i in 0..rows {
        for k in 0..n {
            let j = (k + 1) % n;
            b.add(
                &[at(i, k), at(i, j), at(i + 1, j), at(i + 1, k)],
                &[[0, 2, 1], [0, 3, 2]],
            );
        }
    }
}

/// The crown: the diadem over her brow with its twenty-five windows, and the seven rays.
fn crown(b: &mut Builder, dark: &mut Builder, lod: Lod) {
    let n = match lod {
        Lod::Full => 50,
        Lod::Mid => 16,
        Lod::Far => 8,
    };
    // Higher over the brow than behind the ears, where it runs into the hair.
    let reach = 0.62 * PI;
    let at = |a: f32, up: f32, out: f32| {
        let tall = 1.25 * (0.55 + 0.45 * (a * 0.8).cos());
        let r = 1.0 + 0.16 * up;
        CROWN
            + v(
                (1.78 * r + out) * a.cos(),
                up * tall,
                (1.66 * r + out) * a.sin(),
            )
    };
    let angle = |k: f32| reach * (2.0 * k / n as f32 - 1.0);
    for k in 0..n {
        let (p, q) = (angle(k as f32), angle(k as f32 + 1.0));
        let ring = [(0.0, -0.25), (0.0, 0.14), (1.0, 0.14), (1.0, -0.25)];
        for w in 0..3 {
            let ((u0, o0), (u1, o1)) = (ring[w], ring[w + 1]);
            let quad = [at(p, u0, o0), at(q, u0, o0), at(q, u1, o1), at(p, u1, o1)];
            b.add(&quad, &[[0, 2, 1], [0, 3, 2]]);
        }
        let back = [
            at(p, 0.0, -0.25),
            at(q, 0.0, -0.25),
            at(q, 1.0, -0.25),
            at(p, 1.0, -0.25),
        ];
        b.add(&back, &[[0, 1, 2], [0, 2, 3]]);
    }
    if lod == Lod::Full {
        for k in 0..25 {
            let mid = 0.78 * reach * (k as f32 / 12.0 - 1.0);
            let half = 0.024 * reach;
            let quad = [(-half, 0.3), (half, 0.3), (half, 0.78), (-half, 0.78)]
                .map(|(d, up)| at(mid + d, up, 0.17));
            dark.add(&quad, &[[0, 2, 1], [0, 3, 2]]);
        }
    }
    for k in 0..7 {
        let a = 0.86 * reach * (k as f32 / 3.0 - 1.0);
        let root = at(a, 0.8, 0.0);
        let way = v(a.cos(), 0.85, a.sin()).normalize();
        taper(b, root, root + way * 3.0, 0.34, 0.05);
    }
}

/// The tablet on her left forearm, its face turned out from her side: a raised border and, close
/// to, the date in rows of letters, JULY IV MDCCLXXVI.
fn tablet(b: &mut Builder, dark: &mut Builder, lod: Lod) {
    let lean =
        Quat::from_rotation_y(0.32) * Quat::from_rotation_z(0.2) * Quat::from_rotation_x(-0.06);
    let centre = v(2.2, 21.9, -6.3);
    let on = |x: f32, y: f32, out: f32| centre + lean * v(x, y, -out);
    let (w, h, d) = (4.14, 7.19, 0.61);
    b.cuboid(centre, v(w, h, d), lean);
    if lod == Lod::Far {
        return;
    }
    for s in [-1.0, 1.0] {
        b.cuboid(on(0.0, s * (h / 2.0 - 0.18), 0.36), v(w, 0.36, 0.16), lean);
        b.cuboid(on(s * (w / 2.0 - 0.18), 0.0, 0.36), v(0.36, h, 0.16), lean);
    }
    if lod == Lod::Full {
        for (row, letters) in [4, 2, 4, 3, 2].into_iter().enumerate() {
            for k in 0..letters {
                let x = (k as f32 - 0.5 * (letters - 1) as f32) * 0.72;
                let y = 2.2 - 1.1 * row as f32;
                dark.cuboid(on(x, y, 0.32), v(0.42, 0.62, 0.06), lean);
            }
        }
    }
}

/// The broken shackle and chain at her feet.
fn chains(b: &mut Builder) {
    let mut at = v(4.9, 0.28, 0.2);
    for k in 0..6 {
        let a = 0.9 * (k as f32 * 1.7).sin() + 1.2;
        let next = at + v(0.35 * a.cos(), 0.0, 0.62 * a.sin());
        taper(b, at, next, 0.2, 0.16);
        at = next;
    }
}
