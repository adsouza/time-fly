//! A cross-section at each bay ties the field, terraces, concourses, skin and roof together.
use super::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Field {
    Soccer,
    Track,
    Baseball,
    Gridiron,
    Cricket,
    Rugby,
    Gaelic,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Roof {
    Open,
    Main,
    Sides,
    Ring,
    Wave,
    Dome,
    Vault,
    Tent,
    Iris,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Face {
    Concrete,
    Piers,
    Glass,
    Brick,
    Truss,
    Louvers,
    Quilted,
    Nest,
    Earth,
}
#[derive(Clone, Copy)]
pub(super) enum Seats {
    Red,
    Green,
    Blue,
    Gold,
    Orange,
    Purple,
    Black,
    White,
}

impl Seats {
    fn rgb(self) -> [u8; 3] {
        match self {
            Self::Red => [187, 40, 47],
            Self::Green => [32, 114, 77],
            Self::Blue => [39, 94, 166],
            Self::Gold => [232, 175, 42],
            Self::Orange => [223, 100, 39],
            Self::Purple => [87, 54, 137],
            Self::Black => [46, 51, 59],
            Self::White => [222, 222, 211],
        }
    }
}

#[derive(Copy, Clone)]
pub(super) struct Plan(
    pub Field,
    pub Roof,
    pub f32,
    pub [u8; 4],
    pub Seats,
    pub Face,
);

#[derive(Clone, Copy)]
pub(super) struct Bay {
    pub front: Vec2,
    pub rim: Vec2,
    pub height: f32,
}

// Sample uniformly in direction, including at the axes of boxy grounds.
pub(super) fn radial(t: f32, power: f32) -> Vec2 {
    let d = Vec2::from_angle(t);
    d / (d.x.abs().powf(power) + d.y.abs().powf(power)).powf(power.recip())
}

pub(super) fn build(id: &str, plan: Plan, half: Vec2, params: &StadiumParams, lod: Lod) -> Model {
    let Plan(field, roof, exponent, heights, seats, face) = plan;
    let power = params.outline_power.unwrap_or(exponent);
    let (inner, inner_power) = match field {
        Field::Track => (Vec2::new(93., 47.), 2.55),
        Field::Cricket => (Vec2::new(88., 76.), 2.0),
        Field::Baseball => (Vec2::new(78., 76.), 2.45),
        Field::Gridiron => (Vec2::new(64., 35.), 5.),
        Field::Gaelic => (Vec2::new(78., 51.), 4.),
        Field::Rugby => (Vec2::new(68., 42.), 5.),
        Field::Soccer => (Vec2::new(61., 42.), 5.),
    };
    let inner = inner.min(half * 0.76);
    let n = segments(lod);
    // The field's own turn within the stands, from the length axis: centre field's bearing.
    let turn = params.field_turn_deg.unwrap_or(0.).to_radians();
    let bays: Vec<_> = (0..n)
        .map(|i| {
            let t = TAU * i as f32 / n as f32;
            // The stands follow the field round, the outer wall the footprint.
            let quarter = (i as f32 * 4. / n as f32 - turn * 4. / TAU).rem_euclid(4.);
            let (q, u) = (quarter as usize % 4, quarter.fract());
            // Box stands meet at a distinct corner. Elliptical bowls flow into one another.
            let blend = if power >= 4.0 {
                ((u - 0.5) * 5. + 0.5).clamp(0., 1.)
            } else {
                u * u * (3. - 2. * u)
            };
            let a = f32::from(heights[q]);
            let height = a + (f32::from(heights[(q + 1) % 4]) - a) * blend;
            let rim = radial(t, power) * half;
            let mut front = radial(t - turn, inner_power) * inner;
            if field == Field::Baseball {
                // Larger outfield, with the plate tucked into the narrower grandstand end.
                front.y *= 0.86 + 0.14 * (t - turn).cos();
            }
            Bay {
                front: Vec2::from_angle(turn).rotate(front),
                rim,
                height,
            }
        })
        .collect();
    let mut m = Model::default();
    fields::draw(&mut m, field, inner, turn, &bays, lod);
    for i in 0..n {
        let (a, b) = (bays[i], bays[(i + 1) % n]);
        let out = at(a.rim + b.rim, 0.).normalize();
        let steps = match lod {
            Lod::Full => 18,
            Lod::Mid => 5,
            Lod::Far => 1,
        };
        let tier = seats.rgb();
        let section = |bay: Bay, j: usize| {
            let u = j as f32 / steps as f32;
            let y = 2.0 + (bay.height - 3.0) * u * (0.76 + 0.24 * u);
            at(bay.front.lerp(bay.rim * 0.97, u), y)
        };
        let (mut p, mut q) = (section(a, 0), section(b, 0));
        let apron = if id == "wrigley-field" && a.front.dot(Vec2::from_angle(turn)) > 0. {
            [30, 84, 42]
        } else {
            CONCRETE
        };
        quad(m.part(apron), [p.with_y(0.), q.with_y(0.), q, p], -out);
        for j in 1..=steps {
            let (r, s) = (section(a, j), section(b, j));
            let aisle = steps > 1 && j % (steps / 3 + 1) == 0;
            let colour = if aisle { CONCRETE } else { tier };
            if lod == Lod::Full && i % 3 == 0 {
                let w = (1.3 / p.distance(q)).min(0.25);
                let d = Vec3::Y * 0.06;
                let up = p.with_y(r.y);
                let vp = q.with_y(s.y);
                quad(
                    m.part(CONCRETE),
                    [up + d, up.lerp(vp, w) + d, r.lerp(s, w) + d, r + d],
                    Vec3::Y,
                );
            }
            if lod == Lod::Full {
                let (up, vp) = (p.with_y(r.y), q.with_y(s.y));
                quad(
                    m.part(if aisle { VOID } else { jitter(tier, 3, 20) }),
                    [p, q, vp, up],
                    -out,
                );
                quad(m.part(colour), [up, vp, s, r], Vec3::Y);
            } else {
                quad(m.part(colour), [p, q, s, r], Vec3::Y - out);
            }
            (p, q) = (r, s);
        }
        quad(
            m.part(CONCRETE),
            [p, q, at(b.rim, b.height), at(a.rim, a.height)],
            Vec3::Y - out,
        );
        facade(&mut m, id, face, [a, b], i, lod);
        if i % 2 == 0 {
            let c = bays[(i + 2) % n];
            let mut lo = a.front;
            let mut hi = a.front;
            for v in [a, b, c] {
                lo = lo.min(v.front).min(v.rim);
                hi = hi.max(v.front).max(v.rim);
            }
            let h = a.height.max(b.height).max(c.height);
            m.collide(at((lo + hi) * 0.5, h * 0.5), at(hi - lo, h));
        }
    }
    if field == Field::Baseball && !matches!(roof, Roof::Dome | Roof::Vault) {
        fields::outfield(&mut m, id, turn, &bays, lod);
    }
    let field_turn = (field == Field::Baseball).then_some(turn);
    roofs::draw(
        &mut m,
        id,
        roof,
        &bays,
        roofs::Ground {
            half,
            top: params.height_m,
            field_turn,
        },
        lod,
    );
    m.batch_flat_parts();
    m
}

const GLASS: [u8; 3] = [62, 86, 106];

fn facade(m: &mut Model, id: &str, face: Face, [a, b]: [Bay; 2], i: usize, lod: Lod) {
    let out = at(a.rim + b.rim, 0.);
    let wall = wall_colour(face, id);
    if lod == Lod::Far {
        quad(m.part(wall), strip(face, [a, b], 0., 1.), out);
        return;
    }
    if face == Face::Quilted {
        quilted(m, [a, b], wall, out, i, lod);
        return;
    }
    banded(m, id, face, [a, b], wall, out, lod);
    if face != Face::Earth
        && (lod == Lod::Full || matches!(face, Face::Piers | Face::Nest | Face::Truss))
    {
        piers(m, id, face, [a, b]);
    }
}

/// The façade's main colour.
fn wall_colour(face: Face, id: &str) -> [u8; 3] {
    use Face::*;
    match face {
        Brick => [152, 78, 58],
        Glass => GLASS,
        Earth => GRASS[0],
        Piers | Concrete => CONCRETE,
        Nest => [125, 45, 43],
        Quilted if id == "lusail-stadium" || id == "gdansk-arena" => [201, 157, 73],
        Quilted if id == "fnb-stadium" => [188, 95, 49],
        Quilted if id == "timsah-arena" => [50, 139, 86],
        Quilted => ROOF,
        _ => CLADDING,
    }
}

/// The point `u` of the way up `bay`'s façade, drawn in from the rim as the face leans.
fn face_point(face: Face, bay: Bay, u: f32) -> Vec3 {
    use Face::*;
    let scale = match face {
        Earth => 1.,
        Quilted => 0.89 + 0.07 * (u * std::f32::consts::PI).sin() + 0.11 * u,
        Nest | Louvers => 0.86 + 0.14 * u,
        _ => 0.94 + 0.06 * u,
    };
    at(bay.rim * scale, bay.height * u)
}

/// The band of the façade between bays `a` and `b` from `u` to `v` of the way up.
fn strip(face: Face, [a, b]: [Bay; 2], u: f32, v: f32) -> [Vec3; 4] {
    [
        face_point(face, a, u),
        face_point(face, b, u),
        face_point(face, b, v),
        face_point(face, a, v),
    ]
}

/// A quilted façade: rows of shallow pyramids in two shades.
fn quilted(m: &mut Model, bays: [Bay; 2], wall: [u8; 3], out: Vec3, i: usize, lod: Lod) {
    let rows = if lod == Lod::Full { 6 } else { 3 };
    for j in 0..rows {
        let [p, q, r, s] = strip(
            Face::Quilted,
            bays,
            j as f32 / rows as f32,
            (j + 1) as f32 / rows as f32,
        );
        let centre = (p + q + r + s) * 0.25 + out.normalize() * 1.6;
        let colour = if (i + j).is_multiple_of(2) {
            wall
        } else {
            jitter(wall, 4, 19)
        };
        for (u, v) in [(p, q), (q, r), (r, s), (s, p)] {
            let mut tri = [u, v, centre];
            if (v - u).cross(centre - u).dot(out) < 0. {
                tri.swap(0, 1);
            }
            m.part(colour).add(&tri, &[[0, 1, 2]]);
        }
    }
}

/// A façade in levels, each a seam (a dark band, the glass's frame) under its wall.
fn banded(m: &mut Model, id: &str, face: Face, bays: [Bay; 2], wall: [u8; 3], out: Vec3, lod: Lod) {
    use Face::*;
    let levels = if face == Louvers && lod == Lod::Full {
        10
    } else {
        3
    };
    let bayt = id == "al-bayt-stadium";
    let seam = match face {
        _ if bayt => VOID,
        Earth => wall,
        Glass => CLADDING,
        _ => VOID,
    };
    let share = if face == Glass || face == Louvers {
        0.17
    } else {
        0.36
    };
    for j in 0..levels {
        let u = j as f32 / levels as f32;
        let v = (j + 1) as f32 / levels as f32;
        let split = u + (v - u) * share;
        quad(m.part(seam), strip(face, bays, u, split), out);
        quad(
            m.part(if bayt { ROOF } else { wall }),
            strip(face, bays, split, v),
            out,
        );
    }
}

/// The pier at bay `a`, with a truss or nest's diagonals to `b`.
fn piers(m: &mut Model, id: &str, face: Face, [a, b]: [Bay; 2]) {
    use Face::*;
    let radius = match face {
        // SkyDome has 1.05 m between its wall and the surveyed pad on the long axis.
        Piers if id == "toronto-skydome" => 1.0,
        Piers => 1.55,
        _ => 0.65,
    };
    let pt = |bay, u| face_point(face, bay, u);
    m.part(CONCRETE).prism(pt(a, 0.), pt(a, 1.), radius);
    if matches!(face, Truss | Nest) {
        m.part(ROOF).prism(pt(a, 0.), pt(b, 1.), radius);
        if face == Nest {
            m.part(CLADDING).prism(pt(b, 0.), pt(a, 1.), 1.45);
        }
    }
}
