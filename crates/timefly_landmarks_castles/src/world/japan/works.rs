//! A castle's other buildings: corner turrets, gatehouses, the plain gates before them, palace
//! halls, and what the last two centuries added.
use super::super::super::parts::lathe;
use super::roof::{self, Cover, TILES};
use super::*;

const COPPER: Colour = [100, 116, 100];
const BARK: Colour = [122, 98, 76];
const CONCRETE: Colour = [206, 202, 190];
const TAN_BRICK: Colour = [164, 132, 98];

/// One building: what it is, its middle, its plan (long side first), the way it is turned
/// (degrees from `+x` toward `+z`), the level it stands on, and its height over that.
#[derive(Debug, Deserialize)]
pub(super) struct Building {
    kind: String,
    at: Vec2,
    pub size: [f32; 2],
    yaw: f32,
    base: f32,
    pub height: f32,
    tiers: usize,
    pub style: Option<String>,
    #[serde(flatten)]
    pub span: Span,
}

#[cfg(test)]
impl Building {
    pub(super) fn is(&self, kind: &str) -> bool {
        self.kind == kind
    }
    pub(super) fn middle(&self) -> Vec2 {
        self.at
    }
}

pub(super) fn building(s: &mut Site, b: &Building, i: usize) {
    let mut m = Model::default();
    let (size, h) = (Vec2::from(b.size), b.height);
    match b.kind.as_str() {
        "keep" => keep::keep(&mut m, s.lod, b),
        "keep_base" => keep::base(&mut m, s.lod, size, h),
        "turret" => turret(&mut m, s.lod, b),
        "gatehouse" => gatehouse(&mut m, s.lod, size, h),
        "gate" => gate(&mut m, s.lod, size, h),
        "hall" => hall(&mut m, s.lod, size, h, TILES),
        "mansion" => hall(&mut m, s.lod.max(Lod::Mid), size, h, TILES),
        "shrine" => hall(&mut m, s.lod, size, h, BARK),
        "modern_hall" => modern_hall(&mut m, s.lod, size, h),
        "storehouse" => storehouse(&mut m, s.lod, size, h),
        "headquarters" => headquarters(&mut m, s.lod, b),
        "octagon" => octagon(&mut m, size, h),
        "museum" => museum(&mut m, s.lod, size, h),
        _ => plain(&mut m, s.lod, size, h, i),
    }
    m.raise(b.base);
    s.m.extend_placed(m, b.at, b.yaw.to_radians());
}

fn body(m: &mut Model, c: Colour, size: Vec2, lo: f32, hi: f32) {
    castles::block(m, c, Vec2::ZERO, lo, hi, size);
}

fn turret(m: &mut Model, lod: Lod, b: &Building) {
    let size = Vec2::from(b.size);
    let black = b.style.is_some();
    let walls = if black { LACQUER } else { PLASTER };
    let cover = Cover {
        gable: walls,
        trim: if black { GOLD } else { PLASTER },
        ..Cover::plain(lod)
    };
    let n = b.tiers.max(1);
    // The last storey's roof takes a storey's height again.
    let storey = b.height / (n as f32 + 0.55);
    for i in 0..n {
        let shrink = 1. - 0.17 * i as f32;
        let plan = size * shrink;
        let lo = i as f32 * storey;
        let top = lo + storey * 0.72;
        body(m, walls, plan, lo, top);
        if lod != Lod::Far {
            let bays = [3, 2 + usize::from(n < 3)];
            let pane = Vec2::new(1.1, storey * 0.24);
            let bars = lod == Lod::Full;
            roof::windows(m, [DARK, walls], plan, lo + storey * 0.42, pane, bays, bars);
        }
        if i + 1 < n {
            let next = plan * 0.5 * (1. - 0.17 / shrink);
            let eaves = plan * 0.5 + Vec2::splat(1.4);
            roof::skirt(m, cover, eaves, top - 0.2, next, lo + storey);
            if i == 0 && n > 2 && lod != Lod::Far {
                for turn in [PI * 0.5, -PI * 0.5] {
                    let at = Vec2::from_angle(turn) * (eaves.y - 0.6);
                    let size = Vec3::new(plan.x * 0.42, storey * 0.42, 2.6);
                    roof::gable(m, cover, point(at, top - 0.1), turn, size, false);
                }
            }
        } else {
            roof::hip_and_gable(m, cover, plan, top - 0.2, 1.4, b.height);
            let roof = Vec3::new(plan.x, b.height - top, plan.y * 0.6);
            m.collide(Vec3::new(0., (top + b.height) * 0.5, 0.), roof);
        }
    }
}

/// A long white gallery over a gate between two stone piers.
fn gatehouse(m: &mut Model, lod: Lod, size: Vec2, h: f32) {
    let (half, gap) = (size.x * 0.5, 2.9);
    let sill = h * 0.40;
    let arm = half - gap;
    finished(m, Finish::Stone, |m| {
        for x in [-1., 1.] {
            let p = Vec2::new(x * (gap + arm * 0.5), 0.);
            let foot = Vec2::new(arm, size.y + 1.2);
            castles::taper(m, GRANITE, p, 0., sill, foot, Vec2::new(arm, size.y));
        }
    });
    let lintel = Vec2::new(gap * 2.4, size.y * 0.9);
    castles::block(m, TIMBER, Vec2::ZERO, sill - 0.9, sill, lintel);
    if lod != Lod::Far {
        // The doors stand open against the piers.
        for x in [-1., 1.] {
            let p = Vec2::new(x * (gap - 0.25), size.y * 0.2);
            let leaf = Vec2::new(0.3, size.y * 0.55);
            castles::block(m, TIMBER, p, 0., sill - 0.9, leaf);
        }
    }
    let top = h * 0.70;
    body(m, PLASTER, size, sill, top);
    if lod != Lod::Far {
        let bays = [(size.x / 4.5).round().max(3.) as usize, 1];
        let pane = Vec2::new(1.4, (top - sill) * 0.36);
        let y = sill + (top - sill) * 0.55;
        roof::windows(m, [DARK, PLASTER], size, y, pane, bays, lod == Lod::Full);
    }
    roof::hip_and_gable(m, Cover::plain(lod), size, top - 0.2, 1.3, h);
    let roof = Vec3::new(size.x, h - top, size.y * 0.6);
    m.collide(Vec3::new(0., (top + h) * 0.5, 0.), roof);
}

/// The outer gate of a square court: four posts and a small tiled roof, a wall either side.
fn gate(m: &mut Model, lod: Lod, size: Vec2, h: f32) {
    let x = size.x * 0.5 - 2.;
    let top = h * 0.62;
    for sx in [-1., 1.] {
        castles::block(m, TIMBER, Vec2::new(sx * x, 0.), 0., top, Vec2::splat(0.8));
        let wall = Vec2::new(sx * (x + 1.3), 0.);
        castles::block(m, PLASTER, wall, 0., top * 0.8, Vec2::new(1.8, 0.7));
    }
    castles::block(
        m,
        TIMBER,
        Vec2::ZERO,
        top - 0.7,
        top,
        Vec2::new(x * 2.3, 0.7),
    );
    let roof = Vec2::new(size.x * 0.86, size.y * 0.5);
    roof::hip_and_gable(m, Cover::plain(lod), roof, top, 1.1, h);
    m.collide(
        Vec3::new(0., (top + h) * 0.5, 0.),
        Vec3::new(size.x, h - top, size.y * 0.7),
    );
}

/// A hall of a palace: a timbered floor over a veranda, sliding screens, and a great roof.
fn hall(m: &mut Model, lod: Lod, size: Vec2, h: f32, tile: Colour) {
    let eaves = h * 0.44;
    body(m, TIMBER, size, 0., 0.9);
    let room = size - Vec2::splat(2.6);
    body(m, PLASTER, room, 0.9, eaves);
    if lod == Lod::Full {
        let bays = [(room.x / 5.) as usize, (room.y / 5.) as usize];
        let pane = Vec2::new(0.4, eaves - 0.9);
        let y = (0.9 + eaves) * 0.5;
        roof::windows(m, [TIMBER; 2], room, y, pane, bays, false);
    }
    let cover = Cover {
        tile,
        ..Cover::plain(lod)
    };
    roof::hip_and_gable(m, cover, size, eaves, 1.2, h);
    m.collide(
        Vec3::new(0., (eaves + h) * 0.5, 0.),
        Vec3::new(size.x * 0.9, h - eaves, size.y * 0.55),
    );
}

/// The 1968 palace's halls: a raised podium, dark steel columns before glass, and broad low
/// roofs of copper.
fn modern_hall(m: &mut Model, lod: Lod, size: Vec2, h: f32) {
    let (podium, eaves) = (h * 0.24, h * 0.60);
    let plan = size - Vec2::splat(4.5);
    body(m, CONCRETE, plan + Vec2::splat(1.5), 0., podium);
    body(m, [88, 98, 98], plan - Vec2::splat(1.6), podium, eaves);
    if lod != Lod::Far {
        let bays = [(plan.x / 4.) as usize, (plan.y / 4.) as usize];
        let pane = Vec2::new(0.55, eaves - podium);
        let y = (podium + eaves) * 0.5;
        roof::windows(m, [[70, 62, 54]; 2], plan, y, pane, bays, false);
    }
    let cover = Cover {
        tile: COPPER,
        trim: COPPER,
        ..Cover::plain(lod)
    };
    roof::hip_and_gable(m, cover, plan, eaves, 2.2, h);
    m.collide(
        Vec3::new(0., (eaves + h) * 0.5, 0.),
        Vec3::new(size.x * 0.9, h - eaves, size.y * 0.55),
    );
}

fn storehouse(m: &mut Model, lod: Lod, size: Vec2, h: f32) {
    let plan = size - Vec2::splat(1.2);
    body(m, LACQUER, plan + Vec2::splat(0.2), 0., h * 0.28);
    body(m, PLASTER, plan, 0., h * 0.6);
    roof::hip_and_gable(m, Cover::plain(lod), plan, h * 0.58, 0.6, h);
}

/// The two stone offices of the 1930s: Osaka's army headquarters, with its battlemented
/// towers, and the Imperial Household's, under a tiled roof.
fn headquarters(m: &mut Model, lod: Lod, b: &Building) {
    let size = Vec2::from(b.size);
    let castle = b.style.as_deref() != Some("agency");
    let c = if castle { TAN_BRICK } else { CONCRETE };
    let eaves = b.height * if castle { 0.78 } else { 0.7 };
    let deep = size * Vec2::new(1., if castle { 0.62 } else { 0.55 });
    body(m, c, deep, 0., eaves);
    let wing = Vec2::new(size.x * 0.16, size.y);
    for x in [-1., 1.] {
        castles::block(m, c, Vec2::new(x * size.x * 0.42, 0.), 0., eaves, wing);
    }
    if lod != Lod::Far {
        for i in 0..b.tiers {
            let y = eaves * (i as f32 + 0.55) / b.tiers as f32;
            let bays = [(deep.x / 3.6) as usize, 2];
            let pane = Vec2::new(1.5, eaves / b.tiers as f32 * 0.5);
            roof::windows(m, [DARK, c], deep, y, pane, bays, false);
        }
    }
    if castle {
        for (x, w, h) in [
            (0., 0.17, 1.),
            (-0.11, 0.05, 1.08),
            (0.11, 0.05, 1.08),
            (-0.42, 0.16, 0.88),
            (0.42, 0.16, 0.88),
        ] {
            let plan = Vec2::new(size.x * w, size.y * if w < 0.1 { 0.7 } else { 1.02 });
            let p = Vec2::new(x * size.x, 0.);
            castles::block(m, c, p, 0., b.height * h, plan);
        }
    } else {
        let cover = Cover::plain(lod);
        roof::hip_and_gable(m, cover, deep, eaves, 1., b.height);
        let porch = Vec2::new(12., size.y * 0.75);
        castles::block(m, c, Vec2::ZERO, 0., eaves * 1.08, porch);
    }
}

/// The palace concert hall of 1966: eight mosaic walls under a roof like a clematis.
fn octagon(m: &mut Model, size: Vec2, h: f32) {
    let r = size.min_element() * 0.5;
    let wall = [(r * 0.94, 0.), (r * 0.94, h * 0.62)];
    let roof = [
        (r, h * 0.60),
        (r, h * 0.64),
        (r * 0.55, h * 0.72),
        (r * 0.16, h * 0.9),
        (0., h),
    ];
    let turn = PI / 8.;
    lathe(m.part([170, 146, 116]), Vec2::ZERO, &wall, 8, turn);
    lathe(m.part([150, 110, 128]), Vec2::ZERO, &roof, 8, turn);
    m.collide(
        Vec3::new(0., h * 0.36, 0.),
        Vec3::new(r * 1.8, h * 0.72, r * 1.8),
    );
}

fn museum(m: &mut Model, lod: Lod, size: Vec2, h: f32) {
    let plan = size * 0.92;
    body(m, CONCRETE, plan, 0., h);
    if lod != Lod::Far {
        let pane = Vec2::new(size.x / 12., h * 0.45);
        roof::windows(m, [GLASS; 2], plan, h * 0.4, pane, [9, 4], false);
    }
}

/// Every other mapped building in the grounds: offices, guard posts, residences.
fn plain(m: &mut Model, lod: Lod, size: Vec2, h: f32, i: usize) {
    let c = [CONCRETE, [214, 206, 190], [196, 188, 172]][i % 3];
    let plan = size - Vec2::splat(1.4);
    let eaves = h * 0.68;
    body(m, c, plan, 0., eaves);
    roof::hip_and_gable(m, Cover::plain(lod), plan, eaves - 0.1, 0.7, h);
}
