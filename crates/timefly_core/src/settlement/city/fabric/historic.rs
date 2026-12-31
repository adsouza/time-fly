//! Keep the lanes and low roofs of surviving quarters inside later urban footprints.
//! Ellipses cover the old centre only. The underlying city still controls occupancy,
//! including the transition to satellite coverage. See historical_towns.json.
use super::Style;
use crate::deep_time::{CalendarYear, YearCe};

struct Quarter {
    at: [f64; 2],
    // Angular semi-axes, latitude first.
    extent: [f64; 2],
    from: CalendarYear,
    style: Style,
    family: &'static str,
}

const QUARTERS: &[Quarter] = &[
    // Kairouan
    Quarter {
        at: [35.6785, 10.101],
        extent: [0.005, 0.004],
        from: CalendarYear(670),
        style: Style::Medina,
        family: "mediterranean-stone",
    },
    // Hội An
    Quarter {
        at: [15.8775, 108.3286],
        extent: [0.0021, 0.005],
        from: CalendarYear(1550),
        style: Style::Kampong,
        family: "southeast-asian-town-ground",
    },
    // Luang Prabang
    Quarter {
        at: [19.893, 102.1374],
        extent: [0.003, 0.006],
        from: CalendarYear(1353),
        style: Style::Kampong,
        family: "southeast-asian-town",
    },
    // Bhaktapur
    Quarter {
        at: [27.672, 85.429],
        extent: [0.003, 0.005],
        from: CalendarYear(1200),
        style: Style::Grid,
        family: "chinese-earth-timber",
    },
    // Jaisalmer
    Quarter {
        at: [26.91265, 70.91265],
        extent: [0.002, 0.0023],
        from: CalendarYear(1156),
        style: Style::Packed,
        family: "mediterranean-stone",
    },
    // Pingyao
    Quarter {
        at: [37.2035, 112.178],
        extent: [0.0068, 0.008],
        from: CalendarYear(1370),
        style: Style::Wards,
        family: "chinese-earth-timber",
    },
    // Gyeongju
    Quarter {
        at: [35.837, 129.222],
        extent: [0.004, 0.008],
        from: CalendarYear(500),
        style: Style::Wards,
        family: "chinese-earth-timber",
    },
    // Ghadamès
    Quarter {
        at: [30.13273, 9.49745],
        extent: [0.0025, 0.0027],
        from: CalendarYear(1000),
        style: Style::Packed,
        family: "near-east-mud-brick",
    },
    // Djenné
    Quarter {
        at: [13.90527, -4.55537],
        extent: [0.0037, 0.004],
        from: CalendarYear(1200),
        style: Style::Tell,
        family: "near-east-mud-brick",
    },
    // Zanzibar
    Quarter {
        at: [-6.162, 39.19],
        extent: [0.0036, 0.0032],
        from: CalendarYear(1700),
        style: Style::Medina,
        family: "mediterranean-stone",
    },
    // Harar
    Quarter {
        at: [9.3099, 42.1376],
        extent: [0.0035, 0.0045],
        from: CalendarYear(1500),
        style: Style::Medina,
        family: "mediterranean-stone",
    },
    // Ilha de Moçambique
    Quarter {
        at: [-15.033, 40.736],
        extent: [0.003, 0.003],
        from: CalendarYear(1550),
        style: Style::Colonial,
        family: "mediterranean-stone",
    },
    // Saint-Louis
    Quarter {
        at: [16.026, -16.50485],
        extent: [0.008, 0.00145],
        from: CalendarYear(1750),
        style: Style::Colonial,
        family: "mediterranean-stone",
    },
    // Ollantaytambo
    Quarter {
        at: [-13.2578, -72.2638],
        extent: [0.0017, 0.0018],
        from: CalendarYear(1450),
        style: Style::Grid,
        family: "american-adobe-stone",
    },
    // Fes el-Bali. Leave the separate Fes Jdid centre to the city history.
    Quarter {
        at: [34.0643, -4.9734],
        extent: [0.005, 0.007],
        from: CalendarYear(789),
        style: Style::Medina,
        family: "mediterranean-stone",
    },
    // Cuzco
    Quarter {
        at: [-13.517, -71.978],
        extent: [0.004, 0.005],
        from: CalendarYear(1540),
        style: Style::Colonial,
        family: "mediterranean-stone",
    },
    // Lamu
    Quarter {
        at: [-2.2689, 40.9019],
        extent: [0.0032, 0.0016],
        from: CalendarYear(1350),
        style: Style::Medina,
        family: "mediterranean-stone",
    },
    // Taos Pueblo
    Quarter {
        at: [36.43885, -105.54478],
        extent: [0.0012, 0.0013],
        from: CalendarYear(1300),
        style: Style::Packed,
        family: "pueblo",
    },
    // Acoma Pueblo
    Quarter {
        at: [34.89639, -107.582],
        extent: [0.0011, 0.0017],
        from: CalendarYear(1150),
        style: Style::Packed,
        family: "pueblo",
    },
];

pub(super) fn district(year: YearCe, lat: f64, lon: f64) -> Option<(Style, &'static str)> {
    let q = QUARTERS.iter().find(|q| {
        let north = lat - q.at[0];
        if north.abs() > q.extent[0] || year < q.from {
            return false;
        }
        let east = lon - q.at[1];
        (north / q.extent[0]).powi(2) + (east / q.extent[1]).powi(2) <= 1.0
    })?;
    Some((q.style, q.family))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn traditional_fabric_stays_local_and_dated() {
        for q in QUARTERS {
            let [lat, lon] = q.at;
            let year = YearCe::from(q.from);
            assert_eq!(district(year - 1., lat, lon), None);
            assert_eq!(district(year, lat, lon), Some((q.style, q.family)));
            assert_eq!(district(YearCe(2026.), lat, lon), Some((q.style, q.family)));
            assert_eq!(district(YearCe(2026.), lat + q.extent[0] * 1.1, lon), None);
            assert_eq!(district(YearCe(2026.), lat, lon - q.extent[1] * 1.1), None);
            assert!(
                crate::settlement::coverage::KIT_FAMILIES
                    .iter()
                    .any(|(id, _)| *id == q.family)
            );
        }
    }
}
