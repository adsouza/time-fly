//! Small-scale architectural models built from dated stages and published dimensions.
//! Each model keeps its own silhouette at distant levels of detail.
use super::models::{Lod, Model};
use super::parts::{battered, face, lathe, prism, solid};
use crate::geometry::{oval, taper};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use timefly_core::deep_time::CalendarYear;
use timefly_core::landmarks::params::sites::SiteYear;

type Colour = [u8; 3];
const STONE: Colour = [208, 192, 160];
const SLATE: Colour = [77, 88, 102];
const WHITE: Colour = [219, 221, 213];
const METAL: Colour = [173, 183, 184];
const GLASS: Colour = [89, 132, 150];
const BRONZE: Colour = [173, 123, 57];

pub(super) fn build(p: &SiteYear, lod: Lod) -> Option<Model> {
    let year = p.year;
    let mut m = Model::default();
    let n = match lod {
        Lod::Full => 32,
        Lod::Mid => 16,
        Lod::Far => 8,
    };
    match p.site.as_str() {
        "pearl" => pearl(&mut m, year, n),
        "chambord" => chambord(&mut m, year, n),
        "arch" => gateway_arch(&mut m, year, n),
        "spring-buddha" => buddha(&mut m, n),
        "needle" => needle(&mut m, n),
        "burj" => burj(&mut m, year, n),
        _ => return None,
    }
    m.batch_flat_parts();
    Some(m)
}

fn course(m: &mut Model, c: Colour, at: Vec2, profile: &[(f32, f32)], n: usize) {
    lathe(m.part(c), at, profile, n, 0.);
    for w in profile.windows(2) {
        let ((r, h), (s, j)) = (w[0], w[1]);
        let diameter = (r + s) * 0.85;
        if j > h && diameter > 0. {
            m.collide(
                Vec3::new(at.x, (h + j) * 0.5, at.y),
                Vec3::new(diameter, j - h, diameter),
            );
        }
    }
}

fn beam(m: &mut Model, c: Colour, a: Vec3, b: Vec3, r: f32, s: f32) {
    taper(m.part(c), a, b, r, s);
    // Subdivide a slant; a single box around it would close the space between its legs.
    let steps = ((b - a).xz().length() / (r + s).max(1.))
        .ceil()
        .clamp(1., 48.) as usize;
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        let u = (i + 1) as f32 / steps as f32;
        let lo = a.lerp(b, t);
        let hi = a.lerp(b, u);
        let d = (r + (s - r) * (t + u) * 0.5) * 1.5;
        m.collide((lo + hi) * 0.5, (hi - lo).abs() + Vec3::splat(d));
    }
}

fn ball(m: &mut Model, c: Colour, pos: Vec3, r: Vec3) {
    oval(m.part(c), pos, r);
    m.collide(pos, r * 1.6);
}

fn radial(angle: f32, r: f32, h: f32) -> Vec3 {
    Vec3::new(r * angle.cos(), h, r * angle.sin())
}

fn pearl(m: &mut Model, year: CalendarYear, n: usize) {
    // Relative to the catalog’s first outer foot (22° true). The three inclined
    // braces alternate with the vertical shafts around the central mast.
    // OSM ways 524195839, 524195845, 524195878 and 520990194–520990196.
    let braces = [0_f32, 115.9, 239.8];
    let shafts = [57.6_f32, 179.7, 300.7];
    if year < 1994 {
        // The raised base belongs to the completed tower. At groundbreaking the
        // three exposed pile caps stand on a shallow construction apron.
        course(m, [151, 137, 116], Vec2::ZERO, &[(43., 0.), (41., 0.85)], n);
        for azimuth in shafts {
            let c = radial(azimuth.to_radians(), 9.2, 0.);
            course(m, [137, 134, 123], c.xz(), &[(8., 0.), (8., 4.5)], n / 2);
        }
        return;
    }
    course(m, STONE, Vec2::ZERO, &[(44., 0.), (43., 3.0), (33., 5.)], n);
    for azimuth in braces {
        let a = azimuth.to_radians();
        beam(m, WHITE, radial(a, 57., 1.), radial(a, 6., 91.), 5.8, 5.2);
        ball(m, [169, 94, 99], radial(a, 32., 45.), Vec3::splat(7.5));
    }
    for azimuth in shafts {
        let a = azimuth.to_radians();
        beam(m, WHITE, radial(a, 9.2, 0.), radial(a, 9.2, 292.), 4.8, 4.8);
    }
    for (r, y, col) in [
        (25., 93., [179, 83, 102]),
        (22.5, 271., [170, 84, 103]),
        (8., 342., [171, 104, 119]),
    ] {
        let rings = (0..=12)
            .map(|i| {
                let a = -FRAC_PI_2 + i as f32 * PI / 12.;
                ((r * a.cos()).max(0.), y + r * a.sin())
            })
            .collect::<Vec<_>>();
        course(m, col, Vec2::ZERO, &rings, n);
        course(
            m,
            [100, 121, 143],
            Vec2::ZERO,
            &[(r + 0.2, y - 1.25), (r + 0.2, y + 1.25)],
            n,
        );
    }
    for i in 0..5 {
        ball(
            m,
            [167, 105, 116],
            Vec3::new(0., 129. + i as f32 * 23., 9.),
            Vec3::splat(6.8),
        );
    }
    course(
        m,
        METAL,
        Vec2::ZERO,
        &[
            (5.5, 287.),
            (4., 342.),
            (2.7, 355.),
            (1.8, 400.),
            (0.42, 468.),
        ],
        n / 2,
    );
}

fn chambord(m: &mut Model, year: CalendarYear, n: usize) {
    let high = year >= 1539;
    let h = if high { 24. } else { 6. };
    solid(m, STONE, Vec3::new(0., h / 2., 0.), Vec3::new(53., h, 53.));
    for x in [-24., 24.] {
        for z in [-24., 24.] {
            let p = Vec2::new(x, z);
            course(m, STONE, p, &[(9.6, 0.), (9.3, h), (9.8, h + 0.7)], n);
            if high {
                course(
                    m,
                    SLATE,
                    p,
                    &[
                        (10., h + 0.7),
                        (5.4, 36.),
                        (3., 40.),
                        (2.4, 40.8),
                        (1.8, 42.5),
                        (0., 46.),
                    ],
                    n,
                );
            }
        }
    }
    if !high {
        return;
    }
    // Pitched stacks and the lantern over the double-helix staircase form the roof skyline.
    for x in [-15., 0., 15.] {
        for z in [-15., 15.] {
            battered(
                m,
                SLATE,
                Vec2::new(x, z),
                (24., Vec2::new(15., 18.)),
                (35., Vec2::new(5., 6.)),
            );
            if n > 8 {
                course(
                    m,
                    STONE,
                    Vec2::new(x + 3., z),
                    &[(1.7, 30.), (1.7, 39.), (2., 39.4), (1.7, 40.)],
                    8,
                );
            }
        }
    }
    course(
        m,
        STONE,
        Vec2::ZERO,
        &[(5., 24.), (4., 36.), (3.3, 44.), (2.5, 48.)],
        n,
    );
    course(m, SLATE, Vec2::ZERO, &[(3., 48.), (1.4, 51.), (0., 56.)], n);
    if year >= 1685 {
        for x in [-71., 71.] {
            solid(m, STONE, Vec3::new(x, 7., 26.), Vec3::new(13., 14., 88.));
            solid(
                m,
                STONE,
                Vec3::new(x * 0.67, 7., -16.),
                Vec3::new(46., 14., 12.),
            );
            for z in [-16., 66.] {
                course(m, STONE, Vec2::new(x, z), &[(8., 0.), (8., 16.)], n);
                course(
                    m,
                    SLATE,
                    Vec2::new(x, z),
                    &[(8.6, 16.), (3., 24.), (0., 29.)],
                    n,
                );
            }
        }
        solid(m, STONE, Vec3::new(0., 4., 67.), Vec3::new(142., 8., 9.));
    }
}

fn gateway_arch(m: &mut Model, year: CalendarYear, n: usize) {
    // The NPS weighted catenary through the section centroids, in metres.
    // Scale the base and crown by the perpendicular half-width of each triangular section.
    let k = 3.0022_f32;
    let half = 91.0;
    let height = 190.2;
    let ring = |t: f32| {
        let x = half * t;
        let y = height * (1. - ((k * t).cosh() - 1.) / (k.cosh() - 1.));
        let side = 5.18 + (16.46 - 5.18) * ((k * t).cosh() - 1.) / (k.cosh() - 1.);
        let slope = -height * k * (k * t).sinh() / (half * (k.cosh() - 1.));
        let normal = Vec3::new(-slope, 1., 0.).normalize();
        let p = Vec3::new(x, y, 0.);
        [
            p + normal * (side * 0.5 / 3_f32.sqrt()) + Vec3::Z * side * 0.5,
            p + normal * (side * 0.5 / 3_f32.sqrt()) - Vec3::Z * side * 0.5,
            p - normal * (side / 3_f32.sqrt()),
        ]
    };
    let steps = n * 2;
    for i in 0..steps {
        let t = 2. * i as f32 / steps as f32 - 1.;
        if year < 1965 && t.abs() < 0.82 {
            continue;
        }
        let (a, b) = (ring(t), ring(t + 2. / steps as f32));
        let mid = (a.iter().sum::<Vec3>() + b.iter().sum::<Vec3>()) / 6.;
        let shell = m.part(METAL);
        for j in 0..3 {
            let next = (j + 1) % 3;
            face(
                shell,
                &[a[j], a[next], b[next], b[j]],
                (a[j] + a[next] + b[j] + b[next]) * 0.25 - mid,
            );
        }
        let lo = a
            .iter()
            .chain(&b)
            .copied()
            .fold(Vec3::splat(f32::INFINITY), Vec3::min);
        let hi = a
            .iter()
            .chain(&b)
            .copied()
            .fold(Vec3::splat(f32::NEG_INFINITY), Vec3::max);
        m.collide((lo + hi) * 0.5, (hi - lo) * 0.90);
    }
}

fn needle(m: &mut Model, n: usize) {
    for i in 0..3 {
        let angle = i as f32 * TAU / 3.;
        let at = |r, h| radial(angle, r, h);
        for ((r, h), (s, j)) in [
            ((15., 0.), (6., 55.)),
            ((6., 55.), (4.9, 91.)),
            ((4.9, 91.), (13.5, 142.)),
        ] {
            beam(m, WHITE, at(r, h), at(s, j), 2.65, 2.5);
        }
    }
    course(
        m,
        [122, 128, 128],
        Vec2::ZERO,
        &[(2.2, 0.), (2.2, 143.)],
        n / 2,
    );
    course(
        m,
        WHITE,
        Vec2::ZERO,
        &[(10., 139.), (14., 144.), (20.5, 147.5), (20.8, 149.)],
        n,
    );
    course(
        m,
        GLASS,
        Vec2::ZERO,
        &[(20.8, 149.), (20.2, 154.), (20.7, 155.)],
        n,
    );
    course(
        m,
        WHITE,
        Vec2::ZERO,
        &[
            (20.7, 155.),
            (21.5, 155.8),
            (17.5, 157.),
            (12., 158.7),
            (8., 159.),
        ],
        n,
    );
    course(
        m,
        [169, 89, 60],
        Vec2::ZERO,
        &[(5., 159.), (1.4, 169.), (0.4, 184.4)],
        n / 2,
    );
}

fn buddha(m: &mut Model, n: usize) {
    battered(
        m,
        [154, 83, 58],
        Vec2::ZERO,
        (0., Vec2::splat(64.)),
        (20., Vec2::splat(57.)),
    );
    battered(
        m,
        STONE,
        Vec2::ZERO,
        (20., Vec2::splat(61.)),
        (25., Vec2::splat(57.)),
    );
    course(
        m,
        BRONZE,
        Vec2::ZERO,
        &[(22., 25.), (19., 31.), (25., 38.), (27., 41.), (20., 45.)],
        n,
    );
    if n > 8 {
        for i in 0..20 {
            let a = i as f32 * TAU / 20.;
            let p = radial(a, 21., 37.);
            ball(m, [192, 143, 67], p, Vec3::new(5., 7., 5.));
        }
    }
    // Robe flares round the feet, drawing in at the waist under the draped sleeves.
    let mut cloth = crate::geometry::Builder::default();
    lathe(
        &mut cloth,
        Vec2::ZERO,
        &[
            (16., 45.),
            (19., 48.),
            (16., 66.),
            (14., 88.),
            (12., 98.),
            (16., 111.),
            (19., 119.),
            (15., 124.),
            (6., 127.),
        ],
        n,
        0.,
    );
    m.part(BRONZE)
        .append_with(&cloth, |p| Vec3::new(p.x, p.y, p.z * 0.71));
    m.collide(Vec3::new(0., 85., 0.), Vec3::new(27., 80., 19.));
    ball(
        m,
        BRONZE,
        Vec3::new(0., 135., 1.6),
        Vec3::new(8.7, 11., 7.9),
    );
    ball(
        m,
        [135, 96, 55],
        Vec3::new(0., 141., 0.),
        Vec3::new(8.9, 6.8, 7.9),
    );
    ball(
        m,
        [135, 96, 55],
        Vec3::new(0., 148.2, -0.7),
        Vec3::new(4., 4.8, 4.),
    );
    ball(
        m,
        [189, 139, 72],
        Vec3::new(0., 135., 8.4),
        Vec3::new(1.5, 2.2, 1.5),
    );
    for sign in [-1., 1.] {
        ball(
            m,
            BRONZE,
            Vec3::new(sign * 8.1, 132.5, 0.),
            Vec3::new(1.9, 4.8, 2.),
        );
    }
    for (a, b, r, s) in [
        ((-14., 119., 0.), (-19., 100., 6.), 7., 6.),
        ((-19., 100., 6.), (-18., 114., 15.), 6., 3.6),
        ((14., 119., 0.), (20., 100., 2.), 7., 5.8),
        ((20., 100., 2.), (15., 86., 10.), 5.8, 3.6),
    ] {
        beam(m, BRONZE, Vec3::from(a), Vec3::from(b), r, s);
    }
    ball(
        m,
        [193, 144, 75],
        Vec3::new(-18., 119., 15.),
        Vec3::new(3.7, 6.1, 2.),
    );
    ball(
        m,
        [193, 144, 75],
        Vec3::new(14., 83., 12.),
        Vec3::new(3.6, 4.6, 2.6),
    );
}

#[derive(serde::Deserialize)]
struct HotelIsland {
    shore: Vec<[f32; 2]>,
    terrace: Vec<[f32; 2]>,
    bridge: Vec<[f32; 2]>,
}
static ISLAND: std::sync::LazyLock<HotelIsland> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/landmarks/sites/burj-al-arab.json"
    ))
    .expect("mapped hotel island")
});
fn burj(m: &mut Model, year: CalendarYear, n: usize) {
    let coast = if year >= 2016 {
        &ISLAND.terrace
    } else {
        &ISLAND.shore
    };
    let ring: Vec<_> = coast.iter().map(|&p| Vec2::from(p)).collect();
    prism(m.part([153, 143, 119]), &ring, -6., 3.2, false);
    super::landscapes::solid_spans(&ring, -6., 3.2, &mut m.colliders);
    if year < 1999 {
        return;
    }
    for w in ISLAND.bridge.windows(2) {
        let a = Vec2::from(w[0]);
        let b = Vec2::from(w[1]);
        let d = b - a;
        let c = (b + a) * 0.5;
        m.part([162, 159, 152]).cuboid(
            Vec3::new(c.x, 4.7, c.y),
            Vec3::new(d.length() + 0.4, 1.8, 12.),
            Quat::from_rotation_y(-d.y.atan2(d.x)),
        );
        m.collide(
            Vec3::new(c.x, 4.7, c.y),
            Vec3::new(d.x.abs() + 9., 1.8, d.y.abs() + 9.),
        );
    }
    // Floor sections run from the mast at the back to the bowed fabric joining both wings.
    let levels = [
        (3.2, 38.9, -36.2),
        (66., 32., -44.),
        (132., 30., -38.),
        (190., 25., -22.),
        (235., 18., -2.),
        (269., 9., 19.),
    ];
    let ring = |(y, w, front): (f32, f32, f32)| {
        [
            Vec3::new(57., y, 0.),
            Vec3::new(front, y, -w),
            Vec3::new(front - 9., y, 0.),
            Vec3::new(front, y, w),
        ]
    };
    // OSM way 12700546 puts the NW apex at (-39.9 E, +53.9 N) m. The
    // opposite facade corners fix the sail axis independently of the island.
    let turn = Quat::from_rotation_y(142.35_f32.to_radians());
    let at = |p: Vec3| Vec3::new(5.23, 0., -19.08) + turn * p;
    for w in levels.windows(2) {
        let a = ring(w[0]).map(at);
        let b = ring(w[1]).map(at);
        let mid = (a.iter().sum::<Vec3>() + b.iter().sum::<Vec3>()) / 8.;
        for j in 0..4 {
            let k = (j + 1) % 4;
            face(
                m.part(if j == 1 || j == 2 { WHITE } else { GLASS }),
                &[a[j], a[k], b[k], b[j]],
                (a[j] + a[k] + b[j] + b[k]) * 0.25 - mid,
            );
        }
        let section = std::array::from_fn::<_, 4, _>(|j| a[j].lerp(b[j], 0.5).xz());
        super::landscapes::solid_spans(&section, w[0].0, w[1].0, &mut m.colliders);
        if n > 8 {
            for j in [1, 3] {
                beam(m, WHITE, a[0], b[j], 1.45, 1.45);
            }
        }
    }
    beam(
        m,
        WHITE,
        at(Vec3::new(57., 3., 0.)),
        at(Vec3::new(57., 300., 0.)),
        3.2,
        1.9,
    );
    beam(
        m,
        WHITE,
        at(Vec3::new(57., 300., 0.)),
        at(Vec3::new(57., 321., 0.)),
        1.9,
        0.35,
    );
    let h = Vec2::new(35.4, 1.5); // OSM helipad way 202638340.
    course(
        m,
        [106, 143, 125],
        h,
        &[(10.8, 210.), (12., 211.), (12., 212.)],
        n,
    );
    beam(
        m,
        WHITE,
        Vec3::new(10., 189., 2.),
        Vec3::new(h.x, 210., h.y),
        2.2,
        1.5,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::landmarks::table;
    fn model(site: &str, year: i32, lod: Lod) -> Model {
        let p = serde_json::json!({"site":site,"year":year});
        build(&serde_json::from_value(p).unwrap(), lod).unwrap()
    }
    fn top(m: &Model) -> f32 {
        m.triangles()
            .flatten()
            .map(|p| p.y)
            .fold(f32::NEG_INFINITY, f32::max)
    }
    #[test]
    fn pearl_starts_at_its_footings_and_the_arch_keeps_its_passage() {
        assert!(top(&model("pearl", 1991, Lod::Mid)) < 7.);
        assert!((top(&model("pearl", 1994, Lod::Far)) - 468.).abs() < 0.1);
        let arch = model("arch", 1965, Lod::Mid);
        assert!((top(&arch) - 192.).abs() < 1.);
        let fly = Vec3::new(0., 50., 0.);
        assert!(
            arch.colliders
                .iter()
                .all(|c| !(fly - c.centre).abs().cmple(c.half).all())
        );
    }
    #[test]
    fn pearl_braces_and_shafts_follow_separate_surveyed_bearings() {
        let works = model("pearl", 1991, Lod::Mid);
        let tower = model("pearl", 1994, Lod::Mid);
        let site = table::shipped()
            .entries
            .iter()
            .find(|e| e.id == "oriental-pearl-tower")
            .unwrap();
        let yaw = site.yaw_deg as f32;
        let [length, width] = site.footprint.rect;
        let half = Vec2::new(length as f32, width as f32) * 0.5;
        assert!(
            tower
                .triangles()
                .flatten()
                .all(|p| p.xz().abs().cmple(half).all())
        );
        assert!(
            tower
                .colliders
                .iter()
                .all(|c| (c.centre.xz().abs() + c.half.xz()).cmple(half).all())
        );
        let occupied = |model: &Model, bearing: f32, radius, height| {
            let point = radial((bearing - yaw).to_radians(), radius, height);
            model
                .colliders
                .iter()
                .any(|c| (point - c.centre).abs().cmple(c.half).all())
        };
        for bearing in [79.6, 201.7, 322.7] {
            assert!(occupied(&works, bearing, 9.2, 3.));
            assert!(occupied(&tower, bearing, 9.2, 190.));
        }
        for bearing in [22., 137.9, 261.8] {
            assert!(occupied(&tower, bearing, 54.7, 5.));
            assert!(!occupied(&tower, bearing, 9.2, 190.));
        }
    }
    #[test]
    fn burj_sail_and_helipad_register_separately_on_the_island() {
        let hotel = model("burj", 2016, Lod::Mid);
        let mast = Vec2::new(-39.9, -53.9);
        let tip = hotel
            .triangles()
            .flatten()
            .max_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap();
        assert!((tip.y - 321.).abs() < 0.1 && tip.xz().distance(mast) < 1.);
        assert!(
            hotel
                .colliders
                .iter()
                .any(|c| (c.centre.y - 211.5).abs() < 0.1
                    && c.centre.xz().distance(Vec2::new(35.4, 1.5)) < 0.1)
        );
    }
    #[test]
    fn completed_cultural_sites_have_finite_occupied_shapes_at_all_distances() {
        for e in table::shipped()
            .entries
            .iter()
            .filter(|e| (124..=129).contains(&e.rank))
        {
            for stage in &e.stages {
                for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                    let m = super::super::models::build(
                        &stage.params,
                        &crate::landmarks::Seat::default(),
                        lod,
                    )
                    .unwrap_or_else(|| panic!("{} {} {lod:?}", e.id, stage.model()));
                    assert!(!m.colliders.is_empty(), "{}", e.id);
                    assert!(top(&m) > 0.);
                    assert!(m.triangles().flatten().all(Vec3::is_finite), "{}", e.id);
                }
            }
        }
    }
}
