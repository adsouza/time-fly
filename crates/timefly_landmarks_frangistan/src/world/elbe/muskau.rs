//! The New Castle at Bad Muskau, in the park that Prince Pückler ruined himself for: three wings round a
//! court, burnt in 1945 and red as a raspberry again. `+x` is the court's open side, toward the lake.
use super::*;

const STONE: Colour = [224, 210, 178];
const RASPBERRY: Colour = [186, 78, 76];
const OCHRE: Colour = [220, 190, 124];
/// Each wing's plan.
const WINGS: [([f32; 4], bool); 3] = [
    ([-12.6, 9., 19., 42.], true),
    ([14., -5., 36., 10.4], false),
    ([14., 26., 36., 10.4], false),
];

pub(super) fn castle(s: &mut Site) {
    let phase = s.phase;
    let wall = match phase {
        Some("now") => RASPBERRY,
        Some("ruined") => [178, 150, 122],
        _ => OCHRE,
    };
    let rich = matches!(phase, Some("rich" | "now"));
    s.block(SAND, [15., 10.4, 34., 20.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        for (plan, deep) in WINGS {
            wing(s, wall, plan, deep, phase);
        }
        for (p, r, main) in [
            (Vec2::new(-20., 32.), 4.6, true),
            (Vec2::new(32.4, 30.), 4.6, false),
            (Vec2::new(32.4, -7.), 4.6, false),
        ] {
            round(s, wall, p, [r, if main { 30. } else { 19. }], phase);
        }
        if rich {
            // The hall for parties, on the north.
            s.block(wall, [-1.4, -18.6, 27., 10.8], 0., 9.);
            s.block(STONE, [-1.4, -18.6, 27.6, 11.4], 8.6, 9.2);
            s.block(SLATE, [-1.4, -18.6, 26., 9.8], 9.2, 9.5);
            for x in bays(26., 6) {
                let at = Vec3::new(-1.4 + x, 1.4, -24.);
                s.light(STONE, at - Vec3::Y * 0.2, Vec2::NEG_Y, [2.8, 6.2], false);
                s.light(PANE, at - Vec3::Z * 0.05, Vec2::NEG_Y, [2.1, 5.6], false);
            }
        }
        steps(s, wall, phase != Some("ruined"));
    });
    if phase == Some("ruined") {
        s.strewn(
            [170, 140, 116],
            [14., 10.4, 30., 16.],
            0.,
            s.steps(30, 18, 9),
            1.2,
        );
        for (i, (x, z)) in [(4., 6.), (-13., 12.), (22., 15.), (-10., -2.)]
            .into_iter()
            .enumerate()
        {
            tree(s, Vec2::new(x, z), 6. + 1.4 * i as f32, i);
        }
    }
}

fn wing(s: &mut Site, wall: Colour, [x, z, l, w]: [f32; 4], deep: bool, phase: Option<&str>) {
    let (yaw, long, wide) = if deep { (0.5 * PI, w, l) } else { (0., l, w) };
    s.placed(Vec2::new(x, z), yaw, |s| {
        let plan = [0., 0., long, wide];
        if phase == Some("ruined") {
            s.block(wall, plan, 0., 13.);
            burnt(s, wall, plan, 13.);
            let n = (long / 4.) as usize;
            if s.near() {
                for side in [-1., 1.] {
                    for u in bays(long, n) {
                        for y in [1.6, 6.2, 10.4] {
                            let at = Vec3::new(u, y, side * 0.5 * wide);
                            s.square_pane(DARK, at, Vec2::new(0., side), [1.7, 2.6]);
                        }
                    }
                }
            }
            return;
        }
        let rich = phase != Some("plain");
        Range {
            walls: Walls {
                wall,
                trim: STONE,
                roof: if rich { SLATE } else { TILES },
                pane: PANE,
            },
            plan,
            foot: 0.,
            eaves: 14.,
            ridge: if deep { 23. } else { 20. },
            top: if rich { Top::Mansard } else { Top::Hip },
            rows: &[[1.8, 2.5], [6.2, 2.9], [10.8, 2.2]],
            wide: 1.5,
            bay: 4.,
            arched: false,
            dormers: rich,
            chimneys: 3,
        }
        .build(s);
        if rich {
            for side in [-1., 1.] {
                for u in bays(long, if deep { 3 } else { 2 }) {
                    curly(s, wall, Vec2::new(u, side * 0.5 * wide), side);
                }
            }
        }
    });
}

/// A gable with steps and points, of the 1860s.
fn curly(s: &mut Site, wall: Colour, p: Vec2, side: f32) {
    if !s.near() {
        return;
    }
    for (k, w) in [6.4, 4.4, 2.2].into_iter().enumerate() {
        let y = 14. + 2.5 * k as f32;
        s.block(wall, [p.x, p.y - side * 0.4, w, 1.], y, y + 2.5);
        s.block(
            STONE,
            [p.x, p.y - side * 0.4, w + 0.5, 1.3],
            y + 2.2,
            y + 2.6,
        );
        for u in [-0.5, 0.5] {
            let q = Vec2::new(p.x + u * w, p.y - side * 0.4);
            s.steep(STONE, q, [0.34, y + 2.6, y + 4.4], 4);
        }
        if k < 2 {
            let at = Vec3::new(p.x, y + 0.4, p.y + side * 0.12);
            s.square_pane(PANE, at, Vec2::new(0., side), [1.4, 1.5]);
        }
    }
}

fn round(s: &mut Site, wall: Colour, p: Vec2, [r, top]: [f32; 2], phase: Option<&str>) {
    let n = s.steps(20, 14, 8);
    let ruin = phase == Some("ruined");
    let rich = matches!(phase, Some("rich" | "now"));
    let top = match (ruin, rich) {
        (true, _) => top - 6.,
        (_, true) => top,
        _ => top - 4.,
    };
    s.post(wall, p, &[(r + 0.3, 0.), (r, 1.6), (r, top)], n);
    for y in [2.4, 7., 11.4, 16.4, 21.] {
        if y + 3.6 > top {
            break;
        }
        for i in 0..s.steps(6, 6, 0) {
            let v = Vec2::from_angle(PI * (i as f32 + 0.5) / 3.);
            s.light(
                if ruin { DARK } else { PANE },
                point(p + v * r, y),
                v,
                [1.2, 2.4],
                false,
            );
        }
    }
    if ruin {
        s.post(SOOT, p, &[(r - 0.9, top - 0.2), (r - 0.9, top + 0.06)], n);
        return;
    }
    s.post(STONE, p, &[(r + 0.5, top - 0.8), (r + 0.5, top)], n);
    let cap = [
        (r + 0.4, top),
        (r + 0.1, top + 2.6),
        (0.5 * r, top + 5.),
        (0.3 * r, top + 6.4),
        (0.36 * r, top + 8.),
        (0.05, top + 13.),
    ];
    s.post(
        if rich { SLATE } else { COPPER },
        p,
        &cap,
        s.steps(12, 10, 8),
    );
    s.post(GOLD, p, &[(0.2, top + 12.4), (0.08, top + 14.6)], 5);
}

/// The way in from the court, with two stone lions.
fn steps(s: &mut Site, wall: Colour, whole: bool) {
    let x = -3.;
    s.block(
        wall,
        [x + 2.6, 10.4, 5.4, 7.],
        0.,
        if whole { 9. } else { 6. },
    );
    if whole {
        s.block(STONE, [x + 2.6, 10.4, 6., 7.6], 8.7, 9.3);
    }
    s.light(
        STONE,
        Vec3::new(x + 5.3, LOW, 10.4),
        Vec2::X,
        [3.4, 5.4],
        false,
    );
    s.light(
        DARK,
        Vec3::new(x + 5.36, LOW, 10.4),
        Vec2::X,
        [2.4, 4.6],
        false,
    );
    for side in [-1., 1.] {
        s.block(STONE, [x + 8., 10.4 + side * 3., 2.6, 1.2], 0., 1.6);
        if whole {
            s.block(
                [206, 176, 104],
                [x + 7.8, 10.4 + side * 3., 1.8, 0.7],
                1.6,
                2.4,
            );
            s.block(
                [206, 176, 104],
                [x + 8.7, 10.4 + side * 3., 0.8, 0.9],
                2.,
                3.,
            );
        }
    }
}
