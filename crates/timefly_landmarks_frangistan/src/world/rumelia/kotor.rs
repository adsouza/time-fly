//! The cathedral of Saint Tryphon in Kotor: a church of 1166 of stripes and small round apses, whose
//! front fell in the earthquake of 1667 and came back with two towers and a wide arch between them.
//!
//! `+x` is the altar's end, away from the front.
use super::*;

const WHITE_STONE: Colour = [222, 212, 190];
const ROSY: Colour = [204, 170, 146];
const L: f32 = 35.;
const W: f32 = 17.4;

pub(super) fn cathedral(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    s.block(FLAGS, [0., 0., 46., 32.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        body(s);
        match stage {
            "romanesque" => old_front(s),
            "quake" => stumps(s),
            _ => front(s),
        }
    });
    let near = Vec2::new(4., 0.);
    if stage == "romanesque" {
        lantern(s, WHITE_STONE, CLAY, near, [3., 14.4, 18.2, 21.]);
    }
}

fn body(s: &mut Site) {
    let x = 2.4;
    let l = L - 5.;
    s.block(WHITE_STONE, [x, 0., l, W], 0., 8.4);
    s.block(WHITE_STONE, [x, 0., l, 8.], 8.4, 14.);
    for z in [-1., 1.] {
        s.taper(CLAY, [x, z * 6.4, l + 0.4, 5.4], 8.4, 10.4, [l + 0.4, 2.]);
    }
    saddle(s, CLAY, [x, 0., l, 8.], 14., 2.4);
    let end = x + 0.5 * l;
    apse(s, WHITE_STONE, CLAY, Vec2::new(end - 0.4, 0.), [3.4, 11.]);
    for z in [-6., 6.] {
        apse(s, WHITE_STONE, CLAY, Vec2::new(end - 0.4, z), [2.1, 6.8]);
    }
    if !s.near() {
        return;
    }
    for y in [2.2, 4.4, 6.6] {
        s.block(ROSY, [x, 0., l + 0.08, W + 0.08], y, y + 0.4);
    }
    for z in [-1., 1.] {
        for i in 0..7 {
            let u = x + l * ((i as f32 + 0.5) / 7. - 0.5);
            pane(
                s,
                NIGHT,
                Vec3::new(u, 5., z * (0.5 * W + 0.06)),
                Vec2::Y * z,
                [0.8, 1.9],
            );
            pane(s, NIGHT, Vec3::new(u, 11., z * 4.), Vec2::Y * z, [0.9, 1.7]);
        }
        // Small arches hang under the eaves.
        let ends = [
            Vec2::new(x - 0.5 * l, z * 0.5 * W),
            Vec2::new(x + 0.5 * l, z * 0.5 * W),
        ];
        s.blind(ROSY, ends, Vec2::Y * z, 26, [7.6, 0.7, 0.7]);
    }
}

/// The front as people saw it before 1667, a guess.
fn old_front(s: &mut Site) {
    let x = -0.5 * L + 2.4;
    s.block(WHITE_STONE, [x, 0., 5., W], 0., 14.);
    saddle(s, CLAY, [x, 0., 5., W], 14., 3.6);
    for z in [-6.2, 6.2] {
        s.block(WHITE_STONE, [x, z, 4.8, 4.8], 0., 22.);
        s.taper(CLAY, [x, z, 5.4, 5.4], 22., 27., [0.1, 0.1]);
        openings(s, Vec2::new(x, z), 2.4, 17.6);
    }
    s.panel(BEAM, Vec2::new(x - 2.5, 0.), Vec2::NEG_X, [2.4, 4.4], LOW);
    s.rose(Vec2::new(x - 2.5, 0.), 9.6, 1.9);
}

fn stumps(s: &mut Site) {
    let x = -0.5 * L + 2.4;
    for i in 0..7 {
        let z = 2.4 * (i as f32 - 3.);
        s.block(
            WHITE_STONE,
            [x + 1.4, z, 2., 2.5],
            0.,
            2. + 5. * spread(i * 3),
        );
        s.block(
            ROSY,
            [x - 1.6 + spread(i), z, 1.8, 1.5],
            0.,
            LOW + 0.3 + spread(i * 5),
        );
    }
}

/// Two towers, a terrace on an arch between them, and the great rose window behind it.
fn front(s: &mut Site) {
    let x = -0.5 * L + 2.9;
    s.block(WHITE_STONE, [x + 1.4, 0., 3., 9.], 0., 15.6);
    s.rose(Vec2::new(x - 0.1, 0.), 10.4, 2.4);
    s.panel(BEAM, Vec2::new(x - 0.1, 0.), Vec2::NEG_X, [2.4, 4.4], LOW);
    s.placed(Vec2::new(x - 1.6, 0.), 0.5 * PI, |s| {
        s.bay(
            WHITE_STONE,
            Vec2::ZERO,
            0.,
            [5.8, 6.6, 7.8],
            [1.6, 2.4],
            false,
        );
        s.block(ROSY, [0., -0.3, 7.6, 2.9], 7.8, 8.1);
        for i in 0..s.steps(9, 6, 0) {
            let u = 7. * ((i as f32 + 0.5) / s.steps(9, 6, 1) as f32 - 0.5);
            s.block(WHITE_STONE, [u, 1., 0.24, 0.24], 8.1, 9.);
        }
        s.block(WHITE_STONE, [0., 1., 7.4, 0.34], 9., 9.2);
    });
    for (z, h) in [(-1., 25.6), (1., 27.2)] {
        let p = Vec2::new(x, z * 6.5);
        s.block(WHITE_STONE, [p.x, p.y, 5.4, 5.4], 0., h);
        for y in [9., 15.6, 21., h - 0.5] {
            s.block(ROSY, [p.x, p.y, 5.8, 5.8], y, y + 0.5);
        }
        openings(s, p, 2.7, 16.6);
        openings(s, p, 2.7, 21.8);
        // A balustrade, eight sides, and a small dome with a cap.
        s.post(WHITE_STONE, p, &[(2.1, h), (2.1, h + 2.6)], 8);
        let cap = [
            (2.4, h + 2.6),
            (2., h + 4.2),
            (0.8, h + 5.6),
            (0.5, h + 6.4),
            (0., h + 7.4),
        ];
        s.post(CLAY, p, &cap, 8);
        cross(s, p, h + 7.2, 1.);
    }
}

/// Two round-headed openings on each side of a tower.
fn openings(s: &mut Site, p: Vec2, half: f32, y: f32) {
    if !s.near() {
        return;
    }
    for out in WAYS {
        for u in [-0.36, 0.36] {
            s.panel(
                NIGHT,
                p + out * half + out.perp() * u * half,
                out,
                [1., 2.8],
                y,
            );
        }
    }
}

impl Site<'_> {
    /// A round window with a wheel of stone in it, on the wall that looks along `-x`.
    fn rose(&mut self, p: Vec2, y: f32, r: f32) {
        let n = self.steps(20, 12, 8);
        let round = |r: f32| -> Vec<_> { (0..n).map(|i| r * radial(i, n)).collect() };
        self.relief(ROSY, point(p, y), Vec2::NEG_X, &round(1.16 * r), 0.1);
        let at = p + Vec2::NEG_X * 0.1;
        self.relief(NIGHT, point(at, y), Vec2::NEG_X, &round(r), 0.06);
        if !self.near() {
            return;
        }
        for i in 0..12 {
            let q = radial(i, 12) * r;
            let end = Vec3::new(at.x - 0.1, y + q.y, at.y + q.x);
            self.rod(WHITE_STONE, Vec3::new(at.x - 0.1, y, at.y), end, 0.07);
        }
    }
}
