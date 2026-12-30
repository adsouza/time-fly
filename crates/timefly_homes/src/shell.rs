//! The room there is inside each form a home is drawn with: its walls' plan, where its floor
//! and the tops of its walls are, and its roof from within, as shares of the drawn building.
//! A form that isn't here has no way in: temples and shops are no homes, and the lowest huts
//! have no room for a fly to turn round.

use bevy_math::{Vec2, Vec3};
use timefly_settlement::meshes::{COURTYARD_SHARE, MESHES, balconies, courtyard_share};

use crate::cut::Side;
use crate::facade::Rect;

/// A plane the inside of a roof stays under: `y ≤ top + fall · (x, z)`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Slope {
    pub top: f32,
    pub fall: Vec2,
}

impl Slope {
    pub fn at(&self, p: Vec2) -> f32 {
        self.top + self.fall.dot(p)
    }
}

/// The height under all of `slopes` at `p`, or `flat` where that is lower.
pub fn under(slopes: &[Slope], flat: f32, p: Vec2) -> f32 {
    slopes.iter().map(|s| s.at(p)).fold(flat, f32::min)
}

/// The plan of a home's walls.
#[derive(Clone, Debug, PartialEq)]
pub enum Plan {
    Block(Rect),
    /// Rooms round an open court: the outer square and the court's.
    Court(Rect, Rect),
    /// An octagon this far from its middle to its sides.
    Round(Vec2),
}

/// The balconies of a block of flats: the rooms end at its set back bays, and before those there
/// is open air within the building's outline.
#[derive(Clone, Debug, PartialEq)]
pub struct Balconies {
    /// The building's outline.
    pub outline: Rect,
    /// The air before the set back bays, box by box.
    pub recesses: Vec<[Vec3; 2]>,
    /// The slabs, rails and roof in it.
    pub solid: Vec<[Vec3; 2]>,
}

impl Balconies {
    /// Whether `p` is outside of the building, over a balcony or past its outline.
    pub fn open_at(&self, p: Vec3) -> bool {
        let within = |[lo, hi]: &[Vec3; 2]| p.cmpge(*lo).all() && p.cmple(*hi).all();
        !self.outline.holds(Vec2::new(p.x, p.z))
            || (self.recesses.iter().any(within) && !self.solid.iter().any(within))
    }
}

/// The space inside a form, in metres.
#[derive(Clone, Debug, PartialEq)]
pub struct Shell {
    pub plan: Plan,
    /// The ground floor's plan, where the storeys over it stand out past it.
    pub ground: Option<Rect>,
    pub floor: f32,
    /// Where the walls end under the roof.
    pub eaves: f32,
    /// The roof from within, for a home open to its rafters; none under a flat one.
    pub roof: Vec<Slope>,
    /// Whether people live right under that roof, with no ceiling.
    pub open: bool,
    /// The sides another part of the building stands against.
    pub blind: Vec<Side>,
    pub balconies: Option<Balconies>,
}

/// A shell of the unit form.
struct Unit {
    plan: Plan,
    ground: Option<Rect>,
    floor: f32,
    eaves: f32,
    roof: Vec<Slope>,
    open: bool,
    blind: &'static [Side],
}

fn unit(plan: Plan, floor: f32, eaves: f32) -> Unit {
    Unit {
        plan,
        ground: None,
        floor,
        eaves,
        roof: Vec::new(),
        open: false,
        blind: &[],
    }
}

fn block(x: [f32; 2], z: [f32; 2]) -> Plan {
    Plan::Block(Rect::new([x[0], z[0]], [x[1], z[1]]))
}

/// The two slopes under a ridge at `ridge` over the middle, falling `fall` a unit: along x
/// (`along`), or along z.
fn gable(ridge: f32, fall: f32, along: bool) -> Vec<Slope> {
    let way = if along { Vec2::Y } else { Vec2::X };
    [-1.0, 1.0]
        .map(|s| Slope {
            top: ridge,
            fall: way * s * fall,
        })
        .to_vec()
}

/// `gabled_into`'s: walls 0.06 in from the eaves at `eaves`, the front set back `porch`, under
/// a roof `thick` deep.
fn gabled(eaves: f32, thick: f32, porch: f32, floor: f32, open: bool) -> Unit {
    let (w, fall) = (0.44, (1.0 - eaves) / 0.5);
    Unit {
        roof: gable(1.0 - thick, fall, true),
        open,
        ..unit(
            block([-w, w], [-w, w - porch]),
            floor,
            1.0 - thick - fall * w,
        )
    }
}

/// `round_hut_into`'s: a wall `wall` across under a cone to 1.
fn hut(wall: f32, eaves: f32) -> Unit {
    let roof = (0..8)
        .map(|k| Slope {
            top: 0.97,
            fall: -Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4) * ((1.0 - eaves) / 0.5),
        })
        .collect();
    Unit {
        roof,
        open: true,
        ..unit(Plan::Round(Vec2::splat(wall / 2.0)), 0.0, eaves)
    }
}

/// A regional hall (`hall` and a hipped roof over it): `w` by `d`, its walls `h` tall.
fn hall(w: f32, d: f32, h: f32) -> Unit {
    unit(block([-w / 2.0, w / 2.0], [-d / 2.0, d / 2.0]), 0.0, h)
}

/// A hall of northern timber or turf under a roof whose ridge runs along z.
fn great_hall(h: f32) -> Unit {
    let fall = (1.0 - h) / 0.4675;
    Unit {
        roof: gable(0.96, fall, false),
        open: true,
        ..hall(0.76, 0.92, h)
    }
}

fn form(name: &str) -> Option<Unit> {
    let whole = || block([-0.5, 0.5], [-0.5, 0.5]);
    Some(match name {
        "courtyard_house" | "small_court" | "lime_terrace" | "flats" => {
            let mesh = MESHES.iter().position(|m| *m == name)? as u16;
            let court = courtyard_share(mesh).unwrap_or(COURTYARD_SHARE) / 2.0;
            let square = |h: f32| Rect::new([-h, -h], [h, h]);
            unit(Plan::Court(square(0.5), square(court)), 0.0, 1.0)
        }
        "house" => unit(whole(), 0.0, 0.88),
        "low_rise" | "SlabFlats" => unit(whole(), 0.0, 1.0),
        "tower" => unit(whole(), 0.0, 0.95),
        "hipped_house" => unit(whole(), 0.0, 0.75),
        "shelter" => gabled(0.5, 0.08, 0.0, 0.0, true),
        "gabled_house" => gabled(0.75, 0.035, 0.0, 0.0, false),
        "thatched_house" => gabled(0.45, 0.08, 0.0, 0.0, true),
        "porch_house" => gabled(0.75, 0.035, 0.2, 0.0, false),
        "veranda_house" => gabled(0.62, 0.035, 0.2, 0.0, false),
        "stilt_house" => gabled(0.6, 0.08, 0.0, 0.3, true),
        "plank_house" => gabled(0.82, 0.035, 0.0, 0.0, true),
        "round_house" => hut(0.82, 0.42),
        "yurt" => hut(1.0, 0.55),
        "hide_tent" => Unit {
            eaves: 0.0,
            ..hut(1.0, 0.0)
        },
        "pueblo_block" => unit(whole(), 0.0, 0.48),
        // The row of rooms behind the kiva.
        "pueblo_court" => unit(block([-0.5, 0.5], [-0.5, -0.12]), 0.0, 1.0),
        _ => return None,
    })
}

/// The town houses.
fn town_form(name: &str) -> Option<Unit> {
    let whole = || block([-0.5, 0.5], [-0.5, 0.5]);
    let front_is = |z: f32| block([-0.5, 0.5], [-0.5, z]);
    Some(match name {
        "TerraceHouse" => unit(whole(), 0.0, 0.7),
        "ParapetHouse" => unit(whole(), 0.0, 0.83),
        "MansardHouse" => unit(whole(), 0.0, 0.77),
        "GableHouse" => unit(whole(), 0.0, 0.58),
        "TileHouse" => unit(block([-0.5, 0.5], [-0.47, 0.47]), 0.0, 0.86),
        "JettyHouse" => Unit {
            ground: Some(Rect::new([-0.5, -0.495], [0.5, 0.42])),
            ..unit(whole(), 0.0, 0.6)
        },
        "BayHouse" | "BayPair" => unit(front_is(0.4), 0.0, 0.67),
        "Brownstone" => unit(front_is(0.28), 0.0, 0.94),
        "MarbleRowhouse" => unit(front_is(0.41), 0.1, 0.94),
        _ => return None,
    })
}

/// The regions' own houses.
fn regional_form(name: &str) -> Option<Unit> {
    Some(match name {
        "ChineseHouse" => hall(0.8, 0.74, 0.63),
        "Hanok" => hall(0.8, 0.74, 0.57),
        "Minka" => hall(0.8, 0.74, 0.43),
        "TimberFrame" => great_hall(0.64),
        "Longhouse" | "WoodlandHouse" => great_hall(0.41),
        "Turf" => Unit {
            blind: &[Side::Left, Side::Right],
            ..great_hall(0.41)
        },
        "WindTower" => hall(0.93, 0.93, 0.42),
        "SahelHouse" | "Banco" => Unit {
            blind: &[Side::Front],
            ..unit(block([-0.455, 0.455], [-0.455, 0.18]), 0.0, 0.56)
        },
        "Kancha" => unit(block([-0.415, 0.415], [-0.5, -0.26]), 0.0, 0.92),
        "MayaHouse" => {
            let w = 0.44 * 0.9;
            let fall = 0.88 / 0.9;
            Unit {
                roof: gable(0.92, fall, true),
                open: true,
                ..unit(block([-w, w], [-w, w]), 0.11, 0.92 - fall * w)
            }
        }
        // Behind the piers of its gallery.
        "MayaRange" => unit(block([-0.46, 0.46], [-0.4, 0.24]), 0.12, 0.58),
        "EarthHouse" => unit(block([-0.48, 0.48], [-0.48, 0.08]), 0.0, 0.92),
        "ShopHouse" => Unit {
            ground: Some(Rect::new([-0.47, -0.47], [0.47, 0.33])),
            ..unit(block([-0.47, 0.47], [-0.42, 0.32]), 0.0, 0.8)
        },
        _ => return None,
    })
}

/// The space inside the building drawn at `scale` with the mesh `mesh` (an index in [`MESHES`]);
/// `None` where it is no home the fly can enter.
pub fn shell(mesh: u16, scale: Vec3) -> Option<Shell> {
    let name = MESHES.get(usize::from(mesh))?;
    let u = form(name)
        .or_else(|| town_form(name))
        .or_else(|| regional_form(name))?;
    let across = Vec2::new(scale.x, scale.z);
    let sized = |r: Rect| Rect::new(r.lo * across, r.hi * across);
    Some(Shell {
        plan: match u.plan {
            Plan::Block(r) => Plan::Block(sized(r)),
            Plan::Court(o, i) => Plan::Court(sized(o), sized(i)),
            Plan::Round(h) => Plan::Round(h * across),
        },
        ground: u.ground.map(sized),
        floor: u.floor * scale.y,
        eaves: u.eaves * scale.y,
        roof: u
            .roof
            .iter()
            .map(|s| Slope {
                top: s.top * scale.y,
                fall: s.fall * scale.y / across,
            })
            .collect(),
        open: u.open,
        blind: u.blind.to_vec(),
        balconies: None,
    })
}

/// The space inside the block of flats drawn at `scale` with the mesh `variant` of
/// [`balconies::variants`]. Its long fronts are the ones with the balconies.
pub fn balconied(variant: usize, scale: Vec3) -> Option<Shell> {
    let air = balconies::air(variant)?;
    let form = if air.court { "flats" } else { "low_rise" };
    let mesh = MESHES.iter().position(|m| *m == form)? as u16;
    let whole = shell(mesh, scale)?;
    let deep = air.back * scale.z;
    let front = |r: Rect| Rect::new([r.lo.x, -deep], [r.hi.x, deep]);
    let (plan, outline) = match whole.plan {
        Plan::Block(r) => (Plan::Block(front(r)), r),
        Plan::Court(r, court) => (Plan::Court(front(r), court), r),
        Plan::Round(_) => return None,
    };
    let sized = |boxes: Vec<[Vec3; 2]>| {
        let sized = boxes.into_iter().map(|b| b.map(|p| p * scale));
        sized.collect()
    };
    Some(Shell {
        plan,
        balconies: Some(Balconies {
            outline,
            recesses: sized(air.recesses),
            solid: sized(air.solid),
        }),
        ..whole
    })
}
