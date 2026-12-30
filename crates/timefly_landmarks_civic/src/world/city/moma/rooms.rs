//! Four white rooms in a square with ways between them near the middle, and what hangs in them.
use super::*;

/// Half the way from the middle that the ways between the rooms begin and end at.
const WAYS: [f32; 2] = [2., 5.5];
/// How high the ways are.
const HEAD: f32 = 3.2;
/// The way in, from the middle along the wall it is in.
pub(super) const ENTRY: [f32; 2] = [0.7, 4.2];

/// The modern pictures by the year of the original: works that hang here, or by painters who do.
const WORKS: [Work; 24] = [
    ("parody-starry-night", 1.264, 1889),
    ("moma-feneon", 1.249, 1890),
    ("tate-surprised", 1.240, 1891),
    ("parody-card-players", 1.256, 1892),
    ("parody-scream", 0.806, 1893),
    ("parody-chat-noir", 0.693, 1896),
    ("moma-sleeping-fly", 1.539, 1897),
    ("parody-adele", 0.808, 1907),
    ("parody-kiss", 0.789, 1908),
    ("parody-dance", 1.495, 1910),
    ("moma-dream", 1.449, 1910),
    ("tate-blue-horse", 0.758, 1911),
    ("tate-discs", 1.000, 1912),
    ("moma-berlin-street", 0.754, 1913),
    ("tate-sunblind", 0.702, 1914),
    ("parody-malevich", 1.000, 1916),
    ("tate-architectonic", 0.750, 1916),
    ("tate-red-wedge", 1.249, 1919),
    ("tate-hebuterne", 0.649, 1919),
    ("tate-senecio", 0.951, 1922),
    ("moma-fluttering-machine", 0.754, 1922),
    ("parody-kandinsky", 1.000, 1923),
    LILIES,
    ("parody-mondrian", 1.000, 1930),
];
/// The three panels of the pond, which hang in the great hall since there is one.
pub(super) const LILIES: Work = ("moma-water-lilies", 2.999, 1926);

/// The works on the lower and the upper of two floors of rooms.
pub(super) fn floors(great_hall: bool) -> [Vec<Work>; 2] {
    let mut old: Vec<Work> = WORKS.into();
    old.retain(|w| !(great_hall && w.0 == LILIES.0));
    let new = old.split_off(12);
    [old, new]
}

/// A floor of four rooms.
pub(super) struct Rooms {
    pub(super) area: [f32; 4],
    pub(super) y: [f32; 2],
    /// The side the way in is on, along `x`.
    pub(super) entry: f32,
    /// Whether it is the higher of the two floors.
    pub(super) upper: bool,
}

impl Rooms {
    pub(super) fn draw(&self, s: &mut Site, works: &[Work]) {
        let [x0, x1, z0, z1] = self.area;
        let [floor, _] = self.y;
        let (mx, mz) = ((x0 + x1) / 2., (z0 + z1) / 2.);
        let [near, far] = WAYS;
        for (on_x, along, mid, at) in [(false, [z0, z1], mz, mx), (true, [x0, x1], mx, mz)] {
            let ways = [
                [mid - far, mid - near, floor + HEAD],
                [mid + near, mid + far, floor + HEAD],
            ];
            let across = [at - 0.25, at + 0.25];
            wall(&mut s.m, LINING, on_x, along, across, self.y, &ways);
        }
        // From the way in round to the last room, which is beside the first.
        let e = self.entry;
        let mut left = works;
        for (k, (i, j)) in [(e, 1.), (e, -1.), (-e, -1.), (-e, 1.)]
            .into_iter()
            .enumerate()
        {
            let share = left.len().div_ceil(4 - k);
            let (here, rest) = left.split_at(share);
            left = rest;
            self.room(s, [mx, mz], [i, j], here);
        }
    }

    /// The room to the `[i, j]` side of the middle.
    fn room(&self, s: &mut Site, [mx, mz]: [f32; 2], [i, j]: [f32; 2], works: &[Work]) {
        let [x0, x1, z0, z1] = self.area;
        let [floor, ceiling] = self.y;
        let (x, z) = (mx + i * (x1 - x0) / 4., mz + j * (z1 - z0) / 4.);
        let [hx, hz] = [(x1 - x0) / 4., (z1 - z0) / 4.];
        let y = ceiling - 0.06;
        for dz in [-0.45 * hz, 0.45 * hz] {
            let pane = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
                .map(|(a, b)| v(x + a * (hx - 2.4), y, z + dz + b * 0.7));
            face(s.m.part(DAY), &pane, Vec3::NEG_Y);
        }
        bench(s, [x, z], floor, [2.8, 0.8]);
        let beside = v(x + i * 0.45 * hx, floor, z - j * 0.05 * hz);
        match (i == self.entry, j > 0., self.upper) {
            (true, true, false) => objects::bearing(s, beside),
            (true, false, false) => objects::chair(s, beside),
            (false, false, false) => objects::propeller(s, beside),
            (true, false, true) => strider(s, beside),
            _ => {}
        }
        let room = [
            v(x - hx - 0.6, floor - 0.1, z - hz - 0.6),
            v(x + hx + 0.6, ceiling + 0.1, z + hz + 0.6),
        ];
        let reach = 2.2 * hx.max(hz);
        for dz in [-0.45 * hz, 0.45 * hz] {
            daylight(s, 0.62, v(x, ceiling - 0.9, z + dz), reach, room);
        }
        // One wall each: across from the middle, beside it, and the two next to the middle.
        let eye = floor + 1.9;
        let most = (ceiling - floor - 1.2).min(3.4);
        let from = if i == self.entry && j > 0. {
            ENTRY[1] + 0.4
        } else {
            0.3
        };
        let outer = |from: f32, half: f32| ((from + 2. * half) / 2., half - from / 2. - 0.5);
        let ((beside, b), (inner_z, c), (inner_x, d)) =
            (outer(from, hz), outer(WAYS[1], hz), outer(WAYS[1], hx));
        let walls = [
            ([x, mz + j * 2. * hz], [0., -j], hx - 0.7),
            ([mx + i * 2. * hx, mz + j * beside], [-i, 0.], b),
            ([mx + i * 0.25, mz + j * inner_z], [i, 0.], c),
            ([mx + i * inner_x, mz + j * 0.25], [0., j], d),
        ];
        let mut left = works;
        for (k, (at, out, half)) in walls.into_iter().enumerate() {
            let share = left.len().div_ceil(walls.len() - k);
            let (here, rest) = left.split_at(share);
            left = rest;
            self.hang(s, Wall::new(at, out, s.lod), half, eye, most, here);
        }
    }

    fn hang(&self, s: &mut Site, side: Wall, half: f32, y: f32, most: f32, works: &[Work]) {
        let old = works.first().is_some_and(|w| w.2 < 1900);
        let frame = if old { GILT } else { EBONY };
        row(s, frame, side, [-half, half], y + most * 0.12, most, works);
    }
}
