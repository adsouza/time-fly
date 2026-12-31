//! Those who sit and are carried, on the road and on the water: how they sit, and what they wear.
use crate::prelude::*;
use timefly_core::deep_time::YearCe;
use timefly_geom::taper;
use timefly_people::figure::{self, Clothes, Pose};
use timefly_people::{
    Baby, Build, Figure, Folk, HEAD_M, Hat, Head, Headgear, Logo, Look, Rgb, Room, roll,
};

/// What someone wears.
pub struct Dress {
    pub clothes: Clothes,
    /// Whether the coat falls over the knees.
    pub robe: bool,
    pub worn: Headgear,
}

/// The logos on the shirts of a year (Tony, 2026-12-29: Tijara Tides' in 1974 and 1991, Time Fly's
/// in the present, and Megawatt Mogul's as well).
pub fn logos(year: YearCe) -> &'static [Logo] {
    match year {
        y if y >= YearCe(2005.0) => &[Logo::TimeFly, Logo::MegawattMogul],
        y if y >= YearCe(1965.0) => &[Logo::TijaraTides, Logo::MegawattMogul],
        _ => &[],
    }
}

const SHIRTS: [Rgb; 9] = [
    [214, 74, 66],
    [238, 236, 226],
    [58, 116, 176],
    [240, 184, 62],
    [82, 150, 104],
    [226, 128, 160],
    [88, 82, 140],
    [66, 164, 170],
    [236, 142, 72],
];
const TROUSERS: [Rgb; 4] = [[52, 62, 92], [64, 62, 66], [150, 132, 100], [92, 74, 60]];
const COATS: [Rgb; 7] = [
    [74, 62, 56],
    [58, 60, 74],
    [92, 48, 46],
    [66, 82, 66],
    [110, 96, 78],
    [70, 74, 104],
    [128, 104, 70],
];
/// The colours of long dresses where drivers do not dress as in Europe.
pub(crate) const GOWNS: [Rgb; 4] = [
    [196, 84, 60],
    [222, 190, 110],
    [120, 60, 96],
    [232, 226, 212],
];
const STRAW: Rgb = [222, 200, 146];
const LEATHER: Rgb = [70, 52, 40];

pub(crate) fn pick<T: Copy>(seed: u64, salt: u64, options: &[T]) -> T {
    options[(roll(seed, salt) * options.len() as f32) as usize % options.len()]
}

/// What the person of `look` and `seed` wears on an outing in a `year`: a shirt, or a coat or a long
/// skirt before 1950.
pub fn casual(look: &Look, year: YearCe, seed: u64) -> Dress {
    let woman = look.build == Build::Woman;
    if year >= YearCe(1950.0) {
        let logos = logos(year);
        let logo = (roll(seed, 41) < 0.4 && !logos.is_empty()).then(|| pick(seed, 42, logos));
        let (shirt, trousers) = (pick(seed, 43, &SHIRTS), pick(seed, 44, &TROUSERS));
        return Dress {
            clothes: Clothes {
                sleeves: 0.42,
                logo,
                ..Clothes::new(shirt, trousers, LEATHER)
            },
            robe: false,
            worn: Headgear::BARE,
        };
    }
    let coat = pick(seed, 45, &COATS);
    let trousers = if woman {
        coat
    } else {
        pick(seed, 44, &TROUSERS)
    };
    let YearCe(when) = year;
    Dress {
        clothes: Clothes::new(coat, trousers, LEATHER),
        robe: woman,
        worn: match (woman, when) {
            (true, ..1880.0) => Headgear::new(Hat::Wide(10), STRAW),
            (true, 1915.0..) => Headgear::new(Hat::Cloche, pick(seed, 47, &COATS)),
            (false, ..1700.0) => Headgear::BARE,
            (false, ..1800.0) => Headgear::new(Hat::Tricorn, [32, 26, 24]),
            (false, ..1880.0) => Headgear::new(Hat::Topper, [30, 30, 34]),
            (false, 1915.0..) => Headgear::new(Hat::Fedora, pick(seed, 47, &COATS)),
            _ => Headgear::new(Hat::Boater, STRAW),
        },
    }
}

/// How someone sits.
pub struct Sits {
    /// The seat under their hips.
    pub at: Vec3,
    /// How far (m) over it their ankles are.
    pub drop: f32,
    /// How far (m) they lean back.
    pub lean: f32,
    /// How far ahead and over the seat their hands are, and to each side.
    pub hands: [f32; 3],
}

/// A figure that `sits` so, looking ahead.
pub fn seated(sits: Sits, look: Look, dress: &Dress, who: u64) -> Figure {
    let Sits {
        at: seat,
        drop,
        lean,
        hands: [ahead, up, apart],
    } = sits;
    let v = |x: f32, y: f32, z: f32| seat + Vec3::new(x, y, z);
    let both = |x, y, z: f32| [v(x, y, -z), v(x, y, z)];
    let trunk = 0.51 * look.tall();
    let high = (trunk * trunk - lean * lean).sqrt().min(trunk);
    let pose = Pose {
        hips: v(0.0, 0.07, 0.0),
        neck: v(-lean, 0.07 + if lean > 0.0 { high } else { trunk }, 0.0),
        hands: both(ahead, up, apart),
        ankles: both(0.45, drop, 0.13),
        knees: Vec3::new(1.0, 1.0, 0.0),
        size: 1.0,
    };
    let mut l = figure::body(&look, &dress.clothes, &pose);
    if dress.robe {
        let skirt = l.of(dress.clothes.shirt);
        taper(skirt, v(0.0, 0.08, 0.0), v(0.43, 0.07, 0.0), 0.16, 0.14);
        taper(skirt, v(0.43, 0.1, 0.0), v(0.45, -0.27, 0.0), 0.15, 0.17);
    }
    Figure {
        body: l.mesh(),
        head: Head::new(look, dress.worn, pose.neck, who),
    }
}

/// The baby of a passenger, which few have.
fn baby(look: &Look, folk: Folk, seed: u64) -> Option<Baby> {
    Baby::of(look, folk, seed, Room::SEATED)
}

/// Someone of number `who` among `folk` who is carried: on a seat at the origin with their hands on
/// their knees, their ankles `drop` over it and a roof `room` over it, in what `dress` says for their
/// look and their seed.
pub fn carried(
    (drop, room): (f32, f32),
    folk: Folk,
    who: u64,
    dress: impl Fn(&Look, u64) -> Dress,
) -> Figure {
    /// How far apart the seeds of the next who might fit are.
    const NEXT: u64 = 1 << 20;
    // Leaning back, and more so the lower the roof is; the tall take another one.
    let lean = if room < 1.0 { 0.17 } else { 0.05 };
    let high = |look: &Look| {
        let trunk = 0.51 * look.tall();
        0.07 + (trunk * trunk - lean * lean).sqrt() + HEAD_M
    };
    let (seed, look) = (0..)
        .map(|k| who + k * NEXT)
        .map(|seed| (seed, Look::new(seed, folk)))
        .find(|(_, look)| high(look) < room - 0.02)
        .expect("someone fits");
    // Beside a baby before them, if they have one.
    let sits = Sits {
        at: Vec3::ZERO,
        drop,
        lean,
        hands: [0.27, 0.2, 0.12],
    };
    let mut dress = dress(&look, seed);
    dress.clothes.baby = baby(&look, folk, seed);
    // Hats are off where there is no room for them.
    if room < 1.2 {
        dress.worn = Headgear::BARE;
    }
    seated(sits, look, &dress, seed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::CalendarYear;
    use timefly_people::figure::Pose;

    /// Of those who are carried a few have a baby with them, and in the past only one not born yet:
    /// their seats' backs are where a sling would be.
    #[test]
    fn a_few_passengers_have_babies() {
        for year in [1857, 1974, 2026].map(CalendarYear) {
            let folk = Folk::everyone(year);
            let with: Vec<Baby> = (0..400)
                .filter_map(|who| baby(&Look::new(who, folk), folk, who))
                .collect();
            assert!((4..60).contains(&with.len()), "{year:?} {}", with.len());
            let seen = with.iter().any(|b| *b != Baby::Expected);
            assert_eq!(seen, year == CalendarYear::PRESENT, "{year:?}");
        }
    }

    /// Their hands reach the baby before them.
    #[test]
    fn hands_reach_the_baby() {
        let look = Look::new(1, Folk::everyone(CalendarYear::PRESENT));
        let hands = Baby::front(&look, 1).held().unwrap();
        let pose = Pose {
            hips: Vec3::ZERO,
            neck: Vec3::Y * 0.51,
            hands,
            ankles: [Vec3::ZERO; 2],
            knees: Vec3::X,
            size: 1.0,
        };
        let torso = pose.torso(look.build);
        for (side, hand) in [-1.0, 1.0].into_iter().zip(hands) {
            assert!(torso.shoulder(side).distance(hand) < figure::ARM_M);
        }
    }
}
