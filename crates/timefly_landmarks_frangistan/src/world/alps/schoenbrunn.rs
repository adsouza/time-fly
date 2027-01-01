//! Schönbrunn, the summer palace of the Habsburgs. `+x` is the front with the court of honour; the garden
//! is behind, and the hill with the Gloriette would be farther than the model goes.
use super::*;

const YELLOW: Colour = [232, 200, 116];
const PALE: Colour = [226, 204, 158];
const TRIM: Colour = [244, 234, 206];
const GREEN: Colour = [84, 104, 78];
const EAVES: f32 = 20.;

pub(super) fn palace(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let (wall, high, flat) = match phase {
        "hunting" => (PALE, 16., true),
        "empress" => ([222, 180, 112], EAVES, false),
        _ => (YELLOW, EAVES, false),
    };
    let walls = Walls {
        wall,
        trim: TRIM,
        roof: if flat { SLATE } else { [128, 96, 82] },
        pane: PANE,
    };
    s.block(SAND, [34., 0., 60., 112.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        let rows: &[[f32; 2]] = if flat {
            &[[1.8, 2.8], [7.6, 4.8]]
        } else {
            &[[1.8, 2.8], [6.8, 4.6], [12.6, 1.4], [15.6, 2.4]]
        };
        let mut part = |plan: [f32; 4], up: f32| {
            Range {
                walls,
                plan,
                foot: 0.,
                eaves: high + up,
                ridge: high + up + 5.,
                top: if flat { Top::Flat } else { Top::Hip },
                rows,
                wide: 1.5,
                bay: 4.3,
                arched: false,
                dormers: false,
                chimneys: if flat { 0 } else { 2 },
            }
            .build(s);
        };
        part([-10., 0., 22., 172.], 0.);
        part([-9., 0., 30., 44.], 2.);
        for side in [-1., 1.] {
            part([0., side * 46., 30., 13.], 1.);
            part([8., side * 80., 64., 22.], 0.);
        }
        fronts(s, high + 2.);
        for side in [-1., 1.] {
            crown(s, [-21., side * 80., 1., 22.], high, -1.);
            crown(s, [40., side * 80., 1., 22.], high, 1.);
        }
    });
    gate(s, wall, phase);
    fountains(s);
    garden(s);
}

/// Statues and a rail along the top of a front.
fn crown(s: &mut Site, [x, z, _, w]: [f32; 4], y: f32, side: f32) {
    s.block(TRIM, [x - side * 0.4, z, 0.7, w], y + 0.2, y + 1.6);
    for u in bays(w, s.steps(6, 4, 2)) {
        s.figure(TRIM, Vec2::new(x - side * 0.4, z + u), y + 1.6, 2.2);
    }
}

/// The middle of both fronts: tall pilasters, and on the court's side the balcony on columns, with stairs.
fn fronts(s: &mut Site, top: f32) {
    for side in [-1., 1.] {
        let x = if side > 0. { 6. } else { -24. };
        let out = Vec2::new(side, 0.);
        for z in bays(42., 8) {
            s.block(TRIM, [x, z + 2.6, 0.7, 1.1], 6., top);
        }
        s.block(TRIM, [x, 0., 1.2, 44.4], top - 1., top);
        s.relief(
            TRIM,
            Vec3::new(x + side * 0.4, top, 0.),
            out,
            &[Vec2::new(-9., 0.), Vec2::new(9., 0.), Vec2::new(0., 3.6)],
            0.8,
        );
        crown(s, [x, 0., 1., 42.], top, side);
        s.block(TRIM, [x + side * 3., 0., 6., 22.], 5.2, 6.);
        for z in bays(24., 6) {
            let p = Vec2::new(x + side * 5.6, z);
            s.post(TRIM, p, &[(0.6, 0.), (0.5, 5.2)], s.steps(8, 6, 5));
        }
        s.block(TRIM, [x + side * 5.8, 0., 0.4, 22.], 6., 7.1);
        for z in [-1., 1.] {
            let [a, b] = [
                Vec3::new(x + side * 3.6, 0., z * 26.),
                Vec3::new(x + side * 3.6, 5.8, z * 11.),
            ];
            s.climb(TRIM, a, b, 4., 0.);
        }
        for z in [-6., 0., 6.] {
            let at = Vec3::new(x + side * 0.08, LOW, z);
            s.light(DARK, at, out, [2.4, 4.2], false);
        }
    }
}

/// The gate to the street, with an eagle on each of its two needles.
fn gate(s: &mut Site, wall: Colour, phase: &str) {
    let x = 66.;
    if phase == "hunting" {
        return;
    }
    s.block(TRIM, [x, 0., 0.5, 108.], 0., 1.1);
    if s.near() {
        for z in bays(108., 72) {
            if z.abs() > 4. {
                s.rod(DARK, Vec3::new(x, 1., z), Vec3::new(x, 3.2, z), 0.05);
            }
        }
    }
    s.block(DARK, [x, 0., 0.12, 100.], 3., 3.16);
    for side in [-1., 1.] {
        let p = Vec2::new(x, side * 6.);
        s.block(wall, [p.x, p.y, 2.6, 2.6], 0., 3.2);
        s.taper(TRIM, [p.x, p.y, 1.8, 1.8], 3.2, 15., [0.9, 0.9]);
        s.post(GOLD, p, &[(0.3, 15.), (0.7, 15.6), (0.2, 16.4)], 8);
        for w in [-1., 1.] {
            let b = point(p, 15.8);
            s.beam(GOLD, b, b + Vec3::new(0., 0.7, w * 1.3), 0.16);
        }
    }
}

fn fountains(s: &mut Site) {
    for side in [-1., 1.] {
        let p = Vec2::new(40., side * 36.);
        let n = s.steps(20, 14, 8);
        s.post(TRIM, p, &[(8., 0.), (8., 1.1)], n);
        s.post(WATER, p, &[(7.3, 0.), (7.3, 1.16)], n);
        s.boulder(TRIM, p, 0.8, 2.);
        s.figure(TRIM, p, 2.6, 2.4);
    }
}

/// The first beds of the garden, cut from box and flowers.
fn garden(s: &mut Site) {
    for side in [-1., 1.] {
        for x in [-42., -58.] {
            let z = side * 24.;
            s.block([112, 146, 80], [x, z, 13., 34.], 0., LOW);
            if s.near() {
                for (dx, dz) in [(-3., -9.), (3., -9.), (-3., 9.), (3., 9.)] {
                    let c = if dx * dz > 0. {
                        [204, 84, 92]
                    } else {
                        [226, 196, 92]
                    };
                    s.block(c, [x + dx, z + dz, 4., 13.], 0., LOW + 0.16);
                }
            }
        }
        for x in [-36., -44., -52., -60.] {
            let p = Vec2::new(x, side * 46.);
            s.block(GREEN, [p.x, p.y, 7., 2.4], 0., 6.);
            s.figure(TRIM, p + Vec2::new(0., -side * 2.6), 0.6, 2.4);
        }
    }
}
