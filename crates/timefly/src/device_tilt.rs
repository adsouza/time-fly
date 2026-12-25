//! How the phone is held: the browser's `deviceorientation` events. Only the web has them, and
//! only phones and tablets send any.
//!
//! Some browsers ask the player's permission first, and only right after a tap. The readings stay
//! in the page: they steer the fly (`crate::flight_input`) and go nowhere else.
use std::sync::{Arc, Mutex};

use bevy::prelude::*;

/// How the phone is held at one moment.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Reading {
    /// Which way is up in the real world, seen from the screen as it is read: x to its right, y
    /// to its top, z out of it towards the player.
    pub up: Vec3,
    /// How far the page is turned on the screen (degrees), to be upright for the player.
    pub screen_deg: u16,
}

impl Reading {
    /// From the event's `beta` and `gamma` (degrees). Its `alpha`, the compass, says nothing of
    /// which way is up.
    pub fn new(beta_deg: f64, gamma_deg: f64, screen_deg: u16) -> Option<Reading> {
        if !beta_deg.is_finite() || !gamma_deg.is_finite() {
            return None;
        }
        let (beta, gamma) = (beta_deg.to_radians(), gamma_deg.to_radians());
        // The last row of the specification's rotation, from the phone's axes to the earth's.
        let phone = Vec3::new(
            (-beta.cos() * gamma.sin()) as f32,
            beta.sin() as f32,
            (beta.cos() * gamma.cos()) as f32,
        );
        let (sin, cos) = f32::from(screen_deg).to_radians().sin_cos();
        Some(Reading {
            up: Vec3::new(
                phone.x * cos - phone.y * sin,
                phone.x * sin + phone.y * cos,
                phone.z,
            ),
            screen_deg,
        })
    }
}

/// What the browser has said since the sensor was switched on.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub enum Tilt {
    /// It is asking the player, or has yet to answer.
    #[default]
    Asking,
    /// The player or their settings said no.
    Denied,
    /// It sends readings, if the device has any. This is the last.
    Listening(Option<Reading>),
}

type Slot = Arc<Mutex<Tilt>>;

/// The phone's tilt sensor, while it is on.
#[derive(Resource, Default)]
pub struct TiltSensor(Option<Slot>);

impl TiltSensor {
    /// Switches it on. Call it on a tap: a browser that asks the player does so only then.
    pub fn start(&mut self) {
        let slot = Slot::default();
        #[cfg(target_arch = "wasm32")]
        web::start(slot.clone());
        self.0 = Some(slot);
    }

    pub fn stop(&mut self) {
        #[cfg(target_arch = "wasm32")]
        web::stop();
        self.0 = None;
    }

    /// What the browser has said, or `None` while the sensor is off.
    pub fn tilt(&self) -> Option<Tilt> {
        self.0.as_ref()?.lock().ok().map(|tilt| *tilt)
    }

    pub fn reading(&self) -> Option<Reading> {
        match self.tilt()? {
            Tilt::Listening(reading) => reading,
            Tilt::Asking | Tilt::Denied => None,
        }
    }

    /// Says `tilt`, in the browser's place.
    #[cfg(test)]
    pub(crate) fn say(&self, tilt: Tilt) {
        *self.0.as_ref().expect("switched on").lock().unwrap() = tilt;
    }
}

/// Whether the phone is held sideways, the only way it steers (owner, 2026-12-24).
pub fn is_sideways(window: &Window) -> bool {
    window.width() > window.height()
}

/// Whether the browser may have readings to offer. A desktop's says so too, and never sends any.
pub fn offered() -> bool {
    #[cfg(target_arch = "wasm32")]
    return web::offered();
    #[cfg(not(target_arch = "wasm32"))]
    false
}

#[cfg(target_arch = "wasm32")]
mod web {
    use std::cell::RefCell;

    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::DeviceOrientationEvent;

    use super::{Reading, Slot, Tilt};

    const EVENT: &str = "deviceorientation";

    type Listener = Closure<dyn FnMut(DeviceOrientationEvent)>;

    thread_local! {
        static LISTENER: RefCell<Option<Listener>> = const { RefCell::new(None) };
        /// Counts the starts and stops, so that a late permission starts nothing stopped.
        static TURN: RefCell<u32> = const { RefCell::new(0) };
    }

    /// The event's class, which a page on plain HTTP lacks in some browsers.
    fn class() -> Option<JsValue> {
        let class = js_sys::Reflect::get(&js_sys::global(), &"DeviceOrientationEvent".into());
        class.ok().filter(|c| c.is_function())
    }

    pub(super) fn offered() -> bool {
        class().is_some()
    }

    pub(super) fn start(slot: Slot) {
        stop();
        let turn = TURN.with_borrow(|t| *t);
        // Asked for now, while the browser still counts the tap.
        let asked = ask();
        wasm_bindgen_futures::spawn_local(async move {
            let allowed = match asked {
                None => true,
                Some(asked) => wasm_bindgen_futures::JsFuture::from(asked)
                    .await
                    .is_ok_and(|answer| answer.as_string().as_deref() == Some("granted")),
            };
            if turn != TURN.with_borrow(|t| *t) {
                return;
            }
            say(
                &slot,
                if allowed {
                    Tilt::Listening(None)
                } else {
                    Tilt::Denied
                },
            );
            if allowed {
                listen(slot);
            }
        });
    }

    pub(super) fn stop() {
        TURN.with_borrow_mut(|t| *t = t.wrapping_add(1));
        if let Some(listener) = LISTENER.take()
            && let Some(window) = web_sys::window()
        {
            let _ = window
                .remove_event_listener_with_callback(EVENT, listener.as_ref().unchecked_ref());
        }
    }

    /// Asks the player, in a browser that wants that.
    fn ask() -> Option<js_sys::Promise> {
        let class = class()?;
        let ask = js_sys::Reflect::get(&class, &"requestPermission".into()).ok()?;
        let ask = ask.dyn_into::<js_sys::Function>().ok()?;
        match ask.call0(&class) {
            Ok(answer) => Some(js_sys::Promise::resolve(&answer)),
            Err(thrown) => Some(js_sys::Promise::reject(&thrown)),
        }
    }

    fn listen(slot: Slot) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let listener = Listener::new(move |event: DeviceOrientationEvent| {
            // A desktop sends a single event with nothing in it.
            if let (Some(beta), Some(gamma)) = (event.beta(), event.gamma())
                && let Some(reading) = Reading::new(beta, gamma, screen_deg())
            {
                say(&slot, Tilt::Listening(Some(reading)));
            }
        });
        let added =
            window.add_event_listener_with_callback(EVENT, listener.as_ref().unchecked_ref());
        if added.is_ok() {
            LISTENER.set(Some(listener));
        }
    }

    fn say(slot: &Slot, tilt: Tilt) {
        if let Ok(mut slot) = slot.lock() {
            *slot = tilt;
        }
    }

    fn screen_deg() -> u16 {
        web_sys::window()
            .and_then(|w| w.screen().ok())
            .map(|s| s.orientation())
            // An older browser has an undefined field, which web-sys does not check.
            .filter(|o| !o.is_undefined() && !o.is_null())
            .and_then(|o| o.angle().ok())
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn up(beta: f64, gamma: f64, screen: u16) -> Vec3 {
        Reading::new(beta, gamma, screen).unwrap().up
    }

    #[test]
    fn up_is_where_the_phone_says() {
        for (beta, gamma, screen, is) in [
            // Flat on a table, however the page is turned.
            (0.0, 0.0, 0, Vec3::Z),
            (0.0, 0.0, 90, Vec3::Z),
            // Upright in the hand.
            (90.0, 0.0, 0, Vec3::Y),
            // On its left side, and the page turned to match: upright again.
            (0.0, -90.0, 90, Vec3::Y),
            // On its right side likewise.
            (0.0, 90.0, 270, Vec3::Y),
            // Its right edge down: up is to its left.
            (0.0, 90.0, 0, Vec3::NEG_X),
        ] {
            let got = up(beta, gamma, screen);
            assert!(got.distance(is) < 1e-6, "{beta} {gamma} {screen}: {got}");
        }
        assert_eq!(Reading::new(f64::NAN, 0.0, 0), None);
    }

    #[test]
    fn it_reads_nothing_until_it_is_on_and_allowed() {
        let mut sensor = TiltSensor::default();
        assert_eq!(sensor.tilt(), None);
        sensor.start();
        assert_eq!(
            (sensor.tilt(), sensor.reading()),
            (Some(Tilt::Asking), None)
        );
        sensor.say(Tilt::Denied);
        assert_eq!(sensor.reading(), None);
        let reading = Reading::new(45.0, 0.0, 0);
        sensor.say(Tilt::Listening(reading));
        assert_eq!(sensor.reading(), reading);
        sensor.stop();
        assert_eq!((sensor.tilt(), sensor.reading()), (None, None));
    }
}
