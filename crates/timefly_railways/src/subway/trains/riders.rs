//! The people who sit in the cars, reading newspapers and books, in the clothes of the year.

use bevy_math::{Quat, Vec2, Vec3};
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::city::newspapers::{self, edition, opens_from_right};
use timefly_core::settlement::city::street_signs::StreetVoice;
use timefly_core::settlement::skins::peoples;
use timefly_core::settlement::world_parts::WorldPart;
use timefly_core::transport::subway::City;
use timefly_geom::newspaper::{Newspaper, SHEET, Words};
use timefly_geom::people::figure::{self, Clothes, Pose};
use timefly_geom::people::{
    Baby, Folk, Gaze, Hat, Head, Headgear, Layers, Look, Mind, Rgb, Room, Skins,
};
use timefly_geom::taper;

use super::super::letters::Board;
use super::super::paint::{Colour, Paint, dim, rgb};
use super::Era;
use super::shape::{SKIN_M, Shape};

/// The breadth (m) of a seat, and how high it is.
pub const SEAT_M: f32 = 0.48;
pub const SEAT_HIGH_M: f32 = 0.46;

struct Dress {
    coat: u32,
    legs: u32,
    skirt: bool,
    shoes: u32,
    hat: (Hat, u32),
}

const fn dress(coat: u32, legs: u32, skirt: bool, shoes: u32, hat: (Hat, u32)) -> Dress {
    Dress {
        coat,
        legs,
        skirt,
        shoes,
        hat,
    }
}

use Hat::{Bare, Cloche, Fedora, Knit, Peak};

const NONE: (Hat, u32) = (Bare, 0);

/// Until about 1965: hats, overcoats and stockings.
const HATTED: [Dress; 6] = [
    dress(0x3b3a3d, 0x35353a, false, 0x1c1714, (Fedora, 0x4a4642)),
    dress(0x7a3040, 0x6e2b3a, true, 0x2a1b18, (Cloche, 0x5b2432)),
    dress(0x6b563c, 0x4b4234, false, 0x3a2417, (Fedora, 0x76603f)),
    dress(0x2f4a5c, 0x2b4353, true, 0x1d1a1a, (Cloche, 0x24394a)),
    dress(0x4d5145, 0x3c3d38, false, 0x241c18, (Peak, 0x55524a)),
    dress(0x8a6f4e, 0x3d3630, false, 0x2b1d14, NONE),
];

/// To about 1985: wide collars, bright knits and denim.
const SEVENTIES: [Dress; 6] = [
    dress(0x8d4a22, 0x35507a, false, 0x4a2c1a, NONE),
    dress(0xc98a1f, 0x5a3a24, false, 0x3a2418, NONE),
    dress(0x3f5a34, 0x2f4668, false, 0x6a4a2e, (Peak, 0x2d3f6a)),
    dress(0xa8323a, 0x7b2a35, true, 0x2a1c1c, NONE),
    dress(0x4b4a63, 0x4a4650, false, 0x1d1a1a, (Fedora, 0x3c3a3a)),
    dress(0xd8cdb4, 0x39598a, false, 0xe8e4da, NONE),
];

/// To about 2005: big jackets, suits and trainers.
const NINETIES: [Dress; 6] = [
    dress(0x2f3f7a, 0x3b5576, false, 0xe9e6e0, (Peak, 0x1f2a55)),
    dress(0x6b2f6e, 0x202024, false, 0x1c1a1c, NONE),
    dress(0x4a4d52, 0x43464b, false, 0x1a1614, NONE),
    dress(0x1f7a78, 0x4a6a92, false, 0xd8d6d0, NONE),
    dress(0xb5343a, 0x24252a, true, 0x1d1a1a, NONE),
    dress(0xc9b083, 0x5b5245, false, 0x4a3020, (Knit, 0x5a2f2a)),
];

const TODAY: [Dress; 6] = [
    dress(0x1f2226, 0x2a3442, false, 0xeceae6, (Knit, 0x8a8478)),
    dress(0xb78a5a, 0x1f2124, false, 0x2a2422, NONE),
    dress(0x4c5c44, 0x3d5270, false, 0x9a7650, (Peak, 0x20262e)),
    dress(0x7f8a96, 0x24262b, false, 0xf0efec, NONE),
    dress(0xc85a3c, 0x2c3e58, false, 0xe4e0d8, NONE),
    dress(0x2b3a5c, 0x55585c, false, 0x33241c, NONE),
];

#[derive(Clone, Copy, PartialEq)]
enum Reading {
    /// A sheet as wide as the reader's reach.
    Broadsheet,
    Tabloid,
    Book,
}

/// Where a rider's parts are: the seat's front of the wall, and the way they face.
#[derive(Clone, Copy)]
struct Place {
    at: Vec3,
    /// 1 on the right side of the car, facing its left.
    side: f32,
}

impl Place {
    /// The point `right` of the rider's middle, `up` from the floor and `front` of the seat's
    /// back.
    fn at(&self, right: f32, up: f32, front: f32) -> Vec3 {
        self.at + self.turned(Vec3::new(right, up, front))
    }

    /// The turn (radians) of someone modelled facing `x` who sits here.
    fn yaw(&self) -> f32 {
        self.side * std::f32::consts::FRAC_PI_2
    }

    fn turned(&self, v: Vec3) -> Vec3 {
        Vec3::new(v.x * self.side, v.y, -v.z * self.side)
    }
}

/// The people in a car.
#[derive(Default)]
pub(super) struct Readers {
    /// What they read, and the words on it ([`newspapers::SHEET`]).
    pub papers: Paint,
    pub words: Paint,
    pub bodies: Layers,
    pub heads: Vec<Head>,
}

/// Seats some readers on the benches of a car: others in each variant.
pub(super) fn seat(shape: &Shape, cab: bool, variant: usize, era: Era) -> Readers {
    let mut all = Readers::default();
    let wall = shape.side_m - SKIN_M - 0.055;
    let mut n = variant * 7;
    for (k, [a, b]) in shape.benches(cab).into_iter().enumerate() {
        let count = ((b - a) / SEAT_M).round();
        for side in [1.0f32, -1.0] {
            let row = k * 2 + usize::from(side < 0.0);
            // One on most benches, two on some, never side by side.
            let taken: &[usize] = match (row + variant) % 5 {
                0 => &[],
                1 if count >= 6.0 => &[1, 5],
                3 if count >= 4.0 => &[0, 3],
                _ if count < 3.0 => &[0],
                _ => &[2],
            };
            for &i in taken.iter().filter(|i| (**i as f32) < count) {
                let x = a + (i as f32 + 0.5) * (b - a) / count;
                let place = Place {
                    at: Vec3::new(x, 0.0, wall * side),
                    side,
                };
                reader(&mut all, &place, n, era, shape.city());
                n += 1;
            }
        }
    }
    all
}

/// Who sits in a car.
struct Rider {
    seed: u64,
    dress: &'static Dress,
    look: Look,
    baby: Option<Baby>,
}

impl Rider {
    fn new(n: usize, era: Era, city: City) -> Self {
        let year = era.year.get();
        let wardrobe = match year {
            ..=1965 => &HATTED,
            1966..=1985 => &SEVENTIES,
            1986..=2005 => &NINETIES,
            _ => &TODAY,
        };
        let dress = &wardrobe[(n * 5 + 1) % wardrobe.len()];
        let seed = 0x5eb_0000 + 97 * n as u64 + 7919 * year.unsigned_abs() as u64;
        let part = match city {
            City::NewYork => WorldPart::NorthAmerica,
            City::Beijing | City::Shanghai => WorldPart::China,
            City::Seoul => WorldPart::JapanKorea,
            City::Paris => WorldPart::NorthernEurope,
        };
        let folk = Folk {
            skin: Skins(peoples(part, city.middle(), era.year.into())),
            year,
            women: match dress.hat.0 {
                Cloche => 1.0,
                _ if dress.skirt => 1.0,
                Fedora => 0.0,
                _ => 0.5,
            },
        };
        let look = Look::new(seed, folk);
        let look = if dress.skirt {
            look.long_haired()
        } else {
            look
        };
        Self {
            seed,
            dress,
            look,
            baby: Baby::of(&look, folk, seed, Room::SEATED),
        }
    }
}

fn reader(all: &mut Readers, place: &Place, n: usize, era: Era, city: City) {
    let Rider {
        seed,
        dress,
        look,
        baby,
    } = Rider::new(n, era, city);
    let reading = match n % 5 {
        0 | 3 => Reading::Broadsheet,
        2 => Reading::Tabloid,
        _ => Reading::Book,
    };
    let [out, up, front] = match reading {
        Reading::Broadsheet => [0.31, 0.93, 0.4],
        Reading::Tabloid => [0.23, 0.92, 0.41],
        Reading::Book => [0.1, 0.84, 0.42],
    };
    // Modelled facing `x` over the floor under the back of their seat.
    let both = |x, y, z: f32| [Vec3::new(x, y, -z), Vec3::new(x, y, z)];
    let hips = Vec3::new(0.18, SEAT_HIGH_M + 0.075, 0.0);
    // Who has their arms full reads nothing.
    let arms = baby.and_then(|b| b.cradled());
    let pose = Pose {
        hips,
        neck: hips + Vec3::new(-0.01, 0.51 * look.tall(), 0.0),
        hands: arms.map_or(both(front, up, out), |held| held.map(|p| hips + p)),
        ankles: both(0.6, 0.075, 0.1),
        knees: Vec3::new(1.0, 1.0, 0.0),
        size: 1.0,
    };
    let cloth = hex(dress.legs);
    let clothes = Clothes {
        legs: if dress.skirt { 0.45 } else { 1.0 },
        baby,
        ..Clothes::new(hex(dress.coat), cloth, hex(dress.shoes))
    };
    let mut body = figure::body(&look, &clothes, &pose);
    if dress.skirt {
        let (lap, knee) = (Vec3::new(0.14, 0.56, 0.0), Vec3::new(0.56, 0.53, 0.0));
        taper(body.of(cloth), lap, knee, 0.17, 0.16);
    }
    let turn = Quat::from_rotation_y(place.yaw());
    all.bodies.append_with(&body, |p| place.at + turn * p);
    // Bent over the page, until a fly comes.
    let rest = Gaze {
        right: 0.0,
        up: if arms.is_some() { -0.12 } else { -0.38 },
    };
    all.heads.push(Head {
        yaw: place.yaw(),
        mind: Mind::new(seed, rest),
        ..Head::new(
            look,
            Headgear::new(dress.hat.0, hex(dress.hat.1)),
            place.at + turn * pose.neck,
            seed,
        )
    });
    if arms.is_some() {
        return;
    }
    match reading {
        Reading::Book => book(&mut all.papers, place, n),
        paper => {
            let voice = press(city);
            let tabloid = paper == Reading::Tabloid;
            let paper = edition(voice, YearCe::from(era.year), tabloid, seed);
            let held = Newspaper {
                tabloid,
                spine: Vec3::new(0.5, 0.93, 0.0),
                fold: 0.42,
                lean: 0.22,
                from_right: opens_from_right(voice),
                pick: n,
            };
            newspaper(all, place, &held, paper);
        }
    }
}

/// A colour written `0xrrggbb`.
fn hex(colour: u32) -> Rgb {
    let [_, r, g, b] = colour.to_be_bytes();
    [r, g, b]
}

/// The two halves of what is held open: for each its board from outside (what others see) and
/// from inside, about its middle, and half its size.
fn leaves(place: &Place, spine: [f32; 2], half: Vec2, fold: f32, lean: f32) -> [[Board; 2]; 2] {
    [-1.0, 1.0].map(|s| {
        let (sin, cos) = fold.sin_cos();
        // From the spine out to its edge, which comes back towards the reader.
        let along = place.turned(Vec3::new(s * cos, 0.0, -sin));
        let away = place.turned(Vec3::new(s * sin, 0.0, cos));
        let up = (Vec3::Y * lean.cos() + away * lean.sin()).normalize();
        let centre = place.at(0.0, spine[0], spine[1]) + along * half.x;
        let out = along.cross(up).normalize();
        let out = if out.dot(away) < 0.0 { -out } else { out };
        // A board's height runs along `out × along`.
        let board = |out: Vec3| {
            let along = if out.cross(along).dot(up) > 0.0 {
                along
            } else {
                -along
            };
            Board { centre, along, out }
        };
        [board(out), board(-out)]
    })
}

/// Who prints what they read.
pub(super) fn press(city: City) -> StreetVoice {
    match city {
        City::NewYork => StreetVoice::AmericanEnglish,
        City::Beijing | City::Shanghai => StreetVoice::ChineseSimplified,
        City::Paris => StreetVoice::EuropeanFrench,
        City::Seoul => StreetVoice::Korean,
    }
}

fn newspaper(all: &mut Readers, place: &Place, held: &Newspaper, paper: newspapers::Edition) {
    let turned = |v: Vec3| Vec3::new(v.z, v.y, v.x);
    let at = |v: Vec3| {
        let v = turned(v);
        place.at(v.x, v.y, v.z)
    };
    let srgb = |[r, g, b]: Rgb| rgb(u32::from_be_bytes([0, r, g, b]));
    let (plain, words) = held.draw();
    for piece in plain {
        let colour = dim(srgb(piece.colour), piece.light);
        let out = place.turned(turned(piece.out));
        all.papers.quad(piece.corners.map(at), colour, out);
    }
    for (which, piece) in words {
        let cell = match which {
            Words::Name => paper.name,
            Words::Front => paper.front,
            Words::Inside => paper.inside,
        };
        // The sheet is white, so that it takes the paper's colour.
        let colour = dim(srgb(SHEET), piece.light);
        let uv = newspapers::corners(cell);
        let corners = [0, 1, 2, 3].map(|k| (at(piece.corners[k]), colour, uv[k].into()));
        all.words.face(&corners, place.turned(turned(piece.out)));
    }
}

fn book(paint: &mut Paint, place: &Place, n: usize) {
    const COVERS: [u32; 6] = [0x8c2f2a, 0x2f5a7c, 0x3d6b48, 0xc9972e, 0x5b3a6a, 0xd9d2c0];
    let cover = rgb(COVERS[(n * 5 + 1) % COVERS.len()]);
    let ink = rgb(COVERS[(n * 5 + 4) % COVERS.len()]);
    let half = Vec2::new(0.07, 0.105);
    let grey = rgb(0x9b978c);
    for page in leaves(place, [0.88, 0.46], half, 0.3, 0.5) {
        let [outer, inner] = page;
        outer.panel(paint, Vec2::ZERO, half, 0.008, cover);
        outer.panel(
            paint,
            Vec2::new(0.0, 0.045),
            Vec2::new(0.045, 0.012),
            0.011,
            ink,
        );
        outer.panel(
            paint,
            Vec2::new(0.0, -0.03),
            Vec2::new(0.032, 0.032),
            0.011,
            dim(ink, 0.8),
        );
        inner.panel(paint, Vec2::ZERO, half * 0.95, 0.004, rgb(0xf0ebdc));
        for k in 0..9 {
            let y = 0.075 - 0.0185 * k as f32;
            inner.panel(
                paint,
                Vec2::new(0.0, y),
                Vec2::new(0.052, 0.003),
                0.006,
                grey,
            );
        }
    }
}

/// How the lamps overhead light a face with this normal.
fn lit(n: Vec3) -> f32 {
    0.74 + 0.22 * n.y + 0.05 * n.x
}

/// An oval with its axes along the car's: its half sizes across the rider, up, and before them.
pub(super) fn oval(
    paint: &mut Paint,
    centre: Vec3,
    half: Vec3,
    [rows, sides]: [usize; 2],
    colour: Colour,
) {
    let at = |row: usize, side: usize| {
        let (sp, cp) = (row as f32 / rows as f32 * std::f32::consts::PI).sin_cos();
        let (st, ct) = (side as f32 / sides as f32 * std::f32::consts::TAU).sin_cos();
        Vec3::new(sp * ct, cp, sp * st)
    };
    let corner = |n: Vec3| (centre + n * half, dim(colour, lit(n)), Vec2::ZERO);
    for r in 0..rows {
        for s in 0..sides {
            let c = [at(r, s), at(r, s + 1), at(r + 1, s + 1), at(r + 1, s)];
            let towards = c[0] + c[1] + c[2] + c[3];
            // The rows by its poles are triangles.
            if r == 0 {
                paint.face(&[corner(c[0]), corner(c[2]), corner(c[3])], towards);
            } else if r + 1 == rows {
                paint.face(&[corner(c[0]), corner(c[1]), corner(c[2])], towards);
            } else {
                paint.face(&c.map(corner), towards);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::CalendarYear;

    /// Some of today's riders have a baby in a carrier, and those before had none.
    #[test]
    fn a_few_riders_have_babies_in_carriers_today() {
        for city in [City::NewYork, City::Beijing, City::Paris] {
            let carriers = |year| {
                let era = Era { year };
                (0..60)
                    .filter(|&n| matches!(Rider::new(n, era, city).baby, Some(Baby::Front(_))))
                    .count()
            };
            let today = carriers(CalendarYear::PRESENT);
            assert!((1..=12).contains(&today), "{today} of 60");
            for year in [1936, 1974, 1991] {
                assert_eq!(carriers(CalendarYear(year)), 0, "{year}");
            }
        }
    }

    /// Whoever has a baby holds it, or the belly it is in, and no paper or book.
    #[test]
    fn who_has_a_baby_reads_nothing() {
        let era = Era {
            year: CalendarYear::PRESENT,
        };
        let place = Place {
            at: Vec3::ZERO,
            side: 1.0,
        };
        for n in 0..60 {
            let mut all = Readers::default();
            reader(&mut all, &place, n, era, City::NewYork);
            let holds = Rider::new(n, era, City::NewYork).baby.is_some();
            assert_eq!(all.papers.is_empty(), holds, "{n}");
        }
    }
}
