//! A person to carve ([`timefly_landmarks::sculpt`]): a head with a face, and a clothed body about
//! any set of joints. In metres, `+x` the way they face, `+y` up and `+z` to their right. Of each
//! pair the left comes first.

use bevy::prelude::*;
use timefly_landmarks::sculpt::{carve, egg, limb, melt};

pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// `y` read off `table`'s `(at, value)` rows, eased between them.
pub fn along<const N: usize>(table: [(f32, f32); N], y: f32) -> f32 {
    let k = table.partition_point(|r| r.0 <= y).clamp(1, N - 1);
    let ((a, p), (b, q)) = (table[k - 1], table[k]);
    let t = ((y - a) / (b - a)).clamp(0.0, 1.0);
    p + (q - p) * t * t * (3.0 - 2.0 * t)
}

/// A pleat's section: broad round ridges and narrow deep valleys, 0 to 1.
pub fn pleat(t: f32) -> f32 {
    ((0.5 * t).sin().powi(2) + 0.02).powf(0.35)
}

/// A box of `half` its size, its edges rounded over `soft` metres.
pub fn block(p: Vec3, centre: Vec3, half: Vec3, soft: f32) -> f32 {
    let q = (p - centre).abs() - half + soft;
    q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - soft
}

/// `shape`, which lies within `radius` of `centre`, but only near to it: from afar the ball round it
/// is near enough.
pub fn within(p: Vec3, centre: Vec3, radius: f32, shape: impl FnOnce() -> f32) -> f32 {
    let off = p.distance(centre) - radius;
    if off > 0.6 * radius { off } else { shape() }
}

/// How the hair is worn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hair {
    Bald,
    Cropped,
    /// To the shoulders.
    Long,
    /// Drawn back to a knot.
    Knot,
}

#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub hair: Hair,
    pub beard: bool,
}

/// A head from the chin's foot (the origin) to the crown (1 up), its eyes shut.
pub fn head(p: Vec3, look: Look) -> f32 {
    let side = v(p.x, p.y, p.z.abs());
    let skull = egg(p, v(-0.09, 0.62, 0.0), v(0.44, 0.38, 0.335));
    let jaw = egg(p, v(0.07, 0.29, 0.0), v(0.27, 0.27, 0.235));
    let chin = egg(p, v(0.265, 0.085, 0.0), v(0.085, 0.075, 0.1));
    let cheek = egg(side, v(0.2, 0.37, 0.14), v(0.11, 0.12, 0.1));
    let mut face = melt(melt(skull, jaw, 0.14), melt(chin, cheek, 0.05), 0.1);
    let socket = egg(side, v(0.41, 0.505, 0.14), v(0.13, 0.066, 0.1));
    face = carve(face, socket, 0.04);
    let lid = egg(side, v(0.262, 0.497, 0.14), v(0.08, 0.05, 0.075));
    // Where the lids meet.
    let shut = limb(
        side,
        v(0.345, 0.468, 0.08),
        v(0.3, 0.468, 0.205),
        [0.016, 0.012],
    );
    let brow = limb(
        side,
        v(0.318, 0.585, 0.05),
        v(0.24, 0.59, 0.215),
        [0.04, 0.03],
    );
    let nose = limb(p, v(0.318, 0.57, 0.0), v(0.41, 0.35, 0.0), [0.036, 0.052]);
    let wing = egg(side, v(0.36, 0.33, 0.05), v(0.055, 0.04, 0.04));
    face = melt(
        carve(face.min(lid), shut, 0.01),
        melt(brow, melt(nose, wing, 0.02), 0.03),
        0.025,
    );
    let lips = egg(p, v(0.31, 0.2, 0.0), v(0.052, 0.062, 0.105));
    let line = limb(
        side,
        v(0.37, 0.202, 0.0),
        v(0.3, 0.198, 0.11),
        [0.012, 0.012],
    );
    face = carve(melt(face, lips, 0.04), line, 0.012);
    let ear = egg(side, v(-0.05, 0.43, 0.3), v(0.075, 0.115, 0.045));
    face = melt(face, ear, 0.02);
    if look.beard {
        let locks = 0.03 * pleat(34.0 * p.z + 9.0 * p.y);
        let mass = egg(p, v(0.16, 0.07, 0.0), v(0.24, 0.23, 0.225)) - locks + 0.012;
        let mouth = egg(p, v(0.42, 0.2, 0.0), v(0.13, 0.055, 0.09));
        let lip = limb(
            side,
            v(0.35, 0.265, 0.02),
            v(0.27, 0.2, 0.13),
            [0.028, 0.022],
        );
        face = melt(face, carve(mass, mouth, 0.03).max(p.y - 0.3), 0.03);
        face = melt(face, lip, 0.02);
    }
    let bare = egg(p, v(0.42, 0.36, 0.0), v(0.36, 0.42, 0.265));
    match look.hair {
        Hair::Bald => face,
        Hair::Cropped => {
            let lie = 0.012 * pleat(46.0 * p.z + 20.0 * p.x);
            let cap = egg(p, v(-0.11, 0.635, 0.0), v(0.46, 0.4, 0.352)) - lie;
            let over_ears = 0.38 + 0.55 * (p.x + 0.12).max(0.0) - p.y;
            face.min(carve(cap, bare, 0.03).max(over_ears))
        }
        Hair::Long => {
            let locks = 0.035 * pleat(30.0 * side.z + 10.0 * p.x + 3.0 * p.y);
            let cap = egg(p, v(-0.12, 0.62, 0.0), v(0.5, 0.44, 0.39));
            let fall = egg(p, v(-0.2, 0.2, 0.0), v(0.3, 0.52, 0.36)).max(-0.12 - p.y);
            let parted = 0.02 * (1.0 - (12.0 * p.z).abs()).max(0.0);
            let hair = melt(cap, fall, 0.1) - locks + 0.012 + parted;
            face.min(carve(hair, bare, 0.04))
        }
        Hair::Knot => {
            let locks = 0.014 * pleat(38.0 * p.y + 12.0 * p.x);
            let cap = egg(p, v(-0.12, 0.63, 0.0), v(0.47, 0.41, 0.36)) - locks;
            let knot = egg(p, v(-0.55, 0.7, 0.0), v(0.17, 0.16, 0.17)) - locks;
            let over_ears = 0.36 + 0.55 * (p.x + 0.12).max(0.0) - p.y;
            face.min(melt(carve(cap, bare, 0.03).max(over_ears), knot, 0.05))
        }
    }
}

/// What they wear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dress {
    /// Trousers, and a shirt that hangs over them.
    Shirt,
    /// Trousers, and a jacket open over a shirt.
    Jacket,
    /// A frock or skirt, its hem this high over the ground.
    Skirt(f32),
    /// Shorts alone.
    Shorts,
}

/// A body about its joints.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    /// The middle of the hips, and the way to the right one.
    pub hips: Vec3,
    pub hips_right: Vec3,
    /// The middle between the shoulders, and the way to the right one.
    pub chest: Vec3,
    pub right: Vec3,
    pub knees: [Vec3; 2],
    pub ankles: [Vec3; 2],
    pub toes: [Vec3; 2],
    pub elbows: [Vec3; 2],
    pub wrists: [Vec3; 2],
    /// The way each hand points.
    pub hands: [Vec3; 2],
    /// How the head is turned from facing `+x`, upright, and its height.
    pub face: Quat,
    pub head_m: f32,
    pub look: Look,
    pub dress: Dress,
    /// How stout they are: 1 is slim.
    pub stout: f32,
    /// How far (m) the belly stands out.
    pub belly: f32,
}

/// What the arms of someone who stands do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arms {
    Down,
    /// Hands together before the belt.
    Clasped,
    /// One hand on the breast.
    Heart,
    /// Folded on the chest.
    Folded,
    Behind,
    /// Hands on the belly.
    Belly,
}

impl Body {
    /// Someone 1.7 m tall who stands easily.
    pub fn standing(arms: Arms, look: Look, dress: Dress) -> Body {
        let (elbow, wrist, hand) = match arms {
            Arms::Down => (
                v(-0.05, 1.09, 0.25),
                v(0.03, 0.84, 0.25),
                v(0.25, -1.0, -0.05),
            ),
            Arms::Clasped => (
                v(-0.03, 1.09, 0.27),
                v(0.17, 0.93, 0.08),
                v(0.35, -0.35, -0.9),
            ),
            Arms::Heart => (v(0.03, 1.1, 0.25), v(0.19, 1.25, 0.04), v(0.1, 0.35, -0.9)),
            Arms::Folded => (v(0.05, 1.1, 0.25), v(0.21, 1.16, 0.0), v(0.0, 0.1, -1.0)),
            Arms::Behind => (
                v(-0.13, 1.11, 0.25),
                v(-0.16, 0.93, 0.07),
                v(-0.2, -0.5, -0.8),
            ),
            Arms::Belly => (v(-0.02, 1.08, 0.27), v(0.2, 1.05, 0.12), v(0.25, 0.0, -0.9)),
        };
        let left = |p: Vec3| v(p.x, p.y, -p.z);
        let mut body = Body {
            hips: v(0.0, 0.92, 0.0),
            hips_right: Vec3::Z,
            chest: v(-0.01, 1.37, 0.0),
            right: Vec3::Z,
            knees: [v(0.02, 0.49, -0.1), v(0.02, 0.49, 0.1)],
            ankles: [v(-0.02, 0.08, -0.11), v(-0.02, 0.08, 0.11)],
            toes: [v(0.16, 0.035, -0.14), v(0.16, 0.035, 0.14)],
            elbows: [left(elbow), elbow],
            wrists: [left(wrist), wrist],
            hands: [left(hand), hand],
            face: Quat::IDENTITY,
            head_m: 0.225,
            look,
            dress,
            stout: 1.0,
            belly: 0.0,
        };
        match arms {
            // The left arm hangs.
            Arms::Heart => {
                body.elbows[0] = v(-0.05, 1.09, -0.25);
                body.wrists[0] = v(0.03, 0.84, -0.25);
                body.hands[0] = v(0.25, -1.0, 0.05);
            }
            // One forearm lies over the other.
            Arms::Folded => {
                body.wrists[0] += v(-0.05, -0.05, 0.0);
            }
            _ => {}
        }
        body
    }

    /// The same body with its weight on one leg, the other a little before it.
    pub fn at_ease(mut self) -> Body {
        self.hips += v(0.0, 0.0, 0.035);
        self.hips_right = v(0.0, 0.12, 1.0).normalize();
        self.knees[0] += v(0.07, -0.01, -0.02);
        self.ankles[0] += v(0.09, 0.0, -0.03);
        self.toes[0] += v(0.09, 0.0, -0.05);
        self
    }

    /// The middle of the chin's foot, about which the head turns.
    pub fn chin(&self) -> Vec3 {
        let up = (self.chest - self.hips).normalize();
        self.chest + up * 0.115 + self.face * v(0.03, 0.0, 0.0) + Vec3::Y * 0.02
    }

    /// The distance to the head and neck.
    pub fn bust(&self, p: Vec3) -> f32 {
        let chin = self.chin();
        let q = self.face.inverse() * (p - chin);
        let head = head(q / self.head_m, self.look) * self.head_m;
        let top = chin + self.face * v(-0.035, 0.05, 0.0);
        let neck = limb(p, self.chest + v(0.0, -0.01, 0.0), top, [0.062, 0.05]);
        melt(head, neck, 0.02)
    }

    /// The distance to all of the body but the head.
    pub fn trunk(&self, p: Vec3) -> f32 {
        let up = self.chest - self.hips;
        let tall = up.length();
        let up = up / tall;
        let q = p - self.hips;
        let t = q.dot(up) / tall;
        let right = self
            .hips_right
            .lerp(self.right, t.clamp(0.0, 1.0))
            .normalize();
        let ahead = up.cross(right).normalize();
        let (out, side) = (q.dot(ahead), q.dot(ahead.cross(up)));
        let clothed = self.dress != Dress::Shorts;
        let wide = self.stout * along([(-0.1, 0.16), (0.4, 0.132), (0.78, 0.158), (1.02, 0.11)], t);
        let deep = self.stout
            * along(
                [(-0.1, 0.115), (0.4, 0.098), (0.75, 0.122), (1.05, 0.07)],
                t,
            );
        let round = Vec2::new(out / deep, side / wide).length();
        let ribs = (round - 1.0) * deep.min(wide);
        let ribs = ribs.max((t - 1.0) * tall).max((-0.12 - t) * tall);
        let shoulders =
            [-1.0, 1.0].map(|s| self.chest + self.right * s * 0.155 * self.stout - up * 0.02);
        let hips = [-1.0, 1.0].map(|s| self.hips + self.hips_right * s * 0.085);
        let nape = self.chest + up * 0.05;
        let yoke = shoulders.map(|s| limb(p, nape, s, [0.055, 0.058]));
        let mut trunk = melt(ribs, yoke[0].min(yoke[1]), 0.07);
        if self.belly > 0.0 {
            let at = self.hips + up * 0.13 + ahead * (0.04 + 0.5 * self.belly);
            let ball = egg(p, at, Vec3::splat(0.1 + 0.5 * self.belly));
            trunk = melt(trunk, ball, 0.08);
        }
        let mut limbs = f32::INFINITY;
        for i in 0..2 {
            limbs = limbs.min(self.arm(p, shoulders[i], i, clothed));
            limbs = limbs.min(self.leg(p, hips[i], i));
        }
        // Far off, the cloth is only a little nearer.
        let skirted = matches!(self.dress, Dress::Skirt(_));
        if trunk.min(limbs) > if skirted { 0.35 } else { 0.12 } {
            return trunk.min(limbs) - if skirted { 0.15 } else { 0.05 };
        }
        // Cloth hangs in soft folds, more of them low.
        let turn = side.atan2(out);
        let folds = |many: f32, deep: f32| deep * pleat(many * turn + 9.0 * t);
        let mut cloth = f32::INFINITY;
        if clothed {
            cloth = trunk - 0.012 - folds(9.0, 0.006 * (1.4 - t).clamp(0.0, 1.0));
            let hem = q.dot(up) + 0.13;
            let flare = ((round * 0.9) - 1.0) * deep.min(wide);
            let tail = flare.max(-hem).max(q.dot(up) - 0.12);
            cloth = melt(cloth.max(-hem), tail - folds(11.0, 0.008), 0.03);
        }
        if self.dress == Dress::Jacket {
            let open = 0.02 + 0.06 * (0.75 - t).abs();
            let front = (side.abs() - open).max(0.05 - out);
            let coat = trunk - 0.03 - folds(7.0, 0.006);
            let coat = coat.max(-(q.dot(up) + 0.17));
            cloth = cloth.min(carve(coat, front, 0.01));
        }
        if let Dress::Skirt(hem_m) = self.dress {
            // From the waist to the hem, over both legs.
            let low = 0.5 * (self.ankles[0] + self.ankles[1]) * v(1.0, 0.0, 1.0) + Vec3::Y * hem_m;
            let from = self.hips + Vec3::Y * 0.12;
            let d = ((from.y - p.y) / (from.y - low.y)).max(0.0);
            let axis = from.lerp(low, d.min(1.05));
            let q = p - axis;
            let (out, side) = (q.dot(ahead), q.dot(right));
            let spread = along([(0.0, 0.13), (0.3, 0.175), (1.0, 0.235)], d) * self.stout;
            let ring = Vec2::new(out / (0.86 * spread), side / spread).length() - 1.0;
            let folds = 0.03 * d.min(1.0) * pleat(10.0 * side.atan2(out) + 1.5 * d);
            let skirt = (ring * 0.86 * spread - folds + 0.01)
                .max(low.y - p.y)
                .max(p.y - from.y);
            cloth = melt(cloth, skirt, 0.03);
        }
        trunk.min(cloth).min(limbs)
    }

    fn arm(&self, p: Vec3, shoulder: Vec3, i: usize, clothed: bool) -> f32 {
        let (elbow, wrist, thick) = (self.elbows[i], self.wrists[i], self.stout);
        let bare = melt(
            limb(p, shoulder, elbow, [0.055 * thick, 0.042 * thick]),
            limb(p, elbow, wrist, [0.042 * thick, 0.027]),
            0.02,
        );
        let way = self.hands[i].normalize();
        let palm = limb(p, wrist, wrist + way * 0.07, [0.028, 0.034]);
        let fingers = limb(p, wrist + way * 0.08, wrist + way * 0.15, [0.031, 0.018]);
        // The thumb is on the side toward the face.
        let toward = (self.chest + Vec3::Y * 0.2 - wrist).reject_from_normalized(way);
        let toward = toward.normalize_or(Vec3::Y);
        let thumb = limb(
            p,
            wrist + way * 0.02 + toward * 0.02,
            wrist + way * 0.085 + toward * 0.045,
            [0.016, 0.012],
        );
        let mut arm = melt(bare, melt(palm, fingers, 0.015).min(thumb), 0.015);
        if clothed {
            let long = self.dress == Dress::Jacket;
            let cuff = if long {
                elbow.lerp(wrist, 0.9)
            } else {
                shoulder.lerp(elbow, 0.75)
            };
            let sleeve = if long {
                melt(
                    limb(p, shoulder, elbow, [0.075, 0.062]),
                    limb(p, elbow, cuff, [0.062, 0.05]),
                    0.03,
                )
            } else {
                limb(p, shoulder, cuff, [0.072, 0.064])
            };
            let wrinkle = 0.006 * pleat(70.0 * (p - shoulder).dot((elbow - shoulder).normalize()));
            arm = arm.min(sleeve - wrinkle);
        }
        arm
    }

    fn leg(&self, p: Vec3, hip: Vec3, i: usize) -> f32 {
        let (knee, ankle, toe) = (self.knees[i], self.ankles[i], self.toes[i]);
        let (calf, thick) = (knee.lerp(ankle, 0.35), self.stout);
        let bare = melt(
            limb(p, hip, knee, [0.088 * thick, 0.055 * thick]),
            melt(
                limb(p, knee, ankle, [0.052 * thick, 0.036]),
                egg(p, calf, Vec3::splat(0.056 * thick)),
                0.04,
            ),
            0.02,
        );
        let heel = ankle + (ankle - toe).normalize_or_zero() * 0.03 - Vec3::Y * 0.03;
        let foot = melt(limb(p, heel, toe, [0.042, 0.034]), bare, 0.03);
        let wrinkle = |many: f32| 0.007 * pleat(many * (p - hip).dot((knee - hip).normalize()));
        match self.dress {
            Dress::Shirt | Dress::Jacket => {
                let cuff = knee.lerp(ankle, 0.93);
                let cloth = melt(
                    limb(p, hip, knee, [0.1 * thick, 0.076 * thick]),
                    limb(p, knee, cuff, [0.076 * thick, 0.07 * thick]),
                    0.03,
                );
                foot.min(cloth - wrinkle(38.0))
            }
            Dress::Shorts => {
                let cuff = hip.lerp(knee, 0.7);
                foot.min(limb(p, hip, cuff, [0.108 * thick, 0.095 * thick]) - wrinkle(30.0))
            }
            Dress::Skirt(_) => foot,
        }
    }

    /// The box round all of it.
    pub fn bounds(&self) -> [Vec3; 2] {
        let crown = self.chin() + self.face * Vec3::Y * 0.6 * self.head_m;
        let hands = [0, 1].map(|i| self.wrists[i] + self.hands[i].normalize() * 0.1);
        let joints = [
            self.knees,
            self.ankles,
            self.toes,
            self.elbows,
            self.wrists,
            hands,
        ];
        let ends = [self.hips, self.chest, crown];
        let all = joints.iter().flatten().chain(&ends);
        let (lo, hi) = all.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(*p), hi.max(*p))
        });
        let skirt = matches!(self.dress, Dress::Skirt(_));
        let room = 0.2 * self.stout + if skirt { 0.12 } else { 0.0 } + self.belly;
        [lo - v(room, 0.08, room), hi + v(room, 0.2, room)]
    }
}
