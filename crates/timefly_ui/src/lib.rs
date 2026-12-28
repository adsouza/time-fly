//! In-game UI plugin suite.

pub(crate) use timefly_settlement_scene::settlement;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use timefly_shell::usage;
#[cfg(target_arch = "wasm32")]
pub(crate) use timefly_shell::web_startup;
pub(crate) use timefly_shell::{
    application, audio, clock, cloud, data, device_tilt, diagnostics, discoveries, flight_input,
    fly_camera, geolocation, globe, landmarks, navigation, night, region, scene, session, settings,
    terrain, time, ui_bridge,
};
#[cfg(test)]
pub(crate) use timefly_shell::{args, globe_flight, render_origin};

pub mod ui;
