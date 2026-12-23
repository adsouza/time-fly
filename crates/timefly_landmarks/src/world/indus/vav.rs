//! Rani-ki-Vav, the queen's stepwell at Patan: a stair going down seven storeys between carved
//! walls and under towers of pillars to a well at its west end. The model stands on the well's
//! floor, in a cut, and `+x` runs east, up the stair.
use super::*;

const STONE: Colour = [204, 174, 132];
const CARVED: Colour = [218, 190, 148];
/// The dry ground round the well, in the tone of the land it lies in.
const DRY: Colour = [160, 146, 92];
/// The ground above the floor, and the block of earth's half length and width.
pub(super) const TOP: f32 = 23.;
const HALF: [f32; 2] = [43., 17.];
/// The stair's cut: where it starts at the bottom, where it reaches the ground, and its width.
const CUT: [f32; 3] = [-26., 40., 19.];
/// The well's middle and radius.
const WELL: [f32; 2] = [-34., 5.];
/// The towers over the stair: where each stands and how many storeys it rises from the stair.
const TOWERS: [[f32; 2]; 4] = [[22., 2.], [8., 3.], [-6., 5.], [-20., 6.]];

pub(super) fn stepwell(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let earth = [0., 0., 2. * HALF[0], 2. * HALF[1]];
    let shaft = [WELL[0], 0., 2. * WELL[1], 2. * WELL[1]];
    if phase == "silted" {
        s.slab_round(DRY, earth, &[shaft], 0., TOP + 0.2);
        shaft_wall(s, 14.);
        for i in 0..5 {
            // A few pillar heads still show in the sand.
            let p = [-22. + 3.4 * i as f32, 3. * (spread(i) - 0.5)];
            s.block(
                STONE,
                [p[0], p[1], 0.7, 0.7],
                TOP,
                TOP + 0.4 + 0.8 * spread(i + 3),
            );
        }
        return;
    }
    let long = CUT[1] - CUT[0];
    let mid = 0.5 * (CUT[0] + CUT[1]);
    let cut = [mid, 0., long, CUT[2]];
    let slot = [-29.4, 0., 7., 6.];
    s.slab_round(DRY, earth, &[shaft, cut, slot], 0., TOP + 0.2);
    shaft_wall(s, 0.6);
    let whole = phase == "new";
    sides(s, whole);
    stair(s);
    for [x, storeys] in TOWERS {
        pillars(s, x, storeys as usize, whole);
    }
    rim(s, cut);
}

/// How high the stair is at `x`.
fn tread(x: f32) -> f32 {
    TOP * ((x + 18.) / (CUT[1] + 18.)).clamp(0.03, 1.)
}

/// The round lining of the well, with the water in it at `water`.
fn shaft_wall(s: &mut Site, water: f32) {
    let n = s.steps(24, 14, 8);
    let p = Vec2::new(WELL[0], 0.);
    // The side toward the stair is open below the top storey.
    s.arc(
        STONE,
        p,
        [WELL[1] - 0.9, 0.9],
        [0.62, TAU - 0.62],
        n,
        [0., TOP + 0.5],
    );
    s.block(
        POOL,
        [p.x, 0., 2. * WELL[1] - 0.4, 2. * WELL[1] - 0.4],
        0.,
        water,
    );
    // Earth out to the corners of the square hole the lining stands in.
    s.arc(
        DRY,
        p,
        [WELL[1], 2.1],
        [0.62, TAU - 0.62],
        n,
        [TOP - 1., TOP + 0.19],
    );
    if !s.near() {
        return;
    }
    for i in 0..4 {
        let y = 5. + 5. * i as f32;
        if y > water {
            s.arc(
                CARVED,
                p,
                [WELL[1] - 1.3, 0.4],
                [0.7, TAU - 0.7],
                n,
                [y, y + 0.5],
            );
        }
    }
}

/// Walls in tiers down each side, the lower ones standing farther in, with gods along them.
fn sides(s: &mut Site, whole: bool) {
    let long = CUT[1] - CUT[0];
    let mid = 0.5 * (CUT[0] + CUT[1]);
    let tiers = [[0., 9., 3.2], [9., 16., 1.9], [16., TOP, 0.9]];
    for side in [-1., 1.] {
        let edge = side * 0.5 * CUT[2];
        for [lo, hi, thick] in tiers {
            let z = edge - side * 0.5 * thick;
            s.block(STONE, [mid, z, long, thick], lo, hi);
            if !s.near() {
                continue;
            }
            let face = edge - side * thick;
            s.block(CARVED, [mid, face, long, 0.35], hi - 0.5, hi - 0.1);
            let n = s.steps(17, 9, 0);
            for i in 0..n {
                let x = CUT[0] + long * (i as f32 + 0.5) / n as f32;
                let y = hi - 3.6;
                if y < tread(x) + 0.2 {
                    continue;
                }
                niche(s, Vec2::new(x, face), side, y, whole || i % 5 != 2);
            }
        }
        // The west end's shoulders beside the slot to the well.
        let z = side * (3. + 0.25 * (CUT[2] - 6.));
        s.block(
            STONE,
            [CUT[0] - 0.2, z, 0.8, 0.5 * CUT[2] - 3.],
            0.,
            TOP + 0.3,
        );
        // And the slot's own walls.
        let slot = [-29.1, side * 2.8, 6.6, 0.4];
        s.block(STONE, slot, 0., TOP + 0.3);
    }
}

/// A god or a dancer between two little pillars, under a small roof.
fn niche(s: &mut Site, p: Vec2, side: f32, lo: f32, kept: bool) {
    let z = p.y - side * 0.2;
    s.block(CARVED, [p.x, z, 2.2, 0.5], lo - 0.3, lo);
    s.block(CARVED, [p.x, z, 2.2, 0.5], lo + 2.2, lo + 2.5);
    s.block(SHADE, [p.x, p.y - side * 0.04, 1.6, 0.1], lo, lo + 2.2);
    if s.full() {
        for u in [-0.95, 0.95] {
            s.block(CARVED, [p.x + u, z, 0.2, 0.4], lo, lo + 2.2);
        }
        if kept {
            s.block(CARVED, [p.x, z, 0.42, 0.24], lo, lo + 1.5);
            s.block(CARVED, [p.x, z, 0.9, 0.2], lo + 0.9, lo + 1.15);
            s.block(CARVED, [p.x, z, 0.28, 0.26], lo + 1.5, lo + 1.95);
        }
    }
}

/// The long stair, with a landing under each tower, and the pool at its foot.
fn stair(s: &mut Site) {
    let wide = CUT[2] - 6.4;
    let n = s.steps(46, 26, 12);
    let [a, b] = [-18., CUT[1]];
    for i in 0..n {
        let step = (b - a) / n as f32;
        let x = a + step * (i as f32 + 0.5);
        let y = tread(x + 0.5 * step).max(0.62);
        let w = if y > 16. {
            CUT[2] - 1.8
        } else if y > 9. {
            CUT[2] - 3.8
        } else {
            wide
        };
        s.block(STONE, [x, 0., step, w], 0., y);
    }
    // The tank before the well.
    s.block(POOL, [-22.4, 0., 8., wide], 0., 0.62);
    s.block(STONE, [-29.4, 0., 7., 6.], 0., 0.62);
}

/// A tower of pillars across the stair, floor over floor, up to the level of the ground.
fn pillars(s: &mut Site, x: f32, storeys: usize, whole: bool) {
    let foot = tread(x - 2.6).max(0.62);
    let high = (TOP - foot) / storeys as f32;
    // The highest floors of the middle towers have fallen.
    let kept = if whole || storeys < 3 {
        storeys
    } else {
        storeys - 1 - usize::from(storeys == 5)
    };
    for k in 0..kept {
        let (lo, hi) = (foot + high * k as f32, foot + high * (k + 1) as f32);
        let wide = if hi > 16. {
            CUT[2] - 1.8
        } else if hi > 9. {
            CUT[2] - 3.8
        } else {
            CUT[2] - 6.4
        };
        let n = s.steps(6, 4, 3);
        for u in [-2.2, 2.2] {
            for j in 0..n {
                let z = (wide - 1.2) * (j as f32 / (n - 1) as f32 - 0.5);
                let base = lo.max(tread(x + u + 0.4));
                if hi - 0.7 <= base {
                    continue;
                }
                s.block(CARVED, [x + u, z, 0.55, 0.55], base, hi - 0.7);
                if s.full() {
                    s.block(CARVED, [x + u, z, 0.85, 1.3], hi - 1.1, hi - 0.7);
                    let mid = 0.5 * (base + hi - 0.7);
                    s.block(CARVED, [x + u, z, 0.72, 0.72], mid - 0.2, mid + 0.2);
                }
            }
        }
        // Floors have an open middle, for the light.
        let hole = [[x, 0., 2.2, 0.4 * wide]];
        s.slab_round(STONE, [x, 0., 5.4, wide], &hole, hi - 0.7, hi - 0.2);
    }
}

/// A kerb of worn stone along both sides of the cut.
fn rim(s: &mut Site, [x, _, l, w]: [f32; 4]) {
    for side in [-1., 1.] {
        let at = [x, side * (0.5 * w + 0.8), l, 1.6];
        s.block(STONE, at, TOP - 0.1, TOP + 0.4);
    }
}
