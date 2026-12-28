//! Playground swings that move, and the children on them. A [`Swing`] hangs from its beam at its
//! own pace: [`Swing::pose`] turns the seat, its chains and the child on it about the beam, and
//! [`Swing::knees`] bends the child's legs, out on the way forward and tucked on the way back. An
//! [`Art`] is one design of seat and child ([`Swing::design`]); there are few, so all the swings
//! in sight share them.
//!
//! A swing's own frame: the beam at the origin along `x`, the seat below it, the child facing
//! `+z`.

use crate::{Builder, oval, taper};
use bevy_color::prelude::*;
use bevy_math::prelude::*;
use bevy_mesh::Mesh;

type Colour = [u8; 3];

/// Half the way (m) between a seat's two chains.
pub const CHAIN_X_M: f32 = 0.22;
/// How high (m) over the seat a child holds the chains.
const GRIP_M: f32 = 0.4;
/// Where the knees are from the seat's middle, up and forward (m).
const KNEE_M: Vec2 = Vec2::new(0.07, 0.25);
const SHIN_M: f32 = 0.27;
const GRAVITY: f32 = 9.81;
/// The share of the swings with a child on them.
const TAKEN: f32 = 0.7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Seat {
    /// A board on ropes.
    Plank,
    /// A strip of rubber on chains.
    Belt,
    /// A bucket on chains that a toddler can't fall out of.
    Bucket,
}

/// What the children wear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wardrobe {
    /// Caps, frocks and short trousers, to about 1960.
    Old,
    /// Bright shirts, jeans and trainers.
    New,
}

/// One seat on a beam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swing {
    /// The middle of the seat's place on the beam, in the space of what it is hung in.
    pub pivot: Vec3,
    /// The turn about `y` from its own frame to that space.
    pub yaw: f32,
    /// From the beam down to the seat (m).
    pub drop_m: f32,
    pub seat: Seat,
    pub wardrobe: Wardrobe,
    /// Sets who is on it, how high they go and when.
    pub seed: u64,
}

/// What an [`Art`] is drawn from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Design {
    seat: Seat,
    /// The child's number in its wardrobe, if one is on it.
    child: Option<usize>,
    wardrobe: Wardrobe,
    drop_cm: u32,
}

/// A swing's meshes, painted by their vertices.
pub struct Art {
    /// The chains, the seat and the child but for its lower legs.
    pub hung: Mesh,
    /// The lower legs about the knees, and where the knees are in the swing's frame.
    pub shins: Option<(Mesh, Vec3)>,
}

impl Swing {
    /// A number from 0 to 1 of its own.
    fn chance(&self, stream: u64) -> f32 {
        let mut h = self.seed ^ stream.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        for _ in 0..2 {
            h = (h ^ (h >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        }
        ((h ^ (h >> 29)) & 0xffff) as f32 / 65_536.0
    }

    /// Whether a child is on it.
    pub fn taken(&self) -> bool {
        self.chance(1) < TAKEN
    }

    pub fn design(&self) -> Design {
        let children = self.wardrobe.children().len();
        Design {
            seat: self.seat,
            child: self
                .taken()
                .then(|| (self.chance(2) * children as f32) as usize),
            wardrobe: self.wardrobe,
            drop_cm: (self.drop_m * 100.0).round() as u32,
        }
    }

    /// How far (radians) it swings either way: big children high, toddlers gently, and an empty
    /// one stirs in the wind.
    pub fn reach(&self) -> f32 {
        let [least, most] = match (self.taken(), self.seat) {
            (false, _) => [0.005, 0.03],
            (true, Seat::Bucket) => [0.17, 0.30],
            (true, _) => [0.36, 0.64],
        };
        least + (most - least) * self.chance(3)
    }

    /// Where in its swing it is at `t` (s), in radians: a pendulum of its length.
    fn phase(&self, t: f32) -> f32 {
        let own = 0.97 + 0.06 * self.chance(4);
        t * own * (GRAVITY / self.drop_m).sqrt() + std::f32::consts::TAU * self.chance(5)
    }

    /// How far forward (radians) it has swung at `t` (s).
    pub fn angle(&self, t: f32) -> f32 {
        // A child tires a little and works itself up again.
        let effort = 0.88 + 0.12 * (0.21 * t + 6.0 * self.chance(6)).sin();
        self.reach() * effort * self.phase(t).sin()
    }

    /// The turn at `t` (s) of what hangs from the beam, in its own frame.
    pub fn sway(&self, t: f32) -> Quat {
        Quat::from_rotation_x(-self.angle(t))
    }

    /// Where the seat, its chains and its child are at `t` (s), in the space it is hung in.
    pub fn pose(&self, t: f32) -> (Vec3, Quat) {
        (self.pivot, Quat::from_rotation_y(self.yaw) * self.sway(t))
    }

    /// The turn of the lower legs about the knees at `t` (s), from hanging along the chains.
    pub fn knees(&self, t: f32) -> Quat {
        let forward = 0.5 + 0.5 * (self.phase(t) + 0.35).cos();
        let forward = forward * forward * (3.0 - 2.0 * forward);
        let [tucked, out] = match self.seat {
            Seat::Bucket => [-0.1, 0.45],
            _ => [-0.75, 1.15],
        };
        Quat::from_rotation_x(-(tucked + (out - tucked) * forward))
    }
}

/// How a child's hair is worn.
#[derive(Clone, Copy, PartialEq)]
enum Hair {
    Short,
    Tail,
    Bob,
    /// Combed out round.
    Round,
}

struct Child {
    skin: Colour,
    hair: (Hair, Colour),
    top: Colour,
    legs: Colour,
    /// A frock or a skirt over the thighs, its colour that of the top.
    skirt: bool,
    /// Bare below the knee: short trousers.
    bare: bool,
    shoes: Colour,
    /// A cap with a peak.
    cap: Option<Colour>,
}

#[expect(clippy::too_many_arguments, reason = "a row of a table")]
const fn child(
    skin: Colour,
    hair: (Hair, Colour),
    top: Colour,
    legs: Colour,
    skirt: bool,
    bare: bool,
    shoes: Colour,
    cap: Option<Colour>,
) -> Child {
    Child {
        skin,
        hair,
        top,
        legs,
        skirt,
        bare,
        shoes,
        cap,
    }
}

const FAIR: Colour = [226, 178, 146];
const TAN: Colour = [196, 143, 104];
const BROWN: Colour = [138, 92, 62];
const DEEP: Colour = [96, 62, 44];
const BLACK_HAIR: Colour = [28, 22, 20];
const BROWN_HAIR: Colour = [84, 56, 36];
const RED_HAIR: Colour = [150, 76, 38];
const BLOND: Colour = [204, 166, 98];
const LEATHER: Colour = [66, 44, 32];
const TRAINER: Colour = [232, 230, 226];
const DENIM: Colour = [58, 84, 132];

#[rustfmt::skip]
const OLD: [Child; 6] = [
    child(FAIR, (Hair::Short, BROWN_HAIR), [214, 206, 188], [92, 82, 70], false, true, LEATHER, Some([104, 96, 84])),
    child(FAIR, (Hair::Bob, BLOND), [178, 62, 58], [226, 222, 212], true, true, LEATHER, None),
    child(BROWN, (Hair::Tail, BLACK_HAIR), [222, 204, 140], [226, 222, 212], true, true, LEATHER, None),
    child(TAN, (Hair::Short, BLACK_HAIR), [86, 104, 128], [70, 66, 62], false, true, LEATHER, None),
    child(FAIR, (Hair::Tail, RED_HAIR), [96, 132, 164], [226, 222, 212], true, true, LEATHER, None),
    child(DEEP, (Hair::Short, BLACK_HAIR), [198, 190, 168], [84, 70, 56], false, true, LEATHER, Some([72, 70, 74])),
];

#[rustfmt::skip]
const NEW: [Child; 8] = [
    child(FAIR, (Hair::Short, BROWN_HAIR), [220, 60, 48], DENIM, false, false, TRAINER, None),
    child(BROWN, (Hair::Round, BLACK_HAIR), [250, 196, 40], [60, 56, 92], false, false, TRAINER, None),
    child(TAN, (Hair::Tail, BLACK_HAIR), [236, 96, 150], [92, 70, 140], false, false, [240, 120, 160], None),
    child(FAIR, (Hair::Tail, BLOND), [60, 170, 180], [236, 232, 226], true, true, TRAINER, None),
    child(DEEP, (Hair::Short, BLACK_HAIR), [60, 160, 84], [44, 46, 54], false, true, TRAINER, Some([36, 60, 120])),
    child(TAN, (Hair::Short, BLACK_HAIR), [44, 104, 196], [196, 178, 140], false, true, [70, 76, 90], None),
    child(FAIR, (Hair::Bob, RED_HAIR), [244, 146, 44], DENIM, false, false, [200, 60, 60], None),
    child(DEEP, (Hair::Tail, BLACK_HAIR), [178, 92, 200], [232, 208, 90], true, true, TRAINER, None),
];

impl Wardrobe {
    fn children(self) -> &'static [Child] {
        match self {
            Wardrobe::Old => &OLD,
            Wardrobe::New => &NEW,
        }
    }
}

const ROPE: Colour = [186, 166, 124];
const CHAIN: Colour = [126, 130, 134];
const PLANK: Colour = [150, 114, 76];
const RUBBER: Colour = [40, 41, 44];
const BUCKET: Colour = [44, 92, 160];

/// Coloured parts, painted by their vertices into one mesh.
#[derive(Default)]
struct Paint(Vec<(Colour, Builder)>);

impl Paint {
    fn of(&mut self, colour: Colour) -> &mut Builder {
        let k = self.0.iter().position(|(c, _)| *c == colour);
        let k = k.unwrap_or_else(|| {
            self.0.push((colour, Builder::default()));
            self.0.len() - 1
        });
        &mut self.0[k].1
    }

    fn mesh(self) -> Option<Mesh> {
        let painted = self.0.into_iter().map(|([r, g, b], part)| {
            let mesh = part.smooth_mesh();
            let colour = Color::srgb_u8(r, g, b).to_linear().to_f32_array();
            let n = mesh.count_vertices();
            mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![colour; n])
        });
        painted.reduce(|mut all, part| {
            all.merge(&part).expect("the parts share their attributes");
            all
        })
    }
}

impl Design {
    /// Draws it.
    pub fn art(&self) -> Art {
        let drop = self.drop_cm as f32 / 100.0;
        let mut p = Paint::default();
        let (hang, thick) = match self.seat {
            Seat::Plank => (ROPE, 0.014),
            _ => (CHAIN, 0.011),
        };
        for x in [-CHAIN_X_M, CHAIN_X_M] {
            let foot = Vec3::new(x, 0.01 - drop, 0.0);
            p.of(hang).prism(Vec3::X * x, foot, thick);
        }
        let seat = Vec3::Y * -drop;
        let mut slab = |colour, at: Vec3, size: Vec3| {
            p.of(colour).cuboid(seat + at, size, Quat::IDENTITY);
        };
        match self.seat {
            Seat::Plank => slab(PLANK, Vec3::ZERO, Vec3::new(0.52, 0.035, 0.2)),
            Seat::Belt => slab(RUBBER, Vec3::ZERO, Vec3::new(0.46, 0.022, 0.15)),
            Seat::Bucket => {
                slab(BUCKET, Vec3::ZERO, Vec3::new(0.42, 0.03, 0.28));
                slab(
                    BUCKET,
                    Vec3::new(0.0, 0.14, -0.15),
                    Vec3::new(0.42, 0.3, 0.03),
                );
                slab(
                    BUCKET,
                    Vec3::new(0.0, 0.2, 0.15),
                    Vec3::new(0.42, 0.1, 0.03),
                );
                slab(
                    BUCKET,
                    Vec3::new(0.0, 0.08, 0.15),
                    Vec3::new(0.06, 0.16, 0.03),
                );
                for x in [-0.21, 0.21] {
                    slab(BUCKET, Vec3::new(x, 0.17, 0.0), Vec3::new(0.03, 0.16, 0.3));
                }
            }
        }
        let Some(child) = self.child.map(|k| &self.wardrobe.children()[k]) else {
            return Art {
                hung: p.mesh().expect("a seat hangs from its chains"),
                shins: None,
            };
        };
        let size = if self.seat == Seat::Bucket { 0.78 } else { 1.0 };
        child.sit(&mut p, seat, size);
        let mut legs = Paint::default();
        child.shins(&mut legs, size);
        let knee = seat + Vec3::new(0.0, KNEE_M.x, KNEE_M.y * size);
        Art {
            hung: p.mesh().expect("a child sits on its swing"),
            shins: legs.mesh().map(|mesh| (mesh, knee)),
        }
    }
}

impl Child {
    /// The child, `size` times a seven-year-old, on the seat at `seat`, but for its lower legs.
    fn sit(&self, p: &mut Paint, seat: Vec3, size: f32) {
        let at = |x: f32, y: f32, z: f32| seat + Vec3::new(x, y, z) * size;
        let knee = Vec3::new(0.0, KNEE_M.x, KNEE_M.y * size);
        for s in [-1.0, 1.0] {
            let knee = seat + knee + Vec3::X * (0.085 * s * size);
            taper(
                p.of(self.legs),
                at(0.07 * s, 0.08, -0.03),
                knee,
                0.068 * size,
                0.052 * size,
            );
            oval(p.of(self.shin()), knee, Vec3::splat(0.05 * size));
            // The arms bend out to the chains.
            let hand = seat + Vec3::new(s * CHAIN_X_M, GRIP_M * size, 0.012);
            let shoulder = at(0.115 * s, 0.37, -0.05);
            let elbow = shoulder.lerp(hand, 0.5) + Vec3::new(0.035 * s, -0.115, 0.03) * size;
            taper(p.of(self.top), shoulder, elbow, 0.04 * size, 0.032 * size);
            let skin = p.of(self.skin);
            taper(skin, elbow, hand, 0.028 * size, 0.022 * size);
            oval(skin, hand, Vec3::splat(0.034 * size));
        }
        if self.skirt {
            let mut cloth = Builder::default();
            taper(
                &mut cloth,
                at(0.0, 0.09, -0.07),
                at(0.0, 0.08, 0.2),
                0.1 * size,
                0.095 * size,
            );
            let mid = seat.y + 0.085 * size;
            p.of(self.top).append_with(&cloth, |v| {
                Vec3::new(v.x * 1.55, mid + (v.y - mid) * 0.85, v.z)
            });
        }
        // The body, broader than it is deep.
        let mut body = Builder::default();
        for ([y0, r0], [y1, r1]) in [
            ([0.03, 0.095], [0.16, 0.088]),
            ([0.16, 0.088], [0.32, 0.098]),
            ([0.32, 0.098], [0.4, 0.075]),
            ([0.4, 0.075], [0.43, 0.035]),
        ] {
            taper(
                &mut body,
                Vec3::Y * y0 * size,
                Vec3::Y * y1 * size,
                r0 * size,
                r1 * size,
            );
        }
        let spine = at(0.0, 0.0, -0.05);
        p.of(self.top)
            .append_with(&body, |v| spine + v * Vec3::new(1.28, 1.0, 0.95));
        self.head(p, at(0.0, 0.565, -0.035), size);
        taper(
            p.of(self.skin),
            at(0.0, 0.41, -0.05),
            at(0.0, 0.5, -0.04),
            0.036 * size,
            0.034 * size,
        );
    }

    fn head(&self, p: &mut Paint, middle: Vec3, size: f32) {
        let at = |x: f32, y: f32, z: f32| middle + Vec3::new(x, y, z) * size;
        let skin = p.of(self.skin);
        oval(skin, middle, Vec3::new(0.083, 0.108, 0.093) * size);
        oval(skin, at(0.0, -0.012, 0.092), Vec3::splat(0.014) * size);
        for s in [-1.0, 1.0] {
            oval(skin, at(0.083 * s, -0.005, 0.0), Vec3::splat(0.02) * size);
        }
        for s in [-1.0, 1.0] {
            let eye = at(0.032 * s, 0.014, 0.083);
            oval(
                p.of([36, 28, 26]),
                eye,
                Vec3::new(0.012, 0.014, 0.008) * size,
            );
        }
        let mouth = Vec3::new(0.026, 0.007, 0.008) * size;
        oval(p.of([164, 78, 72]), at(0.0, -0.05, 0.08), mouth);
        let (worn, colour) = self.hair;
        let hair = p.of(colour);
        let (up, half) = match worn {
            Hair::Round => (0.045, Vec3::new(0.125, 0.125, 0.12)),
            Hair::Bob => (0.018, Vec3::new(0.1, 0.112, 0.098)),
            Hair::Short | Hair::Tail => (0.028, Vec3::new(0.09, 0.104, 0.094)),
        };
        oval(hair, at(0.0, up, -0.026), half * size);
        if worn == Hair::Tail {
            oval(hair, at(0.0, 0.05, -0.125), Vec3::splat(0.034) * size);
            let (a, b) = (at(0.0, 0.04, -0.13), at(0.0, -0.15, -0.16));
            taper(hair, a, b, 0.032 * size, 0.012 * size);
        }
        if let Some(cap) = self.cap {
            let cloth = p.of(cap);
            oval(
                cloth,
                at(0.0, 0.052, -0.012),
                Vec3::new(0.096, 0.085, 0.103) * size,
            );
            cloth.cuboid(
                at(0.0, 0.062, 0.115),
                Vec3::new(0.12, 0.012, 0.075) * size,
                Quat::from_rotation_x(0.18),
            );
        }
    }

    fn shin(&self) -> Colour {
        if self.bare { self.skin } else { self.legs }
    }

    /// Both lower legs, hanging from the knees at the origin.
    fn shins(&self, p: &mut Paint, size: f32) {
        for s in [-1.0, 1.0] {
            let x = 0.085 * s * size;
            let ankle = Vec3::new(x, -SHIN_M * size, 0.0);
            taper(
                p.of(self.shin()),
                Vec3::X * x,
                ankle,
                0.048 * size,
                0.034 * size,
            );
            if self.bare {
                let sock = p.of([238, 236, 230]);
                let top = ankle + Vec3::Y * 0.07 * size;
                taper(sock, top, ankle, 0.042 * size, 0.037 * size);
            }
            oval(
                p.of(self.shoes),
                ankle + Vec3::new(0.0, -0.022, 0.032) * size,
                Vec3::new(0.038, 0.034, 0.082) * size,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_mesh::VertexAttributeValues;

    fn swing(seat: Seat, seed: u64) -> Swing {
        Swing {
            pivot: Vec3::Y * 2.5,
            yaw: 0.0,
            drop_m: 2.0,
            seat,
            wardrobe: Wardrobe::New,
            seed,
        }
    }

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(p)) => p.iter().map(|&p| Vec3::from(p)).collect(),
            _ => panic!("a mesh has positions"),
        }
    }

    /// Through a minute of swinging nothing touches the ground, the next seat or the frame.
    #[test]
    fn children_swing_clear_of_the_ground_and_each_other() {
        for (seat, seed) in [Seat::Plank, Seat::Belt, Seat::Bucket]
            .into_iter()
            .flat_map(|seat| (0..12).map(move |seed| (seat, seed)))
        {
            let one = swing(seat, seed);
            let art = one.design().art();
            let hung = points(&art.hung);
            let shins = art.shins.map(|(m, knee)| (points(&m), knee));
            for k in 0..240 {
                let t = k as f32 * 0.25;
                let (at, turn) = one.pose(t);
                let bent = shins.iter().flat_map(|(p, knee)| {
                    let turn = one.knees(t);
                    p.iter().map(move |v| *knee + turn * *v)
                });
                for v in hung.iter().copied().chain(bent) {
                    let v = at + turn * v;
                    assert!(v.y > 0.03, "{seat:?} {seed}: {v} at {t} s");
                    assert!(v.x.abs() < 0.4, "{seat:?} {seed}: {v} at {t} s");
                    assert!(v.z.abs() < 2.4, "{seat:?} {seed}: {v} at {t} s");
                }
            }
        }
    }

    /// Most swings have a child, some none, and no two keep step.
    #[test]
    fn swings_go_their_own_ways() {
        let all: Vec<Swing> = (0..400).map(|seed| swing(Seat::Belt, seed)).collect();
        let taken = all.iter().filter(|s| s.taken()).count();
        assert!((240..320).contains(&taken), "{taken} of 400");
        let designs: std::collections::HashSet<_> = all.iter().map(Swing::design).collect();
        assert_eq!(designs.len(), NEW.len() + 1);
        let busy: Vec<_> = all.iter().filter(|s| s.taken()).take(8).collect();
        for (i, a) in busy.iter().enumerate() {
            for b in &busy[i + 1..] {
                let apart = (0..40)
                    .map(|k| (a.angle(k as f32 * 0.2) - b.angle(k as f32 * 0.2)).abs())
                    .fold(0.0, f32::max);
                assert!(apart > 0.05, "{} and {} keep step", a.seed, b.seed);
            }
        }
    }

    /// The legs reach out while the swing goes forward and tuck in while it comes back.
    #[test]
    fn the_legs_work_the_swing() {
        let one = (0..)
            .map(|k| swing(Seat::Belt, k))
            .find(Swing::taken)
            .unwrap();
        let foot = |t: f32| (one.knees(t) * Vec3::NEG_Y).z;
        let (mut out, mut tucked) = (0, 0);
        for k in 0..400 {
            let t = k as f32 * 0.05;
            let speed = (one.angle(t + 0.01) - one.angle(t - 0.01)) / 0.02;
            if speed > 0.8 * one.reach() * 2.2 {
                out += 1;
                assert!(foot(t) > 0.5, "tucked going forward at {t} s");
            } else if speed < -0.8 * one.reach() * 2.2 {
                tucked += 1;
                assert!(foot(t) < 0.0, "out coming back at {t} s");
            }
        }
        assert!(out > 20 && tucked > 20, "{out} {tucked}");
    }
}
