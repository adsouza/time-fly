//! Canopus (Pe-Gwati), on its own spit west of the river: a town of feasts, and from the third
//! century BCE the temple of Serapis, where people slept to be healed. In 391 the temple was pulled
//! down and monks moved in; the sick then came to Saints Cyrus and John. The flood of 741-742 took it.
//!
//! The great wall (103 m, with a paved entrance platform), the row of granite columns and the
//! church's size are the divers' finds; what stood on them is the builder's reconstruction.
use super::*;

/// The pad's own top: the model's paving stands over it.
const FLOOR: f32 = 0.6;
/// The sanctuary: its middle, and its sides. The wall that was found is its west side.
const PRECINCT: ([f32; 2], [f32; 2]) = ([20., 10.], [128., 103.]);
const TILE_RED: Colour = [174, 100, 68];
const BAKED: Colour = [166, 98, 72];

pub(super) fn town(s: &mut Site) {
    let stage = s.phase.unwrap_or("serapeum");
    let ([x, z], _) = PRECINCT;
    s.with_finish(Finish::Stone, |s| {
        s.placed(Vec2::new(x, z), 0., |s| match stage {
            "town" => old_shrine(s),
            "monastery" => monastery(s),
            _ => serapeum(s),
        });
    });
    houses(s, stage);
    for i in 0..s.steps(44, 30, 18) {
        let p = Vec2::new(
            -195. + 390. * spread(7 * i + 50),
            -145. + 290. * spread(7 * i + 51),
        );
        if off_precinct(p) > 6. && spread(i) < 0.75 {
            date_palm(s, p, 0., 8. + 5. * spread(i + 3), i);
        }
    }
}

/// How far `p` lies outside the sanctuary and the way that leads up to it from the west.
fn off_precinct(p: Vec2) -> f32 {
    let ([x, z], [l, w]) = PRECINCT;
    let whole = ((p - Vec2::new(x, z)).abs() - 0.5 * Vec2::new(l, w)).max_element();
    let way = ((p - Vec2::new(-120., 27.)).abs() - Vec2::new(80., 7.)).max_element();
    whole.min(way)
}

fn houses(s: &mut Site, stage: &str) {
    let apart = if stage == "town" { 21. } else { 16. };
    let [across, down] = [(392. / apart) as usize, (292. / apart) as usize];
    for k in 0..down {
        for i in 0..across {
            let id = 5000 + 61 * k + i;
            let shake = Vec2::new(spread(3 * id), spread(3 * id + 1)) - 0.5;
            let p = (Vec2::new(i as f32, k as f32) + 0.5 + 0.25 * shake) * apart
                - Vec2::new(196., 146.);
            let round = (p / Vec2::new(196., 146.)).powf(4.).element_sum();
            if spread(3 * id + 2) < 0.2 || off_precinct(p) < 9. || round > 0.85 {
                continue;
            }
            let yaw = 0.5 * PI * (id % 4) as f32 + 0.1 * shake.x;
            let size = |k: usize| 7.6 + 3.6 * spread(5 * id + k);
            s.placed(p, yaw, |s| {
                if stage != "town" && id.is_multiple_of(11) {
                    tower_house(s, 0., [7.6, 9. + 3. * spread(id)], id);
                } else {
                    let h = if spread(7 * id) < 0.3 { 5.6 } else { 3.2 };
                    house(s, 0., [size(0), size(1), h], id);
                }
            });
        }
    }
}

/// The sanctuary's wall `high`, round its middle, open for the gate in the west.
fn enclosure(s: &mut Site, high: f32) {
    let (_, [l, w]) = PRECINCT;
    s.block(WORN, [0., 0., l, w], 0., FLOOR);
    let thick = 3.;
    for side in [-1., 1.] {
        s.block(
            LIMESTONE,
            [0., side * 0.5 * (w - thick), l, thick],
            0.,
            high,
        );
    }
    s.block(LIMESTONE, [0.5 * (l - thick), 0., thick, w], 0., high);
    // The gate stands 34 m from the south corner.
    let gate = 0.5 * w - 34.;
    let x = -0.5 * (l - thick);
    let south = 0.5 * w - (gate + 3.);
    s.block(
        LIMESTONE,
        [x, 0.5 * w - 0.5 * south, thick, south],
        0.,
        high,
    );
    let north = 0.5 * w + gate - 3.;
    s.block(
        LIMESTONE,
        [x, -0.5 * w + 0.5 * north, thick, north],
        0.,
        high,
    );
    s.block(WORN, [-0.5 * l - 5., gate, 10., 10.], 0., FLOOR);
}

/// A shrine of mud brick in its yard, before the Greeks came.
fn old_shrine(s: &mut Site) {
    let (_, [l, w]) = PRECINCT;
    s.block(TRODDEN, [0., 0., l, w], 0., FLOOR);
    s.block(LIMESTONE, [10., 0., 38., 22.], 0., FLOOR + 0.4);
    hall(s, LIMESTONE, [16., 0., 24., 16.], FLOOR + 0.4, 6.4);
    s.placed(Vec2::new(-6., 0.), 0., |s| {
        pylon(s, FLOOR + 0.4, [20., 8.4], 3.4, 2.8);
    });
    for side in [-1., 1.] {
        s.block(MUD_BRICK, [10., side * 24., 74., 2.2], 0., 4.4);
        s.block(
            MUD_BRICK,
            [47. * side + 10. - 10. * side, 0., 2.2, 50.2],
            0.,
            [4.4, 2.6][usize::from(side < 0.)],
        );
    }
}

/// The temple of Serapis: a court with porticoes of red granite round a Greek front on an Egyptian
/// platform, and the halls the sick slept in along its sides.
fn serapeum(s: &mut Site) {
    let (_, [l, w]) = PRECINCT;
    enclosure(s, 5.6);
    let lo = FLOOR;
    let (px, pz) = (0.5 * l - 9., 0.5 * w - 9.);
    let n = 17;
    for side in [-1., 1.] {
        for k in 0..n {
            let x = px * (2. * k as f32 / (n - 1) as f32 - 1.);
            shaft(s, Vec2::new(x, side * pz), lo, 1.);
        }
        s.block(
            LIMESTONE,
            [0., side * pz, 2. * px + 1.6, 1.3],
            lo + 6.,
            lo + 6.9,
        );
        // Its roof leans back on the sleeping halls.
        let back = side * (pz + 3.4);
        s.block(
            LIMEWASH,
            [0., back + side * 0.6, 2. * px + 2., 3.4],
            lo,
            lo + 6.9,
        );
        s.block(
            TILE_RED,
            [0., side * (pz + 2.4), 2. * px + 3., 6.6],
            lo + 6.9,
            lo + 7.3,
        );
        for k in 0..12 {
            let x = px * ((k as f32 + 0.5) / 6. - 1.);
            let at = Vec3::new(x, lo, back - side * 1.1);
            patch(s, SHADOW, at, Vec2::Y * -side, [1.3, 2.4]);
        }
    }
    for k in 1..12 {
        let z = pz * (2. * k as f32 / 12. - 1.);
        shaft(s, Vec2::new(px, z), lo, 1.);
    }
    s.block(LIMESTONE, [px, 0., 1.3, 2. * pz], lo + 6., lo + 6.9);
    s.block(TILE_RED, [px + 2.2, 0., 6., 2. * pz], lo + 6.9, lo + 7.3);

    // The god's house, facing the gate.
    s.block(LIMESTONE, [16., 0., 44., 26.], lo, lo + 1.4);
    let flight = if s.near() { 3 } else { 1 };
    for i in 0..flight {
        let out = 1.2 * (flight - i) as f32;
        let top = lo + 1.4 * (i + 1) as f32 / (flight + 1) as f32;
        s.block(WORN, [-6. - 0.5 * out, 0., out, 16.], lo - 0.3, top);
    }
    let up = lo + 1.4;
    s.block(LIMESTONE, [21., 0., 28., 17.], up, up + 9.);
    patch(s, SHADOW, Vec3::new(6.95, up, 0.), Vec2::NEG_X, [4., 7.]);
    for z in [-9.4, -5.6, -1.9, 1.9, 5.6, 9.4] {
        tall_shaft(s, Vec2::new(-3.6, z), up);
        tall_shaft(s, Vec2::new(35.8, z), up);
    }
    for side in [-1., 1.] {
        for k in 1..10 {
            tall_shaft(s, Vec2::new(-3.6 + 3.94 * k as f32, side * 11.), up);
        }
    }
    s.block(LIMESTONE, [16.1, 0., 41.6, 24.], up + 9., up + 10.6);
    s.taper(
        TILE_RED,
        [16.1, 0., 42.4, 25.],
        up + 10.6,
        up + 15.4,
        [42.4, 0.05],
    );
    // The naos with the calendar of the decades cut on it, in a kiosk of its own.
    s.block(WORN, [-30., -22., 6., 6.], lo, lo + 0.7);
    s.block([84, 80, 78], [-30., -22., 1., 1.], lo + 0.7, lo + 2.1);
    s.taper(
        [84, 80, 78],
        [-30., -22., 1., 1.],
        lo + 2.1,
        lo + 2.5,
        [0.05, 0.05],
    );
    for z in [-14., 14.] {
        s.placed(Vec2::new(-22., z), PI, |s| sphinx(s, lo));
    }
    s.placed(Vec2::new(-46., 24.), PI, |s| colossus(s, lo, 4.2, 2));
    s.placed(Vec2::new(-46., 10.), PI, |s| colossus(s, lo, 4.2, 1));
}

/// A shaft of red granite in the porticoes; `share` of it is left.
fn shaft(s: &mut Site, p: Vec2, lo: f32, share: f32) {
    let n = s.steps(12, 8, 6);
    if share < 1. {
        s.post(GRANITE, p, &[(0.44, lo), (0.42, lo + 5.4 * share)], n);
        return;
    }
    s.post(GRANITE, p, &[(0.44, lo), (0.38, lo + 5.4)], n);
    s.block(LIMESTONE, [p.x, p.y, 1., 1.], lo + 5.4, lo + 6.);
}

/// A column of the temple, with a leafy capital.
fn tall_shaft(s: &mut Site, p: Vec2, lo: f32) {
    let line = [
        (0.72, lo),
        (0.6, lo + 0.5),
        (0.52, lo + 7.8),
        (0.8, lo + 9.),
    ];
    s.post(LIMESTONE, p, &line, s.steps(12, 8, 6));
}

/// The monastery in the ruins: a church with its nave over the temple's platform, cells against the
/// old walls, a round water-wheel house and the stumps of the porticoes.
fn monastery(s: &mut Site) {
    let (_, [l, w]) = PRECINCT;
    enclosure(s, 4.4);
    let lo = FLOOR;
    let (px, pz) = (0.5 * l - 9., 0.5 * w - 9.);
    for side in [-1., 1.] {
        for k in 0..17 {
            let id = 2 * k + usize::from(side > 0.);
            let x = px * (2. * k as f32 / 16. - 1.);
            if spread(id + 400) < 0.45 {
                shaft(
                    s,
                    Vec2::new(x, side * (pz - 1.)),
                    lo,
                    0.1 + 0.6 * spread(id),
                );
            }
        }
    }
    s.with_finish(Finish::Plaster, |s| {
        for side in [-1., 1.] {
            for k in 0..14 {
                let x = 0.93 * px * ((k as f32 + 0.5) / 7. - 1.);
                let z = side * (0.5 * w - 6.4);
                let h = 3. + 0.5 * spread(k);
                s.block(LIMEWASH, [x, z, 7.4, 6.6], lo, lo + h);
                s.taper(LIMEWASH, [x, z, 7.4, 6.6], lo + h, lo + h + 1.3, [7.4, 1.6]);
                let door = Vec3::new(x, lo, z - side * 3.32);
                patch(s, SHADOW, door, Vec2::Y * -side, [0.9, 1.8]);
            }
        }
        church(s, lo);
    });
    // The refectory and the guest house for the sick.
    s.block(MUD_PALE, [-36., -14., 11., 30.], lo, lo + 5.);
    s.taper(
        TILE_RED,
        [-36., -14., 11.8, 30.8],
        lo + 5.,
        lo + 7.6,
        [0.05, 30.8],
    );
    for k in 0..6 {
        let at = Vec3::new(-30.45, lo + 1.8, -26. + 4.8 * k as f32);
        patch(s, SHADOW, at, Vec2::X, [0.9, 1.4]);
    }
    // The wheel that lifts water, in its round basin of brick.
    let wheel = Vec2::new(-34., 28.);
    s.ring(BAKED, wheel, [1.35, 1.85], lo, lo + 1.4);
    let hub = point(wheel, lo + 1.9);
    s.beam(TIMBER, hub - Vec3::X * 2.6, hub + Vec3::X * 2.6, 0.12);
    let n = s.steps(12, 8, 6);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| {
            let r = radial(i, n) * 1.2;
            hub + Vec3::new(0., r.y, r.x)
        });
        s.rod(TIMBER, a, b, 0.09);
        s.rod(TIMBER, hub, a, 0.06);
    }
}

/// The church of the two saints, 30 m long: a nave over two aisles, the apse in the east.
fn church(s: &mut Site, lo: f32) {
    s.block(WORN, [16., 0., 44., 26.], lo, lo + 0.7);
    let up = lo + 0.7;
    s.block(LIMEWASH, [14., 0., 30., 18.], up, up + 5.2);
    for side in [-1., 1.] {
        s.block(TILE_RED, [14., side * 6.9, 30.8, 4.8], up + 5.2, up + 5.6);
        for k in 0..7 {
            let x = 2. + 4. * k as f32;
            patch(
                s,
                SHADOW,
                Vec3::new(x, up + 2.2, side * 9.),
                Vec2::Y * side,
                [0.9, 1.7],
            );
            patch(
                s,
                SHADOW,
                Vec3::new(x, up + 6.6, side * 4.5),
                Vec2::Y * side,
                [0.9, 1.3],
            );
        }
    }
    s.block(LIMEWASH, [14., 0., 30., 9.], up + 5.2, up + 8.8);
    s.taper(
        TILE_RED,
        [14., 0., 31., 10.],
        up + 8.8,
        up + 11.4,
        [31., 0.05],
    );
    let n = s.steps(16, 10, 6);
    let apse = Vec2::new(29., 0.);
    s.post(LIMEWASH, apse, &[(4., up), (4., up + 6.4)], n);
    s.post(TILE_RED, apse, &[(4.3, up + 6.4), (0., up + 8.4)], n);
    let front = Vec3::new(-1., up, 0.);
    patch(s, SHADOW, front, Vec2::NEG_X, [2., 3.4]);
    let top = Vec3::new(-1., up + 11.3, 0.);
    s.rod(TIMBER, top, top + Vec3::Y * 1.7, 0.07);
    s.rod(
        TIMBER,
        top + Vec3::new(0., 1.15, -0.45),
        top + Vec3::new(0., 1.15, 0.45),
        0.07,
    );
}
