//! Two temples of Ayutthaya. Wat Phra Si Sanphet was the king's own, inside the palace: three
//! chedis in a row over the ashes of three kings. Wat Chaiwatthanaram stands by the river, a tall
//! prang among small ones with a ring of spired chapels. `+x` runs east in both, more or less.
use super::*;

const HALF: Vec2 = Vec2::new(146., 71.);

pub(super) fn sanphet(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let whole = phase == "royal";
    let (c, tip) = match phase {
        "royal" => (LIME, GOLD),
        "burnt" => (WORN, WORN),
        _ => (STUCCO, STUCCO),
    };
    s.ground(if whole { PATH } else { TURF }, HALF);
    let base = if whole { STUCCO } else { BRICK };
    // The long terrace of the chedis, in two steps.
    s.block(base, [-8., 0., 146., 54.], 0., 1.6);
    s.block(base, [-8., 0., 118., 30.], 1.6, 3.);
    for (i, x) in [-45., -8., 27.].into_iter().enumerate() {
        let share = match (phase, i) {
            ("burnt", 0) => 0.44,
            ("burnt", 1) => 0.8,
            _ => 1.,
        };
        three_steps(s, base, x);
        s.bell_chedi([c, tip], Vec2::new(x, 0.), 4.8, [8.6, 33.], share);
        porches(s, c, Vec2::new(x, 0.), share);
        east_shrine(s, c, x + 17.4, whole);
    }
    let tones = [LIME, TILE, GOLD];
    // The royal hall, with its two lesser halls beside it, and the cross-shaped one to the west.
    let halls = [
        ([88., -8., 74., 21.], 11., 12., 9.),
        ([80., -36., 38., 20.], 8., 9., 5.),
        ([88., 20., 38., 20.], 8., 9., 5.),
    ];
    for (at, high, rise, buddha) in halls {
        if whole {
            s.wat_hall(tones, at, LOW, [high, rise]);
            if s.near() {
                let p = Vec2::new(at[0] - 0.3 * at[2], at[1]);
                s.seated(GOLD, p, Vec2::X, 2., buddha);
            }
        } else {
            s.lost_hall(c, at, LOW, 0.75 * high, 0.);
        }
    }
    let cross = Vec2::new(-91., 6.);
    if whole {
        s.wat_hall(tones, [cross.x, cross.y, 46., 17.], LOW, [8., 9.]);
        s.wat_hall(tones, [cross.x, cross.y, 17., 46.], LOW, [8.6, 9.]);
        s.wat_hall(tones, [122., 14., 30., 13.], LOW, [6., 7.]);
    } else {
        s.lost_hall(c, [cross.x, cross.y, 46., 16.], LOW, 5., 0.);
        s.block(BRICK, [cross.x, cross.y, 16., 46.], LOW, 1.5);
        s.broken(c, [122., 20., 30., 1.2], LOW, 1.8);
        s.broken(c, [122., 8., 30., 1.2], LOW, 1.8);
    }
    // Chapels and small chedis by turns, all round.
    let mut k = 0;
    let mut small = |s: &mut Site, p: Vec2| {
        k += 1;
        let share = match phase {
            "royal" => 1.,
            "burnt" => 0.3 + 0.3 * spread(k),
            _ => [0.46, 0.7, 0.85, 0.3][k % 4],
        };
        if k % 2 == 0 {
            s.block(base, [p.x, p.y, 9., 9.], LOW, 2.2);
            s.bell_chedi([c, tip], p, 2.2, [3.9, 13.], share);
        } else if whole {
            s.block(LIME, [p.x, p.y, 11., 7.], LOW, 5.4);
            s.gabled(TILE, [p.x, p.y, 13., 8.6], [5.4, 9.6]);
        } else {
            s.block(BRICK, [p.x, p.y, 12., 7.5], LOW, 1.8);
            s.broken(c, [p.x, p.y - 3., 11., 1.], 1.8, 1.6);
        }
    };
    for i in 0..18 {
        let x = -130. + 14.4 * i as f32;
        for side in [-1., 1.] {
            small(s, Vec2::new(x, side * 58.));
        }
    }
    for z in [-40., -26., 32., 44.] {
        small(s, Vec2::new(-131., z));
    }
    let wall = if whole { LIME } else { BRICK };
    let y = if whole { 3.6 } else { 2.2 };
    let at = [0., 0., 2. * HALF.x - 1., 2. * HALF.y - 1.];
    s.room(wall, at, 1.1, [0., y], [[8., y]; 4]);
    if !whole {
        let n = if phase == "burnt" { 80 } else { 18 };
        s.grove(HALF, n, |p| {
            let clear = if phase == "burnt" { 8. } else { 27. };
            p.y.abs() > clear && (p.y.abs() - 58.).abs() > 5. && (p.x < 50. || p.y.abs() > 47.)
        });
    }
}

/// The square shrine to the east of a great chedi, under a roof of four tiers while `whole`.
fn east_shrine(s: &mut Site, c: Colour, x: f32, whole: bool) {
    let q = [x, 0., 11., 11.];
    if !whole {
        s.block(BRICK, q, 3., 4.4);
        for side in [-1., 1.] {
            s.broken(c, [x, side * 5., 11., 1.], 4.4, 2.2);
        }
        return;
    }
    s.room(LIME, q, 1.2, [3., 9.], [[2., 3.6]; 4]);
    for k in 0..4 {
        let k = k as f32;
        let y = 9. + 2.6 * k;
        let w = 12.5 - 2.9 * k;
        s.taper(TILE, [x, 0., w, w], y, y + 2.6, [0.6 * w; 2]);
    }
    s.post(GOLD, Vec2::new(x, 0.), &[(0.7, 19.), (0., 25.)], 6);
}

/// The round-cornered steps under one of the three chedis, with a stair on each side.
fn three_steps(s: &mut Site, c: Colour, x: f32) {
    let p = Vec2::new(x, 0.);
    s.polygon(c, &redent(p, 21.), 3., 3.9);
    s.polygon(c, &redent(p, 19.), 3.9, 4.8);
}

/// The four porches of a great chedi, each with a small spire of its own.
fn porches(s: &mut Site, c: Colour, p: Vec2, share: f32) {
    if share < 0.6 {
        return;
    }
    for k in 0..4 {
        let way = radial(k, 4);
        let q = p + way * 7.6;
        let size = way.abs() * 5.4 + way.perp().abs() * 3.6;
        s.block(c, [q.x, q.y, size.x, size.y], 4.8, 11.);
        let roof = size + 0.6;
        s.gabled(c, [q.x, q.y, roof.x, roof.y], [11., 13.6]);
        if s.near() {
            let d = q + way * 2.72;
            let door = way.abs() * 0.1 + way.perp().abs() * 1.4;
            s.block(SHADE, [d.x, d.y, door.x, door.y], 4.8, 8.4);
            s.post(
                c,
                q + way * 0.6,
                &[(0.9, 13.), (0.5, 14.6), (0.15, 16.), (0., 18.2)],
                s.steps(9, 6, 4),
            );
        }
    }
}

const RIVER: Vec2 = Vec2::new(102., 78.);
/// How far the model's middle lies east of the great prang.
const EAST: f32 = 16.;

pub(super) fn chai(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let whole = phase == "royal";
    let (c, tip) = match phase {
        "royal" => (LIME, GOLD),
        "burnt" => (WORN, WORN),
        _ => (BRICK, STUCCO),
    };
    s.ground(if whole { PATH } else { TURF }, RIVER);
    let base = if whole { STUCCO } else { BRICK };
    let at = |x: f32, z: f32| Vec2::new(x - EAST, z);
    let mid = at(0., 0.);
    s.block(base, [mid.x, 0., 74., 74.], LOW, 1.9);
    s.block(base, [mid.x, 0., 34., 34.], 1.9, 4.4);
    for k in 0..4 {
        let way = radial(k, 4);
        let p = mid + way * 19.6;
        let size = way.abs() * 5.4 + way.perp().abs() * 4.;
        for i in 0..4 {
            let q = p - way * 0.6 * i as f32;
            let y = 1.9 + 0.62 * (i as f32 + 1.);
            let l = size - way.abs() * 1.2 * i as f32;
            s.block(base, [q.x, q.y, l.x, l.y], 1.9, y);
        }
    }
    let share = if phase == "burnt" { 0.9 } else { 1. };
    s.prang([c, tip], mid, 4.4, [17., 31.], share);
    for (i, a) in [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)]
        .into_iter()
        .enumerate()
    {
        let p = mid + Vec2::new(a.0, a.1) * 12.4;
        let left = if whole || i < 3 { 1. } else { 0.5 };
        s.prang([c, tip], p, 4.4, [5.6, 15.], left);
    }
    // The ring of eight spired chapels and the gallery of Buddhas between them.
    for i in -1..=1 {
        for k in -1..=1 {
            if (i, k) != (0, 0) {
                let p = mid + Vec2::new(i as f32, k as f32) * 29.2;
                chapel(s, [c, tip], p, !whole && (i, k) == (1, -1));
            }
        }
    }
    for k in 0..4 {
        let way = radial(k, 4);
        for half in [-1., 1.] {
            let p = mid + way * 29.2 + way.perp() * half * 14.6;
            gallery(s, c, p, way, whole);
        }
    }
    let hall = [at(68., 0.).x, 0., 45., 19.];
    if whole {
        s.wat_hall([LIME, TILE, GOLD], hall, LOW, [9., 10.]);
    } else {
        s.lost_hall(c, hall, LOW, 2.2, 0.);
        for side in [-1.7, 1.7] {
            s.block(BRICK, [hall[0] - 15., side, 3., 3.], 1.5, 2.6);
            let p = Vec2::new(hall[0] - 15., side);
            s.seated(STUCCO, p, Vec2::X, 2.6, 2.6);
        }
    }
    for (x, z) in [(92., 37.), (95., -39.)] {
        let p = at(x, z);
        s.polygon(base, &redent(p, 13.), LOW, 3.);
        s.polygon(c, &redent(p, 8.5), 3., 7.);
        s.bell_chedi([c, tip], p, 7., [3.6, 13.], if whole { 1. } else { 0.88 });
    }
    // The inner and the outer wall.
    let y = if whole { [2.5, 3.] } else { [1.9, 1.7] };
    let wall = if whole { LIME } else { BRICK };
    s.room(wall, [11., 0., 154., 99.], 0.9, [0., y[0]], [[5., y[0]]; 4]);
    let edge = [0., 0., 2. * RIVER.x - 1., 2. * RIVER.y - 1.];
    s.room(wall, edge, 0.9, [0., y[1]], [[6., y[1]]; 4]);
    if whole {
        s.wat_hall([LIME, TILE, GOLD], [-60., 63., 28., 9.], LOW, [5., 5.5]);
        s.wat_hall([LIME, TILE, GOLD], [-60., -63., 28., 9.], LOW, [5., 5.5]);
        return;
    }
    let wild = phase == "burnt";
    s.grove(RIVER, if wild { 90 } else { 20 }, |p| {
        let q = (p - mid).abs().max_element();
        let hall = (p.x - hall[0]).abs() < 26. && p.y.abs() < 13.;
        q > 40. && !hall && (wild || p.y.abs() > 52.)
    });
}

/// A square chapel under a tall spire of seven roofs. `lost` has only its walls.
fn chapel(s: &mut Site, [c, tip]: [Colour; 2], p: Vec2, lost: bool) {
    s.block(c, [p.x, p.y, 11., 11.], 1.9, 3.);
    s.polygon(c, &redent(p, 9.4), 3., 10.4);
    if s.near() {
        for k in 0..4 {
            let way = radial(k, 4);
            let q = p + way * 4.72;
            let size = way.abs() * 0.12 + way.perp().abs() * 1.7;
            s.block(SHADE, [q.x, q.y, size.x, size.y], 3., 6.4);
        }
    }
    if lost {
        return;
    }
    let n = s.steps(7, 5, 3);
    for i in 0..n {
        let t = |i: usize| i as f32 / n as f32;
        let w = 9.8 * (1. - 0.86 * t(i).powf(0.85));
        let y = |t: f32| 10.4 + 10. * t;
        s.taper(c, [p.x, p.y, w, w], y(t(i)), y(t(i + 1)), [0.78 * w; 2]);
    }
    s.post(tip, p, &[(0.7, 20.3), (0.25, 23.), (0., 26.)], 6);
}

/// One stretch of the gallery, open to the inside, with its row of seated Buddhas.
fn gallery(s: &mut Site, c: Colour, p: Vec2, way: Vec2, whole: bool) {
    let size = |l: f32, d: f32| way.perp().abs() * l + way.abs() * d;
    let floor = size(18.8, 5.6);
    s.block(c, [p.x, p.y, floor.x, floor.y], 1.9, 2.9);
    let back = p + way * 2.3;
    let wall = size(18.8, 0.8);
    let top = if whole { 6.4 } else { 5. };
    s.block(c, [back.x, back.y, wall.x, wall.y], 2.9, top);
    if whole {
        let roof = size(18.8, 7.);
        s.gabled(TILE, [p.x, p.y, roof.x, roof.y], [6.4, 9.2]);
        for i in 0..s.steps(6, 3, 2) {
            let n = s.steps(6, 3, 2) as f32;
            let q = p - way * 2.4 + way.perp() * 18. * ((i as f32 + 0.5) / n - 0.5);
            s.block(c, [q.x, q.y, 0.6, 0.6], 2.9, 6.4);
        }
    }
    let n = s.steps(7, 7, 3);
    for i in 0..n {
        let q = p + way * 0.9 + way.perp() * 17.4 * ((i as f32 + 0.5) / n as f32 - 0.5);
        s.block(c, [q.x, q.y, 1.9, 1.9], 2.9, 3.4);
        if s.full() {
            s.seated(if whole { GOLD } else { STUCCO }, q, -way, 3.4, 1.7);
        } else {
            // Most have lost their heads.
            s.taper(
                if whole { GOLD } else { STUCCO },
                [q.x, q.y, 1.2, 1.2],
                3.4,
                4.8,
                [0.5; 2],
            );
        }
    }
}
