//! What kids riding kick scooters wear, by land and year: classic caps, dresses and short
//! trousers before 1960; bright shirts, hoodies, jeans, trainers and modern helmets later on.
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::buses::carts::Garb;
use timefly_people::figure::Clothes;
use timefly_people::{Hat, Headgear, Rgb, roll};

use crate::buses::Locals;

const HELMETS_FROM: CalendarYear = CalendarYear(1990);
const MOST_HELMETS_FROM: CalendarYear = CalendarYear(2000);
const OLD_TO: CalendarYear = CalendarYear(1960);

const BRIGHT_TOPS: [Rgb; 9] = [
    [224, 58, 48],
    [250, 198, 44],
    [54, 148, 214],
    [62, 168, 92],
    [238, 104, 156],
    [242, 138, 44],
    [138, 86, 196],
    [58, 182, 178],
    [236, 234, 228],
];
const OLD_TOPS: [Rgb; 6] = [
    [214, 206, 188],
    [178, 66, 60],
    [88, 108, 134],
    [220, 200, 136],
    [98, 134, 164],
    [194, 186, 164],
];
const BOTTOMS: [Rgb; 5] = [
    [58, 84, 132],
    [48, 52, 68],
    [146, 128, 98],
    [76, 82, 88],
    [96, 72, 136],
];
const OLD_BOTTOMS: [Rgb; 4] = [[92, 82, 70], [70, 66, 62], [84, 70, 56], [226, 222, 212]];
const COTTON: [Rgb; 3] = [[236, 232, 220], [224, 216, 198], [210, 216, 224]];
const TRAINERS: [Rgb; 4] = [[236, 234, 230], [206, 56, 54], [54, 102, 188], [70, 76, 90]];
const LEATHER: [Rgb; 3] = [[66, 44, 32], [92, 58, 38], [46, 38, 34]];
const HELMETS: [Rgb; 6] = [
    [232, 62, 56],
    [52, 148, 222],
    [246, 208, 48],
    [76, 192, 92],
    [240, 114, 168],
    [238, 238, 236],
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
            Garb::Kurta if year < MOST_HELMETS_FROM => Clothes {
                sleeves: 0.45,
                legs: 0.92,
                ..Clothes::new(
                    self.pick(62, &COTTON),
                    self.pick(63, &COTTON),
                    self.pick(64, &LEATHER),
                )
            },
            _ if year < OLD_TO => {
                let top = self.pick(62, &OLD_TOPS);
                let bottoms = self.pick(63, &OLD_BOTTOMS);
                Clothes {
                    sleeves: if self.is(65, 0.5) { 0.45 } else { 0.90 },
                    legs: 0.52,
                    ..Clothes::new(top, bottoms, self.pick(64, &LEATHER))
                }
            }
            _ => {
                let top = self.pick(62, &BRIGHT_TOPS);
                let stripe = self.is(66, 0.35).then(|| self.pick(67, &BRIGHT_TOPS));
                let bottoms = self.pick(63, &BOTTOMS);
                Clothes {
                    sleeves: if self.is(65, 0.55) { 0.42 } else { 0.92 },
                    legs: if self.is(68, 0.45) { 0.52 } else { 0.96 },
                    stripes: stripe.filter(|&c| c != top),
                    ..Clothes::new(top, bottoms, self.pick(64, &TRAINERS))
                }
            }
        };
        Dressed {
            clothes,
            worn: self.worn(locals.garb, year),
        }
    }

    fn worn(&self, garb: Garb, year: CalendarYear) -> Headgear {
        let helmet_share = if year < HELMETS_FROM {
            0.0
        } else if year < MOST_HELMETS_FROM {
            0.15
        } else {
            0.55
        };
        if self.is(70, helmet_share) {
            return Headgear::new(Hat::CycleHelmet, self.pick(71, &HELMETS));
        }
        if year < OLD_TO && !matches!(garb, Garb::Kurta) && self.is(72, 0.45) {
            return Headgear::new(Hat::Cap, self.pick(73, &OLD_BOTTOMS));
        }
        if year >= MOST_HELMETS_FROM && self.is(72, 0.22) {
            return Headgear::new(Hat::Peak, self.pick(73, &BRIGHT_TOPS));
        }
        Headgear::BARE
    }
}
