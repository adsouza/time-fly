//! The front on 77th Street, in the manner of Richardson: pink-brown granite, an arcade at the
//! head of broad steps between two round turrets, round towers at both corners, and red tiles.
use super::*;

/// The porch before the arcade, and the foot of its steps.
const PORCH: [f32; 2] = [88.5, 101.];
const CONE: Colour = [112, 58, 50];

pub(super) fn draw(s: &mut Site) {
    masses(s);
    roofs(s);
    towers(s);
    porch(s);
    if s.near() {
        centre(s);
        wings(s);
    }
    let lawn = [-86., -70., -56., -42., -28., 27., 42., 57., 72., 87.];
    trees(s, &lawn.map(|x| [x, 95.]), 11.);
}

/// What stands beside the foyer and the dinosaurs, all of it shut.
fn masses(s: &mut Site) {
    for (wing, top) in [
        // The west side of the front, its corner pavilion, and the wing behind that.
        ([-78., -27., 57., 77.7], EAVES),
        ([-101., -78., 54., 81.4], EAVES + 1.),
        ([-96.5, -75., 6., 54.], EAVES),
        // The east corner pavilion.
        ([76., 99.2, 57., 81.4], EAVES + 1.),
        ([74., 95.3, 8.6, 57.], EAVES),
    ] {
        s.block(GRANITE, rect(wing), 0., top);
    }
    for (wing, top) in [
        ([-96.5, -75., 6., 54.], EAVES),
        ([74., 95.3, 8.6, 57.], EAVES),
        ([-12., 10.4, 0.2, 57.], EAVES),
    ] {
        s.roofing(rect(wing), top);
    }
    let floors = storeys();
    for (x, out, z, len) in [
        (-96.5, -1., 30., 46.),
        (-101., -1., 66.5, 20.),
        (95.3, 1., 33., 46.),
        (99.2, 1., 68., 20.),
        (-75., 1., 50., 6.),
    ] {
        let wall = Wall::new([x, z], [out, 0.], s.lod);
        s.window_rows([PANE, TRIM], wall, len, &floors, [5.8, 2.2]);
    }
}

/// The windows of each floor: square-headed below, round-headed under the eaves.
fn storeys() -> [(f32, f32, Head); 4] {
    [
        (1.4, 4., Head::Flat),
        (6.2, 9.4, Head::Flat),
        (11., 14.2, Head::Flat),
        (16., 20.6, Head::Round),
    ]
}

/// Red tiled roofs over the front.
fn roofs(s: &mut Site) {
    for (wing, y, top) in [
        ([-78., -27., 57., 77.7], EAVES, 29.),
        ([25.6, 76., 57., 77.7], EAVES, 29.),
        ([-101., -78., 54., 81.4], EAVES + 1., 31.5),
        ([76., 99.2, 57., 81.4], EAVES + 1., 31.5),
        ([-27., 25.6, 57., 84.], 24., 33.5),
    ] {
        s.hipped(TILE, rect(wing), [y, top]);
    }
    if !s.near() {
        return;
    }
    // Dormers in the roofs' fronts.
    for (from, to, n) in [(-78., -27., 5), (25.6, 76., 5)] {
        let mid = (from + to) / 2.;
        for u in crate::world::facade::bays(to - from, n) {
            let (x, z) = (mid + u, 75.4);
            s.block(GRANITE, [x, z, 2.6, 3.6], EAVES, 26.4);
            s.taper(TILE, [x, z, 3., 4.], 26.4, 27.8, [0.2, 3.]);
            let wall = Wall::new([x, z + 1.8], [0., 1.], s.lod);
            s.window(
                [PANE, TRIM],
                wall,
                Opening::new(0., 1.3, 24., 26., Head::Round),
            );
        }
    }
}

/// The two round towers at the street corners, and the turrets that flank the porch.
fn towers(s: &mut Site) {
    for x in [-101., 100.4] {
        let r = 6.3;
        s.turn(
            GRANITE,
            [x, 83.],
            &[
                (r + 0.4, 0.),
                (r, 4.6),
                (r, 29.4),
                (r + 0.6, 30.2),
                (r + 0.6, 31.),
            ],
        );
        s.turn(CONE, [x, 83.], &[(r + 0.7, 31.), (3.2, 39.), (0.25, 45.)]);
        if s.near() {
            s.turn(BRONZE, [x, 83.], &[(0.3, 44.9), (0.7, 45.3), (0.05, 46.)]);
        } else {
            s.turn(BRONZE, [x, 83.], &[(0.3, 44.9), (0.05, 46.)]);
        }
        lit_drum(s, v2(x, 83.), r, 9);
    }
    for x in [-21.8, 20.4] {
        let r = 4.6;
        s.turn(
            GRANITE,
            [x, 84.],
            &[(r + 0.3, 0.), (r, 4.6), (r, 26.4), (r + 0.4, 27.2)],
        );
        s.turn(CONE, [x, 84.], &[(r + 0.5, 27.2), (2.2, 32.), (0.1, 36.)]);
        lit_drum(s, v2(x, 84.), r, 8);
    }
}

/// Windows round a tower, and the bands of darker stone between its floors.
fn lit_drum(s: &mut Site, c: Vec2, r: f32, n: usize) {
    if !s.near() {
        return;
    }
    for k in 0..n {
        let wall = Wall::round(c, r + 0.02, TAU * k as f32 / n as f32, s.lod);
        for (lo, hi, head) in storeys().into_iter().skip(1) {
            s.window([PANE, TRIM], wall, Opening::new(0., 1.1, lo, hi, head));
        }
        if r > 6. {
            let o = Opening::new(0., 1.5, 24.2, 28.4, Head::Round);
            s.window([PANE, TRIM], wall, o);
        }
    }
    for y in [4.6, 10.2, 15., 21.8] {
        let (r, n) = (r + 0.16, s.steps(24, 12, 0));
        let band = [(r - 0.2, y), (r, y), (r, y + 0.35), (r - 0.2, y + 0.35)];
        crate::parts::lathe_sides(s.m.round_part(TRIM), c, &band, n, 0.);
    }
}

/// The steps up from the street to the arcade, with stone sides.
fn porch(s: &mut Site) {
    let (x0, x1) = (-13.2, 11.8);
    let [head, foot] = PORCH;
    s.block(GRANITE, rect([x0, x1, 84., head]), 0., LEVEL);
    let n = s.steps(20, 10, 4);
    for k in 0..n {
        let t = |k: usize| k as f32 / n as f32;
        let z = [head + (foot - head) * t(k), head + (foot - head) * t(k + 1)];
        let top = LEVEL * (1. - t(k)) - 0.02;
        if top > 0.55 {
            s.block(TRIM, rect([x0 + 1.2, x1 - 1.2, z[0], z[1]]), 0., top);
        }
    }
    for x in [x0 + 0.6, x1 - 0.6] {
        s.block(
            GRANITE,
            [x, (84. + foot) / 2., 1.2, foot - 84.],
            0.,
            LEVEL + 0.9,
        );
        s.block(TRIM, [x, foot - 0.7, 1.7, 1.7], 0., LEVEL + 1.4);
        if s.near() {
            // A bronze lamp on each post.
            let y = LEVEL + 1.4;
            s.turn(
                BRONZE,
                [x, foot - 0.7],
                &[(0.3, y), (0.1, y + 0.6), (0.1, y + 2.4)],
            );
            s.turn(
                [226, 214, 180],
                [x, foot - 0.7],
                &[(0.1, y + 2.4), (0.4, y + 2.8), (0.05, y + 3.2)],
            );
        }
    }
}

/// The middle of the front: the arcade, a row of round-headed windows, and the gable's band.
fn centre(s: &mut Site) {
    let wall = Wall::new([-0.7, 84.], [0., 1.], s.lod);
    let lod = s.lod;
    // Arches over the three doors on short thick columns, 1.6 m proud of the doors.
    for u in [-5.5, 0., 5.5] {
        let o = Opening::new(u, 4.2, LEVEL, LEVEL + 5.4, Head::Round);
        wall.arch(s.m.part(TRIM), o, [5.5, LEVEL + 7.2], [0., 1.8]);
        let fan = Opening::new(u, 3., LEVEL + 3.6, LEVEL + 5.2, Head::Round);
        wall.pane(s.m.part(PANE), fan, 0.05);
    }
    s.m.collide(v(-0.7, LEVEL + 6.6, 84.9), v(16.5, 1.2, 1.8));
    let b = s.m.part(TRIM);
    wall.rib(b, [-8.25, 8.25], [LEVEL + 7.2, LEVEL + 7.6], 2.);
    for u in [-8.25, -2.75, 2.75, 8.25] {
        let c = v2(-0.7 + u, 85.1);
        let b = s.m.part(GRANITE);
        crate::world::facade::column(b, c, 0.55, [LEVEL, LEVEL + 3.5], lod);
        s.m.collide(point(c, LEVEL + 1.8), v(1., 3.6, 1.));
    }
    let row: [(f32, f32, Head); 2] = [(14., 17., Head::Flat), (18., 22.4, Head::Round)];
    s.window_rows([PANE, TRIM], wall, 32., &row, [3.2, 1.9]);
    let b = s.m.part(TRIM);
    wall.rib(b, [-17., 17.], [23., 24.], 0.6);
    wall.rib(b, [-17., 17.], [13., 13.4], 0.25);
}

/// The long wings either side: four floors of windows between buttresses, under a heavy cornice.
fn wings(s: &mut Site) {
    let floors = storeys();
    for (x0, x1, z, bay) in [
        (-78., -27., 77.7, 5.1),
        (25.6, 76., 77.7, 5.04),
        (-94.5, -78., 81.4, 5.5),
        (76., 93.8, 81.4, 5.9),
    ] {
        let (mid, len) = ((x0 + x1) / 2., x1 - x0);
        let wall = Wall::new([mid, z], [0., 1.], s.lod);
        let n = (len / bay).round() as usize;
        for u in crate::world::facade::bays(len, n) {
            let [ground, above @ ..] = floors;
            let wide = Opening::new(u, 2.8, ground.0, ground.1, ground.2);
            s.window([PANE, TRIM], wall, wide);
            for (lo, hi, head) in above {
                for d in [-1.05, 1.05] {
                    s.window([PANE, TRIM], wall, Opening::new(u + d, 1.6, lo, hi, head));
                }
            }
        }
        let b = s.m.part(GRANITE);
        for k in 0..=n {
            let u = len * (k as f32 / n as f32 - 0.5);
            wall.rib(b, [u - 0.45, u + 0.45], [0., 21.6], 0.5);
        }
        let b = s.m.part(TRIM);
        let along = [-len / 2., len / 2.];
        for (y, proud) in [([4.6, 5.1], 0.3), ([10., 10.3], 0.2), ([21.6, 22.6], 0.8)] {
            wall.rib(b, along, y, proud);
        }
    }
}
