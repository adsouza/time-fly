//! Every kind of building the fly can enter, over the sizes and years it is drawn at: there are
//! always two ways in or more, each is reached from each of the others by a fly that never
//! passes through anything, and what is drawn and what it meets agree.

use bevy_math::{Vec2, Vec3};
use bevy_mesh::{Mesh, VertexAttributeValues};
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::world_parts::WorldPart;
use timefly_settlement::kits::Facade;
use timefly_settlement::meshes::{MESHES, SurveyWalls, balconies, form_meshes};

use crate::build::{Hour, Inside, habits, inside};
use crate::cut::Side;
use crate::facade::{Rect, pcg};
use crate::patch::{Patch, Solid};
use crate::plan::{Site, house};
use crate::shell::{balconied, shell};
use crate::style::{Place, Warmth};

const HOUR: Hour = Hour {
    night: 0.0,
    gain: 1.0,
};
const FLY_M: f32 = 0.1;

/// A building to test: its form, size (m), facade, and where and when.
pub(crate) type Case = (&'static str, [f32; 3], Facade, Place<'static>);

fn place(kit: &'static str, form: &'static str, part: WorldPart, date: f64) -> Place<'static> {
    Place {
        kit,
        form,
        part,
        lat_lon: [48.0, 2.0],
        year: YearCe(date),
        warmth: Warmth::Mild,
        flue: None,
    }
}

/// Each form at sizes it is drawn at.
pub(crate) fn cases() -> Vec<Case> {
    use Facade::{House, Plain, Windows};
    use WorldPart as P;
    let mut out: Vec<Case> = Vec::new();
    let mut add = |form, sizes: &[[f32; 3]], facade, kit, part, year| {
        for &size in sizes {
            out.push((form, size, facade, place(kit, form, part, year)));
        }
    };
    add(
        "courtyard_house",
        &[[14.0, 3.6, 14.0], [18.0, 6.2, 16.0]],
        Plain,
        "near-east-mud-brick",
        P::MiddleEast,
        -2000.0,
    );
    add(
        "courtyard_house",
        &[[24.0, 15.0, 24.0]],
        Windows,
        "metro",
        P::NorthernEurope,
        1991.0,
    );
    add(
        "house",
        &[[7.0, 3.4, 6.0], [9.0, 5.8, 8.0]],
        Plain,
        "indus",
        P::NorthIndia,
        -2000.0,
    );
    add(
        "house",
        &[[10.0, 9.5, 9.0]],
        Windows,
        "metro-dense",
        P::SouthIndia,
        2026.0,
    );
    add(
        "low_rise",
        &[[26.0, 18.0, 14.0]],
        Windows,
        "metro",
        P::NorthAmerica,
        2026.0,
    );
    add(
        "tower",
        &[[24.0, 60.0, 24.0]],
        Facade::Glazed,
        "metro",
        P::China,
        2026.0,
    );
    add(
        "hipped_house",
        &[[10.0, 9.0, 9.0]],
        Windows,
        "venetian-plaster",
        P::Mediterranean,
        1776.0,
    );
    add(
        "gabled_house",
        &[[8.0, 6.0, 7.0], [11.0, 8.0, 9.0]],
        House,
        "modern",
        P::NorthernEurope,
        1974.0,
    );
    add(
        "thatched_house",
        &[[9.0, 6.0, 6.0], [20.0, 7.0, 7.0]],
        Plain,
        "european-timber",
        P::NorthernEurope,
        1066.0,
    );
    add(
        "porch_house",
        &[[11.0, 7.0, 10.0]],
        House,
        "metro",
        P::NorthAmerica,
        1991.0,
    );
    add(
        "veranda_house",
        &[[11.0, 6.0, 11.0]],
        Plain,
        "pacific-colonial",
        P::Australia,
        1929.0,
    );
    add(
        "stilt_house",
        &[[8.0, 7.0, 6.5]],
        Plain,
        "asian-stilts",
        P::SoutheastAsia,
        1200.0,
    );
    add(
        "plank_house",
        &[[14.0, 6.0, 12.0]],
        Plain,
        "northwest-plank",
        P::NorthAmericaFirst,
        1500.0,
    );
    add(
        "round_house",
        &[[6.0, 4.6, 6.0], [4.8, 3.8, 4.8]],
        Plain,
        "african-round-house",
        P::WestAfrica,
        1400.0,
    );
    add(
        "yurt",
        &[[6.0, 3.2, 6.0]],
        Plain,
        "steppe-yurt",
        P::Steppe,
        1250.0,
    );
    add(
        "hide_tent",
        &[[5.5, 4.2, 5.5]],
        Plain,
        "camps",
        P::FirstPeople,
        -20_000.0,
    );
    add(
        "TerraceHouse",
        &[[6.0, 12.0, 11.0]],
        Plain,
        "georgian-brick",
        P::NorthernEurope,
        1857.0,
    );
    add(
        "ParapetHouse",
        &[[6.0, 12.0, 10.0]],
        Plain,
        "georgian-brick",
        P::NorthernEurope,
        1776.0,
    );
    add(
        "MansardHouse",
        &[[12.0, 17.0, 11.0]],
        Plain,
        "european-town",
        P::NorthernEurope,
        1857.0,
    );
    add(
        "GableHouse",
        &[[6.5, 13.0, 12.0]],
        Plain,
        "canal-brick",
        P::NorthernEurope,
        1657.0,
    );
    add(
        "TileHouse",
        &[[10.0, 9.0, 10.0]],
        Plain,
        "european-town",
        P::Mediterranean,
        1776.0,
    );
    add(
        "JettyHouse",
        &[[7.0, 10.0, 10.0]],
        Plain,
        "european-town",
        P::NorthernEurope,
        1526.0,
    );
    add(
        "Brownstone",
        &[[6.0, 15.0, 22.0]],
        Plain,
        "georgian-brick",
        P::NorthAmerica,
        1929.0,
    );
    add(
        "MarbleRowhouse",
        &[[5.0, 9.0, 15.0]],
        Plain,
        "georgian-brick",
        P::NorthAmerica,
        1929.0,
    );
    add(
        "ChineseHouse",
        &[[12.0, 6.0, 8.0]],
        Plain,
        "chinese-earth-timber",
        P::China,
        1526.0,
    );
    add(
        "Hanok",
        &[[12.0, 5.5, 8.0]],
        Plain,
        "chinese-earth-timber",
        P::JapanKorea,
        1776.0,
    );
    add(
        "Minka",
        &[[14.0, 9.0, 11.0]],
        Plain,
        "japanese-timber",
        P::JapanKorea,
        1776.0,
    );
    add(
        "TimberFrame",
        &[[8.0, 6.5, 11.0]],
        Plain,
        "european-timber",
        P::NorthernEurope,
        1300.0,
    );
    add(
        "Longhouse",
        &[[7.0, 6.0, 22.0]],
        Plain,
        "european-timber",
        P::NorthernEurope,
        800.0,
    );
    add(
        "WoodlandHouse",
        &[[7.0, 6.0, 24.0]],
        Plain,
        "eastern-woodlands",
        P::NorthAmericaFirst,
        1500.0,
    );
    add(
        "WindTower",
        &[[11.0, 9.0, 11.0]],
        Plain,
        "near-east-mud-brick",
        P::MiddleEast,
        1526.0,
    );
    add(
        "SahelHouse",
        &[[13.0, 6.0, 12.0]],
        Plain,
        "african-round-house",
        P::WestAfrica,
        1526.0,
    );
    add(
        "MayaHouse",
        &[[8.0, 5.5, 7.0]],
        Plain,
        "american-adobe-stone",
        P::MesoamericaFirst,
        700.0,
    );
    add(
        "MayaRange",
        &[[16.0, 6.5, 7.0], [22.0, 7.5, 8.0]],
        Plain,
        "american-adobe-stone",
        P::MesoamericaFirst,
        700.0,
    );
    add(
        "pueblo_court",
        &[[14.0, 3.6, 14.0], [18.0, 6.2, 16.0]],
        Plain,
        "pueblo",
        P::NorthAmericaFirst,
        1300.0,
    );
    add(
        "ShopHouse",
        &[[7.0, 8.0, 12.0]],
        Plain,
        "southeast-asian-town",
        P::SoutheastAsia,
        1857.0,
    );
    out
}

pub(crate) fn made(case: &Case, seed: u32) -> Option<Inside> {
    let (form, size, facade, place) = case;
    let index = MESHES.iter().position(|m| m == form).unwrap();
    let (modern, bath) = habits(place, seed);
    let site = Site {
        shell: shell(index as u16, Vec3::from(*size))?,
        mesh: &form_meshes()[index],
        scale: Vec3::from(*size),
        seed,
        facade: *facade,
        rise_m: 0.1,
        modern,
        bath,
        clear: &|_| true,
    };
    inside(&site, place, HOUR)
}

/// The air round and in a building, in cells: whether a fly's middle can be in each.
struct Air {
    lo: Vec3,
    n: [usize; 3],
    free: Vec<bool>,
}

const CELL_M: f32 = 0.11;

impl Air {
    fn new(lo: Vec3, hi: Vec3, solids: &[&Solid]) -> Self {
        let n = ((hi - lo) / CELL_M)
            .ceil()
            .to_array()
            .map(|c| c as usize + 1);
        let mut air = Self {
            lo,
            n,
            free: vec![true; n[0] * n[1] * n[2]],
        };
        for s in solids {
            let across = s.along.abs() * s.half.x + s.along.perp().abs() * s.half.z;
            let reach = Vec3::new(across.x, s.half.y, across.y) + FLY_M;
            let from = air.cell(s.centre - reach);
            let to = air.cell(s.centre + reach);
            for x in from[0]..=to[0] {
                for y in from[1]..=to[1] {
                    for z in from[2]..=to[2] {
                        let k = air.at([x, y, z]);
                        air.free[k] &= !s.touches(air.middle([x, y, z]), FLY_M);
                    }
                }
            }
        }
        air
    }

    fn cell(&self, p: Vec3) -> [usize; 3] {
        let c = ((p - self.lo) / CELL_M).round().max(Vec3::ZERO);
        let [x, y, z] = self.n;
        [
            (c.x as usize).min(x - 1),
            (c.y as usize).min(y - 1),
            (c.z as usize).min(z - 1),
        ]
    }

    fn middle(&self, c: [usize; 3]) -> Vec3 {
        self.lo + Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32) * CELL_M
    }

    fn at(&self, c: [usize; 3]) -> usize {
        (c[0] * self.n[1] + c[1]) * self.n[2] + c[2]
    }

    /// The free cells of the `rooms` (each a rectangle and its heights) where `inside` holds.
    fn open(&self, rooms: &[(Rect, [f32; 2])], inside: impl Fn(Vec3) -> bool) -> Vec<bool> {
        let mut open = vec![false; self.free.len()];
        for (r, y) in rooms {
            let from = self.cell(Vec3::new(r.lo.x, y[0], r.lo.y) - CELL_M);
            let to = self.cell(Vec3::new(r.hi.x, y[1], r.hi.y) + CELL_M);
            for cx in from[0]..=to[0] {
                for cy in from[1]..=to[1] {
                    let h = self.middle([cx, cy, 0]).y;
                    if h <= y[0] || h >= y[1] {
                        continue;
                    }
                    for cz in from[2]..=to[2] {
                        let i = self.at([cx, cy, cz]);
                        if self.free[i] && !open[i] {
                            let p = self.middle([cx, cy, cz]);
                            open[i] = r.holds(Vec2::new(p.x, p.z)) && inside(p);
                        }
                    }
                }
            }
        }
        open
    }

    /// Every cell a fly gets to from `from` by `open` ones, which stop short of the air's edges.
    fn reached(&self, from: Vec3, open: &[bool]) -> Vec<bool> {
        let mut seen = vec![false; open.len()];
        let start = self.at(self.cell(from));
        seen[start] = true;
        let row = self.n[2];
        let layer = self.n[1] * row;
        let mut todo = vec![start];
        // A stretch of a row at a time: a fly gets from one cell of it to all.
        while let Some(i) = todo.pop() {
            let (mut lo, mut hi) = (i, i);
            while open[lo - 1] && !seen[lo - 1] {
                lo -= 1;
                seen[lo] = true;
            }
            while open[hi + 1] && !seen[hi + 1] {
                hi += 1;
                seen[hi] = true;
            }
            for beside in &[lo - row, lo + row, lo - layer, lo + layer] {
                let mut on = false;
                for j in *beside..=beside + (hi - lo) {
                    let new = open[j] && !seen[j];
                    if new && !on {
                        seen[j] = true;
                        todo.push(j);
                    }
                    on = new;
                }
            }
        }
        seen
    }
}

/// The fly goes in by one open window and gets to every other of the same home, and to none of
/// the outside but by them.
fn check(case: &Case, seed: u32, home: &Inside) -> Result<(), String> {
    let half = Vec2::new(case.1[0], case.1[2]) / 2.0;
    let top = case.1[1];
    let solids: Vec<&Solid> = home.outer.iter().chain(&home.inner).collect();
    let lo = Vec3::new(-half.x - 0.8, -0.3, -half.y - 0.8);
    let hi = Vec3::new(half.x + 0.8, top + 0.5, half.y + 0.8);
    let air = Air::new(lo, hi, &solids);
    let what = format!("{} {:?} seed {seed}", case.0, case.1);
    // Out through the wall: past its outer face the search stops.
    // A round house's walls stand within its eaves.
    let round = match case.0 {
        "round_house" => 0.8,
        "yurt" | "hide_tent" => 0.98,
        _ => f32::INFINITY,
    };
    // Before a tent's door the slope has already fallen away, so out is past the slope there.
    let tent = case.0 == "hide_tent";
    let doorstep = |p: Vec3| {
        let leans = tent && (Vec2::new(p.x, p.z) / half).length() > 1.0 - p.y / top;
        leans
            && home.ways.iter().any(|w| {
                let (a, b) = (
                    w.side.at(w.rect.lo.x, w.rect.lo.y, 0.2),
                    w.side.at(w.rect.hi.x, w.rect.hi.y, w.out + 1.0),
                );
                p.cmpgt(a.min(b) - 0.5).all() && p.cmplt(a.max(b) + 0.5).all()
            })
    };
    let indoors = |p: Vec3| (Vec2::new(p.x, p.z) / half).length() < round && !doorstep(p);
    let rooms: Vec<_> = home
        .hollow
        .iter()
        .map(|(r, y)| (r.grown(0.001), [y[0], y[1].min(top + 0.4)]))
        .collect();
    let open = air.open(&rooms, indoors);
    // A tent's slope stands far within its foot at a door's height.
    let within = if tent { -1.0 } else { -0.12 };
    let from: Vec<Vec3> = home.ways.iter().map(|w| w.middle(within)).collect();

    let mut groups = 0;
    let mut found = vec![false; from.len()];
    for k in 0..from.len() {
        if !air.free[air.at(air.cell(from[k]))] {
            return Err(format!("{what}: way {k} {:?} is stopped up", home.ways[k]));
        }
        if found[k] {
            continue;
        }
        groups += 1;
        let seen = air.reached(from[k], &open);
        let mut joined = 0;
        for (j, p) in from.iter().enumerate() {
            if seen[air.at(air.cell(*p))] {
                found[j] = true;
                joined += 1;
            }
        }
        if joined < 2 {
            return Err(format!(
                "{what}: way {k} {:?} leads to no other",
                home.ways[k]
            ));
        }
        if seen[air.at(air.cell(Vec3::new(0.0, top + 0.35, 0.0)))] {
            return Err(format!("{what}: out through the roof"));
        }
    }
    if groups <= 6 {
        Ok(())
    } else {
        Err(format!("{what}: {groups} homes"))
    }
}

#[test]
fn every_open_window_leads_to_every_other() {
    let cases = cases();
    let seeds = 6;
    let threads: Vec<_> = (0..4)
        .map(|t| {
            let cases = cases.clone();
            std::thread::spawn(move || {
                let mut missing = Vec::new();
                for (n, case) in cases.iter().enumerate().filter(|(n, _)| n % 4 == t) {
                    for k in 0..seeds {
                        let seed = pcg(n as u32 * 977 + k);
                        match made(case, seed) {
                            Some(home) => missing.extend(check(case, seed, &home).err()),
                            None => missing.push(format!("{} {:?} {k}: no way in", case.0, case.1)),
                        }
                    }
                }
                missing
            })
        })
        .collect();
    let missing: Vec<String> = threads
        .into_iter()
        .flat_map(|t| t.join().unwrap())
        .collect();
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn a_home_is_the_same_each_time() {
    for case in cases().iter().step_by(5) {
        let (a, b) = (made(case, 11).unwrap(), made(case, 11).unwrap());
        assert_eq!((a.inner, a.outer, a.ways), (b.inner, b.outer, b.ways));
    }
}

#[test]
fn a_new_house_has_a_bathroom_and_a_glass_in_it() {
    use crate::layout::Role;
    let case = cases().into_iter().find(|c| c.0 == "porch_house").unwrap();
    for seed in 0..20 {
        let home = made(&case, pcg(seed)).unwrap();
        assert!(!home.mirrors.is_empty(), "seed {seed}");
        let index = MESHES.iter().position(|m| *m == case.0).unwrap();
        let site = Site {
            shell: shell(index as u16, Vec3::from(case.1)).unwrap(),
            mesh: &form_meshes()[index],
            scale: Vec3::from(case.1),
            seed: pcg(seed),
            facade: case.2,
            rise_m: 0.1,
            modern: true,
            bath: true,
            clear: &|_| true,
        };
        let rooms = house(&site).unwrap().homes.remove(0).rooms;
        assert!(rooms.iter().any(|r| r.role == Role::Bath), "seed {seed}");
    }
}

/// Bathrooms lie to the back or the side of a home, and hardly ever on the street; there they keep
/// their window shut.
#[test]
fn bathrooms_are_off_the_street() {
    use crate::cut::Side;
    use crate::layout::Role;
    use crate::plan::Gap;
    let (mut baths, mut street, mut none) = (0, 0, 0);
    for case in cases().iter().filter(|c| habits(&c.3, 0).1) {
        let index = MESHES.iter().position(|m| *m == case.0).unwrap();
        for seed in (0..12).map(pcg) {
            let Some(shell) = shell(index as u16, Vec3::from(case.1)) else {
                continue;
            };
            let site = Site {
                shell,
                mesh: &form_meshes()[index],
                scale: Vec3::from(case.1),
                seed,
                facade: case.2,
                rise_m: 0.1,
                modern: true,
                bath: true,
                clear: &|_| true,
            };
            let Some(house) = house(&site) else {
                none += 1;
                continue;
            };
            let rooms = house.homes.iter().flat_map(|h| &h.rooms);
            for room in rooms.filter(|r| r.role == Role::Bath) {
                baths += 1;
                let mut walls = room.walls.iter();
                if let Some(wall) = walls.find(|w| w.side == Some(Side::Front)) {
                    street += 1;
                    let open = Gap::Window { open: true };
                    let what = format!("{} {seed}: {wall:?}", case.0);
                    assert!(wall.openings.iter().all(|o| o.gap != open), "{what}");
                }
            }
        }
    }
    println!("{street} of {baths} on the street, {none} houses shut");
    assert!(street * 20 <= baths, "{street} of {baths} on the street");
}

/// A tub with a shower over it needs a stretch of wall with no open window behind it, and most new
/// homes have one, with room left to hang a towel.
#[test]
fn most_new_houses_have_room_for_a_bathtub_and_towels() {
    use crate::furnish::furnish;
    use crate::stock::Piece;
    use crate::style::style;
    let cases = cases();
    let new = ["gabled_house", "porch_house", "low_rise", "tower"];
    for case in cases.iter().filter(|c| new.contains(&c.0)) {
        let index = MESHES.iter().position(|m| *m == case.0).unwrap();
        let place = Place {
            part: WorldPart::NorthAmerica,
            ..case.3
        };
        let (mut tubs, mut towels, mut all) = (0, 0, 0);
        for seed in (0..12).map(pcg) {
            let site = Site {
                shell: shell(index as u16, Vec3::from(case.1)).unwrap(),
                mesh: &form_meshes()[index],
                scale: Vec3::from(case.1),
                seed,
                facade: case.2,
                rise_m: 0.1,
                modern: true,
                bath: true,
                clear: &|_| true,
            };
            for home in house(&site).unwrap().homes {
                all += 1;
                let furniture = furnish(&home, &style(&place, home.seed));
                let has = |piece| furniture.pieces.iter().any(|p| p.1 == piece);
                tubs += usize::from(has(Piece::Bathtub));
                towels += usize::from(has(Piece::TowelRack));
            }
        }
        assert!(tubs * 4 >= all * 3, "{}: {tubs} of {all}", case.0);
        assert!(towels * 10 >= all * 9, "{}: {towels} of {all}", case.0);
    }
}

/// Today's houses with a chimney have a stove or a fireplace under it, whose flames are in its
/// opening, and the others have neither.
#[test]
fn new_houses_burn_what_their_chimneys_are_for() {
    use crate::furnish::furnish;
    use crate::stock::Piece;
    use crate::style::{Flue, style};
    let cases = cases();
    let new = ["gabled_house", "porch_house"];
    for (flue, own) in [
        (None, None),
        (Some(Flue::Stove), Some(Piece::WoodStove)),
        (Some(Flue::Hearth), Some(Piece::Fireplace)),
    ] {
        let (mut homes, mut fires) = (0, 0);
        for case in cases.iter().filter(|c| new.contains(&c.0)) {
            let index = MESHES.iter().position(|m| *m == case.0).unwrap();
            let place = Place {
                part: WorldPart::NorthernEurope,
                flue,
                ..case.3
            };
            for seed in (0..12).map(pcg) {
                let site = Site {
                    shell: shell(index as u16, Vec3::from(case.1)).unwrap(),
                    mesh: &form_meshes()[index],
                    scale: Vec3::from(case.1),
                    seed,
                    facade: case.2,
                    rise_m: 0.1,
                    modern: true,
                    bath: true,
                    clear: &|_| true,
                };
                for home in house(&site).unwrap().homes {
                    homes += 1;
                    let furniture = furnish(&home, &style(&place, home.seed));
                    let any = [Piece::WoodStove, Piece::Fireplace];
                    let is = |p: &&(usize, Piece, Vec<Patch>)| any.contains(&p.1);
                    let Some((_, piece, patches)) = furniture.pieces.iter().find(is) else {
                        assert!(furniture.flames.is_empty());
                        continue;
                    };
                    assert_eq!(Some(*piece), own);
                    fires += 1;
                    let ends = [Vec3::INFINITY, Vec3::NEG_INFINITY];
                    let points = patches.iter().flat_map(|p| p.at);
                    let [lo, hi] = points.fold(ends, |[lo, hi], p| [lo.min(p), hi.max(p)]);
                    assert!(!furniture.flames.is_empty());
                    for f in &furniture.flames {
                        let inside = f.foot.cmpgt(lo).all() && f.foot.cmplt(hi).all();
                        assert!(inside, "{piece:?}: {} from {lo} to {hi}", f.foot);
                    }
                }
            }
        }
        // A few have no wall free for one.
        let least = if flue.is_some() { homes * 2 / 3 } else { 0 };
        assert!(fires >= least, "{flue:?}: {fires} of {homes}");
    }
}

/// By night a room is mostly lit by its fire, most of all beside it, and by day less; what no fire
/// lights is steady.
#[test]
fn a_fire_lights_its_room_more_by_night() {
    use crate::style::Flue;
    let case = cases().into_iter().find(|c| c.0 == "gabled_house").unwrap();
    let index = MESHES.iter().position(|m| *m == case.0).unwrap();
    // How much of the light on each corner of a home is steady, and how far it is from a flame.
    let steady = |flue, seed, night| {
        let place = Place {
            part: WorldPart::NorthernEurope,
            year: YearCe(2025.0),
            flue,
            ..case.3
        };
        let site = Site {
            shell: shell(index as u16, Vec3::from(case.1)).unwrap(),
            mesh: &form_meshes()[index],
            scale: Vec3::from(case.1),
            seed,
            facade: case.2,
            rise_m: 0.1,
            modern: true,
            bath: true,
            clear: &|_| true,
        };
        let made = inside(&site, &place, Hour { night, gain: 1.0 }).unwrap();
        let mut out: Vec<(f32, f32)> = Vec::new();
        for (_, mesh) in &made.meshes {
            let of = |a| mesh.attribute(a).unwrap();
            let VertexAttributeValues::Float32x3(at) = of(Mesh::ATTRIBUTE_POSITION) else {
                panic!("positions");
            };
            let VertexAttributeValues::Float32x4(lit) = of(Mesh::ATTRIBUTE_COLOR) else {
                panic!("colours");
            };
            for (p, c) in at.iter().zip(lit) {
                let far = made.flames.iter().map(|f| f.foot.distance(Vec3::from(*p)));
                out.push((far.fold(f32::INFINITY, f32::min), c[3]));
            }
        }
        out
    };
    let mean = |all: &[(f32, f32)], near: f32| {
        let own: Vec<f32> = all.iter().filter(|c| c.0 < near).map(|c| c.1).collect();
        own.iter().sum::<f32>() / own.len().max(1) as f32
    };
    let seed = (0..12)
        .map(pcg)
        .find(|s| steady(Some(Flue::Stove), *s, 1.0)[0].0.is_finite())
        .expect("a home with a stove");
    let (night, day) = (
        steady(Some(Flue::Stove), seed, 1.0),
        steady(Some(Flue::Stove), seed, 0.0),
    );
    assert!(night.iter().chain(&day).all(|c| c.1 > 0.0 && c.1 <= 1.0));
    let (by_it, about) = (mean(&night, 1.5), mean(&night, 6.0));
    assert!(by_it < 0.7 && by_it < about, "{by_it} {about}");
    let by_day = mean(&day, 1.5);
    assert!(by_day > by_it + 0.1, "{by_day} {by_it}");
    assert!(steady(None, seed, 1.0).iter().all(|c| c.1 == 1.0));
}

/// A television is never in a corner, and most have a seat before them that faces them.
#[test]
fn televisions_stand_along_a_wall_and_face_a_seat() {
    use crate::furnish::furnish;
    use crate::stock::Piece;
    use crate::style::style;
    let new = ["gabled_house", "porch_house", "low_rise", "tower"];
    let parts = [
        WorldPart::NorthAmerica,
        WorldPart::JapanKorea,
        WorldPart::MiddleEast,
    ];
    let cases = cases();
    for year in [1974.0, 1991.0, 2026.0] {
        let (mut all, mut sets, mut watched) = (0, 0, 0);
        for (case, part) in
            (cases.iter().filter(|c| new.contains(&c.0))).flat_map(|c| parts.map(|part| (c, part)))
        {
            let index = MESHES.iter().position(|m| *m == case.0).unwrap();
            let year = YearCe(year);
            let place = Place {
                part,
                year,
                ..case.3
            };
            for seed in (0..8).map(pcg) {
                let site = Site {
                    shell: shell(index as u16, Vec3::from(case.1)).unwrap(),
                    mesh: &form_meshes()[index],
                    scale: Vec3::from(case.1),
                    seed,
                    facade: case.2,
                    rise_m: 0.1,
                    modern: true,
                    bath: true,
                    clear: &|_| true,
                };
                for home in house(&site).unwrap().homes {
                    all += 1;
                    let furniture = furnish(&home, &style(&place, home.seed));
                    let tvs = furniture.fittings.iter();
                    for (n, _, tv) in tvs.filter(|f| f.1 == Piece::Television) {
                        sets += 1;
                        let foot = Vec2::new(tv.at.x, tv.at.z);
                        let outline = home.rooms[*n].outline();
                        let nearest = outline.iter().map(|c| c.distance(foot));
                        let nearest = nearest.fold(f32::INFINITY, f32::min);
                        assert!(nearest > 0.65 + 0.49, "{}: {nearest}", case.0);
                        let seat = furniture.pieces.iter().any(|(room, piece, patches)| {
                            let mid = patches.iter().map(|p| p.at[0]).sum::<Vec3>()
                                / patches.len().max(1) as f32;
                            let off = Vec2::new(mid.x, mid.z) - foot;
                            let ahead = off.dot(tv.front);
                            matches!(piece, Piece::Sofa | Piece::Divan | Piece::Armchair)
                                && room == n
                                && ahead > 1.0
                                && off.perp_dot(tv.front).abs() < 1.0
                        });
                        watched += usize::from(seat);
                    }
                }
            }
        }
        println!("{year}: {sets} sets in {all} homes, {watched} with a seat before them");
        assert!(sets * 10 >= all * 7, "{year}: {sets} of {all}");
        assert!(watched * 10 >= sets * 8, "{year}: {watched} of {sets}");
    }
}

/// The homes in a mapped building of outline `ring`, drawn as the survey draws it.
fn mapped(ring: &[[f32; 2]], case: &Case, seed: u32) -> Option<Inside> {
    let height = case.1[1];
    let ring: Vec<Vec2> = ring.iter().map(|p| Vec2::from(*p)).collect();
    let fit = crate::footprint::fit(std::slice::from_ref(&ring), height)?;
    let own: Vec<Vec2> = ring.iter().map(|&p| fit.own(p)).collect();
    let mut walls = SurveyWalls::default();
    for (i, a) in own.iter().enumerate() {
        let b = own[(i + 1) % own.len()];
        // Wound outward, as `Solid::draw` winds them.
        let [a, b] = [b, *a];
        let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
        walls.push(
            [at(a, -0.4), at(a, height), at(b, height), at(b, -0.4)],
            0.0,
            seed,
            0,
        );
    }
    let (modern, bath) = habits(&case.3, seed);
    let site = Site {
        shell: fit.shell,
        mesh: &walls.finish()?,
        scale: Vec3::ONE,
        seed,
        facade: case.2,
        rise_m: 0.1,
        modern,
        bath,
        clear: &|_| true,
    };
    inside(&site, &case.3, HOUR)
}

#[test]
fn a_mapped_buildings_open_windows_lead_to_each_other() {
    let place = |kit, year| Place {
        kit,
        form: "low_rise",
        part: WorldPart::NorthAmerica,
        lat_lon: [48.0, 2.0],
        year: YearCe(year),
        warmth: Warmth::Mild,
        flue: None,
    };
    let house = [[0.0, 0.0], [0.0, 9.0], [12.0, 9.0], [12.0, 0.0]];
    let ell = [
        [0.0, 0.0],
        [0.0, 14.0],
        [7.0, 14.0],
        [7.0, 11.0],
        [22.0, 11.0],
        [22.0, 0.0],
    ];
    let cases = [
        (
            &house[..],
            [12.0, 6.5, 9.0],
            Facade::Windows,
            "metro",
            2026.0,
        ),
        (
            &house[..],
            [12.0, 9.5, 9.0],
            Facade::Plain,
            "european-town",
            1857.0,
        ),
        (
            &ell[..],
            [22.0, 19.0, 11.0],
            Facade::Windows,
            "metro",
            1974.0,
        ),
    ];
    for (ring, size, facade, kit, year) in cases {
        let case: Case = ("mapped", size, facade, place(kit, year));
        for k in 0..6 {
            let seed = pcg(k);
            let home = mapped(ring, &case, seed).expect("a way in");
            check(&case, seed, &home).unwrap();
            // Every open window is where one is painted, so its hole takes wall away.
            let whole = 4 * ring.len();
            assert!(home.cut.count_vertices() >= whole + 12, "seed {seed}");
        }
    }
}

/// The fly comes into flats over their balconies' rails, and into no other part of the front.
#[test]
fn balcony_doors_lead_into_flats() {
    let place = Place {
        kit: "metro",
        form: "low_rise",
        part: WorldPart::Mediterranean,
        lat_lon: [48.0, 2.0],
        year: YearCe(2026.0),
        warmth: Warmth::Mild,
        flue: None,
    };
    for (variant, mesh) in balconies::variants().enumerate().skip(2) {
        let floors = 3 + (variant - 2) / 4;
        if ![3, 6, 13].contains(&floors) {
            continue;
        }
        let size = [[18.0, 10.0], [30.0, 20.0]][usize::from((variant - 2) % 4 >= 2)];
        let size = [size[0], floors as f32 * 3.1, size[1]];
        let case: Case = ("balconied", size, Facade::Windows, place);
        let mut over_balconies = 0;
        for k in 0..6 {
            let seed = pcg(k);
            let (modern, bath) = habits(&case.3, seed);
            let site = Site {
                shell: balconied(variant, Vec3::from(size)).unwrap(),
                mesh: &mesh,
                scale: Vec3::from(size),
                seed,
                facade: case.2,
                rise_m: 0.1,
                modern,
                bath,
                clear: &|_| true,
            };
            let home = inside(&site, &case.3, HOUR).expect("a way in");
            check(&case, seed, &home).unwrap();
            let balconies = site.shell.balconies.as_ref().unwrap();
            for w in &home.ways {
                let front = matches!(w.side, Side::Front | Side::Back);
                if !front || w.out < 0.4 * size[2] {
                    continue;
                }
                over_balconies += 1;
                let p = w.middle(0.4);
                let on = |[lo, hi]: &[Vec3; 2]| p.cmpge(*lo).all() && p.cmple(*hi).all();
                assert!(balconies.recesses.iter().any(on), "{w:?}");
            }
        }
        assert!(over_balconies > 0, "variant {variant}");
    }
}

/// A town house's chimneys stand on its roof, not in its top rooms.
#[test]
fn nothing_of_the_building_hangs_in_its_rooms() {
    // Over a room open to the rafters there is the roof.
    let ceiled = |c: &Case| {
        let index = MESHES.iter().position(|m| *m == c.0).unwrap();
        !shell(index as u16, Vec3::from(c.1)).unwrap().open
    };
    for case in cases().into_iter().filter(ceiled) {
        let home = made(&case, 3).unwrap();
        let Some(VertexAttributeValues::Float32x3(at)) =
            home.cut.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no mesh");
        };
        let at: Vec<Vec3> = at
            .iter()
            .map(|p| Vec3::from(*p) * Vec3::from(case.1))
            .collect();
        let indices: Vec<usize> = home.cut.indices().unwrap().iter().collect();
        for t in indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| at[i]);
            if (b - a).cross(c - a).length() < 1e-4 {
                continue;
            }
            let mid = (a + b + c) / 3.0;
            let hangs = home.spaces.iter().find(|s| {
                let y = [s.y[0] + 0.02, s.y[1].min(case.1[1]) - 0.15];
                // The spaces end 0.3 short of the walls.
                s.plan.grown(0.29).holds(Vec2::new(mid.x, mid.z)) && y[0] < mid.y && mid.y < y[1]
            });
            assert!(
                hangs.is_none(),
                "{} {:?}: {mid} in {hangs:?}",
                case.0,
                case.1
            );
        }
    }
}

/// Rooms are furnished as homes are, and the fly can be put where it sees most of what is in each
/// of them, clear of it.
#[test]
fn rooms_are_not_bare_and_each_has_a_view() {
    use crate::furnish::{furnish, to_sleep_on};
    use crate::layout::Role;
    use crate::stock::Spot;
    use crate::style::style;
    let (mut large, mut bare) = (0, 0);
    for case in cases() {
        let inside = made(&case, 5).unwrap();
        for (role, [eye, _]) in &inside.views {
            let space = (inside.spaces.iter())
                .find(|s| s.plan.grown(0.3).holds(Vec2::new(eye.x, eye.z)) && s.role == *role);
            assert!(space.is_some(), "{}: {role:?} {eye}", case.0);
            let blocked = inside.inner.iter().any(|s| s.touches(*eye, 0.02));
            assert!(!blocked, "{}: {role:?} {eye}", case.0);
        }
        let index = MESHES.iter().position(|m| *m == case.0).unwrap();
        let site = Site {
            shell: shell(index as u16, Vec3::from(case.1)).unwrap(),
            mesh: &form_meshes()[index],
            scale: Vec3::from(case.1),
            seed: 5,
            facade: case.2,
            rise_m: 0.1,
            modern: habits(&case.3, 5).0,
            bath: false,
            clear: &|_| true,
        };
        for home in house(&site).unwrap().homes {
            let furniture = furnish(&home, &style(&case.3, home.seed));
            for (n, room) in home.rooms.iter().enumerate() {
                let lived_in = !matches!(room.role, Role::Hall | Role::Store | Role::Bath);
                if !lived_in || room.bounds().size().min_element() < 2.6 {
                    continue;
                }
                let own = |p: &&(usize, _, _)| p.0 == n;
                let pieces = furniture.pieces.iter().filter(own);
                let stand = pieces.filter(|p| p.1.spot() != Spot::Ceiling).count();
                large += 1;
                bare += usize::from(stand < 3);
                if room.role == Role::Bed {
                    let bed = furniture
                        .pieces
                        .iter()
                        .filter(own)
                        .any(|p| to_sleep_on(p.1));
                    assert!(bed, "{} {:?}", case.0, room.bounds());
                }
            }
        }
    }
    assert!(bare * 12 < large, "{bare} of {large}");
}
