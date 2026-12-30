//! The countdown clocks over the platforms: a black case that hangs across the platform, with the
//! next trains on both its faces. The cases are the station's; the shell draws the faces
//! ([`PlatformClocks::faces`]) anew whenever a train is a minute nearer.

use bevy_math::{Vec2, Vec3};
use bevy_mesh::Mesh;
use timefly_core::transport::arrivals::{Arrival, TOLD};
use timefly_core::transport::subway::{City, cities};

use super::letters::{self, Board};
use super::paint::{ALL, Paint, rgb};

/// Half a clock's width and height (m).
pub(super) const HALF: Vec2 = Vec2::new(1.02, 0.31);
const THICK_M: f32 = 0.045;
const ROW_M: f32 = 0.19;
const LETTERS_M: f32 = 0.105;
/// The most letters of a train's end of the line there is room for.
const MOST: usize = 13;

/// The clocks over one platform, which all tell the same.
#[derive(Clone)]
pub struct PlatformClocks {
    /// The platform's hall and its number there.
    pub platform: [usize; 2],
    /// Each clock's middle, and the height it hangs from.
    boards: Vec<(Board, f32)>,
}

/// A line on a clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub route: &'static str,
    pub to: &'static str,
    /// None when the train is at the platform or all but there.
    pub minutes: u32,
}

impl Row {
    pub fn of(arrival: &Arrival) -> Self {
        Self {
            route: arrival.route,
            to: arrival.to,
            minutes: ((arrival.in_s + 30.0) / 60.0).max(0.0) as u32,
        }
    }
}

impl PlatformClocks {
    pub(super) fn new(platform: [usize; 2]) -> Self {
        Self {
            platform,
            boards: Vec::new(),
        }
    }

    /// Hangs one across the platform at `centre` from the height `from`; `along` is the way the
    /// platform runs.
    pub(super) fn hang(&mut self, centre: Vec3, along: Vec3, from: f32) {
        let across = along.cross(Vec3::Y).normalize();
        let board = Board {
            centre,
            along: across,
            out: across.cross(Vec3::Y),
        };
        self.boards.push((board, from));
    }

    pub fn is_empty(&self) -> bool {
        self.boards.is_empty()
    }

    /// The height (m) of the lowest one's lower edge.
    #[cfg(test)]
    pub(super) fn lowest(&self) -> f32 {
        let low = self.boards.iter().map(|(b, _)| b.centre.y - HALF.y);
        low.fold(f32::INFINITY, f32::min)
    }

    /// The cases, and the rods they hang by.
    pub(super) fn cases(&self, paint: &mut Paint) {
        for (board, from) in &self.boards {
            let half = Vec3::new(HALF.x, HALF.y, THICK_M);
            paint.block(board.centre, board.along, half, rgb(0x17181a), ALL);
            for side in [-0.75, 0.75] {
                let at = board.centre + board.along * (side * HALF.x);
                let top = at.with_y(*from);
                paint.bar(at + Vec3::Y * HALF.y, top, [0.014; 2], 5, rgb(0x303030));
            }
        }
    }

    /// What all the faces show: a train to a line, the next one first.
    pub fn faces(&self, rows: &[Row]) -> Mesh {
        let mut paint = Paint::default();
        let [white, amber] = [0xf4f4f0, 0xffb52e].map(rgb);
        for (board, _) in &self.boards {
            let front = Board {
                centre: board.centre + board.out * (THICK_M + 0.004),
                ..*board
            };
            for face in [front, front.back(2.0 * (THICK_M + 0.004))] {
                let screen = HALF - 0.025;
                face.panel(&mut paint, Vec2::ZERO, screen, 0.0, rgb(0x050506));
                for (i, row) in rows.iter().take(TOLD).enumerate() {
                    let y = ((TOLD - 1) as f32 / 2.0 - i as f32) * ROW_M;
                    let ink = letters::route(row.route).map(rgb);
                    let disc = Vec2::new(0.1 - HALF.x + 0.02, y);
                    face.disc(&mut paint, disc, 0.076, row.route, ink);
                    let left = disc.x + 0.12;
                    let (to, height) = bound(row);
                    let at = |from: f32, text: &str, height: f32| {
                        Vec2::new(from + letters::width(text, height) / 2.0, y)
                    };
                    let middle = at(left, &to, height);
                    face.write(&mut paint, &to, middle, height, 0.006, white);
                    let when = when(row);
                    let right = HALF.x - 0.07 - letters::width(&when, LETTERS_M);
                    face.write(
                        &mut paint,
                        &when,
                        at(right, &when, LETTERS_M),
                        LETTERS_M,
                        0.006,
                        amber,
                    );
                }
            }
        }
        paint.mesh()
    }
}

/// When a train comes, as its city's clocks have it.
fn when(row: &Row) -> String {
    match (cities::city_of(row.route), row.minutes) {
        (City::NewYork, 0) => "NOW".to_owned(),
        (City::NewYork, m) => format!("{m} MIN"),
        // "Coming in".
        (City::Beijing | City::Shanghai, 0) => "进站".to_owned(),
        (City::Beijing | City::Shanghai, m) => format!("{m}分钟"),
        // "Arriving".
        (City::Seoul, 0) => "도착".to_owned(),
        (City::Seoul, m) => format!("{m}분"),
        (City::Paris, m) => format!("{m:02} MN"),
    }
}

/// The end of a train's line as short as a clock needs it, and how high its letters are there.
fn bound(row: &Row) -> (String, f32) {
    const ROOM_M: f32 = 1.3;
    if cities::city_of(row.route) != City::Paris {
        return (letters::shown(row.to, MOST), LETTERS_M);
    }
    let name = letters::shown(row.to, 24);
    let short = name.replace("MAIRIE D", "M. D").replace("PORTE D", "P. D");
    let height = letters::fit(&short, LETTERS_M, ROOM_M);
    (short, height)
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::transport::{elevated, subway};

    fn arrival(in_s: f64) -> Arrival {
        Arrival {
            route: "A",
            to: "Far Rockaway-Mott Av",
            in_s,
        }
    }

    #[test]
    fn a_train_is_told_in_whole_minutes() {
        let told = [-8.0, 12.0, 45.0, 89.0, 100.0, 400.0].map(|s| Row::of(&arrival(s)).minutes);
        assert_eq!(told, [0, 0, 1, 1, 2, 7]);
    }

    #[test]
    fn every_name_fits_beside_its_minutes() {
        let under = subway::stations().iter().map(|s| &s.name);
        let raised = elevated::stations().iter().map(|s| &s.name);
        for name in under.chain(raised) {
            let shown = letters::shown(name, MOST);
            let room = 2.0 * HALF.x - 0.24 - 0.07 - letters::width("10 MIN", LETTERS_M);
            assert!(letters::width(&shown, LETTERS_M) < room, "{shown}");
        }
    }

    #[test]
    fn a_clock_speaks_its_citys_language() {
        let told = |route, to, minutes| {
            let row = Row { route, to, minutes };
            (bound(&row).0, when(&row))
        };
        assert_eq!(told("A", "Far Rockaway-Mott Av", 0).1, "NOW");
        assert_eq!(told("BJ2", "西直门", 3).1, "3分钟");
        let (to, when) = told("PA12", "Mairie d'Aubervilliers", 3);
        assert_eq!(
            (to.as_str(), when.as_str()),
            ("M. D'AUBERVILLIERS", "03 MN")
        );
    }

    #[test]
    fn both_faces_of_every_clock_show_the_trains() {
        let mut clocks = PlatformClocks::new([0, 0]);
        let empty = clocks.faces(&[]).count_vertices();
        assert_eq!(empty, 0);
        clocks.hang(Vec3::Y * 3.0, Vec3::X, 3.5);
        let one = clocks.faces(&[Row::of(&arrival(100.0))]).count_vertices();
        let two = clocks.faces(&[100.0, 200.0].map(|s| Row::of(&arrival(s))));
        assert!(one > 400 && two.count_vertices() > one + 400);
    }
}
