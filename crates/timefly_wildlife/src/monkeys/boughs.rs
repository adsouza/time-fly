//! The branches that a troop of monkeys swings from. The crowns of a forest's trees are high up and
//! full of leaves, so each tree on a troop's way has side branches of its own under its crown, as
//! trees by a gap in the forest do. They reach out to both sides of the trunk, toward the trees
//! before and after it, and each crosses the way at one place: a grip. Between the last branch of
//! a tree and the first of the next the air is open, and there they leap.

use bevy_math::prelude::*;

/// A tree of the forest as it stands, in the troop's frame.
#[derive(Clone, Copy, Debug)]
pub struct Trunk {
    /// The middle of the trunk at the height of the branches, and its radius there (m).
    pub at: Vec3,
    pub radius: f32,
    /// How far (m) its middle goes aside with each metre up.
    pub lean: Vec3,
}

/// How high (m) over a tree's foot the branches are: over the undergrowth, and where the fly can
/// see monkeys against the trees.
pub const HIGH_M: [f32; 2] = [4.5, 13.0];
/// How far apart (m) two trees of a way stand.
pub const SPAN_M: [f32; 2] = [4.0, 12.0];
/// How sharply (radians) it turns at a tree at most.
pub const TURN: f32 = 1.05;
/// The shortest way (m) a troop goes, from its first tree to its last, and the longest.
pub const LONG_M: [f32; 2] = [13.0, 30.0];
/// How far (m) from the bark it passes a trunk, for a monkey to swing by.
const OFF_M: f32 = 0.85;
/// How far (in arms) it is from one branch of a tree to the next.
const STEP: f32 = 1.9;
/// The gap between two trees' branches: a share of the way from tree to tree, and its least and
/// most (in arms).
const GAP: f32 = 0.36;
const GAPS: [f32; 2] = [1.8, 5.2];
/// How far along a branch the grip is.
const GRIP: f32 = 0.76;
/// The thickness (m, its radius) of a branch's tip.
const TIP_M: f32 = 0.011;
/// How many pieces a branch is drawn in.
const PIECES: usize = 14;

/// Where a hand holds.
#[derive(Clone, Copy, Debug)]
pub struct Grip {
    pub at: Vec3,
    /// The way along the branch, toward its trunk.
    pub inward: Vec3,
}

/// A side branch, from inside its trunk to its tip.
#[derive(Clone, Debug)]
pub struct Bough {
    /// Points along its middle, and its radius there.
    pub points: Vec<(Vec3, f32)>,
    /// A number of its own.
    pub seed: u32,
}

/// The trees on a troop's way, with their branches and the grips in the order they come.
#[derive(Clone, Debug)]
pub struct Way {
    pub trees: Vec<Trunk>,
    pub boughs: Vec<Bough>,
    pub grips: Vec<Grip>,
}

/// A number (0 to 1) of `seed`'s own.
pub(super) fn dice(seed: u32, salt: u32) -> f32 {
    let h = seed.wrapping_mul(0x9e37_79b9) ^ salt.wrapping_mul(0x85eb_ca6b);
    let h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    let h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    ((h ^ (h >> 15)) & 0xffff) as f32 / 65_535.0
}

impl Bough {
    /// Out of `tree` and through `through` at [`GRIP`] of its way, on to `tip`.
    fn new(tree: &Trunk, through: Vec3, tip: Vec3, seed: u32) -> Self {
        let out = (through - tree.at).with_y(0.0);
        let long = out.length();
        let rise = (0.22 + 0.3 * dice(seed, 1)) * long + 0.15;
        let low = through.y - rise;
        let middle = tree.at + tree.lean * (low - tree.at.y);
        let root = middle.with_y(low) + out.normalize_or(Vec3::X) * (0.3 * tree.radius);
        let (u, v) = (GRIP, 1.0 - GRIP);
        let bend = (through - v * v * root - u * u * tip) / (2.0 * u * v);
        let thick = (0.028 + 0.02 * long).min(0.45 * tree.radius);
        let points = (0..=PIECES).map(|k| {
            let u = k as f32 / PIECES as f32;
            let v = 1.0 - u;
            let at = v * v * root + 2.0 * u * v * bend + u * u * tip;
            // It swells where it grows out of the bark.
            let bare = (at - middle).with_y(0.0).length() - tree.radius;
            let swells = 1.0 + 0.5 * (-bare.max(0.0) / 0.35).exp();
            (at, (thick + (TIP_M - thick) * u.powf(0.8)) * swells)
        });
        Self {
            points: points.collect(),
            seed,
        }
    }

    /// The place `u` (0 to 1) along it, and its radius there.
    pub fn at(&self, u: f32) -> (Vec3, f32) {
        let far = u.clamp(0.0, 1.0) * PIECES as f32;
        let k = (far as usize).min(PIECES - 1);
        let ((a, ra), (b, rb)) = (self.points[k], self.points[k + 1]);
        (a.lerp(b, far - k as f32), ra.lerp(rb, far - k as f32))
    }

    fn grip(&self) -> Grip {
        let (at, radius) = self.at(GRIP);
        let inward = (self.at(GRIP - 0.1).0 - at).normalize_or(Vec3::X);
        Grip {
            at: at - Vec3::Y * (0.5 * radius),
            inward,
        }
    }
}

impl Way {
    /// Past `trees`, for monkeys whose arms are `arm_m` long.
    pub fn new(trees: Vec<Trunk>, arm_m: f32, seed: u32) -> Option<Self> {
        let last = trees.len().checked_sub(1).filter(|n| *n >= 1)?;
        let flat = |i: usize| trees[i].at.with_y(0.0);
        let on = |i: usize| (flat(i + 1) - flat(i)).normalize_or(Vec3::X);
        // By the outside of each turn.
        let sides: Vec<Vec3> = (0..=last)
            .map(|i| {
                let (before, after) = (on(i.saturating_sub(1)), on(i.min(last - 1)));
                let ahead = (before + after).normalize_or(after);
                // The ends go by the turn next to them.
                let near = i.clamp(1, last.max(2) - 1);
                let left = last < 2 || on(near - 1).cross(on(near)).y >= 0.0;
                let right = ahead.cross(Vec3::Y);
                if left { right } else { -right }
            })
            .collect();
        let peg = |i: usize| trees[i].at + sides[i] * (trees[i].radius + OFF_M);
        let step = STEP * arm_m;
        // Each grip's tree, its place, and which way from its trunk it is.
        let mut places: Vec<(usize, Vec3, Vec3)> = Vec::new();
        let ends = |far: [f32; 2], i: usize, ahead: Vec3| {
            far.map(|s| (i, peg(i) + ahead * (s * step), ahead * s.signum()))
        };
        let ahead = |i: usize| (peg(i + 1) - peg(i)).normalize_or(Vec3::X);
        places.extend(ends([-1.5, -0.5], 0, ahead(0)));
        for i in 0..last {
            let (from, to, ahead) = (peg(i), peg(i + 1), ahead(i));
            let long = from.distance(to);
            let gap = (GAP * long).clamp(GAPS[0] * arm_m, GAPS[1] * arm_m);
            let (first, most) = (0.5 * step, 0.5 * (long - gap));
            let count = ((most - first) / step).round().max(0.0) as usize + 1;
            let far = |k: usize| match count {
                1 => most.max(0.5 * first),
                _ => first + (most - first) * k as f32 / (count - 1) as f32,
            };
            places.extend((0..count).map(|k| (i, from + ahead * far(k), ahead)));
            places.extend(
                (0..count)
                    .rev()
                    .map(|k| (i + 1, to - ahead * far(k), -ahead)),
            );
        }
        places.extend(ends([0.5, 1.5], last, ahead(last - 1)));
        let (mut boughs, mut grips) = (Vec::new(), Vec::new());
        for (k, (i, at, out)) in places.into_iter().enumerate() {
            let own = seed.wrapping_add(977 * k as u32);
            let off = |salt| 2.0 * dice(own, salt) - 1.0;
            // Some trees have theirs higher up than others.
            let tree_up = 0.3 * (2.0 * dice(seed.wrapping_add(i as u32), 11) - 1.0);
            let through = at
                + out * (0.07 * step * off(2))
                + sides[i] * (0.1 * off(3))
                + Vec3::Y * (tree_up + 0.11 * off(4));
            let tip = through
                + sides[i] * (0.5 + 0.25 * dice(own, 5))
                + out * (0.1 + 0.3 * dice(own, 6))
                + Vec3::Y * (0.12 + 0.12 * dice(own, 7));
            let bough = Bough::new(&trees[i], through, tip, own);
            grips.push(bough.grip());
            boughs.push(bough);
        }
        // Some on the other side too.
        for (i, tree) in trees.iter().enumerate() {
            for k in 0..3 {
                let own = seed.wrapping_add(7_919 * (3 * i + k + 1) as u32);
                let turn = -1.0 + k as f32 + 0.5 * (dice(own, 8) - 0.5);
                let out = Quat::from_rotation_y(turn) * -sides[i];
                let long = 1.4 + 1.6 * dice(own, 9);
                let up = Vec3::Y * (0.9 * dice(own, 10) - 0.3);
                let through = tree.at + out * (tree.radius + long) + up;
                let tip = through + out * (0.3 * long) + Vec3::Y * 0.2;
                boughs.push(Bough::new(tree, through, tip, own));
            }
        }
        Some(Self {
            trees,
            boughs,
            grips,
        })
    }
}

/// Whether monkeys could go from `a` to `b`, tree to tree.
fn spans(a: &Trunk, b: &Trunk) -> bool {
    let span = a.at.with_y(0.0).distance(b.at.with_y(0.0));
    (SPAN_M[0]..=SPAN_M[1]).contains(&span)
}

/// How far (m) it is along `trees`, from the first to the last.
pub fn long_m(trees: &[Trunk]) -> f32 {
    trees.windows(2).map(|p| p[0].at.distance(p[1].at)).sum()
}

/// The longest way past trees from `from` that keeps within [`LONG_M`] and turns no sharper than
/// [`TURN`], `clear` telling whether nothing stands between two of them.
pub fn string(from: usize, trees: &[Trunk], clear: impl Fn(&Trunk, &Trunk) -> bool) -> Vec<usize> {
    let mut best = (0.0, vec![from]);
    let mut open = vec![(0.0_f32, vec![from])];
    // Enough for a tree among many: each has a few within reach.
    let mut looks = 400;
    while let Some((long_m, way)) = open.pop() {
        if long_m > best.0 {
            best = (long_m, way.clone());
        }
        let here = way[way.len() - 1];
        let ahead = way.len().checked_sub(2).map(|k| {
            let along = trees[here].at - trees[way[k]].at;
            along.with_y(0.0).normalize_or_zero()
        });
        for (k, next) in trees.iter().enumerate() {
            looks -= 1;
            if looks < 0 {
                return best.1;
            }
            let on = (next.at - trees[here].at).with_y(0.0);
            let turns = ahead.is_some_and(|a| a.dot(on.normalize_or_zero()) < TURN.cos());
            let long_m = long_m + on.length();
            if way.contains(&k)
                || turns
                || long_m > LONG_M[1]
                || !spans(&trees[here], next)
                || !clear(&trees[here], next)
            {
                continue;
            }
            let mut way = way.clone();
            way.push(k);
            open.push((long_m, way));
        }
    }
    best.1
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub fn tree(x: f32, z: f32) -> Trunk {
        Trunk {
            at: Vec3::new(x, 8.0, z),
            radius: 0.3,
            lean: Vec3::new(0.12, 0.0, -0.05),
        }
    }

    pub fn trees() -> Vec<Trunk> {
        vec![
            tree(0.0, 0.0),
            tree(8.0, 1.0),
            tree(14.0, 6.0),
            tree(22.0, 6.5),
        ]
    }

    const ARM_M: f32 = 0.6;

    #[test]
    fn every_grip_is_on_a_branch_that_grows_out_of_a_trunk() {
        for seed in 0..40 {
            let way = Way::new(trees(), ARM_M, seed).unwrap();
            assert!(way.boughs.len() > way.grips.len());
            for bough in &way.boughs {
                let (root, _) = bough.points[0];
                let within = way.trees.iter().any(|tree| {
                    let middle = tree.at + tree.lean * (root.y - tree.at.y);
                    let off = (root - middle).with_y(0.0).length();
                    off < 0.35 * tree.radius
                });
                assert!(within, "a branch begins in the air at {root}");
                let long: f32 = (bough.points.windows(2))
                    .map(|p| p[0].0.distance(p[1].0))
                    .sum();
                assert!((0.7..6.5).contains(&long), "{long} m long");
            }
            for (grip, bough) in way.grips.iter().zip(&way.boughs) {
                let (at, radius) = bough.at(GRIP);
                assert!(at.distance(grip.at) <= radius);
            }
        }
    }

    #[test]
    fn no_branch_reaches_from_tree_to_tree() {
        let way = Way::new(trees(), ARM_M, 3).unwrap();
        // The widest gap on the way from each tree to the next is one to leap.
        let gaps = way.grips.windows(2).map(|p| p[0].at.distance(p[1].at));
        let wide = gaps.filter(|gap| *gap > 3.0 * ARM_M).count();
        assert_eq!(wide, way.trees.len() - 1);
        for bough in &way.boughs {
            let near = |p: Vec3| {
                let off = way.trees.iter().map(|t| (t.at - p).with_y(0.0).length());
                (off.clone().enumerate())
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(i, _)| i)
            };
            let ends = [bough.points[0].0, bough.points[PIECES].0].map(near);
            assert_eq!(ends[0], ends[1]);
        }
    }

    #[test]
    fn a_way_takes_in_the_trees_in_line_and_no_sharp_turn() {
        let trees = [
            tree(0.0, 0.0),
            tree(7.0, 0.0),
            tree(14.0, 2.0),
            tree(7.0, 6.0),
            tree(40.0, 0.0),
        ];
        assert_eq!(string(0, &trees, |_, _| true), [0, 1, 2]);
        // With something in the way it goes round.
        let blocked = |a: &Trunk, b: &Trunk| a.at.x + b.at.x != 21.0 || a.at.z + b.at.z > 5.0;
        assert_ne!(string(0, &trees, blocked), [0, 1, 2]);
        assert_eq!(string(4, &trees, |_, _| true), [4]);
        assert!((14.0..15.0).contains(&long_m(&trees[..3])));
        assert!(Way::new(vec![tree(0.0, 0.0)], ARM_M, 1).is_none());
    }
}
