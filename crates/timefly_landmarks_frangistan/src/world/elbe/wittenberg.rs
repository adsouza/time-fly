//! The Castle Church at Wittenberg, where Luther is said to have nailed up his ninety-five sentences in
//! 1517. `+x` is the altar; the castle runs south, `+z`, from the church's round tower.
use super::*;

const STONE: Colour = [206, 190, 160];
const RENDER: Colour = [222, 210, 184];
const BRONZE: Colour = [92, 78, 58];
/// The middle of the church's west wall, how long it is and half its width.
const WEST: f32 = -20.;
const LONG: f32 = 46.;
const AXIS: f32 = -31.;
const HALF: f32 = 8.5;
const TOWER: Vec2 = Vec2::new(-27., -38.);

pub(super) fn church(s: &mut Site) {
    let phase = s.phase;
    let ruin = phase == Some("burnt");
    s.with_finish(Finish::Plaster, |s| {
        nave(s, ruin, phase == Some("now"));
        castle(s, ruin);
        round(s, phase);
    });
    door(s, phase);
}

fn nave(s: &mut Site, ruin: bool, new: bool) {
    let (mid, wall) = (WEST + 0.5 * LONG, if ruin { 9. } else { 17. });
    let plan = [mid, AXIS, LONG, 2. * HALF];
    s.block(RENDER, plan, 0., wall);
    let end = Vec2::new(WEST + LONG, AXIS);
    s.post(RENDER, end, &[(HALF, 0.), (HALF, wall)], 8);
    if ruin {
        burnt(s, RENDER, plan, wall);
        s.strewn(
            STONE,
            [mid, AXIS - 12.5, 40., 5.],
            0.,
            s.steps(16, 10, 6),
            1.,
        );
    } else {
        s.ridged(TILES, [mid, AXIS, LONG + 1., 2. * HALF + 1.2], wall, 10.);
        s.steep(TILES, end, [HALF + 0.6, wall, wall + 10.], 8);
    }
    let n = 6;
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        for (i, u) in bays(LONG, n).enumerate() {
            let at = Vec3::new(mid + u, 3.6, AXIS + side * HALF);
            if !(side < 0. && i == 1) {
                let high = if ruin { 5. } else { 11. };
                s.light(STONE, at - Vec3::Y * 0.3, out, [3.4, high + 0.7], true);
                s.light(
                    if ruin { DARK } else { PANE },
                    at + point(out * 0.05, 0.),
                    out,
                    [2.7, high],
                    true,
                );
            }
            let p = [
                mid + u - 0.5 * LONG / n as f32,
                AXIS + side * (HALF + 0.8),
                1.3,
                2.,
            ];
            s.block(STONE, p, 0., wall - 2.);
            if new {
                s.steep(
                    STONE,
                    Vec2::new(p[0], p[1]),
                    [0.8, wall - 2., wall + 3.6],
                    4,
                );
            }
        }
    }
    for k in [-1.5, -0.5, 0.5, 1.5] {
        let v = Vec2::from_angle(0.25 * PI * k);
        let at = point(end + v * (HALF * 0.924), 3.6);
        if !ruin {
            s.light(PANE, at, v, [2.6, 11.], true);
        }
    }
}

/// Wooden doors that everybody used as a notice board, and since 1858 doors of bronze with the words on.
fn door(s: &mut Site, phase: Option<&str>) {
    let bay = LONG / 6.;
    let at = Vec3::new(WEST + 1.5 * bay, LOW, AXIS - HALF);
    let out = Vec2::NEG_Y;
    s.light(STONE, at, out, [4.6, 7.4], true);
    let up = |d: f32| at - Vec3::Z * d;
    match phase {
        Some("castle") => {
            s.light(OAK, up(0.06), out, [3., 5.4], true);
            if s.near() {
                // The sheet of paper.
                s.square_pane([240, 234, 214], up(0.16) + Vec3::Y * 1.7, out, [0.7, 1.]);
            }
        }
        Some("burnt") => s.light(DARK, up(0.06), out, [3., 5.4], true),
        Some("now") => {
            s.light([214, 178, 92], up(0.06), out, [3.4, 6.4], true);
            s.square_pane(BRONZE, up(0.14), out, [3., 3.7]);
            if s.full() {
                for x in [-1., -0.34, 0.34, 1.] {
                    for k in 0..9 {
                        let p = up(0.18) + Vec3::new(x, 0.5 + 0.33 * k as f32, 0.);
                        s.square_pane([168, 148, 106], p, out, [0.56, 0.1]);
                    }
                }
            }
        }
        _ => s.light(OAK, up(0.06), out, [3., 5.4], true),
    }
}

/// The castle's tower, which was made the church's in 1892: 88 metres, with a hymn round its neck.
fn round(s: &mut Site, phase: Option<&str>) {
    let n = s.steps(24, 16, 10);
    let r = 7.4;
    let p = TOWER;
    s.post(STONE, p, &[(r + 0.6, 0.), (r, 3.), (r, 30.)], n);
    for y in [6., 13., 20., 26.] {
        for i in 0..s.steps(6, 4, 0) {
            let v = radial(i, 6);
            s.light(DARK, point(p + v * r, y), v, [0.9, 2.], false);
        }
    }
    match phase {
        Some("burnt") => {
            s.post(SOOT, p, &[(r - 1.2, 29.8), (r - 1.2, 30.1)], n);
            for i in 0..n {
                let v = radial(i, n) * (r - 0.6);
                let h = [1., 2.4, 0.6, 1.8][i % 4];
                s.block(STONE, [p.x + v.x, p.y + v.y, 1.4, 1.4], 29.6, 30. + h);
            }
        }
        Some("now") => {
            s.post(STONE, p, &[(r, 30.), (r, 50.)], n);
            // "A mighty fortress is our God", in letters a metre high.
            s.post(WHITE, p, &[(r + 0.12, 50.), (r + 0.12, 52.2)], n);
            for i in 0..s.steps(40, 20, 0) {
                let v = radial(i, s.steps(40, 20, 1));
                s.square_pane(DARK, point(p + v * (r + 0.14), 50.5), v, [0.6, 1.2]);
            }
            s.post(STONE, p, &[(r, 52.2), (r + 0.9, 54.), (r + 0.9, 55.4)], n);
            // A crown of stone gables and points round a dark dome.
            for i in 0..8 {
                let v = radial(i, 8);
                let q = p + v * (r + 0.2);
                s.steep(STONE, q, [1., 55.4, 64.], 4);
                let w = Vec2::from_angle(PI * (i as f32 + 0.5) / 4.);
                s.light(STONE, point(p + w * r, 55.4), w, [4., 5.6], true);
                s.light(DARK, point(p + w * (r + 0.06), 55.6), w, [2.4, 4.2], true);
            }
            let dome = [(6.6, 55.4), (6.4, 61.), (5.2, 67.), (3., 72.), (1.9, 75.)];
            s.post(SLATE, p, &dome, s.steps(16, 12, 8));
            s.steep(SLATE, p, [2.2, 75., 88.], 8);
            for y in [32., 40.] {
                for i in 0..s.steps(6, 4, 0) {
                    let v = Vec2::from_angle(PI * (i as f32 + 0.5) / 3.);
                    s.light(DARK, point(p + v * r, y), v, [1.4, 5.6], true);
                }
            }
        }
        _ => {
            s.post(STONE, p, &[(r + 0.6, 30.), (r + 0.6, 32.)], n);
            let cap = [
                (r + 0.4, 32.),
                (6., 36.),
                (3., 39.),
                (2.4, 43.),
                (3., 44.),
                (0., 50.),
            ];
            s.post(COPPER, p, &cap, s.steps(16, 12, 8));
        }
    }
}

/// Three wings of castle, plain since it became a barracks, with a second fat tower at the far corner.
fn castle(s: &mut Site, ruin: bool) {
    let walls = Walls {
        wall: RENDER,
        trim: STONE,
        roof: TILES,
        pane: PANE,
    };
    for (at, yaw, [long, wide]) in [
        (Vec2::new(-15., 5.), 0.5 * PI, [54., 19.]),
        (Vec2::new(0., 25.), 0., [40., 17.]),
    ] {
        s.placed(at, yaw, |s| {
            if ruin {
                s.block(RENDER, [0., 0., long, wide], 0., 11.);
                burnt(s, RENDER, [0., 0., long, wide], 11.);
                windows(
                    s,
                    [0., 0., long, wide],
                    &[[1.8, 2.2], [6.2, 2.2]],
                    (long / 5.) as usize,
                    1.4,
                );
                return;
            }
            Range {
                walls,
                plan: [0., 0., long, wide],
                foot: 0.,
                eaves: 15.,
                ridge: 24.,
                top: Top::Gable,
                rows: &[[1.8, 2.2], [6.2, 2.2], [10.8, 2.]],
                wide: 1.4,
                bay: 5.,
                arched: false,
                dormers: false,
                chimneys: 2,
            }
            .build(s);
        });
    }
    let p = Vec2::new(-25., 38.);
    let n = s.steps(24, 16, 10);
    s.post(STONE, p, &[(7.8, 0.), (7.2, 3.), (7.2, 17.)], n);
    if !ruin {
        s.steep(TILES, p, [7.8, 17., 24.], n);
    }
}
