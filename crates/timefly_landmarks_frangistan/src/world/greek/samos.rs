//! Hera's temples on Samos: the great one of about 560 BC, which stood for ten years or so, and
//! the greater one that followed it and was never finished.
use super::*;

/// The first temple. Its second ring of columns stands inside the first.
const FIRST: Temple = Temple {
    floor: [102., 52.],
    columns: [21, 9],
    radius: 0.72,
    height: 14.2,
    order: Order::Ionic,
    steps: (1, 0.7),
    walls: ([-39., 41.], 12.6, 1.6),
    porches: [0., 17.],
    entablature: 2.2,
    rise: 5.6,
    tile: CLAY_TILE,
};

/// The second temple's floor: its outer ring is 24 columns by 9.
const FLOOR: [f32; 2] = [108.6, 55.2];
const GREAT: [f32; 2] = [0.98, 18.5];
const FLOOR_M: f32 = 1.9;

pub(super) fn heraion(s: &mut Site) {
    match s.phase {
        Some("rhoikos") => {
            FIRST.whole(s, &PLAIN);
            inner_ring(s);
        }
        Some("polycrates") => great(s),
        _ => ruin(s),
    }
}

fn inner_ring(s: &mut Site) {
    let lo = FIRST.floor_m();
    for i in 0..19 {
        for z in [-19., 19.] {
            // The ends of the inner ring close behind the outer ring's front and back.
            let p = Vec2::new(5.04 * (i as f32 - 9.), z);
            s.order_column(MARBLE, Order::Ionic, p, lo, [0.7, FIRST.height], 1.);
        }
    }
    for z in [-12.6, -6.3, 0., 6.3, 12.6] {
        for x in [-45.4, 45.4] {
            let p = Vec2::new(x, z);
            s.order_column(MARBLE, Order::Ionic, p, lo, [0.7, FIRST.height], 1.);
        }
    }
}

fn terrace(s: &mut Site, c: Colour) {
    let [l, w] = FLOOR;
    s.with_finish(Finish::Stone, |s| {
        s.block(c, [0., 0., l + 3.2, w + 3.2], 0., 0.65);
        s.block(c, [0., 0., l + 1.6, w + 1.6], 0.65, 1.3);
        s.block(c, [0., 0., l, w], 1.3, FLOOR_M);
    });
}

/// The great temple as far as it got: the room's walls and porch, and a forest of columns, some
/// still short of their capitals.
fn great(s: &mut Site) {
    terrace(s, ASHLAR);
    let [l, w] = FLOOR;
    let raised = |x: usize, z: usize| {
        let share = 0.55 + 0.75 * spread(x * 11 + z);
        // The front was finished first.
        if x >= 18 { 1. } else { share.min(1.) }
    };
    let (long, wide) = (24, 9);
    for i in 0..long {
        for k in 0..wide {
            let edge = i.min(long - 1 - i).min(k).min(wide - 1 - k);
            let porch = i > 17;
            if !(edge < 2 || porch && (k == 3 || k == 5)) {
                continue;
            }
            let p = Vec2::new(
                (l - 3.6) * (i as f32 / (long - 1) as f32 - 0.5),
                (w - 3.6) * (k as f32 / (wide - 1) as f32 - 0.5),
            );
            s.order_column(MARBLE, Order::Ionic, p, FLOOR_M, GREAT, raised(i, k));
        }
    }
    s.with_finish(Finish::Stone, |s| {
        for z in [-11.7, 11.7] {
            s.block(ASHLAR, [-3., z, 78., 1.9], FLOOR_M, FLOOR_M + 14.);
        }
        s.block(ASHLAR, [-41., 0., 1.9, 23.], FLOOR_M, FLOOR_M + 14.);
        for z in [-8., 8.] {
            s.block(ASHLAR, [14., z, 1.9, 9.], FLOOR_M, FLOOR_M + 14.);
        }
    });
}

/// Foundations robbed to the ground, and one column of leaning drums left as a mark for ships.
fn ruin(s: &mut Site) {
    let [l, w] = FLOOR;
    s.block(EARTH, [0., 0., l + 2., w + 2.], 0., 0.62);
    s.with_finish(Finish::Stone, |s| {
        for z in [-0.5, 0.5] {
            s.broken(RUBBLE, [0., z * (w - 3.6), l, 3.2], 0., 1.15);
            s.broken(RUBBLE, [-3., z * 23.4, 78., 2.6], 0., 1.);
            s.broken(RUBBLE, [z * (l - 3.6), 0., 3.2, w - 7.], 0., 1.1);
        }
        s.broken(RUBBLE, [14., 0., 2.6, 21.], 0., 1.);
        s.broken(RUBBLE, [-41., 0., 2.6, 21.], 0., 1.);
    });
    let p = Vec2::new(0.5 * l - 12.4, 0.5 * w - 8.3);
    let drums = 11;
    let mut lo = 1.2;
    s.block(WORN, [p.x, p.y, 3., 3.], 0., lo);
    for i in 0..drums {
        // Quakes have shifted the drums on one another.
        let off = Vec2::new(spread(i) - 0.5, spread(i + 40) - 0.5) * 0.34;
        let r = 0.98 - 0.008 * i as f32;
        let hi = lo + 0.85;
        let q = p + off;
        let n = s.steps(20, 12, 7);
        super::super::super::parts::lathe(s.m.part(WORN), q, &[(r, lo), (r, hi)], n, 0.);
        s.m.collide(point(q, 0.5 * (lo + hi)), Vec3::new(1.7, hi - lo, 1.7));
        lo = hi;
    }
}
