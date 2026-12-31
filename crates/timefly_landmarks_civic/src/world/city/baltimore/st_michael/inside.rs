//! The painted inside: a blue dome with its saints between the windows, four pillars, white
//! round bays to the east and west, and an orange sanctuary behind a carved screen of icons.
use super::icons::{BLUE, HALO, RED, Who, icon};
use super::*;
use crate::models::Collider;
use crate::ornament::{Faces, Quarter, lining};

pub(super) const CREAM: Colour = [232, 218, 190];
const WHITE: Colour = [240, 236, 226];
const DAY: Colour = [250, 252, 246];
const SKY: Colour = [74, 156, 200];
const ORANGE: Colour = [226, 152, 84];
const AMBER: Colour = [204, 122, 50];
const TEAL: Colour = [46, 122, 122];
const CARVED: Colour = [150, 82, 36];
const PEW: Colour = [104, 60, 32];
const CARPET: Colour = [132, 26, 34];
const TILE: Colour = [196, 184, 162];
const FLAME: Colour = [255, 236, 190];
const CLOTH: Colour = [228, 236, 230];

/// Where the screen of icons stands, how thick it is, and half its width between the pillars.
const SCREEN: [f32; 2] = [-5., -4.7];
const WING: f32 = DRUM[1];
/// The step up to the altar, and its front.
const DAIS: f32 = FLOOR + 0.3;
const STEP: f32 = -3.6;
/// The royal doors stand open: half their width, and their head over the step.
const ROYAL: [f32; 2] = [0.8, 3.];

/// The windows of the `k`th tower: the way each looks, its size and its sill.
pub(super) fn windows(k: usize) -> Vec<(f32, [f32; 2], f32)> {
    let turns = [-0.87, 0., 0.87].map(|t| PI / 2. + t);
    let (size, sill) = if k == 0 {
        ([0.95, 3.8], 9.2)
    } else {
        ([1.1, 3.4], 6.2)
    };
    let seen = turns.into_iter().filter(|t| k != 2 || *t != PI / 2.);
    seen.map(|t| (t, size, sill)).collect()
}

/// The dome's inner radius at height `y`.
pub(super) fn dome(y: f32) -> f32 {
    let t = ((y - GREAT_EAVES) / (CROWN - GREAT_EAVES)).clamp(0., 1.);
    DRUM[1] * (1. - t * t).sqrt()
}

pub(super) fn draw(s: &mut Site) {
    let full = s.full();
    let m = &mut s.m;
    floors(m);
    for (k, yaw) in SIDES.into_iter().enumerate() {
        let mut bay = Model::default();
        round_bay(&mut bay, k, full);
        crossing_side(&mut bay);
        m.extend_placed(bay, Vec2::ZERO, yaw);
    }
    pillars(m);
    great_dome(m, full);
    iconostasis(m, full);
    sanctuary(m, full);
    pews(m, full);
    walls(m, full);
    lights(m, full);
}

fn floors(m: &mut Model) {
    solid_box(m, TILE, v(-HALL, 0., -HALL), v(HALL, FLOOR, HALL));
    solid_box(m, TILE, v(-HALL, FLOOR, -HALL), v(HALL, DAIS, STEP));
    for (k, yaw) in SIDES.into_iter().enumerate() {
        let mut bay = Model::default();
        let half = ROUND[1] + 0.1;
        let curve = (0..=12).map(|i| v2(0., TOWER) + Vec2::from_angle(PI * i as f32 / 12.) * half);
        let ring: Vec<Vec2> = [v2(-half, HALL), v2(half, HALL)]
            .into_iter()
            .chain(curve)
            .collect();
        let top = if k == 2 { DAIS } else { FLOOR };
        prism(bay.part(TILE), &ring, 0., top, false);
        bay.collide(v(0., top / 2., 9.5), v(5., top, 4.8));
        m.extend_placed(bay, Vec2::ZERO, yaw);
    }
    // The red carpet, from the doors to the step.
    let aisle = Panel::floor(v(0., FLOOR, 0.), Vec3::Z);
    aisle.fill(m, CARPET, 0.02, v2(-0.8, STEP), v2(0.8, 11.6));
    let up = Panel::floor(v(0., DAIS, 0.), Vec3::Z);
    up.fill(m, CARPET, 0.02, v2(-3.4, SCREEN[1]), v2(3.4, STEP));
}

/// The lining of the north tower: straight sides from the hall to its middle, a half round
/// beyond, and a vault and half dome over them.
fn round_bay(m: &mut Model, k: usize, full: bool) {
    let c = v2(0., TOWER);
    let r = ROUND[1];
    let south = k == 2;
    let (low, high) = if south { (ORANGE, SKY) } else { (WHITE, SKY) };
    let n = if full { 24 } else { 12 };
    let (foot, top) = (FLOOR, SPRING);
    // At the doors' tower the wall opens under the lintel of the doorway.
    let gap = PI / 6.;
    if k == 0 {
        let door = [DOOR[1], top];
        shell::arc(m, low, c, [0., PI], n, &door.map(|y| (r, y)), true);
        let jamb = [foot, DOOR[1]].map(|y| (r, y));
        for ends in [[0., PI / 2. - gap], [PI / 2. + gap, PI]] {
            shell::arc(m, low, c, ends, n / 3, &jamb, true);
        }
        // The vestibule's ceiling and cheeks, from the round wall to the portal.
        let half = r * gap.sin();
        let z = [TOWER + r * gap.cos() - 0.1, PORTAL[0] + 0.05];
        for side in [-1., 1.] {
            let cheek = Panel::wall(v(side * half, 0., 0.), Vec3::X * -side);
            let ends = [side * z[0], side * z[1]];
            let (lo, hi) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
            cheek.fill(m, low, 0., v2(lo, foot), v2(hi, DOOR[1]));
        }
        let over = Panel::ceiling(v(0., DOOR[1], 0.), Vec3::Z);
        over.fill(m, low, 0., v2(-half, z[0]), v2(half, z[1]));
    } else {
        shell::arc(m, low, c, [0., PI], n, &[(r, foot), (r, top)], true);
    }
    for side in [-1f32, 1.] {
        let cheek = Panel::wall(v(side * r, 0., 0.), Vec3::X * -side);
        let ends = [side * HALL, side * TOWER];
        let (lo, hi) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
        cheek.fill(m, low, 0., v2(lo, foot), v2(hi, top));
        let mid = (HALL + TOWER) / 2.;
        let at = v(side * (r + 0.2), (foot + top) / 2., mid);
        m.collide(at, v(0.4, top - foot, TOWER - HALL));
    }
    let faces = Faces::Toward(v(0., SPRING, HALL));
    let gold = |i: usize, j: usize, q: Quarter| match (i + j, q) {
        (_, Quarter::Foot) if j == 0 => HALO,
        (t, Quarter::Head) if t % 3 == 0 => HALO,
        _ => high,
    };
    let vault = |u: f32, w: f32| {
        let q = Vec2::from_angle(PI * u) * r;
        v(q.x, SPRING + q.y, HALL + (TOWER - HALL) * w)
    };
    lining(m, [12, 2], &vault, faces, &gold);
    let conch = |u: f32, w: f32| {
        let round = Vec2::from_angle(PI * u) * r * (PI / 2. * w).cos();
        v(round.x, SPRING + r * (PI / 2. * w).sin(), TOWER + round.y)
    };
    lining(m, [n, 6], &conch, faces, &gold);
    // What the fly bumps into over the half dome.
    for j in 0..5 {
        let y = 0.5 * j as f32;
        let inner = (r * r - (y + 0.25).powi(2)).max(0.).sqrt();
        let high = [SPRING + y, SPRING + y + 0.5];
        ring(m, c, [0., PI], 8, [inner, ROUND[0]], high);
        for side in [-1., 1.] {
            let x = side * (inner + ROUND[0]) / 2.;
            let mid = v(x, SPRING + y + 0.25, (HALL + TOWER) / 2.);
            m.collide(mid, v(ROUND[0] - inner, 0.5, TOWER - HALL));
        }
    }
    m.collide(v(0., SPRING + r + 0.2, TOWER - 0.2), v(5., 0.4, 5.));
    for (turn, [wide, high], sill) in windows(k) {
        let out = Vec2::from_angle(turn);
        let p = Panel::wall(point(c + out * r, sill), point(-out, 0.));
        let high = high.min(SPRING - 0.1 - sill);
        if high > 0.6 {
            p.paint(m, TRIM, 0.09, &arched(wide.min(0.9), high, 6));
            let glass = arched(wide.min(0.9) - 0.16, high - 0.08, 6);
            p.placed(v2(0., 0.04), 1.).paint(m, DAY, 0.11, &glass);
        }
    }
    if south {
        let back = Panel::wall(v(0., 8.3, TOWER + r - 0.35), Vec3::NEG_Z);
        icons::glory(m, &back, 1.25, 0.);
        return;
    }
    if k == 0 || !full {
        return;
    }
    // Saints on the plaster under the windows and beside them.
    for (i, turn) in [-1.25, -0.43, 0.43, 1.25].into_iter().enumerate() {
        let out = Vec2::from_angle(PI / 2. + turn);
        let p = Panel::wall(point(c + out * (r - 0.12), 2.1), point(-out, 0.));
        icons::saint(m, &p.placed(Vec2::ZERO, 2.7), 2 * k + i, 0.05);
    }
}

/// The north arch of the crossing, from pillar to pillar, painted on its face to the nave.
fn crossing_side(m: &mut Model) {
    let half = DRUM[1];
    let arch =
        |u: f32| (u.abs() < half).then(|| [ARCHES, ARCHES + (half * half - u * u).max(0.).sqrt()]);
    let edge = DRUM[0];
    let us = shell::samples([-edge, edge], 0., half, 16);
    let plan = |u: f32| [v2(u, edge), v2(u, half)];
    let paint = [CREAM, ORANGE, CREAM];
    let top = |_: f32| CEILING;
    screen(m, paint, &us, &plan, ARCHES, &top, &arch);
    // The aisle's blue ceiling.
    let over = Panel::ceiling(v(0., CEILING, 0.), Vec3::Z);
    over.fill(m, SKY, 0.02, v2(-HALL, edge), v2(HALL, HALL));
}

/// The pillars, sheathed in gold and white mosaic.
fn pillars(m: &mut Model) {
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let (a, b) = (v2(x, z) * DRUM[1], v2(x, z) * DRUM[0]);
        let (lo, hi) = (a.min(b), a.max(b));
        solid_box(m, WHITE, point(lo, FLOOR), point(hi, ARCHES));
        let wide = v2(0.1, 0.1);
        deco_box(
            m,
            HALO,
            point(lo - wide, ARCHES - 0.5),
            point(hi + wide, ARCHES),
        );
        deco_box(
            m,
            CARVED,
            point(lo - wide, FLOOR),
            point(hi + wide, FLOOR + 1.),
        );
        // The bands of gold tesserae that climb them.
        let slim = v2(0.012, 0.012);
        for i in 0..6 {
            let y = 2. + i as f32;
            deco_box(m, HALO, point(lo - slim, y), point(hi + slim, y + 0.12));
        }
    }
}

/// The pendentives, the drum with its windows and saints, and the starry dome.
fn great_dome(m: &mut Model, full: bool) {
    let half = DRUM[1];
    let ball = half * 2f32.sqrt();
    let eye = v(0., ARCHES, 0.);
    let cells = if full { [12, 6] } else { [8, 3] };
    for k in 0..4 {
        let turn = PI / 2. * k as f32;
        // The sphere through the four arches' feet and crowns, between two of the arches.
        let at = |u: f32, w: f32| {
            let t = PI / 2. * u;
            let low = half / t.cos().max(t.sin());
            let h = (ball * ball - low * low).max(0.).sqrt();
            let h = h + (half - h) * w;
            let r = (ball * ball - h * h).sqrt();
            point(Vec2::from_angle(turn + t) * r, ARCHES + h)
        };
        let paint = |i: usize, j: usize, q: Quarter| match q {
            Quarter::Foot | Quarter::Head if (i + j).is_multiple_of(2) => TEAL,
            Quarter::On if (i + j).is_multiple_of(3) => HALO,
            Quarter::Back => ORANGE,
            _ => AMBER,
        };
        lining(m, cells, &at, Faces::Toward(eye), &paint);
        let out = Vec2::from_angle(turn + PI / 4.);
        for i in 0..4 {
            let y = 1. + 0.8 * i as f32;
            let r = (ball * ball - y * y).sqrt();
            m.colliders.push(Collider {
                shell: None,
                yaw: -out.to_angle(),
                centre: point(out * (r + ball) / 2., ARCHES + y),
                half: v((ball - r) / 2. + 0.05, 0.4, (ball - r).max(0.1)),
            });
        }
        if full {
            // One of the four evangelists.
            let mid = at(0.5, 0.35);
            let toward = (eye - mid).normalize();
            let right = Vec3::Y.cross(toward).normalize();
            let p = Panel {
                at: mid + toward * 0.12,
                right,
                up: toward.cross(right),
            };
            let p = p.placed(v2(0., -0.55), 1.7);
            icons::saint(m, &p, k + 2, 0.03);
        }
    }
    let n = 4 * cells[0];
    let c = Vec2::ZERO;
    let drum = [(half, DRUM_Y), (half, GREAT_EAVES)];
    shell::arc(m, SKY, c, [0., TAU], n, &drum, true);
    for y in [DRUM_Y, GREAT_EAVES - 0.25] {
        let band = [(half - 0.06, y), (half - 0.06, y + 0.4)];
        shell::arc(m, HALO, c, [0., TAU], n, &band, true);
        let line = [(half - 0.08, y + 0.13), (half - 0.08, y + 0.27)];
        shell::arc(m, RED, c, [0., TAU], n, &line, true);
    }
    let shell = |u: f32, w: f32| {
        let y = GREAT_EAVES + (CROWN - GREAT_EAVES) * (PI / 2. * w).sin();
        point(Vec2::from_angle(TAU * u) * half * (PI / 2. * w).cos(), y)
    };
    let stars = |i: usize, j: usize, q: Quarter| match (i % 4, q) {
        (0, _) => HALO,
        (2, Quarter::Foot | Quarter::Head) if j % 2 == 1 => HALO,
        _ => SKY,
    };
    let rows = if full { 7 } else { 4 };
    lining(m, [n, rows], &shell, Faces::Toward(v(0., 18., 0.)), &stars);
    let top = Panel::ceiling(v(0., CROWN - 0.16, 0.), Vec3::NEG_Z);
    icons::glory(m, &top, 1.1, 0.);
    m.collide(v(0., CROWN + 0.2, 0.), v(4., 0.5, 4.));
    for i in 0..16 {
        let out = radial(i, 16);
        let p = Panel::wall(point(out * half, DRUM_Y + 0.9), point(-out, 0.));
        if i % 2 == 1 {
            p.paint(m, WHITE, 0.1, &arched(0.95, 4.9, 6));
            p.placed(v2(0., 0.12), 1.)
                .paint(m, DAY, 0.13, &arched(0.7, 4.65, 6));
        } else if full {
            icons::saint(m, &p.placed(v2(0., 0.3), 4.4), i / 2, 0.12);
        }
    }
}

/// The carved screen: icons between twisted columns, a frieze of feasts, and the Last Supper
/// over the royal doors, which stand open.
fn iconostasis(m: &mut Model, full: bool) {
    const HEAD: f32 = DAIS + 3.6;
    let half = ROYAL[0];
    let door = |u: f32| {
        (u.abs() < half).then(|| {
            let rise = (half * half - u * u).max(0.).sqrt();
            [DAIS, DAIS + ROYAL[1] - half + rise]
        })
    };
    let us = shell::samples([-WING, WING], 0., half, 8);
    let paint = [CARVED; 3];
    let plan = |u: f32| [v2(u, SCREEN[1]), v2(u, SCREEN[0])];
    screen(m, paint, &us, &plan, DAIS, &|_| HEAD, &door);
    // The crest: a round pediment over the doors and one to each side.
    for (x, r) in [(0., 1.75), (-2.95, 0.95), (2.95, 0.95)] {
        let us = shell::samples([x - r, x + r], x, r, 12);
        let top = |u: f32| HEAD + 0.75 * (r * r - (u - x).powi(2)).max(0.).sqrt() + 0.05;
        let plan = |u: f32| [v2(u, SCREEN[1] - 0.05), v2(u, SCREEN[0] + 0.05)];
        screen(m, paint, &us, &plan, HEAD, &top, &|_| None);
        let tip = Panel::wall(v(x, HEAD + 0.75 * r, SCREEN[1] - 0.05), Vec3::Z);
        icons::cross(m, &tip, GILT, 0.5);
    }
    let face = Panel::wall(v(0., DAIS, SCREEN[1]), Vec3::Z);
    let gold = [GILT, HALO];
    if !full {
        for x in [-3.6, -2.55, -1.4, 1.4, 2.55, 3.6] {
            face.placed(v2(x, 0.35), 1.)
                .paint(m, HALO, 0.03, &arched(0.8, 2.3, 4));
        }
        return;
    }
    let rows = [
        (-1.4, [0.98, 2.6], Who::Mother),
        (1.4, [0.98, 2.6], Who::Saint(0)),
        (-2.55, [0.8, 2.1], Who::Angel(3)),
        (2.55, [0.8, 2.1], Who::Angel(6)),
        (-3.62, [0.95, 2.4], Who::Saint(5)),
        (3.62, [0.95, 2.4], Who::Angel(0)),
    ];
    for (x, size, who) in rows {
        icon(m, &face.placed(v2(x, 0.3), 1.), size, gold, who);
    }
    for x in [-4.2, -3.05, -1.98, -0.86, 0.86, 1.98, 3.05, 4.2] {
        let c = v2(x, SCREEN[1] + 0.07);
        let post = [0., 0.25, 0.3, 1.4, 1.45, 2.85, 2.95, 3.].map(|y| y + DAIS);
        let wide = [0.1, 0.1, 0.06, 0.07, 0.1, 0.06, 0.1, 0.1];
        let line: Vec<_> = wide.into_iter().zip(post).collect();
        lathe_sides(m.part(GILT), c, &line, 6, 0.);
    }
    // The feasts, small and round, along the frieze.
    face.fill(m, GILT, 0.02, v2(-WING, 3.02), v2(WING, 3.06));
    face.fill(m, GILT, 0.02, v2(-WING, 3.52), v2(WING, 3.58));
    for i in 0..14 {
        let x = 0.6 * (i as f32 - 6.5);
        let c = v2(x, 3.29);
        face.star(m, HALO, 0.03, c, [0.21; 2], 6);
        let robe = [BLUE, RED, TEAL][i % 3];
        face.star(m, robe, 0.05, c, [0.17; 2], 6);
        face.star(m, CREAM, 0.07, c + v2(0., 0.03), [0.07; 2], 5);
    }
    let high = face.placed(v2(0., HEAD - DAIS + 0.1), 1.);
    let field = |r: f32| -> Vec<Vec2> {
        (0..=10)
            .map(|k| Vec2::from_angle(PI * k as f32 / 10.) * v2(r, 0.72 * r))
            .collect()
    };
    high.paint(m, SKY, 0., &field(1.55));
    icons::supper(m, &high, 2.9);
    for x in [-2.95, 2.95] {
        let small = high.placed(v2(x, 0.), 1.);
        small.paint(m, HALO, 0., &field(0.75));
        icons::saint(m, &small.placed(v2(0., 0.02), 0.52), 3, 0.03);
    }
    // The leaves of the royal doors, folded back into the sanctuary.
    for side in [-1., 1.] {
        let leaf = Panel::wall(
            v(side * (half - 0.03), DAIS, SCREEN[0] - 0.4),
            Vec3::X * -side,
        );
        for out in [leaf, Panel::wall(leaf.at, Vec3::X * side)] {
            out.fill(m, GILT, 0.02, v2(-0.38, 0.), v2(0.38, 1.7));
            icons::saint(m, &out.placed(v2(0., 0.3), 1.2), 1, 0.03);
        }
    }
}

/// The altar under its lights, and the orange walls to each side of the arch.
fn sanctuary(m: &mut Model, full: bool) {
    let z = -8.2;
    solid_box(
        m,
        CLOTH,
        v(-0.9, DAIS, z - 0.6),
        v(0.9, DAIS + 1.05, z + 0.6),
    );
    deco_box(
        m,
        GILT,
        v(-0.95, DAIS + 1., z - 0.65),
        v(0.95, DAIS + 1.08, z + 0.65),
    );
    let house = v2(0., z - 0.2);
    let gilt = [
        (0.25, 1.08),
        (0.25, 1.6),
        (0.32, 1.65),
        (0.1, 2.),
        (0., 2.2),
    ];
    let gilt = gilt.map(|(r, y)| (r, DAIS + y));
    lathe_sides(m.part(GILT), house, &gilt, 6, 0.);
    for x in [-0.6, 0.6] {
        for k in -1..=1 {
            let c = v2(x + 0.13 * k as f32, z);
            let stick = [(0.03, 1.08), (0.03, 1.55), (0., 1.65)].map(|(r, y)| (r, DAIS + y));
            lathe_sides(m.part(FLAME), c, &stick, 4, 0.);
        }
    }
    let wall = Panel::wall(v(0., 0., -HALL), Vec3::Z);
    for side in [-1f32, 1.] {
        let x = [side * (ROUND[1] + 0.05), side * HALL];
        let (lo, hi) = (x[0].min(x[1]), x[0].max(x[1]));
        wall.fill(m, ORANGE, 0.02, v2(lo, DAIS), v2(hi, CEILING));
        if full {
            for i in 0..3 {
                let at = v2(side * (3.35 + 1.25 * i as f32), 5.6);
                let who = Who::Saint(i + if side > 0. { 3 } else { 0 });
                icon(m, &wall.placed(at, 1.), [1.15, 2.9], [TEAL, HALO], who);
            }
        }
        // The side altars before the pillars, under their own great icons.
        let c = side * 6.1;
        let near = Panel::wall(v(c, DAIS, SCREEN[1]), Vec3::Z);
        let board = [
            v(c - 0.85, DAIS, SCREEN[0]),
            v(c + 0.85, DAIS + 3.1, SCREEN[1]),
        ];
        solid_box(m, CARVED, board[0], board[1]);
        let who = if side > 0. {
            Who::Mother
        } else {
            Who::Angel(3)
        };
        icon(
            m,
            &near.placed(v2(0., 1.), 1.),
            [1.6, 2.9],
            [CARVED, SKY],
            who,
        );
        solid_box(
            m,
            CLOTH,
            v(c - 0.8, DAIS, SCREEN[1]),
            v(c + 0.8, DAIS + 0.95, SCREEN[1] + 0.6),
        );
    }
}

/// Two blocks of oak pews, with the carpet between them.
fn pews(m: &mut Model, full: bool) {
    for i in 0..8 {
        let z = -1.9 + 1.05 * i as f32;
        for side in [-1f32, 1.] {
            let x = [side * 1., side * 4.2];
            let (lo, hi) = (x[0].min(x[1]), x[0].max(x[1]));
            let y = FLOOR;
            m.collide(v((lo + hi) / 2., y + 0.45, z + 0.2), v(hi - lo, 0.9, 0.5));
            deco_box(m, PEW, v(lo, y + 0.4, z), v(hi, y + 0.46, z + 0.42));
            deco_box(m, PEW, v(lo, y + 0.3, z + 0.4), v(hi, y + 0.95, z + 0.46));
            if full {
                for x in [lo, hi - 0.07] {
                    deco_box(m, WOOD, v(x, y, z - 0.05), v(x + 0.07, y + 0.75, z + 0.5));
                }
            }
        }
    }
}

/// Plaster walls beside the arches: murals to the east and west, and flags by the pillars.
fn walls(m: &mut Model, full: bool) {
    if !full {
        return;
    }
    for side in [-1f32, 1.] {
        let wall = Panel::wall(v(side * HALL, 0., 0.), Vec3::X * -side);
        for (i, u) in [-4.4, 4.4].into_iter().enumerate() {
            let p = wall.placed(v2(u, 4.4), 1.);
            let who = Who::Saint(i + if side > 0. { 4 } else { 6 });
            icon(m, &p, [2.1, 4.4], [BLUE, WHITE], who);
        }
        // A banner on its staff, and the flags of the two countries.
        let foot = v(side * 4.8, DAIS, STEP + 0.1);
        deco_box(m, WOOD, foot - v(0.02, 0., 0.02), foot + v(0.02, 2.6, 0.02));
        let cloth = Panel::wall(foot + v(-side * 0.2, 1., 0.03), Vec3::Z);
        let (lo, hi) = (v2(-0.2, 0.), v2(0.2, 1.5));
        if side < 0. {
            cloth.fill(m, [58, 116, 196], 0., v2(0., 0.), hi);
            cloth.fill(m, [246, 208, 60], 0., lo, v2(0., 1.5));
        } else {
            for i in 0..7 {
                let x = lo.x + 0.4 * i as f32 / 7.;
                let stripe = if i % 2 == 0 { RED } else { WHITE };
                cloth.fill(m, stripe, 0., v2(x, 0.), v2(x + 0.4 / 7., 1.5));
            }
            cloth.fill(m, [40, 52, 108], 0.01, v2(0., 0.9), hi);
        }
    }
    // Over the doors.
    let north = Panel::wall(v(0., 0., HALL), Vec3::NEG_Z);
    for u in [-4.6, 4.6] {
        icon(
            m,
            &north.placed(v2(u, 4.4), 1.),
            [2.1, 4.4],
            [BLUE, WHITE],
            Who::Angel(1),
        );
    }
}

/// The two chandeliers before the bays, and the light in each part of the church.
fn lights(m: &mut Model, full: bool) {
    let hall = [
        v(-HALL - 0.2, FLOOR - 0.1, SCREEN[0]),
        v(HALL + 0.2, CEILING + 0.6, HALL + 0.2),
    ];
    for side in [-1., 1.] {
        let c = v2(side * 6.1, 0.);
        let y = 7.2;
        let rod = v(0.02, 0., 0.02);
        deco_box(m, GILT, point(c, y) - rod, point(c, CEILING) + rod);
        let bowl = [
            (0.05, y - 0.5),
            (0.3, y - 0.35),
            (0.75, y),
            (0.7, y + 0.1),
            (0.1, y + 0.3),
            (0.05, y + 0.9),
        ];
        lathe_sides(m.part(GILT), c, &bowl, 10, 0.);
        let n = if full { 14 } else { 7 };
        for (r, y) in [(0.78, y + 0.1), (0.42, y + 0.32)] {
            for i in 0..n {
                let at = c + radial(i, n) * r;
                let bulb = [(0.03, y), (0.07, y + 0.1), (0., y + 0.3)];
                lathe_sides(m.part(FLAME), at, &bulb, 4, 0.);
            }
        }
        m.collide(point(c, y), v(1.5, 0.8, 1.5));
        m.light(point(c, y - 0.8), 8., hall);
    }
    let r = ROUND[1] + 0.1;
    for out in [Vec2::X, Vec2::NEG_X, Vec2::NEG_Y] {
        let aside = out.perp().abs() * r;
        let (near, far) = (out * HALL, out * (TOWER + r));
        let (lo, hi) = (near.min(far) - aside, near.max(far) + aside);
        let bay = [point(lo, FLOOR - 0.1), point(hi, SPRING + r)];
        m.light(point(out * 8.2, 6.5), 5., bay);
    }
    let apse = [
        v(-HALL - 0.2, FLOOR, -HALL - 0.1),
        v(HALL + 0.2, CEILING + 0.1, SCREEN[1]),
    ];
    for x in [-4.8, 4.8] {
        m.light(v(x, 7.5, -5.4), 5., apse);
    }
    let porch = [v(-r, FLOOR - 0.1, HALL), v(r, SPRING + r, PORTAL[0] + 0.5)];
    m.light(v(0., 6., 8.8), 5., porch);
    let half = DRUM[1] + 0.2;
    let dome = [v(-half, ROOF + 0.35, -half), v(half, CROWN + 0.1, half)];
    m.light(v(0., 17., 0.), 6., dome);
}
