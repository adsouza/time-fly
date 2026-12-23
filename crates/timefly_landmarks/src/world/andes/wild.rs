//! Two small places: a camp of the Chinchorro fishers at Arica, who made the first mummies, and
//! giant puyas in flower below Huascarán.
use super::*;

const SAND: Colour = [198, 170, 128];
const REED: Colour = [186, 162, 108];
const HIDE: Colour = [128, 96, 70];
const NET: Colour = [146, 132, 104];
const SHELL: Colour = [224, 216, 200];
const RENDER: Colour = [206, 184, 150];
const GLASS: Colour = [104, 128, 136];

/// The fishers' camp on the slope over the sea, and later the museum built over their graves.
/// `+x` runs along the bearing of 142 degrees.
pub(super) fn camp(s: &mut Site) {
    if s.phase == Some("museum") {
        museum(s);
        return;
    }
    // Low shelters of poles and reed mats, bowed like upturned boats.
    for (i, [x, z, turn]) in [
        [-14., -3.6, 0.1],
        [-4.6, 3.9, 0.2],
        [2.6, -3.8, -0.1],
        [13.4, 4., 3.1],
    ]
    .into_iter()
    .enumerate()
    {
        s.placed(Vec2::new(x, z), turn, |s| shelter(s, i));
    }
    // Racks of split fish and a net hung up to mend.
    for (a, b) in [([-7.6, -4.6], [-1., -5.2]), ([10., -5.4], [15., -4.8])] {
        let [a, b] = [a, b].map(Vec2::from_array);
        for p in [a, b] {
            s.post(TIMBER, p, &[(0.06, 0.), (0.05, 1.8)], 5);
        }
        s.rod(TIMBER, point(a, 1.7), point(b, 1.7), 0.04);
        for i in 0..s.steps(9, 6, 2) {
            let p = a.lerp(b, (i as f32 + 0.6) / 9.6);
            s.block(HIDE, [p.x, p.y, 0.12, 0.12], 1.1, 1.66);
        }
    }
    let [a, b] = [Vec2::new(1., 5.4), Vec2::new(7., 5.9)];
    for p in [a, b] {
        s.post(TIMBER, p, &[(0.06, 0.), (0.05, 2.)], 5);
    }
    let quad = [point(a, 0.9), point(b, 0.9), point(b, 1.95), point(a, 1.95)];
    for way in [-1., 1.] {
        face(s.m.part(NET), &quad, Vec3::Z * way);
    }
    // A heap of shells, and graves marked only by low mounds of sand.
    s.taper(SHELL, [11., -0.4, 3., 2.6], 0., 0.9, [0.8, 0.8]);
    for i in 0..5 {
        s.taper(
            SAND,
            [-15.4 + 2.1 * i as f32, 4.4, 1.5, 2.8],
            0.,
            0.64,
            [0.7, 1.8],
        );
    }
}

fn shelter(s: &mut Site, i: usize) {
    let (long, r, h) = (4.6, 1.8, 1.7 + 0.2 * (i % 2) as f32);
    let n = s.steps(8, 5, 3);
    let c = if i.is_multiple_of(2) { REED } else { HIDE };
    let line: Vec<_> = (0..=n)
        .map(|k| {
            let a = PI * k as f32 / n as f32;
            Vec2::new(-r * a.cos(), h * a.sin().max(0.).powf(0.7))
        })
        .collect();
    let at = |p: Vec2, x: f32| Vec3::new(x, p.y, p.x);
    for w in line.windows(2) {
        let quad = [at(w[0], 0.), at(w[1], 0.), at(w[1], long), at(w[0], long)];
        for up in [-1., 1.] {
            face(
                s.m.part(c),
                &quad,
                Vec3::new(0., up * (w[0].y + w[1].y), up * (w[0].x + w[1].x)),
            );
        }
        let (lo, hi) = (w[0].min(w[1]), w[0].max(w[1]));
        let mid = (lo + hi) * 0.5;
        s.m.collide(
            Vec3::new(0.5 * long, mid.y, mid.x),
            Vec3::new(long, (hi.y - lo.y).max(0.15), (hi.x - lo.x).max(0.15)),
        );
    }
    // The far end is shut with a mat and the near one is open.
    let mut end: Vec<_> = line.iter().map(|p| at(*p, long)).collect();
    end.push(at(Vec2::new(r, 0.), long));
    for way in [-1., 1.] {
        for w in end.windows(2) {
            face(
                s.m.part(c),
                &[at(Vec2::ZERO, long), w[0], w[1]],
                Vec3::X * way,
            );
        }
    }
    s.m.collide(Vec3::new(long, 0.5 * h, 0.), Vec3::new(0.2, h, 1.6 * r));
    for x in [0.05, 0.5 * long] {
        for w in line.windows(2) {
            s.rod(TIMBER, at(w[0] * 1.02, x), at(w[1] * 1.02, x), 0.05);
        }
    }
}

/// The little museum over the graves, with a balcony toward the sea.
fn museum(s: &mut Site) {
    let (l, w, h) = (33., 10.4, 5.4);
    let door = [2.2, 2.6];
    s.room(
        RENDER,
        [0., 0., l, w],
        0.5,
        [0., h],
        [door, [0.; 2], [0.; 2], [0.; 2]],
    );
    s.block(SAND, [0., 0., l - 1., w - 1.], 0., 0.62);
    s.block(TIMBER, [0., 0., l + 0.8, w + 0.8], h, h + 0.35);
    // Panes over the graves in the floor.
    if s.near() {
        for i in 0..4 {
            s.block(GLASS, [-9. + 6. * i as f32, 0., 4.4, 5.4], 0.62, 0.8);
        }
        for (out, z) in [(Vec2::Y, 0.5 * w), (Vec2::NEG_Y, -0.5 * w)] {
            for i in 0..6 {
                let at = Vec3::new(-13.5 + 5.4 * i as f32, 2.2, z * 1.004);
                s.patch(GLASS, at, out, [-1.5, 1.5], [0., 1.7]);
            }
        }
    }
}

const BLADE: Colour = [116, 136, 92];
const DRY: Colour = [128, 112, 84];
const SPIKE: Colour = [150, 160, 108];
const BLOOM: Colour = [222, 226, 190];
const SPENT: Colour = [86, 72, 58];

/// Puyas of every age on a stony slope: balls of spiked leaves on short trunks, a few of them
/// sending up the one flower spike of a long life.
pub(super) fn puyas(s: &mut Site) {
    let mut taken: Vec<Vec2> = Vec::new();
    for i in 0..60 {
        let p = Vec2::new(
            76. * (spread(i * 13 + 1) - 0.5),
            60. * (spread(i * 29 + 4) - 0.5),
        );
        if taken.iter().any(|q| q.distance(p) < 4.2) {
            continue;
        }
        let k = taken.len();
        taken.push(p);
        puya(s, p, k);
    }
    for i in 0..s.steps(110, 40, 8) {
        let p = Vec2::new(
            80. * (spread(i * 3 + 8) - 0.5),
            64. * (spread(i * 7 + 6) - 0.5),
        );
        let h = 0.62 + 0.3 * spread(i);
        s.taper(BRUSH, [p.x, p.y, 1., 0.9], 0., h, [0.3, 0.3]);
    }
    s.strewn(
        [148, 142, 134],
        [0., 0., 78., 62.],
        0.,
        s.steps(24, 10, 4),
        1.1,
    );
}

fn puya(s: &mut Site, p: Vec2, k: usize) {
    let age = [1., 0.45, 0.8, 0.3, 0.9, 0.6][k % 6] * (0.9 + 0.2 * spread(k));
    let trunk = 2.6 * age;
    let r = 0.5 + 0.9 * age;
    // Old leaves hang down round the trunk.
    let n = s.steps(8, 6, 4);
    s.post(
        DRY,
        p,
        &[(0.16 + 0.12 * age, 0.), (0.22 + 0.18 * age, trunk)],
        n,
    );
    let mid = trunk + 0.3 * r;
    s.post(
        BLADE,
        p,
        &[
            (0.4 * r, trunk - 0.1),
            (0.56 * r, mid),
            (0.3 * r, trunk + 0.8 * r),
        ],
        n,
    );
    let blades = s.steps(64, 26, 8);
    for i in 0..blades {
        // Evenly spread directions over the ball, by the golden angle.
        let y = 1. - 1.45 * (i as f32 + 0.5) / blades as f32;
        let flat = (1. - y * y).sqrt();
        let way = point(Vec2::from_angle(2.399_963 * i as f32) * flat, y);
        let from = point(p, mid) + way * 0.4 * r;
        let side = way.cross(Vec3::Y).normalize_or(Vec3::X) * 0.09 * (0.6 + r);
        let tip = from + way * r - Vec3::Y * 0.12 * r;
        let up = side.cross(way);
        for sign in [-1., 1.] {
            face(s.m.part(BLADE), &[from - side, from + side, tip], up * sign);
        }
    }
    if !k.is_multiple_of(6) {
        return;
    }
    // The spike, in bud, in flower or dead by turns.
    let base = trunk + 0.5 * r;
    let h = 5.6 + 1.6 * spread(k + 2);
    let spent = k % 18 == 6;
    let c = if spent { SPENT } else { SPIKE };
    let line = [
        (0.3, base),
        (0.52, base + 0.2 * h),
        (0.44, base + 0.7 * h),
        (0., base + h),
    ];
    s.post(c, p, &line, s.steps(10, 7, 5));
    if !spent && s.near() {
        let m = s.steps(150, 60, 0);
        for i in 0..m {
            let t = (i as f32 + 0.5) / m as f32;
            let r = 0.36 + 0.26 * (PI * (0.15 + 0.8 * t)).sin();
            let q = p + Vec2::from_angle(2.399_963 * i as f32) * r * (1. - 0.5 * t * t);
            let y = base + 0.1 * h + 0.82 * h * t;
            s.block(BLOOM, [q.x, q.y, 0.17, 0.17], y, y + 0.2);
        }
    }
}
