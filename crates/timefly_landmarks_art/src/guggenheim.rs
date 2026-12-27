//! The two Guggenheim museums. Distances in metres, from the centre of each site.
use super::castles::{Colour, block, round};
use super::models::{GROUND_TOP_M, Lod, Model};
use super::parts::{face, lathe, prism, prism_colliders, wire};
use crate::prelude::*;
use std::f32::consts::TAU;

const IVORY: Colour = [246, 242, 228];
const SHADE: Colour = [66, 81, 87];
const GLASS: Colour = [113, 159, 173];
const FRAME: Colour = [185, 193, 187];
const STONE: Colour = [220, 202, 170];

fn at(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

fn slab(m: &mut Model, colour: Colour, ring: &[Vec2], lo: f32, hi: f32) {
    prism(m.part(colour), ring, lo, hi, true);
    prism_colliders(m, ring, lo, hi);
}

// Fifth Avenue runs along -z. The rotunda occupies the 88th Street end (-x).
pub(super) const ROTUNDA: Vec2 = Vec2::new(-12., 0.);

fn rotunda(m: &mut Model, lod: Lod, n: usize) {
    // The recessed ribbon windows show through between the turns of a single
    // concrete helix. The seam is buried in the stair shaft on the east.
    let radius = |y: f32| 13.1 + 0.19 * y;
    let hollow = lod != Lod::Far;
    if hollow {
        super::guggenheim_rotunda::build(m, ROTUNDA, SHADE, n);
        super::guggenheim_pictures::hang(m, ROTUNDA, lod);
    } else {
        round(m, SHADE, ROTUNDA, &super::guggenheim_rotunda::WALL, n);
    }
    let section = |i: usize| {
        let turn = i as f32 / n as f32;
        let dir = Vec2::from_angle(0.68 - TAU * turn);
        let y = 3.9 + turn * 4.25;
        let end = if i >= 4 * n { 26. } else { y + 3.68 };
        let point = |h, inset| at(ROTUNDA + dir * (radius(h) - inset), h);
        [point(y, 1.1), point(y, 0.), point(end, 0.), point(end, 1.1)]
    };
    let wall = m.smooth_part(IVORY);
    for i in 0..5 * n {
        let (a, b) = (section(i), section(i + 1));
        let out = a[1] - a[0];
        for (j, normal) in [Vec3::NEG_Y, out, Vec3::Y].into_iter().enumerate() {
            face(wall, &[a[j], b[j], b[j + 1], a[j + 1]], normal);
        }
    }
    // Broad level coping and the shallow, twelve-ribbed glazed crown.
    let dome = [
        (9.2, 26.5),
        (8.9, 27.),
        (6.9, 28.),
        (4., 28.65),
        (0., 28.95),
    ];
    if hollow {
        // The roof's ring round the skylight, which closes the atrium overhead.
        let ring: Vec<Vec2> = (0..n)
            .map(|k| ROTUNDA + Vec2::from_angle(TAU * k as f32 / n as f32) * 18.1)
            .chain(
                (0..n)
                    .rev()
                    .map(|k| ROTUNDA + Vec2::from_angle(TAU * k as f32 / n as f32) * 9.15),
            )
            .collect();
        roof_ring(m, &ring, n, 25.94, 26.5);
        lathe(m.part(GLASS), ROTUNDA, &dome, n, 0.);
        m.collide(at(ROTUNDA, 27.75), Vec3::new(18.4, 2.5, 18.4));
    } else {
        round(m, IVORY, ROTUNDA, &[(18.04, 25.94), (18.1, 26.5)], n);
        round(m, GLASS, ROTUNDA, &dome, n);
    }
    if lod == Lod::Full {
        let bars = m.part(IVORY);
        for i in 0..12 {
            let dir = Vec2::from_angle(TAU * i as f32 / 12.);
            for pair in dome.windows(2) {
                let point = |(r, y)| at(ROTUNDA + dir * r, y + 0.04);
                wire(bars, point(pair[0]), point(pair[1]), 0.115);
            }
        }
        for (r, y) in [(4., 28.65), (6.9, 28.), (9.2, 26.5)] {
            let point = |i| {
                at(
                    ROTUNDA + Vec2::from_angle(TAU * i as f32 / n as f32) * r,
                    y + 0.07,
                )
            };
            for i in 0..n {
                wire(bars, point(i), point(i + 1), 0.09);
            }
        }
    }
}

/// A flat annulus (`ring`: `n` outer points then `n` inner ones, reversed) from `lo` to `hi`,
/// drawn and collided as quads round it.
fn roof_ring(m: &mut Model, ring: &[Vec2], n: usize, lo: f32, hi: f32) {
    for k in 0..n {
        let j = (k + 1) % n;
        let (o0, o1) = (ring[k], ring[j]);
        let (i0, i1) = (ring[2 * n - 1 - k], ring[2 * n - 1 - j]);
        let quad = [o0, o1, i1, i0];
        prism(m.part(IVORY), &quad, lo, hi, true);
    }
    // Boxes round the ring, 24 of them, clear of the skylight's opening.
    for k in 0..24 {
        let a = TAU * (k as f32 + 0.5) / 24.;
        let r = (18.1 + 9.15) * 0.5;
        m.colliders.push(super::models::Collider {
            shell: None,
            yaw: -a,
            centre: at(ROTUNDA + Vec2::from_angle(a) * r, (lo + hi) * 0.5),
            half: Vec3::new((18.1 - 9.15) * 0.5, (hi - lo) * 0.5, r * TAU / 48. + 0.3),
        });
    }
}

/// Wright's bridge wraps the two circular wings above the recessed entry.
pub fn manhattan(lod: Lod, annex: f32, lobby: bool) -> Model {
    let mut m = Model::default();
    let n = match lod {
        Lod::Full => 72,
        Lod::Mid => 36,
        Lod::Far => 16,
    };
    block(
        &mut m,
        [189, 181, 166],
        Vec2::ZERO,
        0.,
        GROUND_TOP_M,
        Vec2::new(61., 39.),
    );
    rotunda(&mut m, lod, n);
    let hollow = lod != Lod::Far;
    let clear = super::guggenheim_rotunda::WALL[4].0 + 0.3;
    if hollow {
        // Up close the stair shaft and the wing wrap the hollow rotunda's wall.
        let stair = [(1.5, 11.5), (6., 4.), (6., 19.), (-4., 19.)].map(Vec2::from);
        slab(&mut m, IVORY, &stair, 0., 25.9);
        let wing = super::guggenheim_rotunda::outside_circle(
            Vec2::new(-24.5, 7.),
            Vec2::new(-5.5, 17.),
            ROTUNDA,
            super::guggenheim_rotunda::outer(6.8) + 0.1,
        );
        slab(&mut m, IVORY, &wing, 0., 6.8);
    } else {
        let stair = [(-5., 10.), (6., 4.), (6., 19.), (-4., 19.)].map(Vec2::from);
        slab(&mut m, IVORY, &stair, 0., 25.9);
        block(
            &mut m,
            IVORY,
            Vec2::new(-15., 12.),
            0.,
            6.8,
            Vec2::new(19., 10.),
        );
    }
    // Round the southwest projection and the smaller returns at 89th Street.
    let mut bridge = Vec::new();
    for (start, (x, z, r)) in [
        (-27., 12., 3.),
        (-21., -10., 9.),
        (27., -16., 3.),
        (27., 3., 3.),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..=n / 4 {
            let angle = TAU * (0.25 * (start + 1) as f32 + i as f32 / n as f32);
            bridge.push(Vec2::new(x, z) + Vec2::from_angle(angle) * r);
        }
    }
    if hollow {
        // The bridge wraps the hollow rotunda's base rather than crossing its atrium.
        let r = super::guggenheim_rotunda::outer(5.55) + 0.05;
        bridge = super::guggenheim_rotunda::bite(&bridge, ROTUNDA, r);
    }
    slab(&mut m, IVORY, &bridge, 3.8, 5.55);
    if lobby {
        let (centre, half) = (Vec2::new(5., -6.), Vec2::splat(7.));
        if hollow {
            let r = super::guggenheim_rotunda::outer(3.8) + 0.05;
            let outline =
                super::guggenheim_rotunda::outside_circle(centre - half, centre + half, ROTUNDA, r);
            slab(&mut m, GLASS, &outline, 0., 3.8);
        } else {
            block(&mut m, GLASS, centre, 0., 3.8, half * 2.);
        }
        if lod == Lod::Full {
            for i in 0..10 {
                block(
                    &mut m,
                    FRAME,
                    Vec2::new(-1. + 1.4 * i as f32, -13.),
                    GROUND_TOP_M,
                    3.8,
                    Vec2::new(0.1, 0.18),
                );
            }
        }
    }

    let monitor = Vec2::new(19.4, -5.8);
    round(&mut m, SHADE, monitor, &[(9., 0.), (9., 14.6)], n);
    for (r, base, top) in [(10.35, 5.55, 7.7), (10., 9.35, 11.3), (9.6, 13., 14.9)] {
        round(&mut m, IVORY, monitor, &[(r, base), (r, top)], n);
    }
    round(
        &mut m,
        GLASS,
        monitor,
        &[(4.8, 14.9), (4.6, 15.5), (0., 16.)],
        n,
    );
    round(
        &mut m,
        IVORY,
        Vec2::new(10., -5.),
        &[(2.6, 0.), (2.6, 17.)],
        n / 2,
    );
    if lod == Lod::Full {
        for i in 0..36 {
            let d = Vec2::from_angle(TAU * i as f32 / 36.);
            wire(
                m.part(FRAME),
                at(monitor + d * 9., 5.6),
                at(monitor + d * 9., 14.7),
                0.11,
            );
        }
        for x in [4., 6.4, 8.8] {
            lathe(
                m.part(GLASS),
                Vec2::new(x, -12.5),
                &[(0.95, 5.55), (0.8, 5.78)],
                16,
                0.,
            );
        }
    }
    if annex > 0. {
        let centre = Vec2::new(12., 13.8);
        let size = Vec2::new(36., 9.75);
        if hollow {
            let outline = super::guggenheim_rotunda::outside_circle(
                centre - size * 0.5,
                centre + size * 0.5,
                ROTUNDA,
                clear,
            );
            slab(&mut m, [221, 215, 199], &outline, 0., annex);
        } else {
            block(&mut m, [221, 215, 199], centre, 0., annex, size);
        }
        block(
            &mut m,
            GLASS,
            Vec2::new(18., 6.),
            0.,
            13.5,
            Vec2::new(23., 6.),
        );
        if hollow {
            let half = size * 0.5 + 0.06;
            let band = super::guggenheim_rotunda::outside_circle(
                centre - half,
                centre + half,
                ROTUNDA,
                clear - 0.06,
            );
            for y in [7., 12., 23., 31., 35., 38.5] {
                if y < annex {
                    slab(&mut m, SHADE, &band, y, y + 0.8);
                }
            }
        }
    }
    m
}

// Saadiyat Island. Here +x is east and +z is south. The terraces stand above
// sea level even where the regional coast grid misses the tip of the island.
const QUAY: f32 = 4.;
const ONYX: Colour = [231, 167, 74];
const STEEL: Colour = [148, 164, 174];

/// Centre and radius of each broad opening and its narrower, elevated throat.
/// The gallery cluster fans out around the atrium, with two long cones reaching
/// out over the north and south terraces.
struct Cone {
    mouth: Vec3,
    throat: Vec3,
    wide: f32,
    narrow: f32,
}

impl Cone {
    fn new(base: [f32; 3], top: [f32; 4]) -> Self {
        let [x, z, wide] = base;
        let [tx, tz, height, narrow] = top;
        // Seat the lower lip on the terrace and keep the upper lip at the
        // stated height. Both circles lie perpendicular to the cone axis.
        let run = Vec2::new(tx - x, tz - z).length();
        let rise = height - QUAY;
        // The projected radii depend on the slope between the centres.
        // Recompute that slope until the end heights agree to within 1 mm.
        let mut projection = run / run.hypot(rise);
        for _ in 0..12 {
            let dy = rise - (wide + narrow) * projection;
            projection = run / run.hypot(dy);
        }
        let mouth = Vec3::new(x, QUAY + wide * projection, z);
        let throat = Vec3::new(tx, height - narrow * projection, tz);
        Self {
            mouth,
            throat,
            wide,
            narrow,
        }
    }

    fn build(&self, m: &mut Model, lod: Lod, gold: bool) {
        let axis = (self.throat - self.mouth).normalize();
        let u = axis.cross(Vec3::Y).normalize();
        let v = axis.cross(u);
        let point = |t: f32, angle: f32| {
            let r = self.wide + t * (self.narrow - self.wide);
            self.mouth.lerp(self.throat, t) + (u * angle.cos() + v * angle.sin()) * r
        };
        let n = match lod {
            Lod::Full => 32,
            Lod::Mid => 16,
            Lod::Far => 8,
        };
        let skin = if gold { ONYX } else { STEEL };
        let ribs = if gold { [147, 91, 41] } else { [213, 219, 217] };
        // Both skins face the player, including through the open ends.
        for (colour, sign) in [(skin, 1.), (if gold { [177, 119, 63] } else { SHADE }, -1.)] {
            let b = m.smooth_part(colour);
            for i in 0..n {
                let a = TAU * i as f32 / n as f32;
                let b_angle = TAU * (i + 1) as f32 / n as f32;
                let p = point(0., a);
                face(
                    b,
                    &[p, point(0., b_angle), point(1., b_angle), point(1., a)],
                    (p - self.mouth) * sign,
                );
            }
        }
        if lod != Lod::Far {
            let b = m.part(ribs);
            let rows = if lod == Lod::Full { 10 } else { 1 };
            for i in 0..n {
                let a = TAU * i as f32 / n as f32;
                let next = TAU * (i + 1) as f32 / n as f32;
                if lod == Lod::Full && i % 2 == 0 {
                    wire(b, point(0., a), point(1., a), 0.27);
                }
                for j in 0..=rows {
                    let t = j as f32 / rows as f32;
                    let rim = j == 0 || j == rows;
                    wire(
                        b,
                        point(t, a),
                        point(t, next),
                        if rim { 0.42 } else { 0.14 },
                    );
                }
            }
        }
        // Tile the sloping shell only. One bounding box would seal the opening.
        let slices = (self.mouth.distance(self.throat) / 11.).ceil() as usize;
        for i in 0..12 {
            let (a, b) = (TAU * i as f32 / 12., TAU * (i + 1) as f32 / 12.);
            for j in 0..slices {
                let (t, s) = (j as f32 / slices as f32, (j + 1) as f32 / slices as f32);
                let p = [point(t, a), point(t, b), point(s, a), point(s, b)];
                let lo = p.into_iter().reduce(Vec3::min).unwrap();
                let hi = p.into_iter().reduce(Vec3::max).unwrap();
                m.collide((lo + hi) * 0.5, hi - lo + Vec3::splat(0.5));
            }
        }
    }
}

fn gallery(
    m: &mut Model,
    lod: Lod,
    centre: Vec2,
    size: Vec2,
    angle: f32,
    top: f32,
    colour: Colour,
) {
    let turn = Vec2::from_angle(angle.to_radians());
    let rectangle = |inset| {
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(x, z)| centre + turn.rotate(Vec2::new(x, z) * (size * 0.5 - Vec2::splat(inset))))
    };
    slab(m, colour, &rectangle(0.), QUAY, top);
    if lod != Lod::Far {
        let roof = rectangle(0.9);
        prism(m.part([173, 161, 144]), &roof, top, top + 0.12, false);
        if lod == Lod::Full {
            // Thin parapets and roof lights break up the flat roofs from above.
            for (&a, &b) in roof.iter().zip(roof.iter().cycle().skip(1)) {
                wire(m.part(IVORY), at(a, top + 0.25), at(b, top + 0.25), 0.36);
            }
            for i in -1..=1 {
                let p = centre + turn * (size.x * 0.21 * i as f32);
                m.part(GLASS).cuboid(
                    at(p, top + 0.36),
                    Vec3::new(size.x * 0.09, 0.65, size.y * 0.42),
                    Quat::from_rotation_y(-angle.to_radians()),
                );
            }
        }
    }
}

pub fn abu_dhabi(lod: Lod) -> Model {
    let mut m = Model::default();
    let terrace = [
        (-122., 35.),
        (-75., 34.),
        (-50., -9.),
        (-63., -42.),
        (-36., -72.),
        (1., -48.),
        (11., -99.),
        (38., -89.),
        (53., -159.),
        (114., -118.),
        (75., -71.),
        (60., -40.),
        (94., -27.),
        (122., -41.),
        (129., 82.),
        (111., 89.),
        (125., 104.),
        (106., 135.),
        (67., 115.),
        (33., 116.),
        (11., 134.),
        (-9., 133.),
        (-14., 161.),
        (-55., 147.),
        (-85., 118.),
        (-67., 95.),
        (-123., 95.),
    ]
    .map(Vec2::from);
    prism(m.part([159, 141, 118]), &terrace, -4., QUAY, true);
    // Narrow strips follow the inlets between the projecting terraces.
    super::parts::prism_colliders_in_rows(&mut m, &terrace, -4., QUAY, 80);
    if lod != Lod::Far {
        let edge = m.part(STONE);
        for (&a, &b) in terrace.iter().zip(terrace.iter().cycle().skip(1)) {
            wire(edge, at(a, QUAY), at(b, QUAY), 0.72);
        }
    }
    // Stepped limestone galleries around the blue glazed atrium. The taller
    // blocks have different orientations from the pavilions out on the piers.
    for (x, z, w, d, angle, top, c) in [
        (17., 34., 85., 69., 29., 44., GLASS),
        (13., 5., 32., 29., 29., 72., STONE),
        (49., 23., 32., 27., 28., 66., IVORY),
        (-15., 13., 27., 34., 42., 59., IVORY),
        (-27., 49., 38., 30., 9., 51., STONE),
        (2., 68., 32., 27., -16., 64., IVORY),
        (43., 65., 28., 34., 31., 48., STONE),
        (75., 58., 30., 40., 28., 39., IVORY),
        (65., -4., 28., 26., -7., 43., STONE),
        (23., -35., 29., 38., 16., 37., IVORY),
        (-42., -39., 20., 25., 43., 32., STONE),
        (-55., 77., 24., 28., 15., 35., IVORY),
        (-58., 109., 32., 23., -34., 21., STONE),
        (7., 109., 39., 24., -4., 22., IVORY),
        (95., 104., 37., 23., 26., 19., STONE),
        (98., 12., 29., 31., -8., 26., STONE),
    ] {
        gallery(&mut m, lod, Vec2::new(x, z), Vec2::new(w, d), angle, top, c);
    }
    // Rounded metal-clad drums between the stone galleries.
    let n = match lod {
        Lod::Full => 40,
        Lod::Mid => 20,
        Lod::Far => 10,
    };
    for (x, z, r, top) in [
        (-8., -20., 16., 49.),
        (29., 79., 18., 41.),
        (50., -23., 14., 52.),
    ] {
        round(
            &mut m,
            [105, 94, 85],
            Vec2::new(x, z),
            &[(r - 3., QUAY), (r, top - 8.), (r, top)],
            n,
        );
    }
    Cone::new([35., 43., 21.], [10., 35., 88., 9.]).build(&mut m, lod, true);
    for (mouth, top) in [
        ([75., -112., 24.], [34., -12., 59., 7.]),
        ([-20., -46., 16.], [-1., -2., 54., 6.]),
        ([-46., -8., 16.], [-11., 22., 61., 6.]),
        ([-91., 62., 23.], [-11., 48., 74., 7.]),
        ([-32., 124., 19.], [-11., 65., 66., 6.]),
        ([48., 97., 18.], [27., 52., 77., 6.]),
        ([93., 83., 16.], [62., 40., 53., 6.]),
        ([109., 47., 18.], [67., 39., 40., 6.]),
        ([85., -11., 17.], [53., 20., 58., 6.]),
    ] {
        Cone::new(mouth, top).build(&mut m, lod, false);
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::landmarks::{Entry, standing_at, table::shipped};

    fn entry(id: &str) -> &'static Entry {
        shipped().entries.iter().find(|e| e.id == id).unwrap()
    }

    fn hits(m: &Model, point: Vec3) -> bool {
        m.colliders
            .iter()
            .any(|b| (point - b.centre).abs().cmple(b.half).all())
    }

    #[test]
    fn fifth_avenue_drive_lobby_and_annex_change_independently() {
        let e = entry("guggenheim-new-york");
        assert!(standing_at(e, YearsBp::of_year(1929)).is_none());
        for (year, lobby, annex, tower) in [
            (1959, false, false, false),
            (1968, false, true, false),
            (1991, true, true, false),
            (2026, true, true, true),
        ] {
            let s = standing_at(e, YearsBp::of_year(year)).unwrap();
            let m = match &s.params {
                timefly_core::landmarks::params::Params::GuggenheimNy(p) => {
                    crate::models::compact(manhattan(Lod::Full, p.annex_m, p.lobby))
                }
                other => panic!("unexpected params: {other:?}"),
            }
            .unwrap();
            // The skylight closes the hollow atrium overhead.
            assert!(hits(&m, at(ROTUNDA, 27.5)));
            assert!(hits(&m, Vec3::new(5., 5., -11.)));
            assert_eq!(hits(&m, Vec3::new(5., 2., -11.)), lobby);
            assert_eq!(hits(&m, Vec3::new(19., 10., 14.)), annex);
            assert_eq!(hits(&m, Vec3::new(19., 38., 14.)), tower);
        }
    }

    #[test]
    fn saadiyat_has_a_solid_quay_and_open_cone_mouths() {
        let e = entry("guggenheim-abu-dhabi");
        assert!(standing_at(e, YearsBp::of_year(2025)).is_none());
        let s = standing_at(e, YearsBp(0.)).unwrap();
        let m = match &s.params {
            timefly_core::landmarks::params::Params::GuggenheimAbuDhabi(_) => {
                crate::models::compact(abu_dhabi(Lod::Full))
            }
            other => panic!("unexpected params: {other:?}"),
        }
        .unwrap();
        assert!(hits(&m, Vec3::new(-94., 2., 62.)));
        assert!(!hits(&m, Vec3::new(-94., 2., -62.)));
        assert!(!hits(&m, Vec3::new(-91., 23., 62.)));
        assert!(!hits(&m, Vec3::new(75., 27., -112.)));
        assert!(hits(&m, Vec3::new(13., 64., 5.)));
        assert!(m.colliders.len() < 1200);
    }

    #[test]
    fn every_guggenheim_stage_fits_its_site_and_simplifies_at_distance() {
        for id in ["guggenheim-new-york", "guggenheim-abu-dhabi"] {
            let e = entry(id);
            let [length, width] = e.footprint.rect.map(|v| v as f32);
            for s in &e.stages {
                let mut previous = 40_000;
                for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                    let m = match &s.params {
                        timefly_core::landmarks::params::Params::GuggenheimNy(p) => {
                            crate::models::compact(manhattan(lod, p.annex_m, p.lobby))
                        }
                        timefly_core::landmarks::params::Params::GuggenheimAbuDhabi(_) => {
                            crate::models::compact(abu_dhabi(lod))
                        }
                        other => panic!("unexpected params: {other:?}"),
                    }
                    .unwrap();
                    let mut count = 0;
                    let mut top = 0_f32;
                    for tri in m.triangles() {
                        count += 1;
                        for p in tri {
                            assert!(
                                p.is_finite()
                                    && p.x.abs() <= length / 2.
                                    && p.z.abs() <= width / 2.,
                                "{id} {p}"
                            );
                            top = top.max(p.y);
                        }
                    }
                    let expected = match (id, s.from.get()) {
                        ("guggenheim-abu-dhabi", _) => 88.,
                        (_, 1992) => 41.15,
                        _ => 28.95,
                    };
                    assert!((top - expected).abs() < 0.5, "{id} {top}");
                    assert!(count > 0 && count < previous, "{id} {lod:?} {count}");
                    previous = count;
                }
            }
        }
    }
}
