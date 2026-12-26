//! Wat Phra Mahathat at Nakhon Si Thammarat: a great white bell with a gold point, elephants round
//! its foot, a cloister full of small chedis, and the royal hall beside it. `+x` runs east.
use super::*;

const HALF: Vec2 = Vec2::new(62., 98.);
/// Where the great chedi stands: it lies south of the middle.
const BELL: Vec2 = Vec2::new(-8., 24.);
/// The cloister, middle and size.
const COURT: [f32; 4] = [-8., -14., 88., 150.];

pub(super) fn great_relic(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let whole = phase != "first";
    let c = LIME;
    s.ground(PATH, HALF);
    let [x, z, l, w] = COURT;
    chedi(s, c);
    let tones = [LIME, TILE, GOLD];
    // The stair house and the two halls north of the bell.
    s.wat_hall(tones, [BELL.x, BELL.y - 32., 17., 28.], LOW, [8.5, 8.]);
    s.wat_hall(
        tones,
        [BELL.x - 13., BELL.y - 66., 13., 36.],
        LOW,
        [6.5, 7.],
    );
    s.wat_hall(
        tones,
        [BELL.x + 12., BELL.y - 66., 13., 36.],
        LOW,
        [6.5, 7.],
    );
    // Small chedis fill the yard: 158 of them now.
    let many = if whole { 158 } else { 34 };
    let mut set = 0;
    for i in 0..400 {
        let p = Vec2::new(
            x + (l - 20.) * (spread(i * 13 + 7) - 0.5),
            z + (w - 20.) * (spread(i * 31 + 3) - 0.5),
        );
        // In rows, as the cloister has them.
        let p = (p / 5.4).round() * 5.4;
        let q = p - BELL;
        let clear = q.abs().max_element() > 23. && !(q.x.abs() < 21. && q.y < 0. && q.y > -87.);
        if !clear || set >= many {
            continue;
        }
        set += 1;
        let tall = 6. + 3. * spread(i);
        let n = s.steps(12, 7, 4);
        let line = [
            (1.9, LOW),
            (1.7, LOW + 0.16 * tall),
            (1.3, LOW + 0.2 * tall),
            (1., LOW + 0.42 * tall),
            (0.34, LOW + 0.52 * tall),
            (0.24, LOW + 0.7 * tall),
            (0., LOW + tall),
        ];
        s.post(c, p, &line, n);
    }
    cloister(s, tones, whole);
    if whole {
        // The royal hall, its white columns leaning in and its roof in three steps.
        s.wat_hall(tones, [BELL.x, BELL.y + 57., 62., 22.], LOW, [9., 11.]);
        for i in 0..s.steps(13, 9, 5) {
            let n = s.steps(13, 9, 5) as f32 - 1.;
            for side in [-1., 1.] {
                let p = Vec2::new(
                    BELL.x + 58. * (i as f32 / n - 0.5),
                    BELL.y + 57. + side * 12.2,
                );
                s.block(c, [p.x, p.y, 0.8, 0.8], LOW, LOW + 9.8);
            }
        }
        for (i, z) in [-70., -44., 4., 30.].into_iter().enumerate() {
            s.wat_hall(tones, [50., z, 9., 13. + i as f32], LOW, [4.4, 4.6]);
        }
    }
    let y = [0., 2.4];
    let edge = [0., 0., 2. * HALF.x - 1., 2. * HALF.y - 1.];
    s.room(c, edge, 0.8, y, [[6., 2.4]; 4]);
    s.grove(HALF, 14, |p| {
        (p.x > COURT[0] + 0.5 * COURT[2] + 3. || p.x < -56.) && (p.x - 50.).abs() > 7.
    });
}

/// The great bell on its square base, with elephants looking out of their niches and a smaller
/// chedi on each corner.
fn chedi(s: &mut Site, c: Colour) {
    let p = BELL;
    s.block(c, [p.x, p.y, 38., 38.], LOW, 4.6);
    s.block(c, [p.x, p.y, 40., 40.], 4.6, 5.2);
    s.block(TILE, [p.x, p.y, 38.6, 38.6], 5.2, 5.6);
    s.block(c, [p.x, p.y, 27., 27.], 5.6, 9.);
    if s.near() {
        // Twenty-two elephants, six to a side but where the stair goes up.
        for k in 0..4 {
            let way = radial(k, 4);
            for i in 0..6 {
                if k == 3 && (2..4).contains(&i) {
                    continue;
                }
                let u = 5.8 * (i as f32 - 2.5);
                let q = p + way * 19.05 + way.perp() * u;
                let size = |l: f32, d: f32| way.perp().abs() * l + way.abs() * d;
                let (hole, head, ear) = (size(2.6, 0.2), size(1.1, 1.6), size(2., 0.3));
                s.block(SHADE, [q.x, q.y, hole.x, hole.y], LOW, 3.9);
                let e = q + way * 0.6;
                s.block(STUCCO, [e.x, e.y, head.x, head.y], 1.6, 3.1);
                let t = q + way * 1.45;
                let trunk = size(0.4, 0.4);
                s.block(STUCCO, [t.x, t.y, trunk.x, trunk.y], LOW, 2.6);
                let a = q + way * 0.35;
                s.block(STUCCO, [a.x, a.y, ear.x, ear.y], 1.8, 3.3);
            }
        }
    }
    for k in 0..4 {
        let way = radial(k, 4);
        let q = p + (way + way.perp()) * 10.8;
        s.bell_chedi([c, GOLD], q, 9., [2.3, 9.], 1.);
    }
    let bell = [
        (11.4, 9.),
        (11.4, 10.2),
        (10.9, 10.6),
        (10.6, 14.),
        (10.2, 18.),
        (9.4, 21.6),
        (7.8, 24.8),
        (5.2, 27.2),
        (3.6, 28.),
    ];
    let n = s.steps(48, 26, 12);
    s.post(c, p, &bell, n);
    s.block(c, [p.x, p.y, 8.6, 8.6], 27.6, 31.);
    s.block(c, [p.x, p.y, 9.6, 9.6], 31., 31.8);
    // Fifty-two rings, then ten metres of gold.
    let rings = s.steps(26, 10, 1);
    let mut spire = vec![(3.4, 31.8)];
    for k in 0..rings {
        let r = |t: f32| 3.1 - 2.1 * t;
        let y = |t: f32| 32.4 + 12.6 * t;
        let (a, b) = (k as f32 / rings as f32, (k as f32 + 0.6) / rings as f32);
        spire.extend([(r(a), y(a)), (r(b), y(b)), (0.86 * r(b), y(b))]);
    }
    spire.push((0.9, 45.2));
    s.post(c, p, &spire, s.steps(22, 12, 7));
    let gold = [(1., 45.), (1.25, 45.8), (0.7, 47.4), (0.42, 51.), (0., 56.)];
    s.post(GOLD, p, &gold, s.steps(14, 9, 6));
}

/// The roofed walk round the yard, its back to the street, with Buddhas along it.
fn cloister(s: &mut Site, [wall, tile, _]: [Colour; 3], whole: bool) {
    let [x, z, l, w] = COURT;
    let gates = [[0., 0.], [4., 3.4], [0., 0.], [0., 0.]];
    s.room(wall, [x, z, l, w], 0.7, [LOW, 5.], gates);
    if !whole {
        return;
    }
    for side in [-1., 1.] {
        let a = [x, z + side * 0.5 * (w - 5.), l, 5.6];
        let b = [x + side * 0.5 * (l - 5.), z, 5.6, w];
        for at in [a, b] {
            s.gabled(tile, at, [5., 7.4]);
        }
        let n = s.steps(26, 15, 8);
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32 - 0.5;
            for (p, way) in [
                (
                    Vec2::new(x + side * (0.5 * l - 2.4), z + t * (w - 8.)),
                    -side * Vec2::X,
                ),
                (
                    Vec2::new(x + t * (l - 8.), z + side * (0.5 * w - 2.4)),
                    -side * Vec2::Y,
                ),
            ] {
                let q = p + way * 2.2;
                s.block(wall, [q.x, q.y, 0.5, 0.5], LOW, 5.);
                if s.full() && i % 2 == 0 {
                    s.seated(GOLD, p, way, LOW + 0.6, 1.5);
                }
            }
        }
    }
}
