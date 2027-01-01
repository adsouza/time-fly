//! What adults skateboarding on sidewalks wear, by land and year: retro tees, stripes, denim and
//! canvas shoes in the 1960s–70s; hoodies, flannels, jeans, trainers, caps, knit beanies and
//! optional helmets in later decades.
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::buses::carts::Garb;
use timefly_people::figure::Clothes;
use timefly_people::{Hat, Headgear, Rgb, roll};

use crate::buses::Locals;

const HELMETS_FROM: CalendarYear = CalendarYear(1980);
const MODERN_FROM: CalendarYear = CalendarYear(2000);
const RETRO_TO: CalendarYear = CalendarYear(1980);

const RETRO_TOPS: [Rgb; 7] = [
    [226, 214, 188],
    [214, 108, 48],
    [198, 168, 66],
    [82, 128, 164],
    [164, 62, 54],
    [94, 126, 78],
    [232, 228, 220],
];
const STREET_TOPS: [Rgb; 9] = [
    [44, 46, 52],
    [118, 122, 128],
    [232, 230, 224],
    [168, 56, 50],
    [52, 86, 134],
    [64, 110, 74],
    [186, 126, 56],
    [102, 74, 118],
    [62, 114, 116],
];
const BOTTOMS: [Rgb; 6] = [
    [54, 76, 112],
    [44, 48, 58],
    [142, 122, 92],
    [76, 80, 86],
    [96, 88, 72],
    [48, 52, 46],
];
const COTTON: [Rgb; 3] = [[236, 232, 220], [224, 216, 198], [210, 216, 224]];
const SKATE_SHOES: [Rgb; 5] = [
    [42, 42, 46],
    [228, 226, 220],
    [168, 52, 48],
    [52, 76, 118],
    [86, 72, 58],
];
const LEATHER: [Rgb; 3] = [[66, 44, 32], [92, 58, 38], [46, 38, 34]];
const HELMETS: [Rgb; 5] = [
    [42, 44, 50],
    [228, 228, 224],
    [192, 54, 48],
    [54, 96, 152],
    [94, 100, 108],
];
const CAPS: [Rgb; 6] = [
    [44, 46, 52],
    [146, 52, 48],
    [54, 82, 118],
    [76, 98, 70],
    [164, 140, 106],
    [214, 210, 200],
];

pub(super) fn pick(seed: u64, salt: u64, of: &[Rgb]) -> Rgb {
    of[(roll(seed, salt) * of.len() as f32) as usize % of.len()]
}

pub(super) struct Dressed {
    pub clothes: Clothes,
    pub worn: Headgear,
}

pub(super) struct Rider {
    pub seed: u64,
}

impl Rider {
    fn pick(&self, salt: u64, of: &[Rgb]) -> Rgb {
        pick(self.seed, salt, of)
    }

    fn is(&self, salt: u64, share: f32) -> bool {
        roll(self.seed, salt) < share
    }

    pub fn dressed(&self, locals: &Locals) -> Dressed {
        let year = locals.year;
        let clothes = match locals.garb {
            Garb::Kurta | Garb::Gown if year < MODERN_FROM => Clothes {
                sleeves: 0.45,
                legs: 0.96,
                ..Clothes::new(
                    self.pick(82, &COTTON),
                    self.pick(83, &COTTON),
                    self.pick(84, &LEATHER),
                )
            },
            _ if year < RETRO_TO => {
                let top = self.pick(82, &RETRO_TOPS);
                let stripe = self.is(86, 0.45).then(|| self.pick(87, &RETRO_TOPS));
                Clothes {
                    sleeves: if self.is(85, 0.7) { 0.42 } else { 0.90 },
                    legs: if self.is(88, 0.5) { 0.52 } else { 0.96 },
                    stripes: stripe.filter(|&c| c != top),
                    ..Clothes::new(top, self.pick(83, &BOTTOMS), self.pick(84, &SKATE_SHOES))
                }
            }
            _ => {
                let top = self.pick(82, &STREET_TOPS);
                let stripe = self.is(86, 0.22).then(|| self.pick(87, &RETRO_TOPS));
                Clothes {
                    sleeves: if self.is(85, 0.48) { 0.44 } else { 0.92 },
                    legs: if self.is(88, 0.28) { 0.54 } else { 0.98 },
                    stripes: stripe.filter(|&c| c != top),
                    ..Clothes::new(top, self.pick(83, &BOTTOMS), self.pick(84, &SKATE_SHOES))
                }
            }
        };
        Dressed {
            clothes,
            worn: self.worn(locals.garb, year),
        }
    }

    fn worn(&self, garb: Garb, year: CalendarYear) -> Headgear {
        if matches!(garb, Garb::Kurta | Garb::Gown) && year < MODERN_FROM {
            return Headgear::BARE;
        }
        let helmet_share = if year < HELMETS_FROM {
            0.0
        } else if year < MODERN_FROM {
            0.15
        } else {
            0.20
        };
        if self.is(90, helmet_share) {
            return Headgear::new(Hat::CycleHelmet, self.pick(91, &HELMETS));
        }
        if year >= RETRO_TO && self.is(92, 0.30) {
            return Headgear::new(Hat::Peak, self.pick(93, &CAPS));
        }
        if year >= HELMETS_FROM && self.is(94, 0.22) {
            return Headgear::new(Hat::Knit, self.pick(95, &CAPS));
        }
        if year < RETRO_TO && self.is(92, 0.20) {
            return Headgear::new(Hat::Cap, self.pick(93, &CAPS));
        }
        Headgear::BARE
    }
}
