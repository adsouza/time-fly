//! Flies about inside every building the fly may enter, and looks from where its camera ends.
use std::f32::consts::TAU;

use super::doors::tests::{ENTERABLE, lit};
use super::models::{Collider, Model};
use crate::prelude::*;
use bevy_math::DVec3;
use timefly_core::flight::obstacles::{Obstacle, sweep_share};

fn unit(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed >> 8) as f32 / (1u32 << 24) as f32
}

fn boxes(c: &[Collider]) -> Vec<Obstacle> {
    c.iter()
        .map(|c| c.obstacle(c.centre.as_dvec3(), c.yaw))
        .collect()
}

/// Triangles in a tree of boxes.
struct Drawn {
    tris: Vec<[Vec3; 3]>,
    nodes: Vec<(Vec3, Vec3, usize, usize, usize)>,
}

impl Drawn {
    fn of(m: &Model) -> Self {
        let mut d = Drawn {
            tris: m.triangles().collect(),
            nodes: vec![],
        };
        let n = d.tris.len();
        d.split(0, n);
        d
    }
    fn split(&mut self, from: usize, to: usize) -> usize {
        let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for p in self.tris[from..to].iter().flatten() {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
        let at = self.nodes.len();
        self.nodes.push((lo, hi, from, to, 0));
        if to - from > 6 {
            let s = hi - lo;
            let k = if s.x >= s.y && s.x >= s.z {
                0
            } else if s.y >= s.z {
                1
            } else {
                2
            };
            let mid = (from + to) / 2;
            let key = |t: &[Vec3; 3]| t[0][k] + t[1][k] + t[2][k];
            self.tris[from..to]
                .select_nth_unstable_by(mid - from, |a, b| key(a).total_cmp(&key(b)));
            self.split(from, mid);
            let right = self.split(mid, to);
            self.nodes[at].4 = right;
        }
        at
    }
    /// How far the first face is along `d`, and whether it is seen from behind.
    fn first(&self, p: Vec3, d: Vec3) -> Option<(f32, bool)> {
        let inv = d.recip();
        let mut best: Option<(f32, bool)> = None;
        let mut todo = vec![0];
        while let Some(i) = todo.pop() {
            let (lo, hi, from, to, right) = self.nodes[i];
            let (a, b) = ((lo - p) * inv, (hi - p) * inv);
            let near = a.min(b).max_element().max(0.0);
            if near > a.max(b).min_element() || best.is_some_and(|b| near > b.0) {
                continue;
            }
            if right > 0 {
                todo.extend([i + 1, right]);
                continue;
            }
            for [a, b, c] in &self.tris[from..to] {
                let (e, f) = (*b - *a, *c - *a);
                let n = e.cross(f);
                let det = -d.dot(n);
                if det.abs() < 1e-9 {
                    continue;
                }
                let o = p - *a;
                let t = o.dot(n) / det;
                let q = o.cross(d);
                let (u, v) = (f.dot(q) / det, -e.dot(q) / det);
                if t > 0.0 && u >= 0.0 && v >= 0.0 && u + v <= 1.0 && best.is_none_or(|b| t < b.0) {
                    best = Some((t, d.dot(n) > 0.0));
                }
            }
        }
        best
    }
    /// Whether `p` lies inside something solid: every way out shows the back of a face.
    fn buried(&self, p: Vec3) -> bool {
        (0..24).all(|i| {
            let y = (i as f32 + 0.5) / 12.0 - 1.0;
            let r = (1.0 - y * y).sqrt();
            let a = i as f32 * 2.4;
            let d = Vec3::new(r * a.cos(), y, r * a.sin());
            self.first(p, d).is_some_and(|h| h.1)
        })
    }
}

#[test]
#[ignore = "prints how often a look ends inside each building; about 10 s in release"]
fn survey() {
    let only = std::env::var("ONLY").unwrap_or_default();
    let only = &only;
    std::thread::scope(|s| {
        for first in 0..3 {
            s.spawn(move || {
                for (id, _) in ENTERABLE.iter().skip(first).step_by(3) {
                    if only.is_empty() || only.split(',').any(|o| o == *id) {
                        look(id, &lit(id).pop().expect("a building"), 3_000);
                    }
                }
            });
        }
    });
}

/// Flies `looks` random hops about `m`'s lit rooms and looks back from a random way behind each:
/// how many it made, and how many left the fly and the eye within something solid.
fn look(id: &str, m: &Model, looks: usize) -> (usize, usize, usize) {
    let drawn = Drawn::of(m);
    let mut solid = boxes(&m.colliders);
    for d in &m.doors {
        solid.extend(boxes(&d.colliders(0.0)));
    }
    let rooms = boxes(&m.lamps.iter().map(|l| l.room).collect::<Vec<_>>());
    let mut seed = 77u32;
    let (mut n, mut flies, mut eyes) = (0, 0, 0);
    let mut worst: Vec<(Vec3, Vec3)> = vec![];
    let per = looks / m.lamps.len();
    for l in &m.lamps {
        let start = l.at.as_dvec3();
        let mut p = start;
        for _ in 0..per {
            let way = |s: &mut u32| {
                let y = 2.0 * unit(s) - 1.0;
                let a = TAU * unit(s);
                let r = (1.0 - y * y).sqrt();
                Vec3::new(r * a.cos(), y, r * a.sin()).as_dvec3()
            };
            let step = way(&mut seed) * f64::from(1.0 + 7.0 * unit(&mut seed));
            let near: Vec<Obstacle> = solid
                .iter()
                .filter(|o| o.anchor().distance(p) < o.extent_m() + 20.0)
                .copied()
                .collect();
            let q = p + step * (sweep_share(p, p + step, 0.1, &near) - 1e-6).max(0.0);
            if !rooms.iter().any(|r| r.holds(q, 0.0)) {
                continue;
            }
            p = q;
            let back = way(&mut seed) * DVec3::new(1.0, 0.35, 1.0);
            let back = back.normalize() * f64::from(1.0 + 9.0 * unit(&mut seed));
            let eye = p + back * sweep_share(p, p + back, 0.05, &near);
            n += 1;
            let (f, e) = (drawn.buried(p.as_vec3()), drawn.buried(eye.as_vec3()));
            flies += usize::from(f);
            eyes += usize::from(e);
            if e && worst.len() < 400 {
                worst.push((p.as_vec3(), eye.as_vec3()))
            }
            if f {
                p = start
            }
        }
    }
    let show: Vec<String> = worst
        .iter()
        .step_by((worst.len() / 4).max(1))
        .take(4)
        .map(|(_, e)| format!("({:.1} {:.1} {:.1})", e.x, e.y, e.z))
        .collect();
    println!(
        "{id:34} boxes {:5} looks {n:5} fly {:5.1}% eye {:5.1}%  {}",
        solid.len(),
        100.0 * flies as f32 / n as f32,
        100.0 * eyes as f32 / n as f32,
        show.join(" ")
    );
    (n, flies, eyes)
}

/// Tony's shot of 2026-12-24 at the 1974 stop: the fly had strafed 0.3 m into the gold dome's
/// skin, whose upright boxes stood outside its slope, and the camera behind it 0.8 m.
#[test]
fn strafing_under_the_dome_of_the_rock_stops_at_its_soffit() {
    let m = lit("dome-of-the-rock").pop().expect("the gold dome");
    let drawn = Drawn::of(&m);
    let solid = boxes(&m.colliders);
    let (fly, eye) = (Vec3::new(7.71, 29.09, 1.19), Vec3::new(7.80, 29.56, 2.06));
    assert!(drawn.buried(fly) && drawn.buried(eye));
    for k in 0..48 {
        // Off the seams between the dome's faces, where a ray may slip through.
        let way = Quat::from_rotation_y(TAU * (k as f32 + 0.3) / 48.0);
        for y in [23.0, 26.0, 29.09, 31.0, 33.0] {
            let from = DVec3::new(0.0, y, 0.0);
            let to = from + (way * Vec3::X * 12.0).as_dvec3();
            let stop = |from: DVec3, to: DVec3, radius: f64| {
                from + (to - from) * sweep_share(from, to, radius, &solid)
            };
            let fly = stop(from, to, 0.1);
            assert!(!drawn.buried(fly.as_vec3()), "the fly at {fly}");
            // And it comes near: no unseen wall hangs before the soffit.
            let there = (fly - from).as_vec3();
            let left = drawn
                .first(fly.as_vec3(), there.normalize())
                .expect("a dome")
                .0;
            assert!(left < 0.6, "{left} m short at {fly}");
            // Its camera, any way behind or beside it.
            for turn in 0..12 {
                let back = way * Quat::from_rotation_y(TAU * turn as f32 / 12.0);
                let arm = (back * Vec3::new(0.9, 0.35, 0.0) * 8.0).as_dvec3();
                let eye = stop(fly, fly + arm, 0.05);
                assert!(!drawn.buried(eye.as_vec3()), "the eye at {eye}");
            }
        }
    }
}

/// The halls whose domes and leaning roofs are shells keep the fly and its camera in the air, but
/// for a brush with a boxed fitting (the Foundation Stone): one look in 200 at most. With upright
/// boxes for the Dome of the Rock's shells it was one in 20.
#[test]
fn no_look_inside_a_shelled_hall_ends_within_its_walls() {
    for id in ["dome-of-the-rock", "taj-mahal", "london-british-museum"] {
        let m = lit(id).pop().expect("a hall");
        let (looks, flies, eyes) = look(id, &m, 1_500);
        assert!(
            looks > 1_000 && flies + eyes <= looks / 200,
            "{id}: {flies} {eyes}"
        );
    }
}
