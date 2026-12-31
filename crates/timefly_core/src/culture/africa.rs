//! Regional histories for the flight captions. Modern outlines constrain
//! the lookup, with smaller historical regions inside them. See the political
//! README for the conventions, including the limits of the Zululand sample.

use super::dated::{At, NO, Row, Says::By, Says::Text, always, below, first, since};
use super::territories::{Area, date};
use crate::deep_time::YearCe;
use Area::*;

/// Oman took Fort Jesus after the long siege.
const MOMBASA_TAKEN: YearCe = date(1698, 12, 13);
/// The Portuguese took Fort Jesus back from Oman for twenty months.
const MOMBASA_RETAKEN: YearCe = date(1728, 3, 12);
const MOMBASA_LOST: YearCe = date(1729, 11, 26);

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
    fn political(self, y: YearCe, local: bool) -> Option<&'static str> {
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
            return Some(if y >= YearCe(1897.0) {
                "Zululand · Natal · British colonial rule"
            } else if y >= date(1887, 5, 19) {
                "Zululand · British colonial rule"
            } else if y >= YearCe(1883.0) {
                "Zululand · contested rule"
            } else if y >= date(1879, 9, 2) {
                "Zululand · British partition"
            } else if y >= date(1879, 1, 11) {
                "Zulu Kingdom · British invasion"
            } else if y >= YearCe(1816.0) {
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
        } else if y >= YearCe(1839.0) {
            "Republic of Natalia"
        } else if self == Self::KwaDukuza && y >= YearCe(1825.0) {
            "Zulu Kingdom"
        } else if self == Self::PortNatal && y >= YearCe(1824.0) {
            "Port Natal · trading settlement"
        } else {
            return None;
        })
    }
}

fn zululand(lon: f64, lat: f64) -> bool {
    natal(lon, lat) == NatalRegion::Zululand
}

fn kwadukuza(lon: f64, lat: f64) -> bool {
    natal(lon, lat) == NatalRegion::KwaDukuza
}

fn port_natal(lon: f64, lat: f64) -> bool {
    natal(lon, lat) == NatalRegion::PortNatal
}

/// The chronology places three distinct sites on the same nine-country polygon. Keep their
/// arrivals in the archaeological areas instead.
fn limpopo(at: At) -> Option<&'static str> {
    Some(match at.y.0 {
        ..1000. => "Schroda · Shashe–Limpopo confluence",
        1020.0..1220.0 => "K2 · Shashe–Limpopo confluence",
        1220.0.. => "Mapungubwe · Limpopo Valley",
        _ => "Farming communities · Limpopo Valley",
    })
}

/// The peoples of southern and western Africa's areas (read in order).
const CULTURES: &[Row] = &[
    since(
        &[SouthAfrica, Botswana, Zimbabwe],
        YearCe(900.),
        By(limpopo),
    )
    .until(YearCe(1300.))
    .lon(28.95, 29.75)
    .lat(-22.55, -21.85),
    since(
        &[Botswana],
        YearCe(700.),
        Text("Toutswe · Eastern Botswana"),
    )
    .until(YearCe(1300.))
    .lon(26.45, 28.25)
    .lat(-23.4, -21.6),
    since(&[KwaZuluNatal], YearCe(1816.), Text("amaZulu · Zululand")).place(zululand),
    since(&[KwaZuluNatal], YearCe(1825.), Text("amaZulu · KwaDukuza")).place(kwadukuza),
    since(
        &[KwaZuluNatal],
        YearCe(1824.),
        Text("amaZulu and other communities · eThekwini"),
    )
    .place(port_natal),
    since(
        &[KwaZuluNatal],
        date(1994, 4, 27),
        Text("amaZulu and other communities · KwaZulu-Natal"),
    ),
    since(
        &[KwaZuluNatal],
        YearCe(1500.),
        Text("Nguni-speaking communities · Southeast Africa"),
    ),
    since(
        &[Gauteng],
        YearCe(1500.),
        Text("Sotho-Tswana communities · Highveld"),
    ),
    since(
        &[EasternCape],
        YearCe(1700.),
        Text("abaThembu · Mthatha region"),
    )
    .place(mthatha),
    since(
        &[EasternCape],
        YearCe(1500.),
        Text("Xhosa-speaking communities · Eastern Cape"),
    )
    .lon(26., NO),
    since(
        &[WesternCape],
        YearCe(1000.),
        Text("Khoekhoe communities · Cape Peninsula and surrounds"),
    )
    .lon(-NO, below(19.5))
    .lat(-NO, below(-33.)),
    since(&[Lesotho], YearCe(1822.), Text("Basotho · Lesotho")),
    since(
        &[Lesotho],
        YearCe(1500.),
        Text("Sotho-speaking communities · Maloti Mountains"),
    ),
    since(&[Eswatini], YearCe(1800.), Text("emaSwati · Eswatini")),
    since(
        &[Zimbabwe],
        YearCe(1050.),
        Text("Great Zimbabwe · Ancestral Shona communities"),
    )
    .until(YearCe(1500.))
    .place(great_zimbabwe),
    since(
        &[Zimbabwe],
        YearCe(1500.),
        Text("Shona communities · Great Zimbabwe"),
    )
    .place(great_zimbabwe),
    since(
        &[Zimbabwe],
        YearCe(1760.),
        Text("Shona communities · Northern Zimbabwe"),
    )
    .lat(-18.8, NO)
    .lon(29.5, NO),
    since(
        &[Zimbabwe],
        YearCe(1840.),
        Text("Ndebele communities · Matabeleland"),
    )
    .lat(-NO, below(-18.8))
    .lon(-NO, 29.3),
    since(&[Asante], YearCe(1901.), Text("Asante · Kumasi region")),
    since(
        &[Asante],
        YearCe(1500.),
        Text("Akan communities · Forest region"),
    )
    .until(YearCe(1701.)),
    since(
        &[Kinshasa],
        YearCe(1600.),
        Text("Teke and Humbu communities · Pool Malebo"),
    ),
];

fn natal_line(at: At) -> Option<&'static str> {
    natal(at.lon, at.lat).political(at.y, at.local)
}

fn cape_colony(at: At) -> Option<&'static str> {
    Some(match at.y.0 {
        ..1795. => "Cape Colony · Dutch East India Company",
        1795.0..1803.0 => "Cape Colony · British occupation",
        1803.0..1806.0 => "Cape Colony · Batavian Republic",
        _ => "Cape Colony · British colonial rule",
    })
}

const SOUTH_AFRICA: &[Area] = &[SouthAfrica, Gauteng, WesternCape, EasternCape];

/// The states and rule over southern, eastern and western Africa's areas (read in order).
const LINES: &[Row] = &[
    since(
        &[KwaZuluNatal],
        date(1977, 2, 1),
        Text("KwaZulu · South Africa · apartheid homeland"),
    )
    .until(date(1994, 4, 27))
    .lon(31.3, 31.55)
    .lat(-28.4, -28.2)
    .local(),
    always(&[KwaZuluNatal], By(natal_line)),
    since(
        &[EasternCape],
        date(1976, 10, 26),
        Text("Transkei · South Africa · apartheid homeland"),
    )
    .until(date(1994, 4, 27))
    .place(mthatha),
    since(&[Gauteng], YearCe(1995.), Text("Gauteng · South Africa")).local(),
    since(
        &[WesternCape],
        date(1994, 4, 27),
        Text("Western Cape · South Africa"),
    )
    .local(),
    since(
        &[EasternCape],
        date(1994, 4, 27),
        Text("Eastern Cape · South Africa"),
    )
    .local(),
    since(SOUTH_AFRICA, date(1961, 5, 31), Text("South Africa")),
    since(
        SOUTH_AFRICA,
        date(1910, 5, 31),
        Text("Union of South Africa"),
    ),
    since(&[WesternCape], date(1652, 4, 6), By(cape_colony))
        .lon(-NO, below(19.5))
        .lat(-NO, below(-33.)),
    since(
        &[EasternCape],
        YearCe(1885.),
        Text("Thembuland · Cape Colony"),
    )
    .place(mthatha),
    since(&[EasternCape], YearCe(1700.), Text("Thembuland")).place(mthatha),
    since(&[Lesotho], date(1966, 10, 4), Text("Lesotho")),
    since(&[Lesotho], YearCe(1868.), Text("Basutoland · British rule")),
    since(&[Lesotho], YearCe(1822.), Text("Basotho Kingdom")),
    since(&[Eswatini], date(2018, 4, 19), Text("Eswatini")),
    since(&[Eswatini], date(1968, 9, 6), Text("Swaziland")),
    since(&[Zimbabwe], date(1980, 4, 18), Text("Zimbabwe")),
    since(
        &[Zimbabwe],
        date(1965, 11, 11),
        Text("Rhodesia · unrecognised government"),
    )
    .until(date(1979, 6, 1)),
    since(
        &[Zimbabwe],
        date(1979, 6, 1),
        Text("Zimbabwe Rhodesia · unrecognised government"),
    )
    .until(date(1979, 12, 12)),
    since(
        &[Zimbabwe],
        YearCe(1923.),
        Text("Southern Rhodesia · British colonial rule"),
    ),
    since(
        &[Zimbabwe],
        YearCe(1890.),
        Text("British South Africa Company administration"),
    )
    .place(great_zimbabwe),
    since(&[Zimbabwe], YearCe(1100.), Text("Kingdom of Zimbabwe"))
        .until(YearCe(1450.))
        .place(great_zimbabwe),
    since(&[Botswana], date(1966, 9, 30), Text("Botswana")),
    since(&[Mozambique], date(1975, 6, 25), Text("Mozambique")),
    since(&[Malawi], date(1964, 7, 6), Text("Malawi")),
    since(&[Zambia], date(1964, 10, 24), Text("Zambia")),
    since(&[Namibia], date(1990, 3, 21), Text("Namibia")),
    since(&[Asante], YearCe(1701.), Text("Asante Kingdom")).until(YearCe(1896.)),
    since(
        &[Asante],
        YearCe(1896.),
        Text("Asante · British occupation"),
    )
    .until(YearCe(1902.)),
    since(
        &[Asante],
        YearCe(1902.),
        Text("Ashanti Colony · British rule"),
    )
    .until(date(1957, 3, 6)),
    since(&[Kampala], YearCe(1300.), Text("Kingdom of Buganda")).until(YearCe(1894.)),
    since(
        &[Kampala],
        YearCe(1894.),
        Text("Buganda · Uganda Protectorate"),
    )
    .until(date(1962, 10, 9)),
    since(
        &[Mombasa],
        YearCe(1300.),
        Text("Mombasa · Swahili city-state"),
    )
    .until(YearCe(1593.)),
    since(&[Mombasa], YearCe(1593.), Text("Mombasa · Portuguese rule")).until(MOMBASA_TAKEN),
    since(&[Mombasa], MOMBASA_TAKEN, Text("Mombasa · Omani rule")).until(MOMBASA_RETAKEN),
    since(
        &[Mombasa],
        MOMBASA_RETAKEN,
        Text("Mombasa · Portuguese rule"),
    )
    .until(MOMBASA_LOST),
    since(&[Mombasa], MOMBASA_LOST, Text("Mombasa · Omani rule")).until(YearCe(1741.)),
    since(&[Mombasa], YearCe(1741.), Text("Mombasa · Mazrui dynasty")).until(YearCe(1837.)),
    since(&[Mombasa], YearCe(1837.), Text("Mombasa · Omani rule")).until(YearCe(1856.)),
    since(
        &[Mombasa],
        YearCe(1856.),
        Text("Mombasa · Sultanate of Zanzibar"),
    )
    .until(YearCe(1888.)),
];

impl Area {
    pub(super) fn african_culture(self, lon: f64, lat: f64, y: YearCe) -> Option<&'static str> {
        let at = At {
            area: self,
            lon,
            lat,
            y,
            local: false,
        };
        first(CULTURES, at).flatten()
    }

    pub(super) fn african_line(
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
        first(LINES, at).flatten()
    }
}

#[cfg(test)]
pub(super) const ROWS: [(&str, &[Row]); 2] =
    [("african cultures", CULTURES), ("african lines", LINES)];
