//! The two Channel Tunnel terminals. Mapped surface lines stop at their tunnel mouths;
//! loading platforms, ramps and sheds gain their railway fit-out when the tunnel opens.
use super::Seat;
use super::models::{Lod, Model};
use super::parts::{face, prism};
use crate::geometry::Builder;
use crate::prelude::*;
use serde::Deserialize;
use std::sync::LazyLock;
use timefly_core::deep_time::CalendarYear;
use timefly_core::landmarks::params::Params;
use timefly_core::landmarks::params::phases::{ChannelTerminal, ChannelWorks};

#[derive(Deserialize)]
struct Hall {
    outline: Vec<Vec2>,
    top: f32,
}
#[derive(Deserialize)]
struct Platform {
    a: Vec2,
    b: Vec2,
    width: f32,
}
#[derive(Deserialize)]
struct Portal {
    at: Vec2,
    direction: Vec2,
}
#[derive(Deserialize)]
struct Terminal {
    tracks: Vec<Vec<Vec2>>,
    aprons: Vec<[Vec2; 3]>,
    platforms: Vec<Platform>,
    halls: Vec<Hall>,
    portals: Vec<Portal>,
}
#[derive(Deserialize)]
struct Pair {
    folkestone: Terminal,
    coquelles: Terminal,
}
static TERMINALS: LazyLock<Pair> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../data/landmarks/sites/channel-terminals.json"
    ))
    .expect("mapped shuttle terminals")
});
fn terminal(name: &str) -> Option<&'static Terminal> {
    match name {
        "folkestone" => Some(&TERMINALS.folkestone),
        "coquelles" => Some(&TERMINALS.coquelles),
        _ => None,
    }
}
fn xyz(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

/// When the terminals' works began: their first stage in the landmark table.
static WORKS_BEGAN: LazyLock<CalendarYear> = LazyLock::new(|| {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .flat_map(|e| &e.stages)
        .find(|s| matches!(s.params, Params::ChannelTerminal(_)))
        .expect("the table has the Channel Tunnel terminals")
        .from
});

/// Avoid painting a coarse, generalised rail tile across the surveyed railway fan.
/// Both direction and distance must match; adjoining non-terminal main lines survive.
pub fn replaces_track(a: [f64; 2], b: [f64; 2], year: CalendarYear) -> bool {
    if year < *WORKS_BEGAN {
        return false;
    }
    let lat = (a[0] + b[0]) * 0.5;
    let lon = (a[1] + b[1]) * 0.5;
    if (50.90..51.15).contains(&lat) && (1.10..1.84).contains(&lon) {
        // Baked RailGlobe edges lack depth. These specific edges match OSM's buried bores
        // between Castle Hill and Beussingue and the cut-and-cover portions of the yards.
        static BURIED: LazyLock<Vec<[[i32; 2]; 2]>> = LazyLock::new(|| {
            serde_json::from_str(include_str!(
                "../../../data/landmarks/sites/channel-buried-tracks.json"
            ))
            .expect("buried Channel Tunnel edges")
        });
        let mut key =
            [a, b].map(|[lat, lon]| [(lon * 1e5).round() as i32, (lat * 1e5).round() as i32]);
        key.sort_unstable();
        if BURIED.binary_search(&key).is_ok() {
            return true;
        }
    }
    let (name, clat, clon) = if (lat - 51.094).abs() < 0.009 && (lon - 1.129).abs() < 0.03 {
        ("folkestone", 51.094, 1.129)
    } else if (lat - 50.924).abs() < 0.016 && (lon - 1.8).abs() < 0.04 {
        ("coquelles", 50.924, 1.8)
    } else {
        return false;
    };
    let local = |p: [f64; 2]| {
        Vec2::new(
            ((p[1] - clon) * 111_195. * lat.to_radians().cos()) as f32,
            ((clat - p[0]) * 111_195.) as f32,
        )
    };
    let (p, q) = (local(a), local(b));
    let along = (q - p).normalize_or_zero();
    let lines = &terminal(name).unwrap().tracks;
    [0.25, 0.5, 0.75].iter().all(|&t| {
        let c = p.lerp(q, t);
        lines.iter().any(|line| {
            line.windows(2).any(|w| {
                let d = w[1] - w[0];
                let u = (c - w[0]).dot(d) / d.length_squared().max(0.01);
                d.normalize_or_zero().dot(along).abs() > 0.95
                    && c.distance_squared(w[0] + u.clamp(0., 1.) * d) < 9. * 9.
            })
        })
    })
}
fn strip(b: &mut Builder, a: Vec2, by: Vec2, width: f32, y: impl Fn(Vec2) -> f32) {
    let side = (by - a).normalize_or_zero().perp() * width * 0.5;
    let pieces = (a.distance(by) / 35.).ceil().max(1.) as usize;
    for j in 0..pieces {
        let p = a.lerp(by, j as f32 / pieces as f32);
        let q = a.lerp(by, (j + 1) as f32 / pieces as f32);
        let pts = [p + side, q + side, q - side, p - side].map(|v| xyz(v, y(v)));
        face(b, &pts, Vec3::Y);
    }
}
fn deck(m: &mut Model, a: Vec3, b: Vec3, width: f32, depth: f32) {
    let v = b - a;
    let quat =
        Quat::from_rotation_y(-v.z.atan2(v.x)) * Quat::from_rotation_z(v.y.atan2(v.xz().length()));
    m.part([174, 170, 157]).cuboid(
        (b + a) * 0.5,
        Vec3::new(v.length() + 0.1, depth, width),
        quat,
    );
    let steps = (v.length() / 10.).ceil().max(1.) as usize;
    for i in 0..steps {
        let p = a.lerp(b, (i as f32 + 0.5) / steps as f32);
        m.collide(
            p,
            Vec3::new(
                v.x.abs() / steps as f32 + width * 0.7,
                depth + v.y.abs() / steps as f32,
                v.z.abs() / steps as f32 + width * 0.7,
            ),
        );
    }
}
// Long mapped apron triangles must follow the same sampled terrain as the rails.
fn apron(b: &mut Builder, p: [Vec2; 3], ground: &impl Fn(Vec2) -> f32) {
    let mut longest = 0;
    for i in 1..3 {
        if p[i].distance_squared(p[(i + 1) % 3]) > p[longest].distance_squared(p[(longest + 1) % 3])
        {
            longest = i;
        }
    }
    let [a, c, d] = [p[longest], p[(longest + 1) % 3], p[(longest + 2) % 3]];
    if a.distance_squared(c) > 65. * 65. {
        let mid = a.midpoint(c);
        apron(b, [a, mid, d], ground);
        apron(b, [mid, c, d], ground);
    } else {
        face(b, &p.map(|v| xyz(v, ground(v) - 0.12)), Vec3::Y);
    }
}
fn hillside(m: &mut Model, name: &str, ground: &impl Fn(Vec2) -> f32) {
    let s = timefly_core::landmarks::surveyed_mound::portal(name).expect("mapped portal ground");
    let g = &s.grid;
    let vertex = |i: usize, j: usize| {
        let v = g.point(i, j);
        let p = s.local(v.x, v.z);
        xyz(p, ground(p) - 0.25 + v.y)
    };
    let mut turf = Builder::default();
    for j in 0..g.rows - 1 {
        for i in 0..g.cols - 1 {
            let mid = (g.point(i, j) + g.point(i + 1, j + 1)) * 0.5;
            if s.open_cut(mid.x, mid.z) {
                continue;
            }
            let pts = [
                vertex(i, j),
                vertex(i + 1, j),
                vertex(i + 1, j + 1),
                vertex(i, j + 1),
            ];
            face(&mut turf, &pts[..3], Vec3::Y);
            face(&mut turf, &[pts[0], pts[2], pts[3]], Vec3::Y);
        }
    }
    m.part([99, 116, 73]).append_shifted(&turf, Vec3::ZERO);
}
pub(super) fn build(p: &ChannelTerminal, seat: &Seat, lod: Lod) -> Option<Model> {
    let name = p.site.as_str();
    let site = terminal(name)?;
    let phase = p.phase;
    let ground = |v: Vec2| seat.ground.as_ref().map_or(0., |g| g.at(v.x, v.y)) + 0.55;
    let mut m = Model::default();
    let mut beds = Builder::default();
    let mut rails = Builder::default();
    let mut paving = Builder::default();
    if phase >= ChannelWorks::Open {
        for &triangle in &site.aprons {
            apron(&mut paving, triangle, &ground);
        }
    }
    for lane in &site.platforms {
        strip(&mut paving, lane.a, lane.b, lane.width + 4., |v| {
            ground(v) + 0.10
        });
        if phase < ChannelWorks::Platforms {
            // Compacted earthwork under the future loading apron.
            for j in 0..16 {
                let a = lane.a.lerp(lane.b, j as f32 / 16.);
                let b = lane.a.lerp(lane.b, (j + 1) as f32 / 16.);
                let side = (b - a).normalize().perp() * lane.width * 0.5;
                let outline = [a + side, b + side, b - side, a - side];
                let top = ground(a).min(ground(b)) + 0.13;
                prism(m.part([167, 143, 103]), &outline, top - 0.8, top, true);
                super::landscapes::solid_spans(&outline, top - 0.8, top, &mut m.colliders);
            }
        } else {
            let pieces = (lane.a.distance(lane.b) / 40.).ceil() as usize;
            for j in 0..pieces {
                let a = lane.a.lerp(lane.b, j as f32 / pieces as f32);
                let b = lane.a.lerp(lane.b, (j + 1) as f32 / pieces as f32);
                deck(
                    &mut m,
                    xyz(a, ground(a) + 0.55),
                    xyz(b, ground(b) + 0.55),
                    lane.width,
                    1.1,
                );
            }
        }
    }
    if phase >= ChannelWorks::Platforms {
        for station in [0.12, 0.88] {
            let first = site.platforms.first()?;
            let last = site.platforms.last()?;
            let a = first.a.lerp(first.b, station);
            let b = last.a.lerp(last.b, station);
            let across = (b - a).normalize();
            deck(
                &mut m,
                xyz(a - 15. * across, ground(a) + 7.8),
                xyz(b + 15. * across, ground(b) + 7.8),
                9.,
                1.1,
            );
            for platform in site.platforms.iter().step_by(2) {
                let q = platform.a.lerp(platform.b, station);
                let ramp = q
                    + (platform.b - platform.a).normalize()
                        * if station < 0.5 { 59. } else { -59. };
                deck(
                    &mut m,
                    xyz(q, ground(q) + 7.7),
                    xyz(ramp, ground(ramp) + 1.1),
                    5.1,
                    0.9,
                );
            }
        }
    }
    if phase >= ChannelWorks::Open {
        for line in &site.tracks {
            for w in line.windows(2) {
                strip(&mut beds, w[0], w[1], 4.3, |v| ground(v) + 0.28);
                if lod == Lod::Full {
                    let side = (w[1] - w[0]).normalize_or_zero().perp() * 0.718;
                    for shift in [side, -side] {
                        strip(&mut rails, w[0] + shift, w[1] + shift, 0.18, |v| {
                            ground(v) + 0.39
                        });
                    }
                }
            }
        }
    }
    for (i, hall) in site.halls.iter().enumerate() {
        if phase < ChannelWorks::Open
            && !(phase >= ChannelWorks::Platforms && name == "coquelles" && i == 2)
        {
            continue;
        }
        let floor = hall
            .outline
            .iter()
            .map(|&v| ground(v))
            .fold(f32::INFINITY, f32::min);
        prism(
            m.part([141, 151, 155]),
            &hall.outline,
            floor - 1.,
            floor + hall.top,
            true,
        );
        super::landscapes::solid_spans(
            &hall.outline,
            floor - 1.,
            floor + hall.top,
            &mut m.colliders,
        );
    }
    if phase >= ChannelWorks::Platforms {
        hillside(&mut m, name, &ground);
        for portal in &site.portals {
            let d = portal.direction.normalize();
            let n = d.perp();
            let base = ground(portal.at);
            for s in [-1., 1.] {
                let left = portal.at + s * n * 5.4;
                deck(
                    &mut m,
                    xyz(left, base + 3.8),
                    xyz(left + d * 16., base + 3.8),
                    1.4,
                    7.6,
                );
            }
            deck(
                &mut m,
                xyz(portal.at, base + 8.2),
                xyz(portal.at + d * 16., base + 8.2),
                12.1,
                1.6,
            );
            // The dark interior sits behind the opening, leaving the entry clear.
            let back = portal.at + 16. * d;
            let pts = [
                xyz(back - n * 4.85, base),
                xyz(back + n * 4.85, base),
                xyz(back + n * 4.85, base + 7.4),
                xyz(back - n * 4.85, base + 7.4),
            ];
            face(m.part([39, 43, 40]), &pts, xyz(-d, 0.));
            m.collide(
                xyz(back, base + 3.7),
                Vec3::new(n.x.abs() * 9.7 + 0.4, 7.4, n.y.abs() * 9.7 + 0.4),
            );
        }
    }
    m.part(if phase < ChannelWorks::Open {
        [167, 143, 103]
    } else {
        [154, 152, 146]
    })
    .append_shifted(&paving, Vec3::ZERO);
    m.part([97, 94, 88]).append_shifted(&beds, Vec3::ZERO);
    m.part([178, 177, 160]).append_shifted(&rails, Vec3::ZERO);
    m.batch_flat_parts();
    Some(m)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_shuttle_yards_gain_surface_tracks_after_construction() {
        for site in ["folkestone", "coquelles"] {
            let count = |phase: &str| {
                let p = serde_json::json!({"site":site,"phase":phase});
                build(
                    &serde_json::from_value(p).unwrap(),
                    &crate::Seat::default(),
                    Lod::Full,
                )
                .unwrap()
                .triangles()
                .count()
            };
            assert!(count("open") > count("platforms"));
            assert!(count("platforms") > count("earthworks"));
            assert_eq!(terminal(site).unwrap().portals.len(), 2);
        }
    }
    #[test]
    fn buried_native_edges_end_at_both_open_portals() {
        for (site, a, b) in [
            ("folkestone", [51.09711, 1.15577], [51.10169, 1.18899]),
            ("coquelles", [50.93166, 1.75644], [50.92273, 1.78037]),
        ] {
            let portal = timefly_core::landmarks::surveyed_mound::portal(site).unwrap();
            assert!(portal.rise(portal.local(8., 0.)).is_none());
            assert!(portal.rise(portal.local(8., 40.)).unwrap() > 8.);
            assert!(replaces_track(a, b, CalendarYear(2026)), "{site}");
        }
    }

    #[test]
    fn railway_tiles_only_yield_to_a_parallel_terminal_track() {
        let a = [51.095678, 1.129248];
        let b = [51.095482, 1.132897];
        let line = &TERMINALS.folkestone.tracks[0];
        let geo = |p: Vec2| {
            [
                51.094 - f64::from(p.y) / 111_195.,
                1.129 + f64::from(p.x) / (111_195. * 51.094_f64.to_radians().cos()),
            ]
        };
        assert!(replaces_track(
            geo(line[0]),
            geo(line[1]),
            CalendarYear(2026)
        ));
        assert!(!replaces_track(a, b, CalendarYear(1929)));
        assert!(!replaces_track(
            [51.08, 1.10],
            [51.08, 1.11],
            CalendarYear(2026)
        ));
    }
}
