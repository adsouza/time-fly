//! Smaller land animals, island endemics and basking turtles.
use super::*;
use Vec3 as V;
use modern::Animal::{self, *};
use timefly_core::{
    deep_time::PRESENT_YEAR_CE,
    geo::{geo_to_latlon, render_to_geo},
    terrain::{blended_water, swash::swash_crest_m},
};
const DARK: [u8; 3] = [33, 29, 24];

fn layers<const N: usize>(parts: [(Builder, [u8; 3], Motion); N]) -> Model {
    parts
        .into_iter()
        .map(|(b, c, m)| (painted(b, c), m))
        .collect()
}

// Offset plates on the back of a domed shell. Leave the darker base
// visible between the plates and around the rim.
fn shell(b: &mut Builder, centre: V, r: V) {
    for row in 0..4 {
        let count = 4 + row * 3;
        for i in 0..count {
            let point = |u: f32, t: f32| {
                let a =
                    (i as f32 + u + 0.5 * (row % 2) as f32) * std::f32::consts::TAU / count as f32;
                let angle = (row as f32 + t) * 0.371;
                centre + r * V::new(a.cos() * angle.sin(), angle.cos(), a.sin() * angle.sin())
            };
            for j in 0..4 {
                let u = 0.035 + j as f32 * 0.232;
                b.add(
                    &[
                        point(u, 0.05),
                        point(u + 0.232, 0.05),
                        point(u + 0.232, 0.95),
                        point(u, 0.95),
                    ],
                    &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]],
                );
            }
        }
    }
}
pub(super) fn turtle(giant: bool) -> Model {
    let (mut body, mut plates, mut feet, mut head, mut eyes, mut jaw) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let scale = if giant { 1. } else { 0.235 };
    let p = |x, y, z| V::new(x, y, z) * scale;
    let centre = p(-0.04, 0.39, 0.);
    let r = p(0.688, if giant { 0.56 } else { 0.315 }, 0.514);
    oval(&mut body, centre, r * V::new(1., 0.49, 1.));
    oval(
        &mut body,
        centre + V::Y * r.y * 0.4,
        r * V::new(0.88, 0.6, 0.88),
    );
    shell(&mut plates, centre, r * 1.045);
    let pivot = p(0.44, 0.397, 0.);
    let skull = if giant {
        p(0.983, 0.682, 0.)
    } else {
        p(0.904, 0.503, 0.)
    };
    let w = if giant { 0.118 } else { 0.093 };
    cenozoic::curve(
        &mut head,
        &[pivot, p(0.723, 0.396, 0.), skull],
        0.143 * scale,
        w * scale,
    );
    oval(&mut head, skull, p(0.184, 0.142, 0.13));
    oval(
        &mut jaw,
        skull + p(0.07, -0.101, 0.),
        p(0.112, 0.055, 0.098),
    );
    for d in [-1., 1.] {
        oval(
            &mut eyes,
            skull + p(0.079, 0.051, d * 0.109),
            V::splat(0.027 * scale),
        );
        for side in [-1., 1.] {
            let foot = p(side * 0.476, 0.084, d * 0.404);
            taper(
                &mut feet,
                p(side * 0.32, 0.386, d * 0.266),
                foot,
                0.155 * scale,
                w * scale,
            );
            oval(&mut feet, foot, p(0.141, 0.092, 0.119));
            for i in -1..=1 {
                let a = foot + p(0.104, -0.034, 0.052 * i as f32);
                taper(
                    &mut plates,
                    a,
                    a + p(0.056, -0.025, 0.),
                    0.025 * scale,
                    0.009 * scale,
                );
            }
        }
    }
    taper(
        &mut feet,
        p(-0.53, 0.32, 0.),
        p(-0.84, 0.16, 0.),
        0.059 * scale,
        0.009 * scale,
    );
    let skin = if giant {
        [114, 102, 84]
    } else {
        [118, 137, 65]
    };
    let look = Motion::Head(pivot, Style::Grazer);
    layers([
        (body, [53, 47, 38], Motion::Still),
        (
            plates,
            if giant { [94, 80, 60] } else { [79, 91, 43] },
            Motion::Still,
        ),
        (feet, skin, Motion::Still),
        (head, skin, look),
        (eyes, DARK, look),
        (jaw, skin, Motion::Chew(skull - p(0., 0.08, 0.))),
    ])
}

pub(super) fn iguana(marine: bool) -> Model {
    let (mut body, mut crest, mut head, mut eyes) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let v = V::new;
    let coat = if marine { [60, 65, 62] } else { [190, 133, 44] };
    let trim = if marine {
        [111, 103, 94]
    } else {
        [238, 184, 59]
    };
    oval(&mut body, v(0., 0.124, 0.), v(0.32, 0.117, 0.13));
    cenozoic::curve(
        &mut body,
        &[
            v(-0.2, 0.121, 0.),
            v(-0.426, 0.07, 0.),
            v(-0.69, 0.032, 0.1),
            v(-0.97, 0.022, 0.075),
        ],
        0.097,
        0.008,
    );
    for i in 0..16 {
        let f = i as f32 / 15.;
        let a = v(
            0.287 - 0.64 * f,
            0.234 - 0.125 * (2. * f - 0.85).powi(2),
            0.,
        );
        taper(
            &mut crest,
            a,
            a + v(-0.034, 0.126 - 0.067 * f, 0.),
            0.026,
            0.002,
        );
    }
    let pivot = v(0.232, 0.17, 0.);
    oval(&mut head, v(0.354, 0.199, 0.), v(0.165, 0.119, 0.119));
    oval(
        &mut head,
        v(0.446, 0.177, 0.),
        v(if marine { 0.09 } else { 0.124 }, 0.075, 0.092),
    );
    for d in [-1., 1.] {
        oval(&mut eyes, v(0.42, 0.237, d * 0.098), V::splat(0.021));
        oval(
            &mut head,
            v(0.329, 0.151, d * 0.099),
            v(0.079, 0.077, 0.041),
        );
        for s in [-1., 1.] {
            let knee = v(0.126 * s, 0.118, d * 0.225);
            let foot = v(0.239 * s, 0.024, d * 0.248);
            taper(
                &mut body,
                v(s * 0.189, 0.128, d * 0.063),
                knee,
                0.066,
                0.042,
            );
            taper(&mut body, knee, foot, 0.041, 0.023);
            for i in -2..=2 {
                taper(
                    &mut crest,
                    foot,
                    foot + v(0.073, -0.021, i as f32 * 0.026),
                    0.011,
                    0.003,
                );
            }
        }
    }
    let look = Motion::Head(pivot, Style::Hunter);
    layers([
        (body, coat, Motion::Still),
        (crest, trim, Motion::Still),
        (head, coat, look),
        (eyes, DARK, look),
    ])
}

pub(super) fn armadillo() -> Model {
    let (mut armour, mut ridges, mut head, mut eyes) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let v = V::new;
    oval(&mut armour, v(0., 0.163, 0.), v(0.316, 0.174, 0.164));
    for i in -4..=4 {
        oval(
            &mut ridges,
            v(0.032 * i as f32, 0.163, 0.),
            v(0.014, 0.186, 0.177) * (1. - 0.005 * (i * i) as f32),
        );
    }
    cenozoic::curve(
        &mut armour,
        &[
            v(-0.244, 0.146, 0.),
            v(-0.366, 0.061, 0.),
            v(-0.556, 0.018, 0.05),
        ],
        0.047,
        0.007,
    );
    let pivot = v(0.234, 0.164, 0.);
    oval(&mut head, v(0.314, 0.168, 0.), v(0.107, 0.084, 0.084));
    taper(
        &mut head,
        v(0.356, 0.164, 0.),
        v(0.501, 0.072, 0.),
        0.07,
        0.024,
    );
    oval(&mut eyes, v(0.502, 0.069, 0.), V::splat(0.022));
    for d in [-1., 1.] {
        oval(&mut eyes, v(0.367, 0.193, 0.067 * d), V::splat(0.012));
        taper(
            &mut head,
            v(0.287, 0.21, 0.048 * d),
            v(0.248, 0.328, 0.082 * d),
            0.033,
            0.014,
        );
        for s in [-1., 1.] {
            let foot = v(0.193 * s, 0.026, 0.113 * d);
            taper(
                &mut armour,
                v(0.16 * s, 0.151, 0.091 * d),
                foot,
                0.051,
                0.031,
            );
            oval(&mut ridges, foot, v(0.065, 0.028, 0.034));
        }
    }
    let look = Motion::Head(pivot, Style::Grazer);
    layers([
        (armour, [104, 84, 70], Motion::Still),
        (ridges, [157, 131, 103], Motion::Still),
        (head, [134, 107, 87], look),
        (eyes, DARK, look),
    ])
}

pub(super) fn ostrich() -> Model {
    let (mut feathers, mut white, mut legs, mut head, mut eyes, mut beak) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let v = V::new;
    oval(&mut feathers, v(0., 1.266, 0.), v(0.626, 0.463, 0.435));
    oval(&mut white, v(-0.557, 1.51, 0.), v(0.267, 0.166, 0.292));
    for d in [-1., 1.] {
        oval(
            &mut feathers,
            v(-0.02, 1.329, 0.325 * d),
            v(0.49, 0.265, 0.153),
        );
        oval(
            &mut white,
            v(-0.237, 1.163, 0.37 * d),
            v(0.273, 0.092, 0.086),
        );
        let foot = v(0., 0.058, d * 0.197);
        cenozoic::curve(
            &mut legs,
            &[
                v(0., 1.121, 0.19 * d),
                v(0.094, 0.913, 0.214 * d),
                v(-0.167, 0.566, 0.22 * d),
                foot,
            ],
            0.107,
            0.041,
        );
        for z in [0., 0.076] {
            taper(
                &mut legs,
                foot,
                foot + v(0.255 - z, -0.035, z * d),
                0.054,
                0.017,
            );
        }
    }
    let pivot = v(0.569, 2.398, 0.);
    cenozoic::curve(
        &mut legs,
        &[
            v(0.292, 1.447, 0.),
            v(0.526, 1.737, 0.),
            v(0.52, 2.129, 0.),
            pivot,
        ],
        0.145,
        0.072,
    );
    oval(
        &mut head,
        pivot + v(0.045, 0.065, 0.),
        v(0.155, 0.139, 0.124),
    );
    taper(
        &mut beak,
        pivot + v(0.126, 0.041, 0.),
        pivot + v(0.332, 0.016, 0.),
        0.08,
        0.019,
    );
    for d in [-1., 1.] {
        oval(
            &mut eyes,
            pivot + v(0.104, 0.098, d * 0.107),
            V::splat(0.034),
        );
    }
    let look = Motion::Head(pivot, Style::Bird);
    layers([
        (feathers, [39, 37, 35], Motion::Breathe),
        (white, [244, 233, 207], Motion::Breathe),
        (legs, [194, 145, 114], Motion::Still),
        (head, [201, 169, 138], look),
        (eyes, DARK, look),
        (beak, [224, 147, 91], look),
    ])
}

pub(super) fn dodo() -> Model {
    let v = V::new;
    let [
        mut body,
        mut wings,
        mut curls,
        mut legs,
        mut head,
        mut dark,
        mut bill,
    ] = std::array::from_fn(|_| Builder::default());
    oval(&mut body, v(-0.035, 0.462, 0.), v(0.374, 0.294, 0.238));
    oval(&mut body, v(0.181, 0.581, 0.), v(0.178, 0.224, 0.174));
    let pivot = v(0.247, 0.765, 0.);
    taper(&mut body, v(0.159, 0.593, 0.), pivot, 0.16, 0.089);
    // Short, swept wings and the upturned fan of pale tail plumes.
    for d in [-1., 1.] {
        oval(
            &mut wings,
            v(0.01, 0.513, d * 0.216),
            v(0.148, 0.093, 0.057),
        );
        for i in 0..3 {
            let f = i as f32;
            taper(
                &mut curls,
                v(-0.066, 0.52 - f * 0.024, d * 0.243),
                v(-0.228 + 0.029 * f, 0.431 - 0.026 * f, d * 0.257),
                0.031,
                0.008,
            );
        }
        let ankle = v(-0.023, 0.048, 0.107 * d);
        let hock = v(-0.075, 0.174, 0.107 * d);
        taper(&mut legs, v(0.03, 0.327, 0.107 * d), hock, 0.062, 0.036);
        taper(&mut legs, hock, ankle, 0.036, 0.026);
        for z in [-0.071_f32, 0., 0.071] {
            taper(
                &mut legs,
                ankle,
                ankle + v(0.161 - z.abs() * 0.65, -0.034, z),
                0.025,
                0.012,
            );
        }
        taper(&mut legs, ankle, ankle + v(-0.075, -0.032, 0.), 0.023, 0.01);
    }
    for i in -2..=2 {
        let f = i as f32;
        let z = f * 0.047;
        let y = 0.788 - 0.033 * f.abs();
        cenozoic::curve(
            &mut curls,
            &[
                v(-0.284, 0.595, z),
                v(-0.432, y - 0.074, z),
                v(-0.421, y, z),
                v(-0.349, y + 0.012, z),
            ],
            0.054,
            0.012,
        );
    }
    oval(&mut head, v(0.304, 0.794, 0.), v(0.137, 0.128, 0.114));
    // The entire bill, including its contrasting hooked tip, tracks the fly.
    taper(
        &mut dark,
        v(0.377, 0.794, 0.),
        v(0.552, 0.771, 0.),
        0.079,
        0.054,
    );
    oval(&mut bill, v(0.556, 0.784, 0.), v(0.079, 0.067, 0.06));
    taper(
        &mut bill,
        v(0.598, 0.79, 0.),
        v(0.639, 0.711, 0.),
        0.044,
        0.022,
    );
    taper(
        &mut bill,
        v(0.639, 0.711, 0.),
        v(0.606, 0.68, 0.),
        0.022,
        0.004,
    );
    for d in [-1., 1.] {
        oval(&mut bill, v(0.366, 0.832, d * 0.095), V::splat(0.028));
        oval(&mut dark, v(0.371, 0.833, d * 0.109), V::splat(0.02));
    }
    let look = Motion::Head(pivot, Style::Bird);
    layers([
        (body, [129, 121, 111], Motion::Still),
        (wings, [90, 83, 79], Motion::Still),
        (curls, [241, 228, 197], Motion::Still),
        (legs, [200, 142, 61], Motion::Still),
        (head, [98, 94, 93], look),
        (dark, DARK, look),
        (bill, [226, 168, 84], look),
    ])
}

// Include the late Pleistocene stops, stopping before the million-year jump.
pub(super) const DODO_MAX_AGE: f64 = 100_000.;
fn mauritius(age: f64, lat: f64, lon: f64) -> bool {
    age > f64::from(PRESENT_YEAR_CE - 1700)
        && age <= DODO_MAX_AGE
        && (-20.54..=-19.97).contains(&lat)
        && (57.29..=57.81).contains(&lon)
}

// Island envelopes in the present-day frame. Ground and coast tests below
// clip them to the actual shoreline of each snapshot.
fn islands(lat: f64, lon: f64, h: f32, sea: bool, seed: u32) -> Option<Animal> {
    let within = |a: f64, b: f64, c: f64, d: f64| (a..=b).contains(&lat) && (c..=d).contains(&lon);
    if !within(-1.45, 1.72, -92.07, -89.2) || h <= 0. {
        return None;
    }
    if sea && h < 14. {
        return Some(MarineIguana);
    }
    let isabela = within(-1.09, 0.19, -91.69, -90.73)
        && !within(-0.51, -0.23, -91.73, -91.39)
        && !within(-0.45, -0.12, -90.95, -90.73);
    let santa_cruz = within(-0.81, -0.47, -90.56, -90.15);
    let santiago = within(-0.44, -0.12, -90.95, -90.53);
    let tortoise = isabela
        || santa_cruz
        || santiago
        || within(-1., -0.65, -89.67, -89.2)
        || within(-1.42, -1.32, -89.77, -89.6)
        || within(-0.65, -0.58, -90.7, -90.63);
    let iguana = isabela
        || santa_cruz
        || santiago
        || within(-0.51, -0.23, -91.73, -91.39)
        || within(-0.86, -0.78, -90.12, -90.);
    if iguana && h < 350. && (!tortoise || seed & 16 != 0) {
        Some(LandIguana)
    } else if tortoise && (3.0..=850.).contains(&h) {
        Some(Tortoise)
    } else {
        None
    }
}

fn turtle_region(lat: f64, lon: f64) -> bool {
    let within = |a: f64, b: f64, c: f64, d: f64| (a..=b).contains(&lat) && (c..=d).contains(&lon);
    within(27., 46., -98., -75.)
        || within(-18., 6., -76., -49.)
        || within(38., 47., -8., 39.)
        || within(-26., 15., 12., 39.)
        || within(8., 28., 73., 105.)
        || within(20., 36., 105., 121.)
        || within(-36., -16., 142., 153.)
}

pub(super) fn special(h: &herds::Habitat<'_>, seed: u32) -> Option<(Animal, DVec3, f32)> {
    let g = &h.view.grid;
    let c = h.centre;
    let id = herds::mix(seed ^ 0xc5a39a27);
    if id % 10 >= 3 {
        return None;
    }
    let (lat, lon) = geo_to_latlon(render_to_geo(g.spec.frame().local_to_dir(c.x, c.y)));
    let gal = (-1.45..=1.72).contains(&lat) && (-92.07..=-89.2).contains(&lon);
    let dodo = mauritius(g.spec.snapshot.0, lat, lon);
    if !dodo && (g.spec.snapshot.0 > 21000. || (!gal && !turtle_region(lat, lon))) {
        return None;
    }
    let ground = |p: DVec2| drawn_ground_m(g, &h.view.settings, p.x, p.y, 0);
    let dry = |p: DVec2| {
        let w = blended_water(g, p.x, p.y);
        let y = ground(p);
        w.ribbon_m < 0. || (y > w.level_m && swash_crest_m(g, p.x, p.y) <= 0.)
    };
    let mut pos = c;
    let mut yaw = (id % 628) as f32 * 0.01;
    let kind = if dodo {
        if ground(c) <= 0. {
            return None;
        }
        Dodo
    } else if gal {
        let y = ground(c);
        let coast = y < 14.
            && (0..8).any(|j| {
                let p = c + DVec2::from_angle(j as f64 * std::f64::consts::FRAC_PI_4) * 65.;
                let w = blended_water(g, p.x, p.y);
                w.level_m.abs() < 0.05 && w.thickness_m > 0.
            });
        islands(lat, lon, y, coast, id)?
    } else {
        // Straddle the bank, then move just far enough inland for the entire shell.
        let wet = |p: DVec2| {
            let w = blended_water(g, p.x, p.y);
            w.level_m > 0.5
                && w.ribbon_m >= 0.
                && w.thickness_m > 0.
                && w.flow[0].hypot(w.flow[1]) < 1.5
        };
        let centre_wet = wet(c);
        let end = (0..8).find_map(|i| {
            let p = c + DVec2::from_angle(i as f64 * std::f64::consts::FRAC_PI_4) * 23.;
            (wet(p) != centre_wet).then_some(p)
        })?;
        let (mut a, mut b) = if centre_wet { (end, c) } else { (c, end) };
        let axis = (b - a).normalize();
        for _ in 0..10 {
            let mid = (a + b) * 0.5;
            if wet(mid) {
                b = mid;
            } else {
                a = mid;
            }
        }
        if !wet(b + axis * 0.25) {
            return None;
        }
        // Standing water can wash up a gentle bank. Keep the head above the crest too.
        pos = (0..=25)
            .map(|step| a - axis * (0.59 + f64::from(step)))
            .take_while(|p| (*p - c).abs().max_element() < 29.)
            .find(|&p| dry(p) && dry(p + axis * 0.23))?;
        let level = blended_water(g, b.x, b.y).level_m;
        if (ground(pos) - level).abs() > 0.85 {
            return None;
        }
        yaw = (-axis.y).atan2(axis.x) as f32;
        Turtle
    };
    if !dry(pos) || (h.cleared)(pos.x, pos.y) {
        return None;
    }
    let y = ground(pos);
    let (radius, tolerance) = match kind {
        Dodo => (0.46, 0.064),
        Tortoise => (0.62, 0.086),
        Turtle => (0.16, 0.023),
        _ => (0.31, 0.049),
    };
    if h.trees
        .iter()
        .any(|(t, r)| pos.distance(*t) < radius + r + 0.46)
    {
        return None;
    }
    for dir in [DVec2::X, -DVec2::X, DVec2::Y, -DVec2::Y] {
        let p = pos + dir * radius;
        if !dry(p) || (ground(p) - y).abs() > tolerance {
            return None;
        }
    }
    Some((kind, DVec3::new(pos.x, y as f64, pos.y), yaw))
}

#[cfg(test)]
pub(super) fn sampled_animals() -> [Animal; 6] {
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    let encounter =
        |lat: f64, lon: f64, level: f32, slope: f32, x: f64, river: bool, expected: Animal| {
            let mut view = drinking::tests::bank(level, slope, river);
            let spec = &mut std::sync::Arc::get_mut(&mut view.grid).unwrap().spec;
            if expected == Dodo {
                spec.snapshot.0 = f64::from(PRESENT_YEAR_CE - 1699);
            }
            spec.center = geo_to_render(latlon_to_geo(lat, lon));
            let habitat = herds::Habitat {
                view: &view,
                centre: DVec2::new(x, 0.),
                forest: &[],
                trees: &[],
                cleared: &|_, _| false,
            };
            let (s, p, _) = (0..300)
                .filter_map(|seed| special(&habitat, seed))
                .find(|(s, _, _)| *s == expected)
                .unwrap_or_else(|| panic!("missing {expected:?}"));
            assert!(p.y > level as f64);
            if expected == Turtle {
                assert!((-27.0..-0.5).contains(&p.x));
                assert!(swash_crest_m(&view.grid, p.x, p.z) <= 0.);
                if river {
                    assert!(p.x > -1.);
                }
            }
            s
        };
    [
        encounter(-20.24, 57.55, 0., 0.024, -1500., false, Dodo),
        encounter(-0.63, -90.35, 0., 0.024, -1500., false, Tortoise),
        encounter(-0.63, -90.35, 0., 0.024, -1500., false, LandIguana),
        encounter(-0.63, -90.35, 0., 0.024, -30., false, MarineIguana),
        encounter(32., -86., 125., 0.025, -4., false, Turtle),
        encounter(32., -86., 125., 0.025, -4., true, Turtle),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{vegetation::continent::Continent::*, worldgen::biome::BiomeClass::*};
    #[test]
    fn dodos_only_on_mauritius_before_1700() {
        let cutoff = f64::from(PRESENT_YEAR_CE - 1700);
        for age in [0., cutoff - 1., cutoff, 1e6] {
            assert!(!mauritius(age, -20.24, 57.55));
        }
        for age in [cutoff + 1., 500., 21000., 100000.] {
            assert!(mauritius(age, -20.24, 57.55));
            assert!(!mauritius(age, -21.13, 55.53)); // Réunion
            assert!(!mauritius(age, -19.72, 63.42)); // Rodrigues
        }
    }
    #[test]
    fn island_and_mainland_boundaries() {
        assert_eq!(islands(-0.37, -91.55, 120., false, 0), Some(LandIguana));
        assert_eq!(islands(-0.82, -89.44, 80., false, 16), Some(Tortoise));
        assert_eq!(islands(-0.63, -90.35, -1., true, 0), None);
        assert_eq!(islands(-0.63, -80., 3., true, 0), None);
        assert!(!turtle_region(-0.63, -90.35));
        assert_eq!(
            modern::choose(0., Americas, 31., -95., TemperateBroadleaf, 300., 0),
            Some(Armadillo)
        );
        assert_eq!(
            modern::choose(500., Americas, 31., -95., TemperateBroadleaf, 300., 0),
            None
        );
        assert_eq!(
            modern::choose(0., Africa, -24., 21., Steppe, 300., 0),
            Some(Ostrich)
        );
        assert_eq!(
            modern::choose(0., Africa, -24., 21., TropicalRainforest, 300., 0),
            Some(Leopard)
        );
    }
}
