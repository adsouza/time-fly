//! Times Square's billboards: the subway's advertisements ([`ads`]) once more, on the walls of
//! the buildings that stand round the square and on the tower in the middle of it. From 1929 a
//! few big signs over the shops; in 1991 the first video screens among them, as Sony's Jumbotron
//! was on the tower from 1990; today whole walls of screens.

use bevy_math::{DVec2, DVec3};
use timefly_core::deep_time::CalendarYear;
use timefly_core::landmarks::Placed;
use timefly_core::spatial::TileRect;
use timefly_wording::ads::{self, CELL};

use crate::street_kit::Ground;
use crate::street_signs::dice;
use crate::street_signs::walls::{Wall, each_outline};
use crate::survey::Survey;
use crate::tile_types::{PlacedBuilding, SettlementSource};

/// The landmark in the square's middle, across whose length Broadway runs.
const TOWER: &str = "newyorkcity-times-square";
/// How far (m) up and down Broadway from it signs hang, and how far from the middle of the street.
const ALONG_M: f64 = 190.0;
const REACH_M: f64 = 75.0;
/// The first signs' lower edge over the street (m), clear of the shops, and the gap round one.
const FOOT_M: f32 = 7.5;
const GAP_M: f32 = 0.9;
/// A house this low (m) has its signs on the roof.
const LOW_M: f32 = 16.0;
/// How far a sign's case shows round it (m).
pub const RIM_M: f32 = 0.15;
/// How deep a sign is (m), and its narrowest width.
pub const DEEP_M: f32 = 0.45;
const NARROW_M: f64 = 6.5;

/// A sign flat on a wall.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Billboard {
    /// The middle of its back, region-local.
    pub at: DVec3,
    /// Out of the wall.
    pub out: DVec2,
    /// Its width (m): it is as high as an ad of that width.
    pub wide_m: f32,
    /// Its place on the sheet of ads.
    pub place: u8,
    /// It is a screen that changes what it shows.
    pub screen: bool,
}

impl Billboard {
    pub fn high_m(&self) -> f32 {
        high(self.wide_m)
    }
}

fn high(wide_m: f32) -> f32 {
    wide_m * CELL[1] as f32 / CELL[0] as f32
}

/// Whether every billboard of `year` is a screen.
fn all_screens(year: CalendarYear) -> bool {
    year == CalendarYear::PRESENT
}

/// How much of a wall is hung with signs.
struct Taste {
    rows: usize,
    widest_m: f64,
    /// The highest edge over the street.
    top_m: f32,
    /// How many of ten walls have any.
    of_ten: u64,
    /// One in this many signs is a screen, where there are any.
    screen_every: Option<usize>,
}

impl Taste {
    fn of(year: CalendarYear) -> Option<Self> {
        let (rows, widest_m, top_m, of_ten, screen_every) = match year.get() {
            ..1905 => return None,
            1905..1980 => (2, 13.0, 28.0, 6, None),
            _ if !all_screens(year) => (3, 16.0, 38.0, 8, Some(8)),
            _ => (5, 24.0, 58.0, 10, Some(1)),
        };
        Some(Self {
            rows,
            widest_m,
            top_m,
            of_ten,
            screen_every,
        })
    }

    /// The tower's, which wears screens nearly to its top today, and had the first ones.
    fn of_tower(self, year: CalendarYear) -> Self {
        let screen_every = self.screen_every.map(|_| 3);
        if all_screens(year) {
            Self {
                rows: 12,
                top_m: 88.0,
                ..self
            }
        } else {
            Self {
                screen_every,
                ..self
            }
        }
    }

    /// Fills `wall` with rows of signs from `foot` (m over its base), or stands one row on the
    /// roof of a house too low for any.
    fn fill(&self, wall: &Wall, foot: f32, hung: &mut Vec<Billboard>) {
        let along = wall.b - wall.a;
        let long = along.length();
        let most = ((long - f64::from(GAP_M)) / (NARROW_M + f64::from(GAP_M))) as u64;
        if most == 0 {
            return;
        }
        let least = (long / (self.widest_m + f64::from(GAP_M))).ceil() as u64;
        let rows_from = hung.len();
        let mut low = foot;
        for row in 0..self.rows {
            let top = self.top_m.min(wall.height - 1.0);
            let wide = |many: u64| (long / many as f64) as f32 - GAP_M;
            let mut many = least + dice(wall.a, row as u64 + 11) % (most + 1 - least.min(most));
            // Smaller ones where there is less room under the roof.
            while many < most && low + high(wide(many)) > top {
                many += 1;
            }
            let wide_m = wide(many);
            let high_m = high(wide_m);
            if low + high_m > top {
                if hung.len() > rows_from || wall.height > LOW_M {
                    break;
                }
                low = wall.height + RIM_M;
            }
            for i in 0..many {
                let foot = wall.a + along * ((i as f64 + 0.5) / many as f64);
                let y = f64::from(wall.base_y + low + high_m / 2.0);
                hung.push(Billboard {
                    at: DVec3::new(foot.x, y, foot.y),
                    out: wall.out,
                    wide_m,
                    // Neighbours never show the same.
                    place: (hung.len() * 7 % ads::PLACES) as u8,
                    screen: self
                        .screen_every
                        .is_some_and(|n| hung.len().is_multiple_of(n)),
                });
            }
            low += high_m + GAP_M;
        }
    }
}

/// The four walls of the tower, as the landmark's model has them.
fn tower(placed: &Placed, base_y: f32) -> [Wall; 4] {
    // Half its width and length to the faces of the bands that the model wears.
    const HALF: DVec2 = DVec2::new(9.0, 23.0);
    let corner = |x: f64, z: f64| placed.point(x * HALF.x, z * HALF.y);
    let side = |a: DVec2, b: DVec2, out: DVec2| Wall {
        a,
        b,
        out,
        base_y,
        height: 90.0,
    };
    let (x, z) = (placed.axis, placed.axis.perp());
    [
        side(corner(-0.75, 1.0), corner(0.75, 1.0), z),
        side(corner(-0.75, -0.915), corner(0.75, -0.915), -z),
        side(corner(1.0, -0.68), corner(1.0, 0.76), x),
        side(corner(-1.0, -0.68), corner(-1.0, 0.76), -x),
    ]
}

/// How far (m) it must be clear ahead of a wall for it to face the square, not a yard: `at` is its
/// middle and `out` its way out, each along the avenue from the tower and across it. `None` where
/// no sign hangs.
fn clear(at: DVec2, out: DVec2) -> Option<f64> {
    let [along, across] = at.abs().to_array();
    if along > ALONG_M || across > REACH_M {
        return None;
    }
    if out.y.abs() > 0.85 {
        // The outer sides face the square; the blocks between the two avenues face both.
        (across < 40.0 || out.y * at.y < 0.0).then_some(18.0)
    } else {
        // The blocks' ends, that look up or down the whole square.
        (across < 35.0 && out.x * at.x < 0.0).then_some(45.0)
    }
}

/// Whether the ways from `p` to `q` and along `wall` cross.
fn crosses(p: DVec2, q: DVec2, wall: &Wall) -> bool {
    let side = |a: DVec2, b: DVec2, c: DVec2| (b - a).perp_dot(c - a);
    side(p, q, wall.a) * side(p, q, wall.b) < 0.0
        && side(wall.a, wall.b, p) * side(wall.a, wall.b, q) < 0.0
}

/// Hangs the signs of the source's year on the walls that a tile's buildings turn to the square,
/// once they all stand, and on the tower if it stands in the tile's `rect`.
pub(crate) fn hang(
    survey: &Survey,
    buildings: &[PlacedBuilding],
    source: &SettlementSource,
    rect: &TileRect,
    ground: &impl Ground,
) -> Vec<Billboard> {
    let mut hung = Vec::new();
    let year = source.grid.spec.snapshot.year();
    let taste = Taste::of(year);
    let placed = source.works.landmarks().find(|p| p.entry.id == TOWER);
    let (Some(taste), Some(placed)) = (taste, placed) else {
        return hung;
    };
    let low = DVec2::from(rect.min_m);
    let within = placed.centre.clamp(low, low + rect.size_m);
    if within.distance(placed.centre) > ALONG_M + REACH_M {
        return hung;
    }
    // Along the avenue from the tower, and across it.
    let from = |p: DVec2| {
        let to = p - placed.centre;
        DVec2::new(to.dot(placed.axis.perp()), to.dot(placed.axis))
    };
    let mut walls = Vec::new();
    each_outline(&survey.chunks, buildings, |outline| {
        let near = |p: &DVec2| {
            from(*p)
                .abs()
                .cmple(DVec2::new(ALONG_M, REACH_M) + 40.0)
                .all()
        };
        if outline.ring.iter().any(near) {
            walls.extend(outline.walls());
        }
    });
    for wall in &walls {
        let middle = (wall.a + wall.b) / 2.0;
        let out = DVec2::new(wall.out.dot(placed.axis.perp()), wall.out.dot(placed.axis));
        let Some(clear_m) = clear(from(middle), out) else {
            continue;
        };
        if dice(middle, 5) % 10 >= taste.of_ten {
            continue;
        }
        let ahead = |m: f64| middle + wall.out * m;
        if !walls.iter().any(|w| crosses(ahead(0.5), ahead(clear_m), w)) {
            taste.fill(wall, FOOT_M, &mut hung);
        }
    }
    let high = low + rect.size_m;
    if placed.centre.cmpge(low).all() && placed.centre.cmplt(high).all() {
        let taste = taste.of_tower(year);
        for wall in tower(placed, ground.ground(placed.centre)) {
            taste.fill(&wall, FOOT_M + 5.0, &mut hung);
        }
    }
    hung
}
