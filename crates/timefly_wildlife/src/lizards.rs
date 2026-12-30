//! The big lizards that walk: a perentie, a black and white tegu, and Megalania, the giant monitor
//! of Ice Age Australia. One build in three sizes: a long body slung low between legs that stand
//! out to the sides, a long tail that trails behind, and a forked tongue. The markings are painted
//! in the shader ([`Pattern::Perentie`], [`Pattern::Tegu`]).

use super::coat::{Coat, Pattern, Skin};
use super::limbs::{Girth, Leg, Limb};
use super::*;
use Vec3 as V;
use timefly_geom::{loft_between, section_through, tube};

/// The points round each ring of the body.
const COLS: usize = 20;
const EYE: [u8; 3] = [20, 16, 13];
const CLAW: [u8; 3] = [34, 28, 25];
/// A coat's height of the legs that says that a part is nothing but leg.
const ALL_LEG_M: f32 = 9.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lizard {
    /// Two metres of it, slender, long in the neck, more than half of it tail
    /// ([Wikipedia](https://en.wikipedia.org/wiki/Perentie)).
    Perentie,
    /// 1.2 m, stout, with a male's swollen jowls
    /// ([Wikipedia](https://en.wikipedia.org/wiki/Argentine_black_and_white_tegu)).
    Tegu,
    /// Some 5 m and heavily built, with a low crest on its snout; how long it grew is disputed
    /// (4.5 to 7 m, [Wikipedia](https://en.wikipedia.org/wiki/Megalania)), and its colour is a
    /// guess from the plain browns of the big monitors.
    Megalania,
}

/// What each is made of, in metres.
struct Plan {
    /// From the tail's tip to the nose: x, height, half height and half width.
    sections: &'static [[f32; 4]],
    /// Where its tail and its head turn (x).
    tail: f32,
    neck: f32,
    /// Where its hind and fore legs join it (x), and how high.
    roots: [f32; 2],
    hip: f32,
    /// A leg's reach from its root to its knee, and how thick it is there and at the root.
    thigh: f32,
    thick: [f32; 2],
    /// How long its middle toe is.
    toe: f32,
    eye: V,
    eye_m: f32,
    /// How high (m) the crest on its snout is.
    crest_m: f32,
    skin: [u8; 3],
    leg: [u8; 3],
    tongue: [u8; 3],
    pattern: Pattern,
}

const PERENTIE: Plan = Plan {
    sections: &[
        [-1.42, 0.010, 0.004, 0.004],
        [-1.15, 0.017, 0.013, 0.011],
        [-0.86, 0.036, 0.022, 0.019],
        [-0.60, 0.078, 0.031, 0.028],
        [-0.42, 0.118, 0.042, 0.040],
        [-0.29, 0.140, 0.054, 0.057],
        [-0.20, 0.147, 0.063, 0.076],
        [-0.05, 0.150, 0.073, 0.100],
        [0.08, 0.154, 0.071, 0.096],
        [0.18, 0.164, 0.058, 0.070],
        [0.26, 0.184, 0.044, 0.049],
        [0.34, 0.208, 0.039, 0.042],
        [0.41, 0.224, 0.037, 0.042],
        [0.45, 0.229, 0.035, 0.045],
        [0.49, 0.228, 0.032, 0.041],
        [0.53, 0.222, 0.024, 0.030],
        [0.565, 0.217, 0.018, 0.022],
        [0.585, 0.215, 0.012, 0.015],
        [0.592, 0.214, 0.002, 0.003],
    ],
    tail: -0.31,
    neck: 0.22,
    roots: [-0.215, 0.155],
    hip: 0.138,
    thigh: 0.135,
    thick: [0.044, 0.026],
    toe: 0.075,
    eye: V::new(0.487, 0.243, 0.036),
    eye_m: 0.0085,
    crest_m: 0.,
    skin: [178, 138, 84],
    leg: [74, 54, 38],
    tongue: [150, 84, 100],
    pattern: Pattern::Perentie,
};

const TEGU: Plan = Plan {
    sections: &[
        [-0.92, 0.007, 0.003, 0.003],
        [-0.75, 0.012, 0.010, 0.010],
        [-0.55, 0.021, 0.018, 0.018],
        [-0.38, 0.042, 0.028, 0.028],
        [-0.26, 0.063, 0.038, 0.039],
        [-0.18, 0.076, 0.041, 0.045],
        [-0.11, 0.081, 0.047, 0.060],
        [-0.02, 0.082, 0.052, 0.072],
        [0.07, 0.085, 0.049, 0.065],
        [0.12, 0.090, 0.042, 0.049],
        [0.155, 0.096, 0.037, 0.043],
        [0.183, 0.099, 0.038, 0.050],
        [0.205, 0.100, 0.036, 0.047],
        [0.235, 0.098, 0.029, 0.034],
        [0.262, 0.094, 0.021, 0.023],
        [0.280, 0.092, 0.013, 0.015],
        [0.286, 0.091, 0.002, 0.003],
    ],
    tail: -0.19,
    neck: 0.125,
    roots: [-0.125, 0.09],
    hip: 0.077,
    thigh: 0.082,
    thick: [0.031, 0.019],
    toe: 0.044,
    eye: V::new(0.226, 0.111, 0.0325),
    eye_m: 0.0055,
    crest_m: 0.,
    skin: [30, 27, 26],
    leg: [30, 27, 26],
    tongue: [176, 92, 98],
    pattern: Pattern::Tegu,
};

const MEGALANIA: Plan = Plan {
    sections: &[
        [-2.75, 0.045, 0.018, 0.018],
        [-2.30, 0.085, 0.065, 0.058],
        [-1.80, 0.190, 0.120, 0.110],
        [-1.35, 0.370, 0.180, 0.170],
        [-0.95, 0.510, 0.240, 0.240],
        [-0.70, 0.565, 0.275, 0.310],
        [-0.30, 0.590, 0.325, 0.420],
        [0.15, 0.600, 0.320, 0.410],
        [0.50, 0.640, 0.270, 0.320],
        [0.80, 0.730, 0.205, 0.225],
        [1.10, 0.830, 0.180, 0.190],
        [1.32, 0.885, 0.170, 0.195],
        [1.47, 0.900, 0.165, 0.205],
        [1.66, 0.885, 0.135, 0.165],
        [1.85, 0.860, 0.100, 0.120],
        [1.99, 0.845, 0.070, 0.085],
        [2.05, 0.840, 0.010, 0.015],
    ],
    tail: -0.98,
    neck: 0.72,
    roots: [-0.68, 0.46],
    hip: 0.56,
    thigh: 0.50,
    thick: [0.160, 0.105],
    toe: 0.24,
    eye: V::new(1.60, 0.965, 0.160),
    eye_m: 0.027,
    crest_m: 0.06,
    skin: [112, 94, 70],
    leg: [94, 78, 59],
    tongue: [178, 142, 104],
    pattern: Pattern::Plain,
};

impl Lizard {
    fn plan(self) -> &'static Plan {
        match self {
            Lizard::Perentie => &PERENTIE,
            Lizard::Tegu => &TEGU,
            Lizard::Megalania => &MEGALANIA,
        }
    }
}

impl Plan {
    fn at(&self, x: f32) -> [f32; 4] {
        section_through(self.sections, x)
    }

    /// The body from one x to another. An end that is a joint reaches past it, `lap` far,
    /// just under the skin of the piece beyond.
    fn piece(&self, b: &mut Builder, [from, to]: [f32; 2], [back, ahead]: [f32; 2]) {
        let mut skin = Builder::default();
        let ends = [from - back, to + ahead];
        loft_between(&mut skin, self.sections, ends, 0.013 * self.length(), COLS);
        b.append_with(&skin, |p| {
            let [_, y, ..] = self.at(p.x);
            let past = |far: f32, lap: f32| (far / lap.max(1e-6)).max(0.);
            let tuck = 1. - 0.02 * past(from - p.x, back).max(past(p.x - to, ahead));
            // A crest along the middle of the snout.
            let crest = |far: f32| (1. - far * far).max(0.).powi(2);
            let up = self.crest_m * crest((p.x - self.eye.x - 0.04) / 0.24) * crest(p.z / 0.075);
            let over = if p.y > y { up } else { 0. };
            V::new(p.x, y + tuck * (p.y - y) + over, tuck * p.z)
        });
    }

    fn length(&self) -> f32 {
        self.sections[self.sections.len() - 1][0] - self.sections[0][0]
    }

    /// The joint at `x`, and how far the pieces on either side of it reach past it.
    fn joint(&self, x: f32) -> (V, f32) {
        let [x, y, h, w] = self.at(x);
        (V::new(x, y, 0.), 0.6 * h.max(w))
    }

    /// A leg out to one side: the thigh level, the shin down to a flat foot with five long toes.
    fn leg(&self, hind: bool, side: f32) -> Leg {
        let long = self.thigh;
        let [root, knee] = self.thick;
        let x = self.roots[usize::from(!hind)];
        let wide = 0.62 * self.at(x)[3];
        let at = |ahead: f32, y: f32, out: f32| V::new(x + ahead * long, y, side * out);
        let sole = 0.19 * long;
        // The knee points ahead and the elbow back.
        let bend = if hind { 0.42 } else { -0.38 };
        let foot = wide + 1.12 * long;
        let limb = Limb {
            hip: at(0., self.hip, wide),
            knee: at(bend, self.hip + 0.06 * long, wide + 0.90 * long),
            ankle: at(if hind { -0.12 } else { 0.06 }, sole, foot),
            ball: at(if hind { 0.10 } else { 0.24 }, 0., foot + 0.03 * long),
        };
        let bulk = if hind { 1. } else { 0.86 };
        let girth = Girth {
            hip: bulk * root,
            knee: bulk * knee,
            ankle: 0.62 * bulk * knee,
        };
        let mut leg = Leg::new(limb, girth);
        // Rounder than most animals' legs, swelling at the thigh and the calf.
        let along = |a: V, b: V, swell: [f32; 5]| {
            let point = |(i, r): (usize, f32)| (a.lerp(b, 0.25 * i as f32), r);
            swell.into_iter().enumerate().map(point).collect::<Vec<_>>()
        };
        let (h, k, a) = (girth.hip, girth.knee, girth.ankle);
        leg.thigh = Builder::default();
        let inside = limb.hip - V::Z * side * 0.45 * wide;
        let thigh = [0.95 * h, 1.05 * h, 0.98 * h, 0.55 * (h + k), k];
        tube(&mut leg.thigh, &along(inside, limb.knee, thigh), 0.95);
        leg.shin = Builder::default();
        let shin = [0.98 * k, 1.04 * k, 0.6 * (k + a), 1.05 * a, a];
        tube(&mut leg.shin, &along(limb.knee, limb.ankle, shin), 1.);
        let thick = 0.42 * bulk * knee;
        let palm = limb.ball + V::Y * 0.9 * thick;
        taper(&mut leg.foot, limb.ankle, palm, girth.ankle, 1.25 * thick);
        oval(&mut leg.foot, palm, V::new(2.2, 0.9, 1.8) * thick);
        for toe in -2..=2 {
            // They spread, the fourth the longest, as a monitor's do.
            let fourth = (toe as f32 * side - 1.).abs();
            let (s, c) = (0.33 * toe as f32 + 0.22 * side).sin_cos();
            let way = V::new(c, 0., s);
            let far = self.toe * (1. - 0.13 * fourth);
            let knuckle = palm + way * 0.62 * far + V::Y * 0.2 * thick;
            let tip = palm + way * far - V::Y * 0.35 * thick;
            taper(&mut leg.toes, palm, knuckle, 0.8 * thick, 0.62 * thick);
            oval(&mut leg.toes, knuckle, V::splat(0.62 * thick));
            taper(&mut leg.toes, knuckle, tip, 0.62 * thick, 0.4 * thick);
            let point = tip + way * 0.32 * far - V::Y * 0.5 * thick;
            taper(&mut leg.claws, tip, point, 0.36 * thick, 0.05 * thick);
        }
        leg
    }
}

/// Tail, nose, half-width and acceptable difference in ground height.
pub fn footprint(lizard: Lizard) -> (f32, f32, f32, f64) {
    let plan = lizard.plan();
    let ends = [plan.sections[0], plan.sections[plan.sections.len() - 1]].map(|s| s[0]);
    let wide = 0.62 * plan.at(plan.roots[0])[3] + 1.12 * plan.thigh + plan.toe;
    (
        ends[0],
        ends[1],
        wide,
        0.05 + 0.02 * f64::from(ends[1] - ends[0]),
    )
}

pub fn model(lizard: Lizard) -> Model {
    let plan = lizard.plan();
    let [mut tail, mut trunk, mut head, mut eyes, mut tongue] =
        std::array::from_fn(|_| Builder::default());
    let ends = [plan.sections[0], plan.sections[plan.sections.len() - 1]].map(|s| s[0]);
    let (root, lap) = plan.joint(plan.tail);
    let (nape, fold) = plan.joint(plan.neck);
    plan.piece(&mut tail, [ends[0], plan.tail], [0., lap]);
    plan.piece(&mut trunk, [plan.tail, plan.neck], [lap, fold]);
    plan.piece(&mut head, [plan.neck, ends[1]], [fold, 0.]);
    let nose = V::new(ends[1], plan.at(ends[1])[1], 0.);
    // Its tongue rests in its mouth, the tips just inside, and slides out with the turned head.
    let (r, long) = (0.42 * plan.eye_m, 0.11 + 1.5 * plan.eye_m);
    let mouth = nose - V::new(0.016, 0.25 * plan.eye_m, 0.);
    let split = mouth - V::X * 0.36 * long;
    taper(&mut tongue, mouth - V::X * long, split, r, 0.8 * r);
    for side in [-1., 1.] {
        let tip = mouth + V::Z * side * 0.13 * long;
        taper(&mut tongue, split, tip, 0.7 * r, 0.12 * r);
        let eye = plan.eye * V::new(1., 1., side);
        oval(&mut eyes, eye, V::new(1., 1., 0.6) * plan.eye_m);
        // The brow over it.
        let brow = eye + V::new(-0.1, 0.85, -0.45 * side) * plan.eye_m;
        oval(&mut head, brow, V::new(1.6, 0.5, 0.8) * plan.eye_m);
    }
    if lizard == Lizard::Megalania {
        for side in [-1., 1.] {
            // Its nostrils are toward the end of its snout.
            let nostril = V::new(1.93, 0.905, 0.082 * side);
            oval(&mut eyes, nostril, V::new(0.022, 0.011, 0.010));
        }
    }
    let look = Motion::Head(nape, Style::Hunter);
    let scaly = |b, colour, legs, motion| {
        let Painted(mesh, colour, _) = painted(b, colour);
        let coat = Coat::new(plan.pattern, legs).with_skin(Skin::FineScales);
        (Painted(mesh, colour, coat), motion)
    };
    let middle = plan.at(0.)[1];
    let mut model = vec![
        scaly(trunk, plan.skin, 0., Motion::Heave(middle)),
        scaly(tail, plan.skin, 0., Motion::Sway(root)),
        scaly(head, plan.skin, 0., look),
        (painted(eyes, EYE), look),
        (painted(tongue, plan.tongue), Motion::Tongue),
    ];
    for hind in [true, false] {
        for side in [-1., 1.] {
            plan.leg(hind, side).onto(&mut model, plan.leg, CLAW);
        }
    }
    let claw = painted(Builder::default(), CLAW).1;
    for (Painted(_, colour, coat), motion) in &mut model {
        if matches!(motion, Motion::Leg(..)) && *colour != claw {
            *coat = Coat::new(plan.pattern, ALL_LEG_M).with_skin(Skin::FineScales);
        }
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limbs::Bone;

    const ALL: [Lizard; 3] = [Lizard::Perentie, Lizard::Tegu, Lizard::Megalania];

    /// The lowest and the highest corner of the parts of `model` that `pick` takes.
    fn span(model: &Model, pick: impl Fn(&Motion) -> bool) -> (V, V) {
        model
            .iter()
            .filter(|(_, motion)| pick(motion))
            .filter_map(|(Painted(mesh, ..), _)| {
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()
            })
            .flatten()
            .fold((V::MAX, V::MIN), |(lo, hi), &p| {
                (lo.min(p.into()), hi.max(p.into()))
            })
    }

    #[test]
    fn they_are_as_long_as_they_grow_and_stand_on_their_feet() {
        for (lizard, long) in ALL.into_iter().zip([1.95..2.1, 1.15..1.3, 4.6..5.]) {
            let model = model(lizard);
            let (lo, hi) = span(&model, |_| true);
            assert!(long.contains(&(hi.x - lo.x)), "{lizard:?}: {lo} {hi}");
            let size = hi.x - lo.x;
            assert!(lo.y.abs() < 0.006 * size, "{lizard:?}: {lo}");
            // The belly is off the ground, and the feet are well out to the sides.
            let (belly, back) = span(&model, |m| matches!(m, Motion::Heave(_)));
            assert!(belly.y > 0.02 * size, "{lizard:?}: {belly}");
            assert!(hi.z > 1.8 * back.z, "{lizard:?}: {hi} {back}");
            let (tail, nose, wide, _) = footprint(lizard);
            assert!((tail - lo.x).abs() < 0.01 && (nose - hi.x).abs() < 0.01);
            assert!((wide - hi.z).abs() < 0.2 * wide, "{lizard:?}: {wide} {hi}");
        }
    }

    #[test]
    fn each_has_four_jointed_legs_with_toes_and_claws() {
        for lizard in ALL {
            let model = model(lizard);
            let count = |bone| {
                let is = |m: &Motion| matches!(m, Motion::Leg(_, b) if *b == bone);
                model.iter().filter(|(_, m)| is(m)).count()
            };
            assert_eq!([Bone::Thigh, Bone::Shin, Bone::Foot].map(count), [4; 3]);
            assert_eq!(count(Bone::Toes), 8);
        }
    }

    #[test]
    fn the_tongue_rests_in_the_mouth() {
        for lizard in ALL {
            let model = model(lizard);
            let (back, tip) = span(&model, |m| matches!(m, Motion::Tongue));
            let nose = span(&model, |m| matches!(m, Motion::Head(..))).1;
            assert!(tip.x < nose.x - 0.01, "{lizard:?}: {tip} {nose}");
            // It comes out by a tenth of a metre, still in the mouth at its root.
            assert!(tip.x + 0.104 > nose.x + 0.05 && back.x + 0.104 < nose.x);
        }
    }

    #[test]
    fn all_its_skin_but_the_eyes_the_tongue_and_the_claws_is_scaly() {
        for lizard in ALL {
            let bare = model(lizard)
                .iter()
                .filter(|(Painted(_, _, coat), _)| coat.skin != Skin::FineScales)
                .count();
            assert_eq!(bare, 2 + 4, "{lizard:?}");
        }
    }
}
