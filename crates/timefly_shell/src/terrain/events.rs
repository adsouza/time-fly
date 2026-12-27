//! The terrain's domain events (spec §20, review 3 F9): its scene's life, the patch pool's
//! limit, the view switch and the quality ladder's steps. Each is registered with its own
//! logger, so the terrain systems log nothing by hand; the texts and levels are the ones they
//! logged before.

use bevy::prelude::*;

/// Domain event: the terrain scene was built, removed or given new fields. Logged at `info`.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub enum TerrainSceneChanged {
    /// Built for a region whose ground spans `lowest_m..highest_m`.
    Built { lowest_m: f32, highest_m: f32 },
    /// Torn down, with its `patches` pool entities.
    Removed { patches: usize },
    /// A replace finished: the scene's grid fields are the new region's.
    FieldsReplaced,
}

impl TerrainSceneChanged {
    pub(crate) fn log(&self) {
        let event = std::any::type_name::<Self>();
        match *self {
            Self::Built {
                lowest_m,
                highest_m,
            } => info!(event, lowest_m, highest_m, "terrain scene built"),
            Self::Removed { patches } => info!(event, patches, "terrain scene removed"),
            Self::FieldsReplaced => info!(event, "terrain fields replaced"),
        }
    }
}

/// Domain event: the plan selected more patches than the pool holds, so the farthest are not
/// drawn. Sent once per scene; logged at `warn`.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerrainPatchOverflow {
    pub dropped: usize,
    pub max: usize,
}

impl TerrainPatchOverflow {
    pub(crate) fn log(&self) {
        warn!(
            event = std::any::type_name::<Self>(),
            dropped = self.dropped,
            max = self.max,
            "more terrain patches selected than the pool holds; the farthest are not drawn"
        );
    }
}

/// Domain event: the wireframe key toggled the terrain's wireframe.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerrainWireframeToggled {
    pub wireframe: bool,
}

/// Domain event: the region camera took over from the globe's (`region_view`), or handed back.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionViewSwitched {
    pub region_view: bool,
}

/// Domain event: a step of the quality ladder (`super::render_scale`) against the frame
/// budget (`budget_ms`). Logged at `info`.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub enum TerrainQualityChanged {
    /// The noise simplification turned on (`reduced`) or off, at a mean load of `load_ms`.
    Noise {
        reduced: bool,
        load_ms: f32,
        budget_ms: f32,
    },
    /// The render scale changed.
    Scale {
        change: timefly_core::render_scale::ScaleChange,
        budget_ms: f32,
    },
}

impl TerrainQualityChanged {
    pub(crate) fn log(&self) {
        let event = std::any::type_name::<Self>();
        match *self {
            Self::Noise {
                reduced,
                load_ms,
                budget_ms,
            } => info!(
                event,
                on = reduced,
                load_ms,
                budget_ms,
                "terrain noise simplification {} at {load_ms:.1} ms (budget {budget_ms:.1} ms)",
                if reduced { "on" } else { "off" },
            ),
            Self::Scale { change, budget_ms } => info!(
                event,
                from = change.from,
                to = change.to,
                load_ms = change.load_ms,
                probe = change.probe,
                budget_ms,
                "render scale {:.2} -> {:.2} at {:.1} ms (budget {budget_ms:.1} ms){}",
                change.from,
                change.to,
                change.load_ms,
                if change.probe { ", probing" } else { "" }
            ),
        }
    }
}
