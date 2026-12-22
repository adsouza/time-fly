//! Shallow water margins in approximate lowland ranges. These are art windows,
//! not reconstructions of the exact fossil range or the date of speciation.
use super::*;
use crate::maritime::drawn::{DrawnWater, drawn_water_at};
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
            let animal = if gator && suitable(grid, centre, Habitat::Inland, ocean) {
                Animal::Alligator
            } else if croc.is_some_and(|habitat| suitable(grid, centre, habitat, ocean)) {
                Animal::Crocodile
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

pub(super) fn place(grid: &RegionGrid, pose: &mut Pose) {
    if let Some((site, h)) = sample(grid, pose.position) {
        pose.surface = h;
        if site == Site::Bank {
            pose.height = 0.155;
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
