//! Hands the shown tiles' golf courses to the terrain's paint ([`TerrainGolf`]).

use std::collections::HashMap;

use bevy::prelude::*;
use timefly_core::settlement::city::golf::STRIPED_FROM_CE;

use super::SettlementTiles;
use crate::terrain::TerrainGolf;
use crate::terrain::ground_tiles::GroundChanges;

/// The strokes of every shown tile that has any, again whenever those tiles change.
pub(super) fn paint(
    tiles: Res<SettlementTiles>,
    golf: Option<ResMut<TerrainGolf>>,
    mut changes: Option<ResMut<GroundChanges>>,
    mut painted: Local<Vec<Entity>>,
) {
    let Some(mut golf) = golf else {
        return;
    };
    let mut shown: Vec<_> = tiles
        .shown()
        .filter(|(_, t)| !t.layout.survey.golf.is_empty())
        .collect();
    shown.sort_unstable_by_key(|(k, _)| **k);
    if shown
        .iter()
        .map(|(_, t)| t.entity)
        .eq(painted.iter().copied())
    {
        return;
    }
    *painted = shown.iter().map(|(_, t)| t.entity).collect();
    if let Some(changes) = &mut changes {
        let area = |t: &super::tiles::ShownTile| {
            t.layout
                .survey
                .golf
                .iter()
                .map(|s| {
                    let (lo, hi) = s.bounds(s.shape.rough_m());
                    Rect::from_corners(lo.as_vec2(), hi.as_vec2())
                })
                .reduce(|a, b| a.union(b))
                .unwrap_or_default()
        };
        let areas: HashMap<_, _> = shown.iter().map(|(_, t)| (t.entity, area(t))).collect();
        changes.golf(areas);
    }
    let striped = tiles
        .source()
        .is_some_and(|s| s.grid.spec.snapshot.date().0 >= STRIPED_FROM_CE);
    golf.set(
        shown
            .iter()
            .flat_map(|(_, t)| t.layout.survey.golf.iter().copied())
            .collect(),
        striped,
    );
}
