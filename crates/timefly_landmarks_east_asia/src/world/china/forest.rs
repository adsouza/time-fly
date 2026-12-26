//! The Pagoda Forest of Shaolin: one pagoda for every master, thirteen centuries of them, on a
//! slope beside the monastery. `+x` runs along it.
use super::*;

const HALF: Vec2 = Vec2::new(96., 54.);
const TONES: [Colour; 4] = [
    [168, 142, 108],
    [150, 128, 100],
    [182, 158, 122],
    [142, 134, 120],
];
const PALE_STONE: Colour = [198, 190, 172];
const FLOOR: Colour = [150, 142, 104];
/// The tallest: 14.6 m, and the first to be built.
const TALLEST: f32 = 14.6;

/// One master's pagoda.
struct Tomb {
    p: Vec2,
    h: f32,
    kind: usize,
    tone: usize,
}

/// Where the pagoda `i` stands: rows that were never quite rows.
fn tomb(i: usize) -> Tomb {
    // Seven or so to a row across, thirty-five rows along, taken in no order.
    let k = (i * 89 + 41) % 252;
    let (row, col) = (k / 7, k % 7);
    let loose = Vec2::new(spread(i * 3 + 1), spread(i * 5 + 2)) - 0.5;
    let p = Vec2::new(
        5.2 * (row as f32 - 17.5) + 2.2 * loose.x,
        13.6 * (col as f32 - 3.) + 1.8 * (row % 2) as f32 + 3.6 * loose.y,
    );
    let share = spread(i * 7 + 3);
    let h = match i {
        0 => TALLEST,
        _ if share > 0.72 => 8. + 13. * (share - 0.72),
        _ => 2.6 + 6. * share,
    };
    let kind = if i == 0 {
        0
    } else {
        [0, 0, 0, 1, 1, 2, 0, 3][(i * 5) % 8]
    };
    Tomb {
        p,
        h,
        kind,
        tone: (i * 3) % 4,
    }
}

pub(super) fn pagodas(s: &mut Site) {
    let n = match s.phase {
        Some("tang") => 7,
        Some("jin") => 17,
        Some("yuan") => 61,
        Some("ming") => 204,
        _ => 241,
    };
    s.block(FLOOR, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    for i in 0..n {
        pagoda(s, &tomb(i));
    }
    let few = |p: Vec2| (0..n).all(|i| tomb(i).p.distance(p) > 3.4);
    // Cypresses between them.
    for i in 0..s.steps(150, 100, 50) {
        let p = 2. * (HALF - 3.) * (Vec2::new(spread(i * 11 + 4), spread(i * 23 + 9)) - 0.5);
        if few(p) {
            cypress(s, p, 5. + 6. * spread(i * 3));
        }
    }
}

fn cypress(s: &mut Site, p: Vec2, h: f32) {
    let r = 0.15 * h;
    let line = [(0.5 * r, 0.), (r, 0.25 * h), (0.7 * r, 0.6 * h), (0., h)];
    s.post(PINE, p, &line, s.steps(6, 5, 4));
}

fn pagoda(s: &mut Site, t: &Tomb) {
    let (h, c) = (t.h, TONES[t.tone]);
    let turned = PI / 4.;
    match t.kind {
        // Square, one storey and close roofs above it: one, three, five or seven.
        0 | 1 => {
            let tiers = if t.kind == 0 {
                ((h / 2.) as usize).clamp(1, 7)
            } else {
                1
            };
            let r = 0.22 * h.min(9.) + 0.35;
            let (body, roof) = (0.36 * h, 0.8 * h);
            let mut line = vec![(1.15 * r, 0.), (1.1 * r, 0.1 * h), (r, 0.11 * h), (r, body)];
            for k in 0..tiers {
                let [a, b] = [k, k + 1].map(|k| k as f32 / tiers as f32);
                let y = |t: f32| body + (roof - body) * t;
                let w = |t: f32| r * (1. - 0.5 * t.powf(1.6));
                line.push((w(a) * 1.32, y(a) + 0.2 * (y(b) - y(a))));
                line.push((w(b), y(a) + 0.5 * (y(b) - y(a))));
                line.push((w(b), y(b)));
            }
            line.extend([
                (0.5 * r, roof + 0.02 * h),
                (0.3 * r, 0.9 * h),
                (0.36 * r, 0.94 * h),
                (0., h),
            ]);
            s.drum_at(c, t.p, &line, 4, turned);
            if s.near() && h > 4. {
                // A stone door that never opens.
                let z = t.p.y + r * turned.cos();
                s.block(SHADE, [t.p.x, z, 0.36 * r, 0.12], 0.14 * h, 0.27 * h);
            }
        }
        // A bottle, as the lamas build them.
        2 => {
            let r = 0.17 * h + 0.2;
            let line = [
                (1.3 * r, 0.),
                (1.3 * r, 0.12 * h),
                (0.8 * r, 0.16 * h),
                (r, 0.3 * h),
                (1.1 * r, 0.44 * h),
                (0.7 * r, 0.56 * h),
                (0.4 * r, 0.6 * h),
                (0.24 * r, 0.84 * h),
                (0.6 * r, 0.87 * h),
                (0., h),
            ];
            s.drum_at(PALE_STONE, t.p, &line, s.steps(9, 7, 5), 0.);
        }
        // Six sides.
        _ => {
            let r = 0.16 * h + 0.3;
            let line = [
                (1.2 * r, 0.),
                (1.2 * r, 0.12 * h),
                (r, 0.14 * h),
                (0.95 * r, 0.5 * h),
                (1.35 * r, 0.56 * h),
                (0.8 * r, 0.66 * h),
                (0.75 * r, 0.76 * h),
                (1.05 * r, 0.8 * h),
                (0.3 * r, 0.88 * h),
                (0., h),
            ];
            s.drum_at(c, t.p, &line, 6, 0.);
        }
    }
}

impl Site<'_> {
    /// A turned solid on `n` flat sides, its first corner at `phase`, with two boxes to bump into.
    fn drum_at(&mut self, c: Colour, p: Vec2, profile: &[(f32, f32)], n: usize, phase: f32) {
        crate::parts::lathe_sides(self.m.part(c), p, profile, n, phase);
        let h = profile[profile.len() - 1].1;
        let wide = |lo: f32, hi: f32| {
            profile
                .iter()
                .filter(|q| q.1 >= lo && q.1 <= hi)
                .map(|q| q.0)
                .fold(0.1, f32::max)
                * if n == 4 { 1.42 } else { 1.8 }
        };
        for (lo, hi) in [(0., 0.55 * h), (0.55 * h, h)] {
            let w = wide(lo, hi);
            self.m
                .collide(point(p, 0.5 * (lo + hi)), Vec3::new(w, hi - lo, w));
        }
    }
}
