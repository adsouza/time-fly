//! Wat Mahathat, the great relic temple in the middle of Sukhothai: a tower that ends in a lotus
//! bud, eight chapels round its foot, halls of columns and some two hundred small chedis inside
//! a square moat. `+x` runs east.
use super::*;

const HALF: Vec2 = Vec2::new(104., 108.);
const TOWER: Vec2 = Vec2::new(4., 10.);
/// The two ponds inside the walls, by the great hall.
const PONDS: [[f32; 4]; 2] = [[74., -62., 30., 44.], [-66., 62., 36., 40.]];

/// The larger monuments as surveyed: middle, width and kind (0 a bell, 1 a square tower, 2 a
/// chapel).
const LESSER: [([f32; 2], f32, u8); 34] = [
    ([-82., -42.], 13., 0),
    ([-69., 8.], 12., 2),
    ([-18., 25.], 4., 0),
    ([-18., 2.], 5., 1),
    ([-23., 31.], 5., 0),
    ([-18., -4.], 5., 1),
    ([-25., 63.], 7., 0),
    ([-19., 39.], 5., 0),
    ([-4., -11.], 7.5, 2),
    ([3., -21.], 8., 1),
    ([-9., 39.], 4., 0),
    ([-8., 30.], 7., 1),
    ([-44., 10.], 5., 0),
    ([-54., 33.], 8., 0),
    ([61., 56.], 9., 0),
    ([57., 42.], 13., 0),
    ([48., 56.], 8., 1),
    ([51., -31.], 6., 0),
    ([34., 66.], 4., 0),
    ([36., 54.], 4., 0),
    ([33., 83.], 5., 0),
    ([23., 96.], 7., 1),
    ([37., 34.], 5., 0),
    ([1., 38.], 5., 0),
    ([-8., 97.], 4., 0),
    ([17., -10.], 7.5, 2),
    ([8., 66.], 5., 0),
    ([12., 41.], 5., 0),
    ([13., 30.], 7., 1),
    ([11., 82.], 7., 0),
    ([23., 67.], 6., 1),
    ([14., 97.], 4., 0),
    ([67., 68.], 12., 0),
    ([67., 86.], 14., 1),
];

pub(super) fn mahathat(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let whole = phase == "royal";
    let c = match phase {
        "royal" => LIME,
        "lost" => WORN,
        _ => STUCCO,
    };
    let base = if whole { STUCCO } else { BRICK };
    let floor = if whole { PATH } else { TURF };
    moat(s, floor);
    lotus_tower(s, [base, c], whole);
    // The great elephant-ringed chedi to the south.
    let p = Vec2::new(0., 82.);
    s.block(base, [p.x, p.y, 18., 18.], LOW, 3.2);
    s.block(base, [p.x, p.y, 13., 13.], 3.2, 6.);
    let share = if whole { 1. } else { 0.86 };
    s.bell_chedi([c, if whole { GOLD } else { c }], p, 6., [5.4, 19.], share);
    if s.near() {
        for k in 0..4 {
            let way = radial(k, 4);
            for i in -2..=2 {
                let q = p + way * 9.1 + way.perp() * 3.4 * i as f32;
                let size = way.abs() * 1.6 + way.perp().abs() * 1.4;
                s.block(c, [q.x, q.y, size.x, size.y], LOW, 2.8);
                let e = q + way * 0.9;
                s.block(c, [e.x, e.y, 0.7, 0.7], LOW, 2.4);
            }
        }
    }
    for (i, &([x, z], w, kind)) in LESSER.iter().enumerate() {
        let left = if whole {
            1.
        } else {
            0.3 + 0.68 * spread(i * 5 + 1)
        };
        lesser(s, [base, c], Vec2::new(x, z), w, kind, left);
    }
    halls(s, c, whole);
    let y = if whole { 2.6 } else { 1.9 };
    let wall = if whole { LIME } else { BRICK };
    s.room(
        wall,
        [0., 0., 186., 192.],
        1.2,
        [LOW, y],
        [[8., y - LOW]; 4],
    );
    if !whole {
        let wild = phase == "lost";
        s.grove(HALF * 0.86, if wild { 130 } else { 26 }, |p| {
            let ring = p.distance(TOWER);
            let pond = PONDS
                .iter()
                .any(|r| (p.x - r[0]).abs() < 0.6 * r[2] && (p.y - r[1]).abs() < 0.6 * r[3]);
            let hall = p.x > 10. && p.x < 88. && (p.y - TOWER.y).abs() < 15.;
            let hit = LESSER
                .iter()
                .any(|(q, w, _)| p.distance(Vec2::from(*q)) < 0.6 * w + 2.);
            !pond && !hit && ring > 22. && (wild || !hall)
        });
    }
}

/// The ground in one piece inside the walls, the moat round it, and the ponds.
fn moat(s: &mut Site, c: Colour) {
    let (a, b) = (HALF.x, HALF.y);
    s.block(c, [0., 0., 2. * (a - 9.), 2. * (b - 9.)], 0., LOW + 0.24);
    s.block(WATER, [0., 0., 2. * (a - 1.6), 2. * (b - 1.6)], 0., LOW);
    let bank = LOW + 0.24;
    let gaps = [[0.; 2]; 4];
    s.room(c, [0., 0., 2. * a, 2. * b], 1.6, [0., bank], gaps);
    for k in 0..4 {
        let way = radial(k, 4);
        let p = way * (HALF - 4.5);
        let size = way.abs() * 9. + way.perp().abs() * 7.;
        s.block(PATH, [p.x, p.y, size.x, size.y], 0., 1.);
    }
    for at in PONDS {
        s.block(WATER, at, LOW, 0.98);
        let [x, z, l, w] = at;
        s.room(BRICK, [x, z, l + 1.6, w + 1.6], 0.8, [LOW, 1.2], gaps);
    }
}

fn lotus_tower(s: &mut Site, [base, c]: [Colour; 2], whole: bool) {
    let p = TOWER;
    let tip = if whole { GOLD } else { c };
    s.block(base, [p.x, p.y, 38., 38.], LOW, 1.7);
    s.block(base, [p.x, p.y, 27., 27.], 1.7, 3.6);
    // A frieze of walking monks goes round the platform: 168 of them.
    if s.near() {
        let n = if s.full() { 42 } else { 14 };
        for k in 0..4 {
            let way = radial(k, 4);
            for i in 0..n {
                let u = 26. * ((i as f32 + 0.5) / n as f32 - 0.5);
                let q = p + way * 13.55 + way.perp() * u;
                let size = way.abs() * 0.2 + way.perp().abs() * 0.3;
                s.block(c, [q.x, q.y, size.x, size.y], 2.1, 3.3);
            }
        }
    }
    // Four Khmer towers on the axes and four stuccoed chapels at the corners.
    for k in 0..4 {
        let way = radial(k, 4);
        s.prang([base, tip], p + way * 10., 3.6, [5., 13.], 1.);
        let q = p + (way + way.perp()) * 9.6;
        s.polygon(c, &redent(q, 4.6), 3.6, 8.4);
        s.bell_chedi([c, tip], q, 8.4, [2., 6.6], if whole { 1. } else { 0.86 });
    }
    // The tower itself: tall steps, a slim body, and the closed bud of a lotus.
    let steps = [(12., 3.6, 6.), (10.4, 6., 8.4), (8.6, 8.4, 11.)];
    for (w, lo, hi) in steps {
        s.polygon(c, &redent(p, w), lo, hi);
    }
    s.polygon(c, &redent(p, 6.6), 11., 17.4);
    s.polygon(c, &redent(p, 7.4), 17.4, 18.4);
    let bud = [
        (2.2, 18.4),
        (3., 19.6),
        (3.2, 21.2),
        (2.7, 23.4),
        (1.5, 25.4),
        (0.9, 26.4),
    ];
    s.post(c, p, &bud, s.steps(20, 12, 7));
    let spire = [(0.9, 26.4), (0.6, 28.4), (0.25, 30.6), (0., 32.6)];
    s.post(tip, p, &spire, s.steps(10, 7, 5));
    // On each side a tall narrow chapel, and in it Phra Attharot, standing.
    for side in [-1., 1.] {
        let q = p + Vec2::new(0., side * 25.);
        s.block(base, [q.x, q.y, 9., 10.], LOW, 1.6);
        for (x, z, l, w) in [(0., 4., 9., 1.4), (0., -4., 9., 1.4), (-3.8, 0., 1.4, 8.)] {
            s.block(
                c,
                [q.x + x, q.y + z, l, w],
                1.6,
                if whole { 14.6 } else { 9.6 },
            );
        }
        s.standing(if whole { GOLD } else { STUCCO }, q, Vec2::X, 1.6, 12.);
        if whole {
            s.gabled(TILE, [q.x, q.y, 10.4, 10.], [14.6, 20.]);
        }
    }
}

fn lesser(s: &mut Site, [base, c]: [Colour; 2], p: Vec2, w: f32, kind: u8, left: f32) {
    s.block(base, [p.x, p.y, w, w], LOW, LOW + 0.16 * w);
    let y = LOW + 0.16 * w;
    match kind {
        0 => s.bell_chedi([c, c], p, y, [0.42 * w, 1.6 * w], left),
        1 => s.prang([base, c], p, y, [0.72 * w, 1.7 * w], left.max(0.5)),
        _ => {
            s.room(
                c,
                [p.x, p.y, 0.9 * w, 0.9 * w],
                0.1 * w,
                [y, y + 0.7 * w],
                {
                    let none = [0.; 2];
                    [none, [0.34 * w, 0.5 * w], none, none]
                },
            );
            if left > 0.99 {
                s.taper(TILE, [p.x, p.y, w, w], y + 0.7 * w, y + 1.3 * w, [0.2; 2]);
            }
        }
    }
}

/// The halls east of the tower, end to end, and one apart with its own Buddha.
fn halls(s: &mut Site, c: Colour, whole: bool) {
    let z = TOWER.y;
    let tones = [LIME, TILE, GOLD];
    let far = [60., z, 44., 22.];
    let close = [29.6, z, 12., 16.];
    let apart = [-36., -44., 30., 15.];
    if whole {
        s.wat_hall(tones, far, LOW, [9., 9.]);
        s.wat_hall(tones, close, LOW, [9., 9.]);
        s.wat_hall(tones, apart, LOW, [7., 7.]);
        return;
    }
    s.lost_hall(c, far, LOW, 7.4, 0.);
    s.lost_hall(c, close, LOW, 8.6, 5.2);
    s.lost_hall(c, apart, LOW, 5., 4.4);
}
