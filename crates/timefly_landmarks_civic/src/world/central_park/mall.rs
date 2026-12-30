//! The Mall: the park's one straight walk, between its rows of elms
//! ([`timefly_core::landmarks::park_mall`]) and past its poets, up to the concert ground, where a
//! painted bandstand stood until the Naumburg Bandshell took its place.
//!
//! `+x` runs up the walk toward Bethesda Terrace and `+z` toward Fifth Avenue.
use super::*;

const HEXES: Colour = [148, 142, 134];
const CONCERT: Colour = [160, 150, 136];
const SLATS: Colour = [74, 88, 66];
const IRON: Colour = [48, 56, 50];
const BRONZE: Colour = [84, 82, 66];
const OLD_BRONZE: Colour = [86, 112, 98];
const PEDESTAL: Colour = [168, 160, 152];
const LIMESTONE: Colour = [206, 200, 186];
const SOOTY: Colour = [150, 144, 132];

/// How far the walk's frame, laid out from Bethesda's fountain, is from the landmark's own.
const MIDDLE: [f32; 2] = [317., 0.];
/// The walk: from its foot to the concert ground, and its two edges.
const WALK: [f32; 2] = [-500., -230.];
const EDGES: [f32; 2] = [-6.7, 5.8];

pub(super) fn mall(s: &mut Site) {
    about(s, MIDDLE, |s| {
        walk(s);
        poets(s);
        if s.phase.is_some_and(|p| p.starts_with("bandstand")) {
            bandstand(s, Vec2::new(-179., -9.));
        }
        if s.phase == Some("pioneers") {
            // Between the monuments, and from the last of them up to the concert ground.
            stalls::line(s, EDGES, &[[-465., -438.], [-405., -234.]]);
        }
    });
}

fn walk(s: &mut Site) {
    // Over the park's own paths, which come in from the sides.
    let top = GROUND + 0.2;
    let [z0, z1] = EDGES;
    let mid = 0.5 * (z0 + z1);
    s.with_finish(Finish::Asphalt, |s| {
        s.block(
            HEXES,
            [0.5 * (WALK[0] + WALK[1]), mid, WALK[1] - WALK[0], z1 - z0],
            0.,
            top,
        );
        // The round place at the foot of the walk, about the bed of flowers.
        s.ring(HEXES, Vec2::new(-516., mid), [10.5, 17.], 0., top);
        let ground = [
            [-230.4, -20.6],
            [-192.8, -20.7],
            [-192.7, -31.3],
            [-163.4, -31.],
            [-163.5, -20.2],
            [-132.6, -20.],
            [-131., 31.9],
            [-230.5, 31.9],
        ];
        s.polygon(CONCERT, &ground.map(Vec2::from), 0., top);
    });
    let bed = [
        (9.5, GROUND + 0.22),
        (6., GROUND + 0.42),
        (0., GROUND + 0.55),
    ];
    s.turn([112, 128, 70], [-516., mid], &bed);
    if !s.near() {
        return;
    }
    // One long bench down each side, broken where a path comes in, and lamps behind it.
    let n = 21;
    for (z, out) in [(z0 - 0.9, 1.), (z1 + 0.9, -1.)] {
        for x in bays(WALK[1] - WALK[0], n).map(|u| u + 0.5 * (WALK[0] + WALK[1])) {
            let long = 11.2;
            s.block(SLATS, [x, z, long, 0.5], GROUND + 0.4, GROUND + 0.48);
            s.block(
                SLATS,
                [x, z - out * 0.27, long, 0.08],
                GROUND + 0.5,
                GROUND + 0.95,
            );
            if s.full() {
                for k in bays(long - 0.2, 5) {
                    s.block(IRON, [x + k, z, 0.08, 0.5], GROUND, GROUND + 0.62);
                }
            }
        }
        for x in (0..11).map(|i| WALK[0] + 6. + 25.8 * i as f32) {
            lamp(s, Vec2::new(x, z - out * 1.1));
        }
    }
}

/// One of the park's cast-iron lamps, a glass bud on a slim post.
pub(super) fn lamp(s: &mut Site, at: Vec2) {
    let y = GROUND;
    let post = [
        (0.2, y),
        (0.16, y + 0.7),
        (0.06, y + 0.9),
        (0.05, y + 3.2),
        (0.12, y + 3.35),
    ];
    s.roundel(IRON, at.into(), &post);
    let bud = [
        (0.1, y + 3.35),
        (0.24, y + 3.7),
        (0.2, y + 4.),
        (0.05, y + 4.2),
        (0., y + 4.35),
    ];
    s.roundel([232, 226, 200], at.into(), &bud);
}

/// Who stands or sits along the Literary Walk, and since which phase.
fn poets(s: &mut Site) {
    let phase = s.phase.unwrap_or("bandstand");
    let since = |first: &str| {
        let order = [
            "bandstand",
            "bandstand-poets",
            "bandstand-columbus",
            "poets",
            "pioneers",
        ];
        let at = |p: &str| order.iter().position(|o| *o == p);
        at(phase) >= at(first)
    };
    let down = Vec2::NEG_X;
    if since("bandstand-poets") {
        // Shakespeare looks up the walk; Burns and Scott look across it at each other.
        let shakespeare = Vec2::new(-516.7, -18.8 + 35.9);
        plinth(s, shakespeare, [1.9, 2.5]);
        s.standing(BRONZE, shakespeare, Vec2::new(0.6, -0.8), GROUND + 2.5, 2.6);
        for (at, way) in [([-481.4, 8.9], Vec2::NEG_Y), ([-481.2, -11.], Vec2::Y)] {
            let at = Vec2::from(at);
            plinth(s, at, [2.3, 1.7]);
            s.block(
                BRONZE,
                [at.x, at.y - 0.3 * way.y, 1.7, 1.2],
                GROUND + 1.7,
                GROUND + 2.3,
            );
            s.seated(BRONZE, at, way, GROUND + 2.2, 2.);
        }
        let halleck = Vec2::new(-420.7, 9.);
        plinth(s, halleck, [2.2, 1.9]);
        s.block(
            BRONZE,
            [halleck.x, halleck.y + 0.35, 1.2, 0.9],
            GROUND + 1.9,
            GROUND + 2.4,
        );
        s.seated(BRONZE, halleck, Vec2::NEG_Y, GROUND + 2.3, 1.9);
        // Beethoven's bust on its tall shaft, across from the music, and the Indian Hunter.
        let bust = Vec2::new(-178.7, -36.);
        s.with_finish(Finish::Stone, |s| {
            s.block(PEDESTAL, [bust.x, bust.y, 2., 2.], 0., GROUND + 0.6);
            s.taper(
                PEDESTAL,
                [bust.x, bust.y, 1.3, 1.3],
                GROUND + 0.6,
                GROUND + 3.3,
                [1.05, 1.05],
            );
        });
        let y = GROUND + 3.3;
        s.roundel(
            OLD_BRONZE,
            bust.into(),
            &[
                (0.34, y),
                (0.62, y + 0.35),
                (0.28, y + 0.7),
                (0.4, y + 1.),
                (0.38, y + 1.3),
                (0., y + 1.5),
            ],
        );
        s.standing(
            OLD_BRONZE,
            bust + Vec2::new(0., 1.2),
            Vec2::Y,
            GROUND + 0.6,
            1.7,
        );
    }
    if since("bandstand-columbus") {
        let columbus = Vec2::new(-516.7, -18.8);
        plinth(s, columbus, [1.8, 2.3]);
        s.standing(BRONZE, columbus, Vec2::new(0.6, 0.8), GROUND + 2.3, 2.4);
        let staff = [
            Vec3::new(columbus.x + 0.7, GROUND + 2.3, columbus.y - 0.3),
            Vec3::Y * 3.3,
        ];
        s.beam(BRONZE, staff[0], staff[0] + staff[1], 0.05);
    }
    if since("pioneers") {
        // Sojourner Truth and Elizabeth Cady Stanton at their table, and Susan B. Anthony behind it.
        let at = Vec2::new(-421.7, -13.);
        plinth(s, at, [3.4, 0.9]);
        let y = GROUND + 0.9;
        s.block(BRONZE, [at.x, at.y + 0.2, 0.9, 0.7], y + 0.95, y + 1.05);
        s.block(BRONZE, [at.x, at.y + 0.2, 0.2, 0.2], y, y + 0.95);
        s.seated(BRONZE, at + Vec2::new(-1., 0.1), Vec2::X, y + 0.35, 1.75);
        s.seated(BRONZE, at + Vec2::new(1., 0.1), down, y + 0.35, 1.75);
        s.standing(BRONZE, at + Vec2::new(0., -0.65), Vec2::Y, y, 2.35);
        for x in [-1.1, 1.1] {
            s.block(BRONZE, [at.x + x, at.y, 0.7, 0.8], y, y + 0.5);
        }
    }
}

/// A granite pedestal `wide` and `high`.
fn plinth(s: &mut Site, at: Vec2, [wide, high]: [f32; 2]) {
    let [x, z] = at.into();
    let y = GROUND;
    s.with_finish(Finish::Stone, |s| {
        s.block(PEDESTAL, [x, z, wide + 1., wide + 1.], 0., y + 0.25);
        s.block(PEDESTAL, [x, z, wide + 0.4, wide + 0.4], y + 0.25, y + 0.55);
        s.taper(
            PEDESTAL,
            [x, z, wide, wide],
            y + 0.55,
            y + high - 0.2,
            [0.86 * wide; 2],
        );
        s.block(PEDESTAL, [x, z, wide, wide], y + high - 0.2, y + high);
    });
}

/// Jacob Wrey Mould's bandstand of 1862: eight slim iron columns under a painted roof like a bell.
fn bandstand(s: &mut Site, at: Vec2) {
    const RED: Colour = [164, 58, 46];
    const CREAM: Colour = [226, 206, 158];
    const BLUE: Colour = [58, 92, 134];
    const GOLD: Colour = [212, 168, 72];
    let y = GROUND;
    let p: [f32; 2] = at.into();
    s.placed(at, PI / 8., |s| {
        let eight = |r: f32| (0..8).map(|k| radial(k, 8) * r).collect::<Vec<_>>();
        s.with_finish(Finish::Timber, |s| {
            s.polygon(CREAM, &eight(4.8), 0., y + 1.4)
        });
        s.polygon(RED, &eight(5.), y + 1.4, y + 1.55);
        s.polygon(BLUE, &eight(5.1), y + 5.9, y + 6.4);
        s.polygon(GOLD, &eight(5.35), y + 6.4, y + 6.55);
        for k in 0..8 {
            let a = 4.6 * radial(k, 8);
            let b = 4.6 * radial(k + 1, 8);
            s.beam(RED, point(a, y + 1.5), point(a, y + 5.9), 0.13);
            if s.near() && k != 1 {
                s.strip(CREAM, [a, b], [y + 2.35, y + 2.47], 0.12);
                s.strip(BLUE, [a, b], [y + 1.7, y + 1.8], 0.1);
            }
            if s.full() {
                // Brackets from each column to the next.
                for (from, to) in [(a, b), (b, a)] {
                    let foot = point(from, y + 4.9);
                    let head = point(from.lerp(to, 0.36), y + 5.9);
                    s.rod(GOLD, foot, head, 0.07);
                }
            }
        }
    });
    let roof = [
        (5.4, y + 6.55),
        (4.6, y + 6.9),
        (3.4, y + 7.5),
        (2.5, y + 8.4),
        (1.9, y + 9.2),
        (1.1, y + 9.8),
        (0.5, y + 10.1),
        (0.35, y + 10.6),
        (0.6, y + 10.9),
        (0., y + 11.5),
    ];
    s.with_finish(Finish::PaintedSteel, |s| s.turn(RED, p, &roof));
    s.turn(
        GOLD,
        p,
        &[(2.62, y + 8.3), (2.62, y + 8.45), (2.4, y + 8.5)],
    );
    s.beam(GOLD, point(at, y + 11.4), point(at, y + 12.6), 0.06);
}

/// The Naumburg Bandshell of 1923: a half dome with coffers over a round back wall, in limestone.
/// It looks down `-z`, over the concert ground.
pub(super) fn bandshell(s: &mut Site) {
    let stone = if s.phase == Some("neglected") {
        SOOTY
    } else {
        LIMESTONE
    };
    let shade = stone.map(|v| (f32::from(v) * 0.78) as u8);
    // The middle of the half round, on the line of its front.
    let front = -3.6;
    let y = GROUND;
    let (floor, spring) = (y + 1.2, y + 7.1);
    let (inner, outer) = (5.4, 6.5);
    let rise = 6.;
    s.with_finish(Finish::Stone, |s| {
        s.block(stone, [0., front + 0.5, 17., 3.4], 0., floor - 0.4);
        s.block(stone, [0., front + 1.2, 16.4, 3.4], 0., floor);
        let n = s.steps(16, 10, 6);
        let half: Vec<Vec2> = (0..=n)
            .map(|i| {
                Vec2::new(0., front + 1.4) + Vec2::from_angle(PI * i as f32 / n as f32) * outer
            })
            .collect();
        s.polygon(stone, &half, 0., floor);
        s.arc(
            stone,
            Vec2::new(0., front + 1.4),
            [inner, outer - inner],
            [0., PI],
            n,
            [floor, spring],
        );
        s.arc(
            shade,
            Vec2::new(0., front + 1.4),
            [inner - 0.18, 0.2],
            [0., PI],
            n,
            [spring - 0.4, spring],
        );
    });
    let rows = s.steps(10, 6, 4);
    for (r, up) in [(inner, rise), (outer, rise + 0.7)] {
        // A quarter ball: `u` from the springing to the crown, `v` round the back.
        s.shell(stone, rows, 2 * rows, |u, v| {
            let (a, b) = (0.5 * PI * u, PI * v);
            Vec3::new(
                r * a.cos() * b.cos(),
                spring + up * a.sin(),
                front + 1.4 + r * a.cos() * b.sin(),
            )
        });
    }
    // The arch over its front.
    let line = s.steps(18, 10, 6);
    let bow = |i: usize, r: f32, up: f32, z: f32| {
        let a = PI * i as f32 / line as f32;
        Vec3::new(r * a.cos(), spring + up * a.sin(), z)
    };
    let (near, far) = (front - 0.2, front + 1.5);
    for i in 0..line {
        for (r, up, out) in [(inner, rise, -1.), (outer + 0.15, rise + 0.85, 1.)] {
            let quad = [
                bow(i, r, up, near),
                bow(i + 1, r, up, near),
                bow(i + 1, r, up, far),
                bow(i, r, up, far),
            ];
            let away = 0.5 * (quad[0] + quad[1]) - Vec3::new(0., spring, near);
            face(s.m.part(stone), &quad, out * away);
        }
        let quad = [
            bow(i, inner, rise, near),
            bow(i + 1, inner, rise, near),
            bow(i + 1, outer + 0.15, rise + 0.85, near),
            bow(i, outer + 0.15, rise + 0.85, near),
        ];
        face(s.m.part(stone), &quad, Vec3::NEG_Z);
        s.m.collide(
            0.25 * quad.iter().sum::<Vec3>() + 0.8 * Vec3::Z,
            Vec3::new(1.6, 1.4, 1.6),
        );
    }
    if s.near() {
        // Coffers, in four rings that shrink toward the crown.
        for (row, n) in [(0.16_f32, 9), (0.36, 9), (0.55, 7), (0.72, 5)] {
            let a = 0.5 * PI * row;
            for v in (0..n).map(|k| (k as f32 + 0.5) / n as f32) {
                let b = PI * v;
                let at = |a: f32, b: f32| {
                    let r = inner - 0.05;
                    Vec3::new(
                        r * a.cos() * b.cos(),
                        spring + (rise - 0.05) * a.sin(),
                        front + 1.4 + r * a.cos() * b.sin(),
                    )
                };
                let (da, db) = (0.105, 0.36 * PI / n as f32);
                let ring: Vec<Vec3> = (0..8)
                    .map(|k| radial(k, 8))
                    .map(|d| at(a + da * d.y, b + db * d.x))
                    .collect();
                let mid = at(a, b);
                let inward = Vec3::new(0., spring, front + 1.4) - mid;
                face(s.m.part(shade), &ring, inward);
            }
        }
    }
    // A pair of columns between piers on either side, with an urn over each.
    s.with_finish(Finish::Stone, |s| {
        for side in [-1., 1.] {
            let x = side * 7.3;
            s.block(stone, [x, front + 1.3, 1.9, 2.4], 0., spring - 0.5);
            s.block(stone, [x, front + 0.2, 2.4, 1.3], 0., floor + 0.3);
            for u in [-0.62, 0.62] {
                s.smooth_column(
                    stone,
                    Vec2::new(x + u, front - 0.05),
                    floor + 0.3,
                    [0.34, spring - floor - 1.],
                );
            }
            s.block(stone, [x, front + 0.9, 2.5, 3.], spring - 0.75, spring);
            s.block(stone, [x, front + 0.9, 2.8, 3.3], spring, spring + 0.3);
            s.block(stone, [x, front + 1., 1.7, 2.], spring + 0.3, spring + 0.9);
            let u = spring + 0.9;
            s.roundel(
                stone,
                [x, front + 0.8],
                &[
                    (0.3, u),
                    (0.16, u + 0.25),
                    (0.5, u + 0.7),
                    (0.3, u + 1.1),
                    (0., u + 1.45),
                ],
            );
        }
    });
    let door = Wall::new([0., front + 1.4 + inner - 0.12], [0., -1.], s.lod);
    door.pane(
        s.m.part([86, 74, 58]),
        Opening::new(0., 1.2, floor, floor + 2.4, Head::Flat),
        0.05,
    );
    if s.near() {
        for i in 0..5 {
            let z = front - 1.3 - 0.35 * i as f32;
            s.block(stone, [0., z, 6., 0.4], 0., floor - 0.4 - 0.16 * i as f32);
        }
    }
}
