//! The mapped outlines of the Strip's hotels (`data/landmarks/sites/las-vegas.json`,
//! OpenStreetMap by way of Overture Maps), in metres east (`x`) and south (`z`) of each one's
//! anchor, and the towers that stand on them.
use super::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use timefly_landmarks_kit::parts::outline_colliders;

#[derive(Deserialize)]
struct Survey {
    sites: BTreeMap<String, Plan>,
}

/// A hotel's outlines by name. An outline with a court is split round it.
#[derive(Deserialize)]
#[serde(transparent)]
pub(super) struct Plan(BTreeMap<String, Vec<Vec<[f32; 2]>>>);

impl Plan {
    pub(super) fn of(site: &str) -> &'static Plan {
        static SURVEY: OnceLock<Survey> = OnceLock::new();
        let survey = SURVEY.get_or_init(|| {
            serde_json::from_str(include_str!(
                "../../../../../../data/landmarks/sites/las-vegas.json"
            ))
            .expect("the Strip's outlines")
        });
        &survey.sites[site]
    }

    pub(super) fn rings(&self, name: &str) -> impl Iterator<Item = Vec<Vec2>> {
        self.0[name]
            .iter()
            .map(|ring| ring.iter().map(|&p| p.into()).collect())
    }

    /// The outline of a part that is one ring.
    pub(super) fn ring(&self, name: &str) -> Vec<Vec2> {
        self.rings(name).next().expect("an outline")
    }
}

/// How a hotel's windows sit in its walls.
#[derive(Clone, Copy)]
pub(super) struct Windows {
    pub(super) pane: Colour,
    /// From floor to floor and from window to window (m).
    pub(super) storey: f32,
    pub(super) bay: f32,
    /// A window's share of its bay's width and of its floor's height.
    pub(super) share: [f32; 2],
}

/// The colour of a wall of `c` from too far off to tell its windows.
fn blend(c: Colour, w: Windows) -> Colour {
    let glazed = w.share[0] * w.share[1];
    std::array::from_fn(|i| {
        (f32::from(c[i]) * (1. - glazed) + f32::from(w.pane[i]) * glazed).round() as u8
    })
}

/// Each wall of `ring`: its left end seen from outside, the way along it and its length.
pub(super) fn walls(ring: &[Vec2]) -> impl Iterator<Item = (Vec2, Vec2, f32)> + '_ {
    let turn: f32 = (0..ring.len())
        .map(|i| ring[i].perp_dot(ring[(i + 1) % ring.len()]))
        .sum();
    (0..ring.len()).map(move |i| {
        let (mut a, mut b) = (ring[i], ring[(i + 1) % ring.len()]);
        if turn > 0. {
            std::mem::swap(&mut a, &mut b);
        }
        (a, (b - a).normalize_or_zero(), a.distance(b))
    })
}

/// Whether `p` lies in `ring`.
fn within(ring: &[Vec2], p: Vec2) -> bool {
    (0..ring.len()).fold(false, |inside, i| {
        let [a, b] = [ring[i], ring[(i + 1) % ring.len()]];
        let crosses =
            (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y);
        inside != crosses
    })
}

impl Site<'_> {
    /// A solid on a mapped outline, under a gravel roof.
    pub(super) fn raised(&mut self, c: Colour, ring: &[Vec2], [lo, hi]: [f32; 2]) {
        prism(self.m.part(c), ring, lo, hi, false);
        outline_colliders(&mut self.m, ring, lo, hi);
        if self.near() {
            self.with_finish(Finish::Matte, |s| {
                prism(s.m.part(ROOFING), ring, hi, hi + 0.12, false);
            });
        }
    }

    /// A hotel tower on a mapped outline: walls with their windows.
    pub(super) fn tower_on(
        &mut self,
        c: Colour,
        ring: &[Vec2],
        [lo, hi]: [f32; 2],
        windows: Windows,
    ) {
        if !self.near() {
            self.raised(blend(c, windows), ring, [lo, hi]);
            return;
        }
        self.raised(c, ring, [lo, hi]);
        self.windows_on(ring, [lo, hi], windows);
    }

    /// Rows of windows on every wall of `ring`. From afar two floors and two bays make one.
    pub(super) fn windows_on(&mut self, ring: &[Vec2], [lo, hi]: [f32; 2], w: Windows) {
        let coarse = self.steps(1, 2, 4) as f32;
        let floors = ((hi - lo) / (w.storey * coarse)).round().max(1.) as usize;
        let storey = (hi - lo) / floors as f32;
        let proud = self.steps(8, 25, 25) as f32 * 0.01;
        for (a, along, long) in walls(ring) {
            if long < 0.6 * w.bay {
                continue;
            }
            // Outward is to the right of someone who walks along with the wall on the left.
            let out = Vec2::new(-along.y, along.x);
            let bays = (long / (w.bay * coarse)).round().max(1.) as usize;
            let bay = long / bays as f32;
            let half = along * 0.5 * bay * w.share[0];
            self.skin(w.pane, |s, c| {
                let part = s.m.part(c);
                for i in 0..bays {
                    let mid = a + along * bay * (i as f32 + 0.5) + out * proud;
                    for k in 0..floors {
                        let y = lo + storey * (k as f32 + 0.5 * (1. - w.share[1]));
                        let top = y + storey * w.share[1];
                        let [p, q] = [mid - half, mid + half];
                        let pane = [point(p, y), point(q, y), point(q, top), point(p, top)];
                        face(part, &pane, point(out, 0.));
                    }
                }
            });
        }
    }

    /// A band round a mapped outline, `proud` of its walls: a cornice, a string course.
    pub(super) fn band_on(&mut self, c: Colour, ring: &[Vec2], [lo, hi]: [f32; 2], proud: f32) {
        for wall in walls(ring).filter(|&(_, _, long)| long >= 0.5) {
            self.wall_band(c, wall, [lo, hi], proud);
        }
    }

    /// [`Self::band_on`] round a podium that is mapped in pieces: none where two pieces meet.
    pub(super) fn cornice_on(
        &mut self,
        c: Colour,
        rings: &[Vec<Vec2>],
        [lo, hi]: [f32; 2],
        proud: f32,
    ) {
        for (i, ring) in rings.iter().enumerate() {
            for (a, along, long) in walls(ring) {
                let past = a + along * (0.5 * long) + Vec2::new(-along.y, along.x) * 0.4;
                let met = rings
                    .iter()
                    .enumerate()
                    .any(|(k, other)| k != i && within(other, past));
                if long >= 0.5 && !met {
                    self.wall_band(c, (a, along, long), [lo, hi], proud);
                }
            }
        }
    }

    fn wall_band(
        &mut self,
        c: Colour,
        (a, along, long): (Vec2, Vec2, f32),
        [lo, hi]: [f32; 2],
        proud: f32,
    ) {
        let out = Vec2::new(-along.y, along.x);
        let [p, q] = [a - along * proud, a + along * (long + proud)];
        let quad = [p, q, q + out * proud, p + out * proud];
        prism(self.m.part(c), &quad, lo, hi, true);
    }

    /// Still water on a mapped outline, with its stone kerb.
    pub(super) fn lake_on(&mut self, c: Colour, ring: &[Vec2], y: f32) {
        self.with_finish(Finish::Pond, |s| prism(s.m.part(c), ring, 0., y, false));
        outline_colliders(&mut self.m, ring, 0., y);
        if self.near() {
            self.band_on(PALE, ring, [0., y + 0.45], 0.5);
        }
    }
}
