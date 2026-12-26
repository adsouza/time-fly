//! Aleppo: the citadel on its steep hill, and the Great Mosque below it.
use super::*;

const STONE: Colour = [206, 188, 154];
const STONE_WORN: Colour = [178, 162, 132];
const GLACIS: Colour = [184, 166, 134];
const LEAD: Colour = [150, 150, 144];

/// The hill's top above the town.
const H: f32 = 38.;
/// Mapped outlines of the hill's foot and of the walls, `x` east and `z` south.
const FOOT: [[f32; 2]; 22] = [
    [-33., 130.],
    [28., 130.],
    [40., 128.],
    [93., 104.],
    [143., 88.],
    [160., 80.],
    [195., 52.],
    [206., 24.],
    [207., -1.],
    [199., -36.],
    [186., -67.],
    [139., -109.],
    [87., -133.],
    [-23., -148.],
    [-67., -145.],
    [-110., -134.],
    [-155., -108.],
    [-189., -75.],
    [-205., -5.],
    [-196., 42.],
    [-171., 86.],
    [-79., 124.],
];
const WALL: [[f32; 2]; 24] = [
    [-147., 25.],
    [-127., 61.],
    [-116., 72.],
    [-97., 79.],
    [-68., 84.],
    [-45., 89.],
    [-6., 85.],
    [32., 80.],
    [104., 54.],
    [128., 41.],
    [150., 17.],
    [146., -12.],
    [134., -41.],
    [100., -67.],
    [36., -77.],
    [-41., -80.],
    [-82., -70.],
    [-94., -66.],
    [-105., -55.],
    [-119., -41.],
    [-129., -19.],
    [-138., -6.],
    [-140., 0.],
    [-144., 10.],
];
/// Where the gate tower stands, and the small one at the town's end of the bridge.
const GATE: Vec2 = Vec2::new(-56., 91.);
const OUTER: Vec2 = Vec2::new(-103., 146.);

pub(super) fn citadel(s: &mut Site) {
    let foot = FOOT.map(Vec2::from);
    let wall = WALL.map(Vec2::from);
    let old = matches!(s.phase, Some("temple" | "town"));
    let slope = if old { SCRUB } else { GLACIS };
    let h = if s.phase == Some("temple") { 30. } else { H };
    s.hill(slope, EARTH, &foot, &wall, h);
    match s.phase {
        Some("temple") => {
            storm_god(s, h);
            s.houses([20., 0., 240., 120.], h, 17., 3.6, |p| {
                p.length() < 0.86 * reach(&wall, p.normalize_or(Vec2::X))
                    && (p - Vec2::new(14., -14.)).abs().max_element() > 30.
            });
            return;
        }
        Some("town") => {
            s.houses([0., 0., 260., 140.], h, 19., 4., |p| {
                p.length() < 0.88 * reach(&wall, p.normalize_or(Vec2::X))
            });
            for (i, &a) in wall.iter().enumerate() {
                let b = wall[(i + 1) % wall.len()];
                segment(&mut s.m, STONE_WORN, a, b, h - 1., h + 6., 2.4);
            }
            return;
        }
        _ => {}
    }
    let worn = s.phase == Some("worn");
    s.with_finish(Finish::Stone, |s| {
        walls(s, &wall, worn);
        entrance(s, worn);
        if s.phase != Some("fort") {
            // The two towers of 1415, out on the slopes.
            for (p, turn) in [(Vec2::new(4., 104.), 0.), (Vec2::new(24., -106.), 0.1)] {
                s.placed(p, turn, |s| {
                    s.taper(STONE_WORN, [0., 0., 22., 20.], 0., 14., [17., 15.]);
                    s.block(STONE, [0., 0., 17., 15.], 14., 36.);
                    s.teeth(STONE, [0., 0., 17., 15.], 36., 2.6);
                });
            }
        }
    });
    top(s, worn);
}

/// The storm god's house, older than any other wall found here.
fn storm_god(s: &mut Site, h: f32) {
    s.with_finish(Finish::Plaster, |s| {
        let none = [0., 0.];
        s.room(
            PLASTER,
            [14., -14., 34., 36.],
            6.,
            [h, h + 12.],
            [none, none, none, [5., 7.]],
        );
        s.block(ROOF, [14., -14., 24., 26.], h + 11., h + 11.6);
        s.teeth(PLASTER, [14., -14., 34., 36.], h + 12., 3.);
        for side in [-1., 1.] {
            s.block(MUD, [14. + side * 8., 8., 8., 8.], h, h + 14.);
        }
        s.figure(BRONZE, Vec2::new(14., -20.), h, 4.);
    });
}

fn walls(s: &mut Site, wall: &[Vec2], worn: bool) {
    for (i, &a) in wall.iter().enumerate() {
        let b = wall[(i + 1) % wall.len()];
        let up = |k: usize| {
            if worn {
                4. + 6. * spread(i * 7 + k)
            } else {
                10.
            }
        };
        let n = if worn { s.steps(5, 3, 1) } else { 1 };
        for k in 0..n {
            let at = |k: usize| a.lerp(b, k as f32 / n as f32);
            segment(&mut s.m, STONE, at(k), at(k + 1), H - 6., H + up(k), 2.6);
        }
        if !worn && s.near() {
            // Battlements.
            let m = ((b - a).length() / s.steps(4, 9, 9) as f32).max(1.) as usize;
            for k in 0..m {
                let at = |t: f32| a.lerp(b, (k as f32 + t) / m as f32);
                segment(&mut s.m, STONE, at(0.2), at(0.75), H + 10., H + 11.2, 0.9);
            }
        }
        // A square tower at every other bend.
        if i % 2 == 0 && (a - GATE).length() > 26. {
            let way = (b - wall[(i + wall.len() - 1) % wall.len()]).to_angle();
            let h = if worn { 5. + 8. * spread(i + 3) } else { 14. };
            s.placed(a, way, |s| {
                s.block(STONE_WORN, [0., 0., 9., 8.], H - 8., H + h);
                if !worn {
                    s.teeth(STONE_WORN, [0., 0., 9., 8.], H + h, 2.2);
                }
            });
        }
    }
}

/// The bridge on its eight arches, from the small tower up to the great one.
fn entrance(s: &mut Site, worn: bool) {
    let way = GATE - OUTER;
    let yaw = way.to_angle();
    let long = way.length();
    s.placed(OUTER, yaw, |s| {
        let none = [0., 0.];
        // A small tower on the town side.
        let door = [4., 5.];
        s.room(
            STONE,
            [0., 0., 11., 12.],
            1.8,
            [0., 19.],
            [door, [4., 9.], none, none],
        );
        s.block(STONE_WORN, [0., 0., 7.4, 8.4], 10., 11.);
        s.block(STONE_WORN, [0., 0., 7.4, 8.4], 17.6, 18.4);
        s.teeth(STONE, [0., 0., 11., 12.], 19., 2.4);
        s.block(EARTH, [0., 0., 7.4, 4.], 0., 0.62);
        // Eight arches, each a step higher than the last.
        let (a, b) = (5.5, long - 11.);
        let bay = (b - a) / 8.;
        for i in 0..8 {
            let x = a + bay * (i as f32 + 0.5);
            let road = 5. + 21. * (i as f32 + 0.5) / 8.;
            let deep = (road - 3.).max(1.5);
            let p = Vec2::new(x, 0.);
            s.bay(STONE, p, 0., [bay - 2.4, deep, road], [2.4, 6.4], true);
            for side in [-1., 1.] {
                s.block(STONE_WORN, [x, side * 3., bay, 0.5], road, road + 1.1);
            }
        }
        s.climb(
            STONE,
            Vec3::new(-14., 0., 0.),
            Vec3::new(-5.6, 4., 0.),
            5.,
            0.,
        );
    });
    // The great gate tower: two tall blocks and the hall that joins them over the door.
    s.placed(GATE, yaw, |s| {
        let hall = s.phase == Some("fort");
        let top = if hall { 52. } else { 58. };
        for side in [-1., 1.] {
            s.taper(
                STONE_WORN,
                [2., side * 10.2, 26., 10.4],
                0.,
                26.,
                [22., 9.6],
            );
            s.block(STONE, [2., side * 10.2, 22., 9.6], 26., top);
        }
        s.block(STONE, [5., 0., 16., 11.2], 0., 27.);
        s.block(STONE, [5., 0., 16., 11.2], 36., top);
        s.block(DARK, [-3.05, 0., 0.06, 4.6], 27., 33.4);
        s.block(STONE, [3., 0., 11.9, 11.2], 27., 36.);
        if s.near() {
            // Boxes on brackets over the door, and bands of writing round the towers.
            for z in [-10.2, -5., 0., 5., 10.2] {
                s.block(STONE_WORN, [-9.6, z, 1.6, 2.4], 40., 43.2);
            }
            s.block(PATCH, [2., 0., 22.3, 30.3], 45., 45.9);
            for i in 0..7 {
                let z = 4. * (i as f32 - 3.);
                s.block(DARK, [-9.05, z, 0.1, 1.4], top - 6.4, top - 3.2);
            }
        }
        if worn {
            s.broken(STONE_WORN, [2., 0., 22., 30.], top, 2.4);
            return;
        }
        s.teeth(STONE, [2., 0., 22., 30.], top, 2.8);
        if !hall {
            // Nine small domes over the throne room.
            for i in 0..9 {
                let p = Vec2::new(2. + 6. * ((i % 3) as f32 - 1.), 7.4 * ((i / 3) as f32 - 1.));
                s.cupola(LEAD, p, top, 2.3, 2.2);
            }
        }
    });
}

/// What stands on the hill.
fn top(s: &mut Site, worn: bool) {
    let now = s.phase == Some("now");
    s.with_finish(Finish::Stone, |s| {
        // The great mosque, round its yard, with a square minaret.
        let at = Vec2::new(-12., -52.);
        let none = [0., 0.];
        s.room(
            STONE,
            [at.x, at.y, 30., 26.],
            5.,
            [H, H + 6.],
            [none, [3., 4.], none, none],
        );
        s.block(STONE_WORN, [at.x + 11., at.y - 15., 5., 5.], H, H + 21.);
        s.teeth(STONE_WORN, [at.x + 11., at.y - 15., 5., 5.], H + 21., 1.6);
        // Abraham's mosque, halfway up the street.
        s.block(STONE, [-46., -14., 14., 10.], H, H + 5.);
        // The palace of 1230 and its bath, whole and then as walls.
        let halls = [
            [-8., 50., 34., 26.],
            [22., 48., 22., 20.],
            [-34., 44., 14., 18.],
        ];
        for (i, at) in halls.into_iter().enumerate() {
            if s.phase == Some("fort") {
                s.room(
                    STONE,
                    at,
                    5.4,
                    [H, H + 8.],
                    [none, none, [3.4, 5.], [3.4, 5.]],
                );
                s.cupola(
                    LEAD,
                    Vec2::new(at[0], at[1] - 0.5 * at[3] + 2.7),
                    H + 8.,
                    2.4,
                    2.2,
                );
            } else {
                let [x, z, l, w] = at;
                for side in [-1., 1.] {
                    s.broken(STONE_WORN, [x + side * 0.5 * l, z, 1.6, w], H, 3.4);
                    s.broken(STONE_WORN, [x, z + side * 0.5 * w, l, 1.6], H, 2.6);
                }
                if i == 0 {
                    // The doorway keeps its bands of black and white.
                    for k in 0..s.steps(8, 4, 2) {
                        let c = if k % 2 == 0 { DARK } else { MARBLE };
                        let deep = 8. / s.steps(8, 4, 2) as f32;
                        let y = H + deep * k as f32;
                        for side in [-1., 1.] {
                            s.block(c, [x + side * 3.4, z - 14., 3., 2.], y, y + deep);
                        }
                    }
                    s.block(STONE, [x, z - 14., 10., 2.], H + 8., H + 9.6);
                }
            }
        }
        if now || worn {
            // The barracks of 1834.
            if now {
                s.block(STONE, [46., -48., 58., 11.], H, H + 5.4);
                s.block(CLAY_TILE, [46., -48., 58.6, 11.6], H + 5.4, H + 5.9);
            } else {
                let n = s.steps(60, 24, 8);
                s.strewn(STONE_WORN, [30., 0., 170., 90.], H, n, 2.4);
            }
        }
    });
    if now {
        // The open theatre of 1980.
        s.placed(Vec2::new(18., -12.), -0.6, |s| {
            for i in 0..12 {
                let r = 11. + 1.3 * i as f32;
                let lo = H + 0.45 * i as f32;
                let n = s.steps(16, 8, 5);
                for k in 0..n {
                    let a = |k: usize| PI * 0.5 + PI * k as f32 / n as f32;
                    let [p, q] = [a(k), a(k + 1)].map(|a| Vec2::from_angle(a) * r);
                    segment(&mut s.m, ASHLAR, p, q, H, lo + 0.5, 1.32);
                }
            }
            s.block(ASHLAR, [12., 0., 10., 26.], H, H + 1.);
        });
    } else if !worn {
        s.houses([80., -8., 100., 70.], H, 17., 4., |p| {
            p.length() < 0.84 * reach(&WALL.map(Vec2::from), p.normalize_or(Vec2::X))
        });
        s.houses([-96., 4., 56., 80.], H, 16., 4., |p| {
            p.length() < 0.84 * reach(&WALL.map(Vec2::from), p.normalize_or(Vec2::X))
        });
    }
}

/// `x` runs east and `z` south: the prayer hall is on the south, the minaret in the north corner.
pub(super) fn mosque(s: &mut Site) {
    let first = s.phase == Some("first");
    s.block(STONE_WORN, [0., 3.5, 102., 73.], 0., 0.62);
    if !first {
        // Black and white paving in long panels.
        for i in 0..s.steps(12, 6, 0) {
            let n = s.steps(12, 6, 1) as f32;
            let x = 78. * ((i as f32 + 0.5) / n - 0.5);
            s.block(DARK, [x, -5., 0.9, 40.], 0.6, 0.66);
        }
        for z in [-18., 6.] {
            s.block(DARK, [0., z, 78., 0.7], 0.6, 0.67);
        }
    }
    s.with_finish(Finish::Stone, |s| {
        let h = if first { 9. } else { 8.6 };
        // The hall, three aisles deep, open to the yard only by its doors.
        let none = [0., 0.];
        let hall = [0., 27.4, 101., 25.];
        s.room(STONE, hall, 1.4, [0., h], [none, none, [5., 6.4], none]);
        for i in 0..18 {
            let x = 5.4 * (i as f32 - 8.5);
            for z in [23.6, 31.6] {
                s.block(STONE_WORN, [x, z, 1.4, 1.4], 0.6, h - 0.6);
            }
            if s.near() && x.abs() > 4. {
                let line = arch(3., 5.2, true, s.steps(4, 2, 1));
                s.relief(DARK, Vec3::new(x, 0.62, 14.9), Vec2::NEG_Y, &line, 0.06);
            }
        }
        if first {
            for (z, w) in [(19.2, 8.4), (27.4, 8.4), (35.6, 8.4)] {
                s.gable(CLAY_TILE, [0., z, 101., w], h, 3.);
            }
            s.block(STONE, [0., 27.4, 12., 25.], h, h + 4.);
            s.gable(CLAY_TILE, [0., 27.4, 12.6, 25.6], h + 4., 3.);
        } else {
            s.block(ROOF, [0., 27.4, 101., 25.], h, h + 0.6);
            s.turn(STONE, [0., 27.4], &[(4.4, h), (4.4, h + 2.6)]);
            s.dome_on(LEAD, [0., 27.4], h + 2.6, 4.3, 4.4);
        }
        // Arcades round the other three sides.
        for (x, z, l, w) in [
            (-45., -9., 11., 48.),
            (45., -12., 11., 54.),
            (10., -34.4, 80., 10.),
        ] {
            s.block(ROOF, [x, z, l, w], h - 1.2, h - 0.6);
            let long = l.max(w);
            let n = (long / 5.) as usize;
            for i in 0..n {
                let u = long * ((i as f32 + 0.5) / n as f32 - 0.5);
                let wide = long / n as f32;
                let crown = [wide - 1.5, 5.8, h];
                if l > w {
                    s.bay(
                        STONE,
                        Vec2::new(x + u, z + 4.4),
                        0.,
                        crown,
                        [1.5, 1.2],
                        true,
                    );
                } else {
                    let at = Vec2::new(x - x.signum() * 4.9, z + u);
                    s.placed(at, PI * 0.5, |s| {
                        s.bay(STONE, Vec2::ZERO, 0., crown, [1.5, 1.2], true);
                    });
                }
            }
            if l > w {
                s.block(STONE, [x, z - 4.5, l, 1.2], 0., h);
            } else {
                s.block(STONE, [x + x.signum() * 5., z, 1.2, w], 0., h);
            }
        }
        // Two washing fountains under their roofs.
        if !first {
            for x in [-12., 14.] {
                let p = Vec2::new(x, -4.);
                for i in 0..6 {
                    let q = p + radial(i, 6) * 3.2;
                    s.post(STONE_WORN, q, &[(0.25, 0.6), (0.22, 4.)], 6);
                }
                s.turn(
                    LEAD,
                    p.into(),
                    &[(4.2, 4.), (3.4, 4.6), (1.4, 5.8), (0., 6.6)],
                );
                s.turn(WATER, p.into(), &[(2.2, 0.6), (2.2, 1.4)]);
            }
        }
    });
    if !first {
        minaret(s);
    }
}

/// The tower of 1090: five storeys of carved stone under a balcony, 45 m high.
fn minaret(s: &mut Site) {
    let p = Vec2::new(-34., -33.);
    s.with_finish(Finish::Stone, |s| {
        let mut lo = 0.;
        for (i, rise) in [9., 7.2, 7.2, 7.2, 5.8].into_iter().enumerate() {
            let hi = lo + rise;
            s.block(STONE, [p.x, p.y, 5., 5.], lo, hi);
            s.block(PATCH, [p.x, p.y, 5.5, 5.5], hi - 0.7, hi);
            if s.near() && i > 0 {
                for out in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                    // Blind arches, more of them on every floor.
                    let n = [0, 1, 2, 2, 3][i];
                    for k in 0..n {
                        let wide = 3.8 / n as f32;
                        let u = wide * (k as f32 - 0.5 * (n as f32 - 1.));
                        let q = p + out * 2.5 + out.perp() * u;
                        let line = arch(wide - 0.4, rise - 2., true, s.steps(4, 2, 1));
                        s.relief(STONE_WORN, point(q, lo + 0.5), out, &line, 0.14);
                    }
                }
            }
            lo = hi;
        }
        s.block(PATCH, [p.x, p.y, 7.4, 7.4], lo, lo + 0.8);
        for i in 0..8 {
            let q = p + radial(i, 8) * 3.2;
            s.post(TIMBER, q, &[(0.12, lo + 0.8), (0.12, lo + 3.6)], 5);
        }
        s.block(TIMBER, [p.x, p.y, 7., 7.], lo + 3.6, lo + 3.9);
        s.turn(STONE, p.into(), &[(1.7, lo + 0.8), (1.7, lo + 5.6)]);
        s.dome_on(LEAD, p.into(), lo + 5.6, 1.7, 2.);
    });
}
