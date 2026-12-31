//! Dated political lines for places where survey records conflate claims,
//! administration and identity. Dates and scope in data/culture/political/README.md.

use super::dated::{At, NO, Row, Says::By, Says::Local, Says::Text, always, below, first, since};
use super::territories::{Area, DAKHLA, date, in_box};
use crate::deep_time::YearCe;
use Area::*;

fn northern_cyprus(at: At) -> Option<&'static str> {
    // The July bridgehead was restricted to the Kyrenia–Nicosia corridor. Famagusta and the
    // rest of the north followed in August.
    let corridor = (33.23..=33.4).contains(&at.lon) && at.lat >= 35.18;
    let start = if corridor {
        date(1974, 7, 22)
    } else {
        date(1974, 8, 16)
    };
    (at.y >= start).then_some("Cyprus · Turkish occupation")
}

fn western_sahara(at: At) -> Option<&'static str> {
    at.area.western_sahara(at.lon, at.lat, at.y)
}

fn baltic(at: At) -> Option<&'static str> {
    at.area.baltic(at.y)
}

fn aotearoa(at: At) -> Option<&'static str> {
    at.area.aotearoa(at.lon, at.lat, at.y)
}

fn ryukyu(at: At) -> Option<&'static str> {
    let (y, local) = (at.y, at.local);
    let amami = at.area == Amami;
    let handover = if amami {
        date(1953, 12, 25)
    } else {
        date(1972, 5, 15)
    };
    Some(if y >= handover {
        if amami {
            if local {
                "Amami Islands · Japan"
            } else {
                "Japan"
            }
        } else {
            "Okinawa · Japanese occupation"
        }
    } else if y >= date(1945, 9, 7) {
        if amami {
            "Amami Islands · US administration"
        } else {
            "Ryūkyū Islands · US occupation"
        }
    } else if amami && y >= YearCe(1609.0) {
        if y < YearCe(1871.0) {
            "Amami Islands · Satsuma domain"
        } else {
            "Amami Islands · Japan"
        }
    } else if y >= date(1879, 4, 4) {
        "Okinawa · Japanese occupation"
    } else if y >= YearCe(1872.0) {
        "Ryūkyū Domain · Empire of Japan"
    } else if y >= YearCe(1609.0) {
        "Ryūkyū Kingdom · Satsuma overlordship"
    } else {
        "Ryūkyū Kingdom"
    })
}

/// Dated political lines (read in order; the African lines follow).
const LINES: &[Row] = &[
    since(
        &[Separation],
        date(2024, 12, 8),
        Text("Syria · UN separation area · Israeli military presence"),
    ),
    since(
        &[Separation],
        date(1974, 6, 25),
        Text("Syria · UN separation area"),
    ),
    since(
        &[Golan, Separation],
        date(1967, 6, 10),
        Local(
            "Golan Heights · Syria · Israeli occupation",
            "Syria · Israeli occupation",
        ),
    ),
    always(&[NorthernCyprus], By(northern_cyprus)),
    since(
        &[CyprusBuffer],
        date(1974, 8, 16),
        Text("Cyprus · UN buffer zone"),
    ),
    since(
        &[Abkhazia],
        date(2008, 8, 12),
        Text("Abkhazia · Georgia · Russian occupation"),
    ),
    since(
        &[SouthOssetia],
        date(2008, 8, 12),
        Text("South Ossetia · Georgia · Russian occupation"),
    ),
    since(
        &[Abkhazia],
        date(1993, 9, 27),
        Text("Abkhazia · Georgia · de facto Abkhaz administration"),
    ),
    since(
        &[SouthOssetia],
        date(1992, 6, 24),
        Text("South Ossetia · Georgia · de facto South Ossetian administration"),
    ),
    always(&[SaharaEast, SaharaWest], By(western_sahara)),
    always(&[Estonia, Latvia, Lithuania], By(baltic)),
    since(
        &[Korea],
        date(1910, 8, 29),
        Text("Korea · Japanese occupation"),
    )
    .until(date(1945, 8, 15)),
    since(&[Korea], date(1945, 8, 15), Text("Korea"))
        .until(date(1945, 8, 24))
        .lat(38., NO),
    since(
        &[Korea],
        date(1945, 8, 24),
        Text("Korea · Soviet administration"),
    )
    .until(date(1948, 9, 9))
    .lat(38., NO),
    since(&[Korea], date(1945, 8, 15), Text("Korea"))
        .until(date(1945, 9, 8))
        .lat(-NO, below(38.)),
    since(
        &[Korea],
        date(1945, 9, 8),
        Text("Korea · US military administration"),
    )
    .until(date(1948, 8, 15))
    .lat(-NO, below(38.)),
    // Ainu, Nivkh and Uilta lands taken by the Soviet Union in August and
    // September 1945; Japan still claims the southern Kurils.
    since(
        &[Kurils],
        date(1991, 12, 26),
        Text("Kuril Islands · Russian occupation"),
    ),
    since(
        &[Kurils],
        date(1945, 8, 18),
        Text("Kuril Islands · Soviet occupation"),
    )
    .lat(46.5, NO),
    since(
        &[Kurils],
        date(1945, 9, 5),
        Text("Kuril Islands · Soviet occupation"),
    ),
    since(
        &[SouthSakhalin],
        date(1991, 12, 26),
        Text("Southern Sakhalin · Russian occupation"),
    ),
    since(
        &[SouthSakhalin],
        date(1945, 8, 25),
        Text("Southern Sakhalin · Soviet occupation"),
    ),
    since(&[TimorLeste], date(2002, 5, 20), Text("Timor-Leste")),
    since(
        &[TimorLeste],
        date(1999, 10, 25),
        Text("Timor-Leste · UN administration"),
    ),
    since(
        &[TimorLeste],
        date(1975, 12, 7),
        Text("Timor-Leste · Indonesian occupation"),
    ),
    since(&[TimorLeste], date(1975, 11, 28), Text("Timor-Leste")),
    // The Ainu homeland, annexed and renamed Hokkaidō on 20 September 1869
    // (Tony, 17 December 2026: "Both, to the Present").
    since(
        &[Hokkaido],
        date(1869, 9, 20),
        Text("Hokkaidō · Japanese occupation"),
    ),
    // Keep the Matsumae settlements on the Oshima Peninsula distinct from the Ainu interior
    // before direct shogunal rule.
    since(&[Hokkaido], YearCe(1500.), Text("Ezo · Ainu homelands"))
        .until(YearCe(1799.))
        .lat(42.2, NO),
    since(&[Hokkaido], YearCe(1500.), Text("Ezo · Ainu homelands"))
        .until(YearCe(1799.))
        .lon(141.3, NO),
    since(&[Ryukyu, Amami], YearCe(1429.), By(ryukyu)),
    since(
        &[Araucania],
        YearCe(1641.),
        Text("Mapuche territory · Spanish claim"),
    )
    .until(YearCe(1818.)),
    since(
        &[Araucania],
        YearCe(1818.),
        Text("Mapuche territory · Chilean claim"),
    )
    .until(YearCe(1862.)),
    since(
        &[Araucania],
        YearCe(1862.),
        Text("Araucanía · Chilean occupation"),
    )
    .until(YearCe(1884.)),
    since(
        &[Hawaii],
        date(1959, 8, 21),
        Local("Hawaiʻi · United States", "United States"),
    ),
    since(
        &[Hawaii],
        date(1900, 6, 14),
        Local("Territory of Hawaiʻi · United States", "United States"),
    ),
    since(
        &[Hawaii],
        date(1898, 8, 12),
        Text("Hawaiʻi · US annexation"),
    ),
    since(&[Hawaii], date(1894, 7, 4), Text("Republic of Hawaiʻi")),
    since(
        &[Hawaii],
        date(1893, 1, 17),
        Text("Hawaiʻi · Provisional Government"),
    ),
    since(&[Hawaii], YearCe(1795.), Text("Kingdom of Kauaʻi"))
        .until(YearCe(1810.))
        .lon(-NO, below(-159.)),
    since(&[Hawaii], YearCe(1795.), Text("Hawaiian Kingdom")),
    since(&[Hawaii], YearCe(1500.), Text("Hawaiian chiefdoms")),
    since(&[Rekohu], YearCe(1500.), Text("Rēkohu · Moriori")).until(date(1835, 11, 17)),
    since(
        &[Rekohu],
        date(1835, 11, 17),
        Text("Rēkohu · Ngāti Mutunga and Ngāti Tama occupation"),
    )
    .until(YearCe(1842.)),
    always(&[Aotearoa, Northland, Waikato], By(aotearoa)),
];

#[cfg(test)]
pub(super) const ROWS: &[Row] = LINES;

impl Area {
    pub(super) fn historical_line(
        self,
        lon: f64,
        lat: f64,
        y: YearCe,
        local: bool,
    ) -> Option<&'static str> {
        let at = At {
            area: self,
            lon,
            lat,
            y,
            local,
        };
        first(LINES, at).unwrap_or_else(|| self.african_line(lon, lat, y, local))
    }

    fn aotearoa(self, lon: f64, lat: f64, y: YearCe) -> Option<&'static str> {
        // He Whakaputanga began with northern rangatira. The survey's
        // nationwide outline would carry that compact to the South Island.
        let north = self == Area::Northland;
        let waikato = self == Area::Waikato
            && (174.85..=175.6).contains(&lon)
            && (-38.2..=-37.2).contains(&lat);
        Some(if y < YearCe(1280.0) {
            return None;
        } else if north && (date(1835, 10, 28)..date(1840, 2, 6)).contains(&y) {
            "He Whakaputanga · United Tribes of New Zealand"
        } else if north && (date(1840, 2, 6)..date(1840, 5, 21)).contains(&y) {
            "Te Tiriti o Waitangi · Māori authority"
        } else if y < date(1840, 5, 21) {
            "Aotearoa · iwi and hapū"
        } else if y < date(1841, 5, 3) {
            "Aotearoa · Māori authority · British claim"
        } else if waikato && (YearCe(1858.0)..date(1863, 7, 12)).contains(&y) {
            "Waikato · Kīngitanga · British claim"
        } else if waikato && (date(1863, 7, 12)..YearCe(1865.)).contains(&y) {
            "Waikato · Kīngitanga · British invasion"
        } else if y < date(1907, 9, 26) {
            "Aotearoa · Māori authority · British occupation"
        } else {
            return None;
        })
    }

    fn western_sahara(self, lon: f64, lat: f64, y: YearCe) -> Option<&'static str> {
        // The 1976 partition ran from the coast at 24° N through 13° W,
        // 23° N. The later berm must not determine the earlier division.
        let south = lat < 23. - (lon + 13.) / 2.8;
        Some(if y >= YearCe(1991.0) && self == Area::SaharaEast {
            "Western Sahara · Polisario administration"
        } else if y >= date(1979, 8, 10) {
            if self == Area::SaharaWest {
                "Western Sahara · Moroccan occupation"
            } else {
                "Western Sahara · contested control"
            }
        } else if y >= date(1976, 4, 14) {
            if south {
                "Western Sahara · Mauritanian occupation"
            } else {
                "Western Sahara · Moroccan occupation"
            }
        } else if y >= date(1975, 11, 14) {
            "Western Sahara · transitional administration"
        } else if y >= YearCe(1934.0) || (y >= date(1884, 12, 26) && in_box(DAKHLA, lon, lat)) {
            "Western Sahara · Spanish occupation"
        } else if y >= YearCe(1884.0) && (lat < 26. || y >= YearCe(1912.0)) {
            "Western Sahara · Spanish claim"
        } else {
            return None;
        })
    }

    // Capital transitions approximate the regional changes. The end of
    // occupation uses each country's own restoration of independence.
    fn baltic(self, y: YearCe) -> Option<&'static str> {
        let (start, invasion, return_date, independence, soviet, german, country) = match self {
            Area::Estonia => (
                date(1940, 6, 17),
                date(1941, 8, 28),
                date(1944, 9, 22),
                date(1991, 8, 20),
                "Estonia · Soviet occupation",
                "Estonia · Nazi German occupation",
                "Estonia",
            ),
            Area::Latvia => (
                date(1940, 6, 17),
                date(1941, 7, 1),
                date(1944, 10, 13),
                date(1991, 8, 21),
                "Latvia · Soviet occupation",
                "Latvia · Nazi German occupation",
                "Latvia",
            ),
            Area::Lithuania => (
                date(1940, 6, 15),
                date(1941, 6, 24),
                date(1944, 7, 13),
                date(1990, 3, 11),
                "Lithuania · Soviet occupation",
                "Lithuania · Nazi German occupation",
                "Lithuania",
            ),
            _ => return None,
        };
        if !(start..YearCe(1992.)).contains(&y) {
            return None;
        }
        Some(if y >= independence {
            country
        } else if (invasion..return_date).contains(&y) {
            german
        } else {
            soviet
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Western Sahara's captions by date and place: nothing before Spain's claim of 1884, which
    /// held on paper south of 26° N, then to the north from 1912, occupation from 1934 (at
    /// Dakhla from December 1884), and the divisions since 1975.
    #[test]
    fn western_sahara_by_date_and_place() {
        use Area::{SaharaEast, SaharaWest};
        let (north, south, dakhla) = ((-12.5, 27.0), (-13.5, 22.0), (-15.93, 23.7));
        for (area, (lon, lat), year, want) in [
            (SaharaWest, south, 1883.9, None),
            (SaharaWest, south, 1884.0, Some("Spanish claim")),
            (SaharaWest, south, 1900.0, Some("Spanish claim")),
            (SaharaWest, dakhla, 1884.5, Some("Spanish claim")),
            (SaharaWest, dakhla, 1885.0, Some("Spanish occupation")),
            (SaharaWest, north, 1850.0, None),
            (SaharaWest, north, 1900.0, None),
            (SaharaWest, (-12.5, 26.0), 1900.0, None),
            (SaharaWest, north, 1912.0, Some("Spanish claim")),
            (SaharaWest, north, 1933.0, Some("Spanish claim")),
            (SaharaWest, north, 1934.0, Some("Spanish occupation")),
            (SaharaWest, south, 1975.5, Some("Spanish occupation")),
            (
                SaharaWest,
                south,
                1976.0,
                Some("transitional administration"),
            ),
            (SaharaWest, south, 1978.0, Some("Mauritanian occupation")),
            (SaharaWest, north, 1978.0, Some("Moroccan occupation")),
            (SaharaWest, south, 1985.0, Some("Moroccan occupation")),
            (SaharaEast, north, 1985.0, Some("contested control")),
            (SaharaEast, north, 1991.0, Some("Polisario administration")),
            (SaharaWest, north, 2026.0, Some("Moroccan occupation")),
        ] {
            let got = area.western_sahara(lon, lat, YearCe(year));
            assert_eq!(
                got,
                want.map(|w| format!("Western Sahara · {w}")).as_deref(),
                "{lat} {lon} in {year}"
            );
        }
    }
}
