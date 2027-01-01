//! Reusable architectural components. Each solid has its own closed shell. Slight
//! embedment keeps seams hidden without sharing coplanar edges between shells.
use super::{Builder, Mesh, Openings, Part, Vec3};
use Part::{Roof, Wall};
use timefly_core::settlement::architecture::Design;

/// A dome's facets round, and the latitudes (degrees) of its rings from the base to the crown.
const DOME_SIDES: usize = 12;
const DOME_LATITUDES: [f32; 4] = [0., 32., 62., 84.];
/// An onion dome's rings: (radius as a share of its neck's, height as a share of its rise).
const ONION_PROFILE: [(f32, f32); 4] = [(1., 0.), (1.22, 0.3), (0.72, 0.7), (0., 1.)];
/// An eaves' soffit: where it meets the walls (its inner edge, a share of the eaves' width
/// across x and z; within a hall's 0.8 by 0.74 and a castle keep's storeys' 0.77), and how far
/// up the roof's first slope it rises there (a share of that slope's height, under the roof's
/// top surface at that edge).
const SOFFIT_IN: [f32; 2] = [0.76, 0.7];
const SOFFIT_RISE: f32 = 0.4;

/// A solid of an open form, for the fly's colliders ([`open_solids`]): a box in the unit
/// footprint, `half` about `centre` across x and z, between heights `y` (shares of the height),
/// turned `turn` (radians, as the mesh's `Quat::from_rotation_y`) about its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub centre: [f32; 2],
    pub half: [f32; 2],
    pub y: [f32; 2],
    pub turn: f32,
}

impl Solid {
    pub(super) const fn new(centre: [f32; 2], half: [f32; 2], y: [f32; 2]) -> Self {
        Self {
            centre,
            half,
            y,
            turn: 0.,
        }
    }
    /// Its size as [`Builder::block`] takes it.
    fn size(&self) -> [f32; 3] {
        [2. * self.half[0], self.y[1] - self.y[0], 2. * self.half[1]]
    }
}

/// The stockyard's rails' heights (their undersides), and their depth: two rails on corner
/// posts, the gap between them wide enough for the fly.
const PEN_RAILS: [f32; 2] = [0.45, 0.85];
const PEN_RAIL_H: f32 = 0.08;
/// The rails' and posts' line in from the footprint's edge, the rails' thickness and the posts'.
const PEN_SIDE: f32 = 0.48;
const PEN_RAIL: f32 = 0.008;
const PEN_POST: f32 = 0.02;

/// A filling station's solids ([`fuel`]): which is the canopy, which the kiosk.
const FUEL_CANOPY: usize = 0;
const FUEL_KIOSK: usize = 5;

/// A filling station: its canopy, the four posts under it, its kiosk behind, and two pumps.
fn fuel() -> impl Iterator<Item = Solid> {
    let canopy = Solid::new([0., 0.17], [0.45, 0.3], [0.8, 0.92]);
    let posts = [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)]
        .map(|(x, z)| Solid::new([x * 0.3, 0.17 + z * 0.17], [0.02; 2], [0., 0.81]));
    let kiosk = Solid::new([0., -0.33], [0.32, 0.15], [0., 0.62]);
    let pumps = [-0.15, 0.15].map(|x| Solid::new([x, 0.17], [0.03, 0.06], [0., 0.28]));
    std::iter::once(canopy)
        .chain(posts)
        .chain(std::iter::once(kiosk))
        .chain(pumps)
}

/// The stockyard's post-and-rail fence: its rails, then its corner posts.
fn pen() -> impl Iterator<Item = Solid> {
    let rails = PEN_RAILS.into_iter().flat_map(|y| {
        let y = [y, y + PEN_RAIL_H];
        [-PEN_SIDE, PEN_SIDE].into_iter().flat_map(move |side| {
            [
                Solid::new([0., side], [0.5, PEN_RAIL / 2.], y),
                Solid::new([side, 0.], [PEN_RAIL / 2., PEN_SIDE - 0.01], y),
            ]
        })
    });
    let posts = [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)]
        .map(|(x, z)| Solid::new([x * PEN_SIDE, z * PEN_SIDE], [PEN_POST / 2.; 2], [0., 1.]));
    rails.chain(posts)
}

/// A friary's buildings, shares of its ground and of its bell turret's height: `[x, z]`, `[wide, deep]`,
/// eaves and ridge. The preaching church along the street (`+z`) first, then the three ranges of
/// the cloister behind it, round an open garth. They overlap where they meet, so no two share an edge.
const FRIARY: [([f32; 2], [f32; 2], f32, f32); 4] = [
    ([0., 0.33], [1., 0.32], 0.46, 0.74),
    ([0., -0.4], [0.98, 0.2], 0.29, 0.44),
    ([-0.4, -0.07], [0.18, 0.52], 0.28, 0.42),
    ([0.4, -0.07], [0.18, 0.52], 0.28, 0.42),
];
/// Where its bell turret rises through the church's roof, and how wide it is.
const FRIARY_TURRET: ([f32; 2], f32) = ([0.24, 0.33], 0.1);
/// Its church door's surround, just proud of the street front. It stands in the middle, since a
/// doorway is painted near a face's middle, and is narrow enough for the gap between two windows.
const FRIARY_DOOR: Solid = Solid::new([0., 0.485], [0.03, 0.015], [0., 0.18]);

/// A Maya house's platform (a share of its height), and the house's share of the platform's side.
const MAYA_PLATFORM: f32 = 0.11;
const MAYA_HOUSE: f32 = 0.9;

/// The underside of a Maya house's thatch at its eaves (a share of its height).
fn maya_eaves() -> f32 {
    super::THATCH_EAVES + MAYA_PLATFORM - super::THATCH_THICK
}

/// A thatched house on its own low platform, its margin a step round the walls.
fn maya_house(b: &mut Builder) {
    b.block([0.; 3], [1., MAYA_PLATFORM, 1.], Wall);
    let mut house = Builder::default();
    super::gabled_into(
        &mut house,
        MAYA_PLATFORM,
        super::THATCH_EAVES + MAYA_PLATFORM,
        super::THATCH_THICK,
        Openings::Door,
        Openings::None,
        0.,
    );
    for (p, n) in house.positions.iter_mut().zip(&mut house.normals) {
        (p[0], p[2]) = (p[0] * MAYA_HOUSE, p[2] * MAYA_HOUSE);
        let [x, y, z] = *n;
        *n = Vec3::new(x / MAYA_HOUSE, y, z / MAYA_HOUSE)
            .normalize()
            .to_array();
    }
    for ((p, n), uv) in house
        .positions
        .iter()
        .zip(&house.normals)
        .zip(&mut house.uvs)
    {
        let (a, c) = super::face_axes(Vec3::from(*n));
        *uv = [p[a], p[c]];
    }
    b.append(house, 0., 0.);
}

/// The solids of a Maya range ([`maya_range`]): its platform, its rooms, the piers of the gallery
/// before them, the moulding over those, and its frieze and roof.
const MAYA_RANGE: [Solid; 9] = [
    Solid::new([0.; 2], [0.5; 2], [0., 0.12]),
    Solid::new([0., -0.08], [0.46, 0.32], [0.12, 0.58]),
    Solid::new([-0.39, 0.31], [0.06, 0.085], [0.12, 0.575]),
    Solid::new([-0.13, 0.31], [0.06, 0.085], [0.12, 0.575]),
    Solid::new([0.13, 0.31], [0.06, 0.085], [0.12, 0.575]),
    Solid::new([0.39, 0.31], [0.06, 0.085], [0.12, 0.575]),
    Solid::new([0.; 2], [0.48, 0.42], [0.56, 0.61]),
    Solid::new([0.; 2], [0.46, 0.4], [0.6, 0.96]),
    Solid::new([0.; 2], [0.48, 0.42], [0.95, 1.]),
];

/// A range of rooms in plastered masonry on its platform: doorways between piers along the front
/// (+z), a blank upper zone over the vaults, set out on a moulding.
fn maya_range(b: &mut Builder) {
    for (k, s) in MAYA_RANGE.iter().enumerate() {
        let part = if matches!(k, 6 | 8) { Roof } else { Wall };
        b.block([s.centre[0], s.y[0], s.centre[1]], s.size(), part);
    }
}

/// The solids of north China's earth house ([`earth_house`]): its rooms and their roof, the ell and
/// its roof, and the yard's two walls.
const EARTH_HOUSE: [Solid; 6] = [
    Solid::new([0., -0.2], [0.48, 0.28], [0., 0.94]),
    Solid::new([0., -0.2], [0.5, 0.3], [0.92, 1.]),
    Solid::new([0.32, 0.27], [0.16, 0.2], [0., 0.74]),
    Solid::new([0.32, 0.27], [0.18, 0.22], [0.73, 0.8]),
    Solid::new([-0.17, 0.46], [0.31, 0.025], [0., 0.5]),
    Solid::new([-0.455, 0.27], [0.025, 0.2], [0., 0.5]),
];

/// The flat-roofed and the two-storeyed houses of China's small towns.
fn small_town_house(design: Design, b: &mut Builder) {
    if design == Design::EarthHouse {
        earth_house(b);
    } else {
        shop_house(b);
    }
}

/// North China's earth house: a low range of rooms under a flat roof of beaten earth, a lower ell
/// beside the yard, and the yard's wall.
fn earth_house(b: &mut Builder) {
    let openings = [
        Openings::Windows,
        Openings::None,
        Openings::Windows,
        Openings::None,
        Openings::None,
        Openings::None,
    ];
    for (k, (s, holes)) in EARTH_HOUSE.iter().zip(openings).enumerate() {
        b.openings = holes;
        let part = if matches!(k, 1 | 3) { Roof } else { Wall };
        b.block([s.centre[0], s.y[0], s.centre[1]], s.size(), part);
    }
    b.openings = Openings::None;
}

/// A shop of a south Chinese market town: an open front behind posts under a skirt of tiles, a
/// storey of timber and plaster over it, and a gabled roof along the street (the front is +z).
fn shop_house(b: &mut Builder) {
    b.openings = Openings::Door;
    b.block([0., 0., -0.07], [0.94, 0.5, 0.8], Wall);
    b.openings = Openings::None;
    for x in [-0.44, -0.15, 0.15, 0.44] {
        b.block([x, 0., 0.43], [0.045, 0.46, 0.045], Roof);
    }
    b.hip([1., 1.], [0.92, 0.72], 0.43, 0.54, Roof);
    b.openings = Openings::TimberWall;
    b.block([0., 0.5, -0.05], [0.94, 0.3, 0.74], Wall);
    b.openings = Openings::None;
    let mut roof = Builder::default();
    roof.hip([1., 0.88], [0.98, 0.035], 0.78, 1., Roof);
    b.append(roof, 0., -0.05);
}

/// A pueblo's set-back storeys, a terraced hill, or a mound with a house on top.
fn stepped(b: &mut Builder, design: Design) {
    b.steps(
        if design == Design::Terrace { 6 } else { 3 },
        if design == Design::Mound { 0.7 } else { 1. },
        if design == Design::Terrace { 0.1 } else { 0.19 },
    );
    if design == Design::Mound {
        b.block([0., 0.69, 0.], [0.37, 0.31, 0.33], Wall);
    }
}

/// The segments of an arena's or a theatre's ring of seating, `n` of twelve round the centre.
const RING_SEGMENT: Solid = Solid::new([0., 0.367], [0.1025, 0.11], [0., 1.]);

/// The solids of a form the fly can pass into or through between its parts (a fence's rails,
/// the floor of a raised granary, a temple's colonnade, an arena's bowl), which one box over
/// its footprint would close: `None` for every other form. Together they hold everything the
/// form draws.
pub fn open_solids(design: Design) -> Option<Vec<Solid>> {
    use Design::*;
    Some(match design {
        d if super::frontier::draws(d) => super::frontier::solids(d),
        Stockyard => pen().collect(),
        FuelStation => fuel().collect(),
        Friary | Greyfriars => {
            let whole = |&([x, z], [w, d], _, ridge): &([f32; 2], [f32; 2], f32, f32)| {
                Solid::new([x, z], [0.5 * w, 0.5 * d], [0., ridge])
            };
            let mut s: Vec<_> = FRIARY.iter().map(whole).collect();
            let (at, w) = FRIARY_TURRET;
            s.push(Solid::new(at, [0.6 * w; 2], [0., 1.]));
            s.push(FRIARY_DOOR);
            s
        }
        FireStation => vec![
            Solid::new([0., 0.02], [0.5, 0.46], [0., 0.60]),
            Solid::new([0.34, -0.30], [0.13, 0.13], [0., 1.]),
        ],
        WaterTower => {
            let mut s: Vec<_> = [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)]
                .map(|(x, z)| Solid::new([x * 0.26, z * 0.26], [0.0325; 2], [0., 0.62]))
                .into();
            s.push(Solid::new([0.; 2], [0.07; 2], [0., 0.62]));
            s.push(Solid::new([0.; 2], [0.48; 2], [0.60, 1.]));
            s
        }
        RoofWaterTower => {
            let mut s: Vec<_> = [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)]
                .map(|(x, z)| Solid::new([x * 0.26, z * 0.26], [0.035; 2], [0., 0.36]))
                .into();
            s.push(Solid::new([0.; 2], [0.06; 2], [0., 0.36]));
            s.push(Solid::new([0.; 2], [0.48; 2], [0.34, 1.]));
            s
        }
        RoofBadgir => {
            let mut s = vec![
                Solid::new([0.; 2], [0.46; 2], [0., 0.62]),
                Solid::new([0.; 2], [0.44; 2], [0.59, 0.645]),
            ];
            for (x, z) in [(-0.34, -0.34), (-0.34, 0.34), (0.34, -0.34), (0.34, 0.34)] {
                s.push(Solid::new([x, z], [0.065; 2], [0.60, 0.91]));
            }
            // Crossed vertical louver baffles inside the wind gallery.
            s.push(Solid::new([0.; 2], [0.34, 0.04], [0.60, 0.91]));
            s.push(Solid::new([0.; 2], [0.04, 0.34], [0.60, 0.91]));
            // Two-tiered stepped Yazdi crown.
            s.push(Solid::new([0.; 2], [0.49; 2], [0.90, 0.955]));
            s.push(Solid::new([0.; 2], [0.43; 2], [0.95, 1.0]));
            s
        }
        Granary => {
            let mut s: Vec<_> = [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)]
                .map(|(x, z)| Solid::new([x * 0.32, z * 0.32], [0.06; 2], [0., 0.28]))
                .into();
            s.push(Solid::new([0.; 2], [0.43; 2], [0.26, 0.71]));
            s.push(Solid::new([0.; 2], [0.5; 2], [0.69, 1.]));
            s
        }
        EarthHouse => EARTH_HOUSE.to_vec(),
        MayaRange => MAYA_RANGE.to_vec(),
        // The platform, the walls and the thatch over them.
        MayaHouse => {
            let wall = (0.5 - super::ROOF_OVERHANG) * MAYA_HOUSE;
            let under = maya_eaves();
            vec![
                Solid::new([0.; 2], [0.5; 2], [0., MAYA_PLATFORM]),
                Solid::new([0.; 2], [wall; 2], [0., under]),
                Solid::new([0.; 2], [0.5 * MAYA_HOUSE; 2], [under, 1.]),
            ]
        }
        GreekTemple | Basilica => {
            let mut s = vec![
                Solid::new([0.; 2], [0.5; 2], [0., 0.1]),
                Solid::new([0.; 2], [0.275, 0.315], [0., 0.73]),
            ];
            for x in [-0.4, -0.13, 0.13, 0.4] {
                for z in [-0.41, 0.41] {
                    s.push(Solid::new([x, z], [0.05; 2], [0.09, 0.73]));
                }
            }
            // The entablature and the roof on it.
            s.push(Solid::new([0.; 2], [0.5; 2], [0.7, 1.]));
            s
        }
        Arena | Theatre => (0..if design == Arena { 12 } else { 7 })
            .map(|i| {
                let turn = std::f32::consts::TAU * i as f32 / 12.;
                let r = RING_SEGMENT.centre[1];
                Solid {
                    centre: [r * turn.sin(), r * turn.cos()],
                    turn,
                    ..RING_SEGMENT
                }
            })
            .collect(),
        _ => return None,
    })
}

impl Builder {
    fn block(&mut self, p: [f32; 3], size: [f32; 3], part: Part) {
        let [x, y, z] = p;
        let [w, h, d] = size;
        self.cuboid(
            Vec3::new(x - w / 2., y, z - d / 2.),
            Vec3::new(x + w / 2., y + h, z + d / 2.),
            part,
            Roof,
            false,
        );
    }
    fn hall(&mut self, w: f32, h: f32, d: f32) {
        self.openings = Openings::Windows;
        self.block([0.; 3], [w, h, d], Wall);
        self.openings = Openings::None;
    }
    // A rectangular hip, battered podium or tower. The second level can
    // contract by different amounts on the two axes to leave a long ridge.
    fn hip(&mut self, base: [f32; 2], top: [f32; 2], y: f32, end: f32, part: Part) {
        let ring = |[w, d]: [f32; 2], h| {
            [[w, d], [w, -d], [-w, -d], [-w, d]].map(|[x, z]| Vec3::new(x / 2., h, z / 2.))
        };
        let lo = ring(base, y);
        let hi = ring(top, end);
        self.skin(lo, hi, part);
    }
    /// A gabled roof along z from `y` to its ridge at `end`, its gables walls.
    fn gable(&mut self, [w, d]: [f32; 2], y: f32, end: f32) {
        let v = |x: f32, y: f32, z: f32| Vec3::new(x * w / 2., y, z * d / 2.);
        let (l, r) = (
            [v(-1., y, 1.), v(-1., y, -1.)],
            [v(1., y, 1.), v(1., y, -1.)],
        );
        let ridge = [v(0., end, 1.), v(0., end, -1.)];
        self.polygon(&[l[0], r[0], ridge[0]], Wall, false);
        self.polygon(&[r[1], l[1], ridge[1]], Wall, false);
        self.polygon(&[r[0], r[1], ridge[1], ridge[0]], Roof, false);
        self.polygon(&[l[1], l[0], ridge[0], ridge[1]], Roof, false);
        self.polygon(&[l[0], l[1], r[1], r[0]], Roof, false);
    }
    pub fn skin<const N: usize>(&mut self, mut lo: [Vec3; N], hi: [Vec3; N], part: Part) {
        for i in 0..N {
            let j = (i + 1) % N;
            self.polygon(&[lo[i], lo[j], hi[j], hi[i]], part, false);
        }
        lo.reverse();
        self.polygon(&lo, part, false);
        self.polygon(&hi, part, false);
    }
    #[allow(clippy::too_many_arguments)]
    fn drum(&mut self, x: f32, z: f32, y: f32, end: f32, a: f32, b: f32, part: Part) {
        let ring = |h, r: f32| {
            std::array::from_fn::<_, 8, _>(|i| {
                let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                Vec3::new(x + c * r, h, z - s * r)
            })
        };
        self.skin(ring(y, a), ring(end, b), part);
    }
    /// A round dome from `y` to `end` on a base of radius `r`: a half ellipsoid of
    /// [`DOME_SIDES`] facets, closed by a small flat crown where a lantern or finial sits.
    fn dome(&mut self, y: f32, end: f32, r: f32) {
        self.dome_of::<DOME_SIDES>(y, end, r);
    }
    /// [`Self::dome`] of `N` facets, for a small dome on a busy form.
    fn dome_of<const N: usize>(&mut self, y: f32, end: f32, r: f32) {
        let rings = DOME_LATITUDES.map(|lat: f32| {
            let (s, c) = lat.to_radians().sin_cos();
            (r * c, y + (end - y) * s)
        });
        self.revolve::<N, 4>(rings, Roof);
    }
    /// A Mughal onion dome from `y` to `end` on a neck of radius `r`: it swells past its neck,
    /// then draws in to a point.
    fn onion(&mut self, y: f32, end: f32, r: f32) {
        let rings = ONION_PROFILE.map(|(k, h)| (r * k, y + (end - y) * h));
        self.revolve::<DOME_SIDES, 4>(rings, Roof);
    }
    /// A closed solid of revolution round the y axis: `N` facets, rings of (radius, height)
    /// from the base up, a flat base and a flat top (or a point where the last radius is 0).
    fn revolve<const N: usize, const R: usize>(&mut self, rings: [(f32, f32); R], part: Part) {
        let ring = |(r, h): (f32, f32)| {
            std::array::from_fn::<_, N, _>(|i| {
                let (s, c) = (i as f32 * std::f32::consts::TAU / N as f32).sin_cos();
                Vec3::new(c * r, h, -s * r)
            })
        };
        let mut base = ring(rings[0]);
        for k in 0..R - 1 {
            let (lo, hi) = (ring(rings[k]), ring(rings[k + 1]));
            for i in 0..N {
                let j = (i + 1) % N;
                if rings[k + 1].0 == 0. {
                    self.polygon(&[lo[i], lo[j], hi[i]], part, false);
                } else {
                    self.polygon(&[lo[i], lo[j], hi[j], hi[i]], part, false);
                }
            }
        }
        base.reverse();
        self.polygon(&base, part, false);
        if rings[R - 1].0 > 0. {
            self.polygon(&ring(rings[R - 1]), part, false);
        }
    }
    /// A hipped roof on eaves `w` wide at `y`, its slope bending at a third of the way up to a
    /// ridge `ridge` long at `top`. Its underside is a soffit ([`SOFFIT_IN`], [`SOFFIT_RISE`]) of
    /// the wall's finish rising from the eaves' edge to within the walls, as rafters do, not a
    /// flat sheet of tiles over the whole footprint: from the ground that read as a dark
    /// ceiling over the street (the owner's Chengdu shot, 2026-12-15).
    fn eaves(&mut self, w: f32, y: f32, top: f32, ridge: f32) {
        let bend = y + (top - y) * 0.32;
        let ring = |[a, d]: [f32; 2], h| {
            [[a, d], [a, -d], [-a, -d], [-a, d]].map(|[x, z]| Vec3::new(x / 2., h, z / 2.))
        };
        let lo = ring([w, w], y);
        let hi = ring([w * 0.59, w * 0.48], bend);
        let inner = ring(
            [w * SOFFIT_IN[0], w * SOFFIT_IN[1]],
            y + (bend - y) * SOFFIT_RISE,
        );
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.polygon(&[lo[i], lo[j], hi[j], hi[i]], Roof, false);
            self.polygon(&[lo[i], inner[i], inner[j], lo[j]], Wall, false);
        }
        self.polygon(&hi, Roof, false);
        let mut ceiling = inner;
        ceiling.reverse();
        self.polygon(&ceiling, Wall, false);
        self.hip(
            [w * 0.61, w * 0.50],
            [ridge, 0.045],
            bend - 0.006,
            top,
            Roof,
        );
    }
    fn tiers(&mut self, n: usize, shrink: f32, roof: f32) {
        let pitch = 0.9 / n as f32;
        for i in 0..n {
            let y = pitch * i as f32;
            let w = 1. - shrink * i as f32;
            self.block([0., y, 0.], [w * 0.61, pitch * 0.67, w * 0.61], Wall);
            self.hip(
                [w, w],
                [roof * w, roof * w],
                y + pitch * 0.58,
                y + pitch * 1.025,
                Roof,
            );
        }
        self.hip([0.11; 2], [0.025; 2], 0.88, 1., Roof);
    }
    fn steps(&mut self, n: usize, height: f32, shrink: f32) {
        for i in 0..n {
            let w = 1. - i as f32 * shrink;
            self.block(
                [0., i as f32 * height / n as f32, 0.],
                [w, height / n as f32, w],
                Wall,
            );
        }
    }
    fn spire(&mut self, x: f32, z: f32, h: f32) {
        self.block([x, 0., z], [0.115, 0.79 * h, 0.115], Wall);

        let mut crown = Self::default();
        crown.hip([0.14; 2], [0.015; 2], 0.78 * h, h, Roof);
        self.append(crown, x, z);
    }
    pub(super) fn append(&mut self, other: Self, x: f32, z: f32) {
        let offset = self.positions.len() as u32;
        self.positions.extend(
            other
                .positions
                .into_iter()
                .map(|[a, b, c]| [a + x, b, c + z]),
        );
        self.normals.extend(other.normals);
        self.uvs.extend(other.uvs);
        self.colours.extend(other.colours);
        self.indices
            .extend(other.indices.into_iter().map(|i| i + offset));
    }
    fn wings(&mut self, w: f32, h: f32) {
        for x in [-0.5 + w / 2., 0.5 - w / 2.] {
            self.block([x, 0., 0.], [w, h, 1.], Wall);
        }
    }
}

/// A suburb's school (`civic`), a city's (`fabric::schools`) or a mapped one (`building_uses`).
/// Its windows are laid on the storeys of the whole height, so each eaves stands on one.
fn school(design: Design, b: &mut Builder) {
    b.openings = Openings::Classrooms;
    // A piece off the middle is made in the middle and moved, so whole classrooms fit its walls.
    let hall = |b: &mut Builder, [x, z]: [f32; 2], size: [f32; 3], openings: Openings| {
        let mut hall = Builder {
            openings,
            ..Default::default()
        };
        hall.block([0.; 3], size, Wall);
        b.append(hall, x, z);
    };
    let roof = |b: &mut Builder, [x, z]: [f32; 2], size: [f32; 2], [y, end]: [f32; 2]| {
        let mut gable = Builder::default();
        gable.gable(size, y, end);
        b.append(gable, x, z);
    };
    match design {
        Design::School => {
            // A suburb's (`civic`): an L of classrooms, two storeys along the front (+z), a
            // one-storey wing back down the left, flat roofs.
            hall(b, [0., 0.28], [1., 1., 0.44], Openings::Classrooms);
            hall(b, [-0.29, -0.19], [0.42, 0.5, 0.62], Openings::Classrooms);
            b.openings = Openings::Door;
            b.block([0.18, 0., 0.48], [0.12, 0.48, 0.04], Wall);
        }
        Design::BoardSchool => {
            // The three-storey brick school of the late 19th century: a long range under a
            // hipped roof, a gabled wing across each end, a gabled bay with the door in the
            // middle, and a ventilation cupola on the ridge.
            b.block([0., 0., 0.], [0.94, 0.5, 0.76], Wall);
            for x in [-0.385, 0.385] {
                hall(b, [x, 0.], [0.22, 0.503, 1.], Openings::Classrooms);
                roof(b, [x, 0.], [0.229, 0.996], [0.5, 0.745]);
            }
            b.block([0., 0., 0.], [0.17, 0.506, 0.9], Wall);
            roof(b, [0., 0.], [0.179, 0.896], [0.502, 0.69]);
            b.openings = Openings::None;
            b.hip([0.93, 0.8], [0.7, 0.02], 0.495, 0.7, Roof);
            b.block([0., 0.62, 0.], [0.05, 0.24, 0.11], Wall);
            b.hip([0.062, 0.136], [0.004, 0.008], 0.855, 1., Roof);
            b.openings = Openings::ShelterDoor;
            b.block([0., 0., 0.455], [0.07, 0.13, 0.03], Wall);
        }
        Design::WoodenSchool => {
            // Japan's timber school: two long storeys of windows under a hipped roof of tile, a
            // gabled porch in the middle of the front.
            hall(b, [0., -0.05], [0.98, 0.667, 0.8], Openings::Classrooms);
            b.openings = Openings::None;
            let mut hip = Builder::default();
            hip.hip([1., 0.88], [0.84, 0.02], 0.655, 1., Roof);
            b.append(hip, 0., -0.05);
            roof(b, [0., 0.415], [0.12, 0.168], [0.36, 0.53]);
            b.openings = Openings::ShelterDoor;
            b.block([0., 0., 0.405], [0.1, 0.366, 0.14], Wall);
        }
        Design::SchoolFront => {
            // A flat-roofed range with an entrance bay a little proud of each long side, as the
            // maps don't say which side it is on.
            b.block([0., 0., 0.], [1., 1., 0.95], Wall);
            for z in [-0.47, 0.47] {
                hall(b, [0., z], [0.11, 0.985, 0.06], Openings::Door);
            }
        }
        _ => b.block([0.; 3], [1.; 3], Wall),
    }
    b.openings = Openings::None;
}

/// A church part's walls, `wide` and to `top`, with tall round-headed windows.
fn church_walls(b: &mut Builder, wide: f32, top: f32) {
    b.openings = Openings::ChurchWindow;
    b.head = top;
    b.block([0.; 3], [wide, top, wide], Wall);
    b.head = 0.;
    b.openings = Openings::None;
}

/// A part of a church that is mapped in parts (`building_uses`), as high as it is mapped.
fn church_part(design: Design, b: &mut Builder) {
    match design {
        Design::ChurchWall => church_walls(b, 1., 1.),
        Design::ChurchHall => {
            church_walls(b, 0.98, 0.62);
            b.gable([1., 1.], 0.615, 1.);
        }
        Design::ChurchTower => {
            church_walls(b, 0.94, 0.68);
            b.block([0., 0.67, 0.], [1., 0.02, 1.], Wall);
            b.hip([0.88, 0.88], [0.02, 0.02], 0.685, 1., Roof);
        }
        Design::ChurchSpire => b.hip([1., 1.], [0.02, 0.02], 0., 1., Roof),
        Design::ChurchDome => {
            b.drum(0., 0., 0., 0.3, 0.5, 0.5, Wall);
            b.dome(0.29, 1., 0.5);
        }
        _ => {}
    }
}

/// A suburb's civic lot's building (`civic`): a strip mall, a school, a chapel, a filling
/// station or a hospital; or a mapped building in a cemetery or a park (`building_uses`): a tomb, or
/// a park's pavilion.
fn civic(design: Design, b: &mut Builder) {
    use Design::*;
    match design {
        // A solid wing: its balconies have meshes of their own (`balconies`).
        SlabFlats => {
            b.openings = Openings::Flats;
            let half = Vec3::new(0.5, 0., 0.5);
            b.cuboid(-half, half + Vec3::Y, Part::Wall, Part::Roof, false);
        }
        StripMall => {
            // A long low row of shops (`civic`): glazed shopfronts under a canopy along the
            // front (+z), a sign band over it, a flat roof.
            b.openings = Openings::Curtain;
            b.block([0., 0., -0.07], [1., 0.9, 0.84], Wall);
            b.openings = Openings::None;
            b.block([0., 0.58, 0.41], [1., 0.06, 0.18], Roof);
            b.block([0., 0.6, 0.48], [1., 0.4, 0.04], Roof);
        }
        Chapel => {
            // A gabled hall, its ridge along its length, a square tower and steeple at its
            // front (+z).
            b.openings = Openings::Chapel;
            b.block([0., 0., -0.08], [0.86, 0.36, 0.8], Wall);
            b.openings = Openings::None;
            let mut gable = Builder::default();
            gable.hip([0.98, 0.84], [0.02, 0.84], 0.34, 0.6, Roof);
            b.append(gable, 0., -0.08);
            b.openings = Openings::Door;
            b.block([0., 0., 0.4], [0.36, 0.68, 0.18], Wall);
            b.openings = Openings::None;
            let mut steeple = Builder::default();
            steeple.hip([0.4, 0.2], [0.02, 0.01], 0.67, 1., Roof);
            b.append(steeple, 0., 0.4);
        }
        Mausoleum => {
            // A temple-front tomb (Green-Wood's mausoleums): a stone plinth, a windowless
            // chamber, its bronze door at the front (+z) under a low pediment, the gable's
            // ridge running back from it.
            b.openings = Openings::None;
            b.block([0., 0., 0.], [1., 0.12, 1.], Wall);
            b.block([0., 0.11, -0.02], [0.86, 0.62, 0.86], Wall);
            // The shelter's doorway: a plain door with no windows beside it, and no modern
            // facade (`settlement.wesl`'s `opening`).
            b.openings = Openings::ShelterDoor;
            b.block([0., 0.11, 0.41], [0.3, 0.46, 0.04], Wall);
            b.openings = Openings::None;
            let mut gable = Builder::default();
            gable.hip([0.92, 0.94], [0.02, 0.94], 0.72, 1., Roof);
            b.append(gable, 0., -0.02);
        }
        ParkHouse => {
            // A park's pavilion (a boathouse, a comfort station, a keeper's lodge): one
            // storey of plain walls, a few windows and a door, under a hipped roof that
            // overhangs them a little.
            b.openings = Openings::Courtyard;
            b.block([0., 0., 0.], [0.9, 0.74, 0.9], Wall);
            b.openings = Openings::ShelterDoor;
            b.block([0., 0., 0.45], [0.2, 0.42, 0.03], Wall);
            b.openings = Openings::None;
            b.hip([1., 1.], [0.5, 0.02], 0.72, 1., Roof);
        }
        Helipad => {
            // A hospital's rooftop pad (`building_uses::helipad`): a dark deck, the white H
            // painted on it standing a hair proud so it reads from the air.
            b.openings = Openings::None;
            b.block([0., 0., 0.], [1., 0.8, 1.], Roof);
            b.block([-0.2, 0.8, 0.], [0.08, 0.2, 0.5], Wall);
            b.block([0.2, 0.8, 0.], [0.08, 0.2, 0.5], Wall);
            b.block([0., 0.8, 0.], [0.32, 0.2, 0.08], Wall);
        }
        School | BoardSchool | WoodenSchool | SchoolFront | SchoolWing => school(design, b),
        Hospital => {
            // A suburb's general hospital (`civic`): a long ward wing of four or five
            // storeys along the front (+z), a taller block of wards rising behind its middle,
            // flat roofs, and the entrance's canopy over the drop-off.
            b.openings = Openings::Flats;
            b.block([0., 0., 0.24], [1., 0.62, 0.36], Wall);
            b.block([0., 0., -0.2], [0.3, 1., 0.6], Wall);
            b.openings = Openings::Door;
            b.block([0., 0., 0.43], [0.16, 0.13, 0.02], Wall);
            b.openings = Openings::None;
            b.block([0., 0.14, 0.46], [0.26, 0.025, 0.08], Roof);
        }
        WardHospital => {
            // A pavilion-plan hospital of the late 19th and early 20th centuries (`fabric`):
            // ranges of brick wards round a lawn court, under hipped roofs: the front range
            // (+z) with its entrance tower in the middle, a wing down each side, the back range.
            // The ranges overlap where they meet, so no two share an edge.
            b.openings = Openings::Windows;
            let range = |b: &mut Builder, [x, z]: [f32; 2], [w, d]: [f32; 2], h: f32| {
                b.block([x, 0., z], [w, h, d], Wall);
                // The ridge runs along the range.
                let ridge = if w >= d { [w - d, 0.02] } else { [0.02, d - w] };
                let mut roof = Builder::default();
                roof.hip([w, d], ridge, h - 0.01, h + 0.11, Roof);
                b.append(roof, x, z);
            };
            range(b, [0., 0.37], [1., 0.22], 0.42);
            range(b, [-0.42, -0.03], [0.14, 0.66], 0.4);
            range(b, [0.42, -0.03], [0.14, 0.66], 0.4);
            range(b, [0., -0.41], [0.72, 0.18], 0.4);
            // The entrance tower, slender, rises well clear of the ranges' roofs (renders,
            // 2026-12-18: wider and at the ranges' height it read as a bump).
            b.openings = Openings::Door;
            b.block([0., 0., 0.44], [0.1, 0.86, 0.1], Wall);
            b.openings = Openings::None;
            let mut cap = Builder::default();
            cap.hip([0.12, 0.12], [0.01, 0.01], 0.85, 1., Roof);
            b.append(cap, 0., 0.44);
        }
        Friary | Greyfriars => {
            // Franciscan friaries (`friaries`): a long plain hall to preach in, with a small bell
            // turret and no tower, and a cloister of low ranges behind it.
            for (i, ([x, z], [w, d], eaves, ridge)) in FRIARY.into_iter().enumerate() {
                // Windows are placed by the whole form's height, the turret's, and `Windows`
                // would set them above these eaves: tall ones light the church, a low row the
                // cloister's ranges.
                b.openings = [Openings::Courtyard, Openings::Chapel][usize::from(i == 0)];
                b.block([x, 0., z], [w, eaves, d], Wall);
                let top = if w >= d { [w, 0.02] } else { [0.02, d] };
                let mut roof = Builder::default();
                roof.hip([w, d], top, eaves - 0.01, ridge, Roof);
                b.append(roof, x, z);
            }
            let ([x, z], w) = FRIARY_TURRET;
            b.openings = Openings::None;
            b.block([x, 0.6, z], [w, 0.28, w], Wall);
            let mut cap = Builder::default();
            cap.hip([1.2 * w; 2], [0.01; 2], 0.87, 1., Roof);
            b.append(cap, x, z);
            b.openings = Openings::Door;
            let [x, z] = FRIARY_DOOR.centre;
            b.block([x, 0., z], FRIARY_DOOR.size(), Wall);
        }
        FuelStation => {
            // The canopy on its posts over the pumps, the kiosk behind: an open form
            // (`open_solids`), so the fly passes under the canopy.
            for (i, s) in fuel().enumerate() {
                b.openings = if i == FUEL_KIOSK {
                    Openings::Curtain
                } else {
                    Openings::None
                };
                let part = if i == FUEL_CANOPY { Roof } else { Wall };
                b.block([s.centre[0], s.y[0], s.centre[1]], s.size(), part);
            }
            b.openings = Openings::None;
        }
        Mosque => {
            // Prayer hall under a dome, front entrance portico, twin slender minarets flanking
            // the front (+z).
            b.openings = Openings::Windows;
            b.block([0., 0., -0.05], [0.88, 0.40, 0.78], Wall);
            b.openings = Openings::Door;
            b.block([0., 0., 0.38], [0.38, 0.34, 0.14], Wall);
            b.openings = Openings::None;
            let mut dome = Builder::default();
            dome.dome_of::<8>(0.39, 0.72, 0.30);
            b.append(dome, 0., -0.05);
            for x in [-0.39, 0.39] {
                b.spire(x, 0.36, 1.0);
            }
        }
        Synagogue => {
            // Sanctuary hall under a hipped roof and central cupola, twin flanking front entry
            // pavilions and central entrance portico (+z).
            b.openings = Openings::Windows;
            b.block([0., 0., -0.03], [0.90, 0.54, 0.84], Wall);
            b.openings = Openings::None;
            let mut roof = Builder::default();
            roof.hip([0.94, 0.88], [0.56, 0.52], 0.53, 0.67, Roof);
            b.append(roof, 0., -0.03);
            let mut cupola = Builder::default();
            cupola.dome_of::<8>(0.65, 0.94, 0.25);
            b.append(cupola, 0., -0.03);
            for x in [-0.35, 0.35] {
                b.openings = Openings::Windows;
                b.block([x, 0., 0.36], [0.22, 0.76, 0.22], Wall);
                b.openings = Openings::None;
                let mut cap = Builder::default();
                cap.hip([0.24, 0.24], [0.02, 0.02], 0.75, 0.88, Roof);
                b.append(cap, x, 0.36);
            }
            b.openings = Openings::Door;
            b.block([0., 0., 0.42], [0.30, 0.44, 0.10], Wall);
            b.openings = Openings::None;
        }
        FireStation | PoliceStation => station(b, design == FireStation),
        WaterTower => {
            // Four steel legs and a central standpipe under an elevated cylindrical tank and
            // conical roof (`open_solids`).
            b.openings = Openings::None;
            for (x, z) in [(-0.26, -0.26), (-0.26, 0.26), (0.26, -0.26), (0.26, 0.26)] {
                b.block([x, 0., z], [0.065, 0.62, 0.065], Roof);
            }
            b.block([0., 0., 0.], [0.14, 0.62, 0.14], Roof);
            b.drum(0., 0., 0.60, 0.88, 0.45, 0.45, Wall);
            b.drum(0., 0., 0.87, 1.0, 0.48, 0.03, Roof);
        }
        RoofWaterTower => {
            // Wooden barrel tank on a short steel trestle and riser (`open_solids`).
            b.openings = Openings::None;
            for (x, z) in [(-0.26, -0.26), (-0.26, 0.26), (0.26, -0.26), (0.26, 0.26)] {
                b.block([x, 0., z], [0.07, 0.36, 0.07], Roof);
            }
            b.block([0., 0., 0.], [0.12, 0.36, 0.12], Roof);
            b.drum(0., 0., 0.34, 0.80, 0.44, 0.44, Wall);
            b.drum(0., 0., 0.79, 1.0, 0.48, 0.02, Roof);
        }
        RoofBadgir => {
            // Sculptural Persian windcatcher: battered mud-brick shaft, projecting brick
            // frieze collar, open four-sided vent gallery with slender corner piers and
            // crossed internal louver baffles, and a two-tiered overhanging Yazdi crown.
            b.openings = Openings::None;
            b.hip([0.92, 0.92], [0.80, 0.80], 0., 0.62, Wall);
            b.block([0., 0.59, 0.], [0.88, 0.055, 0.88], Roof);
            for (x, z) in [(-0.34, -0.34), (-0.34, 0.34), (0.34, -0.34), (0.34, 0.34)] {
                b.block([x, 0.60, z], [0.13, 0.31, 0.13], Wall);
            }
            b.block([0., 0.60, 0.], [0.68, 0.31, 0.08], Roof);
            b.block([0., 0.60, 0.], [0.08, 0.31, 0.68], Roof);
            b.block([0., 0.90, 0.], [0.98, 0.055, 0.98], Roof);
            b.block([0., 0.95, 0.], [0.86, 0.05, 0.86], Wall);
        }
        _ => church_part(design, b),
    }
}

/// Shared municipal station kit: a fire station with three apparatus bays and a hose-drying
/// tower, or the simpler two-storey police station variant without bays or tower.
fn station(b: &mut Builder, fire: bool) {
    if fire {
        b.openings = Openings::Windows;
        b.block([0., 0., -0.06], [0.94, 0.28, 0.76], Wall);
        b.openings = Openings::None;
        for x in [-0.41, -0.137, 0.137, 0.41] {
            b.block([x, 0., 0.38], [0.11, 0.28, 0.14], Wall);
        }
        b.block([0., 0., 0.335], [0.84, 0.25, 0.07], Roof);
        b.openings = Openings::Flats;
        b.block([0., 0.27, 0.02], [0.96, 0.25, 0.88], Wall);
        b.openings = Openings::None;
        b.block([0., 0.51, 0.02], [1.0, 0.04, 0.92], Roof);
        let mut roof = Builder::default();
        roof.hip([0.98, 0.90], [0.68, 0.58], 0.54, 0.60, Roof);
        b.append(roof, 0., 0.02);
        b.openings = Openings::Windows;
        b.block([0.34, 0., -0.30], [0.22, 0.90, 0.22], Wall);
        b.openings = Openings::None;
        let mut cap = Builder::default();
        cap.hip([0.26, 0.26], [0.02, 0.02], 0.89, 1.0, Roof);
        b.append(cap, 0.34, -0.30);
    } else {
        b.openings = Openings::Flats;
        b.block([0., 0., -0.03], [0.94, 0.84, 0.84], Wall);
        b.openings = Openings::None;
        b.block([0., 0.83, -0.03], [0.98, 0.06, 0.88], Roof);
        let mut roof = Builder::default();
        roof.hip([0.96, 0.86], [0.64, 0.54], 0.88, 1.0, Roof);
        b.append(roof, 0., -0.03);
        b.openings = Openings::Door;
        b.block([0., 0., 0.41], [0.32, 0.42, 0.12], Wall);
        b.openings = Openings::None;
        b.block([0., 0.41, 0.43], [0.38, 0.05, 0.14], Roof);
    }
}

/// A tiered tower's tiers, how much each shrinks and its roof (`Builder::tiers`).
fn tiers(design: Design) -> (usize, f32, f32) {
    match design {
        Design::Pagoda => (5, 0.105, 0.22),
        Design::Pavilion => (4, 0.066, 0.34),
        Design::StonePagoda => (3, 0.18, 0.47),
        _ => (6, 0.115, 0.18),
    }
}

pub fn mesh(design: Design) -> Mesh {
    use Design::*;
    let mut b = Builder::default();
    match design {
        Brownstone | MarbleRowhouse => return super::brownstone(design, false),
        TerraceHouse | ParapetHouse | GableHouse | JettyHouse | MansardHouse | TileHouse
        | ParishChurch | BayHouse | BayPair => return super::town_house(design, false),
        StripMall | Chapel | FuelStation | Mausoleum | ParkHouse | Helipad | Hospital
        | WardHospital | Friary | Greyfriars | Mosque | Synagogue | FireStation | PoliceStation
        | WaterTower | RoofWaterTower | RoofBadgir | SlabFlats | School | BoardSchool
        | WoodenSchool | SchoolFront | SchoolWing | ChurchWall | ChurchHall | ChurchTower
        | ChurchSpire | ChurchDome | Factory | Barn | Granary | Silo | Hayrick | Stockyard
        | Pagoda | Pavilion | StonePagoda | Meru | CastleKeep | Minka | Hanok | ChineseHouse
        | Shrine | TempleHall | Palace | PalaceGate | Gatehouse => mesh_part_1(design, &mut b),
        Torii | SplitGate | Stupa | Bagan | Borobudur | Khmer | Shikhara | Gopuram | Vimana
        | Pyramid | Obelisk | Stele | Pylon | Maya | Aztec | MayaHouse => {
            mesh_part_2(design, &mut b)
        }
        MayaRange | EarthHouse | ShopHouse | FalseFront | FrontierHotel | Saloon | Livery
        | HitchingRail | BallCourt | Kancha | Enclosure | Pueblo | Terrace | Mound
        | GreekTemple | Basilica | Aqueduct | Arena | Theatre => {
            mesh_part_3_classical(design, &mut b)
        }
        Pantheon | Byzantine | Ottoman | Mughal | Iwan | WindTower => {
            mesh_part_3_domed(design, &mut b)
        }
        SahelHouse | Banco | Gothic | Romanesque | Stave | TimberFrame | Turf | Longhouse
        | WoodlandHouse | Castle | EarthLodge | RoundChurch | ConicalTower | RockChurch => {
            mesh_part_4(design, &mut b)
        }
    }
    b.mesh()
}

fn mesh_part_1(design: Design, b: &mut Builder) {
    use Design::*;
    match design {
        StripMall | Chapel | FuelStation | Mausoleum | ParkHouse | Helipad | Hospital
        | WardHospital | Friary | Greyfriars | Mosque | Synagogue | FireStation | PoliceStation
        | WaterTower | RoofWaterTower | RoofBadgir | SlabFlats | School | BoardSchool
        | WoodenSchool | SchoolFront | SchoolWing | ChurchWall | ChurchHall | ChurchTower
        | ChurchSpire | ChurchDome => civic(design, b),
        Factory => {
            // Three northlight roof bays above a brick production hall. Each sloping
            // roof is a closed wedge, with a steep clerestory face along its high edge.
            b.hall(1., 0.56, 1.);
            for i in 0..3 {
                let x = -0.49 + i as f32 * 0.33;
                let end = |z| {
                    [
                        Vec3::new(x, 0.55, z),
                        Vec3::new(x + 0.32, 0.55, z),
                        Vec3::new(x + 0.32, super::FACTORY_ROOF, z),
                    ]
                };
                let [a, bottom, c] = end(-0.49);
                let [d, e, f] = end(0.49);
                b.polygon(&[c, bottom, a], Roof, false);
                b.polygon(&[d, e, f], Roof, false);
                b.polygon(&[a, bottom, e, d], Roof, false);
                b.polygon(&[c, a, d, f], Roof, false);
                b.openings = Openings::Curtain;
                b.polygon(&[bottom, c, f, e], Wall, false);
                b.openings = Openings::None;
            }
            b.drum(0.34, -0.35, 0.55, 1., 0.06, 0.045, Wall);
        }
        Barn => {
            b.block([0.; 3], [0.86, 0.61, 0.84], Wall);
            b.hip([1., 1.], [0.98, 0.035], 0.59, 1., Roof);
            b.block([0., 0., 0.43], [0.34, 0.52, 0.045], Roof);
        }
        Granary => {
            for x in [-0.32, 0.32] {
                for z in [-0.32, 0.32] {
                    b.block([x, 0., z], [0.12, 0.28, 0.12], Wall);
                }
            }
            b.block([0., 0.26, 0.], [0.86, 0.45, 0.86], Wall);
            b.hip([1., 1.], [0.52, 0.04], 0.69, 1., Roof);
        }
        Silo => {
            b.drum(0., 0., 0., 0.88, 0.48, 0.48, Wall);
            b.drum(0., 0., 0.87, 1., 0.5, 0.08, Roof);
        }
        Hayrick => {
            b.drum(0., 0., 0., 0.56, 0.42, 0.5, Roof);
            b.drum(0., 0., 0.55, 1., 0.5, 0.1, Roof);
        }
        Stockyard => {
            // An open post-and-rail fence: two rails on corner posts. Solid board walls read from
            // inside the pen as a long dark striped wall (the owner's Gulf of Fonseca shot, 1929,
            // 2026-12-08). Twelve blocks keep it within MAX_FORM_TRIANGLES.
            for s in pen() {
                b.block([s.centre[0], s.y[0], s.centre[1]], s.size(), Wall);
            }
        }
        Pagoda | Pavilion | StonePagoda | Meru => {
            let (n, shrink, roof) = tiers(design);
            b.tiers(n, shrink, roof);
        }
        CastleKeep => {
            b.hip([1.; 2], [0.83; 2], 0., 0.29, Wall);
            for (y, w) in [(0.28, 0.96), (0.51, 0.76), (0.74, 0.56)] {
                b.block([0., y, 0.], [w * 0.77, 0.16, w * 0.77], Wall);
                b.eaves(w, y + 0.13, y + 0.26, w * 0.45);
            }
        }
        Minka | Hanok | ChineseHouse | Shrine | TempleHall | Palace | PalaceGate | Gatehouse => {
            let (h, ridge) = match design {
                Minka => (0.43, 0.52),
                Hanok => (0.57, 0.68),
                ChineseHouse => (0.63, 0.77),
                Shrine => (0.48, 0.62),
                TempleHall => (0.54, 0.48),
                Palace => (0.68, 0.56),
                PalaceGate => (0.62, 0.43),
                _ => (0.55, 0.7),
            };
            if matches!(design, Gatehouse | PalaceGate) {
                b.wings(0.27, h);
            } else {
                b.hall(0.8, h, 0.74);
            }
            if matches!(design, Palace | TempleHall | PalaceGate) {
                b.eaves(1., h - 0.15, h + 0.08, 0.51);
            }
            b.eaves(
                if matches!(design, Palace | TempleHall | PalaceGate) {
                    0.84
                } else {
                    1.
                },
                h - 0.01,
                1.,
                ridge,
            );
            if design == Shrine {
                for x in [-0.37, 0.37] {
                    b.block([x, 0., 0.435], [0.065, 0.52, 0.065], Wall);
                }
            }
        }
        _ => unreachable!("routed by regional::mesh"),
    }
}

fn mesh_part_2(design: Design, b: &mut Builder) {
    use Design::*;
    match design {
        Torii => {
            for x in [-0.31, 0.31] {
                b.block([x, 0., 0.], [0.15, 0.91, 0.29], Wall);
            }
            b.block([0., 0.65, 0.], [0.89, 0.075, 0.24], Wall);
            b.hip([0.93, 0.38], [1., 0.44], 0.86, 1., Roof);
        }
        SplitGate => {
            b.wings(0.33, 0.69);
            for x in [-0.335, 0.335] {
                for (y, w) in [(0.65, 0.32), (0.77, 0.24), (0.87, 0.15)] {
                    b.block([x, y, 0.], [w, 0.13, w * 2.], Wall);
                }
            }
        }
        Stupa | Bagan | Borobudur => {
            b.steps(if design == Borobudur { 5 } else { 2 }, 0.35, 0.11);
            let y = if design == Stupa { 0.85 } else { 0.68 };
            if design == Borobudur {
                b.dome_of::<8>(0.34, y, 0.235);
            } else {
                b.dome(0.34, y, 0.39);
            }
            b.drum(0., 0., y - 0.03, 1., 0.13, 0.013, Roof);
        }
        Khmer | Shikhara | Gopuram => {
            b.steps(2, 0.24, 0.12);
            let width = if design == Gopuram { 0.8 } else { 0.53 };
            b.hip([width, 0.54], [width * 0.55, 0.26], 0.22, 0.89, Wall);
            for i in 0..4 {
                let w = 1. - i as f32 * 0.115;
                b.block(
                    [0., 0.32 + i as f32 * 0.16, 0.],
                    [(width + 0.09) * w, 0.045, 0.58 * w],
                    Roof,
                );
            }
            b.hip(
                [width * 0.65, 0.32],
                [if design == Gopuram { 0.39 } else { 0.09 }, 0.09],
                0.87,
                1.,
                Roof,
            );
            if design == Khmer {
                for x in [-0.33, 0.33] {
                    for z in [-0.33, 0.33] {
                        b.block([x, 0.2, z], [0.18, 0.37, 0.18], Wall);
                    }
                }
            }
        }
        // A square shrine on its plinth under a pyramid of storeys, each with its cornice,
        // and a domed cap with its finial (the Dravidian vimana).
        Vimana => {
            b.block([0.; 3], [0.92, 0.12, 0.92], Wall);
            b.block([0., 0.12, 0.], [0.66, 0.25, 0.66], Wall);
            // The storeys as one pyramid, each storey's cornice standing out of it.
            b.hip([0.6; 2], [0.24; 2], 0.36, 0.83, Wall);
            for i in 0..4 {
                let t = (i as f32 + 1.) / 5.;
                let w = 0.6 + (0.24 - 0.6) * t + 0.05;
                b.block([0., 0.36 + 0.47 * t - 0.01, 0.], [w, 0.025, w], Roof);
            }
            b.dome_of::<8>(0.82, 0.95, 0.13);
            b.block([0., 0.94, 0.], [0.04, 0.06, 0.04], Roof);
        }
        Pyramid => b.hip([1.; 2], [0.012; 2], 0., 1., Wall),
        Obelisk | Stele => {
            b.block([0.; 3], [0.85, 0.12, 0.85], Wall);
            b.hip([0.32; 2], [0.22; 2], 0.11, 0.92, Wall);
            b.hip(
                [0.23; 2],
                [if design == Stele { 0.17 } else { 0.01 }; 2],
                0.91,
                1.,
                Roof,
            );
        }
        Pylon => {
            b.wings(0.39, 1.);
            b.block([0., 0.52, 0.], [0.4, 0.16, 0.63], Wall);
        }
        Maya | Aztec => {
            b.steps(6, 0.76, 0.124);
            if design == Maya {
                b.block([0., 0.74, 0.], [0.31, 0.26, 0.26], Wall);
            } else {
                for x in [-0.1, 0.1] {
                    b.block([x, 0.74, 0.], [0.17, 0.26, 0.23], Wall);
                }
            }
            for i in 0..5 {
                b.block(
                    [0., 0.09 + i as f32 * 0.127, 0.435 - i as f32 * 0.064],
                    [0.18, 0.143, 0.126],
                    Roof,
                );
            }
        }
        MayaHouse => maya_house(b),
        _ => unreachable!("routed by regional::mesh"),
    }
}

fn mesh_part_3_classical(design: Design, b: &mut Builder) {
    use Design::*;
    match design {
        MayaRange => maya_range(b),
        EarthHouse | ShopHouse => small_town_house(design, b),
        FalseFront | FrontierHotel | Saloon | Livery | HitchingRail => {
            super::frontier::build(b, design);
        }
        BallCourt | Kancha | Enclosure => {
            b.wings(if design == Enclosure { 0.12 } else { 0.24 }, 1.);
            if design != BallCourt {
                b.block([0., 0., -0.38], [0.83, 0.92, 0.24], Wall);
            }
        }
        Pueblo | Terrace | Mound => stepped(b, design),
        GreekTemple | Basilica => {
            b.block([0.; 3], [1., 0.1, 1.], Wall);
            b.hall(0.55, 0.73, 0.63);
            for x in [-0.4, -0.13, 0.13, 0.4] {
                for z in [-0.41, 0.41] {
                    b.block([x, 0.09, z], [0.1, 0.64, 0.1], Wall);
                }
            }
            b.block([0., 0.7, 0.], [0.97, 0.09, 0.97], Wall);
            b.hip(
                [1.; 2],
                [if design == GreekTemple { 0.02 } else { 0.44 }, 0.995],
                0.78,
                1.,
                Roof,
            );
        }
        Aqueduct => {
            for x in [-0.435, -0.145, 0.145, 0.435] {
                b.block([x, 0., 0.], [0.13, 0.78, 0.29], Wall);
            }
            // Two voussoirs per span approximate the curved soffit.
            for [a, right, c, d] in super::arch_soffits() {
                let end = |u: Vec3, v: Vec3| [u, v, v.with_y(0.81), u.with_y(0.81)];
                b.skin(end(d, c), end(a, right), Wall);
            }
            b.block([0., 0.77, 0.], [1., 0.23, 0.36], Wall);
        }
        Arena | Theatre => {
            let n = if design == Arena { 12 } else { 7 };
            for i in 0..n {
                let angle = std::f32::consts::TAU * i as f32 / 12.;
                let mut segment = Builder::default();
                let s = RING_SEGMENT;
                segment.block([s.centre[0], s.y[0], s.centre[1]], s.size(), Wall);
                let rotation = super::Quat::from_rotation_y(angle);
                for p in segment.positions.iter_mut().chain(&mut segment.normals) {
                    *p = (rotation * Vec3::from(*p)).to_array();
                }
                for ((p, n), uv) in segment
                    .positions
                    .iter()
                    .zip(&segment.normals)
                    .zip(&mut segment.uvs)
                {
                    let (a, c) = super::face_axes(Vec3::from(*n));
                    *uv = [p[a], p[c]];
                }
                b.append(segment, 0., 0.);
            }
        }
        _ => unreachable!("routed by regional::mesh"),
    }
}

fn mesh_part_3_domed(design: Design, b: &mut Builder) {
    use Design::*;
    match design {
        Pantheon | Byzantine | Ottoman | Mughal | Iwan => {
            b.hall(0.71, 0.5, 0.69);
            if design == Mughal {
                b.onion(0.48, 1., 0.27);
            } else {
                b.dome(0.48, 1., 0.35);
            }
            if design == Iwan {
                b.wings(0.19, 0.77);
                b.block([0., 0.63, 0.39], [0.84, 0.17, 0.21], Wall);
            }
            if matches!(design, Ottoman | Mughal) {
                for x in [-0.42, 0.42] {
                    b.spire(x, 0.4, 0.99);
                    if design == Mughal {
                        b.block([x, 0., -0.4], [0.115, 0.86, 0.115], Wall);
                    }
                }
            }
            if design == Byzantine {
                for x in [-0.35, 0.35] {
                    b.drum(x, 0., 0.42, 0.72, 0.15, 0.04, Roof);
                }
            }
            if design == Pantheon {
                b.block([0., 0., 0.4], [0.62, 0.45, 0.19], Wall);
            }
        }
        WindTower => {
            // Flat-roofed mud-brick house crowned by a detailed vented badgir and low dome.
            b.hip([1.; 2], [0.94; 2], 0., 0.44, Wall);
            b.block([0.22, 0.42, 0.22], [0.32, 0.28, 0.32], Wall);
            b.block([0.22, 0.67, 0.22], [0.37, 0.04, 0.37], Roof);
            for (dx, dz) in [(-0.12, -0.12), (-0.12, 0.12), (0.12, -0.12), (0.12, 0.12)] {
                b.block([0.22 + dx, 0.69, 0.22 + dz], [0.06, 0.25, 0.06], Wall);
            }
            b.block([0.22, 0.69, 0.22], [0.24, 0.25, 0.045], Roof);
            b.block([0.22, 0.93, 0.22], [0.40, 0.07, 0.40], Roof);
            b.drum(-0.18, -0.16, 0.42, 0.56, 0.24, 0.08, Roof);
        }
        _ => unreachable!("routed by regional::mesh"),
    }
}

fn european_hall(design: Design, b: &mut Builder) {
    use Design::*;
    let h = match design {
        Gothic | Stave => 0.38,
        Romanesque => 0.46,
        TimberFrame => 0.64,
        _ => 0.41,
    };
    b.hall(0.76, h, 0.92);
    b.hip(
        [0.98, 1.],
        [0.045, 0.94],
        h - 0.015,
        if matches!(design, Gothic | Romanesque | Stave) {
            0.72
        } else {
            1.
        },
        Roof,
    );
    match design {
        Gothic => {
            for x in [-0.4, 0.4] {
                b.spire(x, 0.38, 1.);
                b.block([x, 0., 0.38], [0.18, 0.76, 0.2], Wall);
            }
            for x in [-0.404, 0.404] {
                for z in [-0.33, 0.13] {
                    b.block([x, 0., z], [0.13, 0.39, 0.1], Wall);
                }
            }
        }
        Romanesque => {
            b.block([0., 0., 0.34], [0.36, 0.81, 0.32], Wall);
            let mut cap = Builder::default();
            cap.hip([0.4, 0.32], [0.035, 0.035], 0.8, 1., Roof);
            b.append(cap, 0., 0.34);
        }
        Stave => {
            b.block([0.; 3], [0.42, 0.81, 0.49], Wall);
            b.hip([0.63; 2], [0.05, 0.41], 0.76, 1., Roof);
        }
        TimberFrame => {
            for x in [-0.35, 0., 0.35] {
                b.block([x, 0., 0.46], [0.047, 0.63, 0.04], Roof);
            }
            // A brick chimney stack through the roof beside the ridge: the hearth
            // moved from the open hall to a chimney in the 1500s and 1600s.
            b.block([0.24, 0.5, -0.1], [0.1, 0.5, 0.11], Wall);
        }
        Turf => b.wings(0.15, 0.43),
        WoodlandHouse => b.block([0., 0.55, 0.], [0.46, 0.23, 0.97], Roof),
        _ => {}
    }
}

fn mesh_part_4(design: Design, b: &mut Builder) {
    use Design::*;
    match design {
        SahelHouse | Banco => {
            b.hip([1.; 2], [0.9; 2], 0., 0.58, Wall);
            for x in [-0.36, 0., 0.36] {
                b.block(
                    [x, 0., 0.33],
                    [0.18, if x == 0. { 1. } else { 0.78 }, 0.29],
                    Wall,
                );
                if design == Banco {
                    for y in [0.34, 0.49, 0.66] {
                        b.block([x, y, 0.45], [0.045, 0.036, 0.1], Roof);
                    }
                }
            }
        }
        Gothic | Romanesque | Stave | TimberFrame | Turf | Longhouse | WoodlandHouse => {
            european_hall(design, b);
        }
        Castle => {
            b.hall(0.82, 0.64, 0.82);
            for x in [-0.36, 0.36] {
                for z in [-0.36, 0.36] {
                    b.block([x, 0., z], [0.26, 0.87, 0.26], Wall);
                    for side in [-0.09, 0.09] {
                        b.block([x + side, 0.85, z], [0.08, 0.15, 0.25], Wall);
                    }
                }
            }
        }
        EarthLodge | RoundChurch | ConicalTower => {
            let h = match design {
                RoundChurch => 0.52,
                EarthLodge => 0.24,
                _ => 0.83,
            };
            b.drum(
                0.,
                0.,
                0.,
                h,
                0.48,
                if design == ConicalTower { 0.24 } else { 0.43 },
                Wall,
            );
            if design == EarthLodge {
                b.dome(h - 0.01, 1., 0.46);
            } else {
                b.drum(
                    0.,
                    0.,
                    h - 0.01,
                    1.,
                    if design == RoundChurch { 0.5 } else { 0.245 },
                    0.05,
                    Roof,
                );
            }
        }
        RockChurch => {
            b.block([0.; 3], [1., 1., 0.38], Wall);
            b.block([0.; 3], [0.39, 0.99, 1.], Wall);
        }
        _ => unreachable!("routed by regional::mesh"),
    }
}
