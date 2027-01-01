//! Kids riding kick scooters on sidewalks ([`timefly_core::transport::scooters`] has where they
//! ride): classic steel-and-wood scooters from 1920 and folding aluminium ones from 2000, ridden by
//! children ([`dress`]) whose free leg kicks and glides while both wheels spin.
//!
//! A rider heads `+x`, their right is `+z`, and the scooter wheels sit on `y = 0` with the deck
//! centred over the origin. All riders come from [`SCOOTERS`] shared designs so meshes are reused.
use bevy_math::{Isometry3d, Quat, Vec3};
use bevy_mesh::Mesh;
use timefly_core::deep_time::CalendarYear;
use timefly_people::figure::{ARM_M, BONES, Bone, LEG_M, flat_shoe, leg, leg_bone, reach, trunk};
use timefly_people::shape::Torso;
use timefly_people::{Head, Layers, Look, Rgb, roll};

use crate::buses::Locals;
use crate::buses::beasts::rolled;
use crate::street_detail::bicycles::{BLACK_SEAT, BLACK_STEEL, CHROME, Parts, TYRE, circle, tube};

mod dress;

/// How many distinct kid-on-scooter designs exist per locality and era.
pub const SCOOTERS: u32 = 20;
/// From this year on, most scooters are folding aluminium ones rather than classic steel-and-wood.
const ALUMINIUM_FROM_CE: CalendarYear = CalendarYear(2000);
/// Child scale relative to an adult, and head scale relative to an adult's.
const CHILD: f32 = 0.72;
const CHILD_HEAD: f32 = 0.80;

/// From hips to neck base (m), half hip-joint spacing, sole depth, and toe-to-ankle distance of the
/// adult reference figure (`timefly_people::figure`).
const TRUNK_M: f32 = 0.51;
const HIP_M: f32 = 0.088;
const SOLE_M: f32 = 0.071;
const TOE_M: f32 = 0.145;
/// Distance (m) travelled per full two-kicks-then-glide cycle.
const CYCLE_M: f64 = 5.4;
/// Minimum and maximum forward trunk lean (radians).
const LEAN: [f32; 2] = [0.10, 0.45];
/// Fraction of arm length targeted when solving lean.
const REACH: f32 = 0.90;

const CLASSIC_PAINT: [Rgb; 6] = [
    [196, 44, 40],
    [42, 92, 168],
    [52, 134, 72],
    [224, 178, 44],
    [214, 112, 42],
    [122, 62, 136],
];
const WOOD_DECK: Rgb = [166, 126, 78];
const ALUMINIUM: Rgb = [194, 198, 204];
const GRIP_TAPE: Rgb = [42, 44, 48];
const WHEEL_ACCENT: [Rgb; 6] = [
    [232, 62, 56],
    [46, 158, 224],
    [68, 196, 98],
    [244, 196, 42],
    [234, 98, 162],
    [166, 86, 224],
];

/// Kick-scooter design era.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum ScooterKind {
    /// Painted steel frame, wooden deck, larger rubber tyres (1920–1999 and occasional modern).
    Classic,
    /// Slim anodized aluminium deck, grip tape, rear fender brake, small polyurethane wheels (2000+).
    Folding,
}

#[derive(Copy, Clone, Debug)]
struct Spec {
    axles: [f32; 2],
    radii: [f32; 2],
    tyre: f32,
    deck_y: f32,
    deck_thick: f32,
    deck_len: f32,
    deck_w: f32,
    bar_half: f32,
}

impl ScooterKind {
    fn spec(self) -> Spec {
        match self {
            ScooterKind::Classic => Spec {
                axles: [-0.32, 0.33],
                radii: [0.090, 0.090],
                tyre: 0.018,
                deck_y: 0.095,
                deck_thick: 0.024,
                deck_len: 0.44,
                deck_w: 0.125,
                bar_half: 0.18,
            },
            ScooterKind::Folding => Spec {
                axles: [-0.27, 0.29],
                radii: [0.055, 0.055],
                tyre: 0.014,
                deck_y: 0.075,
                deck_thick: 0.016,
                deck_len: 0.40,
                deck_w: 0.105,
                bar_half: 0.165,
            },
        }
    }
}

/// A child on a kick scooter: one of [`SCOOTERS`].
#[derive(Clone, Debug)]
pub struct Kid {
    pub look: Look,
    pub kind: ScooterKind,
    seed: u64,
    locals: Locals,
    /// `-1.0` for left kicking leg, `+1.0` for right kicking leg.
    kick_side: f32,
    bars_y: f32,
    hips: Vec3,
    lean: f32,
}

/// Reusable meshes for one kid-on-scooter design; [`Posed`] places the moving parts.
#[derive(Clone, Debug)]
pub struct Shape<M = Mesh> {
    /// Scooter frame/deck/bars, standing leg and shoe, trunk and both arms.
    pub still: M,
    /// Rear then front wheel, centred on their hubs.
    pub wheels: [M; 2],
    /// Upper and lower kicking leg bones (along `+x` from their joints).
    pub legs: [M; 2],
    /// Kicking shoe, centred on its ankle.
    pub shoe: M,
    /// Head turning on its neck toward the fly.
    pub head: Head,
}

impl<M> Shape<M> {
    pub fn map<N>(self, mut each: impl FnMut(M) -> N) -> Shape<N> {
        Shape {
            still: each(self.still),
            wheels: self.wheels.map(&mut each),
            legs: self.legs.map(&mut each),
            shoe: each(self.shoe),
            head: self.head,
        }
    }
}

/// Moving transforms for one frame of a kid riding a scooter.
#[derive(Clone, Copy, Debug)]
pub struct Posed {
    pub wheels: [Isometry3d; 2],
    pub legs: [(Isometry3d, f32); 2],
    pub shoe: Isometry3d,
}

impl Kid {
    /// Builds the `k`th kid design among `locals`.
    pub fn new(k: u32, locals: &Locals) -> Kid {
        let seed = 0x5c00_0000 + (u64::from(k % SCOOTERS) << 4) + (locals.year.0 as u64 & 0xff);
        let kind = if locals.year >= ALUMINIUM_FROM_CE && roll(seed, 51) >= 0.15 {
            ScooterKind::Folding
        } else {
            ScooterKind::Classic
        };
        let look = Look::child(seed, locals.folk());
        let kick_side = if roll(seed, 52) < 0.5 { -1.0 } else { 1.0 };
        let mut kid = Kid {
            look,
            kind,
            seed,
            locals: *locals,
            kick_side,
            bars_y: 0.76,
            hips: Vec3::ZERO,
            lean: LEAN[0],
        };
        kid.stand();
        kid
    }

    fn size(&self) -> f32 {
        CHILD * self.look.tall()
    }

    fn spec(&self) -> Spec {
        self.kind.spec()
    }

    fn stand(&mut self) {
        let size = self.size();
        self.hips = Vec3::new(-0.07, SOLE_M * size + LEG_M * size * 0.89, 0.0);
        self.bars_y = (self.hips.y + 0.33 * size).clamp(0.64, 0.86);
        self.lean = LEAN[0];
        for _ in 0..40 {
            let far = self.torso().shoulder(1.0).distance(self.grip(1.0));
            if far <= ARM_M * size * REACH || self.lean >= LEAN[1] {
                break;
            }
            self.lean += 0.02;
        }
    }

    fn hip(&self, side: f32) -> Vec3 {
        self.hips + Vec3::Z * (side * HIP_M * self.size())
    }

    fn grip(&self, side: f32) -> Vec3 {
        let s = self.spec();
        Vec3::new(s.axles[1] - 0.08, self.bars_y, side * s.bar_half * 0.72)
    }

    fn torso(&self) -> Torso {
        let (ahead, up) = self.lean.sin_cos();
        let neck = self.hips + Vec3::new(ahead, up, 0.0) * (TRUNK_M * self.size());
        Torso::new(self.hips, neck, self.size(), self.look.build)
    }

    fn dressed(&self) -> dress::Dressed {
        dress::Rider { seed: self.seed }.dressed(&self.locals)
    }

    fn kick_shoe(&self, ridden_m: f64, speed: f64) -> Isometry3d {
        let size = self.size();
        let sole = SOLE_M * size;
        let deck_y = self.spec().deck_y;
        let out_z = self.kick_side * 0.115;
        let deck_z = self.kick_side * 0.095;
        let (x, y, z, pitch) = if speed < 0.25 {
            (-0.02, sole, out_z, 0.0)
        } else {
            let phase = (ridden_m.rem_euclid(CYCLE_M) / CYCLE_M) as f32;
            let smooth = |t: f32| {
                let c = t.clamp(0.0, 1.0);
                c * c * (3.0 - 2.0 * c)
            };
            if phase < 0.56 {
                let u = ((phase % 0.28) / 0.28).clamp(0.0, 1.0);
                if u < 0.25 {
                    let t = smooth(u / 0.25);
                    let x = (-0.08 + 0.20 * t) * size;
                    let y = (deck_y + sole + 0.03) * (1.0 - t) + sole * t;
                    (x, y, out_z, 0.0)
                } else if u < 0.65 {
                    let t = (u - 0.25) / 0.40;
                    let x = (0.12 - 0.34 * t) * size;
                    let pitch = 0.35 * smooth((t - 0.55) / 0.45);
                    let y = (TOE_M * pitch.sin() + SOLE_M * pitch.cos()) * size;
                    (x, y, out_z, pitch)
                } else {
                    let t = smooth((u - 0.65) / 0.35);
                    let lift = (t * std::f32::consts::PI).sin();
                    let pitch = 0.35 * (1.0 - t);
                    let base_y = (TOE_M * pitch.sin() + SOLE_M * pitch.cos()) * size;
                    let end_y = deck_y + sole + 0.03;
                    let x = (-0.22 + 0.14 * t) * size;
                    let y = base_y * (1.0 - t) + end_y * t + 0.04 * lift;
                    (x, y, out_z, pitch)
                }
            } else {
                let u = (phase - 0.56) / 0.44;
                let blend = if u < 0.18 {
                    smooth(u / 0.18)
                } else if u > 0.78 {
                    smooth((1.0 - u) / 0.22)
                } else {
                    1.0
                };
                let x = (-0.08 * size) * (1.0 - blend) + (-0.14) * blend;
                let y = (deck_y + sole + 0.03) * (1.0 - blend) + (deck_y + sole + 0.02) * blend;
                let z = out_z * (1.0 - blend) + deck_z * blend;
                (x, y, z, 0.0)
            }
        };
        Isometry3d::new(Vec3::new(x, y, z), Quat::from_rotation_z(-pitch))
    }

    /// Computes moving wheel and kicking-leg transforms at `ridden_m` and `speed` (m/s).
    pub fn pose(&self, ridden_m: f64, speed: f64) -> Posed {
        let s = self.spec();
        let shoe = self.kick_shoe(ridden_m, speed);
        let knee_way = Vec3::new(1.0, 0.2, 0.08 * self.kick_side);
        let leg_ik = timefly_people::figure::Elbow::knee(
            self.hip(self.kick_side),
            shoe.translation.into(),
            knee_way,
            self.size(),
        );
        let wheels = [0, 1].map(|i| {
            let roll = rolled(s.radii[i], ridden_m);
            Isometry3d::new(
                Vec3::new(s.axles[i], s.radii[i], 0.0),
                Quat::from_rotation_z(roll),
            )
        });
        Posed {
            wheels,
            legs: BONES.map(|b: Bone| leg_ik.place(b)),
            shoe,
        }
    }

    /// Generates all static and animated meshes for this kid-on-scooter design.
    pub fn shape(&self) -> Shape {
        let (size, torso) = (self.size(), self.torso());
        let dress::Dressed { clothes, worn } = self.dressed();
        let dressed = (&clothes, self.look.skin());
        let s = self.spec();
        let accent = dress::pick(self.seed, 53, &WHEEL_ACCENT);
        let paint = match self.kind {
            ScooterKind::Classic => dress::pick(self.seed, 54, &CLASSIC_PAINT),
            ScooterKind::Folding => accent,
        };
        let mut scooter = Parts::default();
        self.build_scooter_frame(&mut scooter, &s, paint);
        let wheel_parts = [0, 1].map(|_| build_wheel(&s, accent, self.kind));
        let stand_side = -self.kick_side;
        let stand_ankle = Vec3::new(0.03, s.deck_y + SOLE_M * size, stand_side * 0.02);
        let stand_knee = Vec3::new(1.0, 0.2, 0.08 * stand_side);
        let drawn = |draw: &dyn Fn(&mut Layers)| {
            let mut l = Layers::default();
            draw(&mut l);
            l.mesh()
        };
        Shape {
            still: drawn(&|l| {
                scooter.on(l);
                trunk(l, &torso, &clothes);
                leg(
                    l,
                    self.hip(stand_side),
                    stand_ankle,
                    stand_knee,
                    size,
                    dressed,
                );
                for side in [-1.0, 1.0] {
                    reach(l, (&torso, side), self.grip(side), size, dressed);
                }
            }),
            wheels: wheel_parts.map(|parts| drawn(&|l| parts.on(l))),
            legs: BONES.map(|half| drawn(&|l| leg_bone(l, half, size, dressed))),
            shoe: drawn(&|l| flat_shoe(l, size, clothes.shoes, [226, 226, 222])),
            head: Head {
                size: CHILD_HEAD,
                ..Head::new(self.look, worn, torso.neck, self.seed)
            },
        }
    }

    fn build_scooter_frame(&self, parts: &mut Parts, s: &Spec, paint: Rgb) {
        let deck_centre = Vec3::new(0.0, s.deck_y - s.deck_thick * 0.5, 0.0);
        let (frame_col, deck_col) = match self.kind {
            ScooterKind::Classic => (paint, WOOD_DECK),
            ScooterKind::Folding => (ALUMINIUM, GRIP_TAPE),
        };
        parts.of(deck_col).cuboid(
            deck_centre,
            Vec3::new(s.deck_len, s.deck_thick, s.deck_w),
            Quat::IDENTITY,
        );
        // Rear fork / fender brake.
        let back_hub = Vec3::new(s.axles[0], s.radii[0], 0.0);
        for z in [-0.032, 0.032] {
            let rear_deck = Vec3::new(-s.deck_len * 0.45, deck_centre.y, z);
            tube(
                parts.of(frame_col),
                &[rear_deck, back_hub + Vec3::Z * z * 0.7],
                0.008,
            );
        }
        if self.kind == ScooterKind::Folding {
            let brake = Vec3::new(s.axles[0] + 0.02, s.radii[0] * 2.0 + 0.015, 0.0);
            parts.of(paint).cuboid(
                brake,
                Vec3::new(0.11, 0.016, 0.048),
                Quat::from_rotation_z(-0.28),
            );
        }
        // Steering head tube, front fork, stem and handlebars.
        let front_hub = Vec3::new(s.axles[1], s.radii[1], 0.0);
        let head_foot = Vec3::new(s.axles[1] - 0.03, s.deck_y + 0.02, 0.0);
        let deck_front = Vec3::new(s.deck_len * 0.46, deck_centre.y, 0.0);
        tube(parts.of(frame_col), &[deck_front, head_foot], 0.015);
        for z in [-0.028, 0.028] {
            tube(
                parts.of(frame_col),
                &[head_foot + Vec3::Z * z * 0.5, front_hub + Vec3::Z * z * 0.7],
                0.008,
            );
        }
        let stem_top = Vec3::new(s.axles[1] - 0.08, self.bars_y, 0.0);
        let stem_col = match self.kind {
            ScooterKind::Classic => paint,
            ScooterKind::Folding => CHROME,
        };
        tube(parts.of(stem_col), &[head_foot, stem_top], 0.012);
        tube(
            parts.of(stem_col),
            &[
                stem_top - Vec3::Z * s.bar_half,
                stem_top + Vec3::Z * s.bar_half,
            ],
            0.010,
        );
        let grip_col = match self.kind {
            ScooterKind::Classic => BLACK_SEAT,
            ScooterKind::Folding => paint,
        };
        for side in [-1.0, 1.0] {
            let inner = stem_top + Vec3::Z * (side * s.bar_half * 0.55);
            let outer = stem_top + Vec3::Z * (side * s.bar_half * 1.02);
            tube(parts.of(grip_col), &[inner, outer], 0.016);
        }
        // Subtle head clamp / bell on classic scooters.
        if self.kind == ScooterKind::Classic {
            parts
                .of(BLACK_STEEL)
                .cuboid(head_foot, Vec3::splat(0.036), Quat::IDENTITY);
        }
    }
}

fn build_wheel(s: &Spec, accent: Rgb, kind: ScooterKind) -> Parts {
    let mut parts = Parts::default();
    let tyre_col = match kind {
        ScooterKind::Classic => TYRE,
        ScooterKind::Folding => accent,
    };
    let hub_col = match kind {
        ScooterKind::Classic => CHROME,
        ScooterKind::Folding => BLACK_STEEL,
    };
    tube(
        parts.of(tyre_col),
        &circle(Vec3::ZERO, (s.radii[0] - s.tyre).max(0.01), 12),
        s.tyre * std::f32::consts::SQRT_2,
    );
    let r = (s.radii[0] - s.tyre).max(0.01);
    for i in 0..4 {
        let a = std::f32::consts::TAU * i as f32 / 8.0;
        let v = Vec3::new(a.cos(), a.sin(), 0.0) * r;
        tube(parts.of(hub_col), &[-v, v], 0.004);
    }
    tube(
        parts.of(hub_col),
        &[-Vec3::Z * 0.022, Vec3::Z * 0.022],
        0.016,
    );
    parts
}

#[cfg(test)]
mod tests;
