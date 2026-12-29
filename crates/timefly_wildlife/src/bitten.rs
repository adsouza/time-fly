//! Bites out of a carcass, and the meat in the jaws that took them. The skin round each of a few
//! [`Site`]s is cut from the rest of the model into a patch of its own, and a hole takes its
//! place, wider torn and deeper with each [`LEVELS`]. The shell draws the patch or the hole that
//! [`crate::roam::Figure::eaten`] says.

use super::*;
use std::f32::consts::TAU;

/// How many places there are to feed at, and how many bites deep a hole gets.
pub const SITES: usize = 7;
pub const LEVELS: u8 = 3;
/// How deep the hole of each level is, over how far it reaches from its middle.
const DEEP: [f32; LEVELS as usize + 1] = [0., 0.5, 0.85, 1.15];
const MEAT: [[u8; 3]; LEVELS as usize] = [[122, 42, 36], [104, 32, 30], [84, 24, 25]];
const MORSEL: [u8; 3] = [116, 36, 32];

/// A place to feed at, as its carcass lies (model m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// Where the jaws meet the skin, and the way they come.
    pub at: Vec3,
    pub inward: Vec3,
}

/// The sites of one carcass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sites {
    pub all: [Site; SITES],
    /// How far a hole reaches from its middle.
    pub wide: f32,
}

impl Sites {
    /// Those where the jaws that come along `ways` (from, toward) meet the skin of `model` within
    /// `reach` of where they are aimed.
    pub fn new(model: &Model, ways: [(Vec3, Vec3); SITES], reach: f32) -> Self {
        let all = ways.map(|(aim, inward)| Site {
            at: skin(model, aim, inward, reach),
            inward,
        });
        let apart = (0..SITES)
            .flat_map(|i| (0..i).map(move |j| (i, j)))
            .map(|(i, j)| all[i].at.distance(all[j].at))
            .fold(f32::MAX, f32::min);
        Self {
            all,
            // No two holes meet.
            wide: 0.49 * apart,
        }
    }

    /// How deep a hole of `level` is.
    pub fn deep(&self, level: u8) -> f32 {
        DEEP[level as usize] * self.wide
    }
}

type Corner = ([f32; 3], [f32; 3], [f32; 2], [f32; 2]);

fn corners(mesh: &Mesh) -> Vec<Corner> {
    let threes = |a| mesh.attribute(a).and_then(|v| v.as_float3());
    let twos = |a| match mesh.attribute(a) {
        Some(bevy_mesh::VertexAttributeValues::Float32x2(v)) => Some(v),
        _ => None,
    };
    let Some(at) = threes(Mesh::ATTRIBUTE_POSITION) else {
        return Vec::new();
    };
    let normal = threes(Mesh::ATTRIBUTE_NORMAL);
    let (uv, uv_b) = (twos(Mesh::ATTRIBUTE_UV_0), twos(Mesh::ATTRIBUTE_UV_1));
    (0..at.len())
        .map(|i| {
            (
                at[i],
                normal.map_or([0., 1., 0.], |n| n[i]),
                uv.map_or([0.; 2], |u| u[i]),
                uv_b.map_or([0.; 2], |u| u[i]),
            )
        })
        .collect()
}

fn mesh_of(corners: &[Corner]) -> Mesh {
    fn each<T>(corners: &[Corner], of: fn(&Corner) -> T) -> Vec<T> {
        corners.iter().map(of).collect()
    }
    (Builder::default().smooth_mesh())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, each(corners, |c| c.0))
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, each(corners, |c| c.1))
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, each(corners, |c| c.2))
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, each(corners, |c| c.3))
}

/// Where a line that comes `inward` to `aim` first meets `model`, no farther than `reach` before
/// it.
fn skin(model: &Model, aim: Vec3, inward: Vec3, reach: f32) -> Vec3 {
    let from = aim - inward * reach;
    let mut first = reach;
    for (Painted(mesh, ..), _) in model {
        for t in corners(mesh).as_chunks::<3>().0 {
            let [a, b, c] = [t[0].0, t[1].0, t[2].0].map(Vec3::from);
            // Möller and Trumbore's.
            let (ab, ac) = (b - a, c - a);
            let p = inward.cross(ac);
            let det = ab.dot(p);
            if det.abs() < 1e-9 {
                continue;
            }
            let s = from - a;
            let q = s.cross(ab);
            let (u, v) = (s.dot(p) / det, inward.dot(q) / det);
            let far = ac.dot(q) / det;
            if u >= 0. && v >= 0. && u + v <= 1. && far > 0. {
                first = first.min(far);
            }
        }
    }
    from + inward * first
}

/// The hole at `site`.
struct Hole<'a> {
    site: &'a Site,
    wide: f32,
    seed: f32,
}

impl Hole<'_> {
    /// How far in from the hole's rim `p` is: 0 at the rim and beyond, 1 in the middle.
    fn within(&self, p: Vec3) -> f32 {
        let off = p - self.site.at;
        let depth = off.dot(self.site.inward);
        let aside = off - self.site.inward * depth;
        let side = self.site.inward.any_orthonormal_vector();
        let angle = aside
            .dot(self.site.inward.cross(side))
            .atan2(aside.dot(side));
        // It is torn, not round.
        let ragged = 0.86
            + 0.09 * (3. * angle + self.seed).sin()
            + 0.05 * (5. * angle + 2.3 * self.seed).sin();
        let far = (aside.length_squared() + (0.6 * depth).powi(2)).sqrt();
        (1. - (far / (ragged * self.wide)).powi(2)).max(0.)
    }

    /// Whether the line from `a` to `b` is too long for one that may cross the hole.
    fn splits(&self, a: Vec3, b: Vec3) -> bool {
        let long = a.distance(b);
        let t = ((self.site.at - a).dot(b - a) / (long * long).max(1e-9)).clamp(0., 1.);
        long > 0.3 * self.wide && a.lerp(b, t).distance(self.site.at) < 1.7 * self.wide
    }
}

/// `t` cut small enough near `holes`, its neighbours cutting the sides they share alike.
fn cut(t: [Corner; 3], holes: &[Hole], out: &mut Vec<[Corner; 3]>) {
    let at = |c: &Corner| Vec3::from(c.0);
    let splits = |a: &Corner, b: &Corner| holes.iter().any(|h| h.splits(at(a), at(b)));
    let half = |a: &Corner, b: &Corner| -> Corner {
        let three = |a: [f32; 3], b: [f32; 3]| std::array::from_fn(|i| 0.5 * (a[i] + b[i]));
        let two = |a: [f32; 2], b: [f32; 2]| std::array::from_fn(|i| 0.5 * (a[i] + b[i]));
        (
            three(a.0, b.0),
            Vec3::from(three(a.1, b.1)).normalize_or(Vec3::Y).into(),
            two(a.2, b.2),
            two(a.3, b.3),
        )
    };
    // The longest of the sides that need it is halved, and then the two pieces are seen to.
    let longest = (0..3)
        .filter(|&i| splits(&t[i], &t[(i + 1) % 3]))
        .max_by(|&i, &j| {
            let long = |i: usize| at(&t[i]).distance_squared(at(&t[(i + 1) % 3]));
            long(i).total_cmp(&long(j))
        });
    let Some(i) = longest else {
        out.push(t);
        return;
    };
    let [a, b, c] = [t[i], t[(i + 1) % 3], t[(i + 2) % 3]];
    let m = half(&a, &b);
    cut([a, m, c], holes, out);
    cut([m, b, c], holes, out);
}

/// `model` with the skin round each of its `sites` in a patch of its own and the holes that take
/// its place, all about `inside`, a point deep in the body.
pub fn carved(model: Model, sites: &Sites, inside: Vec3) -> Model {
    let holes: Vec<Hole> = (sites.all.iter().enumerate())
        .map(|(i, site)| Hole {
            site,
            wide: sites.wide,
            seed: 1.7 * i as f32,
        })
        .collect();
    let mut out = Model::new();
    let mut torn: [Vec<[Vec3; 3]>; SITES] = Default::default();
    for (Painted(mesh, colour, coat), motion) in model {
        let mut pieces = Vec::new();
        for t in corners(&mesh).as_chunks::<3>().0 {
            cut(*t, &holes, &mut pieces);
        }
        let mut rest = Vec::new();
        let mut patches: [Vec<Corner>; SITES] = Default::default();
        for t in pieces {
            let at = t.map(|c| Vec3::from(c.0));
            match holes
                .iter()
                .position(|h| at.iter().any(|p| h.within(*p) > 0.))
            {
                Some(i) => {
                    patches[i].extend(t);
                    torn[i].push(at);
                }
                None => rest.extend(t),
            }
        }
        if !rest.is_empty() {
            out.push((Painted(mesh_of(&rest), colour, coat), motion));
        }
        for (i, patch) in patches.iter().enumerate().filter(|(_, p)| !p.is_empty()) {
            let whole = Motion::Bitten(i as u8, 0, inside);
            out.push((Painted(mesh_of(patch), colour, coat), whole));
        }
    }
    for (i, (hole, torn)) in holes.iter().zip(&torn).enumerate() {
        for level in 1..=LEVELS {
            let deep = sites.deep(level);
            let sunk = |p: Vec3| {
                // Steep at the rim and uneven at the bottom.
                let rough = 1. + 0.16 * (9. * (p.x + 2. * p.y - p.z) / hole.wide).sin();
                p + hole.site.inward * deep * hole.within(p).powf(0.55) * rough
            };
            let mut flesh = Vec::new();
            for t in torn {
                let at = t.map(sunk);
                let normal = (at[1] - at[0]).cross(at[2] - at[0]).normalize_or(Vec3::Y);
                flesh.extend(at.map(|p| (p.into(), normal.into(), [p.x, p.y], [p.z, 0.])));
            }
            let [r, g, b] = MEAT[level as usize - 1];
            out.push((
                Painted(
                    mesh_of(&flesh),
                    Color::srgb_u8(r, g, b),
                    coat::Coat::default(),
                ),
                Motion::Bitten(i as u8, level, inside),
            ));
        }
    }
    out
}

/// How wide the jaws are held on a piece of meat, over how wide they gape.
pub const HOLD: f32 = 0.42;

/// Where the front teeth of `model` meet on what they hold (model m); `None` for one whose jaw
/// doesn't open.
pub fn grip(model: &Model) -> Option<Vec3> {
    let (hinge, angle) = model.iter().find_map(|(_, m)| match *m {
        Motion::Jaw(hinge, angle) => Some((hinge, angle)),
        _ => None,
    })?;
    // The top of the jaw's front end.
    let tip = (model.iter())
        .filter(|(_, m)| matches!(m, Motion::Jaw(..)))
        .filter_map(|(Painted(mesh, ..), _)| mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3())
        .flatten()
        .map(|p| Vec3::from(*p))
        .max_by(|a, b| a.x.total_cmp(&b.x))?;
    let half = Quat::from_rotation_z(-0.5 * HOLD * angle);
    let along = Vec3::new(tip.x - hinge.x, tip.y - hinge.y, 0.);
    Some(hinge + half * along)
}

/// `model` with a piece of meat between its front teeth, drawn while it holds one.
pub fn with_morsel(mut model: Model) -> Model {
    let hinge = model.iter().find_map(|(_, m)| match *m {
        Motion::Jaw(hinge, _) => Some(hinge),
        _ => None,
    });
    let (Some(hinge), Some(grip)) = (hinge, grip(&model)) else {
        return model;
    };
    let long = hinge.distance(grip);
    let at = hinge.lerp(grip, 0.8);
    let mut meat = Builder::default();
    for i in 0..5 {
        let turn = TAU * i as f32 / 5.;
        let off = Vec3::new(0.5 * turn.sin(), -0.12 + 0.3 * turn.cos(), 0.7 * turn.cos());
        let size = Vec3::new(0.2, 0.15, 0.17) * (1. + 0.25 * (2.6 * i as f32).sin());
        oval(&mut meat, at + off * 0.17 * long, size * long);
    }
    model.push((painted(meat, MORSEL), Motion::Morsel(at)));
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carcass::Kill;

    fn volume(corners: &[Corner]) -> f32 {
        let of = |t: &[Corner]| {
            let [a, b, c] = [t[0].0, t[1].0, t[2].0].map(Vec3::from);
            a.dot(b.cross(c)) / 6.
        };
        corners.as_chunks::<3>().0.iter().map(|t| of(t)).sum()
    }

    #[test]
    fn holes_take_the_place_of_the_skin_and_get_deeper() {
        for kill in Kill::ALL {
            let model = kill.model();
            let sites = kill.sites();
            for (i, site) in sites.all.iter().enumerate() {
                let part = |level: u8| {
                    let of = (model.iter())
                        .filter(|(_, m)| {
                            matches!(m, Motion::Bitten(s, l, _)
                                if (*s as usize, *l) == (i, level))
                        })
                        .flat_map(|(Painted(mesh, ..), _)| corners(mesh));
                    of.collect::<Vec<_>>()
                };
                let whole = part(0);
                assert!(!whole.is_empty(), "{kill:?} {i}");
                let mut had = volume(&whole);
                for level in 1..=LEVELS {
                    let hole = part(level);
                    assert_eq!(hole.len(), whole.len(), "{kill:?} {i}");
                    // The rim stays where it was, so there is no gap.
                    let hold = Hole {
                        site,
                        wide: sites.wide,
                        seed: 1.7 * i as f32,
                    };
                    for (a, b) in whole.iter().zip(&hole) {
                        let (a, b) = (Vec3::from(a.0), Vec3::from(b.0));
                        assert!(a.distance(b) < 1e-5 || hold.within(a) > 0.);
                    }
                    let left = volume(&hole);
                    assert!(left < had, "{kill:?} {i} {level}: {left} of {had}");
                    had = left;
                }
            }
        }
    }
}
