//! Paris Las Vegas (1999): a tower dressed as the Hôtel de Ville, over the Arc de Triomphe and
//! the fronts of the Opéra and the Louvre. Its Eiffel Tower is an entry of its own.
//! (<https://en.wikipedia.org/wiki/Paris_Las_Vegas>)
use super::plans::{Plan, Windows};
use super::*;

const LIMESTONE: Colour = [222, 208, 180];
const SLATE: Colour = [112, 122, 130];
const VERDIGRIS: Colour = [112, 160, 144];
const SHADE: Colour = [62, 56, 52];
const ENVELOPE: Colour = [36, 58, 132];
const WINDOWS: Windows = Windows {
    pane: [80, 86, 92],
    storey: 3.2,
    bay: 3.9,
    share: [0.45, 0.6],
};
/// The middle of the balloon.
const BALLOON: [f32; 2] = [-127., 87.];

/// The Arc de Triomphe, two thirds of the size of the real one.
fn arch(s: &mut Site, ring: &[Vec2]) {
    let mid = ring.iter().sum::<Vec2>() / ring.len() as f32;
    let [x, z] = [mid.x, mid.y];
    // Its long fronts look north and south along the drive.
    for side in [-1., 1.] {
        s.block(LIMESTONE, [x + side * 5.4, z, 4.8, 11.], 0., 24.);
    }
    s.block(LIMESTONE, [x, z, 15.6, 11.], 20., 31.);
    s.block(LIMESTONE, [x, z, 17., 12.4], 24., 25.4);
    s.block(LIMESTONE, [x, z, 17., 12.4], 31., 32.);
    if s.near() {
        for (side, out) in [(5.5, 1.), (-5.5, -1.)] {
            let wall = Wall::new([x, z + side], [0., out], s.lod);
            let o = Opening::new(0., 6., 0., 19., Head::Round);
            wall.arch(s.m.part(LIMESTONE), o, [6.4, 20.], [-1., 0.]);
            for u in [-5.4, 5.4] {
                wall.rib(s.m.part(PALE), [u - 1.6, u + 1.6], [3., 11.], 0.7);
                wall.rib(s.m.part(PALE), [u - 1.6, u + 1.6], [14., 18.], 0.25);
            }
        }
    }
}

/// The balloon on its mast, blue and gold after the Montgolfiers'.
fn balloon(s: &mut Site) {
    let [x, z] = BALLOON;
    for side in [-1., 1.] {
        s.rod(
            METAL,
            Vec3::new(x + side * 2., 0., z),
            Vec3::new(x + side * 2., 19., z),
            0.7,
        );
    }
    s.turn(
        ENVELOPE,
        BALLOON,
        &[
            (3.2, 19.),
            (7.6, 24.5),
            (10.4, 31.),
            (10.9, 35.),
            (9.6, 40.5),
            (6., 44.5),
            (0., 46.),
        ],
    );
    for (r, y) in [(8.4, 25.2), (11.2, 33.2), (10.1, 40.)] {
        s.turn(GOLD, BALLOON, &[(r, y), (r + 0.1, y + 1.2)]);
    }
    if s.full() {
        for i in 0..12 {
            let d = radial(i, 12);
            let p = Vec2::from(BALLOON) + d * 11.;
            s.rod(GOLD, point(p, 34.6), point(p - d * 1.2, 39.4), 0.5);
        }
    }
    s.block(BRICK, [x, z, 5., 5.], 15., 19.);
}

pub(super) fn build(s: &mut Site) {
    let plan = Plan::of("paris");
    let podium = plan.rings("podium").collect::<Vec<_>>();
    for ring in &podium {
        s.tower_on(
            LIMESTONE,
            ring,
            [0., 14.],
            Windows {
                storey: 7.,
                bay: 5.5,
                share: [0.4, 0.66],
                ..WINDOWS
            },
        );
    }
    if s.near() {
        s.cornice_on(PALE, &podium, [13., 14.8], 0.7);
    }
    let tower = plan.ring("tower");
    // The podium is mapped round the tower's foot.
    s.raised(LIMESTONE, &tower, [0., 14.]);
    s.tower_on(LIMESTONE, &tower, [14., 97.], WINDOWS);
    // The mansard roof, with its dormers.
    s.raised(SLATE, &tower, [97., 106.]);
    if s.near() {
        for y in [31., 82., 96.4, 105.4] {
            s.band_on(PALE, &tower, [y, y + 1.1], 0.8);
        }
        let dormers = Windows {
            pane: [232, 222, 200],
            storey: 9.,
            bay: 7.8,
            share: [0.34, 0.5],
        };
        s.windows_on(&tower, [97., 106.], dormers);
    }
    // The pavilions at the ends of the wings.
    let mid = tower.iter().sum::<Vec2>() / tower.len() as f32;
    for d in [[-1., -1.], [-1., 1.], [1., -1.], [1., 1.]].map(Vec2::from) {
        let p = mid + d * 47.;
        s.placed(p, 0.25 * PI, |s| {
            s.taper(SLATE, [0., 0., 15., 15.], 106., 112., [7., 7.])
        });
    }
    arch(s, &plan.ring("arc"));
    balloon(s);
    // The Opéra's front on the boulevard: an arcade, a loggia of paired columns and a green dome.
    let front = [-92., 36., 26., 44.];
    s.block(LIMESTONE, front, 0., 21.);
    let west = Wall::new([-105., 36.], [-1., 0.], s.lod);
    if s.near() {
        for u in bays(44., 7) {
            let door = Opening::new(u, 3.6, 0., 6.6, Head::Round);
            s.window([SHADE, LIMESTONE], west, door);
            let loggia = Opening::new(u, 3.8, 8.6, 16.6, Head::Flat);
            s.window([SHADE, PALE], west, loggia);
        }
        for i in 0..=7 {
            let foot = west.point(44. * (i as f32 / 7. - 0.5), 0., 0.6);
            let lod = s.lod;
            column(s.m.part(PALE), foot.xz(), 0.55, [8., 17.], lod);
        }
        west.rib(s.m.part(PALE), [-22., 22.], [7.2, 8.2], 1.4);
        west.rib(s.m.part(PALE), [-22., 22.], [17., 19.], 1.4);
        west.rib(s.m.part(GOLD), [-21., 21.], [19.4, 20.6], 0.4);
    }
    s.turn(LIMESTONE, [-90., 36.], &[(9., 21.), (9., 25.)]);
    s.dome_on(VERDIGRIS, [-90., 36.], 25., 9., 6.5);
    s.turn(GOLD, [-90., 36.], &[(1.4, 31.4), (1.4, 33.4), (0., 35.)]);
}
