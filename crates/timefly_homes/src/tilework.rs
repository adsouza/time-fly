//! Patterned tiles, drawn in code: the painted tiles of Portugal, Tunisia, Turkey, Holland and
//! Mexico, the cut ones of Morocco, and the plainer patterns of the last hundred and fifty years.
//! Each pattern repeats without a seam and holds its own colours, which a patch's tint only
//! shades.

use std::f32::consts::{FRAC_PI_4, PI, TAU};

use timefly_core::deep_time::YearCe;
use timefly_core::settlement::world_parts::WorldPart;
use timefly_texgen::{fbm, hash3, periodic_noise, ramp, unit};

use crate::patch::{Surface, Tint, mix, shade, tint};
use crate::style::Dice;
use Surface as S;

/// What the tiled walls and floors of a home are laid with.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Tiling {
    pub wall: (Surface, Tint),
    /// How high (m) a bathroom's walls are tiled.
    pub high: f32,
    pub floor: (Surface, Tint),
}

/// A pattern, the years it was laid in, and how often it is chosen among its like.
type Laid = (Surface, [f64; 2], f32);

const EVER: f64 = f64::INFINITY;

/// The lands known for tiles of their own, by box of latitude and longitude, the first that holds
/// a place its own, with what their walls are tiled with.
const POTTERS: &[([f64; 4], &[Laid])] = &[
    // Portugal.
    (
        [36.8, 42.2, -9.7, -6.6],
        &[
            (S::Tapete, [1580.0, 1720.0], 8.0),
            (S::Azulejo, [1690.0, EVER], 8.0),
            (S::Tapete, [1720.0, EVER], 2.0),
        ],
    ),
    // Morocco and Granada.
    (
        [27.0, 37.5, -13.5, -2.0],
        &[
            (S::Zellige, [1100.0, EVER], 9.0),
            (S::Qallaline, [1900.0, EVER], 1.0),
        ],
    ),
    // Spain.
    (
        [36.0, 43.9, -9.3, 3.4],
        &[
            (S::Zellige, [1100.0, 1600.0], 4.0),
            (S::Tapete, [1560.0, 1900.0], 4.0),
            (S::Tapete, [1900.0, EVER], 1.0),
        ],
    ),
    // Tunisia, with Algeria and Tripoli, where its tiles were shipped.
    (
        [30.0, 37.6, -2.0, 16.0],
        &[
            (S::Zellige, [1100.0, 1600.0], 4.0),
            (S::Qallaline, [1600.0, EVER], 9.0),
            (S::Zellige, [1600.0, EVER], 1.0),
        ],
    ),
    // Turkey.
    ([35.9, 42.2, 25.9, 44.8], &[(S::Iznik, [1480.0, EVER], 9.0)]),
    // Holland and Flanders.
    ([50.7, 53.6, 2.5, 7.2], &[(S::Delft, [1620.0, EVER], 6.0)]),
];

/// What walls are tiled with in `part` of the world at large.
fn walls(part: WorldPart) -> &'static [Laid] {
    use WorldPart as P;
    match part {
        P::MiddleEast => &[
            (S::Zellige, [1100.0, EVER], 3.0),
            (S::Iznik, [1550.0, EVER], 4.0),
        ],
        P::CentralAmerica => &[(S::Talavera, [1650.0, EVER], 8.0)],
        P::Brazil => &[
            (S::Azulejo, [1700.0, EVER], 5.0),
            (S::Mosaic, [1945.0, EVER], 4.0),
        ],
        P::Mediterranean => &[(S::Talavera, [1700.0, EVER], 3.0)],
        P::Andes | P::Plains | P::Caribbean => &[(S::Talavera, [1890.0, EVER], 3.0)],
        P::China | P::JapanKorea => &[(S::Mosaic, [1950.0, EVER], 5.0)],
        P::NorthernEurope | P::NorthAmerica | P::Australia => &[(S::Metro, [1904.0, EVER], 3.0)],
        _ => &[],
    }
}

/// What came into fashion all over, walls and then floors.
const WALLS_ANYWHERE: &[Laid] = &[
    (S::Tiles, [1860.0, EVER], 3.0),
    (S::Metro, [2005.0, EVER], 1.0),
    (S::Mosaic, [1955.0, EVER], 1.0),
    (S::Seventies, [1966.0, 1984.0], 4.0),
];
/// Tiles from the south, sold and copied everywhere.
const FROM_THE_SOUTH: &[Laid] = &[
    (S::Azulejo, [1990.0, EVER], 1.2),
    (S::Qallaline, [1990.0, EVER], 1.2),
    (S::Zellige, [1990.0, EVER], 0.8),
    (S::Iznik, [1990.0, EVER], 0.5),
    (S::Talavera, [1990.0, EVER], 0.7),
];
const FLOORS_ANYWHERE: &[Laid] = &[
    (S::Tiles, [f64::NEG_INFINITY, EVER], 3.0),
    (S::Hexagons, [1900.0, 1950.0], 4.0),
    (S::Hexagons, [1950.0, EVER], 1.0),
    (S::Checks, [1890.0, 1970.0], 3.0),
    (S::Checks, [1970.0, EVER], 0.7),
    (S::Terrazzo, [1925.0, EVER], 1.0),
    (S::Cement, [2005.0, EVER], 1.0),
];

/// How often floors in `part` of the world were laid with pressed cement, from about 1880 till
/// other tiles took over.
fn cement_share(part: WorldPart) -> f32 {
    use WorldPart as P;
    match part {
        P::Mediterranean | P::Caribbean | P::CentralAmerica | P::Andes | P::Plains => 8.0,
        P::Brazil | P::MiddleEast | P::SoutheastAsia | P::SouthIndia | P::NorthIndia => 5.0,
        P::Bengal | P::IslandSoutheastAsia | P::WestAfrica => 4.0,
        _ => 0.0,
    }
}

/// One of `from` that was laid in `year`, by its weight.
fn choose(from: impl Iterator<Item = Laid> + Clone, year: YearCe, dice: &mut Dice) -> Option<S> {
    let laid =
        from.filter(|(_, [since, until], _)| (YearCe(*since)..YearCe(*until)).contains(&year));
    let mut left = dice.roll() * laid.clone().map(|l| l.2).sum::<f32>();
    let mut last = None;
    for (surface, _, weight) in laid {
        last = Some(surface);
        left -= weight;
        if left <= 0.0 {
            break;
        }
    }
    last
}

/// The tiles that a home at `lat_lon` (degrees), in `part` of the world, is laid with in `year`.
pub(crate) fn tiling(lat_lon: [f64; 2], part: WorldPart, year: YearCe, dice: &mut Dice) -> Tiling {
    let own = local(lat_lon, part);
    // Those who paint their own buy fewer of the others'.
    let bought = if own.iter().any(painted) { 0.25 } else { 1.0 };
    let bought = FROM_THE_SOUTH
        .iter()
        .map(|&(s, years, w)| (s, years, w * bought));
    let all = own.iter().chain(WALLS_ANYWHERE).copied().chain(bought);
    let wall = choose(all, year, dice).unwrap_or(S::Tiles);
    let pale = [
        0xe9ece8, 0xbfd5d2, 0xd9c9b4, 0xa9bfcf, 0xe4d9a8, 0xc9d8b8, 0xe3c4bb,
    ];
    let pale = tint(dice.pick(&pale));
    let tone = dice.between(0.92, 1.0);
    let wall_tint = match wall {
        S::Tiles => pale,
        S::Metro => mix(tint(0xffffff), pale, dice.pick(&[0.0, 0.0, 0.8])),
        _ => [tone; 3],
    };
    let bold = !matches!(wall, S::Tiles | S::Metro | S::Mosaic);
    let floor = if bold {
        // Under a pattern the floor is plain, of a colour that goes with it.
        S::Tiles
    } else {
        let cement = (S::Cement, [1880.0, 1970.0], cement_share(part));
        let all = FLOORS_ANYWHERE.iter().copied().chain([cement]);
        choose(all, year, dice).unwrap_or(S::Tiles)
    };
    let floor_tint = match floor {
        S::Tiles if bold => tint(dice.pick(match wall {
            S::Azulejo | S::Delft => &[0x8d9aa8, 0xc9c5b8, 0x4f6480],
            S::Seventies => &[0x7a5233, 0xb98a56],
            _ => &[0xb37a58, 0xa8694c, 0xc7a77c],
        })),
        S::Tiles => shade(mix(pale, tint(0x6f7472), 0.35), 0.9),
        S::Checks => tint(dice.pick(&[0xffffff, 0xffffff, 0xe8c9b0, 0xc9dccb])),
        _ => [tone; 3],
    };
    // Whole tiles, whatever their size.
    let tile = wall.repeat_m() / 2.0;
    let high = dice.between(1.2, if bold { 1.6 } else { 2.0 });
    Tiling {
        wall: (wall, wall_tint),
        high: (high / tile).round() * tile,
        floor: (floor, floor_tint),
    }
}

/// The tiles of a place's own, which its older homes have on their parlour's walls too.
fn local([lat, lon]: [f64; 2], part: WorldPart) -> &'static [Laid] {
    let holds = |[south, north, west, east]: &[f64; 4]| {
        (*south..*north).contains(&lat) && (*west..*east).contains(&lon)
    };
    let own = POTTERS.iter().find(|(land, _)| holds(land));
    own.map_or_else(|| walls(part), |(_, tiles)| tiles)
}

/// Whether a tile has figures, which a parlour's walls are tiled for.
fn painted(laid: &Laid) -> bool {
    !matches!(laid.0, S::Metro | S::Mosaic)
}

/// The painted tiles that the lower walls of a parlour have, if any were laid there in `year`.
pub(crate) fn parlour(
    lat_lon: [f64; 2],
    part: WorldPart,
    year: YearCe,
    dice: &mut Dice,
) -> Option<S> {
    let own = local(lat_lon, part).iter().copied().filter(painted);
    choose(own, year, dice)
}

const WHITE: u32 = 0xf4f1e6;
const COBALT: u32 = 0x1d3a8c;
const WASH: u32 = 0x7d9bd0;
const SUN: u32 = 0xe3a92b;
const LEAF: u32 = 0x2f7f52;
const MANGANESE: u32 = 0x3a2a33;
const TURQUOISE: u32 = 0x2a9aa0;
const TOMATO: u32 = 0xb93a24;

/// The colour of a pattern at a place in its repeat.
type Draw = fn(f32, f32) -> Tint;

/// Whether `surface` is a plain enough pattern to be drawn half as fine as the others.
pub(crate) fn coarse(surface: Surface) -> bool {
    matches!(
        surface,
        S::Porcelain | S::Hexagons | S::Metro | S::Checks | S::Mosaic | S::Seventies | S::Terrazzo
    )
}

/// How the pattern `surface` is drawn and how many tiles its repeat is across, if it is one.
fn pattern(surface: Surface) -> Option<(Draw, f32)> {
    Some(match surface {
        Surface::Azulejo => (azulejo, 2.0),
        Surface::Tapete => (tapete, 2.0),
        Surface::Qallaline => (qallaline, 2.0),
        Surface::Iznik => (iznik, 2.0),
        Surface::Delft => (delft, 2.0),
        Surface::Talavera => (talavera, 2.0),
        Surface::Cement => (cement, 2.0),
        Surface::Seventies => (seventies, 2.0),
        // These draw their own joints.
        Surface::Zellige => (zellige, 0.0),
        Surface::Hexagons => (hexagons, 0.0),
        Surface::Metro => (metro, 0.0),
        Surface::Checks => (checks, 4.0),
        Surface::Mosaic => (mosaic, 16.0),
        Surface::Terrazzo => (terrazzo, 0.0),
        _ => return None,
    })
}

/// The colour of `surface` at (`u`, `v`) of its repeat, glazed and jointed.
pub(crate) fn paint(surface: Surface, u: f32, v: f32) -> Option<Tint> {
    let (draw, tiles) = pattern(surface)?;
    let c = draw(u, v);
    if tiles == 0.0 {
        return Some(c);
    }
    // No two tiles come out of the kiln quite alike.
    let (x, y) = (u * tiles, v * tiles);
    let own = unit(hash3(x as u32, y as u32, 201));
    let glaze = 0.93 + 0.07 * own + 0.05 * (fbm(u, v, 6, 6, 3, 202) - 0.5);
    let wide = 0.008 * tiles;
    let edge = |t: f32| t.fract().min(1.0 - t.fract());
    let joint = ramp(0.35 * wide, wide, edge(x).min(edge(y)));
    Some(mix(tint(0xb9b6ab), shade(c, glaze), joint))
}

/// A brush over a tile: a colour that figures are laid on, one after another. Lengths are in
/// repeats.
struct Brush(Tint);

/// Half the width of a painted edge.
const SOFT: f32 = 0.0035;

impl Brush {
    fn on(ground: u32) -> Self {
        Self(tint(ground))
    }

    /// Fills where `d`, the way out of a figure, is under 0.
    fn fill(&mut self, colour: u32, d: f32) -> &mut Self {
        self.wash(colour, d, 1.0)
    }

    /// Fills with thin colour.
    fn wash(&mut self, colour: u32, d: f32, share: f32) -> &mut Self {
        self.0 = mix(self.0, tint(colour), share * (1.0 - ramp(-SOFT, SOFT, d)));
        self
    }

    /// Draws a figure's outline, `wide` across.
    fn line(&mut self, colour: u32, d: f32, wide: f32) -> &mut Self {
        self.fill(colour, d.abs() - wide / 2.0)
    }

    /// Fills a figure and draws round it.
    fn inked(&mut self, colour: u32, ink: u32, d: f32, wide: f32) -> &mut Self {
        self.fill(colour, d).line(ink, d, wide)
    }
}

/// `t` from the middle of the repeat, -0.5 to 0.5.
fn off(t: f32) -> f32 {
    t.rem_euclid(1.0) - 0.5
}

/// The way and the turn from the middle.
fn round(x: f32, y: f32) -> (f32, f32) {
    (x.hypot(y), y.atan2(x))
}

/// Out of a flower of `n` round petals from `r - deep` to `r + deep`, turned by `turn`.
fn petals(x: f32, y: f32, n: f32, r: f32, deep: f32, turn: f32) -> f32 {
    let (d, a) = round(x, y);
    let lobe = (n * (a - turn) / 2.0).cos().abs();
    d - (r - deep + 2.0 * deep * lobe.sqrt())
}

/// Out of an oval `long` by `wide` about (`cx`, `cy`), lying along `turn`.
fn oval(x: f32, y: f32, [cx, cy]: [f32; 2], [long, wide]: [f32; 2], turn: f32) -> f32 {
    let (s, c) = turn.sin_cos();
    let (p, q) = ((x - cx) * c + (y - cy) * s, (y - cy) * c - (x - cx) * s);
    ((p / long).hypot(q / wide) - 1.0) * wide
}

/// Out of a leaf pointed at both ends, of half length `long` and half width `wide`.
fn leaf(x: f32, y: f32, [cx, cy]: [f32; 2], [long, wide]: [f32; 2], turn: f32) -> f32 {
    let (s, c) = turn.sin_cos();
    let (p, q) = ((x - cx) * c + (y - cy) * s, (y - cy) * c - (x - cx) * s);
    let along = (p.abs() / long).min(1.2);
    q.abs() - wide * (1.0 - along * along)
}

/// Out of an eight-pointed star of two squares, half as wide as `half`.
fn star(x: f32, y: f32, half: f32) -> f32 {
    let (x, y) = (x.abs(), y.abs());
    let square = x.max(y) - half;
    let diamond = (x + y) * std::f32::consts::FRAC_1_SQRT_2 - half;
    square.min(diamond)
}

/// A point turned into the first of `n` like parts round the middle, along +x.
fn fold(x: f32, y: f32, n: f32) -> (f32, f32) {
    let (d, a) = round(x, y);
    let part = TAU / n;
    let a = (a + part / 2.0).rem_euclid(part) - part / 2.0;
    (d * a.cos(), d * a.sin())
}

/// Portugal's blue and white: a flower where four tiles meet, in a frame of scrolls.
fn azulejo(u: f32, v: f32) -> Tint {
    let mut b = Brush::on(WHITE);
    let (x, y) = (off(u), off(v));
    let (cx, cy) = (off(u + 0.5), off(v + 0.5));
    // The frame: a ribbon that runs in and out round the flower.
    let frame = petals(x, y, 8.0, 0.355, 0.04, 0.0);
    b.wash(WASH, frame.abs() - 0.026, 0.55);
    b.line(COBALT, frame.abs() - 0.026, 0.009);
    // Leaves along the ways between, four scrolls to each.
    let (p, q) = fold(x, y, 4.0);
    b.inked(
        WASH,
        COBALT,
        leaf(p, q, [0.255, 0.0], [0.05, 0.02], 0.0),
        0.008,
    );
    let (p, q) = fold(cx, cy, 4.0);
    for side in [-1.0, 1.0] {
        let d = leaf(p, q * side, [0.175, 0.052], [0.075, 0.022], 0.55);
        b.inked(COBALT, COBALT, d, 0.006);
        let curl = round(p - 0.235, q * side - 0.028).0;
        b.line(COBALT, curl - 0.017, 0.009);
    }
    // The flower.
    b.inked(WHITE, COBALT, petals(x, y, 8.0, 0.18, 0.026, 0.0), 0.011);
    b.wash(WASH, petals(x, y, 8.0, 0.145, 0.024, 0.0), 0.9);
    let (p, q) = fold(x, y, 8.0);
    b.fill(COBALT, leaf(p, q, [0.1, 0.0], [0.05, 0.013], 0.0));
    let heart = round(x, y).0;
    b.inked(WHITE, COBALT, heart - 0.042, 0.011);
    b.fill(COBALT, heart - 0.017);
    // The small one between its fellows.
    b.inked(COBALT, COBALT, petals(cx, cy, 4.0, 0.1, 0.03, 0.0), 0.006);
    b.fill(WASH, petals(cx, cy, 4.0, 0.068, 0.02, 0.0));
    b.fill(WHITE, round(cx, cy).0 - 0.022);
    b.0
}

/// The carpet tiles of Portugal's 17th century, blue and yellow.
fn tapete(u: f32, v: f32) -> Tint {
    let mut b = Brush::on(WHITE);
    let (x, y) = (off(u), off(v));
    let (cx, cy) = (off(u + 0.5), off(v + 0.5));
    // A lattice of yellow bands, edged in blue.
    let lattice = (x.abs() + y.abs() - 0.5).abs() * std::f32::consts::FRAC_1_SQRT_2;
    let wave = lattice - 0.03 - 0.008 * (TAU * 8.0 * (x.abs() - y.abs())).cos();
    b.inked(SUN, COBALT, wave, 0.011);
    for (x, y, n) in [(x, y, 8.0), (cx, cy, 4.0)] {
        let (p, q) = fold(x, y, 4.0);
        // Four blue leaves, with yellow buds between them.
        b.inked(
            WASH,
            COBALT,
            leaf(p, q, [0.185, 0.0], [0.085, 0.034], 0.0),
            0.01,
        );
        b.fill(COBALT, leaf(p, q, [0.18, 0.0], [0.055, 0.009], 0.0));
        let (p, q) = {
            let (s, c) = FRAC_PI_4.sin_cos();
            fold(x * c - y * s, x * s + y * c, 4.0)
        };
        b.inked(
            SUN,
            COBALT,
            oval(p, q, [0.15, 0.0], [0.028, 0.018], 0.0),
            0.008,
        );
        b.inked(COBALT, COBALT, petals(x, y, n, 0.085, 0.02, 0.0), 0.006);
        b.fill(WHITE, petals(x, y, n, 0.06, 0.014, 0.0));
        b.inked(SUN, COBALT, round(x, y).0 - 0.028, 0.008);
    }
    b.0
}

/// The tiles of Qallaline, in Tunis: green, yellow and blue drawn round in brown.
fn qallaline(u: f32, v: f32) -> Tint {
    let mut b = Brush::on(WHITE);
    let (x, y) = (off(u), off(v));
    let (cx, cy) = (off(u + 0.5), off(v + 0.5));
    const INK: u32 = MANGANESE;
    // A star of green round the middle, points to the tiles' edges.
    b.inked(LEAF, INK, star(x, y, 0.27), 0.012);
    b.inked(WHITE, INK, star(x, y, 0.222), 0.009);
    let (p, q) = fold(x, y, 8.0);
    b.inked(
        COBALT,
        INK,
        leaf(p, q, [0.158, 0.0], [0.062, 0.028], 0.0),
        0.008,
    );
    b.fill(WASH, leaf(p, q, [0.165, 0.0], [0.03, 0.009], 0.0));
    b.inked(SUN, INK, petals(x, y, 8.0, 0.09, 0.016, 0.0), 0.009);
    b.inked(LEAF, INK, round(x, y).0 - 0.04, 0.008);
    b.fill(SUN, round(x, y).0 - 0.016);
    // Blue buds in the star's notches.
    let (p, q) = {
        let (s, c) = (PI / 8.0).sin_cos();
        fold(x * c - y * s, x * s + y * c, 8.0)
    };
    b.inked(
        COBALT,
        INK,
        oval(p, q, [0.335, 0.0], [0.03, 0.02], 0.0),
        0.007,
    );
    // Yellow tulips out of its corners, on stems with blue leaves.
    let (p, q) = fold(cx, cy, 4.0);
    b.inked(SUN, INK, oval(p, q, [0.17, 0.0], [0.06, 0.034], 0.0), 0.009);
    b.fill(TOMATO, leaf(p, q, [0.175, 0.0], [0.04, 0.012], 0.0));
    let turned = (cx + cy, cy - cx);
    let half = std::f32::consts::FRAC_1_SQRT_2;
    let (p, q) = fold(turned.0 * half, turned.1 * half, 4.0);
    for side in [-1.0, 1.0] {
        let d = leaf(p, q * side, [0.15, 0.028], [0.06, 0.017], 0.35);
        b.inked(LEAF, INK, d, 0.007);
    }
    b.inked(COBALT, INK, petals(cx, cy, 8.0, 0.09, 0.014, 0.0), 0.009);
    b.fill(WHITE, petals(cx, cy, 8.0, 0.06, 0.01, 0.0));
    b.inked(SUN, INK, round(cx, cy).0 - 0.03, 0.007);
    b.0
}

/// Morocco's cut tiles: eight-pointed stars, and the crosses between them.
fn zellige(u: f32, v: f32) -> Tint {
    const PLASTER: u32 = 0xe4dcc6;
    let (x, y) = (u * 2.0, v * 2.0);
    let (i, j) = (x as u32 % 2, y as u32 % 2);
    let (p, q) = (off(x), off(y));
    // Each piece is cut and glazed by itself.
    let own = |k: u32| 0.84 + 0.24 * unit(hash3(i * 7 + k, j * 5 + k, 211));
    let half = 0.353;
    let d = star(p, q, half);
    // The crosses, one round each corner.
    let (ci, cj) = ((x + 0.5) as u32 % 2, (y + 0.5) as u32 % 2);
    let cross = if (ci + cj).is_multiple_of(2) {
        0x1f6f55
    } else {
        0x27508f
    };
    let cut = |t: f32| 0.84 + 0.24 * unit(hash3(ci, cj, 212 + (t > 0.0) as u32));
    let mut b = Brush(shade(tint(cross), cut(off(x + 0.5) * off(y + 0.5))));
    let core = star(off(x + 0.5), off(y + 0.5), 0.07);
    b.fill(PLASTER, core).fill(SUN, core + 0.02);
    // The star, one within another.
    let turn = round(p, q).1;
    let ray = ((turn + PI) / TAU * 8.0) as u32;
    b.fill(PLASTER, d - 0.012);
    let rings = [
        (0.012, 0x23201f),
        (0.075, WHITE),
        (0.13, 0xb9772a),
        (0.2, 0x1f6f55),
    ];
    for (k, (at, c)) in rings.into_iter().enumerate() {
        b.fill(PLASTER, star(p, q, half - at + 0.009));
        let c = shade(tint(c), own(ray * 11 + k as u32));
        b.0 = mix(
            b.0,
            c,
            1.0 - ramp(-0.006, 0.006, star(p, q, half - at - 0.003)),
        );
    }
    b.fill(PLASTER, star(p, q, 0.075))
        .fill(SUN, star(p, q, 0.062));
    shade(b.0, 0.96 + 0.1 * (fbm(u, v, 9, 9, 3, 213) - 0.5))
}

/// Iznik's: turquoise scrolls, red carnations and blue leaves on white.
fn iznik(u: f32, v: f32) -> Tint {
    let mut b = Brush::on(WHITE);
    const INK: u32 = 0x1c2c5e;
    // Two bands that swing apart and together, so that each pair holds a flower.
    let swing = 0.21 * (TAU * v).cos();
    for side in [-1.0, 1.0] {
        let d = off(u + 0.5 - side * (0.25 + 0.9 * swing)).abs() - 0.022;
        b.inked(TURQUOISE, INK, d, 0.009);
    }
    for (x, y) in [(off(u), off(v)), (off(u + 0.5), off(v + 0.5))] {
        // Half as big again as its measures here.
        let (x, y) = (x / 1.5, y / 1.5);
        // A carnation, its fan ragged at the edge.
        let d = round(x, y - 0.03).0;
        let fan = (-(y - 0.03)).atan2(x) - PI / 2.0;
        let edge = 0.135 + 0.012 * (fan * 14.0).cos();
        let within = (fan.abs() - 0.95) * d;
        b.inked(TOMATO, INK, (d - edge).max(within), 0.008);
        b.wash(
            WHITE,
            ((fan * 7.0).sin().abs() - 0.16) * 0.05 + (0.05 - d).max(d - 0.105),
            0.85,
        );
        b.inked(
            LEAF,
            INK,
            oval(x, y, [0.0, 0.035], [0.03, 0.022], PI / 2.0),
            0.007,
        );
        b.line(LEAF, (x.abs()).max((y - 0.12).abs() - 0.07), 0.012);
        for side in [-1.0, 1.0] {
            let d = leaf(x * side, y, [0.06, 0.12], [0.068, 0.018], -0.85);
            b.inked(COBALT, INK, d, 0.006);
        }
    }
    b.0
}

/// Holland's: a small figure in blue on each white tile, and a flourish in its corners.
fn delft(u: f32, v: f32) -> Tint {
    let mut b = Brush::on(0xf1f0e8);
    let (i, j) = ((u * 2.0) as u32, (v * 2.0) as u32);
    let (x, y) = (off(u * 2.0), off(v * 2.0));
    const INK: u32 = 0x2c478f;
    // An ox's head, as the painters called it, in each corner.
    let (p, q) = (0.5 - x.abs(), 0.5 - y.abs());
    let (p, q) = ((p + q) * 0.707, (p - q) * 0.707);
    b.fill(INK, leaf(p, q, [0.085, 0.0], [0.07, 0.022], 0.0));
    for side in [-1.0, 1.0] {
        b.fill(INK, leaf(p, q * side, [0.075, 0.06], [0.055, 0.013], 0.9));
        b.line(INK, round(p - 0.115, q * side - 0.075).0 - 0.018, 0.013);
    }
    // The ground it stands on.
    let ground = (y - 0.17 - 0.012 * (x * 40.0).sin()).abs() - 0.006;
    b.wash(INK, ground.max(x.abs() - 0.2), 0.8);
    match (i + 2 * j) % 4 {
        0 => {
            // A boat under sail.
            let hull = (y - 0.12)
                .abs()
                .max(x.abs() - 0.15 + 0.6 * (y - 0.1).max(0.0));
            b.fill(INK, hull - 0.03);
            b.fill(INK, x.abs().max((y + 0.06).abs() - 0.15) - 0.006);
            let sail = |s: f32, w: f32| {
                (x * s - w * (y + 0.2) / 0.26)
                    .max(0.012 - x * s)
                    .max(y - 0.06)
            };
            b.wash(WASH, sail(1.0, 0.14), 0.9);
            b.line(INK, sail(1.0, 0.14), 0.009);
            b.line(INK, sail(-1.0, 0.1), 0.009);
        }
        1 => {
            // A windmill.
            let tower = (x.abs() - 0.035 - 0.12 * (y + 0.03))
                .max(-0.06 - y)
                .max(y - 0.16);
            b.wash(WASH, tower, 0.9).line(INK, tower, 0.01);
            b.fill(INK, (x.abs()).max((y - 0.12).abs() - 0.02) - 0.016);
            let (p, q) = (x * 0.87 - (y + 0.07) * 0.5, x * 0.5 + (y + 0.07) * 0.87);
            let (p, q) = fold(p, q, 4.0);
            b.fill(INK, q.abs().max((p - 0.09).abs() - 0.09) - 0.004);
            let cloth = (q - 0.02).abs().max((p - 0.12).abs() - 0.04) - 0.013;
            b.wash(WASH, cloth, 0.9).line(INK, cloth, 0.006);
        }
        2 => {
            // A tulip.
            b.fill(INK, x.abs().max((y - 0.08).abs() - 0.09) - 0.006);
            for side in [-1.0, 1.0] {
                let d = leaf(x * side, y, [0.06, 0.09], [0.085, 0.02], -0.9);
                b.wash(WASH, d, 0.9).line(INK, d, 0.008);
                let d = leaf(x * side, y, [0.028, -0.07], [0.085, 0.034], -1.25);
                b.wash(WASH, d, 0.7).line(INK, d, 0.01);
            }
            b.wash(INK, leaf(x, y, [0.0, -0.06], [0.08, 0.024], PI / 2.0), 0.9);
        }
        _ => {
            // A bird on a twig.
            let body = oval(x, y, [0.0, 0.0], [0.1, 0.048], 0.35);
            let head = round(x + 0.09, y + 0.06).0 - 0.034;
            let tail = leaf(x, y, [0.12, 0.05], [0.08, 0.018], 0.45);
            for d in [tail, body, head] {
                b.wash(WASH, d, 0.9).line(INK, d, 0.01);
            }
            b.fill(INK, leaf(x, y, [0.03, 0.0], [0.07, 0.02], 0.45));
            b.fill(INK, round(x + 0.097, y + 0.065).0 - 0.006);
            b.fill(INK, leaf(x, y, [-0.135, -0.052], [0.022, 0.007], -0.2));
            b.fill(INK, (x + 0.01).abs().max((y - 0.1).abs() - 0.06) - 0.003);
        }
    }
    b.0
}

/// Puebla's, in Mexico: big bright flowers.
fn talavera(u: f32, v: f32) -> Tint {
    let mut b = Brush::on(0xf6efd9);
    let (x, y) = (off(u), off(v));
    let (cx, cy) = (off(u + 0.5), off(v + 0.5));
    const ORANGE: u32 = 0xd4682a;
    let (p, q) = fold(x, y, 4.0);
    for side in [-1.0, 1.0] {
        let d = leaf(p, q * side, [0.33, 0.075], [0.09, 0.03], 0.5);
        b.inked(LEAF, COBALT, d, 0.008);
    }
    b.inked(COBALT, COBALT, petals(x, y, 8.0, 0.24, 0.036, 0.0), 0.01);
    b.fill(SUN, petals(x, y, 8.0, 0.195, 0.032, 0.0));
    let (p, q) = fold(x, y, 8.0);
    b.fill(ORANGE, leaf(p, q, [0.135, 0.0], [0.065, 0.017], 0.0));
    b.inked(0xf6efd9, COBALT, round(x, y).0 - 0.07, 0.012);
    b.fill(ORANGE, round(x, y).0 - 0.034);
    let (p, q) = fold(cx, cy, 4.0);
    b.inked(
        SUN,
        COBALT,
        oval(p, q, [0.22, 0.0], [0.034, 0.024], 0.0),
        0.008,
    );
    let ring = petals(cx, cy, 4.0, 0.15, 0.03, FRAC_PI_4);
    b.inked(ORANGE, COBALT, ring, 0.011);
    b.inked(
        0xf6efd9,
        COBALT,
        petals(cx, cy, 4.0, 0.1, 0.024, FRAC_PI_4),
        0.008,
    );
    b.fill(COBALT, petals(cx, cy, 4.0, 0.055, 0.014, FRAC_PI_4));
    b.0
}

/// Cement tiles pressed with pigment, as floors were laid from Barcelona to Havana and Hanoi.
fn cement(u: f32, v: f32) -> Tint {
    const CREAM: u32 = 0xddd2b8;
    const RUST: u32 = 0x9a4a37;
    const SAGE: u32 = 0x7d8f7c;
    const SLATE: u32 = 0x4a5358;
    let mut b = Brush::on(CREAM);
    let (x, y) = (off(u), off(v));
    let (cx, cy) = (off(u + 0.5), off(v + 0.5));
    // Rings that lock round the four corners.
    let ring = round(cx, cy).0;
    b.fill(SAGE, (ring - 0.3).abs() - 0.055);
    b.line(SLATE, (ring - 0.3).abs() - 0.055, 0.012);
    let (p, q) = fold(cx, cy, 8.0);
    b.fill(RUST, leaf(p, q, [0.14, 0.0], [0.09, 0.034], 0.0));
    b.fill(CREAM, leaf(p, q, [0.15, 0.0], [0.05, 0.01], 0.0));
    b.fill(SLATE, round(cx, cy).0 - 0.05);
    b.fill(CREAM, round(cx, cy).0 - 0.022);
    let far = star(x, y, 0.13);
    b.fill(CREAM, far - 0.014);
    b.fill(SLATE, far);
    b.fill(CREAM, star(x, y, 0.1));
    b.fill(RUST, petals(x, y, 4.0, 0.068, 0.022, 0.0));
    b.fill(CREAM, round(x, y).0 - 0.018);
    // Matt, and worn a little.
    shade(b.0, 0.94 + 0.16 * (fbm(u, v, 8, 8, 4, 221) - 0.5))
}

/// The browns and oranges of about 1970.
fn seventies(u: f32, v: f32) -> Tint {
    const CREAM: u32 = 0xeddcb4;
    const BROWN: u32 = 0x6b3d1f;
    const ORANGE: u32 = 0xd8742a;
    let mut b = Brush::on(CREAM);
    for (x, y, out, within) in [
        (off(u), off(v), BROWN, ORANGE),
        (off(u + 0.5), off(v + 0.5), ORANGE, BROWN),
    ] {
        b.fill(out, petals(x, y, 6.0, 0.29, 0.045, 0.0));
        b.fill(CREAM, petals(x, y, 6.0, 0.235, 0.036, 0.0));
        b.fill(within, petals(x, y, 6.0, 0.18, 0.028, 0.0));
        b.fill(0xe9b04a, petals(x, y, 6.0, 0.115, 0.018, 0.0));
        b.fill(CREAM, round(x, y).0 - 0.05);
        b.fill(out, round(x, y).0 - 0.028);
    }
    b.0
}

/// Small white hexagons, a black flower here and there among them.
fn hexagons(u: f32, v: f32) -> Tint {
    // Rows of ten, each half a tile on from the last: twelve rows, a little squat, to repeat.
    const ACROSS: f32 = 10.0;
    const ROWS: f32 = 12.0;
    let mut best = (f32::MAX, f32::MAX, [0, 0]);
    let (x, y) = (u * ACROSS, v * ROWS);
    for row in [y.floor() - 1.0, y.floor(), y.floor() + 1.0] {
        let shift = 0.5 * row.rem_euclid(2.0);
        for k in [-1.0, 0.0, 1.0] {
            let col = (x - shift).floor() + k;
            let d = (x - col - shift - 0.5).hypot((y - row - 0.5) * 0.866);
            let at = [col.rem_euclid(ACROSS) as i32, row.rem_euclid(ROWS) as i32];
            if d < best.0 {
                best = (d, best.0, at);
            } else if d < best.1 {
                best.1 = d;
            }
        }
    }
    let (near, next, [col, row]) = best;
    // The middles of the flowers, and the six about each.
    let black = [(2, 3), (7, 9)].iter().any(|&(c, r)| {
        let (dc, dr) = (col - c, row - r);
        let left = if r % 2 == 1 { 0 } else { -1 };
        (dr == 0 && dc.abs() == 1) || (dr.abs() == 1 && (dc == left || dc == left + 1))
    });
    let tone = 0.92 + 0.08 * unit(hash3(col as u32, row as u32, 231));
    let c = shade(tint(if black { 0x26282b } else { 0xf2f1ec }), tone);
    mix(tint(0x8f8d86), c, ramp(0.03, 0.13, next - near))
}

/// White tiles twice as long as high, laid as bricks are, their edges bevelled.
fn metro(u: f32, v: f32) -> Tint {
    let row = (v * 8.0).floor();
    let x = u * 4.0 + 0.5 * (row % 2.0);
    let (p, q) = (x.fract(), (v * 8.0).fract());
    let edge = (p.min(1.0 - p) * 2.0).min(q.min(1.0 - q));
    // The upper bevel takes the light and the lower one the shade.
    let bevel = 1.0 - ramp(0.13, 0.16, edge);
    let up = if q.min(1.0 - q) < p.min(1.0 - p) * 2.0 {
        q < 0.5
    } else {
        p < 0.5
    };
    let tone = 0.9 + 0.05 * unit(hash3(x as u32 % 4, row as u32, 241));
    let lit = tone + bevel * if up { 0.08 } else { -0.13 };
    mix(tint(0x8c8a83), [lit; 3], ramp(0.015, 0.05, edge))
}

/// Dark tiles and light, by turns.
fn checks(u: f32, v: f32) -> Tint {
    let dark = ((u * 4.0) as u32 + (v * 4.0) as u32).is_multiple_of(2);
    let vein = fbm(u, v, 5, 5, 4, 251);
    if dark {
        [0.035 + 0.05 * vein; 3]
    } else {
        [0.8 + 0.12 * vein; 3]
    }
}

/// Glass mosaic: small squares in a few near shades.
fn mosaic(u: f32, v: f32) -> Tint {
    let own = |seed| unit(hash3((u * 16.0) as u32, (v * 16.0) as u32, seed));
    let shades = [0xdfeeea, 0xa9d3d0, 0x6fb1b8, 0x3f8a9b, 0xc4e0dc, 0x8cc3c4];
    let c = tint(shades[(own(261) * 6.0) as usize % 6]);
    shade(c, 0.9 + 0.15 * own(262))
}

/// Chips of marble ground smooth in cement.
fn terrazzo(u: f32, v: f32) -> Tint {
    let mut c = tint(0xddd8cd);
    for (cells, seed) in [(11, 271), (23, 272)] {
        let at = timefly_texgen::worley(u, v, cells, seed);
        let own = unit(hash3(at.id, seed, 273));
        let hue = [0x8d8478, 0xb9a58a, 0x6d6f70, 0xf3efe6, 0xa96850, 0xc9c1b3];
        let chip = tint(hue[(own * 6.0) as usize % 6]);
        c = mix(
            c,
            chip,
            1.0 - ramp(0.2 + 0.15 * own, 0.27 + 0.15 * own, at.f1),
        );
    }
    shade(c, 0.97 + 0.06 * periodic_noise(u, v, 100, 100, 274))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISBON: [f64; 2] = [38.72, -9.14];
    const TUNIS: [f64; 2] = [36.8, 10.18];
    const NEW_YORK: [f64; 2] = [40.71, -74.0];

    fn laid(at: [f64; 2], part: WorldPart, year: f64) -> Vec<Tiling> {
        let one = |seed| tiling(at, part, YearCe(year), &mut Dice::new(seed * 7919u32));
        (0..400).map(one).collect()
    }

    fn share(of: &[Tiling], surface: S) -> f32 {
        let n = of.iter().filter(|t| t.wall.0 == surface).count();
        n as f32 / of.len() as f32
    }

    #[test]
    fn walls_are_tiled_as_they_are_there_and_then() {
        use WorldPart as P;
        let lisbon = laid(LISBON, P::Mediterranean, 2026.0);
        assert!(share(&lisbon, S::Azulejo) > 0.45);
        let tunis = laid(TUNIS, P::MiddleEast, 1974.0);
        assert!(share(&tunis, S::Qallaline) > 0.4);
        // A home of today may have any of them.
        let here = laid(NEW_YORK, P::NorthAmerica, 2026.0);
        for s in [S::Azulejo, S::Qallaline, S::Zellige, S::Metro, S::Tiles] {
            assert!(share(&here, s) > 0.03, "{s:?}");
        }
        assert!(share(&here, S::Tiles) < 0.4);
        // None had been copied abroad by then, and nobody laid brown flowers yet.
        let before = laid(NEW_YORK, P::NorthAmerica, 1929.0);
        for s in [S::Azulejo, S::Qallaline, S::Seventies, S::Mosaic] {
            assert_eq!(share(&before, s), 0.0, "{s:?}");
        }
    }

    #[test]
    fn a_pattern_goes_with_a_plain_floor_and_ends_on_a_whole_tile() {
        for t in laid(NEW_YORK, WorldPart::NorthAmerica, 2026.0) {
            if !matches!(t.wall.0, S::Tiles | S::Metro | S::Mosaic) {
                assert_eq!(t.floor.0, S::Tiles, "{t:?}");
            }
            let tiles = t.high / t.wall.0.repeat_m() * 2.0;
            assert!((tiles - tiles.round()).abs() < 1e-3, "{t:?}");
            assert!((1.0..2.2).contains(&t.high), "{t:?}");
        }
    }

    #[test]
    fn parlours_are_tiled_where_tiles_are_painted() {
        let mut dice = Dice::new(5);
        let mut at = |lat_lon, part, year| parlour(lat_lon, part, YearCe(year), &mut dice);
        let (south, north) = (WorldPart::Mediterranean, WorldPart::NorthAmerica);
        assert_eq!(at(LISBON, south, 1650.0), Some(S::Tapete));
        assert_eq!(at(LISBON, south, 1400.0), None);
        assert_eq!(at(NEW_YORK, north, 1929.0), None);
        assert!(at(TUNIS, WorldPart::MiddleEast, 1776.0).is_some());
    }

    /// Every pattern runs on over its own edge, and is not one flat colour.
    #[test]
    fn patterns_repeat_without_a_seam() {
        for s in S::ALL.into_iter().filter(|s| pattern(*s).is_some()) {
            let mut off = 0.0f32;
            let n = 400;
            for k in 0..n {
                let t = (k as f32 + 0.5) / n as f32;
                let at = |u, v| paint(s, u, v).unwrap();
                let step = |a: Tint, b: Tint| (0..3).map(|k| (a[k] - b[k]).abs()).sum::<f32>();
                off += step(at(1e-4, t), at(1.0 - 1e-4, t));
                off += step(at(t, 1e-4), at(t, 1.0 - 1e-4));
            }
            assert!(off / (n as f32) < 0.2, "{s:?}: {off}");
        }
    }
}
