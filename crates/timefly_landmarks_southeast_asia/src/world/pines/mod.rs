//! Cold woods and wet ones, a long way up. Things here are very big, or very old, or are beavers.
use super::atolls::{LIME, LOW, SOOT, bird, cottage, glider, ground, launch, mix, pane, tree};
use super::moana::{OAK, folk, odd, tone};
use super::mossy::{along, beast, conifer, firs, tent, wobble};
use super::windy::{deer, herd, tiger, wader};
use super::*;
use timefly_core::ease::smoothstep_f32 as ease;
use timefly_landmarks_kit::world::falls::Fall;

mod cold;
mod swamp;
mod tall;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "putorana-reindeer" => cold::reindeer(s),
        "blagodatnoye" => cold::shore(s),
        "margerie-glacier" => cold::glacier(s),
        "beaver-dam" => swamp::beavers(s),
        "artery-lake" => swamp::artery(s),
        "chesser-island" => swamp::chesser(s),
        "tall-trees" => tall::redwoods(s),
        "hoh-mosses" => tall::hoh(s),
        "cades-cove" => tall::cove(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A cabin of logs, `[x, z, l, w]`, with a chimney at one end.
fn cabin(s: &mut Site, [x, z, l, w]: [f32; 4], lo: f32) {
    let logs = [142, 118, 92];
    if s.full() {
        for i in 0..7 {
            let y = lo + 0.2 + 0.36 * i as f32;
            for k in [-0.5, 0.5] {
                s.rod(
                    logs,
                    Vec3::new(x - 0.5 * l - 0.2, y, z + k * w),
                    Vec3::new(x + 0.5 * l + 0.2, y, z + k * w),
                    0.18,
                );
            }
        }
    }
    s.block(tone(logs, -8), [x, z, l, w], lo - 0.6, lo + 2.6);
    s.ridged([112, 98, 82], [x, z, l + 0.9, w + 1.2], lo + 2.5, 0.5 * w);
    s.block(
        [146, 136, 126],
        [x + 0.5 * l + 0.6, z, 1.1, 1.7],
        lo - 0.6,
        lo + 3.4 + 0.5 * w,
    );
    pane(
        s,
        SOOT,
        Vec3::new(x, lo, z + 0.5 * w + 0.2),
        Vec2::Y,
        [1., 1.9],
    );
}

/// A canoe with `n` people in.
fn canoe(s: &mut Site, c: Colour, p: Vec2, turn: f32, lo: f32, n: usize) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        s.taper(c, [0., 0., 4., 0.5], lo - 0.2, lo + 0.4, [5.2, 0.9]);
        for i in 0..n {
            let x = -1.4 + 2.8 * i as f32 / (n - 1).max(1) as f32;
            folk(s, &[(x, 0.)], lo - 0.3);
        }
    });
}

/// A stream too thin for the ground to draw, along `line`, wherever `ok` says.
fn creek(
    s: &mut Site,
    c: Colour,
    line: &[(f32, f32, f32)],
    lo: impl Fn(Vec2) -> f32,
    ok: impl Fn(Vec2) -> bool,
) {
    for w in line.windows(2) {
        let n = s.steps(14, 9, 4);
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|k| {
                let t = k as f32 / n as f32;
                Vec2::new(
                    w[0].0 + t * (w[1].0 - w[0].0),
                    w[0].1 + t * (w[1].1 - w[0].1),
                )
            });
            if ok(a) && ok(b) {
                let [y, z] = [a, b].map(|p| lo(p) + 0.6);
                s.girder(
                    c,
                    2. * w[0].2 + 0.8,
                    point(a, y),
                    point(b, z),
                    [y - 0.9, z - 0.9],
                );
            }
        }
    }
}
