//! Three neighbouring Shanghai skyscrapers. Profiles use metres in the landmark frame.
use super::castles::{block, round, taper};
use super::models::{Lod, Model, text};
use super::parts::{face, prism, triangulate, wire};
use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};
use std::sync::LazyLock;

type Colour = [u8; 3];
const GLASS: Colour = [98, 139, 156];
const SILVER: Colour = [183, 190, 185];
const DARK: Colour = [65, 97, 111];
const FRAME: Colour = [148, 124, 97];
const STEEL: Colour = [157, 166, 163];

#[derive(Deserialize)]
struct Section {
    y: f32,
    outline: Vec<[f32; 2]>,
}
#[derive(Deserialize)]
struct Survey {
    shanghai: Vec<Section>,
    crown: Vec<Vec<[f32; 2]>>,
    jin_base: Vec<[f32; 2]>,
    jin_shaft: Vec<[f32; 2]>,
}
static SURVEY: LazyLock<Survey> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/landmarks/lujiazui-towers.json"))
        .expect("Lujiazui mapped profiles")
});

fn point(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

fn cap(m: &mut Model, c: Colour, ring: &[Vec2], y: f32, normal: Vec3) {
    let mesh = m.part(c);
    for [a, b, d] in triangulate(ring) {
        face(
            mesh,
            &[point(ring[a], y), point(ring[b], y), point(ring[d], y)],
            normal,
        );
    }
}

/// Boxes follow the polygon's intersections with a row, preserving space at its corners.
fn colliders(m: &mut Model, ring: &[Vec2], bottom: f32, top: f32) {
    let min = ring.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let max = ring.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    let depth = (max - min) / 8.;
    for row in 0..8 {
        let z = min + (row as f32 + 0.5) * depth;
        let mut cuts = Vec::new();
        for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            if (a.y > z) != (b.y > z) {
                cuts.push(a.x + (b.x - a.x) * ((z - a.y) / (b.y - a.y)));
            }
        }
        cuts.sort_by(f32::total_cmp);
        for &[lo, hi] in cuts.as_chunks::<2>().0 {
            m.collide(
                Vec3::new((lo + hi) * 0.5, (bottom + top) * 0.5, z),
                Vec3::new(hi - lo, top - bottom, depth),
            );
        }
    }
}

fn sides(m: &mut Model, colour: Colour, a: &[Vec2], b: &[Vec2], y: f32, top: f32) {
    let centre = a.iter().copied().sum::<Vec2>() / a.len() as f32;
    let mesh = m.part(colour);
    for i in 0..a.len() {
        let j = (i + 1) % a.len();
        let normal = (a[i] + a[j]) * 0.5 - centre;
        face(
            mesh,
            &[
                point(a[i], y),
                point(a[j], y),
                point(b[j], top),
                point(b[i], top),
            ],
            point(normal, 0.),
        );
    }
}

fn mix(a: &[Vec2], b: &[Vec2], t: f32) -> Vec<Vec2> {
    a.iter().zip(b).map(|(&u, &v)| u.lerp(v, t)).collect()
}

fn foundation(m: &mut Model, size: f32, resumed: bool) {
    block(m, [142, 140, 126], Vec2::ZERO, 0., 1.1, Vec2::splat(size));
    for x in [-0.32, 0., 0.32] {
        for z in [-0.32, 0., 0.32] {
            let p = Vec2::new(x, z) * size;
            round(m, FRAME, p, &[(1.3, 1.1), (1.3, 3.5)], 8);
        }
    }
    if resumed {
        block(m, FRAME, Vec2::ZERO, 1.1, 11., Vec2::new(16., 11.));
    }
}

fn shanghai(m: &mut Model, lod: Lod, frame: bool) {
    let step = match lod {
        Lod::Full => 1,
        Lod::Mid => 2,
        Lod::Far => 3,
    };
    let section = |p: &Section| {
        p.outline
            .iter()
            .step_by(step)
            .map(|v| Vec2::from_array(*v))
            .collect::<Vec<_>>()
    };
    let limit = if frame { 580. } else { 590. };
    for pair in SURVEY.shanghai.windows(2) {
        let y = pair[0].y;
        if y >= limit {
            break;
        }
        let top = pair[1].y.min(limit);
        let a = section(&pair[0]);
        let b = mix(&a, &section(&pair[1]), (top - y) / (pair[1].y - y));
        let c = if frame && y >= 540. { FRAME } else { GLASS };
        sides(m, c, &a, &b, y, top);
        if y == 0. {
            cap(m, c, &a, y, Vec3::NEG_Y);
        }
        if top == limit {
            cap(m, SILVER, &b, top, Vec3::Y);
        }
        let slices = ((top - y) / 25.).ceil() as usize;
        for i in 0..slices {
            let t = i as f32 / slices as f32;
            let u = (i + 1) as f32 / slices as f32;
            colliders(
                m,
                &mix(&a, &b, (t + u) * 0.5),
                y + (top - y) * t,
                y + (top - y) * u,
            );
        }
        // Three seam lines spiral along the rounded triangular enclosure in every LOD.
        let spacing = if lod == Lod::Full { 3 } else { a.len() / 3 };
        for i in (0..a.len()).step_by(spacing) {
            wire(
                m.part(SILVER),
                point(a[i], y),
                point(b[i], top),
                if lod == Lod::Far { 0.65 } else { 0.34 },
            );
        }
        if lod != Lod::Far {
            let floor_step = if lod == Lod::Full { 6.0 } else { 16.0 };
            let mut trim = y + floor_step;
            while trim < top {
                let ring: Vec<_> = mix(&a, &b, (trim - y) / (top - y))
                    .into_iter()
                    .map(|p| p * 1.003)
                    .collect();
                sides(m, [119, 150, 159], &ring, &ring, trim - 0.4, trim);
                trim += floor_step;
            }
        }
    }
    if frame {
        return;
    }
    // Actual roof part footprints on three sides carry the asymmetrical glazed parapet.
    for (i, raw) in SURVEY.crown.iter().enumerate() {
        let ring: Vec<_> = raw.iter().copied().map(Vec2::from_array).collect();
        let (lo, hi) = [(590., 603.), (603., 617.), (617., 632.)][i];
        let first = ring[0];
        let far = ring.iter().map(|p| p.distance(first)).fold(0., f32::max);
        let rim: Vec<_> = ring
            .iter()
            .map(|p| point(*p, lo + (hi - lo) * p.distance(first) / far))
            .collect();
        for j in 0..ring.len() {
            let k = (j + 1) % ring.len();
            face(
                m.part([137, 164, 172]),
                &[point(ring[j], 589.8), point(ring[k], 589.8), rim[k], rim[j]],
                point((ring[j] + ring[k]) * 0.5, 0.),
            );
            if lod != Lod::Far {
                wire(m.part(SILVER), rim[j], rim[k], 0.35);
            }
        }
        for [a, b, c] in triangulate(&ring) {
            face(m.part(SILVER), &[rim[a], rim[b], rim[c]], Vec3::Y);
        }
        colliders(m, &ring, 590., (lo + hi) * 0.5);
    }
}

/// Intersection of the square base (seen on its diagonal) and a pair of tapering faces.
fn swfc_plan(depth: f32) -> Vec<Vec2> {
    let x = 42.4;
    let shoulder = x - depth;
    [
        (-x, 0.),
        (-shoulder, -depth),
        (shoulder, -depth),
        (x, 0.),
        (shoulder, depth),
        (-shoulder, depth),
    ]
    .map(|(a, b)| Vec2::new(a, b))
    .to_vec()
}

fn financial(m: &mut Model, lod: Lod, unfinished: bool) {
    // The 60 m square reaches its two opposite corners throughout the height;
    // the other two are cut away, starting 250 m below the 430 m sill.
    for (y, top, d0, d1) in [(0., 180., 42.3, 42.3), (180., 430., 42.3, 19.)] {
        let a = swfc_plan(d0);
        let b = swfc_plan(d1);
        sides(m, DARK, &a, &b, y, top);
        if y == 0. {
            cap(m, DARK, &a, y, Vec3::NEG_Y);
        }
        if top == 430. {
            cap(m, STEEL, &b, top, Vec3::Y);
        }
        for i in 0..8 {
            let t = (i as f32 + 0.5) / 8.;
            colliders(
                m,
                &mix(&a, &b, t),
                y + (top - y) * i as f32 / 8.,
                y + (top - y) * (i + 1) as f32 / 8.,
            );
        }
        for i in 0..a.len() {
            wire(m.part(SILVER), point(a[i], y), point(b[i], top), 0.5);
        }
        if lod != Lod::Far {
            let increment = if lod == Lod::Full { 8. } else { 24. };
            let mut h = y + increment;
            while h < top {
                let ring: Vec<_> = mix(&a, &b, (h - y) / (top - y))
                    .into_iter()
                    .map(|v| v * 1.003)
                    .collect();
                sides(m, GLASS, &ring, &ring, h - 0.5, h);
                h += increment;
            }
        }
    }
    // Both faces of the opening follow OSM parts 279942893–279942901.
    for sign in [-1., 1.] {
        let arm = |depth: f32, inner: f32| {
            [
                (inner, -depth),
                (42.4 - depth, -depth),
                (42.4, 0.),
                (42.4 - depth, depth),
                (inner, depth),
            ]
            .map(|(x, z)| Vec2::new(sign * x, z))
        };
        let a = arm(19., 16.3);
        let b = arm(8., 27.4);
        sides(
            m,
            if unfinished { FRAME } else { GLASS },
            &a,
            &b,
            430.,
            470.,
        );
        for i in 0..8 {
            colliders(
                m,
                &mix(&a, &b, (i as f32 + 0.5) / 8.),
                430. + 5. * i as f32,
                435. + 5. * i as f32,
            );
        }
        for i in [0, 4] {
            wire(m.part(SILVER), point(a[i], 430.), point(b[i], 470.), 0.55);
        }
    }
    let bridge = swfc_plan(8.);
    let ridge = swfc_plan(0.5);
    sides(
        m,
        if unfinished { FRAME } else { SILVER },
        &bridge,
        &ridge,
        470.,
        492.,
    );
    cap(m, DARK, &bridge, 470., Vec3::NEG_Y);
    cap(m, SILVER, &ridge, 492., Vec3::Y);
    colliders(m, &bridge, 470., 480.);
    colliders(m, &mix(&bridge, &ridge, 0.7), 480., 492.);
}

fn jin_mao(m: &mut Model, lod: Lod) {
    let pts = |p: &[[f32; 2]]| p.iter().copied().map(Vec2::from_array).collect::<Vec<_>>();
    let base = pts(&SURVEY.jin_base);
    let shaft = pts(&SURVEY.jin_shaft);
    prism(m.part(STEEL), &base, 0., 35., true);
    colliders(m, &base, 0., 35.);
    // Diminishing pagoda setbacks, with horizontal floor bands and bright external ribs.
    let mut y = 35.;
    for (top, scale) in [
        (128., 1.),
        (195., 0.94),
        (247., 0.87),
        (286., 0.79),
        (314., 0.71),
        (334., 0.63),
        (348., 0.56),
    ] {
        let ring: Vec<_> = shaft.iter().map(|p| p * scale).collect();
        prism(m.part([121, 145, 151]), &ring, y, top, true);
        colliders(m, &ring, y, top);
        let rim: Vec<_> = ring.iter().map(|p| p * 1.035).collect();
        prism(m.part(SILVER), &rim, top - 1.5, top, true);
        if lod != Lod::Far {
            let mut band = y + 5.;
            while band < top {
                let strip: Vec<_> = ring.iter().map(|p| p * 1.005).collect();
                sides(m, DARK, &strip, &strip, band - 0.5, band);
                band += if lod == Lod::Full { 4.3 } else { 13. };
            }
        }
        for i in (0..ring.len()).step_by(if lod == Lod::Full { 1 } else { 3 }) {
            wire(m.part(SILVER), point(ring[i], y), point(ring[i], top), 0.55);
        }
        y = top;
    }
    // The crown's four mapped faces rise 34 m from the last occupied floor.
    taper(
        m,
        STEEL,
        Vec2::ZERO,
        348.,
        382.,
        Vec2::splat(42.),
        Vec2::splat(9.),
    );
    round(
        m,
        SILVER,
        Vec2::ZERO,
        &[(4.5, 382.), (2.3, 395.), (1.05, 409.), (0.2, 420.5)],
        8,
    );
}

pub(super) fn tower(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let site = text(params, "site")?;
    let stage = text(params, "phase")?;
    let mut m = Model::default();
    match (site, stage) {
        ("shanghai", "foundation") => foundation(&mut m, 82., false),
        ("swfc" | "jin-mao", "foundation") => foundation(&mut m, 55., false),
        ("swfc", "resumed") => foundation(&mut m, 55., true),
        ("shanghai", "frame" | "built") => shanghai(&mut m, lod, stage == "frame"),
        ("swfc", "frame" | "built") => financial(&mut m, lod, stage == "frame"),
        ("jin-mao", "built") => jin_mao(&mut m, lod),
        _ => return None,
    }
    m.batch_flat_parts();
    Some(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::landmarks::{standing_at, table::shipped};

    fn hit(model: &Model, p: Vec3) -> bool {
        model
            .colliders
            .iter()
            .any(|c| ((p - c.centre).abs() - c.half).max_element() < 0.)
    }

    #[test]
    fn shanghai_supertalls_follow_separate_build_dates_and_surveyed_sites() {
        for (id, year, top) in [
            ("jin-mao-tower", 1999, 420.5),
            ("shanghai-world-financial-center", 2008, 492.),
            ("shanghai-tower", 2014, 632.),
        ] {
            let entry = shipped().entries.iter().find(|e| e.id == id).unwrap();
            assert!(standing_at(entry, YearsBp::of_year(1991)).is_none());
            let stage = standing_at(entry, YearsBp::of_year(year)).unwrap();
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = tower(&stage.params, lod).unwrap();
                let height = m.triangles().flatten().map(|p| p.y).fold(0., f32::max);
                assert!((height - top).abs() < 1.0, "{id}: {height}");
                assert!(m.triangles().flatten().all(|p| p.is_finite()
                    && p.x.abs() <= entry.footprint.rect[0] as f32 * 0.5
                    && p.z.abs() <= entry.footprint.rect[1] as f32 * 0.5));
            }
        }
    }

    #[test]
    fn financial_center_opens_into_a_wider_trapezoid_under_its_skybridge() {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let mut m = Model::default();
            financial(&mut m, lod, false);
            // Avoid collider slice boundaries when sampling through the bridge.
            assert!(hit(&m, Vec3::new(1., 428., 1.)));
            assert!(hit(&m, Vec3::new(25., 434., 1.)));
            assert!(!hit(&m, Vec3::new(24., 465., 1.)));
            assert!(!hit(&m, Vec3::new(1., 455., 1.)));
            assert!(hit(&m, Vec3::new(33., 456.5, 1.)));
            assert!(hit(&m, Vec3::new(1., 473., 1.)));
        }
    }
}
