//! Hohensalzburg, the archbishops' fortress on the hill over Salzburg. `+x` is east and `+z` south; the town
//! and its cathedral lie north. The hill comes from the game's ground.
use super::*;

const WALL: Colour = [226, 218, 202];
const OLD: Colour = [186, 174, 152];
const ROOF: Colour = [112, 104, 98];
const ROCK: Colour = [140, 130, 112];

const RING: [Vec2; 13] = [
    Vec2::new(-46., -18.),
    Vec2::new(-20., -26.),
    Vec2::new(28., -30.),
    Vec2::new(56., -26.),
    Vec2::new(78., -30.),
    Vec2::new(104., -36.),
    Vec2::new(118., -24.),
    Vec2::new(116., 8.),
    Vec2::new(94., 26.),
    Vec2::new(62., 54.),
    Vec2::new(16., 62.),
    Vec2::new(-32., 50.),
    Vec2::new(-56., 14.),
];

pub(super) fn fortress(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let first = phase == "first";
    s.polygon([158, 150, 132], &RING, 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        for i in 0..RING.len() {
            let [a, b] = [RING[i], RING[(i + 1) % RING.len()]];
            s.strip(ROCK, [a, b], [-14., 0.8], 3.);
            s.strip(
                if first { OLD } else { WALL },
                [a, b],
                [0., if first { 5. } else { 8.5 }],
                1.8,
            );
            if !first && s.near() {
                let out = -(b - a).normalize().perp();
                let n = (a.distance(b) / 7.) as usize;
                for k in 0..n {
                    let p = a.lerp(b, (k as f32 + 0.5) / n as f32) + out * 0.92;
                    s.square_pane(DARK, point(p, 5.6), out, [0.8, 1.]);
                }
            }
        }
    });
    if first {
        s.with_finish(Finish::Stone, |s| {
            house(s, [4., 0., 34., 18.], [10., 15.], OLD, 0.);
            tower(s, [OLD, OAK], Vec2::new(-24., 4.), 5., [16., 21.]);
            house(s, [70., -14., 16., 8.], [6., 10.], OLD, 0.);
        });
        return;
    }
    s.with_finish(Finish::Plaster, |s| {
        high_block(s);
        yards(s);
        if phase == "now" {
            bastions(s);
        }
    });
    tree(s, Vec2::new(66., 6.), 14., 1);
}

fn house(s: &mut Site, plan: [f32; 4], [eaves, ridge]: [f32; 2], wall: Colour, yaw: f32) {
    let [x, z, l, w] = plan;
    let rows: Vec<[f32; 2]> = (0..((eaves / 4.) as usize).max(1))
        .map(|i| [1.6 + 3.9 * i as f32, 1.6])
        .collect();
    s.placed(Vec2::new(x, z), yaw, |s| {
        Range {
            walls: Walls {
                wall,
                trim: WALL,
                roof: ROOF,
                pane: PANE,
            },
            plan: [0., 0., l, w],
            foot: 0.,
            eaves,
            ridge,
            top: Top::Hip,
            rows: &rows,
            wide: 1.,
            bay: 4.4,
            arched: false,
            dormers: false,
            chimneys: 2,
        }
        .build(s);
    });
}

/// The High Block, where the archbishops lived: five floors, and a little turret at each corner.
fn high_block(s: &mut Site) {
    house(s, [5., 0., 38., 34.], [24., 31.], WALL, 0.);
    for (x, z) in [(-14., -17.), (24., -17.), (24., 17.), (-14., 17.)] {
        let p = Vec2::new(x, z);
        s.post(
            WALL,
            p,
            &[(2.4, 14.), (3., 16.), (3., 28.)],
            s.steps(12, 8, 6),
        );
        s.steep(ROOF, p, [3.5, 28., 35.], 8);
    }
    // The bell tower and the Reck tower, from whose top the watch looked west.
    tower(s, [WALL, ROOF], Vec2::new(-25., -14.), 4.8, [27., 33.]);
    s.louvres(Vec2::new(-25., -14.), 4.8, [2., 1.2, 21., 3.], false);
    let p = Vec2::new(-48., 8.);
    s.block(WALL, [p.x, p.y, 9., 10.], 0., 24.);
    s.block(OLD, [p.x, p.y, 9.8, 10.8], 22.4, 23.6);
    for (a, b) in [
        ((-4.6, -5.1), (4.6, -5.1)),
        ((4.6, -5.1), (4.6, 5.1)),
        ((4.6, 5.1), (-4.6, 5.1)),
        ((-4.6, 5.1), (-4.6, -5.1)),
    ] {
        s.merlons(
            WALL,
            [p + Vec2::from(a), p + Vec2::from(b)],
            24.,
            2.4,
            [1.2, 1.4, 0.7],
        );
    }
}

fn yards(s: &mut Site) {
    for (plan, top, yaw) in [
        ([-40., 26., 34., 11.], [9., 14.], 1.15),
        ([-6., 47., 34., 8.], [10., 14.], 0.1),
        ([40., 44., 36., 12.], [10., 15.], -0.28),
        ([40., 9., 9., 22.], [11., 15.], 0.),
        ([78., 33., 30., 13.], [12., 18.], -0.62),
        ([102., 3., 34., 13.], [12., 18.], -0.5),
        ([90., -27., 24., 9.], [9., 13.], 0.08),
    ] {
        house(s, plan, top, WALL, yaw);
    }
    for (x, z, half, top) in [
        (41., 27., 4.4, 19.),
        (15., 57., 4.6, 17.),
        (95., 23., 3.8, 17.),
        (54., -22., 3.6, 16.),
        (106., -33., 4., 18.),
    ] {
        tower(
            s,
            [WALL, ROOF],
            Vec2::new(x, z),
            half,
            [top, top + 1.6 * half],
        );
    }
    // St George's church in the yard, where Archbishop Leonhard kneels in red marble on the wall.
    s.block(WALL, [70., -17., 17., 8.4], 0., 10.);
    s.ridged(ROOF, [70., -17., 17.8, 9.2], 10., 6.);
    s.block([168, 84, 74], [70., -12.72, 3., 0.4], 2., 5.6);
    for u in [-5.6, 5.6] {
        let at = Vec3::new(70. + u, 3., -12.75);
        s.light(PANE, at, Vec2::Y, [1.4, 4.4], true);
    }
    cross(s, Vec2::new(62.6, -17.), 16., 1.8);
}

/// The thick outworks: one over the town in the north, and one in the south-west.
fn bastions(s: &mut Site) {
    let north = [
        Vec2::new(24., -28.),
        Vec2::new(42., -50.),
        Vec2::new(64., -48.),
        Vec2::new(74., -30.),
    ];
    let south = [
        Vec2::new(-34., 48.),
        Vec2::new(-46., 78.),
        Vec2::new(-14., 82.),
        Vec2::new(12., 60.),
    ];
    for line in [north, south] {
        s.polygon(OLD, &line, -16., 6.);
        s.polygon([128, 142, 92], &line, 5.9, 6.1);
        for i in 0..3 {
            s.strip(WALL, [line[i], line[i + 1]], [5., 7.4], 1.2);
        }
    }
    for p in [Vec2::new(64., -48.), Vec2::new(-46., 78.)] {
        s.post(WALL, p, &[(0.9, 3.), (1.7, 5.), (1.7, 9.4)], 8);
        s.steep(ROOF, p, [2.1, 9.4, 12.6], 8);
    }
}
