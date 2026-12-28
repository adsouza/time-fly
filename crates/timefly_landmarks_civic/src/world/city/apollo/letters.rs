//! The letters of the Apollo's name, as tubes of neon bend them: stems of one width, a round `O`,
//! and three lines of light along every stroke.
use super::*;

pub(super) const RED_LETTER: Colour = [205, 38, 34];
const NEON: Colour = [255, 122, 96];

/// A letter's strokes, each a line of points on a box one wide and one high, its foot at 0.
fn strokes(letter: char, n: usize) -> Vec<Vec<Vec2>> {
    let line = |points: &[[f32; 2]]| points.iter().map(|&p| Vec2::from(p)).collect::<Vec<_>>();
    match letter {
        'A' => vec![
            line(&[[0., 0.], [0.5, 1.], [1., 0.]]),
            line(&[[0.2, 0.3], [0.8, 0.3]]),
        ],
        'P' => {
            let bowl = (0..=n).map(|i| {
                let a = PI * (0.5 - i as f32 / n as f32);
                Vec2::new(0.55 + 0.45 * a.cos(), 0.71 + 0.29 * a.sin())
            });
            let head = [Vec2::new(0., 0.), Vec2::new(0., 1.)];
            vec![
                head.into_iter()
                    .chain(bowl)
                    .chain([Vec2::new(0., 0.42)])
                    .collect(),
            ]
        }
        'O' => vec![
            (0..=2 * n)
                .map(|i| Vec2::new(0.5, 0.5) + 0.5 * Vec2::from_angle(PI * i as f32 / n as f32))
                .collect(),
        ],
        'L' => vec![line(&[[0., 1.], [0., 0.], [1., 0.]])],
        _ => Vec::new(),
    }
}

/// How the name is written: a letter's size, the step from one to the next, and a stroke's width.
#[derive(Clone, Copy)]
pub(super) struct Hand {
    pub size: Vec2,
    pub step: Vec2,
    pub stroke: f32,
}

impl Hand {
    /// Writes the name on `wall`, the middle of its first letter's foot at `from`, `proud` of the
    /// wall's face.
    pub(super) fn write(self, s: &mut Site, wall: Wall, from: Vec2, proud: f32) {
        let n = s.steps(7, 4, 3);
        for (i, letter) in "APOLLO".chars().enumerate() {
            let foot = from + self.step * i as f32;
            for stroke in strokes(letter, n) {
                let line: Vec<Vec2> = stroke
                    .iter()
                    .map(|p| foot + (*p - Vec2::new(0.5, 0.)) * self.size)
                    .collect();
                ribbon(s, RED_LETTER, wall, &line, [0., self.stroke], proud);
                if s.full() {
                    for k in [-0.3, 0., 0.3] {
                        let at = [k * self.stroke, 0.1 * self.stroke];
                        ribbon(s, NEON, wall, &line, at, proud + 0.03);
                    }
                }
            }
        }
    }
}

/// A band `wide` across along `line`, `aside` of it to its left, mitred at its corners.
fn ribbon(
    s: &mut Site,
    colour: Colour,
    wall: Wall,
    line: &[Vec2],
    [aside, wide]: [f32; 2],
    proud: f32,
) {
    let closed = line[0].distance(line[line.len() - 1]) < 1e-3;
    let way = |i: usize| (line[i + 1] - line[i]).normalize_or_zero();
    let last = line.len() - 2;
    let across = |i: usize| {
        let before = match i {
            0 if closed => way(last),
            0 => way(0),
            _ => way(i - 1),
        };
        let after = match i {
            i if i <= last => way(i),
            _ if closed => way(0),
            _ => way(last),
        };
        let middle = (before + after).normalize_or(after);
        // A sharp corner's mitre stops short, as a bent tube does.
        middle.perp() / middle.dot(after).max(0.5)
    };
    for i in 0..=last {
        let edge = |i: usize, side: f32| line[i] + across(i) * (aside + 0.5 * side * wide);
        let quad = [edge(i, -1.), edge(i + 1, -1.), edge(i + 1, 1.), edge(i, 1.)];
        let quad = quad.map(|p| wall.point(p.x, p.y, proud));
        face(s.m.part(colour), &quad, point(wall.out, 0.));
    }
}
