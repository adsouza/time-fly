//! Iran, the first lot. There's a mountain that smokes and a lake that went out and didn't come back.
use super::decapolis::{bits, crowd, flat, rooms};
use super::qamariya::on;
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    DARK as SHADE, LOW, OAK, bird, bush, camel, canoe, cow, ease, ground, mix, odd, palm, slow,
    tone,
};

mod brick;
mod stone;
mod wide;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "bastam" => brick::bastam(s),
        "ribat-i-sharaf" => brick::sharaf(s),
        "lar-bazaar" => brick::lar(s),
        "blue-mosque-tabriz" => brick::kabud(s),
        "imam-reza-shrine" => brick::reza(s),
        "risbaf-mill" => brick::risbaf(s),
        "kangavar" => stone::kangavar(s),
        "chahar-qapi" => stone::qapi(s),
        "konar-sandal" => stone::sandal(s),
        "damavand" => wide::damavand(s),
        "lake-hamoun" => wide::hamoun(s),
        "harra-forest" => wide::harra(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const BRICK: Colour = [206, 168, 122];
const MUD: Colour = [202, 168, 126];
const SKY: Colour = [66, 166, 172];
const INK: Colour = [42, 82, 142];

/// Sand for a town to stand on.
fn dust(p: Vec2) -> Colour {
    mix([216, 190, 152], [196, 166, 128], 0.5 + 0.9 * slow(p, 0.05))
}

/// The big front door of a Persian building: a wall that's all arch. `turn` and it looks the other way.
fn iwan(
    s: &mut Site,
    c: Colour,
    p: Vec2,
    turn: f32,
    [w, h]: [f32; 2],
    lo: f32,
    tile: Option<Colour>,
) {
    s.placed(p, turn, |s| {
        s.block(c, [0., -1., w, 3.], lo - 1., lo + h);
        if let Some(t) = tile {
            s.light(
                t,
                Vec3::new(0., lo, 0.56),
                Vec2::Y,
                [0.86 * w, 0.92 * h],
                true,
            );
            s.light(
                tone(c, 12),
                Vec3::new(0., lo, 0.62),
                Vec2::Y,
                [0.74 * w, 0.84 * h],
                true,
            );
        }
        s.light(
            tone(c, -66),
            Vec3::new(0., lo, 0.68),
            Vec2::Y,
            [0.66 * w, 0.78 * h],
            true,
        );
        s.light(
            SHADE,
            Vec3::new(0., lo, 0.74),
            Vec2::Y,
            [0.2 * w, 0.3 * h],
            true,
        );
    });
}

/// A wall of arches from `a` to `b`, with the arches looking left as you walk.
fn arcade(s: &mut Site, c: Colour, a: Vec2, b: Vec2, lo: f32, h: f32, n: usize) {
    let d = b - a;
    let turn = d.y.atan2(d.x);
    s.placed(0.5 * (a + b), turn, |s| {
        let l = d.length();
        s.block(c, [0., -2., l, 4.], lo - 1., lo + h);
        for i in 0..if s.near() { n } else { 0 } {
            let u = l * ((i as f32 + 0.5) / n as f32 - 0.5);
            s.light(
                tone(c, -58),
                Vec3::new(u, lo, 0.05),
                Vec2::Y,
                [0.68 * l / n as f32, 0.74 * h],
                true,
            );
        }
    });
}

/// A Persian dome. It's an onion that's been to school.
fn onion(s: &mut Site, c: Colour, p: Vec2, lo: f32, r: f32) {
    s.post(
        c,
        p,
        &[
            (0.96 * r, lo),
            (0.96 * r, lo + 0.5 * r),
            (1.06 * r, lo + 0.8 * r),
            (1.02 * r, lo + 1.15 * r),
            (0.8 * r, lo + 1.6 * r),
            (0.42 * r, lo + 1.98 * r),
            (0.06 * r, lo + 2.25 * r),
            (0., lo + 2.5 * r),
        ],
        s.steps(24, 16, 8),
    );
}

/// A minaret with a balcony for shouting from. `lo` to the very tip is `h`.
fn minar(s: &mut Site, c: Colour, p: Vec2, [lo, h]: [f32; 2], r: f32, hat: Colour) {
    let n = s.steps(14, 10, 6);
    s.post(c, p, &[(1.1 * r, lo - 1.), (0.86 * r, lo + 0.8 * h)], n);
    s.post(
        hat,
        p,
        &[
            (1.3 * r, lo + 0.79 * h),
            (1.4 * r, lo + 0.83 * h),
            (0.8 * r, lo + 0.831 * h),
            (0.76 * r, lo + 0.93 * h),
            (0., lo + h),
        ],
        n,
    );
}
