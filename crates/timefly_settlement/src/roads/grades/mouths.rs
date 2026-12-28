//! Where a street's sidewalks give way to another street's carriageway: across a side street's
//! mouth, and at the side street's own end. Streets that share a node are cut back there by
//! their arms ([`street_detail::trim_m`]). The maps leave many a side street ending partway
//! along the main street with no node on it, and split others a few metres short of the
//! junction, so this goes by where the carriageways lie.
use super::*;
use bevy_math::IVec2;

/// The side (m) of the squares the streets are filed under.
const CELL_M: f64 = 32.;
/// A sidewalk may overlap the carriageway beside it this much (m) before it is cut.
const LAP_M: f64 = 0.05;
/// A piece of sidewalk shorter than this (m) isn't laid.
const STUB_M: f64 = 0.5;
/// Streets within this sine (15°) of each other run side by side: neither cuts the other.
const ALONGSIDE: f64 = 0.26;

/// A street's carriageway on the ground.
#[derive(Clone, Copy)]
struct Band {
    a: DVec2,
    b: DVec2,
    axis: DVec2,
    length: f64,
    half: f64,
}

/// The kerbed streets of a tile that lie on the ground, filed by square.
#[derive(Clone, Default)]
pub(super) struct Mouths {
    filed: CellMap<IVec2, Vec<Band>>,
}

/// The squares the line `a`–`b` runs through, by points no more than half a square apart.
fn cells(a: DVec2, b: DVec2) -> Vec<IVec2> {
    let steps = (a.distance(b) / (CELL_M * 0.5)).ceil().max(1.) as usize;
    let mut out: Vec<IVec2> = (0..=steps)
        .map(|i| {
            (a.lerp(b, i as f64 / steps as f64) / CELL_M)
                .floor()
                .as_ivec2()
        })
        .collect();
    out.dedup();
    out
}

impl Mouths {
    pub fn add(&mut self, a: DVec2, b: DVec2, half: f64) {
        let length = a.distance(b);
        let Some(axis) = (b - a).try_normalize() else {
            return;
        };
        let band = Band {
            a,
            b,
            axis,
            length,
            half,
        };
        for cell in cells(a, b) {
            self.filed.entry(cell).or_default().push(band);
        }
    }

    /// The stretches of `from`–`to` (m along the street `a`–`b`) where a sidewalk may lie between
    /// `inner` and `outer` m to the street's right (left: negative). `bends` says at which ends
    /// the street only bends into the next, which its sidewalks follow.
    pub fn kept(
        &self,
        [a, b]: [DVec2; 2],
        bends: [bool; 2],
        [inner, outer]: [f64; 2],
        (from, to): (f64, f64),
    ) -> Vec<(f64, f64)> {
        let Some(axis) = (b - a).try_normalize() else {
            return Vec::new();
        };
        let mut near: Vec<IVec2> = cells(a + axis * from, a + axis * to)
            .into_iter()
            .flat_map(|c| (-1..=1).flat_map(move |x| (-1..=1).map(move |y| c + IVec2::new(x, y))))
            .collect();
        near.sort_unstable_by_key(|c| (c.x, c.y));
        near.dedup();
        let bent = [(a, bends[0]), (b, bends[1])].map(|(p, bend)| bend.then(|| node(p)));
        let mut cuts: Vec<(f64, f64)> = near
            .iter()
            .filter_map(|c| self.filed.get(c))
            .flatten()
            .filter(|s| axis.perp_dot(s.axis).abs() >= ALONGSIDE)
            .filter(|s| {
                !bent
                    .iter()
                    .flatten()
                    .any(|&n| n == node(s.a) || n == node(s.b))
            })
            .filter_map(|s| {
                [inner, outer]
                    .iter()
                    .filter_map(|&out| s.crossed(a + axis.perp() * out, axis))
                    .reduce(|p, q| (p.0.min(q.0), p.1.max(q.1)))
            })
            .collect();
        cuts.sort_unstable_by(|p, q| p.0.total_cmp(&q.0));
        let mut kept = Vec::new();
        let mut at = from;
        for (start, end) in cuts {
            if start.min(to) - at >= STUB_M {
                kept.push((at, start.min(to)));
            }
            at = at.max(end);
        }
        if to - at >= STUB_M {
            kept.push((at, to));
        }
        kept
    }
}

impl Band {
    /// The stretch (m from `p`) of the line from `p` along `axis` that lies on this carriageway.
    fn crossed(&self, p: DVec2, axis: DVec2) -> Option<(f64, f64)> {
        let within = |at: f64, speed: f64, lo: f64, hi: f64| {
            if speed.abs() < 1e-9 {
                return (lo..=hi)
                    .contains(&at)
                    .then_some((f64::NEG_INFINITY, f64::INFINITY));
            }
            let (s, t) = ((lo - at) / speed, (hi - at) / speed);
            Some((s.min(t), s.max(t)))
        };
        let from = p - self.a;
        let half = self.half - LAP_M;
        let across = within(
            self.axis.perp_dot(from),
            self.axis.perp_dot(axis),
            -half,
            half,
        )?;
        let along = within(self.axis.dot(from), self.axis.dot(axis), 0., self.length)?;
        let (start, end) = (across.0.max(along.0), across.1.min(along.1));
        (end > start).then_some((start, end))
    }
}

/// A side street that ends on the main street's middle, with no node there, stops at its kerb;
/// the main street's sidewalk opens for it on that side alone.
#[test]
fn a_side_street_opens_the_near_sidewalk_and_stops_at_the_kerb() {
    let (west, east) = (DVec2::new(-50., 0.), DVec2::new(50., 0.));
    let (mid, south) = (DVec2::ZERO, DVec2::new(0., 40.));
    let mut mouths = Mouths::default();
    mouths.add(west, east, 4.);
    mouths.add(south, mid, 3.);
    let near = |kept: &[(f64, f64)], want: &[(f64, f64)]| {
        assert_eq!(kept.len(), want.len(), "{kept:?}");
        for (k, w) in kept.iter().zip(want) {
            assert!(
                (k.0 - w.0).abs() < 0.1 && (k.1 - w.1).abs() < 0.1,
                "{kept:?}"
            );
        }
    };
    let main = |sides| mouths.kept([west, east], [false; 2], sides, (0., 100.));
    near(&main([4., 6.]), &[(0., 47.), (53., 100.)]);
    near(&main([-4., -6.]), &[(0., 100.)]);
    // A mouth outside the stretch asked for takes nothing from it.
    for (stretch, want) in [((0., 30.), (0., 30.)), ((70., 100.), (70., 100.))] {
        let kept = mouths.kept([west, east], [false; 2], [4., 6.], stretch);
        near(&kept, &[want]);
    }
    for sides in [[3., 5.], [-3., -5.]] {
        let side = mouths.kept([south, mid], [false; 2], sides, (0., 40.));
        near(&side, &[(0., 36.)]);
    }
}

/// A side street split 2 m short of the junction is cut back past the split; two streets that
/// only bend into each other, and two side by side, keep their sidewalks.
#[test]
fn a_split_street_is_cut_back_and_a_bend_is_not() {
    let mut mouths = Mouths::default();
    let (mid, split, south) = (DVec2::ZERO, DVec2::new(0., 2.), DVec2::new(0., 40.));
    mouths.add(DVec2::new(-50., 0.), mid, 4.);
    mouths.add(mid, DVec2::new(50., 0.), 4.);
    mouths.add(split, mid, 3.);
    mouths.add(south, split, 3.);
    let long = mouths.kept([south, split], [false, true], [3., 5.], (0., 38.));
    assert_eq!(long.len(), 1);
    assert!((long[0].1 - 36.).abs() < 0.1, "{long:?}");
    assert!(
        mouths
            .kept([split, mid], [true, false], [3., 5.], (0., 2.))
            .is_empty()
    );

    let mut bend = Mouths::default();
    let (corner, on) = (DVec2::new(30., 0.), DVec2::new(30., 30.));
    bend.add(mid, corner, 3.);
    bend.add(corner, on, 3.);
    bend.add(DVec2::new(0., 5.), DVec2::new(30., 6.), 3.);
    let kept = bend.kept([mid, corner], [false, true], [3., 5.], (0., 30.));
    assert_eq!(kept, [(0., 30.)]);
}
