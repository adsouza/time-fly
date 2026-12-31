//! Wales and Ireland under English, then British, occupation (Tony, 17
//! December 2026): Wales from Edward I's conquest in 1283 to the present;
//! the Pale round Dublin from Henry II's landing in 1171 and the rest of
//! Ireland from the end of the Nine Years' War in 1603, until the Irish Free
//! State; Northern Ireland until the Good Friday Agreement's referendum put
//! its status to a vote in 1998. Scotland joined by treaty in 1707 and is
//! not occupied. The rules sit in the colony table (`colonies`); this module
//! names the parts the survey's present-day countries do not, and fills the
//! survey's blank years in the British Isles. Dates and sources in
//! data/culture/political/README.md.

use super::empires::inside;
use super::territories::date;
use crate::deep_time::YearCe;

/// Wales, with Anglesey, along the border with England from the Dee to
/// the Wye.
const WALES: &[[f64; 2]] = &[
    [-3.27, 53.38],
    [-3.05, 53.22],
    [-2.93, 53.17],
    [-2.9, 53.1],
    [-2.73, 52.98],
    [-3.05, 52.93],
    [-3.13, 52.85],
    [-3.05, 52.7],
    [-3.03, 52.55],
    [-2.98, 52.32],
    [-3.08, 52.15],
    [-3.05, 52.0],
    [-2.98, 51.92],
    [-2.65, 51.83],
    [-2.67, 51.64],
    [-2.7, 51.58],
    [-3.0, 51.45],
    [-3.2, 51.38],
    [-3.6, 51.36],
    [-4.3, 51.5],
    [-4.95, 51.55],
    [-5.4, 51.68],
    [-5.4, 51.92],
    [-4.7, 52.14],
    [-4.15, 52.45],
    [-4.85, 52.7],
    [-4.8, 53.0],
    [-4.75, 53.32],
    [-4.3, 53.47],
    [-3.8, 53.37],
    [-3.5, 53.38],
];

/// The Pale about 1500: Dublin and the lands to Dalkey, Naas, Kilcullen,
/// Trim, Kells, Ardee and Dundalk, where English rule held.
const PALE: &[[f64; 2]] = &[
    [-6.05, 53.27],
    [-6.2, 53.24],
    [-6.37, 53.28],
    [-6.66, 53.21],
    [-6.78, 53.12],
    [-6.85, 53.3],
    [-6.9, 53.45],
    [-6.95, 53.6],
    [-6.95, 53.75],
    [-6.6, 53.9],
    [-6.4, 54.02],
    [-6.2, 53.98],
    [-6.05, 53.6],
    [-6.0, 53.35],
];

/// Northern Ireland: the six counties along the border from Lough Foyle to
/// Carlingford Lough, with Rathlin.
const NORTHERN_IRELAND: &[[f64; 2]] = &[
    [-6.97, 55.22],
    [-7.25, 55.06],
    [-7.37, 55.03],
    [-7.42, 54.94],
    [-7.5, 54.83],
    [-7.55, 54.75],
    [-7.85, 54.68],
    [-7.83, 54.55],
    [-8.12, 54.47],
    [-8.15, 54.42],
    [-7.88, 54.29],
    [-7.7, 54.2],
    [-7.4, 54.12],
    [-7.3, 54.15],
    [-7.18, 54.24],
    [-7.03, 54.42],
    [-6.85, 54.29],
    [-6.7, 54.2],
    [-6.62, 54.06],
    [-6.45, 54.07],
    [-6.3, 54.1],
    [-6.08, 54.02],
    [-5.4, 54.15],
    [-5.4, 54.85],
    [-5.9, 55.15],
    [-6.12, 55.33],
    [-6.35, 55.33],
];

/// The island of Ireland, clear of Man, Kintyre and Pembroke.
const IRELAND: &[[f64; 2]] = &[
    [-10.8, 51.2],
    [-6.3, 51.9],
    [-5.9, 52.9],
    [-5.95, 53.4],
    [-5.3, 54.0],
    [-5.35, 54.9],
    [-5.9, 55.15],
    [-6.15, 55.35],
    [-7.5, 55.5],
    [-10.8, 55.5],
];

/// Ulster's nine counties, south to Bundoran, Cavan and Carlingford.
const ULSTER: &[[f64; 2]] = &[
    [-10.8, 55.6],
    [-5.3, 55.6],
    [-5.3, 54.0],
    [-6.2, 54.03],
    [-6.6, 53.95],
    [-7.0, 53.85],
    [-7.35, 53.75],
    [-7.8, 53.95],
    [-8.15, 54.2],
    [-8.3, 54.47],
    [-10.8, 54.47],
];

/// Connacht, west of the Shannon and north of Clare.
const CONNACHT: &[[f64; 2]] = &[
    [-10.8, 54.47],
    [-8.3, 54.47],
    [-8.15, 54.2],
    [-7.8, 53.95],
    [-7.95, 53.7],
    [-7.94, 53.42],
    [-8.22, 53.09],
    [-8.9, 53.08],
    [-9.2, 53.12],
    [-10.8, 53.0],
];

/// Munster, south of Galway Bay and Lough Derg, west of Kilkenny and
/// Waterford Harbour.
const MUNSTER: &[[f64; 2]] = &[
    [-10.8, 53.0],
    [-9.2, 53.12],
    [-8.9, 53.08],
    [-8.22, 53.09],
    [-7.95, 53.05],
    [-7.55, 52.95],
    [-7.5, 52.6],
    [-7.4, 52.35],
    [-6.95, 52.2],
    [-6.95, 51.2],
    [-10.8, 51.2],
];

/// Scotland north of the Solway and the Tweed, with the Rhinns of Galloway,
/// Kintyre and the isles, clear of Ulster.
const SCOTLAND: &[[f64; 2]] = &[
    [-4.0, 54.55],
    [-3.45, 54.85],
    [-3.05, 54.98],
    [-2.48, 55.36],
    [-2.03, 55.8],
    [-1.5, 55.9],
    [-0.5, 61.5],
    [-9.0, 61.5],
    [-9.0, 57.0],
    [-6.6, 55.75],
    [-6.0, 55.45],
    [-5.6, 55.2],
    [-5.2, 54.55],
];

/// Great Britain and its islands south of Scotland, Man excepted.
const SOUTH_BRITAIN: [f64; 4] = [-6.5, 49.8, 2.0, 55.9];
const MAN: [f64; 4] = [-4.85, 54.03, -4.3, 54.42];

fn in_box([w, s, e, n]: [f64; 4], lon: f64, lat: f64) -> bool {
    w <= lon && lon <= e && s <= lat && lat <= n
}

/// The colony-table name for the parts of the British Isles that the
/// survey's present-day countries do not tell apart.
pub(super) fn region(lon: f64, lat: f64) -> Option<&'static str> {
    [
        ("Wales", WALES),
        ("the Pale", PALE),
        ("Northern Ireland", NORTHERN_IRELAND),
    ]
    .into_iter()
    .find(|(_, outline)| inside(outline, lon, lat))
    .map(|(name, _)| name)
}

/// The day Northern Ireland was made, by the Government of Ireland Act.
const PARTITION: YearCe = date(1921, 5, 3);

/// The name an occupied part reads by where the survey's line leaves none,
/// as from high up once the occupier's own state is dropped.
pub(super) fn own_name(country: &str, year: YearCe) -> Option<&'static str> {
    match country {
        "Wales" => Some("Wales"),
        "Northern Ireland" if year >= PARTITION => Some("Northern Ireland"),
        "Northern Ireland" | "the Pale" | "Ireland" => Some("Ireland"),
        _ => None,
    }
}

/// Where the survey names no state in the British Isles: the kingdoms of
/// England (from Æthelstan, 927) and Scotland (from Carham, 1018) until
/// their union, and Ireland's provinces until the English conquest. The
/// survey's Norse Dublin also reads "Kingdom of Norway", which never held
/// it; that line goes.
pub(super) fn fill(labels: Vec<String>, (lon, lat, year): (f64, f64, YearCe)) -> Vec<String> {
    let in_ireland = inside(IRELAND, lon, lat);
    let labels: Vec<String> = labels
        .into_iter()
        .filter(|l| !(in_ireland && l == "Kingdom of Norway"))
        .collect();
    if !labels.is_empty() {
        return labels;
    }
    let state = if in_ireland {
        province(lon, lat, year)
    } else {
        kingdom(lon, lat, year)
    };
    state.map(|s| vec![s.to_owned()]).unwrap_or_default()
}

/// The years Ireland's provinces name a blank line: from the earliest
/// record of the provincial kingdoms to the end of the Nine Years' War.
const PROVINCES: (YearCe, YearCe) = (YearCe(600.), date(1603, 3, 30));

fn province(lon: f64, lat: f64, year: YearCe) -> Option<&'static str> {
    if !(PROVINCES.0..PROVINCES.1).contains(&year) {
        return None;
    }
    let named = [
        ("Ulster", ULSTER),
        ("Connacht", CONNACHT),
        ("Munster", MUNSTER),
    ]
    .into_iter()
    .find(|(_, outline)| inside(outline, lon, lat))
    .map(|(name, _)| name);
    Some(named.unwrap_or("Leinster"))
}

const UNION: YearCe = date(1707, 5, 1);

fn kingdom(lon: f64, lat: f64, year: YearCe) -> Option<&'static str> {
    if year >= UNION || !in_box(SOUTH_BRITAIN, lon, lat) && !inside(SCOTLAND, lon, lat) {
        return None;
    }
    if inside(SCOTLAND, lon, lat) {
        return (year >= YearCe(1018.0)).then_some("Kingdom of Scotland");
    }
    let english = year >= YearCe(927.0) && !inside(WALES, lon, lat) && !in_box(MAN, lon, lat);
    english.then_some("Kingdom of England")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_are_told_apart() {
        assert_eq!(region(-4.27, 53.14), Some("Wales"));
        assert_eq!(region(-3.18, 51.48), Some("Wales"));
        assert_eq!(region(-2.89, 53.19), None, "Chester is English");
        assert_eq!(region(-2.71, 51.81), Some("Wales"), "Monmouth");
        assert_eq!(region(-6.26, 53.35), Some("the Pale"));
        assert_eq!(region(-7.25, 52.65), None, "Kilkenny lay outside the Pale");
        assert_eq!(region(-5.93, 54.6), Some("Northern Ireland"));
        assert_eq!(region(-7.31, 55.0), Some("Northern Ireland"), "Derry");
        assert_eq!(region(-7.23, 54.18), None, "Clones is in Monaghan");
        assert_eq!(region(-6.4, 54.0), Some("the Pale"), "Dundalk");
        assert_eq!(region(-6.93, 52.84), None, "Carlow");
        assert_eq!(region(-5.8, 55.31), None, "the Mull of Kintyre");
    }

    #[test]
    fn blank_lines_name_the_kingdom_or_province() {
        let fill_at = |lon, lat, year| fill(vec![], (lon, lat, year));
        assert_eq!(fill_at(-0.13, 51.51, YearCe(1026.)), ["Kingdom of England"]);
        assert_eq!(fill_at(-0.13, 51.51, YearCe(900.)), Vec::<String>::new());
        assert_eq!(
            fill_at(-3.19, 55.95, YearCe(1026.)),
            ["Kingdom of Scotland"]
        );
        assert_eq!(fill_at(-3.19, 55.95, YearCe(940.)), Vec::<String>::new());
        assert_eq!(fill_at(-4.27, 53.14, YearCe(1026.)), Vec::<String>::new());
        assert_eq!(fill_at(-4.48, 54.15, YearCe(1026.)), Vec::<String>::new());
        assert_eq!(fill_at(-9.05, 53.27, YearCe(1526.)), ["Connacht"]);
        assert_eq!(fill_at(-8.47, 54.27, YearCe(1526.)), ["Connacht"]);
        assert_eq!(fill_at(-7.31, 55.0, YearCe(1526.)), ["Ulster"]);
        assert_eq!(fill_at(-5.93, 54.6, YearCe(1026.)), ["Ulster"]);
        assert_eq!(fill_at(-8.47, 51.9, YearCe(1026.)), ["Munster"]);
        assert_eq!(fill_at(-6.26, 53.35, YearCe(1026.)), ["Leinster"]);
        assert_eq!(fill_at(-9.05, 53.27, YearCe(1700.)), Vec::<String>::new());
        let norse = ["Kingdom of Dublin", "Kingdom of Norway"].map(String::from);
        assert_eq!(
            fill(norse.to_vec(), (-6.26, 53.35, YearCe(1026.))),
            ["Kingdom of Dublin"]
        );
        let isles = ["Sodor", "Kingdom of Norway"].map(String::from);
        assert_eq!(fill(isles.to_vec(), (-6.39, 58.21, YearCe(1100.))), isles);
    }
}
