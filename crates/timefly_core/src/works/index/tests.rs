//! No lookup on [`Works`] reads the whole region: each is asked all over a region that holds
//! thousands of works, and the works it is handed are counted.

use crate::deep_time::YearsBp;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::lookup::MOST_EXAMINED;
use crate::works::*;
use std::cell::Cell;

thread_local! {
    /// How many works this thread has been handed, however it asked.
    pub(super) static HANDED_OUT: Cell<usize> = const { Cell::new(0) };
}

type Lookup = fn(&Works, DVec2) -> bool;

/// Half the size (m) of a city block, the biggest thing placement asks about.
const BLOCK: DVec2 = DVec2::new(60., 35.);

/// Every lookup placement asks at a spot, by the name of its method.
const LOOKUPS: &[(&str, Lookup)] = &[
    ("reserved", |w, p| w.reserved(p.x, p.y)),
    ("reserved_ashore", |w, p| w.reserved_ashore(p.x, p.y, 0.0)),
    ("within", |w, p| w.within(p.x, p.y, 25.)),
    ("canal_near", |w, p| w.canal_near(p, 1.5)),
    ("overlaps_landmark", |w, p| {
        w.overlaps_landmark(p, DVec2::X, BLOCK)
    }),
    ("overlaps_stair", |w, p| {
        w.overlaps_stair(p, DVec2::X, BLOCK)
    }),
    ("overlaps_forecourt", |w, p| {
        w.overlaps_forecourt(p, DVec2::X, BLOCK)
    }),
    ("overlaps_wall", |w, p| w.overlaps_wall(p, DVec2::X, BLOCK)),
    ("walled_across", |w, p| w.walled_across(p, p + BLOCK)),
    ("on_open_ground", |w, p| w.on_open_ground(p)),
    ("displaces_mapped", |w, p| {
        w.displaces_mapped(p, DVec2::X, BLOCK)
    }),
    ("displaces_outline", |w, p| {
        let half = [p - BLOCK, p + BLOCK, p + BLOCK * DVec2::new(1., -1.)];
        w.displaces_outline([p - BLOCK, p + BLOCK], [half].into_iter())
    }),
    ("island_ground_m", |w, p| w.island_ground_m(p).is_some()),
    ("on_park_lawn", |w, p| w.on_park_lawn(p, DVec2::X, BLOCK)),
    ("stands_in", |w, p| w.stands_in(p, DVec2::X, BLOCK)),
    ("overlaps_canal", |w, p| {
        w.overlaps_canal(p, DVec2::X, BLOCK)
    }),
    ("within_canal", |w, p| {
        w.within_canal(p, DVec2::X, BLOCK, 5.)
    }),
    // A plant tile's square, the biggest asked.
    ("touches", |w, p| w.touches(p - 256., p + 256.)),
    ("in_precinct", |w, p| w.in_precinct(p.x, p.y)),
    ("in_open_precinct", |w, p| w.in_open_precinct(p.x, p.y)),
    ("in_wild_precinct", |w, p| w.in_wild_precinct(p)),
    ("in_ruins", |w, p| w.in_ruins(p)),
    ("over_halls", |w, p| w.over_halls(p)),
];

/// What a region is asked once, not at each spot.
const WHOLE_REGION: [&str; 5] = ["is_empty", "works", "walls", "open_areas", "landmarks"];

/// Turin today, as the game builds it: the Alps' ropeways fill its region with towers.
fn turin() -> Works {
    let centre = geo_to_render(latlon_to_geo(45.07, 7.69));
    let spec = RegionSpec::new(centre, YearsBp(0.0), 1);
    let supports = crate::transport::supports(&spec, |_, _| true).map(|f| landmarks::Area {
        centre: f.centre,
        axis: f.axis,
        half: f.half,
    });
    Works::for_region(&spec)
        .with_canals(canals::shipped_courses(), &spec)
        .with_supports(supports)
}

#[test]
fn no_lookup_reads_the_whole_region() {
    let works = turin();
    assert!(
        works.works().len() > 4 * MOST_EXAMINED,
        "{} works are too few to tell",
        works.works().len()
    );
    // At each work, where the most stand together, and over the plain round the city.
    let at_works = works.works().iter().map(|w| {
        let (lo, hi) = w.bounds();
        (lo + hi) / 2.
    });
    let plain = (-20..=20)
        .flat_map(|i| (-20..=20).map(move |j| DVec2::new(f64::from(i), f64::from(j)) * 500.));
    let spots: Vec<DVec2> = at_works.chain(plain).collect();
    for (name, asked) in LOOKUPS {
        for &p in &spots {
            HANDED_OUT.set(0);
            asked(&works, p);
            let read = HANDED_OUT.get();
            assert!(
                read <= MOST_EXAMINED,
                "`{name}` reads {read} of the region's {} works for one answer at {p}",
                works.works().len()
            );
        }
    }
}

/// A new lookup joins [`LOOKUPS`].
#[test]
fn every_lookup_is_asked() {
    let source = include_str!("../mod.rs");
    let from = source.find("\nimpl Works {").expect("the works' methods");
    let methods = &source[from..];
    let methods = &methods[..methods.find("\n}\n").expect("their end")];
    let asked: Vec<&str> = methods
        .split("\n    pub fn ")
        .skip(1)
        .filter_map(|m| {
            let (name, rest) = m.split_once('(')?;
            rest.trim_start().starts_with("&self").then_some(name)
        })
        .collect();
    assert!(asked.len() > WHOLE_REGION.len(), "{asked:?}");
    for name in asked {
        assert!(
            WHOLE_REGION.contains(&name) || LOOKUPS.iter().any(|(n, _)| *n == name),
            "add `{name}` to LOOKUPS, so its cost is checked"
        );
    }
}
