//! Turkey, the second lot. There's a monastery that's holding on, a town that had to be moved out of the bath, and Father Christmas.
use super::decapolis::{bits, crowd, flat};
use super::qamariya::on;
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, beast, bush, dhow, ease, ground, mix, odd, slow, tone,
};

mod churches;
mod cities;
mod people;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "sumela-monastery" => churches::sumela(s),
        "st-nicholas-myra" => churches::nicholas(s),
        "st-paul-tarsus" => churches::paul(s),
        "st-peter-antioch" => churches::peter(s),
        "myra-tombs" => cities::myra(s),
        "sagalassos" => cities::sagalassos(s),
        "perge" => cities::perge(s),
        "aizanoi-zeus-temple" => cities::aizanoi(s),
        "zeugma" => cities::zeugma(s),
        "ahlat-tombstones" => people::ahlat(s),
        "haci-bektas-complex" => people::bektas(s),
        "birgi-cakiraga-mansion" => people::birgi(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

pub(super) const MARBLE: Colour = [226, 218, 204];
pub(super) const TILE: Colour = [194, 102, 70];

/// A row of arches along a wall. `a` and `b` are the two ends, and `out` is the way they look.
pub(super) fn arches(
    s: &mut Site,
    c: Colour,
    [a, b]: [Vec2; 2],
    out: Vec2,
    n: usize,
    y: f32,
    size: [f32; 2],
) {
    for i in 0..if s.near() { n } else { 0 } {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + 0.06 * out;
        s.light(c, Vec3::new(p.x, y, p.y), out, size, true);
    }
}

/// The same with flat tops, for houses.
pub(super) fn panes(
    s: &mut Site,
    c: Colour,
    [a, b]: [Vec2; 2],
    out: Vec2,
    n: usize,
    y: f32,
    [w, h]: [f32; 2],
) {
    for i in 0..if s.near() { n } else { 0 } {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + 0.06 * out;
        s.patch(c, Vec3::new(p.x, y, p.y), out, [-0.5 * w, 0.5 * w], [0., h]);
    }
}

/// Seats going up in half a ring, with the open side to +z. Some of them have gone if it's been a long time.
pub(super) fn seats(
    s: &mut Site,
    c: Colour,
    p: Vec2,
    [near, far]: [f32; 2],
    [lo, rise]: [f32; 2],
    old: bool,
) {
    let rows = s.steps(20, 10, 5);
    let deep = (far - near) / rows as f32;
    for k in 0..rows {
        let top = lo + 0.9 + (rise - 0.9) * (k + 1) as f32 / rows as f32;
        let (mut a, mut b) = (0.96 * PI, 2.04 * PI);
        if old {
            a += 0.07 * odd(3 * k) + 0.004 * k as f32;
            b -= 0.09 * odd(3 * k + 1) + 0.004 * k as f32;
        }
        let c = tone(
            c,
            ((k * 5) % 11) as i32 - 6 - if k == rows / 2 { 18 } else { 0 },
        );
        s.arc(
            c,
            p,
            [near + deep * k as f32, deep + 0.03],
            [a, b],
            s.steps(28, 18, 10),
            [lo - 4., top],
        );
    }
}

/// A house with a red roof on. `q` is where, `g` is how high the ground is there.
pub(super) fn cottage(s: &mut Site, q: Vec2, g: f32, i: usize) {
    let k = i as i32;
    let h = 3.6 + 2.4 * odd(i + 3);
    let w = 8. + 3. * odd(i + 9);
    s.block(
        tone([228, 212, 186], (k * 7) % 19 - 9),
        [q.x, q.y, w, 7.4],
        g - 4.,
        g + h,
    );
    s.ridged(
        tone(TILE, (k * 5) % 17 - 8),
        [q.x, q.y, w + 1.2, 8.6],
        g + h - 0.1,
        2.1,
    );
    let z = q.y + 3.7;
    panes(
        s,
        [104, 80, 66],
        [Vec2::new(q.x - 0.45 * w, z), Vec2::new(q.x + 0.45 * w, z)],
        Vec2::Y,
        3,
        g + 0.9,
        [1., 1.7],
    );
}

pub(super) const SHEEP: Beast = Beast {
    coat: [228, 218, 200],
    size: [0.95, 0.7, 0.4],
    horns: 0.,
};
pub(super) const HORSE: Beast = Beast {
    coat: [126, 88, 62],
    size: [1.9, 1.5, 0.6],
    horns: 0.,
};
