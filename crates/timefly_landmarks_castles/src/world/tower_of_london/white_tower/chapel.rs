//! St John's Chapel on the upper floor, and the crypt under it: a barrel vault on thick round
//! piers, with aisles and a gallery that go round its apse.
use super::*;
use crate::interiors::{Shell, column, deck, drum, vault};
use crate::parts::hollow_dome;

/// Where the wall over the chapel is solid again.
pub(super) const TOP: f32 = 22.3;
/// The vault's half width and springing, and the piers' line either side of the axis.
const HALF: f32 = 2.1;
const SPRING: f32 = 19.8;
const PIERS: f32 = 2.5;
/// The aisles' ceiling and the gallery's floor over it.
const GALLERY: [f32; 2] = [17., 17.5];
/// The apse: the ambulatory's outer wall, inside and out.
const AMBULATORY: f32 = 4.4;
const OUTER: f32 = 5.7;
const WALLS: Shell = Shell {
    outer: PALE_TRIM,
    inner: LIMEWASH,
    edge: LIMEWASH,
};
/// The rounds that stand free inside.
const ROUND: Shell = Shell {
    outer: LIMEWASH,
    inner: LIMEWASH,
    edge: LIMEWASH,
};

pub(super) fn draw(s: &mut Site) {
    crypt(s);
    let [west, z] = [EAST[0], APSE[1]];
    let end = APSE[0];
    // The floor, and the wall and roof over the gallery.
    mass(s, FLAGS, [west, end], CHAPEL_Z, [BOARDED, UPPER]);
    mass(s, LIMEWASH, [west, end], CHAPEL_Z, [TOP, LEADS]);
    for side in [-1., 1.] {
        arcade(s, [west, end], z + side * PIERS);
        let aisle = if side < 0. {
            [CHAPEL_Z[0], z - PIERS - 0.4]
        } else {
            [z + PIERS + 0.4, CHAPEL_Z[1]]
        };
        mass(s, LIMEWASH, [west, end], aisle, GALLERY);
    }
    // The aisles' outer walls are the keep's own, lined here.
    for (from, z, out) in [
        (EAST[1] + 1., CHAPEL_Z[0] + 0.02, Vec3::Z),
        (west, CHAPEL_Z[1] - 0.02, Vec3::NEG_Z),
    ] {
        let lining = [[from, UPPER], [end, UPPER], [end, TOP], [from, TOP]];
        let lining = lining.map(|[x, y]| v3(x, y, z));
        face(s.m.part(LIMEWASH), &lining, out);
    }
    let segs = s.steps(16, 10, 0);
    vault(
        &mut s.m,
        WALLS,
        true,
        [west, end],
        z,
        HALF,
        0.4,
        SPRING,
        0.,
        segs,
    );
    apse(s);
    lights(s);
    altar(s);
}

/// The two storeys of arches between the nave and an aisle, at `z`.
fn arcade(s: &mut Site, x: [f32; 2], z: f32) {
    let line = [Vec2::new(x[0], z), Vec2::new(x[1], z)];
    let long = x[1] - x[0];
    let n = 4;
    let low: Vec<Opening> = bays(long, n)
        .map(|u| Opening::new(u, 2.1, UPPER, 16.5, Head::Round))
        .collect();
    let high: Vec<Opening> = bays(long, n)
        .map(|u| Opening::new(u, 1.7, GALLERY[1], 19.5, Head::Round))
        .collect();
    for (y, holes) in [([UPPER, GALLERY[1]], &low), ([GALLERY[1], TOP], &high)] {
        Pierced {
            line,
            thick: 0.8,
            y,
        }
        .build(s, LIMEWASH, holes);
    }
    for k in 1..n {
        pier(s, Vec2::new(x[0] + long * k as f32 / n as f32, z), 0.7);
    }
}

/// A round pier with a plain cushion capital.
fn pier(s: &mut Site, c: Vec2, r: f32) {
    let n = s.steps(16, 10, 0);
    column(&mut s.m, LIMEWASH, c, r, [UPPER, 15.2], n);
    let w = 2.3 * r;
    for (w, lo, hi) in [(w, UPPER, UPPER + 0.35), (w, 15., 15.5)] {
        s.block(LIMEWASH, [c.x, c.y, w, w], lo, hi);
    }
}

/// The round end: the ambulatory's wall, four piers with arches between, and half a dome.
fn apse(s: &mut Site) {
    let c = Vec2::from(APSE);
    s.turn(PALE_TRIM, APSE, &[(6.4, 0.), (OUTER, 3.4), (OUTER, ENTRY)]);
    let half = |r: f32| -> Vec<Vec2> {
        let at = |k: i32| c + Vec2::from_angle(PI * (k as f32 / 16. - 0.5)) * r;
        (0..=16).map(at).collect()
    };
    // Only its eastern half stands over the crypt and over the vault.
    for y in [[ENTRY, UPPER], [TOP, LEADS]] {
        deck(&mut s.m, PALE_TRIM, &half(OUTER), y);
    }
    let floor = [UPPER - 0.05, UPPER + 0.01];
    deck(&mut s.m, FLAGS, &half(AMBULATORY + 0.3), floor);
    // Whole rings of flat sides, the western half of each left out.
    let ring = |s: &mut Site, n: usize, r: [f32; 2], y: [f32; 2], open: Option<f32>| {
        let mut ways: Vec<[f32; 2]> = (n / 2..n).map(|k| [k as f32, y[1]]).collect();
        if let Some(top) = open {
            ways.extend((0..n / 2).map(|k| [k as f32, top]));
        }
        let shell = if r[1] == OUTER { WALLS } else { ROUND };
        drum(&mut s.m, shell, c, n, -PI / 2., r, y, &ways);
    };
    ring(s, 14, [AMBULATORY, OUTER], [UPPER, TOP], None);
    let inner = [HALF, HALF + 0.8];
    ring(s, 10, inner, [UPPER, GALLERY[1]], Some(16.));
    ring(s, 10, inner, [GALLERY[1], TOP], Some(19.2));
    ring(s, 10, [inner[1], AMBULATORY], GALLERY, None);
    for a in [-54., -18., 18., 54_f32] {
        let at = c + Vec2::from_angle(a.to_radians()) * PIERS;
        pier(s, at, 0.42);
        let n = s.steps(12, 8, 0);
        column(&mut s.m, LIMEWASH, at, 0.3, [GALLERY[1], 19.3], n);
    }
    let (n, rows) = (s.steps(12, 8, 0), s.steps(6, 4, 0));
    let r = HALF + 0.1;
    hollow_dome(
        &mut s.m,
        c,
        -PI / 2.,
        PI,
        r,
        r + 0.4,
        SPRING,
        2.4,
        n,
        rows,
        LIMEWASH,
        LIMEWASH,
        LIMEWASH,
        6,
    );
}

/// Windows seen from inside: in the ambulatory, the gallery and the south aisle.
fn lights(s: &mut Site) {
    let rows = [[13.4, 15.6], [18.3, 20.4]];
    let mut at: Vec<Wall> = [-51.43, 0., 51.43_f32]
        .map(|a| {
            let out = Wall::round(APSE.into(), AMBULATORY, a.to_radians(), s.lod);
            Wall {
                at: out.at,
                out: -out.out,
                lod: s.lod,
            }
        })
        .into();
    at.extend([5.5, 8.7, 12.].map(|x| Wall::new([x, CHAPEL_Z[1]], [0., -1.], s.lod)));
    for wall in at {
        for [lo, hi] in rows {
            let o = Opening::new(0., 0.8, lo, hi, Head::Round);
            wall.pane(s.m.part(DAY), o, 0.05);
            wall.frame(s.m.part(LIMEWASH), o, 0.2, 0.16);
        }
    }
}

fn altar(s: &mut Site) {
    const LINEN: Colour = [228, 222, 206];
    const CLOTH: Colour = [138, 44, 44];
    let [x, z] = [APSE[0] + 0.6, APSE[1]];
    mass(
        s,
        RAG,
        [x - 2.2, x + 0.7],
        [z - 1.6, z + 1.6],
        [UPPER, UPPER + 0.16],
    );
    s.m.set_finish(Finish::Matte);
    let y = UPPER + 0.16;
    mass(
        s,
        CLOTH,
        [x - 0.4, x + 0.3],
        [z - 1., z + 1.],
        [y, y + 0.95],
    );
    deco_box(
        &mut s.m,
        LINEN,
        v3(x - 0.44, y + 0.95, z - 1.05),
        v3(x + 0.34, y + 1., z + 1.05),
    );
    let top = y + 1.;
    for (dz, high) in [(-0.7, 0.45), (0.7, 0.45), (0., 0.75)] {
        let foot = v3(x, top, z + dz);
        s.rod(GILT, foot, foot + Vec3::Y * high, 0.03);
    }
    let arm = v3(x, top + 0.52, z);
    s.rod(GILT, arm - Vec3::Z * 0.2, arm + Vec3::Z * 0.2, 0.03);
    s.m.set_finish(Finish::Stone);
}

/// The narrow vault under the nave.
fn crypt(s: &mut Site) {
    let z = APSE[1];
    let x = [EAST[0], X[1] - 0.6];
    let y = [ENTRY, BOARDED];
    mass(s, LIMEWASH, x, [CHAPEL_Z[0], z - HALF], y);
    mass(s, LIMEWASH, x, [z + HALF, CHAPEL_Z[1]], y);
    mass(s, PALE_TRIM, [x[1], X[1]], CHAPEL_Z, [ENTRY, UPPER - 0.03]);
    // The wall of the hall next door goes on over this one's ends.
    let segs = s.steps(12, 8, 0);
    vault(&mut s.m, WALLS, true, x, z, HALF, 0.4, ENTRY + 2., 0., segs);
    deco_box(
        &mut s.m,
        FLAGS,
        v3(x[0], ENTRY - 0.1, z - HALF),
        v3(x[1], ENTRY + 0.02, z + HALF),
    );
    let back = Wall::new([x[1], z], [-1., 0.], s.lod);
    let lining = [[-HALF, ENTRY], [HALF, ENTRY], [HALF, 9.8], [-HALF, 9.8]];
    let lining = lining.map(|[u, y]| back.point(u, y, 0.02));
    face(s.m.part(LIMEWASH), &lining, Vec3::NEG_X);
    let o = Opening::new(0., 0.8, ENTRY + 1.4, ENTRY + 3., Head::Round);
    back.pane(s.m.part(DAY), o, 0.05);
}
