//! A newspaper held open before its reader, whoever draws it: its paper, pictures and columns as
//! plain patches, and where its name and its headlines are printed, which are words on a texture.
//!
//! The axes are the reader's: x ahead of them, y up and z to their right.

use bevy_math::{Vec2, Vec3};

use crate::Rgb;

/// The paper itself: what is behind the words, too.
pub const SHEET: Rgb = [0xe6, 0xe1, 0xd2];
pub const INK: Rgb = [0x26, 0x24, 0x1f];
const GREY: Rgb = [0x8f, 0x8b, 0x82];

/// How high a headline is for its breadth, and a paper's name.
const HEADLINE_HIGH: f32 = 192.0 / 512.0;
const NAME_HIGH: f32 = 96.0 / 512.0;
/// The share of a page's breadth that they take up.
const BROAD: f32 = 0.94;

/// How a newspaper is held.
#[derive(Clone, Copy, Debug)]
pub struct Newspaper {
    pub tabloid: bool,
    /// The middle of its fold.
    pub spine: Vec3,
    /// How far (radians) each half is turned back to the reader from flat, and how far its upper
    /// edge leans away from them.
    pub fold: f32,
    pub lean: f32,
    /// Whether it opens from the right, as papers in Arabic do.
    pub from_right: bool,
    /// Tells its pictures from other papers'.
    pub pick: usize,
}

/// A flat piece of a page, from its upper left corner on round by the right as it is read.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub corners: [Vec3; 4],
    /// The side it is seen from.
    pub out: Vec3,
    pub colour: Rgb,
    /// How bright it is, from 0 to 1: less on the pages the reader sees.
    pub light: f32,
}

/// The words on a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Words {
    /// What the paper is called, on the front page.
    Name,
    /// The headline of the front page, and the one over what is being read.
    Front,
    Inside,
}

/// One of its four pages.
struct Page {
    middle: Vec3,
    right: Vec3,
    up: Vec3,
    out: Vec3,
    half: Vec2,
    light: f32,
}

impl Page {
    /// A piece of it round `at`, `half` its size each way, both in shares of the page's half
    /// size, `off` it (m).
    fn piece(&self, at: [f32; 2], half: [f32; 2], off: f32, colour: Rgb) -> Piece {
        let (right, up) = (self.right * self.half.x, self.up * self.half.y);
        let middle = self.middle + right * at[0] + up * at[1] + self.out * off;
        let (x, y) = (right * half[0], up * half[1]);
        Piece {
            corners: [
                middle - x + y,
                middle + x + y,
                middle + x - y,
                middle - x - y,
            ],
            out: self.out,
            colour,
            light: self.light,
        }
    }
}

impl Newspaper {
    /// Half the breadth and half the height of a page (m).
    pub fn half(tabloid: bool) -> Vec2 {
        if tabloid {
            Vec2::new(0.135, 0.185)
        } else {
            Vec2::new(0.18, 0.27)
        }
    }

    /// The page on `side` of the fold (-1 the left hand's) that others see, or the reader.
    fn page(&self, side: f32, outer: bool) -> Page {
        let half = Self::half(self.tabloid);
        let (lean_sin, lean_cos) = self.lean.sin_cos();
        let up = Vec3::new(lean_sin, lean_cos, 0.0);
        let forward = Vec3::new(lean_cos, -lean_sin, 0.0);
        let (fold_sin, fold_cos) = self.fold.sin_cos();
        // From the shared leaned spine to the edge, which comes back towards the reader.
        let along = -forward * fold_sin + Vec3::Z * (side * fold_cos);
        let ahead = forward * fold_cos + Vec3::Z * (side * fold_sin);
        let out = if outer { ahead } else { -ahead };
        Page {
            middle: self.spine + along * half.x,
            right: up.cross(out),
            up,
            out,
            half,
            light: if outer { 0.96 } else { 0.86 },
        }
    }

    /// Its paper with all that isn't words, and where which words are.
    pub fn draw(&self) -> (Vec<Piece>, Vec<(Words, Piece)>) {
        let (mut plain, mut words) = (Vec::new(), Vec::new());
        for (i, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
            for (j, outer) in [true, false].into_iter().enumerate() {
                let page = self.page(side, outer);
                plain.push(page.piece([0.0; 2], [1.0; 2], 0.002, SHEET));
                // The front page is behind the hand that turns the pages last.
                let front_half = (side > 0.0) == self.from_right;
                let top = match (outer, front_half) {
                    (true, true) => {
                        let below = self.print(&page, Words::Name, 0.965, &mut words);
                        self.print(&page, Words::Front, below, &mut words)
                    }
                    (false, false) => self.print(&page, Words::Inside, 0.95, &mut words),
                    _ => {
                        plain.push(page.piece([-0.1, 0.84], [0.76, 0.045], 0.005, INK));
                        plain.push(page.piece([-0.25, 0.7], [0.6, 0.035], 0.005, INK));
                        0.62
                    }
                };
                let left = (self.pick + i + j).is_multiple_of(2);
                columns(&page, top, left, &mut plain);
            }
        }
        (plain, words)
    }

    /// Puts `which` under `top`, and tells where it ends.
    fn print(&self, page: &Page, which: Words, top: f32, words: &mut Vec<(Words, Piece)>) -> f32 {
        let high = if which == Words::Name {
            NAME_HIGH
        } else {
            HEADLINE_HIGH
        };
        let high = high * BROAD * page.half.x / page.half.y;
        words.push((
            which,
            page.piece([0.0, top - high], [BROAD, high], 0.005, SHEET),
        ));
        top - 2.0 * high
    }
}

/// A picture with some lines beside it under `top`, and three columns down to the foot.
fn columns(page: &Page, top: f32, left: bool, plain: &mut Vec<Piece>) {
    let shade = |by: f32| GREY.map(|c| (f32::from(c) * by) as u8);
    let mut add = |at: [f32; 2], half: [f32; 2], colour: Rgb| {
        plain.push(page.piece(at, half, 0.005, colour));
    };
    let (photo, middle) = (if left { -0.42 } else { 0.42 }, top - 0.26);
    add([photo, middle], [0.42, 0.24], shade(0.9));
    add([photo, middle - 0.08], [0.3, 0.16], shade(0.7));
    add([photo + 0.06, middle + 0.02], [0.12, 0.18], shade(0.5));
    for k in 0..5 {
        add([-photo, top - 0.07 - 0.095 * k as f32], [0.4, 0.022], GREY);
    }
    let from = middle - 0.33;
    let rows = ((from + 0.94) / 0.085).floor().max(0.0) as usize;
    for k in 0..=rows {
        for x in [-0.6, 0.0, 0.6] {
            let short = if k == rows { 0.12 } else { 0.0 };
            let y = from - 0.085 * k as f32;
            add([x - short, y], [0.25 - short, 0.02], GREY);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(tabloid: bool, from_right: bool) -> Newspaper {
        Newspaper {
            tabloid,
            spine: Vec3::new(0.5, 0.9, 0.0),
            fold: 0.42,
            lean: 0.22,
            from_right,
            pick: 3,
        }
    }

    fn every() -> impl Iterator<Item = Newspaper> {
        [(false, false), (false, true), (true, false), (true, true)]
            .into_iter()
            .map(|(tabloid, from_right)| held(tabloid, from_right))
    }

    /// Whoever reads a piece sees its first side go to their right and its second down.
    #[test]
    fn every_piece_is_the_right_way_round() {
        for paper in every() {
            let (plain, words) = paper.draw();
            for piece in plain.iter().chain(words.iter().map(|w| &w.1)) {
                let [a, b, c, d] = piece.corners;
                assert!((b - a).cross(a - d).normalize().dot(piece.out) > 0.999);
                assert!(a.distance(d) - b.distance(c) < 1e-5);
                assert!(a.y > d.y && b.y > c.y);
            }
        }
    }

    #[test]
    fn halves_meet_along_the_same_spine_when_leaned_and_folded() {
        for paper in every() {
            let half = Newspaper::half(paper.tabloid);
            let left = paper.page(-1.0, true);
            let right = paper.page(1.0, true);
            for v in [-1.0_f32, 0.0, 1.0] {
                let left_spine = left.middle - left.right * half.x + left.up * (v * half.y);
                let right_spine = right.middle + right.right * half.x + right.up * (v * half.y);
                assert!(
                    left_spine.distance(right_spine) < 1e-4,
                    "v={v}: {left_spine:?} vs {right_spine:?}"
                );
            }
        }
    }

    #[test]
    fn others_see_the_front_and_the_reader_what_they_read() {
        for paper in every() {
            let (_, words) = paper.draw();
            let of = |which| words.iter().find(|w| w.0 == which).expect("words").1;
            assert_eq!(words.len(), 3);
            let [name, front, inside] = [Words::Name, Words::Front, Words::Inside].map(of);
            assert!(name.out.x > 0.8 && front.out.x > 0.8 && inside.out.x < -0.8);
            // The front page of a paper that opens from the right is in the right hand.
            let middle = |p: Piece| p.corners.into_iter().sum::<Vec3>() / 4.0;
            assert_eq!(middle(front).z > 0.0, paper.from_right);
            assert_eq!(middle(inside).z < 0.0, paper.from_right);
            assert!(middle(name).y > middle(front).y);
        }
    }

    /// Nothing is printed over the words, nor past the edge of a page.
    #[test]
    fn a_page_has_room_for_all_that_is_on_it() {
        for paper in every() {
            let half = Newspaper::half(paper.tabloid);
            let (plain, words) = paper.draw();
            for (side, outer) in [(-1.0, true), (-1.0, false), (1.0, true), (1.0, false)] {
                let page = paper.page(side, outer);
                // Across and up, in shares of half the page.
                let flat = |p: Vec3| {
                    let p = p - page.middle;
                    Vec2::new(p.dot(page.right), p.dot(page.up)) / half
                };
                let on = |p: &&Piece| {
                    let middle = p.corners.into_iter().sum::<Vec3>() / 4.0;
                    p.out.dot(page.out) > 0.99 && (middle - page.middle).z * side > -half.x * 0.99
                };
                let span = |p: &Piece| [flat(p.corners[3]), flat(p.corners[1])];
                let mine: Vec<_> = plain.iter().filter(on).map(span).collect();
                assert!(mine.len() > 20, "{}", mine.len());
                for [lo, hi] in &mine {
                    assert!(lo.min_element() > -1.001 && hi.max_element() < 1.001);
                }
                for [lo, hi] in words.iter().map(|w| &w.1).filter(on).map(span) {
                    assert!(hi.max_element() < 1.0 && lo.min_element() > -1.0);
                    // All but the paper it is on.
                    for [a, b] in &mine[1..] {
                        let apart = a.x >= hi.x || b.x <= lo.x || a.y >= hi.y || b.y <= lo.y;
                        assert!(apart, "{a} {b} over {lo} {hi}");
                    }
                }
            }
        }
    }
}
