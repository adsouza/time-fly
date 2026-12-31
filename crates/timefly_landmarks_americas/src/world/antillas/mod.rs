//! Cuba, Santo Domingo, San Juan and the Isthmus: sugar, coffee, tobacco, silver, and the forts that were
//! built because other people wanted the silver.
use super::virreinal::{
    LIME, OAK, PANE, PAVING, SIDES, Tier, Tower, body, cornice, dome, folk, pane, tone,
};
use super::*;

mod camaguey;
mod cienfuegos;
mod forts;
mod isabelica;
mod iznaga;
mod portobelo;
mod santo_domingo;
mod vinales;

pub(super) use portobelo::mule;

pub(super) const CORAL_STONE: Colour = [212, 192, 156];
pub(super) const OLD_WALL: Colour = [178, 166, 142];
pub(super) const TILES: Colour = [180, 98, 70];
pub(super) const ROCK: Colour = [146, 138, 122];
pub(super) const TURF: Colour = [120, 146, 84];
pub(super) const THATCH: Colour = [166, 142, 96];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "manaca-iznaga" => iznaga::tower(s),
        "san-pedro-de-la-roca" => forts::santiago(s),
        "cienfuegos-parque-marti" => cienfuegos::square(s),
        "camaguey-san-juan-de-dios" => camaguey::hospital(s),
        "cafetal-la-isabelica" => isabelica::farm(s),
        "vinales-mogote" => vinales::mogote(s),
        "santo-domingo-cathedral" => santo_domingo::cathedral(s),
        "san-felipe-del-morro" => forts::san_juan(s),
        "portobelo-customs-house" => portobelo::customs(s),
        "san-lorenzo-chagres" => forts::san_lorenzo(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A royal palm: a smooth grey trunk that's fatter in the middle, and a mop.
pub(super) fn palm(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post(
        [190, 184, 172],
        p,
        &[(0.34, lo), (0.42, lo + 0.45 * h), (0.24, lo + 0.86 * h)],
        6,
    );
    s.post(
        [112, 150, 74],
        p,
        &[(0.24, lo + 0.86 * h), (0.16, lo + h)],
        5,
    );
    let n = s.steps(9, 6, 4);
    for k in 0..n {
        let v = Vec2::from_angle(TAU * k as f32 / n as f32 + p.x);
        let part = s.m.part([78, 120, 62]);
        let [a, b, c] = [
            point(p, lo + h),
            point(p + 1.8 * v, lo + h + 0.8),
            point(p + 3.6 * v, lo + h - 1.1),
        ];
        let w = 0.4 * point(v.perp(), 0.);
        face(part, &[a, b - w, c, b + w], Vec3::Y);
        face(part, &[a, b + w, c, b - w], Vec3::NEG_Y);
    }
}

/// A hut with plank walls and a roof of palm leaves, its door at `+z`.
pub(super) fn hut(s: &mut Site, [x, z, l, w]: [f32; 4], lo: f32, high: f32) {
    s.block([150, 126, 98], [x, z, l, w], lo, lo + high);
    s.ridged(THATCH, [x, z, l + 1.4, w + 1.8], lo + high - 0.2, 0.62 * w);
    pane(
        s,
        DARK,
        Vec3::new(x, lo + 0.1, z + 0.5 * w),
        Vec2::Y,
        [1., 0.76 * high],
    );
}

/// A gun on a wall, pointing along `out`.
pub(super) fn gun(s: &mut Site, p: Vec2, lo: f32, out: Vec2) {
    s.beam(
        DARK,
        point(p - 0.5 * out, lo + 0.7),
        point(p + 2.1 * out, lo + 0.95),
        0.2,
    );
    s.placed(p, super::antillas::turn(out), |s| {
        s.block(OAK, [0., 0., 1.5, 0.9], lo, lo + 0.62)
    });
}

/// The turn that takes local `+x` round to `out`.
pub(super) fn turn(out: Vec2) -> f32 {
    out.y.atan2(out.x)
}

/// A sentry box on the corner of a wall: a stone pepper pot, half of it over nothing.
pub(super) fn garita(s: &mut Site, c: Colour, p: Vec2, y: f32) {
    s.post(
        c,
        p,
        &[
            (0.2, y - 2.6),
            (1., y - 1.2),
            (1., y + 2.),
            (1.2, y + 2.1),
            (1.2, y + 2.3),
        ],
        8,
    );
    s.dome_on(c, [p.x, p.y], y + 2.2, 1., 1.1);
    s.post(c, p, &[(0.2, y + 3.2), (0.2, y + 3.5), (0., y + 3.8)], 5);
    for v in SIDES {
        s.block(
            DARK,
            [p.x + 0.98 * v.x, p.y + 0.98 * v.y, 0.2, 0.2],
            y + 0.5,
            y + 1.4,
        );
    }
}

/// A battlement round part of an outline: a low wall with gaps for the guns.
pub(super) fn parapet(s: &mut Site, c: Colour, line: &[Vec2], y: f32) {
    for w in line.windows(2) {
        s.strip(c, [w[0], w[1]], [y - 0.1, y + 0.8], 1.3);
        s.merlons(c, [w[0], w[1]], y + 0.8, 4.4, [2.9, 0.8, 1.3]);
    }
}
