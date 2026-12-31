//! Venice's gondolas through the years, each with its gondolier ([`super::craft`]).
//!
//! - Until 1562 low open boats without tall irons, an awning of bright cloth on hoops amidships.
//! - From the decree of 1562 black, with the toothed iron (ferro) at the bow, a boxed cabin (the
//!   felze) and two rowers; about 1800 on one.
//! - Since about 1930 without the cabin: the hull lopsided, so that it floats level with one
//!   gondolier on its port side, with brass sea horses and red seats.

use crate::prelude::*;
use timefly_core::deep_time::CalendarYear;
use timefly_core::maritime::Hull;
use timefly_core::settlement::skins::peoples;
use timefly_core::settlement::world_parts::WorldPart;
use timefly_geom::{Builder, taper};

use super::below::painted;
use super::company::{Berth, Company};
use super::craft::{Craft, FLOOR_M, Finish, Layers, Lines, RowerAt, linear};
use super::crew::Dress;
use super::pose::KitHeights;
use timefly_people::figure::Clothes;
use timefly_people::{Folk, Hat, Headgear, Skins};

/// What stands amidships.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shelter {
    /// Cloth on hoops.
    Awning,
    /// The black cabin.
    Felze,
    /// Open, with an armchair.
    Seats,
}

/// How a type of gondola looks.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    shelter: Shelter,
    /// Whether it has the tall toothed iron.
    ferro: bool,
    rowers: usize,
    hull: [u8; 3],
    trim: [u8; 3],
    dress: Dress,
}

const BLACK: [u8; 3] = [16, 16, 19];
const STEEL: [u8; 3] = [196, 200, 206];
const BRASS: [u8; 3] = [206, 160, 70];
const WALNUT: [u8; 3] = [104, 66, 38];
const ASH: [u8; 3] = [176, 138, 92];
const FLOOR: [u8; 3] = [74, 52, 36];
const VELVET: [u8; 3] = [150, 22, 30];
const CLOTH: [u8; 3] = [26, 25, 29];
const WHITE: [u8; 3] = [232, 228, 218];
const NAVY: [u8; 3] = [32, 42, 78];
const STRAW: [u8; 3] = [222, 196, 132];
const RED: [u8; 3] = [170, 36, 34];
const GOLD: [u8; 3] = [208, 162, 62];
const SHOE: [u8; 3] = [30, 27, 26];

/// The look of `type_id`; `None` for a type that isn't a gondola.
pub fn look(type_id: &str) -> Option<Look> {
    let dressed = |clothes: Clothes, worn, year: CalendarYear| Dress {
        clothes,
        worn,
        folk: Folk {
            skin: Skins(peoples(WorldPart::Mediterranean, [45.4, 12.3], year.into())),
            ..Folk::everyone(year).women(if year < CalendarYear(2010) { 0.0 } else { 0.15 })
        },
    };
    let white = Clothes {
        belt: RED,
        ..Clothes::new(WHITE, WHITE, SHOE)
    };
    let livery = dressed(white, Headgear::new(Hat::Cap, RED), CalendarYear(1776));
    let black = Look {
        shelter: Shelter::Felze,
        ferro: true,
        rowers: 1,
        hull: BLACK,
        trim: BLACK,
        dress: livery,
    };
    Some(match type_id {
        "painted-gondola" => Look {
            shelter: Shelter::Awning,
            ferro: false,
            hull: [44, 34, 30],
            trim: GOLD,
            dress: dressed(
                Clothes {
                    hose: Some(RED),
                    belt: GOLD,
                    ..Clothes::new([58, 92, 70], WHITE, SHOE)
                },
                Headgear::new(Hat::Cap, [120, 28, 30]),
                CalendarYear(1526),
            ),
            ..black
        },
        "two-oared-gondola" => Look { rowers: 2, ..black },
        "cabin-gondola" => Look {
            dress: dressed(
                Clothes {
                    belt: NAVY,
                    ..white
                },
                Headgear::new(Hat::Boater, STRAW).banded(NAVY),
                CalendarYear(1900),
            ),
            ..black
        },
        "gondola" => Look {
            shelter: Shelter::Seats,
            trim: BRASS,
            dress: dressed(
                Clothes {
                    stripes: Some(NAVY),
                    ..Clothes::new(WHITE, [24, 24, 28], SHOE)
                },
                Headgear::new(Hat::Boater, STRAW).banded(RED),
                CalendarYear(2026),
            ),
            ..black
        },
        _ => return None,
    })
}

/// The well's ends, as stations: a covered deck lies ahead of it and the gondolier's aft.
const WELL: [f32; 2] = [-0.5, 0.42];
/// Where the gondolier stands, and the crutch (forcola), as stations.
const STERN_FEET: f32 = -0.71;
const STERN_CRUTCH: f32 = -0.6;
const BOW_FEET: f32 = 0.52;
const BOW_CRUTCH: f32 = 0.63;
/// How high (m) a crutch holds the oar over the sheer: a low boat's is taller.
const CRUTCH_M: f32 = 0.57;
const LOW_CRUTCH_M: f32 = 0.64;

fn lines(look: &Look, hull: &Hull) -> Lines {
    Lines {
        // The irons reach past the wood.
        half_length_m: hull.length_m as f32 / 2.0 - if look.ferro { 0.12 } else { 0.0 },
        half_beam_m: hull.beam_m as f32 / 2.0,
        draft_m: hull.draft_m as f32,
        side_m: 0.4,
        rise_m: if look.ferro {
            [0.85, 0.72]
        } else {
            [0.5, 0.42]
        },
        rise_power: 3.0,
        // The iron runs down a stem that reaches lower than the stern does.
        rocker_m: if look.ferro { [1.05, 0.72] } else { [0.75; 2] },
        fullness: 2.3,
        floor: 0.66,
        lopsided_m: if look.shelter == Shelter::Seats {
            0.1
        } else {
            0.0
        },
        square: [0.0; 2],
    }
}

/// The iron at the bow: the blade curling back over the stem like a doge's cap, six teeth ahead for
/// the six districts, and one astern for the Giudecca.
fn ferro(b: &mut Builder, l: &Lines) {
    const THICK: f32 = 0.022;
    let foot = Vec3::new(l.x(0.985), l.sheer_m(0.95) - 0.5, 0.0);
    let plate = |b: &mut Builder, outline: &[[f32; 2]]| {
        // A fan about its first corner, on both faces.
        let at = |k: usize, z: f32| foot + Vec3::new(outline[k][0], outline[k][1], z);
        for z in [-THICK / 2.0, THICK / 2.0] {
            for k in 1..outline.len() - 1 {
                let (p, q) = if z > 0.0 { (k, k + 1) } else { (k + 1, k) };
                b.add(&[at(0, z), at(p, z), at(q, z)], &[[0, 1, 2]]);
            }
        }
        for k in 0..outline.len() {
            let j = (k + 1) % outline.len();
            let z = THICK / 2.0;
            b.add(
                &[at(k, z), at(k, -z), at(j, -z), at(j, z)],
                &[[0, 1, 2], [0, 2, 3]],
            );
        }
    };
    // The neck up the stem.
    plate(b, &[[-0.03, -0.05], [0.08, 0.0], [0.1, 0.62], [0.0, 0.62]]);
    // The cap: an axe head, broad ahead.
    plate(
        b,
        &[
            [-0.02, 0.6],
            [0.1, 0.6],
            [0.21, 0.68],
            [0.24, 0.8],
            [0.2, 0.93],
            [0.1, 1.0],
            [-0.02, 0.98],
            [-0.05, 0.8],
        ],
    );
    for k in 0..6 {
        let y = 0.52 - 0.095 * k as f32;
        b.cuboid(
            foot + Vec3::new(0.16, y, 0.0),
            Vec3::new(0.15, 0.05, THICK),
            Quat::IDENTITY,
        );
    }
    b.cuboid(
        foot + Vec3::new(-0.08, 0.3, 0.0),
        Vec3::new(0.16, 0.05, THICK),
        Quat::IDENTITY,
    );
}

/// The cabin: a black box with a curved roof, open ahead, a window with a shutter on each side.
fn felze(gloss: &mut Layers, matte: &mut Layers, l: &Lines) {
    const HALF: Vec2 = Vec2::new(0.92, 0.55);
    let foot = l.sheer_m(0.0) - 0.02;
    let (eaves, crown) = (foot + 0.78, 0.26);
    let centre = -0.35;
    let z0 = l.middle_m(0.0);
    let arch = |t: f32, grow: f32| {
        // Up one side, over and down the other.
        let half = HALF.y + grow;
        let along = t * 3.0;
        let (z, y) = if along < 1.0 {
            (-half, foot + (eaves - foot) * along)
        } else if along < 2.0 {
            let a = std::f32::consts::PI * (along - 1.0);
            (-half * a.cos(), eaves + (crown + grow) * a.sin())
        } else {
            (half, eaves - (eaves - foot) * (along - 2.0))
        };
        Vec2::new(y, z0 + z)
    };
    let shell = |b: &mut Builder, grow: f32, reach: f32| {
        b.sheet(18, 1, |s, t| {
            let p = arch(t, grow);
            Vec3::new(centre + (2.0 * s - 1.0) * (HALF.x + reach), p.x, p.y)
        });
    };
    shell(matte.of(CLOTH), 0.0, 0.0);
    // Its back, and the dark inside seen through the door ahead.
    for (x, colour) in [(-HALF.x, CLOTH), (HALF.x - 0.3, [9, 9, 10])] {
        let b = matte.of(colour);
        b.sheet(18, 1, |s, t| {
            let p = arch(t, -0.01);
            let middle = Vec2::new(foot + 0.4, z0);
            let q = middle.lerp(p, s);
            Vec3::new(centre + x, q.x, q.y)
        });
    }
    let frame = gloss.of(BLACK);
    for side in [-1.0, 1.0] {
        let z = z0 + side * (HALF.y + 0.015);
        for y in [foot + 0.05, eaves - 0.02] {
            frame.cuboid(
                Vec3::new(centre, y, z),
                Vec3::new(2.0 * HALF.x + 0.04, 0.05, 0.04),
                Quat::IDENTITY,
            );
        }
    }
    for side in [-1.0, 1.0] {
        let z = z0 + side * (HALF.y + 0.012);
        let at = Vec3::new(centre + 0.05, foot + 0.48, z);
        gloss
            .of([70, 84, 92])
            .cuboid(at, Vec3::new(0.5, 0.36, 0.02), Quat::IDENTITY);
        let slats = gloss.of([34, 32, 34]);
        for k in 0..4 {
            let y = -0.15 + 0.1 * k as f32;
            slats.cuboid(
                at + Vec3::new(0.0, y, side * 0.012),
                Vec3::new(0.54, 0.025, 0.02),
                Quat::IDENTITY,
            );
        }
    }
}

/// The awning: cloth on hoops from side to side, with a border at each end.
fn awning(matte: &mut Layers, l: &Lines) {
    let hoop = |x: f32, t: f32, grow: f32| {
        let a = std::f32::consts::PI * t;
        let foot = l.sheer_m(0.0);
        Vec3::new(
            x,
            foot + (1.0 + grow) * a.sin().powf(0.8),
            -(0.62 + grow) * a.cos(),
        )
    };
    let (from, to) = (-1.35, 0.95);
    for (a, b, colour) in [
        (from, from + 0.16, GOLD),
        (from + 0.16, to - 0.16, [160, 40, 38]),
        (to - 0.16, to, GOLD),
    ] {
        let cloth = matte.of(colour);
        // Both faces: seen from outside and through its open ends.
        cloth.sheet(12, 2, |s, t| hoop(a + (b - a) * s, t, 0.0));
        let lining = matte.of([112, 30, 30]);
        lining.sheet(12, 2, |s, t| hoop(b + (a - b) * s, t, -0.012));
    }
}

/// The open boat's furniture: an armchair for two with a tall carved back, a stool on each side,
/// and a carpet.
fn seats(gloss: &mut Layers, matte: &mut Layers, metal: &mut Layers, l: &Lines) {
    let floor = FLOOR_M;
    let z0 = l.middle_m(0.0);
    let put = |b: &mut Builder, at: [f32; 3], size: [f32; 3]| {
        let at = Vec3::from_array(at) + Vec3::new(0.0, floor, z0);
        b.cuboid(at, Vec3::from_array(size), Quat::IDENTITY);
    };
    let velvet = matte.of(VELVET);
    put(velvet, [0.1, 0.012, 0.0], [2.6, 0.02, 0.62]);
    put(velvet, [-0.95, 0.36, 0.0], [0.5, 0.12, 0.94]);
    put(velvet, [-1.17, 0.66, 0.0], [0.09, 0.5, 0.88]);
    for side in [-1.0, 1.0] {
        put(velvet, [0.35, 0.36, side * 0.36], [0.4, 0.08, 0.3]);
    }
    let black = gloss.of(BLACK);
    put(black, [-0.95, 0.17, 0.0], [0.5, 0.3, 1.0]);
    put(black, [-1.23, 0.62, 0.0], [0.05, 0.72, 1.0]);
    for side in [-1.0, 1.0] {
        put(black, [-0.95, 0.5, side * 0.5], [0.52, 0.12, 0.07]);
        put(black, [0.35, 0.17, side * 0.36], [0.36, 0.3, 0.26]);
    }
    // The crest of the back.
    let crest = metal.of(BRASS);
    let top = Vec3::new(-1.23, floor + 1.0, z0);
    taper(
        crest,
        top + Vec3::Z * -0.3,
        top + Vec3::Y * 0.09,
        0.02,
        0.04,
    );
    taper(crest, top + Vec3::Z * 0.3, top + Vec3::Y * 0.09, 0.02, 0.04);
    // A sea horse on each side.
    for side in [-1.0, 1.0] {
        let at = l.at(0.04, side, 1.0, 0.04);
        let neck = at + Vec3::new(0.03, 0.2, 0.0);
        taper(crest, at, neck, 0.05, 0.035);
        taper(crest, neck, neck + Vec3::new(0.12, 0.03, 0.0), 0.04, 0.015);
        taper(
            crest,
            at + Vec3::X * -0.02,
            at + Vec3::new(-0.16, 0.1, 0.0),
            0.04,
            0.01,
        );
    }
}

/// Two in the armchair, and those on the stools, who face them.
fn company(l: &Lines) -> Company {
    let (astern, z0) = (std::f32::consts::PI, l.middle_m(0.0));
    let seat = |x: f32, up: f32, z: f32, yaw| Berth {
        at: Vec3::new(x, FLOOR_M + up, z0 + z),
        yaw,
        drop_m: 0.09 - up,
    };
    let berths = vec![
        seat(-0.9, 0.42, -0.23, 0.0),
        seat(-0.9, 0.42, 0.23, 0.0),
        seat(0.42, 0.4, -0.36, astern),
        seat(0.42, 0.4, 0.36, astern),
    ];
    Company { berths, share: 0.6 }
}

/// A crutch of carved walnut from the sheer at `u` on `side`, and where it holds the oar.
fn crutch(b: &mut Builder, l: &Lines, u: f32, side: f32, high_m: f32) -> Vec3 {
    let foot = l.at(u, side, 1.0, 0.03);
    let hold = foot + Vec3::new(0.05, high_m, side * 0.05);
    let elbow = foot + Vec3::new(-0.05, 0.28, side * 0.03);
    taper(b, foot - Vec3::Y * 0.12, elbow, 0.05, 0.045);
    taper(b, elbow, hold - Vec3::Y * 0.03, 0.045, 0.03);
    taper(
        b,
        hold - Vec3::Y * 0.05,
        hold + Vec3::new(-0.08, 0.05, 0.0),
        0.028,
        0.014,
    );
    hold
}

/// The gondola of `type_id` with this hull; `None` for another type.
pub fn craft(type_id: &str, hull: &Hull) -> Option<Craft> {
    let look = look(type_id)?;
    let l = lines(&look, hull);
    let (mut gloss, mut matte, mut metal) =
        (Layers::default(), Layers::default(), Layers::default());
    l.skin(gloss.of(look.hull));
    l.deck(gloss.of(look.hull), WELL[1], 1.0, 0.07);
    l.deck(gloss.of(look.hull), -1.0, WELL[0], 0.02);
    l.well(matte.of(FLOOR), WELL[0], WELL[1]);
    let trim = if look.trim == BRASS { BLACK } else { look.trim };
    l.rail(gloss.of(trim), -0.97, 0.97, 0.05, 0.03);
    // The boards that the gondolier stands on.
    let feet_at =
        |u: f32, side: f32| l.at(u, side, 1.0, 0.0) + Vec3::Y * (0.02 * (1.0 - side * side) + 0.03);
    let stand = feet_at(STERN_FEET, -0.25);
    let slope = ((l.sheer_m(STERN_FEET - 0.06) - l.sheer_m(STERN_FEET + 0.06)) / l.x(0.12)).atan();
    let board = Quat::from_rotation_z(-slope);
    matte.of(WALNUT).cuboid(
        stand - Vec3::Y * 0.02,
        Vec3::new(0.7, 0.03, l.half_m(STERN_FEET) * 1.2),
        board,
    );
    match look.shelter {
        Shelter::Awning => awning(&mut matte, &l),
        Shelter::Felze => felze(&mut gloss, &mut matte, &l),
        Shelter::Seats => seats(&mut gloss, &mut matte, &mut metal, &l),
    }
    if look.ferro {
        ferro(metal.of(STEEL), &l);
        // The iron curl at the stern.
        let end = Vec3::new(l.x(-0.98), l.sheer_m(-0.98), 0.0);
        let curl = metal.of(STEEL);
        taper(
            curl,
            end - Vec3::Y * 0.25,
            end + Vec3::new(-0.05, 0.12, 0.0),
            0.03,
            0.022,
        );
        taper(
            curl,
            end + Vec3::new(-0.05, 0.12, 0.0),
            end + Vec3::new(0.05, 0.22, 0.0),
            0.022,
            0.012,
        );
    } else {
        for u in [-0.99, 0.99] {
            let end = Vec3::new(l.x(u), l.sheer_m(u), 0.0);
            let post = gloss.of(look.trim);
            taper(
                post,
                end - Vec3::Y * 0.1,
                end + Vec3::new(0.0, 0.16, 0.0),
                0.05,
                0.035,
            );
        }
    }
    let mut crew = Vec::new();
    let high_m = if look.ferro { CRUTCH_M } else { LOW_CRUTCH_M };
    let stations = [
        (STERN_FEET, STERN_CRUTCH, 1.0),
        (BOW_FEET, BOW_CRUTCH, -1.0),
    ];
    for (feet, at, side) in stations.into_iter().take(look.rowers) {
        let hold = crutch(matte.of(WALNUT), &l, at, side, high_m);
        let rower = RowerAt {
            feet: feet_at(feet, -0.25 * side),
            crutch: hold,
            side,
        };
        crew.extend(rower.limbs(&look.dress, ASH));
    }
    let mut below = Builder::default();
    l.skin(&mut below);
    let body = [
        (Finish::Gloss, gloss.mesh()),
        (Finish::Matte, matte.mesh()),
        (Finish::Metal, metal.mesh()),
    ];
    Some(Craft {
        body: body
            .into_iter()
            .filter_map(|(f, m)| Some((f, m?)))
            .collect(),
        below: painted(&below, |_| linear([34, 38, 36])),
        heights: KitHeights {
            deck_m: l.side_m,
            top_m: stand.y + 1.9,
            top_x_m: stand.x,
        },
        crew,
        company: match look.shelter {
            Shelter::Seats => company(&l),
            Shelter::Awning | Shelter::Felze => Company::default(),
        },
        exhaust: Vec::new(),
        wheels: None,
    })
}
