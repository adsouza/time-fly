use super::*;
use crate::Seat;
use crate::models::{Lod, build};
use timefly_core::landmarks::params::Params;
use timefly_core::landmarks::table::shipped;

/// A cone under one box, turned, keeps boxes only under its slope, and a box that fits stays as
/// it was.
#[test]
fn a_box_is_cut_back_to_the_slope_under_it() {
    let mut m = Model::default();
    let ring: Vec<Vec3> = (0..24)
        .map(|k| Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / 24.0) * (Vec3::X * 20.0))
        .chain([Vec3::Y * 40.0])
        .collect();
    let sides: Vec<[usize; 3]> = (0..24).map(|k| [k, (k + 1) % 24, 24]).collect();
    m.part([200; 3]).add(&ring, &sides);
    m.part([90; 3]).cuboid(
        Vec3::new(60.0, 5.0, 0.0),
        Vec3::new(10.0, 10.0, 10.0),
        Quat::IDENTITY,
    );
    let shed = Collider {
        shell: None,
        yaw: 0.0,
        centre: Vec3::new(60.0, 5.0, 0.0),
        half: Vec3::splat(5.0),
    };
    m.colliders = vec![
        Collider {
            shell: None,
            yaw: 0.6,
            centre: Vec3::Y * 20.0,
            half: Vec3::splat(20.0),
        },
        shed,
    ];
    fit_colliders(&mut m);
    assert!(m.colliders.contains(&shed));
    let stops = |p: Vec3| {
        m.colliders.iter().any(|c| {
            let local = Quat::from_rotation_y(c.yaw).inverse() * (p - c.centre);
            (local.abs() - c.half).max_element() <= 0.0
        })
    };
    assert!(stops(Vec3::new(0.3, 30.0, 0.2)) && stops(Vec3::new(14.0, 5.0, 0.2)));
    assert!(!stops(Vec3::new(17.0, 25.0, 0.0)) && !stops(Vec3::new(0.0, 36.0, 12.0)));
}

/// How far (m) to the side of a box's top the model may reach its height: a tile up a steep wall.
const ASIDE_M: f32 = 5.0;

fn push_max(q: &mut std::collections::VecDeque<(usize, f32)>, idx: usize, val: f32) {
    if val == f32::NEG_INFINITY {
        return;
    }
    while q.back().is_some_and(|&(_, v)| v <= val) {
        q.pop_back();
    }
    q.push_back((idx, val));
}

/// The ground (m²) under the boxes, and how much of it has a box with nothing drawn within `rise`
/// m of its top.
fn standing(seen: &Tops, colliders: &[Collider], rise: f32) -> (f32, f32) {
    if colliders.is_empty() || seen.n == 0 {
        return (0.0, 0.0);
    }
    let clip = |v: f32| (v.max(0.0) as usize).min(seen.n - 1);
    let mut x0 = seen.n;
    let mut z0 = seen.n;
    let mut x1 = 0usize;
    let mut z1 = 0usize;
    for c in colliders {
        let span = c.half.xz().length();
        let (lo, hi) = (seen.at(c.centre.xz() - span), seen.at(c.centre.xz() + span));
        x0 = x0.min(clip(lo.x));
        z0 = z0.min(clip(lo.y));
        x1 = x1.max(clip(hi.x));
        z1 = z1.max(clip(hi.y));
    }
    if x0 > x1 || z0 > z1 {
        return (0.0, 0.0);
    }
    let (w, h) = (x1 - x0 + 1, z1 - z0 + 1);
    let mut felt = vec![f32::NEG_INFINITY; w * h];
    for c in colliders {
        let turn = Quat::from_rotation_y(c.yaw).inverse();
        let span = c.half.xz().length();
        let (lo, hi) = (seen.at(c.centre.xz() - span), seen.at(c.centre.xz() + span));
        let top = c.centre.y + c.half.y;
        for z in clip(lo.y)..=clip(hi.y) {
            for x in clip(lo.x)..=clip(hi.x) {
                let p = (Vec2::new(x as f32, z as f32) + 0.5 - seen.n as f32 / 2.0) * seen.cell;
                let local = turn * (Vec3::new(p.x, 0.0, p.y) - c.centre.with_y(0.0));
                if local.x.abs() <= c.half.x && local.z.abs() <= c.half.z {
                    let y = &mut felt[(z - z0) * w + (x - x0)];
                    *y = y.max(top);
                }
            }
        }
    }
    let r = (ASIDE_M / seen.cell).ceil() as usize;
    let sx0 = x0.saturating_sub(r);
    let sx1 = (x1 + r).min(seen.n - 1);
    let sz0 = z0.saturating_sub(r);
    let sz1 = (z1 + r).min(seen.n - 1);
    let sh = sz1 - sz0 + 1;
    // Separable sliding max matching `Tops::within(p, (ASIDE_M / cell).ceil())` in O(w * sh).
    let mut row_max = vec![f32::NEG_INFINITY; sh * w];
    let mut q = std::collections::VecDeque::with_capacity(2 * r + 1);
    for sz in sz0..=sz1 {
        q.clear();
        let init_end = (x0 + r).min(sx1);
        for sx in sx0..=init_end {
            push_max(&mut q, sx, seen.over(sx, sz));
        }
        let row = &mut row_max[(sz - sz0) * w..][..w];
        for (lx, dst) in row.iter_mut().enumerate() {
            let x = x0 + lx;
            if lx > 0 {
                let right = x + r;
                if right <= sx1 {
                    push_max(&mut q, right, seen.over(right, sz));
                }
            }
            let left = x.saturating_sub(r);
            while q.front().is_some_and(|&(idx, _)| idx < left) {
                q.pop_front();
            }
            *dst = q.front().map_or(f32::NEG_INFINITY, |&(_, v)| v);
        }
    }
    let (mut all, mut empty) = (0u32, 0u32);
    for lx in 0..w {
        q.clear();
        let init_end = (z0 + r).min(sz1);
        for sz in sz0..=init_end {
            push_max(&mut q, sz, row_max[(sz - sz0) * w + lx]);
        }
        for lz in 0..h {
            let z = z0 + lz;
            if lz > 0 {
                let bot = z + r;
                if bot <= sz1 {
                    push_max(&mut q, bot, row_max[(bot - sz0) * w + lx]);
                }
            }
            let top_idx = z.saturating_sub(r);
            while q.front().is_some_and(|&(idx, _)| idx < top_idx) {
                q.pop_front();
            }
            let top = felt[lz * w + lx];
            if top <= 0.5 {
                continue;
            }
            all += 1;
            let drawn = q.front().map_or(f32::NEG_INFINITY, |&(_, v)| v).max(0.0);
            empty += u32::from(top - drawn > rise);
        }
    }
    let area = seen.cell * seen.cell;
    (all as f32 * area, empty as f32 * area)
}

#[test]
fn standing_sliding_max_matches_within_scan() {
    let mut m = Model::default();
    m.part([180; 3]).cuboid(
        Vec3::new(0.0, 5.0, 0.0),
        Vec3::new(14.0, 10.0, 10.0),
        Quat::IDENTITY,
    );
    m.colliders = vec![
        Collider {
            shell: None,
            yaw: 0.35,
            centre: Vec3::new(2.0, 6.0, 1.0),
            half: Vec3::new(14.0, 6.0, 12.0),
        },
        Collider {
            shell: None,
            yaw: 0.0,
            centre: Vec3::new(-28.0, 4.0, 18.0),
            half: Vec3::new(6.0, 4.0, 6.0),
        },
    ];
    let half = reach(&m.colliders);
    let cell = 0.5;
    let seen = Tops::drawn(&m, cell, half);
    let fast = standing(&seen, &m.colliders, RISE_M + 1.0);
    // Brute-force oracle using `Tops::within`.
    let mut felt = vec![f32::NEG_INFINITY; seen.n * seen.n];
    let clip = |v: f32| (v.max(0.0) as usize).min(seen.n - 1);
    for c in &m.colliders {
        let turn = Quat::from_rotation_y(c.yaw).inverse();
        let span = c.half.xz().length();
        let (lo, hi) = (seen.at(c.centre.xz() - span), seen.at(c.centre.xz() + span));
        for z in clip(lo.y)..=clip(hi.y) {
            for x in clip(lo.x)..=clip(hi.x) {
                let p = (Vec2::new(x as f32, z as f32) + 0.5 - seen.n as f32 / 2.0) * cell;
                let local = turn * (Vec3::new(p.x, 0.0, p.y) - c.centre.with_y(0.0));
                if local.x.abs() <= c.half.x && local.z.abs() <= c.half.z {
                    let y = &mut felt[z * seen.n + x];
                    *y = y.max(c.centre.y + c.half.y);
                }
            }
        }
    }
    let (mut all, mut empty) = (0u32, 0u32);
    for z in 0..seen.n {
        for x in 0..seen.n {
            let top = felt[z * seen.n + x];
            if top <= 0.5 {
                continue;
            }
            all += 1;
            let p = (Vec2::new(x as f32, z as f32) + 0.5 - seen.n as f32 / 2.0) * cell;
            empty +=
                u32::from(top - seen.within(p, (ASIDE_M / cell).ceil()).max(0.0) > RISE_M + 1.0);
        }
    }
    let oracle = (all as f32 * cell * cell, empty as f32 * cell * cell);
    assert_eq!(fast, oracle);
}

/// The fly is stopped only by what it can see: over every shipped stage, at most a twenty-fifth of
/// the ground the boxes stand on has a box well over anything drawn. Until 2026-12-22 the boxes
/// of some 60 landmarks stood over open air, over two thirds of Daisen Kofun's and nine tenths of
/// Bagan's.
#[test]
fn no_landmark_stops_the_fly_with_nothing_there() {
    let stages: Vec<_> = shipped()
        .entries
        .iter()
        .flat_map(|e| e.stages.iter().map(move |s| (e, s)))
        .collect();
    let check = |t: usize| {
        let mut wrong = Vec::new();
        let mut seen = 0;
        for (e, s) in stages.iter().skip(t).step_by(4) {
            // A terraced river's boxes are its pools' floors, over ground the terrain draws.
            if matches!(s.params, Params::TerracedWater(_)) {
                continue;
            }
            let Some(mut m) = build(&s.params, &Seat::default(), Lod::Full) else {
                continue;
            };
            let fitted_tops = fit_colliders_with_tops(&mut m);
            seen += 1;
            let half = reach(&m.colliders);
            let cell = (half / 400.0).clamp(0.5, 4.0);
            let owned_tops;
            let tops = match fitted_tops {
                Some((ref t, fh, fc)) if fh == half && fc == cell => t,
                _ => {
                    owned_tops = Tops::drawn(&m, cell, half);
                    &owned_tops
                }
            };
            let (all, empty) = standing(tops, &m.colliders, RISE_M + 1.0);
            if empty > 0.04 * all && empty > 30.0 {
                wrong.push(format!("{} {}: {empty:.0} of {all:.0} m²", e.id, s.from));
            }
        }
        (seen, wrong)
    };
    let (seen, mut wrong) = std::thread::scope(|scope| {
        let parts: Vec<_> = (0..4).map(|t| scope.spawn(move || check(t))).collect();
        parts
            .into_iter()
            .map(|p| p.join().expect("a share of the stages"))
            .fold((0, Vec::new()), |(n, mut all), (k, some)| {
                all.extend(some);
                (n + k, all)
            })
    });
    assert!(seen > 2_000, "{seen} stages");
    wrong.sort();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
