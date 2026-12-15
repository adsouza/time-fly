//! Emit one JSON record per metro component and playable stop using the shipped game tables.
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{BufWriter, Write};
use timefly_core::deep_time::StopCatalog;
use timefly_core::geo::{EARTH_RADIUS_KM, GeoDir, geo_to_render, latlon_to_geo};
use timefly_core::landmarks;
use timefly_core::region::frame::RegionFrame;
use timefly_core::settlement::city::{footprint, ghsl, walls};
use timefly_core::settlement::{documented, recorded};

#[derive(Deserialize)]
struct Metro {
    id: String,
    search_km: f64,
    centres: Vec<Centre>,
}

#[derive(Deserialize)]
struct Centre {
    name: String,
    core: [f64; 2],
    target: [f64; 2],
    eye: [f64; 2],
    open_space: Place,
}

#[derive(Deserialize)]
struct Place {
    at: [f64; 2],
}

#[derive(Deserialize)]
struct Port {
    name: String,
    at: [f64; 2],
    era: [String; 2],
}

#[derive(Deserialize)]
struct Ports {
    ports: Vec<Port>,
}

fn dir([lat, lon]: [f64; 2]) -> GeoDir {
    latlon_to_geo(lat, lon)
}

fn km(a: GeoDir, b: GeoDir) -> f64 {
    a.0.angle_between(b.0) * EARTH_RADIUS_KM
}

// people_at owns the population and its validity window. Label the evidence behind a
// returned value, including a value held on either side of a gap too wide to interpolate.
fn evidence(city: &recorded::RecordedCity, year: f64) -> &'static str {
    let i = city.pop.partition_point(|(date, _)| *date < year);
    if city.pop.get(i).is_some_and(|(date, _)| *date == year) {
        "observation"
    } else if i == 0 {
        "modeled lead-in"
    } else if i == city.pop.len()
        || (city.pop[i].0 - city.pop[i - 1].0 > recorded::MAX_GAP_YEARS
            && !city.occupation.as_ref().is_some_and(|o| o.interpolate_gaps))
    {
        "held observation"
    } else {
        "interpolation"
    }
}

fn mask_sample(epoch: &ghsl::Epoch, point: GeoDir) -> Value {
    let mut built = Vec::new();
    let mut covered = false;
    for city in &epoch.cities {
        let centre = dir(city.at);
        let half_m = f64::from(city.half) * city.cell_m;
        if km(centre, point) * 1000.0 > half_m * std::f64::consts::SQRT_2 {
            continue;
        }
        let basis = RegionFrame {
            center: geo_to_render(centre),
        }
        .basis();
        let Some((x, z)) = basis.dir_to_local(geo_to_render(point)) else {
            continue;
        };
        let cells = city.cells();
        let index = |v: f64| (v / city.cell_m + f64::from(city.half)).floor() as i32;
        let (i, j) = (index(x), index(z));
        let side = 2 * city.half as i32;
        if (0..side).contains(&i) && (0..side).contains(&j) {
            covered = true;
            if cells[(j * side + i) as usize] > 0 {
                built.push(&city.name);
            }
        }
    }
    json!({"within_grid":covered,"built_in":built})
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A supplied fixture also requests site coordinates for aiming historical flights.
    let fixture = std::env::args_os()
        .nth(1)
        .map(std::fs::read_to_string)
        .transpose()?;
    let metros: Vec<Metro> = serde_json::from_str(
        fixture
            .as_deref()
            .unwrap_or(include_str!("../../../docs/testing/metros/approaches.json")),
    )?;
    let ports: Ports = serde_json::from_str(include_str!("../../../data/culture/ports.json"))?;
    let mut out = BufWriter::new(std::io::stdout().lock());
    for m in &metros {
        for c in &m.centres {
            let core = dir(c.core);
            let near = |point| km(core, point) <= m.search_km;
            let sites: Vec<_> = documented::shipped_sites()
                .iter()
                .filter(|s| near(s.centre))
                .collect();
            let cities: Vec<_> = recorded::shipped_cities()
                .iter()
                .filter(|s| near(s.centre))
                .collect();
            let landmarks: Vec<_> = landmarks::table::shipped()
                .entries
                .iter()
                .filter(|e| near(dir(e.anchor)))
                .collect();
            let walls: Vec<_> = walls::traced()
                .0
                .iter()
                .filter(|w| near(dir(w.at)))
                .collect();
            let ports: Vec<_> = ports.ports.iter().filter(|p| near(dir(p.at))).collect();
            for stop in StopCatalog::shipped().stops() {
                let age = stop.age;
                let year = age.calendar_year();
                let city_rows: Vec<_> = cities
                    .iter()
                    .filter_map(|city| {
                        let people = city.people_at(age)?;
                        Some(json!({
                            "name": city.name_in(year),
                            "at": [city.lat_deg, city.lon_deg],
                            "people": people.round() as u64,
                            "basis": evidence(city, year),
                            "historical_fabric": footprint::eligible_record(city, people, age)
                        }))
                    })
                    .collect();
                let occupied: Vec<_> = sites
                    .iter()
                    .filter(|site| site.occupied(age))
                    .map(|site| {
                        let mut record = json!({
                            "name": site.name_at(age),
                            "area_ha": site.area_ha,
                            "pleiades": site.pleiades_id
                        });
                        if fixture.is_some() {
                            let (lat, lon) = timefly_core::geo::geo_to_latlon(site.centre);
                            record["at"] = json!([lat, lon]);
                            record["ohm"] = json!(site.ohm_id);
                        }
                        record
                    })
                    .collect();
                let active_ports: Vec<_> = ports
                    .iter()
                    .filter(|p| {
                        let [from, until] = p
                            .era
                            .each_ref()
                            .map(|v| timefly_core::maritime::parse_year(v).expect("port era"));
                        age.0 <= from.0 && age.0 >= until.0
                    })
                    .map(|p| &p.name)
                    .collect();
                let monuments: Vec<_> = landmarks
                    .iter()
                    .filter_map(|e| {
                        landmarks::standing_at(e, age).map(|s| json!([e.name, s.caption]))
                    })
                    .collect();
                let standing_walls: Vec<_> = walls
                    .iter()
                    .filter(|w| w.stands(year))
                    .map(|w| &w.id)
                    .collect();
                let mut row = json!({"metro":m.id,"centre":c.name,"age_bp":age.0,"year":year,"cities":city_rows,"sites":occupied,"ports":active_ports,"traced_walls":standing_walls,"landmarks":monuments});
                if let Some(epoch) = ghsl::epoch_for(year) {
                    let mut probes = json!({});
                    for (key, p) in [
                        ("core", c.core),
                        ("target", c.target),
                        ("eye", c.eye),
                        ("open_space", c.open_space.at),
                    ] {
                        probes[key] = mask_sample(epoch, dir(p));
                    }
                    let mut midpoints = Vec::new();
                    for other in &metros {
                        for neighbour in &other.centres {
                            let b = dir(neighbour.core);
                            let distance = km(core, b);
                            if distance > 0.01 && (m.id == other.id || distance < 65.0) {
                                let middle = GeoDir((core.0 + b.0).normalize());
                                midpoints.push(json!({"toward":neighbour.name,"mask":mask_sample(epoch,middle)}));
                            }
                        }
                    }
                    row["ghsl"] = json!({"epoch":epoch.year,"probes":probes,"midpoints":midpoints});
                }
                serde_json::to_writer(&mut out, &row)?;
                writeln!(out)?;
            }
        }
    }
    out.flush()?;
    Ok(())
}
