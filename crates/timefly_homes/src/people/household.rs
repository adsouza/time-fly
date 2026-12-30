//! Who is at home, and what each of them is doing: some of the homes have someone in, at whatever
//! the furniture there is for in that land and year.

use bevy_math::{Isometry3d, Mat3, Quat, Vec2, Vec3, Vec3Swizzles};
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::world_parts::WorldPart;
use timefly_geom::people::{Build, Folk, Glasses, HEAD_M, Look, Rgb, roll};

use super::babies;
use super::dress::{dress, folk};
use super::furs;
use super::pose::{Book, CHILD, News, Person, Prop, Scene, Shape, Who};
use super::{Doing, Perch, To};
use crate::furnish::Furniture;
use crate::patch::{Patch, Stand, Surface, Tint, flat};
use crate::plan::{Home, Room};
use crate::stock::{Piece, Spot};
use crate::style::{Dice, Style, Tradition};

/// The share of the homes with someone in.
const AT_HOME: f32 = 0.6;
/// The most people in one.
const MOST: usize = 3;
/// From when on the sets show games ([`crate::broadcast::Programme::of`]), and from when on
/// there were books in ordinary homes.
const GAMES_FROM: YearCe = YearCe(1965.0);
const BOOKS_FROM: YearCe = YearCe(1700.0);
/// The share of the grown-ups who read that have a newspaper, once there are any, and from when on
/// some were small.
const NEWS: f32 = 0.6;
const TABLOIDS_FROM: YearCe = YearCe(1900.0);
/// How far (m) before a set someone sits on the floor with a game.
const NEAR_SET_M: f32 = 1.75;
/// The nearest that two people are to each other (m).
const APART_M: f32 = 0.55;

/// A place for someone, and what they could do there.
#[derive(Clone, Copy)]
struct Chance {
    room: usize,
    /// The piece they are at, in [`Furniture::pieces`].
    piece: usize,
    at: Isometry3d,
    to: To,
    doing: Doing,
    sees: Option<Vec3>,
    /// How likely it is among the others.
    weight: f32,
}

/// Those at `home`, who take their places among its `furniture`: it gets the covers that are over
/// those in bed. `night` is 0 by day and 1 in the dark. Each comes with their room.
pub(crate) fn household(
    home: &Home,
    furniture: &mut Furniture,
    style: &Style,
    night: f32,
) -> Vec<(usize, Person, Shape)> {
    let mut dice = Dice::new(home.seed ^ 0x5eed_0fa7);
    if !dice.chance(AT_HOME) {
        return Vec::new();
    }
    let most = dice.pick(&[1, 2, 2, MOST]);
    let mut left: Vec<(f32, Chance)> = chances(furniture, style, night)
        .into_iter()
        // The likelier ones come first more often.
        .map(|c| (dice.roll().powf(1.0 / c.weight), c))
        .collect();
    left.sort_by(|a, b| b.0.total_cmp(&a.0));
    // A family.
    let folk = folk(style).kin(dice.roll());
    let mut people: Vec<(Chance, Person, Shape)> = Vec::new();
    for (_, chance) in left {
        if people.len() == most {
            break;
        }
        let with = |other: &Chance| other.piece == chance.piece && other.doing == chance.doing;
        let alike = people.iter().filter(|(c, ..)| c.doing == chance.doing);
        // Two may play, eat or watch side by side, and more may be in their beds.
        let company = chance.doing.in_bed()
            || matches!(chance.doing, Doing::Play | Doing::Eat | Doing::Watch)
                && alike
                    .clone()
                    .all(|(c, ..)| with(c) || c.room == chance.room);
        if alike.clone().next().is_some() && !company {
            continue;
        }
        let mut who = person(&mut dice, folk, style, chance.doing);
        babies::give(&mut who, style, folk, (chance.doing, chance.to));
        let mut scene = Scene {
            at: laid(furniture, &chance, who.look),
            to: chance.to,
            doing: chance.doing,
            sees: chance.sees,
            chopsticks: chopsticks(style),
            pot: srgb(style.pot),
            news: news(style, &who, false),
            book: book(style, &who),
        };
        let (mut one, mut shape) = Person::new(&who, &scene);
        // A newspaper takes more room than a book.
        if one.held == Some(Prop::Newspaper) && !fits(home, furniture, &chance, &one) {
            scene.news = None;
            (one, shape) = Person::new(&who, &scene);
        }
        // And a baby more than none.
        if one.baby.is_some() && !fits(home, furniture, &chance, &one) {
            who.dress.clothes.baby = None;
            (one, shape) = Person::new(&who, &scene);
        }
        let near = |(_, other, _): &(Chance, Person, Shape)| {
            let apart = one.solid.centre - other.solid.centre;
            apart.xz().length() < APART_M && apart.y.abs() < 1.5
        };
        if people.iter().any(near) || !fits(home, furniture, &chance, &one) {
            continue;
        }
        if let To::Bed { .. } = chance.to {
            cover(furniture, &chance, who.look);
        }
        people.push((chance, one, shape));
    }
    people.into_iter().map(|(c, p, s)| (c.room, p, s)).collect()
}

/// Whoever does this.
fn person(dice: &mut Dice, folk: Folk, style: &Style, doing: Doing) -> Who {
    let seed = u64::from((dice.roll() * 16_777_216.0) as u32);
    let young = match doing {
        Doing::Play => 0.6,
        Doing::Watch | Doing::Eat | Doing::Read | Doing::Sleep => 0.25,
        Doing::Music => 0.2,
        _ => 0.0,
    };
    let look = if dice.chance(young) {
        Look::child(seed, folk)
    } else {
        Look::new(seed, folk)
    };
    let look = match (doing, look.glasses) {
        (Doing::Sleep, _) => look.asleep(),
        // Nobody needs those indoors.
        (_, Glasses::Sunglasses) => Look {
            glasses: Glasses::None,
            ..look
        },
        _ => look,
    };
    let mut dress = dress(&look, style, dice);
    if doing.in_bed() {
        dress.worn = timefly_geom::people::Headgear::BARE;
        dress.skirt = None;
        if !furs::worn_in(style) {
            dress.clothes.sleeves = 0.9;
        }
    }
    Who { seed, look, dress }
}

/// Every place in the home where someone could be doing something.
fn chances(furniture: &Furniture, style: &Style, night: f32) -> Vec<Chance> {
    let sets: Vec<(usize, Stand)> = (furniture.fittings.iter())
        .filter(|f| f.1 == Piece::Television)
        .map(|f| (f.0, f.2))
        .collect();
    let mut out = Vec::new();
    for (piece, stand, perch) in &furniture.perches {
        let room = furniture.pieces[*piece].0;
        let at = stands(stand, perch);
        // The set they face, if they have one before them.
        let set = (sets.iter().filter(|s| s.0 == room))
            .map(|(_, s)| at.inverse() * s.place(Vec3::new(0.0, 0.75, 0.3)))
            .find(|p| p.x > 0.9 && p.x < 4.5 && p.z.abs() < 0.5 * p.x);
        for (doing, weight) in doings(perch.to, set.is_some(), style, night) {
            out.push(Chance {
                room,
                piece: *piece,
                at,
                to: perch.to,
                doing,
                sees: set.filter(|_| matches!(doing, Doing::Play | Doing::Watch)),
                weight,
            });
        }
    }
    if style.year >= GAMES_FROM {
        for (room, stand) in &sets {
            for x in [-0.38, 0.38] {
                let perch = Perch {
                    at: Vec3::new(x, 0.0, NEAR_SET_M),
                    front: Vec2::NEG_Y,
                    to: To::Ground {
                        seat: 0.0,
                        table: None,
                    },
                };
                let at = stands(stand, &perch);
                out.push(Chance {
                    room: *room,
                    piece: (furniture.pieces.iter())
                        .position(|p| p.0 == *room && p.1 == Piece::Television)
                        .unwrap_or_default(),
                    at,
                    to: perch.to,
                    doing: Doing::Play,
                    sees: Some(at.inverse() * stand.place(Vec3::new(0.0, 0.75, 0.3))),
                    weight: 1.6,
                });
            }
        }
    }
    out
}

/// What someone at a perch could be doing, and how likely each is.
fn doings(to: To, faces_set: bool, style: &Style, night: f32) -> Vec<(Doing, f32)> {
    let year = style.year;
    let awake = 1.0 - 0.6 * night;
    let idle = |out: &mut Vec<(Doing, f32)>| {
        if year >= BOOKS_FROM && lettered(style) {
            out.push((Doing::Read, 0.7 * awake));
        }
        if year < YearCe(1960.0) {
            out.push((Doing::Mend, 0.7 * awake));
        }
    };
    let mut out = Vec::new();
    match to {
        To::Sit(_) if faces_set && year >= GAMES_FROM => out.push((Doing::Play, 3.0)),
        To::Sit(_) if faces_set => out.push((Doing::Watch, 3.0)),
        To::Sit(_) => idle(&mut out),
        To::Table { .. } | To::Ground { table: Some(_), .. } => out.push((Doing::Eat, 1.0)),
        To::Ground { table: None, .. } => idle(&mut out),
        To::Desk { keys: Some(_), .. } => out.push((Doing::Type, 1.3 * awake)),
        To::Desk { keys: None, .. } => out.push((Doing::Write, 1.3 * awake)),
        To::Piano { .. } => out.push((Doing::Music, 1.6 * awake)),
        To::Fire(_) => out.push((Doing::Roast, 0.7)),
        To::Stove(_) => out.push((Doing::Cook, 2.2 * awake)),
        To::Bed { .. } => {
            out.push((Doing::Sleep, 0.45 + 2.0 * night));
            out.push((Doing::Rest, 0.3));
        }
        // What shops have, not homes.
        To::Counter { .. }
        | To::Chair { .. }
        | To::Tend(_)
        | To::Strike { .. }
        | To::Wheel { .. } => {}
    }
    out
}

/// The newspaper that `who` would rather read than a book. The big ones are only for home, where
/// nobody sits right beside the reader.
pub(super) fn news(style: &Style, who: &Who, abroad: bool) -> Option<News> {
    let press = style.press.filter(|_| lettered(style))?;
    let grown = who.look.build != Build::Child;
    let small = abroad || (style.year >= TABLOIDS_FROM && roll(who.seed, 83) < 0.35);
    (grown && roll(who.seed, 82) < NEWS).then_some(News {
        press,
        year: style.year,
        tabloid: small,
    })
}

/// The book that `who` would read, if any with a cover was written by then.
pub(super) fn book(style: &Style, who: &Who) -> Option<Book> {
    Book::new(style.shelf?, style.year, who.seed)
}

/// Whether ordinary homes of its tradition had books by [`BOOKS_FROM`].
pub(super) fn lettered(style: &Style) -> bool {
    use Tradition as T;
    !matches!(
        style.tradition,
        T::Camp | T::Woodland | T::Africa | T::Adobe | T::Yurt | T::Pacific | T::Arctic | T::Stilts
    ) || style.year >= YearCe(1950.0)
}

pub(super) fn chopsticks(style: &Style) -> bool {
    matches!(style.part, WorldPart::China | WorldPart::JapanKorea) && style.year >= YearCe(200.0)
}

/// Where someone at a `perch` of the piece on its `stand` is, but for how long they are in a bed.
pub(super) fn stands(stand: &Stand, perch: &Perch) -> Isometry3d {
    let ahead = stand.turn(Vec3::new(perch.front.x, 0.0, perch.front.y));
    let turn = if let To::Bed { .. } = perch.to {
        // Their face is up and their crown to the pillow.
        Quat::from_mat3(&Mat3::from_cols(Vec3::Y, -ahead, Vec3::Y.cross(-ahead)))
    } else {
        Quat::from_mat3(&Mat3::from_cols(ahead, Vec3::Y, ahead.cross(Vec3::Y)))
    };
    Isometry3d::new(stand.place(perch.at), turn)
}

/// How far (m) from the head of a bed the crown of someone in it is.
const FROM_HEAD_M: f32 = 0.15;

/// How far their hips are from the head of a bed.
fn down_the_bed(look: Look) -> f32 {
    FROM_HEAD_M + HEAD_M + 0.51 * look.tall() * size(look)
}

pub(super) fn size(look: Look) -> f32 {
    if look.build == Build::Child {
        CHILD
    } else {
        1.0
    }
}

fn laid(furniture: &Furniture, chance: &Chance, look: Look) -> Isometry3d {
    let off = match chance.to {
        To::Bed { .. } => Vec3::NEG_Y * down_the_bed(look),
        // Near enough to its edge that their knees are over it.
        To::Sit(seat) => {
            let edge = edge(&furniture.pieces[chance.piece].2, chance.at, seat);
            Vec3::X * (edge - KNEES_M * size(look)).max(0.0)
        }
        _ => Vec3::ZERO,
    };
    Isometry3d::new(chance.at * off, chance.at.rotation)
}

/// How far (m) before someone's hips the edge of the seat is, at the most: a thigh is longer.
const KNEES_M: f32 = 0.3;

/// How far ahead of someone at `at` the top `seat` high that they sit on goes, in a piece that is
/// `patches`.
fn edge(patches: &[Patch], at: Isometry3d, seat: f32) -> f32 {
    let own = |p: &Patch| p.at.map(|v| at.inverse() * v);
    let under = patches.iter().map(own).filter(|[a, b, c, d]| {
        let [lo, hi] = around([*a, *b, *c, *d].into_iter());
        let flat = hi.y - lo.y < 0.01 && (hi.y - seat).abs() < 0.03;
        flat && lo.x < 0.0 && hi.x > 0.0 && lo.z < 0.0 && hi.z > 0.0
    });
    under.flatten().map(|p| p.x).fold(0.0, f32::max)
}

/// Whether there is room for `one`: inside the walls and under the roof, clear of the stairs, of
/// the windows that stand open and of whatever else is in the room.
fn fits(home: &Home, furniture: &Furniture, chance: &Chance, one: &Person) -> bool {
    let room: &Room = &home.rooms[chance.room];
    let crown = one.crown();
    let feet = one.at * Vec3::new(if on_a_seat(chance.to) { 0.5 } else { 0.2 }, 0.0, 0.0);
    let foot = if chance.doing.in_bed() {
        one.solid.centre
    } else {
        feet
    };
    let inside =
        |p: Vec2, least: f32| (room.walls.iter()).all(|w| (p - w.a).dot(w.inward()) > least);
    // Whoever sits beside a window has their legs clear of its sill.
    let aside = if on_a_seat(chance.to) { 0.22 } else { 0.05 };
    if !inside(one.solid.centre.xz(), 0.12) || !inside(foot.xz(), aside) {
        return false;
    }
    if crown.y + 0.04 > room.over(crown.xz()) {
        return false;
    }
    let middle = one.solid.centre.xz();
    if (home.stairs.iter()).any(|s| s.rect.grown(0.2).holds(middle)) {
        return false;
    }
    let before = |w: &crate::plan::Way| {
        let way = w.middle(-0.4);
        way.xz().distance(middle) < 0.55 && way.y < crown.y + 0.3 && way.y > room.y[0]
    };
    if !chance.doing.in_bed() && home.ways.iter().any(before) {
        return false;
    }
    let own = furniture.pieces.iter().enumerate();
    let others = own.filter(|(k, (room, piece, _))| {
        *k != chance.piece && *room == chance.room && piece.spot() != Spot::Ceiling
    });
    let taken = volumes(chance, one);
    !others.into_iter().any(|(_, (_, _, patches))| {
        let [lo, hi] = around(patches.iter().flat_map(|p| p.at));
        // Not what lies flat on the floor.
        hi.y > room.y[0] + 0.05
            && (taken.iter()).any(|[a, b]| (a.max(lo) + 0.02).cmplt(b.min(hi)).all())
    })
}

fn on_a_seat(to: To) -> bool {
    matches!(
        to,
        To::Sit(_) | To::Table { .. } | To::Desk { .. } | To::Piano { .. }
    )
}

fn around(points: impl Iterator<Item = Vec3>) -> [Vec3; 2] {
    points.fold([Vec3::INFINITY, Vec3::NEG_INFINITY], |[lo, hi], p| {
        [lo.min(p), hi.max(p)]
    })
}

/// The boxes that someone fills: the legs and the trunk.
fn volumes(chance: &Chance, one: &Person) -> Vec<[Vec3; 2]> {
    let neck = one.hips.y + one.head.neck.y;
    let crown = neck + 0.3;
    let own: Vec<[Vec3; 2]> = match chance.to {
        To::Bed { .. } => vec![[Vec3::new(0.1, -0.5, -0.2), Vec3::new(0.4, 0.75, 0.2)]],
        To::Stove(_) => vec![[Vec3::new(-0.16, 0.02, -0.2), Vec3::new(0.16, crown, 0.2)]],
        To::Ground { .. } | To::Fire(_) => vec![
            [
                Vec3::new(-0.12, one.hips.y - 0.05, -0.36),
                Vec3::new(0.34, one.hips.y + 0.05, 0.36),
            ],
            [
                Vec3::new(-0.1, one.hips.y, -0.2),
                Vec3::new(0.2, crown, 0.2),
            ],
        ],
        _ => vec![
            [
                Vec3::new(0.3, 0.02, -0.18),
                Vec3::new(0.56, one.hips.y, 0.18),
            ],
            [
                Vec3::new(-0.06, one.hips.y, -0.2),
                Vec3::new(0.2, crown, 0.2),
            ],
        ],
    };
    // A baby on their back or before them.
    let baby = one.baby_reach().map(|[from, to]| {
        let [low, high] = [0.12, 0.5].map(|up| one.hips.y + up);
        [Vec3::new(from, low, -0.14), Vec3::new(to, high, 0.14)]
    });
    // What they hold open before them.
    let news = (one.held == Some(Prop::Newspaper)).then(|| {
        let hands = one.hands(0.0);
        let [low, high] = [-0.24, 0.27].map(|y| Vec3::Y * y);
        [hands[0] + low, hands[1] + high + Vec3::X * 0.12]
    });
    let own = own.into_iter().chain(news).chain(baby);
    let corners = |[a, b]: [Vec3; 2]| {
        (0..8).map(move |k| {
            let pick = |i: usize| if k >> i & 1 == 0 { a[i] } else { b[i] };
            one.at * Vec3::new(pick(0), pick(1), pick(2))
        })
    };
    own.map(|b| around(corners(b))).collect()
}

/// The hump of whoever is under the covers.
fn cover(furniture: &mut Furniture, chance: &Chance, look: Look) {
    let To::Bed {
        long,
        cover,
        colour,
    } = chance.to
    else {
        return;
    };
    const ACROSS: usize = 12;
    const DOWN: usize = 12;
    let hips = down_the_bed(look);
    let size = (hips - FROM_HEAD_M - HEAD_M) / 0.51;
    // Along the bed from its head, and how high they are there over the sheet.
    let feet = (hips + 0.82 * size).min(long - 0.08);
    let rows = [
        (hips - 0.34 * size, 0.33),
        (hips - 0.12 * size, 0.275),
        (hips + 0.3 * size, 0.2),
        (hips + 0.65 * size, 0.16),
        (feet - 0.04, 0.2),
        (feet + 0.04, 0.17),
    ];
    let (from, to) = (rows[0].0, (feet + 0.12).min(long - 0.02));
    let high = |z: f32| {
        let last = rows[rows.len() - 1];
        if z >= last.0 {
            return last.1 * (1.0 - (z - last.0) / (to - last.0).max(0.01)).clamp(0.0, 1.0);
        }
        let k = rows.iter().rposition(|r| r.0 <= z).unwrap_or(0);
        let ([a, b], t) = (
            [rows[k], rows[k + 1]],
            (z - rows[k].0) / (rows[k + 1].0 - rows[k].0),
        );
        a.1 + (b.1 - a.1) * t * t * (3.0 - 2.0 * t)
    };
    let half = 0.37 * size.max(0.85);
    let point = |i: usize, j: usize| {
        let (x, z) = (
            half * (2.0 * i as f32 / ACROSS as f32 - 1.0),
            // The first row closes the edge that is turned to the pillow.
            from + (to - from) * (j.max(1) - 1) as f32 / (DOWN - 1) as f32,
        );
        let side = ((half - x.abs()) / (0.52 * half)).clamp(0.0, 1.0);
        let round = (side * std::f32::consts::FRAC_PI_2).sin();
        let up = if j == 0 {
            0.0
        } else {
            (high(z) * size.sqrt() - cover).max(0.0) * round
        };
        chance.at * Vec3::new(cover - 0.004 + up, -z, x)
    };
    let mut patches: Vec<Patch> = Vec::new();
    for j in 0..DOWN {
        for i in 0..ACROSS {
            let at = [
                point(i, j),
                point(i + 1, j),
                point(i + 1, j + 1),
                point(i, j + 1),
            ];
            let mut patch = flat(Surface::Cloth, colour, at, Vec2::ZERO);
            if patch.normal[0].y < 0.0 {
                patch = flat(
                    Surface::Cloth,
                    colour,
                    [at[3], at[2], at[1], at[0]],
                    Vec2::ZERO,
                );
            }
            patches.push(patch);
        }
    }
    smooth(&mut patches);
    furniture.pieces[chance.piece].2.extend(patches);
}

/// Gives corners in one place one normal.
fn smooth(patches: &mut [Patch]) {
    let all: Vec<(Vec3, Vec3)> = (patches.iter())
        .flat_map(|p| p.at.into_iter().zip(p.normal))
        .collect();
    for patch in patches {
        for (at, normal) in patch.at.iter().zip(&mut patch.normal) {
            let here = all.iter().filter(|(p, _)| p.distance_squared(*at) < 1e-8);
            *normal = here.map(|(_, n)| *n).sum::<Vec3>().normalize_or(*normal);
        }
    }
}

/// The colour of a tint as people are painted.
pub(super) fn srgb(colour: Tint) -> Rgb {
    colour.map(|c| {
        let c = c.clamp(0.0, 1.0);
        let c = if c <= 0.003_130_8 {
            12.92 * c
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        };
        (c * 255.0).round() as u8
    })
}
