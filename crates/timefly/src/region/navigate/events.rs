//! Domain events for region navigation and placement clearance (spec §20). Registered once in
//! `RegionNavigationPlugin::build` via `add_structured_domain_event`.

use bevy::prelude::*;
use timefly_core::geo::RenderDir;

/// Navigation hop and placement events logged by `region::navigate`.
#[derive(Message, Clone, Debug)]
pub enum NavigationEvent {
    PlacementLifted {
        from_m: f64,
        to_m: f64,
    },
    SwapIgnored,
    Swapped {
        from: RenderDir,
        to: RenderDir,
        x_m: f64,
        z_m: f64,
    },
    TurnedBack {
        x_m: f32,
        z_m: f32,
    },
    TurnedBackInCloud {
        x_m: f32,
        z_m: f32,
    },
}

impl NavigationEvent {
    pub(crate) fn log(&self) {
        let event = std::any::type_name::<Self>();
        match self {
            Self::PlacementLifted { from_m, to_m } => info!(
                event,
                from_m, to_m, "placement lifted clear of a trunk or boulder"
            ),
            Self::SwapIgnored => {
                warn!(
                    event,
                    "a hop's swap with no region or no neighbour ready; ignored"
                );
            }
            Self::Swapped { from, to, x_m, z_m } => {
                info!(event, ?from, ?to, x_m, z_m, "hop: swapped to the neighbour")
            }
            Self::TurnedBack { x_m, z_m } => {
                info!(event, x_m, z_m, "hop: the neighbour failed; turned back");
            }
            Self::TurnedBackInCloud { x_m, z_m } => {
                info!(
                    event,
                    x_m, z_m, "hop: turned back in the cloud; the hop is off"
                );
            }
        }
    }
}
