//! The great keeps: a stone base that sweeps in as it climbs, storeys stepping back under their
//! tiled skirts, gables set into the roofs, and a pair of gilded dolphins on the ridge.
use super::roof::{self, Cover, TILES};
use super::works::Building;
use super::*;

/// How a keep was finished, by who built it.
struct Style {
    /// The height (m) of its stone base.
    base: f32,
    walls: Colour,
    /// The boards or plates over the foot of each storey, and the share they cover.
    boards: Option<(Colour, f32)>,
    /// The top storey's walls, where they differ.
    crown: Option<Colour>,
    tile: Colour,
    trim: Colour,
    /// Gilded beasts and blossoms on the walls.
    gilded: bool,
}

const COPPER_GREEN: Colour = [112, 152, 130];
const DARK_COPPER: Colour = [74, 82, 78];
const LEAD_TILE: Colour = [170, 176, 178];

fn style(name: &str) -> Style {
    let plain = Style {
        base: 14.,
        walls: PLASTER,
        boards: None,
        crown: None,
        tile: TILES,
        trim: PLASTER,
        gilded: false,
    };
    match name {
        // Osaka's, 1585: black lacquered boards, gold leaf on its tiles' ends and its walls.
        "hideyoshi" => Style {
            base: 9.,
            walls: LACQUER,
            tile: [60, 62, 68],
            trim: GOLD,
            gilded: true,
            ..plain
        },
        // Osaka's today, 1931: white, with a black and gold top storey under green copper.
        "osaka" => Style {
            crown: Some(LACQUER),
            tile: COPPER_GREEN,
            trim: GOLD,
            gilded: true,
            ..plain
        },
        // Edo's first, 1607: white all over, its tiles cased in lead.
        "keicho" => Style {
            base: 10.,
            tile: LEAD_TILE,
            ..plain
        },
        // Edo's last two: black plates over the foot of each storey, copper tiles.
        "genna" | "kanei" => Style {
            base: 13.8,
            boards: Some((LACQUER, 0.55)),
            tile: DARK_COPPER,
            trim: GOLD,
            ..plain
        },
        _ => plain,
    }
}

/// Each storey's plan (a share of the base's top), and the heights its walls and the roof over
/// it take (shares of the height over the base).
const STOREYS: [(f32, f32, f32); 5] = [
    (0.95, 0.135, 0.065),
    (0.88, 0.115, 0.085),
    (0.72, 0.10, 0.07),
    (0.56, 0.09, 0.06),
    (0.41, 0.12, 0.16),
];

/// The base's walls: the plan at a share `t` of its height, over the plan at its top.
fn swept(size: Vec2, height: f32, t: f32) -> Vec2 {
    size + Vec2::splat(2. * 0.3 * height * (1. - t).powf(1.7))
}

pub(super) fn base(m: &mut Model, lod: Lod, size: Vec2, height: f32) {
    let courses = match lod {
        Lod::Full => 5,
        Lod::Mid => 3,
        Lod::Far => 1,
    };
    finished(m, Finish::Stone, |m| {
        for i in 0..courses {
            let (t, u) = (i as f32 / courses as f32, (i + 1) as f32 / courses as f32);
            let (a, b) = (swept(size, height, t), swept(size, height, u));
            castles::taper(m, GRANITE, Vec2::ZERO, t * height, u * height, a, b);
        }
    });
}

pub(super) fn keep(m: &mut Model, lod: Lod, b: &Building) {
    let st = style(b.style.as_deref().unwrap_or_default());
    let size = Vec2::from(b.size);
    base(m, lod, size, st.base);
    let cover = Cover {
        tile: st.tile,
        gable: st.walls,
        trim: st.trim,
        laid: Finish::RoofTile,
        lod,
    };
    let rise = b.height - st.base;
    let mut y = st.base;
    for (i, &(plan, walls, over)) in STOREYS.iter().enumerate() {
        let (walls, over) = (walls * rise, over * rise);
        let storey = size * plan;
        let top = y + walls;
        body(m, lod, &st, storey, [y, top], i);
        if i + 1 < STOREYS.len() {
            let next = size * STOREYS[i + 1].0 * 0.5;
            let eaves = storey * 0.5 + Vec2::splat(1.9);
            roof::skirt(m, cover, eaves, top - 0.3, next, top + over);
            if lod != Lod::Far {
                gables(m, cover, i, eaves, top, over);
            }
        } else {
            roof::hip_and_gable(m, cover, storey, top - 0.3, 2., top + over);
            if lod != Lod::Far {
                dolphins(m, storey.x * 0.42, top + over, over);
            }
        }
        castles_collide(m, storey + Vec2::splat(2.4), [y, top + over]);
        y = top + over;
    }
    if st.crown.is_some() && lod != Lod::Far {
        porch(m, cover, size, st.base);
    }
}

fn castles_collide(m: &mut Model, size: Vec2, [lo, hi]: [f32; 2]) {
    m.collide(
        Vec3::new(0., (lo + hi) * 0.5, 0.),
        Vec3::new(size.x, hi - lo, size.y),
    );
}

fn walls(m: &mut Model, c: Colour, size: Vec2, [lo, hi]: [f32; 2]) {
    m.part(c).cuboid(
        Vec3::new(0., (lo + hi) * 0.5, 0.),
        Vec3::new(size.x, hi - lo, size.y),
        Quat::IDENTITY,
    );
}

/// One storey's walls with its windows, boards and gilding.
fn body(m: &mut Model, lod: Lod, st: &Style, size: Vec2, [lo, hi]: [f32; 2], i: usize) {
    let last = i + 1 == STOREYS.len();
    let colour = st.crown.filter(|_| last).unwrap_or(st.walls);
    walls(m, colour, size, [lo, hi]);
    let h = hi - lo;
    if let Some((boards, share)) = st.boards {
        let over = size + Vec2::splat(0.3);
        walls(m, boards, over, [lo, lo + h * share]);
    }
    if lod == Lod::Far {
        return;
    }
    let dark = colour == LACQUER;
    let bays = [(size.x / 4.2).round(), (size.y / 4.2).round()].map(|n| n.max(2.) as usize);
    let looks = [DARK, if dark { st.trim } else { colour }];
    let pane = Vec2::new(1.5, (h * 0.32).min(1.9));
    let faced = size + Vec2::splat(if st.boards.is_some() { 0.3 } else { 0. });
    roof::windows(m, looks, faced, lo + h * 0.55, pane, bays, lod == Lod::Full);
    if st.gilded && (dark || last) {
        // Tigers and cranes, or paulownia crests, too small to carve: gold panels.
        let bays = bays.map(|n| (n - 1).max(1));
        let pane = Vec2::new(1.3, h * 0.16);
        roof::windows(m, [st.trim; 2], faced, lo + h * 0.86, pane, bays, false);
        roof::windows(m, [st.trim; 2], faced, lo + h * 0.16, pane, bays, false);
        railing(m, st.trim, size, lo, last);
    }
}

/// The balcony round the top storey.
fn railing(m: &mut Model, c: Colour, size: Vec2, y: f32, last: bool) {
    if !last {
        return;
    }
    let half = size * 0.5 + Vec2::splat(0.9);
    let ring = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(x, z)| half * Vec2::new(x, z));
    for i in 0..4 {
        for h in [0.5, 1.0] {
            let (a, b) = (point(ring[i], y + h), point(ring[(i + 1) % 4], y + h));
            wire(m.part(c), a, b, 0.09);
        }
    }
}

/// The gables of roof `i`, alternating between the sides as they climb: great paired ones low
/// down, a bowed one under the top storey.
fn gables(m: &mut Model, c: Cover, i: usize, eaves: Vec2, y: f32, rise: f32) {
    let long = [PI * 0.5, -PI * 0.5];
    let short = [0., PI];
    let mut set = |turns: [f32; 2], off: f32, across: &[f32], w: f32, h: f32, bowed: bool| {
        for turn in turns {
            let out = Vec2::from_angle(turn);
            for &u in across {
                let at = out * (off - 0.7) + out.perp() * u;
                let size = Vec3::new(w, h, off * 0.55);
                roof::gable(m, c, point(at, y - 0.1), turn, size, bowed);
            }
        }
    };
    let (x, z) = (eaves.x, eaves.y);
    match i {
        0 => set(short, x, &[0.], z * 0.95, rise * 2., false),
        1 => {
            set(
                long,
                z,
                &[-x * 0.42, x * 0.42],
                x * 0.62,
                rise * 1.35,
                false,
            );
            set(short, x, &[0.], z * 1.1, rise * 1.75, false);
        }
        2 => set(long, z, &[0.], x * 0.8, rise * 1.6, false),
        _ => {
            set(long, z, &[0.], x * 0.62, rise * 1.05, true);
            set(short, x, &[0.], z * 0.7, rise * 1.3, false);
        }
    }
}

/// The pair of gilded dolphins on the ridge's ends, tails up.
fn dolphins(m: &mut Model, x: f32, y: f32, roof: f32) {
    let h = roof * 0.32;
    for s in [-1., 1.] {
        let at = |u: f32, v: f32| Vec3::new(s * (x - u * h), y + v * h, 0.);
        let line = [
            (at(0.35, 0.05), 0.3),
            (at(0., 0.2), 0.28),
            (at(-0.05, 0.6), 0.18),
            (at(0.12, 1.), 0.05),
        ];
        for w in line.windows(2) {
            wire(m.part(GOLD), w[0].0, w[1].0, w[0].1 * h * 0.7);
        }
    }
}

/// The lower keep's empty stone platform on the south side, with the stair up to the door.
fn porch(m: &mut Model, c: Cover, size: Vec2, base: f32) {
    let z = size.y * 0.5;
    let top = base * 0.62;
    let at = Vec2::new(0., z + 10.5);
    finished(m, Finish::Stone, |m| {
        let (foot, head) = (Vec2::new(23., 25.), Vec2::new(18., 21.));
        castles::taper(m, GRANITE, at, 0., top, foot, head);
        for i in 0..8 {
            let t = (i as f32 + 0.5) / 8.;
            let p = Vec2::new(0., z + 21. + 11. * (1. - t));
            let hi = top * (t + 0.5 / 8.);
            castles::block(m, GRANITE, p, 0., hi, Vec2::new(7., 1.5));
        }
    });
    let mut door = Model::default();
    let hall = Vec2::new(9., 6.);
    walls(&mut door, PLASTER, hall, [top, top + 5.]);
    roof::hip_and_gable(&mut door, c, hall, top + 4.8, 1.3, top + 8.4);
    door.collide(Vec3::new(0., top + 4., 0.), Vec3::new(10., 8., 7.));
    m.extend_placed(door, Vec2::new(0., z + 1.), 0.);
}
