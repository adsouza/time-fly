//! Dated political lines for places where survey records conflate claims,
//! administration and identity. Dates and scope in data/culture/political/README.md.

use super::territories::{Area, date};

impl Area {
    pub(super) fn historical_line(
        self,
        lon: f64,
        lat: f64,
        y: f64,
        local: bool,
    ) -> Option<&'static str> {
        use Area::*;
        Some(match self {
            Separation if y >= date(2024, 12, 8) => {
                "Syria · UN separation area · Israeli military presence"
            }
            Separation if y >= date(1974, 6, 25) => "Syria · UN separation area",
            Golan | Separation if y >= date(1967, 6, 10) => {
                if local {
                    "Golan Heights · Syria · Israeli occupation"
                } else {
                    "Syria · Israeli occupation"
                }
            }
            NorthernCyprus => {
                // The July bridgehead was restricted to the Kyrenia–Nicosia
                // corridor. Famagusta and the rest of the north followed in August.
                let corridor = (33.23..=33.4).contains(&lon) && lat >= 35.18;
                let start = if corridor {
                    date(1974, 7, 22)
                } else {
                    date(1974, 8, 16)
                };
                if y < start {
                    return None;
                }
                "Cyprus · Turkish occupation"
            }
            CyprusBuffer if y >= date(1974, 8, 16) => "Cyprus · UN buffer zone",
            Abkhazia if y >= date(2008, 8, 12) => "Abkhazia · Georgia · Russian occupation",
            SouthOssetia if y >= date(2008, 8, 12) => {
                "South Ossetia · Georgia · Russian occupation"
            }
            Abkhazia if y >= date(1993, 9, 27) => {
                "Abkhazia · Georgia · de facto Abkhaz administration"
            }
            SouthOssetia if y >= date(1992, 6, 24) => {
                "South Ossetia · Georgia · de facto South Ossetian administration"
            }
            SaharaEast | SaharaWest => return self.western_sahara(lon, lat, y),
            Estonia | Latvia | Lithuania => return self.baltic(y),
            Korea if (date(1910, 8, 29)..date(1945, 8, 15)).contains(&y) => {
                "Korea · Japanese colonial rule"
            }
            Korea if y >= date(1945, 8, 15) && lat >= 38. && y < date(1948, 9, 9) => {
                if y < date(1945, 8, 24) {
                    "Korea"
                } else {
                    "Korea · Soviet administration"
                }
            }
            Korea if y >= date(1945, 8, 15) && lat < 38. && y < date(1948, 8, 15) => {
                if y < date(1945, 9, 8) {
                    "Korea"
                } else {
                    "Korea · US military administration"
                }
            }
            TimorLeste if y >= date(2002, 5, 20) => "Timor-Leste",
            TimorLeste if y >= date(1999, 10, 25) => "Timor-Leste · UN administration",
            TimorLeste if y >= date(1975, 12, 7) => "Timor-Leste · Indonesian occupation",
            TimorLeste if y >= date(1975, 11, 28) => "Timor-Leste",
            // Keep the Matsumae settlements on the Oshima Peninsula
            // distinct from the Ainu interior before direct shogunal rule.
            Hokkaido if (1500.0..1799.0).contains(&y) && (lat >= 42.2 || lon >= 141.3) => {
                "Ezo · Ainu homelands"
            }
            Ryukyu | Amami if y >= 1429. => {
                let amami = self == Amami;
                let handover = if amami {
                    date(1953, 12, 25)
                } else {
                    date(1972, 5, 15)
                };
                if y >= handover {
                    if !local {
                        "Japan"
                    } else if amami {
                        "Amami Islands · Japan"
                    } else {
                        "Okinawa · Japan"
                    }
                } else if y >= date(1945, 9, 7) {
                    if amami {
                        "Amami Islands · US administration"
                    } else {
                        "Ryūkyū Islands · US administration"
                    }
                } else if amami && y >= 1609. {
                    if y < 1871. {
                        "Amami Islands · Satsuma domain"
                    } else {
                        "Amami Islands · Japan"
                    }
                } else if y >= date(1879, 4, 4) {
                    "Okinawa · Empire of Japan"
                } else if y >= 1872. {
                    "Ryūkyū Domain · Empire of Japan"
                } else if y >= 1609. {
                    "Ryūkyū Kingdom · Satsuma overlordship"
                } else {
                    "Ryūkyū Kingdom"
                }
            }
            Araucania if (1641.0..1818.0).contains(&y) => "Mapuche territory · Spanish claim",
            Araucania if (1818.0..1862.0).contains(&y) => "Mapuche territory · Chilean claim",
            Araucania if (1862.0..1884.0).contains(&y) => "Araucanía · Chilean occupation",
            Hawaii if y >= date(1959, 8, 21) => {
                if local {
                    "Hawaiʻi · United States"
                } else {
                    "United States"
                }
            }
            Hawaii if y >= date(1900, 6, 14) => {
                if local {
                    "Territory of Hawaiʻi · United States"
                } else {
                    "United States"
                }
            }
            Hawaii if y >= date(1898, 8, 12) => "Hawaiʻi · US annexation",
            Hawaii if y >= date(1894, 7, 4) => "Republic of Hawaiʻi",
            Hawaii if y >= date(1893, 1, 17) => "Hawaiʻi · Provisional Government",
            Hawaii if (1795.0..1810.0).contains(&y) && lon < -159. => "Kingdom of Kauaʻi",
            Hawaii if y >= 1795. => "Hawaiian Kingdom",
            Hawaii if y >= 1500. => "Hawaiian chiefdoms",
            Rekohu if (1500.0..date(1835, 11, 17)).contains(&y) => "Rēkohu · Moriori",
            Rekohu if (date(1835, 11, 17)..1842.).contains(&y) => {
                "Rēkohu · Ngāti Mutunga and Ngāti Tama occupation"
            }
            Aotearoa | Northland | Waikato => return self.aotearoa(lon, lat, y),
            _ => return self.african_line(lon, lat, y, local),
        })
    }

    fn aotearoa(self, lon: f64, lat: f64, y: f64) -> Option<&'static str> {
        // He Whakaputanga began with northern rangatira. The survey's
        // nationwide outline would carry that compact to the South Island.
        let north = self == Area::Northland;
        let waikato = self == Area::Waikato
            && (174.85..=175.6).contains(&lon)
            && (-38.2..=-37.2).contains(&lat);
        Some(if y < 1280. {
            return None;
        } else if north && (date(1835, 10, 28)..date(1840, 2, 6)).contains(&y) {
            "He Whakaputanga · United Tribes of New Zealand"
        } else if north && (date(1840, 2, 6)..date(1840, 5, 21)).contains(&y) {
            "Te Tiriti o Waitangi · Māori authority"
        } else if y < date(1840, 5, 21) {
            "Aotearoa · iwi and hapū"
        } else if y < date(1841, 5, 3) {
            "Aotearoa · Māori authority · British claim"
        } else if waikato && (1858.0..date(1863, 7, 12)).contains(&y) {
            "Waikato · Kīngitanga · British claim"
        } else if waikato && (date(1863, 7, 12)..1865.).contains(&y) {
            "Waikato · Kīngitanga · British invasion"
        } else if y < date(1907, 9, 26) {
            "Aotearoa · Māori authority · Colony of New Zealand"
        } else {
            return None;
        })
    }

    fn western_sahara(self, lon: f64, lat: f64, y: f64) -> Option<&'static str> {
        // The 1976 partition ran from the coast at 24° N through 13° W,
        // 23° N. The later berm must not determine the earlier division.
        let south = lat < 23. - (lon + 13.) / 2.8;
        Some(if y >= 1991. && self == Area::SaharaEast {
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
        } else if y >= 1934. {
            "Western Sahara · Spanish colonial rule"
        } else if y >= 1884. && (lat < 26. || y >= 1912.) {
            "Western Sahara · Spanish claim"
        } else {
            return None;
        })
    }

    // Capital transitions approximate the regional changes. The end of
    // occupation uses each country's own restoration of independence.
    fn baltic(self, y: f64) -> Option<&'static str> {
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
        if !(start..1992.).contains(&y) {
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
