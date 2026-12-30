//! People at work on a wooden ship that has been hauled out: caulkers, who drive strands of oakum
//! into the seams between her planks with a mallet and an iron, those who roll the oakum for them,
//! and those who melt the pitch that seals it.
//!
//! A [`Caulker`] is the [`people`](crate::people)'s own figure in a pose of the trade. The mallet
//! is apart from the body, and [`Caulker::mallet`] swings it.

use bevy_math::prelude::*;
use bevy_mesh::Mesh;

use crate::people::figure::{self, Clothes, Pose};
use crate::people::{
    Curl, Figure, Folk, Gaze, Hat, Head, Headgear, Layers, Length, Look, Mind, Rgb, Skins, roll,
};
use crate::taper;

/// What someone in the yard is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Task {
    /// Driving oakum into a seam at breast height.
    Caulk,
    /// The same at a low seam, on one knee.
    Kneel,
    /// Rolling oakum into strands, seated on a block.
    Roll,
    /// Stirring a kettle of pitch, [`KETTLE_M`] ahead.
    Stir,
}

/// When someone is at work, which sets who is in the trade and what they wear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Era {
    /// The age of sail, when they were men.
    Sail,
    /// Today, when women are among them.
    Today,
}

/// Someone at work, facing `+x` in their own frame, their right to `+z`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caulker {
    /// The ground between their feet, in the space of the yard they are in.
    pub feet: Vec3,
    /// The turn about `y` from their own frame to that space.
    pub yaw: f32,
    pub task: Task,
    pub era: Era,
    /// Sets who they are.
    pub seed: u64,
}

/// How far ahead (m) of a caulker's feet the seam is.
pub const SEAM_M: f32 = 0.66;
/// How far ahead (m) of who stirs it the middle of the kettle is.
pub const KETTLE_M: f32 = 0.95;
/// Where the hips of someone who stands, or kneels, are over the ground.
const STAND_M: f32 = 0.89;
const KNEEL_M: f32 = 0.44;
/// How far (radians) the mallet is drawn back, and the blows in a second.
const DRAWN_BACK: f32 = 0.62;
const BLOWS: f32 = 1.7;

const STEEL: Rgb = [118, 118, 122];
const OAK: Rgb = [156, 112, 66];
const IRON: Rgb = [54, 52, 54];
const OAKUM: Rgb = [184, 158, 108];
const LEATHER: Rgb = [58, 42, 32];

/// Someone's meshes.
pub struct Art {
    pub figure: Figure,
    /// The mallet about the hand that holds it, and where that is in their frame.
    pub mallet: Option<(Mesh, Vec3)>,
}

impl Task {
    fn strikes(self) -> bool {
        matches!(self, Task::Caulk | Task::Kneel)
    }
}

impl Caulker {
    fn look(&self) -> Look {
        // The year sets the spectacles.
        let (women, year) = match self.era {
            Era::Sail => (0.0, 1857),
            Era::Today => (0.4, 2026),
        };
        // The trade in Baltimore was its Black shipwrights'.
        let folk = Folk {
            skin: Skins::of([70, 100]),
            ..Folk::everyone(year).women(women)
        };
        let look = Look::new(self.seed, folk);
        let curl = match look.curl {
            Curl::Straight | Curl::Coily => Curl::Coily,
            Curl::Wavy | Curl::Curly => Curl::Curly,
        };
        let longest = match self.era {
            Era::Sail => Length::Short,
            Era::Today => Length::Shoulder,
        };
        Look {
            curl,
            length: look.length.min(longest),
            ..look
        }
    }

    fn pick<T: Copy>(&self, salt: u64, of: &[T]) -> T {
        of[(roll(self.seed, salt) * of.len() as f32) as usize]
    }

    fn dress(&self) -> (Clothes, Headgear) {
        let old = self.era == Era::Sail;
        let (shirts, trousers): (&[Rgb], &[Rgb]) = if old {
            (
                &[
                    [222, 212, 188],
                    [142, 62, 52],
                    [104, 126, 150],
                    [176, 160, 130],
                    [198, 190, 176],
                ],
                &[[92, 74, 58], [74, 72, 76], [120, 104, 82], [66, 78, 98]],
            )
        } else {
            (
                &[
                    [226, 122, 44],
                    [70, 116, 168],
                    [214, 214, 208],
                    [84, 142, 96],
                    [196, 64, 56],
                ],
                &[[62, 84, 126], [150, 118, 76], [62, 64, 70]],
            )
        };
        let mut clothes = Clothes::new(self.pick(31, shirts), self.pick(32, trousers), LEATHER);
        clothes.sleeves = self.pick(33, &[0.45, 0.5, 0.9]);
        let hats: &[Headgear] = &if old {
            [
                Headgear::new(Hat::Cap, [84, 78, 72]),
                Headgear::new(Hat::Wide(8), [206, 180, 120]),
                Headgear::new(Hat::Knit, [150, 48, 42]),
                Headgear::BARE,
            ]
        } else {
            [
                Headgear::new(Hat::Peak, [36, 60, 104]),
                Headgear::new(Hat::Knit, [214, 150, 40]),
                Headgear::new(Hat::Peak, [186, 52, 46]),
                Headgear::BARE,
            ]
        };
        (clothes, self.pick(34, hats))
    }

    /// Where the right hand is that holds the mallet, by where the hips are.
    fn grip(&self, size: f32) -> Vec3 {
        let hips = if self.task == Task::Kneel {
            KNEEL_M
        } else {
            STAND_M
        };
        Vec3::new(0.3, (hips + 0.12) * size, 0.17)
    }

    /// How high (m) over their feet the seam is that they work at.
    pub fn seam_m(&self) -> f32 {
        let size = self.look().tall();
        self.grip(size).y + MALLET_M
    }

    fn pose(&self, size: f32) -> Pose {
        let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let seam = self.grip(size).y + MALLET_M;
        let (hips, lean, hands, ankles) = match self.task {
            Task::Caulk => (
                v(-0.04, STAND_M, 0.0),
                0.09,
                [v(0.5, seam - 0.01, -0.03), self.grip(size)],
                [v(0.14, 0.08, -0.15), v(-0.2, 0.08, 0.17)],
            ),
            Task::Kneel => (
                v(-0.12, KNEEL_M, 0.0),
                0.16,
                [v(0.5, seam - 0.01, -0.03), self.grip(size)],
                [v(0.16, 0.08, -0.17), v(-0.5, 0.1, 0.13)],
            ),
            Task::Roll => (
                v(0.0, 0.52, 0.0),
                0.08,
                [v(0.36, 0.66, -0.11), v(0.3, 0.68, 0.14)],
                [v(0.44, 0.08, -0.17), v(0.4, 0.08, 0.17)],
            ),
            Task::Stir => (
                v(-0.02, STAND_M, 0.0),
                0.07,
                [v(0.46, 1.08, -0.06), v(0.34, 1.27, 0.12)],
                [v(0.1, 0.08, -0.16), v(-0.14, 0.08, 0.16)],
            ),
        };
        let hips = hips * size;
        Pose {
            hips,
            neck: hips + v(lean, 0.51, 0.0) * size,
            hands,
            ankles,
            knees: Vec3::new(1.0, 0.25, 0.0),
            size,
        }
    }

    /// Draws them.
    pub fn art(&self) -> Art {
        let look = self.look();
        let size = look.tall();
        let (clothes, worn) = self.dress();
        let pose = self.pose(size);
        let mut l = figure::body(&look, &clothes, &pose);
        let grip = self.grip(size);
        match self.task {
            Task::Caulk | Task::Kneel => iron(&mut l, grip.y + MALLET_M),
            Task::Roll => oakum(&mut l, pose.hands),
            Task::Stir => {
                let [low, high] = pose.hands;
                let way = (low - high).normalize();
                let pole = l.of(OAK);
                taper(pole, high - way * 0.25, high + way * 0.95, 0.018, 0.022);
            }
        }
        // They look at what their hands do.
        let down = if self.task == Task::Caulk {
            -0.16
        } else {
            -0.42
        };
        let rest = Gaze {
            right: 0.0,
            up: down,
        };
        let head = Head {
            size,
            mind: Mind::new(self.seed, rest),
            ..Head::new(look, worn, pose.neck, self.seed)
        };
        let figure = Figure {
            body: l.mesh(),
            head,
        };
        let mallet = self.task.strikes().then(|| (mallet().mesh(), grip));
        Art { figure, mallet }
    }

    /// Where they are, in the space of the yard.
    pub fn place(&self) -> (Vec3, Quat) {
        (self.feet, Quat::from_rotation_y(self.yaw))
    }

    /// The mallet's turn at `t` (s) about the hand, from where it meets the iron: a run of blows,
    /// then a rest while the iron is moved along the seam.
    pub fn mallet(&self, t: f32) -> Quat {
        let own = |salt| roll(self.seed, salt);
        let beat = t * BLOWS * (0.9 + 0.2 * own(41)) + 20.0 * own(42);
        let run = 7.0 + (4.0 * own(43)).floor();
        let share = if beat.rem_euclid(run + 3.0) < run {
            // Drawn back slowly, then down fast.
            let at = beat.fract();
            if at < 0.7 {
                (std::f32::consts::FRAC_PI_2 * at / 0.7).sin()
            } else {
                1.0 - ((at - 0.7) / 0.3).powi(2)
            }
        } else {
            0.0
        };
        Quat::from_rotation_z(DRAWN_BACK * share)
    }
}

/// How far (m) the middle of the mallet's head is over the hand.
const MALLET_M: f32 = 0.3;

/// A caulker's mallet: a long, slender head bound with steel rings, whose blow rings out.
fn mallet() -> Layers {
    let mut l = Layers::default();
    let head = Vec3::new(0.0, MALLET_M, -0.17);
    taper(l.of(OAK), Vec3::new(0.0, -0.05, 0.02), head, 0.014, 0.013);
    let x = |x: f32| head + Vec3::X * x;
    taper(l.of(OAK), x(-0.17), x(0.17), 0.028, 0.028);
    for at in [-0.16, -0.07, 0.07, 0.16] {
        l.of(STEEL).prism(x(at - 0.014), x(at + 0.014), 0.034);
    }
    l
}

/// The iron, held to the seam at the height `seam`, with the strand of oakum it drives home.
fn iron(l: &mut Layers, seam: f32) {
    let at = |x: f32, z: f32| Vec3::new(x, seam, z);
    let steel = l.of(IRON);
    taper(steel, at(0.475, 0.0), at(0.6, 0.0), 0.017, 0.013);
    steel.cuboid(at(0.62, 0.0), Vec3::new(0.08, 0.012, 0.06), Quat::IDENTITY);
    taper(l.of(OAKUM), at(0.655, 0.0), at(0.655, -0.42), 0.014, 0.012);
    let tail = Vec3::new(0.6, seam - 0.5, -0.46);
    taper(l.of(OAKUM), at(0.655, -0.42), tail, 0.012, 0.01);
}

/// The block they sit on, the strand between their hands and the heap it comes from.
fn oakum(l: &mut Layers, [left, right]: [Vec3; 2]) {
    let seat = Vec3::new(-0.02, 0.19, 0.0);
    l.of(OAK)
        .cuboid(seat, Vec3::new(0.36, 0.38, 0.46), Quat::IDENTITY);
    let strand = l.of(OAKUM);
    let mid = left.midpoint(right) - Vec3::Y * 0.02;
    taper(strand, left, mid, 0.02, 0.026);
    taper(strand, mid, right, 0.026, 0.02);
    taper(strand, right, Vec3::new(0.34, 0.03, 0.42), 0.018, 0.018);
    crate::oval(
        strand,
        Vec3::new(0.3, 0.05, 0.52),
        Vec3::new(0.24, 0.1, 0.2),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_mesh::VertexAttributeValues;

    const TASKS: [Task; 4] = [Task::Caulk, Task::Kneel, Task::Roll, Task::Stir];

    fn one(task: Task, era: Era, seed: u64) -> Caulker {
        Caulker {
            feet: Vec3::ZERO,
            yaw: 0.0,
            task,
            era,
            seed,
        }
    }

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(p)) => p.iter().map(|&p| Vec3::from(p)).collect(),
            _ => panic!("a mesh has positions"),
        }
    }

    /// Their shoes are on the ground, their hands within reach, and only the oakum touches the
    /// ship.
    #[test]
    fn they_stand_on_the_ground_within_reach_of_the_seam() {
        for (task, seed) in TASKS.into_iter().flat_map(|t| (0..16).map(move |s| (t, s))) {
            let who = one(task, Era::Sail, seed);
            let size = who.look().tall();
            let pose = who.pose(size);
            let torso = pose.torso(who.look().build);
            for (hand, side) in pose.hands.into_iter().zip([-1.0, 1.0]) {
                let reach = torso.shoulder(side).distance(hand);
                assert!(reach < figure::ARM_M * size, "{task:?} {seed}: {reach}");
            }
            for ankle in pose.ankles {
                let leg = pose.hips.distance(ankle);
                assert!(leg < 0.12 + figure::LEG_M * size, "{task:?} {seed}: {leg}");
            }
            let body = points(&who.art().figure.body);
            let low = body.iter().fold(f32::INFINITY, |low, p| low.min(p.y));
            assert!((-0.08..0.05).contains(&low), "{task:?} {seed}: {low}");
            if task.strikes() {
                assert!(body.iter().all(|p| p.x < SEAM_M + 0.02), "{task:?} {seed}");
            }
        }
    }

    /// The mallet falls on the head of the iron and is never driven through it.
    #[test]
    fn the_mallet_meets_the_iron() {
        for (task, seed) in [(Task::Caulk, 1), (Task::Kneel, 2), (Task::Caulk, 3)] {
            let who = one(task, Era::Sail, seed);
            let (mesh, hand) = who.art().mallet.expect("a caulker has a mallet");
            let face = |t: f32| {
                points(&mesh)
                    .into_iter()
                    .map(|p| hand + who.mallet(t) * p)
                    .fold(f32::NEG_INFINITY, |far, p| far.max(p.x))
            };
            let blows: Vec<f32> = (0..2000).map(|k| face(k as f32 * 0.01)).collect();
            let most = blows.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let least = blows.iter().copied().fold(f32::INFINITY, f32::min);
            assert!((0.46..0.5).contains(&most), "{most}");
            assert!(least < most - 0.12, "{least}");
        }
        assert!(one(Task::Stir, Era::Sail, 4).art().mallet.is_none());
    }

    #[test]
    fn the_trade_is_black_baltimores_and_women_join_it() {
        let crew = |era| (0..200).map(move |seed| one(Task::Caulk, era, seed).look());
        let women = |era| {
            crew(era)
                .filter(|l| l.build == crate::people::Build::Woman)
                .count()
        };
        assert_eq!(women(Era::Sail), 0);
        assert!(women(Era::Today) > 50);
        for look in crew(Era::Sail).chain(crew(Era::Today)) {
            assert!(f32::from(look.tone) >= 0.65 * f32::from(crate::people::TONE_COUNT - 1));
        }
    }
}
