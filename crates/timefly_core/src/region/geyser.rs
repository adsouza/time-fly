//! Local elevation and cover surveys shared by terrain generation and the renderer.
//! See tools/bakers/bake_geyser_basins.py for sampling and class definitions.

use super::{REGION_SIZE_M, grid::RegionSpec};
use crate::deep_time::CalendarYear;
use crate::geo::{geo_to_render, latlon_to_geo};
use bevy_math::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basin {
    Upper,
    Norris,
    Haukadalur,
    Whakarewarewa,
    Tatio,
    Velikan,
}

const COVER_START: usize = 16 + 65 * 65 * 2;
const SIZE: usize = COVER_START + 256 * 256 / 4;

impl Basin {
    pub const ALL: [Self; 6] = [
        Self::Upper,
        Self::Norris,
        Self::Haukadalur,
        Self::Whakarewarewa,
        Self::Tatio,
        Self::Velikan,
    ];

    fn bytes(self) -> &'static [u8; SIZE] {
        match self {
            Self::Upper => include_bytes!("../../../../data/volcanoes/basins/upper.bin"),
            Self::Norris => include_bytes!("../../../../data/volcanoes/basins/norris.bin"),
            Self::Haukadalur => include_bytes!("../../../../data/volcanoes/basins/haukadalur.bin"),
            Self::Whakarewarewa => {
                include_bytes!("../../../../data/volcanoes/basins/whakarewarewa.bin")
            }
            Self::Tatio => include_bytes!("../../../../data/volcanoes/basins/tatio.bin"),
            Self::Velikan => include_bytes!("../../../../data/volcanoes/basins/velikan.bin"),
        }
    }

    pub fn centre(self) -> [f64; 2] {
        let data = self.bytes();
        [
            f64::from_le_bytes(data[..8].try_into().unwrap()),
            f64::from_le_bytes(data[8..16].try_into().unwrap()),
        ]
    }

    pub fn heights(self) -> &'static [u8] {
        &self.bytes()[16..COVER_START]
    }

    /// Two bits per ten-metre cell, west to east, rows from the north.
    pub fn cover(self) -> &'static [u8] {
        &self.bytes()[COVER_START..]
    }
}

// The local mineral footprint in metres, independent of the water column.
// The shear moves the runoff east or west as it travels south.
pub struct Apron {
    pub basin: Basin,
    pub axes: Vec2,
    pub shear: f32,
    pub pool_m: f32,
}

const fn apron(basin: Basin, east: f32, south: f32, shear: f32, pool_m: f32) -> Apron {
    Apron {
        basin,
        axes: Vec2::new(east, south),
        shear,
        pool_m,
    }
}

pub struct Site {
    pub apron: Apron,
    pub lat: f64,
    pub lon: f64,
    pub from_ce: CalendarYear,
    pub height_m: f32,
    pub period_s: f32,
    pub delay_s: f32,
    pub south_slope: f32,
    /// Radius and height (m) of a sinter mound below the resolution of GLO-30.
    pub mound: Option<(f32, f32)>,
}

const fn vent(
    lat: f64,
    lon: f64,
    from_ce: CalendarYear,
    height_m: f32,
    period_s: f32,
    delay_s: f32,
    apron: Apron,
) -> Site {
    Site {
        apron,
        lat,
        lon,
        from_ce,
        height_m,
        period_s,
        delay_s,
        south_slope: 0.,
        mound: None,
    }
}

// Coordinates, height references and reconstruction limits in data/volcanoes/README.md.
pub const SITES: &[Site] = &[
    // Yellowstone
    Site {
        mound: Some((34.0, 3.0)),
        ..vent(
            44.46031,
            -110.8283,
            CalendarYear(1870),
            46.,
            16.,
            0.5,
            apron(Basin::Upper, 98., 83., -0.48, 1.2),
        )
    }, // Old Faithful
    Site {
        mound: Some((9.0, 3.5)),
        ..vent(
            44.46344,
            -110.8367,
            CalendarYear(1870),
            24.,
            19.,
            3.,
            apron(Basin::Upper, 54., 35., 0.55, 0.75),
        )
    }, // Castle
    vent(
        44.46665,
        -110.8369,
        CalendarYear(1871),
        60.,
        22.,
        5.,
        apron(Basin::Upper, 39., 68., -0.24, 6.),
    ), // Grand
    vent(
        44.72368,
        -110.7032,
        CalendarYear(1878),
        93.,
        32.,
        1.,
        apron(Basin::Norris, 36., 59., -0.45, 1.4),
    ), // Steamboat
    // Haukadalur
    vent(
        64.3127,
        -20.3008,
        CalendarYear(1963),
        22.,
        12.,
        1.,
        apron(Basin::Haukadalur, 24., 45., -0.25, 5.),
    ), // Strokkur
    vent(
        64.3137,
        -20.2995,
        CalendarYear(1294),
        52.,
        36.,
        4.,
        apron(Basin::Haukadalur, 45., 36., 0.6, 9.),
    ), // Great Geysir
    Site {
        mound: Some((27.0, 5.0)),
        ..vent(
            -38.16353,
            176.25397,
            CalendarYear(1900),
            30.,
            15.,
            1.,
            apron(Basin::Whakarewarewa, 37., 28., -0.38, 1.3),
        )
    }, // Pōhutu
    // El Tatio
    vent(
        -22.33122,
        -68.01172,
        CalendarYear(2014),
        4.,
        10.,
        0.5,
        apron(Basin::Tatio, 7., 11., -0.4, 0.65),
    ), // El Jefe
    vent(
        -22.32817,
        -68.00631,
        CalendarYear(2014),
        2.,
        13.,
        3.,
        apron(Basin::Tatio, 5., 7., 0.38, 0.45),
    ), // Vega Rinconada
    vent(
        -22.33211,
        -68.01303,
        CalendarYear(2014),
        4.,
        13.,
        4.,
        apron(Basin::Tatio, 12., 7., 0.3, 0.95),
    ), // El Cobreloa
    // Velikan in Kamchatka launches about 20 degrees south of vertical.
    Site {
        south_slope: 0.364,
        ..vent(
            54.43915,
            160.14283,
            CalendarYear(1941),
            32.,
            20.,
            1.,
            apron(Basin::Velikan, 22., 15., -0.7, 2.),
        )
    },
];

pub fn sites(spec: RegionSpec) -> impl Iterator<Item = (&'static Site, f64, f64)> {
    let frame = spec.frame();
    SITES.iter().filter_map(move |site| {
        if spec.snapshot.date() < site.from_ce {
            return None;
        }
        let (x, z) = frame.dir_to_local(geo_to_render(latlon_to_geo(site.lat, site.lon)))?;
        (x.abs().max(z.abs()) < REGION_SIZE_M * 0.5).then_some((site, x, z))
    })
}
