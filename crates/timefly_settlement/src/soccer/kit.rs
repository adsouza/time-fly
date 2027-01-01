//! The people of soccer penalty-kick practice: two field teams in contrasting shirts (some hooped),
//! shorts and knee-high socks, the goalkeeper in a distinct bright long-sleeved jersey with padded
//! gloves, and the classic black-and-white paneled ball.

use std::f32::consts::TAU;

use bevy_math::Vec3;
use bevy_mesh::Mesh;
use timefly_core::deep_time::CalendarYear;
use timefly_people::figure::{ARM_M, BONES, Bone, Clothes, bone, flat_shoe, leg_bone, trunk};
use timefly_people::motion::TRUNK_M;
use timefly_people::shape::{Torso, ball, cord};
use timefly_people::{Folk, Head, Headgear, Layers, Look, Rgb, Skins, Surface, mix, roll};

/// How large children are, of grown-ups, and their heads.
pub const CHILD: f32 = 0.8;
const CHILD_HEAD: f32 = 0.88;
/// Regulation size-5 ball radius (m).
pub const BALL_M: f32 = 0.11;
/// The share of kickers who kick with the left foot.
const LEFT: f32 = 0.22;

const WHITE: Rgb = [238, 238, 232];
const BLACK: Rgb = [34, 36, 40];
const NAVY: Rgb = [32, 42, 82];

/// A field team's kit: shirt, optional horizontal hoops, shorts, socks and boots.
#[derive(Clone, Copy)]
struct TeamKit {
    shirt: Rgb,
    stripes: Option<Rgb>,
    shorts: Rgb,
    socks: Rgb,
    boots: Rgb,
}

/// Eight contrasting classic football kits for the defending wall and kicker.
const TEAMS: [TeamKit; 8] = [
    TeamKit {
        shirt: [204, 42, 46],
        stripes: None,
        shorts: WHITE,
        socks: [204, 42, 46],
        boots: BLACK,
    },
    TeamKit {
        shirt: [38, 86, 192],
        stripes: None,
        shorts: WHITE,
        socks: [38, 86, 192],
        boots: WHITE,
    },
    TeamKit {
        shirt: [38, 134, 78],
        stripes: Some(WHITE),
        shorts: WHITE,
        socks: [38, 134, 78],
        boots: BLACK,
    },
    TeamKit {
        shirt: [242, 200, 50],
        stripes: None,
        shorts: BLACK,
        socks: [242, 200, 50],
        boots: BLACK,
    },
    TeamKit {
        shirt: WHITE,
        stripes: None,
        shorts: NAVY,
        socks: NAVY,
        boots: [206, 52, 46],
    },
    TeamKit {
        shirt: [128, 32, 58],
        stripes: None,
        shorts: [126, 186, 228],
        socks: [128, 32, 58],
        boots: WHITE,
    },
    TeamKit {
        shirt: [238, 122, 40],
        stripes: None,
        shorts: BLACK,
        socks: [238, 122, 40],
        boots: BLACK,
    },
    TeamKit {
        shirt: [108, 178, 228],
        stripes: Some(WHITE),
        shorts: WHITE,
        socks: [108, 178, 228],
        boots: BLACK,
    },
];

/// Four bright goalkeeper jerseys (distinct from the field teams): shirt, shorts, socks, glove back.
const KEEPER_KITS: [[Rgb; 4]; 4] = [
    [[162, 236, 56], BLACK, [162, 236, 56], [42, 168, 72]],
    [[248, 212, 42], BLACK, [248, 212, 42], [44, 48, 56]],
    [[246, 118, 36], BLACK, [246, 118, 36], [36, 40, 48]],
    [[52, 206, 230], NAVY, [52, 206, 230], [28, 92, 168]],
];

const KEEPER_TEAM_BASE: usize = TEAMS.len();

/// What someone does in a practice drill.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Keeper,
    Kicker,
    Wall,
}

/// Somebody who plays, the same across fields that pick the same role, team, number and age.
pub type Key = (Role, usize, usize, bool);

/// Someone in a penalty-kick practice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Who {
    pub role: Role,
    team: usize,
    number: usize,
    pub child: bool,
    pub(super) seed: u64,
    pub look: Look,
    /// `1.0` for right-footed, `-1.0` for left-footed.
    pub hand: f32,
}

/// What someone is drawn as, in parts that move.
#[derive(Clone, Debug)]
pub struct Shape<M = Mesh> {
    /// About the hips.
    pub trunk: M,
    /// Half an arm and half a leg each, as [`BONES`] has them.
    pub arms: [M; 2],
    pub legs: [M; 2],
    /// About the ankle.
    pub shoe: M,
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
            head: self.head,
        }
    }
}

/// Two distinct field teams of `seed`: defending wall first, kicker second.
pub(super) fn teams(seed: u64) -> [usize; 2] {
    let one = |salt, of: usize| (roll(seed, salt) * of as f32) as usize % of;
    let defend = one(5, TEAMS.len());
    [defend, (defend + 1 + one(6, TEAMS.len() - 1)) % TEAMS.len()]
}

fn rgb_dist(a: Rgb, b: Rgb) -> i32 {
    (0..3)
        .map(|k| (i32::from(a[k]) - i32::from(b[k])).abs())
        .sum()
}

/// A goalkeeper kit index (`KEEPER_TEAM_BASE..`) whose shirt clearly contrasts with both field teams.
pub(super) fn keeper_kit(seed: u64, field: [usize; 2]) -> usize {
    let start = (roll(seed, 7) * KEEPER_KITS.len() as f32) as usize % KEEPER_KITS.len();
    let best = (0..KEEPER_KITS.len())
        .map(|k| (start + k) % KEEPER_KITS.len())
        .max_by_key(|&k| {
            let shirt = KEEPER_KITS[k][0];
            field
                .into_iter()
                .map(|t| rgb_dist(shirt, TEAMS[t].shirt))
                .min()
                .unwrap_or(0)
        })
        .unwrap_or(start);
    KEEPER_TEAM_BASE + best
}

fn look(seed: u64, child: bool, skin: Skins) -> Look {
    let folk = Folk {
        skin,
        ..Folk::everyone(CalendarYear::PRESENT)
    };
    if child {
        Look::child(seed + 7, folk)
    } else {
        Look::new(seed, folk)
    }
}

impl Who {
    pub(super) fn new(role: Role, team: usize, number: usize, child: bool) -> Who {
        let seed =
            0x50cc_e200 + 64 * team as u64 + number as u64 + 32 * u64::from(role == Role::Kicker);
        let hand = if role == Role::Kicker && roll(seed, 41) < LEFT {
            -1.0
        } else {
            1.0
        };
        Who {
            role,
            team,
            number,
            child,
            seed,
            look: look(seed, child, Skins::EVERYONE),
            hand,
        }
    }

    pub fn key(&self) -> Key {
        (self.role, self.team, self.number, self.child)
    }

    /// How large they are, of the usual.
    pub fn size(&self) -> f32 {
        self.look.tall() * if self.child { CHILD } else { 1.0 }
    }

    fn torso(&self) -> Torso {
        let size = self.size();
        Torso::new(Vec3::ZERO, Vec3::Y * TRUNK_M * size, size, self.look.build)
    }

    pub(super) fn build(&self) -> timefly_people::motion::Build {
        let torso = self.torso();
        timefly_people::motion::Build {
            size: self.size(),
            shoulders: [-1.0, 1.0].map(|side| torso.shoulder(side)),
            neck: torso.neck,
        }
    }

    fn dress(&self) -> (Clothes, Rgb, Rgb) {
        if self.role == Role::Keeper {
            let [shirt, shorts, socks, glove] =
                KEEPER_KITS[(self.team - KEEPER_TEAM_BASE) % KEEPER_KITS.len()];
            let clothes = Clothes {
                sleeves: 0.88,
                legs: 0.42,
                belt: shorts,
                ..Clothes::new(shirt, shorts, BLACK)
            };
            (clothes, socks, glove)
        } else {
            let kit = TEAMS[self.team % TEAMS.len()];
            let clothes = Clothes {
                stripes: kit.stripes,
                sleeves: 0.42,
                legs: 0.42,
                belt: kit.shorts,
                ..Clothes::new(kit.shirt, kit.shorts, kit.boots)
            };
            (clothes, kit.socks, kit.socks)
        }
    }

    /// What they are drawn as, of the peoples who live there.
    pub fn shape(&self, skins: Skins) -> Shape {
        let look = look(self.seed, self.child, skins);
        let size = self.size();
        let (clothes, socks, glove_accent) = self.dress();
        let dressed = (&clothes, look.skin());
        let torso = self.torso();
        let mut upper = Layers::default();
        trunk(&mut upper, &torso, &clothes);
        let arms = BONES.map(|which| {
            let mut l = Layers::default();
            bone(&mut l, which, size, dressed);
            if self.role == Role::Keeper && which == Bone::Fore {
                keeper_glove(&mut l, glove_accent, size);
            }
            l.mesh()
        });
        let legs = BONES.map(|which| {
            let mut l = Layers::default();
            leg_bone(&mut l, which, size, dressed);
            if which == Bone::Fore {
                soccer_sock(&mut l, socks, clothes.trousers, size);
            }
            l.mesh()
        });
        let mut shoe = Layers::default();
        flat_shoe(&mut shoe, size, clothes.shoes, socks);
        Shape {
            trunk: upper.mesh(),
            arms,
            legs,
            shoe: shoe.mesh(),
            head: Head {
                size: if self.child { CHILD_HEAD } else { 1.0 },
                ..Head::new(look, Headgear::BARE, torso.neck, self.seed)
            },
        }
    }
}

/// Knee-high soccer sock over the lower leg (`Bone::Fore`, along `+x` from the knee).
fn soccer_sock(l: &mut Layers, sock: Rgb, trim: Rgb, size: f32) {
    let cloth = l.of(sock);
    let along = [(0.08, 0.072), (0.18, 0.068), (0.32, 0.060), (0.41, 0.056)]
        .map(|(x, r)| (Vec3::X * x * size, r * size));
    cord(cloth, &along, 10);
    let band = l.of(mix(sock, trim, 0.65));
    let cuff = [(0.075, 0.075), (0.115, 0.075)].map(|(x, r)| (Vec3::X * x * size, r * size));
    cord(band, &cuff, 10);
}

/// Padded goalkeeper glove over the hand at the end of `Bone::Fore` (along `+x`).
fn keeper_glove(l: &mut Layers, accent: Rgb, size: f32) {
    let hand_x = 0.5 * ARM_M * size;
    let cuff = [
        (Vec3::X * (hand_x - 0.065 * size), 0.046 * size),
        (Vec3::X * (hand_x - 0.015 * size), 0.050 * size),
    ];
    cord(l.of(accent), &cuff, 9);
    ball(
        l.on(Surface::Plain, WHITE),
        Vec3::new(hand_x + 0.022 * size, 0.0, 0.012 * size),
        Vec3::new(0.075, 0.064, 0.040) * size,
        [6, 10],
    );
    ball(
        l.on(Surface::Plain, accent),
        Vec3::new(hand_x + 0.026 * size, 0.0, -0.014 * size),
        Vec3::new(0.076, 0.064, 0.036) * size,
        [6, 10],
    );
}

/// The classic white soccer ball with twelve dark pentagon patches about its middle.
pub fn soccer_ball() -> Mesh {
    let mut l = Layers::default();
    ball(
        l.on(Surface::Plain, WHITE),
        Vec3::ZERO,
        Vec3::splat(BALL_M),
        [10, 16],
    );
    let phi = (1.0 + 5.0_f32.sqrt()) * 0.5;
    let verts = [
        [0.0, 1.0, phi],
        [0.0, -1.0, phi],
        [0.0, 1.0, -phi],
        [0.0, -1.0, -phi],
        [1.0, phi, 0.0],
        [-1.0, phi, 0.0],
        [1.0, -phi, 0.0],
        [-1.0, -phi, 0.0],
        [phi, 0.0, 1.0],
        [-phi, 0.0, 1.0],
        [phi, 0.0, -1.0],
        [-phi, 0.0, -1.0],
    ];
    let patch = l.on(Surface::Plain, BLACK);
    let (ca, sa) = (0.38_f32.cos(), 0.38_f32.sin());
    for v in verts {
        let n = Vec3::from_array(v).normalize();
        let u = n.any_orthonormal_vector();
        let w = n.cross(u);
        let centre = n * (BALL_M * 1.02);
        let ring: [Vec3; 5] = std::array::from_fn(|k| {
            let (s, c) = (TAU * k as f32 / 5.0).sin_cos();
            (n * ca + (u * c + w * s) * sa).normalize() * (BALL_M * 1.016)
        });
        for k in 0..5 {
            patch.add(&[centre, ring[k], ring[(k + 1) % 5]], &[[0, 1, 2]]);
        }
    }
    l.mesh()
}
