//! Shared tile lifecycle. A snapshot notification can precede the scene swap.
use std::sync::Arc;
use timefly_core::region::grid::{RegionGrid, RegionSpec};

#[derive(Debug, PartialEq)]
pub(crate) enum GridStep {
    /// Discard old work and wait for the indicated grid.
    Await(RegionSpec),
    /// Discard old work and start streaming the view, even for a rebuilt identical spec.
    Replace,
    Continue,
}

pub(crate) fn grid_step(
    current: Option<&Arc<RegionGrid>>,
    awaiting: Option<RegionSpec>,
    changed: Option<RegionSpec>,
    view: &Arc<RegionGrid>,
) -> GridStep {
    let target = changed
        .filter(|&s| current.is_none_or(|g| g.spec != s))
        .or(awaiting);
    if let Some(spec) = target.filter(|&s| view.spec != s) {
        GridStep::Await(spec)
    } else if current.is_some_and(|g| Arc::ptr_eq(g, view)) {
        GridStep::Continue
    } else {
        GridStep::Replace
    }
}
