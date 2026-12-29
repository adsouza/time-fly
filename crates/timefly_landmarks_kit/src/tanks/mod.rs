//! Tanks, on a training ground or on a museum's floor: a hull and a turret lofted from the
//! tables in [`art`], and the running gear of [`gear`], which rolls.
//!
//! A tank stands on its tracks at `y = 0` with its front along `+x` and its left side along `-z`,
//! about the middle of its tracks on the ground. Sizes are the published ones; the shapes between
//! them are read off photographs.
pub(crate) mod art;
mod camouflage;
pub mod gear;

pub use camouflage::camouflaged;

use crate::castles::Colour;
use crate::models::Model;
use crate::parts::{face, wire};
use crate::prelude::*;
use art::{Art, Bit, Shell};
use timefly_core::transport::tanks::Tank;

/// The hull's paint, which its camouflage goes over.
#[derive(Clone, Copy)]
pub struct Tint(pub Colour);

const DARK: Colour = [44, 45, 42];
const GLASS: Colour = [52, 66, 72];
const LAMP: Colour = [226, 222, 200];

/// A tank without its running gear.
pub fn body(class: Tank, skin: Colour) -> Model {
    let art = art::of(class);
    let mut d = Draw {
        m: Model::default(),
        skin,
    };
    d.loft(art.tub);
    d.loft(art.hull);
    for shell in art.turret {
        d.shell(shell);
    }
    d.gun(art);
    for bit in art.bits {
        d.bit(bit);
    }
    d.fittings(art);
    d.m
}

/// The running gear of both sides at `step` of [`gear::STEPS`].
pub fn running(class: Tank, skin: Colour, side: f32, step: usize) -> Model {
    let mut m = Model::default();
    let out = class.frame().gauge as f32 / 2.;
    art::of(class)
        .gear
        .draw(&mut m, Tint(skin), side, out, step);
    m
}

/// How far (m) this side's track runs until its gear looks the same again.
pub fn period_m(class: Tank) -> f32 {
    art::of(class).gear.period_m()
}

/// The tank standing still, whole.
pub fn parked(class: Tank, skin: Colour) -> Model {
    let mut m = body(class, skin);
    for side in [1., -1.] {
        m.extend(running(class, skin, side, 0));
    }
    m
}

struct Draw {
    m: Model,
    skin: Colour,
}

impl Draw {
    /// A closed body through sections from the front back: `[ahead, bottom, top, half-width]`.
    fn loft(&mut self, sections: &[[f32; 4]]) {
        let ring = |[x, low, high, half]: [f32; 4]| {
            [(low, half), (high, half), (high, -half), (low, -half)]
                .map(|(y, z)| Vec3::new(x, y, z))
        };
        let b = self.m.part(self.skin);
        for pair in sections.windows(2) {
            let (f, k) = (ring(pair[0]), ring(pair[1]));
            for (i, out) in [Vec3::Z, Vec3::Y, Vec3::NEG_Z, Vec3::NEG_Y]
                .into_iter()
                .enumerate()
            {
                let j = (i + 1) % 4;
                face(b, &[f[i], f[j], k[j], k[i]], out);
            }
        }
        face(b, &ring(sections[0]), Vec3::X);
        face(b, &ring(sections[sections.len() - 1]), Vec3::NEG_X);
        for pair in sections.windows(2) {
            let ([x0, a0, b0, w0], [x1, a1, b1, w1]) = (pair[0], pair[1]);
            let (low, high) = (a0.min(a1), b0.max(b1));
            self.m.collide(
                Vec3::new((x0 + x1) / 2., (low + high) / 2., 0.),
                Vec3::new((x0 - x1).abs().max(0.05), high - low, 2. * w0.max(w1)),
            );
        }
    }

    /// A turret or a cupola: its plan at each of its levels, and a roof.
    fn shell(&mut self, s: &Shell) {
        let at = |[y, scale, back]: [f32; 3]| -> Vec<Vec3> {
            let right = s.plan.iter().map(|&[x, z]| (x, z));
            let left = s.plan.iter().rev().map(|&[x, z]| (x, -z));
            right
                .chain(left)
                .map(|(x, z)| Vec3::new(s.at[0] + x * scale - back, y, s.at[1] + z * scale))
                .collect()
        };
        let middle = Vec3::new(s.at[0], 0., s.at[1]);
        let skin = self.skin;
        let b = if s.cast {
            self.m.round_part(skin)
        } else {
            self.m.part(skin)
        };
        let rings: Vec<_> = s.levels.iter().map(|&l| at(l)).collect();
        for pair in rings.windows(2) {
            for i in 0..pair[0].len() {
                let j = (i + 1) % pair[0].len();
                let corners = [pair[0][i], pair[0][j], pair[1][j], pair[1][i]];
                let out = (corners.iter().sum::<Vec3>() / 4. - middle).with_y(0.);
                // The turret's sides may lean out as well as in.
                let n = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
                face(b, &corners, if n.dot(out) < 0. { -n } else { n });
            }
        }
        let roof = &rings[rings.len() - 1];
        let peak = roof.iter().sum::<Vec3>() / roof.len() as f32;
        for i in 0..roof.len() {
            face(b, &[roof[i], roof[(i + 1) % roof.len()], peak], Vec3::Y);
        }
        for pair in rings.windows(2) {
            let points = || pair.iter().flatten().copied();
            let lo = points().fold(Vec3::MAX, Vec3::min);
            let hi = points().fold(Vec3::MIN, Vec3::max);
            self.m
                .collide((lo + hi) / 2., (hi - lo) * Vec3::new(0.94, 1., 0.94));
        }
    }

    fn gun(&mut self, art: &Art) {
        let g = &art.gun;
        let root = Vec3::new(g.from[0], g.from[1], 0.);
        let muzzle = root + Vec3::X * g.long;
        let at = |t: f32| root.lerp(muzzle, t);
        let b = self.m.round_part(self.skin);
        crate::geometry::taper(b, root, muzzle, 1.35 * g.r, g.r);
        for &[t0, t1, r] in g.sleeves {
            crate::geometry::taper(b, at(t0), at(t1), r, r);
        }
        if let Some([long, wide]) = g.brake {
            let b = self.m.part(DARK);
            let at = muzzle - Vec3::X * long / 2.;
            b.cuboid(at, Vec3::new(long, 1.9 * g.r, wide), Quat::IDENTITY);
        }
        // The bore.
        let bore = self.m.part([18, 18, 18]);
        let (a, c) = (muzzle + Vec3::X * 0.002, muzzle + Vec3::X * 0.004);
        bore.prism(a, c, 0.7 * g.r);
        self.m
            .collide(at(0.5), Vec3::new(g.long, 2.6 * g.r, 2.6 * g.r));
    }

    fn bit(&mut self, bit: &Bit) {
        for &side in if bit.pair { &[1., -1.][..] } else { &[1.] } {
            let place = |[x, y, z]: [f32; 3]| Vec3::new(x, y, z * side);
            let colour = bit.ink.unwrap_or(self.skin);
            match bit.form {
                art::Form::Box { at, size } => {
                    let b = self.m.part(colour);
                    b.cuboid(place(at), Vec3::from(size), Quat::IDENTITY);
                    if size.iter().all(|s| *s > 0.12) {
                        self.m.collide(place(at), Vec3::from(size));
                    }
                }
                art::Form::Tube { ends, r } => {
                    let [a, c] = ends.map(place);
                    crate::geometry::taper(self.m.round_part(colour), a, c, r, r);
                }
                art::Form::Plate(corners) => {
                    let corners = corners.map(place);
                    let n = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
                    let thick = n.normalize() * 0.02;
                    let b = self.m.part(colour);
                    face(b, &corners.map(|p| p + thick), n);
                    face(b, &corners.map(|p| p - thick), -n);
                }
            }
        }
    }

    /// What every tank has: hatches, lamps, the engine deck's grilles, periscopes and aerials.
    fn fittings(&mut self, art: &Art) {
        let f = &art.fit;
        for &[x, z, y, r] in f.hatches {
            let lid = Vec3::new(x, y, z);
            self.m.part(self.skin).prism(lid, lid + Vec3::Y * 0.06, r);
            self.m
                .part(DARK)
                .prism(lid + Vec3::Y * 0.055, lid + Vec3::Y * 0.065, 0.35 * r);
            // Periscopes round its front.
            for k in -1..=1 {
                let way = Vec2::from_angle(k as f32 * 0.6) * (r + 0.09);
                let at = lid + Vec3::new(way.x, 0.05, way.y);
                let turn = Quat::from_rotation_y(-k as f32 * 0.6);
                self.m
                    .part(GLASS)
                    .cuboid(at, Vec3::new(0.05, 0.1, 0.18), turn);
            }
        }
        for side in [1., -1.] {
            let [x, y, z] = f.lamps;
            let at = Vec3::new(x, y, z * side);
            self.m.part(DARK).prism(at - Vec3::X * 0.1, at, 0.12);
            self.m.part(LAMP).prism(at, at + Vec3::X * 0.015, 0.09);
        }
        let [x0, x1, y, half] = f.grille;
        let slats = ((x0 - x1) / 0.14) as usize;
        for k in 0..slats {
            let x = x0 - (k as f32 + 0.5) * (x0 - x1) / slats as f32;
            for side in [0.52, -0.52] {
                let at = Vec3::new(x, y + 0.012, side * half);
                let size = Vec3::new(0.06, 0.02, 0.88 * half);
                self.m.part(DARK).cuboid(at, size, Quat::IDENTITY);
            }
        }
        for &[x, y, z, tall] in f.aerials {
            let foot = Vec3::new(x, y, z);
            let b = self.m.part(DARK);
            b.prism(foot, foot + Vec3::Y * 0.12, 0.04);
            // It leans back a little.
            wire(b, foot, foot + Vec3::new(-0.12 * tall, tall, 0.), 0.012);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reach(m: &Model) -> (Vec3, Vec3) {
        (m.triangles().flatten()).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)))
    }

    #[test]
    fn each_tank_has_its_published_size() {
        let mut off = Vec::new();
        for class in Tank::all() {
            let frame = class.frame();
            let (lo, hi) = reach(&parked(class, [90, 90, 70]));
            for (what, drawn, told) in [
                ("length", hi.x - lo.x, frame.length as f32),
                ("width", hi.z - lo.z, frame.width as f32),
                ("height", height(class), frame.height as f32),
            ] {
                if (drawn / told - 1.).abs() > 0.045 {
                    off.push(format!("{class:?}: {what} {drawn}, not {told}"));
                }
            }
            let gear = art::of(class).gear.reach();
            assert!(gear[0].x < -frame.contact as f32 / 2., "{class:?}");
            assert!(gear[1].x > frame.contact as f32 / 2., "{class:?}");
        }
        assert!(off.is_empty(), "{off:#?}");
    }

    /// The top of the turret's last shell, which the published heights are measured to.
    fn height(class: Tank) -> f32 {
        let turret = art::of(class).turret;
        (turret.iter().flat_map(|s| s.levels))
            .map(|l| l[0])
            .fold(0., f32::max)
    }

    #[test]
    fn the_hull_clears_the_ground_and_the_tracks_carry_it() {
        for class in Tank::all() {
            let (lo, _) = reach(&body(class, [90, 90, 70]));
            assert!((0.15..0.65).contains(&lo.y), "{class:?}: {}", lo.y);
            for side in [1., -1.] {
                let (lo, hi) = reach(&running(class, [90, 90, 70], side, 3));
                assert!((-0.03..0.01).contains(&lo.y), "{class:?}: {}", lo.y);
                assert!(lo.z * side > 0. && hi.z * side > 0., "{class:?}");
            }
        }
    }

    #[test]
    fn a_tank_is_light_enough_to_drive_in_a_column() {
        for class in Tank::all() {
            let faces = |m: Model| m.triangles().count();
            let (hull, gear) = (
                faces(body(class, [90; 3])),
                faces(running(class, [90; 3], 1., 0)),
            );
            assert!((250..4_000).contains(&hull), "{class:?}: {hull}");
            assert!((800..6_000).contains(&gear), "{class:?}: {gear}");
        }
    }
}
