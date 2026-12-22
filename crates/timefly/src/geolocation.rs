//! Where the device says it is: the browser's Geolocation API. Only the web asks; there is no
//! such button on the desktop.
//!
//! The browser asks the player's permission the first time, and answers whenever they have
//! decided and the device has found itself. The answer stays in the page: it goes to the flight
//! ([`crate::application::own_place`]) and nowhere else, and is never written to the log.
use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use timefly_core::flight::locate::Fix;

/// How long the device may look for itself once it is allowed to (ms).
#[cfg(target_arch = "wasm32")]
const TIMEOUT_MS: u32 = 15_000;
/// A place found this recently (ms) will do.
#[cfg(target_arch = "wasm32")]
const MAX_AGE_MS: u32 = 60_000;

/// Why there is no place.
#[derive(Copy, Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LocationError {
    /// The player or their settings said no.
    #[error("the browser did not allow it")]
    Denied,
    #[error("the device does not know where it is")]
    Unavailable,
    #[error("the device took too long")]
    TimedOut,
}

type Answer = Result<Fix, LocationError>;
type Slot = Arc<Mutex<Option<Answer>>>;

/// Asks the device where it is, and holds the question until it is answered.
#[derive(Resource, Default)]
pub struct Geolocator(Option<Slot>);

impl Geolocator {
    /// Asks. A question still open is dropped, whatever its answer: some browsers never answer
    /// one whose permission prompt was waved away.
    pub fn ask(&mut self) {
        let slot = Slot::default();
        #[cfg(target_arch = "wasm32")]
        web::ask(slot.clone());
        self.0 = Some(slot);
    }

    /// Whether a question is open.
    pub fn asking(&self) -> bool {
        self.0.is_some()
    }

    /// The answer, once.
    pub fn answer(&mut self) -> Option<Answer> {
        let answer = self.0.as_ref()?.lock().ok()?.take()?;
        self.0 = None;
        Some(answer)
    }

    /// Answers the open question, in the device's place.
    #[cfg(test)]
    pub(crate) fn reply(&self, answer: Answer) {
        *self.0.as_ref().expect("a question").lock().unwrap() = Some(answer);
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::{JsCast, JsValue};
    // Named as browsers no longer name them (`GeolocationPosition` and so on): web-sys has the
    // new names only behind its unstable flag. So never test for these classes (`dyn_ref`).
    use web_sys::{Position, PositionError, PositionOptions};

    use super::{Answer, Fix, LocationError, MAX_AGE_MS, Slot, TIMEOUT_MS};

    pub(super) fn ask(slot: Slot) {
        wasm_bindgen_futures::spawn_local(async move {
            let answer = locate().await;
            if let Ok(mut slot) = slot.lock() {
                *slot = Some(answer);
            }
        });
    }

    async fn locate() -> Answer {
        let geolocation = web_sys::window()
            .and_then(|w| w.navigator().geolocation().ok())
            // A browser without it has an undefined field, which web-sys does not check.
            .filter(|g| !g.is_undefined() && !g.is_null())
            .ok_or(LocationError::Unavailable)?;
        let options = PositionOptions::new();
        options.set_enable_high_accuracy(true);
        options.set_timeout(TIMEOUT_MS);
        options.set_maximum_age(MAX_AGE_MS);
        let found = js_sys::Promise::new(&mut |resolve, reject| {
            if let Err(thrown) = geolocation.get_current_position_with_error_callback_and_options(
                &resolve,
                Some(&reject),
                &options,
            ) {
                let _ = reject.call1(&JsValue::NULL, &thrown);
            }
        });
        match wasm_bindgen_futures::JsFuture::from(found).await {
            Ok(position) => {
                let at = position.unchecked_into::<Position>().coords();
                Fix::new(at.latitude(), at.longitude(), at.accuracy())
                    .ok_or(LocationError::Unavailable)
            }
            Err(error) => {
                let code = error
                    .is_object()
                    .then(|| error.unchecked_ref::<PositionError>().code());
                Err(match code {
                    Some(PositionError::PERMISSION_DENIED) => LocationError::Denied,
                    Some(PositionError::TIMEOUT) => LocationError::TimedOut,
                    _ => LocationError::Unavailable,
                })
            }
        }
    }
}
