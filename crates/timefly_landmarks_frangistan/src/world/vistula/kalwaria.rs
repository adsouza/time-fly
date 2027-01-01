//! The monastery at Kalwaria Zebrzydowska: a church with two towers, a cloister like a small fort, and a yard
//! with arches round it where pilgrims start walking. There are 42 chapels in the hills. `+x` is east.
use super::super::moravia::standing;
use super::*;

const WALL: Colour = [240, 230, 204];
const TRIM: Colour = [214, 176, 112];
const ROOF: Colour = [148, 74, 54];
const LEAD: Colour = [86, 118, 104];

pub(super) fn monastery(s: &mut Site) {
    s.block(FLAGS, [20., 0., 112., 60.], 0., LOW);
    s.block(FLAGS, [-9., -40., 54., 80.], 0., LOW);
    let late = s.phase == Some("now");
    s.with_finish(Finish::Plaster, |s| {
        nave(s, late);
        cloister(s);
        if late {
            for z in [-13.6, 13.6] {
                bell_tower(s, Vec2::new(25., z));
            }
            front(s);
            yard(s);
        } else {
            let line = [[6., 0.], [4., 4.], [0., 8.], [-4., 4.], [-6., 0.]].map(Vec2::from);
            s.relief(WALL, Vec3::new(20.6, 13.4, 0.), Vec2::X, &line, 0.8);
            s.light(OAK, Vec3::new(21.1, LOW, 0.), Vec2::X, [3., 5.], false);
        }
    });
    for (x, z) in [
        (-26., 24.),
        (-14., 25.),
        (64., -32.),
        (40., 32.),
        (-34., 2.),
    ] {
        tree(s, Vec2::new(x, z), 11., 1);
    }
}

fn nave(s: &mut Site, late: bool) {
    let [x0, x1] = if late { [-30., 28.] } else { [-30., 21.] };
    let mid = 0.5 * (x0 + x1);
    s.block(WALL, [mid, 0., x1 - x0, 13.4], 0., 14.);
    s.taper(
        ROOF,
        [mid, 0., x1 - x0 + 0.6, 14.6],
        14.,
        22.6,
        [x1 - x0, 0.3],
    );
    for (z, w) in [(9., 5.), (-9., 5.)] {
        s.block(WALL, [8., z, 26., w], 0., 8.);
        s.ridged(ROOF, [8., z, 26.6, w + 0.8], 8., 3.);
    }
    // The chapel with the picture of Mary has its own dome.
    let p = Vec2::new(-10., 11.);
    s.block(WALL, [p.x, p.y, 10., 10.], 0., 9.);
    s.post(WALL, p, &[(3.8, 9.), (3.8, 12.)], 8);
    s.post(
        LEAD,
        p,
        &[
            (4.2, 12.),
            (3.8, 14.),
            (2.2, 16.),
            (0.8, 16.8),
            (0.7, 18.4),
            (0.1, 20.),
        ],
        8,
    );
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        for x in bays(48., 7) {
            let at = Vec3::new(x - 4., 9.4, side * 6.76);
            s.light(TRIM, at, out, [2.4, 3.9], false);
            s.light(
                PANE,
                at + Vec3::new(0., 0.2, side * 0.07),
                out,
                [1.7, 3.4],
                false,
            );
        }
    }
    s.post(
        LEAD,
        Vec2::new(-12., 0.),
        &[(1.2, 21.6), (1., 24.), (1.5, 24.2), (0.1, 28.)],
        8,
    );
}

/// Two storeys round a small yard, with a round-cornered bastion at each far end.
fn cloister(s: &mut Site) {
    let [x, z, l, w] = [-9., -36., 38., 50.];
    for side in [-1., 1.] {
        let a = [x + side * 0.5 * (l - 9.), z, 9., w];
        s.block(WALL, a, 0., 10.);
        s.ridged(ROOF, [a[0], a[1], 10., w + 1.], 10., 5.);
        windows_round(s, a, &[[1.6, 1.8], [6., 2.2]], [4., 1.3]);
        let b = [x, z + side * 0.5 * (w - 9.), l - 18., 9.];
        s.block(WALL, b, 0., 9.8);
        s.taper(ROOF, [x, b[1], l - 8., 10.], 9.8, 14.8, [l - 8., 0.3]);
        windows_round(s, b, &[[1.6, 1.8], [6., 2.2]], [4., 1.3]);
        let p = Vec2::new(x + side * 0.5 * l, z - 0.5 * w);
        s.post(WALL, p, &[(4.4, 0.), (4., 11.)], 8);
        s.steep(ROOF, p, [4.8, 11., 16.], 8);
    }
}

fn bell_tower(s: &mut Site, p: Vec2) {
    s.block(WALL, [p.x, p.y, 7.4, 7.4], 0., 27.);
    for y in [9., 18., 26.4] {
        s.block(TRIM, [p.x, p.y, 8.2, 8.2], y, y + 0.6);
    }
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        s.block(TRIM, [p.x + 3.5 * x, p.y + 3.5 * z, 0.9, 0.9], 0., 26.4);
    }
    s.louvres(p, 3.75, [1., 2., 20., 4.4], false);
    s.light(
        PANE,
        Vec3::new(p.x + 3.76, 11., p.y),
        Vec2::X,
        [1.6, 3.6],
        false,
    );
    let cap = [
        (4.8, 27.),
        (4.4, 29.4),
        (2.4, 31.4),
        (1.8, 32.4),
        (1.7, 35.),
        (2.3, 35.4),
        (1.5, 37.4),
        (0.1, 42.),
    ];
    s.post(LEAD, p, &cap, 8);
    cross(s, p, 41.8, 1.5);
}

/// The front of about 1720 between the towers.
fn front(s: &mut Site) {
    let x = 28.1;
    let line = [
        [10., 0.],
        [9., 1.6],
        [6., 2.4],
        [5., 6.],
        [3., 7.],
        [0., 9.4],
        [-3., 7.],
        [-5., 6.],
        [-6., 2.4],
        [-9., 1.6],
        [-10., 0.],
    ]
    .map(Vec2::from);
    s.block(WALL, [x - 1.5, 0., 3.2, 20.], 0., 16.);
    standing(s, WALL, Vec3::new(x - 0.4, 16., 0.), Vec2::X, &line, 0.9);
    s.block(TRIM, [x - 1.4, 0., 3.8, 20.4], 15.2, 16.2);
    for z in [-8.6, -4.4, 4.4, 8.6] {
        s.block(TRIM, [x + 0.2, z, 0.6, 1.1], 0., 15.2);
    }
    for (z, y, w, h, c) in [
        (0., LOW, 3., 5., OAK),
        (0., 8., 2.6, 5., PANE),
        (-6.5, 2., 1.5, 3., PANE),
        (6.5, 2., 1.5, 3., PANE),
        (0., 17.6, 1.6, 3., PANE),
    ] {
        s.light(
            TRIM,
            Vec3::new(x + 0.14, y, z),
            Vec2::X,
            [w + 0.7, h + 0.5],
            false,
        );
        s.light(c, Vec3::new(x + 0.66, y, z), Vec2::X, [w, h], false);
    }
}

/// Paradise Yard: a walk under arches on both sides, and a gate at the far end.
fn yard(s: &mut Site) {
    for side in [-1., 1.] {
        let z = side * 24.;
        s.block(WALL, [51., z + side * 1.6, 42., 0.6], 0., 4.6);
        s.taper(ROOF, [51., z, 43., 5.], 4.6, 6.6, [43., 0.3]);
        for x in bays(42., 10) {
            s.block(WALL, [51. + x, z - side * 1.6, 0.8, 0.8], 0., 4.7);
        }
        s.block(WALL, [51., z - side * 1.6, 42., 0.8], 3.7, 4.7);
        s.strip(
            WALL,
            [Vec2::new(72., side * 26.), Vec2::new(72., side * 4.)],
            [0., 3.4],
            0.8,
        );
        s.block(WALL, [72., side * 4., 2., 2.], 0., 6.);
        s.steep(ROOF, Vec2::new(72., side * 4.), [1.6, 6., 8.], 4);
    }
}
