//! The salt mine of Turda in Transylvania, entered by the Franz Josef Gallery, driven from the
//! Strada Salinelor between 1853 and 1870.
//!
//! Its halls were dug downward from shafts. The Iosif mine is a cone about 100 m deep, seen from a
//! balcony by the gallery. The Terezia mine is a bell 90 m high and 75 m across with a lake over
//! most of its floor and an island of salt left in it. The Rudolf mine, the last one worked, is a
//! hall 80 m long and 50 m wide whose walls lean in to a narrow roof 42 m up, with stairs down
//! thirteen floors. Since 2010 it has held a big wheel, an amphitheatre and courts.
//!
//! Local `+x` points along the gallery. The gallery falls here, as the game's ground stays level
//! where the real one climbs over the mine, and it is shorter than its true 917 m.
use super::super::interiors as kit;
use super::super::mine::{Hall, Mine, Paint, Roof, Tone, noise};
use super::super::models::Dusk;
use super::super::parts::{block, lathe};
use super::mining::{FRONT_X, START_X, Yard, arch, hang, in_water, porch, shut};
use super::*;

pub(super) const ID: &str = "turda-salt-mine";

const HALF_M: f32 = 2.5;
const HEIGHT_M: f32 = 5.0;
const FLOOR_M: f32 = kit::FLOOR_Y;
/// The gallery's floor in the mine, and where it is reached.
const LEVEL_M: f32 = -20.0;
const DOWN_X: f32 = 160.0;
/// Where the crossway to the Iosif mine's balcony leaves the gallery.
const IOSIF_X: f32 = 224.0;
/// The Rudolf mine: its ends, floor and height, and half its width at the floor and the roof.
const RUDOLF_X: [f32; 2] = [290.0, 370.0];
const RUDOLF_M: f32 = -56.0;
const RUDOLF_HEIGHT_M: f32 = 42.0;
const RUDOLF_HALF_M: [f32; 2] = [25.0, 7.0];
/// The Terezia mine: its middle, radius, lake and height.
const TEREZIA_X: f32 = 412.0;
const TEREZIA_R: f32 = 37.5;
const LAKE_M: f32 = -112.0;
const TEREZIA_HEIGHT_M: f32 = 90.0;
/// The island's radius and height over the lake.
const ISLAND_R: f32 = 15.0;
const ISLAND_M: f32 = 1.1;

/// The salt: folded bands from near black to white.
const SALT: [Colour; 4] = [
    [70, 71, 78],
    [112, 113, 119],
    [158, 159, 163],
    [212, 213, 214],
];
const TRODDEN: Colour = [104, 102, 103];
const LINING: Colour = [146, 138, 126];
/// The same stone in the yard, where rain has washed it.
const WALLS: Colour = [152, 144, 131];
const OCHRE: Colour = [206, 172, 110];
const TRIM: Colour = [232, 226, 210];
const FLAGS: Colour = [150, 146, 138];
const TURF: Colour = [92, 116, 62];
const TILES: Colour = [146, 76, 56];
const OLD_TIMBER: Colour = [94, 74, 54];
const TIMBER: Colour = [178, 138, 92];
const STEEL: Colour = [118, 124, 130];
const PALE_SALT: Colour = [226, 228, 230];
/// The tubes of light that hang in the halls.
const TUBE: Colour = [250, 252, 255];
const COURT: Colour = [54, 128, 96];
const LANE: Colour = [196, 158, 104];
const CABIN: Colour = [212, 96, 52];
const BOAT: Colour = [198, 60, 48];

const SHINE: f32 = 2.3;
const LAMPLIGHT: Vec3 = Vec3::new(1.0, 0.80, 0.55);
const COOL: Vec3 = Vec3::new(0.86, 0.94, 1.0);
const WARM: Vec3 = Vec3::new(1.0, 0.84, 0.62);
const AQUA: Vec3 = Vec3::new(0.30, 0.78, 0.90);

/// How far the mine has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Age {
    /// 1870: the gallery done, the Rudolf mine at work.
    Works,
    /// 2010: the halls fitted out for visitors.
    Show,
}

impl Age {
    fn of(phase: &str) -> Option<Self> {
        Some(match phase {
            "works" => Self::Works,
            "show" => Self::Show,
            _ => return None,
        })
    }
}

fn bore() -> Hall {
    Hall {
        fall: (FLOOR_M - LEVEL_M) / (DOWN_X - START_X),
        ..Hall::level([START_X, DOWN_X], [-HALF_M, HALF_M], FLOOR_M, HEIGHT_M)
    }
}

fn gallery() -> Hall {
    Hall::level([DOWN_X - 1.0, 262.0], [-HALF_M, HALF_M], LEVEL_M, HEIGHT_M)
}

/// The way from the gallery to a balcony high up in the Iosif mine.
fn crossway() -> Hall {
    let x = [IOSIF_X - 2.0, IOSIF_X + 2.0];
    Hall::level(x, [HALF_M - 1.0, 44.0], LEVEL_M, 4.5)
}

fn iosif() -> Hall {
    let r = 33.5;
    Hall {
        roof: Roof::Dome(2.0),
        ..Hall::level(
            [IOSIF_X - r, IOSIF_X + r],
            [50.0 - r, 50.0 + r],
            LAKE_M,
            100.0,
        )
    }
}

/// The room of the winch that horses turned.
fn winch_room() -> Hall {
    Hall::level([260.0, 278.0], [-9.0, 9.0], LEVEL_M, 9.0)
}

fn rudolf() -> Hall {
    let [half, top] = RUDOLF_HALF_M;
    Hall {
        roof: Roof::Leaning(top),
        ..Hall::level(RUDOLF_X, [-half, half], RUDOLF_M, RUDOLF_HEIGHT_M)
    }
}

/// The way from the Rudolf mine's floor to the Terezia mine, which it enters 56 m up.
fn window() -> Hall {
    Hall::level(
        [RUDOLF_X[1] - 1.0, 389.0],
        [-HALF_M, HALF_M],
        RUDOLF_M,
        HEIGHT_M,
    )
}

fn terezia() -> Hall {
    Hall {
        roof: Roof::Bell(2.0),
        ..Hall::level(
            [TEREZIA_X - TEREZIA_R, TEREZIA_X + TEREZIA_R],
            [-TEREZIA_R, TEREZIA_R],
            LAKE_M,
            TEREZIA_HEIGHT_M,
        )
    }
}

fn mine() -> Mine {
    Mine {
        halls: vec![
            bore(),
            gallery(),
            crossway(),
            iosif(),
            winch_room(),
            Hall::level([277.0, 291.0], [-HALF_M, HALF_M], LEVEL_M, 4.6),
            rudolf(),
            window(),
            terezia(),
        ],
        porch: porch(&bore()),
        sky: f32::INFINITY,
    }
}

/// Where the gallery comes out into the yard.
pub(super) fn mouth() -> super::super::Mouth {
    let at = |x: f32| Vec3::new(x, bore().floor(x), 0.0).as_dvec3();
    super::super::Mouth {
        ends: [at(START_X), at(70.0)],
        half_width_m: HALF_M + 1.0,
        height_m: HEIGHT_M + 1.0,
    }
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    let age = Age::of(s.phase?)?;
    portal(s);
    if !s.full() {
        shut(s, STEEL, &bore());
        return Some(());
    }
    let gate = [[-HALF_M, HALF_M, FLOOR_M + HEIGHT_M]];
    s.m.hang_doors(OLD_TIMBER, false, &gate, [FRONT_X + 0.4, 1.0], FLOOR_M);
    s.m.dusk = Some(Dusk {
        mouth: Vec3::X * START_X,
        inward: Vec3::X,
        fade_m: 9.0,
    });
    let mine = mine();
    let paint = Paint {
        tone,
        bed,
        ends: [-0.24, 0.10, 0.44],
        water: Some(LAKE_M),
    };
    mine.carve(&mut s.m, START_X + 1.0, &paint);
    mine.collide(&mut s.m);
    lining(s);
    winch(s);
    balconies(s);
    let floors = RUDOLF_X[0] + 0.4;
    stairs(s, age, [floors, floors + 3.2], [RUDOLF_M, LEVEL_M], 13);
    stairs(s, age, [389.2, 392.4], [LAKE_M, RUDOLF_M], 20);
    island(s, age);
    if age >= Age::Show {
        lift(s, [RUDOLF_X[0] + 7.5, 5.6], [RUDOLF_M, LEVEL_M + 4.]);
        big_wheel(s);
        courts(s);
        tubes(s);
    } else {
        diggings(s);
    }
    lamps(s, age);
    Some(())
}

/// The rock's look at `p`, facing `n`, or its picture's in the lake.
fn tone(p: Vec3, n: Vec3) -> Tone {
    let lake = p.x > RUDOLF_X[1] + 1.0;
    if lake && p.y < LAKE_M - 0.01 {
        return Tone::Beds(SALT.map(in_water));
    }
    if n.y > 0.8 && !lake {
        Tone::Plain(TRODDEN)
    } else {
        Tone::Beds(SALT)
    }
}

/// Which band of the salt `p` lies in: they stand on edge here, and fold.
fn bed(mut p: Vec3) -> f32 {
    if p.x > RUDOLF_X[1] + 1.0 {
        p.y = LAKE_M + (p.y - LAKE_M).abs();
    }
    // Stripes a few metres wide that run up the walls and swing about, some fainter than others.
    let swing = 5.5 * noise(p * Vec3::new(0.045, 0.03, 0.045));
    let across = 0.62 * p.x + 0.78 * p.z + 0.16 * p.y;
    let faint = noise(p * Vec3::new(0.11, 0.02, 0.09) + Vec3::splat(7.3));
    0.42 * (0.55 * across + 1.3 * swing).sin() + 0.5 * faint
}

/// The yard on Strada Salinelor and the house over the gallery's mouth.
fn portal(s: &mut Site) {
    let yard = Yard {
        stone: WALLS,
        paved: FLAGS,
        trodden: TRODDEN,
        bank: TURF,
        bore: bore(),
        head: 7.2,
        hill: [3.0, 0.0],
        far: 52.0,
        walls: [1.6, 0.85, 6.6],
    };
    if !yard.build(s) {
        return;
    }
    let top = FLOOR_M + HEIGHT_M;
    s.with_finish(Finish::Plaster, |s| {
        // The front is laid on the stone round the gate.
        for side in [-1., 1.] {
            s.block(OCHRE, [FRONT_X - 0.15, side * 5.95, 0.4, 5.3], 0.6, 7.2);
        }
        s.block(OCHRE, [FRONT_X - 0.15, 0., 0.4, 6.6], top + 0.5, 7.2);
    });
    let x = FRONT_X - 0.25;
    for side in [-1., 1.] {
        s.block(TRIM, [x, side * 2.95, 0.6, 0.7], 0.6, top + 0.1);
        s.block(TRIM, [x, side * 8.5, 0.6, 0.7], 0.6, 7.2);
        // A window on each side of the gate.
        s.block(TRIM, [x - 0.02, side * 5.7, 0.5, 1.9], 2.2, 4.8);
        s.block(STEEL, [x - 0.1, side * 5.7, 0.5, 1.3], 2.5, 4.5);
    }
    s.block(TRIM, [x, 0., 0.6, 6.6], top + 0.1, top + 0.6);
    s.block(TRIM, [19.4, 0., 3.6, 18.8], 7.2, 7.5);
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(TILES, [19.4, 0., 4.4, 19.6], 7.5, 9.8, [0.6, 14.]);
    });
}

/// The gallery's stone lining for its first part, then timber frames.
fn lining(s: &mut Site) {
    let floor = |x: f32| if x < DOWN_X { bore().floor(x) } else { LEVEL_M };
    let mut x = START_X + 2.4;
    while x < 256. {
        let (colour, r) = if x < 130. {
            (LINING, 0.28)
        } else {
            (OLD_TIMBER, 0.16)
        };
        // The crossway stays open.
        let open = (x - IOSIF_X).abs() < 2.6;
        let sides: &[f32] = if open { &[-1.] } else { &[-1., 1.] };
        arch(
            s.m.part(colour),
            [x, floor(x)],
            [HALF_M, HEIGHT_M],
            r,
            sides,
        );
        x += 4.;
    }
}

/// The winch that hoisted the salt, turned by horses: an axle, a drum and eight arms.
fn winch(s: &mut Site) {
    let (c, f) = (Vec2::new(269., 0.), LEVEL_M);
    let part = s.m.part(OLD_TIMBER);
    let axle = |y: f32| point(c, y);
    part.prism(axle(f - 0.1), axle(f + 9.2), 0.3);
    lathe(part, c, &[(1.6, f + 5.4), (1.6, f + 7.2)], 16, 0.);
    for i in 0..8 {
        let arm = radial(i, 8) * 4.2;
        part.prism(axle(f + 1.9), point(c + arm, f + 1.9), 0.12);
        part.prism(axle(f + 5.4), point(c + 0.85 * arm, f + 2.), 0.09);
    }
    s.m.collide(axle(f + 4.6), Vec3::new(2.2, 9.2, 2.2));
}

/// The balconies where the ways come out high up in the Iosif and Terezia mines, and at the head
/// of the Rudolf mine's stairs.
fn balconies(s: &mut Site) {
    let rail = 0.95;
    let l = LEVEL_M;
    let x = IOSIF_X;
    s.block(OLD_TIMBER, [x, 40.6, 4.4, 7.2], l - 0.5, l);
    s.block(OLD_TIMBER, [x, 44.1, 4.4, 0.2], l, l + rail);
    for side in [-1., 1.] {
        s.block(OLD_TIMBER, [x + side * 2.1, 42., 0.2, 4.2], l, l + rail);
        s.block(OLD_TIMBER, [292.4, side * 5., 4., 5.], l - 0.4, l);
        s.block(OLD_TIMBER, [294.3, side * 5., 0.2, 5.], l, l + rail);
    }
    s.block(OLD_TIMBER, [292.4, 0., 4., 5.1], l - 0.4, l);
    let w = RUDOLF_M;
    s.block(OLD_TIMBER, [385.6, 0., 7.2, 5.4], w - 0.5, w);
    for side in [-1., 1.] {
        s.block(OLD_TIMBER, [386.8, side * 2.6, 4.8, 0.2], w, w + rail);
    }
}

/// Stairs in a timber tower over `x`, `floors` flights from the first height to the second.
fn stairs(s: &mut Site, age: Age, [x0, x1]: [f32; 2], [foot, head]: [f32; 2], floors: usize) {
    let colour = if age >= Age::Show { TIMBER } else { OLD_TIMBER };
    let rise = (head - 0.6 - foot) / floors as f32;
    let (mid, half) = (0.5 * (x0 + x1), 3.4);
    let part = s.m.part(colour);
    for x in [x0, x1] {
        for z in [-half - 1.1, half + 1.1] {
            part.prism(Vec3::new(x, foot - 0.2, z), Vec3::new(x, head, z), 0.14);
        }
    }
    for i in 0..floors {
        let y = foot + rise * i as f32;
        let side = if i % 2 == 0 { 1. } else { -1. };
        // Thirteen steps to a flight, one flight beside the next, and a landing at its head.
        let lane = mid + 0.25 * side * (x1 - x0);
        for k in 0..13 {
            let t = (k as f32 + 0.5) / 13.;
            let at = Vec3::new(lane, y + rise * (t + 0.04), side * half * (2. * t - 1.));
            let size = Vec3::new(0.24 * (x1 - x0), 0.07, 0.3);
            block(part, at - size, at + size);
        }
        let (z0, z1) = (side * half, side * (half + 1.1));
        block(
            part,
            Vec3::new(x0, y + rise - 0.12, z0.min(z1)),
            Vec3::new(x1, y + rise, z0.max(z1)),
        );
        for x in [x0, x1] {
            let rail = |t: f32| Vec3::new(x, y + rise * t + 0.95, side * half * (2. * t - 1.));
            part.prism(rail(0.), rail(1.), 0.05);
        }
    }
    s.m.collide(
        Vec3::new(mid, 0.5 * (foot + head), 0.),
        Vec3::new(x1 - x0, head - foot - 0.6, 2. * half + 2.2),
    );
}

/// The lift with glass sides, its frame lit from within.
fn lift(s: &mut Site, [x, z]: [f32; 2], [foot, head]: [f32; 2]) {
    let part = s.m.part(STEEL);
    let mut y = foot;
    let corners = [(-1.1, -1.1), (1.1, -1.1), (1.1, 1.1), (-1.1, 1.1)];
    for (dx, dz) in corners {
        let at = |y: f32| Vec3::new(x + dx, y, z + dz);
        part.prism(at(foot - 0.2), at(head), 0.12);
    }
    while y < head {
        for (i, a) in corners.into_iter().enumerate() {
            let b = corners[(i + 1) % 4];
            let at = |c: (f32, f32)| Vec3::new(x + c.0, y + 0.1, z + c.1);
            part.prism(at(a), at(b), 0.07);
        }
        y += 3.;
    }
    s.block(TUBE, [x, z, 1.9, 1.9], foot + 0.2, foot + 2.6);
    s.m.collide(
        Vec3::new(x, 0.5 * (foot + head), z),
        Vec3::new(2.4, head - foot, 2.4),
    );
}

/// The big wheel, 20 m high, with eight cabins.
fn big_wheel(s: &mut Site) {
    let (c, r) = (Vec3::new(322., RUDOLF_M + 10.4, -7.5), 8.6);
    let n = 32;
    let rim = |i: usize, z: f32| {
        let d = radial(i, n) * r;
        c + Vec3::new(d.x, d.y, z)
    };
    let part = s.m.part(TUBE);
    for i in 0..n {
        for z in [-0.9, 0.9] {
            part.prism(rim(i, z), rim(i + 1, z), 0.1);
        }
    }
    let part = s.m.part(STEEL);
    for i in (0..n).step_by(2) {
        part.prism(rim(i, -0.9), rim(i, 0.9), 0.06);
        for z in [-0.9, 0.9] {
            part.prism(c + Vec3::Z * z, rim(i, z), 0.045);
        }
    }
    part.prism(c - Vec3::Z * 1.6, c + Vec3::Z * 1.6, 0.4);
    for side in [-1., 1.] {
        for out in [-4.2, 4.2] {
            let foot = Vec3::new(c.x + out, RUDOLF_M - 0.1, c.z + side * 2.6);
            part.prism(foot, c + Vec3::Z * side * 1.5, 0.22);
        }
    }
    for i in 0..8 {
        let at = rim(4 * i, 0.) - Vec3::Y * 1.1;
        let half = Vec3::new(0.8, 0.5, 0.7);
        block(
            s.m.part(CABIN),
            at - half,
            at + half * Vec3::new(1., 0.1, 1.),
        );
        block(
            s.m.part(CABIN),
            at + Vec3::new(-0.9, 0.95, -0.8),
            at + Vec3::new(0.9, 1.05, 0.8),
        );
    }
    // The fly may pass between the spokes no more than through the cabins.
    for (i, wide) in [6.4, 14., 17.4, 17.4, 14., 6.4].into_iter().enumerate() {
        let y = c.y - 7.25 + 2.9 * i as f32;
        s.m.collide(Vec3::new(c.x, y, c.z), Vec3::new(wide, 2.9, 2.4));
    }
}

/// The amphitheatre, the sports court, the bowling lanes and the tables on the Rudolf mine's floor.
fn courts(s: &mut Site) {
    let f = RUDOLF_M;
    // Five tiers of timber seats, half round.
    let c = Vec2::new(350., 6.);
    for tier in 0..5 {
        let (a, b) = (5.4 + 1.25 * tier as f32, 6.65 + 1.25 * tier as f32);
        let part = s.m.part(if tier % 2 == 0 { TIMBER } else { LANE });
        for k in 0..12 {
            let at = |k: usize, r: f32| c + Vec2::from_angle(PI * k as f32 / 12.) * r;
            let ring = [at(k, a), at(k, b), at(k + 1, b), at(k + 1, a)];
            prism(part, &ring, f - 0.1, f + 0.45 * (tier + 1) as f32, true);
        }
    }
    s.m.collide(Vec3::new(350., f + 0.8, 14.6), Vec3::new(23., 1.8, 5.2));
    s.block(TIMBER, [350., 3.6, 7., 4.], f - 0.1, f + 0.35);
    // The court with its lines and goals.
    s.block(COURT, [349., -12., 22., 12.], f - 0.1, f + 0.06);
    let part = s.m.part(TUBE);
    let mut line = |x: [f32; 2], z: [f32; 2]| {
        block(
            part,
            Vec3::new(x[0], f, z[0]),
            Vec3::new(x[1], f + 0.08, z[1]),
        );
    };
    for z in [-17.6, -6.4] {
        line([338.6, 359.4], [z - 0.06, z + 0.06]);
    }
    for x in [338.6, 349., 359.4] {
        line([x - 0.06, x + 0.06], [-17.6, -6.4]);
    }
    // Bowling lanes along the wall, and tables under their lamps.
    for i in 0..4 {
        let z = 14.6 + 1.7 * i as f32;
        s.block(LANE, [319., z, 21., 1.2], f - 0.1, f + 0.12);
    }
    for i in 0..6 {
        let (x, z) = (311. + 4.4 * (i % 3) as f32, 4.2 + 4. * (i / 3) as f32);
        s.block(COURT, [x, z, 2.6, 1.4], f + 0.7, f + 0.85);
        s.block(TIMBER, [x, z, 1.8, 0.8], f - 0.1, f + 0.7);
    }
}

/// Tubes of light on long wires, in the Rudolf mine and over the lake.
fn tubes(s: &mut Site) {
    let mut hung: Vec<(Vec3, f32)> = Vec::new();
    let roof = RUDOLF_M + RUDOLF_HEIGHT_M;
    for i in 0..26 {
        let t = i as f32;
        let x = 300. + 2.6 * t;
        let z = 5.6 * noise(Vec3::new(t * 1.7, 0.4, 9.1));
        let y = roof - 15. - 9. * (0.5 + 0.5 * noise(Vec3::new(3.1, t * 2.3, 1.7)));
        hung.push((Vec3::new(x, y, z), roof));
    }
    let lake = terezia();
    for i in 0..18 {
        let d = radial(i, 18) * if i % 2 == 0 { 9.5 } else { 5. };
        let y = LAKE_M + 11. + 2.2 * (i % 5) as f32;
        let at = Vec3::new(TEREZIA_X + d.x, y, d.y);
        hung.push((at, lake.hi.y - 0.045 * d.length_squared()));
    }
    for (at, top) in hung {
        s.m.part(TUBE).prism(at, at + Vec3::Y * 1.9, 0.09);
        wire(s.m.part(STEEL), at + Vec3::Y * 1.9, at.with_y(top), 0.015);
    }
}

/// Blocks of salt ready for the winch, where miners still cut them.
fn diggings(s: &mut Site) {
    let f = RUDOLF_M;
    for i in 0..5 {
        let x = 306. + 13. * i as f32;
        let z = if i % 2 == 0 { 11. } else { -12. };
        let part = s.m.part(PALE_SALT);
        for k in 0..12 {
            let (a, b, c) = ((k % 4) as f32, (k / 8) as f32, (k / 4 % 2) as f32);
            let at = Vec3::new(x + 1.5 * a, f + 0.4 + 0.8 * b, z + 1.3 * c);
            block(
                part,
                at - Vec3::new(0.7, 0.5, 0.55),
                at + Vec3::new(0.7, 0.4, 0.55),
            );
        }
        s.m.collide(
            Vec3::new(x + 2.2, f + 0.8, z + 0.6),
            Vec3::new(6., 1.8, 2.6),
        );
    }
}

/// The island of salt in the Terezia mine's lake with its picture, and what stands on it.
fn island(s: &mut Site, age: Age) {
    let (c, w) = (Vec2::new(TEREZIA_X, 0.), LAKE_M);
    let shore = [
        (ISLAND_R, 0.),
        (0.93 * ISLAND_R, 0.55 * ISLAND_M),
        (0.8 * ISLAND_R, ISLAND_M),
        (0., ISLAND_M),
    ];
    lathe(
        s.m.round_part(SALT[2]),
        c,
        &shore.map(|(r, y)| (r, w + y)),
        32,
        0.,
    );
    let mut under = shore.map(|(r, y)| (r, w - y));
    under.reverse();
    lathe(s.m.round_part(in_water(SALT[2])), c, &under, 32, 0.);
    for (half, y) in [(0.7, 0.5), (0.56, ISLAND_M)] {
        let r = 2. * half * ISLAND_R;
        s.m.collide(point(c, w + 0.5 * y), Vec3::new(r, y, r));
    }
    // The bridge from the foot of the stairs.
    let top = w + ISLAND_M;
    let colour = if age >= Age::Show { TIMBER } else { OLD_TIMBER };
    s.block(colour, [394.5, 0., 11., 2.4], top - 0.3, top);
    for side in [-1., 1.] {
        s.block(colour, [395.5, side * 1.15, 7., 0.12], top, top + 0.9);
    }
    s.block(
        in_water(colour),
        [394.5, 0., 11., 2.4],
        w - ISLAND_M,
        w - ISLAND_M + 0.3,
    );
    if age < Age::Show {
        return;
    }
    let f = w + ISLAND_M;
    for (i, r) in [(0, 2.6), (1, 2.1), (2, 2.4), (3, 2.1), (4, 2.6)] {
        let at = c + Vec2::from_angle(0.7 + TAU * i as f32 / 5.) * 7.6;
        pavilion(s, at, f, r);
    }
    for (i, (x, z)) in [
        (TEREZIA_X + 21., 8.),
        (TEREZIA_X + 17., -17.),
        (TEREZIA_X - 6., 24.),
        (TEREZIA_X - 9., -23.),
    ]
    .into_iter()
    .enumerate()
    {
        let colour = if i % 2 == 0 { BOAT } else { TRIM };
        s.block(colour, [x, z, 2.8, 1.5], w, w + 0.45);
        s.block(OLD_TIMBER, [x, z, 0.4, 1.3], w + 0.45, w + 0.6);
        s.block(in_water(colour), [x, z, 2.8, 1.5], w - 0.45, w);
    }
}

/// A round pavilion of timber ribs that lean in, with a lit ring at its crown.
fn pavilion(s: &mut Site, at: Vec2, foot: f32, r: f32) {
    let n = 14;
    let part = s.m.part(TIMBER);
    for i in 0..n {
        let d = radial(i, n);
        // Open toward the island's middle.
        if d.dot(at - Vec2::new(TEREZIA_X, 0.)) < -5.5 {
            continue;
        }
        let ribs = [(1., -0.1), (1.12, 1.4), (0.95, 2.6), (0.55, 3.3)];
        for w in ribs.windows(2) {
            let [a, b] = [w[0], w[1]].map(|(k, y)| point(at + d * k * r, foot + y));
            part.prism(a, b, 0.11);
        }
    }
    let crown = [(0.62 * r, foot + 3.25), (0.62 * r, foot + 3.5)];
    lathe(s.m.part(TUBE), at, &crown, 14, 0.);
    s.turn(
        LANE,
        at.into(),
        &[(0.9 * r, foot - 0.2), (0.9 * r, foot + 0.12)],
    );
    s.m.collide(point(at, foot + 1.7), Vec3::new(1.8 * r, 3.4, 1.8 * r));
}

/// The lamps: oil lamps where the miners worked, and cool tubes of light for visitors.
fn lamps(s: &mut Site, age: Age) {
    let show = age >= Age::Show;
    let tint = |modern: Vec3| if show { modern } else { LAMPLIGHT };
    let mut lamp = |h: &Hall, tint: Vec3, at: Vec3, reach: f32| hang(s, h, tint * SHINE, at, reach);
    let run = bore();
    for x in [30., 58., 86., 114., 142.] {
        let (x0, x1) = (f32::max(x - 26., START_X - 6.), f32::min(x + 26., DOWN_X));
        let mut length = run;
        length.lo = Vec3::new(x0, run.floor(x0), -HALF_M);
        length.hi = Vec3::new(x1, length.lo.y + HEIGHT_M, HALF_M);
        lamp(
            &length,
            tint(WARM),
            Vec3::new(x, run.floor(x) + 3.9, 0.),
            6.,
        );
    }
    let l = LEVEL_M;
    for x in [172., 200., 224., 248.] {
        lamp(&gallery(), tint(WARM), Vec3::new(x, l + 3.9, 0.), 6.);
    }
    for z in [12., 32.] {
        lamp(&crossway(), tint(COOL), Vec3::new(IOSIF_X, l + 3.4, z), 6.);
    }
    let deep = iosif();
    for (y, out, coloured) in [
        (-30., 0., COOL),
        (-54., 9., AQUA),
        (-80., -10., COOL),
        (-104., 10., AQUA),
    ] {
        let at = Vec3::new(IOSIF_X + out, y, 50. - 0.6 * out);
        lamp(&deep, tint(coloured), at, 17.);
    }
    for z in [-5., 5.] {
        lamp(&winch_room(), tint(WARM), Vec3::new(269., l + 6.8, z), 7.);
    }
    let way = Hall::level([277., 291.], [-HALF_M, HALF_M], l, 4.6);
    lamp(&way, tint(COOL), Vec3::new(284., l + 3.6, 0.), 5.);
    let hall = rudolf();
    for (i, x) in [303., 320., 337., 354.].into_iter().enumerate() {
        let side = if i % 2 == 0 { 1. } else { -1. };
        lamp(&hall, tint(COOL), Vec3::new(x, RUDOLF_M + 24., 0.), 14.);
        let low = Vec3::new(x + 3., RUDOLF_M + 8., 11. * side);
        lamp(&hall, tint(WARM), low, 11.);
    }
    lamp(
        &window(),
        tint(COOL),
        Vec3::new(377., RUDOLF_M + 3.9, 0.),
        6.,
    );
    let lake = terezia();
    let w = LAKE_M;
    for (y, out, coloured) in [
        (72., 0., COOL),
        (46., 12., COOL),
        (24., -14., COOL),
        (10., 17., AQUA),
    ] {
        for up in [1., -1.] {
            let at = Vec3::new(TEREZIA_X + out, w + up * y, 0.7 * out);
            lamp(&lake, tint(coloured), at, 17.);
        }
    }
    if show {
        lamp(&lake, WARM, Vec3::new(TEREZIA_X, w + 5.5, 0.), 9.);
    }
}

#[cfg(test)]
#[path = "turda_tests.rs"]
mod tests;
