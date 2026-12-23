//! The Leifeng Pagoda by the West Lake: a tower for a king's happy news, a stump of red brick, a
//! heap, and a tower again. `+z` is the way in, from the south.
use super::*;

const HILL: Colour = [92, 116, 66];
const PAVED: Colour = [178, 170, 152];
const OLD_BRICK: Colour = [162, 104, 80];
const PAINT: Colour = [158, 58, 44];
const TILE: Colour = [92, 88, 84];
const BRONZE: Colour = [96, 122, 112];
const GOLD: Colour = [214, 170, 80];
const SIDES: usize = 8;

pub(super) fn pagoda(s: &mut Site) {
    s.block(HILL, [0., 0., 84., 84.], 0., LOW);
    s.placed(Vec2::ZERO, PI / 8., |s| {
        s.post(PAVED, Vec2::ZERO, &[(29., 0.), (28.6, LOW + 0.9)], SIDES);
    });
    // A side of the eight faces each quarter.
    let phase = s.phase;
    s.placed(Vec2::ZERO, PI / 8., |s| match phase {
        Some("new") => wooden(s, true),
        Some("brick") => wooden(s, false),
        Some("heap") => heap_of_brick(s),
        _ => today(s),
    });
    if phase == Some("now") {
        // Moving stairs, for a pagoda.
        for side in [-1., 1.] {
            let foot = Vec3::new(side * 3., LOW, 40.);
            let head = Vec3::new(side * 3., LOW + 10.7, 25.);
            s.climb(PAVED, foot, head, 3., 0.);
        }
    }
    for i in 0..s.steps(46, 30, 14) {
        let p = Vec2::new(spread(i * 7 + 1), spread(i * 13 + 5)) * 80. - 40.;
        let stairs = p.y > 24. && p.x.abs() < 10.;
        if p.length() > 32. && !stairs {
            s.tree(p, LOW - 0.1, 7. + 5. * spread(i));
        }
    }
}

/// The old tower, five storeys of brick. With its `eaves` it is a tower of wood to look at.
fn wooden(s: &mut Site, eaves: bool) {
    let n = 5;
    let o = Vec2::ZERO;
    let mut y = LOW + 0.9;
    let total = if eaves { 44. } else { 40. };
    for i in 0..n {
        let t = i as f32 / n as f32;
        let r = 12.6 - 4.6 * t;
        let h = total / n as f32 * (1.16 - 0.32 * t);
        let c = if eaves { OLD_BRICK } else { [164, 92, 66] };
        s.post(c, o, &[(r, y), (r - 0.3, y + h)], SIDES);
        for k in 0..SIDES {
            let way = Vec2::from_angle((k as f32 + 0.5) * TAU / SIDES as f32);
            let at = point(way * (r * (PI / SIDES as f32).cos() - 0.1), y);
            let door = super::super::anatolia::arch(0.3 * r, 0.52 * h, false, 4);
            s.relief(SHADE, at, way, &door, 0.18);
        }
        if eaves {
            for k in 0..SIDES {
                let p = radial(k, SIDES) * (r + 2.);
                s.post(
                    PAINT,
                    p,
                    &[(0.3, y), (0.26, y + 0.72 * h)],
                    s.steps(6, 5, 4),
                );
            }
            let roof = [
                (r + 2.2, y + 0.68 * h),
                (r + 4., y + 0.72 * h),
                (r + 3.8, y + 0.77 * h),
                (r, y + 1.02 * h),
            ];
            s.with_finish(Finish::RoofTile, |s| s.post(TILE, o, &roof, SIDES));
            s.post(
                PAINT,
                o,
                &[(r + 2.6, y + h), (r + 2.6, y + 1.04 * h)],
                SIDES,
            );
        } else if s.near() {
            // Stubs of beams, and bushes in the cracks.
            for k in 0..SIDES * 2 {
                let way = radial(k, SIDES * 2);
                let q = way * (r - 0.4);
                s.block(
                    [92, 66, 50],
                    [q.x, q.y, 1.2, 1.2],
                    y + 0.7 * h,
                    y + 0.78 * h,
                );
            }
        }
        y += h;
    }
    if eaves {
        let r = 8.6;
        s.with_finish(Finish::RoofTile, |s| {
            s.post(
                TILE,
                o,
                &[(r + 3., y), (r, y + 1.4), (3., y + 4.4), (0.9, y + 6.4)],
                SIDES,
            );
        });
        spire(s, y + 6.2, 9., BRONZE);
    } else {
        let broken = [(8., y), (6.6, y + 1.8), (4., y + 3.2), (0., y + 4.)];
        s.post(OLD_BRICK, o, &broken, 9);
        for i in 0..s.steps(14, 9, 4) {
            let q = radial(i, 14) * (2. + 4.6 * spread(i));
            s.tree(q, y + 0.6, 2.2 + 1.6 * spread(i * 3));
        }
    }
}

fn spire(s: &mut Site, lo: f32, h: f32, c: Colour) {
    let o = Vec2::ZERO;
    s.post(c, o, &[(1.3, lo), (0.5, lo + 0.12 * h), (0.3, lo + h)], 8);
    for i in 0..7 {
        let y = lo + h * (0.2 + 0.085 * i as f32);
        let r = 1.5 - 0.13 * i as f32;
        s.post(
            c,
            o,
            &[(0.3, y), (r, y + 0.02 * h), (0.3, y + 0.05 * h)],
            s.steps(12, 8, 6),
        );
    }
    s.post(
        GOLD,
        o,
        &[(0.3, lo + 0.86 * h), (0.6, lo + 0.93 * h), (0., lo + h)],
        8,
    );
}

/// What was left on the afternoon of 25 September 1924.
fn heap_of_brick(s: &mut Site) {
    let line = [
        (22., LOW + 0.6),
        (17., LOW + 3.),
        (12.6, LOW + 6.4),
        (8., LOW + 9.4),
        (3., LOW + 11.),
        (0., LOW + 11.4),
    ];
    s.mound(OLD_BRICK, &line, 2.);
    s.post(
        OLD_BRICK,
        Vec2::ZERO,
        &[(10.6, LOW + 0.5), (10.2, LOW + 9.2)],
        SIDES,
    );
    for i in 0..s.steps(90, 50, 16) {
        let a = 2.4 * i as f32;
        let r = 6. + 19. * spread(i * 3);
        let q = Vec2::from_angle(a) * r;
        let y = LOW + (11. - 0.52 * r).max(0.7);
        let w = 0.7 + 1.1 * spread(i * 5);
        s.block([150, 84, 62], [q.x, q.y, w, 0.8 * w], y - 0.6, y + 0.4 * w);
    }
    for i in 0..s.steps(16, 10, 5) {
        let q = radial(i, 16) * (9. + 9. * spread(i));
        s.tree(q, LOW + 2., 3. + 2. * spread(i * 7));
    }
}

/// Today's: steel and copper, standing over the old one's stump like a glass bell.
fn today(s: &mut Site) {
    let o = Vec2::ZERO;
    let base = LOW + 0.9;
    let floor = base + 9.8;
    // The hall round the ruin: glass between posts, and the old brick inside it.
    s.post(
        [164, 176, 176],
        o,
        &[(24., base), (23.4, floor - 1.6)],
        SIDES,
    );
    s.post(PAVED, o, &[(27.4, floor - 1.6), (27.4, floor)], SIDES);
    for k in 0..SIDES * 3 {
        let p = radial(k, SIDES * 3) * 25.;
        s.post(
            PAINT,
            p,
            &[(0.36, base), (0.34, floor - 1.6)],
            s.steps(7, 5, 4),
        );
    }
    for k in 0..SIDES * 4 {
        let p = radial(k, SIDES * 4) * 26.4;
        s.block(LIME, [p.x, p.y, 0.4, 0.4], floor, floor + 1.3);
    }
    let mut y = floor;
    for i in 0..5 {
        let t = i as f32 / 5.;
        let r = 13.4 - 4.2 * t;
        let h = 9.6 - 1.7 * t;
        s.post([176, 96, 70], o, &[(r, y), (r - 0.2, y + h)], SIDES);
        for k in 0..SIDES {
            let way = Vec2::from_angle((k as f32 + 0.5) * TAU / SIDES as f32);
            let at = point(way * (r * (PI / SIDES as f32).cos() - 0.06), y + 0.3);
            let w = 0.24 * r;
            let pane = [
                Vec2::new(-w, 0.),
                Vec2::new(w, 0.),
                Vec2::new(w, 0.5 * h),
                Vec2::new(-w, 0.5 * h),
            ];
            s.relief([206, 178, 122], at, way, &pane, 0.14);
            let p = radial(k, SIDES) * (r + 2.2);
            s.post(PAINT, p, &[(0.34, y), (0.3, y + 0.7 * h)], s.steps(7, 5, 4));
        }
        let roof = [
            (r + 2.4, y + 0.66 * h),
            (r + 4.8, y + 0.7 * h),
            (r + 4.6, y + 0.75 * h),
            (r, y + 1.01 * h),
        ];
        s.with_finish(Finish::RoofTile, |s| s.post(BRONZE, o, &roof, SIDES));
        s.post(LIME, o, &[(r + 2.7, y + h), (r + 2.7, y + h + 0.3)], SIDES);
        y += h;
    }
    s.with_finish(Finish::RoofTile, |s| {
        s.post(
            BRONZE,
            o,
            &[(13., y - 0.4), (9., y + 1.4), (3.4, y + 4.4), (1., y + 6.6)],
            SIDES,
        );
    });
    // 71.68 m from the paving to the tip.
    let left = base + 71.68 - (y + 6.4);
    spire(s, y + 6.4, left, GOLD);
}
