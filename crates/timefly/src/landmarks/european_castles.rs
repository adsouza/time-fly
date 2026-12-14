//! Megaride, Hradčany and Pariser Platz. The castle footprints follow mapped outlines.
//! Churches on the Prague ridge sit on the ground at their own centres.
use super::models::{Lod, Model};
use super::pagan::GroundGrid;
use super::parts::{face, lathe, prism, solid};
use crate::geometry::oval;
use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};
use std::sync::LazyLock;
use timefly_core::deep_time::CalendarYear;

type Colour = [u8; 3];
const TUFF: Colour = [165, 142, 105];
const STONE: Colour = [191, 174, 146];
const TILE: Colour = [149, 75, 52];
const SLATE: Colour = [65, 78, 82];
const COPPER: Colour = [100, 134, 116];
#[derive(Deserialize)]
struct Plans {
    naples: Vec<Vec2>,
    causeway: Vec<Vec2>,
    megaride: Vec<Vec2>,
    natural_rock: Vec<Vec2>,
    borgo: Vec<Vec<Vec2>>,
    prague: Vec<Vec2>,
}
static PLANS: LazyLock<Plans> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/landmarks/sites/european-castles.json"
    ))
    .expect("European castle plans")
});
fn at(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}
fn tower(m: &mut Model, c: Colour, p: Vec2, profile: &[(f32, f32)], n: usize) {
    lathe(m.part(c), p, profile, n, 0.);
    for band in profile.windows(2) {
        let ((r, h), (s, k)) = (band[0], band[1]);
        if k <= h {
            continue;
        }
        m.collide(
            at(p, (h + k) / 2.),
            Vec3::new((r + s) * 0.8, k - h, (r + s) * 0.8),
        );
    }
}
fn span(m: &mut Model, c: Colour, a: Vec2, b: Vec2, width: f32, floor: f32, height: f32) {
    let d = b - a;
    let ctr = (b + a) / 2.;
    m.part(c).cuboid(
        at(ctr, floor + height / 2.),
        Vec3::new(d.length(), height, width),
        Quat::from_rotation_y(-d.y.atan2(d.x)),
    );
    let count = (d.length() / width.max(5.)).ceil().max(1.) as usize;
    let v = d / count as f32;
    let side = d.normalize_or_zero().perp() * width;
    for i in 0..count {
        m.collide(
            at(a + v * (i as f32 + 0.5), floor + height / 2.),
            Vec3::new(v.x.abs() + side.x.abs(), height, v.y.abs() + side.y.abs()),
        );
    }
}
fn gable(m: &mut Model, a: Vec2, b: Vec2, width: f32, eaves: f32, rise: f32, colour: Colour) {
    let n = (b - a).normalize_or_zero().perp() * width / 2.;
    let ta = at(a, eaves + rise);
    let tb = at(b, eaves + rise);
    for s in [-1., 1.] {
        face(
            m.part(colour),
            &[at(a + s * n, eaves), at(b + s * n, eaves), tb, ta],
            at(s * n, 1.),
        );
    }
    for (q, ridge, d) in [(a, ta, a - b), (b, tb, b - a)] {
        face(
            m.part(STONE),
            &[at(q - n, eaves), at(q + n, eaves), ridge],
            at(d, 0.),
        );
    }
}
struct Hall {
    a: Vec2,
    b: Vec2,
    width: f32,
    height: f32,
    rise: f32,
}
impl Hall {
    fn build(&self, m: &mut Model, floor: f32, roof: Colour) {
        span(
            m,
            STONE,
            self.a,
            self.b,
            self.width,
            floor - 1.,
            self.height + 1.,
        );
        gable(
            m,
            self.a,
            self.b,
            self.width + 0.8,
            floor + self.height,
            self.rise,
            roof,
        );
    }
}
fn naples(m: &mut Model, year: CalendarYear, lod: Lod) {
    let p = &PLANS.naples;
    // The castle standing on the tuff predates the built-up fishing waterfront.
    let rock = &PLANS.natural_rock;
    prism(m.part([147, 129, 95]), rock, -6., 3.2, true);
    super::landscapes::solid_spans(rock, -6., 3.2, &mut m.colliders);
    if year >= 1900 {
        let quay = &PLANS.megaride;
        prism(m.part([165, 153, 130]), quay, -5., 2.1, true);
        super::landscapes::solid_spans(quay, -5., 2.1, &mut m.colliders);
        let stucco = [[205, 186, 148], [189, 164, 138], [219, 200, 162]];
        for (i, outline) in PLANS.borgo.iter().enumerate() {
            let height = [8.4, 6.1, 10.7][i % 3];
            prism(m.part(stucco[i % 3]), outline, 2.1, height, true);
            prism(m.part([151, 111, 86]), outline, height, height + 0.35, true);
            super::landscapes::solid_spans(outline, 2.1, height + 0.35, &mut m.colliders);
        }
    }
    let historic = if year < 1279 {
        p.iter().copied().filter(|v| v.y < 67.).collect::<Vec<_>>()
    } else {
        p.clone()
    };
    let base = if year < 1450 { 6.0 } else { 10.2 };
    prism(m.part(TUFF), &historic, 3., base, false);
    super::landscapes::solid_spans(&historic, 3., base, &mut m.colliders);
    for (a, b) in historic.iter().zip(historic.iter().cycle().skip(1)) {
        span(
            m,
            TUFF,
            *a,
            *b,
            3.1,
            base - 0.4,
            if year < 1279 { 3.4 } else { 7. },
        );
        if year >= 1503 && lod != Lod::Far {
            let count = (a.distance(*b) / 7.).floor() as usize;
            for i in 0..count {
                let q = a.lerp(*b, (i as f32 + 0.5) / count as f32);
                solid(m, TUFF, at(q, base + 7.3), Vec3::new(2.4, 1.7, 2.4));
            }
        }
    }
    let level = if year < 1279 {
        20.
    } else if year < 1450 {
        30.
    } else {
        23.5
    };
    let donjon = Vec2::new(0., 4.);
    solid(
        m,
        STONE,
        at(donjon, (base + level) / 2.),
        Vec3::new(17., level - base, 20.),
    );
    if year >= 1279 {
        span(
            m,
            STONE,
            Vec2::new(12., 15.),
            Vec2::new(46., 61.),
            14.,
            base,
            12.,
        );
        tower(
            m,
            TUFF,
            Vec2::new(-13., -8.),
            &[(8., base), (7., level + 1.)],
            16,
        );
        tower(
            m,
            TUFF,
            Vec2::new(48., 67.),
            &[(10., base), (8.2, level + 2.)],
            16,
        );
    }
    if year >= 1503 {
        let bastion = [
            Vec2::new(64., 92.),
            Vec2::new(86., 100.),
            Vec2::new(103., 133.),
            Vec2::new(93., 140.),
            Vec2::new(77., 119.),
        ];
        prism(m.part([183, 158, 116]), &bastion, base, 20., true);
        super::landscapes::solid_spans(&bastion, base, 20., &mut m.colliders);
    }
    for w in PLANS.causeway.windows(2) {
        span(
            m,
            if year < 1279 { [134, 110, 76] } else { STONE },
            w[0],
            w[1],
            if year < 1279 { 3.0 } else { 7.5 },
            2.1,
            1.5,
        );
    }
}
fn prague(m: &mut Model, year: CalendarYear, n: usize, ground: impl Fn(Vec2) -> f32) {
    let wall = &PLANS.prague;
    let early = year < 1135;
    let line: Vec<_> = wall
        .iter()
        .map(|&p| {
            if early {
                Vec2::new(54., -10.) + (p - Vec2::new(54., -10.)) * 0.77
            } else {
                p
            }
        })
        .collect();
    for (a, b) in line.iter().zip(line.iter().cycle().skip(1)) {
        let steps = (a.distance(*b) / 22.).ceil().max(1.) as usize;
        for i in 0..steps {
            let q = a.lerp(*b, i as f32 / steps as f32);
            let end = a.lerp(*b, (i + 1) as f32 / steps as f32);
            let floor = ground((q + end) / 2.) - 2.1;
            span(
                m,
                if early { [136, 122, 86] } else { STONE },
                q,
                end,
                if early { 6. } else { 3.4 },
                floor,
                if early { 5.7 } else { 10. },
            );
        }
    }
    let church = |m: &mut Model, a: Vec2, b: Vec2, width, height, rise, roof| {
        Hall {
            a,
            b,
            width,
            height,
            rise,
        }
        .build(m, ground((a + b) / 2.), roof);
    };
    if year < 925 {
        church(
            m,
            Vec2::new(-131., 17.),
            Vec2::new(-116., 12.),
            6.,
            4.4,
            3.,
            TILE,
        );
        return;
    }
    // St George's separate basilica, east of St Vitus.
    let ge = Vec2::new(155., -40.);
    church(
        m,
        ge - Vec2::new(27., -7.),
        ge + Vec2::new(22., -6.),
        13.,
        14.,
        7.,
        TILE,
    );
    if year >= 1060 {
        for offset in [-8., 8.] {
            let p = ge + Vec2::new(10., offset);
            let h = ground(p);
            solid(m, STONE, at(p, h + 12.5), Vec3::new(6., 25., 6.));
            tower(m, SLATE, p, &[(4.5, h + 25.), (0., h + 32.)], 4);
        }
    }
    let axis = Vec2::new(0.925, -0.38);
    let across = axis.perp();
    let point = |x: f32, z: f32| axis * x + across * z;
    let floor = ground(Vec2::ZERO);
    if year < 1060 {
        tower(m, STONE, Vec2::ZERO, &[(6.4, floor), (6.4, floor + 7.7)], n);
        tower(
            m,
            TILE,
            Vec2::ZERO,
            &[(7., floor + 7.7), (3., floor + 11.), (0., floor + 12.)],
            n,
        );
    } else if year < 1344 {
        church(m, point(-23., 0.), point(26., 0.), 14., 11., 5., TILE);
        for z in [-7.5, 7.5] {
            let q = point(-19., z);
            solid(m, STONE, at(q, floor + 9.), Vec3::new(5., 18., 5.));
            tower(m, SLATE, q, &[(4.3, floor + 18.), (0., floor + 23.)], 4);
        }
    } else {
        let complete = year >= 1929;
        let west = if complete { -58. } else { -5. };
        let h = if year < 1419 { 13. } else { 33. };
        Hall {
            a: point(west, 0.),
            b: point(42., 0.),
            width: 24.,
            height: h,
            rise: if year < 1419 { 2. } else { 12. },
        }
        .build(m, floor, SLATE);
        tower(
            m,
            STONE,
            point(42., 0.),
            &[(12., floor), (12., floor + h)],
            n,
        );
        tower(
            m,
            SLATE,
            point(42., 0.),
            &[(12.2, floor + h), (0., floor + h + 11.)],
            n,
        );
        if year >= 1419 {
            for side in [-1., 1.] {
                Hall {
                    a: point(west, side * 12.),
                    b: point(42., side * 12.),
                    width: 8.,
                    height: 20.,
                    rise: 4.,
                }
                .build(m, floor, SLATE);
                for i in 0..(if complete { 9 } else { 5 }) {
                    let q = point(38. - i as f32 * 10.5, side * 17.);
                    tower(
                        m,
                        STONE,
                        q,
                        &[(2.2, floor), (1.7, floor + 20.), (0., floor + 26.)],
                        4,
                    );
                }
            }
            let q = point(-3., 17.);
            let tall = if year >= 1775 { 70. } else { 49. };
            solid(
                m,
                STONE,
                at(q, floor + tall / 2.),
                Vec3::new(13.5, tall, 13.5),
            );
            if year >= 1775 {
                tower(
                    m,
                    COPPER,
                    q,
                    &[
                        (8.7, floor + 70.),
                        (7., floor + 74.),
                        (7.6, floor + 76.),
                        (2.7, floor + 80.),
                        (2.9, floor + 86.),
                        (0., floor + 96.5),
                    ],
                    n,
                );
            }
            if complete {
                for side in [-1., 1.] {
                    let q = point(-54., side * 10.);
                    solid(m, STONE, at(q, floor + 25.), Vec3::new(10., 50., 10.));
                    tower(
                        m,
                        SLATE,
                        q,
                        &[(6.7, floor + 50.), (5.7, floor + 59.), (0., floor + 82.)],
                        8,
                    );
                }
            }
        }
    }
    if year >= 1060 {
        church(
            m,
            Vec2::new(22., 57.),
            Vec2::new(96., 25.),
            16.,
            if year >= 1502 { 22. } else { 12. },
            8.,
            TILE,
        );
    }
    if year >= 1775 {
        for (a, b) in [
            ((-134., 117.), (-16., 68.)),
            ((-147., 84.), (-55., 48.)),
            ((-156., 5.), (-132., 69.)),
            ((-144., -1.), (-43., -38.)),
            ((-52., -43.), (-22., 28.)),
            ((-101., 83.), (-122., 25.)),
            ((-118., 25.), (-56., 0.)),
            ((96., 18.), (229., -53.)),
            ((137., -65.), (263., -111.)),
        ] {
            church(m, Vec2::from(a), Vec2::from(b), 12., 15., 5.5, TILE);
        }
    }
}
fn berlin(m: &mut Model, year: CalendarYear, n: usize) {
    let sandstone = [207, 190, 160];
    if year < 1791 {
        for z in [-13., 13.] {
            solid(m, sandstone, Vec3::new(0., 2., z), Vec3::new(8., 4., 8.));
            gable(m, Vec2::new(-4., z), Vec2::new(4., z), 8.6, 4., 2.4, TILE);
            tower(
                m,
                sandstone,
                Vec2::new(0., z * 0.49),
                &[(1.2, 0.), (1.2, if year == 1788 { 7. } else { 5. })],
                n,
            );
        }
        return;
    }
    // Two lines of six Doric columns frame five real passageways along Unter den Linden.
    for z in [-15.4, -9.2, -3.4, 3.4, 9.2, 15.4] {
        for x in [-4.7, 4.7] {
            tower(
                m,
                sandstone,
                Vec2::new(x, z),
                &[
                    (0.98, 0.),
                    (0.98, 0.5),
                    (0.88, 0.7),
                    (0.72, 12.9),
                    (1.04, 13.35),
                    (1.04, 13.9),
                ],
                n,
            );
        }
        solid(
            m,
            sandstone,
            Vec3::new(0., 6.5, z),
            Vec3::new(8.3, 13., 1.05),
        );
    }
    for (width, base, h) in [
        (33.8, 13.8, 2.1),
        (35., 15.9, 1.),
        (33.3, 16.9, 2.5),
        (34.7, 19.4, 0.65),
    ] {
        solid(
            m,
            sandstone,
            Vec3::new(0., base + h / 2., 0.),
            Vec3::new(11.5, h, width),
        );
    }
    for s in [-1., 1.] {
        let z = s * 25.4;
        solid(m, sandstone, Vec3::new(0., 3.5, z), Vec3::new(9., 7., 12.));
        gable(
            m,
            Vec2::new(-5., z),
            Vec2::new(5., z),
            13.5,
            7.,
            2.4,
            [112, 111, 98],
        );
    }
    if year >= 1793 && !(1806..1814).contains(&year) && !(1945..1958).contains(&year) {
        let patina = [89, 121, 108];
        for z in [-2.4, -0.8, 0.8, 2.4] {
            for x in [-0.6, 1.4] {
                solid(
                    m,
                    patina,
                    Vec3::new(x, 20.9, z),
                    Vec3::new(0.36, 1.65, 0.38),
                );
            }
            oval(
                m.part(patina),
                Vec3::new(0.6, 21.9, z),
                Vec3::new(1.55, 0.7, 0.6),
            );
            oval(
                m.part(patina),
                Vec3::new(1.8, 22.6, z),
                Vec3::new(0.56, 1., 0.45),
            );
            oval(
                m.part(patina),
                Vec3::new(2.2, 23.2, z),
                Vec3::new(0.63, 0.42, 0.38),
            );
        }
        solid(m, patina, Vec3::new(-2., 21., 0.), Vec3::new(2.6, 1.8, 2.7));
        tower(
            m,
            patina,
            Vec2::new(-2., 0.),
            &[(0.8, 21.), (0.37, 23.5), (0.35, 24.4)],
            n,
        );
        solid(
            m,
            patina,
            Vec3::new(-2.2, 24., -0.9),
            Vec3::new(0.17, 4., 0.17),
        );
        oval(
            m.part(patina),
            Vec3::new(-2.2, 25.65, -0.9),
            Vec3::new(0.23, 0.36, 0.72),
        );
    }
    if (1961..1990).contains(&year) {
        let pieces = if year == 1989 {
            vec![(-57., -7.), (7., 57.)]
        } else {
            vec![(-57., 57.)]
        };
        for (a, b) in pieces {
            span(
                m,
                [165, 163, 153],
                Vec2::new(-27., a),
                Vec2::new(-27., b),
                1.1,
                0.,
                3.6,
            );
        }
    }
}
pub(super) fn build(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let year = CalendarYear(i32::try_from(p.get("year")?.as_i64()?).ok()?);
    let n = match lod {
        Lod::Full => 24,
        Lod::Mid => 16,
        Lod::Far => 8,
    };
    let mut m = Model::default();
    match p.get("site")?.as_str()? {
        "naples" => naples(&mut m, year, lod),
        "berlin" => berlin(&mut m, year, n),
        "prague" => {
            let g: Option<GroundGrid> = p
                .get("ground_grid_m")
                .and_then(|v| serde_json::from_value(v.clone()).ok());
            prague(&mut m, year, n, |v| {
                g.as_ref().map_or(0., |g| g.at(v.x, v.y))
            });
        }
        _ => return None,
    }
    m.batch_flat_parts();
    Some(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn model(site: &str, year: i32) -> Model {
        let p = serde_json::json!({"site":site,"year":year});
        build(p.as_object().unwrap(), Lod::Mid).unwrap()
    }
    fn blocked(m: &Model, p: Vec3) -> bool {
        m.colliders
            .iter()
            .any(|c| (p - c.centre).abs().cmple(c.half).all())
    }
    #[test]
    fn the_harbour_arm_and_borgo_appear_after_the_fishing_village_moves() {
        let reach = |year| {
            let mut m = Model::default();
            naples(&mut m, year, Lod::Full);
            m.triangles()
                .flatten()
                .map(|p| p.x)
                .fold(f32::NEG_INFINITY, f32::max)
        };
        assert!(reach(CalendarYear(1503)) < 150.);
        assert!(reach(CalendarYear(1900)) > 315.);
        assert_eq!(PLANS.borgo.len(), 16);
    }

    #[test]
    fn berlin_keeps_five_passages_and_dates_the_wall() {
        let before = model("berlin", 1776);
        let complete = model("berlin", 1929);
        assert!(before.triangles().flatten().all(|p| p.y < 9.));
        for z in [-12., -6., 0., 6., 12.] {
            assert!(!blocked(&complete, Vec3::new(0., 2., z)));
        }
        assert!(blocked(&model("berlin", 1961), Vec3::new(-27., 2., 0.)));
        assert!(!blocked(&model("berlin", 1989), Vec3::new(-27., 2., 0.)));
        assert!(!blocked(&model("berlin", 1990), Vec3::new(-27., 2., 36.)));
    }
    #[test]
    fn pragues_west_towers_only_appear_with_the_completed_cathedral() {
        let axis = Vec2::new(0.925, -0.38);
        for side in [-1., 1.] {
            let p = at(-54. * axis + side * 10. * axis.perp(), 42.);
            assert!(!blocked(&model("prague", 1775), p));
            assert!(blocked(&model("prague", 1929), p));
        }
    }
}
