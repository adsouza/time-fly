//! Figures that more than one sight needs: horses, and people skating or riding.
use super::*;

/// A round limb through `line`, each point with its half-width.
pub(super) fn limb(s: &mut Site, line: &[(Vec3, f32)], c: Colour) {
    let n = s.steps(8, 6, 4);
    let ring = |i: usize| {
        let ahead = line[(i + 1).min(line.len() - 1)].0;
        let along = (ahead - line[i.saturating_sub(1)].0).normalize();
        let up = along.cross(Vec3::Z).normalize();
        let (at, r) = line[i];
        (0..n).map(move |k| {
            let d = radial(k, n) * r;
            at + up * d.x + Vec3::Z * d.y
        })
    };
    let rings: Vec<Vec<Vec3>> = (0..line.len()).map(|i| ring(i).collect()).collect();
    let part = s.m.part(c);
    for (i, pair) in rings.windows(2).enumerate() {
        let core = 0.5 * (line[i].0 + line[i + 1].0);
        for k in 0..n {
            let j = (k + 1) % n;
            let quad = [pair[0][k], pair[0][j], pair[1][j], pair[1][k]];
            face(part, &quad, 0.25 * quad.iter().sum::<Vec3>() - core);
        }
    }
    let along = (line[line.len() - 1].0 - line[0].0).normalize();
    face(part, &rings[0], -along);
    face(part, &rings[line.len() - 1], along);
}

/// A horse `size` times as large as life that looks along `+x`, with its harness or saddle in the
/// second colour. Its feet are at `foot`.
pub(super) fn horse(s: &mut Site, at: Vec2, foot: f32, size: f32, [coat, tack]: [Colour; 2]) {
    let p = |x: f32, y: f32, z: f32| point(at + size * Vec2::new(x, z), foot + size * y);
    let scaled = |line: &[(Vec3, f32)]| -> Vec<(Vec3, f32)> {
        line.iter()
            .map(|&(q, r)| (p(q.x, q.y, q.z), size * r))
            .collect()
    };
    let body = [
        (Vec3::new(-0.86, 1.18, 0.), 0.2),
        (Vec3::new(-0.62, 1.2, 0.), 0.3),
        (Vec3::new(0., 1.14, 0.), 0.29),
        (Vec3::new(0.5, 1.17, 0.), 0.31),
        (Vec3::new(0.76, 1.24, 0.), 0.22),
    ];
    limb(s, &scaled(&body), coat);
    let neck = [
        (Vec3::new(0.58, 1.26, 0.), 0.23),
        (Vec3::new(0.86, 1.6, 0.), 0.16),
        (Vec3::new(1.0, 1.84, 0.), 0.13),
        (Vec3::new(1.16, 1.8, 0.), 0.12),
        (Vec3::new(1.42, 1.6, 0.), 0.075),
    ];
    limb(s, &scaled(&neck), coat);
    let dark = coat.map(|v| (f32::from(v) * 0.5) as u8);
    for (x, z, knee) in [
        (0.52, -0.17, 0.05),
        (0.6, 0.17, -0.04),
        (-0.66, -0.18, 0.1),
        (-0.72, 0.18, 0.07),
    ] {
        s.rod(coat, p(x, 1., z), p(x + knee, 0.5, z), 0.085 * size);
        s.rod(coat, p(x + knee, 0.5, z), p(x, 0., z), 0.05 * size);
    }
    if s.near() {
        s.rod(dark, p(-0.95, 1.3, 0.), p(-1.12, 0.62, 0.), 0.07 * size);
        s.rod(dark, p(0.66, 1.62, 0.), p(0.92, 1.95, 0.), 0.06 * size);
        for z in [-0.06, 0.06] {
            s.rod(coat, p(1., 1.9, z), p(0.98, 2.05, z), 0.03 * size);
        }
        let girth = [
            (p(-0.18, 1.16, 0.), 0.315 * size),
            (p(0.22, 1.16, 0.), 0.315 * size),
        ];
        limb(s, &girth, tack);
    }
    s.m.collide(p(0., 1., 0.), Vec3::splat(size) * Vec3::new(1.4, 0.9, 1.4));
}

/// Someone out in the park, `way` round: rounded legs, a coat and a head with dark hair, as the
/// game's other people are.
pub(in crate::world) fn person(s: &mut Site, at: Vec2, foot: f32, way: f32, dress: [Colour; 2]) {
    villager(s, at, foot, way, dress, anyones(at));
}

/// Someone of the city, whose skin is one of its many.
fn anyones(at: Vec2) -> Colour {
    const SKINS: [Colour; 4] = [
        [232, 190, 158],
        [196, 148, 112],
        [140, 98, 70],
        [98, 68, 50],
    ];
    SKINS[(at.x.abs() * 3. + at.y.abs() * 7.) as usize % SKINS.len()]
}

/// [`person`] with this `skin`.
pub(super) fn villager(
    s: &mut Site,
    at: Vec2,
    foot: f32,
    way: f32,
    [coat, legs]: [Colour; 2],
    skin: Colour,
) {
    s.placed(at, way, |s| {
        for (z, x) in [(-0.09, 0.12), (0.09, -0.12)] {
            s.rod(
                legs,
                Vec3::new(x, foot, z),
                Vec3::new(0., foot + 0.82, z),
                0.075,
            );
        }
    });
    body(s, at, foot, way, [coat, skin]);
}

/// Someone on a stool: their body over bent knees, with their feet at `foot`.
pub(super) fn sitter(s: &mut Site, at: Vec2, foot: f32, way: f32, [coat, legs]: [Colour; 2]) {
    s.placed(at, way, |s| {
        for z in [-0.1, 0.1] {
            let knee = Vec3::new(0.42, foot + 0.48, z);
            s.rod(legs, Vec3::new(0., foot + 0.5, z), knee, 0.075);
            s.rod(legs, knee, Vec3::new(0.44, foot, z), 0.065);
        }
    });
    body(s, at, foot - 0.3, way, [coat, anyones(at)]);
}

/// The coat and the head of someone whose feet, if they stood, would be at `foot`.
fn body(s: &mut Site, at: Vec2, foot: f32, way: f32, [coat, skin]: [Colour; 2]) {
    s.placed(at, way, |s| {
        s.roundel(
            coat,
            [0., 0.],
            &[
                (0.17, foot + 0.72),
                (0.2, foot + 1.2),
                (0.14, foot + 1.42),
                (0., foot + 1.46),
            ],
        );
        if s.near() {
            for z in [-1., 1.] {
                let shoulder = Vec3::new(0., foot + 1.34, 0.18 * z);
                s.rod(
                    coat,
                    shoulder,
                    Vec3::new(0.1 * z, foot + 0.86, 0.32 * z),
                    0.055,
                );
            }
        }
        s.roundel(
            skin,
            [0.01, 0.],
            &[
                (0.07, foot + 1.44),
                (0.115, foot + 1.56),
                (0.11, foot + 1.66),
                (0., foot + 1.7),
            ],
        );
        s.roundel(
            [34, 28, 26],
            [-0.03, 0.],
            &[
                (0.115, foot + 1.58),
                (0.125, foot + 1.67),
                (0.07, foot + 1.75),
                (0., foot + 1.77),
            ],
        );
    });
}

/// A low plant that the fly brushes through: a clump of `c`, `r` wide and `high`.
pub(super) fn clump(s: &mut Site, c: Colour, at: Vec2, foot: f32, [r, high]: [f32; 2]) {
    let n = s.steps(6, 5, 4);
    let ring = |i: usize, k: f32, y: f32| point(at + radial(i, n) * r * k, foot + high * y);
    let part = s.m.part(c);
    for i in 0..n {
        let out = point(radial(2 * i + 1, 2 * n), 0.3);
        let low = [
            ring(i, 0.65, 0.),
            ring(i + 1, 0.65, 0.),
            ring(i + 1, 1., 0.6),
            ring(i, 1., 0.6),
        ];
        face(part, &low, out);
        face(
            part,
            &[
                ring(i, 1., 0.6),
                ring(i + 1, 1., 0.6),
                point(at, foot + high),
            ],
            out + Vec3::Y,
        );
    }
}

/// A plant in flower: leaves `r` wide under blossoms of `c`, up to `high`.
pub(super) fn flowers(s: &mut Site, c: Colour, at: Vec2, foot: f32, [r, high]: [f32; 2]) {
    const LEAVES: Colour = [76, 112, 54];
    clump(s, LEAVES, at, foot, [r, 0.7 * high]);
    let n = s.steps(7, 4, 3);
    let size = r * (0.2 + 0.4 / n as f32);
    let turn = Vec2::from_angle(at.x * 3. + at.y * 5.);
    for i in 0..n {
        // One in the middle and the rest round it, each a cup that opens upward.
        let out = if i == 0 { 0.1 } else { 0.68 };
        let at = at + turn.rotate(radial(i, n - 1)) * r * out;
        let y = foot
            + high
                * if i == 0 {
                    1.
                } else {
                    0.72 + 0.09 * (i % 3) as f32
                };
        let rim = |k: usize| point(at + size * radial(k, 4), y);
        let part = s.m.part(c);
        for k in 0..4 {
            let away = point(radial(2 * k + 1, 8), 0.);
            let [a, b] = [rim(k), rim(k + 1)];
            face(part, &[a, b, point(at, y - size)], away - Vec3::Y);
            face(
                part,
                &[a, b, point(at, y + 0.4 * size)],
                away + 2. * Vec3::Y,
            );
        }
    }
}
