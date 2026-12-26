//! Ghardaïa in the valley of the M'Zab: a town that is one hill of houses, each no higher than its
//! neighbour behind can bear, with the mosque on top and a minaret like a raised hand.
//!
//! `+x` is east, `+z` south.
use super::ghardaia_houses::HOUSES;
use super::*;

const SAND_WALL: Colour = [214, 180, 134];
const WHITE_WALL: Colour = [234, 226, 208];
const SKY_WALL: Colour = [176, 200, 206];
const PINK_WALL: Colour = [216, 164, 132];
const STONE: Colour = [176, 150, 114];
const HALF: Vec2 = Vec2::new(113., 113.);

fn hill(p: Vec2) -> f32 {
    let r = Vec2::new(if p.x < 0. { 98. } else { 108. }, 108.);
    let t = 1. - (p / r).length();
    21. * smooth((1.25 * t).clamp(0., 1.))
}

fn smooth(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

pub(super) fn town(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let young = stage == "first";
    let paint: [Colour; 4] = match stage {
        "now" => [WHITE_WALL, SAND_WALL, SKY_WALL, PINK_WALL],
        _ => [SAND_WALL, SAND_WALL, STONE, WHITE_WALL],
    };
    hillside(s, [STONE, [154, 130, 98]], HALF, 9., &hill);
    let reach = if young { 46. } else { 104. };
    let mut taken = Vec::new();
    for (i, h) in HOUSES.iter().enumerate() {
        let v = h.map(f32::from);
        let p = Vec2::new(v[0], v[1]) * 0.1;
        if p.length() > reach || inside_mosque(p) {
            continue;
        }
        taken.push(p);
        house(
            s,
            p,
            v[4].to_radians(),
            Vec2::new(v[2], v[3]) * 0.1,
            paint[(spread(i * 7) * 3.99) as usize],
            i,
        );
    }
    // Rings of houses where the map has none yet.
    let mut k = HOUSES.len();
    let mut r = 21.;
    while r < reach {
        let n = (TAU * r / 9.1) as usize;
        for i in 0..n {
            k += 1;
            let p = radial(i, n).rotate(Vec2::from_angle(0.37 * r)) * r;
            let shut = taken.iter().any(|q| q.distance(p) < 7.6) || inside_mosque(p);
            if shut || spread(k * 3) < 0.04 {
                continue;
            }
            let size = Vec2::new(7.6 + 1.5 * spread(k), 7. + 1.6 * spread(k * 5));
            house(
                s,
                p,
                p.to_angle() + 0.5 * PI,
                size,
                paint[(spread(k * 7) * 3.99) as usize],
                k,
            );
        }
        r += 9.3;
    }
    mosque(s, young, paint[0]);
    if !young {
        gate_wall(s);
    }
}

fn inside_mosque(p: Vec2) -> bool {
    p.x.abs() < 21. && p.y.abs() < 15.
}

/// A house of two floors round a hole for light, with arches along one side of its roof.
fn house(s: &mut Site, p: Vec2, turn: f32, size: Vec2, c: Colour, seed: usize) {
    let foot = hill(p);
    let top = foot + 5. + 2.2 * spread(seed * 3);
    s.placed(p, turn, |s| {
        let [l, w] = size.to_array();
        s.block(c, [0., 0., l, w], (foot - 6.).max(0.), top);
        if !s.near() {
            return;
        }
        s.room(c, [0., 0., l, w], 0.3, [top, top + 1.], [[0.; 2]; 4]);
        s.block(NIGHT, [0.1 * l, 0.1 * w, 1.5, 1.5], top, top + 0.06);
        if spread(seed * 11) > 0.55 && s.full() {
            // The gallery on the roof, where the family sleeps in summer.
            s.block(c, [0., -0.28 * w, 0.92 * l, 0.36 * w], top, top + 2.3);
            let ends = [
                Vec2::new(-0.42 * l, -0.1 * w),
                Vec2::new(0.42 * l, -0.1 * w),
            ];
            s.blind(NIGHT, ends, Vec2::Y, 3, [top + 0.2, 1.1, 1.7]);
        }
        let out = if seed.is_multiple_of(2) { 1. } else { -1. };
        let door = Vec2::new(0.2 * l, out * 0.5 * w);
        s.panel(TIMBER, door, Vec2::Y * out, [1., 1.9], foot + 0.2);
    });
}

/// The old mosque: low white arcades, and the minaret that leans in on all four sides.
fn mosque(s: &mut Site, young: bool, c: Colour) {
    let y = hill(Vec2::ZERO) - 1.;
    s.block(c, [0., 0., 38., 26.], 0., y + 5.);
    if s.near() {
        s.room(c, [0., 0., 38., 26.], 0.4, [y + 5., y + 6.], [[0.; 2]; 4]);
        for side in [-1., 1.] {
            let ends = [Vec2::new(-18., side * 13.), Vec2::new(18., side * 13.)];
            s.blind(NIGHT, ends, Vec2::Y * side, 9, [y + 0.6, 2.2, 3.]);
        }
        for (i, p) in [[-9., -5.], [2., 7.], [10., 5.]].into_iter().enumerate() {
            s.cupola(c, p.into(), y + 5., 1.6 + 0.3 * i as f32, 1.5);
        }
    }
    let (foot, h) = if young { (4.6, 12.) } else { (6.6, 22.) };
    let at = Vec2::new(8., -6.);
    let head = 0.44 * foot;
    s.with_finish(Finish::Plaster, |s| {
        s.taper(
            SAND_WALL,
            [at.x, at.y, foot, foot],
            y,
            y + 5. + h,
            [head, head],
        );
        for way in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]] {
            let q = at + Vec2::from(way) * 0.38 * head;
            s.taper(
                SAND_WALL,
                [q.x, q.y, 0.8, 0.8],
                y + 5. + h,
                y + 7.4 + h,
                [0.16, 0.16],
            );
        }
    });
    for t in [0.3, 0.52, 0.72, 0.88] {
        let r = 0.5 * (foot + (head - foot) * (5. + h * t) / (5. + h));
        for out in WAYS {
            pane(
                s,
                NIGHT,
                point(at + out * r, y + 5. + h * t),
                out,
                [0.36, 0.8],
            );
        }
    }
}

/// A stretch of the town wall at the foot of the hill, with a gate to the market.
fn gate_wall(s: &mut Site) {
    let n = 40;
    for i in 0..n {
        if i % 10 == 7 {
            continue;
        }
        let at = |i: usize| radial(i, n) * 109.;
        rampart(s, SAND_WALL, [at(i), at(i + 1)], [0., 3.6], 0.9, 0.);
    }
    for i in [7., 17., 27., 37.] {
        let way = Vec2::from_angle(TAU * (i + 0.5) / n as f32);
        for side in [-1., 1.] {
            let q = way * 109. + way.perp() * side * 7.;
            s.taper(SAND_WALL, [q.x, q.y, 3.6, 3.6], 0., 7.4, [2.8, 2.8]);
        }
    }
}
