//! Regional histories for the flight captions. Modern outlines constrain
//! the lookup, with smaller historical regions inside them. See the political
//! README for the conventions, including the limits of the Zululand sample.

use super::territories::{Area, date};

fn mthatha(lon: f64, lat: f64) -> bool {
    (28.4..=29.1).contains(&lon) && (-31.9..=-31.25).contains(&lat)
}

fn great_zimbabwe(lon: f64, lat: f64) -> bool {
    (30.4..=31.5).contains(&lon) && (-20.8..=-19.6).contains(&lat)
}

#[derive(PartialEq)]
enum NatalRegion {
    Zululand,
    KwaDukuza,
    PortNatal,
    SouthernNatal,
    Other,
}

fn natal(lon: f64, lat: f64) -> NatalRegion {
    // The historical core north of the lower Thukela, including Ulundi
    // and Isandlwana. Do not equate the modern province with the kingdom.
    if (31.15..=31.45).contains(&lon) && (-29.5..=-29.2).contains(&lat) {
        NatalRegion::KwaDukuza
    } else if (30.85..=31.15).contains(&lon) && (-30.05..=-29.68).contains(&lat) {
        NatalRegion::PortNatal
    } else if (30.35..=32.6).contains(&lon)
        && (-29.2..=-27.3).contains(&lat)
        && lat >= -28.5 - (lon - 30.6) * 0.57
    {
        NatalRegion::Zululand
    } else if lat < -29.5 && lon >= 29.8 {
        NatalRegion::SouthernNatal
    } else {
        NatalRegion::Other
    }
}

impl NatalRegion {
    fn political(self, y: f64, local: bool) -> Option<&'static str> {
        if y >= date(1910, 5, 31) {
            return Some(if y < date(1961, 5, 31) {
                if local {
                    "Natal · Union of South Africa"
                } else {
                    "Union of South Africa"
                }
            } else if !local {
                "South Africa"
            } else if y >= date(1994, 4, 27) {
                "KwaZulu-Natal · South Africa"
            } else {
                "Natal · South Africa"
            });
        }
        if self == Self::Zululand {
            return Some(if y >= 1897. {
                "Zululand · Natal · British colonial rule"
            } else if y >= date(1887, 5, 19) {
                "Zululand · British colonial rule"
            } else if y >= 1883. {
                "Zululand · contested rule"
            } else if y >= date(1879, 9, 2) {
                "Zululand · British partition"
            } else if y >= date(1879, 1, 11) {
                "Zulu Kingdom · British invasion"
            } else if y >= 1816. {
                "Zulu Kingdom"
            } else {
                return None;
            });
        }
        if self == Self::Other {
            return None;
        }
        Some(if y >= date(1843, 9, 28) {
            "Natal · British colonial rule"
        } else if y >= 1839. {
            "Republic of Natalia"
        } else if self == Self::KwaDukuza && y >= 1825. {
            "Zulu Kingdom"
        } else if self == Self::PortNatal && y >= 1824. {
            "Port Natal · trading settlement"
        } else {
            return None;
        })
    }
}

impl Area {
    pub(super) fn african_culture(self, lon: f64, lat: f64, y: f64) -> Option<&'static str> {
        use Area::*;
        // The chronology places three distinct sites on the same nine-country
        // polygon. Keep their arrivals in the archaeological areas instead.
        if matches!(self, SouthAfrica | Botswana | Zimbabwe)
            && (28.95..=29.75).contains(&lon)
            && (-22.55..=-21.85).contains(&lat)
            && (900.0..1300.0).contains(&y)
        {
            return Some(match y {
                ..1000. => "Schroda · Shashe–Limpopo confluence",
                1020.0..1220.0 => "K2 · Shashe–Limpopo confluence",
                1220.0.. => "Mapungubwe · Limpopo Valley",
                _ => "Farming communities · Limpopo Valley",
            });
        }
        Some(match self {
            Botswana
                if (700.0..1300.0).contains(&y)
                    && (26.45..=28.25).contains(&lon)
                    && (-23.4..=-21.6).contains(&lat) =>
            {
                "Toutswe · Eastern Botswana"
            }
            KwaZuluNatal if y >= 1816. && natal(lon, lat) == NatalRegion::Zululand => {
                "amaZulu · Zululand"
            }
            KwaZuluNatal if y >= 1825. && natal(lon, lat) == NatalRegion::KwaDukuza => {
                "amaZulu · KwaDukuza"
            }
            KwaZuluNatal if y >= 1824. && natal(lon, lat) == NatalRegion::PortNatal => {
                "amaZulu and other communities · eThekwini"
            }
            KwaZuluNatal if y >= date(1994, 4, 27) => {
                "amaZulu and other communities · KwaZulu-Natal"
            }
            KwaZuluNatal if y >= 1500. => "Nguni-speaking communities · Southeast Africa",
            Gauteng if y >= 1500. => "Sotho-Tswana communities · Highveld",
            EasternCape if y >= 1700. && mthatha(lon, lat) => "abaThembu · Mthatha region",
            EasternCape if y >= 1500. && lon >= 26. => "Xhosa-speaking communities · Eastern Cape",
            WesternCape if y >= 1000. && lon < 19.5 && lat < -33. => {
                "Khoekhoe communities · Cape Peninsula and surrounds"
            }
            Lesotho if y >= 1822. => "Basotho · Lesotho",
            Lesotho if y >= 1500. => "Sotho-speaking communities · Maloti Mountains",
            Eswatini if y >= 1800. => "emaSwati · Eswatini",
            Zimbabwe if (1050.0..1500.0).contains(&y) && great_zimbabwe(lon, lat) => {
                "Great Zimbabwe · Ancestral Shona communities"
            }
            Zimbabwe if y >= 1500. && great_zimbabwe(lon, lat) => {
                "Shona communities · Great Zimbabwe"
            }
            Zimbabwe if y >= 1760. && lat >= -18.8 && lon >= 29.5 => {
                "Shona communities · Northern Zimbabwe"
            }
            Zimbabwe if y >= 1840. && lat < -18.8 && lon <= 29.3 => {
                "Ndebele communities · Matabeleland"
            }
            Asante if y >= 1901. => "Asante · Kumasi region",
            Asante if (1500.0..1701.0).contains(&y) => "Akan communities · Forest region",
            Kinshasa if y >= 1600. => "Teke and Humbu communities · Pool Malebo",
            _ => return None,
        })
    }

    pub(super) fn african_line(
        self,
        lon: f64,
        lat: f64,
        y: f64,
        local: bool,
    ) -> Option<&'static str> {
        use Area::*;
        Some(match self {
            KwaZuluNatal
                if local
                    && (date(1977, 2, 1)..date(1994, 4, 27)).contains(&y)
                    && (31.3..=31.55).contains(&lon)
                    && (-28.4..=-28.2).contains(&lat) =>
            {
                "KwaZulu · South Africa · apartheid homeland"
            }
            KwaZuluNatal => return natal(lon, lat).political(y, local),
            EasternCape
                if mthatha(lon, lat) && (date(1976, 10, 26)..date(1994, 4, 27)).contains(&y) =>
            {
                "Transkei · South Africa · apartheid homeland"
            }
            Gauteng if local && y >= 1995. => "Gauteng · South Africa",
            WesternCape if local && y >= date(1994, 4, 27) => "Western Cape · South Africa",
            EasternCape if local && y >= date(1994, 4, 27) => "Eastern Cape · South Africa",
            SouthAfrica | Gauteng | WesternCape | EasternCape if y >= date(1961, 5, 31) => {
                "South Africa"
            }
            SouthAfrica | Gauteng | WesternCape | EasternCape if y >= date(1910, 5, 31) => {
                "Union of South Africa"
            }
            WesternCape if lon < 19.5 && lat < -33. && y >= date(1652, 4, 6) => match y {
                ..1795. => "Cape Colony · Dutch East India Company",
                1795.0..1803.0 => "Cape Colony · British occupation",
                1803.0..1806.0 => "Cape Colony · Batavian Republic",
                _ => "Cape Colony · British colonial rule",
            },
            EasternCape if mthatha(lon, lat) && y >= 1700. => {
                if y >= 1885. {
                    "Thembuland · Cape Colony"
                } else {
                    "Thembuland"
                }
            }
            Lesotho if y >= date(1966, 10, 4) => "Lesotho",
            Lesotho if y >= 1868. => "Basutoland · British rule",
            Lesotho if y >= 1822. => "Basotho Kingdom",
            Eswatini if y >= date(2018, 4, 19) => "Eswatini",
            Eswatini if y >= date(1968, 9, 6) => "Swaziland",
            Zimbabwe if y >= date(1980, 4, 18) => "Zimbabwe",
            Zimbabwe if (date(1965, 11, 11)..date(1979, 6, 1)).contains(&y) => {
                "Rhodesia · unrecognised government"
            }
            Zimbabwe if (date(1979, 6, 1)..date(1979, 12, 12)).contains(&y) => {
                "Zimbabwe Rhodesia · unrecognised government"
            }
            Zimbabwe if y >= 1923. => "Southern Rhodesia · British colonial rule",
            Zimbabwe if y >= 1890. && great_zimbabwe(lon, lat) => {
                "British South Africa Company administration"
            }
            Zimbabwe if (1100.0..1450.0).contains(&y) && great_zimbabwe(lon, lat) => {
                "Kingdom of Zimbabwe"
            }
            Botswana if y >= date(1966, 9, 30) => "Botswana",
            Mozambique if y >= date(1975, 6, 25) => "Mozambique",
            Malawi if y >= date(1964, 7, 6) => "Malawi",
            Zambia if y >= date(1964, 10, 24) => "Zambia",
            Namibia if y >= date(1990, 3, 21) => "Namibia",
            Asante if (1701.0..1896.0).contains(&y) => "Asante Kingdom",
            Asante if (1896.0..1902.0).contains(&y) => "Asante · British occupation",
            Asante if (1902.0..date(1957, 3, 6)).contains(&y) => "Ashanti Colony · British rule",
            Kampala if (1300.0..1894.0).contains(&y) => "Kingdom of Buganda",
            Kampala if (1894.0..date(1962, 10, 9)).contains(&y) => "Buganda · Uganda Protectorate",
            Mombasa if (1300.0..1593.0).contains(&y) => "Mombasa · Swahili city-state",
            Mombasa if (1593.0..1699.0).contains(&y) => "Mombasa · Portuguese rule",
            Mombasa if (1699.0..1746.0).contains(&y) => "Mombasa · Omani rule",
            Mombasa if (1746.0..1837.0).contains(&y) => "Mombasa · Mazrui dynasty",
            Mombasa if (1837.0..1856.0).contains(&y) => "Mombasa · Omani rule",
            Mombasa if (1856.0..1888.0).contains(&y) => "Mombasa · Sultanate of Zanzibar",
            _ => return None,
        })
    }
}
