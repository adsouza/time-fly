//! Vista Rock as the lasers measured it, and the tunnel of the 79th Street road.
use super::*;
use timefly_core::landmarks::vista_rock::{GROUND, ROAD_X_M, TUNNEL_Z_M, cell};
use timefly_landmarks_kit::crag::{SCHIST as SCHIST_ROCK, crag, rough};

const LEAF_LITTER: Colour = [102, 108, 60];
/// How much higher than the ground it is drawn: what the whole landmark sinks by.
const LIFT: f32 = timefly_landmarks_kit::EMBED_M as f32;
/// The tunnel's half width, where its arch springs, and its crown.
const HALF: f32 = 5.8;
const SPRING: f32 = 1.;
const CROWN: f32 = SPRING + HALF;
/// The walls at its mouths.
const PORTAL: f32 = 1.2;

fn middle() -> f32 {
    0.5 * (ROAD_X_M[0] + ROAD_X_M[1])
}

pub(super) fn ground(s: &mut Site) {
    let g = &*GROUND;
    let stride = s.steps(1, 1, 4);
    let mut soil = Vec::new();
    for j in (0..g.rows - 1).step_by(stride) {
        for i in (0..g.cols - 1).step_by(stride) {
            let quad = if stride == 1 {
                corners(i, j)
            } else {
                let [i1, j1] = [(i + stride).min(g.cols - 1), (j + stride).min(g.rows - 1)];
                let high = [g.at(i, j), g.at(i1, j), g.at(i1, j1), g.at(i, j1)];
                lifted([g.point(i, j), g.point(i1, j1)], high)
            };
            let Some(quad) = quad else { continue };
            let c = tone_of(&quad);
            if c == LEAF_LITTER {
                soil.push(quad);
            } else if s.full() {
                let free = [
                    free(i, j),
                    free(i + 1, j),
                    free(i + 1, j + 1),
                    free(i, j + 1),
                ];
                crag(&mut s.m, &quad, free);
            } else {
                face(s.m.part(c), &quad, Vec3::Y);
            }
        }
    }
    // One part, so that it is shaded as one smooth slope.
    let part = s.m.round_part(LEAF_LITTER);
    for quad in soil {
        face(part, &quad, Vec3::Y);
    }
    solid(s);
}

/// Bare rock where it is steep and over the pond; leaves and grass where the trees are.
fn tone_of(quad: &[Vec3; 4]) -> Colour {
    let p = 0.5 * (quad[0] + quad[2]);
    let fall = (quad[0].y - quad[2].y)
        .abs()
        .max((quad[1].y - quad[3].y).abs());
    let steep = fall / (quad[2] - quad[0]).xz().length();
    let wave = rough(p);
    // Between the terrace and the water, and out to the ends of the cliff.
    let over_pond =
        p.x > 1. + 1.2 * wave && p.x + 1.4 * p.z > -10. + 4. * wave && p.z < 24. + 3. * wave;
    if steep > 1. || over_pond {
        SCHIST_ROCK[usize::from(wave > 0.15)]
    } else {
        LEAF_LITTER
    }
}

/// The corners of the grid's cell `i`, `j` as they are drawn, or nothing where the park is level.
fn corners(i: usize, j: usize) -> Option<[Vec3; 4]> {
    let g = &*GROUND;
    let high = cell(i, j);
    let [a, b] = [g.point(i, j), g.point(i + 1, j + 1)];
    lifted([a, b], high)
}

fn lifted([a, b]: [Vec3; 2], high: [f32; 4]) -> Option<[Vec3; 4]> {
    if high.iter().all(|&h| h < 0.05) {
        return None;
    }
    let ring = [[a.x, a.z], [b.x, a.z], [b.x, b.z], [a.x, b.z]];
    Some(std::array::from_fn(|k| {
        let lift = if high[k] < 0.05 { 0. } else { LIFT };
        point(ring[k].into(), high[k] + lift)
    }))
}

/// How free the grid's corner `i`, `j` is to move: only with bare rock all round it.
fn free(i: usize, j: usize) -> f32 {
    let g = &*GROUND;
    let inside = (1..g.cols - 1).contains(&i) && (1..g.rows - 1).contains(&j);
    let bare = |[a, b]: [usize; 2]| {
        corners(i - a, j - b).is_some_and(|quad| tone_of(&quad) != LEAF_LITTER)
    };
    let all = inside && [[0, 0], [1, 0], [0, 1], [1, 1]].into_iter().all(bare);
    f32::from(u8::from(all))
}

/// Boxes under the ground, each as long as the ground stays near one height.
fn solid(s: &mut Site) {
    let g = &*GROUND;
    let step = g.step_m;
    for j in 0..g.rows - 1 {
        let mut run: Option<(usize, f32, f32)> = None;
        for i in 0..g.cols {
            let here = (i + 1 < g.cols)
                .then(|| {
                    let p = g.point(i, j);
                    let over = (ROAD_X_M[0]..ROAD_X_M[1]).contains(&p.x)
                        && (TUNNEL_Z_M[0]..TUNNEL_Z_M[1]).contains(&p.z);
                    let foot = if over { CROWN } else { 0. };
                    (0.25 * cell(i, j).iter().sum::<f32>() + LIFT, foot)
                })
                .filter(|&(high, _)| high > LIFT + 0.3);
            if let Some((from, high, foot)) = run
                && here.is_none_or(|(h, f)| (h - high).abs() > 0.5 || f != foot)
            {
                let [a, b] = [g.point(from, j), g.point(i, j)];
                let mid = Vec3::new(0.5 * (a.x + b.x), 0.5 * (foot + high), a.z + 0.5 * step);
                s.m.collide(mid, Vec3::new(b.x - a.x, high - foot, step));
                run = None;
            }
            if let (None, Some((high, foot))) = (run, here) {
                run = Some((i, high, foot));
            }
        }
    }
}

/// The road under the rock, which joins on to the street outside.
pub(super) fn road(s: &mut Site) {
    const TAR: Colour = [112, 107, 100];
    let [south, north] = TUNNEL_Z_M;
    let long = north - south + 2. * PORTAL;
    let rect = [middle(), 0.5 * (south + north), 2. * HALF, long];
    s.with_finish(Finish::Asphalt, |s| s.block(TAR, rect, 0., 0.6));
}

/// The arch cut through the rock for the sunken road, with a stone wall at each end.
pub(super) fn tunnel(s: &mut Site) {
    if !s.near() {
        return;
    }
    let x = middle();
    let [south, north] = TUNNEL_Z_M;
    // As many sides as the arch of the walls at its mouths.
    let n = s.steps(8, 4, 4);
    let mut arch = vec![Vec2::new(HALF, 0.)];
    arch.extend((0..=n).map(|k| {
        let a = PI * k as f32 / n as f32;
        Vec2::new(HALF * a.cos(), SPRING + HALF * a.sin())
    }));
    arch.push(Vec2::new(-HALF, 0.));
    for w in arch.windows(2) {
        let on = |p: Vec2, z: f32| Vec3::new(x + p.x, p.y, z);
        let quad = [
            on(w[0], south),
            on(w[1], south),
            on(w[1], north),
            on(w[0], north),
        ];
        let mid = 0.5 * (w[0] + w[1]);
        let inward = Vec3::new(-mid.x, 1. - mid.y, 0.);
        face(s.m.part(SOOTY), &quad, inward);
    }
    let long = north - south;
    let reach = 0.5 * (ROAD_X_M[1] - ROAD_X_M[0]);
    for side in [-1., 1.] {
        // The curve of the arch, in two steps.
        for (from, low) in [(4.4, 4.8), (2.6, 6.2)] {
            s.m.collide(
                Vec3::new(
                    x + side * 0.5 * (from + reach),
                    0.5 * (low + 7.6),
                    0.5 * (south + north),
                ),
                Vec3::new(reach - from, 7.6 - low, long),
            );
        }
    }
    for (z, out, top) in [(south, -1., 9.5), (north, 1., 10.3)] {
        portal(s, [x, z], out, top);
    }
}

fn portal(s: &mut Site, [x, z]: [f32; 2], out: f32, top: f32) {
    let front = z + out * PORTAL;
    let wide = 19.;
    let wall = Wall::new([x, front], [0., out], s.lod);
    let o = Opening::new(0., 2. * HALF, 0., CROWN, Head::Round);
    wall.arch(s.m.part(SCHIST), o, [wide, top], [-PORTAL, 0.]);
    for side in [-1., 1.] {
        let [a, b] = [side * HALF, side * 0.5 * wide];
        let part = s.m.part(SCHIST);
        wall.bar(part, [a.min(b), a.max(b)], [0., SPRING], [-PORTAL, 0.]);
        // The wall's own end.
        wall.bar(part, [b - 0.05, b + 0.05], [0., top], [-PORTAL, 0.]);
        let mid = 0.5 * (a + b);
        s.m.collide(
            Vec3::new(x + mid, 0.5 * top, z + 0.5 * out * PORTAL),
            Vec3::new((b - a).abs(), top, PORTAL),
        );
    }
    s.m.collide(
        Vec3::new(x, 0.5 * (CROWN + top), z + 0.5 * out * PORTAL),
        Vec3::new(2. * HALF, top - CROWN, PORTAL),
    );
    let half = 0.5 * wide + 0.2;
    let trim = s.m.part(GRANITE);
    wall.frame(trim, o, 0.7, 0.12);
    wall.bar(trim, [-half, half], [top, top + 0.3], [-PORTAL - 0.2, 0.2]);
}
