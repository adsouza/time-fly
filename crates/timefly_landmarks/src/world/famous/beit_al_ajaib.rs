//! Zanzibar's House of Wonders: Sultan Barghash's ceremonial palace of 1883, three tiers of
//! verandas on cast-iron columns round a covered court, with the clock tower of 1897.
//!
//! Local `+z` faces the sea, north-west. The plan, the court and the tower's place are
//! OpenStreetMap's.
use super::*;

const LIMEWASH: Colour = [240, 236, 222];
const CAST_IRON: Colour = [250, 247, 238];
const DOORWAY: Colour = [88, 62, 42];
const GILT: Colour = [204, 160, 78];
const ROOF: Colour = [158, 98, 78];
const SHADE: Colour = [128, 122, 112];
const CLOCK: Colour = [252, 246, 226];

/// The solid house and the verandas' outer edge.
const HOUSE: [f32; 4] = [-1.2, 0., 37.6, 38.4];
const VERANDA: [f32; 4] = [0., 0., 54.6, 49.];
const FLOOR: f32 = 6.3;
/// The clock tower's place on the sea front.
const TOWER: [f32; 4] = [8.6, 21., 6.6, 8.];

pub(super) fn beit_al_ajaib(s: &mut Site) {
    let fallen = s.phase == Some("collapse");
    s.block(SHADE, [0., 0., 57., 51.], 0., 0.6);
    // The collapse of Christmas Day 2020 took the tower and the sea front.
    let house = if fallen {
        [-1.2, -4., 37.6, 30.4]
    } else {
        HOUSE
    };
    s.with_finish(Finish::Whitewash, |s| {
        s.block(LIMEWASH, house, 0., 3. * FLOOR);
        if s.phase == Some("clock") {
            s.block(LIMEWASH, TOWER, 0., 30.6);
        }
    });
    let rows = [0., 1., 2.].map(|k| (k * FLOOR + 0.9, k * FLOOR + 4.2, Head::Flat));
    s.windows([DOORWAY, GILT], house, &rows, [4.2, 1.7]);
    verandas(s, fallen);
    roof(s, fallen);
    match s.phase {
        Some("clock") => clock_tower(s),
        Some("collapse") => rubble(s),
        _ => {}
    }
}

/// Three galleries on slim iron columns, round every side still standing.
fn verandas(s: &mut Site, fallen: bool) {
    let lod = s.lod;
    let [x, z, w, d] = VERANDA;
    let ring = if fallen {
        [x, z - 7., w, d - 14.]
    } else {
        VERANDA
    };
    for k in 1..=3 {
        let y = FLOOR * k as f32;
        s.block(LIMEWASH, ring, y - 0.4, y);
    }
    for (i, (wall, len)) in Wall::sides(ring, lod).into_iter().enumerate() {
        if fallen && i == 0 {
            continue;
        }
        let n = s.steps((len / 3.6).round() as usize, (len / 7.) as usize, 0);
        for k in 0..3 {
            let y = FLOOR * k as f32;
            for j in 0..=n {
                let u = len * (j as f32 / n.max(1) as f32 - 0.5) * 0.985;
                let c = wall.point(u, 0., -0.5).xz();
                column(
                    s.m.part(CAST_IRON),
                    c,
                    0.2,
                    [y.max(0.6), y + FLOOR - 0.4],
                    lod,
                );
            }
            if !s.near() {
                continue;
            }
            let half = 0.5 * len;
            let part = s.m.part(CAST_IRON);
            if k > 0 {
                wall.bar(part, [-half, half], [y + 1., y + 1.12], [-0.55, -0.4]);
            }
            // Fretwork under each floor.
            wall.bar(
                part,
                [-half, half],
                [y + FLOOR - 1.1, y + FLOOR - 0.95],
                [-0.55, -0.4],
            );
            if lod == Lod::Full {
                for u in bays(len, 2 * n) {
                    wall.bar(
                        part,
                        [u - 0.05, u + 0.05],
                        [y + FLOOR - 1.1, y + FLOOR - 0.4],
                        [-0.52, -0.44],
                    );
                    if k > 0 {
                        wall.bar(part, [u - 0.05, u + 0.05], [y, y + 1.], [-0.52, -0.44]);
                    }
                }
            }
        }
        // The verandas' depth is thick with columns: a box a floor keeps the fly out of them,
        // and the rows between floors stay open to look through.
        for k in 0..3 {
            let y = FLOOR * k as f32;
            let c = wall.at - wall.out * 0.5;
            let size = Vec2::new(wall.out.y.abs(), wall.out.x.abs()) * len + wall.out.abs();
            s.m.collide(point(c, y + 0.6), Vec3::new(size.x, 1.2, size.y));
        }
    }
}

/// Iron roofs sloping in from the verandas to the raised lantern over the court.
fn roof(s: &mut Site, fallen: bool) {
    let y = 3. * FLOOR;
    let [x, z, w, d] = VERANDA;
    let ring = if fallen {
        [x, z - 7., w, d - 14.]
    } else {
        [x, z, w + 0.8, d + 0.8]
    };
    let inner = [20., if fallen { 12. } else { 18. }];
    s.taper(ROOF, ring, y, y + 3.2, inner);
    let c = [ring[0], ring[1], inner[0] - 6., inner[1] - 6.];
    s.block(LIMEWASH, c, y + 3., y + 4.6);
    s.windows(
        [DOORWAY, CAST_IRON],
        c,
        &[(y + 3.4, y + 4.3, Head::Flat)],
        [2., 1.2],
    );
    s.hipped(
        ROOF,
        [c[0], c[1], c[2] + 1.4, c[3] + 1.4],
        [y + 4.6, y + 6.6],
    );
}

fn clock_tower(s: &mut Site) {
    let [x, z, w, d] = TOWER;
    let y = 3. * FLOOR;
    for k in [y + 0.2, 25.4, 30.2] {
        s.course(CAST_IRON, TOWER, [k, k + 0.5], 0.45);
    }
    let lod = s.lod;
    for (i, (wall, _)) in Wall::sides(TOWER, lod).into_iter().enumerate() {
        s.window(
            [DOORWAY, GILT],
            wall,
            Opening::new(0., 2., y + 1.8, y + 5., Head::Round),
        );
        if !s.near() {
            continue;
        }
        let dial = |r: f32, proud: f32| -> Vec<Vec3> {
            (0..20)
                .map(|k| Vec2::from_angle(TAU * k as f32 / 20.) * r)
                .map(|p| wall.point(p.x, 28. + p.y, proud))
                .collect()
        };
        face(s.m.part(DOORWAY), &dial(1.75, 0.08), point(wall.out, 0.));
        face(s.m.part(CLOCK), &dial(1.5, 0.14), point(wall.out, 0.));
        let hands = s.m.part(DOORWAY);
        // Swahili time counts from sunrise: the clock was set six hours off.
        wall.rib(hands, [-0.07, 0.07], [28., 29.2], 0.2);
        wall.rib(hands, [0., 0.8], [27.94, 28.06], 0.2);
        if i == 0 {
            for k in 0..3 {
                let door = Opening::new(
                    0.,
                    2.4,
                    FLOOR * k as f32 + 0.7,
                    FLOOR * k as f32 + 4.6,
                    Head::Round,
                );
                s.window([DOORWAY, GILT], wall, door);
            }
        }
    }
    // The open gallery and the capped roof over the bell.
    for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let c = Vec2::new(x + u * 0.42 * w, z + v * 0.42 * d);
        column(s.m.part(CAST_IRON), c, 0.25, [30.6, 33.6], lod);
    }
    s.block(LIMEWASH, [x, z, 3., 3.6], 30.6, 33.6);
    s.taper(ROOF, [x, z, w + 1.4, d + 1.4], 33.6, 36.2, [2., 2.4]);
    s.roundel(GILT, [x, z], &[(0.5, 36.2), (0.3, 37.), (0.05, 39.)]);
}

/// What the collapse left along the sea front.
fn rubble(s: &mut Site) {
    for (i, [x, z, w, d]) in [
        [-14., 17., 16., 9.],
        [2., 18., 14., 10.],
        [15., 16., 13., 8.],
        [8., 21., 9., 5.],
    ]
    .into_iter()
    .enumerate()
    {
        s.taper(
            SHADE,
            [x, z, w, d],
            0.,
            2.2 + 0.7 * (i % 3) as f32,
            [0.4 * w, 0.3 * d],
        );
    }
}
