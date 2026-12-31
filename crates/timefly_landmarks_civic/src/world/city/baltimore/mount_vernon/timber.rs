//! The dark timber within: posts on iron columns, arches from post to post and across the nave,
//! and ribs along the slopes of the ceilings.
use super::*;

const TIMBER: Colour = [44, 33, 28];
/// The columns' white iron.
const WHITE: Colour = [224, 218, 204];
/// How far from the axis the columns stand, and their heads.
pub(super) const ROW: f32 = NAVE - 0.35;
const HEAD: f32 = 8.8;
/// The ceiling under the nave's roof: its height at the axis, and its fall for each metre out.
const PEAK: f32 = RIDGE - 0.6;
const FALL: f32 = (RIDGE - EAVES) / NAVE;

/// A curved timber through `line`, `r` thick, that the fly must go round.
fn rib(s: &mut Site, line: &[Vec3], r: f32) {
    for w in line.windows(2) {
        // Each piece runs a little past the bend, so that no notch shows there.
        let past = (w[1] - w[0]).normalize_or_zero() * r * 0.45;
        s.beam(TIMBER, w[0] - past, w[1] + past, r);
    }
}

/// One that lies against a ceiling or a wall.
fn lath(s: &mut Site, a: Vec3, b: Vec3, r: f32) {
    s.rod(TIMBER, a, b, r);
}

pub(super) fn draw(s: &mut Site) {
    for z in COLUMNS {
        for k in 0..2 {
            column(s, k, z);
            aisle_frame(s, k, z);
        }
        truss(s, z);
    }
    arcade(s);
    // Rafters between the trusses, and the purlins along the slopes.
    for z in [15., 11., 7., 3., -1., -5., -9., 17., 19.5, 21.5] {
        for k in 0..2 {
            lath(
                s,
                ceiling(k, if z > 17.5 { 4.9 } else { NAVE - 0.6 }, z),
                ceiling(k, 0., z),
                0.07,
            );
        }
    }
    for k in 0..2 {
        for half in [0.12, 2., 4.] {
            lath(
                s,
                ceiling(k, half, PULPIT[0]),
                ceiling(k, half, FRONT[0]),
                0.08,
            );
        }
    }
}

/// A point just under the nave's ceiling, `half` from the axis on side `k`.
fn ceiling(k: usize, half: f32, z: f32) -> Vec3 {
    v(AXIS + sides::way(k) * half, PEAK - FALL * half - 0.08, z)
}

/// A slim fluted column of iron, and the post that stands on it.
fn column(s: &mut Site, k: usize, z: f32) {
    let c = v2(AXIS + sides::way(k) * ROW, z);
    let y = |t: f32| FLOOR + t;
    let line = [
        (0.3, y(0.)),
        (0.3, y(0.5)),
        (0.17, y(0.65)),
        (0.15, HEAD - 0.7),
        (0.22, HEAD - 0.62),
        (0.18, HEAD - 0.55),
        (0.36, HEAD - 0.1),
        (0.36, HEAD),
    ];
    let n = s.steps(8, 6, 4);
    lathe_sides(s.m.part(WHITE), c, &line, n, 0.);
    let mid = 0.5 * (FLOOR + HEAD);
    s.m.collide(point(c, mid), v(0.4, HEAD - FLOOR, 0.4));
    let [lo, hi] = [
        v(c.x - 0.2, HEAD, z - 0.2),
        v(c.x + 0.2, LEAN - 0.5, z + 0.2),
    ];
    solid_box(&mut s.m, TIMBER, lo, hi);
}

/// The pointed arch across the nave on two posts, and its struts to the ceiling.
fn truss(s: &mut Site, z: f32) {
    let foot = 10.2;
    let line = arch_section(ROW - 0.1, 1.25, s.steps(12, 8, 4));
    let line: Vec<Vec3> = line.iter().map(|p| v(AXIS + p.x, foot + p.y, z)).collect();
    rib(s, &line, 0.19);
    for k in 0..2 {
        lath(s, ceiling(k, NAVE - 0.6, z), ceiling(k, 0., z), 0.14);
        let side = sides::way(k);
        for p in line.iter().step_by(3) {
            let half = (p.x - AXIS) * side;
            if half < 0.8 || half > ROW - 0.2 {
                continue;
            }
            // Out to the slope, square to it.
            let up = PEAK - FALL * half - p.y;
            let t = up / (FALL + 1. / FALL);
            lath(s, *p, *p + v(side * t, t / FALL, 0.), 0.09);
        }
    }
    let top = line[line.len() / 2];
    lath(s, top, v(AXIS, PEAK, z), 0.12);
}

/// The pointed arches from post to post along both sides of the nave, and the plate over them.
fn arcade(s: &mut Site) {
    for k in 0..2 {
        let x = AXIS + sides::way(k) * ROW;
        let mut feet = COLUMNS.to_vec();
        feet.insert(0, 17.);
        feet.push(PULPIT[0] - 1.3);
        for w in feet.windows(2) {
            let half = 0.5 * (w[0] - w[1]);
            let mid = 0.5 * (w[0] + w[1]);
            let line = arch_section(half - 0.15, 0.55, s.steps(8, 6, 4));
            let line: Vec<Vec3> = line
                .iter()
                .map(|p| v(x, 9.9 + p.y, mid + p.x))
                .filter(|p| p.z > PULPIT[0])
                .collect();
            rib(s, &line, 0.11);
        }
        // It ends at the room between the towers.
        let z = [PULPIT[0], [17.1, 19.][k]];
        let [lo, hi] = [
            v(x - 0.24, LEAN - 0.75, z[0]),
            v(x + 0.24, LEAN - 0.35, z[1]),
        ];
        solid_box(&mut s.m, TIMBER, lo, hi);
        // The strip of small lights over the plate, blue against the day.
        let side = sides::way(k);
        let inner = AXIS + side * (NAVE - 0.5);
        let wall = Wall::new([inner, 0.], [-side, 0.], s.lod);
        let [z0, end] = z;
        let mut z = z0 + 0.4;
        while z < end - 0.4 {
            let u = along(&wall, [inner, z]);
            let pane = Opening::new(u, 0.42, LEAN + 0.35, EAVES - 0.5, Head::Flat);
            let look = s.m.finished_part(Finish::Stained(Side::Inside), CLERESTORY);
            wall.pane(look, pane, 0.03);
            z += 0.62;
        }
    }
}
const CLERESTORY: Colour = [104, 156, 206];

/// A brace from the post out to the aisle's wall, and the rafter over it.
fn aisle_frame(s: &mut Site, k: usize, z: f32) {
    let side = sides::way(k);
    let x = AXIS + side * ROW;
    let [_, inner] = [WEST, EAST][k];
    let half = 0.5 * (inner - x).abs();
    let mid = 0.5 * (x + inner);
    let line = arch_section(half - 0.1, 0.3, s.steps(8, 6, 4));
    let foot = AISLE_EAVES[k] - 2.4;
    let roof = |x: f32| {
        let t = ((x - inner) * -side / (2. * half + 0.35)).clamp(0., 1.);
        AISLE_EAVES[k] - 0.42 + (LEAN - AISLE_EAVES[k]) * t
    };
    let line: Vec<Vec3> = line
        .iter()
        .map(|p| v(mid + p.x, (foot + p.y).min(roof(mid + p.x)), z))
        .collect();
    rib(s, &line, 0.1);
    lath(s, v(inner, roof(inner), z), v(x, roof(x), z), 0.12);
    // The corbel that takes it.
    let c = v(inner - side * 0.15, foot - 0.3, z);
    deco_box(
        &mut s.m,
        CREAM,
        c - Vec3::splat(0.18),
        c + Vec3::splat(0.18),
    );
}
