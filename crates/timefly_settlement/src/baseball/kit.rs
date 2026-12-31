//! The people of a practice game: two teams in their colours, the umpire in blue, the catcher
//! behind a mask and in pads and the batters in helmets; and their gloves, bats and ball. Any game
//! of the same team has the same people, so that all the fields in sight share their meshes.

use bevy_math::Vec3;
use bevy_mesh::Mesh;
use timefly_core::deep_time::CalendarYear;
use timefly_people::figure::{BONES, Bone, Clothes, SHIRT, bone, flat_shoe, leg_bone, trunk};
use timefly_people::motion::{self, TRUNK_M};
use timefly_people::shape::{Print, Torso, ball, cord};
use timefly_people::{
    Folk, Hat, Head, Headgear, Layers, Logo, Look, Rgb, Skins, Surface, mix, roll,
};

/// How large children are, of grown-ups, and their heads.
pub const CHILD: f32 = 0.8;
const CHILD_HEAD: f32 = 0.88;
pub const BALL_M: f32 = 0.037;
/// The share of them who throw and bat with the left hand; of a team's infield only first base,
/// the pitcher and the outfield do, as in life.
const LEFT: f32 = 0.25;

const WHITE: Rgb = [238, 238, 232];
const GREY: Rgb = [164, 166, 170];
const BLACK: Rgb = [36, 36, 40];
const NAVY: Rgb = [32, 42, 80];

/// A team's colours: the shirt, the trousers, the cap and its peak.
const TEAMS: [[Rgb; 4]; 8] = [
    [[44, 86, 190], WHITE, [36, 70, 160], [36, 70, 160]],
    [[206, 48, 50], GREY, [178, 36, 42], [40, 44, 74]],
    [[40, 128, 78], WHITE, [30, 100, 60], [244, 190, 60]],
    [[240, 128, 46], GREY, BLACK, [240, 128, 46]],
    [WHITE, WHITE, NAVY, NAVY],
    [[56, 56, 62], GREY, BLACK, [240, 200, 60]],
    [[116, 184, 226], WHITE, NAVY, [206, 48, 50]],
    [[244, 200, 60], WHITE, [40, 100, 60], [40, 100, 60]],
];
const UMPIRES: usize = 3;
/// The umpires' number among the teams, and that of the first of the two that play in stadiums.
const UMPIRE: usize = TEAMS.len();
const STADIUM: usize = UMPIRE + 1;
/// The teams that play in stadiums, whose shirts have the logos of two games on them (Tony,
/// 2026-12-30: "sporting the logos of Tijara Tides and Megawatt Mogul as opposing teams").
const COMPANIES: [([Rgb; 4], Logo); 2] = [
    (
        [[42, 178, 166], WHITE, [18, 48, 78], [42, 178, 166]],
        Logo::TijaraTides,
    ),
    (
        [[248, 184, 52], GREY, [30, 36, 62], [248, 184, 52]],
        Logo::MegawattMogul,
    ),
];
/// How far (m) off the catcher's trunk the outermost of the pads on it is.
const PADS_M: f32 = 0.028;
const LEATHER: [Rgb; 4] = [[150, 88, 46], [176, 112, 58], [112, 64, 38], [66, 50, 44]];
const WOOD: Rgb = [206, 164, 104];
const BATS: [Rgb; 4] = [WOOD, WOOD, [54, 54, 60], [150, 154, 164]];
const BALL: Rgb = [246, 246, 240];

/// What someone does in a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Pitcher,
    Catcher,
    Fielder,
    Batter,
    Umpire,
}

/// Somebody who plays, the same for every game they are in: their role, team, number in it and
/// whether they are a child.
pub type Key = (Role, usize, usize, bool);

/// Someone in a game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Who {
    pub role: Role,
    team: usize,
    number: usize,
    pub child: bool,
    pub(super) seed: u64,
    pub look: Look,
    /// 1 if they throw and bat with the right hand, -1 with the left.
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
    /// What they hold.
    pub glove: Option<M>,
    pub bat: Option<M>,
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
            glove: self.glove.map(&mut each),
            bat: self.bat.map(&mut each),
            head: self.head,
        }
    }
}

/// The two teams of the game of `seed`: in the field, and at bat.
pub(super) fn teams(seed: u64) -> [usize; 2] {
    let one = |salt, of: usize| (roll(seed, salt) * of as f32) as usize % of;
    let field = one(5, TEAMS.len());
    [field, (field + 1 + one(6, TEAMS.len() - 1)) % TEAMS.len()]
}

/// The two that play in the stadium of `seed`, likewise.
pub(super) fn companies(seed: u64) -> [usize; 2] {
    let field = usize::from(roll(seed, 5) < 0.5);
    [STADIUM + field, STADIUM + 1 - field]
}

/// How the one of `seed` looks, of the peoples `skins`: these change nothing but their skin.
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
            0x0ba5_eba1 + 64 * team as u64 + number as u64 + 32 * u64::from(role == Role::Batter);
        let left = match role {
            Role::Pitcher | Role::Batter => true,
            // First base, and the outfield.
            Role::Fielder => number == 2 || number > 5,
            Role::Catcher | Role::Umpire => false,
        };
        Who {
            role,
            team,
            number,
            child,
            seed,
            look: look(seed, child, Skins::EVERYONE),
            hand: if left && roll(seed, 41) < LEFT {
                -1.0
            } else {
                1.0
            },
        }
    }

    pub(super) fn umpire(seed: u64) -> Who {
        let number = (roll(seed, 7) * UMPIRES as f32) as usize % UMPIRES;
        Who::new(Role::Umpire, UMPIRE, number, false)
    }

    pub fn key(&self) -> Key {
        (self.role, self.team, self.number, self.child)
    }

    /// How large they are, of the usual.
    pub fn size(&self) -> f32 {
        self.look.tall() * if self.child { CHILD } else { 1.0 }
    }

    /// The trunk, from hips at the origin.
    fn torso(&self) -> Torso {
        let size = self.size();
        Torso::new(Vec3::ZERO, Vec3::Y * TRUNK_M * size, size, self.look.build)
    }

    pub(super) fn build(&self) -> motion::Build {
        let torso = self.torso();
        motion::Build {
            size: self.size(),
            shoulders: [-1.0, 1.0].map(|side| torso.shoulder(side)),
            neck: torso.neck,
        }
    }

    fn pick(&self, of: &[Rgb], salt: u64) -> Rgb {
        of[(roll(self.seed, salt) * of.len() as f32) as usize % of.len()]
    }

    /// What is on their shirt, chest and back.
    pub(super) fn logo(&self) -> Option<Logo> {
        let company = self.team.checked_sub(STADIUM)?;
        Some(COMPANIES[company].1)
    }

    /// Their clothes, and what they wear on their head.
    fn dress(&self) -> (Clothes, Headgear) {
        let [shirt, below, cap, peak] = match self.team {
            UMPIRE => [[70, 90, 130], [92, 96, 104], BLACK, BLACK],
            STADIUM.. => COMPANIES[self.team - STADIUM].0,
            team => TEAMS[team],
        };
        let logo = self.logo();
        let clothes = Clothes {
            sleeves: 0.42,
            belt: mix(cap, BLACK, 0.3),
            logo,
            back: logo,
            ..Clothes::new(shirt, below, BLACK)
        };
        let hat = match self.role {
            Role::Catcher | Role::Umpire => Hat::Mask,
            Role::Batter => Hat::Helmet,
            Role::Pitcher | Role::Fielder => Hat::Peak,
        };
        let band = if hat == Hat::Mask { BLACK } else { peak };
        (clothes, Headgear::new(hat, cap).banded(band))
    }

    /// What they are drawn as, of the peoples who live there.
    pub fn shape(&self, skins: Skins) -> Shape {
        let look = look(self.seed, self.child, skins);
        let size = self.size();
        let (clothes, worn) = self.dress();
        let dressed = (&clothes, look.skin());
        let torso = self.torso();
        let pads = (self.role == Role::Catcher).then_some(mix(worn.colour, BLACK, 0.25));
        let mut upper = Layers::default();
        trunk(&mut upper, &torso, &clothes);
        if let Some(pads) = pads {
            for (k, stretch) in [[0.2, 0.44], [0.46, 0.68], [0.7, 0.93]]
                .into_iter()
                .enumerate()
            {
                torso.draw(upper.of(pads), stretch, PADS_M - 0.003 * (2 - k) as f32);
            }
            if let Some(logo) = clothes.logo {
                // Their shirt is under the pads.
                for back in [false, true] {
                    let on = Print { back, over: PADS_M };
                    torso.print(&mut upper, (Surface::Logo(logo), pads), SHIRT, on);
                }
            }
        }
        let arms = BONES.map(|which| {
            let mut l = Layers::default();
            bone(&mut l, which, size, dressed);
            l.mesh()
        });
        let legs = BONES.map(|which| {
            let mut l = Layers::default();
            leg_bone(&mut l, which, size, dressed);
            if let (Some(pads), Bone::Fore) = (pads, which) {
                shin_guard(&mut l, pads, size);
            }
            l.mesh()
        });
        let mut shoe = Layers::default();
        flat_shoe(&mut shoe, size, clothes.shoes, worn.colour);
        let leather = self.pick(&LEATHER, 42);
        let glove = match self.role {
            Role::Pitcher | Role::Fielder => Some(glove(leather, self.hand, size)),
            Role::Catcher => Some(mitt(leather, size)),
            Role::Batter | Role::Umpire => None,
        };
        Shape {
            trunk: upper.mesh(),
            arms,
            legs,
            shoe: shoe.mesh(),
            glove,
            bat: (self.role == Role::Batter).then(|| bat(self.pick(&BATS, 43), size)),
            head: Head {
                size: if self.child { CHILD_HEAD } else { 1.0 },
                ..Head::new(look, worn, torso.neck, self.seed)
            },
        }
    }
}

/// Over the knee and down the shin of half a leg along `x`.
fn shin_guard(l: &mut Layers, colour: Rgb, size: f32) {
    let shell = l.on(Surface::Plain, colour);
    let along = [
        (-0.02, 0.07),
        (0.0, 0.092),
        (0.05, 0.094),
        (0.09, 0.082),
        (0.36, 0.07),
    ];
    let along = along.map(|(x, r)| (Vec3::X * x * size, r * size));
    cord(shell, &along, 10);
}

/// A fielder's glove about the hand in it: its fingers along `x`, its pocket to `z`, and its thumb
/// to `y` for someone who throws with the right `hand`.
fn glove(leather: Rgb, hand: f32, size: f32) -> Mesh {
    let mut l = Layers::default();
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y * hand, z) * size;
    let hide = l.of(leather);
    ball(
        hide,
        v(0.055, 0.0, -0.005),
        Vec3::new(0.095, 0.082, 0.045) * size,
        [6, 12],
    );
    for (k, y) in [-0.066_f32, -0.024, 0.018, 0.058].into_iter().enumerate() {
        let long = [0.2, 0.235, 0.24, 0.22][k];
        let finger = [
            (v(0.09, 0.9 * y, 0.0), 0.027 * size),
            (v(0.16, 1.1 * y, 0.004), 0.028 * size),
            (v(long, 1.2 * y, 0.03), 0.022 * size),
        ];
        cord(hide, &finger, 7);
    }
    let thumb = [
        (v(0.02, 0.06, 0.0), 0.03 * size),
        (v(0.09, 0.118, 0.02), 0.029 * size),
        (v(0.17, 0.134, 0.048), 0.022 * size),
    ];
    cord(hide, &thumb, 7);
    let dark = l.of(mix(leather, BLACK, 0.4));
    // The web between the thumb and the first finger, and the pocket.
    ball(
        dark,
        v(0.155, 0.098, 0.028),
        Vec3::new(0.06, 0.034, 0.012) * size,
        [5, 8],
    );
    ball(
        dark,
        v(0.08, 0.02, 0.03),
        Vec3::new(0.062, 0.056, 0.016) * size,
        [5, 9],
    );
    l.mesh()
}

/// A catcher's: one round pad with a deep pocket.
fn mitt(leather: Rgb, size: f32) -> Mesh {
    let mut l = Layers::default();
    let centre = Vec3::new(0.1, 0.01, 0.0) * size;
    let pad = l.of(leather);
    ball(
        pad,
        centre - Vec3::Z * 0.01 * size,
        Vec3::new(0.15, 0.142, 0.045) * size,
        [7, 14],
    );
    let rim: Vec<(Vec3, f32)> = (0..=18)
        .map(|k| {
            let (s, c) = (std::f32::consts::TAU * k as f32 / 18.0).sin_cos();
            (
                centre + Vec3::new(0.124 * c, 0.116 * s, 0.022) * size,
                0.034 * size,
            )
        })
        .collect();
    cord(pad, &rim, 7);
    let dark = l.of(mix(leather, BLACK, 0.4));
    ball(
        dark,
        centre + Vec3::Z * 0.024 * size,
        Vec3::new(0.095, 0.088, 0.014) * size,
        [5, 10],
    );
    l.mesh()
}

/// A bat along `x` from its knob, about the upper hand on it.
fn bat(colour: Rgb, size: f32) -> Mesh {
    let mut l = Layers::default();
    let at = |along: &[(f32, f32)]| -> Vec<(Vec3, f32)> {
        along
            .iter()
            .map(|&(x, r)| (Vec3::X * x * size, r * size))
            .collect()
    };
    let wood = l.on(Surface::Plain, colour);
    let barrel = [
        (0.05, 0.0155),
        (0.22, 0.018),
        (0.36, 0.027),
        (0.48, 0.037),
        (0.64, 0.039),
        (0.68, 0.034),
        (0.7, 0.02),
    ];
    cord(wood, &at(&barrel), 10);
    let grip = l.on(Surface::Weave, mix(colour, BLACK, 0.7));
    cord(
        grip,
        &at(&[
            (-0.17, 0.027),
            (-0.155, 0.027),
            (-0.145, 0.0165),
            (0.06, 0.0165),
        ]),
        9,
    );
    l.mesh()
}

/// The ball, about its middle.
pub fn baseball() -> Mesh {
    let mut l = Layers::default();
    ball(
        l.on(Surface::Plain, BALL),
        Vec3::ZERO,
        Vec3::splat(BALL_M),
        [8, 12],
    );
    l.mesh()
}
