//! Shallow water margins in approximate lowland ranges. These are art windows,
//! not reconstructions of the exact fossil range or the date of speciation.
use super::*;
use crate::maritime::drawn::{DrawnWater, drawn_water_at};
use crate::shore_walk::{CROCODILIAN, drawn_spot, seek};
use crate::terrain::blended_height_m;

fn range(YearsBp(age): YearsBp, lat: f64, lon: f64) -> bool {
    if age <= 8e6 && (25. ..=35.5).contains(&lat) && (-98. ..=-75.).contains(&lon) {
        // Gulf and Atlantic coastal plains and lower Mississippi valley.
        return lat <= 32.5 || (-92. ..=-89.).contains(&lon) || lon > -82. + (lat - 32.5) * 1.4;
    }
    if age > 129_000. {
        return false;
    }
    if age < 100. {
        (30.3..=31.4).contains(&lat) && (118. ..=120.1).contains(&lon)
    } else {
        (29. ..=32.2).contains(&lat) && (112. ..=121.6).contains(&lon)
    }
}

// Generic Crocodylus. Allow estuaries only in the American and
// Indo-Pacific coastal ranges. The same bank test excludes open ocean.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Habitat {
    Inland,
    Coastal,
    Both,
    /// Fresh water, and the brackish water of bays and marsh creeks, off the open coast.
    Marsh,
}

fn crocodile(YearsBp(age): YearsBp, lat: f64, lon: f64) -> Option<Habitat> {
    if age > 5e6 {
        return None;
    }
    let within = |south: f64, north: f64, west: f64, east: f64| {
        (south..=north).contains(&lat) && (west..=east).contains(&lon)
    };
    // The estuarine crocodile's coasts first: Sri Lanka, the Coromandel coast and the Sundarbans
    // lie inside the mugger's India below.
    if within(-18., -10., 122., 146.)
        || within(-10., 10., 95., 155.)
        || within(5., 16., 79., 82.)
        || within(10., 22., 88., 99.)
        || within(5., 18., 117., 126.)
    {
        return Some(Habitat::Both);
    }
    if within(-26., 15., -17., 42.)
        || within(-25., -12., 43., 50.)
        || within(15., 23.5, 30., 34.)
        || within(7., 27.5, 68., 89.)
        || within(10., 20., 96., 106.)
    {
        return Some(Habitat::Inland);
    }
    if age <= 3e6 {
        if within(5., 10., -73., -62.) {
            return Some(Habitat::Inland);
        }
        if within(24.4, 26.6, -82., -80.)
            || within(17.5, 23.5, -85., -68.)
            || within(7., 22., -106., -76.)
            || within(-5., 12., -82., -75.)
            || within(9., 12., -75., -62.)
        {
            return Some(Habitat::Coastal);
        }
    }
    None
}

#[derive(Clone, Copy, PartialEq)]
enum Site {
    Bank,
    Pool,
}

fn sample(grid: &RegionGrid, p: DVec2) -> Option<(Site, f64)> {
    if blended_byte(grid, p.x, p.y, |f, i| f.surface()[i][2]) > 0.01 {
        return None;
    }
    let water = blended_water(grid, p.x, p.y);
    let (site, h) = match drawn_water_at(grid, p) {
        DrawnWater::Dry => (Site::Bank, blended_height_m(grid, p.x, p.y)),
        _ if (0.25..=1.8).contains(&water.thickness_m) => (Site::Pool, water.level_m),
        _ => return None,
    };
    (0. ..=120.).contains(&h).then_some((site, h.into()))
}

/// Whether the shore at `p` faces no open sea: along most ways out from it there is land within
/// [`FETCH_M`].
fn sheltered(grid: &RegionGrid, p: DVec2) -> bool {
    /// Waves raised over less water than this (m) leave a marsh be.
    const FETCH_M: f64 = 5_000.;
    const STEP_M: f64 = 250.;
    const WAYS: u32 = 16;
    /// A straight coast is open along eight of them.
    const OPEN_MOST: usize = 5;
    let wet = |q| drawn_water_at(grid, q) != DrawnWater::Dry;
    let steps = (FETCH_M / STEP_M) as u32;
    (0..WAYS)
        .map(|k| DVec2::from_angle(std::f64::consts::TAU * f64::from(k) / f64::from(WAYS)))
        .filter(|way| (1..=steps).all(|s| wet(p + *way * STEP_M * f64::from(s))))
        .count()
        <= OPEN_MOST
}

fn suitable(
    grid: &RegionGrid,
    p: DVec2,
    habitat: Habitat,
    ocean: &impl Fn(crate::geo::RenderDir) -> bool,
) -> bool {
    let Some((site, h)) = sample(grid, p) else {
        return false;
    };
    let basis = grid.spec.frame().basis();
    let salt = |q: DVec2| ocean(basis.local_to_dir(q.x, q.y));
    if habitat == Habitat::Inland && salt(p) {
        return false;
    }
    let brackish = |q: DVec2| !salt(q) || sheltered(grid, p);
    // Support the whole resting body. A shallow margin needs dry land nearby,
    // and a basking bank must be close to the level of the adjacent water.
    let dirs = [DVec2::X, DVec2::Y, -DVec2::X, -DVec2::Y];
    dirs.iter()
        .all(|d| sample(grid, p + 1.6 * *d).is_some_and(|(s, y)| s == site && (h - y).abs() < 0.05))
        && dirs.iter().any(|d| {
            [5., 12., 24.].into_iter().any(|r| {
                let q = p + *d * r;
                sample(grid, q).is_some_and(|(s, y)| {
                    s != site
                        && (h - y).abs() <= 1.
                        && match habitat {
                            Habitat::Inland => !salt(q),
                            Habitat::Coastal => salt(p) || salt(q),
                            Habitat::Both => true,
                            Habitat::Marsh => brackish(q),
                        }
                })
            })
        })
}

/// The crocodilians whose centres `keep` takes in `tile`, the ranges gated at the tile's middle.
pub(super) fn scan(
    grid: &RegionGrid,
    tile: TileRect,
    ocean: &impl Fn(crate::geo::RenderDir) -> bool,
    keep: &impl Fn(DVec2) -> bool,
    out: &mut Vec<Encounter>,
) {
    let age = grid.spec.snapshot.0;
    let basis = grid.spec.frame().basis();
    let mid = DVec2::from(tile.min_m) + tile.size_m / 2.;
    let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(mid.x, mid.y)));
    if age > 8e6
        || !(-26.1..35.6).contains(&lat)
        || !((-106.1..-61.9).contains(&lon)
            || (-17.1..50.1).contains(&lon)
            || (67.9..155.1).contains(&lon))
    {
        return;
    }
    const STEP: f64 = 120.;
    for cell in lattice_cells_salted(&basis, tile, STEP, SALT ^ 0xa119) {
        if seed_unit(cell.seed, 2) > cell.area_m2(STEP) / 45000. {
            continue;
        }
        let (lat, lon) = geo_to_latlon(render_to_geo(cell.dir));
        let gator = range(YearsBp(age), lat, lon);
        let croc = crocodile(YearsBp(age), lat, lon);
        if !gator && croc.is_none() {
            continue;
        }
        let Some((x, z)) = basis.dir_to_local(cell.dir) else {
            continue;
        };
        let centre = DVec2::new(x, z);
        if keep(centre) && x.abs().max(z.abs()) + 26. < grid.inner.size_m / 2. {
            // American alligators live in the brackish marshes too, but for the south of
            // Florida's, which are the crocodile's.
            let water = if lon < 0. {
                Habitat::Marsh
            } else {
                Habitat::Inland
            };
            let animal = if croc.is_some_and(|habitat| suitable(grid, centre, habitat, ocean)) {
                Animal::Crocodile
            } else if gator && suitable(grid, centre, water, ocean) {
                Animal::Alligator
            } else {
                continue;
            };
            out.push(Encounter {
                member: 0,
                animal,
                centre,
                seed: cell.seed,
            });
        }
    }
}

/// How high (m) its middle is over the ground it lies on.
const BELLY_M: f64 = 0.155;
/// How much farther (m) it lifts itself to walk.
const LIFTED_M: f64 = 0.05;

/// The way between the bank and the water from `home` ([`Encounter::walk`]).
pub(super) fn walk(
    grid: &RegionGrid,
    settings: &LodSettings,
    home: DVec2,
    clear: impl Fn(DVec2) -> bool,
) -> Option<ShoreWalk> {
    seek(home, &CROCODILIAN, |p| {
        clear(p).then(|| drawn_spot(grid, settings, p))
    })
}

/// Its pose on its walk ([`Encounter::walking_pose`]).
pub(super) fn walking(e: Encounter, walk: &ShoreWalk, t: f64) -> Pose {
    // It has been resting a while, each its own.
    let w = walk.pose(t + 0.8 * CROCODILIAN.ashore_s * seed_unit(e.seed, 4));
    let slope = -(w.up.x * w.heading.x + w.up.z * w.heading.y);
    Pose {
        position: w.at,
        heading: w.heading,
        surface: w.feet_m,
        height: BELLY_M
            + LIFTED_M * w.moving * (1. - w.afloat)
            + 0.009 * w.afloat * (TAU * t / 6.).sin(),
        pitch: slope.atan2(w.up.y),
        spray: None,
        foam: 0.,
        walk: Some(w),
    }
}

pub(super) fn place(grid: &RegionGrid, pose: &mut Pose) {
    if let Some((site, h)) = sample(grid, pose.position) {
        pose.surface = h;
        if site == Site::Bank {
            pose.height = BELLY_M;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wildlife_crocodile_ranges() {
        assert!(crocodile(YearsBp(5e6), -15., 25.) == Some(Habitat::Inland));
        assert!(crocodile(YearsBp(5e6 + 1.), -15., 25.).is_none());
        assert!(crocodile(YearsBp(0.), -12., 132.) == Some(Habitat::Both));
        assert!(crocodile(YearsBp(3e6), 25., -81.) == Some(Habitat::Coastal));
        assert!(crocodile(YearsBp(3e6 + 1.), 25., -81.).is_none());
        assert!(crocodile(YearsBp(0.), 30., 114.).is_none());
        assert!(crocodile(YearsBp(0.), -3., -60.).is_none());
    }
    #[test]
    fn wildlife_alligator_ranges() {
        assert!(range(YearsBp(8e6), 29., -82.));
        assert!(!range(YearsBp(8e6 + 1.), 29., -82.));
        assert!(range(YearsBp(0.), 30.9, 118.8));
        assert!(range(YearsBp(129_000.), 30., 114.));
        assert!(!range(YearsBp(129_001.), 30., 114.));
        assert!(!range(YearsBp(0.), 30., 114.));
        assert!(!range(YearsBp(0.), 30., 31.));
        assert!(!range(YearsBp(0.), 35., -85.));
    }

    /// Every coast and river the rows name has its crocodiles, and the places just outside them
    /// (over the sea, up in the hills, on the wrong side of an ocean) have none.
    #[test]
    fn wildlife_crocodiles_by_place() {
        let at = |lat, lon| crocodile(YearsBp(0.), lat, lon);
        for (place, lat, lon) in [
            ("Okavango", -19., 23.),
            ("Madagascar", -18., 47.),
            ("Aswan", 23., 32.8),
            ("Chambal", 26.5, 78.),
            ("Tonlé Sap", 12.8, 104.),
            ("Orinoco llanos", 7.5, -68.),
        ] {
            assert_eq!(at(lat, lon), Some(Habitat::Inland), "{place}");
        }
        for (place, lat, lon) in [
            ("Kakadu", -12.6, 132.5),
            ("Borneo", 1., 114.),
            ("Sri Lanka", 7., 80.),
            ("Sundarbans", 21.9, 89.),
            ("Palawan", 10., 118.5),
        ] {
            assert_eq!(at(lat, lon), Some(Habitat::Both), "{place}");
        }
        for (place, lat, lon) in [
            ("Everglades", 25.2, -80.9),
            ("Cuba", 22., -79.),
            ("Tárcoles", 9.8, -84.6),
            ("Guayaquil", -2.5, -79.9),
            ("Margarita", 11., -64.),
        ] {
            assert_eq!(at(lat, lon), Some(Habitat::Coastal), "{place}");
        }
        for (place, lat, lon) in [
            ("Cairo", 30., 31.2),
            ("Riyadh", 20., 46.),
            ("Tibet", 31., 85.),
            ("Yunnan", 25., 102.),
            ("Taiwan", 23.5, 121.),
            ("Tenerife", 28.3, -16.5),
            ("New Orleans", 30., -90.),
            ("Manaus", -3.1, -60.),
            ("Lima", -12., -77.),
            ("Llanos' longitude in the Atlantic", 7.5, -40.),
            ("Llanos' longitude over Patagonia", -45., -70.),
            ("Llanos mirrored east", 7.5, 60.),
            ("North Atlantic", 40., -40.),
        ] {
            assert_eq!(at(lat, lon), None, "{place}");
        }
    }

    /// The Chinese alligator of the last century keeps to the lower Yangtze; before, to the
    /// river's plain up to the middle lakes; neither anywhere else at that latitude or longitude.
    #[test]
    fn wildlife_chinese_alligators_shrank_to_the_lower_yangtze() {
        for (lat, lon, today, before) in [
            (30.9, 118.8, true, true),
            (30., 114., false, true),
            (32., 121., false, true),
            (31., 105., false, false),
            (31., 125., false, false),
            (40., 116., false, false),
            (25., 115., false, false),
        ] {
            assert_eq!(range(YearsBp(99.), lat, lon), today, "{lat} {lon} today");
            assert_eq!(range(YearsBp(100.), lat, lon), before, "{lat} {lon} before");
        }
    }
}
