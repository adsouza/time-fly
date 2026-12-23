//! The earth banks that carry an early raised railway down to the ground.
//!
//! The dated survey says which lines stood on columns or arches, but not how the track beyond
//! them came down. A bank falls from each end of a raised stretch along the ground track that
//! joins it, and fills a short gap between two raised stretches.
use std::collections::HashMap;

use super::bridge::{Profile, key};
use super::{streetcars, urban::Survey};

/// How steeply the banks fall: main lines of the time kept to 1 in 40 or so.
const GRADE: f32 = 0.025;
/// A bank lower than this (m) is left out.
const LOWEST_M: f32 = 0.3;

/// Lays the banks: ground track within reach of an early raised line's end gets a deck of earth.
pub(super) fn bank(edges: &mut [Profile]) {
    let mut heights = HashMap::new();
    let mut queue = Vec::new();
    for edge in edges.iter() {
        if let Some(deck) = edge.survey.filter(|s| s.early) {
            for (end, t) in [(edge.a, 0.), (edge.b, 1.)] {
                raise(&mut heights, &mut queue, key(end), deck.at(t));
            }
        }
    }
    if queue.is_empty() {
        return;
    }
    let ground = |edge: &Profile| edge.survey.is_none() && edge.class & streetcars::NETWORK == 0;
    let mut joined: HashMap<_, Vec<_>> = HashMap::new();
    for edge in edges.iter().filter(|e| ground(e)) {
        let fall = edge.a.distance(edge.b) as f32 * GRADE;
        let (a, b) = (key(edge.a), key(edge.b));
        joined.entry(a).or_default().push((b, fall));
        joined.entry(b).or_default().push((a, fall));
    }
    while let Some(node) = queue.pop() {
        let height = heights[&node];
        for &(next, fall) in joined.get(&node).into_iter().flatten() {
            raise(&mut heights, &mut queue, next, height - fall);
        }
    }
    for edge in edges.iter_mut().filter(|e| ground(e)) {
        let rise = [edge.a, edge.b].map(|p| heights.get(&key(p)).copied().unwrap_or(0.));
        if rise[0].max(rise[1]) > LOWEST_M {
            edge.survey = Some(Survey::bank(rise));
        }
    }
}

/// Raises a joint to `height` if that is higher than it stood, and queues it to pass that on.
fn raise<K: Copy + Eq + std::hash::Hash>(
    heights: &mut HashMap<K, f32>,
    queue: &mut Vec<K>,
    node: K,
    height: f32,
) {
    let old = heights.entry(node).or_insert(0.);
    if height > *old {
        *old = height;
        queue.push(node);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{traffic, urban::Style};
    use super::*;
    use bevy_math::DVec2;

    fn edge(x: [f64; 2], survey: Option<Survey>) -> Profile {
        let mut edge = Profile::flat(DVec2::new(x[0], 0.), DVec2::new(x[1], 0.));
        edge.survey = survey;
        edge
    }

    fn rise(edge: &Profile) -> [f32; 2] {
        edge.survey.map_or([0.; 2], |s| [s.at(0.), s.at(1.)])
    }

    #[test]
    fn banks_fall_from_a_raised_end_and_fill_the_gap_between_two() {
        let arches = Survey::dated(traffic::ARCHES);
        let mut edges = [
            edge([0., 100.], arches),
            edge([100., 200.], None),
            edge([200., 300.], arches),
            // Drawn the other way round.
            edge([460., 300.], None),
            edge([460., 900.], None),
            edge([900., 1000.], None),
        ];
        bank(&mut edges);
        assert_eq!(rise(&edges[1]), [8., 8.]);
        assert_eq!(edges[1].survey.unwrap().style, Style::Earth);
        assert_eq!(rise(&edges[3]), [4., 8.]);
        assert_eq!(rise(&edges[4]), [4., 0.]);
        assert!(edges[5].survey.is_none());
        assert_eq!(edges[0].survey.unwrap().style, Style::Brick);
    }

    #[test]
    fn todays_decks_and_streetcars_get_no_banks() {
        let mut tram = edge([100., 200.], None);
        tram.class = streetcars::NETWORK;
        let today = Survey::decode(0, 0x3410, 0);
        let mut edges = [edge([0., 100.], today), edge([100., 200.], None)];
        bank(&mut edges);
        assert!(edges[1].survey.is_none());
        let mut edges = [edge([0., 100.], Survey::dated(traffic::ELEVATED)), tram];
        bank(&mut edges);
        assert!(edges[1].survey.is_none());
    }
}
