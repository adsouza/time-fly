//! Hahoe, a village inside a bend of the river, whose name says so: Yangjindang, the first house of
//! the Ryu family, with tiles, and the thatched houses of the people who worked for them. `+z` is
//! the way in.
use super::*;

const MUD: Colour = [186, 156, 116];
/// The thatched houses: `[x, z, turn]`.
const COTTAGES: [[f32; 3]; 10] = [
    [-42., -28., 0.3],
    [-50., -4., 1.4],
    [-44., 20., -0.2],
    [-24., 36., 0.1],
    [2., 40., 0.4],
    [28., 36., -0.3],
    [46., 18., 1.6],
    [50., -8., 1.2],
    [42., -32., -0.4],
    [16., -40., 0.2],
];

pub(super) fn houses(s: &mut Site) {
    s.block(TURFED, [0., 0., 126., 104.], 0., LOW);
    s.block(SAND, [0., -4., 58., 48.], 0., LOW + 0.1);
    s.block(SAND, [0., 24., 112., 3.4], 0., LOW + 0.12);
    s.block(SAND, [-33., 0., 3., 88.], 0., LOW + 0.12);
    s.block(SAND, [34., 0., 3., 88.], 0., LOW + 0.12);
    great_house(s);
    for (i, &[x, z, turn]) in COTTAGES.iter().enumerate() {
        s.placed(Vec2::new(x, z), turn, |s| cottage(s, i));
    }
    for i in 0..s.steps(60, 40, 18) {
        let p = (Vec2::new(spread(i * 17 + 5), spread(i * 29 + 11)) - 0.5) * Vec2::new(118., 96.);
        let clear = COTTAGES
            .iter()
            .all(|c| p.distance(Vec2::new(c[0], c[1])) > 10.);
        let path = (p.y - 24.).abs() < 5. || (p.x.abs() - 33.5).abs() < 4.;
        if clear && !path && (p.x.abs() > 31. || p.y.abs() > 30.) {
            s.tree(p, LOW - 0.1, 5. + 3. * spread(i));
        }
    }
}

/// A house round a square yard for the women and children, and a hall in front for the head of it.
fn great_house(s: &mut Site) {
    let lo = LOW + 0.9;
    s.block(GRANITE, [-8., -10., 26., 24.], 0., LOW + 0.5);
    for (x, z, l, w) in [(-8., -19., 24., 5.4), (-8., -2.4, 24., 4.6)] {
        s.block(PLAIN.wall, [x, z, l, w], LOW + 0.4, lo + 2.6);
        s.hip(x, z, [l, w], lo + 2.6);
    }
    for x in [-18., 2.] {
        s.block(PLAIN.wall, [x, -10.8, 4.6, 12.], LOW + 0.4, lo + 2.6);
        s.placed(Vec2::new(x, -10.8), 0.5 * PI, |s| {
            s.hip(0., 0., [16., 4.6], lo + 2.6)
        });
    }
    // The hall, high on stones, with a balcony.
    s.block(GRANITE, [15.6, -12., 17., 10.], 0., LOW + 1.5);
    s.hall(PLAIN, [15.6, -12., 14., 6.6], LOW + 1.5, 5, [3., 2.8]);
    s.block(
        [146, 112, 80],
        [15.6, -7.9, 14.4, 1.2],
        LOW + 1.4,
        LOW + 1.9,
    );
    // Quarters along the street, with the gate in the middle standing up.
    for side in [-1., 1.] {
        let x = side * 15.;
        s.block(PLAIN.wall, [x, 14., 22., 4.], 0., LOW + 2.8);
        s.hip(x, 14., [22., 4.], LOW + 2.8);
    }
    for x in [-2.6, 2.6] {
        s.block(PLAIN.post, [x, 14., 0.5, 3.6], 0., LOW + 3.6);
    }
    s.hip(0., 14., [6.4, 4.], LOW + 3.6);
    for (a, b) in [
        ((-26., -26.), (26., -26.)),
        ((-26., -26.), (-26., 14.)),
        ((26., -26.), (26., 14.)),
    ] {
        s.tiled_wall([a.into(), b.into()], 1.9);
    }
}

impl Site<'_> {
    /// A tiled roof over `[l, w]` with eaves a metre out.
    fn hip(&mut self, x: f32, z: f32, [l, w]: [f32; 2], y: f32) {
        let half = 0.5 * Vec2::new(l, w) + 1.1;
        self.swept_roof(
            TILE,
            Vec2::new(x, z),
            half,
            half.x - 0.6 * half.y,
            [y, 0.42 * w + 0.4],
        );
        self.ridge(
            TILE,
            Vec2::new(x, z),
            half.x - 0.6 * half.y,
            y + 0.42 * w + 0.4,
            0.3,
        );
    }
}

/// Three rooms of mud under rice straw, with ropes over it, and a mud wall with straw on top.
fn cottage(s: &mut Site, i: usize) {
    let (l, w) = (8.6 + (i % 3) as f32, 4.6);
    s.block(GRANITE, [0., 0., l + 1.4, w + 1.6], 0., LOW + 0.4);
    s.block(MUD, [0., 0., l, w], LOW + 0.3, LOW + 2.6);
    for k in 0..3 {
        let x = l * (k as f32 / 3. - 1. / 3.);
        s.block(LIME, [x, 0.5 * w + 0.03, 1.2, 0.1], LOW + 0.7, LOW + 2.2);
    }
    let n = s.steps(4, 3, 2);
    let mut low = [l + 2.2, w + 2.2];
    let round = |t: f32| (1. - t * t).max(0.).sqrt();
    for k in 0..n {
        let [a, b] = [k, k + 1].map(|k| k as f32 / n as f32);
        let r = 0.25 + 0.75 * round(b);
        let cap = [l + 2.2 - (1. - r) * (w + 1.), (w + 2.2) * r];
        s.taper(
            THATCH,
            [0., 0., low[0], low[1]],
            LOW + 2.4 + 2.2 * a,
            LOW + 2.4 + 2.2 * b,
            cap,
        );
        low = cap;
    }
    s.block(MUD, [0., 7., l + 5., 0.5], 0., LOW + 1.4);
    s.block(THATCH, [0., 7., l + 5.2, 0.9], LOW + 1.4, LOW + 1.75);
}
