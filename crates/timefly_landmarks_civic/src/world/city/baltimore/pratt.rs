//! The Central Library of the Enoch Pratt Free Library (1933): a limestone block a street long,
//! with shop windows at the pavement and no steps to its door, and the annex behind it.
//!
//! `+x` runs north and the front faces east, across Cathedral Street to the Basilica.
use super::letters::Lettering;
use super::*;

const LIMESTONE: Colour = [212, 205, 188];
const FLUTE: Colour = [186, 178, 160];
const CUT: Colour = [150, 143, 126];
const GRANITE: Colour = [166, 161, 152];
const BUFF: Colour = [194, 174, 138];
const BRONZE: Colour = [96, 82, 54];

/// The granite's top, the pilasters' tops, the main cornice, and the block over the door.
const PLINTH: f32 = 1.2;
const ORDER: f32 = 14.6;
const EAVES: f32 = 20.2;
const CROWN: f32 = 26.2;
/// Half the length of the front, and where its wall and the back wall stand.
const HALF: f32 = 45.3;
const FRONT: f32 = 31.3;
const BACK: f32 = -15.7;
/// How deep the street walls are, and the niche of the door behind them.
const WALL: f32 = 1.;
const NICHE: f32 = 4.2;
/// The door's arch: half its width, and where it springs.
const ARCH: f32 = 3.;
const SPRING: f32 = 9.6;

pub(super) fn central(s: &mut Site) {
    let (middle, deep) = ((FRONT + BACK) / 2., FRONT - BACK);
    let core = [0., middle - NICHE / 2., 2. * (HALF - WALL), deep - NICHE];
    s.block(BUFF, core, 0., EAVES);
    s.roofing(core, EAVES);
    let strip = FRONT - WALL - (NICHE - WALL) / 2.;
    let wing = HALF - WALL - ARCH - 0.4;
    for side in [-1., 1.] {
        let x = side * (ARCH + 0.4 + wing / 2.);
        s.block(LIMESTONE, [x, strip, wing, NICHE - WALL], 0., EAVES);
    }
    s.block(
        LIMESTONE,
        [0., strip, 2. * ARCH + 0.8, NICHE - WALL],
        ORDER,
        EAVES,
    );
    // Cathedral Street, then Franklin and Mulberry Streets.
    s.set_down([0., FRONT], 0., |s| {
        let bays: Vec<_> = (0..12)
            .map(|i| (i % 6) as f32 * 5.6 + 14.4)
            .enumerate()
            .map(|(i, x)| if i < 6 { x } else { -x })
            .collect();
        street_wall(s, HALF, 5.6, &bays);
        doorway(s);
    });
    for (x, yaw) in [(HALF, -PI / 2.), (-HALF, PI / 2.)] {
        s.set_down([x, middle], yaw, |s| {
            let bays: Vec<_> = (0..7).map(|i| 6.2 * (i as f32 - 3.)).collect();
            street_wall(s, deep / 2., 6.2, &bays);
        });
    }
    back(s);
    roofs(s);
}

/// A street front over its own middle, its wall at `z = 0`: tall windows at the pavement between
/// fluted pilasters, pairs of windows over them, and an attic under a crested cornice.
fn street_wall(s: &mut Site, half: f32, pitch: f32, bays: &[f32]) {
    const OPEN: f32 = 3.2;
    const SHOP: f32 = 9.;
    const SILL: f32 = 10.5;
    const HEAD: f32 = 14.;
    let z = -WALL / 2.;
    s.block(GRANITE, [0., 0.05 + z, 2. * half, WALL + 0.3], 0., PLINTH);
    s.block(LIMESTONE, [0., z, 2. * half, WALL], ORDER, EAVES);
    s.block(
        LIMESTONE,
        [0., z + 0.45, 2. * half + 0.5, WALL + 0.9],
        EAVES,
        EAVES + 0.6,
    );
    // The wall between the windows runs from one opening to the next.
    let mut edges: Vec<f32> = vec![-half, half];
    for x in bays {
        edges.extend([x - OPEN / 2., x + OPEN / 2.]);
    }
    edges.sort_by(f32::total_cmp);
    let centred = bays.iter().any(|x| x.abs() < pitch / 2.);
    for pier in edges.as_chunks::<2>().0 {
        let [a, b] = *pier;
        if !centred && a < 0. && b > 0. {
            for [a, b] in [[a, -ARCH], [ARCH, b]] {
                s.block(LIMESTONE, [(a + b) / 2., z, b - a, WALL], PLINTH, ORDER);
            }
        } else {
            s.block(LIMESTONE, [(a + b) / 2., z, b - a, WALL], PLINTH, ORDER);
        }
    }
    for &x in bays {
        s.block(LIMESTONE, [x, z - 0.1, OPEN, WALL - 0.2], SHOP, SILL);
        s.block(LIMESTONE, [x, z, OPEN, WALL], HEAD, ORDER);
        let pane = |s: &mut Site, c: Colour, [u, w]: [f32; 2], lo: f32, hi: f32, z: f32| {
            let ring = [(-w, lo), (w, lo), (w, hi), (-w, hi)]
                .map(|(t, y)| Vec3::new(x + u + t / 2., y, z));
            face(s.m.part(c), &ring, Vec3::Z);
        };
        s.skin(GLASS, |s, c| {
            pane(s, c, [0., OPEN], PLINTH, SHOP, -0.8);
            pane(s, c, [0., OPEN], SILL, HEAD, -0.8);
        });
        if !s.near() {
            continue;
        }
        // The show window stands out in a bronze case; bars cross the glass above it.
        s.skin(GLASS, |s, c| {
            s.block(c, [x, -0.1, 2.5, 1.1], PLINTH + 0.1, 4.)
        });
        s.block(BRONZE, [x, -0.1, 2.7, 1.2], PLINTH, PLINTH + 0.12);
        s.block(BRONZE, [x, -0.1, 2.7, 1.2], 4., 4.3);
        let bar = |s: &mut Site, a: [f32; 2], b: [f32; 2], r: f32| {
            let [a, b] = [a, b].map(|[u, y]| Vec3::new(x + u, y, -0.72));
            s.rod(BRONZE, a, b, r);
        };
        for u in [-1.5, -0.8, 0.8, 1.5] {
            bar(s, [u, 4.3], [u, SHOP], 0.06);
        }
        for y in [5.9, 7.5, SHOP - 0.06] {
            bar(s, [-1.6, y], [1.6, y], 0.06);
        }
        s.block(LIMESTONE, [x, -0.55, 0.5, 0.7], SILL, HEAD);
        // A frilled sill under the upper windows, and a pair of bronze windows in the attic.
        s.block(LIMESTONE, [x, 0.05, OPEN + 0.2, 0.4], SILL - 0.15, SILL);
        for u in [-pitch / 4., pitch / 4.] {
            pane(s, BRONZE, [u, 1.45], 16.1, 19.1, 0.03);
            pane(s, DARK, [u, 1.2], 16.25, 18.95, 0.05);
        }
        if s.full() {
            for k in 0..5 {
                let u = x + 0.68 * (k as f32 - 2.);
                petal(s, [u, SILL, 0.22], [0.5, 0.75]);
            }
        }
    }
    for &x in bays {
        for side in [-1., 1.] {
            // Pilasters meet between two windows; at the ends and by the door they stand alone.
            pilaster(s, x + side * (OPEN / 2. + 0.85), 1.25);
        }
    }
    s.block(LIMESTONE, [0., 0.1, 2. * half, 0.3], 15.2, 15.45);
    if s.full() {
        let n = (2. * half / 1.3) as usize;
        for i in 0..n {
            let x = 2. * half * ((i as f32 + 0.5) / n as f32 - 0.5);
            petal(s, [x, EAVES + 0.6, 0.6], [0.95, 0.95]);
        }
    }
}

/// A leaf of the cresting: `[wide, tall]`, standing at `foot` and seen from both sides.
fn petal(s: &mut Site, foot: [f32; 3], [w, h]: [f32; 2]) {
    let [x, y, z] = foot;
    let ring = [
        (-0.5, 0.),
        (0.5, 0.),
        (0.5, 0.55),
        (0.25, 0.9),
        (0., 1.),
        (-0.25, 0.9),
        (-0.5, 0.55),
    ]
    .map(|(u, v)| Vec3::new(x + u * w, y + v * h, z));
    face(s.m.part(LIMESTONE), &ring, Vec3::Z);
    let back = ring.map(|p| p - Vec3::Z * 0.12);
    face(s.m.part(LIMESTONE), &back, Vec3::NEG_Z);
}

/// A fluted pilaster on its base, under a plain capital.
fn pilaster(s: &mut Site, x: f32, w: f32) {
    s.block(LIMESTONE, [x, 0.12, w, 0.5], PLINTH, ORDER - 0.1);
    if !s.near() {
        return;
    }
    s.block(
        LIMESTONE,
        [x, 0.2, w + 0.3, 0.6],
        PLINTH - 0.02,
        PLINTH + 0.7,
    );
    s.block(LIMESTONE, [x, 0.2, w + 0.2, 0.6], ORDER - 0.5, ORDER + 0.05);
    let flutes = s.steps(5, 0, 0);
    for k in 0..flutes {
        let u = x + w * ((k as f32 + 0.5) / flutes as f32 - 0.5);
        let ring = [
            (-0.05, PLINTH + 0.8),
            (0.05, PLINTH + 0.8),
            (0.05, ORDER - 0.7),
            (-0.05, ORDER - 0.7),
        ]
        .map(|(t, y)| Vec3::new(u + t, y, 0.385));
        face(s.m.part(FLUTE), &ring, Vec3::Z);
    }
}

/// The deep arch at the pavement, the name cut over it, and a seal at each side of the name.
fn doorway(s: &mut Site) {
    let slices = s.steps(24, 12, 4);
    for k in 0..slices {
        let [a, b] = [k, k + 1].map(|k| ARCH * (2. * k as f32 / slices as f32 - 1.));
        let mid = (a + b) / 2.;
        let under = SPRING + (ARCH * ARCH - mid * mid).sqrt();
        s.block(
            LIMESTONE,
            [mid, -NICHE / 2., b - a, NICHE],
            under,
            ORDER + 0.1,
        );
    }
    for side in [-1., 1.] {
        // The niche's cheeks close the gap between the arch and the wings.
        let cheek = [side * (ARCH + 0.2), -(WALL + NICHE) / 2., 0.4, NICHE - WALL];
        s.block(LIMESTONE, cheek, 0., ORDER);
        for x in [5.1, 10.6] {
            pilaster(s, side * x, 1.5);
        }
    }
    s.block(GRANITE, [0., -NICHE / 2., 2. * ARCH, NICHE], 0., 0.6);
    let back = 0.05 - NICHE;
    s.block(BRONZE, [0., back, 5.6, 0.3], 0.6, 5.4);
    s.block(DARK, [0., back + 0.12, 2.6, 0.2], 0.6, 4.2);
    s.skin(GLASS, |s, c| {
        s.block(c, [0., back, 5.6, 0.16], 5.4, SPRING + 2.4)
    });
    if !s.near() {
        return;
    }
    for x in [-1.8, -0.6, 0.6, 1.8] {
        let at = |y: f32| Vec3::new(x, y, back + 0.16);
        s.rod(BRONZE, at(5.4), at(SPRING + 2.2), 0.06);
    }
    for y in [7., 8.4, 9.8] {
        let at = |x: f32| Vec3::new(x, y, back + 0.16);
        s.rod(BRONZE, at(-2.8), at(2.8), 0.06);
    }
    // The moulding round the arch, and the bronze eagle at its crown.
    let bends = s.steps(18, 9, 0);
    for k in 0..bends {
        let [a, b] = [k, k + 1].map(|k| {
            let (up, along) = (PI * k as f32 / bends as f32).sin_cos();
            Vec3::new((ARCH + 0.35) * along, SPRING + (ARCH + 0.35) * up, 0.1)
        });
        s.rod(LIMESTONE, a, b, 0.24);
    }
    s.taper(BRONZE, [0., 0.4, 1.1, 0.8], 12.7, 14.2, [0.5, 0.5]);
    for side in [-1., 1.] {
        let seal = |r: f32, k: usize| {
            let (up, along) = (TAU * k as f32 / 16.).sin_cos();
            Vec3::new(side * 7.6 + r * along, 17.5 + r * up, 0.04)
        };
        for r in [1.35, 1.] {
            for k in 0..s.steps(16, 0, 0) {
                s.rod(CUT, seal(r, k), seal(r, k + 1), 0.05);
            }
        }
        for x in [5.6, 9.6] {
            s.block(LIMESTONE, [side * x, 0.05, 0.7, 0.3], 15.9, 19.2);
        }
    }
    if s.full() {
        let name = Lettering {
            colour: CUT,
            size: [0.5, 0.9],
            pitch: 0.8,
            stroke: 0.06,
        };
        name.spell(s, "ENOCH PRATT", [0., 17.8, 0.04], false);
        name.spell(s, "FREE LIBRARY", [0., 16.3, 0.04], false);
    }
}

/// The plain brick side toward the middle of the block, and the low wing on Mulberry Street.
fn back(s: &mut Site) {
    if s.near() {
        let columns = s.steps(14, 7, 0);
        for i in 0..columns {
            let x = 82. * ((i as f32 + 0.5) / columns as f32 - 0.5);
            for y in [2.4, 7., 11.6, 16.] {
                let ring = [(1.1, 0.), (-1.1, 0.), (-1.1, 2.7), (1.1, 2.7)]
                    .map(|(t, h)| Vec3::new(x + t, y + h, BACK - 0.05));
                face(s.m.part(DARK), &ring, Vec3::NEG_Z);
            }
        }
    }
    let wing = [-31.4, -23.3, 29.4, 15.6];
    s.masonry(GRANITE, wing, 0., 5.);
    s.skin(GLASS, |s, c| {
        s.taper(c, [-33., -23.3, 11., 7.], 5., 7.2, [4., 0.3])
    });
}

/// What stands on the flat roof: the stepped block over the door with its flagpoles, the glass
/// over the great hall, and the lofts round it.
fn roofs(s: &mut Site) {
    s.block(LIMESTONE, [0., 23.4, 32., 11.], EAVES, EAVES + 4.2);
    s.block(LIMESTONE, [0., 23.4, 27., 12.4], EAVES, CROWN);
    s.block(FLUTE, [0., 23.4, 27.1, 12.5], CROWN - 1.6, CROWN - 0.9);
    s.roofing([0., 23.4, 27., 12.4], CROWN);
    for x in [-6.5, 6.5] {
        let at = |y: f32| Vec3::new(x, y, 26.);
        s.beam(WHITE, at(CROWN), at(33.4), 0.09);
    }
    for (plan, top) in [
        ([20., 6., 8., 20.], 23.4),
        ([-22.5, 8.5, 11., 15.], 23.),
        ([-6., -5., 32., 7.5], 23.4),
    ] {
        s.block(BUFF, plan, EAVES, top);
        s.roofing(plan, top);
    }
    s.block(LIMESTONE, [-0.5, 8.6, 30.4, 13.4], EAVES, EAVES + 1.6);
    s.skin(GLASS, |s, c| {
        s.taper(
            c,
            [-0.5, 8.6, 29., 12.],
            EAVES + 1.6,
            EAVES + 4.,
            [23., 0.4],
        )
    });
    if s.full() {
        for k in 0..=10 {
            let t = k as f32 / 5. - 1.;
            for side in [-1., 1.] {
                s.rod(
                    METAL,
                    Vec3::new(-0.5 + 14.5 * t, EAVES + 1.62, 8.6 + 6. * side),
                    Vec3::new(-0.5 + 11.5 * t, EAVES + 4.02, 8.6 + 0.2 * side),
                    0.06,
                );
            }
        }
    }
}

/// The annex: four storeys of brick over limestone, joined to the back of the library.
pub(super) fn annex(s: &mut Site) {
    const LIFT: f32 = 4.6;
    const TOP: f32 = 17.4;
    let (hall, link) = ([2.7, -4., 41.6, 28.], [-6., 13.7, 35.2, 7.6]);
    s.masonry(LIMESTONE, hall, 0., LIFT);
    s.masonry(BUFF, hall, LIFT, TOP);
    s.masonry(BUFF, link, 0., 13.);
    for (plan, top) in [([-8., 0.8, 22., 20.], 21.), ([16.4, -7., 8., 20.], 20.)] {
        s.block(SLATE, plan, TOP, top);
        s.roofing(plan, top);
    }
}
