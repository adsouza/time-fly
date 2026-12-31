//! The tennis players in their whites and bright shirts, their rackets, and the ball. There are a
//! few dozen players ([`PLAYERS`]) and any two of them meet on a court, so that all the courts in
//! sight share their meshes.

use std::f32::consts::TAU;

use bevy_math::{Quat, Vec3};
use bevy_mesh::Mesh;
use timefly_core::deep_time::CalendarYear;
use timefly_people::figure::{BONES, Clothes, bone, flat_shoe, leg_bone, trunk};
use timefly_people::motion::TRUNK_M;
use timefly_people::shape::{Torso, ball, cord};
use timefly_people::{
    Build, Folk, Hat, Head, Headgear, Layers, Look, Rgb, Skins, Surface, mix, roll,
};

use super::rally::BALL_M;

/// How many players there are.
pub const PLAYERS: usize = 24;
/// From the hand that holds a racket to the middle of its strings (m), and to its butt.
pub(super) const SWEET_M: f32 = 0.445;
const BUTT_M: f32 = 0.07;
/// Half the length and the breadth of its head, inside the frame (m).
const HEAD_M: [f32; 2] = [0.165, 0.125];
/// The share of them who hold the racket in the left hand, who hit a backhand with both, and of
/// the women who wear a skirt.
const LEFT: f32 = 0.12;
const BOTH: f32 = 0.7;
const SKIRTS: f32 = 0.65;

const WHITE: Rgb = [240, 240, 236];
const NAVY: Rgb = [34, 44, 76];
const BLACK: Rgb = [38, 38, 42];
const SHIRTS: [Rgb; 9] = [
    WHITE,
    [226, 74, 62],
    [250, 206, 62],
    [62, 170, 198],
    WHITE,
    [240, 132, 172],
    [120, 200, 120],
    [70, 98, 190],
    [246, 148, 58],
];
const BELOW: [Rgb; 5] = [WHITE, NAVY, WHITE, BLACK, [92, 100, 116]];
const FRAMES: [Rgb; 6] = [
    [204, 44, 48],
    [36, 38, 44],
    [44, 98, 184],
    [238, 238, 234],
    [96, 176, 76],
    [244, 176, 44],
];
const STRINGS: Rgb = [232, 230, 206];
const GRIP: Rgb = [58, 54, 54];
/// The yellow that is seen best.
const BALL: Rgb = [216, 236, 44];

/// One of the [`PLAYERS`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub look: Look,
    seed: u64,
    /// 1 if the racket is in the right hand, -1 if it is in the left.
    pub hand: f32,
    pub both_hands: bool,
}

/// What a player is drawn as, in parts that move: [`super::moves::Posed`] puts them in place.
#[derive(Clone, Debug)]
pub struct Shape<M = Mesh> {
    /// About the hips.
    pub trunk: M,
    /// Half an arm and half a leg each, as [`BONES`] has them.
    pub arms: [M; 2],
    pub legs: [M; 2],
    /// About the ankle.
    pub shoe: M,
    pub racket: M,
    pub head: Head,
}

impl<M> Shape<M> {
    /// The same with its meshes put through `each`.
    pub fn map<N>(self, mut each: impl FnMut(M) -> N) -> Shape<N> {
        Shape {
            trunk: each(self.trunk),
            arms: self.arms.map(&mut each),
            legs: self.legs.map(&mut each),
            shoe: each(self.shoe),
            racket: each(self.racket),
            head: self.head,
        }
    }
}

/// How the one of `seed` looks, of the peoples `skins`: these change nothing but their skin.
fn look(seed: u64, skin: Skins) -> Look {
    let folk = Folk {
        skin,
        ..Folk::everyone(CalendarYear::PRESENT)
    };
    Look::new(seed, folk)
}

impl Player {
    /// The `k`th of the [`PLAYERS`].
    pub fn new(k: usize) -> Player {
        let seed = 0x7e_4415 + k as u64;
        Player {
            look: look(seed, Skins::EVERYONE),
            seed,
            hand: if roll(seed, 41) < LEFT { -1.0 } else { 1.0 },
            both_hands: roll(seed, 42) < BOTH,
        }
    }

    /// How large they are, of the usual.
    pub fn size(&self) -> f32 {
        self.look.tall()
    }

    /// The trunk, from hips at the origin.
    pub(super) fn torso(&self) -> Torso {
        let size = self.size();
        Torso::new(Vec3::ZERO, Vec3::Y * TRUNK_M * size, size, self.look.build)
    }

    fn pick(&self, of: &[Rgb], salt: u64) -> Rgb {
        of[(roll(self.seed, salt) * of.len() as f32) as usize % of.len()]
    }

    fn skirted(&self) -> bool {
        self.look.build == Build::Woman && roll(self.seed, 43) < SKIRTS
    }

    fn clothes(&self) -> Clothes {
        let shirt = self.pick(&SHIRTS, 44);
        let below = self.pick(&BELOW, 45);
        Clothes {
            sleeves: if self.look.build == Build::Woman && roll(self.seed, 46) < 0.5 {
                0.12
            } else {
                0.36
            },
            legs: if self.skirted() { 0.24 } else { 0.4 },
            belt: below,
            ..Clothes::new(shirt, below, WHITE)
        }
    }

    /// What they are drawn as, of the peoples who live there.
    pub fn shape(&self, skins: Skins) -> Shape {
        let look = look(self.seed, skins);
        let (size, clothes) = (self.size(), self.clothes());
        let dressed = (&clothes, look.skin());
        let torso = self.torso();
        let mut upper = Layers::default();
        trunk(&mut upper, &torso, &clothes);
        if self.skirted() {
            skirt(&mut upper, clothes.trousers, size);
        }
        let half = |draw: fn(&mut Layers, _, f32, (&Clothes, Rgb))| {
            BONES.map(|which| {
                let mut l = Layers::default();
                draw(&mut l, which, size, dressed);
                l.mesh()
            })
        };
        let mut shoe = Layers::default();
        flat_shoe(&mut shoe, size, clothes.shoes, WHITE);
        let worn = if roll(self.seed, 47) < 0.4 {
            Headgear::new(Hat::Peak, self.pick(&[WHITE, NAVY, WHITE], 48))
        } else {
            Headgear::BARE
        };
        Shape {
            trunk: upper.mesh(),
            arms: half(bone),
            legs: half(leg_bone),
            shoe: shoe.mesh(),
            racket: racket(self.pick(&FRAMES, 49)),
            head: Head::new(look, worn, torso.neck, self.seed),
        }
    }
}

/// A short pleated skirt about hips at the origin, seen from both sides.
fn skirt(l: &mut Layers, cloth: Rgb, size: f32) {
    const PLEATS: f32 = 11.0;
    const SIDES: usize = 44;
    let at = |u: f32, v: f32| {
        let (s, c) = (TAU * u).sin_cos();
        let out = 0.135 + 0.125 * v + 0.012 * v * (TAU * PLEATS * u).cos();
        Vec3::new(0.92 * out * c, 0.09 - 0.33 * v, 1.12 * out * s) * size
    };
    l.of(cloth).sheet(3, SIDES, at);
    let lining = l.of(mix(cloth, [0, 0, 0], 0.25));
    lining.sheet(3, SIDES, |u, v| {
        at(1.0 - u, v) * Vec3::new(0.985, 1.0, 0.985)
    });
}

/// A racket about the hand that holds it, its handle along `x` and its strings across `z`.
fn racket(colour: Rgb) -> Mesh {
    let mut l = Layers::default();
    let grip = l.on(Surface::Weave, GRIP);
    grip.prism(Vec3::X * -BUTT_M, Vec3::X * 0.13, 0.017);
    let frame = l.on(Surface::Plain, colour);
    let [long, broad] = HEAD_M;
    let (centre, foot) = (Vec3::X * SWEET_M, SWEET_M - long);
    for side in [-1.0, 1.0] {
        let fork = Vec3::new(foot + 0.045, side * 0.085, 0.0);
        frame.prism(Vec3::X * 0.12, fork, 0.0105);
    }
    let ring: Vec<(Vec3, f32)> = (0..=24)
        .map(|k| {
            let (s, c) = (TAU * k as f32 / 24.0).sin_cos();
            let at = Vec3::new((long + 0.008) * c, (broad + 0.008) * s, 0.0);
            (centre + at, 0.0115)
        })
        .collect();
    cord(frame, &ring, 6);
    let strings = l.on(Surface::Plain, STRINGS);
    for k in -4_i32..=4 {
        let across = k as f32 / 4.6;
        let half = (1.0 - across * across).sqrt();
        let string = |b: &mut timefly_geom::Builder, at: Vec3, size: Vec3| {
            b.cuboid(centre + at, size, Quat::IDENTITY);
        };
        let (thin, y, x) = (0.0028, across * broad, across * long);
        string(
            strings,
            Vec3::Y * y,
            Vec3::new(2.0 * long * half, thin, thin),
        );
        string(
            strings,
            Vec3::X * x,
            Vec3::new(thin, 2.0 * broad * half, thin),
        );
    }
    l.mesh()
}

/// The ball, about its middle.
pub fn tennis_ball() -> Mesh {
    let mut l = Layers::default();
    ball(
        l.on(Surface::Plain, BALL),
        Vec3::ZERO,
        Vec3::splat(BALL_M),
        [8, 12],
    );
    l.mesh()
}
