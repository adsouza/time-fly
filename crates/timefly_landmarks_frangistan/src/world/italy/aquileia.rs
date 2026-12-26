//! The basilica of Aquileia, from the twin halls of Bishop Theodore to Patriarch Poppo's church and
//! its tall bell tower. `+x` runs east by north, toward the altar, and `+z` south.
use super::*;

const SANDSTONE_WALL: Colour = [206, 186, 148];
/// The church stands south of the middle, the tower north.
const Z: f32 = 13.;
const NAVE: Church = Church {
    at: [-9., Z, 52., 29.],
    nave: 11.4,
    columns: 10,
    column: [0.4, 6.4],
    eaves: [8.6, 16.4],
    door: [3.2, 5.],
    apse: 5.4,
    walls: SANDSTONE_WALL,
};
const TOWER: Vec2 = Vec2::new(-8.3, -35.);

pub(super) fn basilica(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| match s.phase {
        Some("halls") => halls(s, true),
        Some("ruin") => halls(s, false),
        phase => {
            church(s);
            if phase != Some("old") {
                tower(s);
            }
        }
    });
}

/// Two long halls side by side, joined by a third, each with a floor of pictures.
fn halls(s: &mut Site, whole: bool) {
    let c = SANDSTONE_WALL;
    let rooms = [
        [-9., Z, 37., 20.],
        [-9., Z - 29., 37., 17.],
        [-20., Z - 15.4, 14., 10.],
    ];
    for (i, at) in rooms.into_iter().enumerate() {
        let [x, z, l, w] = at;
        s.block([196, 172, 140], [x, z, l - 0.6, w - 0.6], 0., FLOOR);
        // Fish, boats and Jonah's whale, and squares with birds.
        for k in 0..s.steps(28, 12, 0) {
            let p = [
                x + (l - 5.) * (spread(k * 3 + i) - 0.5),
                z + (w - 4.) * (spread(k * 5 + i) - 0.5),
            ];
            let c = [[122, 138, 136], [168, 96, 70], [108, 112, 80]][k % 3];
            let size = 1. + 1.4 * spread(k);
            s.block(c, [p[0], p[1], size, size], FLOOR, FLOOR + 0.03);
        }
        if !whole {
            s.rooms_broken(c, at, 0.8, FLOOR + 1.8);
            continue;
        }
        let h = FLOOR + 6.4;
        let way = [2.4, 3.6];
        let doors = match i {
            0 => [way, NONE, [2., 3.], NONE],
            1 => [NONE, NONE, NONE, [2., 3.]],
            _ => [NONE, NONE, [2., 3.], [2., 3.]],
        };
        s.room(c, at, 0.8, [0., h], doors);
        s.gable(c, [x, z, l - 0.2, w - 0.2], h, 0.21 * w);
        s.with_finish(Finish::RoofTile, |s| {
            s.gable(CLAY_TILE, [x, z, l + 0.6, w + 1.], h + 0.05, 0.21 * w + 0.1);
        });
        if i < 2 {
            for side in [-1., 1.] {
                let ends = [-1., 1.].map(|u| Vec2::new(x + 11. * u, z + side * 0.2 * w));
                s.row(MARBLE, ends, 3, FLOOR, [0.32, 6.2], 1.);
            }
        }
    }
    if !whole {
        let n = s.steps(50, 24, 10);
        s.strewn(WORN, [-9., 0., 50., 56.], 0., n, 0.9);
    }
}

fn church(s: &mut Site) {
    NAVE.lay(s);
    let c = SANDSTONE_WALL;
    let [x, z, l, _] = NAVE.at;
    // The arms on either side of the altar.
    let ax = x + 0.5 * l + 5.4;
    let h = FLOOR + 13.;
    let arm = [ax, z, 11.6, 43.];
    s.block(PATCH, [ax, z, 11., 42.4], 0., FLOOR + 0.02);
    s.room(c, arm, 0.9, [0., h], [[10., 10.], [9., 9.], NONE, NONE]);
    s.placed(Vec2::new(ax, z), 0.5 * PI, |s| {
        s.gable(c, [0., 0., 42.8, 11.4], h, 2.8);
        s.with_finish(Finish::RoofTile, |s| {
            s.gable(CLAY_TILE, [0., 0., 43.6, 12.6], h + 0.05, 3.);
        });
    });
    s.apse(c, Vec2::new(ax + 5.4, z), 5.6, FLOOR + 10.);
    for side in [-1., 1.] {
        s.apse(c, Vec2::new(ax + 5.4, z + side * 13.), 2.8, FLOOR + 6.);
        let line = arch(1.4, 3.4, false, s.steps(5, 3, 1));
        for u in [-2.4, 2.4] {
            let at = Vec3::new(ax + u, h - 5.4, z + side * 21.5);
            s.relief(DARK, at, Vec2::Y * side, &line, 0.05);
        }
    }
    // The porch, on two storeys, and the ruined baptistery before it.
    let px = x - 0.5 * l - 4.;
    for z in [-4.4, 0., 4.4].map(|v| z + v) {
        s.block(c, [px, z + 2.2, 8., 0.7], 0., 5.6);
        s.block(c, [px, z - 2.2, 8., 0.7], 0., 5.6);
    }
    s.block(c, [px, z, 8.4, 14.], 5.6, 9.);
    s.with_finish(Finish::RoofTile, |s| {
        s.gable(CLAY_TILE, [px, z, 8.6, 15.], 9., 1.8);
    });
    let b = Vec2::new(px - 12., z);
    let ring: Vec<_> = (0..8).map(|i| b + radial(2 * i + 1, 16) * 6.4).collect();
    for i in 0..8 {
        segment(
            &mut s.m,
            WORN,
            ring[i],
            ring[(i + 1) % 8],
            0.,
            3. + 2. * spread(i),
            0.8,
        );
    }
    s.ring(MARBLE, b, [1.4, 2.], 0., 0.9);
    for i in 0..6 {
        s.smooth_column(MARBLE, b + radial(i, 6) * 3., 0., [0.24, 3.6]);
    }
}

/// Poppo's tower, 73 m high, a square shaft with an eight-sided top and a sharp roof.
fn tower(s: &mut Site) {
    let p: [f32; 2] = TOWER.into();
    let c = [214, 200, 170];
    s.block(c, [p[0], p[1], 15.6, 15.6], 0., 5.);
    s.taper(c, [p[0], p[1], 13., 13.], 5., 44., [11.6, 11.6]);
    s.block(c, [p[0], p[1], 12.6, 12.6], 44., 45.);
    s.block(c, [p[0], p[1], 11., 11.], 45., 53.);
    s.twin_lights(TOWER, 11., 46.6, [1.9, 4.6]);
    s.block(c, [p[0], p[1], 12.2, 12.2], 53., 54.);
    let ring: Vec<_> = (0..8)
        .map(|i| TOWER + radial(2 * i + 1, 16) * 4.7)
        .collect();
    s.polygon(c, &ring, 54., 60.);
    s.roundel([124, 142, 128], p, &[(5., 60.), (0.3, 71.6), (0.3, 73.)]);
    // Slit windows up the shaft.
    for i in 0..6 {
        let y = 9. + 6. * i as f32;
        for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            let half = 6.5 - 0.7 * (y - 5.) / 39.;
            let line = arch(0.6, 1.8, false, 1);
            s.relief(
                DARK,
                point(TOWER + out * (half - 0.02), y),
                out,
                &line,
                0.06,
            );
        }
    }
}
