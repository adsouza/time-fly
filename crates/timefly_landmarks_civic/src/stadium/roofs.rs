//! Canopies follow the changing height of each stand. Enclosed grounds span the
//! entire field. Their roof surface and highest collider share the same crown.
use super::modern::{Bay, Roof};
use super::*;
use std::f32::consts::{PI, TAU};

/// The ground a roof stands on: its half extents, its given height, and which way a ballpark's
/// field is turned in it.
pub(super) struct Ground {
    pub half: Vec2,
    pub top: Option<f32>,
    pub field_turn: Option<f32>,
}

pub(super) fn draw(m: &mut Model, id: &str, roof: Roof, bays: &[Bay], ground: Ground, lod: Lod) {
    use Roof::*;
    let Ground {
        half,
        top,
        field_turn,
    } = ground;
    let n = bays.len();
    let h = bays.iter().map(|b| b.height).fold(0., f32::max);
    match roof {
        // Its panels are drawn apart (`crate::skydome`), on this ring.
        Dome if id == crate::skydome::VENUE => {
            for i in 0..n {
                let foot = |b: &Bay, y: f32| at(b.rim, y);
                let (a, b) = (&bays[i], &bays[(i + 1) % n]);
                let eave = crate::skydome::EAVE_M;
                quad(
                    m.part(STEEL),
                    [
                        foot(a, a.height),
                        foot(b, b.height),
                        foot(b, eave),
                        foot(a, eave),
                    ],
                    at(a.rim + b.rim, 0.),
                );
            }
        }
        Dome | Vault | Iris | Tent => {
            let rise = match roof {
                Vault => 0.20,
                Tent => 0.15,
                _ => 0.30,
            };
            let top = top.unwrap_or(h + 3. + half.y * rise).max(h + 3.);
            closed(m, id, roof, bays, top, lod);
            // Nobody sees who plays under it.
            m.infields.clear();
            m.collide(Vec3::Y * top * 0.5, at(half * 2., top));
        }
        Open => {}
        _ => {
            for i in 0..n {
                let t = TAU * (i as f32 + 0.5) / n as f32;
                if covered(id, roof, t, field_turn) {
                    canopy(m, id, roof, bays, i, lod);
                }
            }
        }
    }
    features(m, id, roof, bays, half, h, lod);
}

/// The back (rim) and front edges of the canopy over the start of bay `i`, the Wave and
/// Munich's roofs rising and falling round the ground.
fn pitch(id: &str, roof: Roof, bays: &[Bay], i: usize) -> (Vec3, Vec3) {
    use Roof::*;
    let n = bays.len();
    let b = bays[i % n];
    let t = TAU * i as f32 / n as f32;
    let wave = match roof {
        Wave => 4. * (4. * t).cos() + 4.,
        Main if id == "munich-olympic-stadium" => 10. * (8. * t).cos() + 10.,
        _ => 0.,
    };
    let reach = match roof {
        Main | Sides => 0.38,
        Wave => 0.24,
        _ => 0.21,
    };
    (
        at(b.rim, b.height + 4. + wave),
        at(b.front.lerp(b.rim, reach), b.height + 2. + wave * 0.5),
    )
}

/// Whether the stand at angle `t` round the ground has a canopy over it.
///
/// A ballpark's main stand is the one behind home plate, away from where its field is turned.
fn covered(id: &str, roof: Roof, t: f32, field_turn: Option<f32>) -> bool {
    use Roof::*;
    match roof {
        Main if id == "munich-olympic-stadium" => t.sin() < 0.,
        Main if field_turn.is_some() => (t - field_turn.unwrap_or(0.)).cos() < -0.25,
        Main => t.sin() < -0.82,
        Sides => t.sin().abs() > 0.69,
        _ => true,
    }
}

/// The cantilevered canopy over bay `i`: its sheet, underside and edges, the beams at full
/// detail, the columns holding it (with the masts some grounds raise above) and its box.
fn canopy(m: &mut Model, id: &str, roof: Roof, bays: &[Bay], i: usize, lod: Lod) {
    let (a, p) = pitch(id, roof, bays, i);
    let (b, q) = pitch(id, roof, bays, i + 1);
    let under = Vec3::Y * 0.9;
    let paint = if id == "beijing-national-stadium" {
        CLADDING
    } else {
        ROOF
    };
    quad(m.part(paint), [a, b, q, p], Vec3::Y);
    quad(
        m.part(ROOF_UNDER),
        [a - under, b - under, q - under, p - under],
        -Vec3::Y,
    );
    quad(
        m.part(STEEL),
        [p, q, q - under, p - under],
        -(p + q).with_y(0.),
    );
    quad(
        m.part(CLADDING),
        [a, b, b - under, a - under],
        (a + b).with_y(0.),
    );
    if lod == Lod::Full {
        let beam = m.part(CLADDING);
        beam.prism(a, p, 0.34);
        beam.prism(a.lerp(p, 0.78), b.lerp(q, 0.78), 0.42);
    }
    if lod == Lod::Full || i.is_multiple_of(2) {
        columns(m, id, roof, bays, i, [a, b, p], under);
    }
    let lo = a.min(b).min(p).min(q) - under;
    let hi = a.max(b).max(p).max(q);
    m.collide((lo + hi) * 0.5, hi - lo);
}

/// The steel holding bay `i`'s canopy (rim `a`, next rim `b`, front `p`): a column and a
/// strut, a mast and its stays where the ground has them, Beijing's nest of beams.
fn columns(
    m: &mut Model,
    id: &str,
    roof: Roof,
    bays: &[Bay],
    i: usize,
    [a, b, p]: [Vec3; 3],
    under: Vec3,
) {
    let steel = m.part(STEEL);
    let base = a.with_y(bays[i].height - 1.);
    steel.prism(base, a, 0.7);
    steel.prism(base, p - under, 0.48);
    if id == "old-trafford" || id == "westfalenstadion" || id == "lumen-field" {
        let high = a + Vec3::Y * 7.;
        steel.prism(a, high, 0.67);
        steel.prism(high, p, 0.44);
        steel.prism(high, b, 0.42);
    }
    if id == "beijing-national-stadium" {
        let end = pitch(id, roof, bays, i + 5).1;
        steel.prism(a + Vec3::Y, end + Vec3::Y, 1.35);
        steel.prism(p + Vec3::Y, pitch(id, roof, bays, i + 2).0 + Vec3::Y, 1.);
    }
}

/// What some grounds raise beside or over their roof: arches, a tower, masts, Stadium 974's
/// containers, or floodlight pylons. `h` is the highest stand.
fn features(m: &mut Model, id: &str, roof: Roof, bays: &[Bay], half: Vec2, h: f32, lod: Lod) {
    use Roof::*;
    let n = bays.len();
    match id {
        "wembley-stadium" => arch(m, half, 133., -0.57, 47., lod),
        "moses-mabhida-stadium" => arch(m, half, 106., 0., 36., lod),
        "khalifa-international-stadium" | "estadio-nilton-santos" => {
            for s in [-1., 1.] {
                arch(m, half, 71., s * 0.78, 36., lod);
            }
        }
        "helsinki-olympic-stadium" | "estadio-centenario" | "stadio-artemio-franchi" => {
            tower(m, id, half);
        }
        "bc-place"
        | "westfalenstadion"
        | "king-fahd-sports-city"
        | "mbombela-stadium"
        | "melbourne-cricket-ground"
        | "millennium-stadium"
        | "toyota-stadium"
        | "rheinenergie-stadion"
        | "hard-rock-stadium"
        | "alamodome"
        | "stade-de-france" => masts(m, id, roof, bays, h, lod),
        "stadium-974" if lod != Lod::Far => containers(m, bays),
        _ if !id.is_empty() && matches!(roof, Open | Main | Sides) && lod != Lod::Far => {
            for j in 0..4 {
                let b = bays[(2 * j + 1) * n / 8];
                let p = at(b.rim, b.height + 18.);
                m.part(STEEL).prism(p.with_y(0.), p, 0.78);
                m.part(CLADDING)
                    .cuboid(p, vec3(8., 4., 1.), Quat::from_rotation_y(p.x.atan2(p.z)));
            }
        }
        _ => {}
    }
}

/// The tower at the back of the far stand.
fn tower(m: &mut Model, id: &str, half: Vec2) {
    let top = match id {
        "helsinki-olympic-stadium" => 72.,
        "estadio-centenario" => 92.,
        _ => 55.,
    };
    let p = vec3(0., top * 0.5, half.y - 2.);
    let size = vec3(6., top, 8.);
    m.part(CONCRETE).cuboid(p, size, Quat::IDENTITY);
    m.collide(p, size);
    m.part(VOID)
        .cuboid(p.with_y(top - 3.), vec3(6.5, 2., 8.5), Quat::IDENTITY);
}

/// Masts round the rim holding the roof up on stays (Melbourne's are light towers).
fn masts(m: &mut Model, id: &str, roof: Roof, bays: &[Bay], h: f32, lod: Lod) {
    let n = bays.len();
    let count = match id {
        "bc-place" | "king-fahd-sports-city" => 24,
        "mbombela-stadium" | "stade-de-france" => 18,
        "westfalenstadion" => 8,
        "melbourne-cricket-ground" => 6,
        _ => 4,
    };
    let paint = if id == "westfalenstadion" {
        [243, 194, 37]
    } else {
        ROOF
    };
    for j in 0..count {
        let i = (2 * j + 1) * n / (2 * count);
        let (a, p) = pitch(id, roof, bays, i);
        let top = a.with_y(if id == "melbourne-cricket-ground" {
            80.
        } else {
            h + 25.
        });
        m.part(paint).prism(a.with_y(0.), top, 1.35);
        if id == "melbourne-cricket-ground" {
            m.part(STEEL).cuboid(
                top,
                vec3(10., 10., 2.),
                Quat::from_rotation_y(a.x.atan2(a.z)),
            );
        } else if lod != Lod::Far {
            m.part(STEEL).prism(top, p, 0.38);
        }
    }
}

/// Stadium 974's shipping containers stacked five high round the rim.
fn containers(m: &mut Model, bays: &[Bay]) {
    let n = bays.len();
    let colours = [
        [193, 68, 42],
        [31, 102, 142],
        [235, 173, 66],
        [48, 125, 101],
    ];
    for (i, bay) in bays.iter().enumerate() {
        let q = bays[(i + 1) % n].rim;
        let d = q - bay.rim;
        for j in 0..5 {
            let p = at((q + bay.rim) * 0.5, 3. + j as f32 * 5.);
            m.part(colours[(i * 3 + j) % 4]).cuboid(
                p,
                vec3(d.length() * 0.93, 4.6, 4.),
                Quat::from_rotation_y(-d.y.atan2(d.x)),
            );
        }
    }
}

fn arch(m: &mut Model, half: Vec2, height: f32, offset: f32, eave: f32, lod: Lod) {
    let n = segments(lod) / 2;
    let point = |i: usize| {
        let t = PI * i as f32 / n as f32;
        let lean = if height == 133. { 0.26 * t.sin() } else { 0. };
        let x = if offset == 0. {
            half.x * 0.98
        } else if height == 133. {
            half.x * 0.92
        } else {
            half.x * 0.72
        };
        vec3(
            x * t.cos(),
            3.3 + (height - 3.3) * t.sin(),
            half.y * (offset - lean),
        )
    };
    for p in [point(0), point(n)] {
        m.part(CONCRETE)
            .cuboid(p.with_y(2.), vec3(8., 4., 8.), Quat::IDENTITY);
    }
    for i in 0..n {
        let (a, b) = (point(i), point(i + 1));
        let radius = if height == 133. { 3.3 } else { 2. };
        if lod == Lod::Full {
            let frame = m.part(ROOF);
            let chord = |k: usize| {
                let t = TAU * k as f32 / 3.;
                let normal = (b - a).cross(Vec3::Z).normalize();
                (normal * t.sin() + Vec3::Z * t.cos()) * radius
            };
            for k in 0..3 {
                frame.prism(a + chord(k), b + chord(k), 0.72);
                frame.prism(a + chord(k), b + chord(k + 1), 0.4);
            }
        } else {
            m.part(ROOF).prism(a, b, radius);
        }
        m.collide((a + b) * 0.5, (b - a).abs() + Vec3::splat(2. * radius));
        if a.y > eave + 9. && lod != Lod::Far {
            for s in [-1., 1.] {
                if offset != 0. && s * offset < 0. {
                    continue;
                }
                let z = half.y * s * 0.82 * (1. - (a.x / half.x).powi(2)).sqrt();
                m.part(CLADDING).prism(a, vec3(a.x * 0.9, eave, z), 0.35);
            }
        }
    }
}

fn closed(m: &mut Model, id: &str, roof: Roof, bays: &[Bay], top: f32, lod: Lod) {
    let rings = match lod {
        Lod::Full => 12,
        Lod::Mid => 6,
        Lod::Far => 3,
    };
    let n = bays.len();
    let point = |i: usize, j: usize| {
        let b = bays[i % n];
        let t = TAU * i as f32 / n as f32;
        let r = 1. - j as f32 / rings as f32;
        let mut p = b.rim * r * 1.005;
        let rise = match roof {
            Roof::Vault => (1. - r.powi(4)).sqrt() * (1. - 0.48 * (r * t.sin()).powi(2)),
            Roof::Tent => 1. - r + 0.46 * r * (4. * t).cos().abs(),
            Roof::Iris => {
                p = Vec2::from_angle((1. - r) * 0.86).rotate(p);
                1. - r * r
            }
            _ => (1. - r * r).sqrt(),
        };
        let base = b.height + 3.;
        at(p, base + (top - base) * rise)
    };
    for i in 0..n {
        let (p, q) = (point(i, 0), point(i + 1, 0));
        quad(
            m.part(STEEL),
            [
                p.with_y(bays[i].height),
                q.with_y(bays[(i + 1) % n].height),
                q,
                p,
            ],
            (p + q).with_y(0.),
        );
        for j in 0..rings {
            let (a, b, c, d) = (
                point(i, j),
                point(i + 1, j),
                point(i + 1, j + 1),
                point(i, j + 1),
            );
            let colour = match roof {
                Roof::Iris if (i * 8 / n).is_multiple_of(2) => [125, 140, 150],
                Roof::Tent if j == 0 => VOID,
                Roof::Vault if j >= rings / 2 => [159, 191, 206],
                _ if i % 2 == 0 => ROOF,
                _ => [218, 222, 223],
            };
            if j + 1 == rings {
                m.part(colour).add(&[a, c, b], &[[0, 1, 2]]);
            } else {
                quad(m.part(colour), [a, b, c, d], Vec3::Y);
            }
            if lod == Lod::Far {
                continue;
            }
            if roof == Roof::Iris && i % (n / 8) == 0 || id == "kingdome" && i % 2 == 0 {
                m.part(STEEL).prism(a, d, 0.68);
            }
            // The sliding panels' seams.
            if roof == Roof::Vault {
                panel_seams(m, [a, b, c, d], bays[0].rim.x, top);
            }
        }
    }
}

/// The steel where the sliding panels' seams (`x` at -0.55, 0 and 0.55 of `half_x`) cross the
/// roof panel `[a, b, c, d]`, kept under the crown `top`.
fn panel_seams(m: &mut Model, [a, b, c, d]: [Vec3; 4], half_x: f32, top: f32) {
    for x in [-0.55, 0., 0.55] {
        let x = x * half_x;
        let cut =
            |u: Vec3, v: Vec3| ((u.x < x) != (v.x < x)).then(|| u.lerp(v, (x - u.x) / (v.x - u.x)));
        for [u, v, w] in [[a, b, c], [a, c, d]] {
            let mut hits = [cut(u, v), cut(v, w), cut(w, u)].into_iter().flatten();
            if let (Some(p), Some(q)) = (hits.next(), hits.next())
                && p.distance(q) > 0.01
            {
                m.part(STEEL).prism(
                    p.with_y(p.y.min(top - 0.55)),
                    q.with_y(q.y.min(top - 0.55)),
                    0.54,
                );
            }
        }
    }
}
