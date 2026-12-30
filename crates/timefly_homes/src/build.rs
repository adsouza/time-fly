//! A building's homes, made: everything the shell needs to draw them and fly about in them, in
//! the building's own axes (x and z from its middle, y from its foot, in metres).

use bevy_asset::RenderAssetUsages;
use bevy_math::{Vec2, Vec3, Vec3Swizzles};
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};

use crate::cut::cut;
use crate::facade::Rect;
use crate::flames::Flame;
use crate::furnish::{Furniture, Mirror, furnish};
use crate::layout::Role;
use crate::light::{self, light};
use crate::patch::{Lit, Patch, Solid, Surface, steady};
use crate::people::{Person, Shape, household};
use crate::plan::{Home, House, PARTITION_M, Room, Site, Way, house};
use crate::rooms::{outside, room};
use crate::saloon::Leaf;
use crate::shell::Plan;
use crate::solids;
use crate::stock::{Piece, Plumbing, Spot, plumbing};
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
    /// The flames of its fires.
    pub flames: Vec<Flame>,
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
    /// A place in the room before each bathtub, toilet, towel rack, television and chimney's fire,
    /// and what to look at.
    pub fittings: Vec<(Piece, [Vec3; 2])>,
    /// A place in each furnished room that shows most of what is in it, and what to look at.
    pub views: Vec<(Role, [Vec3; 2])>,
    /// Those who are in.
    pub people: Vec<(Person, Shape)>,
    /// A place in the room to see each of them from, and what to look at.
    pub sights: Vec<[Vec3; 2]>,
}

/// Whether homes at `place` keep a room for each use, and whether they have a bathroom: a
/// [`Site`]'s `modern` and `bath`.
pub fn habits(place: &Place, seed: u32) -> (bool, bool) {
    let style = style(place, seed);
    let bath = plumbing(&style, seed) != Plumbing::None;
    (modern(tradition(place)), bath)
}

/// Where in room `n` of `home` a fly sees most of its furniture from, with a corner at its back,
/// and the middle of what it sees.
fn view(home: &Home, n: usize, furniture: &Furniture) -> Option<[Vec3; 2]> {
    /// How far (m) from its corner it hovers: the eye is that much behind it.
    const FROM_CORNER_M: f32 = 1.7;
    let room = &home.rooms[n];
    let boxes: Vec<[Vec3; 2]> = (furniture.pieces.iter())
        .filter(|(room, piece, _)| *room == n && piece.spot() != Spot::Ceiling)
        .map(|(_, _, patches)| {
            let points = patches.iter().flat_map(|p| p.at);
            let ends = [Vec3::INFINITY, Vec3::NEG_INFINITY];
            points.fold(ends, |[lo, hi], p| [lo.min(p), hi.max(p)])
        })
        .collect();
    // Each piece's middle and its size, as it stands in the room.
    let of = |[lo, hi]: &[Vec3; 2]| (((*lo + *hi) / 2.0).xz(), lo.distance(*hi));
    let pieces: Vec<(Vec2, f32)> = boxes.iter().map(of).collect();
    let all: f32 = pieces.iter().map(|p| p.1).sum();
    let heart = pieces.iter().map(|p| p.0 * p.1).sum::<Vec2>() / all.max(1e-3);
    let bounds = room.bounds().grown(-0.35);
    let seen = |corner: Vec2| -> f32 {
        let ahead = (heart - corner).normalize_or_zero();
        let of = |&(at, size): &(Vec2, f32)| {
            let way = at - corner;
            let shown = way.normalize_or_zero().dot(ahead) > 0.8 && way.length() > 1.0;
            if shown { size } else { 0.0 }
        };
        pieces.iter().map(of).sum::<f32>()
    };
    let corners = [
        bounds.lo,
        Vec2::new(bounds.hi.x, bounds.lo.y),
        bounds.hi,
        Vec2::new(bounds.lo.x, bounds.hi.y),
    ];
    let across = bounds.size().length();
    // Where it hovers, and a place ahead of it.
    let stand = |corner: Vec2| {
        let ahead = (heart - corner).normalize_or_zero();
        let at = corner + ahead * FROM_CORNER_M.min(0.42 * across);
        let up = room.y[0] + (0.62 * (room.over(at) - room.y[0])).min(1.6);
        let to = at + ahead;
        let view = [Vec3::new(at.x, up, at.y), Vec3::new(to.x, up - 0.4, to.y)];
        (seen(corner), view)
    };
    let clear = |(_, [eye, _]): &(f32, [Vec3; 2])| {
        let held = |[lo, hi]: &[Vec3; 2]| eye.cmpgt(*lo - 0.1).all() && eye.cmplt(*hi + 0.1).all();
        let mut stairs = home.stairs.iter().map(|s| s.rect.grown(0.2));
        !boxes.iter().any(held) && !stairs.any(|s| s.holds(eye.xz())) && bounds.holds(eye.xz())
    };
    let views = corners.into_iter().map(stand).filter(clear);
    let (_, view) = views.max_by(|a, b| a.0.total_cmp(&b.0))?;
    (all > 0.0).then_some(view)
}

/// Where in `room` a fly sees `one` best from, and what it looks at.
fn sight(room: &Room, one: &Person) -> [Vec3; 2] {
    let (from, to) = one.views();
    let bounds = room.bounds().grown(-0.3);
    let within = |eye: &Vec3| {
        let flat = eye.xz().clamp(bounds.lo, bounds.hi);
        let high = eye.y.min(room.over(flat) - 0.25);
        Vec3::new(flat.x, high.max(room.y[0] + 0.3), flat.y)
    };
    let moved = |eye: &Vec3| eye.distance(within(eye));
    let best = from.iter().copied().reduce(|a, b| {
        let better = moved(&b) + 0.1 < moved(&a);
        if better { b } else { a }
    });
    [within(&best.unwrap_or(to)), to]
}

/// The colour attribute's and the surfaces' patches as a mesh.
pub(crate) fn mesh<'a>(patches: impl Iterator<Item = (&'a Patch, [Lit; 4])>) -> Mesh {
    let (mut at, mut normal, mut uv, mut colour) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut indices: Vec<u32> = Vec::new();
    for (p, c) in patches {
        let base = at.len() as u32;
        at.extend(p.at.map(|v| v.to_array()));
        normal.extend(p.normal.map(|v| v.to_array()));
        uv.extend(p.uv.map(|v| v.to_array()));
        colour.extend(c);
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
pub(crate) fn meshes(all: &[(Patch, [Lit; 4])]) -> Vec<(Surface, Mesh)> {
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
    let mut all: Vec<(Patch, [Lit; 4])> = Vec::new();
    let mut outer_patches: Vec<Patch> = Vec::new();
    let mut inner = Vec::new();
    let (mut rooms, mut mirrors, mut ways) = (Vec::new(), Vec::new(), Vec::new());
    let (mut fittings, mut views) = (Vec::new(), Vec::new());
    let (mut people, mut sights, mut flames) = (Vec::new(), Vec::new(), Vec::new());
    for home in &house.homes {
        let style = style(place, home.seed);
        let mut furniture = furnish(home, &style);
        for (n, mut one, shape) in household(home, &mut furniture, &style, hour.night) {
            let chest = one.at * (one.hips + one.head.neck * 0.8);
            let light = light::round(home, &furniture, (n, chest), hour.night);
            one.light = light.map(|c| c * hour.gain);
            inner.push(one.solid);
            sights.push(sight(&home.rooms[n], &one));
            people.push((one, shape));
        }
        let patches = patches(home, &furniture, &style);
        let lit = light(home, &furniture, &patches, hour.night, hour.gain);
        all.extend(patches.into_iter().map(|p| p.1).zip(lit));
        views.extend((home.rooms.iter().enumerate()).filter_map(|(n, r)| {
            let view = view(home, n, &furniture)?;
            Some((r.role, view))
        }));
        inner.extend(solids::inner(home, &house.shell));
        inner.extend(furniture.solids);
        flames.extend(furniture.flames);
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
        fittings.extend(furniture.fittings.iter().map(|(n, piece, s)| {
            // How far before it, how high, and what is looked at, from the middle of its foot.
            let (far, up, to) = match piece {
                Piece::Bathtub => (2.2, 1.5, Vec3::new(0.0, 1.0, 0.35)),
                Piece::Toilet => (1.6, 1.3, Vec3::new(0.0, 0.6, 0.2)),
                Piece::Fireplace | Piece::WoodStove | Piece::GreatStove => {
                    (2.4, 1.25, Vec3::new(0.0, 0.75, 0.3))
                }
                Piece::Television => (1.2, 1.05, Vec3::new(0.0, 0.75, 0.3)),
                _ => (1.5, 1.4, Vec3::new(0.0, 0.2, 0.0)),
            };
            let room = &home.rooms[*n];
            let bounds = room.bounds().grown(-0.3);
            let eye = s.place(Vec3::new(0.5, 0.0, far)).xz();
            let eye = eye.clamp(bounds.lo, bounds.hi);
            let eye = Vec3::new(eye.x, room.y[0] + up, eye.y);
            (*piece, [eye, s.place(to)])
        }));
        outer_patches.extend(outside(home, &style));
        ways.extend(home.ways.iter().copied());
    }
    let own = |p: &Patch| [steady(p.colour); 4];
    Some(Inside {
        cut: cut(site.mesh, site.scale, &house.holes, &lived_in(&house)),
        meshes: meshes(&all),
        flames,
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
        fittings,
        views,
        people,
        sights,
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
