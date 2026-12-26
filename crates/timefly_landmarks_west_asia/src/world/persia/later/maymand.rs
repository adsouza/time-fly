//! Maymand, a village cut into the sides of a dry valley: some 350 houses that are only holes,
//! one row over another, with a trench of loose stones before each door. Shepherds have spent
//! the winters in them for a couple of thousand years.
//!
//! The hill is behind, at `-z`.
use super::*;

const TUFF: Colour = [186, 162, 128];
const DEEPER: Colour = [160, 136, 106];
const HALF: f32 = 62.;
/// Where each row's face stands, and how high its foot is over the valley.
const ROWS: [[f32; 2]; 5] = [
    [17., 0.6],
    [7., 4.2],
    [-3., 7.8],
    [-13., 11.4],
    [-22., 14.6],
];
const HOUSE: f32 = 3.4;
const BACK: f32 = -31.;
const TOP: f32 = 18.;

pub(super) fn village(s: &mut Site) {
    let lived = s.phase != Some("shut");
    s.block(SCRUB, [0., 17., 2. * HALF, 36.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        for (i, [z, y]) in ROWS.into_iter().enumerate() {
            terrace(s, i, z, y);
        }
    });
    s.with_finish(Finish::Stone, |s| {
        for (i, [z, y]) in ROWS.into_iter().enumerate() {
            for k in 0..9 {
                let x = -51. + 12.6 * k as f32 + 3. * spread(i * 17 + k);
                if x.abs() < HALF - 9. - 3. * i as f32 {
                    house(s, Vec2::new(x, edge(i, x, z)), y, i * 9 + k, lived);
                }
            }
        }
        // The bath and the meeting room are holes too; only the shepherds' summer pens are built.
        for i in 0..3 {
            let p = Vec2::new(-34. + 33. * i as f32, 28.);
            s.ring(RUBBLE, p, [2.6, 3.3], 0., 1.9);
        }
    });
    for i in 0..s.steps(16, 12, 6) {
        let p = Vec2::new(-56. + 7.3 * i as f32, 31. - 7. * spread(i * 5));
        s.tree(p, LOW, 4. + 2.5 * spread(i * 7));
    }
}

/// How the face of a row wanders.
fn edge(i: usize, x: f32, z: f32) -> f32 {
    z + 1.7 * (0.11 * x + 1.3 * i as f32).sin() - 0.0021 * x * x
}

/// A shelf of soft rock from its face back into the hill.
fn terrace(s: &mut Site, i: usize, z: f32, y: f32) {
    let next = if i + 1 < ROWS.len() {
        ROWS[i + 1][1]
    } else {
        TOP
    };
    let wide = HALF - 1. - 3. * i as f32;
    let n = s.steps(20, 10, 4);
    let mut line: Vec<_> = (0..=n)
        .map(|k| {
            let x = wide * (2. * k as f32 / n as f32 - 1.);
            Vec2::new(x, edge(i, x, z))
        })
        .collect();
    let back = if i + 1 < ROWS.len() {
        ROWS[i + 1][0] - 11.
    } else {
        BACK
    };
    line.push(Vec2::new(wide, back.max(BACK)));
    line.push(Vec2::new(-wide, back.max(BACK)));
    let c = if i.is_multiple_of(2) {
        TUFF
    } else {
        [178, 154, 120]
    };
    s.polygon(c, &line, (y - 1.).max(0.), next + 0.3 * (i % 2) as f32);
}

/// A door with two windows' worth of dark, and the walled trench that leads to it.
fn house(s: &mut Site, p: Vec2, y: f32, seed: usize, lived: bool) {
    let z = p.y + 0.12;
    let wide = 2.1 + 1.1 * spread(seed * 3);
    s.panel(
        DEEPER,
        Vec2::new(p.x, z),
        Vec2::Y,
        [wide + 1.3, HOUSE - 0.1],
        y,
    );
    s.panel(
        NIGHT,
        Vec2::new(p.x, z + 0.08),
        Vec2::Y,
        [wide, HOUSE - 0.7],
        y,
    );
    if !s.near() {
        return;
    }
    let long = 4.2 + 1.6 * spread(seed * 5);
    for side in [-1., 1.] {
        let x = p.x + side * (0.5 * wide + 1.1);
        let at = [x, z + 0.5 * long, 0.8, long];
        s.taper(RUBBLE, at, y - 0.6, y + 2.2, [0.6, long - 1.2]);
    }
    if lived && seed.is_multiple_of(3) {
        s.block(TIMBER, [p.x, z + 0.24, 0.5 * wide, 0.1], y, y + 1.9);
    }
    if seed % 4 == 1 {
        // A carpet put out in the sun.
        s.block(
            [156, 52, 46],
            [p.x, z + long, 2. * wide, 0.16],
            y - 0.4,
            y + 0.9,
        );
    }
}
