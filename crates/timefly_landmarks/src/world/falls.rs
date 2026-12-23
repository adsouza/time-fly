//! Waterfalls: curved sheets of falling water ([`Finish::Falls`]) with white water at their foot.
use super::greek::order::spread;
use super::*;

/// White water, where it is whitest.
pub(super) const WHITE_WATER: Colour = [236, 242, 244];

/// A sheet of water that leaves a lip.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fall {
    /// The middle of the lip.
    pub lip: Vec3,
    /// Which way it falls, in plan (a unit vector).
    pub out: Vec2,
    /// How wide it is at the lip, and how far down it goes.
    pub wide: f32,
    pub drop: f32,
    /// How far out from the lip its foot lands.
    pub throw: f32,
}

impl Site<'_> {
    /// The sheet of `fall`, seen from before and from behind, and the boiling water at its foot.
    /// The fly goes through it.
    pub(super) fn waterfall(&mut self, fall: Fall) {
        let Fall {
            lip,
            out,
            wide,
            drop,
            throw,
        } = fall;
        let (rows, columns) = (self.steps(12, 7, 3), self.steps(8, 4, 2));
        let along = point(out.perp(), 0.);
        let away = point(out, 0.);
        let at = |i: usize, j: usize| {
            let (u, t) = (i as f32 / columns as f32 - 0.5, j as f32 / rows as f32);
            // Strands leave the lip apart from one another, and the sheet spreads as it falls.
            let bulge = 0.05 * wide.min(12.) * (spread(i * 7 + 3) - 0.5) * (0.3 + t);
            lip + along * (u * wide * (1. + 0.22 * t)) + away * (throw * t.sqrt() + bulge)
                - Vec3::Y * (drop * t)
        };
        self.with_finish(Finish::Falls, |s| {
            for j in 0..rows {
                for i in 0..columns {
                    let quad = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                    face(s.m.part(WHITE_WATER), &quad, away + Vec3::Y * 0.3);
                    face(s.m.part(WHITE_WATER), &quad, -away - Vec3::Y * 0.3);
                }
            }
            // The boil: a ring of heaped water, highest under the sheet.
            let foot = lip + away * throw - Vec3::Y * drop;
            let n = s.steps(16, 10, 6);
            let (long, deep) = (0.72 * wide, 0.28 * wide + 0.05 * drop);
            let ring = |k: usize, r: f32, y: f32| {
                let way = radial(k % n, n) * r * (0.86 + 0.28 * spread(k % n + 5));
                foot + along * (way.x * long) + away * (way.y * deep) + Vec3::Y * y
            };
            let crown = foot + Vec3::Y * (0.5 + 0.02 * drop);
            for k in 0..n {
                let (a, b) = (ring(k, 0.5, 0.42), ring(k + 1, 0.5, 0.42));
                let (c, d) = (ring(k, 1., 0.), ring(k + 1, 1., 0.));
                face(s.m.part(WHITE_WATER), &[crown, a, b], Vec3::Y);
                face(s.m.part(WHITE_WATER), &[a, b, d, c], Vec3::Y);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fall_hangs_from_its_lip_and_lands_where_it_is_thrown() {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let mut s = Site {
                m: Model::default(),
                lod,
                phase: None,
                founded: false,
            };
            s.waterfall(Fall {
                lip: Vec3::new(3., 40., -2.),
                out: Vec2::X,
                wide: 10.,
                drop: 38.,
                throw: 6.,
            });
            let m = s.m;
            let (lo, hi) = m
                .triangles()
                .flatten()
                .fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
            assert!((lo.y - 2.).abs() < 0.1 && (hi.y - 40.).abs() < 0.1);
            assert!(lo.x > -3. && hi.x > 8. && hi.x < 16., "{lo} {hi}");
            assert!(m.looks().iter().all(|(l, _)| l.finish == Finish::Falls));
            assert!(m.colliders.is_empty(), "the fly goes through falling water");
        }
    }
}
