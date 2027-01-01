//! Adults skateboarding on sidewalks ([`timefly_core::transport::skateboards`] has where they
//! ride): narrow retro cruisers from 1960 and double-kick street decks from 1990, ridden sideways
//! by adults ([`dress`]) who push with their back foot, cruise with both feet planted across the
//! deck, and put a foot down while waiting at intersections.
//!
//! A skater heads `+x`, their right is `+z`, and the wheels stand on `y = 0` with the deck centred
//! over the origin. All skaters reuse [`SKATEBOARDS`] shared designs per locality and era.
use bevy_math::{Isometry3d, Quat, Vec3};
use bevy_mesh::Mesh;
use timefly_core::deep_time::CalendarYear;
use timefly_people::figure::{BONES, Bone, LEG_M, flat_shoe, leg, leg_bone, reach, trunk};
use timefly_people::shape::Torso;
use timefly_people::{Gaze, Head, Layers, Look, Mind, Rgb, roll};

use crate::buses::Locals;
use crate::buses::beasts::rolled;
use crate::street_detail::bicycles::{BLACK_STEEL, CHROME, Parts, tube};

mod dress;

/// How many distinct adult skateboarder designs exist per locality and era.
pub const SKATEBOARDS: u32 = 20;
/// From this year on, most boards are double-kick popsicle street decks rather than cruisers.
const STREET_FROM_CE: CalendarYear = CalendarYear(1990);

/// Reference adult figure dimensions (`timefly_people::figure`).
const TRUNK_M: f32 = 0.51;
const HIP_M: f32 = 0.088;
const SOLE_M: f32 = 0.071;
const TOE_M: f32 = 0.145;
/// Distance (m) travelled per full two-push-then-cruise cycle.
const CYCLE_M: f64 = 7.5;
/// Sideways body turn magnitude (radians, ~54°).
const STANCE_YAW: f32 = 0.95;

/// Skateboard dimensions (m).
const WHEEL_R: f32 = 0.028;
const WHEEL_W: f32 = 0.032;
const AXLES: [f32; 2] = [-0.22, 0.22];
const TRACK_HALF_Z: f32 = 0.088;
const DECK_Y: f32 = 0.095;
const DECK_THICK: f32 = 0.014;

const GRIP_TAPE: Rgb = [36, 38, 42];
const MAPLE_WOOD: Rgb = [196, 162, 114];
const DECK_PAINTS: [Rgb; 7] = [
    [194, 52, 46],
    [46, 116, 178],
    [228, 184, 48],
    [54, 146, 86],
    [138, 68, 168],
    [216, 108, 44],
    [44, 46, 52],
];
const WHEEL_URETHANE: [Rgb; 5] = [
    [232, 228, 214],
    [226, 94, 48],
    [66, 168, 206],
    [228, 198, 56],
    [118, 186, 84],
];

/// Skateboard deck design era.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum BoardKind {
    /// Narrow wooden/painted cruiser with tapered nose and single rear kicktail (1960–1989+).
    Cruiser,
    /// Double-kick popsicle street deck with grip tape and graphic underside (1990+).
    Street,
}

/// An adult riding a skateboard: one of [`SKATEBOARDS`].
#[derive(Clone, Debug)]
pub struct Skater {
    pub look: Look,
    pub kind: BoardKind,
    seed: u64,
    locals: Locals,
    /// `+1.0` for regular stance (left foot forward, torso faces right), `-1.0` for goofy.
    stance: f32,
    hips: Vec3,
    lean: f32,
}

/// Reusable meshes for one skateboarder design; [`Posed`] places the moving parts.
#[derive(Clone, Debug)]
pub struct Shape<M = Mesh> {
    /// Deck, trucks, front leg and shoe, sideways torso and both balance arms.
    pub still: M,
    /// Rear then front wheel axle pairs, each holding both left and right wheels.
    pub wheels: [M; 2],
    /// Upper and lower rear (pushing) leg bones along `+x` from their joints.
    pub legs: [M; 2],
    /// Rear (pushing) shoe centred on its ankle.
    pub shoe: M,
    /// Head turned forward along the sidewalk.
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

/// Moving transforms for one frame of a skateboarder.
#[derive(Clone, Copy, Debug)]
pub struct Posed {
    pub wheels: [Isometry3d; 2],
    pub legs: [(Isometry3d, f32); 2],
    pub shoe: Isometry3d,
}

impl Skater {
    /// Builds the `k`th adult skateboarder design among `locals`.
    pub fn new(k: u32, locals: &Locals) -> Skater {
        let seed = 0x5ca7_e000 + (u64::from(k % SKATEBOARDS) << 4) + (locals.year.0 as u64 & 0xff);
        let kind = if locals.year >= STREET_FROM_CE && roll(seed, 81) >= 0.15 {
            BoardKind::Street
        } else {
            BoardKind::Cruiser
        };
        let look = Look::new(seed, locals.folk());
        let stance = if roll(seed, 82) < 0.5 { 1.0 } else { -1.0 };
        let size = look.tall();
        let hips = Vec3::new(-0.02, SOLE_M * size + LEG_M * size * 0.88, 0.0);
        Skater {
            look,
            kind,
            seed,
            locals: *locals,
            stance,
            hips,
            lean: 0.14,
        }
    }

    fn size(&self) -> f32 {
        self.look.tall()
    }

    fn torso_yaw(&self) -> f32 {
        -self.stance * STANCE_YAW
    }

    fn torso_turn(&self) -> Quat {
        Quat::from_rotation_y(self.torso_yaw())
    }

    fn local_torso(&self) -> Torso {
        let (ahead, up) = self.lean.sin_cos();
        let neck = Vec3::new(ahead, up, 0.0) * (TRUNK_M * self.size());
        Torso::new(Vec3::ZERO, neck, self.size(), self.look.build)
    }

    fn hip(&self, side: f32) -> Vec3 {
        self.hips + self.torso_turn() * Vec3::Z * (side * HIP_M * self.size())
    }

    fn hand_target(&self, side: f32) -> Vec3 {
        let size = self.size();
        let torso = self.local_torso();
        let shoulder = torso.shoulder(side);
        let forward = -self.stance;
        let lead = side == forward;
        let off = if lead {
            Vec3::new(0.14, -0.34, side * 0.24)
        } else {
            Vec3::new(-0.10, -0.36, side * 0.26)
        };
        shoulder + off * size
    }

    fn dressed(&self) -> dress::Dressed {
        dress::Rider { seed: self.seed }.dressed(&self.locals)
    }

    fn push_shoe(&self, ridden_m: f64, speed: f64, waiting: bool) -> Isometry3d {
        let size = self.size();
        let sole = SOLE_M * size;
        let push_side = self.stance;
        let out_z = push_side * 0.165;
        let deck_y = DECK_Y + sole;
        let (x, y, z, pitch, yaw) = if waiting || speed < 0.25 {
            (-0.14 * size, sole, out_z, 0.0, 0.0)
        } else {
            self.cycle_shoe(ridden_m, size, out_z, deck_y)
        };
        Isometry3d::new(
            Vec3::new(x, y, z),
            Quat::from_rotation_y(yaw) * Quat::from_rotation_z(-pitch),
        )
    }

    fn cycle_shoe(
        &self,
        ridden_m: f64,
        size: f32,
        out_z: f32,
        deck_y: f32,
    ) -> (f32, f32, f32, f32, f32) {
        let sole = SOLE_M * size;
        let phase = (ridden_m.rem_euclid(CYCLE_M) / CYCLE_M) as f32;
        let smooth = |t: f32| {
            let c = t.clamp(0.0, 1.0);
            c * c * (3.0 - 2.0 * c)
        };
        if phase < 0.48 {
            let u = ((phase % 0.24) / 0.24).clamp(0.0, 1.0);
            if u < 0.25 {
                let t = smooth(u / 0.25);
                let x = (-0.21 + (0.08 * size + 0.21) * t).clamp(-0.26, 0.16);
                let y = deck_y * (1.0 - t) + sole * t;
                let z = out_z * t;
                (x, y, z, 0.0, self.torso_yaw() * (1.0 - t))
            } else if u < 0.68 {
                let t = (u - 0.25) / 0.43;
                let x = (0.08 - 0.36 * t) * size;
                let pitch = 0.32 * smooth((t - 0.55) / 0.45);
                let y = (TOE_M * pitch.sin() + SOLE_M * pitch.cos()) * size;
                (x, y, out_z, pitch, 0.0)
            } else {
                let t = smooth((u - 0.68) / 0.32);
                let lift = (t * std::f32::consts::PI).sin();
                let pitch = 0.32 * (1.0 - t);
                let base_y = (TOE_M * pitch.sin() + SOLE_M * pitch.cos()) * size;
                let x = (-0.28 * size) * (1.0 - t) + (-0.21) * t;
                let y = base_y * (1.0 - t) + deck_y * t + 0.04 * lift;
                let z = out_z * (1.0 - t);
                (x, y, z, pitch, self.torso_yaw() * t)
            }
        } else {
            // Cruising with both feet planted across the board.
            let u = (phase - 0.48) / 0.52;
            let bob = 0.008 * (u * std::f32::consts::TAU).sin().abs();
            (-0.21, deck_y + bob, 0.0, 0.0, self.torso_yaw())
        }
    }

    /// Computes moving wheel-axle and rear-leg transforms for this frame.
    pub fn pose(&self, ridden_m: f64, speed: f64, waiting: bool) -> Posed {
        let shoe = self.push_shoe(ridden_m, speed, waiting);
        let push_side = self.stance;
        let knee_way = self.torso_turn() * Vec3::new(0.85, 0.2, push_side * 0.35);
        let leg_ik = timefly_people::figure::Elbow::knee(
            self.hip(push_side),
            shoe.translation.into(),
            knee_way,
            self.size(),
        );
        let wheels = [0, 1].map(|i| {
            let turn = rolled(WHEEL_R, ridden_m);
            Isometry3d::new(
                Vec3::new(AXLES[i], WHEEL_R, 0.0),
                Quat::from_rotation_z(turn),
            )
        });
        Posed {
            wheels,
            legs: BONES.map(|b: Bone| leg_ik.place(b)),
            shoe,
        }
    }

    /// Generates all static and animated meshes for this skateboarder design.
    pub fn shape(&self) -> Shape {
        let size = self.size();
        let turn = self.torso_turn();
        let torso = self.local_torso();
        let dress::Dressed { clothes, worn } = self.dressed();
        let dressed = (&clothes, self.look.skin());
        let paint = dress::pick(self.seed, 83, &DECK_PAINTS);
        let stripe = dress::pick(self.seed, 84, &WHEEL_URETHANE);
        let wheel_col = dress::pick(self.seed, 85, &WHEEL_URETHANE);

        let mut board = Parts::default();
        self.build_board(&mut board, paint, stripe);
        let wheel_parts = [0, 1].map(|_| build_axle_wheels(wheel_col));

        let front_side = -self.stance;
        let front_ankle = Vec3::new(0.16, DECK_Y + SOLE_M * size, front_side * 0.01);
        let front_knee = turn * Vec3::new(0.75, 0.2, front_side * 0.30);

        let drawn = |draw: &dyn Fn(&mut Layers)| {
            let mut l = Layers::default();
            draw(&mut l);
            l.mesh()
        };
        let neck_world = self.hips + turn * torso.neck;
        let yaw = self.torso_yaw();
        Shape {
            still: drawn(&|l| {
                board.on(l);
                leg(
                    l,
                    self.hip(front_side),
                    front_ankle,
                    front_knee,
                    size,
                    dressed,
                );
                let mut upper = Layers::default();
                trunk(&mut upper, &torso, &clothes);
                for side in [-1.0, 1.0] {
                    reach(
                        &mut upper,
                        (&torso, side),
                        self.hand_target(side),
                        size,
                        dressed,
                    );
                }
                l.append_with(&upper, |p| self.hips + turn * p);
            }),
            wheels: wheel_parts.map(|parts| drawn(&|l| parts.on(l))),
            legs: BONES.map(|half| drawn(&|l| leg_bone(l, half, size, dressed))),
            shoe: drawn(&|l| flat_shoe(l, size, clothes.shoes, [224, 224, 220])),
            head: Head {
                yaw,
                mind: Mind::new(
                    self.seed,
                    Gaze {
                        right: yaw,
                        up: 0.0,
                    },
                ),
                ..Head::new(self.look, worn, neck_world, self.seed)
            },
        }
    }

    fn build_board(&self, parts: &mut Parts, paint: Rgb, stripe: Rgb) {
        let (deck_w, centre_len) = match self.kind {
            BoardKind::Cruiser => (0.18, 0.56),
            BoardKind::Street => (0.205, 0.52),
        };
        let deck_y = DECK_Y - DECK_THICK * 0.5;
        let deck_base = match self.kind {
            BoardKind::Cruiser => MAPLE_WOOD,
            BoardKind::Street => paint,
        };
        // Main deck ply and underside graphic stripe.
        parts.of(deck_base).cuboid(
            Vec3::new(0.0, deck_y, 0.0),
            Vec3::new(centre_len, DECK_THICK, deck_w),
            Quat::IDENTITY,
        );
        parts.of(stripe).cuboid(
            Vec3::new(0.0, deck_y - DECK_THICK * 0.45, 0.0),
            Vec3::new(centre_len * 0.78, 0.004, deck_w * 0.48),
            Quat::IDENTITY,
        );
        // Grip tape top surface.
        parts.of(GRIP_TAPE).cuboid(
            Vec3::new(0.0, DECK_Y + 0.001, 0.0),
            Vec3::new(centre_len * 0.98, 0.004, deck_w * 0.96),
            Quat::IDENTITY,
        );
        // Rear kicktail.
        let tail_angle = 0.28_f32;
        let tail_len = 0.145;
        let tail_pos = Vec3::new(-centre_len * 0.5 - tail_len * 0.42, deck_y + 0.018, 0.0);
        parts.of(deck_base).cuboid(
            tail_pos,
            Vec3::new(tail_len, DECK_THICK, deck_w * 0.86),
            Quat::from_rotation_z(-tail_angle),
        );
        parts.of(GRIP_TAPE).cuboid(
            tail_pos + Vec3::new(0.0, DECK_THICK * 0.42, 0.0),
            Vec3::new(tail_len * 0.92, 0.004, deck_w * 0.82),
            Quat::from_rotation_z(-tail_angle),
        );
        // Front nose (kicktail on modern street decks, tapered flat nose on cruisers).
        match self.kind {
            BoardKind::Street => {
                let nose_pos = Vec3::new(centre_len * 0.5 + tail_len * 0.42, deck_y + 0.018, 0.0);
                parts.of(deck_base).cuboid(
                    nose_pos,
                    Vec3::new(tail_len, DECK_THICK, deck_w * 0.86),
                    Quat::from_rotation_z(tail_angle),
                );
                parts.of(GRIP_TAPE).cuboid(
                    nose_pos + Vec3::new(0.0, DECK_THICK * 0.42, 0.0),
                    Vec3::new(tail_len * 0.92, 0.004, deck_w * 0.82),
                    Quat::from_rotation_z(tail_angle),
                );
            }
            BoardKind::Cruiser => {
                let nose_pos = Vec3::new(centre_len * 0.5 + 0.055, deck_y + 0.006, 0.0);
                parts.of(deck_base).cuboid(
                    nose_pos,
                    Vec3::new(0.12, DECK_THICK, deck_w * 0.72),
                    Quat::from_rotation_z(0.10),
                );
            }
        }
        // Aluminium trucks (baseplate + hanger + axle rod).
        for x in AXLES {
            parts.of(BLACK_STEEL).cuboid(
                Vec3::new(x, DECK_Y - DECK_THICK - 0.012, 0.0),
                Vec3::new(0.055, 0.022, 0.048),
                Quat::IDENTITY,
            );
            tube(
                parts.of(CHROME),
                &[
                    Vec3::new(x, WHEEL_R, -TRACK_HALF_Z),
                    Vec3::new(x, WHEEL_R, TRACK_HALF_Z),
                ],
                0.011,
            );
            parts.of(CHROME).cuboid(
                Vec3::new(x, (DECK_Y - DECK_THICK + WHEEL_R) * 0.5, 0.0),
                Vec3::new(0.032, 0.038, 0.055),
                Quat::IDENTITY,
            );
        }
    }
}

fn build_axle_wheels(urethane: Rgb) -> Parts {
    let mut parts = Parts::default();
    for side in [-1.0_f32, 1.0_f32] {
        let z = side * TRACK_HALF_Z;
        let inner = Vec3::new(0.0, 0.0, z - WHEEL_W * 0.5);
        let outer = Vec3::new(0.0, 0.0, z + WHEEL_W * 0.5);
        tube(parts.of(urethane), &[inner, outer], WHEEL_R);
        // Visible hub cross-mark so wheel spin is readable up close.
        parts.of(BLACK_STEEL).cuboid(
            Vec3::new(0.0, 0.0, z + side * WHEEL_W * 0.52),
            Vec3::new(WHEEL_R * 1.15, 0.009, 0.004),
            Quat::IDENTITY,
        );
    }
    parts
}

#[cfg(test)]
mod tests;
