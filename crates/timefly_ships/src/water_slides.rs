//! The water slides on the top deck of today's big cruise ships (Tony, 2026-12-29): a tower of
//! stairs under a striped tent, and flumes that wind down from it, some out over the sea, to a
//! pool at the end of each. Only the ships of the Present have them ([`sailing`]), so they are
//! pieces of their own beside the kit's.
//!
//! A flume is given by its way over the deck; it goes down evenly along it.

use crate::prelude::*;

use super::cruise::{self, AQUA, BLUE, Design, GOLD, RED, STOREY_M, TEAK, WHITE};
use super::kits::{DeckDetail, VesselKit};
use super::meshes::{Body, Piece};
use timefly_core::deep_time::{CalendarYear, YearsBp};

/// A flume from its tower to its pool.
struct Flume {
    colour: usize,
    /// A tube, ringed in white; an open flume with water in it otherwise.
    closed: bool,
    radius_m: f32,
    /// How high over the deck the middle of it starts and ends (m).
    heights_m: [f32; 2],
    /// Its way, in metres ahead of the ship's middle and to starboard of it.
    way: &'static [[f32; 2]],
}

/// The slides of a ship.
struct Park {
    /// The top deck, in storeys over the hull's.
    storeys: f32,
    /// Where on it posts can stand: this far from the middle line (m).
    footing_m: [f32; 2],
    /// The tower's middle ahead of the ship's (m), and the height of its topmost floor.
    tower: f32,
    tower_m: f32,
    flumes: &'static [Flume],
    /// Where the pools at the end are, along the ship and across it (m).
    pools: &'static [[[f32; 2]; 2]],
}

const MODERN: Park = Park {
    storeys: 11.0,
    footing_m: [0.0, 14.4],
    tower: 40.0,
    tower_m: 15.6,
    flumes: &[
        Flume {
            colour: RED,
            closed: true,
            radius_m: 1.25,
            heights_m: [17.0, 1.6],
            way: &[
                [38.0, 2.5],
                [35.0, 7.0],
                [32.0, 13.0],
                [27.0, 20.0],
                [20.0, 23.5],
                [12.0, 22.0],
                [8.0, 16.0],
                [12.0, 10.5],
                [19.0, 10.5],
                [22.5, 16.0],
                [19.0, 21.5],
                [11.0, 23.0],
                [3.0, 20.0],
                [-1.0, 14.0],
                [-5.0, 9.0],
                [-11.0, 7.0],
            ],
        },
        Flume {
            colour: GOLD,
            closed: true,
            radius_m: 1.25,
            heights_m: [14.5, 1.6],
            way: &[
                [38.0, -2.5],
                [34.0, -7.0],
                [29.0, -12.0],
                [26.0, -19.0],
                [19.0, -23.5],
                [10.0, -24.0],
                [3.0, -20.0],
                [2.0, -13.0],
                [8.0, -9.5],
                [14.0, -13.0],
                [14.0, -20.0],
                [7.0, -24.0],
                [-2.0, -22.0],
                [-5.0, -15.0],
                [-7.0, -10.0],
                [-11.0, -7.0],
            ],
        },
        Flume {
            colour: BLUE,
            closed: false,
            radius_m: 1.4,
            heights_m: [11.5, 1.4],
            way: &[
                [37.5, 0.0],
                [31.0, 0.0],
                [26.0, 4.0],
                [20.0, 3.0],
                [17.0, -3.0],
                [11.0, -4.0],
                [7.0, 1.0],
                [1.0, 3.0],
                [-3.0, 0.0],
                [-11.0, 0.0],
            ],
        },
    ],
    pools: &[[[-16.0, -9.5], [-9.5, 9.5]]],
};

const GIANT: Park = Park {
    storeys: 13.0,
    footing_m: [10.6, 25.2],
    tower: -88.0,
    tower_m: 22.6,
    flumes: &[
        Flume {
            colour: RED,
            closed: true,
            radius_m: 1.4,
            heights_m: [24.0, 1.6],
            way: &[
                [-91.0, 4.0],
                [-95.0, 10.0],
                [-98.0, 18.0],
                [-103.0, 26.0],
                [-111.0, 31.0],
                [-120.0, 30.0],
                [-125.0, 23.0],
                [-121.0, 16.0],
                [-113.0, 16.0],
                [-109.0, 23.0],
                [-113.0, 30.0],
                [-122.0, 33.0],
                [-132.0, 31.0],
                [-138.0, 24.0],
                [-143.0, 19.0],
                [-152.0, 17.0],
            ],
        },
        Flume {
            colour: GOLD,
            closed: true,
            radius_m: 1.4,
            heights_m: [21.0, 1.6],
            way: &[
                [-91.0, -4.0],
                [-96.0, -9.0],
                [-101.0, -16.0],
                [-105.0, -25.0],
                [-113.0, -31.0],
                [-123.0, -31.0],
                [-129.0, -24.0],
                [-126.0, -17.0],
                [-118.0, -16.0],
                [-114.0, -22.0],
                [-117.0, -29.0],
                [-126.0, -33.0],
                [-136.0, -30.0],
                [-140.0, -23.0],
                [-145.0, -18.0],
                [-152.0, -17.0],
            ],
        },
        // Two that race each other over the park.
        Flume {
            colour: AQUA,
            closed: false,
            radius_m: 1.5,
            heights_m: [18.0, 1.5],
            way: &[
                [-91.5, 1.2],
                [-97.0, 1.0],
                [-102.0, -5.0],
                [-109.0, -7.0],
                [-115.0, -2.0],
                [-121.0, 5.0],
                [-128.0, 9.0],
                [-135.0, 6.0],
                [-141.0, 8.0],
                [-146.0, 11.0],
                [-152.0, 12.0],
            ],
        },
        Flume {
            colour: BLUE,
            closed: false,
            radius_m: 1.5,
            heights_m: [12.0, 1.5],
            way: &[
                [-91.5, -1.2],
                [-97.0, -1.0],
                [-102.0, 5.0],
                [-109.0, 7.0],
                [-115.0, 2.0],
                [-121.0, -5.0],
                [-128.0, -9.0],
                [-135.0, -6.0],
                [-141.0, -8.0],
                [-146.0, -11.0],
                [-152.0, -12.0],
            ],
        },
    ],
    pools: &[
        [[-158.0, -150.5], [10.2, 20.0]],
        [[-158.0, -150.5], [-20.0, -10.2]],
    ],
};

/// The tower's half-width (m).
const TOWER_M: f32 = 3.0;
/// Steps of a flume between two places on its way, and sides to its skin.
const STEPS: usize = 4;
const SIDES: usize = 10;
/// A tube has a white ring in every so many steps.
const RING_EVERY: usize = 5;
/// How far apart along a flume its posts are (m).
const POST_EVERY_M: f32 = 11.0;

fn park(design: Design) -> Option<&'static Park> {
    match design {
        Design::Modern => Some(&MODERN),
        Design::Giant => Some(&GIANT),
        // Too small for one, or too old.
        Design::Classic | Design::Expedition | Design::Sail => None,
    }
}

/// Whether the ships of `age` have their slides.
pub fn sailing(age: YearsBp) -> bool {
    age.year() == CalendarYear::PRESENT
}

/// The slides of a ship of `kit`: none on what is no big cruise ship.
pub fn pieces(kit: &VesselKit) -> Vec<Piece> {
    let DeckDetail::Cruise(design) = kit.detail else {
        return Vec::new();
    };
    let Some(park) = park(design) else {
        return Vec::new();
    };
    let mut body = Body::new(kit);
    // A little into the planks of the deck.
    let floor = kit.form.deck_m + park.floor_m();
    park.tower(&mut body, floor);
    for pool in park.pools {
        splash(&mut body, floor, pool);
    }
    for (k, flume) in park.flumes.iter().enumerate() {
        let line = flume.line();
        flume.skin(&mut body, floor, &line);
        park.posts(&mut body, floor, k, &line);
    }
    body.pieces()
}

impl Flume {
    /// The middle of it from top to bottom, over the deck.
    fn line(&self) -> Vec<Vec3> {
        let at = |k: isize| {
            let last = self.way.len() as isize - 1;
            let p = |k: isize| Vec2::from(self.way[k as usize]);
            match k {
                -1 => 2.0 * p(0) - p(1),
                k if k > last => 2.0 * p(last) - p(last - 1),
                k => p(k),
            }
        };
        let spans = self.way.len() - 1;
        let mut plan: Vec<Vec2> = (0..spans * STEPS)
            .map(|i| {
                let (k, t) = ((i / STEPS) as isize, (i % STEPS) as f32 / STEPS as f32);
                let [a, b, c, d] = [-1, 0, 1, 2].map(|j| at(k + j));
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                    + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            })
            .collect();
        plan.push(at(spans as isize));
        let long: f32 = plan.windows(2).map(|p| p[0].distance(p[1])).sum();
        let [top, foot] = self.heights_m;
        let mut gone = 0.0;
        (0..plan.len())
            .map(|i| {
                if i > 0 {
                    gone += plan[i].distance(plan[i - 1]);
                }
                Vec3::new(plan[i].x, top + (foot - top) * gone / long, plan[i].y)
            })
            .collect()
    }

    /// Its skin, and the water in it if it is open.
    fn skin(&self, body: &mut Body, floor: f32, line: &[Vec3]) {
        let last = line.len() - 1;
        // Round from the lowest point: all the way for a tube, a little past half for a trough.
        let (turn, sides) = if self.closed {
            (std::f32::consts::PI, SIDES)
        } else {
            (0.56 * std::f32::consts::PI, SIDES / 2 + 1)
        };
        let round = |i: usize, share: f32, r: f32| {
            let way = line[(i + 1).min(last)] - line[i.saturating_sub(1)];
            let side = way.cross(Vec3::Y).normalize();
            let up = side.cross(way.normalize());
            let (sin, cos) = (turn * share).sin_cos();
            line[i] + Vec3::Y * floor + r * (sin * side - cos * up)
        };
        let edge = |k: usize| 2.0 * k as f32 / sides as f32 - 1.0;
        for i in 0..last {
            let ringed = self.closed && i % RING_EVERY == 0;
            let r = if ringed { 1.06 } else { 1.0 } * self.radius_m;
            let part = body.spars(if ringed { WHITE } else { self.colour });
            for k in 0..sides {
                let [a, b] = [edge(k), edge(k + 1)];
                part.boarded(
                    &[
                        round(i, a, r),
                        round(i, b, r),
                        round(i + 1, b, r),
                        round(i + 1, a, r),
                    ],
                    &[[0, 1, 2], [0, 2, 3]],
                );
            }
            if self.closed {
                continue;
            }
            // The water lies across the bottom of it, and a white lip along each edge.
            let water = [round(i, -0.42, r), round(i, 0.42, r)];
            let next = [round(i + 1, -0.42, r), round(i + 1, 0.42, r)];
            let up = Vec3::Y * 0.12;
            body.boards(WHITE).boarded(
                &[water[0] + up, water[1] + up, next[1] + up, next[0] + up],
                &[[0, 1, 2], [0, 2, 3]],
            );
            for s in [-1.0, 1.0] {
                let out = |i| [round(i, s, r - 0.06), round(i, s, r + 0.3)];
                let ([a, b], [d, c]) = (out(i), out(i + 1));
                body.boards(WHITE)
                    .boarded(&[a, b, c, d], &[[0, 1, 2], [0, 2, 3]]);
            }
        }
    }
}

impl Park {
    /// The top deck over the hull's (m).
    fn floor_m(&self) -> f32 {
        self.storeys * STOREY_M + cruise::PLANKS_M
    }

    /// Posts under flume `k`, clear of the other flumes: out over the sea, or over the park of a
    /// giant, an arm holds it from the nearest footing.
    fn posts(&self, body: &mut Body, floor: f32, k: usize, line: &[Vec3]) {
        let flume = &self.flumes[k];
        let lines: Vec<_> = self.flumes.iter().map(Flume::line).collect();
        let mut since = 0.0;
        for i in 1..line.len() - 2 {
            since += line[i].distance(line[i - 1]);
            if since < POST_EVERY_M {
                continue;
            }
            let hung = line[i] - Vec3::Y * flume.radius_m;
            let [inner, outer] = self.footing_m;
            let side = if hung.z < 0.0 { -1.0 } else { 1.0 };
            let foot = hung.with_z(side * hung.z.abs().clamp(inner, outer));
            // It goes through no other flume, nor through this one on another turn.
            let free = lines.iter().zip(self.flumes).all(|(other, f)| {
                other.iter().all(|p| {
                    let below = p.y < hung.y - 0.2;
                    let on_arm = Vec2::new(p.x - hung.x, p.y - hung.y).length() < f.radius_m + 0.4
                        && (p.z - hung.z) * (p.z - foot.z) < 0.0
                        && p.distance(hung) > 2.0 * f.radius_m;
                    let on_post = below && p.xz().distance(foot.xz()) < f.radius_m + 0.4;
                    !on_arm && !on_post
                })
            });
            if !free {
                continue;
            }
            since = 0.0;
            let up = Vec3::Y * floor;
            let head = foot.with_y((hung.y - 0.5 * foot.distance(hung)).max(0.6 * hung.y));
            let frame = body.spars(WHITE);
            frame.spar(foot.with_y(0.0) + up, foot + up, 0.24);
            if foot.distance(hung) > 0.5 {
                frame.spar(foot + up, hung + up, 0.2);
                frame.spar(head + up, hung + up, 0.16);
            }
        }
    }

    /// The tower: four posts, stairs back and forth between floors, and a tent over the top.
    fn tower(&self, body: &mut Body, floor: f32) {
        let foot = Vec3::new(self.tower, floor, 0.0);
        let corners = [[1.0, 1.0], [1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0]]
            .map(|[x, z]| Vec3::new(x, 0.0, z) * TOWER_M);
        // Over a giant's park it stands on a deck from side to side.
        if self.footing_m[0] > 0.0 {
            let across = 2.0 * (self.footing_m[0] + 1.0);
            let long = 2.0 * TOWER_M + 3.0;
            let deck = body.boards(WHITE);
            deck.block(foot - Vec3::Y * 0.7, Vec3::new(long, 1.4, across));
            body.boards(TEAK).block(
                foot + Vec3::Y * 0.05,
                Vec3::new(long - 0.6, 0.12, across - 0.6),
            );
        }
        let eave = self.tower_m + 4.2;
        for c in corners {
            body.spars(WHITE)
                .spar(foot + c, foot + c + Vec3::Y * eave, 0.22);
        }
        let floors = (self.tower_m / 2.6).round() as usize;
        let storey = self.tower_m / floors as f32;
        for k in 0..floors {
            let y = k as f32 * storey;
            // A flight on one side then the other, up to a landing at its head.
            let s = if k % 2 == 0 { 1.0 } else { -1.0 };
            let [low, high] = [
                Vec3::new(2.4 * s, y, 1.7 * s),
                Vec3::new(-1.4 * s, y + storey, 1.7 * s),
            ];
            for z in [-0.8, 0.8] {
                let z = Vec3::Z * z;
                body.boards(TEAK).boarded(
                    &[
                        foot + low - Vec3::Z * 0.8,
                        foot + low + Vec3::Z * 0.8,
                        foot + high + Vec3::Z * 0.8,
                        foot + high - Vec3::Z * 0.8,
                    ],
                    &[[0, 1, 2], [0, 2, 3]],
                );
                let rail = Vec3::Y * 1.05 + z;
                body.spars(WHITE)
                    .spar(foot + low + rail, foot + high + rail, 0.07);
            }
            let landing = Vec3::new(-2.1 * s, y + storey, 0.0);
            body.boards(WHITE)
                .block(foot + landing, Vec3::new(1.8, 0.22, 2.0 * TOWER_M));
            for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
                let up = Vec3::Y * (y + storey);
                body.spars(WHITE)
                    .spar(foot + corners[a] + up, foot + corners[b] + up, 0.11);
            }
        }
        let top = foot + Vec3::Y * self.tower_m;
        let wide = 2.0 * TOWER_M + 0.6;
        body.boards(WHITE).block(top, Vec3::new(wide, 0.3, wide));
        self.tent(body, foot + Vec3::Y * eave);
    }

    /// The striped tent over the tower.
    fn tent(&self, body: &mut Body, eave: Vec3) {
        const PANELS: usize = 16;
        let round = |k: usize, r: f32, y: f32| {
            let (sin, cos) = (std::f32::consts::TAU * k as f32 / PANELS as f32).sin_cos();
            eave + Vec3::new(cos * r, y, sin * r)
        };
        for k in 0..PANELS {
            let part = body.boards([RED, WHITE][k % 2]);
            let rings = [(5.4, -0.9), (5.4, 0.0), (2.0, 2.4), (0.12, 5.4)];
            for pair in rings.windows(2) {
                let [(r0, y0), (r1, y1)] = [pair[0], pair[1]];
                let corners = [
                    round(k + 1, r0, y0),
                    round(k, r0, y0),
                    round(k, r1, y1),
                    round(k + 1, r1, y1),
                ];
                part.boarded(&corners, &[[0, 1, 2], [0, 2, 3]]);
            }
        }
        let tip = eave + Vec3::Y * 5.2;
        body.spars(WHITE).spar(tip, tip + Vec3::Y * 2.6, 0.09);
        let fly = tip + Vec3::Y * 2.5;
        body.boards(GOLD).boarded(
            &[fly, fly - Vec3::Y * 1.2, fly - Vec3::new(2.6, 0.6, 0.0)],
            &[[0, 1, 2]],
        );
    }
}

/// The pool at the end of some flumes.
fn splash(body: &mut Body, floor: f32, [x, z]: &[[f32; 2]; 2]) {
    let centre = Vec3::new((x[0] + x[1]) / 2.0, floor, (z[0] + z[1]) / 2.0);
    let size = Vec3::new(x[1] - x[0], 0.0, z[1] - z[0]);
    let (rim, water) = (Vec3::new(0.8, 0.9, 0.8), Vec3::new(-0.2, 1.0, -0.2));
    body.boards(WHITE)
        .block(centre + Vec3::Y * 0.45, size + rim);
    body.boards(AQUA)
        .block(centre + Vec3::Y * 0.5, size + water);
}

#[cfg(test)]
mod tests {
    use super::super::kits;
    use super::super::meshes::triangle_count;
    use super::*;

    const SHIPS: [(&str, &Park, [f32; 2]); 2] = [
        ("cruise-ship", &MODERN, [142.5, 18.0]),
        ("giant-cruise-ship", &GIANT, [180.9, 23.7]),
    ];

    /// Every flume goes down all the way, some out over the sea, and ends in a pool.
    #[test]
    fn the_slides_run_down_to_their_pools() {
        for (id, park, [half_l, half_b]) in SHIPS {
            let mut out = 0;
            for flume in park.flumes {
                let line = flume.line();
                for p in line.windows(2) {
                    let run = p[0].xz().distance(p[1].xz());
                    let steep = (p[0].y - p[1].y) / run;
                    assert!((0.08..0.35).contains(&steep), "{id}: {steep} at {}", p[0]);
                    assert!(p[1].x.abs() < half_l, "{id}: {}", p[1]);
                }
                let far = line.iter().map(|p| p.z.abs()).fold(0.0, f32::max);
                out += usize::from(far > half_b + 4.0);
                let end = line[line.len() - 1];
                assert!(
                    park.pools.iter().any(|[x, z]| {
                        x[0] < end.x && end.x < x[1] && z[0] < end.z && end.z < z[1]
                    }),
                    "{id}: {end}"
                );
            }
            assert_eq!(out, 2, "{id}");
        }
    }

    /// No flume goes through another or through itself.
    #[test]
    fn the_slides_keep_clear_of_each_other() {
        for (id, park, _) in SHIPS {
            let lines: Vec<_> = park.flumes.iter().map(Flume::line).collect();
            for (a, one) in lines.iter().enumerate() {
                for (b, other) in lines.iter().enumerate().take(a + 1) {
                    // Two open ones pass closer: there is nothing over the lower one's edge.
                    let both = [a, b].map(|k| &park.flumes[k]);
                    let open = both.iter().all(|f| !f.closed);
                    let gap = if open {
                        3.0
                    } else {
                        both[0].radius_m + both[1].radius_m
                    };
                    for (i, p) in one.iter().enumerate() {
                        for (j, q) in other.iter().enumerate() {
                            // They set off side by side, and next to itself is no other flume.
                            let near = if a == b {
                                i.abs_diff(j) < 6
                            } else {
                                i.min(j) < 4
                            };
                            assert!(near || p.distance(*q) > gap, "{id}: {a} {p} and {b} {q}");
                        }
                    }
                }
            }
        }
    }

    /// Only the two big designs have them, only today, within a budget of triangles and draws.
    #[test]
    fn only_todays_big_ships_have_slides() {
        let table = timefly_core::maritime::shipped_table();
        let with: Vec<_> = table
            .types
            .iter()
            .filter_map(|t| {
                let pieces = pieces(&kits::kit(&t.id)?);
                let count = |p: &Piece| triangle_count(&p.part.shape().mesh());
                let triangles: usize = pieces.iter().map(count).sum();
                assert!(triangles < 9_000, "{}: {triangles}", t.id);
                assert!(pieces.len() <= 6, "{}: {} draws", t.id, pieces.len());
                (!pieces.is_empty()).then_some(t.id.as_str())
            })
            .collect();
        assert_eq!(with, ["cruise-ship", "giant-cruise-ship"]);
        assert!(sailing(YearsBp::of_year(2026)) && !sailing(YearsBp::of_year(1991)));
    }
}
