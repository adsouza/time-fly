//! Khao Khlang Nok at Si Thep: a stepped hill of laterite with a brick stupa on top, once among
//! the largest monuments of its time. `+x` runs east by south.
use super::*;

/// Half the side of the foot, without the stairs that stand out from it.
const HALF: f32 = 28.;
const LOW: f32 = 0.66;
/// Dry grass, in the tone of the plain the city stands on, and the scrub of the ruined hill.
const DRY: Colour = [158, 134, 80];
const SCRUB: Colour = [136, 128, 74];
/// Half the side of the grounds, which hold three smaller stupas.
const YARD: f32 = 84.;
/// The top of the first stage and of the second.
const FIRST: f32 = 7.;
const SECOND: f32 = 12.6;

pub(super) fn great_stupa(s: &mut Site) {
    let look = Look::of(s);
    s.block(DRY, [0., 0., 2. * YARD, 2. * YARD], 0., LOW);
    if look == Look::New {
        // A trodden court round the foot of the hill.
        s.block(PATH, [0., 0., 84., 84.], 0.3, LOW + 0.1);
    }
    if look == Look::Lost {
        // Nothing but a round green hill.
        let hill = [
            (39., 0.),
            (35., 3.6),
            (27., 8.4),
            (18., 13.4),
            (9., 17.6),
            (3., 19.4),
            (0., 19.7),
        ];
        s.mound(SCRUB, &hill, 3.);
        s.strewn(LATERITE, [0., 0., 58., 58.], 5., s.steps(20, 12, 6), 1.4);
        s.jungle([0., 0., 160., 160.], 190, |p| {
            Some(super::super::anatolia::on(&hill, p.length()).max(0.6))
        });
        return;
    }
    let new = look == Look::New;
    let c = if new { [206, 176, 138] } else { LATERITE };
    stage(s, c, HALF, [0.4, FIRST], new);
    stage(s, c, 0.68 * HALF, [FIRST, SECOND], new);
    for k in 0..4 {
        let way = radial(k, 4);
        for (r, y) in [(HALF, [LOW, FIRST]), (0.68 * HALF, [FIRST, SECOND])] {
            flight(s, c, way, r, y);
        }
    }
    summit(s, new);
    // Small stupas and halls that kept it company, only their feet left.
    for (x, z) in [(-66.3, -1.8), (2.2, 67.), (5.3, -72.6)] {
        for (i, k) in [17., 14., 10.].into_iter().enumerate() {
            let y = 0.4 + 0.7 * i as f32;
            s.block(c, [x, z, k, k], y, y + 0.7);
        }
        if new {
            let bell = [(4., 2.4), (4., 5.), (2., 7.6), (0., 13.)];
            s.post(BRICK, Vec2::new(x, z), &bell, s.steps(12, 8, 5));
        }
    }
    if !new {
        for i in 0..s.steps(10, 8, 5) {
            let way = Vec2::from_angle(0.4 + 0.63 * i as f32);
            let p = way * 62. / way.abs().max_element();
            s.tree(
                p.rotate(Vec2::from_angle(0.12)) * 0.98,
                LOW - 0.2,
                5. + 4. * spread(i),
            );
        }
    }
}

/// One stage of the hill: mouldings at foot and head, and little towers standing out of its faces.
fn stage(s: &mut Site, c: Colour, half: f32, [lo, hi]: [f32; 2], new: bool) {
    let h = hi - lo;
    let side = 2. * half;
    for (out, a, b) in [
        (1.6, 0., 0.14),
        (0.9, 0.14, 0.26),
        (0., 0.26, 0.8),
        (0.8, 0.8, 0.9),
        (1.4, 0.9, 1.),
    ] {
        // Each face steps out twice toward its middle.
        for (l, w) in [(1., 0.72), (0.72, 1.), (0.94, 0.94)] {
            let at = [0., 0., side * l + out, side * w + out];
            s.block(c, at, lo + a * h, lo + b * h);
        }
    }
    if !s.near() {
        return;
    }
    for k in 0..4 {
        let way = radial(k, 4);
        for u in [-0.3, -0.2, 0.2, 0.3] {
            let p = way * (half + 0.3) + way.perp() * u * side;
            let w = 0.07 * side;
            let size = way.abs() * 1.4 + way.perp().abs() * w;
            s.block(c, [p.x, p.y, size.x, size.y], lo + 0.14 * h, lo + 0.62 * h);
            // A little palace with a pointed roof of its own.
            let cap = [0.4 * size.x, 0.4 * size.y];
            let y = [lo + 0.62 * h, lo + if new { 0.96 } else { 0.8 } * h];
            s.taper(c, [p.x, p.y, size.x, size.y], y[0], y[1], cap);
        }
        let n = s.steps(9, 5, 0);
        for i in 0..n {
            // Lotus buds in a row along the foot.
            let u = side * 0.88 * ((i as f32 + 0.5) / n as f32 - 0.5);
            if u.abs() < 4.5 {
                continue;
            }
            let p = way * (half + 0.9) + way.perp() * u;
            let bud = [Vec2::new(-0.5, 0.), Vec2::new(0.5, 0.), Vec2::new(0., 0.9)];
            s.relief(c, point(p, lo + 0.15 * h), way, &bud, 0.2);
        }
    }
}

/// The stair up the middle of one face.
fn flight(s: &mut Site, c: Colour, way: Vec2, half: f32, [lo, hi]: [f32; 2]) {
    let run = 0.72 * (hi - lo);
    s.climb(
        c,
        point(way * (half + 1.8 + run), lo),
        point(way * (half - 0.2), hi),
        4.2,
        lo - 0.3,
    );
    for side in [-1., 1.] {
        let p = way * (half + 0.9) + way.perp() * side * 2.8;
        let size = way.abs() * 3. + way.perp().abs() * 1.2;
        s.block(
            c,
            [p.x, p.y, size.x, size.y],
            lo - 0.2,
            lo + 0.7 * (hi - lo),
        );
    }
}

fn summit(s: &mut Site, new: bool) {
    let y = SECOND;
    s.block(BRICK, [0., 0., 17., 17.], y, y + 1.2);
    s.block(BRICK, [0., 0., 13., 13.], y + 1.2, y + 2.2);
    let n = s.steps(28, 18, 10);
    if !new {
        let left = [
            (5.4, y + 2.2),
            (5.2, y + 3.8),
            (3.9, y + 5.4),
            (2.2, y + 6.6),
            (0., y + 7.2),
        ];
        s.post(BRICK, Vec2::ZERO, &left, n);
        s.strewn(BRICK, [0., 0., 18., 18.], y, s.steps(16, 10, 6), 1.);
        return;
    }
    let bell = [
        (5.8, y + 2.2),
        (5.8, y + 3.4),
        (5.2, y + 3.6),
        (5.2, y + 6.4),
        (4.3, y + 8.6),
        (2.4, y + 10.),
        (1.4, y + 10.4),
        (1.2, y + 12.4),
        (0., y + 17.),
    ];
    let lime: Colour = [232, 220, 196];
    s.post(lime, Vec2::ZERO, &bell, n);
    // A roof on posts round it, which left its holes in the floor.
    for k in 0..12 {
        let p = Vec2::from_angle(TAU * (k as f32 + 0.5) / 12.) * 7.8;
        s.block(TIMBER, [p.x, p.y, 0.4, 0.4], y, y + 4.6);
    }
}
