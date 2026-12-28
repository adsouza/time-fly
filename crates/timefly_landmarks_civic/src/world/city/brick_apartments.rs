//! A brick apartment tower of 1983 at the north-west corner of Broadway and West 96th Street
//! (`data/landmarks/city_buildings.json`): a slab of 35 floors along 96th Street behind a wing of
//! 14 along Broadway, sandy yellow brick banded with windows, its solid balconies staggered from
//! floor to floor and changing sides at the corners.
//!
//! The plan and the heights are the 2013-14 lidar's. The balconies and windows are laid out from
//! a photograph of the 96th Street and Broadway fronts; the two rear fronts, which it doesn't
//! show, repeat them.
use super::*;
use timefly_landmarks_kit::interiors::{deco_box, solid_box};

const SANDY: Colour = [212, 171, 112];
/// The metal panels between a floor's windows.
const PANEL: Colour = [112, 97, 82];
/// A band of windows and panels from too far away to tell them apart.
const BAND: Colour = [72, 78, 80];
const GRILLE: Colour = [70, 62, 54];
const LAWN: Colour = [104, 134, 74];

/// The shops' height, and a flat's from floor to floor.
const SHOPS_M: f32 = 4.4;
const FLOOR_M: f32 = 2.5;
/// Where the walls start: under the pavement, which falls away to the west.
const FOOT_M: f32 = -4.;
/// Flats in the tower and in the wing (over the shops), and the taller studios on the wing.
const TOWER_FLOORS: usize = 33;
const WING_FLOORS: usize = 11;
const STUDIOS: usize = 2;
const STUDIO_M: f32 = 3.;
/// Flats in the low corner between the two.
const LOW_FLOORS: usize = 9;
const PARAPET_M: f32 = 0.9;
/// The brick shaft with one column of windows, and the machine rooms on the roof behind it.
const SHAFT_TOP_M: f32 = 91.;
/// How far the balconies jut out, and how high their brick fronts stand.
const DEEP_M: f32 = 1.9;
const FRONT_M: f32 = 1.05;
const THICK_M: f32 = 0.16;

/// Window bands: sill and height above the floor.
const RIBBON: [f32; 2] = [0.8, 1.4];
const STUDIO_LIGHT: [f32; 2] = [0.55, 2.05];
/// A window and the panel beside it.
const BAY_M: f32 = 3.1;
const PANE: f32 = 0.66;

/// The level of flat `k`'s floor.
fn floor_m(k: usize) -> f32 {
    SHOPS_M + FLOOR_M * k as f32
}

/// One wall seen from outside: `along` runs from `from` to the right.
#[derive(Clone, Copy)]
struct Front {
    from: Vec2,
    along: Vec2,
    long: f32,
}

impl Front {
    /// The wall from `a` to `b`, its left and right ends.
    fn new(a: [f32; 2], b: [f32; 2]) -> Self {
        let [a, b] = [Vec2::from(a), Vec2::from(b)];
        Self {
            from: a,
            along: (b - a).normalize(),
            long: a.distance(b),
        }
    }
    /// Out of the building.
    fn out(&self) -> Vec2 {
        self.along.perp()
    }
    fn at(&self, s: f32, off: f32) -> Vec2 {
        self.from + self.along * s + self.out() * off
    }
    fn quad(&self, s: &mut Site, c: Colour, [a, b]: [f32; 2], [lo, hi]: [f32; 2], off: f32) {
        let [p, q] = [self.at(a, off), self.at(b, off)];
        let corners = [point(p, lo), point(q, lo), point(q, hi), point(p, hi)];
        face(s.m.part(c), &corners, point(self.out(), 0.));
    }
    /// The box from `a` to `b` along the wall and `near` to `far` out of it.
    fn bounds(&self, [a, b]: [f32; 2], [near, far]: [f32; 2], y: [f32; 2]) -> [Vec3; 2] {
        let [p, q] = [self.at(a, near), self.at(b, far)];
        [point(p.min(q), y[0]), point(p.max(q), y[1])]
    }

    /// A floor's band of windows between `a` and `b`, panels between them and the air
    /// conditioners' grilles below.
    fn ribbon(&self, s: &mut Site, [a, b]: [f32; 2], y: f32, [sill, high]: [f32; 2]) {
        let [lo, hi] = [y + sill, y + sill + high];
        if !s.near() {
            self.quad(s, BAND, [a, b], [lo, hi], 0.05);
            return;
        }
        let bays = ((b - a) / BAY_M).round().max(1.) as usize;
        let bay = (b - a) / bays as f32;
        self.quad(s, PANEL, [a, b], [lo, hi], 0.05);
        s.skin(GLASS, |s, c| {
            for i in 0..bays {
                let left = a + bay * (i as f32 + 0.5 - PANE / 2.);
                self.quad(s, c, [left, left + bay * PANE], [lo, hi], 0.08);
            }
        });
        if s.full() {
            for i in 0..bays {
                let mid = a + bay * (i as f32 + 0.5);
                self.quad(s, GRILLE, [mid - 0.5, mid + 0.5], [y + 0.3, y + 0.62], 0.05);
            }
        }
    }

    /// The bands of floors `floors`, with the wall's ends left in brick.
    fn flats(&self, s: &mut Site, [a, b]: [f32; 2], floors: std::ops::Range<usize>) {
        for k in floors {
            self.ribbon(s, [a, b], floor_m(k), RIBBON);
        }
    }

    /// Shop windows under a dark sign band.
    fn shops(&self, s: &mut Site) {
        self.quad(s, DARK, [0.4, self.long - 0.4], [3.3, 4.], 0.12);
        let bays = (self.long / 6.).round().max(1.) as usize;
        let bay = self.long / bays as f32;
        s.skin(GLASS, |s, c| {
            for i in 0..bays {
                let left = bay * i as f32 + 0.4;
                self.quad(s, c, [left, left + bay - 0.8], [0.4, 3.3], 0.06);
            }
        });
    }

    /// A balcony from `a` to `b` on flat `k`: a slab behind a solid brick front.
    fn balcony(&self, s: &mut Site, [a, b]: [f32; 2], k: usize) {
        let y = floor_m(k);
        let boxes = [
            ([a, b], [0., DEEP_M], [y - 0.22, y]),
            ([a, b], [DEEP_M - THICK_M, DEEP_M], [y, y + FRONT_M]),
            ([a, a + THICK_M], [0., DEEP_M - THICK_M], [y, y + FRONT_M]),
            ([b - THICK_M, b], [0., DEEP_M - THICK_M], [y, y + FRONT_M]),
        ];
        s.with_finish(Finish::Brick, |s| {
            if s.near() {
                for (along, out, y) in boxes {
                    let [lo, hi] = self.bounds(along, out, y);
                    solid_box(&mut s.m, SANDY, lo, hi);
                }
            } else {
                let [lo, hi] = self.bounds([a, b], [0., DEEP_M], [y - 0.22, y + FRONT_M]);
                deco_box(&mut s.m, SANDY, lo, hi);
            }
        });
    }
}

/// A brick block with a parapet round its roof.
fn mass(s: &mut Site, p: [f32; 4], hi: f32) {
    let [x, z, w, d] = p;
    let t = 0.3;
    s.with_finish(Finish::Brick, |s| {
        s.block(SANDY, p, FOOT_M, hi);
        if s.near() {
            for side in [-1., 1.] {
                let [ex, ez] = [x + side * (w - t) / 2., z + side * (d - t) / 2.];
                s.block(SANDY, [ex, z, t, d], hi, hi + PARAPET_M);
                s.block(SANDY, [x, ez, w - 2. * t, t], hi, hi + PARAPET_M);
            }
        }
    });
    s.roofing(p, hi);
}

pub(in crate::world) fn build(s: &mut Site, id: &str) -> Option<()> {
    (id == "newyorkcity-broadway-west-96th-northwest").then(|| broadway_and_96th(s))
}

fn broadway_and_96th(s: &mut Site) {
    let tower_m = floor_m(TOWER_FLOORS);
    let studios_m = floor_m(WING_FLOORS);
    let wing_m = studios_m + STUDIO_M * STUDIOS as f32;
    let low_m = floor_m(LOW_FLOORS);
    // West to east along 96th Street, and south from 97th Street.
    let (west, east, north, south) = (-28., 13.5, 6.7, 27.3);

    mass(s, [(west + east) / 2., 17., east - west, 20.6], tower_m);
    s.with_finish(Finish::Brick, |s| {
        s.block(SANDY, [10.2, 15.7, 15.2, 7.5], tower_m, SHAFT_TOP_M);
        s.block(SANDY, [15.65, 15.7, 4.3, 7.5], FOOT_M, SHAFT_TOP_M);
    });
    s.roofing([10.2, 15.7, 15.2, 7.5], SHAFT_TOP_M);
    // The Broadway wing, its return behind the tower and the low corner in front.
    mass(s, [23.1, 14.15, 11.2, 30.3], wing_m);
    mass(s, [19.1, -16.75, 19.2, 31.5], wing_m);
    mass(s, [15.5, 5.35, 4., 12.7], wing_m);
    mass(s, [15.5, 23.7, 4., 8.5], low_m);

    tower_fronts(s, [west, east, north, south]);
    wing_fronts(s, studios_m);
    garage(s);
}

fn tower_fronts(s: &mut Site, [west, east, north, south]: [f32; 4]) {
    let all = 0..TOWER_FLOORS;
    // Fronts run to the right as seen from the street.
    let street = Front::new([west, south], [east, south]);
    let yard = Front::new([east, north], [west, north]);
    let side = Front::new([west, north], [west, south]);
    let back = Front::new([east, 11.9], [east, north]);
    let bay = Front::new([east, south], [east, 19.5]);
    for run in [[0.6, 13.2], [14.4, 27.1], [28.3, 40.9]] {
        street.flats(s, run, all.clone());
        yard.flats(s, run, all.clone());
    }
    side.flats(s, [1., side.long - 1.], all.clone());
    // Over the roofs that stand against the tower's east end.
    let clear = LOW_FLOORS + 1..TOWER_FLOORS;
    bay.flats(s, [0.6, bay.long - 0.6], clear.clone());
    back.flats(s, [0.6, back.long - 0.6], WING_FLOORS + 3..TOWER_FLOORS);
    // The shaft's one column of windows.
    let shaft = Front::new([17.8, 19.45], [17.8, 11.95]);
    s.skin(GLASS, |s, c| {
        for k in WING_FLOORS + 3..TOWER_FLOORS {
            let y = floor_m(k);
            shaft.quad(s, c, [0.9, 3.4], [y + 0.5, y + 1.9], 0.06);
        }
    });
    street.shops(s);

    // Balconies: one stack in the middle of each long front, one at each corner. From floor to
    // floor a middle one is long or short, and a corner one looks out of one front or the other.
    for k in 1..TOWER_FLOORS {
        let odd = k % 2 == 1;
        let middle = if k >= 8 && odd {
            [17.4, 21.6]
        } else {
            [14.6, 22.2]
        };
        street.balcony(s, middle, k);
        yard.balcony(s, middle, k);
        let near = [0., 5.6];
        let far = |f: &Front| [f.long - 5.6, f.long];
        if odd {
            street.balcony(s, near, k);
            side.balcony(s, near, k);
        } else {
            side.balcony(s, far(&side), k);
            yard.balcony(s, far(&yard), k);
        }
        // The low corner and the wing stand against the lower floors' east front.
        if odd || k <= LOW_FLOORS {
            let short = if odd { 5.6 } else { 3.6 };
            street.balcony(s, [street.long - short, street.long], k);
        } else {
            bay.balcony(s, [0., 5.6], k);
        }
        if k >= WING_FLOORS + 3 {
            if odd {
                back.balcony(s, [0.4, back.long], k);
            } else {
                yard.balcony(s, near, k);
            }
        }
    }
}

fn wing_fronts(s: &mut Site, studios_m: f32) {
    let broadway = Front::new([28.7, 29.3], [28.7, -32.5]);
    let corner = Front::new([17.5, 29.3], [28.7, 29.3]);
    let low = Front::new([13.5, 27.95], [17.5, 27.95]);
    let cross = Front::new([28.7, -32.5], [9.5, -32.5]);
    let garden = Front::new([9.5, -32.5], [9.5, -1.]);
    let flats = 0..WING_FLOORS;
    // Piers of brick part Broadway's windows into bays, the studios' over the flats'.
    let runs = |f: &Front, n: usize| -> Vec<[f32; 2]> {
        let bay = f.long / n as f32;
        (0..n)
            .map(|i| [bay * i as f32 + 0.5, bay * (i + 1) as f32 - 0.5])
            .collect()
    };
    for (front, n) in [(broadway, 7), (corner, 1), (cross, 2)] {
        for run in runs(&front, n) {
            front.flats(s, run, flats.clone());
            for i in 0..STUDIOS {
                let y = studios_m + STUDIO_M * i as f32;
                studio(s, &front, run, y);
            }
        }
        front.shops(s);
    }
    for run in runs(&garden, 4) {
        garden.flats(s, run, 2..WING_FLOORS + 2);
    }
    low.flats(s, [0.2, low.long - 0.2], 0..LOW_FLOORS);
    // Balconies wrap the street corner under a slab at the studios' feet.
    for k in 1..WING_FLOORS {
        corner.balcony(s, [3.6, corner.long + DEEP_M], k);
        broadway.balcony(s, [0., 7.2], k);
    }
    s.with_finish(Finish::Stone, |s| {
        for (front, along) in [(corner, [3.6, corner.long + DEEP_M]), (broadway, [0., 7.2])] {
            let y = [studios_m - 0.35, studios_m + 0.1];
            let [lo, hi] = front.bounds(along, [0., DEEP_M], y);
            solid_box(&mut s.m, STONE, lo, hi);
        }
    });
}

/// A studio's tall window, in panes.
fn studio(s: &mut Site, front: &Front, [a, b]: [f32; 2], y: f32) {
    let [lo, hi] = [y + STUDIO_LIGHT[0], y + STUDIO_LIGHT[0] + STUDIO_LIGHT[1]];
    s.skin(GLASS, |s, c| front.quad(s, c, [a, b], [lo, hi], 0.06));
    if s.near() {
        let bars = s.steps(6, 3, 1);
        for i in 1..bars {
            let at = a + (b - a) * i as f32 / bars as f32;
            front.quad(s, DARK, [at - 0.06, at + 0.06], [lo, hi], 0.09);
        }
    }
}

/// The garage behind the wing on 97th Street, a garden on its roof.
fn garage(s: &mut Site) {
    let high = 5.6;
    s.with_finish(Finish::Brick, |s| {
        s.block(SANDY, [-13.2, -17.2, 22.4, 30.4], FOOT_M, high);
        s.block(SANDY, [3.75, -13.2, 11.5, 38.4], FOOT_M, 8.8);
    });
    s.roofing([3.75, -13.2, 11.5, 38.4], 8.8);
    s.block(LAWN, [-13.2, -17.2, 19.4, 27.4], high, high + 0.3);
    if s.near() {
        let rows = |t: f32| {
            let i = (t * 10.).round();
            [-20. + 3.4 * (i % 5.), if i < 5. { -28. } else { -6.5 }]
        };
        grove(s, 10, rows, high + 0.3, 4.2);
    }
}

#[cfg(test)]
#[path = "brick_apartments_tests.rs"]
mod tests;
