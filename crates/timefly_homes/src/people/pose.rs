//! How someone in a room holds themselves, and how they move at what they are doing.

use std::f32::consts::TAU;
use timefly_core::ease::smooth_f32;

use bevy_math::{Isometry3d, Mat3, Quat, Vec2, Vec3};
use bevy_mesh::Mesh;
use timefly_core::culture::hominins::Hominin;
use timefly_geom::{Builder, taper};
use timefly_people::figure::{ARM_M, BONES, Bone, Elbow, Pose, bone, leg, trunk};
use timefly_people::shape::{ball, cord, lathe};
use timefly_people::{Baby, Build, Gaze, Head, Layers, Look, Mind, Rgb, Surface, roll};
use timefly_wording::books::Print;

use super::dress::Dress;
use super::{Doing, To};
use crate::patch::{Solid, Stand, Tint};

mod book;
mod joint;
mod news;

pub(super) use book::Book;
pub use joint::CUTS;
pub(super) use news::News;

/// How large a child is of a grown-up, and its head.
pub(super) const CHILD: f32 = 0.74;
const CHILD_HEAD: f32 = 0.84;
/// How high the ankles are over the soles (m).
const SOLE_M: f32 = 0.08;
/// From the hips to the foot of the neck (m), and how high the hips are over a seat.
const TRUNK_M: f32 = 0.51;
const LAP_M: f32 = 0.075;
/// The hips of someone standing (m).
const TALL_M: f32 = 0.89;
/// A mouth from the foot of the neck.
const MOUTH: Vec3 = Vec3::new(0.12, 0.09, 0.0);

/// A thing in someone's hands, which moves with them.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Prop {
    /// The pad of a game, between both.
    Pad,
    Spoon,
    Chopsticks,
    /// To stir a pot.
    Ladle,
    /// With meat on its end.
    Skewer,
    Book,
    Newspaper,
    Pen,
    /// Scissors, in the right hand.
    Scissors,
    /// A dentist's little mirror.
    Mirror,
    Hammer,
    Cleaver,
    /// A round pebble to strike flakes off a stone with.
    Pebble,
}

/// What is heard of someone's work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Noise {
    /// Their hammer on the iron.
    Anvil,
    /// Their cleaver on the block.
    Cleaver,
    /// Their scissors, once.
    Snip,
}

/// What is printed on something to read: where it goes, and the sheet that has it.
#[derive(Clone, Debug)]
pub struct Printed {
    pub print: Print,
    pub mesh: Mesh,
}

/// What someone is drawn as, in parts that move, but for the head.
#[derive(Clone, Debug)]
pub struct Shape {
    /// What keeps still: their legs, and what they have before them.
    pub still: Mesh,
    /// Their trunk, about the hips.
    pub trunk: Mesh,
    /// Half an arm each, as [`BONES`] has them.
    pub bones: [Mesh; 2],
    /// What they hold.
    pub held: Option<Mesh>,
    /// The words on that, if it is a newspaper, or its cover, if it is a book.
    pub words: Option<Printed>,
    /// The joint a butcher slices, and one of its [`CUTS`] across it and one along it.
    pub joint: Option<[Mesh; 3]>,
}

/// Someone in a home, in the building's axes: where they are, and how they move.
#[derive(Clone, Debug)]
pub struct Person {
    pub doing: Doing,
    pub seed: u64,
    /// Where they are, and how they are turned from their own axes.
    pub at: Isometry3d,
    pub hips: Vec3,
    /// Their head, from the hips.
    pub head: Head,
    pub held: Option<Prop>,
    /// The baby they have, if they are one of the few with one.
    pub baby: Option<Baby>,
    /// What the fly can't pass of them.
    pub solid: Solid,
    /// The light where they are.
    pub light: Tint,
    /// From the hips.
    shoulders: [Vec3; 2],
    size: f32,
    /// Where their hands are when they rest.
    rest: [Vec3; 2],
    /// Where what they are at is: the pot, the bowl, the keys.
    work: Vec3,
    /// How far (radians) they lean back.
    back: f32,
}

/// Who someone is, and what they have on.
pub(super) struct Who {
    pub seed: u64,
    pub look: Look,
    pub dress: Dress,
}

/// What there is about someone, for [`Person::new`].
pub(super) struct Scene {
    pub at: Isometry3d,
    pub to: To,
    pub doing: Doing,
    /// What they look at, in their own axes.
    pub sees: Option<Vec3>,
    pub chopsticks: bool,
    pub pot: Rgb,
    /// What they read if it is no book, and which book it is otherwise, if it has a cover.
    pub news: Option<News>,
    pub book: Option<Book>,
}

/// How someone is folded up: where their hips and neck are, and their legs, over the floor.
struct Fold {
    hips: Vec3,
    neck: Vec3,
    ankles: [Vec3; 2],
    /// The way each knee bends.
    knees: [Vec3; 2],
}

fn both(x: f32, y: f32, z: f32) -> [Vec3; 2] {
    [Vec3::new(x, y, -z), Vec3::new(x, y, z)]
}

fn fold(to: To, size: f32, tall: f32) -> Fold {
    let up = TRUNK_M * tall * size;
    match to {
        To::Sit(seat) | To::Table { seat, .. } | To::Desk { seat, .. } | To::Piano { seat, .. } => {
            let hips = Vec3::Y * (seat + LAP_M);
            // The thighs level, so that they lie on the seat and not in it.
            let foot = (hips.y - 0.44 * size).max(SOLE_M * size);
            Fold {
                hips,
                neck: hips + Vec3::new(0.02, up, 0.0),
                ankles: both(0.45 * size, foot, 0.12 * size),
                knees: [Vec3::new(1.0, 1.0, 0.0); 2],
            }
        }
        To::Ground { seat, .. } => crossed(seat, size, up),
        To::Fire(_) => crossed(0.0, size, up),
        To::Wheel { seat, .. } => {
            let hips = Vec3::Y * (seat + LAP_M);
            Fold {
                hips,
                neck: hips + Vec3::new(0.05, up, 0.0),
                // Either side of the wheel.
                ankles: both(0.4, SOLE_M + 0.1, 0.3),
                knees: [-1.0, 1.0].map(|side| Vec3::new(0.4, 1.0, 0.8 * side)),
            }
        }
        To::Chair { seat, back } => {
            let hips = Vec3::Y * (seat + LAP_M);
            // The farther the chair leans back the straighter their legs are.
            let (ahead, down) = (0.42 + 0.5 * back, 0.42 - 0.36 * back);
            Fold {
                hips,
                neck: hips + Vec3::Y * up,
                ankles: both(ahead * size, hips.y - down * size, 0.1 * size),
                knees: [Vec3::new(1.0, 1.0, 0.0); 2],
            }
        }
        To::Stove(_) | To::Counter { .. } | To::Tend(_) | To::Strike { .. } => {
            let hips = Vec3::Y * TALL_M * size;
            let [left, right] = both(0.02, SOLE_M * size, 0.12 * size);
            Fold {
                hips,
                neck: hips + Vec3::new(0.03, up, 0.0),
                ankles: [left, right - Vec3::X * 0.05],
                knees: [Vec3::X; 2],
            }
        }
        // On their back: x is up and y the way to the pillow, from under the hips.
        To::Bed { .. } => {
            let hips = Vec3::X * 0.09 * size;
            Fold {
                hips,
                neck: hips + Vec3::new(0.1, up, 0.0),
                ankles: both(0.09, -0.8 * size, 0.09 * size),
                knees: [Vec3::X; 2],
            }
        }
    }
}

fn crossed(seat: f32, size: f32, up: f32) -> Fold {
    let hips = Vec3::Y * (seat + 0.1 * size);
    let [left, right] = both(0.31 * size, seat + 0.07 * size, 0.1 * size);
    Fold {
        hips,
        neck: hips + Vec3::new(0.04, up, 0.0),
        // Each foot is on the other's side.
        ankles: [right, left + Vec3::X * 0.09 * size],
        knees: [-1.0, 1.0].map(|side| Vec3::new(0.35, 0.12, side)),
    }
}

/// How long (s) a blow of a hammer or a cleaver takes, and which part of it is over when it lands.
const BLOW_S: f32 = 1.25;
const STRUCK: f32 = 0.8;
/// How often (s) scissors snip.
const SNIP_S: f32 = 0.88;

/// How many blows a smith strikes on end, and how long it is from the first of them to the first of
/// the next few, in blows.
const FORGING: [f32; 2] = [5.0, 7.0];

/// From 0 up to 1 and back in a `share` of each `every` seconds; 0 for the rest of them.
fn now_and_then(t: f32, every: f32, share: f32) -> f32 {
    let at = (t / every).rem_euclid(1.0) / share;
    if at >= 1.0 {
        return 0.0;
    }
    let up = (1.0 - (2.0 * at - 1.0).abs()) * 2.4;
    smooth_f32(up)
}

impl Person {
    pub(super) fn new(who: &Who, scene: &Scene) -> (Person, Shape) {
        let Who { seed, look, dress } = who;
        let child = look.build == Build::Child;
        let stature = if look.kind == Hominin::Floresiensis {
            look.tall()
        } else {
            1.0
        };
        let size = (if child { CHILD } else { 1.0 }) * stature;
        let Scene { to, doing, .. } = *scene;
        let fold = fold(
            to,
            size,
            if look.kind == Hominin::Floresiensis {
                1.0
            } else {
                look.tall()
            },
        );
        let pose = Pose {
            hips: fold.hips,
            neck: fold.neck,
            hands: [Vec3::ZERO; 2],
            ankles: fold.ankles,
            knees: fold.knees[1],
            size,
        };
        let torso = pose.torso_of(look.build, look.kind);
        let clothes = &dress.clothes;
        let dressed = (clothes, look.skin());
        let mut still = Layers::default();
        // Under a cover nobody sees their legs.
        if !doing.in_bed() {
            for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
                let hip = fold.hips + Vec3::Z * side * 0.088 * size;
                leg(
                    &mut still,
                    hip,
                    fold.ankles[k],
                    fold.knees[k],
                    size,
                    dressed,
                );
            }
            if let Some(cloth) = dress.skirt {
                skirt(&mut still, cloth, to, &fold, size);
            }
            if let Some(cloth) = dress.apron {
                apron(&mut still, cloth, &fold, (size, dress.skirt.is_some()));
            }
        }
        let mut upper = Layers::default();
        trunk(&mut upper, &torso, clothes);
        let (mut rest, work) = hands(doing, to, &fold, size);
        let news = scene.news.filter(|_| doing == Doing::Read);
        if let Some(news) = news {
            rest = news.hands().map(|hand| fold.hips + hand);
        }
        if let Some(held) = clothes.baby.and_then(|b| b.held()) {
            rest = held.map(|hand| fold.hips + hand);
        }
        lay(&mut still, scene, &fold, work, size, dress.mending);
        let mut about = Layers::default();
        about.append_with(&upper, |p| p - fold.hips);
        let bones = BONES.map(|which| {
            let mut half = Layers::default();
            bone(&mut half, which, size, dressed);
            half.mesh()
        });
        let neck = fold.neck - fold.hips;
        let ahead = if news.is_some() {
            OVER_NEWS
        } else {
            looks(doing)
        };
        let sees = scene.sees.map_or(ahead, |at| {
            let way = at - fold.neck - Vec3::Y * 0.2 * size;
            Gaze {
                right: way.z.atan2(way.x),
                up: way.y.atan2(Vec2::new(way.x, way.z).length()),
            }
        });
        let mind = Mind::new(*seed, sees);
        let head = Head {
            size: (if child { CHILD_HEAD } else { 1.0 })
                * if look.kind == Hominin::Floresiensis {
                    stature.max(0.70)
                } else {
                    1.0
                },
            mind: Mind {
                // The one thing that nobody minds in their sleep.
                notices_m: if doing == Doing::Sleep {
                    0.0
                } else {
                    mind.notices_m
                },
                ..mind
            },
            ..Head::new(*look, dress.worn, neck, *seed)
        };
        let held = prop(scene);
        let mut paper = Layers::default();
        let words = match held {
            Some(Prop::Newspaper) => news.map(|news| news.draw(&mut paper, fold.hips, *seed)),
            Some(Prop::Book) => book::draw(&mut paper, rest, scene.book),
            _ => None,
        };
        let shape = Shape {
            still: still.mesh(),
            trunk: about.mesh(),
            bones,
            held: held.map(|p| match p {
                Prop::Newspaper | Prop::Book => paper.mesh(),
                p => drawn(p, work, rest),
            }),
            words,
            joint: (doing == Doing::Chop).then(joint::drawn),
        };
        let person = Person {
            doing,
            seed: *seed,
            at: scene.at,
            hips: fold.hips,
            head,
            held,
            baby: clothes.baby,
            solid: solid(scene.at, to, &fold, (size, clothes.baby)),
            light: [1.0; 3],
            shoulders: [-1.0, 1.0].map(|side| torso.shoulder(side) - fold.hips),
            size,
            rest,
            work,
            back: if let To::Chair { back, .. } = to {
                back
            } else {
                0.0
            },
        };
        (person, shape)
    }

    /// From where to where before their hips (m) their baby is.
    pub(super) fn baby_reach(&self) -> Option<[f32; 2]> {
        self.baby.map(|baby| match baby {
            Baby::Expected => [0.1, 0.27],
            Baby::Front(_) => [0.1, 0.32],
            Baby::Back(_) => [-0.34, -0.1],
        })
    }

    /// The seconds of someone's own clock: no two move together.
    fn own(&self, t: f32) -> f32 {
        t + 100.0 * roll(self.seed, 81)
    }

    /// Where the trunk is, with the head on it.
    pub fn trunk_at(&self, t: f32) -> Isometry3d {
        let t = self.own(t);
        let breath = (TAU * t / 4.2).sin();
        // Forward is less than nothing.
        let lean = match self.doing {
            Doing::Play => -0.12 - 0.1 * now_and_then(t, 9.0, 0.35) + 0.012 * breath,
            Doing::Music => -0.05 + 0.05 * (TAU * t / 3.1).sin(),
            Doing::Eat => -0.05 - 0.07 * now_and_then(t, 5.0, 0.5),
            Doing::Cook | Doing::Write | Doing::Type | Doing::Mend => -0.07 + 0.008 * breath,
            Doing::Trim | Doing::Treat | Doing::Throw => -0.09 + 0.02 * (TAU * t / 7.3).sin(),
            Doing::Hammer => -0.06 - 0.1 * (1.0 - self.raised(t)),
            Doing::Chop => -0.06 - 0.1 * (1.0 - self.raised(t)) - 0.24 * joint::leans(t),
            Doing::Wait | Doing::Browse => 0.02 * (TAU * t / 8.7).sin(),
            Doing::Warm => -0.13 + 0.03 * (TAU * t / 8.3).sin(),
            Doing::Knap => -0.12 + 0.008 * breath,
            Doing::Talk => -0.03 - 0.05 * now_and_then(t, 7.0, 0.5),
            Doing::Serve => -0.06 * now_and_then(t, 11.0, 0.4),
            // The head on a rest, and the lap where it is.
            Doing::Groomed | Doing::Treated => self.back,
            Doing::Sleep | Doing::Rest => 0.012 * breath,
            _ => 0.012 * breath,
        };
        Isometry3d::new(self.hips, Quat::from_rotation_z(lean))
    }

    /// Where their hands are.
    pub fn hands(&self, t: f32) -> [Vec3; 2] {
        let trunk = self.trunk_at(t);
        let want = self.wanted(self.own(t));
        // No farther than their arms are long.
        [0, 1].map(|side| {
            let shoulder = trunk * self.shoulders[side];
            shoulder + (want[side] - shoulder).clamp_length_max(1.04 * ARM_M * self.size)
        })
    }

    /// Where their hands would be, were their arms long enough, at a time of their own.
    fn wanted(&self, t: f32) -> [Vec3; 2] {
        let [mut left, mut right] = self.rest;
        let wave = |every: f32| (TAU * t / every).sin();
        match self.doing {
            Doing::Play => {
                let bounce = Vec3::Y * 0.012 * wave(0.7) * now_and_then(t, 4.0, 0.7);
                let (s, c) = self.steer(t).sin_cos();
                let half = (right.z - left.z) / 2.0;
                let mid = left.midpoint(right) + bounce;
                let off = Vec3::new(0.0, -s, c) * half;
                (left, right) = (mid - off, mid + off);
            }
            Doing::Cook => {
                let (s, c) = (TAU * t / 1.9).sin_cos();
                right += Vec3::new(c, 0.0, s) * 0.045;
            }
            Doing::Roast => right += Vec3::new(0.0, 0.02 * wave(3.0), 0.02 * wave(4.3)),
            Doing::Eat => right = right.lerp(self.at_mouth(), self.bite(t)),
            Doing::Read => {
                // Nobody lets go of a newspaper.
                let turns = if self.held == Some(Prop::Newspaper) {
                    0.0
                } else {
                    now_and_then(t, 8.0, 0.16)
                };
                right += Vec3::new(-0.02, 0.06, -0.2) * turns * self.size;
                let drift = Vec3::Y * 0.006 * wave(5.0);
                (left, right) = (left + drift, right + drift);
            }
            Doing::Write => {
                // Along a line and back to the next.
                let line = (t / 6.0).rem_euclid(1.0);
                let along = if line < 0.86 {
                    line / 0.86
                } else {
                    (1.0 - line) / 0.14
                };
                let stroke = Vec3::new(0.006 * wave(0.31), 0.0, 0.004 * wave(0.23));
                right += Vec3::Z * 0.15 * (along - 0.5) + stroke;
            }
            Doing::Type => {
                let taps = |w: f32| 0.014 * (wave(w).max(0.0)) * (1.0 - now_and_then(t, 7.0, 0.3));
                left.y += taps(0.29);
                right.y += taps(0.23);
            }
            Doing::Music => {
                left += Vec3::new(0.0, 0.03 * wave(0.62).max(0.0), 0.08 * wave(4.9));
                right += Vec3::new(0.0, 0.03 * wave(0.37).max(0.0), 0.12 * wave(3.7));
            }
            Doing::Mend => {
                // The needle goes through, and is drawn out to the side.
                let pull = now_and_then(t, 2.6, 0.8);
                right += Vec3::new(0.03, 0.16, 0.2) * pull * self.size;
            }
            Doing::Watch => {
                let to = self.at_mouth() + Vec3::new(0.0, -0.05, -0.03);
                right = right.lerp(to, now_and_then(t, 19.0, 0.18));
            }
            Doing::Sleep | Doing::Rest => {
                let breath = Vec3::X * 0.008 * wave(4.2);
                (left, right) = (left + breath, right + breath);
            }
            Doing::Serve => {
                // Something handed over, or an open hand.
                let gives = now_and_then(t, 11.0, 0.4);
                right += Vec3::new(0.14, 0.17 + 0.03 * wave(1.3), -0.06) * gives * self.size;
            }
            Doing::Wait => {
                // At what they want, where there is a counter before them.
                let points = now_and_then(t, 13.0, 0.25);
                if self.work != Vec3::ZERO {
                    right = right.lerp(self.work + Vec3::new(-0.04, 0.12, 0.16), points);
                } else {
                    // A tap on their knee.
                    right.y += 0.02 * wave(0.6).max(0.0) * points;
                }
            }
            Doing::Browse => {
                // Up to the goods, there for a while, and down again.
                let takes = now_and_then(t, 9.0, 0.5);
                let along = 0.1 * (TAU * (t / 9.0).floor() * 0.37).sin();
                right = right.lerp(self.work + Vec3::new(-0.05, 0.0, 0.12 + along), takes);
            }
            Doing::Trim => {
                // Round the head a lock at a time.
                let (s, c) = (0.9 * (TAU * t / 11.0).sin()).sin_cos();
                let snip = Vec3::new(0.012 * wave(SNIP_S), 0.01 * wave(0.8), 0.0);
                right += Vec3::new(-0.05 * c, 0.05 * s, 0.05 * s) + snip;
                left += Vec3::new(0.02 * s, 0.04 * wave(5.3), -0.03 * s);
            }
            Doing::Treat => {
                right += Vec3::new(0.008 * wave(0.9), 0.008 * wave(1.7), 0.012 * wave(2.3))
            }
            Doing::Hammer | Doing::Chop => {
                let up = self.raised(t);
                // Out from the head, which the hammer passes on its way.
                right += Vec3::new(-0.13, 0.42, 0.17) * up * self.size;
                if self.doing == Doing::Chop {
                    left = self.at_joint(t);
                }
            }
            Doing::Throw => {
                // The wall of the pot drawn up between the fingers.
                let up = Vec3::Y * 0.09 * (0.5 + 0.5 * wave(6.0));
                (left, right) = (left + up, right + up);
            }
            Doing::Warm => {
                // Held out, then rubbed together.
                let rubs = now_and_then(t, 9.0, 0.3);
                let near = Vec3::Z * (right.z - 0.05 * self.size) * rubs;
                let rub = Vec3::X * 0.03 * wave(0.7) * rubs;
                let drift = Vec3::Y * 0.012 * wave(3.4);
                (left, right) = (left + near + rub + drift, right - near - rub + drift);
            }
            Doing::Talk => {
                // Both hands tell it, the right one more.
                let says = now_and_then(t, 7.0, 0.5);
                let open = Vec3::new(0.06, 0.2 + 0.04 * wave(1.1), 0.03 * wave(1.7));
                right += open * says * self.size;
                left += Vec3::new(0.05, 0.11 + 0.03 * wave(1.3), 0.0)
                    * now_and_then(t + 0.4, 14.0, 0.25)
                    * self.size;
            }
            Doing::Knap => {
                // Down on the edge of the stone, and a look at it after every few blows.
                let up = self.raised(t);
                right += Vec3::new(-0.05, 0.2, 0.07) * up * self.size;
            }
            Doing::Groomed | Doing::Treated => {
                let breath = Vec3::Y * 0.006 * wave(4.2);
                (left, right) = (left + breath, right + breath);
            }
        }
        [left, right]
    }

    /// The same person where the room they are in stands.
    pub(crate) fn moved(self, stand: &Stand) -> Person {
        let flat = |v: Vec2| Vec3::new(v.x, 0.0, v.y);
        let turn = Mat3::from_cols(flat(stand.right()), Vec3::Y, flat(stand.front));
        let by = Isometry3d::new(stand.at, Quat::from_mat3(&turn));
        let along = stand.turn(flat(self.solid.along));
        Person {
            at: by * self.at,
            solid: Solid {
                centre: stand.place(self.solid.centre),
                along: Vec2::new(along.x, along.z),
                ..self.solid
            },
            ..self
        }
    }

    /// How far (radians) the pad of a game is tipped.
    fn steer(&self, t: f32) -> f32 {
        0.42 * (TAU * t / 2.3).sin() * (TAU * t / 5.9).sin()
    }

    /// What is heard of them between two moments, neither far after the other: it falls together
    /// with what their hands do.
    pub fn noise(&self, from: f32, to: f32) -> Option<Noise> {
        let (from, to) = (self.own(from), self.own(to));
        // Whether the moment `at` of a round of `every` seconds has just gone by.
        let gone = |every: f32, at: f32| (to / every - at).floor() > (from / every - at).floor();
        let blow = || gone(BLOW_S, STRUCK) && self.beat(to) < self.blows();
        match self.doing {
            Doing::Hammer => blow().then_some(Noise::Anvil),
            Doing::Chop => blow().then_some(Noise::Cleaver),
            // A few locks, then a look at them.
            Doing::Trim => {
                let snips = (to / SNIP_S / 9.0).rem_euclid(1.0) < 0.7;
                (snips && gone(SNIP_S, 0.75)).then_some(Noise::Snip)
            }
            _ => None,
        }
    }

    /// How many blows they strike before a rest.
    fn blows(&self) -> f32 {
        match self.doing {
            Doing::Chop => joint::BLOWS,
            _ => FORGING[0],
        }
    }

    /// How far on they are since the first blow after a rest, in blows, at a time of their own.
    fn beat(&self, t: f32) -> f32 {
        match self.doing {
            Doing::Chop => joint::beat(t),
            _ => (t / BLOW_S).rem_euclid(FORGING[1]),
        }
    }

    /// How far up (0 to 1) what they strike with is: up slowly and down at once.
    fn raised(&self, t: f32) -> f32 {
        let at = (t / BLOW_S).rem_euclid(1.0);
        let up = if at < 0.62 {
            at / 0.62
        } else {
            ((STRUCK - at) / 0.18).max(0.0)
        };
        // A rest after every few blows, with a cleaver held over the joint while it is turned.
        let over = if self.doing == Doing::Chop { 0.5 } else { 0.0 };
        let (beat, blows) = (self.beat(t), self.blows());
        if beat < 1.0 && at < 0.62 {
            over + (1.0 - over) * smooth_f32(up)
        } else if beat < blows {
            smooth_f32(up)
        } else {
            over * smooth_f32((beat - blows) / 0.35)
        }
    }

    /// How near the mouth (0 to 1) what is eaten is.
    fn bite(&self, t: f32) -> f32 {
        now_and_then(t, 5.0, 0.5)
    }

    /// The right hand with a spoon in the mouth.
    fn at_mouth(&self) -> Vec3 {
        self.hips + self.head.neck + (MOUTH + Vec3::new(0.09, -0.01, 0.08)) * self.head.size
    }

    /// Where half an arm goes, and how many times its length it is drawn: the left's is `side` 0.
    pub fn arm(&self, t: f32, side: usize, which: Bone) -> (Isometry3d, f32) {
        let hand = self.hands(t)[side];
        let out = [-1.0, 1.0][side];
        let arm = Elbow::on(self.trunk_at(t), self.shoulders[side], out, hand, self.size);
        let way = if self.doing.in_bed() {
            // Not through the mattress.
            Vec3::new(0.3, 0.0, out)
        } else if self.doing == Doing::Groomed {
            // Not through the cape.
            Vec3::new(-0.2, -1.0, 0.1 * out)
        } else {
            arm.way
        };
        Elbow { way, ..arm }.place(which)
    }

    /// Where what they hold is.
    pub fn held_at(&self, t: f32) -> Isometry3d {
        let [left, right] = self.hands(t);
        let own = self.own(t);
        let Some(prop) = self.held else {
            return Isometry3d::IDENTITY;
        };
        match prop {
            Prop::Pad => Isometry3d::new(
                left.midpoint(right),
                Quat::from_rotation_x(-self.steer(own)),
            ),
            // The left hand holds it while the right one turns a page.
            Prop::Book | Prop::Newspaper => {
                let [rest, _] = self.rest;
                Isometry3d::from_translation(left - rest)
            }
            Prop::Spoon | Prop::Chopsticks => {
                let (down, back) = (Quat::from_rotation_z(-0.75), Quat::from_rotation_y(2.3));
                Isometry3d::new(right, down.slerp(back, self.bite(own)))
            }
            Prop::Skewer => Isometry3d::new(right, self.toward_work() * turning(own)),
            Prop::Ladle | Prop::Pen | Prop::Pebble => Isometry3d::from_translation(right),
            Prop::Scissors | Prop::Mirror => {
                let to = (self.work - right).normalize_or(Vec3::X);
                Isometry3d::new(right, Quat::from_rotation_arc(Vec3::X, to))
            }
            Prop::Hammer | Prop::Cleaver => {
                let back = Quat::from_rotation_z(1.25 * self.raised(own));
                Isometry3d::new(right, self.toward_work() * back)
            }
        }
    }

    /// The turn from straight ahead to what they are at, from the right hand at rest.
    fn toward_work(&self) -> Quat {
        let to = self.work - self.rest[1];
        let flat = matches!(self.doing, Doing::Hammer | Doing::Chop);
        let to = if flat { to.with_y(0.0) } else { to };
        Quat::from_rotation_arc(Vec3::X, to.normalize_or(Vec3::X))
    }

    /// The shoulders, the neck and the crown, in the building's axes.
    pub fn crown(&self) -> Vec3 {
        let up = Vec3::Y * timefly_people::HEAD_M * self.head.size;
        self.at * (self.hips + self.head.neck + up)
    }

    /// Places for a fly to see them from, the best first, and what to look at, in the building's
    /// axes.
    pub(crate) fn views(&self) -> ([Vec3; 4], Vec3) {
        let chest = self.hips + self.head.neck * 0.75;
        let ways = if self.doing.in_bed() {
            [(-0.55, 0.9), (-0.55, -0.9), (-1.2, 0.3), (-1.2, -0.3)].map(|(y, z)| [0.95, y, z])
        } else {
            [(0.95, 0.95), (0.95, -0.95), (1.4, 0.2), (0.0, 1.35)].map(|(x, z)| [x, 0.3, z])
        };
        (
            ways.map(|w| self.at * (chest + Vec3::from(w))),
            self.at * chest,
        )
    }
}

fn turning(t: f32) -> Quat {
    Quat::from_rotation_x(0.7 * t)
}

/// The way whoever reads a newspaper looks.
const OVER_NEWS: Gaze = Gaze {
    right: 0.0,
    up: -0.36,
};

/// The way they look when nothing is before them, from the head's straight ahead.
fn looks(doing: Doing) -> Gaze {
    let up = match doing {
        Doing::Cook | Doing::Eat | Doing::Music => -0.4,
        Doing::Read | Doing::Write | Doing::Mend => -0.5,
        Doing::Type => -0.2,
        Doing::Roast | Doing::Trim | Doing::Treat => -0.3,
        Doing::Hammer | Doing::Chop | Doing::Throw | Doing::Knap => -0.55,
        Doing::Warm => -0.35,
        Doing::Browse => -0.12,
        _ => 0.0,
    };
    Gaze { right: 0.0, up }
}

/// Where someone's hands rest, the left's and the right's, and where what they are at is.
fn hands(doing: Doing, to: To, fold: &Fold, size: f32) -> ([Vec3; 2], Vec3) {
    let lap = |x: f32, y: f32, z: f32| {
        both(x * size, y * size, z * size).map(|p| p + Vec3::Y * fold.hips.y)
    };
    match (doing, to) {
        (Doing::Play, _) => (lap(0.35, 0.29, 0.078), Vec3::ZERO),
        (Doing::Read, _) => (lap(0.36, 0.3, 0.12), Vec3::ZERO),
        (Doing::Mend, _) => {
            let [left, right] = lap(0.32, 0.2, 0.06);
            ([left, right], Vec3::ZERO)
        }
        // Out to the fire.
        (Doing::Warm, _) => (lap(0.4, 0.24, 0.13), Vec3::ZERO),
        (Doing::Knap, _) => {
            let core = Vec3::new(0.27, 0.12, -0.05) * size + Vec3::Y * fold.hips.y;
            let left = core + Vec3::new(-0.02, -0.02, -0.07) * size;
            let right = core + Vec3::new(-0.02, 0.085, 0.06) * size;
            ([left, right], core)
        }
        (Doing::Talk, To::Stove(_)) => (lap(0.12, -0.04, 0.24), Vec3::ZERO),
        (Doing::Cook, To::Stove(pot)) => {
            let right = pot + Vec3::new(-0.13, 0.2, 0.05);
            let left = Vec3::new(pot.x - 0.26, pot.y - 0.1, pot.z - 0.3);
            ([left, right], pot)
        }
        (Doing::Roast, To::Fire(fire)) => {
            let [left, right] = lap(0.3, 0.05, 0.3);
            let right = Vec3::new(right.x + 0.04, right.y + 0.18, 0.14);
            ([left, right], Vec3::new(fire.x, fire.y, 0.0))
        }
        (
            Doing::Eat,
            To::Table { table, .. }
            | To::Ground {
                table: Some(table), ..
            },
        ) => {
            let bowl = Vec3::new(table.edge + 0.12, table.top, 0.0);
            let right = bowl + Vec3::new(-0.05, 0.15, 0.09);
            let left = bowl + Vec3::new(-0.06, 0.03, -0.17);
            ([left, right], bowl)
        }
        (Doing::Write, To::Desk { table, .. }) => {
            let page = Vec3::new(table.edge + 0.15, table.top, 0.0);
            let left = page + Vec3::new(-0.05, 0.03, -0.19);
            ([left, page + Vec3::new(-0.03, 0.055, 0.03)], page)
        }
        (Doing::Type, To::Desk { table, keys, .. }) => {
            let ahead = keys.unwrap_or(table.edge + 0.15);
            let at = Vec3::new(ahead, table.top, 0.0);
            (both(ahead - 0.06, table.top + 0.05, 0.09), at)
        }
        (Doing::Music, To::Piano { keys, .. }) => (
            both(keys.x - 0.05, keys.y + 0.045, 0.2),
            Vec3::new(keys.x, keys.y, 0.0),
        ),
        (_, To::Bed { .. }) => {
            // Over the cover.
            let [left, right] = both(fold.hips.x + 0.2 * size, 0.03 * size, 0.1 * size);
            (
                [left, right + Vec3::new(0.015, 0.09 * size, -0.04)],
                Vec3::ZERO,
            )
        }
        (_, To::Ground { .. } | To::Fire(_)) => (lap(0.26, 0.1, 0.28), Vec3::ZERO),
        (_, To::Counter { table, behind }) => {
            let work = Vec3::new(table.edge + 0.08, table.top, 0.0);
            if behind {
                // Leaning on it.
                return (both(table.edge + 0.07, table.top + 0.035, 0.24), work);
            }
            (both(0.07, fold.hips.y - 0.07, 0.25 * size), work)
        }
        (_, To::Tend(head)) => {
            let right = head + Vec3::new(-0.17, 0.05, 0.14);
            let left = head + Vec3::new(-0.13, 0.07, -0.13);
            ([left, right], head + Vec3::Y * 0.05)
        }
        (_, To::Strike { at, anvil }) => {
            let right = if anvil {
                Vec3::new(-0.27, 0.095, 0.12)
            } else {
                Vec3::new(-0.27, 0.082, 0.08)
            };
            let right = at + right;
            let left = at + Vec3::new(-0.2, 0.05, -0.2);
            ([left, right], at)
        }
        (_, To::Wheel { at, .. }) => (both(at.x - 0.02, at.y + 0.1, 0.15), at),
        (_, To::Chair { .. }) => (lap(0.27, 0.09, 0.1), Vec3::ZERO),
        _ => (lap(0.33, 0.12, 0.12), Vec3::ZERO),
    }
}

/// What falls over their legs.
fn skirt(l: &mut Layers, cloth: Rgb, to: To, fold: &Fold, size: f32) {
    let b = l.of(cloth);
    let hips = fold.hips;
    match to {
        To::Ground { .. } | To::Fire(_) => {
            let lap = hips + Vec3::new(0.15, -0.015, 0.0) * size;
            ball(b, lap, Vec3::new(0.3, 0.085, 0.42) * size, [6, 14]);
        }
        _ if to.stands() => {
            let hem = Vec3::new(0.0, 0.2 * size, 0.0);
            taper(
                b,
                hips + Vec3::Y * 0.05 * size,
                hem,
                0.17 * size,
                0.25 * size,
            );
        }
        _ => {
            // Round both thighs, and down over both shins.
            let knee = hips + Vec3::new(0.43, 0.0, 0.0) * size;
            let hem = Vec3::new(0.46 * size, fold.ankles[0].y + 0.08 * size, 0.0);
            let mut round = |from: Vec3, to: Vec3, [r, tip]: [f32; 2], flat: Vec3| {
                let mut part = Builder::default();
                taper(&mut part, Vec3::ZERO, to - from, r * size, tip * size);
                b.append_with(&part, |p| from + p * flat);
            };
            round(hips, knee, [0.21, 0.215], Vec3::new(1.0, 0.56, 1.0));
            round(
                knee + Vec3::Y * 0.1 * size,
                hem,
                [0.215, 0.235],
                Vec3::new(0.56, 1.0, 1.0),
            );
        }
    }
}

/// What is tied round their waist and falls to their knees before them, over a skirt or not.
fn apron(l: &mut Layers, cloth: Rgb, fold: &Fold, (size, skirted): (f32, bool)) {
    let more = if skirted { 0.05 } else { 0.0 };
    let rows = [
        (0.17, 0.142, 0.172),
        (0.1, 0.152, 0.186),
        (-0.12, 0.16 + more, 0.2 + 0.4 * more),
        (-0.42, 0.17 + more, 0.22 + 0.6 * more),
    ];
    l.of(cloth).sheet(rows.len() - 1, 10, |u, v| {
        let k = (v * (rows.len() - 1) as f32).round() as usize;
        let (y, deep, broad) = rows[k];
        let (s, c) = (1.35 * (2.0 * u - 1.0)).sin_cos();
        fold.hips + Vec3::new(deep * c.powf(0.7), y, broad * s) * size
    });
}

const PAPER: Rgb = [238, 232, 216];
const SHEET: Rgb = [226, 230, 232];

/// The cape over someone in a barber's chair, from round their neck to over their knees.
fn cape(l: &mut Layers, fold: &Fold, back: f32, size: f32) {
    let turn = Quat::from_rotation_z(back);
    let neck = fold.hips + turn * (fold.neck - fold.hips);
    let lap = fold.hips;
    // The middle of each round, and how far it reaches ahead, behind and to a side.
    let rows = [
        (neck + Vec3::Y * 0.03, [0.07, 0.07, 0.07]),
        (neck - Vec3::Y * 0.02 * size, [0.125, 0.115, 0.18]),
        (neck - Vec3::Y * 0.09 * size, [0.18, 0.16, 0.29]),
        (neck - Vec3::Y * 0.24 * size, [0.22, 0.165, 0.305]),
        (lap + Vec3::Y * 0.2 * size, [0.33, 0.155, 0.285]),
        (lap + Vec3::Y * 0.1 * size, [0.49, 0.15, 0.27]),
        (lap - Vec3::Y * 0.02 * size, [0.55, 0.13, 0.27]),
        (lap - Vec3::Y * 0.02 * size, [0.57, 0.12, 0.275]),
    ];
    l.of(SHEET).sheet(rows.len() - 1, 20, |u, v| {
        let k = (v * (rows.len() - 1) as f32).round() as usize;
        let (middle, [ahead, behind, broad]) = rows[k];
        let (s, c) = (TAU * u).sin_cos();
        let deep = if c > 0.0 { ahead } else { behind };
        // It hangs in folds.
        let fold = 1.0 + 0.012 * k as f32 * (9.0 * TAU * u).sin() * 0.6;
        let round = |v: f32| v.signum() * v.abs().powf(0.85);
        // Its hem falls before the seat, and lies on the arms of the chair.
        let hem = if k + 1 == rows.len() {
            -0.18 * c.max(0.0)
        } else {
            0.0
        };
        middle + Vec3::new(deep * round(c) * fold, hem, broad * round(s) * fold) * size
    });
}

/// What lies before them and keeps still: a bowl, a page, what they mend.
fn lay(l: &mut Layers, scene: &Scene, fold: &Fold, work: Vec3, size: f32, cloth: Rgb) {
    match scene.doing {
        Doing::Eat => {
            let bowl = [
                [0.0, 0.045],
                [0.07, 0.05],
                [0.082, 0.056],
                [0.085, 0.05],
                [0.05, 0.012],
                [0.035, 0.0],
            ];
            lathe(l.on(Surface::Plain, scene.pot), work, &bowl, 1.0, 14);
            let food = work + Vec3::Y * 0.046;
            let stew = l.on(Surface::Weave, [196, 120, 58]);
            ball(stew, food, Vec3::new(0.066, 0.014, 0.066), [4, 10]);
        }
        Doing::Write => {
            let sheet = Vec3::new(0.2, 0.004, 0.17);
            let at = work + Vec3::Y * 0.003;
            l.on(Surface::Plain, PAPER)
                .cuboid(at, sheet, Quat::IDENTITY);
        }
        Doing::Mend => {
            let lap = Vec3::Y * fold.hips.y;
            let over = l.of(cloth);
            over.sheet(6, 10, |u, v| {
                let (x, z) = (0.16 + 0.3 * v, 0.44 * (u - 0.5));
                // Up to the hands in the middle, down over the thighs at its sides.
                let peak = (-((x - 0.32) / 0.09).powi(2) - (z / 0.09).powi(2)).exp();
                let fall = 0.09 - 1.1 * (z.abs() - 0.14).max(0.0);
                lap + Vec3::new(x, fall + 0.1 * peak + 0.008 * (40.0 * z).sin(), -z) * size
            });
        }
        Doing::Groomed => {
            let To::Chair { back, .. } = scene.to else {
                return;
            };
            cape(l, fold, back, size);
        }
        Doing::Knap => {
            let flint = [96, 92, 92];
            let stone = l.on(Surface::Plain, flint);
            ball(stone, work, Vec3::new(0.055, 0.035, 0.06) * size, [4, 7]);
            // What has come off it.
            for k in 0..7 {
                let turn = 2.4 * k as f32;
                let far = 0.03 + 0.022 * k as f32;
                let at = Vec3::new(0.52 + far * turn.cos(), 0.012, 2.0 * far * turn.sin());
                let flake = Quat::from_rotation_y(turn);
                stone.cuboid(at * size, Vec3::new(0.05, 0.008, 0.028), flake);
            }
        }
        Doing::Chop => joint::heaps(l, work),
        Doing::Hammer => {
            // A bar with a hot end, held by tongs.
            let left = work + Vec3::new(-0.2, 0.05, -0.2);
            let (cold, tip) = (
                work + Vec3::new(-0.05, 0.018, -0.06),
                work + Vec3::new(0.05, 0.018, 0.04),
            );
            cord(
                l.on(Surface::Plain, STEEL),
                &[(left, 0.009), (cold, 0.007)],
                6,
            );
            cord(
                l.on(Surface::Plain, [255, 132, 44]),
                &[(cold, 0.017), (tip, 0.015)],
                6,
            );
        }
        _ => {}
    }
}

fn prop(scene: &Scene) -> Option<Prop> {
    Some(match scene.doing {
        Doing::Play => Prop::Pad,
        Doing::Cook => Prop::Ladle,
        Doing::Roast => Prop::Skewer,
        Doing::Eat if scene.chopsticks => Prop::Chopsticks,
        Doing::Eat => Prop::Spoon,
        Doing::Read if scene.news.is_some() => Prop::Newspaper,
        Doing::Read => Prop::Book,
        Doing::Write => Prop::Pen,
        Doing::Trim => Prop::Scissors,
        Doing::Treat => Prop::Mirror,
        Doing::Hammer => Prop::Hammer,
        Doing::Chop => Prop::Cleaver,
        Doing::Knap => Prop::Pebble,
        _ => return None,
    })
}

const WOOD: Rgb = [146, 102, 62];
const STEEL: Rgb = [176, 180, 184];

/// What is held, about the hand that holds it, or the middle between both.
fn drawn(prop: Prop, work: Vec3, rest: [Vec3; 2]) -> Mesh {
    let mut l = Layers::default();
    match prop {
        Prop::Pad => {
            let body = l.on(Surface::Plain, [44, 46, 52]);
            body.cuboid(Vec3::ZERO, Vec3::new(0.075, 0.026, 0.13), Quat::IDENTITY);
            for z in [-0.06, 0.06] {
                ball(
                    body,
                    Vec3::new(-0.02, -0.006, z),
                    Vec3::new(0.05, 0.02, 0.028),
                    [4, 8],
                );
            }
            for (z, x, colour) in [
                (0.045, 0.012, [206, 62, 54]),
                (0.03, -0.004, [72, 150, 206]),
                (-0.04, 0.004, [196, 198, 202]),
            ] {
                let at = Vec3::new(x, 0.014, z);
                ball(l.on(Surface::Plain, colour), at, Vec3::splat(0.009), [4, 6]);
            }
        }
        Prop::Spoon => {
            let b = l.on(Surface::Plain, STEEL);
            cord(b, &[(Vec3::X * -0.05, 0.004), (Vec3::X * 0.1, 0.004)], 5);
            ball(b, Vec3::X * 0.12, Vec3::new(0.024, 0.006, 0.016), [4, 8]);
        }
        Prop::Chopsticks => {
            for z in [-0.006, 0.006] {
                let (from, to) = (
                    Vec3::new(-0.07, 0.0, 1.5 * z),
                    Vec3::new(0.14, 0.0, z * 0.5),
                );
                cord(
                    l.on(Surface::Plain, [120, 44, 34]),
                    &[(from, 0.004), (to, 0.0028)],
                    5,
                );
            }
        }
        Prop::Ladle => {
            // From over the hand down into the pot.
            let into = work - rest[1] + Vec3::Y * -0.07;
            let top = into.normalize_or(Vec3::NEG_Y) * -0.09;
            cord(
                l.on(Surface::Weave, WOOD),
                &[(top, 0.009), (into, 0.008)],
                6,
            );
            ball(
                l.on(Surface::Weave, WOOD),
                into,
                Vec3::new(0.028, 0.02, 0.028),
                [4, 8],
            );
        }
        Prop::Skewer => {
            let long = (work - rest[1]).length();
            let ends = [(Vec3::X * -0.12, 0.008), (Vec3::X * long, 0.005)];
            cord(l.on(Surface::Weave, WOOD), &ends, 5);
            for k in 0..3 {
                let at = Vec3::X * (long - 0.03 - 0.055 * k as f32);
                let r = 0.027 - 0.002 * k as f32;
                ball(
                    l.on(Surface::Skin, [142, 78, 44]),
                    at,
                    Vec3::splat(r),
                    [5, 8],
                );
            }
        }
        // Drawn with their words ([`News::draw`], [`book::draw`]).
        Prop::Book | Prop::Newspaper => {}
        Prop::Scissors => {
            let b = l.on(Surface::Plain, STEEL);
            for side in [-1.0_f32, 1.0] {
                let (grip, tip) = (
                    Vec3::new(-0.02, 0.018 * side, 0.0),
                    Vec3::new(0.15, -0.012 * side, 0.0),
                );
                cord(
                    b,
                    &[(grip, 0.005), (Vec3::X * 0.045, 0.006), (tip, 0.0025)],
                    5,
                );
                ball(b, grip, Vec3::new(0.02, 0.016, 0.006), [4, 8]);
            }
        }
        Prop::Mirror => {
            let b = l.on(Surface::Plain, STEEL);
            cord(b, &[(Vec3::X * -0.06, 0.004), (Vec3::X * 0.11, 0.003)], 5);
            ball(b, Vec3::X * 0.12, Vec3::new(0.014, 0.004, 0.014), [4, 8]);
        }
        Prop::Hammer => {
            let grip = [(Vec3::X * -0.1, 0.013), (Vec3::X * 0.27, 0.011)];
            cord(l.on(Surface::Weave, WOOD), &grip, 6);
            let head = Vec3::new(0.05, 0.13, 0.05);
            l.on(Surface::Plain, [70, 72, 78])
                .cuboid(Vec3::X * 0.27, head, Quat::IDENTITY);
        }
        Prop::Cleaver => {
            let grip = [(Vec3::X * -0.06, 0.014), (Vec3::X * 0.09, 0.012)];
            cord(l.on(Surface::Weave, WOOD), &grip, 6);
            let blade = Vec3::new(0.22, 0.1, 0.005);
            l.on(Surface::Plain, STEEL)
                .cuboid(Vec3::new(0.18, -0.02, 0.0), blade, Quat::IDENTITY);
        }
        Prop::Pebble => {
            let stone = l.on(Surface::Plain, [146, 136, 122]);
            let under = Vec3::new(0.012, -0.034, -0.014);
            ball(stone, under, Vec3::new(0.034, 0.03, 0.03), [5, 8]);
        }
        Prop::Pen => {
            let (nib, top) = (Vec3::new(0.03, -0.05, -0.015), Vec3::new(-0.05, 0.1, 0.03));
            cord(
                l.on(Surface::Plain, [36, 32, 34]),
                &[(nib, 0.002), (top, 0.0045)],
                5,
            );
        }
    }
    l.mesh()
}

/// The box round someone that the fly can't pass.
fn solid(at: Isometry3d, to: To, fold: &Fold, (size, baby): (f32, Option<Baby>)) -> Solid {
    let crown = fold.neck.y + 0.31 * size;
    let (middle, half) = match to {
        To::Bed { .. } => (
            Vec3::new(0.15, 0.0, 0.0) * size,
            Vec3::new(0.15, 0.86, 0.24) * size,
        ),
        _ if to.stands() => (
            Vec3::new(0.02, crown / 2.0, 0.0),
            Vec3::new(0.16, crown / 2.0, 0.21),
        ),
        _ => {
            let foot = fold.hips.y - 0.1;
            (
                Vec3::new(0.08, (foot + crown) / 2.0, 0.0),
                Vec3::new(0.19 * size, (crown - foot) / 2.0, 0.2 * size),
            )
        }
    };
    // As deep again as what a baby is in or under.
    let (ahead, behind) = match baby {
        Some(Baby::Front(_)) => (0.16, 0.0),
        Some(Baby::Expected) => (0.1, 0.0),
        Some(Baby::Back(_)) => (0.0, 0.16),
        None => (0.0, 0.0),
    };
    let middle = middle + Vec3::X * (ahead - behind) / 2.0;
    let half = half + Vec3::X * (ahead + behind) / 2.0;
    // Lying, their length is along the bed; else what is ahead of them is.
    let lying = matches!(to, To::Bed { .. });
    let along = at.rotation * if lying { Vec3::Y } else { Vec3::X };
    Solid {
        centre: at * middle,
        half: if lying {
            Vec3::new(half.y, half.x, half.z)
        } else {
            half
        },
        along: Vec2::new(along.x, along.z).normalize_or(Vec2::X),
    }
}
