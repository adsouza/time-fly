//! Diocletian's palace at Split, half a fort and half a seaside villa, and the town that grew
//! inside it. `+x` runs up the main street, away from the sea, and `+z` toward the eastern gate.
use super::*;

/// Half the palace, along the street and across it.
const HALF: Vec2 = Vec2::new(100.5, 88.);
const THICK: f32 = 2.1;
const STONE: Colour = [222, 212, 190];
/// The tops of the walls, by the sea and inland.
const SEA: f32 = 22.;
const LAND: f32 = 17.;
/// The crossing of the two streets, and the round tomb's and the temple's middles.
const CROSS: f32 = 6.;
const TOMB: Vec2 = Vec2::new(-26.6, 34.9);
const TEMPLE: Vec2 = Vec2::new(-24.8, -43.);

pub(super) fn palace(s: &mut Site) {
    let whole = s.phase == Some("palace");
    s.with_finish(Finish::Stone, |s| {
        walls(s, whole);
        court(s);
        tomb(s, whole);
        temple(s);
    });
    if whole {
        rooms(s);
    } else {
        town(s);
    }
    if s.phase == Some("bells") {
        bells(s);
    }
}

/// The four walls, their gates and towers, and the gallery over the sea.
fn walls(s: &mut Site, whole: bool) {
    let c = if whole { STONE } else { WORN };
    let (x, z) = (HALF.x - 5., HALF.y - 5.);
    let gate = [[0., 4.2, 5.]];
    s.gateway(c, Vec2::new(x, 0.), [0., LAND], [2. * z, THICK], &gate);
    for side in [-1., 1.] {
        s.placed(Vec2::new(CROSS, side * z), side * 0.5 * PI, |s| {
            // Here `+x` looks out of the gate.
            let ends = [-(x - CROSS) * side, (x + CROSS) * side];
            let (mid, wide) = (0.5 * (ends[0] + ends[1]), (ends[1] - ends[0]).abs());
            let gate = [[-mid, 4.2, 5.]];
            let at = Vec2::new(0., mid);
            s.gateway(c, at, [0., LAND], [wide - THICK, THICK], &gate);
        });
    }
    // The low gate on the sea, where boats could tie up.
    let gate = [[0., 3., 3.6]];
    s.gateway(c, Vec2::new(-x, 0.), [0., SEA], [2. * z, THICK], &gate);
    // Forty-two arched windows between half columns, and three wider ones.
    let sea = -x - 0.5 * THICK;
    let n = s.steps(42, 42, 14);
    let line = arch(2.1 * 42. / n as f32, 5.2, false, s.steps(5, 2, 1));
    for i in 0..n {
        let v = (2. * z - 16.) * ((i as f32 + 0.5) / n as f32 - 0.5);
        s.relief(DARK, Vec3::new(sea, 12.6, v), Vec2::NEG_X, &line, 0.06);
        if s.full() {
            let v = v + (z - 8.) / 42.;
            s.block(c, [sea - 0.2, v, 0.4, 0.5], 11.6, 19.);
        }
    }
    for y in [11., 19.] {
        s.block(c, [sea - 0.25, 0., 0.7, 2. * z - 12.], y, y + 0.6);
    }
    // Windows high in the other walls.
    if s.near() {
        let line = arch(2., 4., false, s.steps(4, 2, 1));
        for i in 0..14 {
            let u = 11.6 * (i as f32 - 6.5);
            if u.abs() > 14. {
                let at = Vec3::new(x + 0.5 * THICK, 9.6, u);
                s.relief(DARK, at, Vec2::X, &line, 0.05);
            }
            let u = 12.6 * (i as f32 - 6.5);
            if (u - CROSS).abs() > 14. {
                for side in [-1., 1.] {
                    let at = Vec3::new(u, 9.6, side * (z + 0.5 * THICK));
                    s.relief(DARK, at, Vec2::Y * side, &line, 0.05);
                }
            }
        }
        // Niches and little columns over the golden gate.
        for i in -3..=3 {
            let at = Vec3::new(x + 0.5 * THICK, 9.4, 2.6 * i as f32);
            let line = arch(1.7, 3.2, false, s.steps(4, 2, 1));
            s.relief(RUBBLE, at, Vec2::X, &line, 0.06);
        }
    }
    // Towers at the corners, beside the gates and between them. Of the corners' four, three stand.
    for (u, v) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        if !whole && (u, v) == (-1., -1.) {
            continue;
        }
        let at = [u * (HALF.x - 5.5), v * (HALF.y - 5.5), 10.6, 10.6];
        let top = if u < 0. { SEA + 3. } else { LAND + 6. };
        s.block(c, at, 0., top);
        s.with_finish(Finish::RoofTile, |s| {
            let over = [at[0], at[1], 11., 11.];
            s.taper(CLAY_TILE, over, top, top + 2.4, [0.3, 0.3]);
        });
    }
    if !whole {
        return;
    }
    let flank = |s: &mut Site, p: Vec2| {
        s.turn_of(8, c, p, &[(4.2, 0.), (4.2, LAND + 4.)]);
        s.with_finish(Finish::RoofTile, |s| {
            s.turn_of(8, CLAY_TILE, p, &[(4.5, LAND + 4.), (0., LAND + 6.4)]);
        });
    };
    for side in [-1., 1.] {
        flank(s, Vec2::new(HALF.x - 4.2, side * 7.6));
        s.block(c, [HALF.x - 3., side * 45., 5., 8.6], 0., LAND + 3.);
        for u in [-7.6, 7.6] {
            flank(s, Vec2::new(CROSS + u, side * (HALF.y - 4.2)));
        }
        for u in [-46., 53.] {
            s.block(c, [u, side * (HALF.y - 3.), 8.6, 5.], 0., LAND + 3.);
        }
    }
}

impl Site<'_> {
    /// A turned solid with `n` flat sides.
    fn turn_of(&mut self, n: usize, c: Colour, p: Vec2, profile: &[(f32, f32)]) {
        castles::round(&mut self.m, c, p, profile, n);
    }
}

/// The open court between the tomb and the temple: arches on columns down both its sides, the
/// porch of the emperor's rooms at its end, and the round hall behind that.
fn court(s: &mut Site) {
    s.block(PATCH, [-25., 0., 27., 13.], 0., 0.62);
    let size = [0.42, 5.2];
    for side in [-1., 1.] {
        let z = side * 7.;
        for i in 0..7 {
            let x = -12.6 - 4.1 * i as f32;
            s.smooth_column(GRANITE, Vec2::new(x, z), 0.62, size);
            if i < 6 {
                let p = Vec2::new(x - 2.05, z);
                let lo = 0.62 + size[1];
                s.bay(STONE, p, lo, [3.1, lo + 1.6, lo + 2.6], [1., 0.8], false);
            }
        }
    }
    // The porch: four columns under a gable, broken by an arch in the middle.
    for z in [-5.4, -2.2, 2.2, 5.4] {
        s.smooth_column(GRANITE, Vec2::new(-38.6, z), 1.6, [0.46, 5.4]);
    }
    s.block(PATCH, [-40.4, 0., 4.6, 13.], 0., 1.6);
    s.block(STONE, [-39., 0., 1.6, 13.], 8.4, 9.2);
    for side in [-1., 1.] {
        s.block(STONE, [-39., side * 3.8, 1.6, 4.4], 7., 8.4);
    }
    s.gable(STONE, [-39., 0., 1.6, 13.4], 9.2, 2.8);
    // The round hall has lost its dome.
    s.ring(STONE, Vec2::new(-49., 0.), [5.8, 7.6], 0., 14.);
}

const GRANITE: Colour = [168, 142, 128];

/// The emperor's tomb, eight-sided inside a ring of columns, a cathedral since the 7th century.
fn tomb(s: &mut Site, whole: bool) {
    let c = if whole { STONE } else { WORN };
    s.placed(TOMB, 0., |s| {
        s.turn_of(8, c, Vec2::ZERO, &[(12.4, 0.), (12.4, 3.4)]);
        s.turn_of(8, c, Vec2::ZERO, &[(8.6, 3.4), (8.6, 17.4)]);
        for i in 0..24 {
            let p = radial(2 * i + 1, 48) * 11.4;
            s.smooth_column(MARBLE, p, 3.4, [0.36, 6.2]);
        }
        let n = s.steps(24, 24, 8);
        for i in 0..n {
            let (a, b) = (
                radial(2 * i + 1, 2 * n) * 11.4,
                radial(2 * i + 3, 2 * n) * 11.4,
            );
            segment(&mut s.m, c, a, b, 9.6, 10.6, 1.);
        }
        s.with_finish(Finish::RoofTile, |s| {
            let line = [(9.2, 17.4), (0.3, 23.), (0.3, 23.8), (0., 24.2)];
            s.turn_of(8, CLAY_TILE, Vec2::ZERO, &line);
        });
        // The door, up a flight of steps from the court.
        s.block(DARK, [0., -8., 2.6, 1.2], 3.4, 8.2);
        if whole {
            s.climb(
                PATCH,
                Vec3::new(0., 0., -19.4),
                Vec3::new(0., 3.4, -12.2),
                5.,
                0.,
            );
        }
        if !whole {
            // The choir behind it.
            s.block(c, [0., 14., 9.6, 12.], 0., 10.);
            s.with_finish(Finish::RoofTile, |s| {
                s.gable_along(CLAY_TILE, [0., 14.2, 10.2, 12.4], 10., 2.4);
            });
        }
    });
}

/// The small temple, with its barrel vault of carved stone.
fn temple(s: &mut Site) {
    s.placed(TEMPLE, 0.5 * PI, |s| {
        // `+x` looks out of its door, to the court.
        s.block(PATCH, [0., 0., 13.6, 9.4], 0., 2.5);
        s.room(
            STONE,
            [-1.6, 0., 10.4, 8.5],
            0.9,
            [2.5, 10.],
            [NONE, [2.5, 6.], NONE, NONE],
        );
        s.gable(STONE, [-1.6, 0., 10.6, 9.], 10., 2.5);
        s.climb(
            PATCH,
            Vec3::new(9.6, 0., 0.),
            Vec3::new(6.7, 2.5, 0.),
            4.,
            0.,
        );
        if s.phase == Some("palace") {
            for i in 0..4 {
                let p = Vec2::new(5.6, 2.3 * (i as f32 - 1.5));
                s.smooth_column(MARBLE, p, 2.5, [0.36, 6.6]);
            }
            s.block(STONE, [5.6, 0., 1., 9.], 9.1, 10.);
            s.gable(STONE, [5., 0., 2.6, 9.], 10., 2.5);
        }
    });
}

/// The palace's own buildings: the emperor's halls along the sea, and two great blocks round
/// their yards for his soldiers and servants.
fn rooms(s: &mut Site) {
    let hall = |s: &mut Site, at: [f32; 4], hi: f32, along: bool| {
        s.with_finish(Finish::Stone, |s| s.block(PATCH, at, 0., hi));
        s.with_finish(Finish::RoofTile, |s| {
            let [x, z, l, w] = at;
            let over = [x, z, l + 0.8, w + 0.8];
            if along {
                s.gable(CLAY_TILE, over, hi, 0.17 * w);
            } else {
                s.gable_along(CLAY_TILE, over, hi, 0.17 * l);
            }
        });
    };
    for side in [-1., 1.] {
        for (x, z, l, w, h, along) in [
            (-85., 32., 14., 60., 16., false),
            (-66., 20., 18., 14., 15., true),
            (-66., 44., 18., 22., 13., true),
            (-66., 70., 18., 14., 12., true),
            (-47., 70., 12., 20., 10., false),
        ] {
            hall(s, [x, side * z, l, w], h, along);
        }
        // Soldiers' and servants' rooms: four ranges round a yard, with an arcade on the streets.
        let (x, z, l, w) = (54., side * 42., 66., 62.);
        for v in [-1., 1.] {
            hall(s, [x, z + v * 0.5 * (w - 9.), l, 9.], 9., true);
            hall(s, [x + v * 0.5 * (l - 9.), z, 9., w - 18.6], 9., false);
        }
        hall(s, [x, z, 12., w - 26.], 8., false);
        for i in 0..s.steps(16, 16, 8) {
            let step = 66. / s.steps(16, 16, 8) as f32;
            let p = Vec2::new(21.6 + step * i as f32, side * 6.6);
            s.post(STONE, p, &[(0.3, 0.), (0.3, 4.4)], s.steps(8, 5, 4));
        }
        s.block(PATCH, [54., side * 7., 67., 1.], 4.4, 5.);
        s.taper(CLAY_TILE, [54., side * 8.6, 67., 4.2], 5., 6., [67., 1.2]);
    }
}

/// The town in the palace: its real houses, on the lanes where the emperor's halls stood.
fn town(s: &mut Site) {
    let bells = s.phase == Some("bells");
    for (i, line) in PLANS.split.houses.iter().enumerate() {
        // The first of the townsfolk, out of ruined Salona, took fewer yards.
        if !bells && spread(i * 3 + 1) < 0.3 {
            continue;
        }
        let area: f32 = 0.5
            * (0..line.len())
                .map(|k| line[k].perp_dot(line[(k + 1) % line.len()]))
                .sum::<f32>()
                .abs();
        let mid = line.iter().sum::<Vec2>() / line.len() as f32;
        // The choir and the bell tower stand here.
        if (mid - TOMB).length() < 13. {
            continue;
        }
        let hi = (if bells { 8. } else { 5.5 }) + 5. * spread(i * 5 + 2);
        let c = [PATCH, STONE, WORN, PLASTER][i % 4];
        s.with_finish(Finish::Stone, |s| s.polygon(c, line, 0., hi));
        s.with_finish(Finish::RoofTile, |s| {
            if let Some((at, yaw, l, w)) = square(line, area) {
                s.placed(at, yaw, |s| {
                    s.gable(CLAY_TILE, [0., 0., l + 0.5, w + 0.5], hi, 0.2 * w);
                });
            } else {
                // A roof over an odd plot, in two low steps.
                let part = |k: f32| {
                    line.iter()
                        .map(|p| mid + (*p - mid) * k)
                        .collect::<Vec<_>>()
                };
                s.polygon(CLAY_TILE, &part(1.02), hi, hi + 0.5);
                s.polygon(CLAY_TILE, &part(0.62), hi + 0.5, hi + 1.4);
            }
        });
    }
}

/// The middle, turn, length and width of a house that is nearly a rectangle.
fn square(line: &[Vec2], area: f32) -> Option<(Vec2, f32, f32, f32)> {
    let n = line.len();
    let long = (0..n)
        .map(|k| line[(k + 1) % n] - line[k])
        .max_by(|a, b| a.length().total_cmp(&b.length()))?;
    let way = long.normalize_or(Vec2::X);
    let on = |d: Vec2| {
        line.iter()
            .map(|p| p.dot(d))
            .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)))
    };
    let ((a, b), (c, d)) = (on(way), on(way.perp()));
    let (l, w) = (b - a, d - c);
    let mid = way * 0.5 * (a + b) + way.perp() * 0.5 * (c + d);
    if area < 0.86 * l * w {
        return None;
    }
    Some(if l >= w {
        (mid, way.to_angle(), l, w)
    } else {
        (mid, way.perp().to_angle(), w, l)
    })
}

/// The cathedral's bell tower over the steps, 57 m high, open arches on every floor.
fn bells(s: &mut Site) {
    let p = Vec2::new(-26.6, 17.6);
    s.with_finish(Finish::Stone, |s| {
        s.block(WORN, [p.x, p.y, 10.4, 10.4], 0., 6.);
        let mut lo = 6.;
        for (k, h) in [9., 8., 8., 7.4, 6.6].into_iter().enumerate() {
            let w = 9.6 - 0.45 * k as f32;
            // A pier at each corner, one in the middle of each side, and a floor.
            for (u, v) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let q = p + Vec2::new(u, v) * 0.5 * (w - 1.7);
                s.block(STONE, [q.x, q.y, 1.7, 1.7], lo, lo + h);
            }
            for (i, out) in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
                .into_iter()
                .enumerate()
            {
                let q = p + out * 0.5 * (w - 1.);
                s.smooth_column(MARBLE, q, lo, [0.26, h - 3.]);
                if s.near() {
                    let turned = if i < 2 { 0.5 * PI } else { 0. };
                    let wide = 0.5 * (w - 3.4) - 0.5;
                    for side in [-1., 1.] {
                        let at = q + out.perp() * side * 0.25 * (w - 3.4);
                        s.placed(at, turned, |s| {
                            let top = lo + h;
                            let bay = [wide, top - 1.6, top];
                            s.bay(STONE, Vec2::ZERO, lo + h - 3., bay, [0.5, 0.8], false);
                        });
                    }
                }
            }
            s.block(STONE, [p.x, p.y, w + 0.5, w + 0.5], lo + h, lo + h + 0.5);
            lo += h + 0.5;
        }
        // Eight sides and a spire on top.
        s.turn_of(8, STONE, p, &[(3., lo), (3., 53.)]);
        s.turn_of(8, WORN, p, &[(3.3, 53.), (0., 57.)]);
    });
}
