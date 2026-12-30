//! What people wear on bicycles, by land and year: coats and caps at first, shirts from the 1960s,
//! and helmets only once there were any.
use timefly_core::deep_time::CalendarYear;
use timefly_core::settlement::city::bike_racks::Cycling;
use timefly_core::transport::buses::carts::Garb;
use timefly_geom::people::figure::Clothes;
use timefly_geom::people::{Build, Hat, Headgear, Look, Rgb, roll};

use crate::buses::Locals;

/// The first year with cyclists' helmets, which only those who rode for sport wore, and the one
/// from which others did.
const HELMETS_FROM: [CalendarYear; 2] = [CalendarYear(1980), CalendarYear(2000)];
/// When nearly all of China's cities wore suits of blue, grey and green.
const SUITS: std::ops::Range<CalendarYear> = CalendarYear(1950)..CalendarYear(1985);

const SHIRTS: [Rgb; 12] = [
    [236, 236, 232],
    [52, 60, 84],
    [198, 62, 54],
    [92, 132, 168],
    [226, 188, 74],
    [74, 104, 84],
    [44, 44, 48],
    [214, 132, 92],
    [150, 96, 132],
    [128, 134, 140],
    [70, 158, 160],
    [226, 214, 190],
];
const TROUSERS: [Rgb; 6] = [
    [58, 78, 112],
    [44, 52, 74],
    [46, 46, 50],
    [150, 132, 102],
    [84, 88, 94],
    [58, 78, 112],
];
const SHOES: [Rgb; 4] = [[238, 238, 234], [48, 44, 44], [104, 74, 52], [176, 60, 56]];
/// Of those who ride for sport.
const JERSEYS: [Rgb; 6] = [
    [230, 72, 52],
    [250, 210, 60],
    [56, 150, 214],
    [120, 200, 90],
    [240, 240, 236],
    [236, 120, 170],
];
const LYCRA: Rgb = [34, 34, 40];
const HELMETS: [Rgb; 7] = [
    [238, 238, 236],
    [46, 48, 54],
    [204, 58, 50],
    [60, 112, 180],
    [214, 220, 70],
    [46, 48, 54],
    [120, 128, 134],
];

/// Women's skirts came down to the ankles until then.
const LONG_SKIRTS_TO: CalendarYear = CalendarYear(1915);
const COATS: [Rgb; 7] = [
    [70, 64, 58],
    [58, 60, 74],
    [44, 44, 50],
    [92, 80, 64],
    [78, 86, 82],
    [110, 98, 80],
    [62, 70, 92],
];
/// Women's coats and dresses, and those of summer from the 1940s.
const DRESSES: [Rgb; 7] = [
    [112, 52, 58],
    [62, 84, 112],
    [70, 92, 72],
    [148, 124, 92],
    [96, 72, 104],
    [52, 54, 66],
    [170, 150, 128],
];
const PRINTS: [Rgb; 6] = [
    [206, 92, 88],
    [232, 222, 200],
    [104, 150, 190],
    [226, 184, 96],
    [120, 162, 124],
    [200, 140, 160],
];
/// The shirts of the 1960s and 1970s, and those of the 1980s and 1990s.
const BOLD: [Rgb; 7] = [
    [214, 110, 48],
    [150, 82, 46],
    [212, 176, 72],
    [98, 112, 60],
    [236, 226, 200],
    [140, 52, 60],
    [70, 96, 140],
];
const BRIGHT: [Rgb; 7] = [
    [62, 178, 170],
    [232, 92, 140],
    [240, 212, 80],
    [240, 240, 236],
    [96, 96, 180],
    [220, 70, 60],
    [120, 160, 200],
];
const DARK: [Rgb; 4] = [[52, 52, 58], [84, 74, 62], [66, 70, 82], [44, 46, 54]];
const LEATHER: [Rgb; 3] = [[44, 36, 32], [92, 60, 40], [66, 46, 34]];
const STOCKINGS: Rgb = [58, 52, 54];
const STRAW: Rgb = [220, 200, 148];
const COTTON: [Rgb; 3] = [[236, 232, 220], [226, 218, 198], [212, 216, 222]];
const TURBANS: [Rgb; 4] = [
    [196, 74, 44],
    [232, 226, 210],
    [70, 96, 140],
    [212, 160, 60],
];
const SUIT: [Rgb; 5] = [
    [54, 74, 112],
    [54, 74, 112],
    [96, 102, 108],
    [92, 98, 72],
    [44, 58, 88],
];

pub(super) fn pick(seed: u64, salt: u64, of: &[Rgb]) -> Rgb {
    of[(roll(seed, salt) * of.len() as f32) as usize % of.len()]
}

pub(super) struct Dressed {
    pub clothes: Clothes,
    pub worn: Headgear,
}

/// Whom to dress.
pub(super) struct Rider<'a> {
    pub look: &'a Look,
    pub seed: u64,
    pub cycling: Cycling,
    /// Whether they ride for sport.
    pub sporty: bool,
}

impl Rider<'_> {
    fn pick(&self, salt: u64, of: &[Rgb]) -> Rgb {
        pick(self.seed, salt, of)
    }

    fn is(&self, salt: u64, share: f32) -> bool {
        roll(self.seed, salt) < share
    }

    pub fn dressed(&self, locals: &Locals) -> Dressed {
        let year = locals.year;
        let clothes = match (locals.garb, year.get()) {
            _ if self.sporty => self.for_sport(),
            (Garb::Gown, _) if SUITS.contains(&year) => self.suit(),
            (Garb::Kurta, ..2000) => self.cotton(),
            (Garb::Straw, ..1950) => self.cotton(),
            (_, ..1940) => self.coat(year),
            (_, ..1962) => self.after_the_war(),
            (_, ..1983) => self.shirt(&BOLD, &DARK, 0.1),
            (_, ..2000) => self.shirt(&BRIGHT, &TROUSERS, 0.3),
            _ => self.shirt(&SHIRTS, &TROUSERS, 0.25),
        };
        Dressed {
            clothes,
            worn: self.worn(locals.garb, year),
        }
    }

    fn for_sport(&self) -> Clothes {
        Clothes {
            sleeves: 0.4,
            legs: 0.45,
            belt: LYCRA,
            ..Clothes::new(self.pick(62, &JERSEYS), LYCRA, self.pick(63, &SHOES))
        }
    }

    /// A shirt over trousers, with bare knees for as many as `shorts`.
    fn shirt(&self, shirts: &[Rgb], trousers: &[Rgb], shorts: f32) -> Clothes {
        let warm = roll(self.seed, 64);
        Clothes {
            sleeves: if warm < 0.5 { 0.4 } else { 0.92 },
            legs: if warm < shorts { 0.5 } else { 0.97 },
            ..Clothes::new(
                self.pick(62, shirts),
                self.pick(65, trousers),
                self.pick(63, &SHOES),
            )
        }
    }

    /// A woollen coat over trousers, or over a skirt: down to the ankles until the 1910s.
    fn coat(&self, year: CalendarYear) -> Clothes {
        let shoes = self.pick(63, &LEATHER);
        if self.look.build == Build::Woman {
            let dress = self.pick(62, &DRESSES);
            return Clothes {
                legs: if year < LONG_SKIRTS_TO { 0.94 } else { 0.66 },
                ..Clothes::new(
                    dress,
                    dress,
                    if year < LONG_SKIRTS_TO {
                        STOCKINGS
                    } else {
                        shoes
                    },
                )
            };
        }
        Clothes::new(self.pick(62, &COATS), self.pick(65, &DARK), shoes)
    }

    /// Jackets and shirts, and dresses to the knee.
    fn after_the_war(&self) -> Clothes {
        let shoes = self.pick(63, &LEATHER);
        if self.look.build == Build::Woman {
            let dress = self.pick(62, &PRINTS);
            return Clothes {
                sleeves: 0.36,
                legs: 0.6,
                ..Clothes::new(dress, dress, shoes)
            };
        }
        let coat = if self.is(64, 0.6) {
            self.pick(62, &COATS)
        } else {
            self.pick(62, &COTTON)
        };
        Clothes::new(coat, self.pick(65, &DARK), shoes)
    }

    fn cotton(&self) -> Clothes {
        Clothes {
            sleeves: if self.is(64, 0.5) { 0.5 } else { 0.92 },
            ..Clothes::new(
                self.pick(62, &COTTON),
                self.pick(65, &COTTON),
                self.pick(63, &LEATHER),
            )
        }
    }

    fn suit(&self) -> Clothes {
        let cloth = self.pick(62, &SUIT);
        Clothes::new(cloth, cloth, self.pick(63, &LEATHER[..1]))
    }

    /// Few wear a helmet where everyone cycles, but for sport all do.
    fn is_helmeted(&self, year: CalendarYear) -> bool {
        let [sport, all] = HELMETS_FROM;
        let share = match self.cycling {
            _ if year < sport => 0.0,
            _ if self.sporty => 1.0,
            _ if year < all => 0.0,
            Cycling::Little => 0.7,
            Cycling::Some => 0.45,
            Cycling::Much => 0.15,
        };
        self.is(66, share)
    }

    fn worn(&self, garb: Garb, year: CalendarYear) -> Headgear {
        if self.is_helmeted(year) {
            return Headgear::new(Hat::CycleHelmet, self.pick(67, &HELMETS));
        }
        let man = self.look.build == Build::Man;
        let (share, hat) = match (garb, year.get()) {
            // A cap of cloth, with its peak turned up.
            _ if self.sporty => (
                if year < CalendarYear(1990) { 0.7 } else { 0.0 },
                Headgear::new(Hat::Cap, self.pick(67, &JERSEYS)),
            ),
            (Garb::Gown, _) if SUITS.contains(&year) => (
                if man { 0.6 } else { 0.15 },
                Headgear::new(Hat::Peak, self.pick(62, &SUIT)),
            ),
            (Garb::Gown, ..1950) if man => (0.6, Headgear::new(Hat::Skullcap, DARK[3])),
            (Garb::Kasa, _) => (0.7, Headgear::new(Hat::Cone, STRAW)),
            (Garb::Kurta, _) if man => (
                if year < CalendarYear(2000) { 0.4 } else { 0.1 },
                Headgear::new(Hat::Turban, self.pick(67, &TURBANS)),
            ),
            (Garb::Fez, _) if man => (0.8, Headgear::new(Hat::Fez, [168, 34, 34])),
            (Garb::Straw, ..1960) if man => (0.7, Headgear::new(Hat::Wide(10), STRAW)),
            (_, ..1962) => self.town_hat(man, year),
            (_, 1975..) if man => (0.15, Headgear::new(Hat::Peak, self.pick(67, &TROUSERS))),
            _ => (0.0, Headgear::BARE),
        };
        if self.is(68, share) {
            hat
        } else {
            Headgear::BARE
        }
    }

    /// The share who wear a hat in the towns of Europe and its like, and which.
    fn town_hat(&self, man: bool, year: CalendarYear) -> (f32, Headgear) {
        let cloth = self.pick(67, &COATS);
        let cap = Headgear::new(Hat::Cap, cloth);
        let hats = match (man, year.get()) {
            (true, ..1915) => (0.95, Headgear::new(Hat::Boater, STRAW)),
            (true, ..1940) => (0.9, Headgear::new(Hat::Fedora, cloth)),
            (true, _) => (0.45, Headgear::new(Hat::Fedora, cloth)),
            (false, ..1915) => (0.9, Headgear::new(Hat::Boater, STRAW)),
            (false, ..1940) => (0.75, Headgear::new(Hat::Cloche, cloth)),
            (false, _) => (0.0, Headgear::BARE),
        };
        if man && self.is(69, 0.72) {
            (hats.0, cap)
        } else {
            hats
        }
    }
}
