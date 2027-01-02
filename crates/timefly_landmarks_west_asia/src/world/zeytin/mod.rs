//! Turkey, the sixth lot. A minaret that leans, a minaret with ribs, and a great many olives.
use super::anadolu::{SHEEP, TILE, arches, cottage, panes, seats};
use super::beylik::{LEAD, keep, minaret, walls};
use super::decapolis::{bits, crowd, flat};
use super::esnaf::sea;
use super::kilim::{pine, span};
use super::qamariya::on;
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    DARK as SHADE, LEAF, LOW, beast, bush, canoe, ease, ground, mix, odd, slow, tone,
};

mod deep;
mod stones;
mod towns;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "yivli-minare" => towns::yivli(s),
        "haci-bayram" => stones::bayram(s),
        "ivriz-relief" => deep::ivriz(s),
        "assos" => stones::assos(s),
        "ayvalik" => towns::ayvalik(s),
        "harput" => towns::harput(s),
        "niksar-castle" => towns::niksar(s),
        "gaziantep-pisirici-kastel" => deep::kastel(s),
        "basilica-therma" => deep::therma(s),
        "justinian-bridge" => stones::bridge(s),
        "priene" => stones::priene(s),
        "ballica-cave" => deep::ballica(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A temple's legs, all the way round. `up` is how much is left of each one, and 1 is all of it.
fn legs(
    s: &mut Site,
    c: Colour,
    [x, z, w, d]: [f32; 4],
    [nx, nz]: [usize; 2],
    [y, r, h]: [f32; 3],
    up: impl Fn(usize) -> f32,
) {
    let mut k = 0;
    for i in 0..nx {
        for j in 0..nz {
            if i > 0 && i < nx - 1 && j > 0 && j < nz - 1 {
                continue;
            }
            let p = Vec2::new(
                x + w * (i as f32 / (nx - 1) as f32 - 0.5),
                z + d * (j as f32 / (nz - 1) as f32 - 0.5),
            );
            let t = up(k);
            k += 1;
            if t <= 0. {
                continue;
            }
            let c = tone(c, (k as i32 * 5) % 9 - 4);
            s.post(
                c,
                p,
                &[(r, y - 0.2), (0.84 * r, y + h * t)],
                s.steps(10, 7, 5),
            );
            if t >= 1. {
                s.block(
                    c,
                    [p.x, p.y, 2.5 * r, 2.5 * r],
                    y + h - 0.5 * r,
                    y + h + 0.1,
                );
            }
        }
    }
}

/// A whole temple, with the lid on. It's long along x, and you go in at the +x end.
fn temple(s: &mut Site, c: Colour, [x, z, w, d]: [f32; 4], n: [usize; 2], [y, r, h]: [f32; 3]) {
    legs(s, c, [x, z, w, d], n, [y, r, h], |_| 1.);
    let room = [x - 0.02 * w, z, 0.66 * w, 0.56 * d];
    s.block(tone(c, -8), room, y - 0.2, y + h);
    let front = Vec3::new(room[0] + 0.5 * room[2] + 0.06, y, z);
    s.light(SHADE, front, Vec2::X, [0.2 * d, 0.7 * h], false);
    let over = [x, z, w + 2.6 * r, d + 2.6 * r];
    s.block(tone(c, 4), over, y + h, y + h + 0.16 * h);
    s.ridged(
        tone(TILE, 6),
        [x, z, over[2] + 0.8, over[3] + 0.8],
        y + 1.15 * h,
        0.17 * d,
    );
}

/// A tree that's the same from everywhere, because somebody's got to be the tallest.
pub(super) fn big(s: &mut Site, p: Vec2, g: f32, h: f32) {
    s.post(
        [112, 88, 68],
        p,
        &[(0.05 * h, g - 0.8), (0.035 * h, g + 0.5 * h)],
        6,
    );
    s.post(
        tone(LEAF, -4),
        p,
        &[
            (0.12 * h, g + 0.38 * h),
            (0.3 * h, g + 0.58 * h),
            (0.24 * h, g + 0.84 * h),
            (0., g + h),
        ],
        7,
    );
}

/// An olive tree. They go grey early and then they live for a thousand years.
fn olive(s: &mut Site, p: Vec2, g: f32, h: f32, i: usize) {
    let c = tone([138, 152, 112], (i as i32 * 7) % 23 - 11);
    s.post(
        [126, 112, 94],
        p,
        &[(0.09 * h, g - 0.4), (0.06 * h, g + 0.5 * h)],
        5,
    );
    s.post(
        c,
        p,
        &[
            (0.18 * h, g + 0.36 * h),
            (0.44 * h, g + 0.62 * h),
            (0.2 * h, g + 0.94 * h),
            (0., g + h),
        ],
        6,
    );
}
