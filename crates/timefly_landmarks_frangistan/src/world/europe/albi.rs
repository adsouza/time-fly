//! Albi's cathedral, a fortress of brick: one wide hall with tall narrow windows between round
//! towers, no door in its west end, and every inch of the inside painted.
use super::fronts::cross;
use super::*;

const BRICK: Colour = [196, 122, 92];
const DEEP: Colour = [170, 100, 76];
const WHITE: Colour = [226, 216, 196];
const BLUE: Colour = [52, 82, 142];
const ROOF: Colour = [178, 112, 80];

/// Half the hall's width, and half the width over its walls.
const HALL: f32 = 9.5;
const WALL: f32 = 16.6;
const BAY: f32 = 8.;
const WEST: f32 = -38.;
const BAYS: usize = 9;

pub(super) fn cathedral(s: &mut Site) {
    let end = WEST + BAY * BAYS as f32;
    let look = Look {
        stone: tone_gold(s),
        inside: if s.phase == Some("begun") {
            [206, 160, 132]
        } else {
            BLUE
        },
        roof: ROOF,
        pane: [66, 70, 84],
        glass: [[72, 108, 168], [186, 88, 60]],
        pointed: true,
        pictures: true,
    };
    let c = Church {
        look,
        west: WEST,
        bay: BAY,
        bays: BAYS,
        cross: 0.,
        arm: 0.,
        wing: 0.,
        choir: 0,
        nave: HALL,
        side: WALL,
        chevet: WALL,
        arcade: 25.,
        aisle: 33.,
        sill: 29.4,
        wall: 33.,
        vault: 30.6,
        ridge: 39.,
        facets: 5,
        chapel: 0.,
        flying: 0,
        gallery: false,
        outer: None,
    };
    let high = if s.phase == Some("now") { 38. } else { 34. };
    s.with_finish(Finish::Brick, |s| {
        shell(s, &c, end, high);
        tower(s);
    });
    s.with_finish(Finish::Plaster, |s| inside(s, &c, end));
    if s.phase != Some("begun") {
        s.with_finish(Finish::Stone, porch);
    }
}

fn tone_gold(s: &Site) -> Colour {
    if s.phase == Some("begun") {
        [190, 140, 112]
    } else {
        GOLD
    }
}

/// The outer wall with its round towers and slits, straight along the hall and round its end.
fn shell(s: &mut Site, c: &Church, end: f32, high: f32) {
    s.block(
        FLAGS,
        [0.5 * (WEST + end) - 4., 0., end - WEST + 8., 2. * WALL],
        0.,
        LOW,
    );
    let n = c.facets;
    let turn = |i: f32| Vec2::from_angle(PI * (i / n as f32 - 0.5));
    let line: Vec<_> = (0..=n)
        .map(|i| Vec2::new(end, 0.) + turn(i as f32) * WALL)
        .collect();
    s.polygon(FLAGS, &line, 0., LOW);
    for side in [-1., 1.] {
        for i in 0..BAYS {
            let p = Vec2::new(WEST + BAY * (i as f32 + 0.5), side * WALL);
            let door = side > 0. && i == 4;
            wall(s, p, Vec2::new(0., side), BAY, high, door);
            drum(s, p - Vec2::X * 0.5 * BAY + Vec2::Y * side * 0.7, high);
        }
    }
    let flat = (0.5 * PI / n as f32).cos();
    let wide = 2. * WALL * (0.5 * PI / n as f32).sin();
    for i in 0..n {
        let out = turn(i as f32 + 0.5);
        wall(
            s,
            Vec2::new(end, 0.) + out * WALL * flat,
            out,
            wide + 0.4,
            high,
            false,
        );
        drum(s, Vec2::new(end, 0.) + turn(i as f32) * (WALL + 0.7), high);
        let ring = [turn(i as f32), turn(i as f32 + 1.)];
        let at = |v: Vec2, r: f32, y: f32| point(Vec2::new(end, 0.) + v * r, y);
        let roof = [
            at(ring[0], WALL + 1., high),
            at(ring[1], WALL + 1., high),
            at(out, 0., high + 6.),
        ];
        face(s.m.part(ROOF), &roof, Vec3::Y);
        face(
            s.m.part(ROOF),
            &roof.map(|p| p - Vec3::Y * 0.3),
            Vec3::NEG_Y,
        );
        for (r, y) in [(0.7, 1.2), (0.35, 3.4)] {
            let size = Vec3::new(6.5, 2., 6.5);
            s.m.collide(at(out, r * WALL, high + y - 0.6), size);
        }
    }
    drum(s, Vec2::new(end, WALL + 0.7), high);
    s.slopes(ROOF, [[WEST - 2., end]; 2], WALL + 1., [high, high + 6.]);
}

/// One bay of the brick wall, with its one tall window. With a `door` it opens at its foot.
fn wall(s: &mut Site, p: Vec2, out: Vec2, wide: f32, high: f32, door: bool) {
    s.placed(p, facing(out), |s| {
        let foot = if door && s.near() {
            s.bay(
                BRICK,
                Vec2::ZERO,
                0.,
                [3.4, 7., 9.],
                [wide - 3.4, 1.4],
                true,
            );
            9.
        } else {
            0.
        };
        s.block(BRICK, [0., 0., wide, 1.4], foot, high);
        // The wall slopes out at its foot.
        if !door {
            s.taper(DEEP, [0., 0.8, wide, 1.6], 0., 7., [wide, 0.1]);
        }
        for z in [0.7, -0.7] {
            let c = if z > 0. { [66, 70, 84] } else { [72, 108, 168] };
            s.light(
                c,
                Vec3::new(0., 12., z),
                Vec2::Y * z.signum(),
                [1.7, 16.],
                true,
            );
        }
        if s.full() {
            s.rod(
                WHITE,
                Vec3::new(0., 12., 0.85),
                Vec3::new(0., 25.4, 0.85),
                0.09,
            );
        }
    });
}

/// A round tower half sunk in the wall.
fn drum(s: &mut Site, p: Vec2, high: f32) {
    let line = [(2.3, 0.), (1.8, 7.), (1.7, high + 1.2)];
    s.post(BRICK, p, &line, s.steps(12, 8, 5));
}

/// The keep-like tower at the west end: four round corners that climb with it in steps.
fn tower(s: &mut Site) {
    let p = Vec2::new(WEST - 7.5, 0.);
    let steps: &[[f32; 3]] = match s.phase {
        Some("begun") => &[[7.8, 0., 26.]],
        _ => &[
            [7.8, 0., 44.],
            [6.6, 44., 57.],
            [5.2, 57., 67.],
            [3.8, 67., 77.],
        ],
    };
    for (k, &[half, lo, hi]) in steps.iter().enumerate() {
        if k < 2 {
            s.block(BRICK, [p.x, p.y, 2. * half, 2. * half], lo, hi);
        } else {
            s.post(BRICK, p, &[(1.1 * half, lo), (1.1 * half, hi)], 8);
        }
        s.block(
            WHITE,
            [p.x, p.y, 2. * half + 0.5, 2. * half + 0.5],
            hi - 0.4,
            hi + 0.2,
        );
        for (i, t) in [-1., 1.]
            .into_iter()
            .flat_map(|i| [-1., 1.].map(|t| (i, t)))
        {
            if k < 2 {
                let q = p + Vec2::new(i, t) * half;
                let r = if k == 0 { 2.6 } else { 1.8 };
                s.post(
                    BRICK,
                    q,
                    &[(r + 0.3, lo), (r, lo + 6.), (r, hi + 1.5)],
                    s.steps(12, 8, 5),
                );
            }
        }
        let tall = hi - lo;
        if k > 0 {
            s.louvres(
                p,
                half * if k > 1 { 1.02 } else { 1. },
                [2., 0.34 * half, lo + 0.2 * tall, 0.6 * tall],
                true,
            );
        } else {
            for y in [12., 24., 34.] {
                if y + 6. < hi {
                    s.light(
                        DARK,
                        Vec3::new(p.x - half, y, 0.),
                        Vec2::NEG_X,
                        [1., 5.],
                        true,
                    );
                }
            }
        }
    }
    s.block(BRICK, [WEST - 0.5, 0., 1.6, 2. * WALL], 0., 34.);
}

/// The painted hall: chapels between the walls that carry the vault, the lace of the screen across
/// it, and the Last Judgement on the west wall.
fn inside(s: &mut Site, c: &Church, end: f32) {
    if !s.near() {
        return;
    }
    let bare = s.phase == Some("begun");
    for side in [-1., 1.] {
        for i in 0..=BAYS {
            let x = WEST + BAY * i as f32;
            let tint = if bare { [206, 160, 132] } else { [150, 84, 66] };
            s.block(
                tint,
                [x, side * 0.5 * (HALL + WALL), 1.2, WALL - HALL],
                LOW,
                31.,
            );
            if i < BAYS {
                c.arcade(
                    s,
                    Vec2::new(x + 0.5 * BAY, side * HALL),
                    Vec2::Y * side,
                    BAY,
                );
                if i != 4 || side < 0. {
                    // A gallery across each chapel.
                    let at = [x + 0.5 * BAY, side * 0.5 * (HALL + WALL), BAY, WALL - HALL];
                    s.block(tint, at, 11., 11.6);
                }
            }
        }
        s.block(
            c.look.inside,
            [
                0.5 * (WEST + end),
                side * 0.5 * (HALL + WALL),
                end - WEST,
                WALL - HALL,
            ],
            31.,
            31.6,
        );
    }
    c.vault(s, [WEST, end], BAYS, HALL);
    let n = c.facets;
    for i in 0..n {
        let turn = |i: f32| Vec2::from_angle(PI * (i / n as f32 - 0.5));
        let flat = (0.5 * PI / n as f32).cos();
        let out = turn(i as f32 + 0.5);
        let p = Vec2::new(end, 0.) + out * HALL * flat;
        c.arcade(s, p, out, 2. * HALL * (0.5 * PI / n as f32).sin() + 0.3);
        c.ring_roofs(s, Vec2::new(end, 0.), [turn(i as f32), turn(i as f32 + 1.)]);
    }
    if bare {
        return;
    }
    // Stars and scrolls of gold on the blue.
    for i in 0..s.steps(60, 20, 0) {
        let x = WEST + (end - WEST) * spread(i * 7 + 1);
        let z = HALL * (1.5 * spread(i * 13 + 5) - 0.75);
        let at = Vec3::new(x, c.crown(z) - 0.16, z);
        let r = 0.35;
        let quad = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z].map(|d| at + d * r);
        face(s.m.part(GOLD), &quad, Vec3::NEG_Y);
    }
    judgement(s);
    screen(s);
}

/// The Last Judgement: the saved in white in rows over the damned in fire.
fn judgement(s: &mut Site) {
    let x = WEST + 0.34;
    let mut patch = |c: Colour, [z, y]: [f32; 2], [w, h]: [f32; 2], d: f32| {
        s.light(c, Vec3::new(x + d, y, z), Vec2::X, [w, h], false);
    };
    patch([96, 128, 168], [-5.6, 9.], [7., 14.], 0.);
    patch([96, 128, 168], [5.6, 9.], [7., 14.], 0.);
    patch([92, 54, 44], [-5.6, 1.4], [7., 7.4], 0.);
    patch([92, 54, 44], [5.6, 1.4], [7., 7.4], 0.);
    const ROBES: [Colour; 4] = [
        [236, 228, 210],
        [196, 92, 60],
        [214, 176, 96],
        [112, 140, 104],
    ];
    for side in [-1., 1.] {
        for row in 0..4 {
            for k in 0..7 {
                let z = side * (2.7 + 0.95 * k as f32);
                let y = 9.2 + 2.6 * row as f32;
                let robe = ROBES[(row * 3 + k) % 4];
                patch(robe, [z, y], [0.66, 1.7], 0.06);
                patch([226, 186, 150], [z, y + 1.6], [0.4, 0.46], 0.08);
            }
        }
        for k in 0..9 {
            let z = side * (2.8 + 0.72 * k as f32);
            let y = 1.8 + 3.8 * spread(k * 5 + side as usize);
            patch([214, 160, 124], [z, y], [0.5, 1.5], 0.06);
            patch([222, 104, 44], [z + 0.3, y - 0.3], [0.42, 1.1], 0.07);
        }
    }
}

/// The white stone screen across the hall, all points and holes.
fn screen(s: &mut Site) {
    let x = WEST + 4. * BAY + 5.;
    for i in 0..s.steps(9, 5, 0) {
        let n = s.steps(9, 5, 1);
        let z = 2. * (HALL - 1.4) * ((i as f32 + 0.5) / n as f32 - 0.5);
        if z.abs() > 1.4 {
            s.block(WHITE, [x, z, 1., 1.3], LOW, 6.2);
        }
        s.steep(WHITE, Vec2::new(x, z), [0.5, 7.4, 10.6 - 0.2 * z.abs()], 4);
    }
    s.block(WHITE, [x, 0., 1.2, 2. * HALL - 2.6], 6.2, 7.5);
}

/// The white porch over the south door and the stairs up to it.
fn porch(s: &mut Site) {
    let x = WEST + 4.5 * BAY;
    let z = WALL + 5.;
    for (i, k) in [-1., 1.]
        .into_iter()
        .flat_map(|i| [-1., 1.].map(|k| (i, k)))
    {
        let p = Vec2::new(x + 3.6 * i, z + 3.4 * k);
        s.block(WHITE, [p.x, p.y, 1.5, 1.5], 0., 12.);
        s.steep(WHITE, p, [0.9, 12., 18.], 4);
    }
    for (out, half, long) in [
        (Vec2::X, 3.6, 6.8),
        (Vec2::NEG_X, 3.6, 6.8),
        (Vec2::Y, 3.4, 7.2),
        (Vec2::NEG_Y, 3.4, 7.2),
    ] {
        s.placed(Vec2::new(x, z) + out * half, facing(out), |s| {
            s.bay(
                WHITE,
                Vec2::ZERO,
                LOW,
                [long - 1.6, 9.4, 11.4],
                [1.6, 0.6],
                true,
            );
            for i in 0..s.steps(5, 3, 0) {
                let u = 0.18 * long * (i as f32 - 2.);
                s.steep(
                    WHITE,
                    Vec2::new(u, 0.),
                    [0.3, 11.4, 14.2 - 0.3 * (i as f32 - 2.).abs()],
                    4,
                );
            }
        });
    }
    s.block(FLAGS, [x, z, 9., 9.2], 0., LOW);
    s.climb(
        FLAGS,
        Vec3::new(x + 4.5, 0., z),
        Vec3::new(x + 7.5, LOW, z),
        6.,
        0.,
    );
    cross(s, Vec2::new(x, z + 3.4), 14.2, 1.);
}
