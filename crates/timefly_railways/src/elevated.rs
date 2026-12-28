//! New York's elevated lines, drawn from their own table
//! ([`timefly_core::transport::elevated`]) through the same strips, decks and trains' ways as the
//! regional tile's tracks. Where a tile has the same track, the table's stands in for it.
//!
//! A deck of the table lies at a height of its own, so that it runs level past the platforms. All
//! the tracks on it share the bents it stands on.
use std::collections::HashMap;

use timefly_core::region::frame::FrameBasis;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::{LodSettings, blended_water};
use timefly_core::transport::elevated::decks::{Bent, Decks, Piece, Step};
use timefly_core::transport::elevated::{near_by, stairs_near};
use timefly_core::transport::subway::openings;

use super::urban::{Deck, Span, Style, Support, Survey};
use super::{
    Build, BuildConfig, DVec2, RADIUS, RailClearance, Vec3, approaches, curvature_drop_m,
    drawn_ground_m, mouths::Mouth, traffic,
};
use timefly_core::deep_time::CalendarYear;

/// A deck lower than this over the ground (m) is a bank of earth.
const BANK_M: f64 = 3.0;
/// How near (m) one of the tile's tracks runs to one of the table's where that is in its place:
/// beside a deck, beside a track on the ground, and on the way over a landmark bridge, where both
/// are moved onto its deck.
const SAME_DECK_M: f64 = 4.5;
const SAME_GROUND_M: f64 = 1.6;
const SAME_BRIDGE_M: f64 = 12.0;

/// A straight stretch of a table's track, from end to end, and whether it is on a deck.
type Stretch = (DVec2, DVec2, bool);

/// The tracks of the table round the fly, by where they lie.
#[derive(Default)]
pub struct Lines {
    bins: HashMap<(i32, i32), Vec<Stretch>>,
    /// What each piece was laid as: the tops of its rails from end to end, relative to the
    /// build's centre and below it as the Earth curves.
    pub laid: HashMap<u32, Vec<Vec3>>,
    bents: Vec<Bent>,
    /// The ground that the streets' stairs take: no column stands there.
    stairs: Vec<[DVec2; 3]>,
}

impl Lines {
    /// Whether every bent has been stood.
    pub(super) fn is_done(&self) -> bool {
        self.bents.is_empty()
    }

    /// Whether the table's own track runs in place of one of the tile's from `a` to `b`, in
    /// region metres. `bridge`: near a landmark that carries tracks.
    pub(super) fn replaces(&self, a: DVec2, b: DVec2, bridge: bool) -> bool {
        if self.bins.is_empty() {
            return false;
        }
        let (middle, way) = (a.midpoint(b), (b - a).normalize_or_zero());
        let near = RailClearance::bins_for(middle, middle).filter_map(|k| self.bins.get(&k));
        near.flatten().any(|&(from, to, raised)| {
            let d = to - from;
            let t = ((middle - from).dot(d) / d.length_squared()).clamp(0.0, 1.0);
            let limit = match (bridge, raised) {
                (true, _) => SAME_BRIDGE_M,
                (_, true) => SAME_DECK_M,
                _ => SAME_GROUND_M,
            };
            middle.distance(from + d * t) < limit && d.normalize().dot(way).abs() > 0.9
        })
    }
}

/// Which way of the class byte a track is that the table may stand in for: the subway's own, and
/// those no train is sent along.
pub(super) fn may_replace(class: u8) -> bool {
    matches!(class & !traffic::MARKS, 0 | traffic::SUBWAY)
}

/// The lines' decks over the ground and the water drawn in a region; `None` where there are none.
pub fn decks(grid: &RegionGrid, settings: &LodSettings) -> Option<Decks> {
    let ground = |p: DVec2| {
        let water = blended_water(grid, p.x, p.y);
        let wet = water.ribbon_m >= 0.0 && water.thickness_m > 0.0;
        let ground = drawn_ground_m(grid, settings, p.x, p.y, 0);
        f64::from(if wet {
            ground.max(water.level_m)
        } else {
            ground
        })
    };
    Decks::new(
        &grid.spec.frame().basis(),
        grid.spec.snapshot.year(),
        ground,
    )
}

/// Reads the table's tracks round `center`. To be called before the tile's are.
pub fn collect(
    build: &mut Build,
    basis: &FrameBasis,
    center: DVec2,
    decks: &Decks,
    config: &BuildConfig,
) {
    for piece in decks.pieces() {
        let (a, b) = (piece.a - center, piece.b - center);
        let away = a.midpoint(b).length() - a.distance(b) / 2.0;
        if away > config.building_radius {
            continue;
        }
        approaches::reserve_track(
            &mut build.clearance,
            &build.crossings,
            piece.a,
            piece.b,
            CalendarYear::PRESENT,
            false,
            true,
        );
        let reach = DVec2::splat(SAME_BRIDGE_M);
        let (low, high) = (piece.a.min(piece.b), piece.a.max(piece.b));
        for bin in RailClearance::bins_for(low - reach, high + reach) {
            let own = build.elevated.bins.entry(bin).or_default();
            own.push((piece.a, piece.b, piece.deck.is_some()));
        }
        if away < RADIUS {
            build.edges.push((a, b, Some(survey(&piece)), 0));
        }
    }
    for (_, station, site) in near_by(basis, decks.year, center, config.building_radius) {
        // Nothing stands in a platform either, or grows through one.
        for hall in &station.halls {
            for [low, high] in &hall.platforms {
                let along =
                    [0.0, 0.5, 1.0].map(|t| hall.point(hall.length_m() * t, (low + high) / 2.0));
                for [a, b] in along.array_windows() {
                    build.clearance.add(site.at(*a), site.at(*b), true);
                }
            }
        }
    }
    let near = |p: DVec2| p.distance(center) < RADIUS;
    build.elevated.bents = decks.bents().filter(|b| near(b.at)).collect();
    build.elevated.stairs = stairs_near(basis, decks.year, center, RADIUS);
    let down = openings(basis, decks.year, center, RADIUS);
    build
        .elevated
        .stairs
        .extend(down.iter().map(|o| o.ground()));
    let mouths = decks.mouths();
    let mouths = mouths.into_iter().filter(|m| near(m.0));
    let into = mouths.map(|(at, way)| Mouth::new(at - center, way));
    build.mouths.extend(into);
}

fn survey(piece: &Piece) -> Survey {
    let deck = Deck {
        piece: piece.number,
        level: piece.deck.map(|d| d.map(|h| h as f32)),
        rails: piece.rails,
    };
    let style = if piece.deck.is_some() {
        Style::Steel
    } else {
        Style::Ground
    };
    Survey::laid(style, deck)
}

impl Build {
    /// The support of a bent of the elevated lines over the drawn ground, `ground` high there.
    /// None where a landmark bridge or a bank of earth carries the deck.
    pub(super) fn next_bent(
        &mut self,
        center: DVec2,
        ground: impl Fn(DVec2) -> f32,
    ) -> Option<Option<Support>> {
        let bent = self.elevated.bents.pop()?;
        let rise = bent.height as f32 - ground(bent.at);
        let on_landmark = self.crossings.iter().any(|c| {
            c.nearby(bent.at, bent.at + bent.way, CalendarYear::PRESENT, false)
                && c.fit(bent.at, bent.way, CalendarYear::PRESENT, false)
                    .is_some_and(|(_, deck)| deck.is_some())
        });
        if f64::from(rise) < BANK_M || on_landmark {
            return Some(None);
        }
        let span = over(&bent, center, rise);
        let a = span.a;
        let clear = self.beds.clear(a, rise, span.footprint());
        if !clear {
            return Some(None);
        }
        let reach = f64::from(span.reach());
        let mut keep_off = self.beds.below(a, rise, span.reach());
        for ground in &mut keep_off {
            ground[0] += center;
        }
        let stairs = self.elevated.stairs.iter();
        let near = stairs.filter(|s| s[0].distance(bent.at) < reach + s[2].length());
        keep_off.extend(near);
        Some(Some(Support {
            span,
            arch: false,
            keep_off,
        }))
    }
}

/// The part of a deck that stands on `bent`, `rise` over the ground (m), from the region's `center`.
pub fn over(bent: &Bent, center: DVec2, rise: f32) -> Span {
    let p = bent.at - center;
    let height = bent.height - curvature_drop_m(p.length());
    let a = Vec3::new(p.x as f32, height as f32, p.y as f32);
    let way = Vec3::new(bent.way.x as f32, 0.0, bent.way.y as f32);
    Span {
        a,
        b: a + way,
        side: Vec3::new(-way.z, 0.0, way.x),
        style: Style::Steel,
        rise: [rise; 2],
        pier: true,
        rails: [false; 2],
        bent: Some(bent.reach.map(|r| r as f32)),
    }
}

/// How a deck stands at a height `rise` over the ground (m).
pub(super) fn style(rise: f32) -> Style {
    if f64::from(rise) < BANK_M {
        Style::Earth
    } else {
        Style::Steel
    }
}

/// A point on a train's way: how far along it lies in the table's own measure, which the calls
/// are given in (m), and where it is in the region, at the top of the rails.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Waypoint {
    pub along_m: f64,
    pub at: DVec2,
    pub height: f64,
    /// Whether what leads up to it is under something.
    pub hidden: bool,
}

/// The rails of the elevated lines as they were laid round a place.
#[derive(Default)]
pub struct Rails {
    pub center: DVec2,
    pub laid: HashMap<u32, Vec<Vec3>>,
}

impl Rails {
    /// The way over these steps: over the rails as they were laid, or, past where any were, by
    /// the table.
    pub fn way(&self, steps: &[Step]) -> Vec<Waypoint> {
        let mut way: Vec<Waypoint> = Vec::new();
        let mut start = 0.0;
        for step in steps {
            let mut points = self.points(&step.piece);
            if step.back {
                points.reverse();
            }
            let long: f64 = points.array_windows().map(|[a, b]| a.0.distance(b.0)).sum();
            let scale = if long > 0.0 {
                step.length_m / long
            } else {
                0.0
            };
            let (mut along, mut last) = (start, points[0].0);
            for (at, height) in points {
                along += at.distance(last) * scale;
                last = at;
                // The next piece begins where this one ends.
                if way.last().is_none_or(|l| along > l.along_m + 0.01) {
                    way.push(Waypoint {
                        along_m: along,
                        at,
                        height,
                        hidden: step.hidden,
                    });
                }
            }
            start += step.length_m;
        }
        way
    }

    fn points(&self, piece: &Piece) -> Vec<(DVec2, f64)> {
        if let Some(laid) = self.laid.get(&piece.number).filter(|l| l.len() > 1) {
            let point = |p: &Vec3| {
                let flat = DVec2::new(p.x.into(), p.z.into());
                let height = f64::from(p.y) + curvature_drop_m(flat.length());
                (self.center + flat, height)
            };
            return laid.iter().map(point).collect();
        }
        let heights = piece.deck.unwrap_or_default();
        vec![(piece.a, heights[0]), (piece.b, heights[1])]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(number: u32, x: f64, deck: Option<[f64; 2]>) -> Piece {
        Piece {
            number,
            a: DVec2::new(x, 0.0),
            b: DVec2::new(x + 40.0, 0.0),
            deck,
            rails: [true; 2],
        }
    }

    #[test]
    fn the_tables_tracks_stand_in_for_the_tiles() {
        let mut lines = Lines::default();
        let ends = [DVec2::ZERO, DVec2::new(40.0, 0.0)];
        assert!(!lines.replaces(ends[0], ends[1], false));
        for bin in RailClearance::bins_for(DVec2::splat(-12.0), DVec2::new(52.0, 12.0)) {
            lines.bins.insert(bin, vec![(ends[0], ends[1], true)]);
        }
        let shifted = |z: f64| ends.map(|p| p + DVec2::Y * z);
        for (z, bridge, same) in [
            (0.5, false, true),
            (3.7, false, true),
            (7.4, false, false),
            (7.4, true, true),
        ] {
            let [a, b] = shifted(z);
            assert_eq!(lines.replaces(a, b, bridge), same, "{z}");
            assert_eq!(lines.replaces(b, a, bridge), same, "{z} back");
        }
        // One that crosses stays.
        let across = DVec2::new(20.0, 0.0);
        assert!(!lines.replaces(across - DVec2::Y * 9.0, across + DVec2::Y * 9.0, false));
        assert!(may_replace(traffic::SUBWAY) && may_replace(0));
        assert!(!may_replace(1) && !may_replace(traffic::LIGHT_RAIL));
    }

    #[test]
    fn a_way_keeps_the_tables_measure_over_the_rails_laid() {
        let step = |piece, back| Step {
            piece,
            back,
            hidden: false,
            length_m: 40.0,
        };
        let mut rails = Rails::default();
        // Laid with a bend: longer than the table has it.
        let bent = [(80.0, 9.0), (60.0, 15.0), (40.0, 9.0)];
        let bent = bent.map(|(x, z)| Vec3::new(x, 8.1, z));
        rails.laid.insert(2, bent.into_iter().rev().collect());
        let way = rails.way(&[
            step(piece(1, 0.0, Some([8.0, 9.0])), false),
            step(piece(2, 40.0, Some([9.0, 9.0])), false),
        ]);
        let along: Vec<_> = way.iter().map(|w| w.along_m.round()).collect();
        assert_eq!(along, [0.0, 40.0, 60.0, 80.0]);
        assert_eq!(way[1].height, 9.0);
        assert!((way[2].height - 8.1).abs() < 0.01 && way[2].at.y == 15.0);
        let back = rails.way(&[step(piece(1, 0.0, Some([8.0, 9.0])), true)]);
        assert_eq!((back[0].height, back[1].height), (9.0, 8.0));
        assert_eq!(back[0].at.x, 40.0);
    }
}
