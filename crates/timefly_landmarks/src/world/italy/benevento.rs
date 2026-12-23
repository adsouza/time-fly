//! Santa Sofia at Benevento, the small round church of the Longobard duke Arechis: six old columns
//! in a ring, ten posts round them, and walls folded like a star. `+x` runs toward the three apses.
use super::*;

/// Half of its 23.5 m.
const R: f32 = 11.75;
const EAVES: f32 = 7.4;
const STONE: Colour = [206, 194, 168];

pub(super) fn sophia(s: &mut Site) {
    let baroque = s.phase == Some("baroque");
    s.with_finish(Finish::Stone, |s| {
        let line = outline(baroque);
        let floor: Vec<_> = line.iter().map(|p| *p * 0.97).collect();
        s.polygon(PATCH, &floor, 0., FLOOR);
        let n = line.len();
        for i in 0..n {
            let (a, b) = (line[i], line[(i + 1) % n]);
            // The door is in the straight front.
            if a.x < -9.8 && b.x < -9.8 && a.distance(b) > 6. {
                let wide = a.distance(b);
                let mid = (a + b) * 0.5;
                s.gateway(
                    STONE,
                    mid,
                    [0., EAVES],
                    [wide, 0.8],
                    &[[0., 2.4, 4.2 + FLOOR]],
                );
                continue;
            }
            segment(&mut s.m, STONE, a, b, 0., EAVES, 0.7);
        }
        // Three round ends, the middle one the largest.
        if !baroque {
            for (turn, r) in [(-0.42, 1.9), (0., 2.3), (0.42, 1.9)] {
                let out = Vec2::from_angle(turn * PI * 0.5);
                s.placed(out * (R - 1.2), turn * PI * 0.5, |s| {
                    s.apse(STONE, Vec2::ZERO, r, EAVES - 1.4);
                });
            }
        }
        inside(s);
        let lid: Vec<_> = line.iter().map(|p| *p * 1.04).collect();
        s.with_finish(Finish::RoofTile, |s| roof(s, &lid));
        lantern(s);
        if s.phase != Some("first") {
            front(s);
        }
    });
}

/// The wall's line: a front, a round back, and between them the points of a star.
fn outline(round: bool) -> Vec<Vec2> {
    if round {
        let mut line: Vec<_> = (0..=20)
            .map(|i| Vec2::from_angle(PI * (0.86 - 1.72 * i as f32 / 20.)) * R)
            .collect();
        line.push(Vec2::new(-10.4, -4.4));
        line.push(Vec2::new(-10.4, 4.4));
        return line;
    }
    let mut line = vec![Vec2::new(-10.4, -4.6), Vec2::new(-10.4, 4.6)];
    let half = [
        (-8.2, 4.6),
        (-8.8, 8.2),
        (-4.8, 7.8),
        (-3.6, 11.4),
        (0.4, 9.2),
        (3.4, 11.2),
        (7.4, 9.),
        (10.2, 5.4),
    ];
    line.extend(half.map(Vec2::from));
    line.push(Vec2::new(R, 0.));
    line.extend(half.iter().rev().map(|&(x, z)| Vec2::new(x, -z)));
    line
}

/// Six columns from a temple of Isis under the dome, and the ring of eight posts and two columns.
fn inside(s: &mut Site) {
    for i in 0..6 {
        let p = radial(2 * i + 1, 12) * 3.5;
        s.smooth_column(MARBLE, p, FLOOR, [0.27, 4.1]);
        let q = radial(2 * i + 3, 12) * 3.5;
        segment(&mut s.m, STONE, p, q, FLOOR + 5., EAVES + 2.8, 0.6);
        s.block(STONE, [p.x, p.y, 0.7, 0.7], FLOOR + 4.1, FLOOR + 5.);
    }
    for i in 0..10 {
        let p = radial(2 * i + 1, 20) * 7.2;
        // Bands of white stone and brick by turns.
        if i == 4 || i == 5 {
            s.smooth_column(MARBLE, p, FLOOR, [0.26, 4.2]);
        } else {
            for k in 0..s.steps(6, 3, 1) {
                let h = 4.2 / s.steps(6, 3, 1) as f32;
                let c = [STONE, BRICK][k % 2];
                let y = FLOOR + h * k as f32;
                s.block(c, [p.x, p.y, 0.8, 0.8], y, y + h);
            }
        }
        let q = radial(2 * i + 3, 20) * 7.2;
        segment(&mut s.m, STONE, p, q, FLOOR + 4.2, EAVES + 0.5, 0.5);
    }
    s.block(MARBLE, [6.4, 0., 0.9, 1.6], FLOOR, FLOOR + 1.);
}

/// Tiles from the wall up to the lantern, laid in steps so that the church stays hollow.
fn roof(s: &mut Site, lid: &[Vec2]) {
    let rows = 1;
    let n = lid.len();
    let before = s.m.colliders.len();
    s.shell(CLAY_TILE, rows, n, |u, v| {
        let k = (v * n as f32).round() as usize % n;
        let out = lid[k];
        let inner = out.normalize_or(Vec2::X) * 3.9;
        point(out.lerp(inner, u), EAVES + 0.05 + 2.7 * u)
    });
    s.m.colliders.truncate(before);
    for (r, y) in [(9.4, 0.7), (7.2, 1.4), (5.2, 2.1)] {
        let m = 16;
        for i in 0..m {
            let p = radial(i, m) * r;
            let size = Vec3::new(2.6, 0.5, 2.6);
            s.m.collide(point(p, EAVES + y), size);
        }
    }
}

/// The six-sided drum over the middle, with a low tiled cap, higher since the earthquake.
fn lantern(s: &mut Site) {
    let up = if s.phase == Some("first") { 2.4 } else { 4. };
    let lo = EAVES + 2.6;
    for i in 0..6 {
        let (a, b) = (radial(2 * i + 1, 12) * 3.9, radial(2 * i + 3, 12) * 3.9);
        segment(&mut s.m, STONE, a, b, lo, lo + up, 0.5);
        let mid = (a + b) * 0.5;
        let out = mid.normalize();
        let line = arch(1., 0.6 * up, false, s.steps(4, 2, 1));
        s.relief(
            DARK,
            point(mid + out * 0.25, lo + 0.25 * up),
            out,
            &line,
            0.05,
        );
    }
    s.with_finish(Finish::RoofTile, |s| {
        s.roundel(CLAY_TILE, [0., 0.], &[(4.4, lo + up), (0., lo + up + 2.2)]);
    });
}

/// The front of 1705: a curved gable, and the old carved doorway with gold over the door.
fn front(s: &mut Site) {
    let x = -10.8;
    let line: Vec<_> = [
        (6., 0.),
        (6., 7.6),
        (4.6, 8.4),
        (3.4, 10.4),
        (0., 11.6),
        (-3.4, 10.4),
        (-4.6, 8.4),
        (-6., 7.6),
        (-6., 0.),
        (-1.4, 0.),
        (-1.4, 4.8),
        (1.4, 4.8),
        (1.4, 0.),
    ]
    .map(Vec2::from)
    .to_vec();
    s.pierced(PLASTER, Vec3::new(x, 0., 0.), Vec2::Y, &line, 0.5);
    for side in [-1., 1.] {
        s.m.collide(Vec3::new(x, 3.8, side * 3.7), Vec3::new(0.5, 7.6, 4.6));
        s.block(MARBLE, [x - 0.4, side * 1.7, 0.4, 0.5], 0., 4.8);
        s.block(PLASTER, [x - 0.35, side * 5.4, 0.3, 0.7], 0., 7.6);
    }
    s.m.collide(Vec3::new(x, 7.8, 0.), Vec3::new(0.5, 6., 8.));
    let lunette: Vec<_> = (0..=8)
        .map(|i| Vec2::from_angle(PI * i as f32 / 8.) * 1.5)
        .collect();
    s.relief(
        GILT,
        Vec3::new(x - 0.25, 4.9, 0.),
        Vec2::NEG_X,
        &lunette,
        0.12,
    );
}
