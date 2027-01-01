//! Islands and holes and salt, and who's been busy in them. Madagascar and Uganda.
use super::lofty::{bush, wood};
use super::oases::{DARK, WHITE, palm};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{Beast, beast, bird, elephant},
        ease, hut,
    },
    moons::{folk, odd, tone},
    rift::{canoe, cow, ground, mix, slow, thorn},
};
use crate::sculpt::{carve, melt};

mod banks;
mod holes;
mod islands;
mod royal;

const RED: Colour = [172, 62, 46];
const GRANITE: Colour = [172, 160, 148];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "nosy-lonjo" => islands::lonjo(s),
        "nosy-iranja" => islands::iranja(s),
        "anjanaharibe" => islands::forest(s),
        "mahafaly-tomb" => royal::tomb(s),
        "manjakamiadana" => royal::palace(s),
        "bigo-ditches" => banks::bigo(s),
        "ntusi-mounds" => banks::ntusi(s),
        "kibiro-salt" => banks::kibiro(s),
        "nyero-rocks" => holes::nyero(s),
        "kitum-cave" => holes::kitum(s),
        "garama-cave" => holes::garama(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Somebody with a long tail, holding on. `at` is where they're holding.
fn lemur(s: &mut Site, at: Vec3, [body, face]: [Colour; 2], tail: f32) {
    if !s.near() {
        return;
    }
    s.block(body, [at.x, at.z, 0.6, 0.6], at.y, at.y + 1.1);
    s.block(body, [at.x, at.z + 0.1, 0.56, 0.6], at.y + 1.05, at.y + 1.6);
    s.block(
        face,
        [at.x, at.z + 0.44, 0.34, 0.1],
        at.y + 1.12,
        at.y + 1.46,
    );
    for d in [-1., 1.] {
        s.block(
            body,
            [at.x + 0.32 * d, at.z, 0.16, 0.16],
            at.y + 1.5,
            at.y + 1.78,
        );
        s.rod(
            body,
            at + Vec3::new(0.3 * d, 0.9, 0.2),
            at + Vec3::new(0.5 * d, 0.3, 0.7),
            0.09,
        );
    }
    if tail > 0. {
        s.rod(
            body,
            at + Vec3::new(0., 0.1, -0.2),
            at + Vec3::new(0.1, -tail, -0.4),
            0.11,
        );
    }
}

/// Circles in circles, on whatever wall you've got.
fn circles(
    s: &mut Site,
    c: Colour,
    [x, y, r]: [f32; 3],
    rings: usize,
    wall: &dyn Fn(f32, f32) -> Vec3,
) {
    let n = 14;
    for k in 0..rings {
        let q = r * (1. - k as f32 / rings as f32);
        for j in 0..n {
            let [a, b] = [j, j + 1].map(|j| q * Vec2::from_angle(TAU * j as f32 / n as f32));
            s.rod(c, wall(x + a.x, y + a.y), wall(x + b.x, y + b.y), 0.05);
        }
    }
}

/// How high you'd land, coming straight down.
fn top_of(rock: impl Fn(Vec3) -> f32, p: Vec2, from: f32) -> f32 {
    let mut y = from;
    while rock(Vec3::new(p.x, y, p.y)) > 0. && y > 0. {
        y -= 0.25;
    }
    y
}

/// Lumps, for rock.
fn bumps(p: Vec3) -> f32 {
    (0.42 * p.x + 1.3 * (0.31 * p.z).sin()).sin() * (0.37 * p.y + 0.5 * (0.4 * p.z).cos()).cos()
}
