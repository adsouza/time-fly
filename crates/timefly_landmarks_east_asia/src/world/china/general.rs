//! The Tomb of the General at Ji'an, Koguryo's pyramid: seven steps of cut granite, and twelve
//! rocks that lean on it to keep it from spreading. `+z` is the way in, south-west.
use super::*;

const CUT_STONE: Colour = [186, 180, 162];
const SHADED: Colour = [160, 154, 138];
const PEBBLES: Colour = [150, 146, 134];
const LAWN: Colour = [98, 116, 62];
const BASE: f32 = 31.58;
const STEP: f32 = 1.75;

pub(super) fn tomb(s: &mut Site) {
    let new = s.phase == Some("new");
    s.block(LAWN, [0., 0., 124., 124.], 0., LOW);
    s.block(PEBBLES, [0., 0., 44., 44.], 0., LOW + 0.1);
    for i in 0..7 {
        let w = BASE - 2.62 * i as f32;
        let lo = LOW + STEP * i as f32;
        // Each step is three courses, each a hand's breadth in from the one under it.
        for k in 0..3 {
            let y = lo + STEP * k as f32 / 3.;
            let w = w - 0.34 * k as f32;
            let c = if (i + k) % 2 == 0 { CUT_STONE } else { SHADED };
            s.block(
                c,
                [0., 0., w, w],
                if k == 0 { lo - 0.3 } else { y - 0.02 },
                y + STEP / 3.,
            );
            if s.full() {
                joints(s, w, y);
            }
        }
    }
    let top = LOW + 7. * STEP;
    let w = BASE - 2.62 * 6. - 1.2;
    s.taper(
        PEBBLES,
        [0., 0., w - 1., w - 1.],
        top - 0.1,
        top + 0.85,
        [w - 5., w - 5.],
    );
    door(s);
    // Three great rocks lean on each side; one of the twelve has gone.
    for side in 0..4 {
        let way = radial(side, 4);
        for k in 0..3 {
            if side == 3 && k == 1 {
                continue;
            }
            let along = way.perp() * (9.6 * (k as f32 - 1.) + spread(side * 3 + k));
            let foot = way * (0.5 * BASE + 2.2) + along;
            let head = way * (0.5 * BASE - 0.1) + along;
            let h = LOW + 3.7 + 1.3 * spread(side * 5 + k);
            s.loose_slab(foot, head, h);
        }
    }
    if new {
        // Post holes and roof tiles were found on top: something stood there.
        s.block(LIME, [0., 0., 8.4, 8.4], top + 0.6, top + 4.2);
        for i in 0..4 {
            for v in [-1., 1.] {
                let p = Vec2::new(3.2 * i as f32 - 4.8, 4.8 * v);
                s.post(
                    RED,
                    p,
                    &[(0.22, top + 0.6), (0.2, top + 4.2)],
                    s.steps(8, 6, 4),
                );
            }
        }
        s.swept_roof(
            [112, 72, 58],
            Vec2::ZERO,
            Vec2::splat(6.6),
            2.,
            [top + 4.2, 3.4],
        );
    }
    companion(s, Vec2::new(53., -53.));
    for i in 0..s.steps(30, 20, 10) {
        let p = Vec2::new(
            116. * (spread(i * 7) - 0.5),
            116. * (spread(i * 11 + 3) - 0.5),
        );
        if p.abs().max_element() > 27. && p.distance(Vec2::new(53., -53.)) > 11. {
            s.tree(p, LOW - 0.1, 7. + 5. * spread(i));
        }
    }
}

/// Dark lines between the blocks of a course.
fn joints(s: &mut Site, w: f32, y: f32) {
    let n = 8;
    for side in 0..4 {
        let way = radial(side, 4);
        for i in 1..n {
            let u = w * ((i as f32 + 0.4 * spread(i * 3 + side)) / n as f32 - 0.5);
            let p = way * (0.5 * w) + way.perp() * u;
            let line = [
                Vec2::new(-0.04, 0.04),
                Vec2::new(0.04, 0.04),
                Vec2::new(0.04, STEP / 3. - 0.04),
                Vec2::new(-0.04, STEP / 3. - 0.04),
            ];
            let a = point(p, y);
            let across = point(way.perp(), 0.);
            let quad = line.map(|q| a + across * q.x + Vec3::Y * q.y + point(way, 0.) * 0.015);
            face(s.m.part(SHADE), &quad, point(way, 0.));
        }
    }
}

/// The way into the burial room, on the fifth step.
fn door(s: &mut Site) {
    let y = LOW + 4. * STEP;
    let z = 0.5 * (BASE - 2.62 * 4.);
    s.block(SHADE, [0., z, 1.7, 0.1], y + 0.05, y + 1.6);
    s.block(CUT_STONE, [0., z + 0.05, 3., 0.4], y + 1.6, y + 2.);
    let steps = (
        Vec3::new(0., LOW, 0.5 * BASE + 6.),
        Vec3::new(0., y, z + 0.9),
    );
    if s.phase == Some("now") {
        s.climb(TIMBER, steps.0, steps.1, 1.5, LOW);
    }
}

impl Site<'_> {
    /// A rough slab from its foot on the ground to its head against a wall, `h` high.
    fn loose_slab(&mut self, foot: Vec2, head: Vec2, h: f32) {
        let way = (foot - head).normalize();
        let across = point(way.perp(), 0.) * 1.4;
        let out = (point(way, 0.) * h + Vec3::Y * 2.3).normalize() * 0.42;
        let (a, b) = (point(foot, 0.), point(head, h));
        let ends = [a, b].map(|p| {
            [
                p - across - out,
                p + across - out,
                p + across * 0.86 + out,
                p - across * 0.9 + out,
            ]
        });
        let mid = 0.5 * (a + b);
        let part = self.m.part(CUT_STONE);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let quad = [ends[0][i], ends[0][j], ends[1][j], ends[1][i]];
            let c = 0.25 * (quad[0] + quad[1] + quad[2] + quad[3]);
            face(part, &quad, c - mid);
        }
        face(part, &ends[1], Vec3::Y);
        let wide = way.perp().abs() * 2.8 + way.abs() * 1.6;
        self.m.collide(
            point(foot.lerp(head, 0.4), 0.45 * h),
            Vec3::new(wide.x, 0.9 * h, wide.y),
        );
    }
}

/// A small tomb for somebody close to the king: a stone table on a low step, open at the front.
fn companion(s: &mut Site, p: Vec2) {
    s.block(PEBBLES, [p.x, p.y, 11., 11.], 0., LOW + 0.9);
    let y = LOW + 0.9;
    s.block(SHADED, [p.x, p.y - 1.7, 4., 0.7], y, y + 2.2);
    for side in [-1., 1.] {
        s.block(SHADED, [p.x + side * 1.7, p.y, 0.7, 4.], y, y + 2.2);
    }
    s.block(CUT_STONE, [p.x, p.y, 5.4, 5.2], y + 2.2, y + 3.);
}
