//! The American Museum of Natural History on Manhattan's Upper West Side.
//!
//! `+x` looks east to Central Park West and `+z` south to 77th Street. The outline is New York
//! City's own survey of its buildings; the halls lie where the museum's guides of 1927 and 1945
//! draw them. The fly's way in is up the steps from either street. From the 77th Street side it
//! leads through the foyer to the Northwest Coast Hall, the Hall of Ocean Life, the elephants of
//! the Akeley Hall and the rotunda; a shaft beside the foyer climbs to the dinosaurs.
//!
//! The floors are simpler than the real ones: the first and the second are drawn as one, and the
//! heights inside are estimates.
mod beasts;
mod creatures;
mod gallery;
mod gilder;
mod halls;
mod ocean;
mod park_front;
mod rose;
mod rotunda;
mod south_front;
#[cfg(test)]
mod tests;

use super::*;
use crate::interiors::{deco_box, solid_box, wall};
use crate::world::facade::{Head, Opening, Wall};
use creatures::Stand;

/// The pink granite of the 77th Street front, its darker trim and its red tiles.
const GRANITE: Colour = [168, 132, 116];
const TRIM: Colour = [150, 110, 94];
const TILE: Colour = [122, 62, 52];
/// The paler granite of the park front, and the plain brick of the courts.
const MILFORD: Colour = [202, 188, 176];
const COURT: Colour = [150, 104, 84];
const PANE: Colour = [40, 50, 60];
const BRONZE: Colour = [84, 66, 44];
const BLACK: Colour = [40, 42, 42];
const WOOD: Colour = [104, 74, 50];

/// The main floor, at the head of the steps, and the dinosaurs' floor.
const LEVEL: f32 = 5.;
const UPPER: f32 = 15.4;
/// The roofs behind the parapets of most wings.
const EAVES: f32 = 23.2;
/// The middle of the rotunda from north to south, and from west to east.
const ROTUNDA_Z: f32 = -20.;
const ROTUNDA_X: f32 = 88.;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// Street trees on the lawns, `h` tall.
fn trees(s: &mut Site, spots: &[[f32; 2]], h: f32) {
    if !s.near() {
        return;
    }
    for (k, &[x, z]) in spots.iter().enumerate() {
        let h = h * (0.85 + 0.1 * (k * 7 % 4) as f32);
        s.block([92, 72, 54], [x, z, 0.4, 0.4], 0., 0.4 * h);
        let crown = [
            (0.08, 0.3),
            (0.26, 0.45),
            (0.3, 0.62),
            (0.2, 0.85),
            (0.03, 1.),
        ];
        s.roundel([78, 110, 58], [x, z], &crown.map(|(r, y)| (r * h, y * h)));
    }
}

/// A rectangle from its ends as `[x, z, width, depth]`.
fn rect([x0, x1, z0, z1]: [f32; 4]) -> [f32; 4] {
    [(x0 + x1) / 2., (z0 + z1) / 2., x1 - x0, z1 - z0]
}

/// How much of the museum stands.
#[derive(Copy, Clone, PartialEq, PartialOrd)]
enum Age {
    /// The 77th Street front, the west wing and the southeast wing.
    South,
    /// The Roosevelt Memorial and the halls behind it, as in the 1990s.
    Memorial,
    /// Open to the Rose Center.
    Now,
}

/// A hall inside a wing: the wing's walls and the hall's, as `[x0, x1, z0, z1]`, the hall's floor
/// and ceiling, and the wing's roof.
struct Hall {
    wing: [f32; 4],
    hall: [f32; 4],
    y: [f32; 2],
    top: f32,
    /// The ways through its north, south, west and east walls: from, to and their head.
    ways: [&'static [[f32; 3]]; 4],
    /// The height the ways' foot stands at.
    foot: f32,
    stone: Colour,
    lining: Colour,
    paving: Colour,
}

impl Hall {
    fn build(&self, m: &mut Model) {
        let [x0, x1, z0, z1] = self.wing;
        let [a0, a1, b0, b1] = self.hall;
        let [floor, ceiling] = self.y;
        solid_box(m, self.stone, v(x0, 0., z0), v(x1, floor, z1));
        solid_box(m, self.stone, v(x0, ceiling, z0), v(x1, self.top, z1));
        self.walls(m);
        let (lo, hi) = (v(a0, floor - 0.02, b0), v(a1, floor + 0.02, b1));
        deco_box(m, self.paving, lo, hi);
        let (lo, hi) = (v(a0, ceiling - 0.05, b0), v(a1, ceiling + 0.02, b1));
        deco_box(m, self.lining, lo, hi);
    }

    /// The four walls, lined inside.
    fn walls(&self, m: &mut Model) {
        let [x0, x1, z0, z1] = self.wing;
        let [a0, a1, b0, b1] = self.hall;
        let skin = 0.08;
        let [north, south, west, east] = self.ways;
        for (on_x, along, outer, inner, ways) in [
            (true, [x0, x1], z0, b0, north),
            (true, [x0, x1], z1, b1, south),
            (false, [b0, b1], x0, a0, west),
            (false, [b0, b1], x1, a1, east),
        ] {
            // A hall that reaches its wing's end is open there.
            if (outer - inner).abs() < 0.2 {
                continue;
            }
            let mid = inner + skin * (outer - inner).signum();
            self.side(m, self.stone, on_x, along, [outer, mid], ways);
            self.side(m, self.lining, on_x, along, [mid, inner], ways);
        }
    }

    fn side(
        &self,
        m: &mut Model,
        c: Colour,
        on_x: bool,
        along: [f32; 2],
        [p, q]: [f32; 2],
        ways: &[[f32; 3]],
    ) {
        let across = [p.min(q), p.max(q)];
        let [floor, ceiling] = self.y;
        if self.foot > floor + 0.1 {
            wall(m, c, on_x, along, across, [floor, self.foot], &[]);
        }
        let y = [self.foot.max(floor), ceiling];
        wall(m, c, on_x, along, across, y, ways);
    }

    /// The hall's box, for its lamps.
    fn room(&self) -> [Vec3; 2] {
        let [x0, x1, z0, z1] = self.hall;
        let g = 0.12;
        [
            v(x0 - g, self.y[0] - g, z0 - g),
            v(x1 + g, self.y[1] + g, z1 + g),
        ]
    }
}

/// One of the four models the museum is in.
pub(super) fn build(s: &mut Site, name: &str) {
    match name {
        "roosevelt-memorial" => memorial(s),
        "hayden-planetarium" => stars(s),
        "gilder-center" => gilder::draw(s),
        _ => museum(s),
    }
}

fn museum(s: &mut Site) {
    let age = match s.phase {
        Some("south") => Age::South,
        Some("memorial") => Age::Memorial,
        _ => Age::Now,
    };
    if s.near() {
        halls::draw(s, age);
        gallery::draw(s, age);
        if age >= Age::Memorial {
            ocean::draw(s);
        }
    } else {
        far(s, age);
    }
    south_front::draw(s);
    behind(s, age);
    if age == Age::South && s.near() {
        // The hall for ocean life is up already, and shut.
        let block = rect([21., 60., 4., 48.]);
        s.block(COURT, block, 0., 18.5);
        s.facade(PANE, block, 2., 17., false);
    }
}

/// The wings that hold the halls, from far off.
fn far(s: &mut Site, age: Age) {
    for (wing, top) in [
        ([-27., 25.6, 57., 84.], 24.),
        ([25.6, 76., 57., 77.7], EAVES),
        ([-12., 10.4, 0., 57.], EAVES),
        ([21., 60., 4., 48.], 18.5),
        ([74., 95.3, 8.6, 57.], EAVES),
    ] {
        s.block(GRANITE, rect(wing), 0., top);
    }
    if age >= Age::Memorial {
        s.block(MILFORD, rect([22., 74., -34., -6.]), 0., EAVES);
    }
}

/// The plain buildings round the courts, which nobody sees from the street.
fn behind(s: &mut Site, age: Age) {
    let mut blocks = vec![
        ([-16., 16., -33.7, -7.], 20.),
        ([-52., -25., -34., -12.9], 16.),
        ([-72., -20.5, 15., 42.5], 15.),
    ];
    if age < Age::Memorial {
        blocks.push(([-6., 22., -7., 0.], 12.));
    }
    for (wing, top) in blocks {
        s.block(COURT, rect(wing), 0., top);
        s.facade(PANE, rect(wing), 2., top - 1., false);
        s.roofing(rect(wing), top);
    }
}

/// The Roosevelt Memorial on Central Park West, a model of its own because the museum's other
/// halls fill theirs. Its way west joins the Akeley Hall's way east.
fn memorial(s: &mut Site) {
    if s.near() {
        rotunda::draw(s);
    } else {
        s.block(MILFORD, rect([74., 101., -40., 0.]), 0., rotunda::ROOF);
    }
    park_front::draw(s);
}

/// The Rose Center's ground: the Hayden Planetarium of 1935, and the glass cube since 2000.
fn stars(s: &mut Site) {
    if s.phase == Some("hayden") {
        rose::hayden(s);
    } else {
        rose::cube(s);
    }
}
