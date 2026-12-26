//! What stands in the hall: the platforms and trains of the station, or the museum's galleries,
//! towers and sculptures.

use super::*;
use crate::sculpt::{Carving, egg, limb, melt, surface};
use std::sync::OnceLock;
use timefly_geom::Builder;

const BALLAST: Colour = [104, 98, 90];
const STEEL: Colour = [150, 154, 158];
const PLATFORM: Colour = [140, 134, 122];
const TIMBER: Colour = [104, 70, 44];
const CARRIAGE: Colour = [64, 82, 62];
const ENGINE: Colour = [44, 52, 50];
const LETTERING: Colour = [204, 172, 96];
const LAMP: Colour = [252, 240, 208];
const TUNNEL: Colour = [26, 26, 28];
/// Aulenti's stone, the paving of the aisle and the shade in her doorways.
const BUXY: Colour = [174, 162, 136];
const AISLE: Colour = [150, 142, 126];
const DOORWAY: Colour = [92, 86, 76];
const MARBLE: Colour = [226, 224, 218];
const PLINTH: Colour = [120, 112, 100];
const PATINA: Colour = [82, 96, 84];

/// How far from the axis the station's and the museum's walks at the street's level begin.
const WALKS: [f32; 2] = [14.0, 9.5];
/// Where the walk across the west end begins, and where the stairs from it are down.
const LANDING: f32 = 36.0;
const STAIR_FOOT: f32 = 26.0;

pub(super) fn furnish(s: &mut Site, museum: bool) {
    let walk = if museum { WALKS[1] } else { WALKS[0] };
    let stone = if museum { BUXY } else { PAVING };
    let m = &mut s.m;
    let [x0, x1] = HALL_X;
    for [a, b] in [[SIDES[0], AXIS - walk], [AXIS + walk, SIDES[1]]] {
        solid_box(m, stone, v(x0, -1., a), v(x1, STREET, b));
    }
    let landing = [v(LANDING, -1., AXIS - walk), v(x1, STREET, AXIS + walk)];
    solid_box(m, stone, landing[0], landing[1]);
    if museum {
        galleries(s);
        towers(s);
        sculptures(s);
    } else {
        tracks(s);
        platforms(s);
        trains(s);
    }
}

/// A flight from the west walk down to `foot`, about `z`.
fn stairs(s: &mut Site, colour: Colour, z: f32, half: f32, foot: f32) {
    let n = s.steps(20, 10, 5);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let x = LANDING - (LANDING - STAIR_FOOT) * t;
        let y = STREET - (STREET - foot) * (i + 1) as f32 / (n + 1) as f32;
        let run = (LANDING - STAIR_FOOT) / n as f32;
        solid_box(
            &mut s.m,
            colour,
            v(x - run, 0., z - half),
            v(x, y, z + half),
        );
    }
}

/// A rail on posts from `a` to `b`, along `x` or `z`, on a floor at `a.y`.
fn railing(s: &mut Site, a: Vec3, b: Vec3) {
    let top = Vec3::Y * 1.05;
    let r = Vec3::splat(0.05);
    deco_box(&mut s.m, IRON, a.min(b) + top - r, a.max(b) + top + r);
    if s.full() {
        let n = (a.distance(b) / 2.).ceil() as usize;
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            deco_box(&mut s.m, IRON, p - r.with_y(0.), p + r.with_y(1.05));
        }
    }
}

/// The four tracks' middles, out from the axis.
const TRACKS: [f32; 4] = [-11.8, -2.1, 2.1, 11.8];
/// The two platforms, out from the axis on either side, and how high they stand.
const PLATFORMS: [f32; 2] = [4.0, 9.9];
const PLATFORM_Y: f32 = FLOOR_Y + 0.95;

/// Ballast, rails and buffers, and the mouths of the tunnel to the Gare d'Austerlitz.
fn tracks(s: &mut Site) {
    let x0 = HALL_X[0];
    let bed = [
        v(x0, 0., AXIS - WALKS[0]),
        v(STAIR_FOOT, FLOOR_Y + 0.05, AXIS + WALKS[0]),
    ];
    deco_box(&mut s.m, BALLAST, bed[0], bed[1]);
    for z in TRACKS.map(|z| AXIS + z) {
        for rail in [-0.75, 0.75] {
            let (lo, hi) = (
                v(x0, FLOOR_Y, z + rail - 0.05),
                v(24., FLOOR_Y + 0.2, z + rail + 0.05),
            );
            deco_box(&mut s.m, STEEL, lo, hi);
        }
        solid_box(
            &mut s.m,
            ENGINE,
            v(24., FLOOR_Y, z - 1.2),
            v(25., FLOOR_Y + 1.5, z + 1.2),
        );
    }
    let p = Panel::wall(v(x0, FLOOR_Y, AXIS), Vec3::X);
    for [c, half] in [[-11.8, 1.9], [0., 3.9], [11.8, 1.9]] {
        p.fill(&mut s.m, TUNNEL, 0.05, v2(c - half, 0.), v2(c + half, 4.1));
    }
}

/// The platforms, their stairs, lamps and benches, and the rails round the walks above.
fn platforms(s: &mut Site) {
    let [z0, z1] = PLATFORMS;
    for side in [-1f32, 1.] {
        let [a, b] = [AXIS + side * z0, AXIS + side * z1];
        let c = 0.5 * (a + b);
        let (lo, hi) = (
            v(HALL_X[0], 0., a.min(b)),
            v(STAIR_FOOT, PLATFORM_Y, a.max(b)),
        );
        solid_box(&mut s.m, PLATFORM, lo, hi);
        stairs(s, PAVING, c, 2.4, PLATFORM_Y);
        for i in 0..6 {
            let p = v(-78. + 18. * i as f32, PLATFORM_Y, c);
            solid_box(
                &mut s.m,
                IRON,
                p - v(0.08, 0., 0.08),
                p + v(0.08, 3.6, 0.08),
            );
            let globe = [(0., 3.5), (0.28, 3.7), (0.36, 3.95), (0.28, 4.2), (0., 4.4)];
            let globe = globe.map(|(r, y)| (r, PLATFORM_Y + y));
            s.m.collide(p + Vec3::Y * 3.95, Vec3::splat(0.6));
            crate::parts::lathe(s.m.part(LAMP), v2(p.x, p.z), &globe, 8, 0.);
            let bench = p + v(6., 0., 0.);
            solid_box(
                &mut s.m,
                TIMBER,
                bench - v(1.4, 0., 0.3),
                bench + v(1.4, 0.5, 0.3),
            );
        }
        let z = AXIS + side * WALKS[0];
        railing(s, v(HALL_X[0], STREET, z), v(LANDING, STREET, z));
        let [near, far] = [c - 2.4, c + 2.4].map(|z| v(LANDING, STREET, z));
        let inner = if side > 0. { near } else { far };
        let outer = if side > 0. { far } else { near };
        railing(s, inner, v(LANDING, STREET, AXIS));
        railing(s, outer, v(LANDING, STREET, z));
    }
}

/// Two of the Paris–Orléans company's trains, each behind an electric engine at the tunnel's end.
fn trains(s: &mut Site) {
    for (z, cars) in [(TRACKS[0], 4), (TRACKS[2], 3)] {
        let z = AXIS + z;
        let mut x = -84.;
        for k in 0..=cars {
            let (long, colour) = if k == 0 {
                (10., ENGINE)
            } else {
                (18.5, CARRIAGE)
            };
            carriage(s, [x, x + long], z, colour);
            x += long + 0.8;
        }
    }
}

fn carriage(s: &mut Site, [a, b]: [f32; 2], z: f32, colour: Colour) {
    let y = FLOOR_Y + 0.2;
    solid_box(
        &mut s.m,
        ENGINE,
        v(a + 1., y, z - 1.1),
        v(b - 1., y + 0.8, z + 1.1),
    );
    solid_box(
        &mut s.m,
        colour,
        v(a, y + 0.8, z - 1.45),
        v(b, y + 3.3, z + 1.45),
    );
    s.taper(
        ZINC,
        [0.5 * (a + b), z, b - a, 3.],
        y + 3.3,
        y + 3.8,
        [b - a - 0.4, 1.8],
    );
    let n = ((b - a) / 2.3) as usize;
    for (out, z) in [(Vec3::NEG_Z, z - 1.45), (Vec3::Z, z + 1.45)] {
        let p = Panel::wall(v(0.5 * (a + b), y + 2.1, z), out);
        for i in 0..n {
            let u = (b - a) * ((i as f32 + 0.5) / n as f32 - 0.5);
            p.fill(&mut s.m, WINDOW, 0.03, v2(u - 0.75, 0.), v2(u + 0.75, 0.85));
        }
        p.fill(
            &mut s.m,
            LETTERING,
            0.03,
            v2(0.5 * (a - b), -0.25),
            v2(0.5 * (b - a), -0.15),
        );
    }
}

/// The aisle in broad steps up to the east, between the walls of the galleries.
fn galleries(s: &mut Site) {
    let half = WALKS[1];
    for (i, x) in [10., -22., -54.].into_iter().enumerate() {
        let y = FLOOR_Y + 0.3 * (i + 1) as f32;
        solid_box(
            &mut s.m,
            AISLE,
            v(HALL_X[0], 0., AXIS - half),
            v(x, y, AXIS + half),
        );
    }
    stairs(s, BUXY, AXIS, 5.5, FLOOR_Y);
    for side in [-1f32, 1.] {
        let z = AXIS + side * half;
        let edge = [z, z + side * 0.5];
        // A parapet in lengths, with ways between them, and stelae of the same stone.
        for i in 0..11 {
            let x = -86. + 11. * i as f32;
            let (lo, hi) = (
                v(x, STREET, edge[0].min(edge[1])),
                v(x + 8., STREET + 1., edge[0].max(edge[1])),
            );
            solid_box(&mut s.m, BUXY, lo, hi);
            let p = Panel::wall(v(x + 4., 1.6, z), Vec3::NEG_Z * side);
            p.fill(&mut s.m, DOORWAY, 0.05, v2(-1.2, -0.9), v2(1.2, 2.2));
            p.fill(&mut s.m, SHADE, 0.05, v2(-5.4, 2.75), v2(5.4, 2.9));
        }
        let end = AXIS + side * 5.5;
        railing(s, v(LANDING, STREET, z), v(LANDING, STREET, end));
    }
}

/// The two towers at the east end, stepped back as they rise, with a bridge between.
fn towers(s: &mut Site) {
    for side in [-1f32, 1.] {
        for (out, y, [a, b]) in [
            (9.3, 9.5, [-87.5, -72.]),
            (8.5, 13.5, [-87.5, -74.5]),
            (7.7, 16.5, [-87.5, -77.]),
        ] {
            let [z0, z1] = [AXIS + side * 2.6, AXIS + side * out];
            solid_box(&mut s.m, BUXY, v(a, 0., z0.min(z1)), v(b, y, z0.max(z1)));
        }
        for (x, y) in [(-72., 4.6), (-74.5, 10.2), (-77., 14.)] {
            let p = Panel::wall(v(x, y, AXIS + side * 5.2), Vec3::X);
            p.fill(&mut s.m, DOORWAY, 0.05, v2(-1.1, 0.), v2(1.1, 2.1));
            p.fill(&mut s.m, SHADE, 0.05, v2(-2.5, 2.7), v2(2.5, 2.85));
        }
    }
    let (lo, hi) = (v(-80., 9., AXIS - 2.6), v(-77.5, 9.5, AXIS + 2.6));
    solid_box(&mut s.m, BUXY, lo, hi);
}

/// A standing figure in marble, 1.9 m tall, one arm raised to its head.
fn nymph(p: Vec3) -> f32 {
    let legs = limb(p, v(0.02, 0.05, 0.05), v(0., 0.95, 0.03), [0.12, 0.17]);
    let drape = limb(p, v(-0.08, 0.05, -0.12), v(-0.04, 0.9, -0.08), [0.17, 0.14]);
    let chest = limb(p, v(0., 0.95, 0.), v(0.02, 1.4, 0.), [0.16, 0.17]);
    let head = egg(p, v(0.04, 1.75, 0.02), v(0.1, 0.13, 0.1));
    let neck = limb(p, v(0.02, 1.4, 0.), v(0.04, 1.7, 0.02), [0.07, 0.06]);
    let raised = limb(p, v(0.02, 1.45, 0.18), v(0.08, 1.75, 0.38), [0.06, 0.05]).min(limb(
        p,
        v(0.08, 1.75, 0.38),
        v(0.05, 1.86, 0.08),
        [0.05, 0.04],
    ));
    let lowered = limb(p, v(0.02, 1.43, -0.18), v(0.06, 0.95, -0.27), [0.06, 0.04]);
    let body = melt(melt(legs, drape, 0.1), chest, 0.12);
    melt(
        melt(body, melt(neck, head, 0.05), 0.05),
        raised.min(lowered),
        0.05,
    )
}

/// Pompon's polar bear, striding along `+x`, 2.5 m long.
fn bear(p: Vec3) -> f32 {
    let body = limb(p, v(-0.75, 1.02, 0.), v(0.35, 1.0, 0.), [0.42, 0.38]);
    let neck = limb(p, v(0.35, 1.08, 0.), v(1.05, 1.12, 0.), [0.3, 0.17]);
    let head = limb(p, v(1.02, 1.12, 0.), v(1.42, 1.02, 0.), [0.17, 0.08]);
    let leg = |x: f32, z: f32, step: f32| {
        limb(p, v(x, 0.85, z), v(x + step, 0.12, z), [0.24, 0.13]).min(egg(
            p,
            v(x + step + 0.08, 0.08, z),
            v(0.2, 0.1, 0.13),
        ))
    };
    let legs = leg(-0.85, 0.2, 0.3)
        .min(leg(-0.85, -0.2, -0.2))
        .min(leg(0.35, 0.18, -0.2))
        .min(leg(0.35, -0.18, 0.25));
    melt(melt(body, legs, 0.18), melt(neck, head, 0.1), 0.15)
}

/// Bartholdi's Liberty, 2.9 m from her sandals to her torch, looking along `+x`.
fn liberty(p: Vec3) -> f32 {
    let fold = 0.02 * (9. * p.z.atan2(p.x)).sin() * (1.7 - p.y).clamp(0., 1.);
    let robe = limb(p, v(0., 0.05, 0.), v(0., 1.5, 0.), [0.34, 0.2]) + fold;
    let head = egg(p, v(0.04, 1.95, 0.), v(0.12, 0.16, 0.12));
    let neck = limb(p, v(0., 1.5, 0.), v(0.03, 1.9, 0.), [0.14, 0.08]);
    let crown = limb(p, v(0.02, 2.05, -0.2), v(0.02, 2.05, 0.2), [0.03, 0.03]);
    let arm = limb(p, v(0., 1.6, 0.2), v(0.06, 2.55, 0.34), [0.1, 0.06]);
    let torch = egg(p, v(0.06, 2.74, 0.34), v(0.08, 0.17, 0.08));
    let tablet = limb(p, v(0.12, 1.1, -0.26), v(0.2, 1.55, -0.28), [0.11, 0.11]);
    let body = melt(robe, melt(neck, head.min(crown), 0.05), 0.08);
    melt(body, arm.min(tablet), 0.06).min(torch)
}

/// Carpeaux's four parts of the world, turning as they hold up the sphere: 2.8 m tall.
fn world(p: Vec3) -> f32 {
    let sphere = ((p - v(0., 2.15, 0.)).length() - 0.62).abs() - 0.05;
    // Open between its rings.
    let ring = |axis: Vec3| (p - v(0., 2.15, 0.)).dot(axis).abs() - 0.07;
    let hoops = ring(Vec3::Y).min(ring(Vec3::X)).min(ring(Vec3::Z));
    let mut group = sphere.max(hoops);
    for k in 0..4 {
        let q = Quat::from_rotation_y(0.25 * TAU * k as f32) * p;
        let body = limb(q, v(0.35, 0.05, 0.1), v(0.42, 1.25, -0.05), [0.12, 0.15]);
        let head = egg(q, v(0.45, 1.52, -0.05), v(0.1, 0.13, 0.1));
        let arms = limb(q, v(0.42, 1.25, -0.15), v(0.4, 1.8, -0.35), [0.06, 0.05]).min(limb(
            q,
            v(0.42, 1.25, 0.08),
            v(0.4, 1.8, 0.2),
            [0.06, 0.05],
        ));
        group = group.min(melt(melt(body, head, 0.1), arms, 0.05));
    }
    group
}

/// A city's genius, seated, 4.4 m tall, looking along `+z`.
fn seated(p: Vec3) -> f32 {
    let mirrored = v(p.x.abs(), p.y, p.z);
    let throne = egg(p, v(0., 0.8, -0.5), v(1.4, 1.1, 0.9));
    let thigh = limb(mirrored, v(0.4, 1.6, -0.2), v(0.5, 1.6, 0.9), [0.45, 0.36]);
    let shin = limb(mirrored, v(0.5, 1.6, 0.9), v(0.45, 0.1, 1.), [0.36, 0.3]);
    let chest = limb(p, v(0., 1.7, -0.3), v(0., 3.1, -0.3), [0.55, 0.6]);
    let head = egg(p, v(0., 4., -0.2), v(0.32, 0.42, 0.36));
    let arm = limb(
        mirrored,
        v(0.75, 3.1, -0.3),
        v(1.05, 1.9, 0.4),
        [0.25, 0.18],
    );
    let legs = melt(thigh, shin, 0.2);
    let body = melt(melt(throne, legs, 0.2), melt(chest, arm, 0.1), 0.2);
    melt(body, head, 0.25)
}

/// The figures, carved once and kept, finer up close: nymph, bear, Liberty, world and city.
fn figures(lod: Lod) -> &'static [Carving; 5] {
    static KEPT: [OnceLock<[Carving; 5]>; 2] = [const { OnceLock::new() }; 2];
    let full = lod == Lod::Full;
    KEPT[usize::from(!full)].get_or_init(|| {
        let cell = if full { 0.075 } else { 0.16 };
        let cut =
            |shape: fn(Vec3) -> f32, lo: Vec3, hi: Vec3, k: f32| surface(shape, lo, hi, k * cell);
        [
            cut(nymph, v(-0.5, -0.2, -0.6), v(0.5, 2.1, 0.7), 0.8),
            cut(bear, v(-1.5, -0.2, -0.7), v(1.7, 1.7, 0.7), 1.),
            cut(liberty, v(-0.6, -0.4, -0.6), v(0.6, 3.1, 0.7), 1.),
            cut(world, v(-1., -0.2, -1.), v(1., 3., 1.), 1.),
            cut(seated, v(-1.7, -0.6, -1.7), v(1.7, 4.8, 1.6), 2.4),
        ]
    })
}

/// Set figure `k` down at `at`, turned by `yaw`, `size` times its own size, in a box `half` wide.
fn stand(s: &mut Site, k: usize, colour: Colour, [at, half]: [Vec3; 2], yaw: f32, size: f32) {
    let carving = &figures(s.lod)[k];
    let mut b = Builder::default();
    b.add(&carving.points, &carving.triangles);
    let spin = Quat::from_rotation_y(yaw);
    s.m.smooth_part(colour)
        .append_with(&b, |p| at + spin * (p * size));
    s.m.collide(at + Vec3::Y * half.y, 2. * half);
}

/// One of the three cities over the river front, its foot at `at`.
pub(super) fn city(s: &mut Site, at: Vec3) {
    stand(s, 4, CARVED, [at, v(1.4, 2.2, 1.1)], 0., 1.);
}

/// The sculptures down the aisle, each on its plinth.
fn sculptures(s: &mut Site) {
    let floor = |x: f32| {
        let steps = [10., -22., -54.].iter().filter(|&&edge| x < edge).count();
        FLOOR_Y + 0.3 * steps as f32
    };
    let mut plinth = |x: f32, z: f32, half: f32, tall: f32| {
        let at = v(x, floor(x), AXIS + z);
        let (lo, hi) = (at - v(half, 0.3, half), at + v(half, tall, half));
        solid_box(&mut s.m, PLINTH, lo, hi);
        at + Vec3::Y * tall
    };
    let marbles: Vec<Vec3> = (0..10)
        .map(|i| {
            let side = if i % 2 == 0 { -6.6 } else { 6.6 };
            plinth(
                14. - 11. * (i / 2) as f32 - 5.5 * (i % 2) as f32,
                side,
                0.6,
                1.1,
            )
        })
        .collect();
    let statue = plinth(20., 0., 0.8, 1.4);
    let beast = plinth(-14., 0., 1.6, 0.5);
    let globe = plinth(-64., 0., 1.3, 1.);
    for (i, at) in marbles.into_iter().enumerate() {
        let yaw = if i % 2 == 0 { -0.5 * PI } else { 0.5 * PI };
        let colour = if i % 3 == 2 { PATINA } else { MARBLE };
        stand(s, 0, colour, [at, v(0.35, 0.95, 0.35)], yaw + 0.4, 1.);
    }
    stand(s, 2, PATINA, [statue, v(0.4, 1.4, 0.4)], 0., 1.);
    stand(s, 1, MARBLE, [beast, v(1.2, 0.75, 0.5)], 0., 1.);
    stand(s, 3, PATINA, [globe, v(0.8, 1.4, 0.8)], 0.3, 1.);
}
