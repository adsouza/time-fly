//! Real aircraft types, their dated service, the runways they need and the
//! fleet tables that pick one for a field and year. Distances are metres,
//! speeds metres per second.
use crate::deep_time::CalendarYear;
use std::{collections::BTreeMap, sync::OnceLock};

/// One real type, or the documented representative of a family (the A320
/// stands for the A319/A320/A321 ceo, the MD-80 for the DC-9/MD-80 line).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Deserialize, serde::Serialize,
)]
pub enum Model {
    // 1929
    FordTrimotor,
    RyanM1,
    Boeing40,
    HandleyPageW10,
    JunkersF13,
    FokkerF7,
    Latecoere26,
    SikorskyS38,
    // Mid-century airliners
    Dc3,
    Il14,
    Dc6,
    Viscount,
    Il18,
    B707,
    Caravelle,
    // Light aircraft, floatplanes and business jets
    Cessna172,
    Caravan,
    Beaver,
    TwinOtter,
    Citation,
    // Turboprops
    An24,
    Dash8,
    Q400,
    Atr72,
    // Regional jets
    Crj900,
    E175,
    A220,
    Superjet,
    Arj21,
    // Narrowbodies
    B727,
    B737Original,
    B737Classic,
    B737Ng,
    B737Max,
    Md80,
    B757,
    A320,
    A320neo,
    A321neo,
    C919,
    Tu134,
    Tu154,
    Yak42,
    // Widebodies and Concorde
    A300,
    B767,
    A330,
    B777,
    B787,
    A350,
    B747,
    A380,
    Dc10,
    Il62,
    Concorde,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wing {
    Low,
    High,
    /// Carried on struts above the fuselage.
    Parasol,
    Biplane,
    Delta,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engines {
    /// One propeller in the nose.
    Nose,
    /// A nose engine plus one under each wing.
    Trimotor,
    /// Propellers on the wing, two or four.
    WingProps(u8),
    /// Jet pods under the wing, two or four.
    WingJets(u8),
    /// Pods on the rear fuselage: two, three (with a centre intake) or four.
    Rear(u8),
    /// Two wing pods and one through the fin (DC-10).
    WingAndFin,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tail {
    Low,
    T,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gear {
    Tailwheel,
    Tricycle,
    Floats,
    /// A flying-boat hull.
    Hull,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Wake {
    Light,
    Medium,
    Heavy,
    Super,
}
pub const PAVED: u8 = 1;
pub const GRASS: u8 = 2;
pub const WATER: u8 = 4;

/// Real proportions and operating limits of a type.
#[derive(Debug, Clone, Copy)]
pub struct Airframe {
    pub name: &'static str,
    pub length: f64,
    pub span: f64,
    pub diameter: f64,
    pub wing: Wing,
    /// Leading-edge sweep in degrees.
    pub sweep: f64,
    pub engines: Engines,
    pub tail: Tail,
    /// Upper deck: 0 none, a fraction of the length for a hump, 1 for a full second deck.
    pub deck: f64,
    pub winglets: bool,
    pub gear: Gear,
    /// Propeller diameter, 0 for jets.
    pub prop: f64,
    /// Final approach speed.
    pub approach: f64,
    /// Shortest runway the type uses in regular service (e.g. 737-800s and
    /// A320s at Gibraltar's 1,680 m, A220s at London City's 1,508 m).
    pub field: f64,
    pub surfaces: u8,
    /// First and last years in airline (or, for light types, civil) service.
    pub service: (i32, i32),
    pub wake: Wake,
    pub body: [u8; 3],
    pub paint: [u8; 3],
}

const WHITE: [u8; 3] = [233, 235, 229];
const SILVER: [u8; 3] = [186, 190, 188];
const BLUE: [u8; 3] = [29, 72, 115];
const RED: [u8; 3] = [165, 43, 40];
const AEROFLOT: [u8; 3] = [38, 74, 150];

#[allow(clippy::too_many_arguments)]
const fn jet(
    name: &'static str,
    (length, span, diameter): (f64, f64, f64),
    sweep: f64,
    engines: Engines,
    tail: Tail,
    approach: f64,
    field: f64,
    service: (i32, i32),
    wake: Wake,
    paint: [u8; 3],
) -> Airframe {
    Airframe {
        name,
        length,
        span,
        diameter,
        wing: Wing::Low,
        sweep,
        engines,
        tail,
        deck: 0.,
        winglets: false,
        gear: Gear::Tricycle,
        prop: 0.,
        approach,
        field,
        surfaces: PAVED,
        service,
        wake,
        body: WHITE,
        paint,
    }
}
#[allow(clippy::too_many_arguments)]
const fn prop(
    name: &'static str,
    (length, span, diameter): (f64, f64, f64),
    wing: Wing,
    engines: Engines,
    gear: Gear,
    prop: f64,
    approach: f64,
    field: f64,
    surfaces: u8,
    service: (i32, i32),
    body: [u8; 3],
    paint: [u8; 3],
) -> Airframe {
    Airframe {
        name,
        length,
        span,
        diameter,
        wing,
        sweep: 0.,
        engines,
        tail: Tail::Low,
        deck: 0.,
        winglets: false,
        gear,
        prop,
        approach,
        field,
        surfaces,
        service,
        wake: Wake::Light,
        body,
        paint,
    }
}

impl Model {
    pub const ALL: [Model; 54] = {
        use Model::*;
        [
            FordTrimotor,
            RyanM1,
            Boeing40,
            HandleyPageW10,
            JunkersF13,
            FokkerF7,
            Latecoere26,
            SikorskyS38,
            Dc3,
            Il14,
            Dc6,
            Viscount,
            Il18,
            B707,
            Caravelle,
            Cessna172,
            Caravan,
            Beaver,
            TwinOtter,
            Citation,
            An24,
            Dash8,
            Q400,
            Atr72,
            Crj900,
            E175,
            A220,
            Superjet,
            Arj21,
            B727,
            B737Original,
            B737Classic,
            B737Ng,
            B737Max,
            Md80,
            B757,
            A320,
            A320neo,
            A321neo,
            C919,
            Tu134,
            Tu154,
            Yak42,
            A300,
            B767,
            A330,
            B777,
            B787,
            A350,
            B747,
            A380,
            Dc10,
            Il62,
            Concorde,
        ]
    };
    /// Dimensions from the manufacturers' published data for the named variant.
    pub fn airframe(self) -> Airframe {
        use Model::*;
        match self {
            FordTrimotor | RyanM1 | Boeing40 | HandleyPageW10 | JunkersF13 | FokkerF7
            | Latecoere26 | SikorskyS38 | Dc3 | Il14 | Dc6 | Viscount | Il18 | B707 => {
                self.airframe_part_1()
            }
            Caravelle | Cessna172 | Caravan | Beaver | TwinOtter | Citation | An24 | Dash8
            | Q400 | Atr72 | Crj900 | E175 | A220 | Superjet => self.airframe_part_2(),
            Arj21 | B727 | B737Original | B737Classic | B737Ng | B737Max | Md80 | B757 | A320
            | A320neo | A321neo | C919 | Tu134 | Tu154 => self.airframe_part_3(),
            Yak42 | A300 | B767 | A330 | B777 | B787 | A350 | B747 | A380 | Dc10 | Il62
            | Concorde => self.airframe_part_4(),
        }
    }

    fn airframe_part_1(self) -> Airframe {
        use {Engines::*, Gear::*, Model::*, Wake::*, Wing::*};
        let grass = PAVED | GRASS;
        match self {
            FordTrimotor => prop(
                "Ford 5-AT Trimotor",
                (15.2, 23.7, 1.8),
                High,
                Trimotor,
                Tailwheel,
                2.7,
                28.,
                450.,
                grass,
                (1926, 1950),
                SILVER,
                [70, 72, 76],
            ),
            RyanM1 => prop(
                "Ryan M-1",
                (7.3, 11.0, 1.1),
                Parasol,
                Nose,
                Tailwheel,
                2.3,
                25.,
                300.,
                grass,
                (1926, 1932),
                [222, 205, 160],
                BLUE,
            ),
            Boeing40 => prop(
                "Boeing 40B",
                (10.1, 13.5, 1.4),
                Biplane,
                Nose,
                Tailwheel,
                2.7,
                26.,
                350.,
                grass,
                (1927, 1934),
                [214, 173, 101],
                [40, 70, 50],
            ),
            HandleyPageW10 => prop(
                "Handley Page W.10",
                (15.2, 22.9, 1.9),
                Biplane,
                WingProps(2),
                Tailwheel,
                3.2,
                25.,
                500.,
                grass,
                (1926, 1934),
                [205, 205, 195],
                BLUE,
            ),
            JunkersF13 => prop(
                "Junkers F 13",
                (9.6, 17.75, 1.5),
                Low,
                Nose,
                Tailwheel,
                2.6,
                24.,
                350.,
                grass,
                (1919, 1951),
                SILVER,
                [60, 64, 66],
            ),
            FokkerF7 => prop(
                "Fokker F.VIIb/3m",
                (14.6, 21.7, 1.9),
                High,
                Trimotor,
                Tailwheel,
                2.6,
                27.,
                450.,
                grass,
                (1925, 1946),
                [215, 210, 190],
                [120, 80, 45],
            ),
            Latecoere26 => prop(
                "Latécoère 26",
                (10.3, 13.5, 1.3),
                Parasol,
                Nose,
                Tailwheel,
                2.6,
                25.,
                350.,
                grass,
                (1926, 1933),
                [210, 214, 205],
                [44, 52, 64],
            ),
            SikorskyS38 => prop(
                "Sikorsky S-38",
                (12.3, 21.9, 1.6),
                High,
                WingProps(2),
                Hull,
                2.7,
                27.,
                600.,
                WATER,
                (1928, 1945),
                [228, 228, 218],
                BLUE,
            ),
            Dc3 => Airframe {
                wake: Medium,
                ..prop(
                    "Douglas DC-3",
                    (19.7, 29.0, 2.4),
                    Low,
                    WingProps(2),
                    Tailwheel,
                    3.5,
                    39.,
                    800.,
                    grass,
                    (1936, 2000),
                    SILVER,
                    BLUE,
                )
            },
            Il14 => Airframe {
                wake: Medium,
                ..prop(
                    "Ilyushin Il-14",
                    (22.3, 31.7, 2.8),
                    Low,
                    WingProps(2),
                    Tricycle,
                    3.8,
                    46.,
                    1000.,
                    grass,
                    (1954, 1990),
                    SILVER,
                    AEROFLOT,
                )
            },
            Dc6 => Airframe {
                wake: Medium,
                ..prop(
                    "Douglas DC-6B",
                    (32.2, 35.8, 3.4),
                    Low,
                    WingProps(4),
                    Tricycle,
                    4.1,
                    57.,
                    1500.,
                    PAVED,
                    (1947, 1980),
                    SILVER,
                    RED,
                )
            },
            Viscount => Airframe {
                wake: Medium,
                ..prop(
                    "Vickers Viscount 800",
                    (26.1, 28.6, 3.0),
                    Low,
                    WingProps(4),
                    Tricycle,
                    3.0,
                    56.,
                    1300.,
                    PAVED,
                    (1953, 1990),
                    WHITE,
                    RED,
                )
            },
            Il18 => Airframe {
                wake: Medium,
                ..prop(
                    "Ilyushin Il-18",
                    (35.9, 37.4, 3.5),
                    Low,
                    WingProps(4),
                    Tricycle,
                    4.5,
                    59.,
                    1800.,
                    PAVED,
                    (1959, 2000),
                    WHITE,
                    AEROFLOT,
                )
            },
            B707 => jet(
                "Boeing 707-320B",
                (46.6, 44.4, 3.8),
                35.,
                WingJets(4),
                Tail::Low,
                72.,
                2400.,
                (1958, 2013),
                Heavy,
                BLUE,
            ),
            _ => unreachable!("routed by Model::airframe"),
        }
    }

    fn airframe_part_2(self) -> Airframe {
        use {Engines::*, Gear::*, Model::*, Tail::T, Wake::*, Wing::*};
        const OPEN: i32 = 9999;
        let grass = PAVED | GRASS;
        match self {
            Caravelle => jet(
                "Sud Aviation Caravelle III",
                (32.0, 34.3, 3.2),
                20.,
                Rear(2),
                Tail::Low,
                64.,
                1800.,
                (1959, 2005),
                Medium,
                BLUE,
            ),
            Cessna172 => prop(
                "Cessna 172",
                (8.3, 11.0, 1.2),
                High,
                Nose,
                Tricycle,
                1.9,
                33.,
                450.,
                grass,
                (1956, OPEN),
                WHITE,
                RED,
            ),
            Caravan => prop(
                "Cessna 208B Grand Caravan",
                (12.7, 15.9, 1.7),
                High,
                Nose,
                Tricycle,
                2.7,
                39.,
                700.,
                grass,
                (1985, OPEN),
                WHITE,
                BLUE,
            ),
            Beaver => prop(
                "de Havilland Canada DHC-2 Beaver (floats)",
                (9.2, 14.6, 1.4),
                High,
                Nose,
                Floats,
                2.6,
                31.,
                400.,
                WATER,
                (1948, OPEN),
                [222, 182, 52],
                RED,
            ),
            TwinOtter => prop(
                "de Havilland Canada DHC-6 Twin Otter (floats)",
                (15.8, 19.8, 1.8),
                High,
                WingProps(2),
                Floats,
                2.6,
                38.,
                600.,
                WATER,
                (1966, OPEN),
                WHITE,
                BLUE,
            ),
            Citation => Airframe {
                wake: Medium,
                ..jet(
                    "Cessna Citation Excel",
                    (15.8, 17.2, 1.7),
                    10.,
                    Rear(2),
                    Tail::Low,
                    56.,
                    1100.,
                    (1972, OPEN),
                    Light,
                    BLUE,
                )
            },
            An24 => Airframe {
                wake: Medium,
                ..prop(
                    "Antonov An-24",
                    (23.5, 29.2, 2.9),
                    High,
                    WingProps(2),
                    Tricycle,
                    3.9,
                    56.,
                    1400.,
                    grass,
                    (1962, OPEN),
                    WHITE,
                    AEROFLOT,
                )
            },
            Dash8 => Airframe {
                wake: Medium,
                tail: T,
                ..prop(
                    "de Havilland Canada Dash 8-300",
                    (25.7, 27.4, 2.7),
                    High,
                    WingProps(2),
                    Tricycle,
                    4.0,
                    52.,
                    1000.,
                    grass,
                    (1984, OPEN),
                    WHITE,
                    RED,
                )
            },
            Q400 => Airframe {
                wake: Medium,
                tail: T,
                ..prop(
                    "De Havilland Dash 8-400",
                    (32.8, 28.4, 2.7),
                    High,
                    WingProps(2),
                    Tricycle,
                    4.1,
                    61.,
                    1200.,
                    PAVED,
                    (2000, OPEN),
                    WHITE,
                    BLUE,
                )
            },
            Atr72 => Airframe {
                wake: Medium,
                tail: T,
                ..prop(
                    "ATR 72",
                    (27.2, 27.1, 2.8),
                    High,
                    WingProps(2),
                    Tricycle,
                    3.9,
                    57.,
                    1150.,
                    grass,
                    (1989, OPEN),
                    WHITE,
                    BLUE,
                )
            },
            Crj900 => jet(
                "Bombardier CRJ900",
                (36.2, 24.9, 2.7),
                26.,
                Rear(2),
                T,
                72.,
                1600.,
                (2003, OPEN),
                Medium,
                BLUE,
            ),
            E175 => jet(
                "Embraer E175",
                (31.7, 26.0, 3.0),
                23.,
                WingJets(2),
                Tail::Low,
                64.,
                1450.,
                (2004, OPEN),
                Medium,
                BLUE,
            ),
            A220 => jet(
                "Airbus A220-300",
                (38.7, 35.1, 3.7),
                25.,
                WingJets(2),
                Tail::Low,
                64.,
                1500.,
                (2016, OPEN),
                Medium,
                BLUE,
            ),
            Superjet => jet(
                "Sukhoi Superjet 100",
                (29.9, 27.8, 3.5),
                25.,
                WingJets(2),
                Tail::Low,
                66.,
                1650.,
                (2011, OPEN),
                Medium,
                AEROFLOT,
            ),
            _ => unreachable!("routed by Model::airframe"),
        }
    }

    fn airframe_part_3(self) -> Airframe {
        use {Engines::*, Model::*, Tail::T, Wake::*};
        const OPEN: i32 = 9999;
        match self {
            Arj21 => jet(
                "COMAC ARJ21-700",
                (33.5, 27.3, 3.1),
                25.,
                Rear(2),
                T,
                70.,
                1700.,
                (2016, OPEN),
                Medium,
                RED,
            ),
            B727 => jet(
                "Boeing 727-200",
                (46.7, 32.9, 3.8),
                32.,
                Rear(3),
                T,
                70.,
                1700.,
                (1964, 2019),
                Medium,
                BLUE,
            ),
            B737Original => jet(
                "Boeing 737-200",
                (30.5, 28.4, 3.8),
                25.,
                WingJets(2),
                Tail::Low,
                67.,
                1500.,
                (1968, 2020),
                Medium,
                RED,
            ),
            B737Classic => jet(
                "Boeing 737-300",
                (33.4, 28.9, 3.8),
                25.,
                WingJets(2),
                Tail::Low,
                70.,
                1600.,
                (1984, 2024),
                Medium,
                BLUE,
            ),
            B737Ng => Airframe {
                winglets: true,
                ..jet(
                    "Boeing 737-800",
                    (39.5, 35.8, 3.8),
                    25.,
                    WingJets(2),
                    Tail::Low,
                    75.,
                    1650.,
                    (1998, OPEN),
                    Medium,
                    BLUE,
                )
            },
            B737Max => Airframe {
                winglets: true,
                ..jet(
                    "Boeing 737 MAX 8",
                    (39.5, 35.9, 3.8),
                    25.,
                    WingJets(2),
                    Tail::Low,
                    74.,
                    1650.,
                    (2017, OPEN),
                    Medium,
                    RED,
                )
            },
            Md80 => jet(
                "McDonnell Douglas MD-82",
                (45.1, 32.9, 3.3),
                24.,
                Rear(2),
                T,
                69.,
                1700.,
                (1980, 2025),
                Medium,
                RED,
            ),
            B757 => jet(
                "Boeing 757-200",
                (47.3, 38.1, 3.8),
                25.,
                WingJets(2),
                Tail::Low,
                69.,
                1700.,
                (1983, OPEN),
                Medium,
                BLUE,
            ),
            A320 => jet(
                "Airbus A320",
                (37.6, 34.1, 3.95),
                25.,
                WingJets(2),
                Tail::Low,
                69.,
                1600.,
                (1988, OPEN),
                Medium,
                BLUE,
            ),
            A320neo => Airframe {
                winglets: true,
                ..jet(
                    "Airbus A320neo",
                    (37.6, 35.8, 3.95),
                    25.,
                    WingJets(2),
                    Tail::Low,
                    69.,
                    1600.,
                    (2016, OPEN),
                    Medium,
                    RED,
                )
            },
            A321neo => Airframe {
                winglets: true,
                ..jet(
                    "Airbus A321neo",
                    (44.5, 35.8, 3.95),
                    25.,
                    WingJets(2),
                    Tail::Low,
                    72.,
                    1800.,
                    (2017, OPEN),
                    Medium,
                    BLUE,
                )
            },
            C919 => Airframe {
                winglets: true,
                ..jet(
                    "COMAC C919",
                    (38.9, 35.8, 3.96),
                    25.,
                    WingJets(2),
                    Tail::Low,
                    70.,
                    1800.,
                    (2023, OPEN),
                    Medium,
                    RED,
                )
            },
            Tu134 => jet(
                "Tupolev Tu-134",
                (37.1, 29.0, 2.9),
                35.,
                Rear(2),
                T,
                72.,
                1800.,
                (1967, 2019),
                Medium,
                AEROFLOT,
            ),
            Tu154 => jet(
                "Tupolev Tu-154",
                (47.9, 37.6, 3.8),
                35.,
                Rear(3),
                T,
                74.,
                2200.,
                (1972, 2020),
                Medium,
                AEROFLOT,
            ),
            _ => unreachable!("routed by Model::airframe"),
        }
    }

    fn airframe_part_4(self) -> Airframe {
        use {Engines::*, Model::*, Tail::T, Wake::*, Wing::*};
        const OPEN: i32 = 9999;
        match self {
            Yak42 => jet(
                "Yakovlev Yak-42",
                (36.4, 34.9, 3.8),
                23.,
                Rear(3),
                T,
                64.,
                1800.,
                (1980, OPEN),
                Medium,
                AEROFLOT,
            ),
            A300 => jet(
                "Airbus A300-600",
                (54.1, 44.8, 5.64),
                28.,
                WingJets(2),
                Tail::Low,
                70.,
                2200.,
                (1974, OPEN),
                Heavy,
                BLUE,
            ),
            B767 => jet(
                "Boeing 767-300ER",
                (54.9, 47.6, 5.03),
                31.,
                WingJets(2),
                Tail::Low,
                72.,
                2200.,
                (1982, OPEN),
                Heavy,
                RED,
            ),
            A330 => Airframe {
                winglets: true,
                ..jet(
                    "Airbus A330-300",
                    (63.7, 60.3, 5.64),
                    30.,
                    WingJets(2),
                    Tail::Low,
                    70.,
                    2300.,
                    (1994, OPEN),
                    Heavy,
                    BLUE,
                )
            },
            B777 => jet(
                "Boeing 777-300ER",
                (73.9, 64.8, 6.2),
                31.,
                WingJets(2),
                Tail::Low,
                76.,
                2600.,
                (1995, OPEN),
                Heavy,
                BLUE,
            ),
            B787 => jet(
                "Boeing 787-9",
                (62.8, 60.1, 5.77),
                32.,
                WingJets(2),
                Tail::Low,
                72.,
                2400.,
                (2011, OPEN),
                Heavy,
                [30, 48, 95],
            ),
            A350 => Airframe {
                winglets: true,
                ..jet(
                    "Airbus A350-900",
                    (66.8, 64.75, 5.96),
                    31.,
                    WingJets(2),
                    Tail::Low,
                    72.,
                    2500.,
                    (2015, OPEN),
                    Heavy,
                    RED,
                )
            },
            B747 => Airframe {
                deck: 0.27,
                winglets: true,
                ..jet(
                    "Boeing 747-400",
                    (70.7, 64.4, 6.5),
                    37.5,
                    WingJets(4),
                    Tail::Low,
                    77.,
                    2600.,
                    (1970, OPEN),
                    Heavy,
                    RED,
                )
            },
            A380 => Airframe {
                deck: 1.,
                ..jet(
                    "Airbus A380-800",
                    (72.7, 79.75, 7.14),
                    33.5,
                    WingJets(4),
                    Tail::Low,
                    72.,
                    2900.,
                    (2007, OPEN),
                    Super,
                    BLUE,
                )
            },
            Dc10 => jet(
                "McDonnell Douglas DC-10-30",
                (55.5, 50.4, 6.0),
                35.,
                WingAndFin,
                Tail::Low,
                74.,
                2400.,
                (1971, 2014),
                Heavy,
                BLUE,
            ),
            Il62 => jet(
                "Ilyushin Il-62M",
                (53.1, 43.2, 3.8),
                35.,
                Rear(4),
                T,
                77.,
                2500.,
                (1967, OPEN),
                Heavy,
                AEROFLOT,
            ),
            Concorde => Airframe {
                wing: Delta,
                ..jet(
                    "Concorde",
                    (61.66, 25.6, 2.9),
                    55.,
                    WingJets(4),
                    Tail::Low,
                    83.,
                    3000.,
                    (1976, 2003),
                    Heavy,
                    WHITE,
                )
            },
            _ => unreachable!("routed by Model::airframe"),
        }
    }

    pub fn size(self) -> (f64, f64) {
        let a = self.airframe();
        (a.length, a.span)
    }
    pub fn in_service(self, year: CalendarYear) -> bool {
        let (from, to) = self.airframe().service;
        (CalendarYear(from)..=CalendarYear(to)).contains(&year)
    }
    /// Whether a strip of this length and surface code (0 paved, 1 unpaved,
    /// 2 water) suits the type.
    pub fn fits(self, length: f64, surface: u8) -> bool {
        let a = self.airframe();
        let bit = match surface {
            0 => PAVED,
            1 => GRASS,
            _ => WATER,
        };
        a.surfaces & bit != 0 && length >= a.field
    }
}

/// Fleet regions. ICAO prefixes decide them where the site ID is one;
/// historical and local IDs fall back to coarse latitude and longitude boxes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize)]
pub enum Region {
    NorthAmerica,
    LatinAmerica,
    Europe,
    /// The Soviet Union and its allies in 1991; Russia and its neighbours today.
    Eastern,
    MiddleEast,
    Africa,
    SouthAsia,
    China,
    EastAsia,
    SoutheastAsia,
    Oceania,
}
/// Local IDs of four capitals that are no ICAO code: airmail fields of 1929 (Bosa in
/// Illinois, Drew at Tampa, Elko in Nevada, Vail at Los Angeles), Casablanca's Anfa
/// and Munich-Riem. Their place gives their region.
const LOCAL_CAPITALS: [&str; 6] = ["ANFA", "BOSA", "DREW", "ELKO", "RIEM", "VAIL"];

pub fn region(key: &str, lat: f64, lon: f64, year: CalendarYear) -> Option<Region> {
    // British Hong Kong's airlines, before China's carriers came to Kai Tak.
    if key == "KAI" && year < CalendarYear(1991) {
        return Some(Region::EastAsia);
    }
    let capitals = key.len() == 4 && key.bytes().all(|c| c.is_ascii_uppercase());
    if capitals && !LOCAL_CAPITALS.contains(&key) {
        return icao_region(key, year);
    }
    box_region(lat, lon)
}

/// ICAO prefixes of the Soviet Union's allies, Eastern until 2000.
const COMECON: [&str; 13] = [
    "EP", "EY", "EV", "EE", "LK", "LZ", "LH", "LR", "LB", "LA", "MU", "VV", "VL",
];

/// Two-letter prefixes whose region differs from their first letter's.
const ICAO_PAIRS: &[(&str, Region)] = {
    use Region::*;
    &[
        ("GC", Europe),
        ("OP", SouthAsia),
        ("OA", SouthAsia),
        ("VH", EastAsia),
        ("VM", EastAsia),
        ("VA", SouthAsia),
        ("VE", SouthAsia),
        ("VI", SouthAsia),
        ("VO", SouthAsia),
        ("VC", SouthAsia),
        ("VG", SouthAsia),
        ("VN", SouthAsia),
        ("VQ", SouthAsia),
        ("VR", SouthAsia),
        ("RP", SoutheastAsia),
    ]
};

/// Each region's ICAO first letters.
const ICAO_LETTERS: &[(&[u8], Region)] = {
    use Region::*;
    &[
        (b"KCP", NorthAmerica),
        (b"MTS", LatinAmerica),
        (b"ELB", Europe),
        (b"GDFH", Africa),
        (b"O", MiddleEast),
        (b"VW", SoutheastAsia),
        (b"R", EastAsia),
        (b"Z", China),
        (b"YNA", Oceania),
    ]
};

/// The region of a four-letter ICAO site ID.
fn icao_region(key: &str, year: CalendarYear) -> Option<Region> {
    let first = key.as_bytes()[0];
    let p = &key[..2];
    if first == b'U'
        || matches!(p, "ZM" | "ZK")
        || (year < CalendarYear(2000) && COMECON.contains(&p))
    {
        return Some(Region::Eastern);
    }
    if let Some(&(_, region)) = ICAO_PAIRS.iter().find(|(pair, _)| *pair == p) {
        return Some(region);
    }
    ICAO_LETTERS
        .iter()
        .find(|(letters, _)| letters.contains(&first))
        .map(|&(_, region)| region)
}

/// Coarse `[south, north, west, east]` boxes for historical and local IDs, the first that
/// holds a field winning.
const REGION_BOXES: &[([f64; 4], Region)] = {
    use Region::*;
    &[
        ([24., 75., -170., -50.], NorthAmerica),
        ([-60., 24., -120., -30.], LatinAmerica),
        ([41.5, 75., 27., 180.], Eastern),
        ([35., 75., -25., 45.], Europe),
        ([12., 42., 34., 63.], MiddleEast),
        ([-36., 37., -20., 52.], Africa),
        ([5., 37., 63., 92.], SouthAsia),
        ([30., 46., 124., 146.], EastAsia),
        ([18., 54., 73., 135.], China),
        ([-11., 18., 92., 141.], SoutheastAsia),
    ]
};

fn box_region(lat: f64, lon: f64) -> Option<Region> {
    let within = |[s, n, w, e]: [f64; 4]| (s..=n).contains(&lat) && (w..=e).contains(&lon);
    if let Some(&(_, region)) = REGION_BOXES.iter().find(|&&(b, _)| within(b)) {
        return Some(region);
    }
    (lat < -10. && (lon > 110. || lon < -150.)).then_some(Region::Oceania)
}

/// Field size classes. Each fleet table only lists types that suit its class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize)]
pub enum Tier {
    Water,
    Small,
    Regional,
    Trunk,
    Hub,
}
pub fn tier(year: CalendarYear, daily: f64, longest: f64, surface: u8) -> Tier {
    if surface == 2 {
        Tier::Water
    } else if year < CalendarYear(1950) || daily <= 8. || longest < 1300. {
        Tier::Small
    } else if daily <= 60. || longest < 2000. || surface == 1 {
        Tier::Regional
    } else if longest < 2800. || daily < 200. {
        Tier::Trunk
    } else {
        Tier::Hub
    }
}

#[derive(serde::Deserialize)]
struct Table {
    year: CalendarYear,
    #[serde(default)]
    region: Option<Region>,
    #[serde(default)]
    tier: Option<Tier>,
    #[serde(default)]
    site: Option<String>,
    weights: BTreeMap<Model, f64>,
    /// Types the game does not model, with their share. Recorded, not drawn.
    #[serde(default)]
    unsupported: BTreeMap<String, f64>,
}
#[derive(serde::Deserialize)]
struct Tables {
    tables: Vec<Table>,
}
fn tables() -> &'static [Table] {
    static DATA: OnceLock<Tables> = OnceLock::new();
    &DATA
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../../../data/aviation/fleets.json"))
                .expect("fleet tables")
        })
        .tables
}

/// The years the fleet tables describe, oldest first.
fn table_years() -> &'static [CalendarYear] {
    static YEARS: OnceLock<Vec<CalendarYear>> = OnceLock::new();
    YEARS.get_or_init(|| {
        let mut years: Vec<CalendarYear> = tables().iter().map(|t| t.year).collect();
        years.sort_unstable();
        years.dedup();
        years
    })
}

/// The weighted types a field draws from, in a stable order.
#[derive(Debug, Clone, PartialEq)]
pub struct Fleet {
    pub weights: Vec<(Model, f64)>,
    /// Share of the source table held by types the game does not model.
    pub unsupported: f64,
}
impl Fleet {
    /// The field's fleet in `year`: the tables of the nearest table years either side
    /// (1929, 1950, 1965, 1975, 1991, 2026), weighted by how close each is, without the types not
    /// in service that year. At a table year it is that year's table.
    pub fn of(
        key: &str,
        year: CalendarYear,
        region: Option<Region>,
        tier: Tier,
        mail: [f64; 2],
    ) -> Fleet {
        let years = table_years();
        let after = years
            .iter()
            .position(|&y| y >= year)
            .unwrap_or(years.len() - 1);
        let (a, b) = (years[after.saturating_sub(1)], years[after]);
        if b <= year || a >= year || a == b {
            let at = if year <= years[0] { years[0] } else { b };
            return Self::table(key, at, region, tier, mail).within(year);
        }
        let t = f64::from(year.get() - a.get()) / f64::from(b.get() - a.get());
        let (x, y) = (
            Self::table(key, a, region, tier, mail).within(year),
            Self::table(key, b, region, tier, mail).within(year),
        );
        match (x.weights.is_empty(), y.weights.is_empty()) {
            (true, _) => y,
            (_, true) => x,
            _ => {
                let mut weights = BTreeMap::new();
                for (side, share) in [(&x, 1. - t), (&y, t)] {
                    for &(m, w) in &side.weights {
                        *weights.entry(m).or_insert(0.) += w * share;
                    }
                }
                Fleet {
                    weights: weights.into_iter().collect(),
                    unsupported: x.unsupported * (1. - t) + y.unsupported * t,
                }
            }
        }
    }
    /// Only the types in service in `year`, their weights renormalised.
    fn within(self, year: CalendarYear) -> Fleet {
        if self.weights.iter().all(|w| w.0.in_service(year)) {
            return self;
        }
        let weights: Vec<_> = self
            .weights
            .into_iter()
            .filter(|w| w.0.in_service(year))
            .collect();
        let sum: f64 = weights.iter().map(|w| w.1).sum();
        Fleet {
            weights: weights.into_iter().map(|(m, w)| (m, w / sum)).collect(),
            unsupported: self.unsupported,
        }
    }
    /// The table of table year `year`: the field's own, else its region's for the tier, else
    /// the default for the tier. US land fields of 1929 use their mail shares.
    fn table(
        key: &str,
        year: CalendarYear,
        region: Option<Region>,
        tier: Tier,
        mail: [f64; 2],
    ) -> Fleet {
        if year == CalendarYear(1929) && mail != [0., 0.]
            || region == Some(Region::NorthAmerica) && year == CalendarYear(1929)
        {
            let [ford, ryan] = mail;
            let rest = (1. - ford - ryan).max(0.);
            let weights = [
                (Model::FordTrimotor, ford),
                (Model::RyanM1, ryan),
                (Model::Boeing40, rest),
            ];
            if tier != Tier::Water {
                return Fleet {
                    weights: weights.into_iter().filter(|w| w.1 > 0.).collect(),
                    unsupported: 0.,
                };
            }
        }
        let all = tables();
        let pick = all
            .iter()
            .find(|t| t.year == year && t.site.as_deref() == Some(key))
            .or_else(|| {
                all.iter().find(|t| {
                    t.year == year && t.site.is_none() && t.region == region && t.tier == Some(tier)
                })
            })
            .or_else(|| {
                all.iter().find(|t| {
                    t.year == year && t.site.is_none() && t.region.is_none() && t.tier == Some(tier)
                })
            });
        let Some(t) = pick else {
            return Fleet {
                weights: vec![],
                unsupported: 0.,
            };
        };
        let modelled: f64 = t.weights.values().sum();
        let other: f64 = t.unsupported.values().sum();
        Fleet {
            weights: t.weights.iter().map(|(&m, &w)| (m, w / modelled)).collect(),
            unsupported: other / (modelled + other),
        }
    }
    /// The type for a sample in [0, 1).
    pub fn sample(&self, u: f64) -> Option<Model> {
        let mut acc = 0.;
        for &(m, w) in &self.weights {
            acc += w;
            if u < acc {
                return Some(m);
            }
        }
        self.weights.last().map(|w| w.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_table_is_in_service_and_suits_its_tier() {
        for t in tables() {
            assert!(!t.weights.is_empty());
            for (&m, &w) in &t.weights {
                assert!(w > 0., "{m:?}");
                assert!(m.in_service(t.year), "{m:?} in {} table", t.year);
                let a = m.airframe();
                match t.tier {
                    Some(Tier::Water) => assert!(a.surfaces & WATER != 0, "{m:?}"),
                    Some(Tier::Small) => assert!(a.field <= 1400., "{m:?}"),
                    Some(Tier::Regional) => assert!(a.field <= 2300., "{m:?}"),
                    Some(Tier::Trunk) => assert!(a.field <= 2800., "{m:?}"),
                    _ => {}
                }
            }
        }
    }
    #[test]
    fn airframes_are_plausible() {
        for m in Model::ALL {
            let a = m.airframe();
            assert!(a.length > 7. && a.length < 75., "{m:?}");
            assert!(a.span > 10. && a.span < 81., "{m:?}");
            assert!(a.approach > 20. && a.approach < 90., "{m:?}");
            assert!(a.service.0 < a.service.1);
            let props = matches!(
                a.engines,
                Engines::Nose | Engines::Trimotor | Engines::WingProps(_)
            );
            assert_eq!(a.prop > 0., props, "{m:?}");
        }
        assert!(
            Model::Concorde.in_service(CalendarYear(1991))
                && !Model::Concorde.in_service(CalendarYear(2026))
        );
        assert!(
            !Model::B777.in_service(CalendarYear(1991))
                && !Model::Tu154.in_service(CalendarYear(2026))
        );
        assert!(!Model::B747.fits(2500., 0) && Model::B747.fits(2681., 0));
        assert!(!Model::A320.fits(3000., 1) && Model::Cessna172.fits(600., 1));
    }
    #[test]
    fn regions_follow_icao_prefixes_and_era() {
        use Region::*;
        for (key, lat, lon, year, expected) in [
            ("EGLL", 51.5, -0.5, 2026, Some(Europe)),
            ("UUEE", 56., 37.4, 1991, Some(Eastern)),
            ("EPWA", 52.2, 21., 1991, Some(Eastern)),
            ("EPWA", 52.2, 21., 2026, Some(Europe)),
            ("MUHA", 23., -82.4, 1991, Some(Eastern)),
            ("VHHH", 22.3, 113.9, 2026, Some(EastAsia)),
            ("ZBAA", 40., 116.6, 2026, Some(China)),
            ("KAI", 22.3, 114.2, 1991, Some(China)),
            ("CROYDON", 51.36, -0.12, 1929, Some(Europe)),
            ("BALBUENA", 19.4, -99.1, 1929, Some(LatinAmerica)),
            ("TEHRAN", 35.6, 51.4, 1929, Some(MiddleEast)),
            ("RIEM", 48.13, 11.7, 1991, Some(Europe)),
            ("ELKO", 40.8, -115.8, 1929, Some(NorthAmerica)),
            ("VAIL", 34.0, -118.2, 1929, Some(NorthAmerica)),
            ("05AK", 61.7, -149.2, 2026, Some(NorthAmerica)),
        ] {
            assert_eq!(region(key, lat, lon, CalendarYear(year)), expected, "{key}");
        }
    }
}
