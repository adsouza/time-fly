//! The lights of England and Wales ([`timefly_core::landmarks::lighthouses`]): generic towers of
//! three ages, small harbour lights and lightships. The survey behind them gives no tower's
//! height, only how high its lantern hung over the sea, so a tower is as tall as its kind was
//! built ([`heights_m`]) and that height settles where in the range it falls, once the drawn
//! ground under it is known.
//!
//! Model space as [`super::models`], `y = 0` at sea level. A station whose ground is drawn under
//! the sea stands on a rock of its own (a harbour light, on a pier), which rises, up to
//! [`CRAG_M`], until the tallest tower of its kind would reach the lantern.

use std::f32::consts::{FRAC_PI_4, PI, TAU};

use crate::prelude::*;
use timefly_core::landmarks::lighthouses::{Era, PAIR_M, Style};
use timefly_core::landmarks::params::modern::Lighthouse;

use super::Seat;
use super::models::{Finish, Lod, Model};
use super::parts::{block, face, lathe, round_colliders, slab, unit, wire as bar};

type Colour = [u8; 3];

const WHITE: Colour = [232, 230, 222];
const RED: Colour = [168, 48, 40];
const RUBBLE: Colour = [150, 142, 126];
const GRANITE: Colour = [158, 154, 146];
const ROCK: Colour = [104, 98, 90];
const SLATE: Colour = [82, 86, 94];
const IRON: Colour = [48, 50, 54];
const PANES: Colour = [214, 226, 220];
const COALS: Colour = [240, 116, 40];
const TIMBER: Colour = [98, 72, 50];
const TARRED: Colour = [46, 40, 36];
const DECK: Colour = [156, 130, 96];
const DOORS: Colour = [58, 70, 62];

/// The drawn ground is land where it stands at least this far (m) over the sea.
const DRY_M: f32 = 0.6;
/// How far (m) a foundation reaches below the lowest ground under it.
const FOOTING_M: f32 = 3.0;
/// The seabed (m) a rock or a pier stands on where the drawn one lies deeper: nothing below it
/// shows through the water.
const SEABED_M: f32 = -8.0;
/// A pier's deck and a low rock's top (m over the sea).
const PIER_M: f32 = 3.4;
const ROCK_M: f32 = 3.0;
/// The highest (m) a rock is built: a skerry's, not a headland's. A lantern far higher than it
/// can carry stood on a cliff that the drawn coast has lost.
const CRAG_M: f32 = 14.0;
/// The second and third lights of a station stand this share of the first's height: a low light
/// in front of a high one, to be kept in line.
const LOW_LIGHT: f32 = 0.62;

/// The least, usual and greatest height (m) from a tower's floor to its light.
fn heights_m(style: Style, era: Era) -> [f32; 3] {
    match (style, era) {
        (Style::Harbour, Era::Lantern) => [5.0, 8.0, 14.0],
        (Style::Harbour, _) => [4.0, 6.0, 9.0],
        (_, Era::Medieval) => [6.0, 9.0, 12.0],
        (_, Era::CoalFire) => [8.0, 13.0, 20.0],
        (_, Era::Lantern) => [9.0, 22.0, 36.0],
    }
}

/// Where a tower stands: its floor, the bottom of its walls and whether that is dry land (m over
/// the sea).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Footing {
    floor: f32,
    bottom: f32,
    dry: bool,
}

/// The footing at `(x, z)` for a building reaching `r` round it.
fn footing(p: &Lighthouse, seat: &Seat, x: f32, z: f32, r: f32) -> Footing {
    let at = |dx: f32, dz: f32| {
        let ground = seat.ground.as_ref();
        // The lattice's heights are less the embedding of a pad.
        ground.map_or(SEABED_M, |g| g.at(x + dx, z + dz) + super::EMBED_M as f32)
    };
    let round = [
        at(0.0, 0.0),
        at(r, 0.0),
        at(-r, 0.0),
        at(0.0, r),
        at(0.0, -r),
    ];
    let lo = round.iter().copied().fold(f32::INFINITY, f32::min);
    let hi = round.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if round[0] >= DRY_M {
        return Footing {
            floor: hi + 0.1,
            bottom: lo.max(SEABED_M) - FOOTING_M,
            dry: true,
        };
    }
    let floor = if p.style == Style::Harbour {
        PIER_M
    } else {
        let [_, _, tallest] = heights_m(p.style, p.era);
        p.lantern_m
            .map_or(ROCK_M, |l| (l - tallest).clamp(ROCK_M, CRAG_M))
    };
    Footing {
        floor: floor.max(hi + 0.5),
        bottom: lo.max(SEABED_M),
        dry: false,
    }
}

/// How high (m) over its floor a tower's light hangs. A lantern no tower of its kind would reach
/// from there says that the drawn ground is not the real one, so the tower is the usual size.
fn light_m(p: &Lighthouse, floor: f32) -> f32 {
    let [least, usual, most] = heights_m(p.style, p.era);
    p.lantern_m
        .map(|lantern| lantern - floor)
        .filter(|h| (least..=most).contains(h))
        .unwrap_or(usual)
}

/// A station of lights, seated on the drawn ground.
pub fn lighthouse(p: &Lighthouse, seat: &Seat, lod: Lod) -> Option<Model> {
    let mut m = Model::default();
    if p.style == Style::Lightship {
        lightship(&mut m, p, lod);
        return Some(m);
    }
    let n = u32::from(p.lights.max(1));
    let first = Vec2::new(-0.5 * (n - 1) as f32 * PAIR_M as f32, 0.0);
    let foot = footing(p, seat, first.x, first.y, 4.0);
    let high = light_m(p, foot.floor);
    for k in 0..n {
        let at = first + Vec2::X * k as f32 * PAIR_M as f32;
        let foot = footing(p, seat, at.x, at.y, 4.0);
        if !foot.dry {
            base(&mut m, p, at, foot, k, lod);
        }
        let [least, ..] = heights_m(p.style, p.era);
        let height = if k == 0 {
            high
        } else {
            (high * LOW_LIGHT).max(least)
        };
        match p.era {
            Era::Medieval => turret(&mut m, at, foot, height, lod),
            Era::CoalFire => fire_tower(&mut m, p, at, foot, height, lod),
            Era::Lantern => lantern_tower(&mut m, p, at, foot, height, lod),
        }
    }
    if p.style == Style::Tower && p.era != Era::Medieval && foot.dry {
        let at = first + Vec2::Y * 13.0;
        let ground = footing(p, seat, at.x, at.y, 7.0);
        if ground.dry {
            dwelling(&mut m, p, at, ground, lod);
        }
    }
    Some(m)
}

/// The sides a round part is cut into.
fn sides(lod: Lod) -> usize {
    match lod {
        Lod::Full => 20,
        Lod::Mid => 10,
        Lod::Far => 6,
    }
}

/// What a tower in the water stands on: a stone pier's head, or a rock.
fn base(m: &mut Model, p: &Lighthouse, at: Vec2, foot: Footing, k: u32, lod: Lod) {
    let (lo, hi) = (foot.bottom, foot.floor);
    if p.style == Style::Harbour {
        m.set_finish(Finish::Stone);
        let profile = [(6.4, lo), (5.6, hi)];
        lathe(m.part(GRANITE), at, &profile, 8, FRAC_PI_4 * 0.5);
        round_colliders(m, at, &profile);
        m.set_finish(Finish::Matte);
        return;
    }
    let n = if lod == Lod::Far { 7 } else { 11 };
    // Broad under water, and no steeper than a sea stack above it.
    let wide = (8.0 + 0.3 * hi).min(18.0);
    let rings = [(lo, wide), (0.4 * hi, 0.86 * wide), (hi, 6.0)];
    let point = |ring: usize, i: usize| {
        let (y, r) = rings[ring];
        let seed = p.seed.wrapping_add(k);
        // The same spot of rock at every distance, near enough: the roughness turns with it.
        let r = r * (0.86 + 0.14 * unit(seed, (ring * 16 + i % n) as u32));
        let t = TAU * i as f32 / n as f32;
        Vec3::new(at.x + r * t.cos(), y, at.y + r * t.sin())
    };
    let b = m.part(ROCK);
    for ring in 0..rings.len() - 1 {
        for i in 0..n {
            let (a, c) = (point(ring, i), point(ring, i + 1));
            let (d, e) = (point(ring + 1, i), point(ring + 1, i + 1));
            let out = Vec3::new(a.x + c.x - 2.0 * at.x, 0.0, a.z + c.z - 2.0 * at.y);
            face(b, &[a, c, e], out);
            face(b, &[a, e, d], out);
        }
    }
    let top = Vec3::new(at.x, hi, at.y);
    for i in 0..n {
        face(b, &[top, point(2, i), point(2, i + 1)], Vec3::Y);
    }
    round_colliders(m, at, &rings.map(|(y, r)| (0.93 * r, y)));
}

/// A medieval turret: eight-sided rubble, a parapet, and a cresset of burning wood.
fn turret(m: &mut Model, at: Vec2, foot: Footing, height: f32, lod: Lod) {
    let roof = foot.floor + height - 0.9;
    m.set_finish(Finish::Stone);
    let walls = [(2.9, foot.bottom), (2.8, foot.floor), (2.5, roof)];
    lathe(m.part(RUBBLE), at, &walls, 8, 0.0);
    let parapet = [(2.5, roof - 0.4), (2.8, roof), (2.8, roof + 0.3)];
    lathe(m.part(RUBBLE), at, &parapet, 8, 0.0);
    m.set_finish(Finish::Matte);
    round_colliders(m, at, &walls);
    grate(m, at, roof + 0.3, lod);
    door(m, at, foot.floor, 2.8, lod);
}

/// A coal-fire tower: a plain round tower, limewashed or bare, coals in an iron grate on top.
fn fire_tower(m: &mut Model, p: &Lighthouse, at: Vec2, foot: Footing, height: f32, lod: Lod) {
    let roof = foot.floor + height - 0.9;
    let bare = p.seed.is_multiple_of(3) || !foot.dry;
    let (colour, finish) = if bare {
        (GRANITE, Finish::Stone)
    } else {
        (WHITE, Finish::Whitewash)
    };
    let r = 2.0 + 0.07 * height;
    m.set_finish(finish);
    let walls = [(1.08 * r, foot.bottom), (r, foot.floor), (0.74 * r, roof)];
    lathe(m.round_part(colour), at, &walls, sides(lod), 0.0);
    let cornice = [
        (0.74 * r, roof - 0.5),
        (0.94 * r, roof),
        (0.94 * r, roof + 0.3),
    ];
    lathe(m.part(colour), at, &cornice, sides(lod), 0.0);
    m.set_finish(Finish::Matte);
    round_colliders(m, at, &walls);
    grate(m, at, roof + 0.3, lod);
    door(m, at, foot.floor, r, lod);
}

/// An open fire in an iron basket whose foot stands at `y`.
fn grate(m: &mut Model, at: Vec2, y: f32, lod: Lod) {
    let n = if lod == Lod::Far { 4 } else { 8 };
    lathe(m.part(IRON), at, &[(0.7, y), (0.95, y + 0.7)], n, 0.0);
    lathe(
        m.part(COALS),
        at,
        &[(0.9, y + 0.7), (0.0, y + 1.25)],
        n,
        0.0,
    );
}

/// A lantern tower: a tapering round tower, its gallery and its glazed lantern under a dome.
/// White, or white with red bands to be told by day; bare granite where it stands in the sea.
fn lantern_tower(m: &mut Model, p: &Lighthouse, at: Vec2, foot: Footing, height: f32, lod: Lod) {
    let small = p.style == Style::Harbour;
    // A light seen farther burns behind a bigger lens: 5 to 20 nautical miles.
    let order = p
        .range_nmi
        .map_or(0.5, |v| ((v - 5.0) / 15.0).clamp(0.0, 1.0));
    let glass_r = if small { 0.8 } else { 1.1 + 0.8 * order };
    let glass_h = 1.6 * glass_r;
    let gallery = foot.floor + height - 0.5 * glass_h - 0.4;
    let neck = glass_r + 0.35;
    let foot_r = neck + if foot.dry { 0.055 } else { 0.1 } * height;
    // Smeaton's oak: the foot spreads, the head runs up nearly plumb.
    let radius = |t: f32| neck + (foot_r - neck) * (1.0 - t).powi(2);
    let level = |t: f32| foot.floor + (gallery - foot.floor) * t;
    let sea = !foot.dry && !small;
    let banded = !sea && p.seed.is_multiple_of(4);
    m.set_finish(if sea { Finish::Stone } else { Finish::Matte });
    const BANDS: usize = 5;
    for k in 0..BANDS {
        let [t0, t1] = [k, k + 1].map(|k| k as f32 / BANDS as f32);
        let colour = match (sea, banded && k % 2 == 1) {
            (true, _) => GRANITE,
            (_, true) => RED,
            _ => WHITE,
        };
        let mut band = vec![(radius(t0), level(t0)), (radius(t1), level(t1))];
        if k == 0 {
            band.insert(0, (foot_r, foot.bottom));
        }
        lathe(m.round_part(colour), at, &band, sides(lod), 0.0);
    }
    m.set_finish(Finish::Matte);
    let walls = [
        (foot_r, foot.bottom),
        (foot_r, foot.floor),
        (radius(0.4), level(0.4)),
        (neck, gallery),
    ];
    round_colliders(m, at, &walls);

    let deck = neck + 0.75;
    let rim = [
        (neck, gallery - 0.5),
        (deck, gallery - 0.1),
        (deck, gallery + 0.1),
    ];
    lathe(
        m.part(if sea { GRANITE } else { WHITE }),
        at,
        &rim,
        sides(lod),
        0.0,
    );
    let sill = gallery + 0.4;
    lathe(
        m.part(IRON),
        at,
        &[(glass_r + 0.05, gallery + 0.1), (glass_r + 0.05, sill)],
        sides(lod),
        0.0,
    );
    let eaves = sill + glass_h;
    lathe(
        m.glass_part(PANES),
        at,
        &[(glass_r, sill), (glass_r, eaves)],
        sides(lod).min(12),
        0.0,
    );
    let dome = [
        (glass_r + 0.2, eaves),
        (0.8 * glass_r, eaves + 0.5 * glass_r),
        (0.25, eaves + 0.85 * glass_r),
        (0.0, eaves + 1.35 * glass_r),
    ];
    let roof = if banded { RED } else { IRON };
    lathe(m.part(roof), at, &dome, sides(lod), 0.0);
    round_colliders(m, at, &[(deck, gallery - 0.3), (glass_r, eaves + glass_r)]);
    if lod == Lod::Full {
        railing(m, at, deck - 0.08, gallery + 0.1);
        glazing(m, at, glass_r + 0.03, [sill, eaves]);
        for t in [0.3, 0.55, 0.8] {
            slit(m, at, radius(t), level(t), 2.4 * t);
        }
    }
    door(m, at, foot.floor, foot_r, lod);
}

/// The gallery's rail round a deck of radius `r` at `y`.
fn railing(m: &mut Model, at: Vec2, r: f32, y: f32) {
    let b = m.part(IRON);
    let n = 14;
    let point = |k: usize, y: f32| {
        let t = TAU * k as f32 / n as f32;
        Vec3::new(at.x + r * t.cos(), y, at.y + r * t.sin())
    };
    for k in 0..n {
        bar(b, point(k, y), point(k, y + 1.0), 0.03);
        for rail in [0.5, 1.0] {
            bar(b, point(k, y + rail), point(k + 1, y + rail), 0.025);
        }
    }
}

/// The lantern's glazing bars.
fn glazing(m: &mut Model, at: Vec2, r: f32, [lo, hi]: [f32; 2]) {
    let b = m.part(IRON);
    for k in 0..12 {
        let t = TAU * k as f32 / 12.0;
        let q = Vec2::new(at.x + r * t.cos(), at.y + r * t.sin());
        bar(b, Vec3::new(q.x, lo, q.y), Vec3::new(q.x, hi, q.y), 0.035);
    }
}

/// A stair window in a wall of radius `r`.
fn slit(m: &mut Model, at: Vec2, r: f32, y: f32, turn: f32) {
    let way = Vec2::from_angle(turn);
    let c = at + way * r;
    let size = Vec3::new(0.3, 1.1, 0.5);
    let turned = Quat::from_rotation_y(-turn);
    m.part(IRON).cuboid(Vec3::new(c.x, y, c.y), size, turned);
}

/// The door at the foot of a tower, toward its dwelling.
fn door(m: &mut Model, at: Vec2, floor: f32, r: f32, lod: Lod) {
    if lod == Lod::Full {
        let c = Vec3::new(at.x, floor + 1.05, at.y + 0.97 * r);
        m.part(DOORS)
            .cuboid(c, Vec3::new(1.0, 2.1, 0.5), Quat::IDENTITY);
    }
}

/// The keepers' dwelling: a slated cottage, a hut beside a coal fire.
fn dwelling(m: &mut Model, p: &Lighthouse, at: Vec2, foot: Footing, lod: Lod) {
    let half = if p.era == Era::Lantern {
        Vec2::new(7.5, 3.2)
    } else {
        Vec2::new(4.0, 2.4)
    };
    let (y0, eaves) = (foot.floor, foot.floor + 3.0);
    let ridge = eaves + 0.75 * half.y;
    let gable = [
        Vec2::new(at.y - half.y, foot.bottom),
        Vec2::new(at.y + half.y, foot.bottom),
        Vec2::new(at.y + half.y, eaves),
        Vec2::new(at.y, ridge),
        Vec2::new(at.y - half.y, eaves),
    ];
    m.set_finish(Finish::Whitewash);
    slab(m.part(WHITE), at.x - half.x, at.x + half.x, &gable);
    m.set_finish(Finish::Matte);
    let over = 0.35;
    for side in [-1.0, 1.0] {
        let edge = at.y + side * (half.y + over);
        let drop = eaves - 0.75 * over;
        let leaf = [
            Vec2::new(edge, drop),
            Vec2::new(at.y, ridge),
            Vec2::new(at.y, ridge + 0.2),
            Vec2::new(edge, drop + 0.2),
        ];
        slab(
            m.part(SLATE),
            at.x - half.x - over,
            at.x + half.x + over,
            &leaf,
        );
    }
    for side in [-1.0, 1.0] {
        let x = at.x + side * (half.x - 0.6);
        block(
            m.part(RUBBLE),
            Vec3::new(x - 0.45, ridge - 0.6, at.y - 0.45),
            Vec3::new(x + 0.45, ridge + 1.1, at.y + 0.45),
        );
    }
    if lod == Lod::Full {
        for (k, side) in [
            (0, -1.0),
            (1, -1.0),
            (2, -1.0),
            (0, 1.0),
            (1, 1.0),
            (2, 1.0),
        ] {
            let x = at.x + (k as f32 - 1.0) * 0.6 * half.x;
            let c = Vec3::new(x, y0 + 1.6, at.y + side * half.y);
            let size = Vec3::new(0.9, 1.2, 0.12);
            m.part(IRON).cuboid(c, size, Quat::IDENTITY);
        }
    }
    m.collide(
        Vec3::new(at.x, (foot.bottom + eaves) * 0.5, at.y),
        Vec3::new(2.0 * half.x, eaves - foot.bottom, 2.0 * half.y),
    );
    m.collide(
        Vec3::new(at.x, (eaves + ridge) * 0.5, at.y),
        Vec3::new(2.0 * half.x, ridge - eaves, half.y),
    );
}

/// A lightship at her moorings, a lantern hoisted on each of her masts: tarred before the light
/// lists' day, then red.
fn lightship(m: &mut Model, p: &Lighthouse, lod: Lod) {
    // Stations from stern to bow: `[x, half width, deck]`.
    const HULL: [[f32; 3]; 6] = [
        [-13.0, 1.9, 2.6],
        [-9.0, 3.0, 2.2],
        [0.0, 3.4, 1.9],
        [7.0, 2.9, 2.2],
        [11.5, 1.4, 2.7],
        [14.0, 0.1, 3.1],
    ];
    const KEEL_M: f32 = -1.6;
    let paint = if p.era == Era::Lantern { RED } else { TARRED };
    m.set_finish(Finish::Planking);
    let b = m.part(paint);
    for w in HULL.windows(2) {
        let [[x0, w0, d0], [x1, w1, d1]] = [w[0], w[1]];
        for side in [-1.0, 1.0] {
            let side_of = |x: f32, w: f32, y: f32| Vec3::new(x, y, side * w);
            let ring = [
                side_of(x0, 0.7 * w0, KEEL_M),
                side_of(x1, 0.7 * w1, KEEL_M),
                side_of(x1, w1, d1 + 0.7),
                side_of(x0, w0, d0 + 0.7),
            ];
            face(b, &ring, Vec3::Z * side);
            // The bulwark's inner face, down to the deck.
            let inner = [
                side_of(x0, w0 - 0.1, d0),
                side_of(x1, (w1 - 0.1).max(0.0), d1),
                side_of(x1, (w1 - 0.1).max(0.0), d1 + 0.7),
                side_of(x0, w0 - 0.1, d0 + 0.7),
            ];
            face(b, &inner, Vec3::NEG_Z * side);
        }
    }
    let [x, w, d] = HULL[0];
    let stern = [
        Vec3::new(x, KEEL_M, -0.7 * w),
        Vec3::new(x, KEEL_M, 0.7 * w),
        Vec3::new(x, d + 0.7, w),
        Vec3::new(x, d + 0.7, -w),
    ];
    face(b, &stern, Vec3::NEG_X);
    let deck = m.part(DECK);
    for w in HULL.windows(2) {
        let [[x0, w0, d0], [x1, w1, d1]] = [w[0], w[1]];
        let ring = [
            Vec3::new(x0, d0, -w0),
            Vec3::new(x1, d1, -w1),
            Vec3::new(x1, d1, w1),
            Vec3::new(x0, d0, w0),
        ];
        face(deck, &ring, Vec3::Y);
    }
    block(
        m.part(TIMBER),
        Vec3::new(-7.5, 1.9, -1.3),
        Vec3::new(-3.5, 4.0, 1.3),
    );
    m.set_finish(Finish::Matte);
    m.collide(Vec3::new(-1.0, 0.6, 0.0), Vec3::new(24.0, 4.2, 6.0));
    m.collide(Vec3::new(-5.5, 3.0, 0.0), Vec3::new(4.0, 2.2, 2.6));

    // The list's height is over the sea she floats on.
    let light = p.lantern_m.unwrap_or(9.0).clamp(7.0, 13.0);
    let masts = p.lights.clamp(1, 3);
    for k in 0..masts {
        let x = 7.0 * (f32::from(k) - 0.5 * f32::from(masts - 1)) + 1.5;
        let light = if k == 0 { light } else { 0.8 * light };
        let top = light + 3.5;
        let at = Vec2::new(x, 0.0);
        m.set_finish(Finish::Timber);
        lathe(m.part(TIMBER), at, &[(0.22, 1.5), (0.1, top)], 6, 0.0);
        m.set_finish(Finish::Matte);
        // The day mark, a ball at the masthead.
        let ball: Vec<(f32, f32)> = (0..=4)
            .map(|i| {
                let t = PI * i as f32 / 4.0;
                ((0.7 * t.sin()).max(0.0), top + 0.7 - 0.7 * t.cos())
            })
            .collect();
        lathe(m.part(paint), at, &ball, 8, 0.0);
        let n = sides(lod).min(10);
        lathe(
            m.part(IRON),
            at,
            &[(0.75, light - 0.75), (0.75, light - 0.55)],
            n,
            0.0,
        );
        lathe(
            m.glass_part(PANES),
            at,
            &[(0.65, light - 0.55), (0.65, light + 0.5)],
            n,
            0.0,
        );
        lathe(
            m.part(IRON),
            at,
            &[(0.8, light + 0.5), (0.0, light + 0.95)],
            n,
            0.0,
        );
        m.collide(
            Vec3::new(x, 0.5 * (1.5 + top), 0.0),
            Vec3::new(0.5, top - 1.5, 0.5),
        );
        m.collide(Vec3::new(x, light, 0.0), Vec3::new(1.4, 1.6, 1.4));
        if lod == Lod::Full {
            let b = m.part(TARRED);
            for side in [-1.0, 1.0] {
                for back in [-1.6, 1.6] {
                    let foot = Vec3::new(x + back, 2.5, side * 2.9);
                    bar(b, foot, Vec3::new(x, top - 0.8, 0.0), 0.04);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "lighthouses_tests.rs"]
mod tests;
