//! Tōshō-gū at Nikkō, the tomb of the first Tokugawa shogun: every beam carved and painted, up two
//! flights of steps in a cedar wood. `+z` is the way in, from the south; `+x` is east.
use super::*;

const HALF: Vec2 = Vec2::new(66., 104.);
/// The three courts, and where each one's wall stands.
const LOWER: f32 = LOW;
const MIDDLE: f32 = LOW + 4.6;
const UPPER: f32 = LOW + 7.8;
const WALL_1: f32 = 34.;
const WALL_2: f32 = 16.5;
/// The way in runs a little west of the model's middle.
const AXIS: f32 = -4.8;

const GOFUN: Colour = [240, 236, 224];
const BLACK: Colour = [44, 42, 46];
const COPPER: Colour = [92, 104, 98];
/// Black lacquer and gold leaf.
const RICH: Style = Style {
    post: [58, 46, 44],
    wall: [148, 60, 46],
    roof: COPPER,
    laid: Finish::RoofTile,
    gable: GILT,
    trim: GILT,
};
const RED: Style = Style {
    wall: VERMILION,
    post: [150, 52, 40],
    ..RICH
};

pub(super) fn toshogu(s: &mut Site) {
    let ground = [196, 188, 168];
    s.block(
        [112, 112, 78],
        [0., 0., 2. * HALF.x, 2. * HALF.y],
        0.,
        LOWER,
    );
    s.block(ground, [18., 72., 84., 60.], 0., LOWER + 0.06);
    let bank = |s: &mut Site, z: f32, y: f32| {
        let deep = z + HALF.y;
        let at = [0., 0.5 * (z - HALF.y), 2. * HALF.x, deep];
        s.with_finish(Finish::Stone, |s| s.block(GRANITE, at, 0., y - 0.1));
        s.block(ground, at, y - 0.1, y);
    };
    bank(s, WALL_1, MIDDLE);
    bank(s, WALL_2, UPPER);
    for (z, lo, hi, run) in [(WALL_1, LOWER, MIDDLE, 9.), (WALL_2, MIDDLE, UPPER, 6.)] {
        let foot = Vec3::new(AXIS, lo, z + run);
        s.climb(GRANITE, foot, Vec3::new(AXIS, hi, z), 5.4, 0.);
        for v in [-1., 1.] {
            // The fence of stone posts along the edge.
            let (a, b) = (AXIS + v * 3.4, v * HALF.x);
            let at = [0.5 * (a + b), z - 0.4, (b - a).abs(), 0.3];
            s.block(GRANITE, at, hi + 0.8, hi + 1.);
            for i in 0..s.steps(24, 12, 4) {
                let n = s.steps(24, 12, 4) as f32;
                let u = a + (b - a) * (i as f32 + 0.5) / n;
                s.block(GRANITE, [u, z - 0.4, 0.36, 0.36], hi, hi + 1.2);
            }
        }
    }
    lower_court(s);
    middle_court(s);
    yomeimon(s);
    upper_court(s);
    main_hall(s);
    s.cedars(HALF - 4., 330, [24., 36.], |p| {
        let court = if p.y > WALL_1 + 2. {
            (-38. ..63.).contains(&p.x) && p.y < 100. && !(p.x < 6. && p.y > 62.)
        } else if p.y > WALL_2 {
            p.x > -62. && p.x < 34.
        } else {
            p.x > -40. && p.x < 46. && p.y > -62. || p.x < -36. && p.y > 2.
        };
        let edge = (p.y - WALL_1).abs() < 2.5 || (p.y - WALL_2).abs() < 2.5;
        let y = [UPPER, MIDDLE, LOWER][(p.y > WALL_2) as usize + (p.y > WALL_1) as usize];
        (!court && !edge).then_some(y)
    });
}

/// The front gate, three storehouses, and the only plain building here: the horse's.
fn lower_court(s: &mut Site) {
    let lo = LOWER + 0.5;
    s.placed(Vec2::new(53., 96.), 0., |s| {
        s.block(GRANITE, [0., 0., 11., 7.], 0., lo);
        s.posts(RED.post, [0., 0., 7.6, 4.4], [lo, lo + 4.4], [3, 2], 0.5);
        for u in [-2.6, 2.6] {
            s.block(VERMILION, [u, 0., 2.2, 0.3], lo, lo + 4.);
        }
        s.block(RED.wall, [0., 0., 8.4, 5.2], lo + 4.4, lo + 5.4);
        s.irimoya(RED, [0., 0., 7.6, 4.4], lo + 5.4, [2., 3.4]);
    });
    for ([x, z, l, w], bays) in [
        ([20.5, 47.5, 16., 9.], 7),
        ([43., 48.5, 18., 6.4], 9),
        ([59.5, 70., 6.4, 13.], 3),
    ] {
        // The first two stand on their long fronts; the third is turned to face the court.
        let turned = w > l;
        let size = if turned { [w, l] } else { [l, w] };
        s.placed(Vec2::new(x, z), if turned { 0.5 * PI } else { 0. }, |s| {
            let at = [0., 0., size[0], size[1]];
            s.block(GRANITE, [0., 0., size[0] + 2., size[1] + 2.], 0., lo);
            s.posts(RED.post, at, [0., lo + 1.2], [bays, 2], 0.4);
            s.shut_room(RED, at, [lo + 1.2, lo + 5.], bays);
            s.block(
                GILT,
                [0., 0., size[0] + 0.4, size[1] + 0.4],
                lo + 4.5,
                lo + 4.9,
            );
            s.block(
                GOFUN,
                [0., 0., size[0] + 0.5, size[1] + 0.5],
                lo + 5.,
                lo + 5.6,
            );
            s.irimoya(RED, at, lo + 5.6, [1.8, 0.42 * size[1] + 1.4]);
        });
    }
    stable(s);
    // The bronze torii, the water basin and the house for the sutras.
    s.placed(Vec2::new(AXIS, 60.), 0., |s| {
        s.torii([[96, 108, 100]; 2], 5.2, [LOWER, 6.2]);
    });
    s.placed(Vec2::new(-6., 76.), 0., |s| {
        s.block(GRANITE, [0., 0., 2.6, 1.2], 0., LOWER + 1.);
        s.posts(GOFUN, [0., 0., 5.4, 3.6], [0., LOWER + 3.], [3, 1], 0.36);
        s.irimoya(RICH, [0., 0., 5.4, 3.6], LOWER + 3., [1.2, 2.2]);
    });
    let sutras = Vec2::new(-26.5, 47.5);
    let lo = LOWER + 0.7;
    s.block(GRANITE, [sutras.x, sutras.y, 14., 14.], 0., lo);
    s.shut_room(RED, [sutras.x, sutras.y, 10., 10.], [lo, lo + 4.], 3);
    let cover = s.cover(RED);
    s.placed(sutras, 0., |s| {
        let half = Vec2::splat(7.4);
        roof::skirt(&mut s.m, cover, half, lo + 4., Vec2::splat(4.2), lo + 5.4);
        s.m.collide(Vec3::Y * (lo + 4.6), Vec3::new(13., 1.2, 13.));
        s.block(RED.wall, [0., 0., 8., 8.], lo + 5., lo + 6.6);
        s.hosho(RED, Vec2::ZERO, Vec2::splat(6.6), 0., [lo + 6.6, 4.]);
        s.post(
            GILT,
            Vec2::ZERO,
            &[(0.5, lo + 10.4), (0.3, lo + 11.1), (0., lo + 11.8)],
            6,
        );
    });
    for i in 0..s.steps(14, 10, 0) {
        let z = 48. + 3.4 * (i / 2) as f32;
        let x = AXIS + if i % 2 == 0 { -5. } else { 5. };
        s.stone_lantern(Vec2::new(x, z), LOWER, 2.8);
    }
}

/// The sacred horse's stable. The monkeys over its door hear nothing, say nothing, see nothing.
fn stable(s: &mut Site) {
    let bare = Style {
        roof: [104, 94, 80],
        wall: [150, 120, 86],
        post: [128, 98, 68],
        gable: [150, 120, 86],
        trim: [104, 94, 80],
        laid: Finish::Matte,
    };
    let lo = LOWER + 0.4;
    s.block(GRANITE, [20.5, 85., 12., 8.], 0., lo);
    s.shut_room(bare, [20.5, 85., 9.4, 5.], [lo, lo + 3.4], 4);
    s.irimoya(bare, [20.5, 85., 9.4, 5.], lo + 3.4, [1.4, 3.]);
    if !s.near() {
        return;
    }
    for i in 0..3 {
        let x = 19.6 + 0.62 * i as f32;
        let (z, y) = (85. - 2.76, lo + 2.55);
        let fur = [196, 170, 128];
        s.block([96, 128, 92], [x, z + 0.06, 0.6, 0.1], y - 0.1, y + 0.75);
        let body = [(0.17, y), (0.2, y + 0.2), (0.1, y + 0.38)];
        s.post(fur, Vec2::new(x, z - 0.08), &body, 6);
        let head = [(0.1, y + 0.34), (0.15, y + 0.48), (0., y + 0.64)];
        s.post(fur, Vec2::new(x, z - 0.08), &head, 6);
        // Its hands: over its ears, its mouth, its eyes.
        let hands: &[(f32, f32)] = match i {
            0 => &[(-0.15, 0.48), (0.15, 0.48)],
            1 => &[(0., 0.42)],
            _ => &[(-0.06, 0.53), (0.06, 0.53)],
        };
        for &(u, v) in hands {
            s.block(
                [150, 118, 84],
                [x + u, z - 0.22, 0.09, 0.09],
                y + v - 0.04,
                y + v + 0.05,
            );
        }
    }
}

/// The bell and the drum, and the hall of the crying dragon.
fn middle_court(s: &mut Site) {
    for x in [14., -21.5] {
        s.placed(Vec2::new(x, 26.), 0., |s| {
            let lo = MIDDLE + 0.4;
            s.block(GRANITE, [0., 0., 8.6, 8.6], MIDDLE - 0.2, lo);
            s.taper(BLACK, [0., 0., 7., 7.], lo, lo + 4.6, [4.8, 4.8]);
            for y in [1.4, 2.9, 4.4] {
                let w = 7.1 - 0.48 * y;
                s.block(GILT, [0., 0., w, w], lo + y, lo + y + 0.16);
            }
            s.block(VERMILION, [0., 0., 6.4, 6.4], lo + 4.6, lo + 5.);
            s.shut_room(RED, [0., 0., 4.4, 4.4], [lo + 5., lo + 8.], 3);
            s.block(GOFUN, [0., 0., 5.4, 5.4], lo + 8., lo + 8.7);
            s.irimoya(RICH, [0., 0., 4.8, 4.4], lo + 8.7, [1.8, 3.2]);
        });
    }
    // On the west, up on its own bank, is the temple with a dragon on its ceiling that answers
    // when you clap.
    let lo = UPPER + 0.7;
    s.placed(Vec2::new(-48.5, 8.), 0., |s| {
        s.block(GRANITE, [0., 0., 21., 16.], UPPER - 0.2, lo);
        s.shut_room(RED, [0., 0., 17., 12.], [lo, lo + 4.8], 5);
        s.block(GOFUN, [0., 0., 18.6, 13.6], lo + 4.8, lo + 5.6);
        s.irimoya(RED, [0., 0., 17., 12.], lo + 5.6, [2.4, 6.4]);
    });
}

/// Yōmeimon, the gate of sunlight: white posts, five hundred carvings, two storeys and a roof with
/// a bowed gable on every side. One post is upside down, on purpose.
fn yomeimon(s: &mut Site) {
    s.placed(Vec2::new(AXIS, 10.5), 0., |s| {
        let lo = UPPER + 0.4;
        s.block(GRANITE, [0., 0., 9.4, 6.6], UPPER - 0.2, lo);
        for u in [-3.3, -1.2, 1.2, 3.3] {
            for v in [-2., 0., 2.] {
                s.block(GOFUN, [u, v, 0.55, 0.55], lo, lo + 4.);
                s.block(GILT, [u, v, 0.62, 0.62], lo + 3.4, lo + 3.7);
            }
        }
        for u in [-2.25, 2.25] {
            s.block(GOFUN, [u, 0., 2., 0.3], lo, lo + 3.4);
            s.block(GILT, [u, 0.18, 1.3, 0.1], lo + 1., lo + 2.8);
        }
        s.block(GILT, [0., 0., 7.6, 4.9], lo + 3.9, lo + 4.4);
        // Brackets like a crowd, white and gold and blue.
        for (w, y, c) in [
            (0.5, 4.4, GOFUN),
            (1.1, 4.75, [58, 96, 132]),
            (1.7, 5.05, GILT),
        ] {
            s.block(c, [0., 0., 6.9 + w, 4.2 + w], lo + y, lo + y + 0.35);
        }
        let up = lo + 5.4;
        s.block(GILT, [0., 0., 8.4, 5.8], up, up + 0.2);
        for v in [-1., 1.] {
            s.block(BLACK, [0., v * 2.8, 8.2, 0.14], up + 0.7, up + 0.9);
            s.block(BLACK, [v * 4.1, 0., 0.14, 5.6], up + 0.7, up + 0.9);
        }
        s.block(GOFUN, [0., 0., 6.4, 3.8], up + 0.2, up + 2.3);
        for i in 0..s.steps(7, 5, 3) {
            let n = s.steps(7, 5, 3) as f32;
            let u = 6. * ((i as f32 + 0.5) / n - 0.5);
            s.block(GILT, [u, 0., 0.4, 4.], up + 0.5, up + 1.9);
        }
        for (w, y, c) in [(0.6, 2.3, GILT), (1.3, 2.6, [58, 110, 96]), (2., 2.9, GILT)] {
            s.block(c, [0., 0., 6.4 + w, 3.8 + w], up + y, up + y + 0.32);
        }
        let y = up + 3.2;
        s.irimoya(RICH, [0., 0., 6.4, 3.8], y, [2.1, 3.4]);
        let cover = Cover {
            gable: GOFUN,
            ..s.cover(RICH)
        };
        for (turn, off) in [(0.5 * PI, 3.7), (-0.5 * PI, 3.7), (0., 5.), (PI, 5.)] {
            let at = point(Vec2::from_angle(turn) * off, y + 0.1);
            roof::gable(&mut s.m, cover, at, turn, Vec3::new(4., 1.3, 2.4), true);
        }
    });
}

/// A run of the covered ways either side of the gate: gilt birds and flowers in every bay.
fn birds(s: &mut Site, [a, b]: [[f32; 2]; 2]) {
    let (a, b) = (Vec2::from(a), Vec2::from(b));
    let mid = 0.5 * (a + b);
    let lo = UPPER + 0.6;
    let size = (b - a).abs() + 3.6;
    s.block(GRANITE, [mid.x, mid.y, size.x, size.y], UPPER - 0.2, lo);
    s.covered_way(RED, [a, b], 3.4, [lo, 3.4], false);
    let long = a.distance(b);
    s.placed(mid, (b - a).to_angle(), |s| {
        s.block(VERMILION, [0., -1.2, long, 0.2], lo, lo + 3.4);
        let n = (long / 3.4) as usize;
        for i in 0..s.steps(n, n, 0) {
            let u = long * ((i as f32 + 0.5) / n as f32 - 0.5);
            let c = [GILT, [70, 122, 104], [70, 104, 140]][i % 3];
            s.block(c, [u, -1.34, 2.3, 0.14], lo + 1.2, lo + 2.7);
        }
    });
}

/// The dancers' stage, the hall for prayers and the house of the three portable shrines.
fn upper_court(s: &mut Site) {
    birds(s, [[-31.5, 12.], [AXIS - 4.6, 12.]]);
    birds(s, [[AXIS + 4.6, 12.], [39., 12.]]);
    birds(s, [[39.4, 10.], [38.6, -21.]]);
    birds(s, [[-32.4, -34.], [-32.4, 10.]]);
    birds(s, [[36., -21.6], [22., -21.6]]);
    for (at, bays) in [
        ([20., 2.4, 7., 6.], 3),
        ([28., -12., 9., 8.], 3),
        ([-26., 3., 6., 8.], 2),
    ] {
        let [x, z, l, w] = at;
        let lo = UPPER + 1.;
        s.block(GRANITE, [x, z, l + 2., w + 2.], UPPER - 0.2, lo);
        s.shut_room(RED, at, [lo, lo + 3.2], bays);
        s.block(GILT, [x, z, l + 1., w + 1.], lo + 3.2, lo + 3.7);
        s.irimoya(RICH, at, lo + 3.7, [1.8, 3.4]);
    }
}

/// The main hall: a hall to pray in and a hall for the god, joined by a stone-floored room, behind
/// a white gate and a fence you can see through.
fn main_hall(s: &mut Site) {
    let fence = [
        [[AXIS - 3.4, -11.4], [-23., -11.4]],
        [[-23., -11.4], [-23., -56.]],
        [[-23., -56.], [13.4, -56.]],
        [[13.4, -56.], [13.4, -11.4]],
        [[13.4, -11.4], [AXIS + 3.4, -11.4]],
    ];
    for [a, b] in fence.map(|r| r.map(Vec2::from)) {
        s.walling(GRANITE, [a, b], 1., [UPPER - 0.2, UPPER + 0.5]);
        s.walling(VERMILION, [a, b], 0.3, [UPPER + 0.5, UPPER + 1.3]);
        s.walling([70, 122, 104], [a, b], 0.14, [UPPER + 1.3, UPPER + 2.2]);
        s.walling(GILT, [a, b], 0.3, [UPPER + 2.2, UPPER + 2.7]);
        s.walling(COPPER, [a, b], 1.4, [UPPER + 2.7, UPPER + 3.]);
        s.walling(COPPER, [a, b], 0.6, [UPPER + 3., UPPER + 3.3]);
    }
    s.placed(Vec2::new(AXIS, -11.6), 0., |s| {
        let lo = UPPER + 0.5;
        s.block(GRANITE, [0., 0., 5.4, 4.], UPPER - 0.2, lo);
        s.posts(GOFUN, [0., 0., 3.2, 1.8], [lo, lo + 3.2], [1, 1], 0.4);
        for u in [-1.1, 1.1] {
            s.block(GOFUN, [u, 0., 0.9, 0.2], lo, lo + 2.8);
        }
        s.block(GOFUN, [0., 0., 4., 2.6], lo + 3.2, lo + 4.);
        s.irimoya(RICH, [0., 0., 3.2, 1.8], lo + 4., [1.2, 1.7]);
        let cover = Cover {
            gable: GOFUN,
            ..s.cover(RICH)
        };
        for turn in [0.5 * PI, -0.5 * PI] {
            let at = point(Vec2::from_angle(turn) * 1.9, lo + 4.);
            roof::gable(&mut s.m, cover, at, turn, Vec3::new(3., 1.1, 1.5), true);
        }
    });
    let lo = UPPER + 1.3;
    let x = AXIS - 0.4;
    s.block(GRANITE, [x, -36.6, 24., 31.], UPPER - 0.2, UPPER + 0.5);
    s.climb(
        GRANITE,
        Vec3::new(x, UPPER, -19.2),
        Vec3::new(x, lo, -21.8),
        5.,
        0.,
    );
    let hall = [x, -27.4, 20., 9.4];
    s.block(BLACK, [x, -27.4, 22., 11.4], UPPER, lo);
    s.shut_room(RICH, hall, [lo, lo + 4.2], 9);
    s.block(GILT, [x, -27.4, 21.4, 10.8], lo + 4.2, lo + 4.9);
    s.irimoya(RICH, hall, lo + 4.9, [2.2, 5.2]);
    let cover = Cover {
        gable: GILT,
        ..s.cover(RICH)
    };
    // A pointed gable in the front of the roof, and a bowed one over the steps.
    let at = Vec3::new(x, lo + 5.8, -21.8);
    roof::gable(&mut s.m, cover, at, 0.5 * PI, Vec3::new(7., 3., 4.), false);
    let at = Vec3::new(x, lo + 4.4, -18.8);
    roof::gable(
        &mut s.m,
        cover,
        at,
        0.5 * PI,
        Vec3::new(6.4, 1.8, 4.6),
        true,
    );
    for u in [-2.8, 2.8] {
        s.block(GOFUN, [x + u, -19.4, 0.44, 0.44], UPPER, lo + 4.4);
    }
    s.block(RICH.wall, [x, -35.6, 7.6, 7.4], UPPER, lo + 4.);
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(COPPER, [x, -35.6, 10., 9.], lo + 4., lo + 7.4, [0.4, 9.])
    });
    s.block(BLACK, [x, -44.6, 15.6, 11.8], UPPER, lo + 0.6);
    s.shut_room(RICH, [x, -44.6, 13.6, 9.8], [lo + 0.6, lo + 5.2], 5);
    s.block(GILT, [x, -44.6, 15., 11.2], lo + 5.2, lo + 6.);
    s.irimoya(RICH, [x, -44.6, 13.6, 9.8], lo + 6., [2.4, 6.2]);
    for i in 0..s.steps(5, 3, 2) {
        let n = (s.steps(5, 3, 2) - 1) as f32;
        let u = 9. * (i as f32 / n - 0.5);
        // The short logs that lie across a shrine's ridge.
        s.block(GILT, [x + u, -44.6, 0.5, 1.8], lo + 12.5, lo + 12.95);
    }
}
