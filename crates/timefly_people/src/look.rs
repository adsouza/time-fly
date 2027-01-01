//! How someone looks: a pick from each feature's own set of options, made one by one, so that they
//! mix every way.
use super::paint::{Rgb, mix};
use timefly_core::culture::hominins::Hominin;
use timefly_core::deep_time::CalendarYear;

/// Skin from pale yellow to dark chocolate, evenly graded by eye.
const TONES: [Rgb; 9] = [
    [253, 210, 122],
    [248, 197, 118],
    [238, 185, 115],
    [222, 164, 104],
    [198, 136, 82],
    [168, 108, 62],
    [134, 82, 46],
    [104, 62, 36],
    [78, 46, 28],
];
/// Between two of them there is one more.
pub const TONE_COUNT: u8 = 2 * TONES.len() as u8 - 1;

/// Everyone's hair is black.
pub const HAIR: Rgb = [30, 27, 30];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Curl {
    Straight,
    Wavy,
    Curly,
    Coily,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Length {
    Bald,
    /// Bald on top.
    Ring,
    Cropped,
    Short,
    /// To the jaw.
    Bob,
    Shoulder,
    /// Down the back.
    Long,
    /// To the waist.
    Flowing,
}

/// How hair falls about the forehead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Front {
    Swept,
    Fringe,
    Parted,
    /// Off a high forehead.
    High,
    /// Up in front.
    Quiff,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Beard {
    None,
    Stubble,
    Moustache,
    Goatee,
    Short,
    Full,
    Long,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Nose {
    Button,
    /// A long rounded one, straight out.
    Long,
    Broad,
    Hooked,
    /// Turned up at its tip.
    Upturned,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Glasses {
    None,
    Round,
    Square,
    /// Heavy above and light below.
    Browline,
    CatEye,
    Sunglasses,
}

/// Someone's features. Small whole numbers, so that alike people can share a mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Look {
    /// Which hominin lineage they belong to.
    pub kind: Hominin,
    /// From 0, pale yellow, to dark chocolate at [`TONE_COUNT`] - 1.
    pub tone: u8,
    /// How tall they are, in percent of the usual.
    pub height: u8,
    /// How long a face is, in percent of the usual.
    pub face: u8,
    pub build: Build,
    pub curl: Curl,
    pub length: Length,
    pub front: Front,
    pub beard: Beard,
    pub nose: Nose,
    /// In percent of the usual.
    pub nose_size: u8,
    /// How thick the lips are, from 0, a line, to 4.
    pub lips: u8,
    /// How far (from 0 to 3) the lids are down, or [`SHUT`].
    pub lids: u8,
    pub brows: u8,
    pub glasses: Glasses,
    /// The frame's colour, from [`FRAMES`].
    pub frame: u8,
}

/// The colours of spectacles' frames: the first is wire.
pub const FRAMES: [Rgb; 5] = [
    [196, 164, 92],
    [28, 28, 32],
    [112, 66, 36],
    [160, 40, 48],
    [42, 78, 124],
];

/// The shape of someone's body ([`super::shape::Torso`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Build {
    Man,
    Woman,
    Child,
}

/// The [`Look::lids`] of someone asleep.
pub const SHUT: u8 = 9;

/// The peoples that someone may be of: the lightest and darkest skin of each, in percent of the way
/// down the whole scale, and how many of all they are, by weight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Skins(pub [([u8; 2], u8); 3]);

impl Skins {
    pub const EVERYONE: Skins = Skins::of([0, 100]);

    /// Those of one people.
    pub const fn of(band: [u8; 2]) -> Self {
        Skins([(band, 1), ([0, 100], 0), ([0, 100], 0)])
    }

    /// The people that whoever has this `roll` (0 to 1) is of.
    fn band(&self, roll: f32) -> [u8; 2] {
        pick(roll, &self.0.map(|(band, share)| (band, f32::from(share))))
    }

    /// The [`Look::tone`] this far (0 to 1) from the lightest to the darkest of the people of
    /// whoever has this `roll`.
    pub fn tone(&self, within: f32, roll: f32) -> u8 {
        let [light, dark] = self.band(roll).map(f32::from);
        let share = (light + (dark - light) * within) / 100.0;
        (share * f32::from(TONE_COUNT - 1)).round() as u8
    }
}

/// Who someone is a pick from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Folk {
    pub skin: Skins,
    pub year: CalendarYear,
    /// How many of them are women, 0 to 1.
    pub women: f32,
    pub kind: Hominin,
}

impl Folk {
    /// The people of a great city, or of anywhere with people from all over.
    pub fn everyone(year: CalendarYear) -> Self {
        Folk {
            skin: Skins::EVERYONE,
            year,
            women: 0.5,
            kind: Hominin::Sapiens,
        }
    }

    /// Those of them who are of one people, as a family is, by a `roll` (0 to 1).
    pub fn kin(self, roll: f32) -> Self {
        let skin = Skins::of(self.skin.band(roll));
        Folk { skin, ..self }
    }

    /// The same, with this share of women.
    pub fn women(self, women: f32) -> Self {
        Folk { women, ..self }
    }

    /// The same, of this hominin lineage.
    pub fn kind(self, kind: Hominin) -> Self {
        Folk { kind, ..self }
    }
}

/// 0 to 1 for `seed`, another for each `salt`.
pub fn roll(seed: u64, salt: u64) -> f32 {
    let mut z = seed
        .wrapping_add(salt.wrapping_mul(0x9e37_79b9_7f4a_7c15))
        .wrapping_add(0x5851_f42d_4c95_7f2d);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

/// One of `options` by their weights.
fn pick<T: Copy>(roll: f32, options: &[(T, f32)]) -> T {
    let mut left = roll * options.iter().map(|o| o.1).sum::<f32>();
    for &(option, weight) in options {
        left -= weight;
        if left < 0.0 {
            return option;
        }
    }
    options[options.len() - 1].0
}

impl Look {
    /// The person of `seed` among `folk`.
    pub fn new(seed: u64, folk: Folk) -> Look {
        let r = |salt| roll(seed, salt);
        let between = |salt, [a, b]: [f32; 2]| (a + (b - a) * r(salt)).round() as u8;
        let most = f32::from(TONE_COUNT - 1) / 100.0;
        let band = folk.skin.band(r(17)).map(f32::from);
        let woman = r(16) < folk.women;
        let base = Look {
            kind: folk.kind,
            tone: between(1, band.map(|s| s * most)),
            height: between(2, if woman { [90.0, 105.0] } else { [94.0, 110.0] }),
            build: if woman { Build::Woman } else { Build::Man },
            face: between(3, [90.0, 112.0]),
            curl: pick(
                r(4),
                &[
                    (Curl::Straight, 3.0),
                    (Curl::Wavy, 2.5),
                    (Curl::Curly, 2.5),
                    (Curl::Coily, 2.5),
                ],
            ),
            length: length(r(5), woman),
            front: pick(
                r(6),
                &[
                    (Front::Swept, 2.0),
                    (Front::Fringe, 2.0),
                    (Front::Parted, 1.5),
                    (Front::High, 1.0),
                    (Front::Quiff, 1.0),
                ],
            ),
            beard: beard(r(7), !woman),
            nose: pick(
                r(8),
                &[
                    (Nose::Button, 2.0),
                    (Nose::Long, 2.0),
                    (Nose::Broad, 2.0),
                    (Nose::Hooked, 1.4),
                    (Nose::Upturned, 1.4),
                ],
            ),
            nose_size: between(9, [72.0, 145.0]),
            lips: between(10, [-0.4, 4.4]),
            lids: between(11, [0.0, 3.0]),
            brows: between(12, [0.0, 3.0]),
            glasses: glasses(r(13), r(14), folk.year),
            frame: if folk.year < CalendarYear(1900) {
                0
            } else {
                between(15, [0.0, FRAMES.len() as f32 - 1.0])
            },
        };
        if folk.kind == Hominin::Sapiens {
            base
        } else {
            archaic_look(seed, woman, base)
        }
    }

    /// A child of `seed` among `folk`: smooth-cheeked, with a full head of hair.
    pub fn child(seed: u64, folk: Folk) -> Look {
        let look = Look::new(seed, folk);
        Look {
            build: Build::Child,
            beard: Beard::None,
            length: if look.length <= Length::Ring {
                Length::Short
            } else {
                look.length
            },
            nose: if look.nose == Nose::Hooked {
                Nose::Button
            } else {
                look.nose
            },
            nose_size: look.nose_size.min(100),
            face: if folk.kind == Hominin::Sapiens {
                90
            } else {
                look.face.min(96)
            },
            glasses: if look.glasses == Glasses::Sunglasses {
                Glasses::None
            } else {
                look.glasses
            },
            ..look
        }
    }

    /// The same, asleep, with nothing on their nose.
    pub fn asleep(self) -> Look {
        Look {
            lids: SHUT,
            glasses: Glasses::None,
            ..self
        }
    }

    /// The same, with hair at least as long as a bob.
    pub fn long_haired(self) -> Look {
        Look {
            length: self.length.max(Length::Bob),
            ..self
        }
    }

    pub fn skin(&self) -> Rgb {
        let (k, half) = (usize::from(self.tone / 2), self.tone % 2);
        if half == 0 {
            TONES[k]
        } else {
            mix(TONES[k], TONES[k + 1], 0.5)
        }
    }

    /// Hair, brow, and beard colour (const [`HAIR`] stays black for modern humans).
    pub fn hair_colour(&self) -> Rgb {
        match self.kind {
            Hominin::Sapiens => HAIR,
            Hominin::Neanderthal => {
                match (self.tone.wrapping_add(self.lips).wrapping_add(self.brows)) % 3 {
                    0 => [52, 34, 24],
                    1 => [86, 48, 28],
                    _ => [112, 52, 30],
                }
            }
            Hominin::Denisovan | Hominin::Erectus | Hominin::Floresiensis => [34, 28, 26],
            Hominin::Australopithecus => [62, 42, 28],
        }
    }

    /// Lips are redder and darker than the face about them.
    pub fn lip(&self) -> Rgb {
        mix(self.skin(), [142, 46, 50], 0.42)
    }

    /// How tall they are, of the usual.
    pub fn tall(&self) -> f32 {
        f32::from(self.height) / 100.0
    }
}

fn archaic_look(seed: u64, woman: bool, base: Look) -> Look {
    let r = |salt| roll(seed, salt);
    let between = |salt, [a, b]: [f32; 2]| (a + (b - a) * r(salt)).round() as u8;
    let common = Look {
        glasses: Glasses::None,
        frame: 0,
        front: pick(r(26), &[(Front::Swept, 2.0), (Front::Fringe, 1.5)]),
        ..base
    };
    match base.kind {
        Hominin::Sapiens => base,
        Hominin::Neanderthal => Look {
            height: between(22, if woman { [86.0, 96.0] } else { [90.0, 100.0] }),
            face: between(23, [86.0, 98.0]),
            nose: pick(
                r(28),
                &[(Nose::Broad, 2.5), (Nose::Long, 1.5), (Nose::Hooked, 1.0)],
            ),
            nose_size: between(29, [115.0, 145.0]),
            brows: 3,
            curl: pick(
                r(24),
                &[(Curl::Wavy, 2.5), (Curl::Straight, 1.5), (Curl::Curly, 1.0)],
            ),
            length: pick(
                r(25),
                &[
                    (Length::Short, 1.2),
                    (Length::Bob, 1.8),
                    (Length::Shoulder, 1.8),
                    (Length::Long, 1.2),
                ],
            ),
            beard: if woman {
                Beard::None
            } else {
                pick(
                    r(27),
                    &[(Beard::Short, 1.5), (Beard::Full, 2.5), (Beard::Long, 1.0)],
                )
            },
            ..common
        },
        Hominin::Denisovan => Look {
            height: between(22, if woman { [92.0, 102.0] } else { [96.0, 108.0] }),
            face: between(23, [82.0, 94.0]),
            nose: pick(r(28), &[(Nose::Broad, 2.5), (Nose::Long, 1.5)]),
            nose_size: between(29, [108.0, 135.0]),
            brows: 3,
            curl: pick(r(24), &[(Curl::Straight, 2.5), (Curl::Wavy, 1.5)]),
            length: pick(
                r(25),
                &[
                    (Length::Short, 1.5),
                    (Length::Shoulder, 2.0),
                    (Length::Long, 1.5),
                ],
            ),
            beard: if woman {
                Beard::None
            } else {
                pick(
                    r(27),
                    &[(Beard::Short, 1.8), (Beard::Full, 2.0), (Beard::None, 0.7)],
                )
            },
            ..common
        },
        Hominin::Erectus => Look {
            height: between(22, if woman { [86.0, 98.0] } else { [92.0, 104.0] }),
            face: between(23, [88.0, 100.0]),
            nose: Nose::Broad,
            nose_size: between(29, [100.0, 125.0]),
            brows: 3,
            curl: pick(
                r(24),
                &[(Curl::Wavy, 2.0), (Curl::Curly, 1.5), (Curl::Straight, 1.0)],
            ),
            length: pick(
                r(25),
                &[
                    (Length::Cropped, 1.2),
                    (Length::Short, 2.0),
                    (Length::Bob, 1.5),
                ],
            ),
            beard: if woman {
                Beard::None
            } else {
                pick(
                    r(27),
                    &[
                        (Beard::None, 1.5),
                        (Beard::Stubble, 1.5),
                        (Beard::Short, 1.2),
                    ],
                )
            },
            ..common
        },
        Hominin::Floresiensis => Look {
            height: between(22, if woman { [58.0, 66.0] } else { [60.0, 68.0] }),
            face: between(23, [92.0, 104.0]),
            nose: pick(r(28), &[(Nose::Broad, 2.0), (Nose::Button, 1.5)]),
            nose_size: between(29, [88.0, 112.0]),
            brows: between(30, [2.0, 3.0]),
            curl: pick(r(24), &[(Curl::Wavy, 2.0), (Curl::Curly, 1.5)]),
            length: pick(
                r(25),
                &[
                    (Length::Short, 1.8),
                    (Length::Bob, 1.8),
                    (Length::Shoulder, 1.2),
                ],
            ),
            beard: if woman {
                Beard::None
            } else {
                pick(
                    r(27),
                    &[
                        (Beard::None, 1.5),
                        (Beard::Stubble, 1.5),
                        (Beard::Short, 1.2),
                    ],
                )
            },
            ..common
        },
        Hominin::Australopithecus => Look {
            height: between(22, if woman { [62.0, 72.0] } else { [68.0, 78.0] }),
            face: between(23, [92.0, 104.0]),
            nose: Nose::Broad,
            nose_size: between(29, [75.0, 92.0]),
            brows: 3,
            curl: Curl::Wavy,
            length: pick(r(25), &[(Length::Cropped, 2.0), (Length::Short, 2.0)]),
            beard: Beard::None,
            ..common
        },
    }
}

fn length(roll: f32, woman: bool) -> Length {
    let bald = if woman { 0.15 } else { 1.0 };
    let long = if woman { 1.9 } else { 0.7 };
    pick(
        roll,
        &[
            (Length::Bald, bald),
            (Length::Ring, if woman { 0.0 } else { 1.0 }),
            (Length::Cropped, 2.4 * bald.max(0.3)),
            (Length::Short, 2.4),
            (Length::Bob, 1.1 * long),
            (Length::Shoulder, 1.1 * long),
            (Length::Long, 0.9 * long),
            (Length::Flowing, 0.6 * long),
        ],
    )
}

fn beard(roll: f32, any: bool) -> Beard {
    if !any {
        return Beard::None;
    }
    pick(
        roll,
        &[
            (Beard::None, 4.2),
            (Beard::Stubble, 0.9),
            (Beard::Moustache, 1.1),
            (Beard::Goatee, 0.9),
            (Beard::Short, 1.1),
            (Beard::Full, 1.0),
            (Beard::Long, 0.6),
        ],
    )
}

/// Spectacles were first made in Italy about 1290. Their frames were round for six centuries; the
/// others came in the 20th.
fn glasses(any: f32, which: f32, year: CalendarYear) -> Glasses {
    let worn = if year < CalendarYear(1300) {
        0.0
    } else if year < CalendarYear(1750) {
        0.05
    } else if year < CalendarYear(1900) {
        0.16
    } else if year < CalendarYear(1930) {
        0.25
    } else {
        0.42
    };
    if any >= worn {
        return Glasses::None;
    }
    let from = |start: i32, weight: f32| {
        if year >= CalendarYear(start) {
            weight
        } else {
            0.0
        }
    };
    pick(
        which,
        &[
            (Glasses::Round, 2.0),
            (Glasses::Square, from(1930, 2.0)),
            (Glasses::Browline, from(1947, 1.2)),
            (Glasses::CatEye, from(1939, 1.2)),
            (Glasses::Sunglasses, from(1929, 1.4)),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn crowd(folk: Folk) -> impl Iterator<Item = Look> {
        (0..4000).map(move |seed| Look::new(seed, folk))
    }

    /// Every option turns up beside every other.
    #[test]
    fn features_mix_every_way() {
        let folk = Folk::everyone(CalendarYear::PRESENT);
        let hair: HashSet<_> = crowd(folk).map(|l| (l.curl, l.length)).collect();
        assert_eq!(hair.len(), 4 * 8);
        let faces: HashSet<_> = crowd(folk).map(|l| (l.nose, l.beard)).collect();
        assert_eq!(faces.len(), 5 * 7);
        let worn: HashSet<_> = crowd(folk).map(|l| (l.glasses, l.lips)).collect();
        assert_eq!(worn.len(), 6 * 5);
        let tones: HashSet<_> = crowd(folk).map(|l| l.tone).collect();
        assert_eq!(tones.len(), usize::from(TONE_COUNT));
        let heights: Vec<u8> = crowd(folk).map(|l| l.height).collect();
        assert!(heights.iter().min() <= Some(&91) && heights.iter().max() >= Some(&109));
    }

    /// Men and women are about as many, or as many as a folk says, and no woman has a beard.
    #[test]
    fn there_are_men_and_women() {
        let women = |folk| crowd(folk).filter(|l| l.build == Build::Woman).count();
        let folk = Folk::everyone(CalendarYear::PRESENT);
        assert!((1_850..2_150).contains(&women(folk)));
        assert_eq!([0.0, 1.0].map(|w| women(folk.women(w))), [0, 4000]);
        assert!(crowd(folk.women(1.0)).all(|l| l.beard == Beard::None));
        assert!(crowd(folk.women(0.0)).any(|l| l.length == Length::Flowing));
        let child = Look::child(1, folk);
        assert_eq!(child.build, Build::Child);
    }

    /// Skin goes from pale yellow to dark chocolate without a step back, and hair is black.
    #[test]
    fn skin_darkens_all_along_the_scale() {
        let look = Look::new(1, Folk::everyone(CalendarYear::PRESENT));
        let light = |tone| {
            let [r, g, b] = Look { tone, ..look }.skin().map(u32::from);
            assert!(r >= g && g > b, "{tone}");
            r + g + b
        };
        let all: Vec<u32> = (0..TONE_COUNT).map(light).collect();
        assert!(all.windows(2).all(|w| w[1] < w[0]), "{all:?}");
        assert!(all[0] > 580 && all[all.len() - 1] < 170);
        assert!(HAIR.iter().all(|c| *c < 40));
    }

    #[test]
    fn nobody_wears_glasses_before_there_were_any() {
        assert!(crowd(Folk::everyone(CalendarYear(1200))).all(|l| l.glasses == Glasses::None));
        let old: HashSet<_> = crowd(Folk::everyone(CalendarYear(1776)))
            .map(|l| l.glasses)
            .collect();
        assert_eq!(old, HashSet::from([Glasses::None, Glasses::Round]));
    }

    #[test]
    fn a_folk_keeps_to_its_skins_and_children_have_no_beards() {
        let folk = Folk {
            skin: Skins::of([25, 50]),
            ..Folk::everyone(CalendarYear(1900))
        };
        assert!(crowd(folk).all(|l| (4..=8).contains(&l.tone)));
        // Of a land that two peoples share, some are each's, and a family is one's.
        let both = Folk {
            skin: Skins([([0, 25], 3), ([75, 100], 1), ([0, 100], 0)]),
            ..folk
        };
        let dark = crowd(both).filter(|l| l.tone >= 12).count();
        assert!((800..1200).contains(&dark), "{dark}");
        assert!(crowd(both).all(|l| l.tone <= 4 || l.tone >= 12));
        assert!(crowd(both.kin(0.9)).all(|l| l.tone >= 12));
        let children = (0..500).map(|s| Look::child(s, folk));
        for child in children {
            assert!(child.beard == Beard::None && child.length > Length::Ring);
        }
    }
}
