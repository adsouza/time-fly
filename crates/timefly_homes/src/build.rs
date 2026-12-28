//! A building's homes, made: everything the shell needs to draw them and fly about in them, in
//! the building's own axes (x and z from its middle, y from its foot, in metres).

use bevy_asset::RenderAssetUsages;
use bevy_math::{Vec2, Vec3};
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};

use crate::cut::cut;
use crate::facade::Rect;
use crate::furnish::{Furniture, Mirror, furnish};
use crate::layout::Role;
use crate::light::light;
use crate::patch::{Patch, Solid, Surface, Tint};
use crate::plan::{Home, House, PARTITION_M, Site, Way, house};
use crate::rooms::{outside, room};
use crate::saloon::Leaf;
use crate::shell::Plan;
use crate::solids;
use crate::stock::{Plumbing, plumbing};
use crate::style::{Place, Style, modern, style, tradition};

/// The light the homes are made for.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Hour {
    /// 0 by day, 1 in the dark.
    pub night: f32,
    /// How much brighter to draw by then, against the exposure.
    pub gain: f32,
}

/// The air of a room, or of a stairwell: a box whose foot is its floor.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Space {
    /// What its room is for; a stairwell is a hall's.
    pub role: Role,
    pub plan: Rect,
    pub y: [f32; 2],
}

/// The homes of one building.
pub struct Inside {
    /// The building's own unit mesh with its open windows cut through.
    pub cut: Mesh,
    /// The rooms and all in them, a mesh to a surface, lit.
    pub meshes: Vec<(Surface, Mesh)>,
    /// The open windows' frames and shutters outside, in the sun's light, not lit here.
    pub outside: Option<Mesh>,
    pub mirrors: Vec<(Mirror, Space)>,
    pub spaces: Vec<Space>,
    /// The walls and the roof, for a fly outside or in.
    pub outer: Vec<Solid>,
    /// Partitions, floors, stairs and furniture.
    pub inner: Vec<Solid>,
    /// What the building's own boxes no longer fill ([`solids::outside_of`]).
    pub hollow: Vec<(Rect, [f32; 2])>,
    /// The air before its open windows, which those boxes don't fill either.
    pub before: Vec<(Rect, [f32; 2])>,
    pub ways: Vec<Way>,
    /// The half doors that swing in a saloon's doorway.
    pub leaves: Vec<Leaf>,
    /// A place in the room before each bathtub, and the tub's middle.
    pub tubs: Vec<[Vec3; 2]>,
}

/// Whether homes at `place` keep a room for each use, and whether they have a bathroom: a
/// [`Site`]'s `modern` and `bath`.
pub fn habits(place: &Place, seed: u32) -> (bool, bool) {
    let style = style(place, seed);
    let bath = plumbing(&style, seed) != Plumbing::None;
    (modern(tradition(place)), bath)
}

/// The colour attribute's and the surfaces' patches as a mesh.
pub(crate) fn mesh<'a>(patches: impl Iterator<Item = (&'a Patch, [Tint; 4])>) -> Mesh {
    let (mut at, mut normal, mut uv, mut colour) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut indices: Vec<u32> = Vec::new();
    for (p, c) in patches {
        let base = at.len() as u32;
        at.extend(p.at.map(|v| v.to_array()));
        normal.extend(p.normal.map(|v| v.to_array()));
        uv.extend(p.uv.map(|v| v.to_array()));
        colour.extend(c.map(|[r, g, b]| [r, g, b, 1.0]));
        for [a, b, c] in [[0, 1, 2], [0, 2, 3]] {
            let [x, y, z] = [a, b, c].map(|k: usize| p.at[k]);
            if (y - x).cross(z - x).length_squared() > 1e-12 {
                indices.extend([a, b, c].map(|k| base + k as u32));
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colour)
    .with_inserted_indices(Indices::U32(indices))
}

/// The lit patches as a mesh to a surface.
pub(crate) fn meshes(all: &[(Patch, [Tint; 4])]) -> Vec<(Surface, Mesh)> {
    let own = |s: Surface| {
        let of = || all.iter().filter(move |p| p.0.surface == s);
        let any = of().next().is_some();
        any.then(|| (s, mesh(of().map(|(p, c)| (p, *c)))))
    };
    Surface::ALL.into_iter().filter_map(own).collect()
}

/// How far (m) a room's space ends short of its walls: the fly counts as in it a little past its
/// sides (`timefly_core::flight::underground`), which must not reach outside.
pub(crate) const INSET_M: f32 = 0.3;

fn spaces(home: &Home) -> Vec<Space> {
    let mut out: Vec<Space> = Vec::new();
    for r in &home.rooms {
        let b = r.bounds();
        // An octagon's corners are cut off.
        let inset = if r.square() {
            INSET_M
        } else {
            INSET_M.max(0.16 * b.size().min_element())
        };
        let half = (b.size() / 2.0 - inset).max(Vec2::splat(0.1));
        let peak = if r.roof.is_empty() {
            r.y[1]
        } else {
            r.over(b.mid())
        };
        out.push(Space {
            role: r.role,
            plan: Rect::around(b.mid(), half * 2.0),
            y: [r.y[0], peak],
        });
    }
    for s in &home.stairs {
        let top = home
            .rooms
            .iter()
            .find(|r| r.storey == s.storey + 1 && r.bounds().holds(s.rect.mid()));
        let top = top.map_or(s.y[1] + 2.0, |r| r.over(s.rect.mid()));
        out.push(Space {
            role: Role::Hall,
            plan: s.rect.grown(-0.35).grown_to(0.2),
            y: [s.y[0], top],
        });
    }
    out
}

impl Rect {
    /// It with no side under `least` long.
    fn grown_to(&self, least: f32) -> Rect {
        Rect::around(self.mid(), self.size().max(Vec2::splat(least)))
    }
}

/// The homes of the building at `site`, furnished as at `place`; `None` where the fly can't
/// enter it.
pub fn inside(site: &Site, place: &Place, hour: Hour) -> Option<Inside> {
    let house = house(site)?;
    let mut all: Vec<(Patch, [Tint; 4])> = Vec::new();
    let mut outer_patches: Vec<Patch> = Vec::new();
    let mut inner = Vec::new();
    let (mut rooms, mut mirrors, mut ways) = (Vec::new(), Vec::new(), Vec::new());
    let mut tubs = Vec::new();
    for home in &house.homes {
        let style = style(place, home.seed);
        let furniture = furnish(home, &style);
        let patches = patches(home, &furniture, &style);
        let lit = light(home, &furniture, &patches, hour.night, hour.gain);
        all.extend(patches.into_iter().map(|p| p.1).zip(lit));
        inner.extend(solids::inner(home, &house.shell));
        inner.extend(furniture.solids);
        let own = spaces(home);
        mirrors.extend(furniture.mirrors.iter().map(|m| {
            let r = &home.rooms[m.room];
            let whole = Space {
                role: r.role,
                plan: r.bounds(),
                y: [r.y[0], r.over(r.bounds().mid())],
            };
            (*m, whole)
        }));
        rooms.extend(own);
        tubs.extend(furniture.tubs.iter().map(|(n, s)| {
            let bounds = home.rooms[*n].bounds().grown(-0.3);
            let eye = s.place(Vec3::new(0.5, 1.5, 2.2));
            let eye = Vec2::new(eye.x, eye.z).clamp(bounds.lo, bounds.hi);
            [
                Vec3::new(eye.x, s.at.y + 1.5, eye.y),
                s.place(Vec3::new(0.0, 1.0, 0.35)),
            ]
        }));
        outer_patches.extend(outside(home, &style));
        ways.extend(home.ways.iter().copied());
    }
    let own = |p: &Patch| [p.colour; 4];
    Some(Inside {
        cut: cut(site.mesh, site.scale, &house.holes, &lived_in(&house)),
        meshes: meshes(&all),
        outside: (!outer_patches.is_empty())
            .then(|| mesh(outer_patches.iter().map(|p| (p, own(p))))),
        mirrors,
        spaces: rooms,
        outer: solids::outer(&house),
        inner,
        hollow: solids::hollow(&house),
        before: ways.iter().map(solids::before).collect(),
        ways,
        leaves: Vec::new(),
        tubs,
    })
}

fn patches(home: &Home, furniture: &Furniture, style: &Style) -> Vec<(usize, Patch)> {
    let mut out = Vec::new();
    for n in 0..home.rooms.len() {
        let mut own = Vec::new();
        room(home, n, style, &mut own);
        out.extend(own.into_iter().map(|p| (n, p)));
    }
    for (n, _, own) in &furniture.pieces {
        out.extend(own.iter().map(|p| (*n, *p)));
    }
    out
}

/// The boxes the homes' rooms fill, with the walls between them: whatever the building's own mesh
/// has in there is not drawn. Its outer walls stand well past them.
fn lived_in(house: &House) -> Vec<[Vec3; 2]> {
    if matches!(house.shell.plan, Plan::Round(_)) {
        return Vec::new();
    }
    let rooms = house.homes.iter().flat_map(|h| &h.rooms).map(|r| {
        let top = (r.y[1] + 0.02).min(house.shell.eaves);
        (r.bounds().grown(PARTITION_M), [r.y[0] - 0.02, top])
    });
    // Between two storeys a flight's well is open too.
    let wells = house.homes.iter().flat_map(|h| &h.stairs);
    rooms
        .chain(wells.map(|s| (s.rect, s.y)))
        .map(|(plan, y)| {
            [
                Vec3::new(plan.lo.x, y[0], plan.lo.y),
                Vec3::new(plan.hi.x, y[1], plan.hi.y),
            ]
        })
        .collect()
}
