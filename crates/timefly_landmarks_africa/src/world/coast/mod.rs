//! West Africa's coast and its rivers: a house and a fort where people were sold across the sea, a
//! Portuguese fortress, a governor's palace and a plantation's hospital; rings of stone, hills of
//! shells and a village on a hill; a goddess's grove, and two strongholds of dry stone.
use super::*;
use crate::castles::segment;
use crate::world::masonry::arabia::pane;
use crate::world::masonry::caucasus::Lie;
use crate::world::masonry::maghreb::{WAYS, hillside};
use crate::world::masonry::rumelia::hip;
use crate::world::masonry::savanna::{hut, mudwall, thatch};

mod agua_ize;
mod bassam;
mod cidade;
mod dgb;
mod dioron;
mod goree;
mod goree_plan;
mod iwol;
mod iwol_plan;
mod kulumbimbi;
mod kunta;
mod osun;
mod sukur;
mod wassu;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "kulumbimbi" => kulumbimbi::cathedral(s),
        "goree-island" => goree::island(s),
        "kunta-kinteh-island" => kunta::island(s),
        "cidade-velha-fort" => cidade::fort(s),
        "grand-bassam-palace" => bassam::palace(s),
        "agua-ize-hospital" => agua_ize::hospital(s),
        "wassu-stone-circles" => wassu::circles(s),
        "iwol-village" => iwol::village(s),
        "dioron-boumak" => dioron::mound(s),
        "osun-osogbo-grove" => osun::shrines(s),
        "sukur-hidi-palace" => sukur::palace(s),
        "diy-gid-biy" => dgb::ruins(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const ROOFTILE: Colour = [168, 92, 66];
const WHITEWASH: Colour = [232, 226, 212];
const WOOD: Colour = [98, 72, 52];
const STRAW: Colour = [172, 146, 92];
const STRAW_DARK: Colour = [134, 112, 74];
const BARK: Colour = [146, 130, 120];
const SHADE: Colour = [48, 40, 36];

/// A baobab `h` high whose trunk is `r` thick at the foot, with a crown of leaves or bare.
pub(super) fn baobab(s: &mut Site, foot: Vec3, h: f32, r: f32, leaves: bool) {
    let (p, y) = (foot.xz(), foot.y);
    let line = [
        (1.25 * r, y),
        (r, y + 0.14 * h),
        (0.86 * r, y + 0.42 * h),
        (0.34 * r, y + 0.55 * h),
    ];
    s.post(BARK, p, &line, s.steps(14, 9, 6));
    let n = s.steps(9, 7, 5);
    for i in 0..n {
        let way = Vec2::from_angle(2.4 * i as f32 + h);
        let from = point(p + way * 0.45 * r, y + (0.36 + 0.015 * i as f32) * h);
        let out = (0.24 + 0.16 * spread(i * 5)) * h;
        let up = if i == 0 {
            0.88
        } else {
            0.68 + 0.2 * spread(i * 3)
        };
        let tip = point(p + way * out, y + up * h);
        s.rod(BARK, from, tip, 0.22 * r);
        if s.full() {
            for turn in [-0.5, 0.5] {
                let end = tip + point(Vec2::from_angle(turn).rotate(way) * 0.12 * h, 0.05 * h);
                s.rod(BARK, tip, end, 0.09 * r);
            }
        }
        if leaves {
            let w = 0.15 * h;
            let puff = [
                (0.3 * w, tip.y - 0.4 * w),
                (w, tip.y + 0.1 * w),
                (0.6 * w, tip.y + 0.7 * w),
                (0., tip.y + w),
            ];
            s.post([98, 118, 66], tip.xz(), &puff, s.steps(8, 6, 4));
        }
    }
}

/// A palm `h` high.
pub(super) fn palm(s: &mut Site, p: Vec2, h: f32) {
    let top = point(p + Vec2::new(0.06 * h, 0.03 * h), h);
    s.rod(BARK, point(p, 0.), top, 0.18);
    let n = s.steps(10, 7, 5);
    for i in 0..n {
        let way = radial(i, n);
        let mid = top + point(way * 1.7, 0.7);
        let side = point(way.perp() * 0.45, 0.);
        let end = top + point(way * 3.4, -0.9);
        let part = s.m.part([88, 116, 58]);
        for up in [Vec3::Y, Vec3::NEG_Y] {
            face(
                part,
                &[top - side * 0.3, top + side * 0.3, mid + side, mid - side],
                up,
            );
            face(part, &[mid - side, mid + side, end], up);
        }
    }
}

/// A closed line about the origin, `half` wide each way and lumpy by the share `lump`.
fn oval(half: Vec2, n: usize, lump: f32, seed: usize) -> Vec<Vec2> {
    let line = |i: usize| radial(i, n) * half * (1. - lump * spread(seed * 17 + i * 5));
    (0..n).map(line).collect()
}

/// How far inside `outline` the point `p` lies, negative outside.
fn inside(outline: &[Vec2], p: Vec2) -> f32 {
    let (mut near, mut odd) = (f32::MAX, false);
    for (i, &a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        let way = b - a;
        let t = ((p - a).dot(way) / way.length_squared().max(0.01)).clamp(0., 1.);
        near = near.min(p.distance(a + way * t));
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            odd = !odd;
        }
    }
    if odd { near } else { -near }
}

/// A table of points in tenths of a metre.
fn metres<const N: usize>(rows: &[[i16; 2]; N]) -> Vec<Vec2> {
    rows.iter()
        .map(|r| 0.1 * Vec2::new(f32::from(r[0]), f32::from(r[1])))
        .collect()
}
