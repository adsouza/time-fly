//! The great mosque of Fatehpur Sikri with the Gate of Victory and the marble tomb of Salim
//! Chishti in its court. `+x` runs east; the platform stands on the hill's edge.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(-165., -147.),
    yaw: 90.,
};
/// How far the court stands over the ground at the foot of the gate's steps.
const DECK: f32 = 8.;
const RED: Colour = SANDSTONE;

pub(super) fn court(s: &mut Site) {
    let p = PLAN;
    let whole = s.phase != Some("first");
    s.block(RED, p.span([-242., -81.], [-200., -62.]), 0., DECK);
    s.block(
        BUFF,
        p.span([-229., -92.], [-187., -74.]),
        DECK,
        DECK + 0.06,
    );
    walks(s);
    prayer_hall(s);
    east_gate(s);
    let pool = p.at(-158., -122.);
    s.block(MARBLE, [pool.x, pool.y, 12., 12.], DECK, DECK + 0.45);
    s.block(POOL, [pool.x, pool.y, 10.6, 10.6], DECK + 0.45, DECK + 0.5);
    if whole {
        victory_gate(s);
        saint(s, p.at(-177., -92.5));
        islam_khan(s, p.at(-138.5, -85.5));
    } else {
        // The south wall as it was before the gate, with a plain way in.
        let q = p.at(-160.5, -193.4);
        s.gateway_south(q);
    }
}

impl Site<'_> {
    fn gateway_south(&mut self, q: Vec2) {
        self.placed(q, 0.5 * PI, |s| {
            let arch = [[0., 6., 7.6]];
            s.gateway(RED, Vec2::ZERO, [DECK, DECK + 12.], [41., 12.6], &arch);
        });
        let foot = Vec3::new(q.x, 0., q.y + 22.);
        self.climb(RED, foot, Vec3::new(q.x, DECK, q.y + 6.3), 12., 0.);
    }
}

/// The arcaded walks round the court, with a row of little domes along their roofs.
fn walks(s: &mut Site) {
    let p = PLAN;
    let y = [DECK, DECK + 9.];
    let n = s.steps(1, 1, 2);
    // East in two halves, either side of the king's gate; then north and south.
    for (a, b, bays) in [
        ((-86.5, -74.), (-86.5, -120.), 9),
        ((-86.5, -141.), (-86.5, -199.), 11),
        ((-229., -68.), (-81., -68.), 27),
        ((-81., -193.4), (-140., -193.4), 11),
        ((-181., -193.4), (-229., -193.4), 9),
    ] {
        let line = [p.at(a.0, a.1), p.at(b.0, b.1)];
        // The court is on the right of the way.
        s.cloister(RED, line, (bays / n).max(2), y, 11.);
        let way = (line[1] - line[0]).normalize();
        let k = if s.near() { bays } else { 0 };
        for i in 0..k {
            let t = (i as f32 + 0.5) / k as f32;
            let q = line[0].lerp(line[1], t) + way.perp() * 4.2;
            s.kiosk([RED, RED], q, y[1], 1.7, 1.7);
        }
    }
}

/// The hall on the side toward Mecca: a tall arch before three domes.
fn prayer_hall(s: &mut Site) {
    let p = PLAN;
    let y = [DECK, DECK + 10.];
    let mid = p.at(-235., -130.5);
    for (a, b) in [(-62., -119.), (-142., -200.)] {
        let line = [p.at(-235., b), p.at(-235., a)];
        s.cloister(RED, line, s.steps(9, 9, 4), y, 13.);
        let q = 0.5 * (line[0] + line[1]);
        s.block(RED, [q.x - 1., q.y, 11., 14.], y[1], y[1] + 2.2);
        let dome = [
            (5., y[1] + 2.2),
            (4.9, y[1] + 4.),
            (3.4, y[1] + 7.),
            (0., y[1] + 9.),
        ];
        s.post(MARBLE, Vec2::new(q.x - 1., q.y), &dome, s.steps(18, 10, 6));
    }
    let [w, top] = [23., DECK + 21.];
    s.placed(Vec2::new(mid.x + 5., mid.y), -0.5 * PI, |s| {
        s.bay(
            RED,
            Vec2::ZERO,
            DECK,
            [14., DECK + 16., top],
            [w - 14., 3.4],
            true,
        );
        for side in [-1., 1.] {
            s.kiosk([RED, MARBLE], Vec2::new(side * 0.44 * w, 0.), top, 2., 2.2);
        }
        let n = s.steps(7, 5, 0);
        for i in 0..n {
            let u = 0.72 * w * (i as f32 / (n - 1).max(1) as f32 - 0.5);
            s.kiosk([RED, RED], Vec2::new(u, 0.), top, 1.1, 1.2);
        }
    });
    s.block(BUFF, [mid.x - 2.5, mid.y, 1., 14.], DECK, DECK + 13.);
    let door = Vec3::new(mid.x - 2., DECK, mid.y);
    for u in [-4.4, 0., 4.4] {
        s.niche(SHADE, door + Vec3::Z * u, Vec2::X, [2.8, 5.4]);
    }
    s.block(RED, [mid.x - 0.6, mid.y, 13., w], y[1] + 3.2, y[1] + 4.4);
    let y0 = y[1] + 4.4;
    let dome = [
        (8., y0),
        (8., y0 + 2.),
        (7.6, y0 + 5.),
        (5., y0 + 8.6),
        (0., y0 + 11.),
    ];
    s.post(
        MARBLE,
        Vec2::new(mid.x - 1.4, mid.y),
        &dome,
        s.steps(24, 12, 8),
    );
    // The niche behind shows as a step out of the back wall.
    let back = p.at(-244.6, -130.5);
    s.block(RED, [back.x, back.y, 9., 88.], 0., DECK + 10.);
}

fn east_gate(s: &mut Site) {
    let q = PLAN.at(-86., -130.5);
    s.gateway(RED, q, [DECK, DECK + 13.], [21., 11.], &[[0., 6., 8.]]);
    for side in [-1., 1.] {
        s.kiosk(
            [RED, MARBLE],
            Vec2::new(q.x + 4., q.y + side * 9.),
            DECK + 13.,
            2.2,
            2.4,
        );
    }
    // Steps on the way down to the palace.
    let head = Vec3::new(q.x + 5., DECK, q.y);
    s.climb(RED, head.with_y(0.) + Vec3::X * 14., head, 12., 0.);
}

/// The Gate of Victory: a half-octagon with an arch as tall as a nine-storey house.
fn victory_gate(s: &mut Site) {
    let q = PLAN.at(-160.5, -199.);
    let top = DECK + 41.;
    let [wall, out] = [q.y, q.y + 8.5];
    // The great arch, in a face as wide as a house is tall, and the slanting faces beside it.
    let [w, deep] = [27., 6.];
    s.bay(
        RED,
        Vec2::new(q.x, out - 0.5 * deep),
        DECK,
        [17., DECK + 29., top],
        [w - 17., deep],
        true,
    );
    for side in [-1., 1.] {
        let foot = [
            Vec2::new(q.x + side * 0.5 * w, out),
            Vec2::new(q.x + side * 20.5, out - 5.),
            Vec2::new(q.x + side * 20.5, wall),
            Vec2::new(q.x + side * 0.5 * w, wall),
        ];
        let mut line = foot.to_vec();
        if side < 0. {
            line.reverse();
        }
        s.polygon(RED, &line, DECK, top - 5.);
        // Three storeys of arches on the slant.
        let mid = 0.5 * (foot[0] + foot[1]);
        let way = Vec2::new(side * 5., 7.).normalize();
        for i in 0..3 {
            let at = point(mid, DECK + 1.2 + 11.6 * i as f32);
            s.niche(BUFF, at, way, [5.4, 9.4]);
            s.niche(SHADE, at + point(way, 0.) * 0.1, way, [4.2, 8.2]);
        }
        // A band of white marble up each edge of the front.
        let edge = [q.x + side * 11.4, out + 0.04, 0.7, 0.2];
        s.block(MARBLE, edge, DECK + 0.6, top - 3.);
    }
    s.block(MARBLE, [q.x, out + 0.04, 23., 0.2], top - 4.2, top - 3.4);
    s.block(BUFF, [q.x, out + 0.03, 22., 0.16], top - 8.2, top - 5.4);
    // The half-dome inside the arch, and the door for people at its back.
    s.shell(BUFF, s.steps(10, 6, 4), s.steps(6, 4, 2), |u, v| {
        let (sin, cos) = (PI * u).sin_cos();
        let (up, back) = (0.5 * PI * v).sin_cos();
        let y = DECK + 17. + 12. * sin * up;
        Vec3::new(q.x - 8.5 * cos, y, out - deep - 5. * sin * back + 0.1)
    });
    s.placed(Vec2::new(q.x, wall - 1.), 0.5 * PI, |s| {
        let doors = [[-6., 2.6, 5.], [0., 5., 9.], [6., 2.6, 5.]];
        s.gateway(RED, Vec2::ZERO, [DECK, DECK + 24.], [41., 5.], &doors);
    });
    s.block(RED, [q.x, wall + 0.6, 41., 4.4], DECK + 24., top - 12.);
    s.block(RED, [q.x, wall - 6.6, 34., 8.], DECK + 12., DECK + 15.);
    for side in [-1., 1.] {
        s.block(
            RED,
            [q.x + side * 11., wall - 6.6, 12., 8.],
            DECK,
            DECK + 12.,
        );
    }
    crown(s, Vec2::new(q.x, wall + 3.), top);
    // The long stair down the hill.
    let head = Vec3::new(q.x, DECK, out);
    s.climb(RED, head.with_y(0.) + Vec3::Z * 13., head, 34., 0.);
}

/// Three great kiosks in a row on the gate, and thirteen little ones along its front.
fn crown(s: &mut Site, q: Vec2, top: f32) {
    s.block(RED, [q.x, q.y + 2.5, 27., 6.], top - 0.4, top + 0.8);
    for i in 0..3 {
        let u = 8.6 * (i as f32 - 1.);
        let big = if i == 1 { 4.6 } else { 3.8 };
        s.kiosk(
            [RED, MARBLE],
            Vec2::new(q.x + u, q.y - 1.),
            top + 0.8,
            big,
            0.85 * big,
        );
    }
    let n = s.steps(13, 13, 5);
    for i in 0..n {
        let u = 25.4 * (i as f32 / (n - 1) as f32 - 0.5);
        s.kiosk(
            [RED, MARBLE],
            Vec2::new(q.x + u, q.y + 4.7),
            top + 0.8,
            1.2,
            1.5,
        );
    }
}

/// The saint's tomb: a small white room inside a walk closed with marble screens.
fn saint(s: &mut Site, q: Vec2) {
    let c = MARBLE;
    let lo = DECK + 1.;
    s.block(c, [q.x, q.y, 15.6, 15.6], DECK, lo);
    s.room(
        c,
        [q.x, q.y, 8.4, 8.4],
        0.8,
        [lo, lo + 4.9],
        [[0., 0.], [0., 0.], [0., 0.], [1.7, 2.9]],
    );
    s.block([92, 66, 48], [q.x, q.y, 1.6, 2.8], lo, lo + 1.1);
    s.block(c, [q.x, q.y, 14.6, 14.6], lo + 4.2, lo + 4.7);
    s.block(c, [q.x, q.y, 8.4, 8.4], lo + 4.7, lo + 5.6);
    s.taper(c, [q.x, q.y, 18.4, 18.4], lo + 3.9, lo + 4.3, [14.8, 14.8]);
    let n = 5;
    for side in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
        let along = side.perp();
        for i in 0..n {
            let u = 14. * (i as f32 / (n - 1) as f32 - 0.5);
            let at = q + side * 7. + along * u;
            s.block(c, [at.x, at.y, 0.34, 0.34], lo, lo + 4.2);
            // The bent brackets that hold up the deep eave.
            if s.full() {
                let foot = point(at + side * 0.2, lo + 2.5);
                s.rod(c, foot, foot + point(side * 1.6, 1.5), 0.1);
            }
            let open = side == Vec2::Y && i == 1 || side == Vec2::Y && i == 2;
            if i + 1 < n && !open {
                screen(s, at + along * 1.75, along, [lo, lo + 3.]);
            }
        }
    }
    let y = lo + 5.6;
    let dome = [
        (3.9, y),
        (4., y + 1.4),
        (3.3, y + 3.1),
        (1.4, y + 4.4),
        (0., y + 5.4),
    ];
    s.post(c, q, &dome, s.steps(20, 12, 8));
    // The porch on the south, with its own steps.
    let porch = Vec2::new(q.x, q.y + 9.2);
    s.block(c, [porch.x, porch.y, 4.6, 3.8], DECK, lo);
    for side in [-1., 1.] {
        s.block(
            c,
            [porch.x + side * 1.9, porch.y + 1.4, 0.3, 0.3],
            lo,
            lo + 3.6,
        );
    }
    s.block(c, [porch.x, porch.y + 0.3, 5.4, 4.6], lo + 3.6, lo + 4.);
}

/// One marble screen: a frame with a lattice in it that the light comes through.
fn screen(s: &mut Site, mid: Vec2, along: Vec2, [lo, hi]: [f32; 2]) {
    let c = MARBLE;
    let [a, b] = [mid - along * 1.6, mid + along * 1.6];
    s.strip(c, [a, b], [lo, lo + 0.5], 0.16);
    s.strip(c, [a, b], [hi - 0.2, hi], 0.16);
    if !s.full() {
        s.strip(c, [a, b], [lo + 0.5, hi - 0.2], 0.08);
        return;
    }
    let n = 6;
    for i in 1..n {
        let t = i as f32 / n as f32;
        let foot = a.lerp(b, t);
        s.rod(c, point(foot, lo + 0.5), point(foot, hi - 0.2), 0.05);
        let y = lo + 0.5 + (hi - lo - 0.7) * t;
        s.rod(c, point(a, y), point(b, y), 0.05);
    }
    let y = 0.5 * (lo + hi);
    s.m.collide(
        point(mid, y),
        point(along.abs() * 3.2, 0.) + Vec3::new(0.12, hi - lo, 0.12),
    );
}

/// The red tomb of the saint's grandson, a dome in a ring of thirty-six little ones.
fn islam_khan(s: &mut Site, q: Vec2) {
    let [lo, hi] = [DECK, DECK + 8.];
    s.block(RED, [q.x, q.y, 25., 22.], lo, hi);
    for side in [Vec2::Y, Vec2::NEG_X] {
        for i in 0..5 {
            let u = 4.4 * (i as f32 - 2.);
            let half = if side.x == 0. { 11. } else { 12.5 };
            let at = q + side * (half + 0.02) + side.perp() * u;
            s.niche(BUFF, point(at, lo + 0.8), side, [3.2, 5.8]);
            s.niche(SHADE, point(at + side * 0.06, lo + 0.8), side, [1.6, 3.]);
        }
    }
    s.taper(RED, [q.x, q.y, 27.4, 24.4], hi, hi + 0.4, [25.4, 22.4]);
    let y = hi + 0.4;
    let dome = [
        (6.4, y),
        (6.4, y + 2.4),
        (5.6, y + 5.4),
        (3., y + 8.),
        (0., y + 9.6),
    ];
    s.post(MARBLE, q, &dome, s.steps(20, 12, 8));
    let n = s.steps(36, 18, 0);
    for i in 0..n {
        // Round the edge of the roof, a quarter of them to each side.
        let t = 4. * i as f32 / n as f32;
        let (k, u) = (t as usize, 2. * t.fract() - 1.);
        let way = radial(k, 4);
        let e = way + way.perp() * u;
        s.kiosk([RED, MARBLE], q + e * Vec2::new(11., 9.6), y, 1., 1.3);
    }
}
