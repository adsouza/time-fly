//! Neuf-Brisach, the last town Vauban drew: forty-eight square blocks in an eight-sided wall, with a
//! second wall of loose pieces round it that make a star.
use super::*;

const WALL: Colour = [178, 112, 92];
const COPING: Colour = [206, 184, 152];
const STREET: Colour = [178, 168, 150];
const LEAF: Colour = [84, 112, 62];
const TRUNK: Colour = [104, 84, 64];
const HOUSES: [Colour; 6] = [
    [226, 208, 170],
    [214, 168, 128],
    [200, 190, 172],
    [222, 188, 150],
    [190, 150, 128],
    [208, 204, 186],
];
const ROOFS: [Colour; 3] = [[150, 86, 66], [134, 78, 62], [166, 98, 74]];
/// How far apart the streets are.
const PITCH: f32 = 70.;
/// How far the inner wall stands from the middle.
const INNER: f32 = 316.;

/// A point `u` out from the middle and `v` along side `k` of the town.
fn on(k: usize, u: f32, v: f32) -> Vec2 {
    let out = Vec2::from_angle(TAU * k as f32 / 8.);
    out * u + out.perp() * v
}

pub(super) fn town(s: &mut Site) {
    ground(s);
    for k in 0..8 {
        inner(s, k);
        outer(s, k);
    }
    for k in 0..4 {
        gate(s, 2 * k);
    }
    square(s);
    for i in 0..8 {
        for j in 0..8 {
            let [x, z] = [i, j].map(|n| PITCH * (n as f32 - 3.5));
            let far = x.abs() + z.abs();
            let church = s.phase != Some("built") && i == 4 && j == 2;
            if (80. ..400.).contains(&far) && !church {
                quarter(s, Vec2::new(x, z), i * 8 + j);
            }
        }
    }
    if s.phase != Some("built") {
        church(s);
    }
}

/// The floor of the ditches and streets, and the slope outside the last ditch.
fn ground(s: &mut Site) {
    let ring = |r: f32| {
        (0..16)
            .map(|i| Vec2::from_angle(TAU * i as f32 / 16.) * r)
            .collect::<Vec<_>>()
    };
    s.polygon(TURF, &ring(590.), 0., LOW);
    let streets: Vec<Vec2> = (0..8).map(|k| on(k, INNER - 16., 125.)).collect();
    s.polygon(STREET, &streets, LOW - 0.1, LOW + 0.06);
    let crest: Vec<Vec2> = (0..8)
        .flat_map(|k| [on(k, 524., -36.), on(k, 524., 36.), on(k, 478., 190.)])
        .collect();
    let n = crest.len();
    for i in 0..n {
        let (a, b) = (crest[i], crest[(i + 1) % n]);
        let far = |p: Vec2| p.normalize() * 586.;
        let slope = [
            point(a, 3.4),
            point(b, 3.4),
            point(far(b), LOW - 0.1),
            point(far(a), LOW - 0.1),
        ];
        face(s.m.part(TURF), &slope, Vec3::Y);
        face(
            s.m.part(COPING),
            &[point(a, 0.3), point(b, 0.3), point(b, 3.4), point(a, 3.4)],
            point(-0.5 * (a + b), 0.),
        );
        let (mid, way) = (0.5 * (a + b), b - a);
        s.placed(mid * 1.02, way.to_angle(), |s| {
            s.m.collide(Vec3::Y * 1.7, Vec3::new(way.length(), 3.2, 14.));
        });
    }
}

/// A wall of brick with a stone edge and grass on the earth behind it. The outline is closed.
fn work(s: &mut Site, outline: &[Vec2], high: f32) {
    s.polygon(WALL, outline, 0.3, high);
    let mid = outline.iter().sum::<Vec2>() / outline.len() as f32;
    if s.near() {
        let lip: Vec<Vec2> = outline
            .iter()
            .map(|p| *p + (*p - mid).normalize_or_zero() * 0.3)
            .collect();
        prism(s.m.part(COPING), &lip, high - 0.5, high + 0.1, true);
    }
    let top: Vec<Vec2> = outline.iter().map(|p| p.lerp(mid, 0.06)).collect();
    prism(s.m.part(TURF), &top, high - 0.2, high + 0.3, true);
}

/// One side of the wall round the town, and the tower on its corner.
fn inner(s: &mut Site, k: usize) {
    let at = |u: f32, v: f32| on(k, u, v);
    let line = [
        at(332., -122.),
        at(326., -60.),
        at(INNER, -57.),
        at(INNER, 57.),
        at(326., 60.),
        at(332., 122.),
        at(300., 116.),
        at(296., -116.),
    ];
    work(s, &line, 8.4);
    let corner = Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.);
    let p = |r: f32, v: f32| corner * r + corner.perp() * v;
    let tower = [
        p(330., -14.),
        p(352., -17.),
        p(362., -19.),
        p(384., 0.),
        p(362., 19.),
        p(352., 17.),
        p(330., 14.),
    ];
    s.polygon(WALL, &tower, 0.3, 10.8);
    let mid = corner * 354.;
    if s.near() {
        let lip: Vec<Vec2> = tower
            .iter()
            .map(|q| *q + (*q - mid).normalize() * 0.35)
            .collect();
        prism(s.m.part(COPING), &lip, 10.2, 11., true);
        for (r, v, side) in [
            (368., 13.4, 1.),
            (374., 8.2, 1.),
            (368., -13.4, -1.),
            (374., -8.2, -1.),
        ] {
            let out = (corner * 0.65 + corner.perp() * side * 0.76).normalize();
            s.light(DARK, point(p(r, v), 6.2), out, [1.6, 1.5], false);
        }
    }
    let top: Vec<Vec2> = tower.iter().map(|q| q.lerp(mid, 0.1)).collect();
    prism(s.m.part(TURF), &top, 10.6, 11.3, true);
}

/// The loose pieces in the ditch: a low one before the wall, an arrow before that, and a wide one round
/// each tower.
fn outer(s: &mut Site, k: usize) {
    let at = |u: f32, v: f32| on(k, u, v);
    work(
        s,
        &[
            at(352., -52.),
            at(388., -52.),
            at(370., 0.),
            at(388., 52.),
            at(352., 52.),
        ],
        3.8,
    );
    work(
        s,
        &[
            at(424., -64.),
            at(436., -66.),
            at(505., 0.),
            at(436., 66.),
            at(424., 64.),
        ],
        5.6,
    );
    let corner = Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.);
    let p = |r: f32, v: f32| corner * r + corner.perp() * v;
    for side in [-1., 1.] {
        let mut wing = vec![
            p(464., 0.),
            p(408., side * 68.),
            p(366., side * 76.),
            p(358., side * 58.),
            p(394., side * 50.),
            p(430., 0.),
        ];
        if side < 0. {
            wing.reverse();
        }
        work(s, &wing, 6.8);
    }
}

/// A gate in the middle of a side, with a bridge to the arrow before it.
fn gate(s: &mut Site, k: usize) {
    let turn = TAU * k as f32 / 8.;
    s.placed(on(k, INNER - 4., 0.), turn, |s| {
        s.block(COPING, [0., 0., 15., 20.], 0.3, 9.6);
        s.taper(ROOFS[1], [0., 0., 16., 21.], 9.6, 13.4, [2., 10.]);
        if s.near() {
            s.block(COPING, [7.7, 0., 0.9, 9.], 0.3, 10.8);
            s.light(DARK, Vec3::new(8.2, 0.7, 0.), Vec2::X, [3.6, 4.6], false);
            s.light(
                DARK,
                Vec3::new(-7.5, 0.7, 0.),
                Vec2::NEG_X,
                [3.6, 4.6],
                false,
            );
            for z in [-3.4, 3.4] {
                s.block(COPING, [8.3, z, 0.8, 1.], 0.3, 8.8);
            }
        }
    });
    let (a, b) = (on(k, INNER + 6., 0.), on(k, 368., 0.));
    s.placed(0.5 * (a + b), turn, |s| {
        s.block(OAK, [0., 0., (b - a).length(), 5.], 2.2, 2.7);
        for x in [-14., 0., 14.] {
            s.block(OAK, [x, 0., 0.7, 4.4], 0.3, 2.2);
        }
    });
}

/// The square with its trees and the king's fountain.
fn square(s: &mut Site) {
    let n = s.steps(12, 12, 6);
    for k in 0..4 {
        let out = Vec2::from_angle(0.5 * PI * k as f32);
        for i in 0..n {
            for row in [50., 58.] {
                let p = out * row + out.perp() * (100. * (i as f32 + 0.5) / n as f32 - 50.);
                s.beam(TRUNK, point(p, LOW), point(p, 4.), 0.22);
                s.post(
                    LEAF,
                    p,
                    &[(1.2, 3.2), (2.9, 5.), (2.6, 7.4), (0., 9.)],
                    s.steps(7, 5, 4),
                );
            }
        }
    }
    let p = Vec2::new(-9., 3.);
    let sides = s.steps(8, 8, 6);
    s.post(COPING, p, &[(4., LOW), (4., 1.7)], sides);
    s.post([112, 146, 150], p, &[(3.6, 1.6), (3.6, 1.75)], sides);
    s.block(COPING, [p.x, p.y, 1.4, 1.4], 1.6, 5.4);
    s.taper(COPING, [p.x, p.y, 1.8, 1.8], 5.4, 7., [0.2, 0.2]);
}

/// One block: houses with their backs to a yard, no two fronts alike.
fn quarter(s: &mut Site, c: Vec2, seed: usize) {
    let half = 0.5 * PITCH - 4.6;
    let cut = s.steps(4, 3, 1);
    for k in 0..4 {
        let out = Vec2::from_angle(0.5 * PI * k as f32);
        let long = if k % 2 == 0 {
            2. * half
        } else {
            2. * half - 23.
        };
        let wide = long / cut as f32;
        for i in 0..cut {
            let hash = seed * 31 + k * 7 + i * 13;
            let v = wide * (i as f32 + 0.5) - 0.5 * long;
            house(
                s,
                [c + out * (half - 5.5) + out.perp() * v, out],
                wide,
                hash,
            );
        }
    }
}

fn house(s: &mut Site, [p, out]: [Vec2; 2], wide: f32, hash: usize) {
    let eaves = LOW + [6.4, 7.2, 9.2, 6.8, 7.8][hash % 5];
    let rise = 3.8 + 0.7 * (hash % 4) as f32;
    let (wall, roof) = (HOUSES[hash % 6], ROOFS[(hash / 5) % 3]);
    let half = [0.5 * wide, 5.5];
    let across = out.perp();
    let at = |a: f32, b: f32, y: f32| point(p + across * a + out * b, y);
    let size = across.abs() * 2. * half[0] + out.abs() * 2. * half[1];
    s.block(wall, [p.x, p.y, size.x, size.y], LOW - 0.2, eaves);
    let part = s.m.part(roof);
    let e = 0.5;
    for side in [-1., 1.] {
        let slope = [
            at(-half[0], side * (half[1] + e), eaves - 0.3),
            at(half[0], side * (half[1] + e), eaves - 0.3),
            at(half[0], 0., eaves + rise),
            at(-half[0], 0., eaves + rise),
        ];
        face(part, &slope, point(out * side, 1.));
    }
    let part = s.m.part(wall);
    for side in [-1., 1.] {
        let gable = [
            at(side * half[0], -half[1], eaves),
            at(side * half[0], half[1], eaves),
            at(side * half[0], 0., eaves + rise),
        ];
        face(part, &gable, point(across * side, 0.));
    }
    s.m.collide(
        point(p, eaves + 0.3 * rise),
        Vec3::new(size.x, 0.6 * rise, size.y),
    );
    if s.full() {
        let part = s.m.part(DARK);
        for i in 0..3 {
            for y in [LOW + 1.1, LOW + 4.3] {
                let a = wide * (i as f32 + 0.5) / 3. - half[0];
                let b = half[1] + 0.05;
                let pane = [
                    at(a - 0.5, b, y),
                    at(a + 0.5, b, y),
                    at(a + 0.5, b, y + 1.5),
                    at(a - 0.5, b, y + 1.5),
                ];
                face(part, &pane, point(out, 0.));
            }
        }
    }
}

/// Saint-Louis, north of the square, with its front to it.
fn church(s: &mut Site) {
    let walls = Walls {
        wall: [216, 186, 160],
        trim: COPING,
        roof: ROOFS[1],
        pane: DARK,
    };
    let nave = Range {
        walls,
        plan: [35., -105., 20., 44.],
        foot: LOW - 0.2,
        eaves: 14.,
        ridge: 22.,
        top: Top::Gable,
        rows: &[[4., 6.4]],
        wide: 2.2,
        bay: 6.6,
        arched: true,
        dormers: false,
        chimneys: 0,
    };
    nave.build(s);
    Range {
        plan: [35., -112., 34., 13.],
        ridge: 20.,
        ..nave
    }
    .build(s);
    s.block(walls.wall, [35., -79.5, 9., 9.], LOW - 0.2, 25.);
    s.block(COPING, [35., -79.5, 9.8, 9.8], 24.4, 25.2);
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(SLATE, [35., -79.5, 9.8, 9.8], 25.2, 34., [0.5, 0.5])
    });
    s.light(DARK, Vec3::new(35., LOW, -75.), Vec2::Y, [3., 5.4], false);
    for (out, c) in [
        (Vec2::Y, Vec2::new(35., -75.)),
        (Vec2::X, Vec2::new(39.5, -79.5)),
        (Vec2::NEG_X, Vec2::new(30.5, -79.5)),
    ] {
        s.light(DARK, point(c, 18.), out, [2.2, 4.4], false);
    }
}
