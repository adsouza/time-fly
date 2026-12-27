//! Playing surfaces sized to the available infield, with painted lines above the turf.
use super::modern::{Bay, Field};
use super::*;
use std::f32::consts::TAU;

const CHALK: [u8; 3] = [241, 240, 216];
const CLAY: [u8; 3] = [186, 117, 72];
/// The mound's drier clay, a shade paler than the infield's so it shows from the air.
const Y: f32 = PITCH_TOP_M + 0.06;

fn mark(m: &mut Model, a: Vec2, b: Vec2) {
    line(m, a, b, 0.16, Y);
}

fn patch(m: &mut Model, centre: Vec2, size: Vec2, colour: [u8; 3], y: f32) {
    let Vec2 { x, y: z } = size;
    quad(
        m.part(colour),
        [vec2(-x, -z), vec2(x, -z), vec2(x, z), vec2(-x, z)].map(|p| at(centre + p, y)),
        Vec3::Y,
    );
}

pub(super) fn draw(m: &mut Model, field: Field, inner: Vec2, turn: f32, bays: &[Bay], lod: Lod) {
    use Field::*;
    let mut edge: Vec<_> = bays.iter().map(|b| b.front).collect();
    let track = field == Track;
    fan(
        m.part(if track { TRACK } else { GRASS[0] }),
        Vec2::ZERO,
        &edge,
        GROUND_TOP_M,
    );
    if track {
        for p in &mut edge {
            *p *= (inner - Vec2::splat(8.)) / inner;
        }
        fan(m.part(GRASS[0]), Vec2::ZERO, &edge, GROUND_TOP_M + 0.07);
    }
    match field {
        Baseball => diamond(m, inner, turn, &edge, lod),
        Cricket => cricket(m, &edge, lod),
        _ if lod != Lod::Far => pitch(m, field, inner, lod),
        _ => {}
    }
}

/// The ball field: home plate at the grandstand's end, the infield true to size where the
/// ground holds it, the foul lines out to the stands and the clay track under the fence.
fn diamond(m: &mut Model, inner: Vec2, turn: f32, edge: &[Vec2], lod: Lod) {
    let n = edge.len();
    let track = m.part(CLAY);
    for i in 0..n {
        let (a, b) = (edge[i], edge[(i + 1) % n]);
        let inside = |p: Vec2| p * (1. - WARNING_TRACK_M / p.length());
        quad(
            track,
            [a, b, inside(b), inside(a)].map(|p| at(p, GROUND_TOP_M + 0.05)),
            Vec3::Y,
        );
    }
    let ground = BallField {
        plate: Vec2::from_angle(turn) * -inner.x * 0.65,
        out: Vec2::from_angle(turn),
        scale: inner.min_element().min(76.) / 76.,
        foul_m: inner.y * 1.1,
    };
    ground.draw(m, PITCH_TOP_M, lod);
}

/// The clay track's width (m) that tells a fielder the fence is near.
const WARNING_TRACK_M: f32 = 4.6;
pub(crate) use timefly_landmarks_kit::stadium::BallField;

/// A chalk line from `a` to `b`, `half` metres either side of its middle.
fn line(m: &mut Model, a: Vec2, b: Vec2, half: f32, y: f32) {
    let edge = (b - a).normalize_or_zero().perp() * half;
    quad(
        m.part(CHALK),
        [a - edge, b - edge, b + edge, a + edge].map(|p| at(p, y)),
        Vec3::Y,
    );
}

/// The wicket's strip, the boundary rope inside the stands' front and the creases.
fn cricket(m: &mut Model, edge: &[Vec2], lod: Lod) {
    let n = edge.len();
    patch(m, Vec2::ZERO, vec2(12., 3.7), SAND, PITCH_TOP_M);
    if lod != Lod::Far {
        for i in 0..n {
            mark(m, edge[i] * 0.93, edge[(i + 1) % n] * 0.93);
        }
        for x in [-10., 10.] {
            mark(m, vec2(x, -2.), vec2(x, 2.));
        }
    }
}

/// A rectangular pitch: its mown stripes, touch and goal lines, halfway line and the
/// markings and goals of its code.
fn pitch(m: &mut Model, field: Field, inner: Vec2, lod: Lod) {
    use Field::*;
    let size = match field {
        Gridiron => vec2(54.86, 24.38),
        Rugby => vec2(59., 35.),
        Gaelic => vec2(70., 43.),
        _ => vec2(52.5, 34.),
    };
    let Vec2 { x, y: z } = size.min(
        inner
            * if field == Track {
                vec2(0.58, 0.68)
            } else {
                vec2(0.86, 0.81)
            },
    );
    let stripes = if lod == Lod::Full { 12 } else { 4 };
    for i in 0..stripes {
        let w = x / stripes as f32;
        patch(
            m,
            vec2(-x + w * (2 * i + 1) as f32, 0.),
            vec2(w, z),
            GRASS[i % 2],
            PITCH_TOP_M,
        );
    }
    for s in [-1., 1.] {
        mark(m, vec2(s * x, -z), vec2(s * x, z));
        mark(m, vec2(-x, s * z), vec2(x, s * z));
        if matches!(field, Soccer | Track | Gaelic) {
            penalty_area(m, s, x, lod);
        }
    }
    mark(m, vec2(0., -z), vec2(0., z));
    match field {
        Soccer | Track => {
            for i in 0..24 {
                let p = |j| Vec2::from_angle(TAU * j as f32 / 24.) * 9.15;
                mark(m, p(i), p(i + 1));
            }
        }
        Gridiron | Rugby => {
            for s in [-1., 1.] {
                posts(m, field, s, x, z, lod);
            }
        }
        _ => {}
    }
}

/// The penalty area at end `s` of a pitch reaching `x` along, and its goal at full detail.
fn penalty_area(m: &mut Model, s: f32, x: f32, lod: Lod) {
    let u = s * (x - 16.5);
    mark(m, vec2(u, -20.), vec2(u, 20.));
    for v in [-20., 20.] {
        mark(m, vec2(u, v), vec2(s * x, v));
    }
    if lod == Lod::Full {
        let post = |v| vec3(s * x, Y + 2.44, v);
        let b = m.part(CHALK);
        b.prism(post(-3.66), post(3.66), 0.14);
        for v in [-3.66, 3.66] {
            b.prism(post(v).with_y(Y), post(v), 0.14);
        }
    }
}

/// End `s` of a gridiron or rugby pitch: the yard lines (gridiron), the goal line and, at full
/// detail, the posts.
fn posts(m: &mut Model, field: Field, s: f32, x: f32, z: f32, lod: Lod) {
    use Field::*;
    let cross = |m: &mut Model, u: f32| mark(m, vec2(u, -z), vec2(u, z));
    let goal = s * x * 5. / 6.;
    if field == Gridiron {
        for i in 1..5 {
            cross(m, s * x * i as f32 / 6.);
        }
    }
    cross(m, goal);
    if lod == Lod::Full {
        let post = |v| vec3(if field == Gridiron { s * x } else { goal }, Y + 3., v);
        let b = m.part([242, 194, 52]);
        b.prism(post(-2.8), post(2.8), 0.17);
        if field == Gridiron {
            b.prism(post(0.).with_y(Y), post(0.), 0.2);
        }
        for v in [-2.8, 2.8] {
            b.prism(
                if field == Rugby {
                    post(v).with_y(Y)
                } else {
                    post(v)
                },
                post(v) + Vec3::Y * 7.,
                0.15,
            );
        }
    }
}

/// The low outfield bleachers carry the board opposite home plate, where the field is `turn`ed.
pub(super) fn outfield(m: &mut Model, id: &str, turn: f32, bays: &[Bay], lod: Lod) {
    if id.is_empty() {
        return;
    }
    let n = bays.len();
    let centre = bays[(turn / TAU * n as f32).round().rem_euclid(n as f32) as usize % n];
    let manual = id == "wrigley-field";
    let board = if manual { [38, 83, 68] } else { [34, 43, 55] };
    let face = Quat::from_rotation_y(-turn);
    let p = at(centre.rim * 0.92, centre.height + 7.);
    let on = |x: f32, y: f32, z: f32| p + face * vec3(x, y, z);
    let size = vec3(1.8, 10., if manual { 23. } else { 32. });
    m.part(board).cuboid(p, size, face);
    m.collide(
        p,
        (face * size.with_z(0.)).abs() + (face * Vec3::Z * size.z).abs(),
    );
    for s in [-1., 1.] {
        let foot = on(0., 0., s * 8.);
        m.part(STEEL).prism(foot.with_y(0.), foot, 0.65);
    }
    if lod == Lod::Full {
        let trim = m.part(CHALK);
        for j in -2..=2 {
            trim.cuboid(
                on(-0.94, j as f32 * 1.8, 0.),
                vec3(0.12, 0.18, size.z - 2.),
                face,
            );
        }
        if manual {
            for z in [-7., 0., 7.] {
                let pole = on(0., 0., z);
                trim.prism(pole, pole + Vec3::Y * 11., 0.15);
                trim.cuboid(on(0., 10., z + 1.5), vec3(0.1, 1.5, 3.), face);
            }
        }
    }
}
